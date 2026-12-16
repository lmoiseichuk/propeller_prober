//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The board's report on the card: results.json** (doc/protocol.md, "The report"). The
//! experiment crate's `results::write` works every number out from an experiment's points.csv and
//! config.json, and from its base's; this module does the file work around it: the experiment's
//! folder found, its config.json read, its base found, each points.csv opened, and results.json
//! written as `results.json.new`, synced, then renamed. One code path for two callers:
//!
//! - **the run's end** (journal.rs, `Journal::report`, from sequencer.rs's `Run::close`): the
//!   run's last file, once the running marker is removed and before the card is given back,
//!   against the base its config.json names; its `event kind=report` is events.csv's last row;
//! - **`report id=<id> [base=<id>|-]`** (console.rs), outside an experiment: any experiment on the
//!   card, again, against its own base, another one, or none.
//!
//! **File work only, with no ESP-IDF in it**: std's files and the experiment crate's rules, the
//! card reached through `card::path` alone, so that crates/firmware_host compiles this very file on
//! the desktop, a folder standing in for the card, and tests it there; its example writes the
//! results.json that tools/test_results.py compares, byte for byte, with the crate's own example's.
//! The free heap, the card's hold against downloads and the lines are the callers'.
//!
//! **Memory** (protocol.md, "The report"): internal RAM only, on the card's thread, every byte
//! given back when [`write`] returns: a 4 KB buffer reading each points.csv, a 4 KB one writing
//! results.json, each config.json read whole -- at most 16 KB -- and parsed one at a time, its tree
//! dropped once its facts are taken, and what `results::write` holds: one segment of rows, the sums
//! of each target and the base's settled points. The callers begin a report only with
//! [`LEAST_FREE_HEAP_BYTES`] free. **Nothing large goes on the card thread's stack** that this
//! module can keep off it: every buffer is on the heap, a `Vec`'s or a `BufReader`'s own, a
//! config.json's facts are boxed as they are read, and the two `Source`s that `results::write`
//! takes by value are made in one frame alone, [`write_new`]'s; the crate's `results::write` sets
//! up the largest frame of all on its own, and the thread's stack is sized for the whole path
//! (drivers/card.rs, `STACK_BYTES`).
//!
//! **Time**: the card's thread is every card job's, and the task watchdog watches the idle task,
//! which runs only while every thread above it sleeps (main.rs: 3 s, on the one core); so each
//! points.csv is read through [`Paced`], which sleeps 1 ms after every 16 KB, and the idle task
//! runs then. The largest report takes an estimated 1.5 to 3 s in all, well under the 10 s that
//! Start and Retry by id wait for a card job to begin.

use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::Path;
use std::thread;
use std::time::Duration;

use experiment::files;
use experiment::json::{self, Json};
use experiment::results::{self, Base, Facts, Problem, Side, Source, Written};

// The firmware's own, and nothing more: crates/firmware_host builds this file on the desktop with a
// folder standing in for the card, and config.rs beside it.
use crate::config;
use crate::drivers::card;

/// **The least free internal RAM a report is begun with**: 128 KB. The experiment crate's
/// tests/results_memory.rs measures `results::write`'s peaks on the desktop -- the largest
/// experiment against a base of its shape, distinct targets past `TARGETS_MOST`, a file damaged
/// every way a hand can -- and holds each, with 32 KB more for this module's two buffers and the
/// rest, within this guard, rounded up to 16 KB. Under it, `report` answers `busy`, and the run's
/// end says so in its event: the Wi-Fi and the pages share that RAM, and must never go short.
pub const LEAST_FREE_HEAP_BYTES: usize = 128 * 1024;

/// **The buffers' size**: 4 KB to read each points.csv, 4 KB to write results.json, the crate
/// example's own, so that the two write the same file by the same steps.
const BUFFER_BYTES: usize = 4096;

/// **The reader sleeps [`PAUSE`] after every this many bytes** (protocol.md, "The report"): 80 to
/// 110 rows of points.csv, an estimated 15 ms of the board's work.
const PAUSE_EVERY_BYTES: usize = 16 * 1024;

/// One FreeRTOS tick on the board.
const PAUSE: Duration = Duration::from_millis(1);

/// **Why no results.json was written**: the code and the words of `error report code=<code>
/// text=<words>`, as protocol.md's `report` row names them -- `bad_argument` (an id that is not an
/// experiment's, or a named base that is the experiment itself), `not_found` (no such experiment,
/// no points.csv, a named base not on the card),
/// `refused` (a points.csv whose header the report cannot read) or `card_error` (the card refused a
/// read or a write, the file's path named).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub code: &'static str,
    pub text: String,
}

