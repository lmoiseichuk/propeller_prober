//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The card's files over the console (doc/protocol.md, "Commands": `file list
//! folder=<path>`, `file get path=<path>`, `file delete path=<path>`), for
//! the Python tool. Each runs on the card's thread, as a card job.
//!
//! **Paths are the card's, relative to its root**: `manual/1_bottom.wav`, never
//! `/card/...`. A path with `..`, a leading `/` or a backslash is refused, so
//! nothing outside the card is ever named.
//!
//! `file get` sends the file as `file_data index=<n> data=<base64>` lines of
//! 3,072 bytes each (4,096 characters of base64, within a line's 4,200), then
//! `file_end bytes=<n> crc32=<hex>`: the CRC-32 of IEEE 802.3, the one
//! Python's `zlib.crc32` computes, so the host can check what it got.

use std::fs;
use std::io::Read;
use std::path::PathBuf;

use crate::drivers::card::MOUNT_POINT;
use crate::lines;

/// Bytes a `file_data` line carries.
const PIECE: usize = 3072;

/// Why a file command was refused: its error code and its words.
pub type Refusal = (&'static str, String);

/// The card's path for a path the console named, checked. Public for the
/// web server's `GET /files/<path>` (web.rs), which follows the same rule.
pub fn resolve(path: &str) -> Result<PathBuf, Refusal> {
    let path = path.trim();
    if path.starts_with('/') || path.contains('\\') {
        return Err(("refused", format!("{path}: a path on the card, relative to its root, as manual/1_bottom.wav")));
    }
    // Each part of the path is a plain name: no `..`, and no `.` either.
    for part in path.split('/') {
        if part == ".." || part == "." {
            return Err(("refused", format!("{path}: no . or .. in a path")));
        }
    }
    let mut full = PathBuf::from(MOUNT_POINT);
    if !path.is_empty() {
        full.push(path);
    }
    Ok(full)
}

/// `file list folder=<path>`: an `item file` line for each entry, folders with
/// a trailing `/` and no size. Answers how many.
pub fn list(folder: &str) -> Result<usize, Refusal> {
    let full = resolve(folder)?;
    let entries = match fs::read_dir(&full) {
        Ok(entries) => entries,
        Err(error) => return Err(("not_found", format!("{folder}: {error}"))),
    };
    let prefix = match folder.trim().trim_end_matches('/') {
        "" => String::new(),
        trimmed => format!("{trimmed}/"),
    };
    let mut count = 0;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        match entry.metadata() {
            Ok(metadata) if metadata.is_dir() => lines::say!("item file path={prefix}{name}/ bytes=-"),
            Ok(metadata) => lines::say!("item file path={prefix}{name} bytes={}", metadata.len()),
            Err(_) => lines::say!("item file path={prefix}{name} bytes=-"),
        }
        count += 1;
    }
    Ok(count)
}

/// `file get path=<path>`: the file in `file_data` lines, then `file_end`.
/// Answers its size and CRC-32.
pub fn get(path: &str) -> Result<(u64, u32), Refusal> {
    let full = resolve(path)?;
    let mut file = match fs::File::open(&full) {
        Ok(file) => file,
        Err(error) => return Err(("not_found", format!("{path}: {error}"))),
    };
    // Starting on a cache line, so that the card's DMA reads straight into
    // it (drivers/card.rs, DmaPiece).
    let mut storage = crate::drivers::card::DmaPiece::new(PIECE);
    let piece = storage.bytes();
    let mut crc = Crc32::new();
    let mut total: u64 = 0;
    let mut index = 0u32;
    loop {
        // Fill the piece whole, unless the file ends first: a short read is
        // not the end of the file.
        let mut filled = 0;
        while filled < PIECE {
            match file.read(&mut piece[filled..]) {
                Ok(0) => break,
                Ok(count) => filled += count,
                Err(error) => return Err(("refused", format!("{path}: read failed after {total} bytes: {error}"))),
            }
        }
        if filled == 0 {
            break;
        }
        crc.add(&piece[..filled]);
        total += filled as u64;
        lines::say!("file_data index={index} data={}", terminal::base64::encode(&piece[..filled]));
        index += 1;
        if filled < PIECE {
            break;
        }
    }
    let value = crc.value();
    lines::say!("file_end bytes={total} crc32={value:08x}");
    Ok((total, value))
}

/// `file delete path=<path>`: a file, or a folder with all it holds; never
/// the card's root.
pub fn delete(path: &str) -> Result<(), Refusal> {
    if path.trim().trim_end_matches('/').is_empty() {
        return Err(("refused", "not the card's root".to_string()));
    }
    let full = resolve(path)?;
    let metadata = match fs::metadata(&full) {
        Ok(metadata) => metadata,
        Err(error) => return Err(("not_found", format!("{path}: {error}"))),
    };
    let removed = match metadata.is_dir() {
        true => fs::remove_dir_all(&full),
        false => fs::remove_file(&full),
    };
    match removed {
        Ok(()) => Ok(()),
        Err(error) => Err(("refused", format!("{path}: {error}"))),
    }
}

/// CRC-32 of IEEE 802.3 (reflected, polynomial 0xEDB88320), as zlib has it.
struct Crc32 {
    value: u32,
}

/// Its table, built when the firmware is compiled: a `const` is evaluated
/// by the compiler, so the board only looks the values up.
const CRC_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut index = 0;
    // `while`, because `for` is not allowed in a constant's initialiser.
    while index < 256 {
        let mut value = index as u32;
        let mut bit = 0;
        while bit < 8 {
            value = match value & 1 {
                1 => (value >> 1) ^ 0xEDB8_8320,
                _ => value >> 1,
            };
            bit += 1;
        }
        table[index] = value;
        index += 1;
    }
    table
};

impl Crc32 {
    fn new() -> Crc32 {
        Crc32 { value: 0xFFFF_FFFF }
    }

    fn add(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.value = CRC_TABLE[((self.value ^ byte as u32) & 0xFF) as usize] ^ (self.value >> 8);
        }
    }

    fn value(&self) -> u32 {
        !self.value
    }
}
