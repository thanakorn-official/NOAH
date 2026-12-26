//! Nothing gets out of the folders the user chose, and nothing gets at passwords and keys. Everything that
//! changes a file stays in a temporary folder; places of the real PC are only asked to be read.
mod common;
use common::{Pc, junction};
use noah_files::{Folder, Level, Refusal, Rights, Tools};
use serde_json::json;

#[test]
fn everything_is_off_until_the_user_chooses() {
    let pc = Pc::new();
    let file = pc.put("open/a.txt", "a");
    assert_eq!(pc.tools.rights(), Rights::default());
    for tool in Tools::list() {
        let name = tool["name"].as_str().unwrap();
        assert!(tool["annotations"]["readOnlyHint"].is_boolean(), "{name}");
        if name != "list_pcs" {
            let args = json!({ "path": file, "to": pc.path("open/b"), "text": "", "hash": "", "old_text": "a", "new_text": "b", "query": "a" });
            assert_eq!(pc.call(name, args), Err(Refusal::Off), "{name}");
        }
    }
    assert_eq!(pc.bytes("open/a.txt"), b"a");
}

#[test]
fn damaged_settings_mean_off() {
    let pc = Pc::with_folders();
    let again = Tools::open(&pc.root.join("data"), "DESK");
    assert_eq!(again.rights(), pc.tools.rights());
    std::fs::write(pc.path("data/rights.json"), "{half").unwrap();
    let again = Tools::open(&pc.root.join("data"), "DESK");
    assert_eq!(again.rights().level, Level::Off);
}

#[test]
fn whole_drives_and_windows_itself_are_no_folders_to_choose() {
    let pc = Pc::new();
    let windows = std::env::var("SystemRoot").unwrap();
    let programs = std::env::var("ProgramFiles").unwrap();
    let below = format!(r"{windows}\System32");
    let file = pc.put("open/a.txt", "a");
    let missing = pc.path("nothing");
    pc.put("closed/.ssh/x", "");
    let secret = pc.path("closed/.ssh");
    let own = pc.path("data");
    for path in [
        r"C:\",
        &windows,
        &below,
        &programs,
        &file,
        &missing,
        &secret,
        &own,
        r"\\localhost\share",
    ] {
        let folders = vec![Folder {
            path: path.into(),
            edit: false,
        }];
        let level = Level::Folders;
        assert!(
            pc.tools
                .set_rights(Rights {
                    level,
                    folders,
                    commands: false
                })
                .is_err(),
            "{path}"
        );
    }
    assert_eq!(pc.tools.rights().level, Level::Off);
}

#[test]
fn only_the_chosen_folders_are_open() {
    let pc = Pc::with_folders();
    let open = pc.put("open/a", "a");
    let shown = pc.put("shown/a", "a");
    let closed = pc.put("closed/a", "a");
    // One that only begins with the same letters.
    let beside = pc.put("open2/a", "a");
    for path in [
        &open,
        &shown,
        &open.to_uppercase(),
        &open.replace('\\', "/"),
    ] {
        assert!(pc.read(path).is_ok(), "{path}");
    }
    for path in [
        &closed,
        &beside,
        &pc.path("closed/none"),
        &pc.path("none"),
        r"C:\Windows\win.ini",
        r"C:\none",
        r"Q:\none",
    ] {
        assert_eq!(pc.read(path), Err(Refusal::Outside), "{path}");
        let look = json!({ "path": path, "query": "a" });
        assert_eq!(
            pc.call("list_files", look.clone()),
            Err(Refusal::Outside),
            "{path}"
        );
        assert_eq!(
            pc.call("search_files", look),
            Err(Refusal::Outside),
            "{path}"
        );
    }
    for name in ["closed/a", "closed/new", "open2/a", "new"] {
        assert_eq!(pc.write(name, "x"), Err(Refusal::Outside), "{name}");
    }
    assert_eq!(pc.write("shown/new", "x"), Err(Refusal::ReadOnly));
    assert_eq!(pc.edit("shown/a", "a", "b"), Err(Refusal::ReadOnly));
    assert_eq!(
        (pc.bytes("shown/a"), pc.bytes("closed/a")),
        (b"a".to_vec(), b"a".to_vec())
    );
}

#[test]
fn the_nearest_folder_counts() {
    let pc = Pc::new();
    pc.put("open/inner/a", "a");
    let folder = |name: &str, edit| Folder {
        path: pc.path(name),
        edit,
    };
    let folders = vec![folder("open", true), folder("open/inner", false)];
    let level = Level::Folders;
    pc.tools
        .set_rights(Rights {
            level,
            folders,
            commands: false,
        })
        .unwrap();
    assert_eq!(pc.edit("open/inner/a", "a", "b"), Err(Refusal::ReadOnly));
    assert!(pc.write("open/b", "b").is_ok());
}

