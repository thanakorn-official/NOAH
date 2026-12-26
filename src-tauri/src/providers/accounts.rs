//! More than one account for a command line program. The first is the program's own, which every other use
//! of it on this PC shares. Each added one is a folder the program is pointed at and keeps its sign-in in;
//! NOAH never reads what is inside.

use super::run::Env;
use crate::{Answer, Problem};
use noah_kit::files;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const MOST: usize = 8;

/// The programs that can be pointed at another folder for all they keep about an account.
pub fn can_add(cli: &str) -> bool {
    matches!(cli, "claude" | "codex" | "gemini" | "antigravity")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Added {
    id: String,
    name: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct List {
    /// None for the program's own account.
    active: Option<String>,
    own_name: Option<String>,
    added: Vec<Added>,
}

/// An account as the window shows it. The program's own has no id.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct View {
    id: Option<String>,
    /// What the program calls it, such as an email; none until it said.
    name: Option<String>,
    active: bool,
}

impl View {
    pub fn id(&self) -> Option<&str> {
        self.id.as_deref()
    }
}

pub struct Accounts {
    file: PathBuf,
    root: PathBuf,
    lists: Mutex<HashMap<String, List>>,
}

/// An id is also the name of a folder.
fn is_id(id: &str) -> bool {
    (1..=40).contains(&id.len()) && id.chars().all(|c| c.is_ascii_alphanumeric())
}

/// What makes a program keep to an account's folder.
fn env(cli: &str, folder: &Path) -> Env {
    let at = |path: &str| folder.join(path).into_os_string();
    let home = folder.as_os_str().to_owned();
    match cli {
        "claude" => vec![("CLAUDE_CONFIG_DIR", home)],
        "codex" => vec![("CODEX_HOME", home)],
        // Both keep the sign-in in one place of Windows for all folders, unless told not to.
        "gemini" => vec![
            ("GEMINI_CLI_HOME", home),
            ("GEMINI_FORCE_FILE_STORAGE", "true".into()),
        ],
        "antigravity" => vec![
            ("USERPROFILE", home.clone()),
            ("HOME", home),
            ("APPDATA", at(r"AppData\Roaming")),
            ("LOCALAPPDATA", at(r"AppData\Local")),
            ("AGY_CLI_FORCE_FILE_TOKEN_STORAGE", "1".into()),
        ],
        _ => Env::new(),
    }
}

impl Accounts {
    pub fn new(data: &Path) -> Self {
        let file = data.join("accounts.json");
        let mut lists: HashMap<String, List> = files::load(&file);
        for list in lists.values_mut() {
            list.added.retain(|account| is_id(&account.id));
            let known = |id: &String| list.added.iter().any(|account| account.id == *id);
            list.active = list.active.take().filter(known);
        }
        Self {
            file,
            root: data.join("accounts"),
            lists: Mutex::new(lists),
        }
    }

    pub fn folder(&self, cli: &str, id: &str) -> PathBuf {
        self.root.join(cli).join(id)
    }

    pub fn active(&self, cli: &str) -> Option<String> {
        super::lock(&self.lists).get(cli)?.active.clone()
    }

    /// The folder of the account in use; none for the program's own.
    pub fn home(&self, cli: &str) -> Option<PathBuf> {
        self.active(cli).map(|id| self.folder(cli, &id))
    }

    pub fn env(&self, cli: &str) -> Env {
        self.home(cli)
            .map(|folder| env(cli, &folder))
            .unwrap_or_default()
    }

    pub fn env_of(&self, cli: &str, id: &str) -> Env {
        env(cli, &self.folder(cli, id))
    }

    pub fn view(&self, cli: &str) -> Vec<View> {
        if !can_add(cli) {
            return Vec::new();
        }
        let list = super::lock(&self.lists)
            .get(cli)
            .cloned()
            .unwrap_or_default();
        let own = View {
            id: None,
            name: list.own_name,
            active: list.active.is_none(),
        };
        let added = list.added.into_iter().map(|account| View {
            active: list.active.as_ref() == Some(&account.id),
            id: Some(account.id),
            name: account.name,
        });
        std::iter::once(own).chain(added).collect()
    }

    fn change<T>(&self, cli: &str, change: impl FnOnce(&mut List) -> Answer<T>) -> Answer<T> {
        let mut lists = super::lock(&self.lists);
        let mut new = lists.clone();
        let result = change(new.entry(cli.into()).or_default())?;
        files::save(&self.file, &new).map_err(|_| Problem::Disk)?;
        *lists = new;
        Ok(result)
    }

    /// Makes room for another account and puts it in use. It still has to be signed in.
    pub fn add(&self, cli: &str) -> Answer {
        if !can_add(cli) || self.view(cli).len() >= MOST {
            return Err(Problem::OpenFailed);
        }
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        let id = format!("a{:x}", now.map_or(0, |time| time.as_nanos()));
        let folder = self.folder(cli, &id);
        std::fs::create_dir_all(&folder).map_err(|_| Problem::Disk)?;
        if cli == "antigravity" {
            for inner in [r"AppData\Roaming", r"AppData\Local"] {
                std::fs::create_dir_all(folder.join(inner)).map_err(|_| Problem::Disk)?;
            }
        }
        self.change(cli, |list| {
            list.active = Some(id.clone());
            list.added.push(Added { id, name: None });
            Ok(())
        })
    }

    pub fn choose(&self, cli: &str, id: Option<String>) -> Answer {
        self.change(cli, |list| {
            if let Some(id) = &id
                && !list.added.iter().any(|account| account.id == *id)
            {
                return Err(Problem::Disk);
            }
            list.active = id;
            Ok(())
        })
    }

    /// Forgets an added account, with its folder.
    pub fn remove(&self, cli: &str, id: &str) -> Answer {
        let added = |list: &List| list.added.iter().any(|account| account.id == id);
        if !super::lock(&self.lists).get(cli).is_some_and(added) {
            return Err(Problem::Disk);
        }
        let folder = self.folder(cli, id);
        if folder.exists() {
            std::fs::remove_dir_all(&folder).map_err(|_| Problem::InUse)?;
        }
        self.change(cli, |list| {
            list.added.retain(|account| account.id != id);
            if list.active.as_deref() == Some(id) {
                list.active = None;
            }
            Ok(())
        })
    }

    /// Keeps what the program calls an account, to tell them apart while another is in use.
    pub fn name(&self, cli: &str, id: Option<&str>, name: Option<String>) {
        let name = name.map(|name| name.chars().take(100).collect::<String>());
        let kept = self.view(cli);
        let same = |view: View| view.id.as_deref() == id && view.name != name;
        if !kept.into_iter().any(same) {
            return;
        }
        let _ = self.change(cli, |list| {
            match id {
                None => list.own_name = name,
                Some(id) => {
                    if let Some(account) = list.added.iter_mut().find(|account| account.id == id) {
                        account.name = name;
                    }
                }
            }
            Ok(())
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accounts_are_added_chosen_named_and_removed() {
        let dir = tempfile::tempdir().unwrap();
        let accounts = Accounts::new(dir.path());
        assert!(accounts.env("codex").is_empty(), "its own account as it is");
        accounts.name("codex", None, Some("me@example.com".into()));

        accounts.add("codex").unwrap();
        let id = accounts.active("codex").unwrap();
        let home = accounts.home("codex").unwrap();
        assert!(home.is_dir() && home.starts_with(dir.path()));
        assert_eq!(
            accounts.env("codex"),
            [("CODEX_HOME", home.clone().into_os_string())]
        );
        assert!(accounts.env("claude").is_empty(), "the others stay");
        accounts.name("codex", Some(&id), Some("work@example.com".into()));

        // Kept for the next start.
        let accounts = Accounts::new(dir.path());
        let seen: Vec<_> = (accounts.view("codex").into_iter())
            .map(|view| (view.name.unwrap(), view.active))
            .collect();
        assert_eq!(
            seen,
            [
                ("me@example.com".into(), false),
                ("work@example.com".into(), true)
            ]
        );

        accounts.choose("codex", None).unwrap();
        assert!(accounts.home("codex").is_none());
        accounts.choose("codex", Some(id.clone())).unwrap();
        assert!(accounts.choose("codex", Some("gone".into())).is_err());
        accounts.remove("codex", &id).unwrap();
        assert!(!home.exists());
        assert_eq!(accounts.active("codex"), None);
        assert!(accounts.remove("codex", &id).is_err());
    }

    #[test]
    fn a_changed_file_cannot_lead_out_of_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let text = r#"{"claude":{"active":"../../x","added":[{"id":"../../x","name":null}]}}"#;
        std::fs::write(dir.path().join("accounts.json"), text).unwrap();
        let accounts = Accounts::new(dir.path());
        assert_eq!(accounts.view("claude").len(), 1);
        assert_eq!(accounts.home("claude"), None);
        assert!(accounts.remove("claude", "../../x").is_err());
    }

    #[test]
    fn there_is_an_end_to_it() {
        let dir = tempfile::tempdir().unwrap();
        let accounts = Accounts::new(dir.path());
        assert!(accounts.add("ollama").is_err());
        assert!(accounts.view("ollama").is_empty());
        for _ in 1..MOST {
            accounts.add("gemini").unwrap();
        }
        assert!(accounts.add("gemini").is_err());
    }
}
