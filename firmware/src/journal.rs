//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The experiment's folder on the card** (doc/protocol.md, "Data files"): its making at Start,
//! its rows as the run goes, its recordings' saves, its config.json, the running marker, and the
//! boot's recovery of an experiment a reset interrupted. The rules of what goes in each file are
//! the experiment crate's (crates/experiment: `record`, `files`, `json`); this module keeps the
//! rows until the card may take them, and writes them there.
//!
//! **Its decisions on the main loop, its file work on the card's thread.** The main loop never
//! waits on the card: every write here is a card job ([`crate::drivers::card`]), sent and never
//! waited for, whose answer, when it has one, comes back on a channel a later pass reads with
//! `try_recv`. Every job opens, writes and closes its files before it ends, and never prints
//! through a client's patient queue (lines.rs, `to_waiting`): a slow browser must not hold the
//! card's thread while a run needs it.
//!
//! **What waits, and where:**
//!
//! - **telemetry.csv**, every telemetry line, about 100 bytes a row, 20 rows a second: in two
//!   PSRAM blocks of 256 KB ([`crate::psram`]), one filling, the other home or with the card. A
//!   30 s window and its lead make about 70 KB, which internal RAM cannot spare beside the Wi-Fi;
//!   protocol.md budgets 256 KB.
//! - **points.csv and events.csv**: small strings in internal RAM, a few KB between two writes.
//! - **health.csv**, the board's health once a second (health.rs), about 40 bytes a row: a small
//!   string in internal RAM too, some 1.2 KB through a 30 s window. It is appended with the rest,
//!   and begun with its header where the folder has none: an experiment begun on a firmware before
//!   it, and resumed by Retry by id on this one.
//! - **index.csv**: written by the save that wrote the files, after them, so that a row is there
//!   only for a file that is whole.
//!
//! **When rows are written** ([`Journal::pass`]): never while a window is open or about to open
//! (the sequencer says so: protocol.md, "Audio": no card write inside a recording); otherwise once
//! rows wait and a second has passed since the last write, or 64 KB wait, and no telemetry block
//! is still with the card; and at once when the sequencer asks, after a save and at the end. A
//! block that fills inside a window drops its rows and counts them: the gap shows in `sequence`,
//! and a `journal_full` warning says how many.
//!
//! **The card is idle** ([`Journal::card_idle`]) when every job sent has ended: two counts, the
//! one sent kept here, the one done bumped by a wrapper around each job on the card's thread. A
//! window opens only on an idle card, and no job is sent while it is open, so no card write ever
//! falls inside a recording while the experiment is the card's only user, which the console
//! keeps it by refusing every other card command in an experiment (`experiment_running`).
//!
//! **A recording is written as `<name>.new`, synced, then renamed** ([`save_files`]), as a JSON
//! file is (config.rs, `write_atomically`): a power cut leaves either the whole file or a `.new`
//! that the boot's recovery removes, never a file cut short under its own name.
//!
//! **The running marker**, `experiments/running.txt`, holding the experiment's id, is written at
//! Start before anything of the folder, and removed at its end, before the report
//! ([`Journal::report`]), the run's last file. At boot the card's boot job
//! looks for that one file ([`recover`]) and recovers that one folder: one folder's bounded work,
//! never a look into every experiment.
//!
//! **Retry by id** (`experiment retry id=<id>`) reads an interrupted experiment's config.json back
//! on the card's thread ([`Journal::resume`]), checks it, and writes the marker again before the
//! run goes on in the same folder, its files appended to as a run's are.
//!
//! **The report is the run's last file** ([`Journal::report`]; protocol.md, "The report"):
//! results.json, written on the card's thread once the marker is removed, while the folder is
//! still open, so that its `event kind=report` is events.csv's last row.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::Arc;
use std::time::Instant;

use esp_idf_svc::sys;
use experiment::json::{self, ExperimentMembers, Json};
// The three members the board reads itself, as it records with them: Retry by id compares them
// (`experiment::members::resume_refusal`, named in full there, beside its local `members`).
use experiment::members::InUse;
use experiment::sequence;
use experiment::supply;
use experiment::{files, record, ConfigState, EventsRow, EventsRowKind, HealthRow, IndexRow, Kind, PointsRow, Save, Source, Telemetry};

use crate::channels::{self, Receiver, Sender, TryRecvError};
use crate::config::{self, Config};
use crate::drivers::card::{self, Card};
use crate::drivers::fatfs_scratch;
use crate::folder_texts;
use crate::lines;
use crate::parameters::Parameters;
use crate::psram::Block;
use crate::recorder::Recordings;
use crate::report::{self, Refused as ReportRefused};

/// **Each telemetry block's size**: protocol.md's 256 KB ("Audio"), two of them.
const TELEMETRY_BLOCK_BYTES: usize = 256 * 1024;

/// **Rows are written at most this often** while no window is open, so that a reset loses at most
/// a second of them outside a window.
const WRITE_EVERY_US: i64 = 1_000_000;

/// **Or as soon as this much waits**, a second or not.
const WRITE_ABOVE_BYTES: usize = 64 * 1024;

/// **The recovery looks for a file's last line end this far back at a time**: a row of the
/// board's is at most a line of 4,200 bytes, quoted, so the last line end is within the last
/// 8 KB of any file this firmware wrote.
const TAIL_BYTES: usize = 8 * 1024;

/// **And this many times at most**, 128 KB in all: a file with no line end that far from its end
/// is not one this firmware wrote, and is left as it is.
const TAIL_LOOKS: usize = 16;

/// **The marker while the boot recovers its experiment**: `running.txt` is renamed this first,
/// so that a recovery that never ends -- the card stalling the SDMMC host the Wi-Fi shares, a
/// power cut -- is not tried again at every boot after it.
const RECOVERING_MARKER: &str = "experiments/recovering.txt";

/// **Start's job's gate**, shared by the main loop and the card's thread: the job waits to run;
/// it is making the folder, which nothing stops now; or the main loop gave it up, having waited
/// too long, which the job sees as it begins, and then makes nothing. Each side moves it with
/// `compare_exchange`, which changes it only from the value expected and says whether it did, so
/// exactly one of the two wins.
pub const GATE_WAITING: u8 = 0;
pub const GATE_MAKING: u8 = 1;
pub const GATE_GIVEN_UP: u8 = 2;

/// The CSV files an experiment's folder holds, each begun with its header at Start, and each cut
/// back to its last whole line by the boot's recovery.
const CSV_FILES: [&str; 5] = [files::TELEMETRY_CSV, files::POINTS_CSV, files::INDEX_CSV, files::EVENTS_CSV, files::HEALTH_CSV];

/// **The device's part of an experiment's config.json**, copied at Start: the board's copy of the
/// device's config.json, as read at boot or at a mount, and as `config set` and `save` last wrote
/// it; the parameters in use; and `kv_source`. It runs with the values it started with
/// (protocol.md, "Parameters"), so later changes do not reach it.
///
/// **Made once, and shared, never copied again**: the run's journal, Start's job and each
/// config.json write of the run hold it in an `Arc`, a count of its holders beside one value,
/// which `Arc::clone` raises without copying anything and the last holder's drop frees. The
/// board's copy of config.json is a tree of several KB of internal RAM (10 KB on a 64-bit desktop
/// for the base run kept in the repository: crates/firmware_host's tests/start_memory.rs); copied
/// whole, it was made twice at Start, and once more for every config.json written, before each
/// save among them.
pub struct Device {
    pub config: Config,
    pub parameters: Parameters,
    pub kv_source: String,
}

