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
//! card reached through `card::path`, `card::CardFile` and `card::folder_bytes` alone, and the
//! buffers made through `placement::DmaBlock`, so that crates/firmware_host compiles this very file
//! on the desktop, a folder standing in for the card, and tests it there; its example writes the
//! results.json that tools/test_results.py compares, byte for byte, with the crate's own example's.
//! The free heap, the card's hold against downloads and the lines are the callers'.
//!
//! **Memory** (protocol.md, "The report"): on the card's thread, every byte given back when
//! [`write`] returns, and **three buffers of internal RAM, the rest in PSRAM**:
//!
//! - **the buffers**, [`BUFFER_COUNT`] of [`BUFFER_BYTES`], 4 KB each, made first: one reading
//!   points.csv, twice, one reading events.csv and one writing results.json, config.json read
//!   through the first before points.csv is. The card is read into these and written from these,
//!   and from nothing else of the report's ([`Lent`], [`Staged`], [`read_through`]). Each is
//!   **internal RAM that the DMA reaches, on a cache line** (crate::placement, `DmaBlock`): no read
//!   of the card lands in PSRAM in this firmware, as the SDMMC host is among the masters of the
//!   P4's erratum APM-560 and card reads into PSRAM brought the board down (sdkconfig.defaults,
//!   `CONFIG_FATFS_ALLOC_PREFER_EXTRAM`; web.rs, `CHUNK_BYTES`), and `malloc` alone could
//!   put a buffer in the P4's LP RAM or its TCM, internal RAM that no DMA reaches; on a cache line,
//!   the card's DMA takes a whole sector straight into it, with no buffer of the SD driver's
//!   between. Three pieces of 4 KB, not one of 12 KB: the RAM the DMA reaches is the Wi-Fi's too,
//!   and at a run's end it is free in pieces between blocks still in use;
//! - **everything else, in PSRAM** (crate::placement, `in_psram`): config.json's bytes, at most
//!   16 KB, copied there from the first buffer, from which the members the report reads alone are
//!   kept, every other read through and dropped (the crate's `results::read_facts`), the bytes then
//!   dropped too; what `results::write` holds, one line, one row and the summary's counts, never
//!   more as the rows grow -- some 4 KB, up to 30 KB for a file damaged as a hand may leave it;
//!   and the paths and words, all of it touched by the processor alone.
//!
//! So the internal RAM a report takes is its buffers and some 1 KB more, whatever its files hold
//! (crates/firmware_host's tests/report_memory.rs counts it, and its tests/report.rs checks that
//! every read and write of the card goes through the buffers), and the callers begin one only
//! with [`LEAST_FREE_HEAP_BYTES`] of internal RAM free and room for the buffers in the RAM the DMA
//! reaches ([`short_of_memory`]). On the desktop, crates/firmware_host's `placement` only marks
//! the work, for that test to count, and its buffers are plain `Vec`s. **Nothing large goes on the
//! card thread's stack** that this module can keep off it: every buffer is on the heap, the facts
//! are boxed as they are read, and the `Inputs` that `results::write` takes by value are made in
//! one frame alone, [`write_new`]'s; the thread's stack is sized for the whole path
//! (drivers/card.rs, `STACK_BYTES`).
//!
//! **Time**: the card's thread is every card job's, and the task watchdog watches the idle task,
//! which runs only while every thread above it sleeps (main.rs: 3 s, on the one core); so each file
//! is read through [`Paced`], which sleeps 1 ms after every 16 KB, and the idle task runs then.
//! points.csv is read twice, the summary before the dwells; the largest run the check allows, about
//! 250 KB of it, takes an estimated 1 to 2 s in all, well under the 10 s that Start and Retry by id
//! wait for a card job to begin.

