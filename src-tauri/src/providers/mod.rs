//! The AI providers the user connected once for all programs: command line programs that sign in to an
//! account, and APIs with a key. The other programs reach them through `service`.

mod accounts;
pub mod api;
pub mod helper;
mod remove;
mod run;
pub mod service;
mod talk;
mod usage;

use crate::{Answer, Problem};
use accounts::Accounts;
use api::{Api, Preset};
use noah_kit::files;
use run::Exe;
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use usage::Usage;

/// Tells the window to read the providers again.
pub const EVENT: &str = "noah://providers";
const ASK: Duration = Duration::from_secs(20);
const GEMINI_KEY: &str = "GEMINI_API_KEY";
/// Where Gemini CLI puts a key in Windows' Credential Manager.
const GEMINI_KEPT: &str = "gemini-cli-api-key/default-api-key";
const INSTALL: Duration = Duration::from_secs(20 * 60);
/// Usage moves slowly, and asking starts a program each time.
const USAGE_AGE: Duration = Duration::from_secs(5 * 60);
/// How often a program is looked at while the user signs in to it, and for how long.
const FOLLOW_EVERY: Duration = Duration::from_secs(3);
const FOLLOW: Duration = Duration::from_secs(15 * 60);

enum Source {
    Winget(&'static str),
    /// An npm package, and the oldest Node.js it runs on.
    Npm(&'static str, u32),
}

struct Cli {
    id: &'static str,
    name: &'static str,
    maker: &'static str,
    command: &'static str,
    source: Source,
    /// What signs in, in a console window; none when there is no account.
    sign_in: Option<&'static [&'static str]>,
    sign_out: SignOut,
    /// Its npm package, when people can have it from there although NOAH installs it another way.
    also_npm: Option<&'static str>,
}

/// How a program lets go of its own account.
enum SignOut {
    /// A command that asks nothing.
    Quiet(&'static [&'static str]),
    /// It asks which account, in a console window.
    Window(&'static [&'static str]),
    /// There is no command, and NOAH removes what Gemini CLI kept.
    Kept,
    Unknown,
}