#[test]
fn odd_ways_to_write_a_path_are_refused() {
    for pc in [Pc::with_folders(), Pc::full()] {
        pc.put("closed/secret.txt", "s");
        let file = pc.put("open/a.txt", "a");
        let open = pc.path("open");
        let drive = &file[..1];
        for path in [
            format!(r"{open}\..\closed\secret.txt"),
            format!(r"{open}\.\a.txt"),
            format!(r"{file}:stream"),
            format!(r"{file}::$DATA"),
            format!(r"{file}."),
            format!(r"{file} "),
            format!(r"\\?\{file}"),
            format!(r"\\.\{file}"),
            format!(r"\\localhost\{drive}$\{}", &file[3..]),
            format!(r"{open}\CON"),
            format!(r"{open}\nul.txt"),
            format!(r"{open}\Com1.log"),
            format!(r"{open}\a*"),
            format!("{open}\\a\0b"),
        ] {
            assert_eq!(pc.read(&path), Err(Refusal::BadPath), "{path:?}");
            let write = json!({ "path": path, "text": "x" });
            assert_eq!(
                pc.call("write_file", write),
                Err(Refusal::BadPath),
                "{path:?}"
            );
        }
        for path in [
            "",
            r"\Windows\win.ini",
            r"open\a.txt",
            "C:a.txt",
            "C:",
            "//localhost/c$/x",
        ] {
            assert_eq!(pc.read(path), Err(Refusal::BadPath), "{path:?}");
        }
        assert_eq!(pc.names("open"), ["a.txt"]);
    }
}

#[test]
fn links_do_not_lead_out() {
    let pc = Pc::with_folders();
    pc.put("closed/secret.txt", "s");
    junction(&pc.path("open/way"), &pc.path("closed"));
    for name in ["open/way/secret.txt", "open/way/new.txt"] {
        assert_eq!(pc.read(&pc.path(name)), Err(Refusal::Outside), "{name}");
        assert_eq!(pc.write(name, "x"), Err(Refusal::Outside), "{name}");
    }
    let open = json!({ "path": pc.path("open"), "depth": 5, "query": "s" });
    let listed = pc.call("list_files", open.clone()).unwrap();
    assert_eq!(listed["entries"].as_array().unwrap().len(), 1);
    assert_eq!(listed["entries"][0]["kind"], "link");
    let found = pc.call("search_files", open).unwrap();
    assert_eq!(found["matches"], json!([]));

    // Within the folder, a link is only another way to write the place.
    pc.put("open/real/a", "a");
    junction(&pc.path("open/other"), &pc.path("open/real"));
    let read = pc.read(&pc.path("open/other/a")).unwrap();
    assert_eq!(read["path"], pc.path("open/real/a"));

    // One that leads nowhere is not written through.
    pc.put("closed/gone/x", "");
    junction(&pc.path("open/lost"), &pc.path("closed/gone"));
    std::fs::remove_dir_all(pc.path("closed/gone")).unwrap();
    assert!(pc.write("open/lost", "x").is_err() && pc.write("open/lost/new", "x").is_err());
    assert_eq!(pc.names("closed"), ["secret.txt"]);

    // Windows lets only developers and administrators make these.
    let link = pc.path("open/link.txt");
    if std::os::windows::fs::symlink_file(pc.path("closed/secret.txt"), &link).is_ok() {
        assert_eq!(pc.read(&link), Err(Refusal::Outside));
        assert_eq!(pc.write("open/link.txt", "x"), Err(Refusal::Outside));
    } else {
        eprintln!("not tried: a symbolic link to a file");
    }
    assert_eq!(pc.bytes("closed/secret.txt"), b"s");
}

#[test]
fn a_folder_that_became_a_link_is_no_longer_the_chosen_one() {
    let pc = Pc::with_folders();
    pc.put("closed/secret.txt", "s");
    std::fs::remove_dir(pc.path("open")).unwrap();
    junction(&pc.path("open"), &pc.path("closed"));
    assert_eq!(pc.read(&pc.path("open/secret.txt")), Err(Refusal::Outside));
}

#[test]
fn short_names_are_the_same_place() {
    let pc = Pc::full();
    let long = pc.put("closed/.environment", "s");
    let ask = format!("for %f in (\"{long}\") do @echo %~sf");
    use std::os::windows::process::CommandExt;
    let short = std::process::Command::new("cmd")
        .raw_arg(format!("/c {ask}"))
        .output()
        .unwrap();
    let short = String::from_utf8_lossy(&short.stdout).trim().to_string();
    if short.contains('~') && !short.to_lowercase().ends_with(".environment") {
        assert_eq!(pc.read(&short), Err(Refusal::Protected), "{short}");
    } else {
        eprintln!("not tried: this drive has no short names");
    }
}

