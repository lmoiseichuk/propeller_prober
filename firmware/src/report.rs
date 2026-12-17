//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The board's report on the card: results.json** (doc/protocol.md, "The report"). The
//! experiment crate's `results::write` works a run's summary and its dwells out from the
//! experiment's points.csv, config.json and events.csv and the size of its folder; this module does
//! the file work around it: the experiment's folder found, its config.json read, its files counted,
//! points.csv and events.csv opened, and results.json written as `results.json.new`, synced, then
//! renamed. One code path for two callers:
//!
//! - **the run's end** (journal.rs, `Journal::report`, from sequencer.rs's `Run::close`): the
//!   run's last file, once the running marker is removed and before the card is given back; its
//!   `event kind=report` is events.csv's last row;
//! - **`report id=<id>`** (console.rs), outside an experiment: any experiment on the card, again.
//!
//! **No base is read**: the deltas to a base, like the rest of the analysis, are the host
//! analyzer's; results.json copies the base config.json names, for the results page to link.
//!
//! **File work only, with no ESP-IDF in it**: std's files and the experiment crate's rules, the
//! card reached through `card::path` and `card::folder_bytes` alone, so that crates/firmware_host
//! compiles this very file on the desktop, a folder standing in for the card, and tests it there;
//! its example writes the results.json that tools/test_results.py compares, byte for byte, with the
//! crate's own example's. The free heap, the card's hold against downloads and the lines are the
//! callers'.
//!
//! **Memory** (protocol.md, "The report"): internal RAM only, on the card's thread, every byte
//! given back when [`write`] returns: a 4 KB buffer reading points.csv, twice, one reading
//! events.csv and one writing results.json; config.json's bytes, at most 16 KB, from which the
//! members the report reads alone are kept, every other read through and dropped (the crate's
//! `results::read_facts`), the bytes then dropped too; and what `results::write` holds, one line,
//! one row and the summary's counts, never more as the rows grow. The callers begin a report only
//! with [`LEAST_FREE_HEAP_BYTES`] free. **Nothing large goes on the card thread's stack** that this
//! module can keep off it: every buffer is on the heap, a `Vec`'s or a `BufReader`'s own, the facts
//! are boxed as they are read, and the `Inputs` that `results::write` takes by value are made in one
//! frame alone, [`write_new`]'s; the thread's stack is sized for the whole path (drivers/card.rs,
//! `STACK_BYTES`).
//!
//! **Time**: the card's thread is every card job's, and the task watchdog watches the idle task,
//! which runs only while every thread above it sleeps (main.rs: 3 s, on the one core); so each file
//! is read through [`Paced`], which sleeps 1 ms after every 16 KB, and the idle task runs then.
//! points.csv is read twice, the summary before the dwells; the largest run the check allows, about
//! 250 KB of it, takes an estimated 1 to 2 s in all, well under the 10 s that Start and Retry by id
//! wait for a card job to begin.

use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::thread;
use std::time::Duration;

use experiment::files;
use experiment::results::{self, Facts, Input, Inputs, Problem, Written};

// The firmware's own, and nothing more: crates/firmware_host builds this file on the desktop with a
// folder standing in for the card, and config.rs beside it.
use crate::config;
use crate::drivers::card;

/// **The least free internal RAM a report is begun with**: 64 KB. The experiment crate's
/// tests/results_memory.rs measures the report's peaks on the desktop. `results::write`'s, from
/// after its inputs are built: 3,942 bytes for protocol.md's example, for the largest run the check
/// allows and for 10,000 dwell rows alike, as nothing grows with the rows, and 29,762 for the
/// largest damaged as a hand may leave it, its lines as long as the report reads. [`read_facts`]'s,
/// before, from before config.json's bytes are read: 12,288 for a config.json of the board's of
/// 6 KB, and 24,576 for one of the 16 KB it reads at most, or for one whose stop records fill those
/// 16 KB after a run of many stops, most of it the bytes' `Vec` as `read_to_end` grows it, since
/// the members the report does not read are never kept (parsed whole, the 16 KB file would take
/// some 118 KB), and of those it reads, at most `results::FACTS_MOST_VALUES` values: 21,000 for a
/// file a hand has given that many. Some 330 bytes of it are kept through the write. The
/// greatest, 29,762, with 32 KB more for this module's three buffers and the rest, rounded up to
/// 16 KB, is this guard. Under it, `report` answers `busy`, and the run's end says so in its event:
/// the Wi-Fi and the pages share that RAM, and must never go short.
///
/// **Not covered**: a text config.json keeps that a hand has made kilobytes long -- the board's
/// own are a line at most. Such a text is kept whole through the write: a description of 12 KB is
/// read at 47,541 bytes, under the guard while nothing else of the report is held, then keeps
/// 12,415 beside the write, within the guard with the three buffers but past the room it keeps
/// for the rest.
pub const LEAST_FREE_HEAP_BYTES: usize = 64 * 1024;