static CLIS: [Cli; 8] = [
    Cli {
        id: "claude",
        name: "Claude Code",
        maker: "Anthropic",
        command: "claude",
        source: Source::Winget("Anthropic.ClaudeCode"),
        sign_in: Some(&["auth", "login"]),
        sign_out: SignOut::Quiet(&["auth", "logout"]),
        also_npm: Some("@anthropic-ai/claude-code"),
    },
    Cli {
        id: "codex",
        name: "Codex",
        maker: "OpenAI",
        command: "codex",
        source: Source::Winget("OpenAI.Codex"),
        sign_in: Some(&["login"]),
        sign_out: SignOut::Quiet(&["logout"]),
        also_npm: Some("@openai/codex"),
    },
    Cli {
        id: "gemini",
        name: "Gemini CLI",
        maker: "Google",
        command: "gemini",
        source: Source::Npm("@google/gemini-cli", 20),
        sign_in: Some(&[]),
        sign_out: SignOut::Kept,
        also_npm: None,
    },
    Cli {
        id: "copilot",
        name: "GitHub Copilot CLI",
        maker: "GitHub",
        command: "copilot",
        source: Source::Winget("GitHub.Copilot"),
        sign_in: Some(&["login"]),
        sign_out: SignOut::Window(&[]),
        also_npm: Some("@github/copilot"),
    },
    Cli {
        id: "antigravity",
        name: "Antigravity CLI",
        maker: "Google",
        command: "agy",
        source: Source::Winget("Google.AntigravityCLI"),
        sign_in: Some(&["login"]),
        sign_out: SignOut::Quiet(&["logout"]),
        also_npm: None,
    },
    Cli {
        id: "opencode",
        name: "OpenCode",
        maker: "Anomaly",
        command: "opencode",
        source: Source::Winget("Anomaly.OpenCode"),
        sign_in: Some(&["auth", "login"]),
        sign_out: SignOut::Window(&["auth", "logout"]),
        also_npm: Some("opencode-ai"),
    },
    Cli {
        id: "qwen",
        name: "Qwen Code",
        maker: "Alibaba",
        command: "qwen",
        source: Source::Npm("@qwen-code/qwen-code", 22),
        sign_in: Some(&["auth"]),
        sign_out: SignOut::Unknown,
        also_npm: None,
    },
    Cli {
        id: "ollama",
        name: "Ollama",
        maker: "Ollama",
        command: "ollama",
        source: Source::Winget("Ollama.Ollama"),
        sign_in: None,
        sign_out: SignOut::Unknown,
        also_npm: None,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Work {
    InstallingNode,
    Installing,
    Uninstalling,
}

#[derive(Clone, Default)]
struct CliState {
    file: Option<PathBuf>,
    version: Option<String>,
    /// None when the program has no way to tell.
    signed_in: Option<bool>,
    plan: Option<String>,
    usage: Option<Usage>,
    /// The console window where the user signs in or out, by its number.
    window: Option<u32>,
    work: Option<Work>,
    problem: Option<Problem>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CliView {
    id: &'static str,
    name: &'static str,
    maker: &'static str,
    command: &'static str,
    installed: bool,
    version: Option<String>,
    has_account: bool,
    signed_in: Option<bool>,
    plan: Option<String>,
    usage: Option<Usage>,
    needs_node: bool,
    /// Empty when the program can have only its own account.
    accounts: Vec<accounts::View>,
    /// "here" when NOAH can sign it out, "window" when it does so in a window of its own.
    sign_out: Option<&'static str>,
    /// A console window is open for signing in or out.
    waiting: bool,
    work: Option<Work>,
    problem: Option<Problem>,
}

#[derive(Serialize)]
struct ApiView {
    #[serde(flatten)]
    api: Api,
    models: Vec<String>,
    problem: Option<Problem>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct View {
    /// False until this PC was looked through once.
    looked: bool,
    clis: Vec<CliView>,
    apis: Vec<ApiView>,
    presets: &'static [Preset],
}

/// What other programs may know about a provider with an account.
#[derive(Serialize)]
struct UsageOf {
    id: &'static str,
    name: &'static str,
    #[serde(flatten)]
    usage: Usage,
}

pub struct Providers {
    file: PathBuf,
    http: reqwest::Client,
    apis: Mutex<Vec<Api>>,
    /// The models of each API and what was wrong when it was last asked.
    answers: Mutex<HashMap<String, Result<Vec<String>, Problem>>>,
    clis: Mutex<HashMap<&'static str, CliState>>,
    accounts: Accounts,
    looked: Mutex<bool>,
    looking: tokio::sync::Mutex<()>,
    installing: tokio::sync::Mutex<()>,
    usage_read: tokio::sync::Mutex<Option<Instant>>,
    /// Someone signed in since, so what was read says nothing about them.
    usage_due: AtomicBool,
    /// The models Antigravity listed, once they were asked for.
    listed: tokio::sync::Mutex<Vec<(String, String)>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn cli(id: &str) -> Answer<&'static Cli> {
    CLIS.iter()
        .find(|cli| cli.id == id)
        .ok_or(Problem::NotInstalled)
}

impl Providers {
    pub fn new(data: &Path) -> Result<Self, reqwest::Error> {
        let file = data.join("providers.json");
        Ok(Self {
            http: reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(10))
                // A key is meant for one address only.
                .redirect(reqwest::redirect::Policy::none())
                .build()?,
            apis: Mutex::new(files::load(&file)),
            file,
            answers: Mutex::default(),
            clis: Mutex::default(),
            accounts: Accounts::new(data),
            looked: Mutex::default(),
            looking: tokio::sync::Mutex::default(),
            installing: tokio::sync::Mutex::default(),
            usage_read: tokio::sync::Mutex::default(),
            usage_due: AtomicBool::default(),
            listed: tokio::sync::Mutex::default(),
        })
    }

    pub fn view(&self) -> View {
        let states = lock(&self.clis).clone();
        let answers = lock(&self.answers);
        View {
            looked: *lock(&self.looked),
            clis: CLIS
                .iter()
                .map(|cli| {
                    let state = states.get(cli.id).cloned().unwrap_or_default();
                    CliView {
                        id: cli.id,
                        name: cli.name,
                        maker: cli.maker,
                        command: cli.command,
                        installed: state.file.is_some(),
                        version: state.version,
                        has_account: cli.sign_in.is_some(),
                        signed_in: state.signed_in,
                        plan: state.plan,
                        usage: state.usage,
                        needs_node: matches!(cli.source, Source::Npm(..)),
                        accounts: self.accounts.view(cli.id),
                        sign_out: match cli.sign_out {
                            // An added account goes with its folder.
                            _ if self.accounts.active(cli.id).is_some() => None,
                            SignOut::Quiet(_) | SignOut::Kept => Some("here"),
                            SignOut::Window(_) => Some("window"),
                            SignOut::Unknown => None,
                        },
                        waiting: state.window.is_some(),
                        work: state.work,
                        problem: state.problem,
                    }
                })
                .collect(),
            apis: lock(&self.apis)
                .iter()
                .map(|api| {
                    let answer = answers.get(&api.id);
                    ApiView {
                        api: api.clone(),
                        models: answer
                            .and_then(|answer| answer.clone().ok())
                            .unwrap_or_default(),
                        problem: answer.and_then(|answer| answer.as_ref().err().copied()),
                    }
                })
                .collect(),
            presets: api::presets(),
        }
    }

    fn change(&self, app: &AppHandle, id: &'static str, change: impl FnOnce(&mut CliState)) {
        change(lock(&self.clis).entry(id).or_default());
        let _ = app.emit(EVENT, ());
    }

    /// Looks which programs are on this PC and signed in, and which APIs answer.
    pub async fn look(&self, app: &AppHandle) {
        let Ok(_looking) = self.looking.try_lock() else {
            return;
        };
        let folders = run::path();
        let clis = CLIS.iter().map(|cli| self.look_at(app, cli, &folders));
        let apis = lock(&self.apis).clone();
        let apis = apis.into_iter().map(|api| async move {
            let answer = api::models(&self.http, &api.url, &api::key(&api.id)).await;
            lock(&self.answers).insert(api.id, answer);
            let _ = app.emit(EVENT, ());
        });
        tokio::join!(
            futures_util::future::join_all(clis),
            futures_util::future::join_all(apis)
        );
        *lock(&self.looked) = true;
        let _ = app.emit(EVENT, ());
    }

    /// For a program that asks before NOAH's window ever looked.
    pub async fn look_once(&self, app: &AppHandle) {
        if !*lock(&self.looked) {
            self.look(app).await;
        }
    }

    async fn look_at(&self, app: &AppHandle, cli: &'static Cli, folders: &[PathBuf]) {
        let file = run::find(cli.command, folders);
        let account = self.accounts.active(cli.id);
        let mut found = CliState {
            file: file.clone(),
            ..CliState::default()
        };
        if let Some(file) = file {
            let exe = self.exe(cli, file);
            let home = self.accounts.home(cli.id);
            let (version, said) = tokio::join!(
                run::output(&exe, &["--version"], ASK),
                signed_in(cli.id, &exe, home.as_deref())
            );
            // Another account was chosen meanwhile, and is looked at on its own.
            if self.accounts.active(cli.id) != account {
                return;
            }
            found.version = version.and_then(|said| run::version(&said.out));
            found.signed_in = said.signed_in;
            found.plan = said.plan;
            if said.signed_in != Some(true) {
                self.accounts.name(cli.id, account.as_deref(), None);
            } else if said.name.is_some() {
                self.accounts.name(cli.id, account.as_deref(), said.name);
            }
        }
        self.change(app, cli.id, |state| {
            let signed_in = found.signed_in == Some(true);
            if signed_in && state.signed_in != Some(true) {
                self.usage_due.store(true, Ordering::Relaxed);
            }
            found.window = state.window;
            found.work = state.work;
            found.problem = state.problem.filter(|_| found.file.is_none());
            found.usage = state.usage.take().filter(|_| signed_in);
            *state = found;
        });
    }

    /// Installs a program from its maker: through winget, or through npm for those that are only there.
    pub async fn install(&self, app: &AppHandle, id: &str) -> Answer {
        let cli = cli(id)?;
        let _installing = self.installing.try_lock().map_err(|_| Problem::Busy)?;
        self.change(app, cli.id, |state| {
            state.problem = None;
            state.work = Some(Work::Installing);
        });
        let result = self.run_install(app, cli).await;
        self.look_at(app, cli, &run::path()).await;
        let here = lock(&self.clis)
            .get(cli.id)
            .is_some_and(|state| state.file.is_some());
        let result = if here {
            Ok(())
        } else {
            Err(result.err().unwrap_or(Problem::InstallFailed))
        };
        self.change(app, cli.id, |state| {
            state.work = None;
            state.problem = result.err();
        });
        result
    }

    async fn run_install(&self, app: &AppHandle, cli: &'static Cli) -> Answer {
        let (package, oldest) = match cli.source {
            Source::Winget(package) => return winget(package).await,
            Source::Npm(package, oldest) => (package, oldest),
        };
        if !has_node(oldest).await {
            self.change(app, cli.id, |state| state.work = Some(Work::InstallingNode));
            winget("OpenJS.NodeJS.LTS").await?;
            self.change(app, cli.id, |state| state.work = Some(Work::Installing));
        }
        let npm = run::find("npm", &run::path()).ok_or(Problem::InstallFailed)?;
        let done = run::output(&npm.into(), &["install", "--global", package], INSTALL).await;
        done.filter(|done| done.ok)
            .map(drop)
            .ok_or(Problem::InstallFailed)
    }

    pub fn sign_in(&self, app: &AppHandle, id: &str) -> Answer {
        let cli = cli(id)?;
        let args = cli.sign_in.ok_or(Problem::OpenFailed)?;
        self.in_window(app, cli, &self.found(cli)?, args, true)
    }

    /// Lets the user sign in or out in a console window, and follows how it goes: what comes of it shows up
    /// without anyone asking.
    fn in_window(
        &self,
        app: &AppHandle,
        cli: &'static Cli,
        exe: &Exe,
        args: &[&str],
        sign_in: bool,
    ) -> Answer {
        let window = run::in_console(exe, args).map_err(|_| Problem::OpenFailed)?;
        self.change(app, cli.id, |state| state.window = Some(window.id()));
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            (app.state::<Self>())
                .follow(&app, cli, window, sign_in)
                .await;
        });
        Ok(())
    }

    /// Until it is done, the window is closed, or another one or another account took its place.
    async fn follow(&self, app: &AppHandle, cli: &'static Cli, mut window: Child, sign_in: bool) {
        let number = window.id();
        let state =
            |read: fn(&CliState) -> Option<bool>| lock(&self.clis).get(cli.id).and_then(read);
        let mine =
            || (lock(&self.clis).get(cli.id)).is_some_and(|state| state.window == Some(number));
        let account = self.accounts.active(cli.id);
        let started = Instant::now();
        loop {
            tokio::time::sleep(FOLLOW_EVERY).await;
            // Looked at before the program is, so that what it did last is seen.
            let over = started.elapsed() > FOLLOW || !matches!(window.try_wait(), Ok(None));
            let Ok(exe) = self.found(cli) else { break };
            let home = self.accounts.home(cli.id);
            let now = signed_in(cli.id, &exe, home.as_deref()).await.signed_in;
            if !mine() || self.accounts.active(cli.id) != account {
                break;
            }
            if now != state(|state| state.signed_in) {
                self.look_again(app, cli).await;
            }
            if over || now == Some(sign_in) {
                break;
            }
        }
        if mine() {
            self.change(app, cli.id, |state| state.window = None);
        }
        self.read_usage(app, false).await;
    }

    fn exe(&self, cli: &Cli, file: impl Into<PathBuf>) -> Exe {
        Exe {
            file: file.into(),
            env: self.accounts.env(cli.id),
        }
    }

    fn found(&self, cli: &Cli) -> Answer<Exe> {
        let file = run::find(cli.command, &run::path()).ok_or(Problem::NotInstalled)?;
        Ok(self.exe(cli, file))
    }

    /// Signs the program's own account out, for all that use it on this PC.
    pub async fn sign_out(&self, app: &AppHandle, id: &str) -> Answer {
        let cli = cli(id)?;
        if self.accounts.active(cli.id).is_some() {
            return Err(Problem::SignOutFailed);
        }
        let exe = self.found(cli)?;
        match cli.sign_out {
            SignOut::Quiet(args) => drop(run::output(&exe, args, ASK).await),
            SignOut::Window(args) => {
                return self.in_window(app, cli, &exe, args, false);
            }
            SignOut::Kept => forget_gemini()?,
            SignOut::Unknown => return Err(Problem::SignOutFailed),
        }
        self.look_again(app, cli).await;
        let still = lock(&self.clis)
            .get(cli.id)
            .is_some_and(|state| state.signed_in == Some(true));
        if still {
            return Err(Problem::SignOutFailed);
        }
        Ok(())
    }

    /// After another account came into use: what was known is about the one before.
    async fn look_again(&self, app: &AppHandle, cli: &'static Cli) {
        self.change(app, cli.id, |state| {
            state.signed_in = None;
            state.plan = None;
            state.usage = None;
        });
        self.listed.lock().await.clear();
        self.look_at(app, cli, &run::path()).await;
        *self.usage_read.lock().await = None;
    }

    pub async fn add_account(&self, app: &AppHandle, id: &str) -> Answer {
        let cli = cli(id)?;
        self.accounts.add(cli.id)?;
        self.look_again(app, cli).await;
        self.sign_in(app, id)
    }

    pub async fn choose_account(
        &self,
        app: &AppHandle,
        id: &str,
        account: Option<String>,
    ) -> Answer {
        let cli = cli(id)?;
        self.accounts.choose(cli.id, account)?;
        self.look_again(app, cli).await;
        Ok(())
    }

    pub async fn remove_account(&self, app: &AppHandle, id: &str, account: &str) -> Answer {
        let cli = cli(id)?;
        // These end the sign-in at the maker too. Antigravity is left out: not tried whether its command
        // keeps to the folder.
        if let (SignOut::Quiet(args), "claude" | "codex", Ok(mut exe)) =
            (&cli.sign_out, cli.id, self.found(cli))
        {
            exe.env = self.accounts.env_of(cli.id, account);
            run::output(&exe, args, ASK).await;
        }
        let was_active = self.accounts.active(cli.id).as_deref() == Some(account);
        self.accounts.remove(cli.id, account)?;
        if was_active {
            self.look_again(app, cli).await;
        } else {
            let _ = app.emit(EVENT, ());
        }
        Ok(())
    }

    /// Takes a program off this PC. Its accounts and settings stay for the next time.
    pub async fn uninstall(&self, app: &AppHandle, id: &str) -> Answer {
        let cli = cli(id)?;
        let _installing = self.installing.try_lock().map_err(|_| Problem::Busy)?;
        self.change(app, cli.id, |state| {
            state.problem = None;
            state.work = Some(Work::Uninstalling);
        });
        let names = remove::Names {
            id: cli.id,
            npm: match cli.source {
                Source::Npm(package, _) => Some(package),
                Source::Winget(_) => cli.also_npm,
            },
            winget: match cli.source {
                Source::Npm(..) => None,
                Source::Winget(package) => Some(package),
            },
        };
        let result = remove::all(cli.command, &names, run::path).await;
        self.look_at(app, cli, &run::path()).await;
        self.change(app, cli.id, |state| {
            state.work = None;
            state.problem = result.err();
        });
        result
    }

    /// Asks the programs that can tell how much of the plan is used, unless that was done just now.
    pub async fn read_usage(&self, app: &AppHandle, now: bool) {
        let mut read = self.usage_read.lock().await;
        let age = if now {
            Duration::from_secs(10)
        } else {
            USAGE_AGE
        };
        let due = self.usage_due.swap(false, Ordering::Relaxed);
        if !due && read.is_some_and(|read| read.elapsed() < age) {
            return;
        }
        if !*lock(&self.looked) {
            self.look(app).await;
        }
        let ask = |id: &'static str| async move {
            let file = {
                let states = lock(&self.clis);
                let state = states.get(id)?;
                state
                    .file
                    .clone()
                    .filter(|_| state.signed_in == Some(true))?
            };
            let account = self.accounts.active(id);
            let exe = self.exe(cli(id).ok()?, file);
            let (usage, name) = match id {
                "claude" => (usage::claude(&exe).await?, None),
                "codex" => usage::codex(&exe).await?,
                "copilot" => (usage::copilot(&exe).await?, None),
                _ => (usage::antigravity(&exe).await?, None),
            };
            if self.accounts.active(id) != account {
                return None;
            }
            if name.is_some() {
                self.accounts.name(id, account.as_deref(), name);
            }
            self.change(app, id, |state| state.usage = Some(usage));
            Some(())
        };
        tokio::join!(
            ask("claude"),
            ask("codex"),
            ask("antigravity"),
            ask("copilot")
        );
        *read = Some(Instant::now());
    }

    fn usage(&self) -> Vec<UsageOf> {
        let states = lock(&self.clis);
        let known = CLIS.iter().filter_map(|cli| {
            let state = states.get(cli.id)?;
            let mut usage = state.usage.clone()?;
            usage.plan = usage.plan.or_else(|| state.plan.clone());
            Some(UsageOf {
                id: cli.id,
                name: cli.name,
                usage,
            })
        });
        known.collect()
    }

    /// The APIs are other ones now.
    pub fn changed(&self, app: &AppHandle) {
        let _ = app.emit(EVENT, ());
    }

    fn change_apis<T>(&self, change: impl FnOnce(&mut Vec<Api>) -> T) -> Answer<T> {
        let mut apis = lock(&self.apis);
        let mut new = apis.clone();
        let result = change(&mut new);
        files::save(&self.file, &new).map_err(|_| Problem::Disk)?;
        *apis = new;
        Ok(result)
    }

    /// Connects an API after trying it: a known one by its id, or one with an address of the user's own.
    pub async fn connect(&self, preset: Option<&str>, name: &str, url: &str, key: &str) -> Answer {
        let key = key.trim();
        let (id, name, url) = match preset {
            Some(id) => {
                let preset = api::presets().iter().find(|preset| preset.id == id);
                let preset = preset.ok_or(Problem::BadAddress)?;
                if preset.key_page.is_some() && key.is_empty() {
                    return Err(Problem::BadKey);
                }
                (preset.id.clone(), preset.name.clone(), preset.url.clone())
            }
            None => {
                let url = api::address(url)?;
                let name = name.trim();
                let host = url.split('/').nth(2).unwrap_or_default();
                let name = if name.is_empty() { host } else { name };
                (
                    api::new_id(name, &lock(&self.apis)),
                    name.chars().take(40).collect(),
                    url,
                )
            }
        };
        let models = api::check(&self.http, &url, key).await?;
        api::keep_key(&id, key)?;
        lock(&self.answers).insert(id.clone(), Ok(models));
        self.change_apis(|apis| match apis.iter_mut().find(|api| api.id == id) {
            Some(api) => api.url = url,
            None => apis.push(Api {
                id,
                name,
                url,
                model: None,
            }),
        })
    }

    pub fn choose_model(&self, id: &str, model: &str) -> Answer {
        let model = Some(model.trim().to_string()).filter(|model| !model.is_empty());
        self.change_apis(|apis| {
            if let Some(api) = apis.iter_mut().find(|api| api.id == id) {
                api.model = model;
            }
        })
    }

    /// Puts an API first: programs that do not ask for one get it.
    pub fn prefer(&self, id: &str) -> Answer {
        self.change_apis(|apis| {
            if let Some(at) = apis.iter().position(|api| api.id == id) {
                apis[..=at].rotate_right(1);
            }
        })
    }

    pub fn disconnect(&self, id: &str) -> Answer {
        api::forget_key(id)?;
        self.change_apis(|apis| apis.retain(|api| api.id != id))
    }

    /// Which API and model a program means by `openrouter/meta/llama`, `openrouter`, or nothing at all.
    fn route(&self, asked: &str) -> Option<(Api, String)> {
        let apis = lock(&self.apis);
        let (id, model) = asked.split_once('/').unwrap_or((asked, ""));
        let api = match asked {
            "" | "default" => apis.first(),
            _ => apis.iter().find(|api| api.id == id),
        }?;
        let model = if model.is_empty() {
            api.model.clone()?
        } else {
            model.to_string()
        };
        Some((api.clone(), model))
    }
}

