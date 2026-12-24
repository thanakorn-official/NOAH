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
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum Kind {
    /// Installed by its own installer. `product` names its entry in Windows' list of programs.
    Windows { product: String, exe: String },
    /// An APK the user gets with the phone.
    Android,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Program {
    pub id: String,
    pub section: Section,
    pub name: String,
    pub summary: Text,
    /// `owner/name` on GitHub; none while the program has nothing to download.
    pub repo: Option<String>,
    pub kind: Kind,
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
            if let Some(repo) = &program.repo {
                assert_eq!(repo.split('/').count(), 2, "{repo}");
            }
            if let Kind::Windows { product, exe } = &program.kind {
                assert!(products.insert(product));
                // "NOAH" is this program: a second one under that name would replace it.
                assert_ne!(product, "NOAH");
                assert!(exe.ends_with(".exe") && !exe.contains(['/', '\\']));
            }
        }
    }
}