/// **The buffers' size**: 4 KB to read each file, 4 KB to write results.json, the crate example's
/// own, so that the two write the same file by the same steps.
const BUFFER_BYTES: usize = 4096;

/// **The reader sleeps [`PAUSE`] after every this many bytes** (protocol.md, "The report"): 80 to
/// 110 rows of points.csv, an estimated 15 ms of the board's work.
const PAUSE_EVERY_BYTES: usize = 16 * 1024;

/// One FreeRTOS tick on the board.
const PAUSE: Duration = Duration::from_millis(1);

/// **Why no results.json was written**: the code and the words of `error report code=<code>
/// text=<words>`, as protocol.md's `report` row names them -- `bad_argument` (an id that is not an
/// experiment's), `not_found` (no such experiment, no points.csv), `refused` (a points.csv whose
/// header the report cannot read) or `card_error` (the card refused a read or a write, the file's
/// path named).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub code: &'static str,
    pub text: String,
}

/// **results.json written into `experiments/<id>/`** (protocol.md, "The report"). `made` is when,
/// in ISO 8601, `None` without a clock; `made_by` the firmware's version, or `host` on the desktop.
/// Answers the experiment crate's counts, or why nothing was written. First, an id that is not an
/// experiment's is `bad_argument`; then, in order:
///
/// 1. `experiments/<id>/` a folder, else `not_found`, `no experiment <id> on the card`;
/// 2. its points.csv a file, else `not_found`;
/// 3. a `results.json.new` that a reset left, removed;
/// 4. its config.json read, at most 16 KB, the members the report reads taken and the rest read
///    through ([`read_facts`]); a file that cannot be read is a note in results.json, every member
///    `null`;
/// 5. the bytes of every file under the folder counted (`card::folder_bytes`), but the report's
///    own (`results::counted_on_card`); a folder that cannot be listed is a note, `card_bytes`
///    `null`;
/// 6. points.csv opened through [`Paced`] behind a 4 KB `BufReader`, and events.csv the same way,
///    one that cannot be opened a note, the stops and warnings `null`;
/// 7. `results.json.new` written through a 4 KB `BufWriter`, flushed and synced, the old file
///    removed and the new one renamed onto its name: config.rs's `write_atomically`, streamed;
/// 8. a read or a write the card refused is `card_error` with the file's path, and a points.csv
///    whose header the report cannot read `refused`, `points.csv lacks the column kind`.
///
/// A failure while the `.new` is written removes it again, the old results.json, if any, kept; one
/// while it is put in the old file's place leaves it whole, for the next report of the experiment
/// to remove and write again.
pub fn write(id: &str, made: Option<String>, made_by: &str) -> Result<Written, Refused> {
    // An id names one folder of experiments/ and nothing else: the crate's rule lets no `/`, no
    // `.` and nothing outside ASCII through, so no path leads elsewhere. The console checks it
    // first; this is the last word, for every caller.
    if !files::is_experiment_id(id) {
        return Err(refused("bad_argument", format!("{id} is not an experiment's id")));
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

    // **The facts**, and the folder's size, counted before the `.new` is made, which the count
    // would leave out anyway.
    let facts = read_facts(&folder);
    let card_bytes = card::folder_bytes(&folder, results::counted_on_card);

    // **results.json.new written whole**, then put in the old file's place.
    let events_path = format!("{folder}/{}", files::EVENTS_CSV);
    let paths = Paths { points: &points_path, events: &events_path, new: &new_path };
    let written = match write_new(&paths, facts, card_bytes, made.as_deref(), made_by) {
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
/// `<id>: results.json written, 29 dwells, in 312 ms`, one dwell said as one.
pub fn written_text(id: &str, written: &Written, duration_ms: u128) -> String {
    let dwells = match written.dwells {
        1 => "1 dwell".to_string(),
        count => format!("{count} dwells"),
    };
    format!("{id}: results.json written, {dwells}, in {duration_ms} ms")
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
/// report"): `<id>: results.json not written, 48 KB free: report id=<id> writes it later`.
pub fn short_of_memory_text(id: &str, free_bytes: usize) -> String {
    format!("{id}: results.json not written, {} KB free: report id={id} writes it later", free_bytes / 1024)
}

// --- the files -----------------------------------------------------------------------------------

/// **A file read with a pause**: after every [`PAUSE_EVERY_BYTES`] it reads, the thread sleeps
/// [`PAUSE`], so that the card's thread, busy for a second or more with a large report, lets the
/// idle task run and the task watchdog see it.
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

/// **Back to a place in the file**, as `results::write` goes back to points.csv's start for its
/// dwells: the file's own seek, the count of bytes since the last pause kept as it was. A
/// `BufReader` over a reader that can seek can seek too, its buffer dropped.
impl<R: Seek> Seek for Paced<R> {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.inner.seek(to)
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

/// **A file of the card opened for the report**: the file behind [`Paced`], behind a 4 KB
/// `BufReader`, which reads the file in pieces of up to 4 KB and lends `results::write` a line's
/// bytes from them.
fn open(relative: &str) -> io::Result<BufReader<Paced<File>>> {
    match File::open(card::path(relative)) {
        Ok(file) => Ok(BufReader::with_capacity(BUFFER_BYTES, Paced { inner: file, since_pause: 0 })),
        Err(error) => Err(error),
    }
}

/// **The facts of a config.json, kept on the heap** until the report is written: a `Facts` is
/// some 400 bytes on the board, and of the frames below `results::write` only [`write_new`]'s
/// holds them, once, in the `Inputs` it hands over (the module's comment, "Nothing large").
type BoxedFacts = Box<Result<Facts, String>>;

/// **A folder's config.json, its facts** (the crate's `results::read_facts`), or why not, in the
/// words results.json's `notes` gives: `config.json unreadable: ...`, as the crate's example words
/// them. Read with config.rs's bound, at most one byte more than a config.json may have; of its
/// members, those the report reads alone are kept, every other read through by the same rules and
/// dropped, so that a config.json the device's members make 16 KB holds no tree several times its
/// size ([`LEAST_FREE_HEAP_BYTES`]). The bytes go when this returns, the facts alone kept, in a
/// `Box`.
///
/// `#[inline(never)]` keeps this a function of its own on the board: its bytes and the facts as
/// they are made sit in its own stack frame, gone once it returns, and never in the frame of
/// [`write`], which stays on the stack while the report is written.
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
    // The members the report reads alone are kept (the crate's `results::read_facts`): the file's
    // other members are read through and dropped, so that the text is the most this holds.
    match results::read_facts(text) {
        Ok(facts) => Box::new(Ok(facts)),
        Err(why) => Box::new(Err(format!("config.json unreadable: {why}"))),
    }
}

/// **The paths a problem of `results::write` is named by**, relative to the card's root: the
/// experiment's points.csv and events.csv, and results.json.new.
pub struct Paths<'a> {
    pub points: &'a str,
    pub events: &'a str,
    pub new: &'a str,
}

/// **results.json.new written whole** (steps 6 and 7 of [`write`]): points.csv and events.csv
/// opened through [`Paced`], then the file written through the 4 KB buffer, flushed, synced to the
/// card, and closed when this returns, before the caller renames it. An events.csv that cannot be
/// opened is a note, `events.csv unreadable: <the card's error>`, as the crate's example words it.
///
/// **The one frame that holds the `Inputs`**, which `results::write` takes by value: the facts come
/// out of their box here, once, and nowhere else on the stack. `#[inline(never)]` keeps it apart
/// from [`write`], whose frame stays small.
///
/// `&mut writer` is itself a writer, which `results::write` takes by value while the buffer stays
/// here, to be flushed and taken apart.
#[inline(never)]
fn write_new(paths: &Paths, facts: BoxedFacts, card_bytes: Result<u64, String>, made: Option<&str>, made_by: &str) -> Result<Written, Refused> {
    let points = match open(paths.points) {
        Ok(reader) => reader,
        Err(error) => return Err(card_error(paths.points, error)),
    };
    let events = match open(paths.events) {
        Ok(reader) => Ok(reader),
        Err(error) => Err(format!("{} unreadable: {error}", files::EVENTS_CSV)),
    };
    // `*facts` moves the facts out of their box, which is freed.
    let inputs = Inputs { facts: *facts, points, events, card_bytes };
    let file = match File::create(card::path(paths.new)) {
        Ok(file) => file,
        Err(error) => return Err(card_error(paths.new, error)),
    };
    let mut writer = BufWriter::with_capacity(BUFFER_BYTES, file);
    let written = match results::write(&mut writer, inputs, made, made_by) {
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
/// `card_error` with the file's path -- points.csv, events.csv or results.json.new; a header the
/// report cannot read, `refused` in the crate's words, `points.csv lacks the column kind`.
pub fn refusal_of(problem: Problem, paths: &Paths) -> Refused {
    match problem {
        Problem::Read(Input::Points, error) => card_error(paths.points, error),
        Problem::Read(Input::Events, error) => card_error(paths.events, error),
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

/// A refusal of the code and words given.
fn refused(code: &'static str, text: String) -> Refused {
    Refused { code, text }
}

/// **`card_error`, the path named**: `experiments/<id>/points.csv: <the card's error>`.
fn card_error(relative: &str, error: io::Error) -> Refused {
    refused("card_error", format!("{relative}: {error}"))
}
