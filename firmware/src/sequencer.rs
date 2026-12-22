//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The experiment on the board** (doc/protocol.md, "An experiment", "Commands", the
//! `experiment` rows and `trip`'s, "Points", "Steps", "A stop", "After a stop or a reset"): its
//! setup -- `experiment new`, `set`, `draft`, `check`, `list` -- and its run -- `experiment
//! start`, `state`, `points`, `retry`, `end` and `note`, and the console's `trip` -- on the rules
//! of the experiment crate (crates/experiment). The crate holds every rule -- the fields and their
//! ranges (its `draft`), the findings, the plan and the setup page's limits (its `check`), the
//! run's step machine (its `sequence`), the simulated motor (its `plant`), the rows, the names and
//! the files (its `record`, `files` and `json`) -- and this module writes none of them again: it
//! keeps the draft and the run, hands the crate the board's facts, and carries out what the crate
//! orders with calls the firmware has. The experiment's folder is the journal's (crate::journal).
//!
//! **Why "sequencer"**: a crate and a module of one name hide each other from the crate's root,
//! so with the crate called `experiment`, this module may not be `experiment.rs`.
//!
//! **One draft, the board's**: `experiment new` makes it, `experiment set` changes it, all or
//! none, and every client sees the same one, so that a page reloaded mid-setup, or a second
//! browser, reads it back with `experiment draft`. It is kept in RAM: a restart forgets it.
//!
//! **The base's conditions** (protocol.md, "The base") are read from its config.json on the
//! card's thread whenever a `set` names a base -- in the same read as its five numbers when
//! `copy_points=yes` copies them -- and kept with the base's id (the crate's
//! `check::base_conditions`). While that id is the draft's base, the check compares them with
//! today's, notes them while they are read, and warns why when they could not be; and Start
//! waits for the read, `busy`. A read the card's thread has not answered in 10 s is given up, as
//! `copy_points=yes` gives up waiting for the base's numbers, and warned of, naming that thread. A
//! set naming a base is refused while the card cannot take the read, as one with `copy_points=yes`
//! is; `base=-` drops them. Only a set reads them: a new draft names no base here, the last setup
//! not being read back, and no draft outlives a restart.
//!
//! **The card is its own thread's** (drivers/card.rs), and the main loop never waits on it:
//! `experiment list` is a card job that prints its own lines there, to the client that asked, as
//! `file list` does; `set ... copy_points=yes` asks the card's thread for the base's numbers,
//! `experiment start` for the experiment's folder and `experiment retry id=<id>` for an
//! interrupted one's config.json, each answered on a channel that a later pass reads
//! ([`Sequencer::pass`]), and only then is the command answered.
//!
//! **An error names its sub-command** (the pages' contract), as the `ok` line does: `error
//! experiment check code=no_draft text=...`. Replies carry no request's id, so the word after
//! `experiment` tells a page which of its requests failed.
//!
//! ## Start
//!
//! **`experiment start`** checks the draft again, as `experiment check` does, and prints the same
//! `check` lines; refused, it answers the first refusal (`no_clock`, `no_card`, `card_full`, else
//! `refused`); a refusal of the board's own -- the ESC armed, a recording or a download holding
//! the card, the base's conditions still being read -- comes first. Then the card is held against
//! downloads (web.rs), the folder's rows are taken from that moment (the journal: the command
//! itself is events.csv's first row), and a card job writes the running marker, then the folder,
//! README.txt, config.json and the CSV files' headers; once it answers, `ok experiment start
//! id=<id>`, or the job's error.
//!
//! ## The run: every step, in a dry run
//!
//! **The run is the crate's step machine** ([`Sequence`]), passed once a main-loop pass with what
//! the board saw ([`Observed`]): the telemetry record that closed, the window's recordings when
//! they come back, the motor's state and its stops, whether the card is idle and the recording
//! page on the glass. Its orders are carried out one by one, each with a call the firmware has.
//!
//! **A dry run goes the whole way** (protocol.md, "The dry run"): the silence; the arming; the
//! zeros, the ESC's idle draw averaged; each point's ramp, settle, dwell and save; the turns;
//! every sweep; the silence after; the end. Its ESC is armed at zero throttle only and its speeds
//! are the crate's simulated motor's (`Plant`), which the settle, the watch's speed rule, the
//! status line's `rpm` and the dwells' `rpm` read; every other reading -- the frames and the ESC's
//! answers, the supply and its idle draw, the microphones, the room -- is real, and every file and
//! line says it is a dry run.
//!
//! **The motor is reached through one handle** (motor.rs, `RunControl`), lent for each pass: this
//! module never holds the `Motor`, and **cannot turn it in a dry run** -- the handle's dry-run
//! arming holds the ESC at zero throttle until it is disarmed, whatever is asked of it after, and
//! a dry run's speeds go to the simulated motor, never to the ESC.
//!
//! **A run that is not a dry run ends after its silence** while [`REAL_RUNS`] is off: the silence
//! is recorded and kept, and where the step machine then orders the first sweep's arming, the
//! experiment ends instead, `event kind=ended` saying why, and nothing arms the ESC -- motor.rs
//! refuses such an arming itself while the switch is off.
//!
//! **Stops, waiting, Retry and End**: every stop -- a client's, the heartbeat's, a limit's, a rule
//! of the watch's, `trip`'s -- is the motor's, counted there; the step machine sees the count move
//! and the run waits, `event kind=stopped` carrying the banner. `experiment retry`, `experiment
//! end` and the console's `trip` hand their orders to the next pass, where the motor and the
//! recorder are lent, so each is answered before its orders are carried out; `experiment
//! retry id=<id>` reads an interrupted experiment back from the card and resumes it, refused
//! while the board records with other microphones' buses or offsets, or other vibration axes,
//! than it ran with (journal.rs; the crate's `members::resume_refusal`). **The card
//! stays held from Start until the run's last file is closed**, waiting included: one rule, the
//! experiment owns the card while it runs or waits, and no download beside a stopped run.
//!
//! **The supply's voltage is the run's** (protocol.md, "The supply"): the step machine keeps
//! the voltage the supply held steadily at Start (the crate's `supply::steady_voltage`), or the
//! one Retry by id read back -- refused while the supply holds none steadily, or one more than
//! 10 % from it (journal.rs) -- reads the supply's last second at every pass, and ends the run
//! when the supply holds at rest a voltage more than 10 % from it, the trigger's switches turned
//! (the crate's `supply::VoltageGuard`); config.json's `supply.voltage_mv` is its, and
//! `supply.setting_v` its label, the setting it is within 10 % of.
//!
//! **The experiment's state** -- `idle`, `running`, `waiting`, `done`, `ended`, and `interrupted`
//! after a boot that recovered one -- is read by `experiment state`, the `experiment` and
//! `experiment_state` readings and the status line, all from here. `file delete` asks
//! [`Sequencer::delete_refused`] whether a path is the running experiment's.

use std::fs;
use std::io;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

use experiment::check::{self, BaseConditions, Board, Conditions};
use experiment::json::{self, ExperimentMembers, Json, Resumption, Sensors, Supply};
// The three members the board reads itself, as it records with them: Retry by id's comparison.
use experiment::members::InUse;
use experiment::plant::Plant;
use experiment::points;
use experiment::sequence::{self, Begin, Sequence};
use experiment::supply::{self, Second};
use experiment::{
    draft, files, Aht20Read, Clock, ConfigState, Direction, DwellLine, EventKind, EventsRow, ExperimentState, Flags, HealthRow, Kind, Leg, Listened, Microphone, MotorSeen,
    MotorState, Observed, Order, Page, PointNumbers, Position, Progress, RecordingsBack, Refusal, RoomNoiseRecord, RoomRead, RunParameters, RunStatus, Save, Setup,
    SpeedSample, Telemetry, WaitReason, WatchRule, Window,
};

use crate::channels::{self, Receiver, TryRecvError};
use crate::config::{self, Config};
use crate::display::{self, RecordingShown, RunShown, Shown, StoppedShown};
use crate::drivers::card::{self, Card};
use crate::drivers::microphone;
use crate::drivers::{qmi8658, sdp810};
use crate::journal::{self, Device, Folder, Journal, Resumed, Saved};
use crate::lines::{self, Maybe};
use crate::motor::{self, RunControl};
use crate::parameters::Parameters;
use crate::psram::Block;
use crate::readings::{self, Aht20Reading, Room};
use crate::recorder::{self, Recorder, Recordings};
use crate::report;
use crate::tower;
use crate::web::{self, Recipients};

/// **The owner's switch for the first runs with the motor and the cell** (milestones M7 and M8).
/// Off, an experiment that is not a dry run records its silence and ends (`event kind=ended` says
/// so): nothing here arms the ESC for it, and motor.rs's `RunControl::arm_turning` refuses while
/// it is off, a second lock below this module. On, such a run arms to turn the motor and drives it
/// through its sweeps, its speeds to the ESC. A dry run goes the whole way either way, at zero
/// throttle. On since the first baseline on the motor alone, the owner's call once the cell was
/// calibrated and the motor had turned and stopped on the bench.
pub const REAL_RUNS: bool = true;

/// **The sub-commands and their arguments**, for `help` and a `syntax` error.
pub const USAGE: &str = "new kind=propeller|baseline | set <field>=<value> ... | draft | check | list | start | state | \
                         points [from=<n>] | retry [id=<id>] [inspected=yes] | end | note text=<text>";

/// What the error says when there is no draft yet.
const NO_DRAFT: &str = "no draft: experiment new kind=propeller|baseline makes one";

/// **How long a `set ... copy_points=yes` waits for the card's thread** to read the base: past
/// this, something long runs there (a `card test`, a large `file delete`), and the set is
/// refused `busy`, the draft as it was. A base named without it, its set answered at once, has
/// its conditions' read given up as long after, the check then warning that thread did not read
/// them.
const BASE_PATIENCE_US: i64 = 10_000_000;

/// **What `copy_points=yes` brings into the draft** (the crate's `draft::copy_points`): the base's
/// five numbers and `points_from`, the base they came from. The `set`'s reply names them.
const COPIED: [&str; 6] = ["start_rpm", "top_rpm", "step_up_rpm", "step_down_rpm", "down_offset_rpm", "points_from"];

/// **How long `experiment start` waits for the card's thread to take its folder's job**: past
/// this, something long runs there, and Start is refused `busy` -- but only while the job has not
/// begun, which a gate between the two threads settles (crate::journal, `GATE_WAITING`): a job
/// already making the folder is waited for, so that a folder never stands on the card for a Start
/// that was refused. Retry by id's job waits as long, by the same gate.
const START_PATIENCE_US: i64 = 10_000_000;

/// **How old a `listen` may be for Start to keep it: 15 minutes.** The last one answered within
/// this time before Start goes into config.json's `room_noise`, for information, as the room's
/// noise heard before starting; an older one may no longer be the room Start finds.
const LISTEN_KEPT_US: i64 = 900_000_000;

/// **The end of a run that is not a dry run, while [`REAL_RUNS`] is off**: `event kind=ended`'s
/// text and `experiment state`'s.
const SILENCE_ONLY: &str = "ended after its silence: real runs are off in this firmware, its REAL_RUNS switch, until the first runs \
                            with the motor and the cell, so the ESC was never armed; a dry run, dry_run=yes, runs every sweep";

/// **What `event kind=start` adds** to the crate's words for such a run.
const START_NOTE: &str = "; real runs are off in this firmware: it records its silence, then ends";

/// **The check's note for such a run**, among the findings, before Start.
const SILENCE_ONLY_NOTE: &str = "real runs are off in this firmware: this experiment will record its silence, then end, the ESC never \
                                 armed; dry_run=yes runs every sweep at zero throttle";

/// **README.txt's paragraph for such a run**, after its title, each line within its 100 columns.
const README_SILENCE_ONLY: &str = "Real runs are off in the firmware that made this folder: it recorded the silence, then ended the\n\
experiment, config.json's state ended, the ESC never armed and the motor never driven. points.csv\n\
holds the silence's row alone and audio/ its recordings; a dry run of the same setup runs every\n\
sweep, and the first runs with the motor and the cell turn real runs on.\n\n";

/// **How long a recording's save may take** before the card is taken for failed (`warning
/// card`) and the run ends after its window, the motor coasting and disarmed, rather than wait at
/// its point for a card's thread that is stuck: a 30 s dwell's three recordings, 13 MB, take 6.5 s
/// at the slowest 2 MB/s protocol.md measured ("Audio"), and this is more than twice that.
const SAVE_LIMIT_US: i64 = 15_000_000;

/// **The most `dwell` lines one `experiment points` answer gives**: 40 of about 170 bytes stay
/// under the 8 KB past which a browser's status lines would be dropped (web.rs), and the page asks
/// again from where the answer ended.
const POINTS_PER_ANSWER: usize = 40;

