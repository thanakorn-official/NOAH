//! Opening the window of a program, and the colours around its page.

use std::time::{Duration, Instant};
use tauri::window::Color;
use tauri::{
    AppHandle, Manager, Theme, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Window,
    WindowEvent, Wry,
};

const MAIN: &str = "main";
const PATIENCE: Duration = Duration::from_secs(15);
const PAUSE: Duration = Duration::from_millis(200);

/// A window that is still to be made.
pub type Builder<'a> = WebviewWindowBuilder<'a, Wry, AppHandle>;

/// Brings up the window of a program, or opens it if it is not there. `set` gives it its title and its sizes. It has its
/// colours before it is seen, is never larger than the screen, and can be enlarged with Ctrl and +.
pub fn show(
    app: &AppHandle,
    theme: Option<Theme>,
    set: impl for<'a> Fn(Builder<'a>) -> Builder<'a> + Send + 'static,
) {
    let app = app.clone();
    // Not on the thread that handles events: making a webview there would wait for itself.
    tauri::async_runtime::spawn(async move {
        if let Some(window) = app.get_webview_window(MAIN) {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
            return;
        }
        let opened = open(|| {
            let window = WebviewWindowBuilder::new(&app, MAIN, WebviewUrl::default());
            set(dressed(window, theme))
                .zoom_hotkeys_enabled(true)
                .prevent_overflow()
                .center()
                .visible(false)
                .build()
        });
        if let Ok(window) = opened {
            dress(&window, theme);
            let _ = window.show();
            let _ = window.set_focus();
        }
    });
}

/// To be told of every event of a window: gives it its colours again when Windows changes its own.
pub fn on_window_event(
    window: &Window,
    event: &WindowEvent,
    theme: impl FnOnce() -> Option<Theme>,
) {
    if matches!(event, WindowEvent::ThemeChanged(_))
        && let Some(window) = window.app_handle().get_webview_window(window.label())
    {
        dress(&window, theme());
    }
}

/// Opens a window with `build`. A program that starts right after it was stopped can find the old window's WebView2
/// still closing, which refuses a new one ("The requested resource is in use"), so a refusal is tried again for a
/// while before it counts. Anything else, such as a window that is open already, counts at once.
pub fn open<T>(build: impl FnMut() -> tauri::Result<T>) -> tauri::Result<T> {
    open_within(PATIENCE, build)
}

fn open_within<T>(
    patience: Duration,
    mut build: impl FnMut() -> tauri::Result<T>,
) -> tauri::Result<T> {
    let until = Instant::now() + patience;
    loop {
        match build() {
            Err(tauri::Error::Runtime(_)) if Instant::now() < until => std::thread::sleep(PAUSE),
            result => return result,
        }
    }
}

/// `--ground` in `tokens.css` of the shared look.
fn ground(theme: Theme) -> Color {
    match theme {
        Theme::Dark => Color(0x14, 0x12, 0x16, 255),
        _ => Color(0xee, 0xec, 0xef, 255),
    }
}

/// How Windows shows programs now.
fn of_windows() -> Theme {
    #[cfg(windows)]
    {
        const LOOK: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
        let light = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
            .open_subkey(LOOK)
            .and_then(|key| key.get_value::<u32, _>("AppsUseLightTheme"));
        if light.is_ok_and(|light| light == 0) {
            return Theme::Dark;
        }
    }
    Theme::Light
}

/// Gives a window that is about to be made the ground of its page, so that nothing white is seen before the page
/// is there. `theme` is what the user set, or nothing to follow Windows.
fn dressed(builder: Builder<'_>, theme: Option<Theme>) -> Builder<'_> {
    builder
        .theme(theme)
        .background_color(ground(theme.unwrap_or_else(of_windows)))
}

/// The same for a window that is there, and its title bar with it. To be called again when `theme` is changed.
pub fn dress(window: &WebviewWindow, theme: Option<Theme>) {
    let ground = ground(theme.unwrap_or_else(of_windows));
    let _ = window.set_theme(theme);
    let _ = window.set_background_color(Some(ground));
    #[cfg(windows)]
    title_bar(window, ground);
}

/// Windows 10 has no such colour and keeps its own. So does a contrast theme, whose colours are not ours to change.
#[cfg(windows)]
fn title_bar(window: &WebviewWindow, Color(red, green, blue, _): Color) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DWMWA_CAPTION_COLOR, DWMWA_COLOR_DEFAULT, DwmSetWindowAttribute,
    };
    use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
    use windows::Win32::UI::WindowsAndMessaging::{
        SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
    };

    let Ok(handle) = window.hwnd() else { return };
    let mut contrast = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    // SAFETY: both calls get a pointer to a value of the size they are told, which outlives them.
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            contrast.cbSize,
            Some((&raw mut contrast).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        let colour = if contrast.dwFlags.contains(HCF_HIGHCONTRASTON) {
            DWMWA_COLOR_DEFAULT
        } else {
            u32::from_le_bytes([red, green, blue, 0])
        };
        let _ = DwmSetWindowAttribute(
            HWND(handle.0),
            DWMWA_CAPTION_COLOR,
            (&raw const colour).cast(),
            size_of::<u32>() as u32,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The colours are written down twice, in Rust and in the style sheet.
    #[test]
    fn the_ground_is_that_of_the_page() {
        let hex = |Color(red, green, blue, _)| format!("#{red:02x}{green:02x}{blue:02x}");
        let said = format!(
            "--ground: light-dark({}, {});",
            hex(ground(Theme::Light)),
            hex(ground(Theme::Dark))
        );
        let tokens = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../packages/ui/tokens.css"
        );
        assert!(std::fs::read_to_string(tokens).unwrap().contains(&said));
    }

    fn refused() -> tauri::Error {
        tauri::Error::Runtime(tauri_runtime::Error::CreateWindow)
    }

    #[test]
    fn a_refusal_is_tried_again_and_nothing_else_is() {
        let mut tries = 0;
        let opened = open(|| {
            tries += 1;
            if tries < 3 { Err(refused()) } else { Ok(tries) }
        });
        assert_eq!(opened.unwrap(), 3);

        let mut tries = 0;
        let taken = open::<()>(|| {
            tries += 1;
            Err(tauri::Error::WindowLabelAlreadyExists("main".into()))
        });
        assert!(taken.is_err() && tries == 1);

        assert!(open_within::<()>(Duration::ZERO, || Err(refused())).is_err());
    }
}
