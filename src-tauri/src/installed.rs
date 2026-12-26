//! The programs on this PC: what Windows lists as installed, what is running, and running the
//! installers. Everything is per user and needs no administrator rights.

use crate::Problem;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use winreg::RegKey;
use winreg::enums::HKEY_CURRENT_USER;

const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
const UNINSTALL_WAIT: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub version: String,
    pub folder: PathBuf,
    pub uninstaller: PathBuf,
}

/// The entry of a program in Windows' list, if its files are still there.
pub fn find(product: &str) -> Option<Installed> {
    read(&RegKey::predef(HKEY_CURRENT_USER), UNINSTALL, product)
}

fn read(root: &RegKey, list: &str, product: &str) -> Option<Installed> {
    let entry = root.open_subkey(format!(r"{list}\{product}")).ok()?;
    let text = |name: &str| {
        let value: String = entry.get_value(name).ok()?;
        Some(value.trim().trim_matches('"').to_string()).filter(|value| !value.is_empty())
    };
    let folder = PathBuf::from(text("InstallLocation")?);
    folder.is_dir().then_some(())?;
    Some(Installed {
        version: text("DisplayVersion")?,
        uninstaller: text("UninstallString")?.into(),
        folder,
    })
}

/// The files of all running programs, lower case.
pub fn running() -> Vec<String> {
    let mut system = System::new();
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
    );
    system
        .processes()
        .values()
        .filter_map(|process| Some(process.exe()?.to_string_lossy().to_lowercase()))
        .collect()
}

pub fn is_running(running: &[String], exe: &Path) -> bool {
    running.contains(&exe.to_string_lossy().to_lowercase())
}

/// What the installer is told: quiet, an update keeps shortcuts as they are, and a program that was
/// running comes back without a window.
pub fn installer_args(update: bool, restart: bool) -> Vec<&'static str> {
    let mut args = vec!["/S"];
    if update {
        args.push("/UPDATE");
    }
    if restart {
        args.extend(["/R", "/ARGS", noah_kit::HIDDEN_ARG]);
    }
    args
}

/// Runs a checked installer to its end.
pub fn install(file: &Path, args: &[&str]) -> Result<(), Problem> {
    match quiet(Command::new(file).args(args)).status() {
        Ok(status) if status.success() => Ok(()),
        _ => Err(Problem::InstallFailed),
    }
}

/// Runs the program's own uninstaller, which keeps the user's data, and waits until Windows no longer
/// lists it: the uninstaller goes on in a copy of itself after its first process ends.
pub fn uninstall(product: &str) -> Result<(), Problem> {
    let installed = find(product).ok_or(Problem::NotInstalled)?;
    quiet(Command::new(&installed.uninstaller).arg("/S"))
        .status()
        .map_err(|_| Problem::UninstallFailed)?;
    let start = std::time::Instant::now();
    while find(product).is_some() {
        if start.elapsed() > UNINSTALL_WAIT {
            return Err(Problem::UninstallFailed);
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Ok(())
}

/// Opens a program in the user's folder, not in its own: what it leaves running (Cast's adb server) would
/// hold on to that folder, and uninstalling could not remove it.
pub fn open(exe: &Path) -> io::Result<()> {
    let mut command = Command::new(exe);
    if let Some(home) = std::env::home_dir() {
        command.current_dir(home);
    }
    quiet(&mut command).spawn().map(drop)
}

/// Starts another copy of an open program, which only hands these arguments on to it.
pub fn tell(exe: &Path, args: &[String]) -> io::Result<()> {
    quiet(Command::new(exe).args(args)).spawn().map(drop)
}

/// Opens a web page in the user's browser.
pub fn open_page(url: &str) -> io::Result<()> {
    quiet(Command::new("rundll32.exe").args(["url.dll,FileProtocolHandler", url]))
        .spawn()
        .map(drop)
}

fn quiet(command: &mut Command) -> &mut Command {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A list of its own in the registry, removed again.
    struct List(String);

    impl Drop for List {
        fn drop(&mut self) {
            let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(&self.0);
        }
    }

    #[test]
    fn an_entry_is_read_while_its_folder_exists() {
        let root = RegKey::predef(HKEY_CURRENT_USER);
        let list = List(format!(r"Software\NOAH-test-{}", std::process::id()));
        let folder = tempfile::tempdir().unwrap();
        let (entry, _) = root.create_subkey(format!(r"{}\Thing", list.0)).unwrap();
        let place = folder.path().display().to_string();
        entry.set_value("DisplayVersion", &"2.0.0").unwrap();
        entry
            .set_value("InstallLocation", &format!("\"{place}\""))
            .unwrap();
        entry
            .set_value("UninstallString", &format!("\"{place}\\uninstall.exe\""))
            .unwrap();
        let found = read(&root, &list.0, "Thing").unwrap();
        assert_eq!(found.version, "2.0.0");
        assert_eq!(found.folder, folder.path());
        assert_eq!(found.uninstaller, folder.path().join("uninstall.exe"));
        assert_eq!(read(&root, &list.0, "Other"), None);
        drop(folder);
        assert_eq!(read(&root, &list.0, "Thing"), None);
    }

    #[test]
    fn this_test_is_running_and_a_made_up_program_is_not() {
        let running = running();
        assert!(is_running(&running, &std::env::current_exe().unwrap()));
        assert!(!is_running(&running, Path::new(r"C:\no\such.exe")));
    }

    #[test]
    fn a_program_that_was_running_comes_back_hidden() {
        assert_eq!(installer_args(false, false), ["/S"]);
        assert_eq!(
            installer_args(true, true),
            ["/S", "/UPDATE", "/R", "/ARGS", "--hidden"]
        );
    }
}
