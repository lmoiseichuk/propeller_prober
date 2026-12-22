//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **`GET /pack`: one ZIP of experiments, or of a folder** (protocol.md, "Download").
//!
//! - `GET /pack?id=<id>&id=<id>...`: each experiment's folder, `experiments/<id>/`, as it is on
//!   the card, with a `README.txt` and an `index.json` listing the experiments packed. The
//!   experiments page ticks an experiment's base with it, for the analyzer.
//! - `GET /pack?folder=<path>`: one folder of the card, `manual` for the recordings `record`
//!   makes, as `<folder>/...`.
//!
//! Every file is stored, never compressed, its CRC-32 counted as it streams (crates/pack): the
//! WAV files are nearly all of a pack and do not shrink. The reply says the pack's exact length
//! before its first byte, so a browser shows the progress and knows a pack cut short. It runs on
//! the download thread (web.rs), the card claimed for it as for any download: one at a time, and
//! never while a recording or an experiment holds the card. **Its memory is PSRAM's**, but for the
//! chunk the card is read into (web.rs, `crate::placement::in_psram` around [`stream`]): the list
//! of files, which grows with every experiment packed, never comes from the internal RAM the
//! Wi-Fi needs.

use std::ffi::CStr;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use pack::{DosTime, Entry, Writer};

use crate::drivers::card::MOUNT_POINT;
use crate::files;

/// The most experiments one pack takes: a pack of a few experiments is the use; past that, the
/// card in a reader.
const MOST_EXPERIMENTS: usize = 20;

/// What a pack holds, from its query.
pub enum Query {
    /// Experiments' ids, each a folder under `experiments/`.
    Experiments(Vec<String>),
    /// One folder of the card, relative to its root.
    Folder(String),
}

/// How a pack ended.
pub enum Outcome {
    /// Sent whole.
    Whole,
    /// Refused before its first byte: the reply's status and words.
    Refused(&'static CStr, String),
    /// Cut short after its head: the connection cannot carry another reply.
    Broken,
}

/// **The query, checked**: `Err` with the words of a 400 reply. Ids are an experiment's own
/// characters, letters, digits, `-` and `_`; a folder follows the console's `file` rule.
pub fn parse(query: &str) -> Result<Query, String> {
    let mut ids: Vec<String> = Vec::new();
    let mut folder: Option<String> = None;
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let Some((key, value)) = pair.split_once('=') else {
            return Err(format!("{pair}: id=<experiment> or folder=<path>"));
        };
        match key {
            "id" => {
                let valid = !value.is_empty() && value.len() <= 64 && value.chars().all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_');
                if !valid {
                    return Err(format!("{value}: an experiment's id is letters, digits, - and _"));
                }
                if !ids.iter().any(|id| id == value) {
                    ids.push(value.to_string());
                }
            }
            "folder" => {
                let Some(decoded) = crate::web::percent_decode(value) else {
                    return Err("a malformed %-escape in the folder".to_string());
                };
                let trimmed = decoded.trim_matches('/').to_string();
                if trimmed.is_empty() {
                    return Err("a folder of the card, not its root: folder=manual".to_string());
                }
                if let Err((_, why)) = files::resolve(&trimmed) {
                    return Err(why);
                }
                folder = Some(trimmed);
            }
            _ => return Err(format!("{key}: id=<experiment> or folder=<path>")),
        }
    }
    match (ids.is_empty(), folder) {
        (false, None) if ids.len() <= MOST_EXPERIMENTS => Ok(Query::Experiments(ids)),
        (false, None) => Err(format!("at most {MOST_EXPERIMENTS} experiments a pack")),
        (true, Some(folder)) => Ok(Query::Folder(folder)),
        (true, None) => Err("nothing to pack: id=<experiment>, or folder=<path>".to_string()),
        (false, Some(_)) => Err("experiments or a folder, not both".to_string()),
    }
}

/// Where a file's bytes come from.
enum Source {
    /// A file on the card.
    Card(PathBuf),
    /// Made for the pack: README.txt and index.json.
    Memory(Vec<u8>),
}

/// One file of the pack.
struct Item {
    entry: Entry,
    source: Source,
}

/// **Send a pack**: its head, then each file in pieces of `piece`'s length, then its directory,
/// each through `send`, which answers `false` once the browser has gone.
pub fn stream(query: &Query, piece: &mut [u8], send: &mut dyn FnMut(&[u8]) -> bool) -> Outcome {
    let (items, name) = match plan(query) {
        Ok(planned) => planned,
        Err((status, why)) => return Outcome::Refused(status, why),
    };
    let entries: Vec<Entry> = items.iter().map(|item| item.entry.clone()).collect();
    let length = match pack::length(&entries) {
        Ok(length) => length,
        Err(error) => return Outcome::Refused(c"413 Content Too Large", error.to_string()),
    };
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/zip\r\nContent-Length: {length}\r\n\
         Content-Disposition: attachment; filename=\"{name}\"\r\nCache-Control: no-store\r\n\
         Connection: close\r\nX-Content-Type-Options: nosniff\r\n\r\n"
    );
    if !send(head.as_bytes()) {
        return Outcome::Broken;
    }
    let mut writer = Writer::new();
    for item in &items {
        let header = match writer.begin_entry(&item.entry) {
            Ok(header) => header,
            Err(_) => return Outcome::Broken,
        };
        if !send(&header) {
            return Outcome::Broken;
        }
        let sent = match &item.source {
            Source::Card(path) => send_file(path, item.entry.size, &mut writer, piece, send),
            Source::Memory(bytes) => match writer.data(bytes) {
                Ok(()) => send(bytes),
                Err(_) => false,
            },
        };
        if !sent {
            return Outcome::Broken;
        }
        // A file that grew or shrank while it went makes the length already sent wrong: the
        // pack ends here, short, which the browser sees against its Content-Length.
        let descriptor = match writer.end_entry() {
            Ok(descriptor) => descriptor,
            Err(_) => return Outcome::Broken,
        };
        if !send(&descriptor) {
            return Outcome::Broken;
        }
    }
    match writer.finish() {
        Ok(tail) => match send(&tail) {
            true => Outcome::Whole,
            false => Outcome::Broken,
        },
        Err(_) => Outcome::Broken,
    }
}