#[test]
fn passwords_and_keys_stay_closed_even_with_full_access() {
    for pc in [Pc::with_folders(), Pc::full()] {
        for name in [
            ".env",
            ".ENV.local",
            "sub/.env.production",
            "server.pem",
            "a.KEY",
            "a.pfx",
            "a.p12",
            "a.ppk",
            "a.jks",
            "debug.keystore",
            "a.kdbx",
            "id_rsa",
            "ID_ED25519",
            ".ssh/config",
            "x/.SSH/known_hosts",
            ".noah/note",
            ".git-credentials",
        ] {
            let path = pc.put(&format!("open/{name}"), "secret");
            let args =
                json!({ "path": path, "text": "x", "hash": "x", "old_text": "s", "new_text": "x" });
            for tool in ["read_file", "write_file", "edit_file"] {
                assert_eq!(
                    pc.call(tool, args.clone()),
                    Err(Refusal::Protected),
                    "{tool} {name}"
                );
            }
        }
        assert_eq!(pc.write("open/new/.env", "x"), Err(Refusal::Protected));
        for name in ["open/id_rsa.pub", "open/keys.txt", "open/environment.ts"] {
            assert!(pc.read(&pc.put(name, "p")).is_ok(), "{name}");
        }
        let open = json!({ "path": pc.path("open"), "depth": 9, "query": "secret" });
        let found = pc.call("search_files", open.clone()).unwrap();
        assert_eq!(found["matches"], json!([]));
        let listed = pc.call("list_files", open).unwrap().to_string();
        assert!(!listed.contains("known_hosts") && listed.contains(r#""protected":true"#));
    }
    // What NOAH itself keeps: the rights, the history and the originals.
    let pc = Pc::full();
    assert_eq!(
        pc.read(&pc.path("data/rights.json")),
        Err(Refusal::Protected)
    );
    assert_eq!(pc.write("data/rights.json", "{}"), Err(Refusal::Protected));
}

#[test]
fn full_access_does_not_carry_secrets_around() {
    let pc = Pc::full();
    let file = pc.put("open/project/.env", "secret");
    pc.put("open/project/a", "a");
    let folder = pc.path("open/project");
    let to = pc.path("open/else");
    for path in [&file, &folder, &pc.path("data")] {
        let args = json!({ "path": path, "to": to });
        assert_eq!(
            pc.call("move_path", args.clone()),
            Err(Refusal::Protected),
            "{path}"
        );
        assert_eq!(
            pc.call("delete_path", args),
            Err(Refusal::Protected),
            "{path}"
        );
    }
    assert_eq!(
        pc.call("copy_path", json!({ "path": file, "to": to })),
        Err(Refusal::Protected)
    );
    let copied = pc
        .call("copy_path", json!({ "path": folder, "to": to }))
        .unwrap();
    assert_eq!(
        (&copied["files"], &copied["left_out"]),
        (&json!(1), &json!([file]))
    );
    assert_eq!(pc.names("open/else"), ["a"]);
    let secret = json!({ "path": pc.path("open/project/a"), "to": pc.path("open/.env") });
    assert_eq!(pc.call("copy_path", secret), Err(Refusal::Protected));
}

#[test]
fn git_can_be_read_but_not_changed() {
    for pc in [Pc::with_folders(), Pc::full()] {
        let config = pc.put("open/.git/config", "[core]");
        let link = pc.put("open/tree/.git", "gitdir: x");
        assert!(pc.read(&config).is_ok() && pc.read(&link).is_ok());
        assert_eq!(pc.edit("open/.git/config", "core", "x"), Err(Refusal::Git));
        assert_eq!(pc.edit("open/tree/.git", "x", "y"), Err(Refusal::Git));
        assert_eq!(
            pc.write("open/.git/hooks/pre-commit", "x"),
            Err(Refusal::Git)
        );
    }
    let pc = Pc::full();
    pc.put("open/p/.git/config", "[core]");
    let git = json!({ "path": pc.path("open/p/.git") });
    assert_eq!(pc.call("delete_path", git), Err(Refusal::Git));
    // The whole project is another matter.
    let whole = json!({ "path": pc.path("open/p"), "to": pc.path("open/q") });
    assert!(pc.call("move_path", whole).is_ok());
    assert!(pc.has("open/q/.git/config"));
}

#[test]
fn chosen_folders_do_not_give_full_access() {
    let pc = Pc::with_folders();
    let args = json!({ "path": pc.put("open/a", "a"), "to": pc.path("open/b") });
    for tool in ["move_path", "copy_path", "delete_path", "make_folder"] {
        assert_eq!(
            pc.call(tool, args.clone()),
            Err(Refusal::NeedsFull),
            "{tool}"
        );
    }
    assert!(pc.has("open/a") && !pc.has("open/b"));
}
