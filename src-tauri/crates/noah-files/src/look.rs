//! Finding and reading. Nothing here changes anything.
use crate::args::Args;
use crate::place::{self, Item, Kind, What};
use crate::text::Text;
use crate::work::{Done, Want, hash};
use crate::{Level, Refusal, Tools};
use serde_json::{Value, json};
use std::collections::VecDeque;
use std::io::Read;
use std::time::{Duration, Instant};
use windows::Win32::Storage::FileSystem::GetLogicalDrives;

pub const LARGEST: u64 = 10 * 1024 * 1024;
const MOST_LINES: u64 = 2000;
const MOST_TEXT: usize = 256 * 1024;
const MOST_ENTRIES: usize = 500;
const MOST_MATCHES: usize = 200;
const LONGEST: Duration = Duration::from_secs(10);
/// Of a line that was found.
const MOST_LETTERS: usize = 300;
const NOT_SEARCHED: [&str; 3] = [".git", "node_modules", "target"];

/// `*` is anything, `?` one letter. Upper and lower case are the same.
fn fits(name: &str, pattern: &str) -> bool {
    let letters = |text: &str| text.to_lowercase().chars().collect::<Vec<_>>();
    let (name, pattern) = (letters(name), letters(pattern));
    let (mut n, mut p) = (0, 0);
    // Where the last `*` was, and how much of the name it has taken.
    let mut star = None;
    while n < name.len() {
        match pattern.get(p) {
            Some('*') => {
                star = Some((p, n));
                p += 1;
            }
            Some(letter) if *letter == '?' || *letter == name[n] => {
                n += 1;
                p += 1;
            }
            _ => {
                let Some((at, taken)) = star else {
                    return false;
                };
                star = Some((at, taken + 1));
                (n, p) = (taken + 1, at + 1);
            }
        }
    }
    pattern[p..].iter().all(|letter| *letter == '*')
}

