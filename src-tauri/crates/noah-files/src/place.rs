//! Where a path really leads. What an AI writes is only believed after Windows itself has said which file or
//! folder it is.
use crate::Refusal;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::AsRawHandle;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Globalization::{CSTR_EQUAL, CompareStringOrdinal};
use windows::Win32::Storage::FileSystem::{
    GETFINALPATHNAMEBYHANDLE_FLAGS, GetFinalPathNameByHandleW,
};

const READ: u32 = 0x8000_0000;
const READ_ATTRIBUTES: u32 = 0x80;
/// Without it a folder cannot be opened.
const BACKUP_SEMANTICS: u32 = 0x0200_0000;
pub const SHARE_READ: u32 = 1;
pub const SHARE_WRITE: u32 = 2;
pub const SHARE_DELETE: u32 = 4;
/// Its content is not on this PC but would be fetched from a cloud.
const AWAY: u32 = 0x0040_0000 | 0x0004_0000 | 0x1000;

/// The path as Windows takes it word for word, and of any length.
pub fn long(path: &str) -> String {
    format!(r"\\?\{path}")
}

pub fn wide(path: &str) -> Vec<u16> {
    long(path).encode_utf16().chain([0]).collect()
}

fn device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or_default().trim_end();
    let stem = stem.to_uppercase();
    let numbered = |of: &str| {
        let rest = stem.strip_prefix(of).unwrap_or_default();
        let mut rest = rest.chars();
        matches!(
            (rest.next(), rest.next()),
            (Some('0'..='9' | '¹' | '²' | '³'), None)
        )
    };
    ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&&*stem)
        || numbered("COM")
        || numbered("LPT")
}

/// A whole path that means the same to everybody who reads it, as `C:\a\b`.
pub fn clean(path: &str) -> Result<String, Refusal> {
    let path = path.replace('/', "\\");
    let mut chars = path.chars();
    let (Some(drive), Some(':'), Some('\\')) = (chars.next(), chars.next(), chars.next()) else {
        return Err(Refusal::BadPath);
    };
    if !drive.is_ascii_alphabetic() {
        return Err(Refusal::BadPath);
    }
    let names: Vec<_> = path[3..]
        .split('\\')
        .filter(|name| !name.is_empty())
        .collect();
    let odd = |name: &&str| {
        name.ends_with(['.', ' '])
            || name.contains([':', '*', '?', '"', '<', '>', '|'])
            || name.chars().any(char::is_control)
            || name.encode_utf16().count() > 255
            || device(name)
    };
    if names.iter().any(odd) {
        return Err(Refusal::BadPath);
    }
    Ok(format!(
        r"{}:\{}",
        drive.to_ascii_uppercase(),
        names.join("\\")
    ))
}

/// The folder it is in, and its name there. A drive has neither.
pub fn split(path: &str) -> Option<(&str, &str)> {
    let at = path.rfind('\\')?;
    let name = &path[at + 1..];
    if name.is_empty() {
        return None;
    }
    // The folder of `C:\a` is `C:\`, not `C:`.
    Some((&path[..at.max(3)], name))
}

pub fn join(folder: &str, name: &str) -> String {
    format!(r"{}\{name}", folder.trim_end_matches('\\'))
}

pub fn parts(path: &str) -> impl Iterator<Item = &str> {
    path.trim_end_matches('\\').split('\\')
}

/// As Windows compares names.
pub fn same(a: &str, b: &str) -> bool {
    let wide = |text: &str| text.encode_utf16().collect::<Vec<_>>();
    let (a, b) = (wide(a), wide(b));
    // Two empty names are the same, which Windows would call a mistake.
    (a.is_empty() && b.is_empty()) || unsafe { CompareStringOrdinal(&a, &b, true) } == CSTR_EQUAL
}

/// Is it this folder, or something in it?
pub fn within(path: &str, folder: &str) -> bool {
    let mut path = parts(path);
    parts(folder).all(|name| path.next().is_some_and(|own| same(own, name)))
}

