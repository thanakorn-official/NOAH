//! The windows that are open on this PC, as its taskbar has them, and bringing one of them up.

use crate::apps;
use serde::Serialize;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, PROPERTYKEY, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GWL_EXSTYLE, GetClassNameW, GetForegroundWindow, GetWindow,
    GetWindowLongPtrW, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
    PostMessageW, SC_MINIMIZE, SW_RESTORE, SetForegroundWindow, ShowWindowAsync, WM_CLOSE,
    WM_SYSCOMMAND, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, BSTR, PWSTR};

/// More than this nobody finds anything in.
const MOST: usize = 24;
/// What apps of the Store lie in.
const FRAME: &str = "ApplicationFrameWindow";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Window {
    pub id: String,
    pub title: String,
    /// The one that gets the keys.
    pub front: bool,
    /// Put away into the taskbar.
    pub small: bool,
    /// Where its picture is: a file, or a program of the Start menu. Not for a page.
    #[serde(skip)]
    pub path: String,
    #[serde(skip)]
    pub process: u32,
}

/// The file that a process was started from.
pub fn file_of(process: u32) -> Option<String> {
    let mut text = [0u16; 1024];
    let mut length = text.len() as u32;
    // SAFETY: the handle is closed after its use, and `length` is that of the text.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process).ok()?;
        let named = QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(text.as_mut_ptr()),
            &mut length,
        );
        let _ = CloseHandle(process);
        named.ok()?;
    }
    Some(String::from_utf16_lossy(&text[..length as usize]))
}

fn text(read: impl Fn(&mut [u16]) -> i32) -> String {
    let mut text = [0u16; 512];
    let length = read(&mut text).max(0) as usize;
    String::from_utf16_lossy(&text[..length.min(512)])
}

/// What Windows calls the app of a window, for those that say so.
fn known_as(window: HWND) -> Option<String> {
    const KEY: PROPERTYKEY = PKEY_AppUserModel_ID;
    // SAFETY: plain COM calls on a live interface of this thread.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let store: IPropertyStore = SHGetPropertyStoreForWindow(window).ok()?;
        let name = BSTR::try_from(&store.GetValue(&KEY).ok()?)
            .ok()?
            .to_string();
        (!name.is_empty()).then_some(name)
    }
}

/// A window that the taskbar would show.
fn is_one(window: HWND) -> bool {
    let mut cloaked = 0u32;
    // SAFETY: plain calls; a window that is gone by now answers with nothing.
    unsafe {
        if !IsWindowVisible(window).as_bool() {
            return false;
        }
        let style = GetWindowLongPtrW(window, GWL_EXSTYLE) as u32;
        let owned = GetWindow(window, GW_OWNER).is_ok_and(|owner| !owner.is_invalid());
        if style & WS_EX_TOOLWINDOW.0 != 0 || (owned && style & WS_EX_APPWINDOW.0 == 0) {
            return false;
        }
        // One of another desktop, or an app of the Store that only waits.
        let _ = DwmGetWindowAttribute(
            window,
            DWMWA_CLOAKED,
            (&raw mut cloaked).cast(),
            size_of::<u32>() as u32,
        );
    }
    cloaked == 0
}

fn handles() -> Vec<HWND> {
    unsafe extern "system" fn each(window: HWND, all: LPARAM) -> BOOL {
        // SAFETY: the list that `EnumWindows` was called with below, which outlives that call.
        unsafe { (*(all.0 as *mut Vec<HWND>)).push(window) };
        true.into()
    }
    let mut all: Vec<HWND> = Vec::new();
    // SAFETY: see above.
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&raw mut all as isize)) };
    all.retain(|window| is_one(*window));
    all
}

fn id(window: HWND) -> String {
    format!("{:x}", window.0 as usize)
}

/// What there is to say about a window, if it has a name at all.
fn look(window: HWND) -> Option<Window> {
    // SAFETY: plain calls with texts that outlive them.
    let (title, class, small, front, process) = unsafe {
        let mut process = 0;
        GetWindowThreadProcessId(window, Some(&mut process));
        (
            text(|text| GetWindowTextW(window, text)),
            text(|text| GetClassNameW(window, text)),
            IsIconic(window).as_bool(),
            GetForegroundWindow() == window,
            process,
        )
    };
    if title.trim().is_empty() || class == "Progman" {
        return None;
    }
    let path = (class == FRAME)
        .then(|| known_as(window).map(|name| apps::app(&name)))
        .flatten()
        .or_else(|| file_of(process));
    Some(Window {
        id: id(window),
        title: title.chars().take(160).collect(),
        front,
        small,
        path: path.unwrap_or_default(),
        process,
    })
}

/// Every one, in the order in which they lie on each other, the front one first.
pub fn all() -> Vec<Window> {
    handles().into_iter().filter_map(look).collect()
}

/// Those nearest to the front: as many as a list can show.
pub fn list() -> Vec<Window> {
    (handles().into_iter().filter_map(look))
        .take(MOST)
        .collect()
}

fn find(wanted: &str) -> Option<HWND> {
    handles().into_iter().find(|window| id(*window) == wanted)
}

/// What Windows calls the app that a window belongs to, for those that say so.
pub fn app_of(wanted: &str) -> Option<String> {
    find(wanted).and_then(known_as)
}

/// Brings a window up. False if it is gone.
pub fn show(wanted: &str) -> bool {
    find(wanted).is_some_and(bring_up)
}

fn bring_up(window: HWND) -> bool {
    // SAFETY: plain calls; none of them waits for the other program.
    unsafe {
        if IsIconic(window).as_bool() {
            let _ = ShowWindowAsync(window, SW_RESTORE);
        }
        SetForegroundWindow(window).as_bool()
    }
}

/// Asks a window to close, as its X does: the program may still ask what is to become of the work in it. False if it
/// is gone.
pub fn close(wanted: &str) -> bool {
    find(wanted).is_some_and(|window| {
        // SAFETY: a plain call that does not wait for the other program.
        unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) }.is_ok()
    })
}

/// Brings a window up, and puts the one that is in front away, as its button in the taskbar does. False if it is gone.
pub fn turn_to(wanted: &str) -> bool {
    let Some(window) = find(wanted) else {
        return false;
    };
    // SAFETY: plain calls; none of them waits for the other program.
    unsafe {
        if GetForegroundWindow() == window && !IsIconic(window).as_bool() {
            let small = WPARAM(SC_MINIMIZE as usize);
            return PostMessageW(Some(window), WM_SYSCOMMAND, small, LPARAM(0)).is_ok();
        }
    }
    bring_up(window)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only reads: a test must not move the windows of whoever works here.
    #[test]
    fn the_windows_can_be_listed_and_one_that_is_gone_is_told() {
        let all = list();
        assert!(all.len() <= MOST);
        assert!(all.iter().all(|one| !one.title.is_empty()));
        assert!(all.iter().filter(|one| one.front).count() <= 1);
        assert!(!turn_to("no such window"));
        assert!(!turn_to("0") && !show("0") && !close("0"));
        assert_eq!(app_of("0"), None);
        let all = super::all();
        assert!(all.iter().all(|one| one.process != 0));
    }

    #[test]
    fn a_process_says_what_file_it_is() {
        let found = file_of(std::process::id()).unwrap().to_lowercase();
        let this = std::env::current_exe().unwrap();
        assert_eq!(found, this.to_string_lossy().to_lowercase());
        assert_eq!(file_of(0), None);
    }
}