/// **An error's code and its words**, as `error experiment start code= text=` prints them.
pub type Refused = (&'static str, String);

/// **What Start's job is given**: the folder's files, made on the card's thread.
pub struct Folder {
    pub id: String,
    /// **README.txt's text, as a function of the id and whether the run is a dry run**
    /// (sequencer.rs, `readme`), called by the job once the folder is made, in PSRAM
    /// (crate::folder_texts, `readme`), its text written and let go before config.json's is made. Made at Start on the main loop, its 22 KB
    /// of internal RAM were held until the job's end, through the folder's making and
    /// config.json's. `fn` is a plain function's type, a pointer to code that captures nothing,
    /// so the job holds no memory for it.
    pub readme: fn(&str, bool) -> String,
    pub device: Arc<Device>,
    pub members: ExperimentMembers,
}

/// **A save that has ended**, from the card's thread: what it wrote, the first failure, and the
/// recordings, whose buffers go home to their buses.
pub struct Saved {
    pub files: u32,
    pub bytes: u64,
    pub failure: Option<String>,
    pub recordings: Recordings,
}

/// **An experiment the boot's recovery found interrupted**, for `experiment state`, the readings
/// and the status line: its id, and what its config.json said of it.
pub struct Recovered {
    pub id: String,
    pub kind: Option<Kind>,
    pub name: Option<String>,
    /// Whether it is a dry run, as its config.json's `dry_run` says; `None` when it says neither.
    pub dry_run: Option<bool>,
    /// What the recovery did, in words: the `text` of `experiment state`.
    pub text: String,
}

/// **What Retry by id's job read back** from an interrupted experiment's config.json: its own
/// members, as the experiment crate reads them, and the whole file as the device's part, whose
/// keys and parameters the run's config.json keeps writing (protocol.md, "config.json": "the
/// values the experiment ran with").
pub struct Resumed {
    pub members: ExperimentMembers,
    pub device: Config,
}

/// **Telemetry rows in one PSRAM block**: the block, and how much of it holds rows.
struct Rows {
    block: Block,
    used: usize,
}

/// **An open folder**: where it is, the device's part of its config.json, the rows waiting.
struct Open {
    /// `experiments/<id>`, relative to the card's root.
    folder: String,
    device: Arc<Device>,
    /// The tap's end: every line and command, as events.csv rows (lines.rs).
    tap: Receiver<EventsRow>,
    events: String,
    points: String,
    /// health.csv's rows waiting, one a second (health.rs).
    health: String,
    /// Whether the folder is on the card: rows are written only once it is.
    made: bool,
    /// Whether telemetry rows, and the health's, are still taken: not after the end's last write.
    telemetry: bool,
    last_write_us: i64,
}

/// **The experiment's journal**: the telemetry blocks, the open folder, the card's work.
pub struct Journal {
    /// The block rows go into, and the one home for the next swap; `None` without PSRAM, or while
    /// it is with the card.
    filling: Option<Rows>,
    spare: Option<Rows>,
    /// The block with the card, coming home on this channel once written.
    away: Option<Receiver<Rows>>,
    open: Option<Open>,
    /// Telemetry rows dropped for a full block, not yet said.
    dropped: u32,
    /// Jobs sent, and done: the second is bumped on the card's thread.
    sent: u32,
    done: Arc<AtomicU32>,
    /// A write of the experiment's failed (`warning card`).
    failed: Arc<AtomicBool>,
}

impl Journal {
    /// **The journal, its two telemetry blocks made now**, once, at boot: a run never allocates
    /// PSRAM. Without PSRAM there are none, and telemetry.csv keeps its header alone.
    pub fn new() -> Journal {
        let make = || match Block::allocate(TELEMETRY_BLOCK_BYTES) {
            Some(block) => Some(Rows { block, used: 0 }),
            None => None,
        };
        let filling = make();
        let spare = make();
        if filling.is_none() || spare.is_none() {
            lines::warning("journal_full", "no PSRAM for telemetry.csv's rows: an experiment's telemetry.csv will hold its header alone");
        }
        Journal {
            filling,
            spare,
            away: None,
            open: None,
            dropped: 0,
            sent: 0,
            done: Arc::new(AtomicU32::new(0)),
            failed: Arc::new(AtomicBool::new(false)),
        }
    }

    /// **A folder is open from now on**, `experiments/<id>`, not yet on the card: the tap opens, so
    /// that the command that started it and every line after it are its events.csv rows, and
    /// telemetry rows are taken.
    pub fn open(&mut self, id: &str, device: Arc<Device>, now_us: i64) {
        if let Some(rows) = self.filling.as_mut() {
            rows.used = 0;
        }
        if let Some(rows) = self.spare.as_mut() {
            rows.used = 0;
        }
        self.dropped = 0;
        self.failed.store(false, Ordering::Release);
        self.open = Some(Open {
            folder: files::folder(id),
            device,
            tap: lines::open_tap(),
            events: String::new(),
            points: String::new(),
            health: String::new(),
            made: false,
            telemetry: true,
            last_write_us: now_us,
        });
    }

    /// **The folder is on the card**: Start's job answered.
    pub fn made(&mut self) {
        if let Some(open) = self.open.as_mut() {
            open.made = true;
        }
    }

    /// **The folder is closed**: the tap too, and whatever still waits is dropped. Start's folder
    /// that was never made is closed this way, its rows with it.
    pub fn close(&mut self) {
        lines::close_tap();
        self.open = None;
    }

    /// **No more telemetry rows, nor health rows**: the end's last write has taken them, so that
    /// a row a second cannot keep the run's close writing.
    pub fn stop_telemetry(&mut self) {
        if let Some(open) = self.open.as_mut() {
            open.telemetry = false;
        }
    }

    /// **Every job of the experiment's has ended**: the card is idle for it.
    pub fn card_idle(&self) -> bool {
        self.done.load(Ordering::Acquire) == self.sent
    }

    /// **A write of the experiment's failed**: the run ends after its window.
    pub fn card_failed(&self) -> bool {
        self.failed.load(Ordering::Acquire)
    }

    /// **The card taken for failed by the main loop**, as a write that failed is: `warning card`,
    /// and the run ends after its window. For a save that has not come back in its time.
    pub fn fail(&self, problem: &str) {
        fail(&self.failed, problem);
    }

    /// **Rows wait to be written**: points.csv's, events.csv's, health.csv's or telemetry's.
    pub fn rows_wait(&self) -> bool {
        let telemetry = match &self.filling {
            Some(rows) => rows.used > 0,
            None => false,
        };
        match &self.open {
            Some(open) => telemetry || !open.points.is_empty() || !open.events.is_empty() || !open.health.is_empty(),
            None => false,
        }
    }

    // --- rows -------------------------------------------------------------------------------

    /// **A command's row, put in at once**: `experiment start`'s own, which arrives before its
    /// folder, and so before the tap, is open.
    pub fn command(&mut self, time_us: i64, client: &str, line: &str) {
        let Some(open) = self.open.as_mut() else {
            return;
        };
        if let Some(row) = EventsRow::from_command(time_us, client, line) {
            push_line(&mut open.events, &row.csv_row());
        }
    }

    /// **A reply's line kept whole**, though events.csv leaves its kind out: the `check` lines
    /// Start answers with, the warnings and notes the operator accepted, which nothing else
    /// records (proposed beside protocol.md's list).
    pub fn kept_reply(&mut self, time_us: i64, client: &str, line: &str) {
        let Some(open) = self.open.as_mut() else {
            return;
        };
        let row = EventsRow { time_us, client: Some(client.to_string()), kind: EventsRowKind::Reply, text: files::redact(line) };
        push_line(&mut open.events, &row.csv_row());
    }

    /// **A telemetry record's row**, into the filling block; dropped and counted when it is full.
    pub fn telemetry(&mut self, record: &Telemetry) {
        let taking = match &self.open {
            Some(open) => open.telemetry,
            None => false,
        };
        if !taking {
            return;
        }
        let Some(rows) = self.filling.as_mut() else {
            return;
        };
        let row = record.csv_row();
        let end = rows.used + row.len() + 1;
        if end > rows.block.bytes().len() {
            self.dropped = self.dropped.saturating_add(1);
            return;
        }
        let bytes = rows.block.bytes_mut();
        bytes[rows.used..end - 1].copy_from_slice(row.as_bytes());
        bytes[end - 1] = b'\n';
        rows.used = end;
    }

    /// **A health.csv row**, once a second while the folder is open and its telemetry rows are
    /// taken: from Start, before its folder is on the card too, to the end's last write. It waits
    /// in internal RAM with the other rows, and is written with them, never inside a window.
    pub fn health(&mut self, row: &HealthRow) {
        let Some(open) = self.open.as_mut() else {
            return;
        };
        if !open.telemetry {
            return;
        }
        push_line(&mut open.health, &row.csv_row());
    }

    /// **A points.csv row**, the sequence's.
    pub fn points(&mut self, row: &PointsRow) {
        if let Some(open) = self.open.as_mut() {
            push_line(&mut open.points, &row.csv_row());
        }
    }

    /// **The tap's rows into events.csv's string**, every pass; rows lost to a full channel or a
    /// full block are said in a `journal_full` warning, which the next drain takes in too.
    pub fn drain(&mut self) {
        let Some(open) = self.open.as_mut() else {
            return;
        };
        // `try_iter` hands out what the channel holds now, and stops when it is empty: it never
        // waits.
        for row in open.tap.try_iter() {
            push_line(&mut open.events, &row.csv_row());
        }
        let lost = lines::take_tap_lost();
        if lost > 0 {
            lines::warning("journal_full", &format!("{lost} lines did not reach events.csv: its channel was full"));
        }
        if self.dropped > 0 {
            let dropped = core::mem::take(&mut self.dropped);
            lines::warning(
                "journal_full",
                &format!("{dropped} telemetry rows did not fit telemetry.csv's waiting block: the gap shows in sequence"),
            );
        }
    }

    // --- the card's work ------------------------------------------------------------------------

    /// **Once a pass**: a telemetry block home again, and the rows written when they may be --
    /// not while `quiet` (a window open or about to open), not before the folder is on the card,
    /// not while a block is with the card, and once a second has passed or 64 KB wait.
    pub fn pass(&mut self, now_us: i64, quiet: bool, jobs: Option<&card::Jobs>) {
        self.take_home();
        self.drain();
        let (made, last_write_us) = match &self.open {
            Some(open) => (open.made, open.last_write_us),
            None => return,
        };
        if quiet || !made || self.away.is_some() || !self.rows_wait() {
            return;
        }
        let waiting = match &self.filling {
            Some(rows) => rows.used,
            None => 0,
        };
        if now_us - last_write_us >= WRITE_EVERY_US || waiting >= WRITE_ABOVE_BYTES {
            self.write_rows(now_us, jobs);
        }
    }

    /// A telemetry block back from the card, ready for the next swap.
    fn take_home(&mut self) {
        let Some(away) = self.away.as_ref() else {
            return;
        };
        match away.try_recv() {
            Ok(mut rows) => {
                rows.used = 0;
                self.spare = Some(rows);
                self.away = None;
            }
            Err(TryRecvError::Empty) => {}
            // The job was dropped unrun, the card's thread gone: the block with it.
            Err(TryRecvError::Disconnected) => self.away = None,
        }
    }

    /// **The rows waiting, written now**: one job appends telemetry's block, points.csv's rows,
    /// events.csv's and health.csv's. The telemetry block goes only when the other is home to take
    /// its place; else its rows wait for the next write. Answers whether a job was sent.
    pub fn write_rows(&mut self, now_us: i64, jobs: Option<&card::Jobs>) -> bool {
        self.take_home();
        self.drain();
        let Some(open) = self.open.as_mut() else {
            return false;
        };
        if !open.made {
            return false;
        }
        let points = core::mem::take(&mut open.points);
        let events = core::mem::take(&mut open.events);
        let health = core::mem::take(&mut open.health);
        open.last_write_us = now_us;
        let folder = open.folder.clone();
        // The swap: the filling block out, the spare one in its place, when it is home.
        let telemetry = match (&self.filling, &self.spare) {
            (Some(rows), Some(_)) if rows.used > 0 => {
                let out = self.filling.take();
                self.filling = self.spare.take();
                out
            }
            _ => None,
        };
        if telemetry.is_none() && points.is_empty() && events.is_empty() && health.is_empty() {
            return false;
        }
        let (home, coming) = channels::channel::<Rows>();
        if telemetry.is_some() {
            self.away = Some(coming);
        }
        let failed = self.failed.clone();
        self.send(jobs, move |card: &mut Card| {
            let rows = Waiting { telemetry, points: &points, events: &events, health: &health };
            write_rows(card, &folder, rows, &home, &failed)
        })
    }

    /// **config.json written again**, from `members`: atomically, as `<name>.new` then renamed.
    pub fn write_config(&mut self, members: ExperimentMembers, jobs: Option<&card::Jobs>) -> bool {
        let Some(open) = self.open.as_ref() else {
            return false;
        };
        let path = card::path(&format!("{}/{}", open.folder, files::CONFIG_JSON));
        // A second holder of the one copy, for the card's thread: nothing copied.
        let device = Arc::clone(&open.device);
        let failed = self.failed.clone();
        self.send(jobs, move |card: &mut Card| {
            if !card.mounted() {
                fail(&failed, &format!("{path} not written: no card mounted"));
                return;
            }
            let text = config_text(&device, &members);
            let started = Instant::now();
            match config::write_atomically(&path, &text) {
                Ok(()) => slow(started, &path),
                Err(error) => fail(&failed, &format!("{path} not written: {error}")),
            }
        })
    }

    /// **A window's files to the card**: each recording as `<name>.new`, synced, renamed, then its
    /// index.csv row; the recordings come back on the channel answered, with what was written.
    /// `Err` hands the recordings straight back when no job could take them, so that their
    /// buffers go home whatever happens: a buffer dropped is a microphone that never records
    /// again until a restart.
    pub fn save(&mut self, save: Save, recordings: Recordings, jobs: Option<&card::Jobs>) -> Result<Receiver<Saved>, Recordings> {
        let folder = match self.open.as_ref() {
            Some(open) => open.folder.clone(),
            None => return Err(recordings),
        };
        let failed = self.failed.clone();
        let (reply, answer) = channels::channel::<Saved>();
        // The recordings go to the job through a channel, sent only once the job is queued: a
        // send to a job the card's thread dropped unrun hands them back, in its error.
        let (hand_over, handed) = channels::channel::<Recordings>();
        let sent = self.send(jobs, move |card: &mut Card| {
            let Ok(recordings) = handed.recv() else {
                return;
            };
            let saved = save_files(card, &folder, &save, recordings, &failed);
            // The main loop may have stopped listening: nothing to do then.
            let _ = reply.send(saved);
        });
        if !sent {
            fail(&self.failed, "a recording's files not written: the card's thread is not running");
            return Err(recordings);
        }
        match hand_over.send(recordings) {
            Ok(()) => Ok(answer),
            Err(channels::SendError(recordings)) => {
                fail(&self.failed, "a recording's files not written: the card's thread stopped");
                Err(recordings)
            }
        }
    }

    /// **The running marker removed**, the last write of the step machine's; the report alone
    /// follows it ([`Journal::report`]).
    pub fn remove_marker(&mut self, jobs: Option<&card::Jobs>) -> bool {
        let failed = self.failed.clone();
        self.send(jobs, move |card: &mut Card| {
            if !card.mounted() {
                fail(&failed, "experiments/running.txt not removed: no card mounted");
                return;
            }
            match fs::remove_file(card::path(files::RUNNING_MARKER)) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => fail(&failed, &format!("experiments/running.txt not removed: {error}")),
            }
        })
    }

    /// **The report, the run's last file** (protocol.md, "The report"; crate::report): results.json
    /// written on the card's thread, the run's summary and every dwell, dated `made`, then `event
    /// kind=report` said there, with the words of what came of it, the least of its stack the
    /// card's thread has had free ([`stack_kept_bytes`]) and the heap as it began ([`memory_now`]);
    /// a report refused `busy`, its buffers no longer to be had, says `report id=<id>` writes it
    /// later, as the run's end says a shortage it saw first (sequencer.rs). Sent through
    /// [`Journal::send`], counted, so that [`Journal::card_idle`] waits for it: the folder stays
    /// open meanwhile, and the event, said into the tap's channel, becomes events.csv's last row
    /// (sequencer.rs, `Run::close`). Never said through `to_waiting`: a slow browser must not hold
    /// the card's thread while the run closes. A failure is said in the event, and is no failure
    /// of the run's (`warning card`), which would keep its last row from the card.
    pub fn report(&mut self, id: &str, made: Option<String>, jobs: Option<&card::Jobs>) -> bool {
        let id = id.to_string();
        self.send(jobs, move |card: &mut Card| {
            // The heap the report begins with, for its event (bringup.md, "The first baseline").
            let memory = memory_now();
            let words = match card.mounted() {
                false => report::not_written_text(&id, &ReportRefused { code: "no_card", text: "no card mounted".to_string() }),
                true => {
                    let started = Instant::now();
                    match report::write(&id, made, env!("FIRMWARE_VERSION")) {
                        Ok(written) => report::written_text(&id, &written, started.elapsed().as_millis()),
                        Err(refused) => report::not_written_at_the_end_text(&id, &refused),
                    }
                }
            };
            // The least the card's thread has had free of its stack, the report's deepest path
            // now among what it has run (bringup.md, "The first baseline").
            let text = report::with_memory(&report::with_stack_kept(&words, stack_kept_bytes()), memory);
            lines::say!("event time_us={} kind=report text={text}", lines::now_us());
        })
    }

    /// **Start's job: the marker, then the folder and its files**, answered on the channel; not
    /// begun at all once the main loop has given it up through `gate` ([`GATE_WAITING`]).
    pub fn make_folder(&mut self, folder: Folder, gate: Arc<AtomicU8>, jobs: Option<&card::Jobs>) -> Option<Receiver<Result<(), Refused>>> {
        let (reply, answer) = channels::channel();
        let sent = self.send(jobs, move |card: &mut Card| {
            if gate.compare_exchange(GATE_WAITING, GATE_MAKING, Ordering::AcqRel, Ordering::Acquire).is_err() {
                // Given up: nobody waits for this folder any more, and none is made.
                return;
            }
            let _ = reply.send(make_folder(card, &folder));
        });
        match sent {
            true => Some(answer),
            false => None,
        }
    }

    /// **Retry by id's job: the folder's config.json read back and checked, the supply's voltage
    /// now and the members the board records with now among the checks, then the marker**,
    /// answered on the channel; not begun at all once the main loop has given it up through
    /// `gate`, as Start's job ([`GATE_WAITING`]). Nothing is written unless every check passes.
    pub fn resume(&mut self, id: &str, inspected: bool, supply_now_mv: Option<f32>, in_use: InUse, gate: Arc<AtomicU8>, jobs: Option<&card::Jobs>) -> Option<Receiver<Result<Resumed, Refused>>> {
        let (reply, answer) = channels::channel();
        let id = id.to_string();
        let sent = self.send(jobs, move |card: &mut Card| {
            if gate.compare_exchange(GATE_WAITING, GATE_MAKING, Ordering::AcqRel, Ordering::Acquire).is_err() {
                return;
            }
            let _ = reply.send(resume_folder(card, &id, inspected, supply_now_mv, &in_use));
        });
        match sent {
            true => Some(answer),
            false => None,
        }
    }

    /// **A job to the card's thread**, counted: sent here, done there, by the wrapper around it.
    fn send(&mut self, jobs: Option<&card::Jobs>, job: impl FnOnce(&mut Card) + Send + 'static) -> bool {
        let Some(jobs) = jobs else {
            return false;
        };
        let done = self.done.clone();
        let sent = jobs.send(move |card: &mut Card| {
            job(card);
            done.fetch_add(1, Ordering::AcqRel);
        });
        if sent {
            self.sent = self.sent.wrapping_add(1);
        }
        sent
    }
}

