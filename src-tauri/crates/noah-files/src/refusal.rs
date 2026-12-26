use serde::{Deserialize, Serialize};
use std::fmt;
use std::io;

/// Why something was not done. The words are for the AI; a window words the `code` itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "code", rename_all = "camelCase")]
pub enum Refusal {
    /// The user switched all of it off.
    Off,
    /// Not in a folder that the user chose.
    Outside,
    ReadOnly,
    NeedsFull,
    /// Commands have a switch of their own.
    NoCommands,
    BadPath,
    /// Passwords, keys and what programs sign in with.
    Protected,
    /// What Git keeps for itself.
    Git,
    Link,
    NotFound,
    /// `hash` for a file, so that it can be replaced on purpose.
    Exists {
        hash: Option<String>,
    },
    NotAFile,
    NotAFolder,
    NotText,
    TooLarge,
    /// Somebody changed it since it was read.
    Stale,
    NoMatch,
    ManyMatches,
    Busy,
    NoRecycleBin,
    /// Its original is no longer kept.
    NotKept,
    Arguments {
        what: String,
    },
    UnknownTool,
    UnknownPc,
    /// The other PC, or NOAH on it, cannot be reached.
    Offline,
    /// The connection ended before the answer came.
    Lost,
    Disk {
        what: String,
    },
}

impl Refusal {
    pub fn arguments(what: impl Into<String>) -> Self {
        Self::Arguments { what: what.into() }
    }

    /// As it is written when this is sent.
    pub fn code(&self) -> String {
        let written = serde_json::to_value(self).unwrap_or_default();
        written["code"].as_str().unwrap_or_default().into()
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Off => "The user has switched off file access in NOAH on this PC.",
            Self::Outside => {
                "This is outside the folders the user allowed. list_pcs says which they are."
            }
            Self::ReadOnly => "The user allowed reading here, not changing.",
            Self::NeedsFull => "This needs full access, which the user has not given on this PC.",
            Self::NoCommands => "The user has not allowed running commands on this PC.",
            Self::BadPath => {
                r"Give a whole path with a drive letter, such as C:\project\a.txt, without '..' or special names."
            }
            Self::Protected => {
                "This is or contains passwords, keys or sign-ins, which are closed at every level of access."
            }
            Self::Git => "Nothing may be changed inside a .git folder.",
            Self::Link => "This is a link to somewhere else. Use the place it leads to.",
            Self::NotFound => "There is nothing at this path.",
            Self::Exists { hash: Some(hash) } => {
                return write!(
                    f,
                    "There is a file already, with the hash {hash}. It is replaced only when that hash is given."
                );
            }
            Self::Exists { hash: None } => "There is something at this path already.",
            Self::NotAFile => "This is a folder, not a file.",
            Self::NotAFolder => "This is not a folder.",
            Self::NotText => "This is not text in UTF-8, or in UTF-16 with a byte order mark.",
            Self::TooLarge => "This is too large for this tool.",
            Self::Stale => "It is not what it was when it was read. Read it again, then change it.",
            Self::NoMatch => {
                "old_text is not in the file. Read it again and copy the text exactly."
            }
            Self::ManyMatches => {
                "old_text is in the file more than once. Give more of the text around it."
            }
            Self::Busy => "Another program or AI is using this now. Try again in a moment.",
            Self::NoRecycleBin => {
                "The Recycle Bin of this drive cannot take it, so nothing was deleted."
            }
            Self::NotKept => "The original is no longer kept.",
            Self::Arguments { what } => return write!(f, "Wrong arguments: {what}."),
            Self::UnknownTool => "There is no such tool.",
            Self::UnknownPc => "There is no such PC. list_pcs says which there are.",
            Self::Offline => "That PC cannot be reached. NOAH must be open on it.",
            Self::Lost => {
                "The connection to the other PC ended before it answered. Look whether it was done before trying again."
            }
            Self::Disk { what } => return write!(f, "Windows did not do it: {what}"),
        };
        f.write_str(text)
    }
}

impl std::error::Error for Refusal {}

impl From<io::Error> for Refusal {
    fn from(error: io::Error) -> Self {
        // Sharing and lock violations.
        if matches!(error.raw_os_error(), Some(32 | 33)) {
            return Self::Busy;
        }
        match error.kind() {
            io::ErrorKind::NotFound => Self::NotFound,
            io::ErrorKind::AlreadyExists => Self::Exists { hash: None },
            _ => Self::Disk {
                what: error.to_string(),
            },
        }
    }
}
