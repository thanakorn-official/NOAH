//! The programs NOAH offers. The list is part of NOAH, so a new program arrives with a signed update of
//! NOAH and never from the network alone.

use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Section {
    Extensions,
    Toolkits,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub th: String,
    pub en: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Program {
    pub id: String,
    pub section: Section,
    pub name: String,
    pub summary: Text,
    /// What it is for, in a few words that fit under its name.
    pub short: Text,
    /// `owner/name` on GitHub; none while the program has nothing to download.
    pub repo: Option<String>,
    /// Names its entry in Windows' list of programs.
    pub product: String,
    pub exe: String,
    /// Its releases also have an APK, which the user gets with the phone.
    #[serde(default)]
    pub phone: bool,
    /// It has an icon beside the clock, which NOAH can take over.
    #[serde(default)]
    pub tray: bool,
    /// The program that does its work now. It is shown only where it is still installed.
    #[serde(default)]
    pub moved_to: Option<String>,
}

static PROGRAMS: LazyLock<Vec<Program>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("catalog.json")).expect("catalog.json is checked by a test")
});

pub fn programs() -> &'static [Program] {
    &PROGRAMS
}

pub fn find(id: &str) -> Option<&'static Program> {
    PROGRAMS.iter().find(|program| program.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn the_catalog_is_sound() {
        let mut ids = HashSet::new();
        let mut products = HashSet::new();
        for program in programs() {
            assert!(ids.insert(&program.id), "{} is there twice", program.id);
            assert!(!program.summary.th.is_empty() && !program.summary.en.is_empty());
            for short in [&program.short.th, &program.short.en] {
                assert!((1..=30).contains(&short.chars().count()), "{short}");
            }
            if let Some(to) = &program.moved_to {
                // Nobody gets it anew, and what took over is there to be had.
                assert!(program.repo.is_none());
                assert!(find(to).is_some_and(|to| to.moved_to.is_none() && to.repo.is_some()));
            }
            if let Some(repo) = &program.repo {
                assert_eq!(repo.split('/').count(), 2, "{repo}");
            }
            assert!(products.insert(&program.product));
            // "NOAH" is this program: a second one under that name would replace it.
            assert_ne!(program.product, "NOAH");
            assert!(program.exe.ends_with(".exe") && !program.exe.contains(['/', '\\']));
        }
    }
}
