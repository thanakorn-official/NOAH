//! What an AI may do with files, as the window shows and changes it. The work itself is in `noah_files` and
//! `noah_pairs`.
use crate::providers::Providers;
use crate::{Answer, Problem};
use noah_files::{Entry, Refusal, Rights, Tools};
use noah_pairs::{Options, PORT, Pairs};
use serde::Serialize;
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

/// Tells the window that another PC came or went.
const EVENT: &str = "noah://hands";
const MCP: &str = "noah-mcp.exe";
/// Shown in the window, and no more.
const NEWEST: usize = 200;

pub struct Hands {
    tools: Arc<Tools>,
    pub pairs: Arc<Pairs>,
    /// What the command line AIs start. It stays where it is when NOAH is updated.
    helper: PathBuf,
}

#[derive(Serialize)]
pub struct View {
    pc: String,
    rights: Rights,
    pairs: Vec<PairView>,
    /// None while no PC is paired.
    port: Option<u16>,
    addresses: Vec<String>,
    helpers: Vec<crate::providers::helper::View>,
}

#[derive(Serialize)]
struct PairView {
    #[serde(flatten)]
    pair: noah_pairs::View,
    /// Only until the other PC has come.
    key: Option<String>,
}

/// Puts the program for the AIs in its own place. An older one that still runs is moved aside, which Windows
/// allows, and removed the next time.
fn place(from: &Path, folder: &Path) -> std::io::Result<()> {
    let to = folder.join(MCP);
    std::fs::create_dir_all(folder)?;
    for old in std::fs::read_dir(folder)?.flatten() {
        if old.path().extension().is_some_and(|end| end == "old") {
            // It fails while an AI still uses it.
            let _ = std::fs::remove_file(old.path());
        }
    }
    let new = std::fs::read(from)?;
    if std::fs::read(&to).is_ok_and(|own| own == new) {
        return Ok(());
    }
    let next = folder.join("noah-mcp.new");
    std::fs::write(&next, new)?;
    if to.exists() {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        let aside = format!("noah-mcp-{}.old", now.map_or(0, |time| time.as_millis()));
        std::fs::rename(&to, folder.join(aside))?;
    }
    std::fs::rename(next, to)
}

impl Hands {
    pub fn open(app: &AppHandle, data: &Path) -> Self {
        let name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "PC".into());
        let own = data.join("files");
        let tools = Arc::new(Tools::open(&own, &name));
        let options = Options {
            at: Ipv4Addr::UNSPECIFIED,
            port: PORT,
            every: Duration::from_secs(20),
        };
        let told = app.clone();
        let pairs = Pairs::open(&own, tools.clone(), options, move || {
            let _ = told.emit(EVENT, ());
        });
        let folder = data.join("bin");
        let helper = folder.join(MCP);
        std::thread::spawn(move || {
            let own = std::env::current_exe().ok();
            let from = own.and_then(|own| Some(own.parent()?.join(MCP)));
            if let Some(from) = from.filter(|from| from.exists()) {
                // The one from before goes on working.
                let _ = place(&from, &folder);
            }
        });
        Self {
            tools,
            pairs,
            helper,
        }
    }
}

#[tauri::command(async)]
pub fn hands(hands: State<'_, Hands>, providers: State<'_, Providers>) -> View {
    let pairs = hands.pairs.list().into_iter().map(|pair| PairView {
        key: hands.pairs.key_of(&pair.id),
        pair,
    });
    View {
        pc: hands.tools.pc().into(),
        rights: hands.tools.rights(),
        pairs: pairs.collect(),
        port: hands.pairs.port(),
        addresses: noah_pairs::own_addresses(),
        helpers: providers.helpers(),
    }
}

#[tauri::command(async)]
pub fn hands_history(hands: State<'_, Hands>) -> Vec<Entry> {
    let mut history = hands.tools.history();
    history.truncate(NEWEST);
    history
}

#[tauri::command(async)]
pub fn hands_allow(hands: State<'_, Hands>, rights: Rights) -> Result<Rights, Refusal> {
    hands.tools.set_rights(rights)
}

/// Lets the user pick a folder in Windows' own window.
#[tauri::command(async)]
pub fn hands_pick(app: AppHandle) -> Option<String> {
    let mut dialog = app.dialog().file();
    if let Some(window) = app.get_webview_window("main") {
        dialog = dialog.set_parent(&window);
    }
    let picked = dialog.blocking_pick_folder()?.into_path().ok()?;
    picked.to_str().map(Into::into)
}

#[tauri::command(async)]
pub fn hands_undo(hands: State<'_, Hands>, id: String, force: bool) -> Result<(), Refusal> {
    hands.tools.undo(&id, force)
}

#[tauri::command(async)]
pub fn pair_invite(hands: State<'_, Hands>) -> Result<String, noah_pairs::Problem> {
    hands.pairs.invite()
}

#[tauri::command(async)]
pub fn pair_join(
    hands: State<'_, Hands>,
    address: String,
    key: String,
) -> Result<String, noah_pairs::Problem> {
    hands.pairs.join(&address, &key)
}

#[tauri::command(async)]
pub fn pair_remove(hands: State<'_, Hands>, id: String) -> Result<(), noah_pairs::Problem> {
    hands.pairs.remove(&id)
}

/// Gives a command line AI NOAH's tools, or takes them away, for all its accounts.
#[tauri::command]
pub async fn helper_set(
    hands: State<'_, Hands>,
    providers: State<'_, Providers>,
    id: String,
    on: bool,
) -> Answer {
    if on && !hands.helper.exists() {
        return Err(Problem::HelperFailed);
    }
    providers
        .set_helper(&id, on.then_some(&*hands.helper))
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_in_use_is_moved_aside_for_the_newer_one() {
        let dir = tempfile::tempdir().unwrap();
        let (from, folder) = (dir.path().join("new.exe"), dir.path().join("bin"));
        std::fs::write(&from, "one").unwrap();
        place(&from, &folder).unwrap();
        place(&from, &folder).unwrap();
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
        std::fs::write(&from, "two").unwrap();
        place(&from, &folder).unwrap();
        assert_eq!(std::fs::read(folder.join(MCP)).unwrap(), b"two");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 2);
        // The one before is gone at the next start.
        place(&from, &folder).unwrap();
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
    }
}
