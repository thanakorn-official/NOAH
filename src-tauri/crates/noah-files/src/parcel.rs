//! A file or folder on its way to another PC: for each entry the length of its head, the head as JSON, and the
//! bytes of a file. Nothing in it is believed on arrival.
use crate::place::{self, Kind, Place, What, join, long};
use crate::work::{Done, Want, above};
use crate::{Refusal, Tools};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fs::{self, File, FileTimes};
use std::io::{Read, Write};
use std::time::{Duration, UNIX_EPOCH};

const LONGEST_HEAD: u32 = 1024 * 1024;
/// Of what was left out, only so many are named.
const MOST_NAMED: usize = 200;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Head {
    /// `path` is below what was sent, and empty for that itself.
    Folder {
        path: String,
    },
    File {
        path: String,
        size: u64,
        /// Nanoseconds since 1970.
        modified: u64,
    },
    End {
        left_out: Vec<String>,
    },
}

pub struct Parcel<'t> {
    tools: &'t Tools,
    from: Place,
}

fn put_head(out: &mut dyn Write, head: &Head) -> Result<(), Refusal> {
    let bytes = serde_json::to_vec(head).map_err(|_| Refusal::Lost)?;
    let length = (bytes.len() as u32).to_be_bytes();
    let sent = out.write_all(&length).and_then(|()| out.write_all(&bytes));
    sent.map_err(|_| Refusal::Lost)
}

fn get_head(from: &mut dyn Read) -> Result<Head, Refusal> {
    let mut length = [0; 4];
    from.read_exact(&mut length).map_err(|_| Refusal::Lost)?;
    let length = u32::from_be_bytes(length);
    if length > LONGEST_HEAD {
        return Err(Refusal::Lost);
    }
    let mut bytes = vec![0; length as usize];
    from.read_exact(&mut bytes).map_err(|_| Refusal::Lost)?;
    serde_json::from_slice(&bytes).map_err(|_| Refusal::Lost)
}

impl Parcel<'_> {
    pub fn path(&self) -> &str {
        &self.from.path
    }

    /// When this fails, the other side must notice that the rest is missing.
    pub fn write(&self, out: &mut dyn Write) -> Result<(), Refusal> {
        let mut left_out = Vec::new();
        self.write_one(&self.from.path, "", out, &mut left_out)?;
        left_out.truncate(MOST_NAMED);
        put_head(out, &Head::End { left_out })?;
        out.flush().map_err(|_| Refusal::Lost)
    }

    fn write_one(
        &self,
        path: &str,
        name: &str,
        out: &mut dyn Write,
        left_out: &mut Vec<String>,
    ) -> Result<(), Refusal> {
        let name_of = |below: &str| {
            let below = below.to_string();
            if name.is_empty() {
                below
            } else {
                format!(r"{name}\{below}")
            }
        };
        let mut file = place::open_to_read(path)?;
        let about = file.metadata()?;
        if about.is_dir() {
            put_head(out, &Head::Folder { path: name.into() })?;
            for item in place::items(path)? {
                if item.what == What::Link || self.tools.secrets.has(&item.path) {
                    left_out.push(item.path);
                } else {
                    self.write_one(&item.path, &name_of(&item.name), out, left_out)?;
                }
            }
            return Ok(());
        }
        let modified = about
            .modified()?
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        let size = about.len();
        let modified = modified.as_nanos() as u64;
        put_head(
            out,
            &Head::File {
                path: name.into(),
                size,
                modified,
            },
        )?;
        let mut part = vec![0; 256 * 1024];
        let mut left = size;
        while left > 0 {
            let most = part.len().min(usize::try_from(left).unwrap_or(usize::MAX));
            let length = file.read(&mut part[..most])?;
            if length == 0 {
                // It became shorter meanwhile.
                return Err(Refusal::Stale);
            }
            out.write_all(&part[..length]).map_err(|_| Refusal::Lost)?;
            left -= length as u64;
        }
        Ok(())
    }
}

/// A path below the folder that arrives, and nothing else.
fn below(path: &str) -> Result<&str, Refusal> {
    let whole = format!(r"C:\{path}");
    if path.is_empty() || place::clean(&whole)? != whole {
        return Err(Refusal::BadPath);
    }
    Ok(path)
}