/// A program that can answer a chat.
pub struct Speaker {
    pub id: &'static str,
    pub name: &'static str,
    pub exe: Exe,
}

impl Providers {
    /// The programs that can answer now: they are here, and not known to be signed out.
    fn speakers(&self) -> Vec<Speaker> {
        let states = lock(&self.clis);
        (CLIS.iter().filter(|cli| talk::can(cli.id)))
            .filter_map(|cli| {
                let state = states.get(cli.id)?;
                (state.signed_in != Some(false)).then_some(())?;
                Some(Speaker {
                    id: cli.id,
                    name: cli.name,
                    exe: self.exe(cli, state.file.clone()?),
                })
            })
            .collect()
    }

    /// The program and the model for what another program asked for, when that is no API: `claude`,
    /// `claude/haiku`, or `default` while no API is connected.
    fn speaker(&self, asked: &str) -> Option<(Speaker, Option<String>)> {
        let (id, model) = asked.split_once('/').unwrap_or((asked, ""));
        let any = matches!(asked, "" | "default");
        let speaker = (self.speakers().into_iter()).find(|speaker| any || speaker.id == id)?;
        let model = Some(model).filter(|model| !model.is_empty());
        (model.is_none_or(talk::is_model)).then(|| (speaker, model.map(Into::into)))
    }

