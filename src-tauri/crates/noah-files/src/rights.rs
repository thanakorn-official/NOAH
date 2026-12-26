use serde::{Deserialize, Serialize};

/// How much the user lets an AI do on this PC.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Level {
    #[default]
    Off,
    /// Only in `Rights::folders`.
    Folders,
    /// Every drive, and also moving, copying and deleting.
    Full,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    pub path: String,
    /// Files in it may be changed, not only read.
    pub edit: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rights {
    pub level: Level,
    pub folders: Vec<Folder>,
    /// Commands may be run too, and those reach whatever the user can.
    pub commands: bool,
}
