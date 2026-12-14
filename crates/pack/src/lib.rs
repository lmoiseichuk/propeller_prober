//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **A ZIP pack written as it streams** (protocol.md, "Download"): the experiments page's
//! `GET /pack?id=<id>&id=<id>...` answers with one ZIP holding each experiment's folder as it is
//! on the card. The board reads each file from the card and sends it on at once, holding no more
//! than a piece of it in memory, so this crate never sees a whole file: it makes the bytes that go
//! **around** the files' bytes, and counts a CRC-32 of each file as its bytes pass through.
//!
//! ## The format, and why this much of it
//!
//! A ZIP is, in order: for each file, a **local header** (its name, its date) and its bytes; then
//! the **central directory**, one record per file with its CRC-32, its size and where its local
//! header starts; then the **end record**, which says where the central directory is. The layouts
//! are PKWARE's APPNOTE.TXT, sections 4.3.7 (local header), 4.3.9 (data descriptor), 4.3.12
//! (central directory header) and 4.3.16 (end of central directory record).
//!
//! - **Every file is stored**, method 0, never deflated: the WAV files are nearly all of a pack
//!   and do not shrink, and the CSV and JSON files are under 1 % of it.
//! - **The CRC-32 comes after the file's bytes**, in a **data descriptor**, because it is known
//!   only once the last byte has gone: bit 3 of the general purpose flags says so, and the local
//!   header then carries zeros where the CRC and the sizes would be (APPNOTE 4.4.4). The central
//!   directory, written last, carries them all.
//! - **Names are UTF-8**, bit 11, and folders are not entries of their own: a name's slashes make
//!   them, as every reader understands.
//! - **No ZIP64**: a pack is refused past 4 GiB ([`PackError::TooBig`]) or 65,535 files. Three
//!   experiments of protocol.md's example with their base are about 430 MB.
//!
//! ## The length before the first byte
//!
//! Every header's size follows from the file's name alone, and every file's size is known from
//! the card before it is read, so [`length`] gives the exact byte count of the whole pack: the
//! HTTP reply carries it as its `Content-Length`, and a browser shows real progress and knows a
//! pack cut short. A file that changes size while it streams breaks that promise, and
//! [`Writer::end_entry`] says so.

/// The size of a local header before its name (APPNOTE 4.3.7).
const LOCAL_HEADER_BYTES: u64 = 30;
/// The size of a data descriptor with its signature (APPNOTE 4.3.9).
const DESCRIPTOR_BYTES: u64 = 16;
/// The size of a central directory record before its name (APPNOTE 4.3.12).
const CENTRAL_RECORD_BYTES: u64 = 46;
/// The size of the end record, with no comment (APPNOTE 4.3.16).
const END_RECORD_BYTES: u64 = 22;

/// The signatures, each a little-endian `u32` that starts its record.
const LOCAL_HEADER_SIGNATURE: u32 = 0x0403_4b50;
const DESCRIPTOR_SIGNATURE: u32 = 0x0807_4b50;
const CENTRAL_RECORD_SIGNATURE: u32 = 0x0201_4b50;
const END_RECORD_SIGNATURE: u32 = 0x0605_4b50;

/// Version 2.0 of the format: stored files and data descriptors need nothing newer.
const VERSION: u16 = 20;
/// The general purpose flags: bit 3, the CRC and sizes in a data descriptor; bit 11, UTF-8 names.
const FLAGS: u16 = (1 << 3) | (1 << 11);
/// Compression method 0: stored.
const STORED: u16 = 0;

/// The largest offset or size a ZIP without its 64-bit extension can hold.
const LARGEST: u64 = u32::MAX as u64;
/// The most files the end record can count.
const MOST_ENTRIES: usize = u16::MAX as usize;

/// One file of a pack, as the card describes it before it is read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Its path inside the pack, `/` between folders: `2026-12-06_1510_p08a/telemetry.csv`.
    pub name: String,
    /// Its size in bytes, from the card's directory.
    pub size: u64,
    /// When it was last written, in the format's own resolution.
    pub modified: DosTime,
}