/// **The heap now**, in bytes, as a report would begin (crate::report, `Memory`): the internal RAM
/// free, as wifi.rs's start event reads it, the LP RAM and the TCM in it; of it, the RAM the DMA
/// reaches, the L2 memory alone, which the report's buffers, the SD driver's and esp_hosted's come
/// from; and the largest free piece of that, as the report's buffers each need one
/// (`BUFFER_PIECE_BYTES`) and free RAM may lie in pieces between blocks still in use. Asked on the
/// main loop, before the report's job is sent -- at a run's end (sequencer.rs) and for `report`
/// (console.rs) -- on the card's thread as the job begins, for its event, and by wifi.rs's start
/// event.
pub fn memory_now() -> report::Memory {
    // `MALLOC_CAP_DMA` with `MALLOC_CAP_INTERNAL`: what the report's `placement::DmaBlock`s ask
    // for, which the P4's L2 memory alone answers.
    let dma = sys::MALLOC_CAP_DMA | sys::MALLOC_CAP_INTERNAL;
    // SAFETY: three plain queries of ESP-IDF's heap.
    unsafe {
        report::Memory {
            free_bytes: sys::heap_caps_get_free_size(sys::MALLOC_CAP_INTERNAL),
            dma_free_bytes: sys::heap_caps_get_free_size(dma),
            dma_largest_bytes: sys::heap_caps_get_largest_free_block(dma),
        }
    }
}