    /// Every program's own choice of model, and then the others it has: (id, name).
    async fn spoken_models(&self) -> Vec<(String, String)> {
        let mut all = Vec::new();
        for speaker in self.speakers() {
            all.push((speaker.id.to_string(), speaker.name.to_string()));
            let mut add = |id: &str, name: &str| {
                all.push((
                    format!("{}/{id}", speaker.id),
                    format!("{} {name}", speaker.name),
                ))
            };
            for (id, name) in talk::models(speaker.id) {
                add(id, name);
            }
            if speaker.id == "antigravity" {
                let mut listed = self.listed.lock().await;
                if listed.is_empty()
                    && let Some(said) = run::output(&speaker.exe, &["models"], ASK).await
                {
                    *listed = talk::listed_models(&said.out);
                }
                for (id, name) in listed.iter() {
                    add(id, name);
                }
            }
        }
        all
    }
}

/// What a program says about its account. Only its own answer or its own files count.
#[derive(Debug, Default, PartialEq, Eq)]
struct Account {
    signed_in: Option<bool>,
    plan: Option<String>,
    name: Option<String>,
}

impl From<Option<bool>> for Account {
    fn from(signed_in: Option<bool>) -> Self {
        Self {
            signed_in,
            ..Self::default()
        }
    }
}

