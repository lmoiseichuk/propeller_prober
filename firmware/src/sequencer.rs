//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The experiment on the board** (doc/protocol.md, "An experiment", "Commands", the
//! `experiment` rows, and "Points"): its setup -- `experiment new`, `set`, `draft`, `check`,
//! `list` -- and its run -- `experiment start` and `experiment state` -- on the rules of the
//! experiment crate (crates/experiment). The crate holds every rule -- the fields and their
//! ranges (its `draft`), the findings, the plan and the setup page's limits (its `check`), the
//! run's step machine (its `sequence`), the rows, the names and the files (its `record`, `files`
//! and `json`) -- and this module writes none of them again: it keeps the draft and the run,
//! hands the crate the board's facts, and carries out what the crate orders with calls the
//! firmware has. The experiment's folder is the journal's (crate::journal).
//!
//! **Why "sequencer"**: a crate and a module of one name hide each other from the crate's root,
//! so with the crate called `experiment`, this module may not be `experiment.rs`.
//!
//! **One draft, the board's**: `experiment new` makes it, `experiment set` changes it, all or
//! none, and every client sees the same one, so that a page reloaded mid-setup, or a second
//! browser, reads it back with `experiment draft`. It is kept in RAM: a restart forgets it.
//!
//! **The card is its own thread's** (drivers/card.rs), and the main loop never waits on it:
//! `experiment list` is a card job that prints its own lines there, to the client that asked, as
//! `file list` does; `set ... copy_points=yes` asks the card's thread for the base's numbers, and
//! `experiment start` for the experiment's folder, each answered on a channel that a later pass
//! reads ([`Sequencer::pass`]), and only then is the command answered.
//!
//! **An error names its sub-command** (the pages' contract), as the `ok` line does: `error
//! experiment check code=no_draft text=...`. Replies carry no request's id, so the word after
//! `experiment` tells a page which of its requests failed.
//!
//! ## Start, and the run as far as this firmware takes it: the silence
//!
//! **`experiment start`** checks the draft again, as `experiment check` does, and prints the same
//! `check` lines; refused, it answers the first refusal (`no_clock`, `no_card`, `card_full`, else
//! `refused`); a refusal of the board's own -- the ESC armed, a recording or a download holding
//! the card -- comes first. Then the card is held against downloads (web.rs), the folder's rows
//! are taken from that moment (the journal: the command itself is events.csv's first row), and a
//! card job writes the running marker, then the folder, README.txt, config.json and the CSV files'
//! headers; once it answers, `ok experiment start id=<id>`, or the job's error.
//!
//! **The run is the crate's step machine** ([`Sequence`]), passed once a main-loop pass with what
//! the board saw ([`Observed`]): the telemetry record that closed, the window's recordings when
//! they come back, whether the card is idle and the recording page on the glass. Its orders are
//! carried out one by one: a page on the screen, a window opened on the recorder, a points.csv
//! row, a save, config.json, an event, a warning.
//!
//! **This firmware runs an experiment's silence only, then ends it**, a dry run or not: the
//! silence is recorded, its files and its row written, and where the step machine then orders the
//! first sweep's arming, the experiment ends instead -- `event kind=ended`, config.json `ended`,
//! the marker removed last, the card given back. **Nothing here arms the ESC or commands the
//! motor**: there is no call into motor.rs in this module at all, and every order to the motor
//! (`Arm`, `Speed`, `Stop`, `Disarm`) is left undone, the first three ending the run. A client's
//! `stop` stops the motor as ever, which the silence never armed, and the silence runs on to its
//! end: the waiting after a stop comes with the sweeps.
//!
//! **The experiment's state** -- `idle`, `running`, `ended`, `interrupted` after a boot that
//! recovered it, and the crate's `done` and `waiting`, which this firmware never reaches -- is
//! read by `experiment state`, the `experiment` and `experiment_state` readings and the status
//! line, all from here. `file delete` asks [`Sequencer::delete_refused`] whether a path is the
//! running experiment's.

use std::fs;
use std::io;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;

use experiment::check::{self, Board, Conditions};
use experiment::json::{self, ExperimentMembers, Json, Sensors, Supply};
use experiment::sequence::{self, Begin, Sequence};
use experiment::{
    draft, files, Clock, ConfigState, EventKind, ExperimentState, Kind, Microphone, MotorSeen, MotorState, Observed, Order, Page,
    PointNumbers, Position, Progress, RecordingsBack, RoomRead, RunParameters, Save, Setup, Telemetry, Window,
};

use crate::config::{self, Config};
use crate::display::{self, RecordingShown, Shown};
use crate::drivers::card::{self, Card};
use crate::drivers::microphone;
use crate::drivers::{qmi8658, sdp810};
use crate::journal::{self, Device, Folder, Journal, Saved};
use crate::lines::{self, Maybe};
use crate::parameters::Parameters;
use crate::readings::{self, Room};
use crate::recorder::{self, Recorder, Recordings};
use crate::tower;
use crate::web::{self, Recipients};

/// **The sub-commands and their arguments**, for `help` and a `syntax` error.
pub const USAGE: &str = "new kind=propeller|baseline | set <field>=<value> ... | draft | check | list | start | state";

/// What the error says when there is no draft yet.
const NO_DRAFT: &str = "no draft: experiment new kind=propeller|baseline makes one";

/// **The sub-commands protocol.md has that come with the sweeps**: answered `unknown_command`, as
/// a command this firmware does not have is.
const LATER: [&str; 4] = ["points", "retry", "end", "note"];

/// **How long a `set ... copy_points=yes` waits for the card's thread** to read the base: past
/// this, something long runs there (a `card test`, a large `file delete`), and the set is
/// refused `busy`, the draft as it was.
const BASE_PATIENCE_US: i64 = 10_000_000;

/// **What `copy_points=yes` brings into the draft** (the crate's `draft::copy_points`): the base's
/// five numbers and `points_from`, the base they came from. The `set`'s reply names them.
const COPIED: [&str; 6] = ["start_rpm", "top_rpm", "step_up_rpm", "step_down_rpm", "down_offset_rpm", "points_from"];

/// **How long `experiment start` waits for the card's thread to take its folder's job**: past
/// this, something long runs there, and Start is refused `busy` -- but only while the job has not
/// begun, which a gate between the two threads settles (crate::journal, `GATE_WAITING`): a job
/// already making the folder is waited for, so that a folder never stands on the card for a Start
/// that was refused.
const START_PATIENCE_US: i64 = 10_000_000;

/// **The end's words**: `event kind=ended`'s text and `experiment state`'s, a dry run or not.
const SILENCE_ONLY: &str = "ended after its silence: this firmware runs an experiment's silence only, the ESC never armed; \
                            the sweeps come with a later firmware";

/// **What `event kind=start` adds** to the crate's words, which name the sweeps the setup plans.
const START_NOTE: &str = "; this firmware runs its silence only, then ends it";

/// **README.txt's paragraph on this firmware's reach**, after its title, each line within its
/// 100 columns.
const README_SILENCE_ONLY: &str = "This firmware runs an experiment's silence only, then ends it: config.json's state is ended,\n\
the ESC was never armed and the motor never driven, a dry run or not. points.csv holds the\n\
silence's row alone and audio/ its recordings; the sweeps, their rows and their files come with a\n\
later firmware.\n\n";

/// An error's code and its words, as `error experiment <sub> code= text=` prints them.
type Refused = (&'static str, String);

/// **What the `experiment` commands read of the Stand**, lent by console.rs for one command. The
/// Stand's fields are console.rs's own; this names the few the experiment needs. What else the
/// check needs -- the supply, the room's air, the microphones, the tower's sensors -- their
/// threads publish for any reader (readings.rs, recorder.rs, tower.rs), and [`board`] reads it
/// there.
///
/// `<'a>` is a *lifetime*: the references inside live as long as the borrow of the Stand they
/// were taken from, and the compiler holds every use of a `Context` to that.
pub struct Context<'a> {
    /// The parameters in use: a new draft's dwell, and the check's.
    pub parameters: &'a Parameters,
    /// The device's config.json as read at boot: the motor's lowest steady speed, the stand's
    /// modes; and the device's keys an experiment's config.json begins with.
    pub config: &'a Config,
    /// The card as its thread last published it, and the way to that thread.
    pub card: card::Status,
    pub card_jobs: Option<&'a card::Jobs>,
    /// Why the card may take no new work now, if it may not: a recording, a zero or an average
    /// holds it, the boot's mount has not ended, or a restart waits (console.rs, `card_busy`).
    pub card_busy: Option<&'static str>,
    /// Whether the mounted card's config.json has been read since its mount: Start copies it.
    pub config_settled: bool,
    /// The wall clock, once a `time` line has set it: Unix milliseconds at boot, and the minutes
    /// east of UTC; and the same `time` line as config.json's `clock` dates it.
    pub wall: Option<(i64, i32)>,
    pub clock: Option<Clock>,
    /// The supply's setting, matched at rest.
    pub supply_setting_v: Option<u32>,
    /// The propeller as the cell weighs it.
    pub weighed_mass_g: Option<f32>,
    /// Whether the ESC is armed: the silence needs it unarmed.
    pub armed: bool,
    /// Whether the recorder is idle: no `record` under way, none of its files being written,
    /// and every recording buffer home, which the silence's window waits for.
    pub recorder_idle: bool,
    /// Who sent the command, `usb` or `browser3`, and its line as it came: events.csv's first row.
    pub asker: String,
    pub line: &'a str,
}