use std::fs;
use std::io::{self, BufRead, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::thread;
use std::time::Duration;

use experiment::files;
use experiment::results::{self, Facts, Input, Inputs, Problem, Written};

// The firmware's own, and nothing more: crates/firmware_host builds this file on the desktop with a
// folder standing in for the card, config.rs beside it, and a `placement` that only marks the work.
// `CardFile` is std's `File` on the board; on the desktop, one that also notes where each of the
// report's reads and writes of the card lands, for a test to check.
use crate::config;
use crate::drivers::card::{self, CardFile};
use crate::placement;

/// **The buffers' size**: 4 KB to read each file, 4 KB to write results.json, the crate example's
/// own, so that the two write the same file by the same steps.
pub const BUFFER_BYTES: usize = 4096;

/// **The report's buffers** (the module's notes, "Memory"): one for points.csv, one for
/// events.csv, one for results.json, each [`BUFFER_BYTES`] of the internal RAM the DMA reaches, the
/// only memory of the report's that the card's DMA touches.
pub const BUFFER_COUNT: usize = 3;

/// **The largest free piece of the RAM the DMA reaches that one buffer needs**: 5 KB. The buffer
/// is 4 KB on a cache line, and ESP-IDF 5.5.5's heap finds room for it in a free piece of the 4 KB,
/// a cache line more to align it, its own 16-byte header, and its rounding of a request up to the
/// next of its size classes -- 4,352 bytes at most; 5 KB says it in whole KB, as the words do.
pub const BUFFER_PIECE_BYTES: usize = 5 * 1024;

/// **The least free RAM that the DMA reaches a report is begun with**: room for its buffers, a
/// piece of [`BUFFER_PIECE_BYTES`] each, 15 KB. Asked apart from the total, which says little of
/// it: the runs' ends that found 54 to 56 KB of internal RAM free, before the watch gave its last
/// dwell's samples back, counted the LP RAM and the TCM, which no DMA reaches (drivers/dma_memory.rs
/// has the map). The boot's heap gives them 32,628 and 8,080 bytes, at most about 40 KB free
/// together -- its log rounds them down to 31 and 7 KiB -- so the L2 memory had at least about 14
/// to 16 KB of those 54 to 56.
pub const LEAST_DMA_FREE_BYTES: usize = BUFFER_COUNT * BUFFER_PIECE_BYTES;

/// **The least free internal RAM a report is begun with**: 48 KB, counted as wifi.rs's start event
/// counts it, the LP RAM and the TCM in it. Of internal RAM a report takes its buffers,
/// [`BUFFER_COUNT`] of [`BUFFER_BYTES`], and some 1 KB more, whatever its files hold, as the rest
/// of its memory is in PSRAM: crates/firmware_host's tests/report_memory.rs counts the buffers and
/// not a byte beside them for the stand's own base run and for the shapes the experiment crate's
/// tests/results_memory.rs measures, the largest damaged file, a config.json of 16 KB and a
/// description of 12 KB among them -- where the report took 19 KB of internal RAM for that base
/// run, and some 42 KB for the largest damaged file, before its work moved to PSRAM. Beside them,
/// 2 KB of ESP-IDF's own, in C, and the job's: FatFs's 512 bytes for a long name while it opens a
/// file; no buffer of the SD driver's, as the card's DMA takes every whole sector straight into the
/// report's buffers and out of them, and a part of one, which FatFs reads and writes in a buffer of
/// its own, goes through the one buffer the driver keeps for that from the mount, when it must
/// (drivers/card.rs, `HOST_FLAG_ALLOC_ALIGNED_BUF`); the gaps the heap leaves to put the buffers on
/// cache lines; and the job's words after the report, once the buffers are freed. And 20 KB kept
/// for the Wi-Fi, lwIP and the pages, whose buffers come and go with the clients' traffic, as the
/// 64 KB guard before this one kept them beside the report's peak, which was internal RAM then. The
/// sum, some 34 KB, rounded up to 16 KB as that guard was, is this guard. Under it, or with too
/// little of the RAM the DMA reaches ([`LEAST_DMA_FREE_BYTES`], [`BUFFER_PIECE_BYTES`]), `report`
/// answers `busy`, and the run's end says so in its event: the Wi-Fi and the pages share that RAM,
/// and must never go short.
pub const LEAST_FREE_HEAP_BYTES: usize = 48 * 1024;

/// **What a report needs beside its buffers**, in the guard above: FatFs's and the job's small
/// blocks, 2 KB at most, and the 20 KB kept for the rest.
const BESIDE_THE_BUFFERS_BYTES: usize = 2 * 1024;
const LEFT_FOR_THE_REST_BYTES: usize = 20 * 1024;

// The guard is the buffers, what is beside them and the rest, rounded up to 16 KB: checked when the
// firmware is compiled, so that a change to one of them shows here. `const _: () = assert!(...)` is
// a check the compiler runs, which fails the build, with the message, when the condition is false.
const _: () = assert!(
    LEAST_FREE_HEAP_BYTES
        == (BUFFER_COUNT * BUFFER_BYTES + BESIDE_THE_BUFFERS_BYTES + LEFT_FOR_THE_REST_BYTES).div_ceil(16 * 1024) * 16 * 1024,
    "LEAST_FREE_HEAP_BYTES is no longer the buffers, what is beside them and the rest, rounded up to 16 KB"
);
// And a buffer's piece holds the buffer, with a cache line to align it and the heap's header and
// rounding, 256 bytes at most at 4 KB.
const _: () = assert!(
    BUFFER_PIECE_BYTES >= BUFFER_BYTES + 64 + 16 + 256,
    "BUFFER_PIECE_BYTES no longer holds a buffer with its alignment and the heap's header and rounding"
);

/// **The heap as a report would begin**, as ESP-IDF answers (journal.rs, `memory_now`), in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Memory {
    /// The internal RAM free: the L2 memory, the LP RAM and the TCM, as wifi.rs's start event
    /// counts it.
    pub free_bytes: usize,
    /// Of it, the RAM the DMA reaches free: the L2 memory alone, which the report's buffers, the
    /// SD driver's and esp_hosted's come from.
    pub dma_free_bytes: usize,
    /// Its largest free piece.
    pub dma_largest_bytes: usize,
}