/// `home` is the folder of an added account.
async fn signed_in(id: &str, exe: &Exe, home: Option<&Path>) -> Account {
    match id {
        "claude" => match run::output(exe, &["auth", "status", "--json"], ASK).await {
            Some(said) => claude_account(&said.out),
            None => Account::default(),
        },
        "codex" => {
            let said = run::output(exe, &["login", "status"], ASK).await;
            said.map(|said| said.ok && (said.out + &said.err).contains("Logged in"))
                .into()
        }
        "antigravity" => match run::output(exe, &["login", "--status"], ASK).await {
            Some(said) => Account {
                signed_in: Some(said.ok),
                name: antigravity_name(&(said.out + &said.err)),
                plan: None,
            },
            None => Account::default(),
        },
        "copilot" => std::env::home_dir()
            .and_then(|home| json_in(&home.join(r".copilot\config.json")))
            .map(|config| copilot_account(&config))
            .unwrap_or_default(),
        "gemini" => match home {
            Some(home) => gemini_account(home, || kept_in_file(home)).into(),
            None => std::env::home_dir()
                .and_then(|home| gemini_account(&home, gemini_has_key))
                .into(),
        },
        "opencode" => has_entries(r".local\share\opencode\auth.json").into(),
        _ => Account::default(),
    }
}

