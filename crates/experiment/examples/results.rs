//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The board's report made on the desktop**: results.json written into an experiment's folder by
//! the crate's own `results::write`, the code the board runs, from the folder's points.csv,
//! config.json and events.csv and the size of its files (protocol.md, "The report").
//! tools/test_results.py runs it on the fake experiments and holds what it writes to the host's
//! analyzer, and to the firmware's own report.rs, byte for byte.
//!
//! ```text
//! cargo run --example results -- <experiment folder> [--made <text>]
//! ```
//!
//! `--made` gives `made`, ISO 8601, which is `null` without it; `made_by` is `host`. **No base is
//! read**: the base the experiment's config.json names is copied into results.json as it is.
//!
//! **Written as the board writes it**: `results.json.new` first, through a 4 KB buffer, flushed and
//! synced, then the old file removed and the new one renamed onto it; on a problem the `.new` is
//! removed and nothing else changes. Each file is read through a 4 KB buffer, as the board reads
//! it, and a config.json past the 16 KB the board reads is unreadable here too, so that the two
//! write the same notes. The counts are printed. Exit status: 0 written, 1 a problem, 2 a mistake
//! on the command line.

// **The crate's own style, as src/lib.rs explains it**: an `Option`'s two outcomes spelled out in
// a `match`, rather than folded into `map` or `?`. An example is a crate of its own, so it allows
// the same lints again.
#![allow(clippy::manual_map, clippy::question_mark)]

use std::env;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use experiment::files;
use experiment::results::{self, Facts, Inputs, Written};

/// The buffers' size, the board's: 4 KB to read each file, 4 KB to write results.json.
const BUFFER_BYTES: usize = 4096;

/// **The largest config.json the board reads**, the firmware's config.rs `LARGEST_FILE`: a larger
/// one is unreadable there, its members `null` in results.json, and so it is here, so that the two
/// writers note the same.
const LARGEST_CONFIG_BYTES: usize = 16 * 1024;

/// What the command line asks for.
struct Asked {
    folder: PathBuf,
    made: Option<String>,
}