/// **Why a report may not begin now** ([`short_of_memory`]), with what the heap said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Short {
    /// Less internal RAM free than [`LEAST_FREE_HEAP_BYTES`].
    Free(Memory),
    /// Enough free, but too little of it that the DMA reaches for the buffers: under
    /// [`LEAST_DMA_FREE_BYTES`], or in no piece as large as [`BUFFER_PIECE_BYTES`], the free RAM in
    /// pieces between blocks still in use.
    Dma(Memory),
}

/// **Whether a report may begin**, from the heap's answers: `None` when it may; otherwise why not,
/// the total first.
pub fn short_of_memory(memory: Memory) -> Option<Short> {
    if memory.free_bytes < LEAST_FREE_HEAP_BYTES {
        return Some(Short::Free(memory));
    }
    if memory.dma_free_bytes < LEAST_DMA_FREE_BYTES || memory.dma_largest_bytes < BUFFER_PIECE_BYTES {
        return Some(Short::Dma(memory));
    }
    None
}

/// **The reader sleeps [`PAUSE`] after every this many bytes** (protocol.md, "The report"): 80 to
/// 110 rows of points.csv, an estimated 15 ms of the board's work.
const PAUSE_EVERY_BYTES: usize = 16 * 1024;

/// One FreeRTOS tick on the board.
const PAUSE: Duration = Duration::from_millis(1);

/// **Why no results.json was written**: the code and the words of `error report code=<code>
/// text=<words>`, as protocol.md's `report` row names them -- `bad_argument` (an id that is not an
/// experiment's), `busy` (the report's buffers not to be had), `not_found` (no such experiment, no
/// points.csv), `refused` (a points.csv whose header the report cannot read) or `card_error` (the
/// card refused a read or a write, the file's path named).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub code: &'static str,
    pub text: String,
}