/// **What a pass of the run reads and drives**, lent by console.rs for one pass: the recorder,
/// which opens and collects the run's windows; the card's thread; and what the board sees now.
pub struct Live<'a> {
    pub recorder: &'a mut Recorder,
    pub card_jobs: Option<&'a card::Jobs>,
    /// The motor's state, for the step machine; this module never changes it.
    pub motor_state: MotorState,
    /// The supply over the last second, in mV: config.json's at the end.
    pub supply_mv: Option<f32>,
    /// The room's air as last read, with its count of reads.
    pub room: Room,
    /// The supply's setting, for the recording page's band above 9 V.
    pub setting_v: Option<u32>,
}

/// **The experiment as the board holds it**: the draft, a `set` waiting for its base's numbers,
/// a Start waiting for its folder, the run, and the last experiment once it is over.
pub struct Sequencer {
    /// The setup being drafted, the board's one copy; `None` before `experiment new`.
    draft: Option<Setup>,
    /// A `set ... copy_points=yes` waiting for the card's thread to read the base.
    base_read: Option<BaseRead>,
    /// `experiment start`, waiting for its folder.
    starting: Option<Starting>,
    /// The experiment running, from its `ok` to its files closed.
    run: Option<Run>,
    /// The last experiment, once over: ended, or interrupted as the boot found it.
    last: Option<Last>,
    /// The experiment's folder on the card.
    journal: Journal,
    /// The telemetry record that closed in this pass, for the run's next pass.
    record: Option<Telemetry>,
}

/// **A `set` with `copy_points=yes`, waiting for the base's numbers.** All or none: the draft the
/// set would leave is held here, and takes the draft's place only once the numbers have come.
/// Meanwhile `new` and `set` answer `busy`, so nothing else can change the draft under it.
struct BaseRead {
    /// The draft as the set's fields leave it, before the base's numbers.
    draft: Setup,
    /// The base's id, from the draft: whose config.json the numbers come from.
    base_id: String,
    /// The fields the set named, each with the text it was given, in order: for the reply.
    named: Vec<(String, String)>,
    /// The card's thread's answer: the base's five numbers, or why not.
    numbers: Receiver<Result<PointNumbers, Refused>>,
    /// Who asked: the reply goes to that client alone, from a pass.
    reply_to: Recipients,
    asked_us: i64,
}

/// **What an experiment's config.json says that the step machine does not hold**, fixed at Start:
/// the clock that dates it, its start, the room's temperature and the supply then, the
/// propeller's strength limit, the speed cap, the sensors found.
#[derive(Clone)]
struct Facts {
    clock: Clock,
    started_us: i64,
    room_temperature_c: Option<f32>,
    supply_setting_v: Option<u32>,
    start_mv: Option<u32>,
    strength_limit_rpm: Option<f32>,
    speed_cap_rpm: f32,
    sensors: Sensors,
}

/// **`experiment start`, waiting for its folder**: the run it will be, and who asked.
struct Starting {
    sequence: Sequence,
    facts: Facts,
    reply_to: Recipients,
    answer: Receiver<Result<(), journal::Refused>>,
    /// The folder job's gate (crate::journal, `GATE_WAITING`).
    gate: Arc<AtomicU8>,
    asked_us: i64,
}

/// **An experiment running**, from its `ok` to its files closed.
struct Run {
    sequence: Sequence,
    facts: Facts,
    /// The open window's number, for its `recorded` and `saved` lines.
    recording: Option<u32>,
    /// The window's recordings, collected from the recorder and held until their save.
    collected: Option<Recordings>,
    /// A window the recorder could not open, and its end: its recordings come back empty then,
    /// so that the step machine closes it.
    refused_until_us: Option<i64>,
    /// A save on the card: its recording's number, and the channel its recordings come home on.
    saving: Option<(u32, Receiver<Saved>)>,
    /// The recording page on the screen: the number display.rs gave it, and the page.
    page: Option<(u32, RecordingShown)>,
    /// The room's reads seen, to tell a new one.
    room_reads: u32,
    /// The words of `event kind=ended` when the step machine ended the run itself.
    end_words: Option<String>,
    /// Whether the step machine ordered the marker removed already.
    marker_removed: bool,
    /// Once the run has ended: its files are being closed.
    ended: Option<Ended>,
}

/// **A run that has ended**, its last files being written: its state in config.json, its words,
/// when it ended and the supply then, and whether the marker is removed.
struct Ended {
    state: ConfigState,
    text: String,
    at_us: i64,
    end_mv: Option<u32>,
    marker_removed: bool,
}

/// **The last experiment, once over**: what `experiment state` and the readings say of it.
struct Last {
    id: String,
    kind: Option<Kind>,
    name: Option<String>,
    state: ConfigState,
    text: String,
}

impl Sequencer {
    /// No draft, nothing running: the board after a start. The journal's PSRAM is taken now.
    pub fn new() -> Sequencer {
        Sequencer { draft: None, base_read: None, starting: None, run: None, last: None, journal: Journal::new(), record: None }
    }

    /// **`experiment <sub> [arguments]`**: each sub-command to its handler.
    pub fn command(&mut self, rest: &str, context: &Context) {
        // The sub-command, then its arguments: `split_once` cuts at the first space.
        let (sub, arguments) = match rest.trim().split_once(' ') {
            Some((sub, arguments)) => (sub, arguments.trim()),
            None => (rest.trim(), ""),
        };
        // A `match` arm with a guard: taken only when the `if` after the pattern holds. An
        // experiment that runs owns the draft and the card: these wait for its end.
        match sub {
            "new" | "set" | "list" | "start" if self.running() => {
                refuse(sub, "experiment_running", "an experiment runs: this waits for its end");
            }
            "new" => self.new_draft(arguments, context),
            "set" => self.set(arguments, context),
            "draft" => self.show_draft(),
            "check" => self.check(context),
            "list" => list(context),
            "start" => self.start(context),
            "state" => self.show_state(),
            _ if LATER.contains(&sub) => refuse(sub, "unknown_command", "not in this firmware yet: it comes with the experiment's sweeps"),
            // No sub-command this firmware or protocol.md knows: the word is not repeated, as it
            // may be anything, a `key=value` included.
            _ => lines::error("experiment", "syntax", &format!("experiment {USAGE}")),
        }
    }

    /// **Once a pass**: a waiting `set` answered once the card's thread has read its base; Start
    /// answered once its folder is made; the run moved on one step; the journal's rows written
    /// when they may be.
    pub fn pass(&mut self, now_us: i64, live: &mut Live) {
        self.answer_base_read(now_us);
        self.answer_start(now_us, live);
        let record = self.record.take();
        // `as_mut` lends the run inside the `Option` mutably; the journal is another field, which
        // Rust lets be lent beside it.
        let closed = match self.run.as_mut() {
            Some(run) => run.pass(now_us, record, live, &mut self.journal),
            None => None,
        };
        if let Some(last) = closed {
            self.run = None;
            self.last = Some(last);
        }
        // Quiet while a window is open or about to open, and while an ended run writes its last
        // rows itself: the journal's own timer writes nothing then.
        let quiet = match &self.run {
            Some(run) => run.ended.is_some() || run.sequence.quiet(),
            None => true,
        };
        self.journal.pass(now_us, quiet, live.card_jobs);
    }

    /// **A telemetry record, every period**, shown or not: telemetry.csv's row while a folder is
    /// open, and the run's next pass's.
    pub fn telemetry(&mut self, record: Telemetry) {
        self.journal.telemetry(&record);
        self.record = Some(record);
    }

    /// **An experiment the boot's recovery found interrupted**: the last experiment from now on.
    pub fn recovered(&mut self, recovered: journal::Recovered) {
        self.last = Some(Last {
            id: recovered.id,
            kind: recovered.kind,
            name: recovered.name,
            state: ConfigState::Interrupted,
            text: recovered.text,
        });
    }