/// **The least of its stack the calling thread has had free since it started**, in bytes:
/// FreeRTOS's high-water mark. Asked on the card's thread once a report is written, the deepest
/// work that thread does (drivers/card.rs, `STACK_BYTES`), and said in the report's event, as the
/// Wi-Fi's start event says it after its own: by the run's end ([`Journal::report`]) and by
/// `report` (console.rs).
pub fn stack_kept_bytes() -> u32 {
    // SAFETY: a FreeRTOS query about the calling task (null).
    unsafe { sys::uxTaskGetStackHighWaterMark(core::ptr::null_mut()) }
}

/// A row and its line end.
fn push_line(text: &mut String, row: &str) {
    text.push_str(row);
    text.push('\n');
}

/// **A write of the experiment's failed**: said as `warning card`, and kept for the sequence, which
/// ends the run after its window (protocol.md, `warning card`). When a transfer to the card failed
/// in the job, its words follow the problem's: the command, its buffer's address and the memory
/// it lay in, and ESP-IDF's error (drivers/card.rs, `take_failed_transfer`), the facts that name a
/// buffer the card could not be given.
fn fail(failed: &AtomicBool, problem: &str) {
    failed.store(true, Ordering::Release);
    match card::take_failed_transfer() {
        Some(transfer) => lines::warning("card", &format!("{problem}; {transfer}")),
        None => lines::warning("card", problem),
    }
}

