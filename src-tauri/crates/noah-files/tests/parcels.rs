//! Files on their way to another PC: each side asks its own user's rights.
mod common;
use common::Pc;
use noah_files::Refusal;
use std::io::Read;

fn pack(pc: &Pc, name: &str) -> Vec<u8> {
    let mut parcel = Vec::new();
    pc.tools
        .parcel(&pc.path(name))
        .unwrap()
        .write(&mut parcel)
        .unwrap();
    parcel
}

fn receive(
    pc: &Pc,
    name: &str,
    hash: Option<&str>,
    mut parcel: &[u8],
) -> Result<serde_json::Value, Refusal> {
    pc.tools
        .receive("Claude", &pc.path(name), hash, &mut parcel)
}

#[test]
fn a_folder_arrives_as_it_was_but_without_secrets() {
    let (from, to) = (Pc::full(), Pc::full());
    from.put("open/p/a.txt", "a");
    from.put("open/p/sub/b.bin", vec![7; 300_000]);
    from.put("open/p/.env", "secret");
    std::fs::create_dir(from.path("open/p/empty")).unwrap();
    let done = receive(&to, "closed/new/q", None, &pack(&from, "open/p")).unwrap();
    assert_eq!(done["files"], 2);
    assert_eq!(done["left_out"].as_array().unwrap().len(), 1);
    assert_eq!(to.names("closed/new/q"), ["a.txt", "empty", "sub"]);
    assert_eq!(to.bytes("closed/new/q/sub/b.bin"), vec![7; 300_000]);
    let time = |pc: &Pc, name: &str| {
        std::fs::metadata(pc.path(name))
            .unwrap()
            .modified()
            .unwrap()
    };
    assert_eq!(time(&from, "open/p/a.txt"), time(&to, "closed/new/q/a.txt"));
    let came = &to.tools.history()[0];
    assert_eq!((&*came.tool, &*came.result), ("send_path", "done"));
    assert_eq!(
        (&*came.path, came.can_undo),
        (&*to.path("closed/new/q"), true)
    );
    to.tools.undo(&to.last(), false).unwrap();
    assert!(!to.has("closed/new"));
}

#[test]
fn rights_are_asked_on_both_sides() {
    let (some, full) = (Pc::with_folders(), Pc::full());
    let path = some.put("open/a", "a");
    assert_eq!(some.tools.parcel(&path).err(), Some(Refusal::NeedsFull));
    full.put("open/a", "a");
    let parcel = pack(&full, "open/a");
    assert_eq!(
        receive(&some, "open/b", None, &parcel),
        Err(Refusal::NeedsFull)
    );
    assert_eq!(
        receive(&Pc::new(), "open/b", None, &parcel),
        Err(Refusal::Off)
    );
    assert_eq!(
        receive(&full, "open/.env", None, &parcel),
        Err(Refusal::Protected)
    );
    full.put("open/b", "old");
    let Err(Refusal::Exists { hash: Some(hash) }) = receive(&full, "open/b", None, &parcel) else {
        panic!("it was replaced unasked");
    };
    assert_eq!(
        receive(&full, "open/b", Some("00"), &parcel),
        Err(Refusal::Stale)
    );
    receive(&full, "open/b", Some(&hash), &parcel).unwrap();
    assert_eq!(full.bytes("open/b"), b"a");
    full.tools.undo(&full.last(), false).unwrap();
    assert_eq!(full.bytes("open/b"), b"old");
    let secret = full.put("open/.env", "x");
    assert_eq!(full.tools.parcel(&secret).err(), Some(Refusal::Protected));
}

#[test]
fn a_parcel_that_breaks_off_leaves_nothing() {
    let (from, to) = (Pc::full(), Pc::full());
    from.put("open/p/a.txt", vec![1; 100_000]);
    from.put("open/p/b.txt", "b");
    let parcel = pack(&from, "open/p");
    for end in [0, 3, 50, 90_000, parcel.len() - 1] {
        assert_eq!(
            receive(&to, "open/x/q", None, &parcel[..end]),
            Err(Refusal::Lost),
            "{end}"
        );
        assert!(to.names("open").is_empty(), "{end}");
    }
}

#[test]
fn a_parcel_cannot_put_files_elsewhere() {
    let to = Pc::full();
    for name in [
        r"..\out",
        "../out",
        r"C:\out",
        "",
        "a:b",
        r"a\..\..\out",
        "CON",
        r"\out",
        "a\0b",
    ] {
        let head = serde_json::to_vec(
            &serde_json::json!({ "file": { "path": name, "size": 1, "modified": 0 } }),
        )
        .unwrap();
        let start = br#"{"folder":{"path":""}}"#;
        let mut parcel = (start.len() as u32).to_be_bytes().to_vec();
        parcel.extend(start);
        parcel.extend((head.len() as u32).to_be_bytes());
        parcel.extend(head);
        parcel.push(b'x');
        assert!(receive(&to, "open/q", None, &parcel).is_err(), "{name:?}");
        assert!(to.names("open").is_empty() && !to.has("out"), "{name:?}");
    }
    let length = u32::MAX.to_be_bytes();
    let mut endless = length.chain(std::io::repeat(b' ').take(50_000_000));
    let done = to
        .tools
        .receive("Claude", &to.path("open/q"), None, &mut endless);
    assert!(done.is_err());
}
