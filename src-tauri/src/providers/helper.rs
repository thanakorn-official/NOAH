//! Gives a command line AI NOAH's tools, with the program's own command for it, in every account NOAH knows.
//! Nothing else in its settings is touched; whether the tools are there is seen by the name of NOAH's program.
use super::accounts::View as Account;
use super::run::{self, Env, Exe};
use super::{CLIS, Cli, Providers, cli};
use crate::{Answer, Problem};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// What the tools are called in the settings of a program. Nobody else would take this name.
const NAME: &str = "noah-files";
const MARK: &str = "noah-mcp.exe";
const LONGEST: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Has {
    All,
    /// Only some of its accounts.
    Some,
    None,
}

#[derive(Serialize)]
pub struct View {
    id: &'static str,
    name: &'static str,
    has: Has,
}

/// Ollama itself has no tools; a chat gives them to its models.
fn takes(id: &str) -> bool {
    id != "ollama"
}

fn add(id: &str, program: &str) -> Vec<String> {
    let args: &[&str] = match id {
        "claude" => &[
            "mcp",
            "add",
            "--transport",
            "stdio",
            "--scope",
            "user",
            NAME,
            "--",
            program,
            id,
        ],
        "gemini" | "qwen" => &["mcp", "add", "--scope", "user", NAME, program, id],
        "opencode" => &["mcp", "add", NAME, "--global", "--", program, id],
        _ => &["mcp", "add", NAME, "--", program, id],
    };
    args.iter().map(ToString::to_string).collect()
}

/// None for a program that has no command for it.
fn remove(id: &str) -> Option<Vec<&'static str>> {
    match id {
        "claude" | "gemini" | "qwen" => Some(vec!["mcp", "remove", "--scope", "user", NAME]),
        "opencode" => None,
        _ => Some(vec!["mcp", "remove", NAME]),
    }
}

/// Where a program keeps its tools, for an account's folder or for the program's own account.
fn files(id: &str, account: Option<&Path>, user: &Path) -> Vec<PathBuf> {
    let var = |name: &str| {
        std::env::var_os(name)
            .filter(|_| account.is_none())
            .map(PathBuf::from)
    };
    let home = account.unwrap_or(user);
    let one = match id {
        "claude" => var("CLAUDE_CONFIG_DIR")
            .unwrap_or(home.into())
            .join(".claude.json"),
        "codex" => match account {
            Some(folder) => folder.join("config.toml"),
            None => var("CODEX_HOME")
                .unwrap_or(home.join(".codex"))
                .join("config.toml"),
        },
        "gemini" => var("GEMINI_CLI_HOME")
            .unwrap_or(home.into())
            .join(r".gemini\settings.json"),
        "antigravity" => home.join(r".gemini\config\mcp_config.json"),
        "copilot" => var("COPILOT_HOME")
            .unwrap_or(home.join(".copilot"))
            .join("mcp-config.json"),
        "qwen" => home.join(r".qwen\settings.json"),
        "opencode" => {
            let folder = var("XDG_CONFIG_HOME")
                .unwrap_or(home.join(".config"))
                .join("opencode");
            return ["opencode.jsonc", "opencode.json", "config.json"]
                .map(|name| folder.join(name))
                .into();
        }
        _ => return Vec::new(),
    };
    vec![one]
}

fn has(files: &[PathBuf]) -> bool {
    files
        .iter()
        .any(|file| std::fs::read_to_string(file).is_ok_and(|text| text.contains(MARK)))
}

/// Every account of a program: its folder, if it has one, and what makes the program use it.
struct Home {
    folder: Option<PathBuf>,
    env: Env,
}

impl Providers {
    fn homes(&self, cli: &Cli) -> Vec<Home> {
        let mut homes = vec![Home {
            folder: None,
            env: Env::new(),
        }];
        homes.extend(
            self.accounts
                .view(cli.id)
                .iter()
                .filter_map(Account::id)
                .map(|id| Home {
                    folder: Some(self.accounts.folder(cli.id, id)),
                    env: self.accounts.env_of(cli.id, id),
                }),
        );
        homes
    }