/// A file's bytes from the card, in pieces, through the writer's count and CRC.
fn send_file(path: &Path, size: u64, writer: &mut Writer, piece: &mut [u8], send: &mut dyn FnMut(&[u8]) -> bool) -> bool {
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return false,
    };
    let mut left = size;
    while left > 0 {
        let wanted = match usize::try_from(left) {
            Ok(left) if left < piece.len() => left,
            _ => piece.len(),
        };
        let read = match crate::web::read_full(&mut file, &mut piece[..wanted]) {
            Ok(0) | Err(_) => return false,
            Ok(read) => read,
        };
        if writer.data(&piece[..read]).is_err() || !send(&piece[..read]) {
            return false;
        }
        left -= read as u64;
    }
    true
}

/// **Every file the pack holds**, in a fixed order, and the pack's file name; or the reply's
/// status and words when a folder is missing.
fn plan(query: &Query) -> Result<(Vec<Item>, String), (&'static CStr, String)> {
    let mut items = Vec::new();
    match query {
        Query::Experiments(ids) => {
            for id in ids {
                let folder = Path::new(MOUNT_POINT).join("experiments").join(id);
                if !folder.is_dir() {
                    return Err((c"404 Not Found", format!("no experiment {id} on the card")));
                }
                walk(&folder, id, &mut items);
            }
            items.push(memory_item("README.txt", readme(ids).into_bytes()));
            items.push(memory_item("index.json", index(ids).into_bytes()));
            let name = match ids.as_slice() {
                [one] => format!("{one}.zip"),
                _ => format!("pack_of_{}_experiments.zip", ids.len()),
            };
            Ok((items, name))
        }
        Query::Folder(folder) => {
            let path = Path::new(MOUNT_POINT).join(folder);
            if !path.is_dir() {
                return Err((c"404 Not Found", format!("no folder {folder} on the card")));
            }
            walk(&path, folder, &mut items);
            // The last part of the folder names the pack: `manual.zip`.
            let last = match folder.rsplit('/').next() {
                Some(last) => last,
                None => folder.as_str(),
            };
            Ok((items, format!("{last}.zip")))
        }
    }
}

/// Every file under `folder`, its name in the pack `<prefix>/<path under the folder>`, folders
/// walked in name order so that the same card always gives the same pack.
fn walk(folder: &Path, prefix: &str, items: &mut Vec<Item>) {
    let mut entries: Vec<_> = match fs::read_dir(folder) {
        // `flatten` keeps the entries that read well and skips any that failed.
        Ok(entries) => entries.flatten().collect(),
        Err(_) => return,
    };
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let inside = format!("{prefix}/{name}");
        let metadata = match entry.metadata() {
            Ok(metadata) => metadata,
            Err(_) => continue,
        };
        if metadata.is_dir() {
            walk(&entry.path(), &inside, items);
            continue;
        }
        let modified = match metadata.modified() {
            Ok(time) => dos_time(time),
            Err(_) => DosTime::EARLIEST,
        };
        items.push(Item { entry: Entry { name: inside, size: metadata.len(), modified }, source: Source::Card(entry.path()) });
    }
}

/// A file made for the pack, dated as the pack's earliest moment: its date says nothing.
fn memory_item(name: &str, bytes: Vec<u8>) -> Item {
    Item { entry: Entry { name: name.to_string(), size: bytes.len() as u64, modified: DosTime::EARLIEST }, source: Source::Memory(bytes) }
}

/// A file's time on the card as the ZIP holds it.
fn dos_time(time: std::time::SystemTime) -> DosTime {
    let seconds = match time.duration_since(UNIX_EPOCH) {
        Ok(since) => since.as_secs(),
        Err(_) => return DosTime::EARLIEST,
    };
    let Ok(seconds) = u32::try_from(seconds) else {
        return DosTime::EARLIEST;
    };
    let civil = clock::civil_from(seconds);
    DosTime::from_civil(civil.year as i32, civil.month, civil.day, civil.hour, civil.minute, civil.second)
}

/// The pack's README.txt: what it holds, for whoever opens it without the stand.
fn readme(ids: &[String]) -> String {
    let mut text = String::new();
    text.push_str("propeller_prober: a pack of experiments\n\n");
    text.push_str("Each experiment's folder is here as it was on the stand's card; its own README.txt\n");
    text.push_str("says what each of its files holds. index.json lists the experiments.\n\n");
    for id in ids {
        text.push_str(id);
        text.push('\n');
    }
    text.push_str(&format!("\nMade by firmware {}.\n", env!("FIRMWARE_VERSION")));
    text
}

/// The pack's index.json: the experiments it holds. Each one's config.json has the rest: its
/// kind, name, propeller and base.
fn index(ids: &[String]) -> String {
    let listed: Vec<String> = ids.iter().map(|id| format!("    {{\"id\": \"{id}\", \"config\": \"{id}/config.json\"}}")).collect();
    format!("{{\n  \"pack\": 1,\n  \"firmware\": \"{}\",\n  \"experiments\": [\n{}\n  ]\n}}\n", env!("FIRMWARE_VERSION"), listed.join(",\n"))
}
