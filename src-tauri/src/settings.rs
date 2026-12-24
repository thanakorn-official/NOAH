use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::default(),
            theme: Theme::default(),
            keep_running: true,
            update_noah: true,
            auto_update: BTreeMap::new(),
        }
    }
}

impl Settings {
    pub fn updates(&self, id: &str) -> bool {
        self.auto_update.get(id).copied().unwrap_or(true)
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
}
