//! What stays closed at every level of access: passwords, keys, what programs sign in with, and what NOAH and
//! its programs keep.
use crate::place::{self, join, parts, same, split, within};
use std::path::Path;

const FOLDERS: [&str; 3] = [".ssh", ".noah", ".gnupg"];
const FILES: [&str; 8] = [
    "id_rsa",
    "id_dsa",
    "id_ecdsa",
    "id_ed25519",
    ".git-credentials",
    ".netrc",
    "_netrc",
    ".pgpass",
];
const ENDINGS: [&str; 8] = ["pem", "key", "pfx", "p12", "ppk", "jks", "keystore", "kdbx"];

/// Where programs keep how they are signed in: below the user's own folder, and in its AppData.
const HOME: [&str; 14] = [
    ".claude",
    ".claude.json",
    ".codex",
    ".gemini",
    ".copilot",
    ".qwen",
    r".config\opencode",
    r".local\share\opencode",
    r".config\gh",
    r".config\gcloud",
    ".aws",
    ".azure",
    ".kube",
    ".npmrc",
];
const ROAMING: [&str; 6] = [
    "CastNoah",
    "GitHub CLI",
    "gcloud",
    r"Microsoft\Credentials",
    r"Microsoft\Protect",
    r"Microsoft\Vault",
];
const LOCAL: [&str; 3] = ["CastNoah", r"Microsoft\Credentials", r"Microsoft\Vault"];

/// By its name alone.
fn secret_name(name: &str) -> bool {
    let name = name.to_lowercase();
    let ending = name.rsplit_once('.').map(|(_, ending)| ending);
    name.starts_with(".env")
        // The settings and accounts of every NOAH program.
        || name.starts_with("app.noah.")
        || FOLDERS.contains(&&*name)
        || FILES.contains(&&*name)
        || ending.is_some_and(|ending| ENDINGS.contains(&ending))
}

pub struct Secrets {
    places: Vec<String>,
}

impl Secrets {
    /// `data` is where the rights, the history and the originals are.
    pub fn new(data: &Path) -> Self {
        let mut places = Vec::new();
        let mut add = |folder: Option<String>, names: &[&str]| {
            let folder = folder.and_then(|folder| place::clean(&folder).ok());
            let Some(folder) = folder else { return };
            // As Windows names it, for that is what it is compared with.
            let folder = place::resolve(&folder).map_or(folder, |found| found.path);
            places.extend(names.iter().map(|name| join(&folder, name)));
        };
        add(std::env::var("USERPROFILE").ok(), &HOME);
        add(std::env::var("APPDATA").ok(), &ROAMING);
        add(std::env::var("LOCALAPPDATA").ok(), &LOCAL);
        if let Some((folder, name)) = data.to_str().and_then(split) {
            add(Some(folder.into()), &[name]);
        }
        Self { places }
    }

    /// Is it closed, or in something that is?
    pub fn has(&self, path: &str) -> bool {
        parts(path).any(secret_name) || self.places.iter().any(|place| within(path, place))
    }

    /// Is one of the places NOAH knows of somewhere in this folder?
    pub fn below(&self, folder: &str) -> bool {
        self.places.iter().any(|place| within(place, folder))
    }
}

/// Is it what Git keeps for itself?
pub fn of_git(path: &str) -> bool {
    parts(path).any(|name| same(name, ".git"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only the names of the real places are looked at.
    #[test]
    fn the_places_of_this_pc_are_known() {
        let secrets = Secrets::new(Path::new(r"C:\somewhere\data"));
        let home = std::env::var("USERPROFILE").unwrap();
        let home = place::resolve(&place::clean(&home).unwrap()).unwrap().path;
        for closed in [
            r".claude\x.json",
            ".CODEX",
            r"AppData\Local\app.noah.hub\service.json",
            r"AppData\Local\CastNoah\a",
            r"AppData\Roaming\Microsoft\Protect\a",
            r".ssh\id",
        ] {
            assert!(secrets.has(&join(&home, closed)), "{closed}");
        }
        for open in [
            r"project\.claude\settings.json",
            "Desktop",
            r"AppData\Local\Temp\a",
            ".claudette",
        ] {
            assert!(!secrets.has(&join(&home, open)), "{open}");
        }
        assert!(
            secrets.has(r"c:\Somewhere\DATA\rights.json") && !secrets.has(r"C:\somewhere\database")
        );
        assert!(secrets.below(&home) && secrets.below(r"C:\") && secrets.below(r"C:\somewhere"));
        assert!(!secrets.below(&join(&home, "Desktop")));
        assert!(of_git(r"C:\p\.GIT\config") && !of_git(r"C:\p\.gitignore"));
    }
}
