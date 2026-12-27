//! The state behind the window: each program's newest release, what is installed, and the one job that
//! may run at a time.

use crate::Problem;
use crate::catalog::{self, Program, Section, Text};
use crate::installed::{self, Installed};
use crate::releases::{Release, Releases, is_newer, verify};
use crate::settings::Settings;
use noah_kit::files;
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager};

/// Tells the window to read the overview again.
pub const EVENT: &str = "noah://overview";
const CHECK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);
/// How often a waiting update looks whether its program was closed.
const LOOK_EVERY: Duration = Duration::from_secs(3 * 60);
const RETRY_FAILED: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "step", rename_all = "camelCase")]
pub enum Work {
    /// Its turn is still to come.
    Waiting,
    Downloading {
        percent: u8,
    },
    Installing,
    Uninstalling,
}

#[derive(Default)]
struct Entry {
    latest: Option<Release>,
    /// The APK of a program that is also for phones.
    apk: Option<String>,
    problem: Option<Problem>,
    work: Option<Work>,
    /// A version that did not install, and when.
    failed: Option<(String, Instant)>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgramView {
    id: &'static str,
    section: Section,
    name: &'static str,
    summary: &'static Text,
    /// What it is for, in a few words.
    short: &'static Text,
    /// There is an APK to get with the phone.
    phone: bool,
    /// Only for phones as far as this PC is concerned: nothing here, and nothing to install.
    android: bool,
    /// Nothing to download yet.
    soon: bool,
    installed: Option<String>,
    running: bool,
    latest: Option<Release>,
    update: bool,
    auto_update: bool,
    /// It has an icon beside the clock, and whether that is its own.
    tray: bool,
    own_tray: bool,
    /// The name of the program that does its work now.
    moved_to: Option<&'static str>,
    work: Option<Work>,
    problem: Option<Problem>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    programs: Vec<ProgramView>,
    checking: bool,
    /// Milliseconds since 1970.
    checked_at: Option<u64>,
    settings: Settings,
    start_with_windows: bool,
    version: String,
}

pub struct Hub {
    releases: Releases,
    key: String,
    pub data: PathBuf,
    settings: Mutex<Settings>,
    entries: Mutex<HashMap<&'static str, Entry>>,
    checked: Mutex<(bool, Option<u64>)>,
    job: tokio::sync::Mutex<()>,
}

pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether NOAH installs this update on its own now.
fn updates_itself(
    installed: &str,
    latest: &str,
    allowed: bool,
    running: bool,
    failed: Option<(&str, Duration)>,
) -> bool {
    let tried = failed.is_some_and(|(version, ago)| version == latest && ago < RETRY_FAILED);
    allowed && !running && !tried && is_newer(latest, installed)
}

impl Hub {
    pub fn new(releases: Releases, key: String, data: PathBuf) -> Self {
        let settings = files::load(&data.join("settings.json"));
        Self {
            releases,
            key,
            data,
            settings: Mutex::new(settings),
            entries: Mutex::default(),
            checked: Mutex::default(),
            job: tokio::sync::Mutex::default(),
        }
    }

    pub fn settings(&self) -> Settings {
        lock(&self.settings).clone()
    }

    pub fn change_settings(&self, change: impl FnOnce(&mut Settings)) -> Result<(), Problem> {
        let mut settings = lock(&self.settings);
        let mut new = settings.clone();
        change(&mut new);
        files::save(&self.data.join("settings.json"), &new).map_err(|_| Problem::Disk)?;
        *settings = new;
        Ok(())
    }

