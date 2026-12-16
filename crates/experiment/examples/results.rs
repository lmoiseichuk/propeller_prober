//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The board's report made on the desktop**: results.json written into an experiment's folder by
//! the crate's own `results::write`, the code the board runs, from the folder's points.csv and
//! config.json and its base's (protocol.md, "The report"). tools/test_results.py runs it on the
//! fake experiments and holds what it writes to the host's analyzer.
//!
//! ```text
//! cargo run --example results -- <experiment folder> [--base <folder> | --no-base] [--made <text>]
//! ```
//!
//! **The base** is found as the board finds it: the one the experiment's config.json
//! names, a folder of that id beside the experiment's, as on the card; `--base <folder>` names
//! another, by its folder, as `report id=<id> base=<id>` does, and one that is not there is
//! refused with nothing written; `--no-base` reports against none, as `base=-`. `--made` gives
//! `made`, ISO 8601, which is `null` without it; `made_by` is `host`.
//!
//! **Written as the board writes it**: `results.json.new` first, through a 4 KB buffer, flushed and
//! synced, then the old file removed and the new one renamed onto it; on a problem the `.new` is
//! removed and nothing else changes. The counts are printed. Exit status: 0 written, 1 a problem,
//! 2 a mistake on the command line.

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
use experiment::json::{self, Json};
use experiment::results::{self, Base, Facts, Source, Written};

/// The buffers' size, the board's: 4 KB to read each points.csv, 4 KB to write results.json.
const BUFFER_BYTES: usize = 4096;

/// **The largest config.json the board reads**, the firmware's config.rs `LARGEST_FILE`: a larger
/// one is unreadable there, its members `null` in results.json, and so it is here, so that the two
/// writers note the same.
const LARGEST_CONFIG_BYTES: usize = 16 * 1024;

/// What the command line asks for.
struct Asked {
    folder: PathBuf,
    /// `None`: the base config.json names; `Some(None)`: none; `Some(Some(folder))`: that folder.
    base: Option<Option<PathBuf>>,
    made: Option<String>,
}