    /// **Whether an experiment runs**: Start waiting for its folder, the run, or its last files
    /// being written. It owns the card, the draft and the screen meanwhile.
    pub fn running(&self) -> bool {
        self.starting.is_some() || self.run.is_some()
    }

    /// **The experiment's state**, for `experiment state`, the `experiment_state` reading and the
    /// status line: `running`, `ended` as soon as the end is decided, `interrupted` for one the
    /// boot recovered, `idle` before any. Words of the crate's `ExperimentState`, and of
    /// `ConfigState` for the one it lacks, `interrupted`, which is the same word.
    pub fn state_word(&self) -> &'static str {
        if let Some(run) = &self.run {
            return match &run.ended {
                Some(ended) => ended.state.word(),
                None => run.sequence.state().word(),
            };
        }
        match &self.last {
            Some(last) => last.state.word(),
            None => ExperimentState::Idle.word(),
        }
    }

    /// **The running or last experiment's id**, the `experiment` reading.
    pub fn experiment(&self) -> Option<&str> {
        if let Some(run) = &self.run {
            return Some(run.sequence.id());
        }
        match &self.last {
            Some(last) => Some(last.id.as_str()),
            None => None,
        }
    }

    /// **The status line's `phase`** while running: `silence` in this firmware.
    pub fn phase(&self) -> Option<&'static str> {
        let Some(run) = self.run.as_ref() else {
            return None;
        };
        if run.ended.is_some() {
            return None;
        }
        match run.sequence.phase() {
            Some(phase) => Some(phase.word()),
            None => None,
        }
    }

    /// **Whether the running experiment is a dry run**: the status line's `dry_run` flag.
    pub fn dry_run(&self) -> bool {
        match &self.run {
            Some(run) => run.ended.is_none() && run.sequence.setup().dry_run,
            None => false,
        }
    }

    /// **The telemetry line's `recording`**: the recording in progress, the silence the first.
    pub fn recording(&self) -> Option<u32> {
        match &self.run {
            Some(run) => run.sequence.recording(),
            None => None,
        }
    }

    /// **The experiment's page on the screen**, while it has one: the recording page, drawn
    /// before its window and left up through it. `None` leaves the screen to the console.
    pub fn shown(&self) -> Option<Shown> {
        let Some(run) = self.run.as_ref() else {
            return None;
        };
        if run.ended.is_some() {
            return None;
        }
        match &run.page {
            Some((_, shown)) => Some(Shown::Recording(shown.clone())),
            None => None,
        }
    }

    /// **Why `file delete path=<path>` may not run**, if it may not: the path is the folder of
    /// the experiment that runs, a file inside it, or a folder that holds it (protocol.md, `file
    /// delete`: "never the running experiment").
    pub fn delete_refused(&self, path: &str) -> Option<String> {
        let id = match (&self.starting, &self.run) {
            (Some(starting), _) => starting.sequence.id(),
            (None, Some(run)) => run.sequence.id(),
            (None, None) => return None,
        };
        // The card's FAT tells no upper case from lower, so neither does the comparison; a slash
        // at either end is no part of a name.
        let folder = files::folder(id).to_ascii_lowercase();
        let named = path.trim().trim_matches('/').to_ascii_lowercase();
        let in_it = named == folder || named.starts_with(&format!("{folder}/"));
        let holds_it = folder.starts_with(&format!("{named}/"));
        match in_it || holds_it {
            true => Some(format!("{path}: {} is the experiment that runs", files::folder(id))),
            false => None,
        }
    }

    /// **A waiting `set` answered** once the card's thread has read its base's numbers, or once it
    /// has waited too long; the answer goes to the client that sent it.
    fn answer_base_read(&mut self, now_us: i64) {
        let Some(waiting) = self.base_read.as_ref() else {
            return;
        };
        let read = match waiting.numbers.try_recv() {
            Ok(read) => read,
            Err(TryRecvError::Empty) if now_us - waiting.asked_us < BASE_PATIENCE_US => return,
            Err(TryRecvError::Empty) => Err((
                "busy",
                format!(
                    "the card's thread did not read the base in {} s: something long runs there; nothing changed",
                    BASE_PATIENCE_US / 1_000_000
                ),
            )),
            Err(TryRecvError::Disconnected) => Err(("no_card", "the card's thread went without reading the base; nothing changed".to_string())),
        };
        // `take` moves the waiting set out and leaves `None`: it is answered now, either way.
        let Some(waiting) = self.base_read.take() else {
            return;
        };
        match read {
            Ok(numbers) => {
                // The base's numbers into the draft the set left, which then becomes the draft.
                let mut changed = waiting.draft;
                draft::copy_points(&mut changed, &waiting.base_id, &numbers);
                let fields = set_reply(&changed, &waiting.named, true);
                lines::to(waiting.reply_to, || answer("set", &fields));
                self.draft = Some(changed);
            }
            Err((code, text)) => lines::to(waiting.reply_to, || refuse("set", code, &text)),
        }
    }

    /// **Start answered** once its folder is made: `ok experiment start id=<id>` and the run
    /// begins; or its error, the card given back and the rows taken since dropped. A job that has
    /// not begun in [`START_PATIENCE_US`] is given up, through the gate.
    fn answer_start(&mut self, now_us: i64, live: &Live) {
        let Some(starting) = self.starting.as_ref() else {
            return;
        };
        let outcome = match starting.answer.try_recv() {
            Ok(outcome) => outcome,
            Err(TryRecvError::Empty) => {
                if now_us - starting.asked_us < START_PATIENCE_US {
                    return;
                }
                // Given up only while the job has not begun; one making the folder is waited for.
                // `compare_exchange` changes the gate only from WAITING, and says whether it did.
                match starting.gate.compare_exchange(journal::GATE_WAITING, journal::GATE_GIVEN_UP, Ordering::AcqRel, Ordering::Acquire) {
                    Ok(_) => Err((
                        "busy",
                        format!(
                            "the card's thread did not take the folder's job in {} s: something long runs there; nothing was made",
                            START_PATIENCE_US / 1_000_000
                        ),
                    )),
                    Err(_) => return,
                }
            }
            Err(TryRecvError::Disconnected) => Err(("no_card", "the card's thread went without making the folder".to_string())),
        };
        let Some(starting) = self.starting.take() else {
            return;
        };
        match outcome {
            Ok(()) => {
                self.journal.made();
                let id = starting.sequence.id().to_string();
                lines::to(starting.reply_to, || answer("start", &format!("id={id}")));
                // Start's rows -- the command, its check lines, this reply -- to the card now,
                // before the silence keeps the card quiet for its whole window: a reset in it then
                // loses no line of how the experiment began. The silence's page waits for this
                // write, as it waits for an idle card.
                self.journal.write_rows(now_us, live.card_jobs);
                self.run = Some(Run {
                    sequence: starting.sequence,
                    facts: starting.facts,
                    recording: None,
                    collected: None,
                    refused_until_us: None,
                    saving: None,
                    page: None,
                    room_reads: live.room.reads,
                    end_words: None,
                    marker_removed: false,
                    ended: None,
                });
            }
            Err((code, text)) => {
                lines::to(starting.reply_to, || refuse("start", code, &text));
                self.journal.close();
                web::release_card();
            }
        }
    }

    /// **`experiment new kind=propeller|baseline`**: a new draft, every field at its default (the
    /// crate's `draft::new`), the dwell from the parameter `dwell_s`. It replaces any draft there
    /// was.
    fn new_draft(&mut self, arguments: &str, context: &Context) {
        if self.base_read.is_some() {
            refuse("new", "busy", "a set waits for its base's numbers from the card");
            return;
        }
        let fields = match lines::fields(arguments) {
            Some(fields) => fields,
            None => {
                refuse("new", "syntax", "experiment new kind=propeller|baseline");
                return;
            }
        };
        let mut kind = None;
        for (key, value) in fields {
            if key != "kind" {
                refuse("new", "bad_argument", &format!("experiment new takes kind alone, not {key}"));
                return;
            }
            match Kind::from_word(value) {
                Some(found) => kind = Some(found),
                None => {
                    refuse("new", "bad_argument", &format!("kind takes propeller or baseline, not {value}"));
                    return;
                }
            }
        }
        let Some(kind) = kind else {
            refuse("new", "syntax", "experiment new kind=propeller|baseline");
            return;
        };
        // protocol.md takes a new draft from the last setup too, the newest experiment's
        // config.json; reading it back is the base's milestone's, so every field starts at its
        // default here (`None`).
        self.draft = Some(draft::new(kind, context.parameters.dwell_s, None));
        answer("new", "");
    }

    /// **`experiment set <field>=<value> ...`**: the crate's `draft::set`, all or none, and a
    /// reply naming each field as the draft now holds it. With `copy_points=yes` the base's five
    /// numbers are read from its config.json first, on the card's thread, and the set is
    /// answered once they have come ([`Sequencer::pass`]).
    fn set(&mut self, arguments: &str, context: &Context) {
        if self.base_read.is_some() {
            refuse("set", "busy", "a set waits for its base's numbers from the card");
            return;
        }
        let Some(current) = self.draft.as_ref() else {
            refuse("set", "no_draft", NO_DRAFT);
            return;
        };
        let fields = match lines::fields(arguments) {
            Some(fields) if !fields.is_empty() => fields,
            _ => {
                refuse("set", "syntax", "experiment set <field>=<value> ...");
                return;
            }
        };
        // All or none: the crate sets every field on a copy and answers the first refusal, the
        // copy then dropped and the draft as it was. `&fields` lends the list as the slice of
        // pairs `draft::set` takes.
        let mut changed = current.clone();
        let outcome = match draft::set(&mut changed, &fields) {
            Ok(outcome) => outcome,
            Err(refusal) => {
                refuse("set", refusal.code, &refusal.text);
                return;
            }
        };
        // Owned copies of what was named: a reply that waits for the card outlives this line.
        let mut named = Vec::new();
        for (field, text) in &fields {
            named.push((field.to_string(), text.to_string()));
        }
        if !outcome.copy_points {
            answer("set", &set_reply(&changed, &named, false));
            self.draft = Some(changed);
            return;
        }
        // `copy_points=yes`: the crate has checked that a base is named, in this set or before.
        let base_id = match &changed.base {
            Some(base_id) => base_id.clone(),
            None => {
                refuse("set", "bad_argument", "copy_points=yes needs a base");
                return;
            }
        };
        let Some(jobs) = card_ready(context, "set") else {
            return;
        };
        let (reply, numbers) = mpsc::channel();
        let wanted = base_id.clone();
        // `move` gives the closure its own `reply` and `wanted`: it runs later, on the card's
        // thread, long after this function has returned.
        let sent = jobs.send(move |card: &mut Card| {
            // The main loop may have stopped waiting: nothing to do then.
            let _ = reply.send(base_points(card, &wanted));
        });
        if !sent {
            refuse("set", "no_card", "the card's thread is not running");
            return;
        }
        self.base_read = Some(BaseRead {
            draft: changed,
            base_id,
            named,
            numbers,
            reply_to: lines::reply_to(),
            asked_us: lines::now_us(),
        });
    }

    /// **`experiment draft`**: the draft as one `ok` line, `description` last.
    fn show_draft(&self) {
        let Some(setup) = self.draft.as_ref() else {
            refuse("draft", "no_draft", NO_DRAFT);
            return;
        };
        answer("draft", &draft_fields(setup));
    }

    /// **`experiment check`**: the crate's findings on the draft as `check` lines, refusals
    /// first, then the reply with their counts, the plan's figures and the setup page's limits.
    /// The crate decides everything; this hands it the parameters and the board as they are.
    fn check(&self, context: &Context) {
        let Some(setup) = self.draft.as_ref() else {
            refuse("check", "no_draft", NO_DRAFT);
            return;
        };
        let parameters = run_parameters(context.parameters);
        let board = board(context);
        let checked = check::check(setup, &parameters, &board);
        let limits = check::limits(setup, &parameters, &board);
        for line in checked.lines() {
            lines::say!("{line}");
        }
        answer("check", &format!("{} {}", checked.reply_fields(), limits.reply_fields()));
    }

    /// **`experiment start`**: the board's own refusals first, then the check's, its `check`
    /// lines printed as `experiment check` prints them; then the card held, the folder's rows
    /// taken from now, and the folder's job sent. Answered from a pass, once the folder is made
    /// ([`Sequencer::pass`]).
    fn start(&mut self, context: &Context) {
        if self.base_read.is_some() {
            refuse("start", "busy", "a set waits for its base's numbers from the card");
            return;
        }
        let Some(setup) = self.draft.as_ref() else {
            refuse("start", "no_draft", NO_DRAFT);
            return;
        };
        // The silence is recorded "the motor still and the ESC unarmed" (protocol.md, "Steps").
        if context.armed {
            refuse("start", "armed", "the silence needs the ESC unarmed: disarm first");
            return;
        }
        if let Some(why) = context.card_busy {
            refuse("start", "busy", why);
            return;
        }
        if !context.recorder_idle {
            refuse("start", "busy", "a recording runs, its files are being written, or a microphone's last recording is not back");
            return;
        }
        // Its config.json copies the device's: not before the card's own has been read.
        if context.card.mounted && !context.config_settled {
            refuse("start", "busy", "the card's config.json is still being read");
            return;
        }
        let parameters = run_parameters(context.parameters);
        let board = board(context);
        let checked = check::check(setup, &parameters, &board);
        let limits = check::limits(setup, &parameters, &board);
        let check_lines = checked.lines();
        for line in &check_lines {
            lines::say!("{line}");
        }
        if let Some(refusal) = checked.start_refusal() {
            refuse("start", refusal.code, &refusal.text);
            return;
        }
        // The check refuses without a clock already; the clock dates the id, so it is taken here.
        let Some(clock) = context.clock.clone() else {
            refuse("start", "no_clock", "no time line has set the clock: the experiment's id and files are dated by it");
            return;
        };
        let Some(jobs) = card_ready(context, "start") else {
            return;
        };
        // Held from now until the run's last file is closed: no download reads the card while it
        // records and writes (web.rs, "the card").
        if !web::hold_card() {
            refuse("start", "busy", "a download from the card runs: start once it has ended");
            return;
        }
        let now = lines::now_us();
        let id = files::experiment_id(&files::local_time(&clock, now), &setup.name, setup.dry_run);
        let (supply_mv, room) = {
            let shared = readings::lock();
            (shared.supply_mv(now), shared.room)
        };
        let facts = Facts {
            clock,
            started_us: now,
            room_temperature_c: room.temperature_c,
            supply_setting_v: context.supply_setting_v,
            start_mv: millivolts(supply_mv),
            strength_limit_rpm: limits.strength_limit_rpm,
            speed_cap_rpm: setup.points.top_rpm * sequence::SPEED_CAP_SHARE,
            sensors: sensors_at_start(&room),
        };
        let weighed_mass_g = match context.weighed_mass_g {
            Some(mass_g) => Some(mass_g as f64),
            None => None,
        };
        let begin = Begin {
            id: id.clone(),
            setup: setup.clone(),
            parameters,
            vibration: tower::running().1,
            now_us: now,
            resume: None,
            stops: Vec::new(),
            weighed_mass_g,
        };
        let sequence = Sequence::new(begin);
        let device = Device {
            config: context.config.clone(),
            parameters: context.parameters.clone(),
            kv_source: context.config.kv_source(),
        };
        // The folder's rows from now on: this command first, then the check's lines, which the
        // operator accepted, then every line until its end.
        self.journal.open(&id, device.clone(), now);
        self.journal.command(now, &context.asker, context.line);
        for line in &check_lines {
            self.journal.kept_reply(now, &context.asker, line);
        }
        let members = members_of(&sequence, &facts, ConfigState::Running, None);
        let folder = Folder { id, readme: readme(sequence.id(), setup.dry_run), device, members };
        let gate = Arc::new(AtomicU8::new(journal::GATE_WAITING));
        match self.journal.make_folder(folder, gate.clone(), Some(jobs)) {
            Some(answer) => {
                self.starting = Some(Starting { sequence, facts, reply_to: lines::reply_to(), answer, gate, asked_us: now });
            }
            None => {
                self.journal.close();
                web::release_card();
                refuse("start", "no_card", "the card's thread is not running");
            }
        }
    }

    /// **`experiment state`**: the running or last experiment, for a page that joins late -- its
    /// id, its state, its phase while it runs, its kind and name, the last stop's reason and
    /// value, and `text`: the stop's banner while it waits, or, once it is over, the words that
    /// ended it; `-` for each it does not have.
    fn show_state(&self) {
        let (kind, name, text) = match (&self.run, &self.last) {
            (Some(run), _) => {
                let setup = run.sequence.setup();
                let text = match &run.ended {
                    Some(ended) => Some(ended.text.clone()),
                    None => run.sequence.banner(),
                };
                (Some(setup.kind), Some(setup.name.clone()), text)
            }
            (None, Some(last)) => (last.kind, last.name.clone(), Some(last.text.clone())),
            (None, None) => (None, None, None),
        };
        let kind_word = match kind {
            Some(kind) => Some(kind.word()),
            None => None,
        };
        let fields = format!(
            "id={} state={} phase={} kind={} name={} stop_reason=- stop_value=- text={}",
            Maybe(self.experiment()),
            self.state_word(),
            Maybe(self.phase()),
            Maybe(kind_word),
            Maybe(name),
            Maybe(text)
        );
        answer("state", &fields);
    }
}