fn claude_account(json: &str) -> Account {
    let said: serde_json::Value = serde_json::from_str(json.trim()).unwrap_or_default();
    let text = |name: &str| said[name].as_str().map(String::from);
    Account {
        signed_in: said["loggedIn"].as_bool(),
        plan: text("subscriptionType"),
        name: text("email"),
    }
}

/// `Signed in as me@example.com`
fn antigravity_name(said: &str) -> Option<String> {
    let name = said.split("Signed in as ").nth(1)?;
    name.split_whitespace().next().map(String::from)
}

/// Copilot CLI has no command that tells. That nobody is written down proves nothing: it also takes a token from
/// the environment.
fn copilot_account(config: &serde_json::Value) -> Account {
    let users = ["loggedInUsers", "logged_in_users"].map(|name| &config[name]);
    let Some(users) =
        (users.iter()).find_map(|users| users.as_array().filter(|all| !all.is_empty()))
    else {
        return Account::default();
    };
    let last = &config["lastLoggedInUser"]["login"];
    Account {
        signed_in: Some(true),
        name: (last.as_str().or(users[0]["login"].as_str())).map(String::from),
        plan: None,
    }
}

/// Gemini CLI has no command that tells. It writes down the way to sign in before the user went through with
/// it, so what that way needs must be there too.
fn gemini_account(home: &Path, has_key: impl FnOnce() -> bool) -> Option<bool> {
    let folder = home.join(".gemini");
    let settings = json_in(&folder.join("settings.json"))?;
    let complete = match settings["security"]["auth"]["selectedType"].as_str()? {
        "gemini-api-key" => {
            has_key()
                || [&folder, home]
                    .iter()
                    .any(|at| key_in_file(&at.join(".env")))
        }
        "oauth-personal" => folder.join("oauth_creds.json").is_file(),
        // The others can only be chosen once they are set up.
        way => !way.is_empty(),
    };
    complete.then_some(true)
}

