//! Reading, changing and taking back.
mod common;
use common::Pc;
use noah_files::{Level, Refusal, Rights, Tools};
use serde_json::{Value, json};
use std::os::windows::fs::OpenOptionsExt;

fn wrong(answer: &Result<Value, Refusal>) -> bool {
    matches!(answer, Err(Refusal::Arguments { .. }))
}

#[test]
fn every_tool_says_what_it_takes() {
    let pc = Pc::full();
    let list = Tools::list();
    let names: Vec<_> = list
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    let all = [
        "list_pcs",
        "list_files",
        "search_files",
        "read_file",
        "edit_file",
        "write_file",
        "make_folder",
        "copy_path",
        "move_path",
        "delete_path",
    ];
    assert_eq!(names, all);
    for (tool, name) in list.iter().zip(names) {
        assert_eq!(tool["inputSchema"]["type"], "object");
        let takes_pc = tool["inputSchema"]["properties"].get("pc").is_some();
        assert_eq!(takes_pc, name != "list_pcs");
        assert!(
            name == "list_pcs" || wrong(&pc.call(name, json!({}))),
            "{name}"
        );
    }
    assert_eq!(
        pc.call("format_drive", json!({})),
        Err(Refusal::UnknownTool)
    );
    let ask = |name: &str| pc.call("list_files", json!({ "pc": name, "path": pc.path("open") }));
    assert_eq!(ask("OTHER"), Err(Refusal::UnknownPc));
    assert!(ask("desk").is_ok());
}