impl Run {
    /// **One pass of the run**: a save's buffers home; then, running, what the board saw to the
    /// step machine and its orders carried out; ended, its last files closed. `Some` with the
    /// last experiment once every file is closed and the card given back.
    fn pass(&mut self, now_us: i64, record: Option<Telemetry>, live: &mut Live, journal: &mut Journal) -> Option<Last> {
        self.take_saved(live.recorder);
        if self.ended.is_some() {
            return self.close(now_us, live, journal);
        }
        let observed = self.observe(now_us, record, live, journal);
        let orders = self.sequence.pass(&observed);
        self.carry_out(orders, now_us, live, journal);
        None
    }

    /// **What the board saw in this pass**, for the step machine (the crate's `Observed`).
    fn observe(&mut self, now_us: i64, record: Option<Telemetry>, live: &mut Live, journal: &Journal) -> Observed {
        let mut recordings = None;
        if let Some(collected) = live.recorder.collect_window(now_us) {
            recordings = Some(recorder::recordings_back(&collected));
            self.collected = Some(collected);
        }
        // A window the recorder could not open: no recording, given back as such once its end has
        // passed, so that its row is still written, without levels.
        if let Some(until_us) = self.refused_until_us {
            if now_us >= until_us {
                recordings = Some(RecordingsBack::default());
                self.refused_until_us = None;
            }
        }
        // A new read of the room's air, by its count.
        let room = match live.room.reads != self.room_reads {
            true => {
                self.room_reads = live.room.reads;
                match live.room.read_us {
                    Some(time_us) => Some(RoomRead {
                        time_us,
                        pressure_pa: live.room.pressure_pa,
                        temperature_c: live.room.temperature_c,
                        humidity_percent: live.room.humidity_percent,
                    }),
                    None => None,
                }
            }
            false => None,
        };
        let screen_drawn = match &self.page {
            Some((number, _)) => display::drawn(*number),
            None => true,
        };
        Observed {
            now_us,
            record,
            // No frames go to the ESC in this firmware's experiments, so no reply carries a
            // speed: the sweeps bring the record's, and a dry run's simulated one.
            speed: None,
            // The motor as it is; its stops are the sweeps' to act on.
            motor: MotorSeen { state: live.motor_state, ..MotorSeen::default() },
            recordings,
            buffers_home: self.collected.is_none() && self.saving.is_none() && live.recorder.buffers_home(),
            card_idle: journal.card_idle(),
            card_failed: journal.card_failed(),
            screen_drawn,
            // The watch's samples: the dwells'.
            sound_blocks: Vec::new(),
            room,
        }
    }