/// **A write that took over 500 ms**: `warning card_slow`.
fn slow(started: Instant, what: &str) {
    let took = started.elapsed();
    if took > card::SLOW_WRITE {
        lines::warning("card_slow", &format!("{what} took {} ms to write", took.as_millis()));
    }
}

/// **Bytes appended to a file that exists**, synced, closed when the function ends. Each `?`
/// returns the error from the function at once, as `io::Result`'s own early return: the file is
/// closed as it is dropped on the way out.
fn append(path: &str, bytes: &[u8]) -> io::Result<()> {
    let mut file = OpenOptions::new().append(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

/// **A whole file written**: made, written, synced, closed.
fn write_whole(path: &str, bytes: &[u8]) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

// --- on the card's thread ---------------------------------------------------------------------

/// **The rows one write takes to the card**: telemetry's block, if it goes, and the other files'
/// rows, each an empty string when none wait. A struct with a lifetime, `'a`, as it borrows the
/// strings of the job that owns them: it cannot outlive them.
struct Waiting<'a> {
    telemetry: Option<Rows>,
    points: &'a str,
    events: &'a str,
    health: &'a str,
}

/// **The rows written**: telemetry's block, points.csv's rows, events.csv's and health.csv's, each
/// appended, health.csv begun with its header where the folder has none; the block sent home,
/// written or not.
fn write_rows(card: &mut Card, folder: &str, rows: Waiting<'_>, home: &Sender<Rows>, failed: &AtomicBool) {
    let Waiting { telemetry, points, events, health } = rows;
    if !card.mounted() {
        fail(failed, &format!("{folder}: rows not written: no card mounted"));
    }
    if let (Some(rows), true) = (&telemetry, card.mounted()) {
        let path = card::path(&format!("{folder}/{}", files::TELEMETRY_CSV));
        let started = Instant::now();
        match append(&path, &rows.block.bytes()[..rows.used]) {
            Ok(()) => slow(started, &path),
            Err(error) => fail(failed, &format!("{path}: rows not written: {error}")),
        }
    }
    for (name, text) in [(files::POINTS_CSV, points), (files::EVENTS_CSV, events)] {
        if text.is_empty() || !card.mounted() {
            continue;
        }
        let path = card::path(&format!("{folder}/{name}"));
        match append(&path, text.as_bytes()) {
            Ok(()) => {}
            Err(error) => fail(failed, &format!("{path}: rows not written: {error}")),
        }
    }
    if !health.is_empty() && card.mounted() {
        let path = card::path(&format!("{folder}/{}", files::HEALTH_CSV));
        match append_or_begin(&path, &HealthRow::csv_header(), health) {
            Ok(()) => {}
            Err(error) => fail(failed, &format!("{path}: rows not written: {error}")),
        }
    }
    if let Some(rows) = telemetry {
        // The main loop may be gone, which drops the block with the message: nothing to do then.
        let _ = home.send(rows);
    }
}

/// **An experiment's config.json**: the device's keys with the values it ran with, then its own
/// members after them, made in PSRAM (crate::folder_texts, `config_json`, which says why, and
/// which crates/firmware_host counts on the desktop). Run on the card's thread alone: at Start,
/// before each save and at the run's end.
fn config_text(device: &Device, members: &ExperimentMembers) -> String {
    folder_texts::config_json(&device.config, &device.parameters, &device.kv_source, members)
}

/// **Start's job**: the marker first, then the folder, README.txt, config.json and the five CSV
/// files with their headers, in that order, so that a reset at any moment leaves a marker the boot
/// finds before anything it would have to recover.
///
/// Refused when the folder is there already (two experiments of one name started in one minute,
/// whose ids are the same: the second would write into the first's files), and when a marker is
/// there (an experiment whose end could not remove it: the boot's recovery is its way out). A
/// failure after the marker takes the marker away again, so that no boot recovers a folder this
/// Start never finished making.
fn make_folder(card: &mut Card, folder: &Folder) -> Result<(), Refused> {
    if !card.mounted() {
        return Err(("no_card", "no card mounted".to_string()));
    }
    let relative = files::folder(&folder.id);
    let path = card::path(&relative);
    if Path::new(&path).exists() {
        return Err((
            "refused",
            format!(
                "{relative} is on the card already: an experiment of this name started this minute; \
                 start again in a minute, or under another name"
            ),
        ));
    }
    let marker = card::path(files::RUNNING_MARKER);
    if Path::new(&marker).exists() {
        let named = match fs::read_to_string(&marker) {
            Ok(text) => text.trim().to_string(),
            Err(_) => "-".to_string(),
        };
        return Err((
            "refused",
            format!(
                "{} names {named}, an experiment not yet recovered: restart the board, whose boot recovers it, \
                 or delete the marker with file delete path={}",
                files::RUNNING_MARKER,
                files::RUNNING_MARKER
            ),
        ));
    }
    // Each folder made with FatFs's 32 KB for its cluster in PSRAM, never internal RAM
    // (drivers/fatfs_scratch.rs): experiments/ only on a card that has none yet.
    if let Err(error) = fatfs_scratch::create_dir_all(card::path(files::FOLDER)) {
        return Err(("card_error", format!("{}/ not made: {error}", files::FOLDER)));
    }
    if let Err(error) = write_whole(&marker, format!("{}\n", folder.id).as_bytes()) {
        let _ = fs::remove_file(&marker);
        return Err(("card_error", format!("{} not written: {error}", files::RUNNING_MARKER)));
    }
    let made = make_files(&path, folder);
    if let Err(problem) = &made {
        // The marker goes again: this Start did not happen, and the boot has nothing to recover.
        // The folder, made in part, stays as the card has it, for whoever looks.
        let _ = fs::remove_file(&marker);
        return Err(("card_error", problem.clone()));
    }
    Ok(())
}

/// **The folder's files**, after the marker: the folder, README.txt and config.json written
/// atomically, then each CSV file with its header row.
fn make_files(path: &str, folder: &Folder) -> Result<(), String> {
    // The one folder every Start makes, its new cluster cleared from PSRAM
    // (drivers/fatfs_scratch.rs).
    if let Err(error) = fatfs_scratch::create_dir(path) {
        return Err(format!("{} not made: {error}", files::folder(&folder.id)));
    }
    // README.txt made now, after the folder, in PSRAM (crate::folder_texts, `readme`): some 14 KB
    // of text, grown a push at a time to 22 KB of room and 36 KB at its peak, only ever written
    // to the card. Written, then let go at the block's end, before config.json's text is made.
    {
        let readme = format!("{path}/{}", files::README_TXT);
        let text = folder_texts::readme(folder.readme, &folder.id, folder.members.setup.dry_run);
        if let Err(error) = config::write_atomically(&readme, &text) {
            return Err(format!("{}: not written: {error}", files::README_TXT));
        }
    }
    let config_json = format!("{path}/{}", files::CONFIG_JSON);
    if let Err(error) = config::write_atomically(&config_json, &config_text(&folder.device, &folder.members)) {
        return Err(format!("{}: not written: {error}", files::CONFIG_JSON));
    }
    for name in CSV_FILES {
        if let Err(error) = write_whole(&format!("{path}/{name}"), header_line(name).as_bytes()) {
            return Err(format!("{name}: not written: {error}"));
        }
    }
    Ok(())
}

/// **A CSV file's header row with its line end**, in one block of its exact length (the crate's
/// `record::header_line`, which crates/firmware_host counts at Start): `format!` would grow its
/// copy to twice the header's length as the line end goes on, some 2 KB of internal RAM for
/// points.csv's 47 columns at its peak.
fn header_line(name: &str) -> String {
    record::header_line(&csv_header(name))
}

/// A CSV file's header row, from the crate's column tables.
fn csv_header(name: &str) -> String {
    match name {
        files::TELEMETRY_CSV => Telemetry::csv_header(),
        files::POINTS_CSV => PointsRow::csv_header(),
        files::INDEX_CSV => IndexRow::csv_header(),
        files::HEALTH_CSV => HealthRow::csv_header(),
        _ => EventsRow::csv_header(),
    }
}

/// **A window's files written**: each recording its save names, as `<name>.new`, synced, then
/// renamed to its name; then the index.csv rows of the files that are whole. A recording the save
/// does not name -- the silence's of a microphone that read only zeros -- is not written, and
/// goes home with the others.
fn save_files(card: &mut Card, folder: &str, save: &Save, recordings: Recordings, failed: &AtomicBool) -> Saved {
    let mut saved = Saved { files: 0, bytes: 0, failure: None, recordings: Recordings { microphones: Vec::new(), vibration: None } };
    let mut index = String::new();
    let mounted = card.mounted();
    for file in &save.files {
        if !mounted {
            saved.failure = Some("no card mounted".to_string());
            break;
        }
        // The recording the file is made from: a microphone's by its position, or the vibration
        // sensor's. One that did not come back has no file and no row.
        let mut bytes: Option<&[u8]> = None;
        match file.source {
            Source::Microphone(position) => {
                for (word, recorded) in &recordings.microphones {
                    if *word == position.word() {
                        bytes = Some(recorded.wav());
                    }
                }
            }
            Source::Vibration => {
                if let Some(recorded) = &recordings.vibration {
                    if recorded.frames > 0 {
                        bytes = Some(recorded.wav());
                    }
                }
            }
        }
        let Some(bytes) = bytes else {
            continue;
        };
        let name = format!("{folder}/{}", file.row.file);
        let started = Instant::now();
        match write_renamed(&card::path(&name), bytes) {
            Ok(()) => {
                slow(started, &name);
                saved.files += 1;
                saved.bytes += bytes.len() as u64;
                push_line(&mut index, &file.row.csv_row());
            }
            Err(error) => {
                saved.failure = Some(format!("{name} not written: {error}"));
                break;
            }
        }
    }
    if !index.is_empty() {
        let path = card::path(&format!("{folder}/{}", files::INDEX_CSV));
        if let Err(error) = append(&path, index.as_bytes()) {
            if saved.failure.is_none() {
                saved.failure = Some(format!("{path}: rows not written: {error}"));
            }
        }
    }
    if let Some(failure) = &saved.failure {
        fail(failed, failure);
    }
    saved.recordings = recordings;
    saved
}

/// **One recording's file**: `<path>.new` made in the recording's folder, written in one write
/// from its PSRAM buffer, synced and closed; then renamed to `<path>`, a file of that name removed
/// first, as FatFs renames onto no name that exists.
///
/// **FatFs's own blocks in PSRAM throughout** (drivers/fatfs_scratch.rs, `writing`): `audio/` and
/// `vibration/`, made at a run's first save, each have their new cluster cleared from a 32 KB
/// buffer of FatFs's, and so does a folder that a new name fills, which a run's many saves may
/// do; every path's long name takes 512 bytes. All of it only ever written to the card, never
/// read into. The closure returns the `io::Result`, so that `?` inside it ends the closure, and
/// `writing` hands its answer back as it is.
fn write_renamed(path: &str, bytes: &[u8]) -> io::Result<()> {
    fatfs_scratch::writing(|| {
        // Nothing made at the saves after the first: the folder is there.
        if let Some(parent) = Path::new(path).parent() {
            fs::create_dir_all(parent)?;
        }
        let new_path = format!("{path}{}", files::NEW_SUFFIX);
        write_whole(&new_path, bytes)?;
        match fs::remove_file(path) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        fs::rename(&new_path, path)
    })
}

// --- Retry by id, and a note after the end ----------------------------------------------------

/// **Retry by id's work on the card's thread**: the interrupted experiment's config.json read and
/// checked -- an experiment of this id, `interrupted`, its inspection confirmed where one of its
/// stops needs it (protocol.md, "After a stop or a reset": "even after a restart"), the supply
/// within 10 % of the voltage it ran at (`supply_now_mv`, the one it held steadily when the
/// command came), the buses, offsets, axes and room sensors' temperature offsets it ran with
/// those the board records with (`in_use`), no other experiment's marker on the card -- then the running marker written, as
/// Start writes it first, so that a reset from now on finds it again.
fn resume_folder(card: &mut Card, id: &str, inspected: bool, supply_now_mv: Option<f32>, in_use: &InUse) -> Result<Resumed, Refused> {
    if !card.mounted() {
        return Err(("no_card", "no card mounted".to_string()));
    }
    if id.is_empty() || !is_id(id) {
        return Err(("bad_argument", format!("{id} is not an experiment's id: letters, digits, - and _")));
    }
    let relative = files::folder(id);
    let path = card::path(&relative);
    if !Path::new(&path).is_dir() {
        return Err(("not_found", format!("no folder {relative} on the card")));
    }
    let marker = card::path(files::RUNNING_MARKER);
    if Path::new(&marker).exists() {
        return Err((
            "refused",
            format!(
                "{} is on the card: another experiment is not yet recovered; restart the board, whose boot recovers it",
                files::RUNNING_MARKER
            ),
        ));
    }
    let config_path = format!("{path}/{}", files::CONFIG_JSON);
    let bytes = match config::read_limited(&config_path) {
        Ok(bytes) => bytes,
        Err(error) => return Err(("card_error", format!("{relative}/{}: not read: {error}", files::CONFIG_JSON))),
    };
    let text = match std::str::from_utf8(&bytes) {
        Ok(text) => text,
        Err(_) => return Err(("refused", format!("{relative}/{} is not text", files::CONFIG_JSON))),
    };
    let top = match json::parse(text) {
        Ok(Json::Object(top)) => top,
        Ok(_) => return Err(("refused", format!("{relative}/{} is not a JSON object", files::CONFIG_JSON))),
        Err(why) => return Err(("refused", format!("{relative}/{}: {why}", files::CONFIG_JSON))),
    };
    let members = match json::read_experiment(&top) {
        Ok(members) => members,
        Err(why) => return Err(("refused", format!("{relative}/{}: {why}", files::CONFIG_JSON))),
    };
    if members.id != id {
        return Err(("refused", format!("{relative}/{} names the experiment {}", files::CONFIG_JSON, members.id)));
    }
    if members.state != ConfigState::Interrupted {
        return Err((
            "refused",
            format!("{id} is {}: retry by id resumes an experiment a reset interrupted", members.state.word()),
        ));
    }
    // **A run that may have been turning the motor when the board reset** -- not a dry run, past
    // its silence, and not yet past its last sweep's zero after, from which on the ESC is
    // disarmed -- asks for the inspection whatever its stops say: the board cannot know what
    // reset it, a brownout, the watchdog, the charger tripping. A dry run turned nothing, and asks
    // only when one of its stops did. The rule is the crate's, which sequencer.rs asks too.
    let may_have_turned = sequence::may_have_turned(&members.setup, &members.progress);
    if (sequence::inspection_needed(&members.stops) || may_have_turned) && !inspected {
        return Err((
            "inspection_needed",
            "the propeller's inspection is asked for before this run goes on: unplug the charger, inspect it, then retry with inspected=yes"
                .to_string(),
        ));
    }
    // **The supply within 10 % of the voltage it ran at** (protocol.md, "The supply"): resumed
    // further from it, a run with sweeps or its silence after left would be ended by its guard a
    // couple of seconds in, and one with nothing left done at once, its end voltage read
    // elsewhere; refused, it stays interrupted until the trigger's switches are set back.
    // `supply_now_mv` is the voltage the supply held steadily when the command came; the kept one
    // is config.json's `voltage_mv`, or, written before it was kept, its `setting_v` × 1000,
    // whose 10 % is the setting's own band, so that an older run resumes as it did.
    let kept_mv = supply::kept_voltage_mv(members.supply.voltage_mv, members.supply.setting_v);
    if let Some(why) = supply::resume_refusal(kept_mv, supply_now_mv) {
        return Err(("refused", format!("{id}: {why}")));
    }
    let device = match Config::from_bytes(&bytes) {
        Ok(device) => device,
        Err(why) => return Err(("refused", format!("{relative}/{}: {why}", files::CONFIG_JSON))),
    };
    // **The buses, offsets, axes and room sensors' temperature offsets it ran with, those the
    // board records with now** (the crate's `members::resume_refusal`): read from its own
    // config.json by the board's rule, fallbacks and all (crate::config, `Config::taken`), as its
    // copy records the values used -- a folder from a firmware before the BMP280's and the AHT20's
    // offsets has neither, read as 0, as none was added then. Resumed with others, its later
    // recordings would come from other sockets or in other axes than its earlier ones and than its
    // config.json says, the board's own levels, the status line's and `listen`'s, would take other
    // offsets off than its points.csv, which keeps the experiment's own, and its later rows' room,
    // and each part's reading made the room's, would be a part's plus another offset; refused, it
    // stays interrupted until the device's config.json is set back, or a new experiment is begun.
    if let Some(why) = experiment::members::resume_refusal(&device.taken().in_use(), in_use) {
        return Err(("refused", format!("{id}: {why}")));
    }
    if let Err(error) = write_whole(&marker, format!("{id}\n").as_bytes()) {
        let _ = fs::remove_file(&marker);
        return Err(("card_error", format!("{} not written: {error}", files::RUNNING_MARKER)));
    }
    Ok(Resumed { members, device })
}

/// **An operator's note in an experiment's events.csv after its end** (`experiment note`, once
/// the experiment's folder is closed): one row appended, on the card's thread. The file must be
/// there: a note never begins an events.csv of its own.
pub fn append_note(card: &mut Card, id: &str, row: &str) -> Result<(), String> {
    if !card.mounted() {
        return Err("no card mounted".to_string());
    }
    let path = card::path(&format!("{}/{}", files::folder(id), files::EVENTS_CSV));
    let mut bytes = String::new();
    push_line(&mut bytes, row);
    match append(&path, bytes.as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!("{}/{}: the note not written: {error}", files::folder(id), files::EVENTS_CSV)),
    }
}

