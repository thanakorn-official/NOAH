//! Commands have a switch of their own, an end, and leave nothing running.
mod common;
use common::Pc;
use noah_files::{Folder, Level, Refusal, Rights};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

fn with(level: Level, commands: bool) -> Pc {
    let pc = Pc::new();
    let folders = vec![
        Folder {
            path: pc.path("open"),
            edit: true,
        },
        Folder {
            path: pc.path("shown"),
            edit: false,
        },
    ];
    pc.tools
        .set_rights(Rights {
            level,
            folders,
            commands,
        })
        .unwrap();
    pc
}

fn run(pc: &Pc, folder: &str, command: &str, seconds: u64) -> Result<Value, Refusal> {
    let args = json!({ "folder": pc.path(folder), "command": command, "timeout_seconds": seconds });
    pc.call("run_command", args)
}

#[test]
fn commands_need_their_own_switch() {
    assert_eq!(
        run(&with(Level::Full, false), "open", "echo a", 9),
        Err(Refusal::NoCommands)
    );
    assert_eq!(
        run(&with(Level::Off, true), "open", "echo a", 9),
        Err(Refusal::Off)
    );
    let pc = with(Level::Folders, true);
    assert_eq!(run(&pc, "closed", "echo a", 9), Err(Refusal::Outside));
    assert_eq!(run(&pc, "shown", "echo a", 9), Err(Refusal::ReadOnly));
    assert_eq!(run(&pc, "open/none", "echo a", 9), Err(Refusal::NotFound));
    assert!(matches!(
        run(&pc, "open", "  ", 9),
        Err(Refusal::Arguments { .. })
    ));
}

#[test]
fn a_command_says_what_came_of_it() {
    let pc = with(Level::Folders, true);
    let done = run(
        &pc,
        "open",
        "Set-Content a.txt 'x'; Write-Output 'สวัสดี \"quoted\"'; cmd /c 'echo wrong 1>&2 & exit 3'",
        60,
    )
    .unwrap();
    assert_eq!(
        (&done["exit_code"], &done["timed_out"]),
        (&json!(3), &json!(false))
    );
    assert_eq!(done["output"].as_str().unwrap().trim(), "สวัสดี \"quoted\"");
    assert!(done["errors"].as_str().unwrap().contains("wrong"), "{done}");
    assert!(pc.has("open/a.txt"));
    assert_eq!(
        run(&pc, "open", "Get-Item nothing-here", 60).unwrap()["exit_code"],
        1
    );
    // What was run may hold a password, so only the place is written down.
    let entry = &pc.tools.history()[1];
    assert_eq!(
        (&*entry.tool, &*entry.path),
        ("run_command", &*pc.path("open"))
    );
    let history = std::fs::read_to_string(pc.path("data/history.jsonl")).unwrap();
    assert!(!history.contains("Set-Content"));
}

#[test]
fn too_much_output_is_cut_in_the_middle() {
    let pc = with(Level::Folders, true);
    let done = run(&pc, "open", "'first'; 'x' * 300000; 'last'", 60).unwrap();
    let output = done["output"].as_str().unwrap();
    assert!(output.starts_with("first") && output.trim_end().ends_with("last"));
    assert!(output.len() < 70_000 && done["truncated"] == true);
}

/// The child would write the file a few seconds later if anything of it were left.
const LATER: &str = "Start-Process -NoNewWindow powershell '-NoProfile','-Command','Start-Sleep 4; Set-Content late.txt x'; Set-Content began.txt x; ";

#[test]
fn nothing_goes_on_after_the_end() {
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let pc = with(Level::Folders, true);
            let started = Instant::now();
            let done = run(&pc, "open", &format!("{LATER} Start-Sleep 30"), 3).unwrap();
            assert_eq!(
                (&done["timed_out"], &done["exit_code"]),
                (&json!(true), &Value::Null)
            );
            assert!(started.elapsed() < Duration::from_secs(10));
            std::thread::sleep(Duration::from_secs(6));
            assert!(!pc.has("open/late.txt"));
        });
        scope.spawn(|| {
            let pc = with(Level::Folders, true);
            run(&pc, "open", LATER, 60).unwrap();
            assert!(pc.has("open/began.txt"));
            std::thread::sleep(Duration::from_secs(6));
            assert!(!pc.has("open/late.txt"));
        });
        scope.spawn(|| {
            // Whoever asked has gone.
            let pc = with(Level::Folders, true);
            let gone = AtomicBool::new(false);
            let args = json!({ "folder": pc.path("open"), "command": "Start-Sleep 60", "timeout_seconds": 60 });
            let started = Instant::now();
            std::thread::scope(|scope| {
                scope.spawn(|| {
                    std::thread::sleep(Duration::from_secs(1));
                    gone.store(true, Ordering::Relaxed);
                });
                let done = pc.tools.call_until("Claude", "run_command", &args, &gone);
                assert_eq!(done, Err(Refusal::Lost));
            });
            assert!(started.elapsed() < Duration::from_secs(20));
        });
    });
}