/// **The report's buffers, lent to its steps**: points.csv's, which reads config.json first,
/// events.csv's and results.json's.
struct Buffers<'a> {
    points: &'a mut [u8],
    events: &'a mut [u8],
    out: &'a mut [u8],
}

/// **results.json written into `experiments/<id>/`** (protocol.md, "The report"). `made` is when,
/// in ISO 8601, `None` without a clock; `made_by` the firmware's version, or `host` on the desktop.
/// Answers the experiment crate's counts, or why nothing was written. First, an id that is not an
/// experiment's is `bad_argument`; then the report's three buffers are made, of the internal RAM
/// the DMA reaches, or `busy` when the heap has no free piece for one -- the callers looked before
/// they sent the job, but the Wi-Fi may have taken it since; then, the rest of the report's memory
/// in PSRAM (the module's notes, "Memory"), in order:
///
/// 1. `experiments/<id>/` a folder, else `not_found`, `no experiment <id> on the card`;
/// 2. its points.csv a file, else `not_found`;
/// 3. a `results.json.new` that a reset left, removed;
/// 4. its config.json read through points.csv's buffer, at most 16 KB, the members the report
///    reads taken and the rest read through ([`read_facts`]); a file that cannot be read is a note
///    in results.json, every member `null`;
/// 5. the bytes of every file under the folder counted (`card::folder_bytes`), but the report's
///    own (`results::counted_on_card`); a folder that cannot be listed is a note, `card_bytes`
///    `null`;
/// 6. points.csv opened through [`Paced`] behind its buffer ([`Lent`]), and events.csv the same
///    way behind its own, one that cannot be opened a note, the stops and warnings `null`;
/// 7. `results.json.new` written through the third buffer ([`Staged`]), flushed and synced, the
///    old file removed and the new one renamed onto its name: config.rs's `write_atomically`,
///    streamed;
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
    // **The buffers first**, in the internal RAM the DMA reaches, before anything of the report's
    // goes to PSRAM. Each is asked of the heap on its own, so that three pieces of 4 KB do, where
    // one of 12 KB might not be free; one that cannot be had is `busy`, and those made before it
    // are freed as this returns.
    let mut points = match buffer() {
        Ok(block) => block,
        Err(refusal) => return Err(refusal),
    };
    let mut events = match buffer() {
        Ok(block) => block,
        Err(refusal) => return Err(refusal),
    };
    let mut out = match buffer() {
        Ok(block) => block,
        Err(refusal) => return Err(refusal),
    };
    let buffers = Buffers { points: points.bytes_mut(), events: events.bytes_mut(), out: out.bytes_mut() };
    // **Everything else in PSRAM**: every block the work below makes, the experiment crate's
    // included, goes there (crate::placement). The closure takes `made` and the buffers' slices;
    // the buffers themselves stay here, freed when this returns.
    placement::in_psram(|| write_placed(id, made, made_by, buffers))
}

/// **One of the report's buffers**, [`BUFFER_BYTES`] of the internal RAM the DMA reaches, on a
/// cache line (crate::placement, `DmaBlock`), or `busy` in the words protocol.md gives.
fn buffer() -> Result<placement::DmaBlock, Refused> {
    match placement::DmaBlock::allocate(BUFFER_BYTES) {
        Some(block) => Ok(block),
        None => Err(refused(
            "busy",
            format!("no {} KB of DMA-capable internal RAM in one piece for the report's buffers", BUFFER_BYTES / 1024),
        )),
    }
}