    pub fn overview(&self, version: String) -> Overview {
        let running = installed::running();
        let settings = self.settings();
        let entries = lock(&self.entries);
        let programs = catalog::programs()
            .iter()
            .map(|program| (program, installed(program)))
            .filter(|(program, installed)| program.moved_to.is_none() || installed.is_some())
            .map(|(program, installed)| {
                let entry = entries.get(program.id.as_str());
                let latest = entry.and_then(|entry| entry.latest.clone());
                let android = program.phone && latest.as_ref().is_none_or(|latest| latest.manual);
                // A new APK is no news for the program on this PC.
                let latest = latest.filter(|_| !android || installed.is_none());
                ProgramView {
                    id: &program.id,
                    section: program.section,
                    name: &program.name,
                    summary: &program.summary,
                    short: &program.short,
                    phone: entry.is_some_and(|entry| entry.apk.is_some()),
                    android: android && installed.is_none(),
                    soon: installed.is_none()
                        && (program.repo.is_none()
                            || entry.is_some_and(|entry| {
                                entry.problem == Some(Problem::NotReleased)
                            })),
                    running: exe(program, installed.as_ref())
                        .is_some_and(|exe| installed::is_running(&running, &exe)),
                    update: matches!((&installed, &latest), (Some(here), Some(latest)) if is_newer(&latest.version, &here.version)),
                    installed: installed.map(|installed| installed.version),
                    auto_update: settings.updates(&program.id),
                    tray: program.tray,
                    own_tray: settings.own_tray.contains(&program.id),
                    moved_to: program
                        .moved_to
                        .as_deref()
                        .and_then(catalog::find)
                        .map(|program| program.name.as_str()),
                    work: entry.and_then(|entry| entry.work),
                    problem: entry
                        .and_then(|entry| entry.problem)
                        .filter(|problem| *problem != Problem::NotReleased),
                    latest,
                }
            })
            .collect();
        drop(entries);
        let (checking, checked_at) = *lock(&self.checked);
        Overview {
            programs,
            checking,
            checked_at,
            settings,
            start_with_windows: noah_kit::autostart::is_on(crate::PRODUCT),
            version,
        }
    }

    fn change(&self, app: &AppHandle, id: &'static str, change: impl FnOnce(&mut Entry)) {
        change(lock(&self.entries).entry(id).or_default());
        let _ = app.emit(EVENT, ());
    }

    /// Asks GitHub for the newest release of every program.
    pub async fn check(&self, app: &AppHandle) {
        {
            let mut checked = lock(&self.checked);
            if checked.0 {
                return;
            }
            checked.0 = true;
        }
        let _ = app.emit(EVENT, ());
        let asked = catalog::programs().iter().filter_map(|program| {
            let repo = program.repo.as_deref()?;
            Some(async move {
                let (answer, apk) = if program.phone {
                    self.releases.desktop_and_phone(repo).await
                } else {
                    (self.releases.desktop(repo).await, None)
                };
                (program, answer, apk)
            })
        });
        for (program, answer, apk) in futures_util::future::join_all(asked).await {
            self.change(app, &program.id, |entry| {
                // What was known before stays usable.
                entry.apk = apk.or(entry.apk.take());
                match answer {
                    Ok(release) => {
                        entry.latest = Some(release);
                        entry.problem = None;
                    }
                    Err(problem) => entry.problem = Some(problem),
                }
            });
        }
        let time = SystemTime::now().duration_since(UNIX_EPOCH);
        let time = time.map_or(0, |time| u64::try_from(time.as_millis()).unwrap_or(0));
        *lock(&self.checked) = (false, Some(time));
        let _ = app.emit(EVENT, ());
    }

    /// The installed programs NOAH has a newer version of, and whether each is open.
    fn outdated(&self) -> Vec<(&'static Program, bool)> {
        let running = installed::running();
        let entries = lock(&self.entries);
        let programs = catalog::programs().iter().filter_map(|program| {
            let here = installed(program)?;
            let latest = entries.get(program.id.as_str())?.latest.as_ref()?;
            let newer = !latest.manual && is_newer(&latest.version, &here.version);
            let exe = exe(program, Some(&here))?;
            newer.then(|| (program, installed::is_running(&running, &exe)))
        });
        programs.collect()
    }