/// **The `dwell` lines kept for `experiment points`**: a slot of this many bytes each, its first
/// two the line's length, in one PSRAM block of [`DWELL_SLOTS`] slots -- 655,360 bytes, room for
/// 2,048 dwells, ten sweeps of 60 points a leg with their retries, which internal RAM, some 70 KB
/// free beside the Wi-Fi, could not spare.
const DWELL_SLOT_BYTES: usize = 320;
const DWELL_SLOTS: usize = 2048;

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
    /// The board's copy of the device's config.json, as read at boot or at a mount, and as
    /// `config set` and `save` last wrote it: the motor's lowest steady speed, the stand's modes;
    /// and the device's keys an experiment's config.json begins with.
    pub config: &'a Config,
    /// The card as its thread last published it, and the way to that thread.
    pub card: card::Status,
    pub card_jobs: Option<&'a card::Jobs>,
    /// Why the card may take no new work now, if it may not: a recording, a zero or an average
    /// holds it, the boot's mount has not ended, or a restart waits (console.rs, `card_busy`).
    pub card_busy: Option<&'static str>,
    /// Whether the mounted card's config.json has been read since its mount, and no `config set`
    /// or `save` is writing it: Start copies it.
    pub config_settled: bool,
    /// The wall clock, once a `time` line has set it: Unix milliseconds at boot, and the minutes
    /// east of UTC; and the same `time` line as config.json's `clock` dates it.
    pub wall: Option<(i64, i32)>,
    pub clock: Option<Clock>,
    /// The supply's voltage held at rest, in mV (motor.rs's `rest_mv`): Start's steady voltage
    /// and the check's comparison with a base read it.
    pub supply_rest_mv: Option<f32>,
    /// The propeller as the cell weighs it.
    pub weighed_mass_g: Option<f32>,
    /// Whether the ESC is armed: the silence needs it unarmed.
    pub armed: bool,
    /// Whether `arm` waits for a confirmed inspection (motor.rs): Retry asks for `inspected=yes`
    /// then, whatever the run's own stops say, or its arming would only be refused again.
    pub motor_inspection_needed: bool,
    /// Whether the recorder is idle: no `record` under way, none of its files being written,
    /// and every recording buffer home, which the silence's window waits for.
    pub recorder_idle: bool,
    /// **The last `listen` answered** (console.rs, `answer_listen`): when, µs since boot, and each
    /// position's level in [`Position::ALL`]'s order, `None` for its `-`. Start keeps one
    /// answered within [`LISTEN_KEPT_US`] in config.json's `room_noise`.
    pub last_listen: Option<(i64, [Option<f32>; 3])>,
    /// Who sent the command, `usb` or `browser3`, and its line as it came: events.csv's first row.
    pub asker: String,
    pub line: &'a str,
}

/// **What a pass of the run reads and drives**, lent by console.rs for one pass: the recorder,
/// which opens and collects the run's windows; the card's thread; the motor, through the one
/// handle an experiment has (motor.rs, `RunControl`); the device's config.json, for the
/// charger's current at an arming; and what the board sees now.
pub struct Live<'a> {
    pub recorder: &'a mut Recorder,
    pub card_jobs: Option<&'a card::Jobs>,
    pub motor: RunControl<'a>,
    pub config: &'a Config,
    /// The supply over the last second, in mV: config.json's at the end.
    pub supply_mv: Option<f32>,
    /// The supply's last second, its mean and its lowest: the guard on the experiment's voltage
    /// reads it (the crate's `supply::VoltageGuard`).
    pub supply_second: Option<Second>,
    /// The room's air as last read, with its count of reads.
    pub room: Room,
    /// **The AHT20's last reading, and how many there have been since boot**: while an
    /// experiment runs, the bus's owner measures it every 2 s for the run (sensors.rs,
    /// `aht20_for_run`), and the run tells a new reading by the count.
    pub aht20: Option<Aht20Reading>,
    pub aht20_reads: u32,
    /// The supply's voltage held at rest, in mV (motor.rs's `rest_mv`), for the band above 9 V on
    /// the run's pages and the charger's current at an arming.
    pub rest_mv: Option<f32>,
}

/// **The experiment as the board holds it**: the draft, a `set` waiting for its base's numbers,
/// a Start waiting for its folder, a Retry by id waiting for its config.json, the run, the last
/// experiment once it is over, and the run's `dwell` lines for `experiment points`.
pub struct Sequencer {
    /// The setup being drafted, the board's one copy; `None` before `experiment new`.
    draft: Option<Setup>,
    /// A `set ... copy_points=yes` waiting for the card's thread to read the base.
    base_read: Option<BaseRead>,
    /// The base's conditions, read when a `set` last named a base; `None` without one.
    base: Option<BaseKept>,
    /// `experiment start`, waiting for its folder.
    starting: Option<Starting>,
    /// `experiment retry id=<id>`, waiting for the interrupted experiment's config.json.
    resuming: Option<Resuming>,
    /// The experiment running or waiting, from its `ok` to its files closed.
    run: Option<Run>,
    /// The last experiment, once over: done, ended, or interrupted as the boot found it.
    last: Option<Last>,
    /// The experiment's folder on the card.
    journal: Journal,
    /// The running or last experiment's `dwell` lines, for `experiment points`.
    dwells: Dwells,
    /// The telemetry record that closed in this pass, for the run's next pass.
    record: Option<Telemetry>,
    /// A page of the run's changed, to be drawn at once (console.rs, `take_redraw`).
    redraw: bool,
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
    /// The card's thread's answer: the base's five numbers and its conditions, or why not.
    numbers: Receiver<Result<FromBase, Refused>>,
    /// Who asked: the reply goes to that client alone, from a pass.
    reply_to: Recipients,
    asked_us: i64,
}

/// **What `copy_points=yes` reads of the base**, on the card's thread, in one read of its
/// config.json: its five numbers, which the set waits for, and its conditions for the check, or
/// why they could not be read, which does not hold the set up.
struct FromBase {
    numbers: PointNumbers,
    conditions: Result<Conditions, String>,
}

/// **The base's conditions, kept with its id** (the crate's `check::BaseConditions`): read on the
/// card's thread when a `set` named the base, and handed to the check while that id is the draft's
/// base.
struct BaseKept {
    /// The base's id, as the set named it.
    id: String,
    /// Being read, read, or not read and why: what the check is handed.
    conditions: BaseConditions,
    /// The card job's answer, while it reads: the conditions, or why not.
    answer: Option<Receiver<Result<Conditions, String>>>,
    /// When the read was asked: one not answered within [`BASE_PATIENCE_US`] is given up.
    asked_us: i64,
}

/// **What an experiment's config.json says that the step machine does not hold**: the clock
/// that dates it and this boot's, which dates what this boot writes -- the same at Start, the new
/// boot's after Retry by id -- its start, the room's temperature and the supply's voltage then,
/// the propeller's strength limit, the speed cap, the sensors found, and each Retry by id's boot.
/// The supply's voltage is the step machine's, which ends the run when the supply moves from it
/// and learns it when Start had none (the crate's `supply::VoltageGuard`).
#[derive(Clone)]
struct Facts {
    clock: Clock,
    boot_clock: Clock,
    /// Its start in ISO 8601, as config.json's `started` says it.
    started: String,
    room_temperature_c: Option<f32>,
    start_mv: Option<u32>,
    strength_limit_rpm: Option<f32>,
    speed_cap_rpm: f32,
    sensors: Sensors,
    resumptions: Vec<Resumption>,
}

/// **`experiment start`, waiting for its folder**: the run it will be, the parameters it copied
/// (a dry run's simulated motor ramps as they say), and who asked.
///
/// **The step machine is boxed** here and in [`Run`], about 3.5 KB: `Box` keeps it on the heap
/// from its making on, so that handing it from Start to the run moves a pointer, not the machine
/// through the main task's stack.
struct Starting {
    sequence: Box<Sequence>,
    facts: Facts,
    parameters: RunParameters,
    reply_to: Recipients,
    answer: Receiver<Result<(), journal::Refused>>,
    /// The folder job's gate (crate::journal, `GATE_WAITING`).
    gate: Arc<AtomicU8>,
    asked_us: i64,
}

/// **`experiment retry id=<id>`, waiting for its config.json** (protocol.md, "After a stop or a
/// reset"): the experiment's id, whether the inspection was confirmed, this boot's clock, the
/// parameters in use, onto which the experiment's own go, and who asked, with the line for
/// events.csv.
struct Resuming {
    inspected: bool,
    clock: Clock,
    parameters: Parameters,
    reply_to: Recipients,
    asker: String,
    line: String,
    answer: Receiver<Result<Resumed, journal::Refused>>,
    gate: Arc<AtomicU8>,
    asked_us: i64,
}

/// **An experiment running or waiting**, from its `ok` to its files closed.
struct Run {
    sequence: Box<Sequence>,
    facts: Facts,
    /// **Whether it is a dry run**: the setup's, fixed at Start, by which every order to the motor
    /// is routed -- a dry run's speeds to the simulated motor, its arming at zero throttle only.
    dry_run: bool,
    /// A dry run's simulated motor (the crate's `Plant`); `None` for any other run.
    plant: Option<Plant>,
    /// A sweep's points, up and down, for the run page's progress.
    up_points: u32,
    down_points: u32,
    /// The open window's number, for its `recorded` and `saved` lines.
    recording: Option<u32>,
    /// The window's recordings, collected from the recorder and held until their save.
    collected: Option<Recordings>,
    /// A window the recorder could not open, and its end: its recordings come back empty then,
    /// so that the step machine closes it.
    refused_until_us: Option<i64>,
    /// A save on the card: its recording's number, the channel its recordings come home on, and
    /// when it was sent; whether it has been taken for failed, past [`SAVE_LIMIT_US`].
    saving: Option<(u32, Receiver<Saved>, i64)>,
    save_overdue: bool,
    /// The run's page on the screen.
    page: Option<RunPage>,
    /// The page changed: drawn at once.
    redraw: bool,
    /// The room's reads seen, to tell a new one.
    room_reads: u32,
    /// The AHT20's readings seen, to tell a new one, as the room's.
    aht20_reads: u32,
    /// The vibration's 50 ms blocks seen, by the tower's count: only later ones go to the watch.
    vibration_blocks_seen: u64,
    /// **Orders a command gave** -- Retry's, End's, `trip`'s -- carried out at the next pass's
    /// start, where the motor and the recorder are lent: a pass later, about a millisecond.
    deferred: Vec<Order>,
    /// Retry heard `inspected=yes`: the motor's inspection latch is cleared before its arming.
    confirm_inspection: bool,
    /// The motor's counts as the run last saw them: its stops, and its armings that failed.
    stops_seen: u32,
    arming_failures_seen: u32,
    /// An arming or a speed the motor refused, told to the step machine in the next pass.
    arm_failed: Option<Refusal>,
    speed_failed: Option<Refusal>,
    /// The run's own flags -- `dry_run`, `watch_armed`, `in_range`, `near_power` -- as its last
    /// telemetry period left them.
    flags: Flags,
    /// The words of `event kind=done` or `kind=ended`, for `experiment state` once it is over.
    end_words: Option<String>,
    /// Whether the step machine ordered the marker removed already.
    marker_removed: bool,
    /// A run that is not a dry run ended after its silence, real runs off: config.json names no
    /// sweep begun.
    silence_only: bool,
    /// Once the run is over: its files are being closed.
    ended: Option<Ended>,
}

/// **The run's page on the screen**: the recording page, with the number display.rs gave it; the
/// run page, made afresh each status period; or the stopped page.
enum RunPage {
    Recording(u32, RecordingShown),
    Run,
    Stopped(StoppedShown),
}

/// **A run that is over**, its last files being written: its state in config.json, its words,
/// when it ended and the supply then, whether the marker is removed, and whether the report has
/// been asked for, or passed over ([`Run::close`]).
struct Ended {
    state: ConfigState,
    text: String,
    at_us: i64,
    end_mv: Option<u32>,
    marker_removed: bool,
    reported: bool,
}

/// **The last experiment, once over**: what `experiment state` and the readings say of it.
struct Last {
    id: String,
    kind: Option<Kind>,
    name: Option<String>,
    state: ConfigState,
    text: String,
    dry_run: Option<bool>,
    /// The last stop's reason and value, as `experiment state` gives them.
    stop: Option<(String, String)>,
    /// Whether it ran in this boot: a note may then still go into its events.csv, its times
    /// dated by this boot's clock.
    this_boot: bool,
}

/// **The run's `dwell` lines**, for `experiment points`: in PSRAM, a fixed slot each, so that the
/// n-th is found without a search. Kept from Start, or Retry by id, until the next.
struct Dwells {
    block: Option<Block>,
    count: usize,
}

impl Dwells {
    /// The block, made once at boot: a run never allocates PSRAM. Without PSRAM there is none,
    /// and `experiment points` answers none.
    fn new() -> Dwells {
        Dwells { block: Block::allocate(DWELL_SLOT_BYTES * DWELL_SLOTS), count: 0 }
    }

    /// None kept: a new experiment's.
    fn clear(&mut self) {
        self.count = 0;
    }

    /// **A line kept** in the next slot: its length in two bytes, then its bytes. A line longer
    /// than a slot, or past the last slot, is not kept: its row is in points.csv all the same.
    fn push(&mut self, line: &str) {
        let Some(block) = self.block.as_mut() else {
            return;
        };
        let bytes = line.as_bytes();
        if self.count >= DWELL_SLOTS || bytes.len() > DWELL_SLOT_BYTES - 2 {
            return;
        }
        let start = self.count * DWELL_SLOT_BYTES;
        let slot = &mut block.bytes_mut()[start..start + DWELL_SLOT_BYTES];
        // `to_le_bytes` gives the length's two bytes, low first.
        slot[..2].copy_from_slice(&(bytes.len() as u16).to_le_bytes());
        slot[2..2 + bytes.len()].copy_from_slice(bytes);
        self.count += 1;
    }

