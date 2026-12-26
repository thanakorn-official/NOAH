//! The card beside the tray: what a program has to say, without opening its window. It is a window of its
//! own named "card", made on the first click, measured by its page, and gone when the user looks elsewhere.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{
    AppHandle, LogicalSize, Manager, PhysicalPosition, Rect, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, Window, WindowEvent,
};

pub const LABEL: &str = "card";
const WIDTH: f64 = 340.0;
const GAP: f64 = 12.0;
/// A hidden card opens at once, but holds memory: it is kept this long.
const KEPT: Duration = Duration::from_secs(60);
/// The click that closes the card by looking away also reaches the tray icon.
const SAME_CLICK: u64 = 350;

/// When the card was hidden, and where its icon is, both across and down in physical pixels.
static HIDDEN_AT: AtomicU64 = AtomicU64::new(0);
static ICON: AtomicU64 = AtomicU64::new(0);

fn now() -> u64 {
    (SystemTime::now().duration_since(UNIX_EPOCH)).map_or(0, |time| time.as_millis() as u64)
}

/// A click on the tray icon at `icon`: shows the card, or closes it again.
pub fn toggle(app: &AppHandle, icon: Rect) {
    let (place, size) = (
        icon.position.to_physical::<f64>(1.0),
        icon.size.to_physical::<f64>(1.0),
    );
    let (x, y) = (place.x + size.width / 2.0, place.y + size.height / 2.0);
    ICON.store(pack(x, y), Ordering::Relaxed);
    if now().saturating_sub(HIDDEN_AT.load(Ordering::Relaxed)) < SAME_CLICK {
        return;
    }
    let app = app.clone();
    // Not on the thread that handles events: making a webview there would wait for itself.
    tauri::async_runtime::spawn(async move {
        match app.get_webview_window(LABEL) {
            Some(card) if card.is_visible().unwrap_or(false) => hide(&card),
            Some(card) => show(&card),
            None => {
                let _ = WebviewWindowBuilder::new(&app, LABEL, WebviewUrl::default())
                    .title(&app.package_info().name)
                    .inner_size(WIDTH, 120.0)
                    .decorations(false)
                    .resizable(false)
                    .always_on_top(true)
                    .skip_taskbar(true)
                    .visible(false)
                    .build();
            }
        }
    });
}

/// Where the icon is that the card belongs to: its middle, in physical pixels.
pub fn icon() -> (f64, f64) {
    unpack(ICON.load(Ordering::Relaxed))
}

/// The page of the card has this height now, in its own pixels. The first time shows it, so nobody sees it
/// empty or jump.
#[tauri::command(async)]
pub fn card_fit(window: WebviewWindow, height: f64, first: bool) {
    let _ = window.set_size(LogicalSize::new(WIDTH, height));
    if first {
        show(&window);
    } else {
        settle(&window, height);
    }
}

#[tauri::command(async)]
pub fn card_close(window: WebviewWindow) {
    hide(&window);
}

pub fn is_open(app: &AppHandle) -> bool {
    app.get_webview_window(LABEL)
        .is_some_and(|card| card.is_visible().unwrap_or(false))
}

/// True if the event was one of the card's, which the program need not care about.
pub fn on_window_event(window: &Window, event: &WindowEvent) -> bool {
    if window.label() != LABEL {
        return false;
    }
    if let (WindowEvent::Focused(false), Some(card)) = (event, window.get_webview_window(LABEL)) {
        hide(&card);
    }
    true
}

fn show(card: &WebviewWindow) {
    let scale = card.scale_factor().unwrap_or(1.0);
    let height = card
        .inner_size()
        .map_or(120.0, |size| f64::from(size.height) / scale);
    settle(card, height);
    let _ = card.show();
    let _ = card.set_focus();
}

fn hide(card: &WebviewWindow) {
    if !card.is_visible().unwrap_or(false) {
        return;
    }
    let _ = card.hide();
    let at = now();
    HIDDEN_AT.store(at, Ordering::Relaxed);
    let card = card.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(KEPT).await;
        if HIDDEN_AT.load(Ordering::Relaxed) == at && !card.is_visible().unwrap_or(true) {
            let _ = card.destroy();
        }
    });
}

/// Puts the card over its icon, inside what the taskbar leaves of the screen.
fn settle(card: &WebviewWindow, height: f64) {
    let (x, y) = unpack(ICON.load(Ordering::Relaxed));
    let Ok(Some(screen)) = card.monitor_from_point(x, y) else {
        return;
    };
    let area = screen.work_area();
    let place = beside(
        (x, y),
        (WIDTH, height),
        (area.position.x.into(), area.position.y.into()),
        (area.size.width.into(), area.size.height.into()),
        screen.scale_factor(),
    );
    let _ = card.set_position(PhysicalPosition::new(place.0, place.1));
}

type Pair = (f64, f64);

fn beside(icon: Pair, card: Pair, area_at: Pair, area: Pair, scale: f64) -> Pair {
    let (gap, width, height) = (GAP * scale, card.0 * scale, card.1 * scale);
    let furthest = (
        area_at.0 + area.0 - width - gap,
        area_at.1 + area.1 - height - gap,
    );
    let nearest = (area_at.0 + gap, area_at.1 + gap);
    let x = (icon.0 - width / 2.0).min(furthest.0).max(nearest.0);
    let below = icon.1 > area_at.1 + area.1 / 2.0;
    (
        x,
        if below {
            furthest.1.max(nearest.1)
        } else {
            nearest.1
        },
    )
}

fn pack(x: f64, y: f64) -> u64 {
    u64::from(x as i32 as u32) << 32 | u64::from(y as i32 as u32)
}

fn unpack(at: u64) -> Pair {
    (
        f64::from((at >> 32) as u32 as i32),
        f64::from(at as u32 as i32),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_stays_on_the_screen_beside_the_taskbar() {
        let size = (340.0, 200.0);
        // The taskbar at the bottom of a screen of 1920 by 1080, with the icon near its end.
        assert_eq!(
            beside((1800.0, 1060.0), size, (0.0, 0.0), (1920.0, 1032.0), 1.0),
            (1568.0, 820.0)
        );
        assert_eq!(
            beside((900.0, 1060.0), size, (0.0, 0.0), (1920.0, 1032.0), 1.0),
            (730.0, 820.0)
        );
        // At the top, and on a second screen to the left, twice as fine.
        assert_eq!(
            beside((-100.0, 20.0), size, (-2560.0, 48.0), (2560.0, 1392.0), 2.0),
            (-704.0, 72.0)
        );
    }

    #[test]
    fn places_left_of_the_first_screen_survive_being_stored() {
        assert_eq!(unpack(pack(-1200.0, 35.0)), (-1200.0, 35.0));
    }
}