    /// The names of those that did not work.
    pub async fn update_all(
        &self,
        app: &AppHandle,
        open_too: bool,
    ) -> Result<Vec<&'static str>, Problem> {
        let job = self.job.try_lock().map_err(|_| Problem::Busy)?;
        let mut programs = self.outdated();
        programs.retain(|(_, open)| open_too || !open);
        for (program, _) in &programs {
            self.change(app, &program.id, |entry| entry.work = Some(Work::Waiting));
        }
        let mut failed = Vec::new();
        for (program, _) in programs {
            if self.install_now(app, &program.id, &job).await.is_err() {
                failed.push(program.name.as_str());
            }
        }
        Ok(failed)
    }

    /// Installs or updates the chosen programs, one after the other. The names of those that did not work.
    pub async fn install_many(
        &self,
        app: &AppHandle,
        ids: &[String],
    ) -> Result<Vec<&'static str>, Problem> {
        let programs = chosen(ids)?;
        let job = self.job.try_lock().map_err(|_| Problem::Busy)?;
        self.line_up(app, &programs);
        let mut failed = Vec::new();
        for program in programs {
            if self.install_now(app, &program.id, &job).await.is_err() {
                self.change(app, &program.id, |entry| entry.work = None);
                failed.push(program.name.as_str());
            }
        }
        Ok(failed)
    }

    /// Uninstalls the chosen programs, one after the other. The names of those that did not work.
    pub async fn uninstall_many(
        &self,
        app: &AppHandle,
        ids: &[String],
    ) -> Result<Vec<&'static str>, Problem> {
        let programs = chosen(ids)?;
        let job = self.job.try_lock().map_err(|_| Problem::Busy)?;
        self.line_up(app, &programs);
        let mut failed = Vec::new();
        for program in programs {
            if self.uninstall_now(app, program, &job).await.is_err() {
                failed.push(program.name.as_str());
            }
        }
        Ok(failed)
    }

    fn line_up(&self, app: &AppHandle, programs: &[&'static Program]) {
        for program in programs {
            self.change(app, &program.id, |entry| entry.work = Some(Work::Waiting));
        }
    }

    /// Installs or updates a program: download, check the signature, run the installer, and look
    /// whether Windows now lists the new version.
    pub async fn install(&self, app: &AppHandle, id: &str) -> Result<(), Problem> {
        let job = self.job.try_lock().map_err(|_| Problem::Busy)?;
        self.install_now(app, id, &job).await
    }

    async fn install_now(
        &self,
        app: &AppHandle,
        id: &str,
        _job: &tokio::sync::MutexGuard<'_, ()>,
    ) -> Result<(), Problem> {
        let (program, product) = windows_program(id)?;
        let release = lock(&self.entries)
            .get(program.id.as_str())
            .and_then(|entry| entry.latest.clone())
            .filter(|release| !release.manual)
            .ok_or(Problem::NotReleased)?;
        self.change(app, &program.id, |entry| {
            entry.problem = None;
            entry.work = Some(Work::Downloading { percent: 0 });
        });
        let result = self.run_installer(app, program, product, &release).await;
        self.change(app, &program.id, |entry| {
            entry.work = None;
            entry.problem = result.err();
            entry.failed = result
                .err()
                .map(|_| (release.version.clone(), Instant::now()));
        });
        result
    }

    async fn run_installer(
        &self,
        app: &AppHandle,
        program: &'static Program,
        product: &str,
        release: &Release,
    ) -> Result<(), Problem> {
        let bytes = self
            .releases
            .download(&release.url, |percent| {
                self.change(app, &program.id, |entry| {
                    entry.work = Some(Work::Downloading { percent });
                });
            })
            .await?;
        verify(&self.key, &release.signature, &bytes)?;
        self.change(app, &program.id, |entry| {
            entry.work = Some(Work::Installing)
        });
        let before = installed::find(product);
        let exe = exe(program, before.as_ref());
        let folder = self.data.join("downloads");
        let file = folder.join(format!("{}-{}-setup.exe", program.id, release.version));
        let update = before.is_some();
        blocking(move || {
            std::fs::create_dir_all(&folder).map_err(|_| Problem::Disk)?;
            std::fs::write(&file, bytes).map_err(|_| Problem::Disk)?;
            let restart = exe.is_some_and(|exe| installed::is_running(&installed::running(), &exe));
            let result = installed::install(&file, &installed::installer_args(update, restart));
            let _ = std::fs::remove_file(&file);
            result
        })
        .await?;
        match installed::find(product) {
            Some(now) if now.version == release.version => Ok(()),
            _ => Err(Problem::InstallFailed),
        }
    }

    pub async fn uninstall(&self, app: &AppHandle, id: &str) -> Result<(), Problem> {
        let (program, _) = windows_program(id)?;
        let job = self.job.try_lock().map_err(|_| Problem::Busy)?;
        self.uninstall_now(app, program, &job).await
    }

    async fn uninstall_now(
        &self,
        app: &AppHandle,
        program: &'static Program,
        _job: &tokio::sync::MutexGuard<'_, ()>,
    ) -> Result<(), Problem> {
        self.change(app, &program.id, |entry| {
            entry.problem = None;
            entry.work = Some(Work::Uninstalling);
        });
        let result = blocking(|| installed::uninstall(&program.product)).await;
        self.change(app, &program.id, |entry| {
            entry.work = None;
            entry.problem = result.err();
        });
        result
    }

    /// The page to open or to put in a QR code for a program the user gets elsewhere.
    pub fn link(&self, id: &str) -> Result<String, Problem> {
        lock(&self.entries)
            .get(id)
            .and_then(|entry| {
                let page = || Some(entry.latest.as_ref()?.url.clone());
                entry.apk.clone().or_else(page)
            })
            .ok_or(Problem::NotReleased)
    }

    async fn update_waiting(&self, app: &AppHandle) {
        let running = installed::running();
        for program in catalog::programs() {
            let Some(here) = installed(program) else {
                continue;
            };
            let due = {
                let entries = lock(&self.entries);
                let Some(entry) = entries.get(program.id.as_str()) else {
                    continue;
                };
                let failed = entry.failed.as_ref();
                entry.latest.as_ref().is_some_and(|latest| {
                    !latest.manual
                        && updates_itself(
                            &here.version,
                            &latest.version,
                            self.settings().updates(&program.id),
                            exe(program, Some(&here))
                                .is_some_and(|exe| installed::is_running(&running, &exe)),
                            failed.map(|(version, at)| (version.as_str(), at.elapsed())),
                        )
                })
            };
            if due {
                let _ = self.install(app, &program.id).await;
            }
        }
    }
}