// --- the boot's recovery ----------------------------------------------------------------------

/// **At boot, on the card's thread, the experiment a reset interrupted** (protocol.md, "After a
/// stop or a reset"), found by its marker alone: for that one folder, an interrupted config.json
/// write finished and its `state` set to `interrupted`, each CSV file cut back to its last line
/// end, every `.new` removed, the boot line and an `interrupted` event appended to events.csv, and
/// the marker removed. `boot` is the boot line, with the moment it was printed.
///
/// **The marker is renamed `recovering.txt` first**, and that removed last: a boot that finds
/// `recovering.txt` knows the last recovery never ended -- a card that stalled, a power cut -- and
/// does not try it again, which could hold every boot in the same trouble; it says so and lets it
/// be. Each step says what it did in an `event kind=card` line; the work is one folder's, bounded
/// by its few files and its two folders of recordings.
pub fn recover(card: &mut Card, boot: &(i64, String)) -> Option<Recovered> {
    if !card.mounted() {
        return None;
    }
    let recovering = card::path(RECOVERING_MARKER);
    if Path::new(&recovering).exists() {
        let named = match fs::read_to_string(&recovering) {
            Ok(text) => text.trim().to_string(),
            Err(_) => "-".to_string(),
        };
        let _ = fs::remove_file(&recovering);
        card_event(&format!(
            "the recovery of {named} at the last boot never ended: not tried again, its files as that boot left them, \
             its config.json still running"
        ));
        return None;
    }
    let marker = card::path(files::RUNNING_MARKER);
    let named = match fs::read_to_string(&marker) {
        Ok(text) => text,
        // No marker: no experiment was running when the board last went down.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        // One that cannot be read names nothing to recover; left, it would refuse every Start.
        Err(error) => {
            let _ = fs::remove_file(&marker);
            card_event(&format!("{} unreadable ({error}): removed, nothing recovered", files::RUNNING_MARKER));
            return None;
        }
    };
    let id = named.trim().to_string();
    if let Err(error) = fs::rename(&marker, &recovering) {
        card_event(&format!("{} not renamed for its recovery ({error}): left as it is", files::RUNNING_MARKER));
        return None;
    }
    let folder = files::folder(&id);
    let path = card::path(&folder);
    if id.is_empty() || !is_id(&id) || !Path::new(&path).is_dir() {
        let _ = fs::remove_file(&recovering);
        card_event(&format!("{} named {id:?}, which is no experiment's folder: removed", files::RUNNING_MARKER));
        return None;
    }
    let mut done: Vec<String> = Vec::new();
    // config.json: a write the reset cut finished first, then its state.
    let config_path = format!("{path}/{}", files::CONFIG_JSON);
    match config::finish_interrupted_write(&config_path) {
        Ok(Some(note)) => done.push(note),
        Ok(None) => {}
        Err(problem) => done.push(problem),
    }
    let (kind, name, dry_run, state_note) = mark_interrupted(&config_path);
    done.push(state_note);
    // Each CSV file to its last whole line.
    for csv in CSV_FILES {
        match cut_to_whole_lines(&format!("{path}/{csv}")) {
            Ok(0) => {}
            Ok(cut) => done.push(format!("{csv} cut back by {cut} bytes to its last whole line")),
            Err(error) => done.push(format!("{csv} not cut back: {error}")),
        }
    }
    // A recording or a file the reset caught before its rename.
    let mut removed = 0;
    for sub in ["", files::AUDIO_FOLDER, files::VIBRATION_FOLDER] {
        let directory = match sub {
            "" => path.clone(),
            sub => format!("{path}/{sub}"),
        };
        removed += remove_new_files(&directory);
    }
    if removed > 0 {
        done.push(format!("{removed} files cut short by the reset removed"));
    }
    // The boot line, then the event, at the end of events.csv.
    let now = lines::now_us();
    let text = format!(
        "{id}: the board restarted while it ran ({}); its files cut back to their last whole line, only what was not yet written lost",
        reason_of(&boot.1)
    );
    let event_line = format!("event time_us={now} kind=interrupted text={text}");
    let mut rows = String::new();
    push_line(&mut rows, &EventsRow::boot(boot.0, &boot.1).csv_row());
    if let Some(row) = EventsRow::from_board_line(now, None, &event_line) {
        push_line(&mut rows, &row.csv_row());
    }
    let events_path = format!("{path}/{}", files::EVENTS_CSV);
    if let Err(error) = append_or_begin(&events_path, &EventsRow::csv_header(), &rows) {
        done.push(format!("{} not appended: {error}", files::EVENTS_CSV));
    }
    let _ = fs::remove_file(&recovering);
    lines::say!("{event_line}");
    card_event(&format!("{folder} recovered: {}", done.join("; ")));
    Some(Recovered { id, kind, name, dry_run, text })
}

