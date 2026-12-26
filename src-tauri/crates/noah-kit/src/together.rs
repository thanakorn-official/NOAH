//! One icon beside the clock for all programs. While NOAH runs it shows them in its own card and holds a
//! mark for each; a program that sees its mark hides its own icon. The marks are named events of Windows,
//! which go with the process that holds them: however NOAH ends, every icon comes back by itself.
//!
//! A program calls `follow` once its icon stands and `say` with what the icon says, and lets `order` read what
//! another copy of it was started with. NOAH does the rest.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;
use tauri::{AppHandle, PhysicalPosition, PhysicalSize, Rect};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Threading::{CreateEventW, OpenEventW, SYNCHRONIZATION_SYNCHRONIZE};
use windows::core::HSTRING;

const CARD: &str = "--card";
const QUIT: &str = "--quit";
/// NOAH comes and goes seldom, and looking costs nothing.
const LOOK_EVERY: Duration = Duration::from_secs(1);

/// The program that this process is, by its id in NOAH.
static ME: OnceLock<&'static str> = OnceLock::new();

/// A mark on this PC, for the user who is signed in, as long as this lives.
pub struct Mark(HANDLE);

// SAFETY: a handle to an event belongs to the process, not to a thread.
unsafe impl Send for Mark {}
unsafe impl Sync for Mark {}

impl Drop for Mark {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

fn mark(name: &str) -> Option<Mark> {
    unsafe { CreateEventW(None, true, false, &HSTRING::from(name)) }
        .ok()
        .map(Mark)
}

fn is_marked(name: &str) -> bool {
    unsafe { OpenEventW(SYNCHRONIZATION_SYNCHRONIZE, false, &HSTRING::from(name)) }
        .map(|event| drop(Mark(event)))
        .is_ok()
}

fn held(id: &str) -> String {
    format!(r"Local\app.noah.hub.tray.{id}")
}

fn open(id: &str) -> String {
    format!(r"Local\app.noah.hub.open.{id}")
}

/// NOAH shows this program from now on, until the mark is dropped.
pub fn hold(id: &str) -> Option<Mark> {
    mark(&held(id))
}

/// Whether this program is open and can leave its icon to NOAH.
pub fn is_open(id: &str) -> bool {
    is_marked(&open(id))
}

fn folder() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|folder| PathBuf::from(folder).join("app.noah.hub"))
}

fn note(folder: &Path, id: &str) -> PathBuf {
    folder.join("tray").join(format!("{id}.txt"))
}

fn write(folder: &Path, id: &str, text: &str) {
    // Without NOAH there is nobody to read it.
    if folder.is_dir() && std::fs::create_dir_all(folder.join("tray")).is_ok() {
        let _ = std::fs::write(note(folder, id), text);
    }
}

fn read(folder: &Path, id: &str) -> Option<String> {
    let text = std::fs::read_to_string(note(folder, id)).ok()?;
    Some(text.trim().to_string()).filter(|text| !text.is_empty())
}

/// What the icon of this program says, for NOAH to show.
pub fn say(text: &str) {
    if let (Some(id), Some(folder)) = (ME.get(), folder()) {
        write(&folder, id, text);
    }
}

/// What the icon of a program said last.
pub fn said(id: &str) -> Option<String> {
    read(&folder()?, id)
}

/// Hides the icon `tray` of this program while NOAH shows it, and shows it again after that.
pub fn follow(app: &AppHandle, tray: &'static str, id: &'static str) {
    if ME.set(id).is_err() {
        return;
    }
    // What was said before this start is old.
    say("");
    let app = app.clone();
    let show = move |on: bool| {
        app.tray_by_id(tray)
            .is_some_and(|tray| tray.set_visible(on).is_ok())
    };
    let mut hidden = is_marked(&held(id)) && show(false);
    std::thread::spawn(move || {
        let _open = mark(&open(id));
        loop {
            std::thread::sleep(LOOK_EVERY);
            let now = is_marked(&held(id));
            if now != hidden && show(!now) {
                hidden = now;
            }
        }
    });
}

/// What another copy of a program was started for.
#[derive(Debug, Clone, Copy)]
pub enum Order {
    Window,
    /// The card, beside the icon that is here.
    Card(Rect),
    Quit,
}

pub fn order(args: &[String]) -> Order {
    let after = |name: &str| args.iter().position(|arg| arg == name);
    if after(QUIT).is_some() {
        return Order::Quit;
    }
    let place = after(CARD).and_then(|at| {
        let (x, y) = (args.get(at + 1)?, args.get(at + 2)?);
        Some(PhysicalPosition::new(
            x.parse::<i32>().ok()?,
            y.parse::<i32>().ok()?,
        ))
    });
    place.map_or(Order::Window, |position| {
        Order::Card(Rect {
            position: position.into(),
            size: PhysicalSize::new(0, 0).into(),
        })
    })
}

/// The arguments for a copy that asks the open one for its card, beside an icon in the middle of this.
pub fn for_card((x, y): (f64, f64)) -> [String; 3] {
    [CARD.into(), (x as i32).to_string(), (y as i32).to_string()]
}

pub fn for_quit() -> [String; 1] {
    [QUIT.into()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_is_there_as_long_as_it_is_held() {
        let id = format!("test-{}", std::process::id());
        assert!(!is_marked(&held(&id)));
        let mark = hold(&id).unwrap();
        // Held twice for a moment, as when NOAH starts anew.
        let again = hold(&id).unwrap();
        drop(mark);
        assert!(is_marked(&held(&id)) && !is_open(&id));
        drop(again);
        assert!(!is_marked(&held(&id)));
    }

    #[test]
    fn an_order_comes_through_the_arguments() {
        let args = |args: &[String]| [&["program.exe".to_string()], args].concat();
        assert!(matches!(order(&args(&[])), Order::Window));
        assert!(matches!(order(&args(&for_quit())), Order::Quit));
        let Order::Card(icon) = order(&args(&for_card((-1200.4, 1060.0)))) else {
            panic!("no card");
        };
        let place = icon.position.to_physical::<i32>(1.0);
        assert_eq!((place.x, place.y), (-1200, 1060));
        // Half an order opens the window, as any other start does.
        assert!(matches!(
            order(&args(&["--card".into(), "12".into()])),
            Order::Window
        ));
    }

    #[test]
    fn what_is_said_is_read_and_nothing_is_left_without_noah() {
        let dir = tempfile::tempdir().unwrap();
        let away = dir.path().join("away");
        write(&away, "battery", "80%");
        assert!(!away.exists());
        write(dir.path(), "battery", "80%\n");
        assert_eq!(read(dir.path(), "battery").as_deref(), Some("80%"));
        write(dir.path(), "battery", "");
        assert_eq!(read(dir.path(), "battery"), None);
    }
}
