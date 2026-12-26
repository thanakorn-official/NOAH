//! Two PCs in one: both in temporary folders, linked over 127.0.0.1.
use noah_files::{Folder, Level, Refusal, Rights, Tools};
use noah_pairs::{Options, Pairs, Problem};
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tempfile::TempDir;

struct Pc {
    pairs: Arc<Pairs>,
    tools: Arc<Tools>,
    root: PathBuf,
    _dir: TempDir,
}

impl Pc {
    fn new(name: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(dir.path()).unwrap();
        let root = PathBuf::from(root.to_str().unwrap().trim_start_matches(r"\\?\"));
        std::fs::create_dir(root.join("open")).unwrap();
        let tools = Arc::new(Tools::open(&root.join("data"), name));
        let pairs = Self::pairs(&root, &tools);
        Self {
            pairs,
            tools,
            root,
            _dir: dir,
        }
    }

    fn pairs(root: &std::path::Path, tools: &Arc<Tools>) -> Arc<Pairs> {
        let options = Options {
            at: Ipv4Addr::LOCALHOST,
            port: 0,
            every: Duration::from_millis(300),
        };
        Pairs::open(&root.join("data"), tools.clone(), options, || {})
    }

    fn allow(&self, level: Level, commands: bool) {
        let folders = vec![Folder {
            path: self.path("open"),
            edit: true,
        }];
        self.tools
            .set_rights(Rights {
                level,
                folders,
                commands,
            })
            .unwrap();
    }

    fn path(&self, name: &str) -> String {
        self.root
            .join(name.replace('/', "\\"))
            .to_str()
            .unwrap()
            .into()
    }

    fn put(&self, name: &str, bytes: impl AsRef<[u8]>) -> String {
        std::fs::create_dir_all(self.root.join(name).parent().unwrap()).unwrap();
        std::fs::write(self.path(name), bytes).unwrap();
        self.path(name)
    }

    fn call(&self, tool: &str, args: Value) -> Result<Value, Refusal> {
        self.pairs.call("claude", tool, &args)
    }

    fn invite(&self) -> (String, String) {
        let id = self.pairs.invite().unwrap();
        let key = self.pairs.key_of(&id).unwrap();
        (format!("127.0.0.1:{}", self.pairs.port().unwrap()), key)
    }
}

fn until(what: &str, mut is: impl FnMut() -> bool) {
    let started = Instant::now();
    while !is() {
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "waited for: {what}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn two() -> (Pc, Pc) {
    let (one, two) = (Pc::new("DESK"), Pc::new("LAPTOP"));
    let (address, key) = one.invite();
    two.pairs.join(&address, &key.to_lowercase()).unwrap();
    until("both know each other", || {
        [&one, &two]
            .iter()
            .all(|pc| pc.pairs.list().iter().all(|pair| pair.online))
    });
    (one, two)
}

#[test]
fn both_ways_work_and_the_owner_decides() {
    let (desk, laptop) = two();
    let far = laptop.put("open/a.txt", "hello");
    let read = |pc: &str| desk.call("read_file", json!({ "pc": pc, "path": far }));
    assert_eq!(read("LAPTOP"), Err(Refusal::Off));
    laptop.allow(Level::Folders, false);
    let seen = read("laptop").unwrap();
    assert_eq!(seen["text"], "hello");
    assert_eq!(read("OTHER"), Err(Refusal::UnknownPc));
    let edit = json!({ "pc": "LAPTOP", "path": far, "hash": seen["hash"], "old_text": "hello", "new_text": "bye" });
    desk.call("edit_file", edit).unwrap();
    assert_eq!(std::fs::read(&far).unwrap(), b"bye");
    let closed = json!({ "pc": "LAPTOP", "path": laptop.put("closed/x", "x") });
    assert_eq!(desk.call("read_file", closed), Err(Refusal::Outside));
    let theirs = &laptop.tools.history()[1];
    assert_eq!((&*theirs.who, theirs.can_undo), ("claude (DESK)", true));
    let ours = &desk.tools.history()[1];
    assert_eq!(
        (&*ours.pc, &*ours.path, ours.can_undo),
        ("LAPTOP", &*far, false)
    );

    let pcs = desk.call("list_pcs", json!({})).unwrap();
    let names: Vec<_> = pcs["pcs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|pc| (&pc["name"], &pc["here"], &pc["access"]))
        .collect();
    assert_eq!(
        names,
        [
            (&json!("DESK"), &json!(true), &json!("off")),
            (&json!("LAPTOP"), &json!(false), &json!("folders"))
        ]
    );

    // The one who was invited can ask as well.
    desk.allow(Level::Folders, false);
    let near = desk.put("open/b.txt", "b");
    assert_eq!(
        laptop
            .call("read_file", json!({ "pc": "DESK", "path": near }))
            .unwrap()["text"],
        "b"
    );
}

#[test]
fn files_travel_both_ways() {
    let (desk, laptop) = two();
    desk.put("open/p/a.bin", vec![5; 3_000_000]);
    desk.put("open/p/sub/b.txt", "b");
    let there =
        json!({ "path": desk.path("open/p"), "to_pc": "LAPTOP", "to": laptop.path("open/q") });
    assert_eq!(desk.call("send_path", there.clone()), Err(Refusal::Off));
    desk.allow(Level::Full, false);
    assert_eq!(desk.call("send_path", there.clone()), Err(Refusal::Off));
    laptop.allow(Level::Folders, false);
    assert_eq!(
        desk.call("send_path", there.clone()),
        Err(Refusal::NeedsFull)
    );
    laptop.allow(Level::Full, false);
    assert_eq!(desk.call("send_path", there.clone()).unwrap()["files"], 2);
    assert_eq!(
        std::fs::read(laptop.path("open/q/a.bin")).unwrap(),
        vec![5; 3_000_000]
    );
    assert_eq!(
        desk.call("send_path", there),
        Err(Refusal::Exists { hash: None })
    );

    let back = json!({ "pc": "LAPTOP", "path": laptop.path("open/q/sub/b.txt"), "to": desk.path("open/back.txt") });
    desk.call("send_path", back).unwrap();
    assert_eq!(std::fs::read(desk.path("open/back.txt")).unwrap(), b"b");
    let none =
        json!({ "pc": "LAPTOP", "path": laptop.path("open/none"), "to": desk.path("open/x") });
    assert_eq!(desk.call("send_path", none), Err(Refusal::NotFound));
    let same = json!({ "path": desk.path("open/p"), "to": desk.path("open/r") });
    assert!(matches!(
        desk.call("send_path", same),
        Err(Refusal::Arguments { .. })
    ));
}

#[test]
fn a_wrong_key_gets_nowhere() {
    let (desk, laptop, stranger) = (Pc::new("DESK"), Pc::new("LAPTOP"), Pc::new("STRANGER"));
    let (address, key) = desk.invite();
    let (_, other) = stranger.invite();
    assert_eq!(laptop.pairs.join(&address, &other), Err(Problem::WrongKey));
    assert_eq!(laptop.pairs.join(&address, "abc"), Err(Problem::BadKey));
    assert_eq!(
        laptop.pairs.join("127.0.0.1:1", &key),
        Err(Problem::NoAnswer)
    );
    assert_eq!(laptop.pairs.join("", &key), Err(Problem::BadAddress));
    assert_eq!(desk.pairs.join(&address, &key), Err(Problem::Known));
    assert!(laptop.pairs.list().is_empty() && laptop.pairs.port().is_none());
    assert!(desk.pairs.list()[0].waiting);
    laptop.pairs.join(&address, &key).unwrap();
    // Known now, so it is not shown again.
    until("it came", || !desk.pairs.list()[0].waiting);
    assert_eq!(desk.pairs.key_of(&desk.pairs.list()[0].id), None);
}

#[test]
fn the_key_is_never_written_down_plainly() {
    let (desk, laptop) = (Pc::new("DESK"), Pc::new("LAPTOP"));
    let (address, key) = desk.invite();
    laptop.pairs.join(&address, &key).unwrap();
    laptop.allow(Level::Folders, false);
    for pc in [&desk, &laptop] {
        let text = std::fs::read_to_string(pc.path("data/pairs.json")).unwrap();
        assert!(!text.contains(&key) && !text.contains(&key.replace('-', "")));
    }
    // It is still known after a start.
    drop(laptop.pairs);
    let pairs = Pc::pairs(&laptop.root, &laptop.tools);
    assert_eq!(pairs.list()[0].name.as_deref(), Some("DESK"));
    until("it is back", || pairs.list()[0].online);
    let file = laptop.root.join("open").join("a");
    std::fs::write(&file, "a").unwrap();
    // On another port, which the greeting told.
    until("it is reached", || {
        desk.call("read_file", json!({ "pc": "LAPTOP", "path": file }))
            .is_ok()
    });
}

#[test]
fn unpairing_ends_what_is_going_on() {
    let (desk, laptop) = two();
    laptop.allow(Level::Full, true);
    let folder = laptop.path("open");
    let started = Instant::now();
    std::thread::scope(|scope| {
        let long = scope.spawn(|| {
            let command = "Set-Content began x; Start-Sleep 20; Set-Content late x";
            let args = json!({ "pc": "LAPTOP", "folder": folder, "command": command, "timeout_seconds": 60 });
            desk.call("run_command", args)
        });
        until("it began", || laptop.root.join("open/began").exists());
        laptop.pairs.remove(&laptop.pairs.list()[0].id).unwrap();
        assert_eq!(long.join().unwrap(), Err(Refusal::Lost));
    });
    assert!(started.elapsed() < Duration::from_secs(15));
    until("the command ended", || {
        laptop
            .tools
            .history()
            .iter()
            .any(|entry| entry.tool == "run_command")
    });
    assert!(!laptop.root.join("open/late").exists());
    let again = desk.call("list_files", json!({ "pc": "LAPTOP", "path": folder }));
    assert_eq!(again, Err(Refusal::Offline));
    assert!(
        laptop.pairs.port().is_none(),
        "nobody is listened to any more"
    );
}

#[test]
fn a_command_ends_when_nobody_waits_for_it() {
    let (desk, laptop) = two();
    laptop.allow(Level::Full, true);
    let folder = laptop.path("open");
    let gone = std::sync::atomic::AtomicBool::new(false);
    let started = Instant::now();
    std::thread::scope(|scope| {
        let long = scope.spawn(|| {
            let command = "Set-Content began x; Start-Sleep 30; Set-Content late x";
            let args = json!({ "pc": "LAPTOP", "folder": folder, "command": command, "timeout_seconds": 60 });
            desk.pairs.call_until("chat", "run_command", &args, &gone)
        });
        until("it began", || laptop.root.join("open/began").exists());
        gone.store(true, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(long.join().unwrap(), Err(Refusal::Lost));
    });
    until("the command ended", || {
        let history = laptop.tools.history();
        history.iter().any(|entry| entry.tool == "run_command")
    });
    eprintln!(
        "ended after {:?} {:?}",
        started.elapsed(),
        laptop
            .tools
            .history()
            .iter()
            .map(|e| (e.tool.clone(), e.result.clone()))
            .collect::<Vec<_>>()
    );
    assert!(started.elapsed() < Duration::from_secs(25));
    assert!(!laptop.root.join("open/late").exists());
}

/// Lets through only so much, then the line is cut.
fn cut_after(to: String, most: usize) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for from in listener.incoming() {
            let (mut from, Ok(mut to)) = (from.unwrap(), TcpStream::connect(&to)) else {
                return;
            };
            let (mut back, mut out) = (to.try_clone().unwrap(), from.try_clone().unwrap());
            std::thread::spawn(move || std::io::copy(&mut back, &mut out));
            std::thread::spawn(move || {
                let mut part = [0; 4096];
                let mut left = most;
                while let Ok(length @ 1..) = from.read(&mut part) {
                    let length = length.min(left);
                    left -= length;
                    if length == 0 || to.write_all(&part[..length]).is_err() {
                        break;
                    }
                }
                let _ = (to.shutdown(Shutdown::Both), from.shutdown(Shutdown::Both));
            });
        }
    });
    address
}

#[test]
fn a_line_that_breaks_leaves_nothing_half_done() {
    let (desk, laptop) = (Pc::new("DESK"), Pc::new("LAPTOP"));
    let (address, key) = laptop.invite();
    desk.pairs.join(&cut_after(address, 500_000), &key).unwrap();
    desk.allow(Level::Full, false);
    laptop.allow(Level::Full, false);
    let path = desk.put("open/big", vec![1; 4_000_000]);
    let args = json!({ "path": path, "to_pc": "LAPTOP", "to": laptop.path("open/new/big") });
    let done = desk.call("send_path", args);
    assert_eq!(done, Err(Refusal::Lost));
    until("it is cleared", || {
        std::fs::read_dir(laptop.path("open")).unwrap().count() == 0
    });
}

#[test]
fn a_pc_that_is_away_is_shown_as_such() {
    let (desk, laptop) = two();
    let root = laptop.path("open");
    drop(laptop);
    let pcs = desk.call("list_pcs", json!({})).unwrap();
    assert_eq!(
        pcs["pcs"][1],
        json!({ "name": "LAPTOP", "here": false, "online": false })
    );
    assert_eq!(
        desk.call("list_files", json!({ "pc": "LAPTOP", "path": root })),
        Err(Refusal::Offline)
    );
    until("it is seen", || !desk.pairs.list()[0].online);
}

#[test]
fn what_is_not_ours_is_not_answered() {
    let (desk, _laptop) = two();
    let mut stream = TcpStream::connect(("127.0.0.1", desk.pairs.port().unwrap())).unwrap();
    stream.write_all(b"GET / HTTP/1.1\r\n\r\n").unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(12)))
        .unwrap();
    let mut answer = Vec::new();
    let _ = stream.read_to_end(&mut answer);
    assert!(answer.is_empty());
}