impl Tools {
    /// Something to send, if the user allows it to leave this PC.
    pub fn parcel(&self, path: &str) -> Result<Parcel<'_>, Refusal> {
        let from = self.place(path, Want::Take)?;
        if from.kind == Kind::Missing {
            return Err(Refusal::NotFound);
        }
        Ok(Parcel { tools: self, from })
    }

    fn landing(&self, to: &str, replace: Option<&str>) -> Result<(String, bool), Refusal> {
        // Something from outside, of which nothing is known yet.
        let from = Place {
            path: String::new(),
            kind: Kind::File,
        };
        self.free(to, replace, &from)
    }

    /// Whether a parcel would be taken, before it is sent.
    pub fn may_receive(&self, to: &str, replace: Option<&str>) -> Result<(), Refusal> {
        self.landing(to, replace).map(drop)
    }

    /// Takes in a parcel. It is there only when all of it has come.
    pub fn receive(
        &self,
        who: &str,
        to: &str,
        replace: Option<&str>,
        parcel: &mut dyn Read,
    ) -> Result<Value, Refusal> {
        let done = self.take_in(to, replace, parcel);
        self.finish(who, "send_path", to, done)
    }

    fn take_in(
        &self,
        to: &str,
        replace: Option<&str>,
        parcel: &mut dyn Read,
    ) -> Result<Done, Refusal> {
        let (to, _) = self.landing(to, replace)?;
        let _lock = self.locks.take(&[&to])?;
        // All of it comes first, so that nothing is replaced for half a parcel.
        let mut came = (0, Vec::new());
        let mut replaced = None;
        let (made, _) = self.put(&to, false, || {
            let new = self.unfinished(above(&to)?);
            let done = self.unpack(parcel, &new, &to).and_then(|all| {
                came = all;
                // It took a while: is the place still what it was?
                let (_, replace) = self.landing_now(&to, replace, &new)?;
                if replace {
                    replaced = Some(self.bin.put(to.as_ref())?);
                }
                crate::bin::rename(&new, &to).inspect_err(|_| {
                    if let Some(old) = replaced.take() {
                        let _ = self.bin.take(&old, to.as_ref());
                    }
                })
            });
            if done.is_err() {
                // Only what came is in it.
                let _ = fs::remove_file(long(&new));
                let _ = fs::remove_dir_all(long(&new));
            }
            done
        })?;
        let undo = self.not_there_before(&to, made, replaced)?;
        let value = json!({ "path": to, "files": came.0, "left_out": came.1 });
        Ok(Done {
            value,
            path: to,
            to: None,
            undo,
        })
    }

    /// A folder never takes the place of a file.
    fn landing_now(
        &self,
        to: &str,
        replace: Option<&str>,
        new: &str,
    ) -> Result<(String, bool), Refusal> {
        let folder = fs::metadata(long(new))?.is_dir();
        if folder && fs::exists(long(to))? {
            return Err(Refusal::Exists { hash: None });
        }
        self.landing_locked(to, replace)
    }

    fn unpack(
        &self,
        parcel: &mut dyn Read,
        new: &str,
        to: &str,
    ) -> Result<(u64, Vec<String>), Refusal> {
        let mut files = 0;
        let mut first = true;
        let mut left_out = Vec::new();
        loop {
            let head = get_head(parcel)?;
            let place = |path: &str| -> Result<(String, bool), Refusal> {
                if first {
                    return if path.is_empty() {
                        Ok((new.into(), false))
                    } else {
                        Err(Refusal::BadPath)
                    };
                }
                let path = below(path)?;
                Ok((join(new, path), self.secrets.has(&join(to, path))))
            };
            match head {
                Head::Folder { path } => {
                    let (place, secret) = place(&path)?;
                    if secret {
                        return Err(Refusal::Protected);
                    }
                    fs::create_dir(long(&place))?;
                }
                Head::File {
                    path,
                    size,
                    modified,
                } => {
                    let (place, secret) = place(&path)?;
                    if secret {
                        return Err(Refusal::Protected);
                    }
                    let mut file = File::create_new(long(&place))?;
                    copy(parcel, &mut file, size)?;
                    let time = UNIX_EPOCH.checked_add(Duration::from_nanos(modified));
                    if let Some(time) = time {
                        // A time Windows cannot keep is no reason to refuse the file.
                        let _ = file.set_times(FileTimes::new().set_modified(time));
                    }
                    files += 1;
                }
                Head::End { left_out: _ } if first => return Err(Refusal::Lost),
                Head::End { left_out: names } => {
                    left_out.extend(names.into_iter().take(MOST_NAMED));
                    return Ok((files, left_out));
                }
            }
            first = false;
        }
    }
}

fn copy(from: &mut dyn Read, to: &mut File, size: u64) -> Result<(), Refusal> {
    let mut part = vec![0; 256 * 1024];
    let mut left = size;
    while left > 0 {
        let most = part.len().min(usize::try_from(left).unwrap_or(usize::MAX));
        let length = from.read(&mut part[..most]).map_err(|_| Refusal::Lost)?;
        if length == 0 {
            return Err(Refusal::Lost);
        }
        to.write_all(&part[..length])?;
        left -= length as u64;
    }
    Ok(())
}