fn key_in_file(file: &Path) -> bool {
    std::fs::read_to_string(file).is_ok_and(|text| {
        text.lines()
            .filter_map(|line| line.trim_start().split_once('='))
            .any(|(name, value)| {
                name.trim().trim_start_matches("export ").trim() == GEMINI_KEY
                    && !value.trim().trim_matches(['"', '\'']).is_empty()
            })
    })
}

/// Whether Gemini CLI keeps an API key in Windows' Credential Manager, or gets one from the environment.
fn gemini_has_key() -> bool {
    std::env::var(GEMINI_KEY).is_ok_and(|key| !key.is_empty()) || api::is_kept(GEMINI_KEPT)
}

/// Whether Gemini CLI, told to use no Credential Manager, has a key in this account's folder.
fn kept_in_file(home: &Path) -> bool {
    let kept = std::fs::read(home.join(r".gemini\gemini-credentials.json")).unwrap_or_default();
    !kept.is_empty()
}

/// What Gemini CLI does when its user signs out in it.
fn forget_gemini() -> Answer {
    api::forget_kept(GEMINI_KEPT).map_err(|_| Problem::SignOutFailed)?;
    let home = std::env::home_dir().ok_or(Problem::SignOutFailed)?;
    match std::fs::remove_file(home.join(r".gemini\oauth_creds.json")) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(Problem::SignOutFailed),
        _ => Ok(()),
    }
}

/// Some(true) when the JSON file in the user's folder has something in it.
/// Its absence proves nothing: these programs also take keys from elsewhere.
fn has_entries(file: &str) -> Option<bool> {
    let json = json_in(&std::env::home_dir()?.join(file))?;
    (!json.as_object()?.is_empty()).then_some(true)
}

/// The settings of these programs are JSON with comments, some of which they write themselves.
fn json_in(file: &Path) -> Option<serde_json::Value> {
    let text = std::fs::read_to_string(file).ok()?;
    serde_json::from_str(&without_comments(text.trim_start_matches('\u{feff}'))).ok()
}

fn without_comments(text: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut rest = text;
    let mut in_string = false;
    while let Some(next) = rest.chars().next() {
        let length = if in_string && next == '\\' {
            // What is escaped does not end the string.
            1 + rest[1..].chars().next().map_or(0, char::len_utf8)
        } else if !in_string && rest.starts_with("//") {
            rest = &rest[rest.find('\n').unwrap_or(rest.len())..];
            continue;
        } else if !in_string && rest.starts_with("/*") {
            rest = rest[2..].split_once("*/").map_or("", |(_, after)| after);
            continue;
        } else {
            in_string ^= next == '"';
            next.len_utf8()
        };
        kept.push_str(&rest[..length]);
        rest = &rest[length..];
    }
    kept
}

async fn winget(package: &str) -> Answer {
    let winget = run::find("winget", &run::path()).ok_or(Problem::NoWinget)?;
    let args = [
        "install",
        "--id",
        package,
        "--exact",
        "--source",
        "winget",
        "--silent",
        "--accept-package-agreements",
        "--accept-source-agreements",
        "--disable-interactivity",
    ];
    let done = run::output(&winget.into(), &args, INSTALL).await;
    done.filter(|done| done.ok)
        .map(drop)
        .ok_or(Problem::InstallFailed)
}