/// A date and time as a ZIP holds them: MS-DOS's, to two seconds, from 1980 on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DosTime {
    /// Bits 15-9 the year less 1980, 8-5 the month, 4-0 the day.
    pub date: u16,
    /// Bits 15-11 the hour, 10-5 the minute, 4-0 the second halved.
    pub time: u16,
}

impl DosTime {
    /// From a civil date and time. A date before 1980, which the format cannot hold, becomes
    /// its earliest, 1980-01-01 00:00:00, and so does a field out of its range: a card's
    /// clock that was never set reads 1970.
    pub fn from_civil(
        year: i32,
        month: u32,
        day: u32,
        hour: u32,
        minute: u32,
        second: u32,
    ) -> DosTime {
        let fields_valid = (1..=12).contains(&month)
            && (1..=31).contains(&day)
            && hour < 24
            && minute < 60
            && second < 62;
        let in_range = (1980..=2107).contains(&year);
        if !fields_valid || !in_range {
            return DosTime::EARLIEST;
        }
        // `as u16` narrows each field, which the checks above keep within its bits.
        let date = (((year - 1980) as u16) << 9) | ((month as u16) << 5) | day as u16;
        // The format keeps seconds in steps of two: 59 becomes 58, as every writer does.
        let time = ((hour as u16) << 11) | ((minute as u16) << 5) | (second / 2) as u16;
        DosTime { date, time }
    }

    /// 1980-01-01 00:00:00: the format's first moment.
    pub const EARLIEST: DosTime = DosTime {
        date: (1 << 5) | 1,
        time: 0,
    };
}

/// Why a pack cannot be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PackError {
    /// Past 4 GiB, which a ZIP without its 64-bit extension cannot address.
    TooBig,
    /// More than 65,535 files.
    TooManyEntries,
    /// A name longer than 65,535 bytes, or an empty one.
    BadName(String),
    /// A file's bytes did not add up to the size given before it was read: it changed on the
    /// card while it streamed, and the length already sent is wrong.
    SizeChanged {
        name: String,
        declared: u64,
        sent: u64,
    },
    /// [`Writer::data`] or [`Writer::end_entry`] without a file begun, or a file begun before
    /// the last one ended: a mistake in the caller.
    OutOfOrder,
}

impl std::fmt::Display for PackError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PackError::TooBig => write!(
                formatter,
                "the pack would pass 4 GiB: pack fewer experiments at once"
            ),
            PackError::TooManyEntries => write!(
                formatter,
                "more than 65,535 files: pack fewer experiments at once"
            ),
            PackError::BadName(name) => write!(formatter, "a name the format cannot hold: {name}"),
            PackError::SizeChanged {
                name,
                declared,
                sent,
            } => {
                write!(
                    formatter,
                    "{name} changed while it streamed: {declared} bytes declared, {sent} sent"
                )
            }
            PackError::OutOfOrder => {
                write!(formatter, "the pack's records were asked for out of order")
            }
        }
    }
}

/// **The exact length in bytes** of the pack [`Writer`] makes for these entries, in this order:
/// what the HTTP reply's `Content-Length` says before the first byte.
pub fn length(entries: &[Entry]) -> Result<u64, PackError> {
    if entries.len() > MOST_ENTRIES {
        return Err(PackError::TooManyEntries);
    }
    let mut total: u64 = 0;
    for entry in entries {
        check_name(&entry.name)?;
        let name_bytes = entry.name.len() as u64;
        // A file's local header must start below 4 GiB, so its offset is checked before the
        // file is counted; its size too, which the descriptor holds in 32 bits.
        if total > LARGEST || entry.size > LARGEST {
            return Err(PackError::TooBig);
        }
        total += LOCAL_HEADER_BYTES + name_bytes + entry.size + DESCRIPTOR_BYTES;
    }
    // The central directory starts where the last file ended, and the end record holds that
    // offset and the directory's size, each in 32 bits.
    let central_start = total;
    let mut central_bytes: u64 = 0;
    for entry in entries {
        central_bytes += CENTRAL_RECORD_BYTES + entry.name.len() as u64;
    }
    if central_start > LARGEST || central_bytes > LARGEST {
        return Err(PackError::TooBig);
    }
    Ok(central_start + central_bytes + END_RECORD_BYTES)
}

