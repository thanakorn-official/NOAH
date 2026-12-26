//! What is remembered: the user's rights, what was done, and files as they were before.
use crate::{Refusal, Rights};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const DAYS: Duration = Duration::from_secs(30 * 24 * 60 * 60);
const MOST_KEPT: u64 = 500 * 1024 * 1024;
const MOST_ENTRIES: usize = 2000;

/// How something is taken back. Hashes and prints say what it was right after it was done.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "how", rename_all = "camelCase")]
pub enum Undo {
    /// `kept` is the original of a file that was changed.
    Restore {
        path: String,
        kept: String,
        after: String,
    },
    /// It was not there before, nor were the folders from `made` on. `replaced` is in the Recycle Bin.
    Remove {
        path: String,
        print: String,
        made: Option<String>,
        replaced: Option<PathBuf>,
    },
    /// It was moved and is now at `from`.
    Back {
        from: String,
        to: String,
        made: Option<String>,
        replaced: Option<PathBuf>,
    },
    /// It is in the Recycle Bin.
    Return { place: PathBuf, path: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    pub id: String,
    pub at: u64,
    pub who: String,
    pub pc: String,
    pub tool: String,
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// `done`, or the code of the refusal.
    pub result: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undo: Option<Undo>,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Line {
    Record(Box<Record>),
    /// It was taken back.
    Used {
        used: String,
    },
}

/// Something an AI or the user did, for the window.
#[derive(Debug, Clone, Serialize)]
pub struct Entry {
    pub id: String,
    /// Milliseconds since 1970.
    pub at: u64,
    pub who: String,
    pub pc: String,
    pub tool: String,
    pub path: String,
    pub to: Option<String>,
    pub result: String,
    pub can_undo: bool,
}

#[derive(Default)]
struct Past {
    records: Vec<Record>,
    used: HashSet<String>,
}

pub struct Store {
    data: PathBuf,
    rights: Mutex<Rights>,
    past: Mutex<Past>,
    count: AtomicU32,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn now() -> Duration {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
}

fn read_past(file: &Path) -> Past {
    let mut past = Past::default();
    let text = fs::read_to_string(file).unwrap_or_default();
    let mut lines = 0;
    for line in text.lines() {
        lines += 1;
        match serde_json::from_str(line) {
            Ok(Line::Record(record)) => past.records.push(*record),
            Ok(Line::Used { used }) => drop(past.used.insert(used)),
            // Half a line, from when the PC went out.
            Err(_) => {}
        }
    }
    let oldest = now().saturating_sub(DAYS).as_millis() as u64;
    past.records.retain(|record| record.at >= oldest);
    let extra = past.records.len().saturating_sub(MOST_ENTRIES);
    past.records.drain(..extra);
    if lines > MOST_ENTRIES * 2 {
        let left = past
            .records
            .iter()
            .cloned()
            .map(|record| Line::Record(Box::new(record)));
        let known: HashSet<_> = past.records.iter().map(|record| &record.id).collect();
        let used = past.used.iter().filter(|id| known.contains(id));
        let used = used.map(|used| Line::Used { used: used.clone() });
        let text: String = (left.chain(used))
            .filter_map(|line| Some(serde_json::to_string(&line).ok()? + "\n"))
            .collect();
        // What cannot be shortened stays long.
        let _ = write_whole(file, text.as_bytes());
    }
    past
}

/// Either all of it is there afterwards, or what was there before.
fn write_whole(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let new = file.with_extension("new");
    let mut open = fs::File::create(&new)?;
    open.write_all(bytes)?;
    open.sync_all()?;
    drop(open);
    fs::rename(new, file)
}

impl Store {
    pub fn open(data: &Path) -> Self {
        let rights = fs::read(data.join("rights.json")).unwrap_or_default();
        let store = Self {
            data: data.into(),
            // Whatever cannot be read opens nothing.
            rights: Mutex::new(serde_json::from_slice(&rights).unwrap_or_default()),
            past: Mutex::new(read_past(&data.join("history.jsonl"))),
            count: AtomicU32::new(0),
        };
        store.clear_old();
        store
    }

    pub fn rights(&self) -> Rights {
        lock(&self.rights).clone()
    }

    pub fn set_rights(&self, rights: &Rights) -> Result<(), Refusal> {
        let mut own = lock(&self.rights);
        fs::create_dir_all(&self.data)?;
        let text = serde_json::to_vec_pretty(rights).map_err(std::io::Error::from)?;
        write_whole(&self.data.join("rights.json"), &text)?;
        *own = rights.clone();
        Ok(())
    }

    pub fn new_id(&self) -> String {
        let count = self.count.fetch_add(1, Ordering::Relaxed);
        format!("{:x}-{count:x}", now().as_millis())
    }

    /// Keeps a file as it is now. Its name here is for `kept`.
    pub fn keep(&self, bytes: &[u8]) -> Result<String, Refusal> {
        let folder = self.data.join("kept");
        fs::create_dir_all(&folder)?;
        let id = self.new_id();
        let mut file = fs::File::create_new(folder.join(&id))?;
        file.write_all(bytes)?;
        file.sync_all()?;
        self.clear_old();
        Ok(id)
    }

    pub fn kept(&self, id: &str) -> Result<Vec<u8>, Refusal> {
        fs::read(self.data.join("kept").join(id)).map_err(|_| Refusal::NotKept)
    }

    pub fn forget(&self, id: &str) {
        let _ = fs::remove_file(self.data.join("kept").join(id));
    }

    fn clear_old(&self) {
        let Ok(files) = fs::read_dir(self.data.join("kept")) else {
            return;
        };
        let mut files: Vec<_> = files
            .filter_map(|file| {
                let file = file.ok()?;
                let about = file.metadata().ok()?;
                Some((about.modified().ok()?, about.len(), file.path()))
            })
            .collect();
        // The newest first.
        files.sort_by(|a, b| b.cmp(a));
        let mut size = 0;
        for (at, length, path) in files {
            size += length;
            if size > MOST_KEPT || at.elapsed().is_ok_and(|age| age > DAYS) {
                let _ = fs::remove_file(path);
            }
        }
    }

    fn append(&self, line: &Line) {
        let Ok(text) = serde_json::to_string(line) else {
            return;
        };
        // What was done is done, even when it cannot be written down.
        let _ = fs::create_dir_all(&self.data);
        let file = (fs::OpenOptions::new().append(true).create(true))
            .open(self.data.join("history.jsonl"));
        if let Ok(mut file) = file {
            let _ = file.write_all((text + "\n").as_bytes());
        }
    }

    pub fn add(&self, mut record: Record) {
        record.id = self.new_id();
        record.at = now().as_millis() as u64;
        let mut past = lock(&self.past);
        self.append(&Line::Record(Box::new(record.clone())));
        past.records.push(record);
        let extra = past.records.len().saturating_sub(MOST_ENTRIES);
        past.records.drain(..extra);
    }

    /// How to take this back, if that was not done yet.
    pub fn undo_of(&self, id: &str) -> Option<Undo> {
        let past = lock(&self.past);
        if past.used.contains(id) {
            return None;
        }
        past.records
            .iter()
            .find(|record| record.id == id)?
            .undo
            .clone()
    }

    pub fn used(&self, id: &str) {
        let mut past = lock(&self.past);
        self.append(&Line::Used { used: id.into() });
        past.used.insert(id.into());
    }

    /// The newest first.
    pub fn history(&self) -> Vec<Entry> {
        let past = lock(&self.past);
        let possible = |undo: &Undo| match undo {
            Undo::Restore { kept, .. } => self.data.join("kept").join(kept).exists(),
            Undo::Return { place, .. } => place.exists(),
            Undo::Remove { .. } | Undo::Back { .. } => true,
        };
        let entry = |record: &Record| Entry {
            id: record.id.clone(),
            at: record.at,
            who: record.who.clone(),
            pc: record.pc.clone(),
            tool: record.tool.clone(),
            path: record.path.clone(),
            to: record.to.clone(),
            result: record.result.clone(),
            can_undo: !past.used.contains(&record.id) && record.undo.as_ref().is_some_and(possible),
        };
        past.records.iter().rev().map(entry).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_history_is_cut_and_half_a_line_does_not_hurt() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path());
        let record = |n: usize| Record {
            id: String::new(),
            at: 0,
            who: "x".into(),
            pc: "DESK".into(),
            tool: "read_file".into(),
            path: n.to_string(),
            to: None,
            result: "done".into(),
            undo: None,
        };
        for n in 0..MOST_ENTRIES * 2 {
            store.add(record(n));
        }
        store.append(&Line::Used { used: "x".into() });
        let file = dir.path().join("history.jsonl");
        let mut text = fs::read_to_string(&file).unwrap();
        text.push_str("{\"id\":\"half");
        fs::write(&file, text).unwrap();
        let again = Store::open(dir.path()).history();
        assert_eq!((again.len(), &*again[0].path), (MOST_ENTRIES, "3999"));
        let lines = fs::read_to_string(&file).unwrap().lines().count();
        assert_eq!(lines, MOST_ENTRIES);
    }
}
