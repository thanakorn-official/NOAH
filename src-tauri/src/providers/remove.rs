//! Takes a command line program off this PC, the way it came: npm, winget, or its maker's own installer,
//! which has no uninstaller. Accounts, settings and history stay.

use super::run::{self, Exe};
use crate::{Answer, Problem};
use std::path::{Path, PathBuf};
use std::time::Duration;

const LIMIT: Duration = Duration::from_secs(10 * 60);

pub struct Names {
    pub id: &'static str,
    pub npm: Option<&'static str>,
    pub winget: Option<&'static str>,
}

/// What the maker's own installer put on this PC.
#[derive(Debug, PartialEq, Eq)]
struct Own {
    all: Vec<PathBuf>,
    /// Folders that go too when nothing else is in them, the inner ones first.
    empty: Vec<PathBuf>,
}

/// None when the program came another way.
fn own_files(id: &str, file: &Path, home: &Path, local: &Path) -> Option<Own> {
    let is = |at: &Path| {
        file.as_os_str()
            .eq_ignore_ascii_case(at.as_os_str())
            .then_some(())
    };
    match id {
        // https://code.claude.com/docs/en/setup#uninstall-claude-code
        "claude" => {
            is(&home.join(r".local\bin\claude.exe"))?;
            Some(Own {
                all: vec![file.into(), home.join(r".local\share\claude")],
                empty: vec![],
            })
        }
        "codex" => {
            let link = local.join(r"Programs\OpenAI\Codex\bin");
            is(&link.join("codex.exe"))?;
            let kept = home.join(r".codex\packages\standalone");
            // The folder on PATH only leads to where the installer keeps the versions.
            let leads_there = link
                .canonicalize()
                .ok()?
                .starts_with(kept.canonicalize().ok()?);
            leads_there.then(|| Own {
                all: vec![link, kept],
                empty: vec![
                    local.join(r"Programs\OpenAI\Codex"),
                    local.join(r"Programs\OpenAI"),
                    home.join(r".codex\packages"),
                ],
            })
        }
        "antigravity" => {
            is(&local.join(r"agy\bin\agy.exe"))?;
            Some(Own {
                all: vec![file.into()],
                empty: vec![local.join(r"agy\bin"), local.join("agy")],
            })
        }
        _ => None,
    }
}

/// Removes files, folders, and links without what they lead to.
fn delete(own: &Own) -> std::io::Result<()> {
    for path in &own.all {
        let Ok(found) = path.symlink_metadata() else {
            continue;
        };
        if found.is_symlink() {
            std::fs::remove_dir(path).or_else(|_| std::fs::remove_file(path))?;
        } else if found.is_dir() {
            std::fs::remove_dir_all(path)?;
        } else {
            std::fs::remove_file(path)?;
        }
    }
    for folder in &own.empty {
        let _ = std::fs::remove_dir(folder);
    }
    Ok(())
}

/// Windows does not let a running program be written to.
fn in_use(file: &Path) -> bool {
    const SHARING_VIOLATION: i32 = 32;
    let open = std::fs::OpenOptions::new().write(true).open(file);
    open.is_err_and(|error| error.raw_os_error() == Some(SHARING_VIOLATION))
}

async fn one(names: &Names, file: &Path) -> Answer {
    if in_use(file) {
        return Err(Problem::InUse);
    }
    if let (Some(package), Some(folder)) = (names.npm, file.parent())
        && folder.join("node_modules").join(package).is_dir()
    {
        let npm = run::find("npm", &run::path()).ok_or(Problem::UninstallFailed)?;
        let prefix = folder.to_string_lossy();
        let args = ["uninstall", "--global", "--prefix", &prefix, package];
        let done = run::output(&npm.into(), &args, LIMIT).await;
        return done
            .filter(|done| done.ok)
            .map(drop)
            .ok_or(Problem::UninstallFailed);
    }
    let home = std::env::home_dir().ok_or(Problem::UninstallFailed)?;
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let local = local.ok_or(Problem::UninstallFailed)?;
    if let Some(files) = own_files(names.id, file, &home, &local) {
        let done = tokio::task::spawn_blocking(move || delete(&files)).await;
        return match done {
            Ok(Ok(())) => Ok(()),
            _ => Err(Problem::UninstallFailed),
        };
    }
    let package = names.winget.ok_or(Problem::UninstallFailed)?;
    let winget = run::find("winget", &run::path()).ok_or(Problem::NoWinget)?;
    let args = [
        "uninstall",
        "--id",
        package,
        "--exact",
        "--silent",
        "--accept-source-agreements",
        "--disable-interactivity",
    ];
    run::output(&Exe::from(winget), &args, LIMIT)
        .await
        .filter(|done| done.ok)
        .map(drop)
        .ok_or(Problem::UninstallFailed)
}