/// Checks now and every six hours, and in between installs what waited for its program to close.
pub fn watch(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let hub = app.state::<Hub>();
        loop {
            hub.check(&app).await;
            let checked = Instant::now();
            while checked.elapsed() < CHECK_EVERY {
                hub.update_waiting(&app).await;
                tokio::time::sleep(LOOK_EVERY).await;
            }
        }
    });
}

async fn blocking(
    work: impl FnOnce() -> Result<(), Problem> + Send + 'static,
) -> Result<(), Problem> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .unwrap_or(Err(Problem::InstallFailed))
}

fn windows_program(id: &str) -> Result<(&'static Program, &'static str), Problem> {
    let program = catalog::find(id).ok_or(Problem::NotInstalled)?;
    Ok((program, &program.product))
}

/// The programs with these ids, each once and in the order of the catalog. One that is unknown stops it all.
pub fn chosen(ids: &[String]) -> Result<Vec<&'static Program>, Problem> {
    if ids.iter().any(|id| catalog::find(id).is_none()) {
        return Err(Problem::NotInstalled);
    }
    Ok(catalog::programs()
        .iter()
        .filter(|program| ids.contains(&program.id))
        .collect())
}

fn installed(program: &Program) -> Option<Installed> {
    installed::find(&program.product)
}

fn exe(program: &Program, installed: Option<&Installed>) -> Option<PathBuf> {
    Some(installed?.folder.join(&program.exe))
}

/// Hands an order to a program that is open.
pub fn tell(id: &str, args: &[String]) -> Result<(), Problem> {
    let (program, _) = windows_program(id)?;
    let exe = exe(program, installed(program).as_ref()).ok_or(Problem::NotInstalled)?;
    installed::tell(&exe, args).map_err(|_| Problem::OpenFailed)
}