/// **results.json written into `experiments/<id>/`** (protocol.md, "The report"), against `base`:
/// `Base::Recorded`, the one the experiment's config.json names, as the run's end takes it;
/// `Base::Named`, one `report ... base=<id>` names; or `Base::None`, `base=-`. `made` is when, in
/// ISO 8601, `None` without a clock; `made_by` the firmware's version, or `host` on the desktop.
/// Answers the experiment crate's counts, or why nothing was written. First, an id that is not an
/// experiment's, or a named base that is the experiment itself in any case of its letters, is
/// `bad_argument`; then, in order:
///
/// 1. `experiments/<id>/` a folder, else `not_found`, `no experiment <id> on the card`;
/// 2. its points.csv a file, else `not_found`;
/// 3. a `results.json.new` that a reset left, removed;
/// 4. its config.json read, at most 16 KB, its facts taken and its tree dropped; a file that cannot
///    be read is a note in results.json, every member `null`;
/// 5. the base: a named one not on the card is `not_found`, nothing written; a recorded one not on
///    the card, or not an experiment's id, is `found` false in results.json, and never opened;
/// 6. each points.csv opened through [`Paced`] behind a 4 KB `BufReader`;
/// 7. `results.json.new` written through a 4 KB `BufWriter`, flushed and synced, the old file
///    removed and the new one renamed onto its name: config.rs's `write_atomically`, streamed;
/// 8. a read or a write the card refused is `card_error` with the file's path, and a points.csv
///    whose header the report cannot read `refused`, `points.csv lacks the column kind`.
///
/// A failure while the `.new` is written removes it again, the old results.json, if any, kept; one
/// while it is put in the old file's place leaves it whole, for the next report of the experiment
/// to remove and write again.
pub fn write(id: &str, base: &Base, made: Option<String>, made_by: &str) -> Result<Written, Refused> {
    // An id names one folder of experiments/ and nothing else: the crate's rule lets no `/`, no
    // `.` and nothing outside ASCII through, so no path leads elsewhere. The console checks it
    // first; this is the last word, for every caller.
    if !files::is_experiment_id(id) {
        return Err(refused("bad_argument", format!("{id} is not an experiment's id")));
    }
    // **Never its own base**, whatever its config.json says or whether it can be read: a named
    // base that is the experiment's id in any case of its letters is the experiment's own folder,
    // as FAT tells no case apart.
    match base {
        Base::Named(named) if named.eq_ignore_ascii_case(id) => {
            return Err(refused("bad_argument", format!("{named} is the experiment itself: base=- reports against none")));
        }
        _ => {}
    }
    let folder = files::folder(id);
    if !is_folder(&folder) {
        return Err(refused("not_found", format!("no experiment {id} on the card")));
    }
    let points_path = format!("{folder}/{}", files::POINTS_CSV);
    if !is_file(&points_path) {
        return Err(refused("not_found", format!("{id} has no {} on the card", files::POINTS_CSV)));
    }
    let results_path = format!("{folder}/{}", files::RESULTS_JSON);
    let new_path = format!("{results_path}{}", files::NEW_SUFFIX);
    // A `.new` is never whole until it is renamed: one that is still there was cut by a reset.
    if let Err(problem) = remove_if_there(&new_path) {
        return Err(problem);
    }

    // **The facts**, then the base they name, or the one asked for.
    let facts = read_facts(&folder);
    let base_id = match base_to_read(id, base, &facts) {
        Ok(base_id) => base_id,
        Err(problem) => return Err(problem),
    };
    let base_points_path = match &base_id {
        Some(base_id) => Some(format!("{}/{}", files::folder(base_id), files::POINTS_CSV)),
        None => None,
    };

    // **results.json.new written whole**, then put in the old file's place.
    let paths = Paths { points: &points_path, base_points: base_points_path.as_deref(), new: &new_path };
    let experiment = Unread { id, facts, base: base.clone() };
    let written = match write_new(&paths, experiment, base_id, made.as_deref(), made_by) {
        Ok(written) => written,
        Err(problem) => {
            // The `.new` goes, as it is not whole; `let _ =` says the answer is not wanted, as the
            // file may never have been made.
            let _ = fs::remove_file(card::path(&new_path));
            return Err(problem);
        }
    };
    // write_atomically's order: the old file removed, then the new one renamed onto its name,
    // since FatFs renames onto no name that exists. A failure here leaves the `.new` whole, which
    // the next report of this experiment removes and writes again.
    if let Err(problem) = remove_if_there(&results_path) {
        return Err(problem);
    }
    if let Err(error) = fs::rename(card::path(&new_path), card::path(&results_path)) {
        return Err(card_error(&new_path, error));
    }
    Ok(written)
}

