//! Finding command line programs on this PC and running them without a window.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{Child, Command as Spawn, Stdio};
use std::time::Duration;
use tokio::process::Command;
use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;

/// Where installers put programs without always adding the folder to PATH.
const FOLDERS: [&str; 8] = [
    r"%USERPROFILE%\.local\bin",
    r"%APPDATA%\npm",
    r"%LOCALAPPDATA%\Microsoft\WinGet\Links",
    r"%LOCALAPPDATA%\Microsoft\WindowsApps",
    r"%LOCALAPPDATA%\Programs\OpenAI\Codex\bin",
    r"%LOCALAPPDATA%\agy\bin",
    r"%LOCALAPPDATA%\Programs\Ollama",
    r"%ProgramFiles%\nodejs",
];

/// PATH as Windows has it now. The one NOAH started with does not know what was installed since.
pub fn path() -> Vec<PathBuf> {
    let read = |root, key: &str| -> String {
        RegKey::predef(root)
            .open_subkey(key)
            .and_then(|key| key.get_value("Path"))
            .unwrap_or_default()
    };
    let machine = read(
        HKEY_LOCAL_MACHINE,
        r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
    );
    let user = read(HKEY_CURRENT_USER, "Environment");
    let var = |name: &str| std::env::var(name).ok();
    let mut folders: Vec<PathBuf> = Vec::new();
    let all = machine.split(';').chain(user.split(';')).chain(FOLDERS);
    for folder in all.map(|folder| PathBuf::from(expand(folder.trim(), var))) {
        if folder.is_absolute() && !folders.contains(&folder) {
            folders.push(folder);
        }
    }
    folders
}

/// Fills in `%NAME%`; what is not a variable stays as it is.
fn expand(text: &str, var: impl Fn(&str) -> Option<String>) -> String {
    let mut parts = text.split('%');
    let mut out = parts.next().unwrap_or_default().to_string();
    let mut closing = false;
    let mut rest = parts.peekable();
    while let Some(part) = rest.next() {
        if !closing
            && rest.peek().is_some()
            && let Some(value) = var(part)
        {
            out.push_str(&value);
            closing = true;
            continue;
        }
        if !closing {
            out.push('%');
        }
        closing = false;
        out.push_str(part);
    }
    out
}

pub fn find(command: &str, folders: &[PathBuf]) -> Option<PathBuf> {
    folders.iter().find_map(|folder| {
        ["exe", "cmd"]
            .map(|end| folder.join(format!("{command}.{end}")))
            .into_iter()
            // winget itself is an app alias, which is there but cannot be opened as a file.
            .find(|file| file.symlink_metadata().is_ok_and(|found| !found.is_dir()))
    })
}

/// What a program is told besides Windows' own settings.
pub type Env = Vec<(&'static str, OsString)>;

/// A program, and the account it is to use.
#[derive(Debug, Clone)]
pub struct Exe {
    pub file: PathBuf,
    pub env: Env,
}

impl From<PathBuf> for Exe {
    fn from(file: PathBuf) -> Self {
        Self {
            file,
            env: Env::new(),
        }
    }
}

/// A key in NOAH's environment would be used, and paid for, instead of the account.
pub const KEYS: [&str; 8] = [
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_BASE_URL",
    "OPENAI_API_KEY",
    "OPENAI_BASE_URL",
    "CODEX_API_KEY",
    "GEMINI_API_KEY",
    "GOOGLE_API_KEY",
];

/// Keys that are not wanted beside this environment: those of the program's own account.
fn unwanted(env: &Env) -> &'static [&'static str] {
    if env.is_empty() { &[] } else { &KEYS }
}

pub struct Output {
    pub ok: bool,
    pub out: String,
    pub err: String,
}

fn joined_path() -> OsString {
    std::env::join_paths(path()).unwrap_or_default()
}

pub fn quiet(exe: &Exe, args: &[&str]) -> Command {
    let mut command = Command::new(&exe.file);
    for key in unwanted(&exe.env) {
        command.env_remove(key);
    }
    command
        .args(args)
        .envs(exe.env.iter().cloned())
        .env("PATH", joined_path())
        .current_dir(std::env::temp_dir())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW)
        .kill_on_drop(true);
    command
}

