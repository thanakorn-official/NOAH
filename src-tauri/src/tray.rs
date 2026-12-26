//! NOAH's icon beside the clock, which stands for the other programs too: their icons go while NOAH holds a mark
//! for them, and its card says what they said.

use crate::hub::{Hub, lock};
use crate::{Answer, Problem, catalog, hub};
use noah_kit::card;
use noah_kit::together::{self, Mark};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::{AppHandle, Manager, Rect, WebviewWindow};

/// A mark for every program NOAH's icon stands for.
#[derive(Default)]
pub struct Together(Mutex<HashMap<&'static str, Mark>>);

/// Takes the marks that the settings ask for, and lets go of the others.
pub fn keep(app: &AppHandle) {
    let settings = app.state::<Hub>().settings();
    let state = app.state::<Together>();
    let mut marks = lock(&state.0);
    for program in catalog::programs().iter().filter(|program| program.tray) {
        if !settings.takes_in(&program.id) {
            marks.remove(program.id.as_str());
        } else if !marks.contains_key(program.id.as_str())
            && let Some(mark) = together::hold(&program.id)
        {
            marks.insert(&program.id, mark);
        }
    }
}

/// A program that is open and has left its icon to NOAH.
#[derive(Serialize)]
pub struct Guest {
    id: &'static str,
    name: &'static str,
    said: Option<String>,
}

fn guests(app: &AppHandle) -> Vec<Guest> {
    let state = app.state::<Together>();
    let marks = lock(&state.0);
    (catalog::programs().iter())
        .filter(|program| marks.contains_key(program.id.as_str()) && together::is_open(&program.id))
        .map(|program| Guest {
            id: &program.id,
            name: &program.name,
            said: together::said(&program.id),
        })
        .collect()
}

/// A click on the icon: the card, or NOAH's window when no other program is there.
pub fn click(app: &AppHandle, icon: Rect) {
    if guests(app).is_empty() && !card::is_open(app) {
        crate::show_window(app);
    } else {
        card::toggle(app, icon);
    }
}

#[tauri::command(async)]
pub fn tray_programs(app: AppHandle) -> Vec<Guest> {
    guests(&app)
}

/// The card of that program, where NOAH's was, or its end.
#[tauri::command(async)]
pub fn tray_tell(window: WebviewWindow, id: String, quit: bool) -> Answer {
    // An older program would take an order for a plain start and open its window.
    if !together::is_open(&id) {
        return Err(Problem::NotInstalled);
    }
    if quit {
        return hub::tell(&id, &together::for_quit());
    }
    // In this order: Windows lets a program come to the front that the one in front has started.
    let told = hub::tell(&id, &together::for_card(card::icon()));
    card::card_close(window);
    told
}

#[tauri::command(async)]
pub fn tray_window(app: AppHandle, window: WebviewWindow) {
    card::card_close(window);
    crate::show_window(&app);
}

/// Gives programs their own icon back, or takes them in again.
#[tauri::command(async)]
pub fn set_own_tray(
    app: AppHandle,
    hub: tauri::State<'_, Hub>,
    ids: Vec<String>,
    on: bool,
) -> Answer {
    let programs = hub::chosen(&ids)?;
    hub.change_settings(|settings| {
        for program in programs {
            if on {
                settings.own_tray.insert(program.id.clone());
            } else {
                settings.own_tray.remove(&program.id);
            }
        }
    })?;
    keep(&app);
    Ok(())
}
