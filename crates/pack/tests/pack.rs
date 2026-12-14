//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **A pack is a ZIP every reader opens, of exactly the length promised.**
//!
//! Each pack here is made the way the board makes one: headers from the [`Writer`], the files'
//! bytes passed through it in pieces. It is then read back twice: by a small reader below that
//! follows the end record to the central directory and each directory record to its local
//! header, checking every field against the format; and, where the desktop has it, by Python's
//! `zipfile`, a reader written by other people, which also checks every CRC.

use pack::{crc32, length, DosTime, Entry, PackError, Writer};

/// A file of the pack and its bytes.
struct File {
    entry: Entry,
    bytes: Vec<u8>,
}

fn file(name: &str, bytes: Vec<u8>) -> File {
    let modified = DosTime::from_civil(2026, 12, 6, 15, 10, 31);
    File {
        entry: Entry {
            name: name.to_string(),
            size: bytes.len() as u64,
            modified,
        },
        bytes,
    }
}

/// Bytes that are not all alike, so that a shifted or dropped byte changes the CRC.
fn pattern(count: usize, seed: u32) -> Vec<u8> {
    let mut state = seed.wrapping_mul(2_654_435_761).wrapping_add(1);
    let mut bytes = Vec::with_capacity(count);
    for _ in 0..count {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        bytes.push((state >> 24) as u8);
    }
    bytes
}