    /// **The step machine's orders, carried out in order.** This firmware's reach is the
    /// silence: the first sweep's arming, or any order to the motor, which can only follow it,
    /// ends the experiment instead, and the first sweep's event goes with it.
    fn carry_out(&mut self, orders: Vec<Order>, now_us: i64, live: &mut Live, journal: &mut Journal) {
        let mut ends = false;
        for order in &orders {
            match order {
                Order::Arm { .. } | Order::Speed(_) | Order::Stop { .. } => ends = true,
                _ => {}
            }
        }
        for order in orders {
            match order {
                // Never carried out: no call into motor.rs here. Disarming a motor this firmware
                // never armed needs nothing.
                Order::Arm { .. } | Order::Speed(_) | Order::Stop { .. } | Order::Disarm => {}
                // The card is held from Start to the run's last file, by this module.
                Order::HoldCard | Order::ReleaseCard => {}
                Order::Event { kind: EventKind::Sweep, .. } if ends => {}
                Order::Event { kind, text } => self.event(kind, text, now_us),
                Order::Warning { code, text } => lines::warning(code, &text),
                Order::Show(page) => self.show(page, live),
                Order::OpenWindow { window, microphones, vibration } => self.open_window(window, &microphones, vibration, live),
                Order::PointsRow(row) => journal.points(&row),
                Order::DwellLine(line) => lines::say!("{}", line.line()),
                Order::Save(save) => self.save(save, now_us, live, journal),
                Order::WriteConfig => {
                    let members = self.members(now_us, live.supply_mv);
                    journal.write_config(members, live.card_jobs);
                }
                Order::Flush => {
                    journal.write_rows(now_us, live.card_jobs);
                }
                Order::RemoveMarker => {
                    journal.remove_marker(live.card_jobs);
                    self.marker_removed = true;
                }
            }
        }
        if ends {
            self.end_after_the_silence(now_us, live, journal);
            return;
        }
        // The step machine ended the run itself: a card that failed (protocol.md, `warning
        // card`); its last writes were among the orders.
        if self.sequence.state() != ExperimentState::Running {
            let text = match self.end_words.take() {
                Some(words) => words,
                None => "ended".to_string(),
            };
            self.ended = Some(Ended {
                state: self.sequence.config_state(),
                text,
                at_us: now_us,
                end_mv: millivolts(live.supply_mv),
                marker_removed: self.marker_removed,
            });
            self.page = None;
            journal.stop_telemetry();
        }
    }

    /// **An `event` line**, to every client: `event time_us=<n> kind=<kind> text=<words>`.
    fn event(&mut self, kind: EventKind, text: String, now_us: i64) {
        let text = match kind {
            EventKind::Start => format!("{text}{START_NOTE}"),
            _ => text,
        };
        if kind == EventKind::Ended {
            self.end_words = Some(text.clone());
        }
        lines::say!("event time_us={now_us} kind={} text={text}", kind.word());
    }

    /// **A page of the run's**: the recording page, before a window and through it; the run page
    /// and the stopped page are the sweeps', and the console's screen stands in for them.
    fn show(&mut self, page: Page, live: &Live) {
        match page {
            Page::Recording { window, points, last: _ } => {
                let (point, target_rpm) = match window.kind.point() {
                    Some(point) => (point.index, point.target_rpm),
                    // The silence: no point, the motor still.
                    None => (0, 0.0),
                };
                let shown = RecordingShown {
                    point,
                    points,
                    target_rpm,
                    window_ends: time_of_day(&self.facts.clock, window.end_us),
                    // The last point's result comes with the dwells.
                    last_result: None,
                    setting_v: live.setting_v,
                };
                let number = display::show(Shown::Recording(shown.clone()));
                self.page = Some((number, shown));
            }
            Page::Run | Page::Stopped { .. } => self.page = None,
        }
    }

    /// **A window opens** on the recorder: a recording of the positions asked, and of the
    /// vibration sensor, over the window. A window the recorder cannot open runs without
    /// recordings: its row is still written, its levels empty.
    fn open_window(&mut self, window: Window, microphones: &[Position], vibration: bool, live: &mut Live) {
        // A zero records nothing (the sweeps'): nothing to ask of the recorder.
        if !window.kind.records() {
            return;
        }
        let recording = match window.recording {
            Some(recording) => recording,
            None => 0,
        };
        self.recording = Some(recording);
        let frames = ((window.end_us - window.start_us) * microphone::RATE_HZ as i64 / 1_000_000) as u32;
        match live.recorder.open_window(microphones, vibration, window.start_us, frames, recording) {
            Ok(()) => {}
            Err(why) => {
                lines::warning("microphone", &format!("recording {recording} not made: {why}; its row is kept without levels"));
                // Still no screen update inside the window.
                display::show(Shown::Quiet);
                self.refused_until_us = Some(window.end_us);
            }
        }
    }

    /// **A window's save**: its recordings to the journal's save job with the files the step
    /// machine names, then the rows waiting after them.
    fn save(&mut self, save: Save, now_us: i64, live: &mut Live, journal: &mut Journal) {
        let recording = match save.window.recording {
            Some(recording) => recording,
            None => 0,
        };
        let collected = match self.collected.take() {
            Some(collected) => collected,
            None => Recordings { microphones: Vec::new(), vibration: None },
        };
        match journal.save(save, collected, live.card_jobs) {
            Ok(answer) => self.saving = Some((recording, answer)),
            // Not queued, the journal said why: the buffers home at once.
            Err(recordings) => {
                lines::say!("saved id={recording} files=0 bytes=0");
                live.recorder.give_back(recordings);
            }
        }
        journal.write_rows(now_us, live.card_jobs);
    }