/// The one name of an open file or folder: no links, no short names, no drive that stands for a folder.
pub fn name_of(file: &File) -> Result<String, Refusal> {
    let handle = HANDLE(file.as_raw_handle());
    let mut name = vec![0; 1024];
    loop {
        let flags = GETFINALPATHNAMEBYHANDLE_FLAGS(0);
        let length = unsafe { GetFinalPathNameByHandleW(handle, &mut name, flags) } as usize;
        if length == 0 {
            return Err(io::Error::last_os_error().into());
        }
        if length < name.len() {
            name.truncate(length);
            break;
        }
        name.resize(length + 1, 0);
    }
    let name = String::from_utf16(&name).map_err(|_| Refusal::BadPath)?;
    // One of the network begins with `\\?\UNC\`.
    let name = name.strip_prefix(r"\\?\").ok_or(Refusal::BadPath)?;
    if name.as_bytes().get(1) != Some(&b':') {
        return Err(Refusal::BadPath);
    }
    Ok(name.into())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    File,
    Folder,
    Missing,
    /// It would have to be in a file.
    BelowFile,
    /// A link on the way leads nowhere.
    Lost,
    Broken(Refusal),
}

#[derive(Debug, Clone)]
pub struct Place {
    pub path: String,
    pub kind: Kind,
}

/// Where a cleaned path leads. What is missing is placed in the nearest folder that exists, so that the user's
/// rights can be asked before anything is said about it.
pub fn resolve(path: &str) -> Result<Place, Refusal> {
    let opened = (OpenOptions::new().access_mode(READ_ATTRIBUTES))
        .share_mode(SHARE_READ | SHARE_WRITE | SHARE_DELETE)
        .custom_flags(BACKUP_SEMANTICS)
        .open(long(path));
    let error = match opened {
        Ok(file) => {
            let folder = file.metadata()?.is_dir();
            let kind = if folder { Kind::Folder } else { Kind::File };
            let path = name_of(&file)?;
            return Ok(Place { path, kind });
        }
        Err(error) => error,
    };
    let missing = error.kind() == io::ErrorKind::NotFound;
    let own = if !missing {
        Kind::Broken(error.into())
    } else if std::fs::symlink_metadata(long(path)).is_ok() {
        Kind::Lost
    } else {
        Kind::Missing
    };
    let Some((folder, name)) = split(path) else {
        let path = path.into();
        return Ok(Place { path, kind: own });
    };
    let above = resolve(folder)?;
    let kind = match above.kind {
        Kind::Folder | Kind::Missing => own,
        Kind::File | Kind::BelowFile => Kind::BelowFile,
        other => other,
    };
    let path = join(&above.path, name);
    Ok(Place { path, kind })
}

pub fn is_link(path: &str) -> bool {
    std::fs::symlink_metadata(long(path)).is_ok_and(|found| found.file_type().is_symlink())
}

/// Opens what `resolve` found, and only if it is still that.
fn open(path: &str, share: u32) -> Result<File, Refusal> {
    let file = (OpenOptions::new().access_mode(READ).share_mode(share))
        .custom_flags(BACKUP_SEMANTICS)
        .open(long(path))?;
    if same(&name_of(&file)?, path) {
        Ok(file)
    } else {
        Err(Refusal::Stale)
    }
}

pub fn open_to_read(path: &str) -> Result<File, Refusal> {
    open(path, SHARE_READ | SHARE_WRITE | SHARE_DELETE)
}

/// Nobody writes to it while this is open, and it is refused when somebody already does.
pub fn open_to_change(path: &str) -> Result<File, Refusal> {
    open(path, SHARE_READ | SHARE_DELETE)
}

/// While this is open the folder can neither be moved nor become a link to another place.
pub fn hold(folder: &str) -> Result<File, Refusal> {
    open(folder, SHARE_READ | SHARE_WRITE)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    File,
    Folder,
    Link,
}

pub struct Item {
    pub path: String,
    pub name: String,
    pub what: What,
    pub size: u64,
    pub modified: u64,
    pub away: bool,
}

/// What is in a folder, by name. Links are not followed.
pub fn items(folder: &str) -> Result<Vec<Item>, Refusal> {
    let mut items = Vec::new();
    for entry in std::fs::read_dir(long(folder))? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let (kind, about) = (entry.file_type()?, entry.metadata()?);
        items.push(Item {
            path: join(folder, &name),
            what: match () {
                () if kind.is_symlink() => What::Link,
                () if kind.is_dir() => What::Folder,
                () => What::File,
            },
            size: about.file_size(),
            modified: about.last_write_time(),
            away: about.file_attributes() & AWAY != 0,
            name,
        });
    }
    items.sort_by_cached_key(|item| item.name.to_lowercase());
    Ok(items)
}

/// Everything below a folder, each folder before what is in it.
pub fn all_below(folder: &str) -> Result<Vec<Item>, Refusal> {
    let mut all = Vec::new();
    let mut open = vec![folder.to_string()];
    while let Some(folder) = open.pop() {
        for item in items(&folder)? {
            if item.what == What::Folder {
                open.push(item.path.clone());
            }
            all.push(item);
        }
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_taken_apart_and_put_together() {
        assert_eq!(split(r"C:\a\b"), Some((r"C:\a", "b")));
        assert_eq!(split(r"C:\a"), Some((r"C:\", "a")));
        assert_eq!(split(r"C:\"), None);
        assert_eq!(join(r"C:\", "a"), r"C:\a");
        assert_eq!(join(r"C:\a", "b"), r"C:\a\b");
        assert_eq!(clean(r"c:/a//b\"), Ok(r"C:\a\b".into()));
        assert_eq!(clean("d:/"), Ok(r"D:\".into()));
    }

    #[test]
    fn within_goes_by_whole_names() {
        for (path, folder, is) in [
            (r"C:\a\b", r"C:\A", true),
            (r"C:\a", r"C:\a", true),
            (r"C:\ab", r"C:\a", false),
            (r"C:\a", r"C:\a\b", false),
            (r"C:\a", r"C:\", true),
            (r"D:\a", r"C:\", false),
        ] {
            assert_eq!(within(path, folder), is, "{path} {folder}");
        }
    }
}
