//! A program that updates itself from its own GitHub releases, with or without NOAH.
//!
//! The Tauri updater reads `latest.json`, and refuses an installer that is not signed with the NOAH
//! key. This module decides *when*: it looks at start and every six hours, downloads on its own when
//! the user allows it, and installs only while no window is open, so nothing closes under the user's
//! hands. An installer that did not take is not tried again on its own for a day.

use crate::files;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

/// Carries the new [`State`] to the window.
pub const EVENT: &str = "noah://self-update";
pub const EVERY: Duration = Duration::from_secs(6 * 60 * 60);
const FIRST: Duration = Duration::from_secs(8);
const DAY: u64 = 24 * 60 * 60;
/// A start this soon after an update is the installer bringing the program back.
const COMING_BACK: u64 = 10 * 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "step", rename_all = "camelCase")]
pub enum State {
    Idle,
    Checking,
    UpToDate,
    Available { version: String, notes: String },
    Downloading { version: String, percent: u8 },
    Ready { version: String, notes: String },
    Failed { reason: Reason },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    Offline,
    Signature,
    Install,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum After {
    /// Come back with the window open.
    Show,
    /// Come back without a window.
    Hide,
    /// The user is quitting: stay closed.
    Quit,
}

/// What is remembered across the restart.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Attempt {
    version: String,
    at: u64,
    hidden: bool,
}

#[derive(Default)]
pub struct SelfUpdate {
    state: Mutex<Option<State>>,
    ready: Mutex<Option<(Update, Vec<u8>)>>,
    working: tokio::sync::Mutex<()>,
    before: Mutex<Option<Box<dyn Fn() + Send>>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

fn attempt_file<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    Some(app.path().app_local_data_dir().ok()?.join("update.json"))
}

/// Whether the same version was already installed on its own within a day, and did not take.
fn tried_lately(attempt: &Attempt, version: &str, now: u64) -> bool {
    attempt.version == version && now.saturating_sub(attempt.at) < DAY
}

/// Whether the installer started the program again and no window was open before. Asked once, at start.
pub fn came_back_hidden<R: Runtime>(app: &AppHandle<R>) -> bool {
    let Some(file) = attempt_file(app) else {
        return false;
    };
    let mut attempt: Attempt = files::load(&file);
    let hidden = attempt.hidden && now().saturating_sub(attempt.at) < COMING_BACK;
    if attempt.hidden {
        attempt.hidden = false;
        let _ = files::save(&file, &attempt);
    }
    hidden
}

impl SelfUpdate {
    pub fn state(&self) -> State {
        lock(&self.state).clone().unwrap_or(State::Idle)
    }

    /// What to tidy up before an installer ends this program: nothing else runs by then, not even what
    /// a program does when it is quit.
    pub fn before_install(&self, tidy: impl Fn() + Send + 'static) {
        *lock(&self.before) = Some(Box::new(tidy));
    }

    fn set<R: Runtime>(&self, app: &AppHandle<R>, state: State) {
        *lock(&self.state) = Some(state.clone());
        let _ = app.emit(EVENT, state);
    }

    /// Looks for a newer version, and downloads it when `download` says so. A version already
    /// downloaded stays ready.
    pub async fn check<R: Runtime>(&self, app: &AppHandle<R>, download: bool) {
        let Ok(_working) = self.working.try_lock() else {
            return;
        };
        if lock(&self.ready).is_some() {
            return;
        }
        self.set(app, State::Checking);
        let found = match app.updater() {
            Ok(updater) => updater.check().await,
            Err(error) => Err(error),
        };
        let update = match found {
            Ok(Some(update)) => update,
            // No release yet is nothing newer.
            Ok(None) | Err(Error::ReleaseNotFound) => return self.set(app, State::UpToDate),
            Err(_) => return self.fail(app, Reason::Offline),
        };
        let version = update.version.clone();
        let notes = update.body.clone().unwrap_or_default();
        if !download {
            return self.set(app, State::Available { version, notes });
        }
        let mut got = 0u64;
        let mut shown = None;
        let bytes = update
            .download(
                |chunk, total| {
                    got += chunk as u64;
                    let percent = percent(got, total);
                    if shown != Some(percent) {
                        shown = Some(percent);
                        let version = version.clone();
                        self.set(app, State::Downloading { version, percent });
                    }
                },
                || {},
            )
            .await;
        match bytes {
            Ok(bytes) => {
                *lock(&self.ready) = Some((update, bytes));
                self.set(app, State::Ready { version, notes });
            }
            Err(Error::Minisign(_) | Error::Base64(_) | Error::SignatureUtf8(_)) => {
                self.fail(app, Reason::Signature);
            }
            Err(_) => self.fail(app, Reason::Offline),
        }
    }