    /// **A save that has ended**: its `saved` line, and its recordings' buffers home.
    fn take_saved(&mut self, recorder: &mut Recorder) {
        // The answer is looked at first, and the borrow of `self.saving` ends with the `match`:
        // only then is `self.saving` changed.
        let looked = match &self.saving {
            Some((recording, answer)) => match answer.try_recv() {
                Ok(saved) => Some((*recording, Some(saved))),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => Some((*recording, None)),
            },
            None => None,
        };
        let Some((recording, saved)) = looked else {
            return;
        };
        self.saving = None;
        match saved {
            Some(saved) => {
                lines::say!("saved id={recording} files={} bytes={}", saved.files, saved.bytes);
                recorder.give_back(saved.recordings);
            }
            // The card's thread went with the recordings: nothing comes home.
            None => {
                lines::warning("card", &format!("recording {recording}: the card's thread stopped while writing it"));
                lines::say!("saved id={recording} files=0 bytes=0");
            }
        }
    }

    /// **The end, after the silence**: `event kind=ended`, config.json `ended`, the rows written;
    /// then the run closes its files ([`Run::close`]), the marker last.
    fn end_after_the_silence(&mut self, now_us: i64, live: &Live, journal: &mut Journal) {
        self.ended = Some(Ended {
            state: ConfigState::Ended,
            text: SILENCE_ONLY.to_string(),
            at_us: now_us,
            end_mv: millivolts(live.supply_mv),
            marker_removed: false,
        });
        self.page = None;
        lines::say!("event time_us={now_us} kind={} text={SILENCE_ONLY}", EventKind::Ended.word());
        let members = self.members(now_us, live.supply_mv);
        journal.write_config(members, live.card_jobs);
        journal.write_rows(now_us, live.card_jobs);
        journal.stop_telemetry();
    }

    /// **An ended run's last files**, a step a pass once the card is idle and the run's own
    /// recordings are home: the rows still waiting written, then the marker removed, last; then
    /// the folder closed, the card given back, and the last experiment answered. A card that
    /// failed is asked for no more rows, so that its warnings, rows themselves, cannot keep it
    /// writing.
    ///
    /// **Only the run's own recordings are waited for**, those of its save and any collected and
    /// never saved, which go home here: a microphone whose bus stopped keeps the buffer of a
    /// recording given up on until it comes back late, if ever, and must not hold the card.
    fn close(&mut self, now_us: i64, live: &mut Live, journal: &mut Journal) -> Option<Last> {
        if let Some(collected) = self.collected.take() {
            live.recorder.give_back(collected);
        }
        if !journal.card_idle() || self.saving.is_some() {
            return None;
        }
        if journal.rows_wait() && !journal.card_failed() && journal.write_rows(now_us, live.card_jobs) {
            return None;
        }
        let Some(ended) = self.ended.as_mut() else {
            return None;
        };
        if !ended.marker_removed {
            ended.marker_removed = true;
            journal.remove_marker(live.card_jobs);
            return None;
        }
        journal.close();
        web::release_card();
        let setup = self.sequence.setup();
        Some(Last {
            id: self.sequence.id().to_string(),
            kind: Some(setup.kind),
            name: Some(setup.name.clone()),
            state: ended.state,
            text: ended.text.clone(),
        })
    }

    /// The state config.json says: the end's once decided, else the step machine's.
    fn config_state(&self) -> ConfigState {
        match &self.ended {
            Some(ended) => ended.state,
            None => self.sequence.config_state(),
        }
    }

    /// **config.json's experiment members now**, from the step machine and the facts of Start.
    fn members(&self, now_us: i64, supply_mv: Option<f32>) -> ExperimentMembers {
        let state = self.config_state();
        match (&self.ended, state) {
            (Some(ended), _) => members_of(&self.sequence, &self.facts, state, Some((ended.at_us, ended.end_mv))),
            (None, ConfigState::Running) => members_of(&self.sequence, &self.facts, state, None),
            // Over in this very pass, before its `Ended` is kept: dated now.
            (None, _) => members_of(&self.sequence, &self.facts, state, Some((now_us, millivolts(supply_mv)))),
        }
    }
}

/// **An experiment's own config.json members** (the crate's `ExperimentMembers`): the step
/// machine's readers -- its setup, stops, weighed mass and microphones -- with the facts of Start,
/// and, once over, when it ended and the supply then. **No sweep is ever begun** in this firmware,
/// so `progress` names none, whatever the step machine had planned when the run ended.
fn members_of(sequence: &Sequence, facts: &Facts, state: ConfigState, ended: Option<(i64, Option<u32>)>) -> ExperimentMembers {
    let (finished, end_mv) = match ended {
        Some((at_us, end_mv)) => (Some(files::iso_8601(&facts.clock, at_us)), end_mv),
        None => (None, None),
    };
    let progress = Progress { sweep: 0, attempt: 0, ..sequence.progress() };
    ExperimentMembers {
        id: sequence.id().to_string(),
        setup: sequence.setup().clone(),
        state,
        firmware: env!("FIRMWARE_VERSION").to_string(),
        room_temperature_c: facts.room_temperature_c,
        started: files::iso_8601(&facts.clock, facts.started_us),
        finished,
        clock: Some(facts.clock.clone()),
        resumptions: Vec::new(),
        supply: Supply { setting_v: facts.supply_setting_v, start_mv: facts.start_mv, end_mv },
        weighed_mass_g: sequence.weighed_mass_g(),
        strength_limit_rpm: facts.strength_limit_rpm,
        speed_cap_rpm: facts.speed_cap_rpm,
        stops: sequence.stops().to_vec(),
        progress,
        sensors: facts.sensors.clone(),
        microphones: sequence.microphones().to_vec(),
    }
}

/// **The sensors found at Start**, as config.json keeps them (protocol.md, "config.json"): the
/// SDP810 by its product's name and the counts per pascal it streams; the vibration sensor by its
/// WHO_AM_I and REVISION_ID, raw, and its counts per g; the room's that answer. Each empty without
/// its sensor streaming.
fn sensors_at_start(room: &Room) -> Sensors {
    let status = tower::status();
    let wake_sensor = match (status.sdp.streaming, status.sdp.product) {
        (true, Some(product)) => match sdp810::product_name(product) {
            Some(name) => Some(name.to_string()),
            None => Some(format!("0x{product:08X}")),
        },
        (true, None) => Some("SDP810".to_string()),
        (false, _) => None,
    };
    let wake_scale = match (status.sdp.streaming, status.sdp.scale) {
        (true, Some(scale)) if scale > 0 => Some(scale as u32),
        _ => None,
    };
    let vibration_sensor = match (status.qmi.streaming, status.qmi.revision) {
        (true, Some(revision)) => Some(format!("WHO_AM_I 0x{:02X}, REVISION_ID 0x{revision:02X}", qmi8658::WHO_AM_I_VALUE)),
        (true, None) => Some(format!("WHO_AM_I 0x{:02X}", qmi8658::WHO_AM_I_VALUE)),
        (false, _) => None,
    };
    let vibration_scale = match status.qmi.streaming {
        true => Some(qmi8658::COUNTS_PER_G as u32),
        false => None,
    };
    let mut room_sensors = Vec::new();
    if room.pressure_pa.is_some() {
        room_sensors.push("BMP280".to_string());
    }
    if room.temperature_c.is_some() {
        room_sensors.push("SHT45".to_string());
    }
    Sensors { wake_sensor, wake_scale, vibration_sensor, vibration_scale, room_sensors }
}

/// **README.txt**: the crate's, with this firmware's paragraph after its title, which says that
/// the experiment ends after its silence.
fn readme(id: &str, dry_run: bool) -> String {
    let text = files::readme(id, dry_run);
    // The title is the first paragraph: this one goes right after its empty line.
    match text.find("\n\n") {
        Some(at) => format!("{}{README_SILENCE_ONLY}{}", &text[..at + 2], &text[at + 2..]),
        None => format!("{text}\n{README_SILENCE_ONLY}"),
    }
}

/// **A moment's local time of day**, `15:12:41`, for the recording page's "ends".
fn time_of_day(clock: &Clock, time_us: i64) -> String {
    let local = files::local_time(clock, time_us);
    format!("{:02}:{:02}:{:02}", local.hour, local.minute, local.second)
}

/// A supply's voltage, rounded to whole millivolts; `None` stays `None`.
fn millivolts(supply_mv: Option<f32>) -> Option<u32> {
    match supply_mv {
        Some(millivolts) if millivolts >= 0.0 => Some(millivolts.round() as u32),
        _ => None,
    }
}

// --- the replies ----------------------------------------------------------------------------

/// `ok experiment <sub> [fields]`.
fn answer(sub: &str, fields: &str) {
    lines::ok(&format!("experiment {sub}"), fields);
}

/// `error experiment <sub> code=<code> text=<words>`: the sub-command named (the module's
/// comment says why).
fn refuse(sub: &str, code: &str, text: &str) {
    lines::error(&format!("experiment {sub}"), code, text);
}

