//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The microphones as the console uses them** (doc/protocol.md, "Audio" and
//! "Console and scripting"): `record`, from the command to its `recorded` and
//! `saved` lines; the status line's levels; the `audio_overrun` and
//! `microphone_silent` warnings; the probe's three parts.
//!
//! The buses run by themselves ([`crate::drivers::microphone`]). This keeps
//! their handles and takes a `record` through its four stages, one at a time:
//!
//! 1. **checking**: the card's thread looks for the files (`exists`); the
//!    main loop never touches the card itself ([`crate::drivers::card`]);
//! 2. **recording**: on that answer, `ok record`, the display held still,
//!    and each kept microphone's recording asked for, 50 ms ahead;
//! 3. **saving**: once every recording is back, `recorded`, and the files
//!    written by a second job on the card's thread, so that no card write
//!    falls inside a recording (protocol.md, "Audio");
//! 4. once they are written, `saved`, and each buffer home to its bus.
//!
//! `record` answers `busy` until then.
//!
//! **The vibration sensor records beside them** ([`crate::tower`]), over the
//! same window, into `manual/<id>_vibration.wav`, when it streams: its
//! handle lends its buffer as a microphone's does, and its file is written
//! in the same save, `saved files=4`. When it does not stream, the
//! microphones record alone, `saved files=3`, with no word more: the tower's
//! thread has said its `vibration_silent` once already.
//!
//! **Assumed from config.json**, which `crate::config` does not offer yet:
//! [`bus_of`] answers protocol.md's default `microphone_buses` and
//! [`offset_db`] 0 for every position, each marked `ASSUMPTION` below.

use std::path::Path;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use crate::display::{self, Shown};
use crate::drivers::card::{self, Card};
use crate::drivers::microphone::{self, Microphone, Recorded, Refusal, Verdict};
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

