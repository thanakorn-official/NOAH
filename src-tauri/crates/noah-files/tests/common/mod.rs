#![allow(dead_code)]
use noah_files::{Bin, Folder, Level, Refusal, Rights, Tools};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use tempfile::TempDir;

/// A Recycle Bin in the temporary folder, so that a test never touches the user's own.
struct Basket {
    folder: PathBuf,
    count: AtomicU32,
}

impl Bin for Basket {
    fn put(&self, path: &Path) -> Result<PathBuf, Refusal> {
        assert!(path.starts_with(self.folder.parent().unwrap()), "{path:?}");
        std::fs::create_dir_all(&self.folder)?;
        let place = self
            .folder
            .join(self.count.fetch_add(1, Ordering::Relaxed).to_string());
        std::fs::rename(path, &place)?;
        Ok(place)
    }

    fn take(&self, place: &Path, back: &Path) -> Result<(), Refusal> {
        Ok(std::fs::rename(place, back)?)
    }
}

/// A PC of its own: `open` may be changed, `shown` only read, and `closed` is nobody's business.
pub struct Pc {
    pub tools: Tools,
    pub root: PathBuf,
    _dir: TempDir,
}

pub type Answer = Result<Value, Refusal>;

impl Pc {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        // The temporary folder may be written in its short form.
        let root = std::fs::canonicalize(dir.path()).unwrap();
        let root = PathBuf::from(root.to_str().unwrap().trim_start_matches(r"\\?\"));
        for folder in ["open", "shown", "closed"] {
            std::fs::create_dir(root.join(folder)).unwrap();
        }
        let bin = Basket {
            folder: root.join("bin"),
            count: AtomicU32::new(0),
        };
        let tools = Tools::with_bin(&root.join("data"), "DESK", Box::new(bin));
        Self {
            tools,
            root,
            _dir: dir,
        }
    }

    pub fn with_folders() -> Self {
        let pc = Self::new();
        let folder = |name: &str, edit| Folder {
            path: pc.path(name),
            edit,
        };
        let folders = vec![folder("open", true), folder("shown", false)];
        let level = Level::Folders;
        pc.tools
            .set_rights(Rights {
                level,
                folders,
                commands: false,
            })
            .unwrap();
        pc
    }

    pub fn full() -> Self {
        let pc = Self::new();
        let (level, folders) = (Level::Full, Vec::new());
        pc.tools
            .set_rights(Rights {
                level,
                folders,
                commands: false,
            })
            .unwrap();
        pc
    }

    /// Always below the temporary folder.
    pub fn path(&self, name: &str) -> String {
        self.root
            .join(name.replace('/', "\\"))
            .to_str()
            .unwrap()
            .into()
    }

    pub fn put(&self, name: &str, bytes: impl AsRef<[u8]>) -> String {
        let path = self.path(name);
        std::fs::create_dir_all(Path::new(&path).parent().unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
        path
    }

    pub fn bytes(&self, name: &str) -> Vec<u8> {
        std::fs::read(self.path(name)).unwrap()
    }

    pub fn has(&self, name: &str) -> bool {
        Path::new(&self.path(name)).exists()
    }

    pub fn call(&self, tool: &str, args: Value) -> Answer {
        self.tools.call("Claude", tool, &args)
    }

    pub fn read(&self, path: &str) -> Answer {
        self.call("read_file", json!({ "path": path }))
    }

    pub fn hash(&self, name: &str) -> String {
        self.read(&self.path(name)).unwrap()["hash"]
            .as_str()
            .unwrap()
            .into()
    }

    pub fn edit(&self, name: &str, old: &str, new: &str) -> Answer {
        let args = json!({ "path": self.path(name), "hash": self.hash(name), "old_text": old, "new_text": new });
        self.call("edit_file", args)
    }

    pub fn write(&self, name: &str, text: &str) -> Answer {
        self.call(
            "write_file",
            json!({ "path": self.path(name), "text": text }),
        )
    }

    pub fn names(&self, folder: &str) -> Vec<String> {
        let entries = std::fs::read_dir(self.path(folder)).unwrap();
        let mut names: Vec<_> = entries
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    /// The newest change.
    pub fn last(&self) -> String {
        self.tools.history().first().unwrap().id.clone()
    }
}

pub fn junction(at: &str, to: &str) {
    let mklink = ["/c", "mklink", "/J", at, to];
    let made = std::process::Command::new("cmd")
        .args(mklink)
        .output()
        .unwrap();
    assert!(made.status.success(), "{made:?}");
}