/// **The draft's fields as `experiment draft` gives them**: `kind`; every field `set` takes, in
/// the crate's order (`draft::SETTABLE`), but `copy_points`, an action with no value, and the
/// description; then `points_from`, which `copy_points=yes` sets; and the description last, as
/// the one field whose value holds spaces must be (protocol.md, "Transport", Lines). Each value
/// is the crate's `draft::value`, which `set` takes back unchanged; `-` for none.
fn draft_fields(setup: &Setup) -> String {
    let mut names = vec!["kind"];
    for field in draft::SETTABLE {
        if field != "copy_points" && field != "description" {
            names.push(field);
        }
    }
    names.push("points_from");
    names.push("description");
    let mut fields = Vec::new();
    for name in names {
        let shown = match draft::value(setup, name) {
            Some(shown) => shown,
            None => "-".to_string(),
        };
        fields.push(format!("{name}={shown}"));
    }
    fields.join(" ")
}

/// **The `ok experiment set` fields**: each field the set named, once, in the order given, as
/// the draft now holds it; after `copy_points=yes` the base's numbers and `points_from` it
/// brought; the description last, the one field whose value holds spaces.
fn set_reply(setup: &Setup, named: &[(String, String)], copied: bool) -> String {
    let mut order: Vec<&str> = Vec::new();
    let mut described = false;
    for (field, _) in named {
        if field == "description" {
            described = true;
            continue;
        }
        if !order.contains(&field.as_str()) {
            order.push(field);
        }
    }
    if copied {
        for field in COPIED {
            if !order.contains(&field) {
                order.push(field);
            }
        }
    }
    if described {
        order.push("description");
    }
    let mut fields = Vec::new();
    for field in order {
        let shown = match draft::value(setup, field) {
            Some(shown) => shown,
            // `copy_points` is an action, not a field: shown as it was given, `yes` or `no`.
            None => given(named, field),
        };
        fields.push(format!("{field}={shown}"));
    }
    fields.join(" ")
}

/// The text the set gave a field, the last when it was given twice; `-` when it was not given.
fn given(named: &[(String, String)], field: &str) -> String {
    let mut text = "-".to_string();
    for (name, value) in named {
        if name == field {
            text = value.clone();
        }
    }
    text
}

// --- the board's facts, for the check ------------------------------------------------------------

/// **The parameters in use, as the crate takes them** (its `RunParameters`): the same names,
/// filled one for one, every field written out -- no `..Default::default()` -- so that a field
/// the crate adds stops the build here rather than arriving as a default. The microphones are the
/// kept positions, each with its swap-test offset (recorder.rs).
fn run_parameters(parameters: &Parameters) -> RunParameters {
    let mut microphones = Vec::new();
    for word in parameters.microphones.split(',') {
        // `set` takes only the three positions, so every word is one.
        if let Some(position) = Position::from_word(word) {
            microphones.push(Microphone { position, offset_db: recorder::offset_db(word) });
        }
    }
    RunParameters {
        pole_pairs: parameters.pole_pairs,
        shunt_milliohm: parameters.shunt_milliohm,
        throttle_margin: parameters.throttle_margin,
        ramp_up_rpm_per_s: parameters.ramp_up_rpm_per_s,
        ramp_down_rpm_per_s: parameters.ramp_down_rpm_per_s,
        arm_ms: parameters.arm_ms,
        cell_rating_g: parameters.cell_rating_g,
        counts_per_gram: parameters.counts_per_gram,
        empty_counts: parameters.empty_counts,
        moving_mass_g: parameters.moving_mass_g,
        range_percent: parameters.range_percent,
        force_limit_percent: parameters.force_limit_percent,
        power_soft_percent: parameters.power_soft_percent,
        power_hard_limit_w: parameters.power_hard_limit_w,
        charger_current_ma: parameters.charger_current_ma,
        telemetry_period_ms: parameters.telemetry_period_ms,
        kv: parameters.kv,
        microphones,
        watch_thrust_percent: parameters.watch_thrust_percent,
        watch_power_percent: parameters.watch_power_percent,
        watch_sound_db: parameters.watch_sound_db,
        watch_sound_ms: parameters.watch_sound_ms,
        watch_speed_percent: parameters.watch_speed_percent,
        watch_speed_ms: parameters.watch_speed_ms,
    }
}

/// **What the check needs from the board**, as it is now: the clock, the card's free space, the
/// supply, the motor's lowest steady speed and the stand's modes from config.json, the weighed
/// mass, and which sensors answer.
fn board(context: &Context) -> Board {
    let now_us = lines::now_us();
    // The readings' lock, held only to copy two values out: the supply over the last second, and
    // the room's air. The braces end the guard's life, which unlocks it.
    let (supply_mv, room) = {
        let shared = readings::lock();
        (shared.supply_mv(now_us), shared.room)
    };
    // kv × the supply's voltage, the unloaded top speed, as `get supply_top_rpm` gives it, here
    // unrounded: the check compares the top with it, and its reply rounds it.
    let supply_top_rpm = match supply_mv {
        Some(millivolts) => Some(context.parameters.kv * millivolts / 1000.0),
        None => None,
    };
    // The kept microphones reading only zeros now.
    let mut silent_microphones = Vec::new();
    for word in context.parameters.microphones.split(',') {
        if let Some(position) = Position::from_word(word) {
            if recorder::silent(word) {
                silent_microphones.push(position);
            }
        }
    }
    let (wake_sensor, vibration_sensor) = tower::running();
    let mut room_sensors_missing = Vec::new();
    if room.pressure_pa.is_none() {
        room_sensors_missing.push("BMP280".to_string());
    }
    if room.temperature_c.is_none() {
        room_sensors_missing.push("SHT45".to_string());
    }
    // The wall clock now, in Unix milliseconds, once a `time` line has set it.
    let date_unix_ms = match context.wall {
        Some((unix_ms_at_boot, _)) => Some(unix_ms_at_boot + now_us / 1000),
        None => None,
    };
    Board {
        clock_set: context.wall.is_some(),
        card_free_bytes: free_bytes(&context.card),
        supply_top_rpm,
        lowest_steady_rpm: context.config.lowest_steady_rpm(),
        modes_hz: context.config.modes_hz(),
        weighed_mass_g: context.weighed_mass_g,
        silent_microphones,
        wake_sensor,
        vibration_sensor,
        room_sensors_missing,
        // Today's conditions, compared with a base's. The ESC's settings and RPM range are
        // config.json's `esc` members, which bring-up has not written yet.
        today: Conditions {
            date_unix_ms,
            room_temperature_c: room.temperature_c,
            supply_setting_v: context.supply_setting_v,
            firmware: Some(env!("FIRMWARE_VERSION").to_string()),
            pole_pairs: context.parameters.pole_pairs,
            kv: Some(context.parameters.kv),
            esc_settings: None,
            esc_rpm_range: None,
        },
        // The base's conditions would come from its config.json, which this milestone does not
        // read for the check: without them the check gives no base's warning, and the base's id
        // stays in the draft all the same.
        base: None,
    }
}

/// The card's free space in bytes, while it is mounted and well: the check's `card_full` holds
/// it against the experiment's size and 64 MB more.
fn free_bytes(status: &card::Status) -> Option<u64> {
    match (status.state, status.space) {
        (card::State::Mounted, Some(space)) => Some(space.free_bytes),
        _ => None,
    }
}

// --- the card's part ---------------------------------------------------------------------------

/// **The card's thread, when the card may take a job now**; else the sub-command's error, and
/// `None`.
fn card_ready<'a>(context: &Context<'a>, sub: &str) -> Option<&'a card::Jobs> {
    if let Some(why) = context.card_busy {
        refuse(sub, "busy", why);
        return None;
    }
    if !context.card.mounted {
        refuse(sub, "no_card", "no card mounted");
        return None;
    }
    match context.card_jobs {
        Some(jobs) => Some(jobs),
        None => {
            refuse(sub, "no_card", "the card's thread is not running");
            None
        }
    }
}

/// **`experiment list`**: a card job, as every card access is. The job prints its own lines, to
/// the client that asked: who that is goes with it.
fn list(context: &Context) {
    let Some(jobs) = card_ready(context, "list") else {
        return;
    };
    let reply_to = lines::reply_to();
    let sent = jobs.send(move |card: &mut Card| {
        // `to_waiting`: a card job may wait for a slow browser to take its lines (lines.rs).
        lines::to_waiting(reply_to, || list_on_card(card));
    });
    if !sent {
        refuse("list", "no_card", "the card's thread is not running");
    }
}