fn main() -> ExitCode {
    let asked = match read_arguments(env::args().skip(1).collect()) {
        Ok(asked) => asked,
        Err(why) => {
            eprintln!("{why}");
            eprintln!(
                "usage: cargo run --example results -- <experiment folder> \
                 [--base <folder> | --no-base] [--made <text>]"
            );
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

/// **The command line**: the folder, then the options in any order.
fn read_arguments(arguments: Vec<String>) -> Result<Asked, String> {
    let mut folder = None;
    let mut base = None;
    let mut made = None;
    // An iterator over the words, so that an option takes the word after it with `next`.
    let mut words = arguments.into_iter();
    while let Some(word) = words.next() {
        match word.as_str() {
            "--base" => match (words.next(), &base) {
                (Some(path), None) => base = Some(Some(PathBuf::from(path))),
                (None, _) => return Err("--base takes a folder".to_string()),
                (Some(_), Some(_)) => return Err("--base or --no-base, once".to_string()),
            },
            "--no-base" => match base {
                None => base = Some(None),
                Some(_) => return Err("--base or --no-base, once".to_string()),
            },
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
        Some(folder) => Ok(Asked { folder, base, made }),
        None => Err("no experiment folder".to_string()),
    }
}

/// **The report written**, and its counts in words; or why not.
fn report(asked: &Asked) -> Result<String, String> {
    let id = folder_name(&asked.folder)?;
    let experiment_facts = read_facts(&asked.folder);
    // The facts the base is found by: config.json's, or nothing known when it could not be read.
    let known = match &experiment_facts {
        Ok(facts) => facts.clone(),
        Err(_) => results::facts(&[]),
    };
    let (base, base_folder) = match &asked.base {
        None => {
            // Beside the experiment's folder, as experiments/ holds every folder on the card.
            let folder = match results::base_id(&Base::Recorded, &known) {
                // Never the experiment's own folder, in any case of its letters: a config.json
                // without its id cannot tell results::base_id so, and the board's FAT tells no
                // case apart. The board notes it as not on the card, and so does this.
                Some(base_id) if base_id.eq_ignore_ascii_case(&id) => None,
                Some(base_id) => match asked.folder.parent() {
                    Some(parent) => Some(parent.join(base_id)),
                    None => None,
                },
                None => None,
            };
            (Base::Recorded, folder)
        }
        Some(None) => (Base::None, None),
        Some(Some(folder)) => {
            let base_id = folder_name(folder)?;
            let named = Base::Named(base_id.clone());
            // Never the experiment itself, by its folder's name as by config.json's id, in any
            // case of its letters: the board refuses it so, whatever its config.json holds.
            if base_id.eq_ignore_ascii_case(&id) || results::base_id(&named, &known).is_none() {
                return Err(format!(
                    "{base_id} is not an experiment's id, or is the experiment itself"
                ));
            }
            if !folder.join(files::POINTS_CSV).is_file() {
                return Err(format!(
                    "no experiment {base_id} at {}: nothing written",
                    folder.display()
                ));
            }
            (named, Some(folder.clone()))
        }
    };
    let points = open(&asked.folder.join(files::POINTS_CSV))?;
    let experiment = Source {
        id,
        facts: experiment_facts,
        points,
        base,
    };
    // A recorded base not on the card is no base Source: the report says it was not found.
    let base = match base_folder {
        Some(folder) if folder.join(files::POINTS_CSV).is_file() => Some(Source {
            id: folder_name(&folder)?,
            facts: read_facts(&folder),
            points: open(&folder.join(files::POINTS_CSV))?,
            base: Base::None,
        }),
        _ => None,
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
    let written = match write_new(&new_path, experiment, base, asked.made.as_deref()) {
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
    Ok(counts(&path, &written))
}

/// **results.json.new written whole**: through the buffer, flushed, synced to the disk.
fn write_new(
    path: &Path,
    experiment: Source<BufReader<File>>,
    base: Option<Source<BufReader<File>>>,
    made: Option<&str>,
) -> Result<Written, String> {
    let file = match File::create(path) {
        Ok(file) => file,
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let mut writer = BufWriter::with_capacity(BUFFER_BYTES, file);
    // `&mut writer` is itself a writer: `write` takes it by value, and the buffer stays here.
    let written = match results::write(&mut writer, experiment, base, made, "host") {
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
/// [`LARGEST_CONFIG_BYTES`], a larger file unreadable, and bytes that are not UTF-8 not text.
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
    match json::parse(text) {
        Ok(Json::Object(top)) => Ok(results::facts(&top)),
        Ok(_) => Err("config.json unreadable: not a JSON object".to_string()),
        Err(why) => Err(format!("config.json unreadable: {why}")),
    }
}

/// A file opened for reading behind the board's 4 KB buffer.
fn open(path: &Path) -> Result<BufReader<File>, String> {
    match File::open(path) {
        Ok(file) => Ok(BufReader::with_capacity(BUFFER_BYTES, file)),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

/// A folder's own name, the experiment's id.
fn folder_name(folder: &Path) -> Result<String, String> {
    match folder.file_name() {
        Some(name) => Ok(name.to_string_lossy().to_string()),
        None => Err(format!("{} names no folder", folder.display())),
    }
}

/// **The counts in words**: `<path>: 29 dwells, 54 settled points, 54 deltas against the base
/// <id>, its 4 dwells; 0 notes; 21480 bytes`.
fn counts(path: &Path, written: &Written) -> String {
    let base = match (&written.base, &written.base_missing, &written.base_unread) {
        (Some(id), _, _) => format!(
            "{} deltas against the base {id}, its {} dwells",
            written.deltas, written.base_dwells
        ),
        (None, Some(id), _) => format!("no deltas: the base {id} is not beside it"),
        // The notes say why: its points.csv's header, or a text that is not an id.
        (None, None, Some(named)) => {
            format!("no deltas: the base {} not read", json::quoted(named))
        }
        (None, None, None) => "no base".to_string(),
    };
    format!(
        "{}: {} dwells, {} settled points, {base}; {} notes; {} bytes",
        path.display(),
        written.dwells,
        written.points,
        written.notes,
        written.bytes
    )
}