/// **[`write`]'s steps 1 to 8**, with the report's buffers lent, its memory in PSRAM.
fn write_placed(id: &str, made: Option<String>, made_by: &str, buffers: Buffers) -> Result<Written, Refused> {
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
    // would leave out anyway. `&mut *buffers.points` lends the buffer on for this one read, the
    // `Buffers` keeping it for the steps after.
    let facts = read_facts(&folder, &mut *buffers.points);
    let card_bytes = card::folder_bytes(&folder, results::counted_on_card);

    // **results.json.new written whole**, then put in the old file's place.
    let events_path = format!("{folder}/{}", files::EVENTS_CSV);
    let paths = Paths { points: &points_path, events: &events_path, new: &new_path };
    let written = match write_new(&paths, facts, card_bytes, made.as_deref(), made_by, buffers) {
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

/// **The heap in words**, as the report's event and wifi.rs's start event say it: `69 KB of
/// internal RAM free, 31 KB of it DMA-capable, 20 KB in one piece` -- all of it, the part the DMA
/// reaches, and the largest piece of that.
pub fn memory_words(memory: Memory) -> String {
    format!(
        "{} KB of internal RAM free, {} KB of it DMA-capable, {} KB in one piece",
        memory.free_bytes / 1024,
        memory.dma_free_bytes / 1024,
        memory.dma_largest_bytes / 1024
    )
}

/// **The event's words with the RAM the report began with** (bringup.md, "The first baseline"):
/// `<words>; begun with 66 KB of internal RAM free, 28 KB of it DMA-capable, 12 KB in one piece`,
/// the heap as the job began ([`memory_words`]), which [`short_of_memory`] holds to
/// [`LEAST_FREE_HEAP_BYTES`], [`LEAST_DMA_FREE_BYTES`] and [`BUFFER_PIECE_BYTES`]: how far above
/// them a run's end is. Its callers ask ESP-IDF's heap on the card's thread before the report, and
/// add these words after [`with_stack_kept`]'s.
pub fn with_memory(words: &str, memory: Memory) -> String {
    format!("{words}; begun with {}", memory_words(memory))
}

/// **The event's words when no results.json could be written**: `<id>: results.json not written
/// (<code>): <why>`.
pub fn not_written_text(id: &str, refused: &Refused) -> String {
    format!("{id}: results.json not written ({}): {}", refused.code, refused.text)
}

/// **The same words at a run's end** (protocol.md, "The report"): a report refused `busy`, its
/// buffers no longer to be had when the job began, ends as the run's end says a shortage, `<id>:
/// results.json not written (busy): <why>: report id=<id> writes it later`; any other refusal as
/// [`not_written_text`] says it.
pub fn not_written_at_the_end_text(id: &str, refused: &Refused) -> String {
    match refused.code {
        "busy" => format!("{}: report id={id} writes it later", not_written_text(id, refused)),
        _ => not_written_text(id, refused),
    }
}

/// **The event's words at a run's end without the memory for a report** (protocol.md, "The
/// report"): `<id>: results.json not written, 40 KB free: report id=<id> writes it later`; or,
/// enough free but too little of it that the DMA reaches, `<id>: results.json not written, 56 KB
/// free, 14 KB of it DMA-capable, 4 KB in one piece: report id=<id> writes it later`.
pub fn short_of_memory_text(id: &str, short: Short) -> String {
    match short {
        Short::Free(memory) => {
            format!("{id}: results.json not written, {} KB free: report id={id} writes it later", memory.free_bytes / 1024)
        }
        Short::Dma(memory) => format!(
            "{id}: results.json not written, {} KB free, {} KB of it DMA-capable, {} KB in one piece: report id={id} writes it later",
            memory.free_bytes / 1024,
            memory.dma_free_bytes / 1024,
            memory.dma_largest_bytes / 1024
        ),
    }
}

/// **`report`'s `busy` words without the memory for a report** (protocol.md, `report`): `40 KB of
/// internal RAM free, and a report needs 48 KB: try again later`; or `56 KB of internal RAM free,
/// 14 KB of it DMA-capable, 4 KB in one piece, and a report needs 15 KB DMA-capable in pieces of 5
/// KB: try again later`.
pub fn busy_text(short: Short) -> String {
    match short {
        Short::Free(memory) => format!(
            "{} KB of internal RAM free, and a report needs {} KB: try again later",
            memory.free_bytes / 1024,
            LEAST_FREE_HEAP_BYTES / 1024
        ),
        Short::Dma(memory) => format!(
            "{}, and a report needs {} KB DMA-capable in pieces of {} KB: try again later",
            memory_words(memory),
            LEAST_DMA_FREE_BYTES / 1024,
            BUFFER_PIECE_BYTES / 1024
        ),
    }
}

// --- the files -----------------------------------------------------------------------------------

/// **A file read with a pause**: after every [`PAUSE_EVERY_BYTES`] it reads, the thread sleeps
/// [`PAUSE`], so that the card's thread, busy for a second or more with a large report, lets the
/// idle task run and the task watchdog see it.
///
/// `impl<R: Read> Read for Paced<R>` makes it a reader of bytes like the file inside it, so that
/// [`Lent`] takes it as it would the file: Rust's traits let a wrapper stand where the thing it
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
/// dwells: the file's own seek, the count of bytes since the last pause kept as it was. [`Lent`]
/// over a reader that can seek can seek too, its buffered bytes dropped.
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

/// **A file of the card opened for the report**: the file behind [`Paced`], behind [`Lent`] over
/// `buffer`, one of the report's, which reads the file in pieces of up to 4 KB and lends
/// `results::write` a line's bytes from them.
fn open<'a>(relative: &str, buffer: &'a mut [u8]) -> io::Result<Lent<'a, Paced<CardFile>>> {
    match CardFile::open(card::path(relative)) {
        Ok(file) => Ok(Lent::new(Paced { inner: file, since_pause: 0 }, buffer)),
        Err(error) => Err(error),
    }
}