async fn has_node(oldest: u32) -> bool {
    let Some(node) = run::find("node", &run::path()) else {
        return false;
    };
    let said = run::output(&node.into(), &["--version"], ASK).await;
    let major = said.and_then(|said| {
        run::version(&said.out)?
            .split('.')
            .next()?
            .parse::<u32>()
            .ok()
    });
    major.is_some_and(|major| major >= oldest)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn with(apis: &[(&str, &str, Option<&str>)], folder: &Path) -> Providers {
        let providers = Providers::new(folder).unwrap();
        *lock(&providers.apis) = apis
            .iter()
            .map(|(id, url, model)| Api {
                id: (*id).into(),
                name: (*id).into(),
                url: (*url).into(),
                model: model.map(Into::into),
            })
            .collect();
        providers
    }

    #[test]
    fn a_program_gets_the_provider_and_model_it_asks_for() {
        let dir = tempfile::tempdir().unwrap();
        let providers = with(&[("a", "u", Some("small")), ("b", "u", None)], dir.path());
        let route = |asked: &str| providers.route(asked).map(|(api, model)| (api.id, model));
        assert_eq!(route(""), Some(("a".into(), "small".into())));
        assert_eq!(route("default"), Some(("a".into(), "small".into())));
        assert_eq!(
            route("b/meta/llama"),
            Some(("b".into(), "meta/llama".into()))
        );
        assert_eq!(route("b"), None);
        assert_eq!(route("c/x"), None);
        providers.prefer("b").unwrap();
        providers.choose_model("b", " big ").unwrap();
        assert_eq!(route(""), Some(("b".into(), "big".into())));
        // Kept for the next start.
        let again = Providers::new(dir.path()).unwrap();
        assert_eq!(again.route("").map(|(_, model)| model), Some("big".into()));
        providers.disconnect("b").unwrap();
        assert_eq!(route(""), Some(("a".into(), "small".into())));
    }

    #[test]
    fn claude_code_says_who_is_signed_in() {
        let said = r#"{"loggedIn":true,"email":"x","subscriptionType":"pro"}"#;
        let account = Account {
            signed_in: Some(true),
            plan: Some("pro".into()),
            name: Some("x".into()),
        };
        assert_eq!(claude_account(said), account);
        assert_eq!(claude_account(r#"{"loggedIn":false}"#), Some(false).into());
        assert_eq!(claude_account("unknown command"), None.into());
    }

    #[test]
    fn antigravity_says_who_is_signed_in() {
        let said = "Signed in as me@example.com (personal)\n";
        assert_eq!(antigravity_name(said), Some("me@example.com".into()));
        assert_eq!(antigravity_name("Not signed in"), None);
    }

    /// As Copilot CLI 1.0 writes it, with its comments on top.
    #[test]
    fn copilot_says_who_is_signed_in() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("config.json");
        let account = |text: &str| {
            std::fs::write(&file, text).unwrap();
            json_in(&file).map(|config| copilot_account(&config))
        };
        let said = r#"// User settings belong in settings.json.
// This file is managed automatically.
{
  "loggedInUsers": [{ "host": "https://github.com", "login": "me", "kind": "oauth" }],
  "lastLoggedInUser": { "host": "https://github.com", "login": "me" }
}"#;
        let me = Account {
            signed_in: Some(true),
            plan: None,
            name: Some("me".into()),
        };
        assert_eq!(account(said), Some(me));
        let nobody = "// managed\n{\"loggedInUsers\": []}";
        assert_eq!(account(nobody), Some(None.into()));
        assert_eq!(account("half a fi"), None);
    }

    #[test]
    fn comments_are_left_out_but_not_what_looks_like_one() {
        let text = r#"{ /* a "b" */ "url": "https://x/*y*/", "q": "\"//", // end
            "ไทย": 1 } // over"#;
        let read: serde_json::Value = serde_json::from_str(&without_comments(text)).unwrap();
        let meant = serde_json::json!({ "url": "https://x/*y*/", "q": "\"//", "ไทย": 1 });
        assert_eq!(read, meant);
        assert_eq!(without_comments("1 /* open"), "1 ");
    }

    #[test]
    fn gemini_is_signed_in_once_its_way_in_is_complete() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join(".gemini");
        let account = |key: bool| gemini_account(dir.path(), || key);
        assert_eq!(account(true), None, "never opened");
        std::fs::create_dir(&folder).unwrap();
        let choose = |way: &str| {
            let settings = format!(r#"{{"security":{{"auth":{{"selectedType":"{way}"}}}}}}"#);
            std::fs::write(folder.join("settings.json"), settings).unwrap();
        };
        std::fs::write(folder.join("settings.json"), "{}").unwrap();
        assert_eq!(account(true), None, "nothing chosen");

        choose("gemini-api-key");
        assert_eq!(account(true), Some(true));
        assert_eq!(account(false), None, "chosen, but no key was given");
        std::fs::write(folder.join(".env"), "# mine\nGEMINI_API_KEY=\n").unwrap();
        assert_eq!(account(false), None);
        std::fs::write(folder.join(".env"), "# mine\nGEMINI_API_KEY=\"k\"\n").unwrap();
        assert_eq!(account(false), Some(true));

        choose("oauth-personal");
        assert_eq!(account(true), None, "the browser was closed");
        std::fs::write(folder.join("oauth_creds.json"), r#"{"refresh_token":"x"}"#).unwrap();
        assert_eq!(account(false), Some(true));

        // Gemini lets these be chosen only when they are set up.
        choose("vertex-ai");
        assert_eq!(account(false), Some(true));
    }

    /// Asks the real programs, and only whether someone is signed in: nothing is spent or changed.
    #[tokio::test]
    #[ignore = "needs the programs on this PC"]
    async fn an_added_account_is_apart_from_the_programs_own() {
        let dir = tempfile::tempdir().unwrap();
        let providers = with(&[], dir.path());
        for id in ["claude", "codex", "gemini", "antigravity"] {
            let cli = cli(id).unwrap();
            let Ok(own) = providers.found(cli) else {
                println!("{id} is not here");
                continue;
            };
            let before = signed_in(id, &own, None).await;
            providers.accounts.add(id).unwrap();
            let home = providers.accounts.home(id);
            let added = signed_in(id, &providers.found(cli).unwrap(), home.as_deref()).await;
            println!(
                "{id}: own {:?}, added {:?}",
                before.signed_in, added.signed_in
            );
            assert_ne!(added.signed_in, Some(true), "{id}");
            assert_eq!(signed_in(id, &own, None).await, before, "{id}");
            providers
                .accounts
                .remove(id, &providers.accounts.active(id).unwrap())
                .unwrap();
        }
    }

    #[tokio::test]
    async fn an_api_without_its_key_is_not_even_asked() {
        let dir = tempfile::tempdir().unwrap();
        let providers = with(&[], dir.path());
        assert_eq!(
            providers.connect(Some("openai"), "", "", " ").await,
            Err(Problem::BadKey)
        );
        assert_eq!(
            providers
                .connect(None, "x", "http://example.com", "k")
                .await,
            Err(Problem::BadAddress)
        );
    }
}