/// A name the format holds: not empty, at most 65,535 bytes, no leading slash.
fn check_name(name: &str) -> Result<(), PackError> {
    if name.is_empty() || name.len() > u16::MAX as usize || name.starts_with('/') {
        return Err(PackError::BadName(name.to_string()));
    }
    Ok(())
}

/// What the central directory needs of a file once it has been sent.
struct Sent {
    name: String,
    modified: DosTime,
    crc: u32,
    size: u32,
    /// Where its local header starts.
    offset: u32,
}

/// The file being sent: its entry, and its bytes counted so far.
struct Current {
    entry: Entry,
    offset: u64,
    crc: Crc32,
    sent: u64,
}

/// **Makes a pack's bytes around its files' own**, in order: for each file,
/// [`Writer::begin_entry`]'s local header, then the file's bytes, each piece passed through
/// [`Writer::data`] on its way out, then [`Writer::end_entry`]'s descriptor; and at the end,
/// [`Writer::finish`]'s central directory and end record. The caller sends each piece as it gets
/// it: the writer keeps only a few dozen bytes per file for the directory.
pub struct Writer {
    sent: Vec<Sent>,
    current: Option<Current>,
    /// Bytes produced so far, the files' own included: the next local header's offset.
    position: u64,
}

impl Default for Writer {
    fn default() -> Writer {
        Writer::new()
    }
}

impl Writer {
    pub fn new() -> Writer {
        Writer {
            sent: Vec::new(),
            current: None,
            position: 0,
        }
    }

    /// The local header of the next file: send it, then the file's bytes.
    pub fn begin_entry(&mut self, entry: &Entry) -> Result<Vec<u8>, PackError> {
        if self.current.is_some() {
            return Err(PackError::OutOfOrder);
        }
        if self.sent.len() >= MOST_ENTRIES {
            return Err(PackError::TooManyEntries);
        }
        check_name(&entry.name)?;
        if self.position > LARGEST || entry.size > LARGEST {
            return Err(PackError::TooBig);
        }
        let name = entry.name.as_bytes();
        let mut header = Vec::with_capacity(LOCAL_HEADER_BYTES as usize + name.len());
        put_u32(&mut header, LOCAL_HEADER_SIGNATURE);
        put_u16(&mut header, VERSION);
        put_u16(&mut header, FLAGS);
        put_u16(&mut header, STORED);
        put_u16(&mut header, entry.modified.time);
        put_u16(&mut header, entry.modified.date);
        // The CRC and both sizes: zero here, given in the descriptor (bit 3 of the flags).
        put_u32(&mut header, 0);
        put_u32(&mut header, 0);
        put_u32(&mut header, 0);
        put_u16(&mut header, name.len() as u16);
        put_u16(&mut header, 0); // no extra field
        header.extend_from_slice(name);
        self.current = Some(Current {
            entry: entry.clone(),
            offset: self.position,
            crc: Crc32::new(),
            sent: 0,
        });
        self.position += header.len() as u64;
        Ok(header)
    }

    /// A piece of the current file's bytes, on its way out: counted, and its CRC moved on.
    pub fn data(&mut self, bytes: &[u8]) -> Result<(), PackError> {
        // `as_mut` borrows the file inside the `Option` for changing, rather than taking it out.
        let Some(current) = self.current.as_mut() else {
            return Err(PackError::OutOfOrder);
        };
        current.crc.add(bytes);
        current.sent += bytes.len() as u64;
        self.position += bytes.len() as u64;
        Ok(())
    }

    /// The current file's data descriptor, once its last byte has gone: its CRC-32 and sizes.
    /// An error, and no descriptor, when its bytes did not add up to the size it was begun with.
    pub fn end_entry(&mut self) -> Result<Vec<u8>, PackError> {
        // `take` moves the file out of the `Option`, leaving `None`: the writer is ready for the
        // next file whatever happens below.
        let Some(current) = self.current.take() else {
            return Err(PackError::OutOfOrder);
        };
        if current.sent != current.entry.size {
            return Err(PackError::SizeChanged {
                name: current.entry.name,
                declared: current.entry.size,
                sent: current.sent,
            });
        }
        let crc = current.crc.value();
        // Both fit in 32 bits: begin_entry checked the size and the offset.
        let size = current.sent as u32;
        let mut descriptor = Vec::with_capacity(DESCRIPTOR_BYTES as usize);
        put_u32(&mut descriptor, DESCRIPTOR_SIGNATURE);
        put_u32(&mut descriptor, crc);
        put_u32(&mut descriptor, size); // compressed: stored, the same
        put_u32(&mut descriptor, size);
        self.position += descriptor.len() as u64;
        self.sent.push(Sent {
            name: current.entry.name,
            modified: current.entry.modified,
            crc,
            size,
            offset: current.offset as u32,
        });
        Ok(descriptor)
    }