    /// **The `index`-th line kept**, from 0; `None` past the last.
    fn line(&self, index: usize) -> Option<&str> {
        let Some(block) = self.block.as_ref() else {
            return None;
        };
        if index >= self.count {
            return None;
        }
        let start = index * DWELL_SLOT_BYTES;
        let slot = &block.bytes()[start..start + DWELL_SLOT_BYTES];
        let length = u16::from_le_bytes([slot[0], slot[1]]) as usize;
        // The bytes were a `str` when kept: `from_utf8` checks it again rather than trust memory.
        match std::str::from_utf8(&slot[2..2 + length]) {
            Ok(line) => Some(line),
            Err(_) => None,
        }
    }
}

impl Sequencer {
    /// No draft, nothing running: the board after a start. The journal's PSRAM and the dwell
    /// lines' are taken now.
    pub fn new() -> Sequencer {
        Sequencer {
            draft: None,
            base_read: None,
            base: None,
            starting: None,
            resuming: None,
            run: None,
            last: None,
            journal: Journal::new(),
            dwells: Dwells::new(),
            record: None,
            redraw: false,
        }
    }

    /// **`experiment <sub> [arguments]`**: each sub-command to its handler.
    pub fn command(&mut self, rest: &str, context: &Context) {
        // The sub-command, then its arguments: `split_once` cuts at the first space.
        let (sub, arguments) = match rest.trim().split_once(' ') {
            Some((sub, arguments)) => (sub, arguments.trim()),
            None => (rest.trim(), ""),
        };
        // A `match` arm with a guard: taken only when the `if` after the pattern holds. An
        // experiment that runs or waits owns the draft and the card: these wait for its end.
        match sub {
            "new" | "set" | "list" | "start" if self.running() => {
                refuse(sub, "experiment_running", "an experiment runs or waits: this waits for its end");
            }
            "new" => self.new_draft(arguments, context),
            "set" => self.set(arguments, context),
            "draft" => self.show_draft(),
            "check" => self.check(context),
            "list" => list(context),
            "start" => self.start(context),
            "state" => self.show_state(),
            "points" => self.points(arguments),
            "retry" => self.retry(arguments, context),
            "end" => self.end(arguments, context),
            "note" => self.note(arguments, context),
            // No sub-command this firmware or protocol.md knows: the word is not repeated, as it
            // may be anything, a `key=value` included.
            _ => lines::error("experiment", "syntax", &format!("experiment {USAGE}")),
        }
    }