/// **A file read through a buffer lent from the report's**, as std's `BufReader` reads one through
/// a buffer of its own: `BufReader` would allocate its buffer, in PSRAM inside the placement,
/// where a read of the card could then land; and it reads straight into the caller's own memory
/// when asked for more than its buffer holds. This one never does: the file is read into `buffer`
/// alone, and the bytes are copied on from there by the processor (crates/firmware_host's
/// tests/report.rs holds it to that).
///
/// `<'a>` is the *lifetime* of the borrow of the buffer: the reader cannot outlive the buffer it
/// was lent, and the compiler holds every use to that.
pub struct Lent<'a, R> {
    inner: R,
    buffer: &'a mut [u8],
    /// The bytes read and not yet used: `buffer[start..end]`.
    start: usize,
    end: usize,
}

impl<'a, R> Lent<'a, R> {
    /// `inner` read through `buffer`, nothing read yet.
    pub fn new(inner: R, buffer: &'a mut [u8]) -> Lent<'a, R> {
        Lent { inner, buffer, start: 0, end: 0 }
    }
}

/// **Bytes read as from the file**: copied out of the buffer, which is filled again when empty.
impl<R: Read> Read for Lent<'_, R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let available = match self.fill_buf() {
            Ok(available) => available,
            Err(error) => return Err(error),
        };
        let count = available.len().min(out.len());
        out[..count].copy_from_slice(&available[..count]);
        self.consume(count);
        Ok(count)
    }
}

/// **A reader with a buffer** (std's `BufRead`): `fill_buf` lends the bytes waiting, reading the
/// next piece of the file into the buffer when none are, and `consume` says how many were used.
/// `results::write` reads every line this way.
impl<R: Read> BufRead for Lent<'_, R> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.start == self.end {
            // `&mut *self.buffer` lends the buffer on for this one read, the reader keeping it.
            let read = match self.inner.read(&mut *self.buffer) {
                Ok(read) => read,
                Err(error) => return Err(error),
            };
            self.start = 0;
            self.end = read;
        }
        Ok(&self.buffer[self.start..self.end])
    }

    fn consume(&mut self, count: usize) {
        self.start = (self.start + count).min(self.end);
    }
}