/// A program that another program can ask NOAH to open.
#[derive(Serialize)]
pub struct Openable {
    id: &'static str,
    name: &'static str,
}

/// The installed programs.
pub fn openable() -> Vec<Openable> {
    catalog::programs()
        .iter()
        .filter(|program| installed(program).is_some())
        .map(|program| Openable {
            id: &program.id,
            name: &program.name,
        })
        .collect()
}

pub fn open(id: &str) -> Result<(), Problem> {
    let (program, product) = windows_program(id)?;
    let here = installed::find(product).ok_or(Problem::NotInstalled)?;
    let exe = exe(program, Some(&here)).ok_or(Problem::NotInstalled)?;
    installed::open(&exe).map_err(|_| Problem::OpenFailed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_update_waits_for_its_program_and_for_permission() {
        let hour = Duration::from_secs(3600);
        assert!(updates_itself("2.0.0", "2.0.1", true, false, None));
        assert!(!updates_itself("2.0.1", "2.0.1", true, false, None));
        assert!(!updates_itself("2.0.0", "2.0.1", false, false, None));
        assert!(!updates_itself("2.0.0", "2.0.1", true, true, None));
        // One that failed waits a day; the next version does not.
        assert!(!updates_itself(
            "2.0.0",
            "2.0.1",
            true,
            false,
            Some(("2.0.1", hour))
        ));
        assert!(updates_itself(
            "2.0.0",
            "2.0.1",
            true,
            false,
            Some(("2.0.1", hour * 25))
        ));
        assert!(updates_itself(
            "2.0.0",
            "2.0.2",
            true,
            false,
            Some(("2.0.1", hour))
        ));
    }

    #[test]
    fn several_programs_are_taken_once_each_in_the_order_of_the_catalog() {
        let ids = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();
        let names = |list: &[&str]| {
            let programs = chosen(&ids(list))?;
            Ok(programs.iter().map(|program| program.id.as_str()).collect())
        };
        assert_eq!(
            names(&["battery", "chat", "battery"]),
            Ok::<Vec<_>, Problem>(vec!["chat", "battery"])
        );
        assert_eq!(names(&[]), Ok(vec![]));
        assert_eq!(names(&["chat", "../else"]), Err(Problem::NotInstalled));
    }

    #[test]
    fn settings_are_kept_and_the_apk_is_the_link_of_a_phone_app() {
        let dir = tempfile::tempdir().unwrap();
        let hub = |path: PathBuf| {
            Hub::new(
                Releases::new("http://x", "http://x").unwrap(),
                String::new(),
                path,
            )
        };
        let first = hub(dir.path().into());
        first
            .change_settings(|settings| settings.keep_running = false)
            .unwrap();
        assert!(!hub(dir.path().into()).settings().keep_running);
        assert_eq!(first.link("keeptang"), Err(Problem::NotReleased));
        let release = |url: &str, manual| Release {
            version: "1.5.0".into(),
            notes: String::new(),
            url: url.into(),
            manual,
            signature: String::new(),
        };
        let shown = |latest, apk: &str| {
            let entry = Entry {
                latest: Some(latest),
                apk: Some(apk.into()),
                ..Entry::default()
            };
            lock(&first.entries).insert("keeptang", entry);
            let overview = first.overview(String::new());
            let mut programs = overview.programs.into_iter();
            let view = programs.find(|program| program.id == "keeptang").unwrap();
            (
                view.phone,
                view.android,
                view.update,
                first.link("keeptang"),
            )
        };
        // This holds on a PC that has the program, too.
        let here = installed::find("KeepTang").is_some();
        let link = || Ok("a.apk".to_string());
        assert_eq!(
            shown(release("a.apk", true), "a.apk"),
            (true, !here, false, link())
        );
        let (phone, android, _, url) = shown(release("a.exe", false), "a.apk");
        assert_eq!((phone, android, url), (true, false, link()));
    }
}
