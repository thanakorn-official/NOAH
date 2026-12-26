//! Changing, moving, deleting and taking back.
use crate::args::Args;
use crate::bin::{refusal, rename};
use crate::look::{LARGEST, read_all};
use crate::place::{self, Kind, Place, What, hold, join, long, same, split, within};
use crate::secrets::of_git;
use crate::store::Undo;
use crate::text::Text;
use crate::{Level, Refusal, Rights, Tools};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;
use windows::Win32::Storage::FileSystem::{REPLACE_FILE_FLAGS, ReplaceFileW};
use windows_core::PCWSTR;

/// A larger file is told apart by its size and time.
const HASHED: u64 = 64 * 1024 * 1024;

/// What a tool wants to do with a path.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Want {
    Read,
    /// Changing what is in a file, or making one.
    Edit,
    /// Copying it, which only full access allows.
    Take,
    /// Everything else.
    Change,
}

/// What came of a call, and how to take it back.
pub struct Done {
    pub value: Value,
    pub path: String,
    pub to: Option<String>,
    pub undo: Option<Undo>,
}

impl Done {
    pub fn looked(value: Value, path: String) -> Self {
        Self {
            value,
            path,
            to: None,
            undo: None,
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn hash(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn hash_file(path: &str) -> Result<String, Refusal> {
    let mut file = place::open_to_read(path)?;
    let mut hash = Sha256::new();
    let mut part = vec![0; 1024 * 1024];
    loop {
        match file.read(&mut part)? {
            0 => return Ok(hex(&hash.finalize())),
            length => hash.update(&part[..length]),
        }
    }
}

/// Tells whether something is still what it was. `None` when there is nothing.
fn print(path: &str) -> Result<Option<String>, Refusal> {
    let about = match fs::symlink_metadata(long(path)) {
        Ok(about) => about,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    if !about.is_dir() {
        if about.len() <= HASHED {
            return hash_file(path).map(Some);
        }
        return Ok(Some(format!("{} {:?}", about.len(), about.modified()?)));
    }
    let mut hash = Sha256::new();
    for item in place::all_below(path)? {
        let own = &item.path[path.len()..];
        // The time of a folder changes with what is in it.
        let file = (item.what == What::File).then_some((item.size, item.modified));
        hash.update(format!("{own}\0{file:?}\n"));
    }
    Ok(Some(hex(&hash.finalize())))
}

/// A folder that is there now, held so that it stays the same place.
struct Way {
    held: Vec<File>,
    /// The first that had to be made.
    made: Option<String>,
    folder: String,
}

impl Way {
    fn to(folder: &str) -> Result<Self, Refusal> {
        let mut missing = Vec::new();
        let mut there = folder;
        while !fs::exists(long(there))? {
            let (above, name) = split(there).ok_or(Refusal::NotFound)?;
            missing.push(name);
            there = above;
        }
        let mut way = Self {
            held: vec![hold(there)?],
            made: None,
            folder: there.into(),
        };
        for name in missing.into_iter().rev() {
            let next = join(&way.folder, name);
            let step = fs::create_dir(long(&next)).map_err(Refusal::from);
            let step = step.and_then(|()| {
                way.made.get_or_insert_with(|| next.clone());
                way.folder.clone_from(&next);
                hold(&next)
            });
            match step {
                Ok(held) => way.held.push(held),
                Err(why) => {
                    way.undo();
                    return Err(why);
                }
            }
        }
        Ok(way)
    }

    /// Nothing came of it, so what was made goes again.
    fn undo(self) {
        drop(self.held);
        clear(self.made.as_deref(), &self.folder);
    }
}

/// Removes `folder` and those above it, up to `made`, as long as they are empty.
fn clear(made: Option<&str>, folder: &str) {
    let Some(made) = made else { return };
    let mut folder = folder;
    while within(folder, made) && fs::remove_dir(long(folder)).is_ok() {
        let Some((above, _)) = split(folder) else {
            return;
        };
        folder = above;
    }
}

pub fn above(path: &str) -> Result<&str, Refusal> {
    split(path)
        .map(|(folder, _)| folder)
        .ok_or(Refusal::Protected)
}

struct Copied {
    files: u64,
    left_out: Vec<String>,
}

impl Tools {
    /// Where a path leads, if the user lets an AI do there what it wants.
    pub(crate) fn place(&self, path: &str, want: Want) -> Result<Place, Refusal> {
        let Rights { level, folders, .. } = self.rights();
        let full = matches!(want, Want::Take | Want::Change);
        match level {
            Level::Off => return Err(Refusal::Off),
            Level::Folders if full => return Err(Refusal::NeedsFull),
            Level::Folders | Level::Full => {}
        }
        let path = place::clean(path)?;
        let mut place = place::resolve(&path)?;
        if !matches!(place.kind, Kind::File | Kind::Folder) || !same(&place.path, &path) {
            // While Windows swaps a file for a newer one, there is none for a moment, or it has another name.
            let _lock = self.locks.take(&[&path, &place.path])?;
            place = place::resolve(&path)?;
        }
        let mut read_only = false;
        if level == Level::Folders {
            let around = folders
                .iter()
                .filter(|folder| within(&place.path, &folder.path));
            let nearest = around.max_by_key(|folder| place::parts(&folder.path).count());
            read_only = !nearest.ok_or(Refusal::Outside)?.edit;
        }
        if self.secrets.has(&place.path) {
            return Err(Refusal::Protected);
        }
        if matches!(want, Want::Edit | Want::Change) {
            if read_only {
                return Err(Refusal::ReadOnly);
            }
            if of_git(&place.path) {
                return Err(Refusal::Git);
            }
        }
        match place.kind {
            Kind::BelowFile => Err(Refusal::NotAFolder),
            Kind::Lost => Err(Refusal::Link),
            Kind::Broken(why) => Err(why),
            Kind::File | Kind::Folder | Kind::Missing => Ok(place),
        }
    }

    /// The real path of a file that is there.
    pub(crate) fn file(&self, path: &str, want: Want) -> Result<String, Refusal> {
        let place = self.place(path, want)?;
        match place.kind {
            Kind::File => Ok(place.path),
            Kind::Folder => Err(Refusal::NotAFile),
            _ => Err(Refusal::NotFound),
        }
    }

    /// A name for what is not finished yet, next to where it will be.
    pub(crate) fn unfinished(&self, folder: &str) -> String {
        join(folder, &format!(".noah-{}.tmp", self.store.new_id()))
    }

    /// Swaps a file for another in one step, so that nobody ever sees half of it.
    fn swap(&self, path: &str, bytes: &[u8]) -> Result<(), Refusal> {
        let new = self.unfinished(above(path)?);
        let done = write_new(&new, bytes).and_then(|()| {
            let (path, new) = (place::wide(path), place::wide(&new));
            let (path, new) = (PCWSTR(path.as_ptr()), PCWSTR(new.as_ptr()));
            let mut tries = 0;
            loop {
                let flags = REPLACE_FILE_FLAGS(0);
                let swapped = unsafe { ReplaceFileW(path, new, PCWSTR::null(), flags, None, None) };
                let Err(error) = swapped else { return Ok(()) };
                tries += 1;
                // Virus scanners like to look at a new file for a moment.
                let passing = matches!(error.code().0 as u32 & 0xffff, 32 | 33 | 1175 | 1176);
                if !passing || tries == 10 {
                    return Err(refusal(error));
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        });
        if done.is_err() {
            let _ = fs::remove_file(long(&new));
        }
        done
    }

    /// Makes a file that was not there.
    fn create(&self, path: &str, bytes: &[u8]) -> Result<Option<String>, Refusal> {
        let way = Way::to(above(path)?)?;
        let new = self.unfinished(&way.folder);
        let done = write_new(&new, bytes).and_then(|()| rename(&new, path));
        if let Err(why) = done {
            let _ = fs::remove_file(long(&new));
            way.undo();
            return Err(why);
        }
        Ok(way.made)
    }

    pub(crate) fn edit_file(&self, args: &Args) -> Result<Done, Refusal> {
        let (old, new) = (args.text("old_text")?, args.text("new_text")?);
        let known = args.text("hash")?;
        let path = self.file(args.text("path")?, Want::Edit)?;
        self.change(path, known, |text| text.replace(old, new))
    }

    fn change(
        &self,
        path: String,
        known: &str,
        with: impl FnOnce(&Text) -> Result<Text, Refusal>,
    ) -> Result<Done, Refusal> {
        let _lock = self.locks.take(&[&path])?;
        let _held = hold(above(&path)?)?;
        let mut file = place::open_to_change(&path)?;
        let bytes = read_all(&mut file)?;
        if !hash(&bytes).eq_ignore_ascii_case(known) {
            return Err(Refusal::Stale);
        }
        let new = with(&Text::read(&bytes)?)?.bytes();
        if new.len() as u64 > LARGEST {
            return Err(Refusal::TooLarge);
        }
        let kept = self.store.keep(&bytes)?;
        if let Err(why) = self.swap(&path, &new) {
            self.store.forget(&kept);
            return Err(why);
        }
        let after = hash(&new);
        let value = json!({ "path": path, "hash": after });
        let undo = Some(Undo::Restore {
            path: path.clone(),
            kept,
            after,
        });
        Ok(Done {
            value,
            path,
            to: None,
            undo,
        })
    }

    pub(crate) fn write_file(&self, args: &Args) -> Result<Done, Refusal> {
        let (text, known) = (args.text("text")?, args.maybe_text("hash")?);
        if text.len() as u64 > LARGEST {
            return Err(Refusal::TooLarge);
        }
        let place = self.place(args.text("path")?, Want::Edit)?;
        let path = place.path;
        match (place.kind, known) {
            (Kind::File, Some(known)) => return self.change(path, known, |old| Ok(old.with(text))),
            (Kind::File, None) => return Err(Refusal::Exists { hash: None }),
            (Kind::Missing, None) => {}
            (Kind::Missing, Some(_)) => return Err(Refusal::NotFound),
            _ => return Err(Refusal::NotAFile),
        }
        let _lock = self.locks.take(&[&path])?;
        let made = self.create(&path, text.as_bytes())?;
        let print = hash(text.as_bytes());
        let value = json!({ "path": path, "hash": print });
        let undo = Some(Undo::Remove {
            path: path.clone(),
            print,
            made,
            replaced: None,
        });
        Ok(Done {
            value,
            path,
            to: None,
            undo,
        })
    }

    pub(crate) fn make_folder(&self, args: &Args) -> Result<Done, Refusal> {
        let place = self.place(args.text("path")?, Want::Change)?;
        if place.kind != Kind::Missing {
            return Err(Refusal::Exists { hash: None });
        }
        let path = place.path;
        let _lock = self.locks.take(&[&path])?;
        let made = Way::to(&path)?.made;
        let undo = self.not_there_before(&path, made, None)?;
        let value = json!({ "path": path });
        Ok(Done {
            value,
            path,
            to: None,
            undo,
        })
    }

    pub(crate) fn not_there_before(
        &self,
        path: &str,
        made: Option<String>,
        replaced: Option<PathBuf>,
    ) -> Result<Option<Undo>, Refusal> {
        let print = print(path)?;
        Ok(print.map(|print| Undo::Remove {
            path: path.into(),
            print,
            made,
            replaced,
        }))
    }

    /// Something that may be moved away as a whole.
    fn whole(&self, path: &str) -> Result<Place, Refusal> {
        let place = self.place(path, Want::Change)?;
        // A link is not what it leads to.
        if place::is_link(&place::clean(path)?) {
            return Err(Refusal::Link);
        }
        // A whole drive, or a folder with something of the user's in it.
        if split(&place.path).is_none() || self.secrets.below(&place.path) {
            return Err(Refusal::Protected);
        }
        match place.kind {
            Kind::Missing => return Err(Refusal::NotFound),
            Kind::Folder
                if place::all_below(&place.path)?
                    .iter()
                    .any(|item| self.secrets.has(&item.path)) =>
            {
                return Err(Refusal::Protected);
            }
            _ => {}
        }
        Ok(place)
    }

    /// Where something is to go, and whether a file there gives way.
    fn target(&self, args: &Args, from: &Place) -> Result<(String, bool), Refusal> {
        let (to, known) = (args.text("to")?, args.maybe_text("replace_hash")?);
        self.free(to, known, from)
    }

    pub(crate) fn free(
        &self,
        to: &str,
        known: Option<&str>,
        from: &Place,
    ) -> Result<(String, bool), Refusal> {
        let place = self.place(to, Want::Change)?;
        Self::gives_way(place, known, from)
    }

    /// `free` once the place is locked, which `place` would wait for.
    pub(crate) fn landing_locked(
        &self,
        to: &str,
        known: Option<&str>,
    ) -> Result<(String, bool), Refusal> {
        let from = Place {
            path: String::new(),
            kind: Kind::File,
        };
        Self::gives_way(place::resolve(to)?, known, &from)
    }

    fn gives_way(
        place: Place,
        known: Option<&str>,
        from: &Place,
    ) -> Result<(String, bool), Refusal> {
        if from.kind == Kind::Folder
            && within(&place.path, &from.path)
            && !same(&place.path, &from.path)
        {
            return Err(Refusal::arguments("a folder cannot be put into itself"));
        }
        let there = match (place.kind, &from.kind) {
            (Kind::Missing, _) => return Ok((place.path, false)),
            (Kind::File, Kind::File) if !same(&place.path, &from.path) => hash_file(&place.path)?,
            _ => return Err(Refusal::Exists { hash: None }),
        };
        match known {
            None => Err(Refusal::Exists { hash: Some(there) }),
            Some(known) if known.eq_ignore_ascii_case(&there) => Ok((place.path, true)),
            Some(_) => Err(Refusal::Stale),
        }
    }

    /// Puts something at `to`, after what is there went to the Recycle Bin.
    pub(crate) fn put(
        &self,
        to: &str,
        replace: bool,
        put: impl FnOnce() -> Result<(), Refusal>,
    ) -> Result<(Option<String>, Option<PathBuf>), Refusal> {
        let way = Way::to(above(to)?)?;
        let replaced = if replace {
            Some(self.bin.put(Path::new(to))?)
        } else {
            None
        };
        if let Err(why) = put() {
            if let Some(replaced) = replaced {
                self.bin.take(&replaced, Path::new(to))?;
            }
            way.undo();
            return Err(why);
        }
        Ok((way.made, replaced))
    }

    pub(crate) fn copy_path(&self, args: &Args) -> Result<Done, Refusal> {
        let from = self.place(args.text("path")?, Want::Take)?;
        args.text("to")?;
        if from.kind == Kind::Missing {
            return Err(Refusal::NotFound);
        }
        let (to, replace) = self.target(args, &from)?;
        let _lock = self.locks.take(&[&from.path, &to])?;
        let mut copied = Copied {
            files: 0,
            left_out: Vec::new(),
        };
        let (made, replaced) = self.put(&to, replace, || {
            copied = self.copy(&from.path, &to)?;
            Ok(())
        })?;
        let undo = self.not_there_before(&to, made, replaced)?;
        let value = json!({ "path": to, "files": copied.files, "left_out": copied.left_out });
        Ok(Done {
            value,
            path: from.path,
            to: Some(to),
            undo,
        })
    }

    /// Copies to a place that is free. It is there only when all of it is.
    fn copy(&self, from: &str, to: &str) -> Result<Copied, Refusal> {
        let new = self.unfinished(above(to)?);
        let mut copied = Copied {
            files: 0,
            left_out: Vec::new(),
        };
        let done = self
            .copy_into(from, &new, &mut copied)
            .and_then(|()| rename(&new, to));
        if done.is_err() {
            // Only copies are in it.
            let _ = fs::remove_file(long(&new));
            let _ = fs::remove_dir_all(long(&new));
        }
        done.map(|()| copied)
    }

    fn copy_into(&self, from: &str, to: &str, copied: &mut Copied) -> Result<(), Refusal> {
        if !fs::metadata(long(from))?.is_dir() {
            fs::copy(long(from), long(to))?;
            copied.files += 1;
            return Ok(());
        }
        fs::create_dir(long(to))?;
        for item in place::items(from)? {
            if item.what == What::Link || self.secrets.has(&item.path) {
                copied.left_out.push(item.path);
            } else {
                self.copy_into(&item.path, &join(to, &item.name), copied)?;
            }
        }
        Ok(())
    }

    /// Moves, also to another drive. Returns the links that did not come along.
    fn shift(&self, from: &str, to: &str) -> Result<Vec<String>, Refusal> {
        match fs::exists(long(to)) {
            // Only upper and lower case change.
            Ok(true) if same(from, to) => {}
            Ok(true) => return Err(Refusal::Exists { hash: None }),
            _ => {}
        }
        let drive = |path: &str| path.get(..1).map(str::to_ascii_uppercase);
        if drive(from) == drive(to) {
            rename(from, to)?;
            return Ok(Vec::new());
        }
        let copied = self.copy(from, to)?;
        if let Err(why) = self.bin.put(Path::new(from)) {
            // The original is still there, so the copy may go.
            let _ = fs::remove_file(long(to));
            let _ = fs::remove_dir_all(long(to));
            return Err(why);
        }
        Ok(copied.left_out)
    }

    pub(crate) fn move_path(&self, args: &Args) -> Result<Done, Refusal> {
        let to = args.text("to")?;
        let from = self.whole(args.text("path")?)?;
        let wanted = place::clean(to)?;
        let there = place::resolve(&wanted)?;
        let (to, replace) = match (split(&from.path), split(&wanted)) {
            // Another way to write the same name.
            (Some((folder, old)), Some((_, new)))
                if same(&there.path, &from.path) && same(old, new) && old != new =>
            {
                (join(folder, new), false)
            }
            _ => self.target(args, &from)?,
        };
        let _lock = self.locks.take(&[&from.path, &to])?;
        let _held = hold(above(&from.path)?)?;
        let mut left_out = Vec::new();
        let (made, replaced) = self.put(&to, replace, || {
            left_out = self.shift(&from.path, &to)?;
            Ok(())
        })?;
        let undo = Undo::Back {
            from: to.clone(),
            to: from.path.clone(),
            made,
            replaced,
        };
        let value = json!({ "path": to, "left_out": left_out });
        Ok(Done {
            value,
            path: from.path,
            to: Some(to),
            undo: Some(undo),
        })
    }

    pub(crate) fn delete_path(&self, args: &Args) -> Result<Done, Refusal> {
        let path = self.whole(args.text("path")?)?.path;
        let _lock = self.locks.take(&[&path])?;
        let _held = hold(above(&path)?)?;
        let place = self.bin.put(Path::new(&path))?;
        let value = json!({ "path": path, "deleted": true });
        let undo = Some(Undo::Return {
            place,
            path: path.clone(),
        });
        Ok(Done {
            value,
            path,
            to: None,
            undo,
        })
    }

    /// The user's own doing, so no rights are asked. What was changed since is only lost when `force` says so,
    /// and even then it is kept.
    pub(crate) fn take_back(&self, undo: Undo, force: bool) -> Result<Done, Refusal> {
        let done = |path: String, to: Option<String>, undo| Done {
            value: Value::Null,
            path,
            to,
            undo,
        };
        match undo {
            Undo::Restore { path, kept, after } => {
                let original = self.store.kept(&kept)?;
                let _lock = self.locks.take(&[&path])?;
                if !fs::exists(long(&path))? {
                    if !force {
                        return Err(Refusal::Stale);
                    }
                    let made = self.create(&path, &original)?;
                    let undo = self.not_there_before(&path, made, None)?;
                    return Ok(done(path, None, undo));
                }
                let _held = hold(above(&path)?)?;
                let mut file = place::open_to_change(&path)?;
                let bytes = read_all(&mut file)?;
                if hash(&bytes) != after && !force {
                    return Err(Refusal::Stale);
                }
                let kept = self.store.keep(&bytes)?;
                self.swap(&path, &original)?;
                let after = hash(&original);
                let undo = Undo::Restore {
                    path: path.clone(),
                    kept,
                    after,
                };
                Ok(done(path, None, Some(undo)))
            }
            Undo::Remove {
                path,
                print: known,
                made,
                replaced,
            } => {
                let _lock = self.locks.take(&[&path])?;
                let now = print(&path)?.ok_or(Refusal::NotFound)?;
                if now != known && !force {
                    return Err(Refusal::Stale);
                }
                let folder = above(&path)?;
                let held = hold(folder)?;
                let place = self.bin.put(Path::new(&path))?;
                if let Some(replaced) = replaced {
                    self.bin.take(&replaced, Path::new(&path))?;
                    return Ok(done(path, None, None));
                }
                drop(held);
                clear(made.as_deref(), folder);
                let undo = Undo::Return {
                    place,
                    path: path.clone(),
                };
                Ok(done(path, None, Some(undo)))
            }
            Undo::Back {
                from,
                to,
                made,
                replaced,
            } => {
                let _lock = self.locks.take(&[&from, &to])?;
                if !fs::exists(long(&from))? {
                    return Err(Refusal::NotFound);
                }
                let folder = above(&from)?;
                let held = hold(folder)?;
                let (way, _) = self.put(&to, false, || self.shift(&from, &to).map(drop))?;
                if let Some(replaced) = replaced {
                    self.bin.take(&replaced, Path::new(&from))?;
                    return Ok(done(from, Some(to), None));
                }
                drop(held);
                clear(made.as_deref(), folder);
                let undo = Undo::Back {
                    from: to.clone(),
                    to: from.clone(),
                    made: way,
                    replaced: None,
                };
                Ok(done(from, Some(to), Some(undo)))
            }
            Undo::Return { place, path } => {
                let _lock = self.locks.take(&[&path])?;
                if fs::exists(long(&path))? {
                    return Err(Refusal::Exists { hash: None });
                }
                let (made, _) =
                    self.put(&path, false, || self.bin.take(&place, Path::new(&path)))?;
                let undo = self.not_there_before(&path, made, None)?;
                Ok(done(path, None, undo))
            }
        }
    }
}

fn write_new(path: &str, bytes: &[u8]) -> Result<(), Refusal> {
    let mut file = File::create_new(long(path))?;
    file.write_all(bytes)?;
    Ok(file.sync_all()?)
}
