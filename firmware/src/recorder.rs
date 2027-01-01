//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The microphones as the console uses them** (doc/protocol.md, "Audio" and
//! "Console and scripting"): `record`, from the command to its `recorded` and
//! `saved` lines; an experiment's windows; the status line's levels; a
//! listen's levels; the `audio_overrun` and `microphone_silent` warnings; the
//! probe's three parts.
//!
//! The buses run by themselves ([`crate::drivers::microphone`]). This keeps
//! their handles, and the vibration sensor's ([`crate::tower`]).
//!
//! ## A window, shared by `record` and an experiment
//!
//! **A window** is one recording of every microphone asked for, and of the
//! vibration sensor when it streams, over the same moments: each bus is lent
//! its PSRAM buffer with the window's start, 50 ms or more ahead, and hands
//! it back with its WAV file whole about 100 ms after the window's end. The
//! display is stilled at once, so that no screen update falls inside it
//! (protocol.md, "The screen"). Two steps are shared:
//!
//! - **ask**: each microphone's recording asked for, and the vibration
//!   sensor's ([`Recorder::ask`]);
//! - **gather**: what the buses finished taken back, until all are in or the
//!   wait for them is over ([`Recorder::gather`]).
//!
//! **`record`** puts its own naming and checks on top, through four stages,
//! one at a time:
//!
//! 1. **checking**: the card's thread looks for the files (`exists`); the
//!    main loop never touches the card itself ([`crate::drivers::card`]);
//! 2. **recording**: on that answer, `ok record`, and the window asked;
//! 3. **saving**: once every recording is back, `recorded`, and the files
//!    written by a second job on the card's thread, as
//!    `manual/<id>_<position>.wav`, so that no card write falls inside a
//!    recording (protocol.md, "Audio");
//! 4. once they are written, `saved`, and each buffer home to its bus.
//!
//! `record` answers `busy` until then.
//!
//! **An experiment's window** is opened by the sequencer
//! ([`Recorder::open_window`]) and collected by it ([`Recorder::collect_window`]):
//! the recordings come back to it, buffers and all, and go to the
//! experiment's save on the card's thread (crate::journal), which hands them
//! back here once their files are whole ([`Recorder::give_back`]).
//!
//! **The vibration sensor records beside them** when it streams, into
//! `manual/<id>_vibration.wav` for `record`: its handle lends its buffer as a
//! microphone's does, and its file is written in the same save, `saved
//! files=4`. When it does not stream, the microphones record alone, `saved
//! files=3`, with no word more: the tower's thread has said its
//! `vibration_silent` once already.
//!
//! **From config.json** (protocol.md, "config.json"), as the console last
//! read or set it ([`use_microphones`]): [`bus_of`] answers `microphone_buses`,
//! each position's I2S bus, and [`offset_db`] each position's offset from the
//! swap test, `calibration.microphone_offsets_db`, taken off its levels -- the
//! fixed buses and 0 dB until the card's file is read, and wherever it holds
//! none the board can take. They change only between recordings: `config set`
//! is refused while one runs, a listen too, and in an experiment.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

// The fixed buses, in `POSITIONS`' order: the top on bus 1, the plane on 0, the
// bottom on 2, as pinmap.md wires the sockets. Beside the members they stand in
// for (crates/experiment's members.rs), where config.json's are read too.
use experiment::members::FIXED_BUSES;
use experiment::{Position, RecordingsBack, SoundLevel, VibrationSummary};

use crate::channels::{self, Receiver, TryRecvError};
use crate::display::{self, Shown};
use crate::drivers::card::{self, Card};
use crate::drivers::fatfs_scratch;
use crate::drivers::microphone::{self, Microphone, Recorded, Refusal, Verdict};
use crate::drivers::qmi8658;
use crate::lines::{self, Maybe};
use crate::tower::{self, Vibration};
use crate::wav;

/// The positions, in the status line's order.
pub const POSITIONS: [&str; 3] = ["top", "plane", "bottom"];

/// The probe's names for them.
pub const PARTS: [&str; 3] = ["microphone_top", "microphone_plane", "microphone_bottom"];

/// **How long after its `ok` a recording's window opens: 50 ms.** Every bus
/// has its request well before, and the display's thread, which looks every
/// 20 ms, has seen [`Shown::Quiet`] and finished the band it was sending.
const LEAD_US: i64 = 50_000;

/// How long the card's thread may take to look for the files, as `probe`
/// waits for it: longer, and something long runs there (`card test`).
const CHECK_PATIENCE_US: i64 = 2_000_000;

/// A recording comes back about 100 ms after its window ends (the driver
/// waits that long to count a late-found lost buffer in it); after 2 s more,
/// it is given up for.
const RECORDING_PATIENCE_US: i64 = 2_000_000;

/// The time a stopped bus's thread may take to see it is wanted, and to
/// start: its look every 10 ms (microphone.rs) and a margin.
const BUS_START_US: i64 = 30_000;