/// An `event kind=card` line, the recovery's words.
fn card_event(text: &str) {
    lines::say!("event time_us={} kind=card text={text}", lines::now_us());
}

/// **Whether a marker's text is an id this firmware makes**: letters, digits, `-` and `_`, so that
/// a marker a person edited can never name a path outside `experiments/`.
fn is_id(text: &str) -> bool {
    for character in text.chars() {
        let allowed = character.is_ascii_alphanumeric() || character == '-' || character == '_';
        if !allowed {
            return false;
        }
    }
    true
}

/// The `reset_reason=` of the boot line, as words for the event.
fn reason_of(boot_line: &str) -> String {
    for word in boot_line.split(' ') {
        if word.starts_with("reset_reason=") {
            return word.to_string();
        }
    }
    "reset_reason=-".to_string()
}

/// **config.json's `state` set to `interrupted`**, atomically; what it says of the experiment --
/// its kind, its name and whether it is a dry run -- and what was done, in words.
fn mark_interrupted(path: &str) -> (Option<Kind>, Option<String>, Option<bool>, String) {
    let bytes = match config::read_limited(path) {
        Ok(bytes) => bytes,
        Err(error) => return (None, None, None, format!("{} not read: {error}", files::CONFIG_JSON)),
    };
    let text = match std::str::from_utf8(&bytes) {
        Ok(text) => text,
        Err(_) => return (None, None, None, format!("{} is not text: left as it is", files::CONFIG_JSON)),
    };
    let mut top = match json::parse(text) {
        Ok(Json::Object(top)) => top,
        _ => return (None, None, None, format!("{} is not a JSON object: left as it is", files::CONFIG_JSON)),
    };
    let dry_run = match json::member(&top, "dry_run") {
        Some(Json::Text(word)) if word == "yes" => Some(true),
        Some(Json::Text(word)) if word == "no" => Some(false),
        _ => None,
    };
    let kind = match json::member(&top, "kind") {
        Some(Json::Text(word)) => Kind::from_word(word),
        _ => None,
    };
    let name = match json::member(&top, "name") {
        Some(Json::Text(name)) if is_id(name) && !name.is_empty() => Some(name.clone()),
        _ => None,
    };
    json::upsert(&mut top, "state", Json::Text("interrupted".to_string()), None);
    match config::write_atomically(path, &json::render(&top)) {
        Ok(()) => (kind, name, dry_run, format!("{} state interrupted", files::CONFIG_JSON)),
        Err(error) => (kind, name, dry_run, format!("{} not written: {error}", files::CONFIG_JSON)),
    }
}