    /// The central directory and the end record: the pack's last bytes. `self` is taken by
    /// value, so a finished writer cannot be used again.
    pub fn finish(self) -> Result<Vec<u8>, PackError> {
        if self.current.is_some() {
            return Err(PackError::OutOfOrder);
        }
        let central_start = self.position;
        let mut tail = Vec::new();
        for sent in &self.sent {
            let name = sent.name.as_bytes();
            put_u32(&mut tail, CENTRAL_RECORD_SIGNATURE);
            put_u16(&mut tail, VERSION); // made by: MS-DOS and FAT, version 2.0
            put_u16(&mut tail, VERSION); // needed to extract
            put_u16(&mut tail, FLAGS);
            put_u16(&mut tail, STORED);
            put_u16(&mut tail, sent.modified.time);
            put_u16(&mut tail, sent.modified.date);
            put_u32(&mut tail, sent.crc);
            put_u32(&mut tail, sent.size);
            put_u32(&mut tail, sent.size);
            put_u16(&mut tail, name.len() as u16);
            put_u16(&mut tail, 0); // extra field
            put_u16(&mut tail, 0); // comment
            put_u16(&mut tail, 0); // disk number
            put_u16(&mut tail, 0); // internal attributes
            put_u32(&mut tail, 0); // external attributes
            put_u32(&mut tail, sent.offset);
            tail.extend_from_slice(name);
        }
        let central_bytes = tail.len() as u64;
        if central_start > LARGEST || central_bytes > LARGEST {
            return Err(PackError::TooBig);
        }
        let entries = self.sent.len() as u16;
        put_u32(&mut tail, END_RECORD_SIGNATURE);
        put_u16(&mut tail, 0); // this disk
        put_u16(&mut tail, 0); // the disk the directory starts on
        put_u16(&mut tail, entries); // entries on this disk
        put_u16(&mut tail, entries); // entries in all
        put_u32(&mut tail, central_bytes as u32);
        put_u32(&mut tail, central_start as u32);
        put_u16(&mut tail, 0); // no comment
        Ok(tail)
    }
}

/// A `u16` in little-endian order, as every number in a ZIP is.
fn put_u16(buffer: &mut Vec<u8>, value: u16) {
    buffer.extend_from_slice(&value.to_le_bytes());
}

/// A `u32` in little-endian order.
fn put_u32(buffer: &mut Vec<u8>, value: u32) {
    buffer.extend_from_slice(&value.to_le_bytes());
}

/// **CRC-32 of IEEE 802.3**, reflected, polynomial 0xEDB88320, as zlib, Python's
/// `zlib.crc32` and every ZIP reader compute it.
pub struct Crc32 {
    value: u32,
}

/// Its table, built when the crate is compiled: a `const` is evaluated by the compiler, so the
/// board and the desktop only look the values up.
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

impl Default for Crc32 {
    fn default() -> Crc32 {
        Crc32::new()
    }
}

impl Crc32 {
    pub fn new() -> Crc32 {
        Crc32 { value: 0xFFFF_FFFF }
    }

    /// More bytes: the CRC moves on as if they followed the ones before.
    pub fn add(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.value =
                CRC_TABLE[((self.value ^ byte as u32) & 0xFF) as usize] ^ (self.value >> 8);
        }
    }

    /// The CRC of every byte added so far.
    pub fn value(&self) -> u32 {
        !self.value
    }
}

/// The CRC-32 of some bytes at once.
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = Crc32::new();
    crc.add(bytes);
    crc.value()
}