fn main() -> ExitCode {
    let asked = match read_arguments(env::args().skip(1).collect()) {
        Ok(asked) => asked,
        Err(why) => {
            eprintln!("{why}");
            eprintln!("usage: cargo run --example results -- <experiment folder> [--made <text>]");
            return ExitCode::from(2);
        }
    };
    match report(&asked) {
        Ok(words) => {
            println!("{words}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("{why}");
            ExitCode::from(1)
        }
    }
}

/// **The command line**: the folder, and `--made` if any, in either order.
fn read_arguments(arguments: Vec<String>) -> Result<Asked, String> {
    let mut folder = None;
    let mut made = None;
    // An iterator over the words, so that an option takes the word after it with `next`.
    let mut words = arguments.into_iter();
    while let Some(word) = words.next() {
        match word.as_str() {
            "--made" => match words.next() {
                Some(text) => made = Some(text),
                None => return Err("--made takes a text".to_string()),
            },
            other if other.starts_with("--") => return Err(format!("no option {other}")),
            other => match folder {
                None => folder = Some(PathBuf::from(other)),
                Some(_) => return Err(format!("one experiment folder, not also {other}")),
            },
        }
    }
    match folder {
        Some(folder) => Ok(Asked { folder, made }),
        None => Err("no experiment folder".to_string()),
    }
}

/// **The report written**, and its counts in words; or why not.
fn report(asked: &Asked) -> Result<String, String> {
    let points = open(&asked.folder.join(files::POINTS_CSV))?;
    let inputs = Inputs {
        facts: read_facts(&asked.folder),
        points,
        // An events.csv that cannot be opened is a note in results.json, in the board's words.
        events: open(&asked.folder.join(files::EVENTS_CSV)),
        // Counted before results.json.new is made, which it would leave out anyway.
        card_bytes: results::folder_bytes(&asked.folder, results::counted_on_card),
    };

    let path = asked.folder.join(files::RESULTS_JSON);
    let new_path = asked
        .folder
        .join(format!("{}{}", files::RESULTS_JSON, files::NEW_SUFFIX));
    // A `.new` a reset left is removed first: it is never whole.
    if new_path.exists() {
        if let Err(error) = fs::remove_file(&new_path) {
            return Err(format!("{}: {error}", new_path.display()));
        }
    }
    let written = match write_new(&new_path, inputs, asked.made.as_deref()) {
        Ok(written) => written,
        Err(why) => {
            // `let _ =` says the answer is not wanted: the `.new` may not even be there.
            let _ = fs::remove_file(&new_path);
            return Err(why);
        }
    };
    // write_atomically's order: the old file removed, then the new one renamed onto its name.
    if path.exists() {
        if let Err(error) = fs::remove_file(&path) {
            return Err(format!("{}: {error}", path.display()));
        }
    }
    if let Err(error) = fs::rename(&new_path, &path) {
        return Err(format!("{}: {error}", path.display()));
    }
    Ok(format!(
        "{}: {} dwells, {} notes, {} bytes",
        path.display(),
        written.dwells,
        written.notes,
        written.bytes
    ))
}

/// **results.json.new written whole**: through the buffer, flushed, synced to the disk.
fn write_new(
    path: &Path,
    inputs: Inputs<BufReader<File>, BufReader<File>>,
    made: Option<&str>,
) -> Result<Written, String> {
    let file = match File::create(path) {
        Ok(file) => file,
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let mut writer = BufWriter::with_capacity(BUFFER_BYTES, file);
    // `&mut writer` is itself a writer: `write` takes it by value, and the buffer stays here.
    let written = match results::write(&mut writer, inputs, made, "host") {
        Ok(written) => written,
        Err(problem) => return Err(problem.words()),
    };
    if let Err(error) = writer.flush() {
        return Err(format!("{}: {error}", path.display()));
    }
    // `into_inner` hands the file back from its buffer, now empty.
    let file = match writer.into_inner() {
        Ok(file) => file,
        Err(error) => return Err(format!("{}: {}", path.display(), error.error())),
    };
    if let Err(error) = file.sync_all() {
        return Err(format!("{}: {error}", path.display()));
    }
    Ok(written)
}

/// **A folder's config.json, its facts**: or why not, the words results.json's `notes` gives --
/// the board's own words, as the firmware's report.rs reads the file: at most one byte more than
/// [`LARGEST_CONFIG_BYTES`], a larger file unreadable, bytes that are not UTF-8 not text, and the
/// text read by the crate's `results::read_facts`, which keeps the members the report reads alone.
fn read_facts(folder: &Path) -> Result<Facts, String> {
    let file = match File::open(folder.join(files::CONFIG_JSON)) {
        Ok(file) => file,
        Err(error) => return Err(format!("config.json unreadable: {error}")),
    };
    // `take` wraps the file in a reader that ends after that many bytes.
    let mut bytes = Vec::new();
    if let Err(error) = file
        .take(LARGEST_CONFIG_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
    {
        return Err(format!("config.json unreadable: {error}"));
    }
    if bytes.len() > LARGEST_CONFIG_BYTES {
        return Err(format!(
            "config.json unreadable: larger than the {LARGEST_CONFIG_BYTES} bytes one may have"
        ));
    }
    let text = match std::str::from_utf8(&bytes) {
        Ok(text) => text,
        Err(_) => return Err("config.json unreadable: it is not text".to_string()),
    };
    match results::read_facts(text) {
        Ok(facts) => Ok(facts),
        Err(why) => Err(format!("config.json unreadable: {why}")),
    }
}

/// **A file opened for reading behind the board's 4 KB buffer**, or why not, as the board words
/// it: `events.csv unreadable: <the error>`, the file named by its own name.
fn open(path: &Path) -> Result<BufReader<File>, String> {
    let name = match path.file_name() {
        Some(name) => name.to_string_lossy().to_string(),
        None => path.display().to_string(),
    };
    match File::open(path) {
        Ok(file) => Ok(BufReader::with_capacity(BUFFER_BYTES, file)),
        Err(error) => Err(format!("{name} unreadable: {error}")),
    }
}