/// **`event kind=report`'s words once results.json is written** (protocol.md, "Other lines"):
/// `<id>: results.json written, 29 dwells, against <base>, in 312 ms`, the base its id, `no base`,
/// `the base <id>, not on the card` for one config.json names that the card lacks, or `the base
/// <id>, not read` for one named that could not be read -- its points.csv's header, or a recorded
/// text that is not an id, quoted -- results.json's notes saying why.
pub fn written_text(id: &str, written: &Written, duration_ms: u128) -> String {
    let dwells = match written.dwells {
        1 => "1 dwell".to_string(),
        count => format!("{count} dwells"),
    };
    let against = match (&written.base, &written.base_missing, &written.base_unread) {
        (Some(base), _, _) => base.clone(),
        (None, Some(missing), _) => format!("the base {missing}, not on the card"),
        // An id as it is; any other text quoted, as results.json's note quotes it, in plain
        // ASCII, so that nothing in it can end the line or begin another.
        (None, None, Some(unread)) => match files::is_experiment_id(unread) {
            true => format!("the base {unread}, not read"),
            false => format!("the base {}, not read", json::quoted(unread)),
        },
        (None, None, None) => "no base".to_string(),
    };
    format!("{id}: results.json written, {dwells}, against {against}, in {duration_ms} ms")
}

/// **The event's words with the card thread's stack** (bringup.md, "The first baseline"):
/// `<words>; the card's thread kept <n> bytes of its stack`, the least of its stack it has had
/// free since it started, as the Wi-Fi's start event says it: a report is the deepest work that
/// thread does (drivers/card.rs, `STACK_BYTES`). Its callers ask FreeRTOS, on the card's thread,
/// once the report is written.
pub fn with_stack_kept(words: &str, kept_bytes: u32) -> String {
    format!("{words}; the card's thread kept {kept_bytes} bytes of its stack")
}

/// **The event's words when no results.json could be written**: `<id>: results.json not written
/// (<code>): <why>`.
pub fn not_written_text(id: &str, refused: &Refused) -> String {
    format!("{id}: results.json not written ({}): {}", refused.code, refused.text)
}

/// **The event's words at a run's end without the memory for a report** (protocol.md, "The
/// report"): `<id>: results.json not written, 96 KB free: report id=<id> writes it later`.
pub fn short_of_memory_text(id: &str, free_bytes: usize) -> String {
    format!("{id}: results.json not written, {} KB free: report id={id} writes it later", free_bytes / 1024)
}

// --- the files -----------------------------------------------------------------------------------

/// **A points.csv read with a pause**: after every [`PAUSE_EVERY_BYTES`] it reads, the thread
/// sleeps [`PAUSE`], so that the card's thread, busy for a second or more with a large report,
/// lets the idle task run and the task watchdog see it.
///
/// `impl<R: Read> Read for Paced<R>` makes it a reader of bytes like the file inside it, so that a
/// `BufReader` takes it as it would the file: Rust's traits let a wrapper stand where the thing it
/// wraps would.
struct Paced<R> {
    inner: R,
    /// Bytes read since the last pause.
    since_pause: usize,
}

impl<R: Read> Read for Paced<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let read = match self.inner.read(buffer) {
            Ok(read) => read,
            Err(error) => return Err(error),
        };
        let (since_pause, pause) = paced(self.since_pause, read);
        self.since_pause = since_pause;
        if pause {
            thread::sleep(PAUSE);
        }
        Ok(read)
    }
}

/// **[`Paced`]'s count, one read further on**: the bytes since the last pause, `read` more, and
/// whether to pause now -- once they reach [`PAUSE_EVERY_BYTES`], the count then begun again.
/// The rule apart from the reader, so that a test holds it exactly, where a clock on the desktop
/// could only say that some time went by.
pub fn paced(since_pause: usize, read: usize) -> (usize, bool) {
    let since_pause = since_pause + read;
    match since_pause >= PAUSE_EVERY_BYTES {
        true => (0, true),
        false => (since_pause, false),
    }
}

/// **A points.csv opened**: the file behind [`Paced`], behind a 4 KB `BufReader`, which reads the
/// file in pieces of up to 4 KB and lends `results::write` a line's bytes from them.
fn open(relative: &str) -> Result<BufReader<Paced<File>>, Refused> {
    match File::open(card::path(relative)) {
        Ok(file) => Ok(BufReader::with_capacity(BUFFER_BYTES, Paced { inner: file, since_pause: 0 })),
        Err(error) => Err(card_error(relative, error)),
    }
}