    fn helper_in(&self, cli: &Cli, user: &Path) -> Has {
        let homes = self.homes(cli);
        let with = |home: &&Home| has(&files(cli.id, home.folder.as_deref(), user));
        match homes.iter().filter(with).count() {
            0 => Has::None,
            all if all == homes.len() => Has::All,
            _ => Has::Some,
        }
    }

    /// The programs on this PC that can have the tools.
    pub fn helpers(&self) -> Vec<View> {
        let user = std::env::home_dir().unwrap_or_default();
        let here = super::lock(&self.clis);
        let here = |cli: &&Cli| {
            takes(cli.id) && here.get(cli.id).is_some_and(|state| state.file.is_some())
        };
        (CLIS.iter().filter(here))
            .map(|cli| View {
                id: cli.id,
                name: cli.name,
                has: self.helper_in(cli, &user),
            })
            .collect()
    }

    /// `program` is what the AI starts; none takes it away.
    pub async fn set_helper(&self, id: &str, program: Option<&Path>) -> Answer {
        let cli = cli(id)?;
        let file = run::find(cli.command, &run::path()).ok_or(Problem::NotInstalled)?;
        let user = std::env::home_dir().ok_or(Problem::HelperFailed)?;
        let _one = self.installing.try_lock().map_err(|_| Problem::Busy)?;
        self.set_in_all(cli, &file, &user, program).await
    }

    async fn set_in_all(
        &self,
        cli: &Cli,
        file: &Path,
        user: &Path,
        program: Option<&Path>,
    ) -> Answer {
        if !takes(cli.id) {
            return Err(Problem::HelperFailed);
        }
        for home in self.homes(cli) {
            let kept = files(cli.id, home.folder.as_deref(), user);
            let exe = Exe {
                file: file.into(),
                env: home.env,
            };
            // An older one is taken away first: some programs do not write over it.
            if has(&kept) {
                match remove(cli.id) {
                    Some(args) => drop(run::output(&exe, &args, LONGEST).await),
                    None => cut_from(&kept)?,
                }
                if has(&kept) {
                    return Err(Problem::HelperFailed);
                }
            }
            let Some(program) = program else { continue };
            let args = add(cli.id, program.to_str().ok_or(Problem::HelperFailed)?);
            let args: Vec<_> = args.iter().map(String::as_str).collect();
            let done = run::output(&exe, &args, LONGEST).await;
            if !done.is_some_and(|done| done.ok) || !has(&kept) {
                return Err(Problem::HelperFailed);
            }
        }
        Ok(())
    }
}

fn cut_from(files: &[PathBuf]) -> Answer {
    for file in files {
        let Ok(text) = std::fs::read_to_string(file) else {
            continue;
        };
        if let Some(rest) = cut(&text) {
            let new = file.with_extension("noah-new");
            let written = std::fs::write(&new, rest).and_then(|()| std::fs::rename(&new, file));
            written.map_err(|_| Problem::Disk)?;
        }
    }
    Ok(())
}

/// JSON that may have comments, one piece at a time. Whatever is not understood ends it.
struct Walk<'t> {
    text: &'t str,
    at: usize,
}