/// **A file cut back to its last line end**: the bytes cut, 0 when it ended with one. Its tail is
/// read a piece at a time from the end ([`TAIL_BYTES`], at most [`TAIL_LOOKS`] times), never the
/// whole file, which may be megabytes; a file with no line end at all is cut to nothing.
fn cut_to_whole_lines(path: &str) -> io::Result<u64> {
    let mut file = match OpenOptions::new().read(true).write(true).open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(error),
    };
    let length = file.metadata()?.len();
    let mut piece = vec![0u8; TAIL_BYTES];
    let mut end = length;
    for _ in 0..TAIL_LOOKS {
        if end == 0 {
            break;
        }
        let start = end.saturating_sub(TAIL_BYTES as u64);
        let size = (end - start) as usize;
        file.seek(SeekFrom::Start(start))?;
        file.read_exact(&mut piece[..size])?;
        // The crate's rule: the length up to and with the last line end, 0 for none.
        let whole = files::whole_lines(&piece[..size]);
        if whole > 0 {
            let keep = start + whole as u64;
            if keep < length {
                file.set_len(keep)?;
            }
            return Ok(length - keep);
        }
        end = start;
    }
    if end == 0 {
        file.set_len(0)?;
        return Ok(length);
    }
    Ok(0)
}

/// **Every `*.new` in one folder removed**: how many. A folder that is not there has none.
fn remove_new_files(directory: &str) -> u32 {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(_) => return 0,
    };
    let mut removed = 0;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        // config.json.new was finished above: any other `.new` is a file the reset cut short.
        if !name.ends_with(files::NEW_SUFFIX) {
            continue;
        }
        if fs::remove_file(entry.path()).is_ok() {
            removed += 1;
        }
    }
    removed
}

/// **Rows appended to a CSV file, `header` first when the file is empty or not there**: events.csv
/// when the reset came before its header was written, health.csv in a folder begun on a firmware
/// before it. Synced, closed when the function ends.
fn append_or_begin(path: &str, header: &str, rows: &str) -> io::Result<()> {
    let mut file = OpenOptions::new().append(true).create(true).open(path)?;
    if file.metadata()?.len() == 0 {
        // The header and its line end in one block of their length, as Start writes them.
        file.write_all(record::header_line(header).as_bytes())?;
    }
    file.write_all(rows.as_bytes())?;
    file.sync_all()
}
