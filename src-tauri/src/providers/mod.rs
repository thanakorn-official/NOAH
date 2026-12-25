//! The AI providers the user connected once for all programs: command line programs that sign in to an
//! account, and APIs with a key. The other programs reach them through `service`.

pub mod api;
mod run;
pub mod service;
mod talk;
mod usage;

use crate::{Answer, Problem};
use api::{Api, Preset};
use noah_kit::files;
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use usage::Usage;

/// Tells the window to read the providers again.
pub const EVENT: &str = "noah://providers";
const ASK: Duration = Duration::from_secs(20);
const GEMINI_KEY: &str = "GEMINI_API_KEY";
const INSTALL: Duration = Duration::from_secs(20 * 60);
/// Usage moves slowly, and asking starts a program each time.
const USAGE_AGE: Duration = Duration::from_secs(5 * 60);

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
}

static CLIS: [Cli; 8] = [
    Cli {
        id: "claude",
        name: "Claude Code",
        maker: "Anthropic",
        command: "claude",
        source: Source::Winget("Anthropic.ClaudeCode"),
        sign_in: Some(&["auth", "login"]),
    },
    Cli {
        id: "codex",
        name: "Codex",
        maker: "OpenAI",
        command: "codex",
        source: Source::Winget("OpenAI.Codex"),
        sign_in: Some(&["login"]),
    },
    Cli {
        id: "gemini",
        name: "Gemini CLI",
        maker: "Google",
        command: "gemini",
        source: Source::Npm("@google/gemini-cli", 20),
        sign_in: Some(&[]),
    },
    Cli {
        id: "copilot",
        name: "GitHub Copilot CLI",
        maker: "GitHub",
        command: "copilot",
        source: Source::Winget("GitHub.Copilot"),
        sign_in: Some(&["login"]),
    },
    Cli {
        id: "antigravity",
        name: "Antigravity CLI",
        maker: "Google",
        command: "agy",
        source: Source::Winget("Google.AntigravityCLI"),
        sign_in: Some(&["login"]),
    },
    Cli {
        id: "opencode",
        name: "OpenCode",
        maker: "Anomaly",
        command: "opencode",
        source: Source::Winget("Anomaly.OpenCode"),
        sign_in: Some(&["auth", "login"]),
    },
    Cli {
        id: "qwen",
        name: "Qwen Code",
        maker: "Alibaba",
        command: "qwen",
        source: Source::Npm("@qwen-code/qwen-code", 22),
        sign_in: Some(&["auth"]),
    },
    Cli {
        id: "ollama",
        name: "Ollama",
        maker: "Ollama",
        command: "ollama",
        source: Source::Winget("Ollama.Ollama"),
        sign_in: None,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Work {
    InstallingNode,
    Installing,
}

#[derive(Clone, Default)]
struct CliState {
    file: Option<PathBuf>,
    version: Option<String>,
    /// None when the program has no way to tell.
    signed_in: Option<bool>,
    plan: Option<String>,
    usage: Option<Usage>,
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
    looked: Mutex<bool>,
    looking: tokio::sync::Mutex<()>,
    installing: tokio::sync::Mutex<()>,
    usage_read: tokio::sync::Mutex<Option<Instant>>,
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
            looked: Mutex::default(),
            looking: tokio::sync::Mutex::default(),
            installing: tokio::sync::Mutex::default(),
            usage_read: tokio::sync::Mutex::default(),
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
        let mut found = CliState {
            file: file.clone(),
            ..CliState::default()
        };
        if let Some(file) = &file {
            let (version, (signed_in, plan)) = tokio::join!(
                run::output(file, &["--version"], ASK),
                signed_in(cli.id, file)
            );
            found.version = version.and_then(|said| run::version(&said.out));
            found.signed_in = signed_in;
            found.plan = plan;
        }
        self.change(app, cli.id, |state| {
            found.work = state.work;
            found.problem = state.problem.filter(|_| found.file.is_none());
            found.usage = state.usage.take().filter(|_| found.signed_in == Some(true));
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
        let done = run::output(&npm, &["install", "--global", package], INSTALL).await;
        done.filter(|done| done.ok)
            .map(drop)
            .ok_or(Problem::InstallFailed)
    }

    pub fn sign_in(&self, id: &str) -> Answer {
        let cli = cli(id)?;
        let args = cli.sign_in.ok_or(Problem::OpenFailed)?;
        let file = run::find(cli.command, &run::path()).ok_or(Problem::NotInstalled)?;
        run::in_console(&file, args).map_err(|_| Problem::OpenFailed)
    }

    /// Asks the programs that can tell how much of the plan is used, unless that was done just now.
    pub async fn read_usage(&self, app: &AppHandle, now: bool) {
        let mut read = self.usage_read.lock().await;
        let age = if now {
            Duration::from_secs(10)
        } else {
            USAGE_AGE
        };
        if read.is_some_and(|read| read.elapsed() < age) {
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
            let usage = match id {
                "claude" => usage::claude(&file).await,
                "codex" => usage::codex(&file).await,
                _ => usage::antigravity(&file).await,
            }?;
            self.change(app, id, |state| state.usage = Some(usage));
            Some(())
        };
        tokio::join!(ask("claude"), ask("codex"), ask("antigravity"));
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
    pub exe: PathBuf,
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
                    exe: state.file.clone()?,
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

/// Whether a program has an account signed in, and its plan. Only its own answer or its own files count.
async fn signed_in(id: &str, file: &Path) -> (Option<bool>, Option<String>) {
    match id {
        "claude" => match run::output(file, &["auth", "status", "--json"], ASK).await {
            Some(said) => claude_account(&said.out),
            None => (None, None),
        },
        "codex" => {
            let said = run::output(file, &["login", "status"], ASK).await;
            (
                said.map(|said| said.ok && (said.out + &said.err).contains("Logged in")),
                None,
            )
        }
        "antigravity" => {
            let said = run::output(file, &["login", "--status"], ASK).await;
            (said.map(|said| said.ok), None)
        }
        "copilot" => (
            has_entries(
                r".copilot\config.json",
                &["loggedInUsers", "logged_in_users"],
            ),
            None,
        ),
        "gemini" => {
            let account =
                std::env::home_dir().and_then(|home| gemini_account(&home, gemini_has_key));
            (account, None)
        }
        "opencode" => (has_entries(r".local\share\opencode\auth.json", &[]), None),
        _ => (None, None),
    }
}

fn claude_account(json: &str) -> (Option<bool>, Option<String>) {
    let said: serde_json::Value = serde_json::from_str(json.trim()).unwrap_or_default();
    (
        said["loggedIn"].as_bool(),
        said["subscriptionType"].as_str().map(String::from),
    )
}

/// Gemini CLI has no command that tells. It writes down the way to sign in before the user went through with
/// it, so what that way needs must be there too.
fn gemini_account(home: &Path, has_key: impl FnOnce() -> bool) -> Option<bool> {
    let folder = home.join(".gemini");
    let settings = std::fs::read(folder.join("settings.json")).ok()?;
    let settings: serde_json::Value = serde_json::from_slice(&settings).ok()?;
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
    std::env::var(GEMINI_KEY).is_ok_and(|key| !key.is_empty())
        || api::is_kept("gemini-cli-api-key/default-api-key")
}

/// Some(true) when the JSON file in the user's folder has something in it, or under one of the names.
/// Its absence proves nothing: these programs also take keys from elsewhere.
fn has_entries(file: &str, names: &[&str]) -> Option<bool> {
    let text = std::fs::read(std::env::home_dir()?.join(file)).ok()?;
    let json: serde_json::Value = serde_json::from_slice(&text).ok()?;
    let filled = |value: &serde_json::Value| {
        value.as_object().is_some_and(|map| !map.is_empty())
            || value.as_array().is_some_and(|list| !list.is_empty())
    };
    let found = if names.is_empty() {
        filled(&json)
    } else {
        names.iter().any(|name| filled(&json[*name]))
    };
    found.then_some(true)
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
    let done = run::output(&winget, &args, INSTALL).await;
    done.filter(|done| done.ok)
        .map(drop)
        .ok_or(Problem::InstallFailed)
}

async fn has_node(oldest: u32) -> bool {
    let Some(node) = run::find("node", &run::path()) else {
        return false;
    };
    let said = run::output(&node, &["--version"], ASK).await;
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
        assert_eq!(claude_account(said), (Some(true), Some("pro".into())));
        assert_eq!(claude_account(r#"{"loggedIn":false}"#), (Some(false), None));
        assert_eq!(claude_account("unknown command"), (None, None));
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