/// Removes every copy of the program that would be found, as there can be one from npm behind another.
pub async fn all(command: &str, names: &Names, folders: impl Fn() -> Vec<PathBuf>) -> Answer {
    while let Some(file) = run::find(command, &folders()) {
        one(names, &file).await?;
        if file.symlink_metadata().is_ok() {
            return Err(Problem::UninstallFailed);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "x").unwrap();
    }

    #[test]
    fn only_what_the_installer_brought_goes() {
        let dir = tempfile::tempdir().unwrap();
        let (home, local) = (dir.path().join("me"), dir.path().join("me/local"));
        let claude = home.join(r".local\bin\claude.exe");
        let other = home.join(r".local\bin\other.exe");
        let version = home.join(r".local\share\claude\versions\2");
        let account = home.join(r".claude\.credentials.json");
        for file in [&claude, &other, &version, &account] {
            write(file);
        }
        delete(&own_files("claude", &claude, &home, &local).unwrap()).unwrap();
        assert!(!claude.exists() && !version.exists());
        assert!(other.exists() && account.exists());

        let agy = local.join(r"agy\bin\agy.exe");
        write(&agy);
        delete(&own_files("antigravity", &agy, &home, &local).unwrap()).unwrap();
        assert!(!local.join("agy").exists() && local.exists());

        // From somewhere else: not NOAH's to delete.
        assert_eq!(own_files("claude", &other, &home, &local), None);
        assert_eq!(own_files("opencode", &claude, &home, &local), None);
    }

    #[test]
    fn a_link_goes_without_what_it_leads_to() {
        let dir = tempfile::tempdir().unwrap();
        let (home, local) = (dir.path().join("me"), dir.path().join("local"));
        let real = home.join(r".codex\packages\standalone\current\bin");
        write(&real.join("codex.exe"));
        write(&home.join(r".codex\auth.json"));
        let link = local.join(r"Programs\OpenAI\Codex\bin");
        let lead = |to: &Path| {
            std::fs::create_dir_all(link.parent().unwrap()).unwrap();
            let made = std::process::Command::new("cmd")
                .args(["/c", "mklink", "/J"])
                .args([link.as_path(), to])
                .output();
            assert!(made.unwrap().status.success());
        };
        lead(&real);
        let files = own_files("codex", &link.join("codex.exe"), &home, &local).unwrap();
        delete(&files).unwrap();
        assert!(link.symlink_metadata().is_err());
        assert!(!home.join(r".codex\packages").exists());
        assert!(home.join(r".codex\auth.json").exists());

        let elsewhere = dir.path().join("elsewhere");
        write(&elsewhere.join("codex.exe"));
        write(&real.join("codex.exe"));
        lead(&elsewhere);
        assert_eq!(
            own_files("codex", &link.join("codex.exe"), &home, &local),
            None
        );
        let only = Own {
            all: vec![link.clone()],
            empty: vec![],
        };
        delete(&only).unwrap();
        assert!(elsewhere.join("codex.exe").exists());
    }

    #[tokio::test]
    #[ignore = "downloads a small package"]
    async fn a_program_from_npm_goes_through_npm() {
        let dir = tempfile::tempdir().unwrap();
        let npm: Exe = run::find("npm", &run::path()).unwrap().into();
        let prefix = dir.path().to_str().unwrap();
        let args = ["install", "--global", "--prefix", prefix, "semver"];
        assert!(run::output(&npm, &args, LIMIT).await.unwrap().ok);
        let folders = || vec![dir.path().to_path_buf()];
        assert!(run::find("semver", &folders()).is_some());
        let names = Names {
            id: "semver",
            npm: Some("semver"),
            winget: None,
        };
        assert_eq!(all("semver", &names, folders).await, Ok(()));
        assert!(run::find("semver", &folders()).is_none());
    }

    #[test]
    fn a_running_program_is_noticed() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("ping.exe");
        std::fs::copy(r"C:\Windows\System32\ping.exe", &exe).unwrap();
        assert!(!in_use(&exe));
        let mut child = std::process::Command::new(&exe)
            .args(["-n", "30", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        assert!(in_use(&exe));
        child.kill().unwrap();
        child.wait().unwrap();
    }
}
