use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    Th,
    En,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Auto,
    Light,
    Dark,
}

impl Theme {
    /// For the frame of the window; nothing follows Windows.
    pub fn of_window(self) -> Option<tauri::Theme> {
        match self {
            Self::Auto => None,
            Self::Light => Some(tauri::Theme::Light),
            Self::Dark => Some(tauri::Theme::Dark),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub language: Language,
    pub theme: Theme,
    /// Closing the window leaves NOAH in the tray, where it goes on checking for updates.
    pub keep_running: bool,
    /// NOAH updates itself.
    pub update_noah: bool,
    /// The programs the user turned automatic updates off for, or on again.
    pub auto_update: BTreeMap<String, bool>,
    /// The programs are reached through NOAH's icon beside the clock instead of one each.
    pub one_tray: bool,
    /// Those that keep their own icon all the same.
    pub own_tray: BTreeSet<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::default(),
            theme: Theme::default(),
            keep_running: true,
            update_noah: true,
            auto_update: BTreeMap::new(),
            one_tray: true,
            own_tray: BTreeSet::new(),
        }
    }
}

impl Settings {
    pub fn updates(&self, id: &str) -> bool {
        self.auto_update.get(id).copied().unwrap_or(true)
    }

    /// Whether NOAH's icon stands for this program too.
    pub fn takes_in(&self, id: &str) -> bool {
        self.one_tray && !self.own_tray.contains(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_are_on_until_turned_off_and_old_files_still_load() {
        let mut settings: Settings = serde_json::from_str(r#"{"theme":"dark"}"#).unwrap();
        assert_eq!(settings.theme, Theme::Dark);
        assert!(settings.keep_running && settings.updates("microphone"));
        settings.auto_update.insert("microphone".into(), false);
        assert!(!settings.updates("microphone") && settings.updates("deck"));
    }

    #[test]
    fn one_icon_stands_for_all_but_those_that_keep_their_own() {
        let mut settings: Settings = serde_json::from_str("{}").unwrap();
        assert!(settings.takes_in("microphone"));
        settings.own_tray.insert("microphone".into());
        assert!(!settings.takes_in("microphone") && settings.takes_in("battery"));
        settings.one_tray = false;
        assert!(!settings.takes_in("battery"));
    }
}
