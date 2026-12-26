#![cfg(windows)]
//! What an AI may do with the files of this PC. Every way in (HTTP, MCP, another PC) ends in `Tools::call`,
//! and that asks the user's rights each time.

mod args;
mod bin;
mod locks;
mod look;
mod place;
mod refusal;
mod rights;
mod secrets;
mod store;
mod text;
mod tools;
mod work;

use args::Args;
pub use bin::Bin;
use locks::Locks;
use place::{Kind, same, split, within};
pub use refusal::Refusal;
pub use rights::{Folder, Level, Rights};
use secrets::Secrets;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::{Mutex, PoisonError};
pub use store::Entry;
use store::{Record, Store};
use work::Done;

/// Of a path an AI sent, in the history.
const MOST_LETTERS: usize = 400;

pub struct Tools {
    pc: String,
    store: Store,
    secrets: Secrets,
    locks: Locks,
    bin: Box<dyn Bin>,
    /// The same change is not taken back twice at once.
    undoing: Mutex<()>,
}

impl Tools {
    /// `data` keeps the rights, the history and the originals. `pc` is what this PC is called.
    pub fn open(data: &Path, pc: &str) -> Self {
        Self::with_bin(data, pc, Box::new(bin::RecycleBin))
    }

    pub fn with_bin(data: &Path, pc: &str, bin: Box<dyn Bin>) -> Self {
        Self {
            pc: pc.into(),
            store: Store::open(data),
            secrets: Secrets::new(data),
            locks: Locks::default(),
            bin,
            undoing: Mutex::new(()),
        }
    }

    /// Name, description and arguments of every tool, as MCP writes them.
    pub fn list() -> Vec<Value> {
        tools::list()
    }

    pub fn pc(&self) -> &str {
        &self.pc
    }

    pub fn rights(&self) -> Rights {
        self.store.rights()
    }

    /// Returns them with the real names of the folders.
    pub fn set_rights(&self, rights: Rights) -> Result<Rights, Refusal> {
        let mut folders: Vec<Folder> = Vec::new();
        for Folder { path, edit } in rights.folders {
            let path = self.suitable(&path)?;
            folders.retain(|other| !same(&other.path, &path));
            folders.push(Folder { path, edit });
        }
        let rights = Rights {
            level: rights.level,
            folders,
        };
        self.store.set_rights(&rights)?;
        Ok(rights)
    }

    /// A folder the user can choose: not a whole drive, not Windows, nothing that stays closed anyway.
    fn suitable(&self, path: &str) -> Result<String, Refusal> {
        let place = place::resolve(&place::clean(path)?)?;
        let system = [
            "SystemRoot",
            "ProgramFiles",
            "ProgramFiles(x86)",
            "ProgramData",
        ];
        let system = system.iter().filter_map(|name| std::env::var(name).ok());
        let mut system = system.filter(|folder| !folder.is_empty());
        if split(&place.path).is_none()
            || self.secrets.has(&place.path)
            || system.any(|folder| within(&place.path, &folder))
        {
            return Err(Refusal::Protected);
        }
        match place.kind {
            Kind::Folder => Ok(place.path),
            Kind::Missing => Err(Refusal::NotFound),
            Kind::Broken(why) => Err(why),
            Kind::File | Kind::BelowFile | Kind::Lost => Err(Refusal::NotAFolder),
        }
    }

    /// Does what an AI asks for. `who` is only for the history.
    pub fn call(&self, who: &str, tool: &str, args: &Value) -> Result<Value, Refusal> {
        if tool == "list_pcs" {
            return Ok(json!({ "pcs": [self.about_this_pc()] }));
        }
        let done = self.do_it(tool, &Args(args));
        let asked = args["path"].as_str().unwrap_or_default();
        let asked = asked.chars().take(MOST_LETTERS).collect();
        let result = match &done {
            Ok(_) => "done".into(),
            Err(why) => why.code(),
        };
        let (path, to, undo, value) = match done {
            Ok(Done {
                value,
                path,
                to,
                undo,
            }) => (path, to, undo, Ok(value)),
            Err(why) => (asked, None, None, Err(why)),
        };
        self.write_down(who, tool, path, to, result, undo);
        value
    }

    fn write_down(
        &self,
        who: &str,
        tool: &str,
        path: String,
        to: Option<String>,
        result: String,
        undo: Option<store::Undo>,
    ) {
        self.store.add(Record {
            id: String::new(),
            at: 0,
            who: who.chars().take(60).collect(),
            pc: self.pc.clone(),
            tool: tool.chars().take(60).collect(),
            path,
            to,
            result,
            undo,
        });
    }

    fn do_it(&self, tool: &str, args: &Args) -> Result<Done, Refusal> {
        let work = match tool {
            "list_files" => Self::list_files,
            "search_files" => Self::search_files,
            "read_file" => Self::read_file,
            "edit_file" => Self::edit_file,
            "write_file" => Self::write_file,
            "make_folder" => Self::make_folder,
            "copy_path" => Self::copy_path,
            "move_path" => Self::move_path,
            "delete_path" => Self::delete_path,
            _ => return Err(Refusal::UnknownTool),
        };
        if (args.maybe_text("pc")?).is_some_and(|pc| pc.to_lowercase() != self.pc.to_lowercase()) {
            return Err(Refusal::UnknownPc);
        }
        if self.rights().level == Level::Off {
            return Err(Refusal::Off);
        }
        work(self, args)
    }

    /// The newest first.
    pub fn history(&self) -> Vec<Entry> {
        self.store.history()
    }

    /// Takes a change back. `Stale` means somebody changed it since, and `force` does it all the same.
    pub fn undo(&self, id: &str, force: bool) -> Result<(), Refusal> {
        let _one = self.undoing.lock().unwrap_or_else(PoisonError::into_inner);
        let undo = self.store.undo_of(id).ok_or(Refusal::NotKept)?;
        let done = self.take_back(undo, force)?;
        self.store.used(id);
        self.write_down("", "undo", done.path, done.to, "done".into(), done.undo);
        Ok(())
    }
}