/// **The I2S bus of each position**: config.json's `microphone_buses`,
/// `{"top": 1, "plane": 0, "bottom": 2}` by default (protocol.md).
// ASSUMPTION: from config.json once crate::config reads `microphone_buses`.
pub fn bus_of(position: &str) -> Option<usize> {
    match position {
        "top" => Some(1),
        "plane" => Some(0),
        "bottom" => Some(2),
        _ => None,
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
/// (protocol.md, the Sound row): 0 until the swap test has been done.
// ASSUMPTION: from config.json's `calibration` once crate::config reads it.
pub fn offset_db(_position: &str) -> f32 {
    0.0
}

/// Whether the `microphones` parameter keeps a position.
fn keeps(microphones: &str, position: &str) -> bool {
    microphones.split(',').any(|word| word == position)
}

/// A recording's file, relative to the card's root.
fn file_name(id: u32, position: &str) -> String {
    format!("manual/{id}_{position}.wav")
}

/// The vibration sensor's file, beside the microphones'.
fn vibration_file_name(id: u32) -> String {
    file_name(id, "vibration")
}

/// A recording's buffers, handed to the card's thread and back: each
/// microphone's with its position, and the vibration sensor's, if it
/// recorded. A `type` gives the pair a name, nothing more.
type Recordings = (Vec<(&'static str, Recorded)>, Option<tower::Recorded>);

/// An error's code and words, as `record` answers them.
type Refused = (&'static str, String);

/// Where a `record` is.
enum Stage {
    Idle,
    /// The card's thread is looking for the files.
    Checking {
        id: u32,
        frames: u32,
        ready: Vec<(&'static str, usize)>,
        /// Whether the vibration sensor records too.
        vibration: bool,
        answer: Receiver<Result<(), Refused>>,
        asked_us: i64,
    },
    Recording(Job),
    /// The card's thread is writing the files.
    Saving { id: u32, answer: Receiver<Saved> },
}

/// A recording under way: its microphones, and those handed back so far.
struct Job {
    id: u32,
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

/// What the save job hands back: what it wrote, the first failure, and the
/// recordings, whose buffers go home to their microphones.
struct Saved {
    files: u32,
    bytes: u64,
    failure: Option<String>,
    recordings: Vec<(&'static str, Recorded)>,
    vibration: Option<tower::Recorded>,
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
}

impl Recorder {
    pub fn new(microphones: [Option<Microphone>; 3], vibration: Option<Vibration>) -> Recorder {
        Recorder { microphones, vibration, stage: Stage::Idle, lost_seen: [0; 3] }
    }

    /// **A recording runs**: the screen must not change (protocol.md,
    /// "The screen").
    pub fn recording(&self) -> bool {
        matches!(self.stage, Stage::Recording(_))
    }

    /// Nothing under way: no files being looked for, recorded or written.
    pub fn idle(&self) -> bool {
        matches!(self.stage, Stage::Idle)
    }

    /// The card must stay quiet: its files are being looked for, or the
    /// recording runs (its own save, after, is a card job of its own).
    pub fn holds_card(&self) -> bool {
        matches!(self.stage, Stage::Checking { .. } | Stage::Recording(_))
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
        // main's `i2c` warning, said so once.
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
        let (reply, answer) = mpsc::channel();
        let sent = jobs.send(move |card: &mut Card| {
            let _ = reply.send(look_for(card, &names));
        });
        if !sent {
            return Err(("no_card", "the card's thread is not running".to_string()));
        }
        self.stage = Stage::Checking { id, frames, ready, vibration, answer, asked_us: now_us };
        Ok(())
    }

    /// **Once a main-loop pass**: the stage's next step, if its moment has
    /// come.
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
            Stage::Recording(job) => self.collect(job, now_us, jobs),
            Stage::Saving { id, answer } => match answer.try_recv() {
                Ok(saved) => {
                    lines::say!("saved id={id} files={} bytes={}", saved.files, saved.bytes);
                    if let Some(failure) = &saved.failure {
                        lines::warning("card", &format!("recording {id}: {failure}"));
                    }
                    self.give_back((saved.recordings, saved.vibration));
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

    /// The files are free to write: `ok record`, the display held still, and
    /// each microphone's recording asked for.
    fn begin(&mut self, id: u32, frames: u32, ready: Vec<(&'static str, usize)>, vibration: bool, now_us: i64) -> Stage {
        let start_us = now_us + LEAD_US;
        display::show(Shown::Quiet);
        let mut asked = Vec::new();
        for (position, bus) in ready {
            let Some(Some(microphone)) = self.microphones.get_mut(bus) else {
                continue;
            };
            match microphone.record(start_us, frames) {
                Ok(()) => asked.push((position, bus)),
                Err(refusal) => {
                    lines::warning("microphone", &format!("the {position} microphone refused recording {id}: {}", refusal_words(refusal)));
                }
            }
        }
        if asked.is_empty() {
            lines::error("record", "busy", "no microphone took the recording");
            return Stage::Idle;
        }
        lines::ok("record", &format!("id={id}"));
        let window_us = frames as i64 * 1_000_000 / microphone::RATE_HZ as i64;
        // The vibration sensor over the same window, when it was streaming
        // as `record` was asked. A refusal now is news, the sensor having
        // stopped since: said, and the microphones record on alone.
        let vibration_asked = match (vibration, self.vibration.as_mut()) {
            (true, Some(handle)) => match handle.record(start_us, start_us + window_us) {
                Ok(()) => true,
                Err(refusal) => {
                    lines::warning("vibration_silent", &format!("recording {id} without vibration: {}", vibration_refusal_words(refusal)));
                    false
                }
            },
            _ => false,
        };
        Stage::Recording(Job {
            id,
            start_us,
            frames,
            asked,
            back: Vec::new(),
            vibration_asked,
            vibration_back: None,
            give_up_us: start_us + window_us + RECORDING_PATIENCE_US,
        })
    }

    /// Take back what the buses finished; once all are back, or the wait is
    /// over, the `recorded` line and the save.
    fn collect(&mut self, mut job: Job, now_us: i64, jobs: Option<&card::Jobs>) -> Stage {
        for slot in self.microphones.iter_mut() {
            let Some(microphone) = slot else {
                continue;
            };
            while let Some(recorded) = microphone.take_recorded() {
                // Its position in this job; none for one given up on in an
                // earlier job, whose buffer simply goes home.
                let mut position = None;
                for (asked_position, bus) in &job.asked {
                    if *bus == recorded.bus as usize && recorded.requested_us == job.start_us {
                        position = Some(*asked_position);
                    }
                }
                match position {
                    Some(position) => job.back.push((position, recorded)),
                    None => microphone.give_back(recorded),
                }
            }
        }
        // The vibration sensor's, once back; an older one, given up on in an
        // earlier job, goes home.
        if job.vibration_asked && job.vibration_back.is_none() {
            if let Some(handle) = self.vibration.as_mut() {
                while let Some(recorded) = handle.take_recorded() {
                    match recorded.requested_us == job.start_us {
                        true => job.vibration_back = Some(recorded),
                        false => handle.give_back(recorded),
                    }
                }
            }
        }
        let vibration_done = !job.vibration_asked || job.vibration_back.is_some();
        if (job.back.len() < job.asked.len() || !vibration_done) && now_us < job.give_up_us {
            return Stage::Recording(job);
        }
        report(&job);
        self.save(job, jobs)
    }

    /// **The files to the card's thread.** The recordings are handed over
    /// through a channel only once the job is queued: were the card's thread
    /// gone, they would stay here and their buffers go home, never be lost.
    fn save(&mut self, job: Job, jobs: Option<&card::Jobs>) -> Stage {
        let Job { id, back, vibration_back, .. } = job;
        let back: Recordings = (back, vibration_back);
        let (hand_over, handed) = mpsc::channel::<Recordings>();
        let (reply, answer) = mpsc::channel::<Saved>();
        let sent = match jobs {
            Some(jobs) => jobs.send(move |card: &mut Card| save_files(card, id, handed, reply)),
            None => false,
        };
        if !sent {
            lines::warning("card", &format!("recording {id} not written: the card's thread is not running"));
            self.give_back(back);
            lines::say!("saved id={id} files=0 bytes=0");
            return Stage::Idle;
        }
        match hand_over.send(back) {
            Ok(()) => Stage::Saving { id, answer },
            // A send to a job that was dropped unrun hands the message back.
            Err(mpsc::SendError(back)) => {
                lines::warning("card", &format!("recording {id} not written: the card's thread stopped"));
                self.give_back(back);
                lines::say!("saved id={id} files=0 bytes=0");
                Stage::Idle
            }
        }
    }

    /// Each recording's buffer back to its own bus, and the vibration
    /// sensor's to its handle.
    fn give_back(&mut self, recordings: Recordings) {
        let (microphones, vibration) = recordings;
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
        Some(Verdict::Live) | Some(Verdict::OneSigned) | None => false,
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

/// The `recorded` line for a job, and the warnings its recordings call for.
fn report(job: &Job) {
    // The window from the latest bus's first frame (protocol.md), to the
    // latest end; the frames lost in all of them.
    let mut start_us: Option<i64> = None;
    let mut end_us: Option<i64> = None;
    let mut dropped: u32 = 0;
    for (_, recorded) in &job.back {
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
    lines::say!(
        "recorded id={} start_us={} end_us={} frames={} dropped={dropped}",
        job.id,
        Maybe(start_us),
        Maybe(end_us),
        job.frames
    );
    for (position, bus) in &job.asked {
        let came_back = job.back.iter().any(|(back_position, _)| back_position == position);
        if !came_back {
            lines::warning("audio_overrun", &format!("recording {} on the {position} microphone never ended: bus {bus} has stopped", job.id));
        }
    }
    for (position, recorded) in &job.back {
        match recorded.verdict {
            Verdict::Zeros { .. } => lines::warning(
                "microphone_silent",
                &format!("the {position} microphone read only zeros through recording {}: unplugged, or its lead broken", job.id),
            ),
            Verdict::Stuck(value) => lines::warning(
                "microphone_silent",
                &format!("the {position} microphone read {value} on every sample of recording {}: its SD line held", job.id),
            ),
            Verdict::Live | Verdict::OneSigned => {}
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

/// **On the card's thread: a recording's files written**, each in one write
/// from its buffer, header and samples, then handed back with the count.
fn save_files(card: &mut Card, id: u32, handed: Receiver<Recordings>, reply: mpsc::Sender<Saved>) {
    // Sent right after the job was queued: here at once, or never.
    let Ok((recordings, vibration)) = handed.recv() else {
        return;
    };
    let mut saved = Saved { files: 0, bytes: 0, failure: None, recordings: Vec::new(), vibration: None };
    let folder = match card.mounted() {
        true => std::fs::create_dir_all(card::path("manual")).map_err(|error| format!("manual/ not made: {error}")),
        false => Err("no card mounted".to_string()),
    };
    if let Err(failure) = folder {
        saved.failure = Some(failure);
    }
    for (position, recorded) in recordings {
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
        saved.recordings.push((position, recorded));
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
    saved.vibration = vibration;
    // The main loop may have stopped listening: nothing to do then.
    let _ = reply.send(saved);
}

/// One file: made, written whole, synced, closed (when `file` is dropped at
/// the end of the function).
fn write_file(path: &str, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write as _;
    let mut file = std::fs::File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}