impl Walk<'_> {
    fn rest(&self) -> &str {
        &self.text[self.at..]
    }

    fn skip(&mut self) {
        loop {
            self.at += self.rest().len() - self.rest().trim_start().len();
            if self.rest().starts_with("//") {
                self.at += self.rest().find('\n').unwrap_or(self.rest().len());
            } else if self.rest().starts_with("/*") {
                self.at += self
                    .rest()
                    .find("*/")
                    .map_or(self.rest().len(), |end| end + 2);
            } else {
                return;
            }
        }
    }

    fn take(&mut self, sign: char) -> Option<()> {
        self.skip();
        self.rest()
            .starts_with(sign)
            .then(|| self.at += sign.len_utf8())
    }

    fn string(&mut self) -> Option<String> {
        self.take('"')?;
        let start = self.at - 1;
        let mut escaped = false;
        let end = self.rest().char_indices().find(|(_, letter)| {
            let end = !escaped && *letter == '"';
            escaped = !escaped && *letter == '\\';
            end
        })?;
        self.at += end.0 + 1;
        serde_json::from_str(&self.text[start..self.at]).ok()
    }

    /// Passes over a value. Looks for `path` in it, and gives the place of that member.
    fn value(&mut self, path: Option<&[&str]>) -> Option<Option<(usize, usize)>> {
        self.skip();
        match self.rest().chars().next()? {
            '"' => self.string().map(|_| None),
            open @ ('{' | '[') => {
                self.at += 1;
                let close = if open == '{' { '}' } else { ']' };
                let mut found = None;
                loop {
                    if self.take(close).is_some() {
                        return Some(found);
                    }
                    let start = self.at;
                    let mut below = None;
                    let mut wanted = false;
                    if open == '{' {
                        let name = self.string()?;
                        self.take(':')?;
                        if let Some([first, rest @ ..]) = path
                            && *first == name
                        {
                            wanted = rest.is_empty();
                            below = Some(rest).filter(|rest| !rest.is_empty());
                        }
                    }
                    let inner = self.value(below)?;
                    found = found.or(inner).or(wanted.then_some((start, self.at)));
                    self.skip();
                    if !self.rest().starts_with(close) {
                        self.take(',')?;
                    }
                }
            }
            _ => {
                let end = self
                    .rest()
                    .find([',', '}', ']', ' ', '\r', '\n', '\t', '/'])?;
                self.at += end;
                (end > 0).then_some(None)
            }
        }
    }
}