/// Runs a program to its end; none when it does not start or takes longer than `limit`.
pub async fn output(exe: &Exe, args: &[&str], limit: Duration) -> Option<Output> {
    let done = tokio::time::timeout(limit, quiet(exe, args).output());
    let done = done.await.ok()?.ok()?;
    Some(Output {
        ok: done.status.success(),
        out: String::from_utf8_lossy(&done.stdout).into_owned(),
        err: String::from_utf8_lossy(&done.stderr).into_owned(),
    })
}

/// Opens a program in a console window of its own, which stays open so that its last words can be read.
pub fn in_console(exe: &Exe, args: &[&str]) -> std::io::Result<Child> {
    use std::os::windows::process::CommandExt;
    let line = format!(r#"/d /s /k ""{}" {}""#, exe.file.display(), args.join(" "));
    let mut command = Spawn::new("cmd.exe");
    for key in unwanted(&exe.env) {
        command.env_remove(key);
    }
    command
        .raw_arg(line)
        .envs(exe.env.iter().cloned())
        .env("PATH", joined_path())
        .current_dir(std::env::home_dir().unwrap_or_else(std::env::temp_dir))
        .creation_flags(CREATE_NEW_CONSOLE)
        .spawn()
}

/// The first thing in the text that looks like a version: `codex-cli 0.179.0` is 0.179.0.
pub fn version(text: &str) -> Option<String> {
    text.split_whitespace()
        .map(|word| {
            word.trim_start_matches('v')
                .trim_end_matches([',', '.', ')'])
        })
        .find(|word| word.starts_with(|first: char| first.is_ascii_digit()) && word.contains('.'))
        .map(|word| word.chars().take(24).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variables_are_filled_in() {
        let var = |name: &str| (name == "HOME").then(|| r"C:\me".to_string());
        assert_eq!(expand(r"%HOME%\bin", var), r"C:\me\bin");
        assert_eq!(expand(r"D:\%HOME%\%HOME%", var), r"D:\C:\me\C:\me");
        assert_eq!(expand(r"%NOPE%\bin", var), r"%NOPE%\bin");
        assert_eq!(expand(r"C:\100%\x", var), r"C:\100%\x");
    }

    #[test]
    fn programs_are_found_in_order_and_folders_are_not_programs() {
        let dir = tempfile::tempdir().unwrap();
        let [a, b] = ["a", "b"].map(|name| dir.path().join(name));
        std::fs::create_dir_all(a.join("tool.exe")).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("tool.cmd"), "").unwrap();
        assert_eq!(
            find("tool", &[a.clone(), b.clone()]),
            Some(b.join("tool.cmd"))
        );
        assert_eq!(find("other", &[a, b]), None);
    }

    #[test]
    fn versions_are_read_from_what_the_programs_print() {
        for (text, wanted) in [
            ("codex-cli 0.179.0", "0.179.0"),
            ("2.1.352 (Claude Code)", "2.1.352"),
            ("v22.1.0\n", "22.1.0"),
            ("GitHub Copilot CLI 1.0.129.", "1.0.129"),
        ] {
            assert_eq!(version(text).as_deref(), Some(wanted));
        }
        assert_eq!(version("Warning: 3 things"), None);
    }

    #[test]
    #[ignore = "opens a window for a moment"]
    fn a_sign_in_window_is_for_the_account() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("sign in.cmd");
        let said = dir.path().join("said.txt");
        std::fs::write(
            &file,
            format!("@echo %CODEX_HOME% %1>\"{}\"\r\n@exit", said.display()),
        )
        .unwrap();
        let exe = Exe {
            file,
            env: vec![("CODEX_HOME", "there".into())],
        };
        in_console(&exe, &["login"]).unwrap().wait().unwrap();
        for _ in 0..50 {
            std::thread::sleep(Duration::from_millis(100));
            if let Ok(text) = std::fs::read_to_string(&said)
                && !text.is_empty()
            {
                assert_eq!(text.trim(), "there login");
                return;
            }
        }
        panic!("it did not run");
    }

    #[tokio::test]
    async fn a_program_that_hangs_is_given_up() {
        let cmd: Exe = PathBuf::from(r"C:\Windows\System32\cmd.exe").into();
        let said = output(&cmd, &["/c", "echo hi"], Duration::from_secs(10)).await;
        assert!(said.is_some_and(|said| said.ok && said.out.trim() == "hi"));
        assert!(
            output(&cmd, &["/c", "pause"], Duration::from_millis(1))
                .await
                .is_none()
        );
    }
}