/// **A place in the file**: the bytes waiting are dropped, and a place counted from here is counted
/// from the last byte used, not from the end of the piece the file has given, as std's
/// `BufReader` counts it. `results::write` asks for points.csv's start alone.
impl<R: Seek> Seek for Lent<'_, R> {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let to = match to {
            SeekFrom::Current(offset) => {
                // The file is that many bytes past the last byte used. `checked_sub` answers
                // `None` where the difference would pass an `i64`'s range, as no file's does.
                let waiting = (self.end - self.start) as i64;
                match offset.checked_sub(waiting) {
                    Some(from_the_file) => SeekFrom::Current(from_the_file),
                    None => return Err(io::Error::new(io::ErrorKind::InvalidInput, "a place past the range of a file")),
                }
            }
            other => other,
        };
        let place = match self.inner.seek(to) {
            Ok(place) => place,
            Err(error) => return Err(error),
        };
        self.start = 0;
        self.end = 0;
        Ok(place)
    }
}

/// **A file written through a buffer lent from the report's**, as std's `BufWriter` writes through
/// a buffer of its own: every byte is copied into `buffer`, and the file is written from there
/// alone, a buffer full at a time, so that the card is written from none of the report's PSRAM --
/// where `BufWriter` hands a piece as long as its buffer straight to the file
/// (crates/firmware_host's tests/report.rs holds it to that). Bytes still waiting are written by
/// [`Write::flush`], and dropped with the writer otherwise: a writer dropped on a failure leaves a
/// `.new` that [`write`] removes.
pub struct Staged<'a, W> {
    inner: W,
    buffer: &'a mut [u8],
    /// The bytes waiting: `buffer[..filled]`.
    filled: usize,
}

impl<'a, W: Write> Staged<'a, W> {
    /// `inner` written through `buffer`, nothing waiting yet.
    pub fn new(inner: W, buffer: &'a mut [u8]) -> Staged<'a, W> {
        Staged { inner, buffer, filled: 0 }
    }

    /// The bytes waiting written to the file, the buffer empty again.
    fn write_out(&mut self) -> io::Result<()> {
        // `write_all` goes on until every byte is written, or answers the error.
        if let Err(error) = self.inner.write_all(&self.buffer[..self.filled]) {
            return Err(error);
        }
        self.filled = 0;
        Ok(())
    }
}

/// **Bytes written as to the file**: as many as the buffer has room for, after writing it out when
/// it is full; `write_all`, which `results::write` uses, goes on until all are taken.
impl<W: Write> Write for Staged<'_, W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.filled == self.buffer.len() {
            if let Err(error) = self.write_out() {
                return Err(error);
            }
        }
        let count = (self.buffer.len() - self.filled).min(bytes.len());
        self.buffer[self.filled..self.filled + count].copy_from_slice(&bytes[..count]);
        self.filled += count;
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        if let Err(error) = self.write_out() {
            return Err(error);
        }
        self.inner.flush()
    }
}

/// **The facts of a config.json, kept on the heap** until the report is written: a `Facts` is
/// some 400 bytes on the board, and of the frames below `results::write` only [`write_new`]'s
/// holds them, once, in the `Inputs` it hands over (the module's comment, "Nothing large").
type BoxedFacts = Box<Result<Facts, String>>;