/// The pack, made as the board makes it: each file in pieces of `piece` bytes.
fn make(files: &[File], piece: usize) -> Vec<u8> {
    let mut writer = Writer::new();
    let mut out = Vec::new();
    for file in files {
        out.extend(writer.begin_entry(&file.entry).expect("a header"));
        // `chunks` hands the bytes over in slices of at most `piece`, the last one shorter.
        for part in file.bytes.chunks(piece.max(1)) {
            writer.data(part).expect("the file begun");
            out.extend_from_slice(part);
        }
        out.extend(writer.end_entry().expect("the descriptor"));
    }
    out.extend(writer.finish().expect("the directory"));
    out
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

/// **The small reader**: every name, size, CRC and offset checked against the files given.
fn check(pack: &[u8], files: &[File]) {
    let end = pack.len() - 22;
    assert_eq!(u32_at(pack, end), 0x0605_4b50, "the end record's signature");
    let entries = u16_at(pack, end + 10) as usize;
    assert_eq!(entries, files.len(), "the entries counted");
    let central_bytes = u32_at(pack, end + 12) as usize;
    let central_start = u32_at(pack, end + 16) as usize;
    assert_eq!(
        central_start + central_bytes,
        end,
        "the directory ends where the end record starts"
    );
    let mut at = central_start;
    let mut next_local = 0;
    for file in files {
        assert_eq!(
            u32_at(pack, at),
            0x0201_4b50,
            "a directory record's signature"
        );
        assert_eq!(
            u16_at(pack, at + 8),
            (1 << 3) | (1 << 11),
            "the flags: descriptor and UTF-8"
        );
        assert_eq!(u16_at(pack, at + 10), 0, "stored");
        let crc = u32_at(pack, at + 16);
        let size = u32_at(pack, at + 24) as usize;
        let name_length = u16_at(pack, at + 28) as usize;
        let offset = u32_at(pack, at + 42) as usize;
        let name = &pack[at + 46..at + 46 + name_length];
        assert_eq!(name, file.entry.name.as_bytes());
        assert_eq!(size, file.bytes.len());
        assert_eq!(crc, crc32(&file.bytes));
        assert_eq!(
            offset, next_local,
            "files follow each other with nothing between"
        );
        // The local header, then the bytes, then the descriptor.
        assert_eq!(
            u32_at(pack, offset),
            0x0403_4b50,
            "a local header's signature"
        );
        let local_name_length = u16_at(pack, offset + 26) as usize;
        assert_eq!(
            &pack[offset + 30..offset + 30 + local_name_length],
            file.entry.name.as_bytes()
        );
        let data = offset + 30 + local_name_length;
        assert_eq!(&pack[data..data + size], &file.bytes[..]);
        let descriptor = data + size;
        assert_eq!(
            u32_at(pack, descriptor),
            0x0807_4b50,
            "a descriptor's signature"
        );
        assert_eq!(u32_at(pack, descriptor + 4), crc);
        assert_eq!(u32_at(pack, descriptor + 8) as usize, size);
        assert_eq!(u32_at(pack, descriptor + 12) as usize, size);
        next_local = descriptor + 16;
        at += 46 + name_length;
    }
    assert_eq!(
        next_local, central_start,
        "the directory follows the last file"
    );
}

fn entries(files: &[File]) -> Vec<Entry> {
    files.iter().map(|file| file.entry.clone()).collect()
}

/// A folder as an experiment's: text files, a WAV of a size not a multiple of any piece, an
/// empty file, a nested folder.
fn experiment_like() -> Vec<File> {
    vec![
        file(
            "2026-12-06_1510_p08a/README.txt",
            b"propeller_prober experiment\n".to_vec(),
        ),
        file(
            "2026-12-06_1510_p08a/config.json",
            b"{\"name\": \"p08a\"}\n".to_vec(),
        ),
        file("2026-12-06_1510_p08a/events.csv", Vec::new()),
        file(
            "2026-12-06_1510_p08a/audio/sweep1_up_01_plane.wav",
            pattern(100_003, 7),
        ),
        file(
            "2026-12-06_1510_p08a/audio/sweep1_up_02_plane.wav",
            pattern(65_536, 8),
        ),
        file("2026-12-06_1510_p08a/telemetry.csv", pattern(4_097, 9)),
    ]
}

#[test]
fn the_crc_is_ieee_802_3() {
    // The check value every CRC-32 of this kind gives for these nine bytes.
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    assert_eq!(crc32(b""), 0);
}

#[test]
fn the_length_is_the_bytes_made() {
    for files in [
        Vec::new(),
        vec![file("empty.txt", Vec::new())],
        experiment_like(),
    ] {
        let pack = make(&files, 16_384);
        assert_eq!(length(&entries(&files)), Ok(pack.len() as u64));
    }
}

#[test]
fn an_empty_pack_is_its_end_record() {
    let pack = make(&[], 16_384);
    assert_eq!(pack.len(), 22);
    check(&pack, &[]);
}

#[test]
fn every_field_reads_back_whatever_the_pieces() {
    let files = experiment_like();
    // The board reads 16 KB pieces; odd and single-byte pieces must give the same pack.
    let reference = make(&files, 16_384);
    check(&reference, &files);
    for piece in [1, 7, 4_096, 1_000_000] {
        assert_eq!(make(&files, piece), reference, "pieces of {piece} bytes");
    }
}

#[test]
fn a_file_that_changes_size_is_caught() {
    let mut writer = Writer::new();
    let mut entry = file("grew.csv", vec![1, 2, 3]).entry;
    entry.size = 2;
    writer.begin_entry(&entry).expect("a header");
    writer.data(&[1, 2, 3]).expect("the file begun");
    assert_eq!(
        writer.end_entry(),
        Err(PackError::SizeChanged {
            name: "grew.csv".to_string(),
            declared: 2,
            sent: 3
        })
    );
}

#[test]
fn records_out_of_order_are_refused() {
    let mut writer = Writer::new();
    assert_eq!(writer.data(&[1]), Err(PackError::OutOfOrder));
    assert_eq!(writer.end_entry(), Err(PackError::OutOfOrder));
    let entry = file("a.txt", vec![1]).entry;
    writer.begin_entry(&entry).expect("a header");
    assert_eq!(writer.begin_entry(&entry), Err(PackError::OutOfOrder));
}

#[test]
fn past_four_gibibytes_is_refused() {
    let modified = DosTime::EARLIEST;
    // Two files of 2.5 GiB: each fits 32 bits, their sum does not, and the second one's offset
    // or the directory's would not.
    let big = Entry {
        name: "a.wav".to_string(),
        size: 2_684_354_560,
        modified,
    };
    let other = Entry {
        name: "b.wav".to_string(),
        ..big.clone()
    };
    assert_eq!(length(&[big.clone(), other]), Err(PackError::TooBig));
    let huge = Entry {
        name: "c.wav".to_string(),
        size: 5_000_000_000,
        modified,
    };
    assert_eq!(length(&[huge]), Err(PackError::TooBig));
    assert!(length(&[big]).is_ok(), "one 2.5 GiB file fits");
}

#[test]
fn names_the_format_cannot_hold_are_refused() {
    let modified = DosTime::EARLIEST;
    for name in [
        String::new(),
        "/absolute.txt".to_string(),
        "x".repeat(70_000),
    ] {
        let entry = Entry {
            name: name.clone(),
            size: 0,
            modified,
        };
        assert_eq!(length(&[entry]), Err(PackError::BadName(name)));
    }
}

#[test]
fn dos_times() {
    let time = DosTime::from_civil(2026, 12, 6, 15, 10, 31);
    assert_eq!(time.date >> 9, 2026 - 1980);
    assert_eq!((time.date >> 5) & 0x0F, 12);
    assert_eq!(time.date & 0x1F, 6);
    assert_eq!(time.time >> 11, 15);
    assert_eq!((time.time >> 5) & 0x3F, 10);
    assert_eq!((time.time & 0x1F) * 2, 30, "seconds go in steps of two");
    // A clock never set, and fields out of their range, give the format's first moment.
    assert_eq!(DosTime::from_civil(1970, 1, 1, 0, 0, 0), DosTime::EARLIEST);
    assert_eq!(DosTime::from_civil(2026, 13, 1, 0, 0, 0), DosTime::EARLIEST);
    assert_eq!(DosTime::EARLIEST.date, (1 << 5) | 1);
}

/// **Python's `zipfile` opens the pack** and checks every CRC itself: a reader that shares no
/// code with this crate. Skipped, with a word, where the desktop has no `python3`.
#[test]
fn python_reads_the_pack() {
    let files = experiment_like();
    let pack = make(&files, 16_384);
    let path = std::env::temp_dir().join(format!("pack_test_{}.zip", std::process::id()));
    std::fs::write(&path, &pack).expect("the pack written");
    // The script lists each name and size, and `testzip` reads every file through its CRC,
    // answering the first bad one or None.
    let script = "import sys, zipfile\n\
                  with zipfile.ZipFile(sys.argv[1]) as pack:\n\
                  \x20   assert pack.testzip() is None\n\
                  \x20   for info in pack.infolist(): print(info.filename, info.file_size)\n";
    let output = std::process::Command::new("python3")
        .arg("-c")
        .arg(script)
        .arg(&path)
        .output();
    std::fs::remove_file(&path).ok();
    let output = match output {
        Ok(output) => output,
        Err(_) => {
            eprintln!("no python3 here: the pack was not read by zipfile");
            return;
        }
    };
    assert!(
        output.status.success(),
        "zipfile refused the pack: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let listed = String::from_utf8_lossy(&output.stdout);
    let expected: String = files
        .iter()
        .map(|file| format!("{} {}\n", file.entry.name, file.bytes.len()))
        .collect();
    assert_eq!(listed, expected);
}