/// The settings of OpenCode without NOAH's tools, everything else as it was. None when they are not in it.
fn cut(text: &str) -> Option<String> {
    let find = |path: &[&str]| Walk { text, at: 0 }.value(Some(path)).flatten();
    let (mut start, mut end) = find(&["mcp", "servers", NAME]).or_else(|| find(&["mcp", NAME]))?;
    if !text[start..end].contains(MARK) {
        return None;
    }
    // One comma goes with it: the one after, or else the one before.
    let after = text[end..].trim_start();
    if after.starts_with(',') {
        end = text.len() - after.len() + 1;
    } else if let Some(before) = text[..start].trim_end().strip_suffix(',') {
        start = before.len();
    }
    // And the line it stood on, when nothing else does.
    let line = text[..start].trim_end_matches([' ', '\t']);
    if text[end..].starts_with(['\r', '\n']) && line.ends_with('\n') {
        start = line.trim_end_matches(['\r', '\n']).len();
    }
    Some([&text[..start], &text[end..]].concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A program that writes down how it was called, and keeps the tools like a real one: `add` refuses when
    /// they are there already.
    fn fake(folder: &Path, command: &str, kept: &str) -> PathBuf {
        let file = folder.join(format!("{command}.cmd"));
        let text = format!(
            "@echo off\r\n\
             set \"home=%CODEX_HOME%\"\r\nif \"%home%\"==\"\" set \"home=%CLAUDE_CONFIG_DIR%\"\r\n\
             if \"%home%\"==\"\" set \"home={}\"\r\n\
             if not exist \"%home%\" mkdir \"%home%\"\r\n\
             >>\"{}\" echo %*\r\n\
             if \"%2\"==\"remove\" (del \"%home%\\{kept}\" & exit /b 0)\r\n\
             if exist \"%home%\\{kept}\" exit /b 1\r\n\
             >\"%home%\\{kept}\" echo %*\r\n",
            folder.join("own").display(),
            folder.join("calls.txt").display(),
        );
        std::fs::write(&file, text).unwrap();
        file
    }

    #[tokio::test]
    async fn every_account_gets_the_tools_and_loses_them_again() {
        let dir = tempfile::tempdir().unwrap();
        let providers = Providers::new(&dir.path().join("data")).unwrap();
        providers.accounts.add("codex").unwrap();
        let codex = cli("codex").unwrap();
        let file = fake(dir.path(), "codex", "config.toml");
        // Its own account is in `.codex` of a user folder that is only here.
        let user = dir.path().join("user");
        std::fs::create_dir(&user).unwrap();
        std::fs::rename(&file, user.join("codex.cmd")).unwrap();
        let text = std::fs::read_to_string(user.join("codex.cmd")).unwrap();
        let own = dir.path().join("own").display().to_string();
        let text = text.replace(&own, &user.join(".codex").display().to_string());
        std::fs::write(user.join("codex.cmd"), text).unwrap();
        let file = user.join("codex.cmd");
        if std::env::var_os("CODEX_HOME").is_some() {
            return;
        }

        let program = dir.path().join("a b").join(MARK);
        for _ in 0..2 {
            providers
                .set_in_all(codex, &file, &user, Some(&program))
                .await
                .unwrap();
            assert_eq!(providers.helper_in(codex, &user), Has::All);
        }
        let calls = std::fs::read_to_string(dir.path().join("calls.txt")).unwrap();
        let first = calls.lines().next().unwrap();
        assert_eq!(
            first,
            format!("mcp add noah-files -- \"{}\" codex", program.display())
        );
        // Added twice, removed once in between, for each of the two accounts.
        assert_eq!(calls.lines().count(), 6, "{calls}");

        providers.accounts.add("codex").unwrap();
        assert_eq!(providers.helper_in(codex, &user), Has::Some);
        providers
            .set_in_all(codex, &file, &user, None)
            .await
            .unwrap();
        assert_eq!(providers.helper_in(codex, &user), Has::None);
    }

    #[test]
    fn each_program_is_told_in_its_own_way() {
        for cli in CLIS.iter().filter(|cli| takes(cli.id)) {
            let args = add(cli.id, r"C:\x\noah-mcp.exe");
            assert_eq!(args[..2], ["mcp", "add"]);
            assert_eq!(args[args.len() - 2..], [r"C:\x\noah-mcp.exe", cli.id]);
            assert!(
                !files(cli.id, None, Path::new(r"C:\u")).is_empty(),
                "{}",
                cli.id
            );
        }
        // An account NOAH added has everything in its own folder.
        let account = Path::new(r"C:\a");
        for id in ["claude", "codex", "gemini", "antigravity"] {
            assert!(
                files(id, Some(account), Path::new(r"C:\u"))[0].starts_with(account),
                "{id}"
            );
        }
    }

    #[test]
    fn only_noahs_part_leaves_opencodes_settings() {
        let own =
            r#""noah-files": { "type": "local", "command": ["C:\\a\\noah-mcp.exe", "opencode"] }"#;
        let whole = format!(
            "{{\n  // mine\n  \"theme\": \"a // b\",\n  \"mcp\": {{\n    \"servers\": {{\n      \"x\": {{ \"command\": [\"y\", 1, true] }},\n      {own}\n    }}\n  }} /* end */\n}}\n"
        );
        let left = "{\n  // mine\n  \"theme\": \"a // b\",\n  \"mcp\": {\n    \"servers\": {\n      \"x\": { \"command\": [\"y\", 1, true] }\n    }\n  } /* end */\n}\n";
        assert_eq!(cut(&whole).unwrap(), left);
        assert_eq!(
            cut(&format!("{{\"mcp\":{{{own},\"x\":1}}}}")).unwrap(),
            "{\"mcp\":{\"x\":1}}"
        );
        assert_eq!(
            cut(&format!("{{\"mcp\":{{{own}}}}}")).unwrap(),
            "{\"mcp\":{}}"
        );
        for text in [
            left,
            "",
            "{",
            "{\"mcp\":{\"noah-files\":{\"command\":[\"other\"]}}}",
            "{\"noah-files\":\"noah-mcp.exe\"}",
        ] {
            assert_eq!(cut(text), None, "{text}");
        }
    }
}