/// **A folder's config.json, its facts** (the crate's `results::read_facts`), or why not, in the
/// words results.json's `notes` gives: `config.json unreadable: ...`, as the crate's example words
/// them. Read through `piece`, one of the report's buffers ([`read_through`]), with config.rs's
/// bound, at most one byte more than a config.json may have; of its members, those the report reads
/// alone are kept, every other read through by the same rules and dropped, so that a config.json
/// the device's members make 16 KB holds no tree several times its size, in PSRAM as it is. The
/// bytes go when this returns, the facts alone kept, in a `Box`.
///
/// `#[inline(never)]` keeps this a function of its own on the board: its bytes and the facts as
/// they are made sit in its own stack frame, gone once it returns, and never in the frame of
/// [`write`], which stays on the stack while the report is written.
#[inline(never)]
fn read_facts(folder: &str, piece: &mut [u8]) -> BoxedFacts {
    let path = card::path(&format!("{folder}/{}", files::CONFIG_JSON));
    let file = match CardFile::open(path) {
        Ok(file) => file,
        Err(error) => return Box::new(Err(format!("config.json unreadable: {error}"))),
    };
    let bytes = match read_through(file, piece, config::LARGEST_FILE + 1) {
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

/// **A reader's first `most` bytes, read through `piece`**: the card is read into the piece, one
/// of the report's buffers, and the processor copies each piece's bytes on into a `Vec` of the
/// report's own, in PSRAM (the module's notes, "Memory"). config.rs's `read_limited` reads the
/// same bytes, at most one more than a config.json may have, into a `Vec` the card reads into.
/// Any reader, `R: Read`, so that crates/firmware_host's tests/report.rs can hand it one that notes
/// where each read lands.
pub fn read_through<R: Read>(mut reader: R, piece: &mut [u8], most: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    while bytes.len() < most {
        let wanted = piece.len().min(most - bytes.len());
        let read = match reader.read(&mut piece[..wanted]) {
            // Nothing read: the file's end.
            Ok(0) => break,
            Ok(read) => read,
            // A read a signal interrupted is tried again, as `read_to_end` tries it.
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        bytes.extend_from_slice(&piece[..read]);
    }
    Ok(bytes)
}

/// **The paths a problem of `results::write` is named by**, relative to the card's root: the
/// experiment's points.csv and events.csv, and results.json.new.
pub struct Paths<'a> {
    pub points: &'a str,
    pub events: &'a str,
    pub new: &'a str,
}

/// **results.json.new written whole** (steps 6 and 7 of [`write`]): points.csv and events.csv
/// opened through [`Paced`] behind their buffers, then the file written through the third, flushed,
/// synced to the card, and closed when this returns, before the caller renames it. An events.csv
/// that cannot be opened is a note, `events.csv unreadable: <the card's error>`, as the crate's
/// example words it.
///
/// **The one frame that holds the `Inputs`**, which `results::write` takes by value: the facts come
/// out of their box here, once, and nowhere else on the stack. `#[inline(never)]` keeps it apart
/// from [`write`], whose frame stays small.
///
/// `&mut writer` is itself a writer, which `results::write` takes by value while the writer stays
/// here, to be flushed and taken apart.
#[inline(never)]
fn write_new(
    paths: &Paths,
    facts: BoxedFacts,
    card_bytes: Result<u64, String>,
    made: Option<&str>,
    made_by: &str,
    buffers: Buffers,
) -> Result<Written, Refused> {
    let points = match open(paths.points, buffers.points) {
        Ok(reader) => reader,
        Err(error) => return Err(card_error(paths.points, error)),
    };
    let events = match open(paths.events, buffers.events) {
        Ok(reader) => Ok(reader),
        Err(error) => Err(format!("{} unreadable: {error}", files::EVENTS_CSV)),
    };
    // `*facts` moves the facts out of their box, which is freed.
    let inputs = Inputs { facts: *facts, points, events, card_bytes };
    let file = match CardFile::create(card::path(paths.new)) {
        Ok(file) => file,
        Err(error) => return Err(card_error(paths.new, error)),
    };
    let mut writer = Staged::new(file, buffers.out);
    let written = match results::write(&mut writer, inputs, made, made_by) {
        Ok(written) => written,
        // The writer is dropped on the way out, which closes the file for the caller to remove.
        Err(problem) => return Err(refusal_of(problem, paths)),
    };
    if let Err(error) = writer.flush() {
        return Err(card_error(paths.new, error));
    }
    // The file taken out of the writer, every byte written to it: a field moved out of a struct,
    // which Rust allows of a struct with no `Drop` of its own.
    let file = writer.inner;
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