/// **A window's start, past every asked bus's start-up**: `wanted_us` when
/// each bus is past it by then; else the moment the last one is, from its
/// start, or from now for one not started yet. The buses
/// run only while something needs them, and a microphone's first 85 ms are
/// zeros.
fn warm_start(ready: &[(&'static str, usize)], wanted_us: i64, now_us: i64) -> i64 {
    let mut start_us = wanted_us;
    for (_, bus) in ready {
        let started_us = match microphone::status(*bus as u8).started_us {
            Some(started_us) => started_us,
            None => now_us + BUS_START_US,
        };
        start_us = start_us.max(started_us + microphone::START_UP_US + microphone::BUFFER_US);
    }
    start_us
}

/// **Each position's bus and offset in use**, in [`POSITIONS`]' order.
#[derive(Clone, Copy)]
struct InUse {
    buses: [usize; 3],
    offsets_db: [f32; 3],
}

/// **The buses and offsets in use**, set by the console from its copy of
/// config.json ([`use_microphones`]) and read wherever a position meets its bus:
/// the recordings, the status line's levels, `listen`, the probe; the fixed
/// buses and 0 dB until then. A `Mutex` around plain numbers, as readings.rs
/// keeps its shared values, so that no reader ever sees half a change; the
/// main loop alone takes it, and only for a copy.
static IN_USE: Mutex<InUse> = Mutex::new(InUse { buses: FIXED_BUSES, offsets_db: [0.0; 3] });

/// The lock, taken even when poisoned: plain numbers, which a panic cannot
/// leave half written ([`crate::readings::lock`] says why).
fn in_use() -> InUse {
    let guard: MutexGuard<'_, InUse> = match IN_USE.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    // `*guard` copies the numbers out; the guard unlocks as it goes.
    *guard
}

/// **The buses and offsets from now on**, in [`POSITIONS`]' order: config.json's
/// `microphone_buses` and `calibration.microphone_offsets_db`, as the console
/// takes them from its copy, or what it falls back to.
pub fn use_microphones(buses: [usize; 3], offsets_db: [f32; 3]) {
    let mut guard = match IN_USE.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    *guard = InUse { buses, offsets_db };
}

/// **The buses and offsets in use**, in [`POSITIONS`]' order, as
/// [`use_microphones`] last set them: Retry by id compares them with those an
/// interrupted experiment ran with (sequencer.rs).
pub fn microphones_in_use() -> ([usize; 3], [f32; 3]) {
    let in_use = in_use();
    (in_use.buses, in_use.offsets_db)
}

/// A position's place in [`POSITIONS`]; `None` for a word that is not one.
fn index_of(position: &str) -> Option<usize> {
    for (index, known) in POSITIONS.iter().enumerate() {
        if *known == position {
            return Some(index);
        }
    }
    None
}

/// **The I2S bus of each position**: config.json's `microphone_buses`, as in
/// use ([`use_microphones`]).
pub fn bus_of(position: &str) -> Option<usize> {
    match index_of(position) {
        Some(index) => Some(in_use().buses[index]),
        None => None,
    }
}

/// The position on a bus, for the warnings: [`bus_of`] the other way.
fn position_of(bus: usize) -> &'static str {
    for position in POSITIONS {
        if bus_of(position) == Some(bus) {
            return position;
        }
    }
    "-"
}

/// **A position's offset from the swap test**, in dB, taken off its levels
/// (protocol.md, the Sound row): config.json's
/// `calibration.microphone_offsets_db`, as in use ([`use_microphones`]); 0 until
/// the swap test has been done.
pub fn offset_db(position: &str) -> f32 {
    match index_of(position) {
        Some(index) => in_use().offsets_db[index],
        None => 0.0,
    }
}

/// Whether the `microphones` parameter keeps a position.
fn keeps(microphones: &str, position: &str) -> bool {
    microphones.split(',').any(|word| word == position)
}

/// **Whether the `microphones` parameter keeps any position at all**: a
/// `listen` with none kept has nothing to hear, and is refused.
pub fn keeps_any(microphones: &str) -> bool {
    for position in POSITIONS {
        if keeps(microphones, position) {
            return true;
        }
    }
    false
}

/// A recording's file, relative to the card's root.
fn file_name(id: u32, position: &str) -> String {
    format!("manual/{id}_{position}.wav")
}

/// The vibration sensor's file, beside the microphones'.
fn vibration_file_name(id: u32) -> String {
    file_name(id, "vibration")
}

/// **A window's recordings, once back**: each microphone's with its
/// position, and the vibration sensor's if it recorded. They hold the
/// buffers, which go to the card's thread with them and come home through
/// [`Recorder::give_back`].
pub struct Recordings {
    pub microphones: Vec<(&'static str, Recorded)>,
    pub vibration: Option<tower::Recorded>,
}

/// An error's code and words, as `record` answers them.
type Refused = (&'static str, String);

/// Where the recorder is.
enum Stage {
    Idle,
    /// `record`: the card's thread is looking for the files.
    Checking {
        id: u32,
        frames: u32,
        ready: Vec<(&'static str, usize)>,
        /// Whether the vibration sensor records too.
        vibration: bool,
        answer: Receiver<Result<(), Refused>>,
        asked_us: i64,
    },
    /// `record`'s window, under way.
    Recording { id: u32, window: Window },
    /// **An experiment's window**, under way: the sequencer collects it, and
    /// `recording` numbers its `recorded` line.
    Experiment { recording: u32, window: Window },
    /// `record`: the card's thread is writing the files.
    Saving { id: u32, answer: Receiver<Saved> },
}

/// **A window under way**: its microphones, those handed back so far, and the
/// vibration sensor's.
struct Window {
    start_us: i64,
    frames: u32,
    /// Each microphone asked: its position and bus.
    asked: Vec<(&'static str, usize)>,
    /// Each one back, with its position.
    back: Vec<(&'static str, Recorded)>,
    /// Whether the vibration sensor was asked, and its recording once back.
    vibration_asked: bool,
    vibration_back: Option<tower::Recorded>,
    /// No longer waited for after this, in µs since boot.
    give_up_us: i64,
}

/// What `record`'s save job hands back: what it wrote, the first failure,
/// and the recordings, whose buffers go home to their microphones.
struct Saved {
    files: u32,
    bytes: u64,
    failure: Option<String>,
    recordings: Recordings,
}

/// **The microphones and their recordings**, kept by the console.
pub struct Recorder {
    /// Each bus's handle, by bus number; `None` for a bus that did not start.
    microphones: [Option<Microphone>; 3],
    /// The vibration sensor's handle; `None` when the tower's bus did not start.
    vibration: Option<Vibration>,
    stage: Stage,
    /// Each bus's lost frames at the last look, for `audio_overrun`.
    lost_seen: [u32; 3],
    /// Each bus's run at the last look, by the time it started; `None` for a
    /// stopped bus. A bus restarted between two looks counts its lost frames
    /// from 0 again, so its count is compared with 0, not the old run's.
    run_seen: [Option<i64>; 3],
}

impl Recorder {
    pub fn new(microphones: [Option<Microphone>; 3], vibration: Option<Vibration>) -> Recorder {
        Recorder { microphones, vibration, stage: Stage::Idle, lost_seen: [0; 3], run_seen: [None; 3] }
    }

    /// **A recording runs**, `record`'s or an experiment's: the screen must
    /// not change (protocol.md, "The screen").
    pub fn recording(&self) -> bool {
        matches!(self.stage, Stage::Recording { .. } | Stage::Experiment { .. })
    }

    /// Nothing under way: no files being looked for, recorded or written.
    pub fn idle(&self) -> bool {
        matches!(self.stage, Stage::Idle)
    }

    /// The card must stay quiet: `record`'s files are being looked for, or a
    /// recording runs (its own save, after, is a card job of its own).
    pub fn holds_card(&self) -> bool {
        matches!(self.stage, Stage::Checking { .. } | Stage::Recording { .. } | Stage::Experiment { .. })
    }

    /// **Whether the microphones' buses must run for the recorder**: `record`
    /// under way, from its files' check to its save, or a buffer out with a
    /// bus, whose recording it is filling (microphone.rs, [`microphone::want`]).
    pub fn needs_microphones(&self) -> bool {
        if !self.idle() {
            return true;
        }
        for microphone in self.microphones.iter().flatten() {
            if microphone.capacity_frames() > 0 && !microphone.idle() {
                return true;
            }
        }
        false
    }

    /// **Every recording buffer is home** with its bus, and the vibration
    /// sensor's with its handle: no recording out, none being saved. An
    /// experiment opens a window only then.
    pub fn buffers_home(&self) -> bool {
        for microphone in self.microphones.iter().flatten() {
            if microphone.capacity_frames() > 0 && !microphone.idle() {
                return false;
            }
        }
        match &self.vibration {
            Some(handle) => handle.home(),
            None => true,
        }
    }

    /// Take back every recording that came home after its job had given up
    /// on it, so its microphone is free again; said once each.
    fn reclaim(&mut self) {
        for microphone in self.microphones.iter_mut().flatten() {
            while let Some(recorded) = microphone.take_recorded() {
                lines::warning("microphone", "a recording given up on came back late: its buffer is free again");
                microphone.give_back(recorded);
            }
        }
        if let Some(vibration) = self.vibration.as_mut() {
            while let Some(recorded) = vibration.take_recorded() {
                lines::warning("vibration_silent", "a vibration recording given up on came back late: its buffer is free again");
                vibration.give_back(recorded);
            }
        }
    }

    /// **`record id=<n> duration_ms=<ms>`**, its arguments already checked.
    /// `Ok` when the card's thread has been asked to look for the files: the
    /// `ok record` or the error comes from [`Recorder::pass`] with its
    /// answer. An `Err` is the error to answer now.
    pub fn start(
        &mut self,
        id: u32,
        duration_ms: u32,
        microphones: &str,
        now_us: i64,
        jobs: Option<&card::Jobs>,
        card: &card::Status,
    ) -> Result<(), Refused> {
        if !matches!(self.stage, Stage::Idle) {
            return Err(("busy", "a recording runs, or its files are being written".to_string()));
        }
        self.reclaim();
        let Some(jobs) = jobs else {
            return Err(("no_card", "the card's thread is not running".to_string()));
        };
        if card.attempts == 0 {
            return Err(("busy", "the card is still mounting".to_string()));
        }
        if !card.mounted {
            return Err(("no_card", "no card mounted".to_string()));
        }
        let frames = duration_ms * (microphone::RATE_HZ / 1000);
        // Each kept position, with a microphone free to record on its bus.
        let mut ready: Vec<(&'static str, usize)> = Vec::new();
        for position in POSITIONS {
            if !keeps(microphones, position) {
                continue;
            }
            let Some(bus) = bus_of(position) else {
                continue;
            };
            match self.microphones.get(bus) {
                Some(Some(microphone)) if microphone.capacity_frames() == 0 => {
                    return Err(("no_memory", "no PSRAM for recordings: CONFIG_SPIRAM is off in this firmware".to_string()));
                }
                Some(Some(microphone)) if !microphone.idle() => {
                    return Err(("busy", format!("the {position} microphone's last recording is not back")));
                }
                Some(Some(_)) => ready.push((position, bus)),
                _ => return Err(("bad_argument", format!("the {position} microphone's bus {bus} is not running"))),
            }
        }
        if ready.is_empty() {
            return Err(("bad_argument", "no microphone kept: set microphones".to_string()));
        }
        // The vibration sensor beside them when it streams, refused `busy`
        // as a microphone is while its last recording is not back. Not
        // streaming, or with the tower's bus not started, the microphones
        // record alone, and nothing more is said: the tower's thread, or
        // the `i2c` warning at boot (tower::spawn), said so once.
        let streaming = tower::running().1;
        let vibration = match self.vibration.as_ref() {
            Some(handle) if streaming && !handle.idle() => {
                return Err(("busy", "the vibration sensor's last recording is not back".to_string()));
            }
            Some(_) => streaming,
            None => false,
        };
        // Its file at most 2,100 frames a second: the fastest rate the
        // sensor's revisions allow, with a margin.
        let vibration_bytes = match vibration {
            true => tower::file_bytes(duration_ms * 21 / 10) as u64,
            false => 0,
        };
        let needed = ready.len() as u64 * wav::file_bytes(frames) as u64 + vibration_bytes;
        if let Some(space) = card.space {
            if space.free_bytes < needed {
                return Err(("card_full", format!("{needed} bytes needed, {} free", space.free_bytes)));
            }
        }
        // The card's thread looks for the files; the main loop never waits
        // on the card. The names go with the job: a `move` closure owns what
        // it uses, so it can run on another thread later.
        let mut names: Vec<String> = ready.iter().map(|(position, _)| file_name(id, position)).collect();
        if vibration {
            names.push(vibration_file_name(id));
        }
        let (reply, answer) = channels::channel();
        let sent = jobs.send(move |card: &mut Card| {
            let _ = reply.send(look_for(card, &names));
        });
        if !sent {
            return Err(("no_card", "the card's thread is not running".to_string()));
        }
        self.stage = Stage::Checking { id, frames, ready, vibration, answer, asked_us: now_us };
        Ok(())
    }

    /// **Once a main-loop pass**: `record`'s next step, if its moment has
    /// come. An experiment's window is the sequencer's to collect
    /// ([`Recorder::collect_window`]), and is left as it is here.
    pub fn pass(&mut self, now_us: i64, jobs: Option<&card::Jobs>) {
        // `std::mem::replace` moves the stage out, leaving Idle in its place,
        // so that each arm owns its values and gives back the stage it ends in.
        self.stage = match std::mem::replace(&mut self.stage, Stage::Idle) {
            Stage::Idle => {
                self.reclaim();
                Stage::Idle
            }
            Stage::Checking { id, frames, ready, vibration, answer, asked_us } => match answer.try_recv() {
                Ok(Ok(())) => self.begin(id, frames, ready, vibration, now_us),
                Ok(Err((code, text))) => {
                    lines::error("record", code, &text);
                    Stage::Idle
                }
                Err(TryRecvError::Empty) if now_us - asked_us < CHECK_PATIENCE_US => {
                    Stage::Checking { id, frames, ready, vibration, answer, asked_us }
                }
                Err(_) => {
                    lines::error("record", "busy", "the card's thread did not answer in 2 s: a card test running?");
                    Stage::Idle
                }
            },
            Stage::Recording { id, mut window } => match self.gather(&mut window, now_us) {
                true => {
                    report(id, &window, true);
                    self.save(id, window, jobs)
                }
                false => Stage::Recording { id, window },
            },
            // The sequencer's: collected by it.
            Stage::Experiment { recording, window } => Stage::Experiment { recording, window },
            Stage::Saving { id, answer } => match answer.try_recv() {
                Ok(saved) => {
                    lines::say!("saved id={id} files={} bytes={}", saved.files, saved.bytes);
                    if let Some(failure) = &saved.failure {
                        lines::warning("card", &format!("recording {id}: {failure}"));
                    }
                    self.give_back(saved.recordings);
                    Stage::Idle
                }
                Err(TryRecvError::Empty) => Stage::Saving { id, answer },
                Err(TryRecvError::Disconnected) => {
                    lines::warning("card", &format!("recording {id}: the card's thread stopped while writing it"));
                    lines::say!("saved id={id} files=0 bytes=0");
                    Stage::Idle
                }
            },
        };
    }

    /// **`record`'s files are free to write**: its window asked, then `ok
    /// record`.
    fn begin(&mut self, id: u32, frames: u32, ready: Vec<(&'static str, usize)>, vibration: bool, now_us: i64) -> Stage {
        let start_us = warm_start(&ready, now_us + LEAD_US, now_us);
        match self.ask(&ready, vibration, start_us, frames, &format!("recording {id}")) {
            Some(window) => {
                lines::ok("record", &format!("id={id}"));
                Stage::Recording { id, window }
            }
            None => {
                lines::error("record", "busy", "no microphone took the recording");
                Stage::Idle
            }
        }
    }

    /// **An experiment's window opens** (the sequencer's `Order::OpenWindow`):
    /// each of `positions` recorded from the first frame at or after
    /// `start_us`, `frames` long, and the vibration sensor over the same
    /// moments when `vibration` says it streams; the display stilled at once.
    /// A position whose bus is not running, or has no PSRAM, is passed over
    /// with a `microphone` warning: the window records the others. `Err`, with
    /// its words, when nothing could be asked, or another recording runs.
    pub fn open_window(
        &mut self,
        positions: &[Position],
        vibration: bool,
        start_us: i64,
        frames: u32,
        recording: u32,
    ) -> Result<(), String> {
        if !matches!(self.stage, Stage::Idle) {
            return Err("another recording runs, or its files are being written".to_string());
        }
        self.reclaim();
        let mut ready: Vec<(&'static str, usize)> = Vec::new();
        for position in positions {
            let word = position.word();
            let Some(bus) = bus_of(word) else {
                continue;
            };
            // Why a position is passed over, if it is.
            let passed_over = match self.microphones.get(bus) {
                Some(Some(microphone)) if microphone.capacity_frames() == 0 => Some("has no PSRAM buffer".to_string()),
                Some(Some(microphone)) if !microphone.idle() => Some("has not handed its last recording back".to_string()),
                Some(Some(_)) => None,
                _ => Some(format!("is on bus {bus}, which is not running")),
            };
            match passed_over {
                Some(why) => lines::warning("microphone", &format!("the {word} microphone {why}: recording {recording} goes without it")),
                None => ready.push((word, bus)),
            }
        }
        // The vibration sensor when it was streaming as the window was
        // planned, and its buffer is here.
        let vibration = match self.vibration.as_ref() {
            Some(handle) => vibration && handle.idle(),
            None => false,
        };
        if ready.is_empty() {
            return Err("no microphone could record it".to_string());
        }
        match self.ask(&ready, vibration, start_us, frames, &format!("recording {recording}")) {
            Some(window) => {
                self.stage = Stage::Experiment { recording, window };
                Ok(())
            }
            None => Err("no microphone took it".to_string()),
        }
    }

    /// **An experiment's window, once its recordings are all back**, or once
    /// the wait for them is over: its `recorded` line, then the recordings,
    /// their buffers and all, for the experiment's save. `None` until then,
    /// and when no experiment's window is open.
    pub fn collect_window(&mut self, now_us: i64) -> Option<Recordings> {
        // Moved out, as in `pass`, and put back while it is not complete.
        let (recording, mut window) = match std::mem::replace(&mut self.stage, Stage::Idle) {
            Stage::Experiment { recording, window } => (recording, window),
            other => {
                self.stage = other;
                return None;
            }
        };
        if !self.gather(&mut window, now_us) {
            self.stage = Stage::Experiment { recording, window };
            return None;
        }
        // The sequence warns of a microphone of zeros itself, once a run:
        // the recorder's own verdict words are left out.
        report(recording, &window, false);
        let Window { back, vibration_back, .. } = window;
        Some(Recordings { microphones: back, vibration: vibration_back })
    }

    /// **Ask every microphone in `ready` and the vibration sensor** for a
    /// recording from `start_us`, `frames` long; the display stilled first.
    /// `label` names the recording in a warning. `None`, and nothing asked of
    /// the vibration sensor, when no microphone took it.
    fn ask(&mut self, ready: &[(&'static str, usize)], vibration: bool, start_us: i64, frames: u32, label: &str) -> Option<Window> {
        display::show(Shown::Quiet);
        let mut asked = Vec::new();
        for &(position, bus) in ready {
            let Some(Some(microphone)) = self.microphones.get_mut(bus) else {
                continue;
            };
            match microphone.record(start_us, frames) {
                Ok(()) => asked.push((position, bus)),
                Err(refusal) => {
                    lines::warning("microphone", &format!("the {position} microphone refused {label}: {}", refusal_words(refusal)));
                }
            }
        }
        if asked.is_empty() {
            return None;
        }
        let window_us = frames as i64 * 1_000_000 / microphone::RATE_HZ as i64;
        // The vibration sensor over the same window. A refusal now is news,
        // the sensor having stopped since it was seen streaming: said, and
        // the microphones record on alone.
        let vibration_asked = match (vibration, self.vibration.as_mut()) {
            (true, Some(handle)) => match handle.record(start_us, start_us + window_us) {
                Ok(()) => true,
                Err(refusal) => {
                    lines::warning("vibration_silent", &format!("{label} without vibration: {}", vibration_refusal_words(refusal)));
                    false
                }
            },
            _ => false,
        };
        Some(Window {
            start_us,
            frames,
            asked,
            back: Vec::new(),
            vibration_asked,
            vibration_back: None,
            give_up_us: start_us + window_us + RECORDING_PATIENCE_US,
        })
    }

    /// **Take back what the buses finished** for `window`: true once every
    /// recording asked for is back, or the wait for them is over.
    fn gather(&mut self, window: &mut Window, now_us: i64) -> bool {
        for slot in self.microphones.iter_mut() {
            let Some(microphone) = slot else {
                continue;
            };
            while let Some(recorded) = microphone.take_recorded() {
                // Its position in this window; none for one given up on in
                // an earlier window, whose buffer simply goes home.
                let mut position = None;
                for (asked_position, bus) in &window.asked {
                    if *bus == recorded.bus as usize && recorded.requested_us == window.start_us {
                        position = Some(*asked_position);
                    }
                }
                match position {
                    Some(position) => window.back.push((position, recorded)),
                    None => microphone.give_back(recorded),
                }
            }
        }
        // The vibration sensor's, once back; an older one, given up on in an
        // earlier window, goes home.
        if window.vibration_asked && window.vibration_back.is_none() {
            if let Some(handle) = self.vibration.as_mut() {
                while let Some(recorded) = handle.take_recorded() {
                    match recorded.requested_us == window.start_us {
                        true => window.vibration_back = Some(recorded),
                        false => handle.give_back(recorded),
                    }
                }
            }
        }
        let vibration_done = !window.vibration_asked || window.vibration_back.is_some();
        let all_back = window.back.len() >= window.asked.len() && vibration_done;
        all_back || now_us >= window.give_up_us
    }

    /// **`record`'s files to the card's thread.** The recordings are handed
    /// over through a channel only once the job is queued: were the card's
    /// thread gone, they would stay here and their buffers go home, never be
    /// lost.
    fn save(&mut self, id: u32, window: Window, jobs: Option<&card::Jobs>) -> Stage {
        let Window { back, vibration_back, .. } = window;
        let recordings = Recordings { microphones: back, vibration: vibration_back };
        let (hand_over, handed) = channels::channel::<Recordings>();
        let (reply, answer) = channels::channel::<Saved>();
        let sent = match jobs {
            Some(jobs) => jobs.send(move |card: &mut Card| save_files(card, id, handed, reply)),
            None => false,
        };
        if !sent {
            lines::warning("card", &format!("recording {id} not written: the card's thread is not running"));
            self.give_back(recordings);
            lines::say!("saved id={id} files=0 bytes=0");
            return Stage::Idle;
        }
        match hand_over.send(recordings) {
            Ok(()) => Stage::Saving { id, answer },
            // A send to a job that was dropped unrun hands the message back.
            Err(channels::SendError(recordings)) => {
                lines::warning("card", &format!("recording {id} not written: the card's thread stopped"));
                self.give_back(recordings);
                lines::say!("saved id={id} files=0 bytes=0");
                Stage::Idle
            }
        }
    }

    /// **Each recording's buffer back to its own bus**, and the vibration
    /// sensor's to its handle: after `record`'s save, and after an
    /// experiment's (crate::journal).
    pub fn give_back(&mut self, recordings: Recordings) {
        let Recordings { microphones, vibration } = recordings;
        for (_, recorded) in microphones {
            if let Some(Some(microphone)) = self.microphones.get_mut(recorded.bus as usize) {
                microphone.give_back(recorded);
            }
        }
        if let (Some(recorded), Some(handle)) = (vibration, self.vibration.as_mut()) {
            handle.give_back(recorded);
        }
    }

    /// **A position's level for the status line**: the A-weighted level of
    /// the last 0.5 s less its offset, `None` (`-`) for a position not kept,
    /// not running, or not hearing: "its zeros kept out of the analysis".
    pub fn level_db(&self, position: &str, microphones: &str) -> Option<f32> {
        if !keeps(microphones, position) {
            return None;
        }
        let Some(bus) = bus_of(position) else {
            return None;
        };
        let status = microphone::status(bus as u8);
        match (status.verdict, status.level_db) {
            (Some(Verdict::Live), Some(level)) => Some(level - offset_db(position)),
            _ => None,
        }
    }

    /// **A position's level for `listen`** (protocol.md, "Commands"): the
    /// energy mean of its bus's newest [`microphone::LISTEN_BLOCKS`] block
    /// levels, 2 s, less its offset, as the silences measure the room over
    /// theirs. `None` (`-`) for a position not kept, a bus not mapped, a
    /// microphone not live (`probe` says why), a bus too lately started for 2 s
    /// past its first 150 ms, or a block of zeros among the 40.
    pub fn listen_level_db(&self, position: &str, microphones: &str) -> Option<f32> {
        if !keeps(microphones, position) {
            return None;
        }
        let bus = match bus_of(position) {
            Some(bus) => bus,
            None => return None,
        };
        let status = microphone::status(bus as u8);
        // Only a live microphone is heard: one that reads zeros, one value or
        // a slot read early is not, and a stopped bus has no verdict at all.
        match status.verdict {
            Some(Verdict::Live) => {}
            _ => return None,
        }
        let levels = match microphone::newest_block_levels(&status, microphone::LISTEN_BLOCKS) {
            Some(levels) => levels,
            None => return None,
        };
        // The crate's energy mean, the one the room's floor is taken with:
        // 10·lg of the mean of the blocks' powers.
        let mean_db = match experiment::window::energy_mean_db(&levels) {
            Some(mean_db) => mean_db,
            None => return None,
        };
        Some(mean_db as f32 - offset_db(position))
    }

    /// **Once a second: frames lost on any bus** since the last look, each
    /// said in an `audio_overrun` warning; true when there were, for the
    /// lines' flag.
    pub fn overruns(&mut self) -> bool {
        let mut any = false;
        for bus in 0..3 {
            if self.microphones[bus].is_none() {
                continue;
            }
            let status = microphone::status(bus as u8);
            // A new run, or a stop: its lost frames count from 0 again.
            if status.started_us != self.run_seen[bus] {
                self.run_seen[bus] = status.started_us;
                self.lost_seen[bus] = 0;
            }
            if status.lost_frames > self.lost_seen[bus] {
                any = true;
                lines::warning(
                    "audio_overrun",
                    &format!(
                        "the {} microphone, bus {bus}: {} frames lost in the last second, {} buffers dropped by the driver since its start",
                        position_of(bus),
                        status.lost_frames - self.lost_seen[bus],
                        status.queue_overflows
                    ),
                );
            }
            self.lost_seen[bus] = status.lost_frames;
        }
        any
    }
}

/// **What a window's recordings tell the experiment's step machine**
/// (crates/experiment, `RecordingsBack`): each microphone's level, `None`
/// for one that read only zeros or one value on every sample, the two
/// verdicts protocol.md's `microphone_silent` names, so that the sequence
/// leaves it out; and the vibration sensor's summary when it recorded two
/// samples or more.
pub fn recordings_back(recordings: &Recordings) -> RecordingsBack {
    let mut sound = Vec::new();
    for (word, recorded) in &recordings.microphones {
        let Some(position) = Position::from_word(word) else {
            continue;
        };
        let level_db = match recorded.verdict {
            Verdict::Zeros { .. } | Verdict::Stuck(_) => None,
            Verdict::Live | Verdict::EarlyRead | Verdict::LateRead => recorded.level_db,
        };
        sound.push(SoundLevel { position, level_db, dropped_frames: recorded.dropped_frames });
    }
    let vibration = match &recordings.vibration {
        Some(recorded) => vibration_summary(recorded),
        None => None,
    };
    RecordingsBack { sound, vibration }
}

/// **A vibration recording's summary** (protocol.md, "Analysis", Vibration):
/// each axis's RMS less its mean in mg, from the sums the tower's thread kept
/// as it appended the samples; the measured rate; the samples lost. `None`
/// under two samples, or without a measured rate.
fn vibration_summary(recorded: &tower::Recorded) -> Option<VibrationSummary> {
    let rate_hz = match recorded.rate_hz {
        Some(rate_hz) => rate_hz,
        None => return None,
    };
    let samples = recorded.frames as u64;
    let mut axes_mg = [0.0f64; 3];
    for (axis, value_mg) in axes_mg.iter_mut().enumerate() {
        match tower::rms_less_mean(samples, recorded.sums[axis], recorded.square_sums[axis]) {
            Some(counts) => *value_mg = counts * 1000.0 / qmi8658::COUNTS_PER_G as f64,
            None => return None,
        }
    }
    // `try_from` answers an error for a count past `u32`, which no window
    // reaches; the largest is kept then.
    let lost = match u32::try_from(recorded.lost) {
        Ok(lost) => lost,
        Err(_) => u32::MAX,
    };
    Some(VibrationSummary { x_mg: axes_mg[0], y_mg: axes_mg[1], z_mg: axes_mg[2], rate_hz, lost })
}

/// **Whether a position's microphone reads only zeros**, or one value on
/// every sample, by its bus's latest whole second: the two verdicts a
/// recording's `microphone_silent` warning names ([`report`]), for
/// `experiment check`'s warning of the same name. A bus that is not running,
/// or not judged yet, is not called silent: `probe` and the `microphone`
/// warning speak of it.
pub fn silent(position: &str) -> bool {
    let Some(bus) = bus_of(position) else {
        return false;
    };
    match microphone::status(bus as u8).verdict {
        Some(Verdict::Zeros { .. }) | Some(Verdict::Stuck(_)) => true,
        Some(Verdict::Live) | Some(Verdict::EarlyRead) | Some(Verdict::LateRead) | None => false,
    }
}

/// **Whether one of [`PARTS`] can be probed now**: its bus has run a whole
/// second past its start-up, which gives it a verdict. A stopped bus has
/// none ([`microphone::want`]).
pub fn judged(part: &str) -> bool {
    let position = match part.strip_prefix("microphone_") {
        Some(position) => position,
        None => part,
    };
    match bus_of(position) {
        Some(bus) => microphone::status(bus as u8).verdict.is_some(),
        None => true,
    }
}

/// **The probe of one of [`PARTS`]**: its bus's self-test.
pub fn probe(part: &str) -> Option<String> {
    let position = match part.strip_prefix("microphone_") {
        Some(position) => position,
        None => part,
    };
    match bus_of(position) {
        Some(bus) => microphone::probe(bus as u8),
        None => Some(format!("no bus for {position}")),
    }
}

/// **The `recorded` line for a window**, and the warnings its recordings call
/// for: a microphone that never handed its recording back, and, when
/// `verdicts` asks for them, a microphone that read only zeros or one value.
fn report(id: u32, window: &Window, verdicts: bool) {
    // The window from the latest bus's first frame (protocol.md), to the
    // latest end; the frames lost in all of them.
    let mut start_us: Option<i64> = None;
    let mut end_us: Option<i64> = None;
    let mut dropped: u32 = 0;
    for (_, recorded) in &window.back {
        start_us = match start_us {
            Some(latest) if latest >= recorded.first_frame_us => Some(latest),
            _ => Some(recorded.first_frame_us),
        };
        end_us = match end_us {
            Some(latest) if latest >= recorded.end_us => Some(latest),
            _ => Some(recorded.end_us),
        };
        dropped += recorded.dropped_frames;
    }
    lines::say!("recorded id={id} start_us={} end_us={} frames={} dropped={dropped}", Maybe(start_us), Maybe(end_us), window.frames);
    for (position, bus) in &window.asked {
        let came_back = window.back.iter().any(|(back_position, _)| back_position == position);
        if !came_back {
            lines::warning("audio_overrun", &format!("recording {id} on the {position} microphone never ended: bus {bus} has stopped"));
        }
    }
    if !verdicts {
        return;
    }
    for (position, recorded) in &window.back {
        match recorded.verdict {
            Verdict::Zeros { .. } => lines::warning(
                "microphone_silent",
                &format!("the {position} microphone read only zeros through recording {id}: unplugged, or its lead broken"),
            ),
            Verdict::Stuck(value) => lines::warning(
                "microphone_silent",
                &format!("the {position} microphone read {value} on every sample of recording {id}: its SD line held"),
            ),
            Verdict::Live | Verdict::EarlyRead | Verdict::LateRead => {}
        }
    }
}

/// The vibration sensor's refusal in words, for a warning.
fn vibration_refusal_words(refusal: tower::Refusal) -> &'static str {
    match refusal {
        tower::Refusal::Busy => "its last recording is not back",
        tower::Refusal::NoMemory => "no PSRAM",
        tower::Refusal::NotRunning => "the sensor stopped streaming",
        tower::Refusal::BadLength => "a window it cannot hold",
    }
}

/// A refusal in words, for a warning.
fn refusal_words(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::Busy => "its last recording is not back",
        Refusal::NoMemory => "no PSRAM",
        Refusal::BadLength => "too long for its buffer",
        Refusal::NotRunning => "its thread has stopped",
    }
}

/// **On the card's thread: whether any of the files is there already.**
fn look_for(card: &mut Card, names: &[String]) -> Result<(), Refused> {
    if !card.mounted() {
        return Err(("no_card", "no card mounted".to_string()));
    }
    for name in names {
        if Path::new(&card::path(name)).exists() {
            return Err(("exists", format!("{name} is on the card already")));
        }
    }
    Ok(())
}

/// **On the card's thread: `record`'s files written**, each in one write
/// from its buffer, header and samples, then handed back with the count.
fn save_files(card: &mut Card, id: u32, handed: Receiver<Recordings>, reply: channels::Sender<Saved>) {
    // Sent right after the job was queued: here at once, or never.
    let Ok(recordings) = handed.recv() else {
        return;
    };
    let mut saved = Saved { files: 0, bytes: 0, failure: None, recordings: Recordings { microphones: Vec::new(), vibration: None } };
    let folder = match card.mounted() {
        // manual/ at the first `record`, its cluster cleared from PSRAM (drivers/fatfs_scratch.rs).
        true => fatfs_scratch::create_dir_all(card::path("manual")).map_err(|error| format!("manual/ not made: {error}")),
        false => Err("no card mounted".to_string()),
    };
    if let Err(failure) = folder {
        saved.failure = Some(failure);
    }
    let Recordings { microphones, vibration } = recordings;
    for (position, recorded) in microphones {
        if saved.failure.is_none() {
            let name = file_name(id, position);
            match write_file(&card::path(&name), recorded.wav()) {
                Ok(()) => {
                    saved.files += 1;
                    saved.bytes += recorded.wav().len() as u64;
                }
                Err(error) => saved.failure = Some(format!("{name} not written: {error}")),
            }
        }
        saved.recordings.microphones.push((position, recorded));
    }
    // The vibration sensor's file, when it recorded any sample.
    if let Some(recorded) = &vibration {
        if saved.failure.is_none() && recorded.frames > 0 {
            let name = vibration_file_name(id);
            match write_file(&card::path(&name), recorded.wav()) {
                Ok(()) => {
                    saved.files += 1;
                    saved.bytes += recorded.wav().len() as u64;
                }
                Err(error) => saved.failure = Some(format!("{name} not written: {error}")),
            }
        }
    }
    // Back with the others, written or not, for its buffer to go home.
    saved.recordings.vibration = vibration;
    // The main loop may have stopped listening: nothing to do then.
    let _ = reply.send(saved);
}

/// One file: made, written whole, synced, closed (when `file` is dropped at
/// the end of the closure). FatFs's own blocks in PSRAM throughout
/// (drivers/fatfs_scratch.rs, `writing`): manual/ gathers every `record`'s
/// files, and the one whose name fills its cluster has FatFs clear the next
/// from a 32 KB buffer of its own, only ever written to the card.
fn write_file(path: &str, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write as _;
    fatfs_scratch::writing(|| {
        let mut file = std::fs::File::create(path)?;
        file.write_all(bytes)?;
        file.sync_all()
    })
}