#[test]
fn list_pcs_says_what_is_open() {
    let pcs = |pc: &Pc| pc.call("list_pcs", json!({})).unwrap()["pcs"][0].clone();
    let off =
        json!({ "name": "DESK", "here": true, "online": true, "access": "off", "folders": [] });
    assert_eq!(pcs(&Pc::new()), off);
    let pc = Pc::with_folders();
    let folders = json!([{ "path": pc.path("open"), "edit": true }, { "path": pc.path("shown"), "edit": false }]);
    assert_eq!(pcs(&pc)["folders"], folders);
    let full = pcs(&Pc::full());
    assert_eq!(full["access"], "full");
    assert!(full["drives"].as_array().unwrap().contains(&json!(r"C:\")));
}

#[test]
fn a_file_is_read_in_parts() {
    let pc = Pc::with_folders();
    let text: String = (1..=2500).map(|n| format!("line {n}\r\n")).collect();
    let path = pc.put("open/long.txt", &text);
    let first = pc.read(&path).unwrap();
    assert_eq!(
        (&first["lines"], &first["truncated"], &first["next_line"]),
        (&json!(2500), &json!(true), &json!(2001))
    );
    assert_eq!(
        (&first["newline"], &first["encoding"]),
        (&json!("crlf"), &json!("utf-8"))
    );
    assert!(
        first["text"]
            .as_str()
            .unwrap()
            .starts_with("line 1\nline 2\n")
    );
    let rest = pc
        .call("read_file", json!({ "path": path, "start_line": 2001 }))
        .unwrap();
    assert_eq!(
        (&rest["truncated"], &rest["hash"]),
        (&json!(false), &first["hash"])
    );
    let text = rest["text"].as_str().unwrap();
    assert!(text.starts_with("line 2001\n") && text.ends_with("line 2500\n"));
    let wide = pc
        .read(&pc.put("open/wide.txt", "ก".repeat(200_000)))
        .unwrap();
    assert!(wide["truncated"] == true && wide["text"].as_str().unwrap().len() <= 256 * 1024);
    assert_eq!(pc.read(&pc.put("open/empty", "")).unwrap()["text"], "");
    assert_eq!(pc.read(&pc.path("open")), Err(Refusal::NotAFile));
    assert_eq!(pc.read(&pc.path("open/none")), Err(Refusal::NotFound));
    assert_eq!(
        pc.read(&pc.put("open/a.png", b"\x89PNG\0\0")),
        Err(Refusal::NotText)
    );
    // Thai in the old encoding of Windows.
    assert_eq!(
        pc.read(&pc.put("open/old.txt", [0xa1, 0xd2, 0xc3])),
        Err(Refusal::NotText)
    );
    let huge = pc.put("open/huge", vec![b'a'; 11 * 1024 * 1024]);
    assert_eq!(pc.read(&huge), Err(Refusal::TooLarge));
}

#[test]
fn an_edit_keeps_everything_else_as_it_was() {
    let pc = Pc::with_folders();
    let utf16 = |text: &str, big: bool| -> Vec<u8> {
        let units = std::iter::once(0xfeff).chain(text.encode_utf16());
        units
            .flat_map(|unit| {
                if big {
                    unit.to_be_bytes()
                } else {
                    unit.to_le_bytes()
                }
            })
            .collect()
    };
    let cases: [(&str, Vec<u8>, Vec<u8>); 6] = [
        ("lf", b"one\ntwo\nthree".into(), b"one\n2\nII\nthree".into()),
        (
            "crlf",
            b"one\r\ntwo\r\nthree\r\n".into(),
            b"one\r\n2\r\nII\r\nthree\r\n".into(),
        ),
        (
            "bom",
            b"\xef\xbb\xbfone\r\ntwo\r\n".into(),
            b"\xef\xbb\xbfone\r\n2\r\nII\r\n".into(),
        ),
        (
            "mixed",
            b"a\none\r\ntwo\r\nz\n".into(),
            b"a\none\r\n2\r\nII\r\nz\n".into(),
        ),
        (
            "le",
            utf16("ก\r\none\r\ntwo\r\n", false),
            utf16("ก\r\none\r\n2\r\nII\r\n", false),
        ),
        ("be", utf16("one\ntwo\n", true), utf16("one\n2\nII\n", true)),
    ];
    for (name, before, after) in cases {
        let name = format!("open/{name}");
        pc.put(&name, &before);
        let done = pc.edit(&name, "one\ntwo", "one\n2\r\nII").unwrap();
        assert_eq!(pc.bytes(&name), after, "{name}");
        assert_eq!(done["hash"], pc.hash(&name));
    }
}

#[test]
fn an_edit_needs_one_place_and_the_newest_hash() {
    let pc = Pc::with_folders();
    pc.put("open/a", "aaa b\nb c");
    assert_eq!(pc.edit("open/a", "x", "y"), Err(Refusal::NoMatch));
    assert_eq!(pc.edit("open/a", "b", "y"), Err(Refusal::ManyMatches));
    // They overlap.
    assert_eq!(pc.edit("open/a", "aa", "y"), Err(Refusal::ManyMatches));
    assert!(wrong(&pc.edit("open/a", "", "y")) && wrong(&pc.edit("open/a", "c", "c")));
    let mut late = json!({ "path": pc.path("open/a"), "hash": pc.hash("open/a"), "old_text": "c", "new_text": "d" });
    pc.put("open/a", "changed by the user: c");
    assert_eq!(pc.call("edit_file", late.clone()), Err(Refusal::Stale));
    late.as_object_mut().unwrap().remove("hash");
    assert!(wrong(&pc.call("edit_file", late)));
    assert_eq!(pc.bytes("open/a"), b"changed by the user: c");
}

#[test]
fn a_new_file_never_covers_an_old_one() {
    let pc = Pc::with_folders();
    pc.write("open/deep/er/new.txt", "สวัสดี\n").unwrap();
    assert_eq!(pc.bytes("open/deep/er/new.txt"), "สวัสดี\n".as_bytes());
    assert_eq!(
        pc.write("open/deep/er/new.txt", "x"),
        Err(Refusal::Exists { hash: None })
    );
    assert_eq!(pc.write("open/deep", "x"), Err(Refusal::NotAFile));
    assert_eq!(
        pc.write("open/deep/er/new.txt/below", "x"),
        Err(Refusal::NotAFolder)
    );
    let over = |hash: &str| {
        pc.call(
            "write_file",
            json!({ "path": pc.path("open/w.txt"), "text": "x\ny\n", "hash": hash }),
        )
    };
    assert_eq!(over("00"), Err(Refusal::NotFound));
    pc.put("open/w.txt", b"\xef\xbb\xbfold\r\n");
    assert_eq!(over("00"), Err(Refusal::Stale));
    over(&pc.hash("open/w.txt")).unwrap();
    assert_eq!(pc.bytes("open/w.txt"), b"\xef\xbb\xbfx\r\ny\r\n");
    assert_eq!(pc.names("open"), ["deep", "w.txt"]);
}

#[test]
fn of_many_changes_at_once_only_one_counts() {
    let pc = Pc::with_folders();
    pc.put("open/a", "0");
    let hash = pc.hash("open/a");
    let edit = |n: u32| {
        let args = json!({ "path": pc.path("open/a"), "hash": hash, "old_text": "0", "new_text": n.to_string() });
        pc.call("edit_file", args)
    };
    let done: Vec<_> = std::thread::scope(|scope| {
        let edit = &edit;
        let threads: Vec<_> = (1..=12).map(|n| scope.spawn(move || edit(n))).collect();
        threads
            .into_iter()
            .map(|thread| thread.join().unwrap())
            .collect()
    });
    assert_eq!(done.iter().filter(|answer| answer.is_ok()).count(), 1);
    assert!(
        done.iter()
            .all(|answer| matches!(answer, Ok(_) | Err(Refusal::Stale))),
        "{done:?}"
    );
    assert_eq!(pc.names("open"), ["a"]);
}

#[test]
fn those_who_read_again_all_get_their_turn() {
    let pc = Pc::with_folders();
    let path = pc.put("open/count", "0");
    let add = || {
        let now = pc.read(&path).unwrap();
        let next = now["text"].as_str().unwrap().parse::<u32>().unwrap() + 1;
        pc.call(
            "write_file",
            json!({ "path": path, "hash": now["hash"], "text": next.to_string() }),
        )
    };
    std::thread::scope(|scope| {
        for _ in 0..6 {
            scope.spawn(|| {
                for _ in 0..5 {
                    while let Err(why) = add() {
                        assert_eq!(why, Refusal::Stale);
                    }
                }
            });
        }
    });
    assert_eq!(pc.bytes("open/count"), b"30");
}

#[test]
fn a_file_that_another_program_writes_is_left_alone() {
    let pc = Pc::with_folders();
    let path = pc.put("open/a", "a");
    let args = json!({ "path": path, "hash": pc.hash("open/a"), "old_text": "a", "new_text": "b" });
    let busy = std::fs::OpenOptions::new()
        .write(true)
        .share_mode(7)
        .open(&path)
        .unwrap();
    assert_eq!(pc.call("edit_file", args.clone()), Err(Refusal::Busy));
    drop(busy);
    assert!(pc.call("edit_file", args).is_ok());
}

#[test]
fn without_a_copy_of_the_original_nothing_is_changed() {
    let pc = Pc::with_folders();
    pc.put("open/a", "a");
    // A file stands where the originals are to be kept.
    pc.put("data/kept", "in the way");
    assert!(pc.edit("open/a", "a", "b").is_err());
    assert_eq!(
        (pc.bytes("open/a"), pc.names("open")),
        (b"a".to_vec(), vec!["a".to_string()])
    );
}

#[test]
fn a_file_that_must_not_be_written_stays_whole() {
    let pc = Pc::with_folders();
    let path = pc.put("open/a", "a");
    let set = |on| {
        let mut rights = std::fs::metadata(&path).unwrap().permissions();
        rights.set_readonly(on);
        std::fs::set_permissions(&path, rights).unwrap();
    };
    set(true);
    let done = pc.edit("open/a", "a", "b");
    set(false);
    assert!(matches!(done, Err(Refusal::Disk { .. })), "{done:?}");
    assert_eq!(
        (pc.bytes("open/a"), pc.names("open")),
        (b"a".to_vec(), vec!["a".to_string()])
    );
}

#[test]
fn long_answers_say_that_they_were_cut() {
    let pc = Pc::with_folders();
    for n in 0..520 {
        pc.put(&format!("open/many/{n:03}.txt"), "needle\nneedle\nother\n");
    }
    let listed = pc
        .call("list_files", json!({ "path": pc.path("open/many") }))
        .unwrap();
    assert_eq!(
        (
            listed["entries"].as_array().unwrap().len(),
            &listed["truncated"]
        ),
        (500, &json!(true))
    );
    let find = |mut args: Value| {
        args["path"] = pc.path("open").into();
        let found = pc.call("search_files", args).unwrap();
        (
            found["matches"].as_array().unwrap().clone(),
            found["truncated"] == true,
        )
    };
    let (found, cut) = find(json!({ "query": "NEEDLE" }));
    assert_eq!((found.len(), cut), (200, true));
    let (few, cut) = find(json!({ "query": "other", "name": "00?.txt" }));
    assert_eq!((few.len(), cut), (10, false));
    assert_eq!(
        few[0],
        json!({ "path": pc.path("open/many/000.txt"), "line": 3, "text": "other" })
    );
    assert!(
        find(json!({ "query": "NEEDLE", "match_case": true }))
            .0
            .is_empty()
    );
    assert_eq!(find(json!({ "name": "51*" })).0.len(), 10);
}

#[test]
fn the_history_says_who_did_what_and_nothing_of_the_text() {
    let pc = Pc::with_folders();
    pc.put("open/a", "very private");
    pc.edit("open/a", "private", "public words").unwrap();
    let closed = pc.put("closed/b", "b");
    let _ = pc
        .tools
        .call("Codex", "read_file", &json!({ "path": closed }));
    let history = pc.tools.history();
    let seen: Vec<_> = history
        .iter()
        .map(|entry| (&*entry.who, &*entry.tool, &*entry.result))
        .collect();
    let all = [
        ("Codex", "read_file", "outside"),
        ("Claude", "edit_file", "done"),
        ("Claude", "read_file", "done"),
    ];
    assert_eq!(seen, all);
    assert_eq!(
        (&*history[1].path, &*history[1].pc),
        (&*pc.path("open/a"), "DESK")
    );
    assert!(history[1].can_undo && !history[0].can_undo && history[1].at > 1_700_000_000_000);
    let file = std::fs::read_to_string(pc.path("data/history.jsonl")).unwrap();
    assert!(!file.contains("private") && !file.contains("public words"));
    let again = Tools::open(&pc.root.join("data"), "DESK").history();
    assert_eq!(again.len(), 3);
}

#[test]
fn a_change_is_taken_back_once() {
    let pc = Pc::with_folders();
    pc.put("open/a", b"\xef\xbb\xbfone\r\n");
    pc.edit("open/a", "one", "two").unwrap();
    let id = pc.last();
    pc.tools.undo(&id, false).unwrap();
    assert_eq!(pc.bytes("open/a"), b"\xef\xbb\xbfone\r\n");
    assert_eq!(pc.tools.undo(&id, false), Err(Refusal::NotKept));
    // Taking back can itself be taken back.
    pc.tools.undo(&pc.last(), false).unwrap();
    assert_eq!(pc.bytes("open/a"), b"\xef\xbb\xbftwo\r\n");
    assert_eq!(pc.tools.undo("nothing", true), Err(Refusal::NotKept));
}

#[test]
fn what_the_user_changed_since_is_not_taken_back_unasked() {
    let pc = Pc::with_folders();
    pc.put("open/a", "one");
    pc.edit("open/a", "one", "two").unwrap();
    let id = pc.last();
    pc.put("open/a", "three, by the user");
    assert_eq!(pc.tools.undo(&id, false), Err(Refusal::Stale));
    assert_eq!(pc.bytes("open/a"), b"three, by the user");
    pc.tools.undo(&id, true).unwrap();
    assert_eq!(pc.bytes("open/a"), b"one");
    // Even that is not lost.
    pc.tools.undo(&pc.last(), false).unwrap();
    assert_eq!(pc.bytes("open/a"), b"three, by the user");
}

#[test]
fn the_user_can_take_back_when_the_ai_is_shut_out() {
    let pc = Pc::with_folders();
    pc.put("open/a", "one");
    pc.edit("open/a", "one", "two").unwrap();
    let id = pc.last();
    pc.tools
        .set_rights(Rights {
            level: Level::Off,
            folders: Vec::new(),
        })
        .unwrap();
    pc.tools.undo(&id, false).unwrap();
    assert_eq!(pc.bytes("open/a"), b"one");
}

#[test]
fn a_new_file_that_is_taken_back_goes_with_its_folders() {
    let pc = Pc::with_folders();
    pc.write("open/x/y/a.txt", "a").unwrap();
    let id = pc.last();
    pc.put("open/x/y/a.txt", "by the user");
    assert_eq!(pc.tools.undo(&id, false), Err(Refusal::Stale));
    pc.put("open/x/y/a.txt", "a");
    pc.tools.undo(&id, false).unwrap();
    assert!(pc.names("open").is_empty());
    pc.tools.undo(&pc.last(), false).unwrap();
    assert_eq!(pc.bytes("open/x/y/a.txt"), b"a");
}

#[test]
fn full_access_moves_copies_and_makes_folders() {
    let pc = Pc::full();
    let call = |tool: &str, from: &str, to: &str| {
        pc.call(tool, json!({ "path": pc.path(from), "to": pc.path(to) }))
    };
    pc.put("open/p/a.txt", "a");
    pc.put("open/p/sub/b.bin", b"\0\x01");
    call("copy_path", "open/p", "closed/copy").unwrap();
    assert_eq!(pc.bytes("closed/copy/sub/b.bin"), b"\0\x01");
    call("move_path", "open/p/a.txt", "closed/new/A.txt").unwrap();
    assert!(!pc.has("open/p/a.txt") && pc.bytes("closed/new/A.txt") == b"a");
    // Only the case changes.
    call("move_path", "closed/new/A.txt", "closed/new/a.txt").unwrap();
    assert_eq!(pc.names("closed/new"), ["a.txt"]);
    pc.call("make_folder", json!({ "path": pc.path("open/m/n") }))
        .unwrap();
    assert!(pc.has("open/m/n"));
    let again = pc.call("make_folder", json!({ "path": pc.path("open/m") }));
    assert_eq!(again, Err(Refusal::Exists { hash: None }));

    for tool in ["copy_path", "move_path"] {
        assert_eq!(call(tool, "open/none", "open/z"), Err(Refusal::NotFound));
        assert!(wrong(&call(tool, "open", "open/inside/itself")), "{tool}");
        assert_eq!(
            call(tool, "closed/copy/a.txt", "open/m"),
            Err(Refusal::Exists { hash: None })
        );
        let covers = call(tool, "closed/copy/a.txt", "open/p/sub/b.bin");
        assert!(
            matches!(covers, Err(Refusal::Exists { hash: Some(_) })),
            "{tool}"
        );
    }
    assert_eq!(pc.bytes("open/p/sub/b.bin"), b"\0\x01");
}

#[test]
fn what_was_deleted_moved_or_replaced_comes_back() {
    let pc = Pc::full();
    let undo = || pc.tools.undo(&pc.last(), false);
    pc.put("open/d/a.txt", "a");
    pc.put("open/d/sub/b.txt", "b");
    pc.call("delete_path", json!({ "path": pc.path("open/d") }))
        .unwrap();
    assert!(!pc.has("open/d"));
    // Something new stands there.
    pc.put("open/d", "in the way");
    assert_eq!(undo(), Err(Refusal::Exists { hash: None }));
    std::fs::remove_file(pc.path("open/d")).unwrap();
    undo().unwrap();
    assert_eq!(
        (pc.bytes("open/d/a.txt"), pc.bytes("open/d/sub/b.txt")),
        (b"a".to_vec(), b"b".to_vec())
    );

    pc.call(
        "move_path",
        json!({ "path": pc.path("open/d"), "to": pc.path("closed/e") }),
    )
    .unwrap();
    undo().unwrap();
    assert!(pc.has("open/d/a.txt") && !pc.has("closed/e"));

    pc.put("open/old.bin", b"\0old");
    let mut over = json!({ "path": pc.path("open/d/a.txt"), "to": pc.path("open/old.bin") });
    let Err(Refusal::Exists { hash: Some(hash) }) = pc.call("move_path", over.clone()) else {
        panic!("it was replaced unasked");
    };
    over["replace_hash"] = "00".into();
    assert_eq!(pc.call("move_path", over.clone()), Err(Refusal::Stale));
    over["replace_hash"] = hash.into();
    pc.call("move_path", over).unwrap();
    assert_eq!(pc.bytes("open/old.bin"), b"a");
    undo().unwrap();
    assert_eq!(
        (pc.bytes("open/old.bin"), pc.bytes("open/d/a.txt")),
        (b"\0old".to_vec(), b"a".to_vec())
    );

    pc.call(
        "copy_path",
        json!({ "path": pc.path("open/d"), "to": pc.path("closed/f") }),
    )
    .unwrap();
    let copied = pc.last();
    let more = pc.put("closed/f/more.txt", "by the user");
    assert_eq!(pc.tools.undo(&copied, false), Err(Refusal::Stale));
    std::fs::remove_file(more).unwrap();
    pc.tools.undo(&copied, false).unwrap();
    assert!(!pc.has("closed/f"));
}
