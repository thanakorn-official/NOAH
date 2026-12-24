//! Small JSON files, written so that a crash never leaves half a file.

use serde::{Serialize, de::DeserializeOwned};
use std::io;
use std::path::Path;

/// The saved value, or the default when there is none or it cannot be read.
pub fn load<T: DeserializeOwned + Default>(path: &Path) -> T {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub fn save<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let new = path.with_extension("new");
    std::fs::write(&new, serde_json::to_vec_pretty(value)?)?;
    std::fs::rename(&new, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_comes_back_and_a_broken_file_is_the_default() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("deep/settings.json");
        assert_eq!(load::<Vec<u8>>(&path), Vec::<u8>::new());
        save(&path, &vec![1u8, 2]).unwrap();
        save(&path, &vec![3u8]).unwrap();
        assert_eq!(load::<Vec<u8>>(&path), vec![3]);
        std::fs::write(&path, "{half").unwrap();
        assert_eq!(load::<Vec<u8>>(&path), Vec::<u8>::new());
    }
}