    /// **Once a pass**: a waiting `set` answered once the card's thread has read its base, and the
    /// base's conditions taken once read, or given up; Start answered once its folder is made,
    /// Retry by id once its config.json is read; the run moved on one step; the journal's rows
    /// written when they may be.
    pub fn pass(&mut self, now_us: i64, live: &mut Live) {
        self.answer_base_read(now_us);
        self.take_base_conditions(now_us);
        self.answer_start(now_us, live);
        self.answer_resume(now_us, live);
        let record = self.record.take();
        // `as_mut` lends the run inside the `Option` mutably; the journal and the dwell lines are
        // other fields, which Rust lets be lent beside it.
        let closed = match self.run.as_mut() {
            Some(run) => {
                let closed = run.pass(now_us, record, live, &mut self.journal, &mut self.dwells);
                // `std::mem::take` answers the flag and leaves `false` in its place.
                self.redraw |= std::mem::take(&mut run.redraw);
                closed
            }
            None => None,
        };
        if let Some(last) = closed {
            self.run = None;
            self.last = Some(last);
            self.redraw = true;
        }
        // Quiet while a window is open or about to open, and while a run that is over writes its
        // last rows itself: the journal's own timer writes nothing then.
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

    /// **The board's health, once a second** (health.rs): health.csv's row while a folder is open,
    /// a dry run's too, from Start to the run's last rows. The step machine never reads it.
    pub fn health(&mut self, row: &HealthRow) {
        self.journal.health(row);
    }

    /// **An experiment the boot's recovery found interrupted**: the last experiment from now on.
    pub fn recovered(&mut self, recovered: journal::Recovered) {
        self.last = Some(Last {
            id: recovered.id,
            kind: recovered.kind,
            name: recovered.name,
            state: ConfigState::Interrupted,
            text: recovered.text,
            dry_run: recovered.dry_run,
            stop: None,
            this_boot: false,
        });
    }

    /// **Whether an experiment runs**: Start or Retry by id waiting for the card, the run, waiting
    /// after a stop or not, or its last files being written. It owns the card, the draft and the
    /// screen meanwhile.
    pub fn running(&self) -> bool {
        self.starting.is_some() || self.resuming.is_some() || self.run.is_some()
    }

    /// **Whether the run's clients are judged for its heartbeat** (protocol.md, "Limits": in an
    /// experiment, the last live client lost): while it runs, not while it waits after a stop or
    /// once it is over, when nothing turns that a stop would stop (console.rs, `heartbeat`), and
    /// not in the silence after, where the ESC is disarmed and nothing is left to arm: a browser
    /// closed after the last dwell stops nothing. One end is judged all the same: a card that
    /// failed at speed, whose run has ended but still drives its motor down to the start, which a
    /// lost client then stops at once. The step machine says which (its own `heartbeat_judged`).
    pub fn heartbeat_judged(&self) -> bool {
        match &self.run {
            Some(run) => run.ended.is_none() && run.sequence.heartbeat_judged(),
            None => false,
        }
    }

    /// **The experiment's state**, for `experiment state`, the `experiment_state` reading and the
    /// status line: `running`, `waiting`, `done` or `ended` as the step machine says, the end's
    /// state as soon as it is decided, `interrupted` for one the boot recovered, `idle` before
    /// any. Words of the crate's `ExperimentState`, and of `ConfigState` for the one it lacks,
    /// `interrupted`, which is the same word.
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

    /// **The status line's `phase`** while running.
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

    /// **The status line's experiment fields** while a run goes (the crate's `RunStatus`):
    /// `None` before, and once it is over, when the status line names the last experiment and
    /// its state alone.
    pub fn run_status(&self, now_us: i64) -> Option<RunStatus> {
        let Some(run) = self.run.as_ref() else {
            return None;
        };
        if run.ended.is_some() {
            return None;
        }
        Some(run.sequence.status(now_us))
    }

    /// **The run's own flags** for the telemetry and status lines: `dry_run`, `watch_armed`,
    /// `in_range`, `near_power`; none outside a run.
    pub fn flags(&self) -> Flags {
        match &self.run {
            Some(run) if run.ended.is_none() => run.flags,
            _ => Flags::none(),
        }
    }

    /// **The telemetry line's `recording`**: the recording in progress, the silence the first.
    pub fn recording(&self) -> Option<u32> {
        match &self.run {
            Some(run) => run.sequence.recording(),
            None => None,
        }
    }

    /// **The experiment's page on the screen**, while it has one: quiet through a zero, which
    /// keeps the last picture; the recording page before a window and through it; the run page,
    /// its measured part left for console.rs to fill; the stopped page. `None` leaves the screen
    /// to the console: before the run's first page, and once it is over.
    pub fn shown(&self, now_us: i64) -> Option<Shown> {
        let Some(run) = self.run.as_ref() else {
            return None;
        };
        if run.ended.is_some() {
            return None;
        }
        match run.sequence.state() {
            ExperimentState::Done | ExperimentState::Ended => return None,
            ExperimentState::Idle | ExperimentState::Running | ExperimentState::Waiting => {}
        }
        let quiet = run.sequence.quiet();
        match (&run.page, quiet) {
            // Drawn before its window, and left on the glass through it.
            (Some(RunPage::Recording(_, shown)), _) => Some(Shown::Recording(shown.clone())),
            // A zero, or the window a stop left open: no update inside it.
            (_, true) => Some(Shown::Quiet),
            (Some(RunPage::Stopped(shown)), false) => Some(Shown::Stopped(shown.clone())),
            (Some(RunPage::Run), false) => Some(Shown::Run(run.run_shown(now_us))),
            (None, false) => None,
        }
    }

    /// **Whether a page of the run's changed since the last look**, to be drawn at once.
    pub fn take_redraw(&mut self) -> bool {
        std::mem::take(&mut self.redraw)
    }

    /// **Why `file delete path=<path>` may not run**, if it may not: the path is the folder of
    /// the experiment that runs, a file inside it, or a folder that holds it (protocol.md, `file
    /// delete`: "never the running experiment").
    pub fn delete_refused(&self, path: &str) -> Option<String> {
        let id = match (&self.starting, &self.run) {
            (Some(starting), _) => starting.sequence.id(),
            (None, Some(run)) => run.sequence.id(),
            // Retry by id holds the card while it reads the folder back; `file` waits for it
            // with every other card command (`experiment_running`).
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
            Ok(from_base) => {
                // The base's numbers into the draft the set left, which then becomes the draft.
                let mut changed = waiting.draft;
                draft::copy_points(&mut changed, &waiting.base_id, &from_base.numbers);
                let fields = set_reply(&changed, &waiting.named, true);
                lines::to(waiting.reply_to, || answer("set", &fields));
                self.draft = Some(changed);
                // Its conditions, from the same read: the check's from now on.
                self.base = Some(BaseKept {
                    id: waiting.base_id,
                    conditions: conditions_of(from_base.conditions),
                    answer: None,
                    asked_us: waiting.asked_us,
                });
            }
            Err((code, text)) => lines::to(waiting.reply_to, || refuse("set", code, &text)),
        }
    }

    /// **The base's conditions taken** once the card's thread has read them: compared by the
    /// check from then on, or the reason they could not be read warned of. A read not answered in
    /// [`BASE_PATIENCE_US`] is given up, as `copy_points=yes` gives up waiting for the numbers,
    /// so that neither the check's note nor Start's `busy` lasts while something long holds that
    /// thread: the check then warns it did not read them, and Start may go.
    fn take_base_conditions(&mut self, now_us: i64) {
        let Some(kept) = self.base.as_mut() else {
            return;
        };
        let Some(answer) = kept.answer.as_ref() else {
            return;
        };
        let conditions = match answer.try_recv() {
            Ok(read) => conditions_of(read),
            // Not answered yet, and within its patience: asked again at the next pass.
            Err(TryRecvError::Empty) if now_us - kept.asked_us < BASE_PATIENCE_US => return,
            Err(TryRecvError::Empty) => BaseConditions::Unread(format!(
                "the card's thread did not read its config.json in {} s: something long runs there; name the base again to read it",
                BASE_PATIENCE_US / 1_000_000
            )),
            // The job dropped unanswered: the card's thread is gone.
            Err(TryRecvError::Disconnected) => BaseConditions::Unread("the card's thread went without reading its config.json".to_string()),
        };
        // `answer` is no longer used here, so its borrow of `kept` has ended and `kept` may change.
        // Dropping the channel's receiving end lets a job still queued there answer no one.
        kept.conditions = conditions;
        kept.answer = None;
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
                // A new experiment's points: the last one's are no longer asked for.
                self.dwells.clear();
                self.run = Some(Run::new(starting.sequence, starting.facts, &starting.parameters, false, now_us, live));
            }
            Err((code, text)) => {
                lines::to(starting.reply_to, || refuse("start", code, &text));
                self.journal.close();
                web::release_card();
            }
        }
    }

    /// **Retry by id answered** once the card's thread has read the interrupted experiment back:
    /// the run resumed and `ok experiment retry`; or the job's error, and the card given back. A
    /// job that has not begun in [`START_PATIENCE_US`] is given up, through the gate, as Start's.
    fn answer_resume(&mut self, now_us: i64, live: &Live) {
        let Some(resuming) = self.resuming.as_ref() else {
            return;
        };
        let outcome = match resuming.answer.try_recv() {
            Ok(outcome) => outcome,
            Err(TryRecvError::Empty) => {
                if now_us - resuming.asked_us < START_PATIENCE_US {
                    return;
                }
                match resuming.gate.compare_exchange(journal::GATE_WAITING, journal::GATE_GIVEN_UP, Ordering::AcqRel, Ordering::Acquire) {
                    Ok(_) => Err((
                        "busy",
                        format!(
                            "the card's thread did not take the job in {} s: something long runs there; nothing was resumed",
                            START_PATIENCE_US / 1_000_000
                        ),
                    )),
                    Err(_) => return,
                }
            }
            Err(TryRecvError::Disconnected) => Err(("no_card", "the card's thread went without reading the experiment back".to_string())),
        };
        let Some(resuming) = self.resuming.take() else {
            return;
        };
        match outcome {
            Ok(resumed) => self.resume(resuming, resumed, now_us, live),
            Err((code, text)) => {
                lines::to(resuming.reply_to, || refuse("retry", code, &text));
                web::release_card();
            }
        }
    }

    /// **The interrupted experiment resumed** (protocol.md, "After a stop or a reset"): its own
    /// config.json read back -- its setup, how far it went, its stops, its weighed mass and the
    /// room's noise -- and the step machine begun from them, the interrupted sweep from its start
    /// as its next attempt, or the silence first when none was kept, or the silence after alone
    /// when every sweep was done, or done at once when that was kept too. **It runs with the
    /// values it started with**: its config.json's parameters, put onto those in use, for its
    /// rules and its config.json, and only the microphones it still recorded; and its buses,
    /// offsets and axes, which are those in use, as the job refuses a retry with others. Its
    /// folder is opened again, the marker written by the job, and config.json gains this boot's
    /// `resumptions` entry at the first pass.
    fn resume(&mut self, resuming: Resuming, resumed: Resumed, now_us: i64, live: &Live) {
        let Resumed { members, device } = resumed;
        let mut parameters = resuming.parameters.clone();
        let problems = device.apply(&mut parameters, false, &[]);
        if !problems.is_empty() {
            lines::warning("config", &format!("{}'s config.json: {}; those keep the values in use", members.id, problems.join("; ")));
        }
        // The offsets it started with, its own config.json's, as for every other value.
        let mut run_parameters = run_parameters(&parameters, &device);
        // `retain` keeps the items for which the closure answers true, in order.
        run_parameters.microphones.retain(|microphone| members.microphones.contains(&microphone.position));
        let begin = Begin {
            id: members.id.clone(),
            setup: members.setup.clone(),
            parameters: run_parameters.clone(),
            vibration: tower::running().1,
            now_us,
            resume: Some(members.progress),
            stops: members.stops.clone(),
            weighed_mass_g: members.weighed_mass_g,
            // config.json's `room_noise` read back whole: the listen before Start, carried as it
            // was; the silence's levels, which the silence after is compared with; and the
            // silence after's, when it was kept, so that a run found done but for its last writes
            // keeps them and their floor.
            room_noise: members.room_noise,
            // The voltage it ran at -- an older config.json's setting × 1000 -- which a voltage
            // held at rest more than 10 % from it ends at once.
            supply_voltage_mv: supply::kept_voltage_mv(members.supply.voltage_mv, members.supply.setting_v),
        };
        let sequence = Box::new(Sequence::new(begin));
        // Where the resumed run begins, asked before its first pass, as config.json's
        // `resumptions` keeps it: the sweep and attempt it runs, (0, 0) for the silence, the sweep
        // after the last with 0 for the silence after, or with 1 when nothing is left to run.
        let (sweep, attempt) = sequence.resumes_at();
        let mut resumptions = members.resumptions.clone();
        resumptions.push(Resumption {
            time_us: now_us,
            sweep,
            attempt,
            stops: members.stops.len() as u32,
            clock: Some(resuming.clock.clone()),
        });
        let clock = match &members.clock {
            Some(clock) => clock.clone(),
            None => resuming.clock.clone(),
        };
        let facts = Facts {
            clock,
            boot_clock: resuming.clock.clone(),
            started: members.started.clone(),
            room_temperature_c: members.room_temperature_c,
            start_mv: members.supply.start_mv,
            strength_limit_rpm: members.strength_limit_rpm,
            speed_cap_rpm: members.speed_cap_rpm,
            sensors: members.sensors.clone(),
            resumptions,
        };
        let kv_source = device.kv_source();
        let device = Arc::new(Device { config: device, parameters, kv_source });
        // The folder's rows from now on, appended to its files: the command first, which came
        // before the folder was open.
        self.journal.open(&members.id, device, now_us);
        self.journal.made();
        self.journal.command(now_us, &resuming.asker, &resuming.line);
        self.dwells.clear();
        let mut run = Run::new(sequence, facts, &run_parameters, resuming.inspected, now_us, live);
        // A run that may have been turning when the board reset asked for the inspection whatever
        // its stops said (crate::journal, `resume_folder`): its confirmation said at the first
        // pass, as the step machine says one its stops asked for. The crate's rule, as the
        // journal's: from the last sweep's zero after on, the ESC is disarmed.
        let may_have_turned = sequence::may_have_turned(&members.setup, &members.progress);
        if resuming.inspected && may_have_turned && !sequence::inspection_needed(&members.stops) {
            run.deferred.push(Order::Event { kind: EventKind::Inspected, text: "the propeller was inspected".to_string() });
        }
        self.run = Some(run);
        lines::to(resuming.reply_to, || answer("retry", ""));
    }

    /// **`experiment new kind=propeller|baseline`**: a new draft, every field at its default (the
    /// crate's `draft::new`), the dwell from the parameter `dwell_s` and the vibration's watch and
    /// ceiling from the kept parameters of their names. It replaces any draft there was.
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
        self.draft = Some(draft::new(kind, context.parameters.dwell_s, context.parameters.vibration_limits(), None));
        // Such a draft names no base, so the conditions kept for the last one's go: a read still
        // under way answers no one, its channel dropped with them.
        self.base = None;
        answer("new", "");
    }

    /// **`experiment set <field>=<value> ...`**: the crate's `draft::set`, all or none, and a
    /// reply naming each field as the draft now holds it. With `copy_points=yes` the base's five
    /// numbers are read from its config.json first, on the card's thread, its conditions in the
    /// same read, and the set is answered once they have come ([`Sequencer::pass`]); a base named
    /// without it has its conditions read there after the reply.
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
            // **A base named** -- `base=<id>`, the same one again included -- has its conditions
            // read afresh on the card's thread, for the check: the set is answered now and the
            // read comes later ([`Sequencer::pass`]), or the set is refused, the draft as it was,
            // when the card cannot take the read now, as with `copy_points=yes`. `base=-` drops
            // the kept ones; a set that names no base leaves them as they are.
            let base_named = named.iter().any(|(field, _)| field == "base");
            match (&changed.base, base_named) {
                (Some(base_id), true) => {
                    let Some(reading) = ask_conditions(base_id, context) else {
                        return;
                    };
                    self.base = Some(BaseKept {
                        id: base_id.clone(),
                        conditions: BaseConditions::Reading,
                        answer: Some(reading),
                        asked_us: lines::now_us(),
                    });
                }
                (None, _) => self.base = None,
                (Some(_), false) => {}
            }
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
        let (reply, numbers) = channels::channel();
        let wanted = base_id.clone();
        // `move` gives the closure its own `reply` and `wanted`: it runs later, on the card's
        // thread, long after this function has returned.
        let sent = jobs.send(move |card: &mut Card| {
            // The main loop may have stopped waiting: nothing to do then.
            let _ = reply.send(read_base(card, &wanted));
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
    /// first, then with a base whose conditions are read an `item condition` line for each, beside
    /// today's, and the reply with their counts, the plan's figures and the setup page's limits.
    /// The crate decides everything; this hands it the parameters and the board as they are, and
    /// adds a note of its own for a run that is not a dry run while real runs are off.
    fn check(&self, context: &Context) {
        let Some(setup) = self.draft.as_ref() else {
            refuse("check", "no_draft", NO_DRAFT);
            return;
        };
        let parameters = run_parameters(context.parameters, context.config);
        let board = board(context, self.base_for(setup));
        let checked = check::check(setup, &parameters, &board);
        let limits = check::limits(setup, &parameters, &board);
        for line in check_lines(setup, &checked) {
            lines::say!("{line}");
        }
        // The dates as days at the offset of the `time` line in force, UTC's before one.
        let utc_offset_min = match context.wall {
            Some((_, utc_offset_min)) => utc_offset_min,
            None => 0,
        };
        for line in check::condition_lines(setup, &board, utc_offset_min) {
            lines::say!("{line}");
        }
        answer("check", &format!("{} {}", checked.reply_fields(), limits.reply_fields()));
    }

    /// **The base's conditions for the check**: the kept ones while they are the draft's base's --
    /// being read, read, or not read and why; `None` without a base.
    fn base_for(&self, setup: &Setup) -> Option<BaseConditions> {
        match (&setup.base, &self.base) {
            (Some(id), Some(kept)) if *id == kept.id => Some(kept.conditions.clone()),
            _ => None,
        }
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
        // Its config.json copies the device's: not before the card's own has been read, nor while
        // a `config set` or a `save` is still writing it.
        if context.card.mounted && !context.config_settled {
            refuse("start", "busy", "the card's config.json is still being read or written");
            return;
        }
        // Nor before the base's has been read, which the check compares today's conditions with.
        let base = self.base_for(setup);
        if let Some(BaseConditions::Reading) = base {
            refuse("start", "busy", "the base's conditions are still being read from its config.json: start once they have come");
            return;
        }
        let parameters = run_parameters(context.parameters, context.config);
        let board = board(context, base);
        let checked = check::check(setup, &parameters, &board);
        let limits = check::limits(setup, &parameters, &board);
        let check_lines = check_lines(setup, &checked);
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
        // Held from now until the run's last file is closed, waiting after a stop included: no
        // download reads the card while it records and writes (web.rs, "the card").
        if !web::hold_card() {
            refuse("start", "busy", "a download from the card runs: start once it has ended");
            return;
        }
        let now = lines::now_us();
        let id = files::experiment_id(&files::local_time(&clock, now), &setup.name, setup.dry_run);
        let (supply_mv, room, supply_second, newest_mv) = {
            let shared = readings::lock();
            (shared.supply_mv(now), shared.room, shared.supply_second(now), shared.newest_supply_mv())
        };
        let facts = Facts {
            clock: clock.clone(),
            boot_clock: clock.clone(),
            started: files::iso_8601(&clock, now),
            room_temperature_c: room.temperature_c,
            start_mv: millivolts(supply_mv),
            strength_limit_rpm: limits.strength_limit_rpm,
            speed_cap_rpm: setup.points.top_rpm * sequence::SPEED_CAP_SHARE,
            sensors: sensors_at_start(&room),
            resumptions: Vec::new(),
        };
        let weighed_mass_g = match context.weighed_mass_g {
            Some(mass_g) => Some(mass_g as f64),
            None => None,
        };
        let begin = Begin {
            id: id.clone(),
            setup: setup.clone(),
            parameters: parameters.clone(),
            vibration: tower::running().1,
            now_us: now,
            resume: None,
            stops: Vec::new(),
            weighed_mass_g,
            room_noise: RoomNoiseRecord {
                listen: kept_listen(context.last_listen, now),
                // None yet: the silences measure them.
                silence_dba: [None; 3],
                silence_after_dba: [None; 3],
                floor_dba: [None; 3],
            },
            // The voltage the supply holds steadily now -- the second steady, motor.rs's voltage
            // at rest and the newest reading within 2 % of its mean -- near a setting or not: the
            // run keeps it, and ends when the supply holds one more than 10 % from it at rest. A
            // switch turned just before Start gives none, and the run takes the first voltage
            // the supply then holds at rest.
            supply_voltage_mv: supply::steady_voltage(context.supply_rest_mv, supply_second, newest_mv),
        };
        let sequence = Box::new(Sequence::new(begin));
        // The one copy of the device's part, shared by the journal and the folder's job
        // (journal.rs, `Device`).
        let device = Arc::new(Device {
            config: context.config.clone(),
            parameters: context.parameters.clone(),
            kv_source: context.config.kv_source(),
        });
        // The folder's rows from now on: this command first, then the check's lines, which the
        // operator accepted, then every line until its end.
        self.journal.open(&id, Arc::clone(&device), now);
        self.journal.command(now, &context.asker, context.line);
        for line in &check_lines {
            self.journal.kept_reply(now, &context.asker, line);
        }
        let members = members_of(&sequence, &facts, ConfigState::Running, None, false);
        // README.txt's text is made by the job, once the folder is on the card: `readme` is
        // handed over as the function itself, not its 14 KB of text (journal.rs, `Folder`).
        let folder = Folder { id, readme, device, members };
        let gate = Arc::new(AtomicU8::new(journal::GATE_WAITING));
        match self.journal.make_folder(folder, gate.clone(), Some(jobs)) {
            Some(answer) => {
                self.starting = Some(Starting { sequence, facts, parameters, reply_to: lines::reply_to(), answer, gate, asked_us: now });
            }
            None => {
                self.journal.close();
                web::release_card();
                refuse("start", "no_card", "the card's thread is not running");
            }
        }
    }

    /// **`experiment state`**: the running or last experiment, for a page that joins late -- its
    /// id, its state, its phase while it runs, its kind and name, whether it is a dry run, the
    /// last stop's reason and value, and `text`: the stop's banner while it waits, or, once it is
    /// over, the words that ended it; `-` for each it does not have.
    fn show_state(&self) {
        let (kind, name, text, dry_run, stop) = match (&self.run, &self.last) {
            (Some(run), _) => {
                let setup = run.sequence.setup();
                let text = match &run.ended {
                    Some(ended) => Some(ended.text.clone()),
                    None => run.sequence.banner(),
                };
                (Some(setup.kind), Some(setup.name.clone()), text, Some(setup.dry_run), last_stop(&run.sequence))
            }
            (None, Some(last)) => (last.kind, last.name.clone(), Some(last.text.clone()), last.dry_run, last.stop.clone()),
            (None, None) => (None, None, None, None, None),
        };
        let kind_word = match kind {
            Some(kind) => Some(kind.word()),
            None => None,
        };
        let dry_run_word = match dry_run {
            Some(true) => Some("yes"),
            Some(false) => Some("no"),
            None => None,
        };
        let (stop_reason, stop_value) = match stop {
            Some((reason, value)) => (Some(reason), Some(value)),
            None => (None, None),
        };
        let fields = format!(
            "id={} state={} phase={} kind={} name={} dry_run={} stop_reason={} stop_value={} text={}",
            Maybe(self.experiment()),
            self.state_word(),
            Maybe(self.phase()),
            Maybe(kind_word),
            Maybe(name),
            Maybe(dry_run_word),
            Maybe(stop_reason),
            Maybe(stop_value),
            Maybe(text)
        );
        answer("state", &fields);
    }

    /// **`experiment points [from=<n>]`**: the running or last experiment's `dwell` lines from the
    /// n-th, counted from 0 in the order they came, at most [`POINTS_PER_ANSWER`], to the client
    /// that asked alone, then `ok experiment points count=<n>`, the lines in this answer: a page
    /// that joined late asks again from where it got to, until an answer brings none. Kept since
    /// this boot's Start or Retry by id; an experiment resumed after a reset has its earlier
    /// boots' points in its points.csv.
    fn points(&self, arguments: &str) {
        let fields = match lines::fields(arguments) {
            Some(fields) => fields,
            None => {
                refuse("points", "syntax", "experiment points [from=<n>]");
                return;
            }
        };
        let mut from: usize = 0;
        for (key, value) in fields {
            match (key, value.parse::<usize>()) {
                ("from", Ok(place)) => from = place,
                _ => {
                    refuse("points", "bad_argument", &format!("{key}={value}: experiment points [from=<n>], n a dwell's place from 0"));
                    return;
                }
            }
        }
        let mut count = 0;
        while count < POINTS_PER_ANSWER {
            let Some(line) = self.dwells.line(from + count) else {
                break;
            };
            lines::emit_reply(line);
            count += 1;
        }
        answer("points", &format!("count={count}"));
    }

    /// **`experiment retry [id=<id>] [inspected=yes]`** (protocol.md, "After a stop or a reset"):
    /// without an id, the run waiting after a stop runs its stopped sweep again from its start;
    /// with one, an interrupted experiment resumes from its interrupted sweep. `inspected=yes`
    /// confirms the propeller's inspection, where a stop asked for one.
    fn retry(&mut self, arguments: &str, context: &Context) {
        let fields = match lines::fields(arguments) {
            Some(fields) => fields,
            None => {
                refuse("retry", "syntax", "experiment retry [id=<id>] [inspected=yes]");
                return;
            }
        };
        let mut id: Option<String> = None;
        let mut inspected = false;
        for (key, value) in fields {
            match (key, value) {
                ("id", value) => id = Some(value.to_string()),
                ("inspected", "yes") => inspected = true,
                _ => {
                    refuse("retry", "bad_argument", &format!("{key}={value}: experiment retry [id=<id>] [inspected=yes]"));
                    return;
                }
            }
        }
        if self.base_read.is_some() || self.starting.is_some() || self.resuming.is_some() {
            refuse("retry", "busy", "the card's thread has a set, a Start or a retry of an experiment to answer first");
            return;
        }
        match id {
            Some(id) => self.retry_by_id(&id, inspected, context),
            None => self.retry_waiting(inspected, context),
        }
    }

    /// **Retry after a stop**: the step machine's own Retry, its orders carried out at the next
    /// pass. The motor's latch is asked about first: `arm` refuses after a limit's stop until the
    /// inspection is confirmed, whatever the run's own stops say -- a stop before the run, an
    /// arming the run saw refused -- and an arming refused again would only wait again.
    fn retry_waiting(&mut self, inspected: bool, context: &Context) {
        let Some(run) = self.run.as_mut() else {
            let text = match &self.last {
                Some(last) if last.state == ConfigState::Interrupted => format!(
                    "no experiment waits after a stop: {} was interrupted by a reset, and experiment retry id={} resumes it",
                    last.id, last.id
                ),
                _ => "no experiment waits after a stop".to_string(),
            };
            refuse("retry", "refused", &text);
            return;
        };
        if run.ended.is_some() {
            refuse("retry", "refused", "the experiment is over: retry acts on one waiting after a stop");
            return;
        }
        if !run.deferred.is_empty() {
            refuse("retry", "busy", "the last command's orders are still being carried out");
            return;
        }
        if context.motor_inspection_needed && !inspected {
            refuse("retry", "inspection_needed", "unplug the charger, inspect the propeller, then retry with inspected=yes");
            return;
        }
        match run.sequence.retry(inspected, lines::now_us()) {
            Ok(mut orders) => {
                // The motor's latch alone asked for it: its confirmation said, as the step
                // machine says one it asked for itself.
                let said = orders.iter().any(is_inspected_event);
                if inspected && context.motor_inspection_needed && !said {
                    orders.insert(0, Order::Event { kind: EventKind::Inspected, text: "the propeller was inspected".to_string() });
                }
                run.confirm_inspection = inspected;
                run.deferred = orders;
                answer("retry", "");
            }
            Err(refusal) => refuse("retry", refusal.code, &refusal.text),
        }
    }

    /// **Retry by id**: an interrupted experiment's config.json read back on the card's thread,
    /// checked there and the marker written again ([`Journal::resume`]); answered from a pass
    /// once it has come ([`Sequencer::pass`]). Refused while another experiment runs or waits,
    /// with the ESC armed, without a clock -- what the resumed run writes is dated by this boot's
    /// -- and while the card is busy; `inspection_needed` while the motor's latch or one of the
    /// experiment's stops asks for the inspection and `inspected=yes` was not given. The job
    /// refuses it too while the supply is not at the voltage it ran at, or the board records with
    /// other buses, offsets or axes than it ran with.
    fn retry_by_id(&mut self, id: &str, inspected: bool, context: &Context) {
        if self.running() {
            refuse("retry", "experiment_running", "an experiment runs or waits: retry it without an id, or end it first");
            return;
        }
        if context.motor_inspection_needed && !inspected {
            refuse("retry", "inspection_needed", "unplug the charger, inspect the propeller, then retry with inspected=yes");
            return;
        }
        if context.armed {
            refuse("retry", "armed", "the ESC is armed: disarm first");
            return;
        }
        if let Some(why) = context.card_busy {
            refuse("retry", "busy", why);
            return;
        }
        if !context.recorder_idle {
            refuse("retry", "busy", "a recording runs, its files are being written, or a microphone's last recording is not back");
            return;
        }
        if context.card.mounted && !context.config_settled {
            refuse("retry", "busy", "the card's config.json is still being read or written");
            return;
        }
        let Some(clock) = context.clock.clone() else {
            refuse("retry", "no_clock", "no time line has set the clock: what the resumed run writes is dated by it");
            return;
        };
        let Some(jobs) = card_ready(context, "retry") else {
            return;
        };
        // Held from now on, as Start holds it: given back at the run's end, or at the job's error.
        if !web::hold_card() {
            refuse("retry", "busy", "a download from the card runs: retry once it has ended");
            return;
        }
        // The voltage the supply holds steadily now: the job refuses a run kept at one more than
        // 10 % from it, or with none held steadily (the crate's `supply::resume_refusal`), which
        // would not go on there.
        let (supply_now_mv, offsets) = {
            let shared = readings::lock();
            let supply_now_mv =
                supply::steady_voltage(context.supply_rest_mv, shared.supply_second(lines::now_us()), shared.newest_supply_mv());
            (supply_now_mv, shared.room.offsets)
        };
        // **The members the board records with now**: each position's bus and offset
        // (recorder.rs), the vibration sensor's axes (tower.rs) and the three room sensors'
        // temperature offsets (readings.rs), as config.json's copy put them in use. The job refuses
        // an experiment that ran with others (the crate's `members::resume_refusal`), whose later
        // recordings would be made on other sockets or in other axes than its earlier ones and its
        // config.json, whose live levels would take other offsets off than its points.csv, which
        // keeps the experiment's own, and whose later rows' room, and each part's reading made the
        // room's, would be a part's plus another offset.
        // Nothing changes them meanwhile: `config set`, `save` and `card mount` wait for the
        // retry's answer, as for a run, and none was under way, as `config_settled` says above.
        let (buses, offsets_db) = recorder::microphones_in_use();
        let in_use = InUse {
            buses,
            offsets_db,
            axes: tower::vibration_axes().text(),
            room_temperature_offset_c: offsets.sht45_c,
            bmp280_temperature_offset_c: offsets.bmp280_c,
            aht20_temperature_offset_c: offsets.aht20_c,
        };
        let gate = Arc::new(AtomicU8::new(journal::GATE_WAITING));
        match self.journal.resume(id, inspected, supply_now_mv, in_use, gate.clone(), Some(jobs)) {
            Some(answer) => {
                self.resuming = Some(Resuming {
                    inspected,
                    clock,
                    parameters: context.parameters.clone(),
                    reply_to: lines::reply_to(),
                    asker: context.asker.clone(),
                    line: context.line.to_string(),
                    answer,
                    gate,
                    asked_us: lines::now_us(),
                });
            }
            None => {
                web::release_card();
                refuse("retry", "no_card", "the card's thread is not running");
            }
        }
    }

    /// **`experiment end`**: ends the experiment at once (protocol.md), from waiting after a
    /// stop or while it runs -- then a client's stop first, the motor coasting before its
    /// disarming (the crate's `end`). Ended by a card that failed, with the motor still coming
    /// down to the start, it is that client's stop alone; otherwise over, refused. Its orders are
    /// carried out at the next pass.
    fn end(&mut self, arguments: &str, context: &Context) {
        if !arguments.is_empty() {
            refuse("end", "syntax", "experiment end");
            return;
        }
        if self.starting.is_some() || self.resuming.is_some() {
            refuse("end", "busy", "the experiment's folder is still being made or read: end it once it runs");
            return;
        }
        let Some(run) = self.run.as_mut() else {
            refuse("end", "refused", "no experiment runs or waits");
            return;
        };
        if run.ended.is_some() {
            refuse("end", "refused", "the experiment is over");
            return;
        }
        if !run.deferred.is_empty() {
            refuse("end", "busy", "the last command's orders are still being carried out");
            return;
        }
        let orders = run.sequence.end(&context.asker, lines::now_us());
        if orders.is_empty() {
            refuse("end", "refused", "the experiment is over");
            return;
        }
        run.deferred = orders;
        answer("end", "");
    }

    /// **`trip rule=<rule>`** (protocol.md, "Commands"; bringup.md, "The watch"): for bring-up, a
    /// rule of the watch fired by hand in a dwell, with every consequence of its own firing -- the
    /// crate's `trip`: the stop `trip` with the rule as its value, the dwell kept to its end and
    /// flagged `aborted`, `event kind=stopped` with the banner, the run waiting for Retry or End,
    /// and the propeller's inspection asked, by the run's stops and by the motor's latch alike
    /// (motor.rs, `Motor::stop`). Its orders are carried out at the next pass, as Retry's and
    /// End's are: `ok trip` first, the `stop` line a pass later. A console command of its own, not
    /// an `experiment` sub-command: its replies name `trip`, where [`answer`] and [`refuse`] would
    /// name `experiment trip`.
    pub fn trip(&mut self, rule: WatchRule) {
        if self.starting.is_some() || self.resuming.is_some() {
            lines::error("trip", "busy", "the experiment's folder is still being made or read: trip in a dwell once it runs");
            return;
        }
        // `let ... else`: the run inside the `Option`, lent mutably by `as_mut`, or the refusal
        // and out.
        let Some(run) = self.run.as_mut() else {
            lines::error("trip", "not_armed", "trip acts in an experiment's dwell, while the watch is armed: no experiment runs or waits");
            return;
        };
        if !run.deferred.is_empty() {
            lines::error("trip", "busy", "the last command's orders are still being carried out");
            return;
        }
        // A run closing its files is past every dwell, and its passes carry out no more orders
        // (`Run::pass` closes the files first): refused here, whatever the step machine would
        // answer.
        if run.ended.is_some() {
            lines::error("trip", "not_armed", "trip acts in a dwell, while the watch is armed: the experiment is over");
            return;
        }
        // Anywhere else but a dwell with the watch armed -- the silence, a settle, waiting -- the
        // crate answers `not_armed` in its own words and changes nothing.
        match run.sequence.trip(rule, lines::now_us()) {
            Ok(orders) => {
                run.deferred = orders;
                lines::ok("trip", "");
            }
            Err(refusal) => lines::error("trip", refusal.code, &refusal.text),
        }
    }

    /// **`experiment note text=<text>`**: an operator's note in the experiment's events.csv. While
    /// its folder is open the line is the note's row already: the tap took it as a `note` as it
    /// came (lines.rs; the crate's `EventsRow::from_command`). Once the experiment is over, the
    /// row is appended to its events.csv by a card job; not to one a reset interrupted, whose
    /// times are another boot's, until Retry by id resumes it.
    fn note(&mut self, arguments: &str, context: &Context) {
        let usable = match lines::fields(arguments) {
            Some(fields) => match fields.as_slice() {
                [("text", text)] => !text.trim().is_empty(),
                _ => false,
            },
            None => false,
        };
        if !usable {
            refuse("note", "syntax", "experiment note text=<text>");
            return;
        }
        if lines::tapping() {
            answer("note", "");
            return;
        }
        if self.running() {
            refuse("note", "busy", "the experiment's folder is still being made or read: note it once it runs");
            return;
        }
        let Some(last) = self.last.as_ref() else {
            refuse("note", "refused", "no experiment to note: none has run since the board started");
            return;
        };
        if !last.this_boot {
            refuse(
                "note",
                "refused",
                &format!("{} was interrupted by a reset, its times another boot's: note it once experiment retry id= resumes it", last.id),
            );
            return;
        }
        let Some(jobs) = card_ready(context, "note") else {
            return;
        };
        let row = match EventsRow::from_command(lines::now_us(), &context.asker, context.line) {
            Some(row) => row.csv_row(),
            None => {
                refuse("note", "syntax", "experiment note text=<text>");
                return;
            }
        };
        let id = last.id.clone();
        let reply_to = lines::reply_to();
        // `move` gives the closure its own `id`, `row` and `reply_to`: it runs later, on the
        // card's thread.
        let sent = jobs.send(move |card: &mut Card| {
            lines::to_waiting(reply_to, || match journal::append_note(card, &id, &row) {
                Ok(()) => answer("note", ""),
                Err(problem) => refuse("note", "card_error", &problem),
            });
        });
        if !sent {
            refuse("note", "no_card", "the card's thread is not running");
        }
    }
}

impl Run {
    /// **The run begins**, its folder on the card: the step machine as Start or Retry by id made
    /// it, the facts config.json keeps, and for a dry run its simulated motor, ramping as the run's
    /// parameters say. The motor's counts are taken as they stand, so that only later stops and
    /// failed armings are the run's; `confirm_inspection` clears the motor's latch at the first
    /// pass, for Retry by id with `inspected=yes`.
    fn new(sequence: Box<Sequence>, facts: Facts, parameters: &RunParameters, confirm_inspection: bool, now_us: i64, live: &Live) -> Run {
        let dry_run = sequence.setup().dry_run;
        // The seed only makes the noise differ from run to run; any number does.
        let plant = match dry_run {
            true => Some(Plant::new(parameters, now_us as u64, now_us)),
            false => None,
        };
        let (up_points, down_points) = match points::legs(&sequence.setup().points) {
            Ok(legs) => (legs.up.len() as u32, legs.down.len() as u32),
            Err(_) => (0, 0),
        };
        let flags = sequence.status(now_us).flags;
        Run {
            sequence,
            facts,
            dry_run,
            plant,
            up_points,
            down_points,
            recording: None,
            collected: None,
            refused_until_us: None,
            saving: None,
            save_overdue: false,
            page: None,
            redraw: false,
            room_reads: live.room.reads,
            aht20_reads: live.aht20_reads,
            vibration_blocks_seen: tower::blocks_count(),
            deferred: Vec::new(),
            confirm_inspection,
            stops_seen: live.motor.stops(),
            arming_failures_seen: live.motor.arming_failures(),
            arm_failed: None,
            speed_failed: None,
            flags,
            end_words: None,
            marker_removed: false,
            silence_only: false,
            ended: None,
        }
    }

    /// **One pass of the run**: a save's buffers home; a command's orders carried out; then what
    /// the board saw to the step machine and its orders carried out; and once the run is over,
    /// its last files closed. `Some` with the last experiment once every file is closed and the
    /// card given back.
    fn pass(&mut self, now_us: i64, record: Option<Telemetry>, live: &mut Live, journal: &mut Journal, dwells: &mut Dwells) -> Option<Last> {
        self.take_saved(live.recorder);
        self.save_late(now_us, journal);
        if self.ended.is_some() {
            return self.close(now_us, live, journal);
        }
        // Retry's confirmed inspection, before its arming below.
        if self.confirm_inspection {
            live.motor.confirm_inspection();
            self.confirm_inspection = false;
        }
        if !self.deferred.is_empty() {
            let orders = std::mem::take(&mut self.deferred);
            self.carry_out(orders, now_us, live, journal, dwells);
            if self.ended.is_some() {
                return None;
            }
        }
        let had_record = record.is_some();
        let observed = self.observe(now_us, record, live, journal);
        let orders = self.sequence.pass(&observed);
        self.carry_out(orders, now_us, live, journal, dwells);
        // The run's flags once a telemetry period, as the lines gather them over theirs.
        if had_record && self.ended.is_none() {
            self.flags = self.sequence.status(now_us).flags;
        }
        self.over(now_us, live, journal);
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
                    // The room's, each part's own beside it, before any offset, and each made the
                    // room's with its own offset.
                    Some(time_us) => Some(RoomRead {
                        time_us,
                        pressure_pa: live.room.pressure_pa,
                        temperature_c: live.room.temperature_c,
                        humidity_percent: live.room.humidity_percent,
                        sht45_temperature_c: live.room.sht45_temperature_c,
                        sht45_humidity_percent: live.room.sht45_humidity_percent,
                        bmp280_temperature_c: live.room.bmp280_temperature_c,
                        sht45_room_temperature_c: live.room.sht45_room_temperature_c,
                        sht45_room_humidity_percent: live.room.sht45_room_humidity_percent,
                        bmp280_room_temperature_c: live.room.bmp280_room_temperature_c,
                    }),
                    None => None,
                }
            }
            false => None,
        };
        // A new AHT20 reading, by its count, at the moment it was read: the windows count it by
        // that moment, as they count a read of the room's air.
        let aht20 = match live.aht20_reads != self.aht20_reads {
            true => {
                self.aht20_reads = live.aht20_reads;
                match live.aht20 {
                    Some(reading) => Some(Aht20Read {
                        time_us: reading.time_us,
                        temperature_c: reading.temperature_c,
                        humidity_percent: reading.humidity_percent,
                        room_temperature_c: reading.room_temperature_c,
                        room_humidity_percent: reading.room_humidity_percent,
                    }),
                    None => None,
                }
            }
            false => None,
        };
        let screen_drawn = match &self.page {
            Some(RunPage::Recording(number, _)) => display::drawn(*number),
            _ => true,
        };
        // **Every stop the motor counted**, whoever made it: a dry run's simulated motor coasts
        // as the real one does at a stop.
        let stops = live.motor.stops();
        if stops != self.stops_seen {
            self.stops_seen = stops;
            if let Some(plant) = self.plant.as_mut() {
                plant.stop();
            }
        }
        // **An arming that failed after it began** (no steady reply in time): told to the step
        // machine as `arm_failed`, as one refused at once is.
        let failures = live.motor.arming_failures();
        if failures != self.arming_failures_seen {
            self.arming_failures_seen = failures;
            if let Some((code, text)) = live.motor.last_arming_failure() {
                self.arm_failed = Some(Refusal { code, text });
            }
        }
        let state = live.motor.state().experiment_state();
        // Frames go to the ESC from its arming to its disarming: only then does a speed come.
        let frames = state != MotorState::Idle;
        // **The speed the rules read**: a dry run's simulated motor's, moved on to now -- the
        // record's moment, as the record closed in this pass -- or, in a real run, the record's
        // electrical RPM over the pole pairs, weighted by its good replies.
        let (target_rpm, set_point_rpm, speed) = match self.plant.as_mut() {
            Some(plant) => {
                let sample = plant.advance(now_us);
                let speed = match (&record, frames) {
                    (Some(record), true) => Some(SpeedSample { time_us: record.time_us, rpm: sample.rpm, weight: sample.weight }),
                    _ => None,
                };
                (plant.target_rpm(), plant.set_point_rpm(), speed)
            }
            None => {
                let speed = match (&record, frames) {
                    (Some(record), true) => speed_of(record, live.motor.parameters().pole_pairs),
                    _ => None,
                };
                (live.motor.target_rpm(), live.motor.set_point_rpm(), speed)
            }
        };
        Observed {
            now_us,
            record,
            speed,
            motor: MotorSeen {
                state,
                target_rpm,
                set_point_rpm,
                throttle_limited: live.motor.throttle_limited(),
                stops,
                last_stop: live.motor.last_stop(),
                // `take` hands each over once, in the pass after it happened.
                arm_failed: self.arm_failed.take(),
                speed_failed: self.speed_failed.take(),
            },
            recordings,
            buffers_home: self.collected.is_none() && self.saving.is_none() && live.recorder.buffers_home(),
            card_idle: journal.card_idle(),
            card_failed: journal.card_failed(),
            screen_drawn,
            // The watch's sound samples, the microphones' 50 ms levels, come with the watch's
            // milestone: its sound rule hears nothing yet. Its power rule reads the records'
            // INA226 results, its speed rule the speed above.
            sound_blocks: Vec::new(),
            // The vibration sensor's 50 ms blocks closed since the last pass, each axis's level
            // in the stand's axes, summed by the tower's thread and levelled here as they are
            // taken, no lock held that the tower's thread takes: the watch's vibration rule.
            vibration_blocks: tower::take_blocks(&mut self.vibration_blocks_seen),
            room,
            aht20,
            // The supply's last second: the guard on the experiment's voltage reads it.
            supply: live.supply_second,
        }
    }

    /// **The step machine's orders, carried out in order**, each with a call the firmware has.
    ///
    /// **A run that is not a dry run, real runs off** ([`REAL_RUNS`]): the first sweep's arming,
    /// which can only follow the silence, ends the experiment instead, and neither the arming nor
    /// the sweep's event is carried out; the silence's own orders before them are.
    fn carry_out(&mut self, orders: Vec<Order>, now_us: i64, live: &mut Live, journal: &mut Journal, dwells: &mut Dwells) {
        let mut ends = false;
        if !self.dry_run && !REAL_RUNS {
            for order in &orders {
                if let Order::Arm { .. } = order {
                    ends = true;
                }
            }
        }
        // Before config.json is written in this pass: it names no sweep begun then.
        if ends {
            self.silence_only = true;
        }
        for order in orders {
            match order {
                Order::Arm { .. } | Order::Event { kind: EventKind::Sweep, .. } if ends => {}
                // The run's own `dry_run`, fixed at Start, routes the arming; the step machine
                // asks zero throttle only for a dry run, from the same setup, so the two agree,
                // and motor.rs holds a dry run's ESC at zero whatever is asked after.
                Order::Arm { speed_cap_rpm, zero_only: _, direction } => self.arm(speed_cap_rpm, direction, live),
                Order::Speed(target_rpm) => self.speed(target_rpm, live),
                Order::Disarm => {
                    live.motor.disarm();
                    self.stop_plant();
                }
                Order::Stop { reason, value } => {
                    live.motor.stop(reason, &value);
                    self.stop_plant();
                }
                // The card is held from Start, or Retry by id, to the run's last file, waiting
                // after a stop included: the step machine's release while it waits is not taken.
                Order::HoldCard | Order::ReleaseCard => {}
                Order::Event { kind, text } => self.event(kind, text, now_us),
                Order::Warning { code, text } => lines::warning(code, &text),
                Order::Show(page) => self.show(page, live),
                Order::OpenWindow { window, microphones, vibration } => self.open_window(window, &microphones, vibration, live),
                Order::PointsRow(row) => journal.points(&row),
                Order::DwellLine(line) => {
                    let text = line.line();
                    lines::say!("{text}");
                    dwells.push(&text);
                }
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
        }
    }

    /// **The arming ordered**: a dry run's at zero throttle only; another's, through the handle
    /// that refuses it while real runs are off. Refused at once, the refusal is the step machine's
    /// `arm_failed` in the next pass; one that fails later comes through the motor's count.
    fn arm(&mut self, speed_cap_rpm: f32, direction: Direction, live: &mut Live) {
        // The charger's current at the voltage held at rest, as `arm` takes it from config.json:
        // its setting's entry, else the table's smallest; none while no voltage is held.
        let charger_current_ma = match live.rest_mv {
            Some(rest_mv) => live.config.charger_current_ma_at_rest(rest_mv),
            None => None,
        };
        // The experiment's own vibration ceiling, its setup's, in force from this arming on: the
        // motor's limits judge it in every phase, ramps included (motor.rs).
        let vibration_limit_g = self.sequence.setup().vibration.limit_g;
        let armed = match self.dry_run {
            true => live.motor.arm_zero_only(speed_cap_rpm, charger_current_ma, direction, vibration_limit_g),
            false => live.motor.arm_turning(speed_cap_rpm, charger_current_ma, direction, vibration_limit_g),
        };
        if let Err((code, text)) = armed {
            self.arm_failed = Some(Refusal { code, text });
        }
    }

    /// **A speed ordered**: a dry run's to its simulated motor, never to the ESC; another run's to
    /// the motor, a refusal told to the step machine in the next pass.
    fn speed(&mut self, target_rpm: f32, live: &mut Live) {
        match self.plant.as_mut() {
            Some(plant) => plant.speed(target_rpm),
            None => {
                // From rest the motor spins up first, toward the lower of the target and
                // config.json's lowest steady speed: each leg's first point after a zero, and the
                // first after a Retry. A down leg run on into with no zero at the turn finds the
                // loop running, and only its target changes.
                if let Err((code, text)) = live.motor.speed(target_rpm, live.config.lowest_steady_rpm()) {
                    self.speed_failed = Some(Refusal { code, text });
                }
            }
        }
    }

    /// A dry run's simulated motor stopped: zero throttle, and it coasts.
    fn stop_plant(&mut self) {
        if let Some(plant) = self.plant.as_mut() {
            plant.stop();
        }
    }

    /// **An `event` line**, to every client: `event time_us=<n> kind=<kind> text=<words>`. The end's
    /// words are kept for `experiment state`.
    fn event(&mut self, kind: EventKind, text: String, now_us: i64) {
        let text = match (kind, self.dry_run, REAL_RUNS) {
            (EventKind::Start, false, false) => format!("{text}{START_NOTE}"),
            _ => text,
        };
        match kind {
            EventKind::Done | EventKind::Ended => self.end_words = Some(text.clone()),
            _ => {}
        }
        lines::say!("event time_us={now_us} kind={} text={text}", kind.word());
    }

    /// **A page of the run's**: the recording page before a window, drawn now, its number kept for
    /// the window's opening; the run page, made afresh each status period (console.rs); the
    /// stopped page, the banner word for word, drawn now.
    fn show(&mut self, page: Page, live: &Live) {
        match page {
            Page::Recording { window, points, last } => {
                let (point, target_rpm) = match window.kind.point() {
                    Some(point) => (point.index, point.target_rpm),
                    // A silence, before the sweeps or after them: no point, the motor still.
                    None => (0, 0.0),
                };
                let last_result = match last {
                    Some(line) => Some(result_words(&line)),
                    None => None,
                };
                let shown = RecordingShown {
                    point,
                    points,
                    target_rpm,
                    window_ends: time_of_day(&self.facts.boot_clock, window.end_us),
                    last_result,
                    rest_mv: live.rest_mv,
                };
                let number = display::show(Shown::Recording(shown.clone()));
                self.page = Some(RunPage::Recording(number, shown));
            }
            Page::Run => {
                self.page = Some(RunPage::Run);
                self.redraw = true;
            }
            Page::Stopped { banner } => {
                let shown = StoppedShown { banner, rest_mv: live.rest_mv };
                display::show(Shown::Stopped(shown.clone()));
                self.page = Some(RunPage::Stopped(shown));
            }
        }
    }

    /// **The run page's contents**, the experiment's part (console.rs adds the measured part): the
    /// point and its leg's points, the phase -- "dry " before it in a dry run, whose speed, large
    /// on the glass, is the simulated motor's -- the speed and its target, thrust, the time left,
    /// the watch's nearest rule, and the progress.
    fn run_shown(&self, now_us: i64) -> RunShown {
        let status = self.sequence.status(now_us);
        let phase = match status.phase {
            Some(phase) => phase.word(),
            None => "-",
        };
        let point = match status.point {
            Some(point) => point,
            None => 0,
        };
        let points = match status.points {
            Some(points) => points,
            None => 0,
        };
        let thrust_g = match status.thrust_g {
            Some(thrust_g) => Some(thrust_g as f32),
            None => None,
        };
        let watch_rule = match status.watch_rule {
            Some(rule) => Some(rule.word().to_string()),
            None => None,
        };
        RunShown {
            point,
            points,
            phase: screen_phase(phase, self.dry_run),
            rpm: status.rpm,
            target_rpm: status.target_rpm,
            thrust_g,
            power_w: None,
            current_ma: None,
            esc_temperature_c: None,
            remaining_s: status.remaining_s,
            watch_rule,
            watch_percent: status.watch_percent,
            progress: self.progress(&status),
            rest_mv: None,
        }
    }

    /// **The experiment's progress, 0 to 1**, for the run page's bar: the points before the one
    /// under way, over every sweep's points as planned. A leg turned early, or a sweep run again,
    /// moves it as the points do. The sweeps before count from those done, so that the bar is full
    /// in the silence after, every sweep done, where the status still names the last sweep.
    fn progress(&self, status: &RunStatus) -> f32 {
        let per_sweep = self.up_points + self.down_points;
        let total = per_sweep * self.sequence.setup().sweeps;
        if total == 0 {
            return 0.0;
        }
        let sweeps_before = self.sequence.progress().sweeps_done;
        let in_sweep = match (status.leg, status.point) {
            (Some(Leg::Up), Some(point)) => point.saturating_sub(1),
            (Some(Leg::Down), Some(point)) => self.up_points + point.saturating_sub(1),
            (Some(Leg::Up), None) => 0,
            (Some(Leg::Down), None) => self.up_points,
            (None, _) => 0,
        };
        let done = sweeps_before * per_sweep + in_sweep;
        (done as f32 / total as f32).clamp(0.0, 1.0)
    }

    /// **A window opens** on the recorder: a recording of the positions asked, and of the
    /// vibration sensor, over the window; a zero records nothing, and the display goes quiet at
    /// once, the last picture kept. A window the recorder cannot open runs without recordings:
    /// its row is still written, its levels empty.
    fn open_window(&mut self, window: Window, microphones: &[Position], vibration: bool, live: &mut Live) {
        if !window.kind.records() {
            // A zero averages the cell, the wake and the idle current from the telemetry records:
            // no update inside it (protocol.md, "The screen").
            display::show(Shown::Quiet);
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
            Ok(answer) => {
                self.saving = Some((recording, answer, now_us));
                self.save_overdue = false;
            }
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
            Some((recording, answer, _)) => match answer.try_recv() {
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

    /// **A save past its time** ([`SAVE_LIMIT_US`]): the card taken for failed, once, so that the
    /// step machine ends the run after its window, the motor coasting and disarmed. The save's
    /// buffers come home whenever its job ends, and the run's files close after it.
    fn save_late(&mut self, now_us: i64, journal: &Journal) {
        let late = match &self.saving {
            Some((recording, _, sent_us)) if now_us - sent_us > SAVE_LIMIT_US => Some(*recording),
            _ => None,
        };
        let Some(recording) = late else {
            return;
        };
        if self.save_overdue {
            return;
        }
        self.save_overdue = true;
        journal.fail(&format!(
            "recording {recording}'s files not written in {} s: the card's thread is stuck; the experiment ends",
            SAVE_LIMIT_US / 1_000_000
        ));
    }

    /// **The end of a run that is not a dry run, after its silence, real runs off**: `event
    /// kind=ended`, config.json `ended`, the rows written; then the run closes its files
    /// ([`Run::close`]), the marker, then the report. The ESC was never armed: nothing to disarm.
    fn end_after_the_silence(&mut self, now_us: i64, live: &Live, journal: &mut Journal) {
        self.ended = Some(Ended {
            state: ConfigState::Ended,
            text: SILENCE_ONLY.to_string(),
            at_us: now_us,
            end_mv: millivolts(live.supply_mv),
            marker_removed: false,
            reported: false,
        });
        self.page = None;
        self.redraw = true;
        lines::say!("event time_us={now_us} kind={} text={SILENCE_ONLY}", EventKind::Ended.word());
        let members = self.members(now_us, live.supply_mv);
        journal.write_config(members, live.card_jobs);
        journal.write_rows(now_us, live.card_jobs);
        journal.stop_telemetry();
    }

    /// **Whether the run is over**: the step machine done or ended, its last writes ordered --
    /// config.json, the rows, the marker, the report after it in [`Run::close`] -- and the motor
    /// disarmed, which after End, a card's failure or the supply's end waits for a turning motor
    /// to coast to 0 -- after a card's failure at speed, to come down to the run's start under the
    /// loop first. Then its files are closed.
    fn over(&mut self, now_us: i64, live: &Live, journal: &mut Journal) {
        if self.ended.is_some() {
            return;
        }
        let finished = match self.sequence.state() {
            ExperimentState::Done | ExperimentState::Ended => true,
            ExperimentState::Idle | ExperimentState::Running | ExperimentState::Waiting => false,
        };
        if !finished || !self.marker_removed || live.motor.state() != motor::State::Idle {
            return;
        }
        let text = match self.end_words.take() {
            Some(words) => words,
            None => self.sequence.state().word().to_string(),
        };
        self.ended = Some(Ended {
            state: self.sequence.config_state(),
            text,
            at_us: now_us,
            end_mv: millivolts(live.supply_mv),
            marker_removed: true,
            reported: false,
        });
        self.page = None;
        self.redraw = true;
        journal.stop_telemetry();
    }

    /// **A run's last files**, a step a pass once the card is idle and the run's own recordings
    /// are home: the rows still waiting written, then the marker removed, if the step machine did
    /// not; then the report; then the folder closed, the card given back, and the last experiment
    /// answered. A card that failed is asked for no more rows, so that its warnings, rows
    /// themselves, cannot keep it writing, and for no report.
    ///
    /// **The report is the run's last file** (protocol.md, "The report"), once the marker is
    /// removed and before the card is given back: no window can open, the step machine being over
    /// and the motor idle; a reset from here on finds no marker, so it cannot mark the experiment
    /// interrupted; no download reads a half-written file, the card still the run's; and the
    /// folder is still open, so that the report's `event kind=report`, said on the card's thread
    /// into the tap's channel, is events.csv's last row. It is begun only with
    /// `report::LEAST_FREE_HEAP_BYTES` of internal RAM free and room for its buffers in the RAM
    /// the DMA reaches (`report::short_of_memory`); with less, its event says so, and `report
    /// id=<id>` writes it later.
    ///
    /// **The tap is drained before the rows are asked about**: the report's event comes on the
    /// tap's channel, and [`Journal::pass`], which takes it in every pass, runs after this; a close
    /// that found the card idle and no row waiting would close the tap with the event still in its
    /// channel, and drop it.
    ///
    /// **Only the run's own recordings are waited for**, those of its save and any collected and
    /// never saved, which go home here: a microphone whose bus stopped keeps the buffer of a
    /// recording given up on until it comes back late, if ever, and must not hold the card.
    ///
    /// **No arming of the experiment's is left**: a run is over only once the motor is idle
    /// ([`Run::over`]), and one ended after its silence never armed it.
    fn close(&mut self, now_us: i64, live: &mut Live, journal: &mut Journal) -> Option<Last> {
        if let Some(collected) = self.collected.take() {
            live.recorder.give_back(collected);
        }
        if !journal.card_idle() || self.saving.is_some() {
            return None;
        }
        journal.drain();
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
        // The report, asked for once, and only of a card that has not failed: a run that ended on
        // a failed card gets none.
        if !ended.reported {
            ended.reported = true;
            if !journal.card_failed() {
                let id = self.sequence.id().to_string();
                if let Some(short) = report::short_of_memory(journal::memory_now()) {
                    // Said here, on the main loop, into the tap's channel: one pass more takes it
                    // in, and the next writes its row before the folder closes.
                    lines::say!("event time_us={now_us} kind=report text={}", report::short_of_memory_text(&id, short));
                    return None;
                }
                let made = files::iso_8601(&self.facts.boot_clock, now_us);
                if journal.report(&id, Some(made), live.card_jobs) {
                    return None;
                }
                // No card thread to send it to: nothing more can be written, and the run closes.
            }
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
            dry_run: Some(setup.dry_run),
            stop: last_stop(&self.sequence),
            this_boot: true,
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
            (Some(ended), _) => members_of(&self.sequence, &self.facts, state, Some((ended.at_us, ended.end_mv)), self.silence_only),
            (None, ConfigState::Running) => members_of(&self.sequence, &self.facts, state, None, self.silence_only),
            // Over in this very pass, before its `Ended` is kept: dated now.
            (None, _) => members_of(&self.sequence, &self.facts, state, Some((now_us, millivolts(supply_mv))), self.silence_only),
        }
    }
}

/// **An experiment's own config.json members** (the crate's `ExperimentMembers`): the step
/// machine's readers -- its setup, stops, weighed mass, microphones and progress -- with the
/// facts of Start, and, once over, when it ended and the supply then. **A run ended after its
/// silence, real runs off, began no sweep**, so its `progress` names none, whatever the step
/// machine had planned when it ended.
fn members_of(sequence: &Sequence, facts: &Facts, state: ConfigState, ended: Option<(i64, Option<u32>)>, silence_only: bool) -> ExperimentMembers {
    let (finished, end_mv) = match ended {
        Some((at_us, end_mv)) => (Some(files::iso_8601(&facts.boot_clock, at_us)), end_mv),
        None => (None, None),
    };
    // *Struct update syntax*: `..sequence.progress()` copies the fields not named.
    let progress = match silence_only {
        true => Progress { sweep: 0, attempt: 0, ..sequence.progress() },
        false => sequence.progress(),
    };
    ExperimentMembers {
        id: sequence.id().to_string(),
        setup: sequence.setup().clone(),
        state,
        firmware: env!("FIRMWARE_VERSION").to_string(),
        room_temperature_c: facts.room_temperature_c,
        started: facts.started.clone(),
        finished,
        clock: Some(facts.clock.clone()),
        resumptions: facts.resumptions.clone(),
        supply: supply_member(sequence.supply_voltage_mv(), facts.start_mv, end_mv),
        weighed_mass_g: sequence.weighed_mass_g(),
        strength_limit_rpm: facts.strength_limit_rpm,
        speed_cap_rpm: facts.speed_cap_rpm,
        stops: sequence.stops().to_vec(),
        progress,
        sensors: facts.sensors.clone(),
        microphones: sequence.microphones().to_vec(),
        // The listen before Start, each silence's levels once kept, and their floor.
        room_noise: sequence.room_noise(),
    }
}

/// **config.json's `supply`**: the experiment's voltage in whole millivolts, `voltage_mv`; its
/// label, `setting_v`, the setting it is within 10 % of, `null` near none; and the supply's
/// voltage at the start and at the end.
fn supply_member(voltage_mv: Option<f32>, start_mv: Option<u32>, end_mv: Option<u32>) -> Supply {
    let setting_v = match voltage_mv {
        Some(voltage_mv) => supply::matching_setting(voltage_mv),
        None => None,
    };
    Supply { voltage_mv: millivolts(voltage_mv), setting_v, start_mv, end_mv }
}

/// **The listen Start keeps** in config.json's `room_noise` (protocol.md, `listen`): the last one
/// answered, when that was no more than [`LISTEN_KEPT_US`] before Start, each level as its reply
/// gave it and its age in whole seconds; `None` without one, or with an older one. config.json
/// prints the levels to 0.1 dB, as the reply did: `f64::from` widens each `f32` exactly, so the
/// same value gives the same digits.
fn kept_listen(last_listen: Option<(i64, [Option<f32>; 3])>, now_us: i64) -> Option<Listened> {
    let (answered_us, levels) = match last_listen {
        Some(last) => last,
        None => return None,
    };
    let age_us = now_us - answered_us;
    // A guard clause: answered too long ago for the room to be the one Start finds.
    if !(0..=LISTEN_KEPT_US).contains(&age_us) {
        return None;
    }
    let mut levels_dba = [None; 3];
    for (index, level) in levels.iter().enumerate() {
        levels_dba[index] = match level {
            Some(level_db) => Some(f64::from(*level_db)),
            None => None,
        };
    }
    // Whole seconds, rounded down: at most 900, which a `u32` holds.
    let age_s = (age_us / 1_000_000) as u32;
    Some(Listened { levels_dba, age_s })
}

/// **The last stop's reason and value**, as `experiment state` gives them: a stop's own, or for
/// an order motor.rs refused, `not_armed` or `speed_refused` with its answer, the words
/// config.json's `stops` keeps them under.
fn last_stop(sequence: &Sequence) -> Option<(String, String)> {
    let Some(record) = sequence.stops().last() else {
        return None;
    };
    match &record.why {
        WaitReason::Stopped(stop) => Some((stop.reason.word().to_string(), stop.value.clone())),
        WaitReason::NotArmed { code, .. } => Some(("not_armed".to_string(), code.clone())),
        WaitReason::SpeedRefused { code, .. } => Some(("speed_refused".to_string(), code.clone())),
    }
}

/// **A real run's speed from a telemetry record**: its electrical RPM over the pole pairs,
/// weighted by its good replies; `None` without either, or without a good reply.
fn speed_of(record: &Telemetry, pole_pairs: Option<u32>) -> Option<SpeedSample> {
    match (record.electrical_rpm, pole_pairs) {
        (Some(electrical_rpm), Some(pairs)) if pairs > 0 && record.good_replies > 0 => Some(SpeedSample {
            time_us: record.time_us,
            rpm: electrical_rpm as f32 / pairs as f32,
            weight: record.good_replies,
        }),
        _ => None,
    }
}

/// **The phase as the screen's run page words it**: a dry run's with "dry " before it, as the
/// glass shows its speed, the simulated motor's, large -- "dry settle", "dry dwell" -- and either
/// silence, briefly on the run page around its window, "dry run". At most 10
/// characters, which the page's 100-pixel phase room holds in its 14-point face, 10 pixels a
/// character (crates/screen, pages/run.rs).
fn screen_phase(phase: &str, dry_run: bool) -> String {
    match (dry_run, phase) {
        (false, _) => phase.to_string(),
        (true, "silence") => "dry run".to_string(),
        (true, _) => format!("dry {phase}"),
    }
}

/// **The last point's result, as the recording page words it**: "7,998 RPM, 23.9 g of thrust,
/// 3.02 W, 71.2 dB(A) at the plane", each part only when the dwell has it.
fn result_words(line: &DwellLine) -> String {
    let mut parts = Vec::new();
    if let Some(rpm) = line.rpm {
        if rpm.is_finite() && rpm >= 0.0 {
            parts.push(format!("{} RPM", screen::words::thousands(rpm.round() as u64)));
        }
    }
    if let Some(thrust_g) = line.thrust_g {
        parts.push(format!("{thrust_g:.1} g of thrust"));
    }
    if let Some(power_w) = line.power_w {
        parts.push(format!("{power_w:.2} W"));
    }
    // The loudest microphone, as the run page's chart shows it.
    let levels = [
        (Position::Top, line.sound_top_dba),
        (Position::Plane, line.sound_plane_dba),
        (Position::Bottom, line.sound_bottom_dba),
    ];
    let mut loudest: Option<(Position, f64)> = None;
    for (position, level) in levels {
        let Some(level) = level else {
            continue;
        };
        loudest = match loudest {
            Some((kept_position, kept)) if kept >= level => Some((kept_position, kept)),
            _ => Some((position, level)),
        };
    }
    if let Some((position, level)) = loudest {
        parts.push(format!("{level:.1} dB(A) at the {}", position.word()));
    }
    match parts.is_empty() {
        true => "no readings".to_string(),
        false => parts.join(", "),
    }
}

/// **The check's lines**: the crate's findings, then this firmware's note for a run that is not a
/// dry run while real runs are off, which ends after its silence.
fn check_lines(setup: &Setup, checked: &check::Checked) -> Vec<String> {
    let mut lines = checked.lines();
    if !setup.dry_run && !REAL_RUNS {
        lines.push(format!("check level=note code=silence_only text={SILENCE_ONLY_NOTE}"));
    }
    lines
}

/// Whether an order is `event kind=inspected`.
fn is_inspected_event(order: &Order) -> bool {
    match order {
        Order::Event { kind: EventKind::Inspected, .. } => true,
        _ => false,
    }
}

/// **The sensors found at Start**, as config.json keeps them (protocol.md, "config.json"): the
/// SDP810 by its product's name and the counts per pascal it streams; the vibration sensor by its
/// WHO_AM_I and REVISION_ID, raw, and its counts per g; the room's that answer, and the one the
/// room's temperature came from. Each empty without its sensor streaming.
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
    // The SHT45 by its own reading: the room's temperature may be the BMP280's
    // while the SHT45 is silent (readings.rs).
    if room.sht45_temperature_c.is_some() {
        room_sensors.push("SHT45".to_string());
    }
    // The part the room's temperature at Start came from, by name, as
    // `room_sensors` names it: config.json's `room_temperature_from`.
    let room_temperature_from = match room.temperature_from {
        Some(part) => Some(part.name().to_string()),
        None => None,
    };
    Sensors { wake_sensor, wake_scale, vibration_sensor, vibration_scale, room_sensors, room_temperature_from }
}

/// **README.txt**: the crate's; for a run that is not a dry run while real runs are off, with the
/// paragraph after its title that says it ends after its silence.
fn readme(id: &str, dry_run: bool) -> String {
    let text = files::readme(id, dry_run);
    if dry_run || REAL_RUNS {
        return text;
    }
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

/// **The draft's fields as `experiment draft` gives them**: `kind` first; every other field
/// `set` takes, in the crate's order (`draft::SETTABLE`), but `copy_points`, an action with no
/// value, and the description; then `points_from`, which `copy_points=yes` sets; and the
/// description last, as the one field whose value holds spaces must be (protocol.md,
/// "Transport", Lines). Each value is the crate's `draft::value`, which `set` takes back
/// unchanged; `-` for none.
fn draft_fields(setup: &Setup) -> String {
    let mut names = vec!["kind"];
    for field in draft::SETTABLE {
        if field != "copy_points" && field != "description" && field != "kind" {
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
/// kept positions, each with its swap-test offset from `config`, `calibration.microphone_offsets_db`
/// -- the device's at Start, the one the board uses for its levels too (recorder.rs), and for
/// Retry by id the experiment's own, so that a resumed run takes off what it began with. One that
/// cannot be taken is 0 dB, as the board says when it reads the file.
fn run_parameters(parameters: &Parameters, config: &Config) -> RunParameters {
    let (offsets_db, _refusals) = config.microphone_offsets_db();
    let mut microphones = Vec::new();
    for word in parameters.microphones.split(',') {
        // `set` takes only the three positions, so every word is one.
        if let Some(position) = Position::from_word(word) {
            microphones.push(Microphone { position, offset_db: offsets_db[position.index()] });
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
        watch_thrust_floor_g: parameters.watch_thrust_floor_g,
        watch_power_percent: parameters.watch_power_percent,
        watch_power_floor_w: parameters.watch_power_floor_w,
        watch_sound_db: parameters.watch_sound_db,
        watch_sound_ms: parameters.watch_sound_ms,
        watch_speed_percent: parameters.watch_speed_percent,
        watch_speed_ms: parameters.watch_speed_ms,
        // The kept defaults: the run's step machine puts its setup's own over them. The ceiling
        // goes to the motor at the arming instead, the setup's (`arm`).
        watch_vibration_percent: parameters.watch_vibration_percent,
        watch_vibration_floor_g: parameters.watch_vibration_floor_g,
    }
}

/// **What the check needs from the board**, as it is now: the clock, the card's free space, the
/// supply, the motor's lowest steady speed and the stand's modes from config.json, the weighed
/// mass, which sensors answer, today's conditions, and the base's as [`Sequencer::base_for`]
/// hands them.
fn board(context: &Context, base: Option<BaseConditions>) -> Board {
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
    // The SHT45 by its own reading, as the room's temperature may be the
    // BMP280's without it.
    if room.sht45_temperature_c.is_none() {
        room_sensors_missing.push("SHT45".to_string());
    }
    // The wall clock now, in Unix milliseconds, once a `time` line has set it.
    let date_unix_ms = match context.wall {
        Some((unix_ms_at_boot, _)) => Some(unix_ms_at_boot + now_us / 1000),
        None => None,
    };
    // kv as an experiment's config.json keeps it, to 0.1 (parameters.rs, `get`): the base's is
    // read back from such a file, and a kv typed to more decimals would otherwise differ from
    // itself.
    let kv = match context.parameters.get("kv") {
        Some(text) => match text.parse::<f32>() {
            Ok(kv) => Some(kv),
            Err(_) => None,
        },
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
        // Today's conditions, compared with a base's. The ESC's settings are config.json's
        // `esc.settings`, as bring-up wrote them; its RPM range no member holds yet.
        today: Conditions {
            date_unix_ms,
            // The room's: the SHT45's made the room's, else the BMP280's; the draft's typed one
            // stands in only without either (the crate's check.rs, `today_room_c`).
            room_temperature_c: room.temperature_c,
            // The voltage motor.rs holds at rest, compared with the base's within 10 %.
            supply_rest_mv: context.supply_rest_mv,
            firmware: Some(env!("FIRMWARE_VERSION").to_string()),
            pole_pairs: context.parameters.pole_pairs,
            kv,
            esc_settings: context.config.esc_settings(),
            esc_rpm_range: None,
        },
        base,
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
        lines::say!("item experiment id={id} {} report={}", listed_fields(id), report_word(id));
    }
    answer("list", &format!("count={}", ids.len()));
}

/// **Whether an experiment's report is on the card**, the `item experiment` line's `report`:
/// `yes` when results.json is a file in its folder. One `stat`, which walks the path as the open
/// of its config.json just did -- `experiments/` to the folder's entry, the folder to the file's --
/// and reads no file.
fn report_word(id: &str) -> &'static str {
    let path = card::path(&format!("{}/{}", files::folder(id), files::RESULTS_JSON));
    match fs::metadata(&path) {
        Ok(metadata) if metadata.is_file() => "yes",
        _ => "no",
    }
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

/// **The base's five numbers and its conditions**, for `copy_points=yes`, on the card's thread,
/// from one read of its config.json: its `sweep` object's four numbers and down offset, a number or
/// `null` for the down step (protocol.md, "config.json"), and the conditions the check compares
/// with today's (the crate's `check::base_conditions`), or why they could not be read, which
/// does not refuse the set.
///
/// **Those five members alone**, not the whole file through the crate's `read_experiment`, which
/// refuses a file for any member missing: protocol.md lets any saved experiment be a base and
/// refuses none ("The base"), so an experiment written before a member was added still lends its
/// points. Their ranges are not judged here: `experiment check` holds every field of the draft
/// to draft.rs's, a copied number among them.
fn read_base(card: &mut Card, id: &str) -> Result<FromBase, Refused> {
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
    let numbers = PointNumbers {
        start_rpm: numbers[0],
        top_rpm: numbers[1],
        step_up_rpm: numbers[2],
        step_down_rpm: numbers[3],
        down_offset_rpm,
    };
    Ok(FromBase { numbers, conditions: check::base_conditions(&top) })
}

/// **A card job that reads a base's conditions**, for a `set` that names the base without
/// copying its points: the channel its answer comes on, or `None` with the set's error said when
/// the card cannot take the job now -- busy, not mounted, its thread not running.
fn ask_conditions(id: &str, context: &Context) -> Option<Receiver<Result<Conditions, String>>> {
    let Some(jobs) = card_ready(context, "set") else {
        return None;
    };
    let (reply, answer) = channels::channel();
    let wanted = id.to_string();
    // `move` gives the closure its own `reply` and `wanted`: it runs later, on the card's thread.
    let sent = jobs.send(move |card: &mut Card| {
        // The main loop may no longer wait -- another base named, a new draft: nothing to do then.
        let _ = reply.send(read_conditions(card, &wanted));
    });
    if !sent {
        refuse("set", "no_card", "the card's thread is not running");
        return None;
    }
    Some(answer)
}

/// **A base's conditions**, on the card's thread: its config.json read and handed to the crate's
/// `check::base_conditions`; why not, in words for the check's `base_unread` warning, which needs
/// no code.
fn read_conditions(card: &mut Card, id: &str) -> Result<Conditions, String> {
    if !card.mounted() {
        return Err("no card mounted".to_string());
    }
    match config_members(id) {
        Ok(top) => check::base_conditions(&top),
        Err((_, text)) => Err(text),
    }
}

/// **A read's answer as the check takes it**: the conditions, or why there are none.
fn conditions_of(read: Result<Conditions, String>) -> BaseConditions {
    match read {
        Ok(conditions) => BaseConditions::Read(conditions),
        Err(why) => BaseConditions::Unread(why),
    }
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
        // The folder missing, or only its config.json, said apart: a wrong id or another card, or
        // a folder left without its file.
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let folder_there = match fs::metadata(card::path(&files::folder(id))) {
                Ok(metadata) => metadata.is_dir(),
                Err(_) => false,
            };
            return match folder_there {
                true => Err(("bad_argument", format!("{id} has no {name} on the card"))),
                false => Err(("bad_argument", format!("the card has no experiment {id}"))),
            };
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