/// **The facts of a config.json, kept on the heap** until the report is written: a `Facts` is
/// some 600 bytes on the board, and of the frames below `results::write` only [`write_new`]'s
/// holds them, each once, in the `Source` it hands over (the module's comment, "Nothing large").
type BoxedFacts = Box<Result<Facts, String>>;

/// **A folder's config.json, its facts** (the crate's `results::facts`), or why not, in the words
/// results.json's `notes` gives: `config.json unreadable: ...`, as the crate's example words them.
/// Read with config.rs's bound, at most one byte more than a config.json may have; the bytes and
/// the parsed tree go when this returns, the facts alone kept, in a `Box`.
///
/// `#[inline(never)]` keeps this a function of its own on the board: its bytes, its tree and
/// the facts as they are made sit in its own stack frame, gone once it returns, and never in
/// the frame of [`write`], which stays on the stack while the report is written.
#[inline(never)]
fn read_facts(folder: &str) -> BoxedFacts {
    let path = card::path(&format!("{folder}/{}", files::CONFIG_JSON));
    let bytes = match config::read_limited(&path) {
        Ok(bytes) => bytes,
        Err(error) => return Box::new(Err(format!("config.json unreadable: {error}"))),
    };
    if bytes.len() > config::LARGEST_FILE {
        return Box::new(Err(format!("config.json unreadable: larger than the {} bytes one may have", config::LARGEST_FILE)));
    }
    let text = match std::str::from_utf8(&bytes) {
        Ok(text) => text,
        Err(_) => return Box::new(Err("config.json unreadable: it is not text".to_string())),
    };
    match json::parse(text) {
        Ok(Json::Object(top)) => Box::new(Ok(results::facts(&top))),
        Ok(_) => Box::new(Err("config.json unreadable: not a JSON object".to_string())),
        Err(why) => Box::new(Err(format!("config.json unreadable: {why}"))),
    }
}

/// **Which base to read** (protocol.md, "The base"; step 5 of [`write`]): the id of one on the
/// card, or none -- or why nothing is written. A named base that is not an experiment's id, or is
/// the experiment itself by its config.json's id, in any case of its letters, is `bad_argument`
/// (the console refuses both before it sends the job, and [`write`] one that is its folder's),
/// and one the card lacks `not_found`; a recorded base the card lacks is none, which
/// `results::write` notes as not on the card, `found` false, and so is one that is the
/// experiment's own folder, `id`, in any case of its letters -- a config.json without its id
/// cannot tell `results::base_id` so, and FAT would open the experiment's own points.csv; and
/// one that is not an id is none already (`results::base_id`), never opened as a path.
/// `#[inline(never)]`, as [`read_facts`]: the facts of a config.json that could not be read,
/// made here, go with this frame.
#[inline(never)]
fn base_to_read(id: &str, base: &Base, facts: &Result<Facts, String>) -> Result<Option<String>, Refused> {
    let base_id = match facts {
        Ok(facts) => results::base_id(base, facts),
        // config.json unreadable: nothing is known of it, so no base is recorded in it either.
        Err(_) => results::base_id(base, &results::facts(&[])),
    };
    match (base, base_id) {
        // The experiment's own folder, whatever case config.json spells it in: never read.
        (Base::Recorded, Some(recorded)) if recorded.eq_ignore_ascii_case(id) => Ok(None),
        (Base::Named(named), None) => {
            Err(refused("bad_argument", format!("{named} is not an experiment's id, or is the experiment itself")))
        }
        (Base::Named(_), Some(named)) => match has_points(&named) {
            true => Ok(Some(named)),
            false => Err(refused("not_found", format!("no experiment {named} on the card: nothing written"))),
        },
        (Base::Recorded, Some(recorded)) => match has_points(&recorded) {
            true => Ok(Some(recorded)),
            false => Ok(None),
        },
        (_, _) => Ok(None),
    }
}

/// **The experiment as [`write`] hands it on**: its id, its facts on the heap and the base asked
/// for, its points.csv not yet opened.
struct Unread<'a> {
    id: &'a str,
    facts: BoxedFacts,
    base: Base,
}

/// **The paths a problem of `results::write` is named by**, relative to the card's root: the
/// experiment's points.csv, its base's when one is read, and results.json.new.
pub struct Paths<'a> {
    pub points: &'a str,
    pub base_points: Option<&'a str>,
    pub new: &'a str,
}