pub fn read_all(file: &mut std::fs::File) -> Result<Vec<u8>, Refusal> {
    if file.metadata()?.len() > LARGEST {
        return Err(Refusal::TooLarge);
    }
    let mut bytes = Vec::new();
    file.take(LARGEST + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > LARGEST {
        return Err(Refusal::TooLarge);
    }
    Ok(bytes)
}

impl Tools {
    pub fn about_this_pc(&self) -> Value {
        let rights = self.rights();
        let mut about =
            json!({ "name": self.pc, "here": true, "online": true, "access": rights.level });
        about["folders"] = match rights.level {
            Level::Off => json!([]),
            Level::Folders | Level::Full => json!(rights.folders),
        };
        about["commands"] = (rights.commands && rights.level != Level::Off).into();
        if rights.level == Level::Full {
            let drives = unsafe { GetLogicalDrives() };
            let there = (0..26u8).filter(|n| drives >> n & 1 == 1);
            let names: Vec<_> = there
                .map(|n| format!(r"{}:\", (b'A' + n) as char))
                .collect();
            about["drives"] = json!(names);
        }
        about
    }

    pub(crate) fn list_files(&self, args: &Args) -> Result<Done, Refusal> {
        let depth = args.number("depth", 1, 10)?;
        let place = self.place(args.text("path")?, Want::Read)?;
        match place.kind {
            Kind::Missing => return Err(Refusal::NotFound),
            Kind::Folder => {}
            _ => return Err(Refusal::NotAFolder),
        }
        let mut entries = Vec::new();
        let mut truncated = false;
        let mut open = VecDeque::from([(place.path.clone(), 1)]);
        'all: while let Some((folder, level)) = open.pop_front() {
            let items = match place::items(&folder) {
                Ok(items) => items,
                // One that cannot be opened does not spoil the others.
                Err(_) if folder != place.path => continue,
                Err(why) => return Err(why),
            };
            for item in items {
                if entries.len() == MOST_ENTRIES {
                    truncated = true;
                    break 'all;
                }
                let closed = self.secrets.has(&item.path);
                let mut entry = match item.what {
                    What::File => json!({ "path": item.path, "kind": "file", "size": item.size }),
                    What::Folder => json!({ "path": item.path, "kind": "folder" }),
                    What::Link => json!({ "path": item.path, "kind": "link" }),
                };
                if closed {
                    entry["protected"] = true.into();
                } else if item.what == What::Folder && level < depth {
                    open.push_back((item.path, level + 1));
                }
                entries.push(entry);
            }
        }
        let value = json!({ "path": place.path, "entries": entries, "truncated": truncated });
        Ok(Done::looked(value, place.path))
    }

    pub(crate) fn search_files(&self, args: &Args) -> Result<Done, Refusal> {
        let (query, name) = (args.maybe_text("query")?, args.maybe_text("name")?);
        let query = query.filter(|query| !query.is_empty());
        let match_case = args.flag("match_case")?;
        let path = args.text("path")?;
        if query.is_none() && name.is_none() {
            return Err(Refusal::arguments("query or name is needed"));
        }
        let place = self.place(path, Want::Read)?;
        let mut open = Vec::new();
        let mut files = Vec::new();
        match place.kind {
            Kind::Missing => return Err(Refusal::NotFound),
            Kind::Folder => open.push(place.path.clone()),
            _ => files.push(Item {
                name: place::split(&place.path)
                    .map_or("", |(_, name)| name)
                    .into(),
                path: place.path.clone(),
                what: What::File,
                size: 0,
                modified: 0,
                away: false,
            }),
        }
        let lower = |text: &str| {
            if match_case {
                text.into()
            } else {
                text.to_lowercase()
            }
        };
        let query = query.map(lower);
        let started = Instant::now();
        let mut matches = Vec::new();
        let (mut truncated, mut left_out) = (false, 0);
        'all: loop {
            for item in files.drain(..) {
                if started.elapsed() > LONGEST {
                    truncated = true;
                    break 'all;
                }
                if name.is_some_and(|name| !fits(&item.name, name)) {
                    continue;
                }
                let found = match &query {
                    None => vec![json!({ "path": item.path })],
                    Some(query) => {
                        let text = if item.away || item.size > LARGEST {
                            Err(Refusal::TooLarge)
                        } else {
                            place::open_to_read(&item.path).and_then(|mut file| read_all(&mut file))
                        };
                        let Ok(bytes) = text else {
                            left_out += 1;
                            continue;
                        };
                        // Pictures and programs.
                        let Ok(text) = Text::read(&bytes) else {
                            continue;
                        };
                        let plain = text.plain();
                        let lines = plain.lines().enumerate();
                        let lines = lines.filter(|(_, line)| lower(line).contains(query));
                        lines
                            .take(MOST_MATCHES + 1)
                            .map(|(at, line)| {
                                let line: String = line.trim().chars().take(MOST_LETTERS).collect();
                                json!({ "path": item.path, "line": at + 1, "text": line })
                            })
                            .collect()
                    }
                };
                for one in found {
                    if matches.len() == MOST_MATCHES {
                        truncated = true;
                        break 'all;
                    }
                    matches.push(one);
                }
            }
            let Some(folder) = open.pop() else { break };
            let items = match place::items(&folder) {
                Ok(items) => items,
                Err(_) if folder != place.path => continue,
                Err(why) => return Err(why),
            };
            let mut below = Vec::new();
            for item in items {
                let skip = |name: &&str| place::same(name, &item.name);
                match item.what {
                    _ if self.secrets.has(&item.path) => {}
                    What::File => files.push(item),
                    What::Folder if !NOT_SEARCHED.iter().any(skip) => below.push(item.path),
                    What::Folder | What::Link => {}
                }
            }
            // The first of them is looked at first.
            open.extend(below.into_iter().rev());
        }
        let mut value = json!({ "path": place.path, "matches": matches, "truncated": truncated });
        if left_out > 0 {
            value["files_not_read"] = left_out.into();
        }
        Ok(Done::looked(value, place.path))
    }

    pub(crate) fn read_file(&self, args: &Args) -> Result<Done, Refusal> {
        let start = args.number("start_line", 1, u64::MAX)?;
        let most = args.number("max_lines", MOST_LINES, MOST_LINES)?;
        let path = self.file(args.text("path")?, Want::Read)?;
        // Not while it is being swapped for a newer one.
        let lock = self.locks.take(&[&path])?;
        let bytes = read_all(&mut place::open_to_read(&path)?)?;
        drop(lock);
        let text = Text::read(&bytes)?;
        let plain = text.plain();
        let lines = plain.split_inclusive('\n').count() as u64;
        let mut shown = String::new();
        let mut next = start;
        let mut cut = false;
        for line in
            (plain.split_inclusive('\n')).skip(usize::try_from(start - 1).unwrap_or(usize::MAX))
        {
            if next - start == most || (!shown.is_empty() && shown.len() + line.len() > MOST_TEXT) {
                break;
            }
            next += 1;
            // A single line can be longer than all that may be shown.
            let end = line.floor_char_boundary(MOST_TEXT);
            shown.push_str(&line[..end]);
            if end < line.len() {
                cut = true;
                break;
            }
        }
        let more = next <= lines;
        let mut value = json!({
            "path": path,
            "hash": hash(&bytes),
            "encoding": text.encoding(),
            "newline": text.newline(),
            "lines": lines,
            "start_line": start,
            "text": shown,
            "truncated": more || cut,
        });
        if more {
            value["next_line"] = next.into();
        }
        if cut {
            value["line_cut"] = (next - 1).into();
        }
        Ok(Done::looked(value, path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_matched_with_stars() {
        for (name, pattern, is) in [
            ("a.txt", "*.txt", true),
            ("A.TXT", "a.*", true),
            ("a.txt.bak", "*.txt", false),
            ("abcabd", "*ab?", true),
            ("a", "a?", false),
            ("", "*", true),
            ("ก.md", "?.md", true),
        ] {
            assert_eq!(fits(name, pattern), is, "{name} {pattern}");
        }
    }
}