    fn fail<R: Runtime>(&self, app: &AppHandle<R>, reason: Reason) {
        self.set(app, State::Failed { reason });
    }

    /// Runs the downloaded installer, which ends this program. Returns only when there is nothing
    /// ready or the installer could not start.
    pub fn install<R: Runtime>(&self, app: &AppHandle<R>, after: After) {
        let Some((update, bytes)) = lock(&self.ready).take() else {
            return;
        };
        if let Some(file) = attempt_file(app) {
            let attempt = Attempt {
                version: update.version.clone(),
                at: now(),
                hidden: after == After::Hide,
            };
            let _ = files::save(&file, &attempt);
        }
        if let Some(tidy) = &*lock(&self.before) {
            tidy();
        }
        if update
            .restart_after_install(after != After::Quit)
            .install(bytes)
            .is_err()
        {
            self.fail(app, Reason::Install);
        }
    }

    /// Installs a downloaded update if that disturbs nobody. Called when the window closes and when
    /// the user quits.
    pub fn install_quietly<R: Runtime>(&self, app: &AppHandle<R>, after: After) {
        let version = match &*lock(&self.ready) {
            Some((update, _)) => update.version.clone(),
            None => return,
        };
        let tried = attempt_file(app)
            .is_some_and(|file| tried_lately(&files::load(&file), &version, now()));
        if !tried {
            self.install(app, after);
        }
    }
}

fn percent(got: u64, total: Option<u64>) -> u8 {
    match total {
        Some(total) if total > 0 => u8::try_from((got * 100 / total).min(100)).unwrap_or(100),
        _ => 0,
    }
}

/// Checks soon after the start and every six hours. `auto` is asked each time, so a changed setting
/// counts at once. `SelfUpdate` must be managed by the app, and its window be called "main".
pub fn watch<R: Runtime>(
    app: &AppHandle<R>,
    auto: impl Fn(&AppHandle<R>) -> bool + Send + 'static,
) {
    // Every program comes through here, so every one of them holds the text.
    std::hint::black_box(crate::CREDIT);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST).await;
        loop {
            let on = auto(&app);
            let updater = app.state::<SelfUpdate>();
            updater.check(&app, on).await;
            if on && app.get_webview_window("main").is_none() {
                updater.install_quietly(&app, After::Hide);
            }
            tokio::time::sleep(EVERY).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_version_waits_a_day_and_a_newer_one_does_not() {
        let attempt = Attempt {
            version: "2.0.1".into(),
            at: 1_000,
            hidden: false,
        };
        assert!(tried_lately(&attempt, "2.0.1", 1_000 + DAY - 1));
        assert!(!tried_lately(&attempt, "2.0.1", 1_000 + DAY));
        assert!(!tried_lately(&attempt, "2.0.2", 1_001));
        assert!(!tried_lately(&Attempt::default(), "2.0.1", 5));
    }

    #[test]
    fn percent_never_passes_a_hundred() {
        assert_eq!(percent(50, Some(200)), 25);
        assert_eq!(percent(300, Some(200)), 100);
        assert_eq!(percent(300, None), 0);
        assert_eq!(percent(300, Some(0)), 0);
    }
}