/// **results.json.new written whole** (steps 6 and 7 of [`write`]): each points.csv opened through
/// [`Paced`], the experiment's and its base's, the base's config.json read, then the file written
/// through the 4 KB buffer, flushed, synced to the card, and closed when this returns, before the
/// caller renames it.
///
/// **The one frame that holds the two `Source`s**, which `results::write` takes by value: the
/// facts come out of their boxes here, once each, and nowhere else on the stack.
/// `#[inline(never)]` keeps it apart from [`write`], whose frame stays small.
///
/// `&mut writer` is itself a writer, which `results::write` takes by value while the buffer stays
/// here, to be flushed and taken apart.
#[inline(never)]
fn write_new(
    paths: &Paths,
    experiment: Unread,
    base_id: Option<String>,
    made: Option<&str>,
    made_by: &str,
) -> Result<Written, Refused> {
    let points = match open(paths.points) {
        Ok(reader) => reader,
        Err(problem) => return Err(problem),
    };
    // `*experiment.facts` moves the facts out of their box, which is freed.
    let experiment = Source { id: experiment.id.to_string(), facts: *experiment.facts, points, base: experiment.base };
    let base = match (base_id, paths.base_points) {
        (Some(base_id), Some(base_points)) => {
            let points = match open(base_points) {
                Ok(reader) => reader,
                Err(problem) => return Err(problem),
            };
            let facts = read_facts(&files::folder(&base_id));
            // A base's own `Source` names no base of its own.
            Some(Source { id: base_id, facts: *facts, points, base: Base::None })
        }
        _ => None,
    };
    let file = match File::create(card::path(paths.new)) {
        Ok(file) => file,
        Err(error) => return Err(card_error(paths.new, error)),
    };
    let mut writer = BufWriter::with_capacity(BUFFER_BYTES, file);
    let written = match results::write(&mut writer, experiment, base, made, made_by) {
        Ok(written) => written,
        // The writer is dropped on the way out, which closes the file for the caller to remove.
        Err(problem) => return Err(refusal_of(problem, paths)),
    };
    if let Err(error) = writer.flush() {
        return Err(card_error(paths.new, error));
    }
    // `into_inner` hands the file back from its buffer, now empty; its error carries the
    // `BufWriter` too, and `into_error` keeps the I/O error alone.
    let file = match writer.into_inner() {
        Ok(file) => file,
        Err(error) => return Err(card_error(paths.new, error.into_error())),
    };
    // On the card, not only in FatFs's buffer, before the old file goes.
    if let Err(error) = file.sync_all() {
        return Err(card_error(paths.new, error));
    }
    Ok(written)
}

/// **A problem of `results::write` as the reply words it**: a read or a write the card refused,
/// `card_error` with the file's path -- the experiment's points.csv, its base's, or
/// results.json.new; a header the report cannot read, `refused` in the crate's words, `points.csv
/// lacks the column kind`.
pub fn refusal_of(problem: Problem, paths: &Paths) -> Refused {
    match problem {
        Problem::Read(Side::Experiment, error) => card_error(paths.points, error),
        Problem::Read(Side::Base, error) => match paths.base_points {
            Some(path) => card_error(path, error),
            // A base's read with no base opened cannot happen: the crate reads only the base given.
            None => card_error("the base's points.csv", error),
        },
        Problem::Header(why) => refused("refused", why),
        Problem::Write(error) => card_error(paths.new, error),
    }
}

/// **A file removed, if it is there**: none there is no error.
fn remove_if_there(relative: &str) -> Result<(), Refused> {
    match fs::remove_file(card::path(relative)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(card_error(relative, error)),
    }
}

/// Whether a path on the card is a folder: a look at its directory entry.
fn is_folder(relative: &str) -> bool {
    Path::new(&card::path(relative)).is_dir()
}

/// Whether a path on the card is a file.
fn is_file(relative: &str) -> bool {
    Path::new(&card::path(relative)).is_file()
}

/// **Whether an experiment is on the card for a report to read**: its folder, with a points.csv.
fn has_points(id: &str) -> bool {
    is_file(&format!("{}/{}", files::folder(id), files::POINTS_CSV))
}

/// A refusal of the code and words given.
fn refused(code: &'static str, text: String) -> Refused {
    Refused { code, text }
}

/// **`card_error`, the path named**: `experiments/<id>/points.csv: <the card's error>`.
fn card_error(relative: &str, error: io::Error) -> Refused {
    refused("card_error", format!("{relative}: {error}"))
}