/// **The experiments on the card**, on the card's thread: an `item experiment` line for each
/// folder in `experiments/`, oldest first, then the count. A card without `experiments/` has no
/// experiment yet, which is no error.
fn list_on_card(card: &mut Card) {
    if !card.mounted() {
        refuse("list", "no_card", "no card mounted");
        return;
    }
    let ids = match experiment_folders() {
        Ok(ids) => ids,
        Err(problem) => {
            refuse("list", "card_error", &problem);
            return;
        }
    };
    for id in &ids {
        lines::say!("item experiment id={id} {}", listed_fields(id));
    }
    answer("list", &format!("count={}", ids.len()));
}

/// **The folders in `experiments/`**, sorted: an id begins with its date and time, so the order
/// is the order they were started in. A folder whose name a line cannot carry -- a space in it,
/// or a character outside ASCII, which only a computer could have put there -- is passed over:
/// the board makes every id of letters, digits, `-` and `_`.
fn experiment_folders() -> Result<Vec<String>, String> {
    let folder = card::path(files::FOLDER);
    let entries = match fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{}: {error}", files::FOLDER)),
    };
    let mut ids = Vec::new();
    for entry in entries {
        // An entry that could not be read is passed over, as files.rs's `list` does.
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };
        let is_folder = match entry.metadata() {
            Ok(metadata) => metadata.is_dir(),
            Err(_) => false,
        };
        // experiments/running.txt, and any other file, is no experiment.
        if !is_folder {
            continue;
        }
        // `into_string` answers the name as text, or an `Err` for one that is not UTF-8.
        let name = match entry.file_name().into_string() {
            Ok(name) => name,
            Err(_) => continue,
        };
        if is_word(&name) {
            ids.push(name);
        }
    }
    ids.sort();
    Ok(ids)
}

/// **One experiment's fields in its `item experiment` line**, from its config.json.
///
/// **Member by member**, not with the crate's `read_experiment`, which refuses a whole file for
/// one member missing: a list shows what the card holds, and a folder written in an older format,
/// or edited by a person, should still show its kind, state and name. Each value is checked as
/// the crate words it (`Kind`, `ConfigState`, `yes` or `no`), and a text is printed only when it
/// is one word, as anything else would break the line; `-` otherwise. A folder without a
/// config.json that reads as a JSON object is listed all the same, every field but its id `-`.
fn listed_fields(id: &str) -> String {
    let top = match config_members(id) {
        Ok(top) => top,
        Err(_) => return "kind=- state=- name=- propeller=- base=- dry_run=-".to_string(),
    };
    let kind = match text_member(&top, "kind") {
        Some(text) => match Kind::from_word(text) {
            Some(kind) => kind.word(),
            None => "-",
        },
        None => "-",
    };
    let state = match text_member(&top, "state") {
        Some(text) => match ConfigState::from_word(text) {
            Some(state) => state.word(),
            None => "-",
        },
        None => "-",
    };
    let name = match text_member(&top, "name") {
        Some(text) => word(text),
        None => None,
    };
    // The propeller's id is inside its object; a baseline's is empty, or the object `null`.
    let propeller = match json::member(&top, "propeller") {
        Some(Json::Object(propeller)) => match text_member(propeller, "id") {
            Some(text) => word(text),
            None => None,
        },
        _ => None,
    };
    let base = match text_member(&top, "base") {
        Some(text) => word(text),
        None => None,
    };
    let dry_run = match text_member(&top, "dry_run") {
        Some("yes") => "yes",
        Some("no") => "no",
        _ => "-",
    };
    format!(
        "kind={kind} state={state} name={} propeller={} base={} dry_run={dry_run}",
        Maybe(name),
        Maybe(propeller),
        Maybe(base)
    )
}

/// A member's text, when the member is a JSON string; `None` for any other value, or none.
fn text_member<'a>(members: &'a [(String, Json)], key: &str) -> Option<&'a str> {
    match json::member(members, key) {
        Some(Json::Text(text)) => Some(text.as_str()),
        _ => None,
    }
}

/// **The base's five numbers**, for `copy_points=yes`, on the card's thread: its config.json's
/// `sweep` object (protocol.md, "config.json"), the four numbers and the down offset, a number or
/// `null` for the down step.
///
/// **Those five members alone**, not the whole file through the crate's `read_experiment`, which
/// refuses a file for any member missing: protocol.md lets any saved experiment be a base and
/// refuses none ("The base"), so an experiment written before a member was added still lends its
/// points. Their ranges are not judged here: `experiment check` holds every field of the draft
/// to draft.rs's, a copied number among them.
fn base_points(card: &mut Card, id: &str) -> Result<PointNumbers, Refused> {
    if !card.mounted() {
        return Err(("no_card", "no card mounted".to_string()));
    }
    let top = match config_members(id) {
        Ok(top) => top,
        Err((code, text)) => return Err((code, format!("the base's points not read: {text}"))),
    };
    let sweep = match json::member(&top, "sweep") {
        Some(Json::Object(sweep)) => sweep,
        _ => return Err(("bad_argument", format!("the base's points not read: {id}'s config.json has no sweep"))),
    };
    // The four that must be numbers, in `PointNumbers`' order.
    let mut numbers = [0.0f32; 4];
    for (index, key) in ["start_rpm", "top_rpm", "step_up_rpm", "step_down_rpm"].into_iter().enumerate() {
        match number_member(sweep, key) {
            Some(rpm) => numbers[index] = rpm,
            None => {
                return Err(("bad_argument", format!("the base's points not read: {id}'s sweep has no number {key}")));
            }
        }
    }
    let down_offset_rpm = match json::member(sweep, "down_offset_rpm") {
        // `null`, or no member at all: the down step, as in a draft.
        Some(Json::Null) | None => None,
        Some(_) => match number_member(sweep, "down_offset_rpm") {
            Some(rpm) => Some(rpm),
            None => {
                return Err((
                    "bad_argument",
                    format!("the base's points not read: {id}'s sweep has a down_offset_rpm that is no number"),
                ));
            }
        },
    };
    Ok(PointNumbers {
        start_rpm: numbers[0],
        top_rpm: numbers[1],
        step_up_rpm: numbers[2],
        step_down_rpm: numbers[3],
        down_offset_rpm,
    })
}

/// **A member's number**, when the member is a JSON number that an `f32` holds: `parse` reads
/// `1e999` as infinity, which no speed is.
fn number_member(members: &[(String, Json)], key: &str) -> Option<f32> {
    let text = match json::member(members, key) {
        Some(Json::Number(text)) => text,
        _ => return None,
    };
    match text.parse::<f32>() {
        Ok(value) if value.is_finite() => Some(value),
        _ => None,
    }
}

/// **An experiment's config.json as its top-level members**, read from its folder and parsed with
/// the crate's JSON reader: why not, as an error's code and words. Runs on the card's thread.
fn config_members(id: &str) -> Result<Vec<(String, Json)>, Refused> {
    let name = files::CONFIG_JSON;
    let path = card::path(&format!("{}/{name}", files::folder(id)));
    // At most one byte more than config.rs allows a config.json, the device's or an
    // experiment's: a file that large is refused, and never fills the memory.
    let bytes = match config::read_limited(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(("bad_argument", format!("{id} has no {name} on the card")));
        }
        Err(error) => return Err(("card_error", format!("{id}'s {name} not read: {error}"))),
    };
    if bytes.len() > config::LARGEST_FILE {
        return Err(("bad_argument", format!("{id}'s {name} is larger than the {} bytes one may have", config::LARGEST_FILE)));
    }
    let text = match std::str::from_utf8(&bytes) {
        Ok(text) => text,
        Err(_) => return Err(("bad_argument", format!("{id}'s {name} is not text"))),
    };
    // A byte order mark, which some editors put first, is not JSON.
    let text = match text.strip_prefix('\u{feff}') {
        Some(rest) => rest,
        None => text,
    };
    match json::parse(text) {
        Ok(Json::Object(top)) => Ok(top),
        Ok(_) => Err(("bad_argument", format!("{id}'s {name} is not a JSON object"))),
        Err(why) => Err(("bad_argument", format!("{id}'s {name}: {why}"))),
    }
}

/// **Whether a text can be one value of a line**: printable ASCII with no space, not empty
/// (protocol.md, "Transport", Lines). A name read from a file the board did not write may be
/// anything.
fn is_word(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    for character in text.chars() {
        // `'!'..='~'` is printable ASCII less the space.
        if !('!'..='~').contains(&character) {
            return false;
        }
    }
    true
}

/// A text as one value of a line, or `None`, printed `-`, when it is empty or cannot be one.
fn word(text: &str) -> Option<String> {
    match is_word(text) {
        true => Some(text.to_string()),
        false => None,
    }
}
