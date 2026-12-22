//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The types every module shares**, held in one place so that the modules agree on them: the
//! words of the protocol (legs, phases, states, stop reasons, event kinds, flags), the telemetry
//! record that every line, file and mean is made from, the setup and the parameters an
//! experiment runs with, its points and windows, what a window's means are, the rows the files
//! get, and the step machine's interface: what the board saw ([`Observed`]) and what it must do
//! ([`Order`]).
//!
//! **Data here, rules in the modules.** A type is defined here once and each module adds what it
//! does with it: record.rs prints a [`Telemetry`] as a line and as a CSV row, window.rs sums
//! records into [`Means`]. Rust lets a crate write an `impl` block for its own type in any of its
//! modules, so a type's methods may sit beside the rule they belong to. What is implemented
//! here is no more than the protocol's words for each value and a few constructors.
//!
//! The section of doc/protocol.md each type comes from is named in its comment.

// --- finding a value by its word ------------------------------------------------------------

/// **The item of `all` whose word is `word`**, for every `from_word` below: one loop instead of a
/// second `match` per type that could drift from the first.
///
/// `T: Copy` is a *trait bound*: this function works for any type `T` that can be copied like a
/// number, which every word type here is. `word_of` is a *function pointer*: `Leg::word` is
/// passed in as a value and called for each item.
fn find<T: Copy>(all: &[T], word: &str, word_of: fn(T) -> &'static str) -> Option<T> {
    for &item in all {
        if word_of(item) == word {
            return Some(item);
        }
    }
    None
}

// --- the protocol's words ---------------------------------------------------------------------

/// **A leg of a sweep**: up, from the start to the top, then down (protocol.md, "Points").
///
/// `derive` asks the compiler to write the common traits: `Clone, Copy` let a leg be passed by
/// value like a number, `Debug` prints it in a failed test, `PartialEq, Eq` compare two with `==`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leg {
    Up,
    Down,
}

impl Leg {
    /// Both, in a sweep's order.
    pub const ALL: [Leg; 2] = [Leg::Up, Leg::Down];

    /// As the lines, the CSV files and the file names print it: `up` or `down`.
    pub fn word(self) -> &'static str {
        match self {
            Leg::Up => "up",
            Leg::Down => "down",
        }
    }

    /// From that word; `None` for any other.
    pub fn from_word(word: &str) -> Option<Leg> {
        find(&Leg::ALL, word, Leg::word)
    }
}

/// **The status line's `phase`** while an experiment runs (protocol.md, "Telemetry and status
/// lines"): one per step of the run, and `save` while a settled point waits for the last dwell's
/// files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Silence,
    Arm,
    Zero,
    Ramp,
    Settle,
    Dwell,
    Save,
    Turn,
}

impl Phase {
    /// Every phase, in protocol.md's order.
    pub const ALL: [Phase; 8] = [
        Phase::Silence,
        Phase::Arm,
        Phase::Zero,
        Phase::Ramp,
        Phase::Settle,
        Phase::Dwell,
        Phase::Save,
        Phase::Turn,
    ];

    /// As the status line prints it: `silence`, `arm`, `zero`, `ramp`, `settle`, `dwell`, `save`
    /// or `turn`.
    pub fn word(self) -> &'static str {
        match self {
            Phase::Silence => "silence",
            Phase::Arm => "arm",
            Phase::Zero => "zero",
            Phase::Ramp => "ramp",
            Phase::Settle => "settle",
            Phase::Dwell => "dwell",
            Phase::Save => "save",
            Phase::Turn => "turn",
        }
    }

    /// From that word; `None` for any other.
    pub fn from_word(word: &str) -> Option<Phase> {
        find(&Phase::ALL, word, Phase::word)
    }
}

/// **What an experiment measures** (protocol.md, "An experiment"): a propeller, or the motor alone
/// in a baseline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Propeller,
    Baseline,
}

impl Kind {
    /// Both.
    pub const ALL: [Kind; 2] = [Kind::Propeller, Kind::Baseline];

    /// As `experiment new kind=` and config.json's `kind` have it: `propeller` or `baseline`.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Propeller => "propeller",
            Kind::Baseline => "baseline",
        }
    }

    /// From that word; `None` for any other.
    pub fn from_word(word: &str) -> Option<Kind> {
        find(&Kind::ALL, word, Kind::word)
    }
}

/// **The motor's spin direction** in a run (protocol.md, "Steps", 1. Arm): the ESC's own, set at
/// bring-up to counter-clockwise seen from above for a usual propeller mounted face up, or the
/// reverse, clockwise, for a mirrored one. The load cell shows the outcome: a propeller that turns
/// the wrong way for its blades pushes, and its thrust reads below zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Normal,
    Reversed,
}

impl Direction {
    /// Both.
    pub const ALL: [Direction; 2] = [Direction::Normal, Direction::Reversed];

    /// As `experiment set direction=`, `arm direction=` and config.json's `direction` have it.
    pub fn word(self) -> &'static str {
        match self {
            Direction::Normal => "normal",
            Direction::Reversed => "reversed",
        }
    }

    /// From that word; `None` for any other.
    pub fn from_word(word: &str) -> Option<Direction> {
        find(&Direction::ALL, word, Direction::word)
    }
}

/// **A microphone's position** in the cage (protocol.md, "config.json", `microphone_buses`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    Top,
    Plane,
    Bottom,
}

impl Position {
    /// All three, in protocol.md's order: points.csv's sound columns and the `dwell` line follow
    /// it.
    pub const ALL: [Position; 3] = [Position::Top, Position::Plane, Position::Bottom];

    /// As the parameter `microphones`, the file names and the columns print it: `top`, `plane`
    /// or `bottom`.
    pub fn word(self) -> &'static str {
        match self {
            Position::Top => "top",
            Position::Plane => "plane",
            Position::Bottom => "bottom",
        }
    }

    /// From that word; `None` for any other.
    pub fn from_word(word: &str) -> Option<Position> {
        find(&Position::ALL, word, Position::word)
    }

    /// Its place in [`Position::ALL`], 0 to 2, for an array kept per position.
    pub fn index(self) -> usize {
        match self {
            Position::Top => 0,
            Position::Plane => 1,
            Position::Bottom => 2,
        }
    }
}

/// **An axis of the stand** (protocol.md, "Vibration"): x, y or z, in the stand's axes, as
/// points.csv's `vibration_x_mg` ... `vibration_z_mg` name them. The vibration rule of the watch
/// and the vibration ceiling say which axis they fired on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    /// All three, in points.csv's order.
    pub const ALL: [Axis; 3] = [Axis::X, Axis::Y, Axis::Z];

    /// As the columns, the banner and the ceiling's stop print it: `x`, `y` or `z`.
    pub fn word(self) -> &'static str {
        match self {
            Axis::X => "x",
            Axis::Y => "y",
            Axis::Z => "z",
        }
    }

    /// From that word; `None` for any other.
    pub fn from_word(word: &str) -> Option<Axis> {
        find(&Axis::ALL, word, Axis::word)
    }

    /// Its place in [`Axis::ALL`], 0 to 2, for an array kept per axis.
    pub fn index(self) -> usize {
        match self {
            Axis::X => 0,
            Axis::Y => 1,
            Axis::Z => 2,
        }
    }
}

/// **The motor's state** as motor.rs keeps it and the telemetry line's `state` prints it
/// (protocol.md, "States").
///
/// `Default` is `Idle`, the state after every reset: `#[default]` marks the variant a derived
/// `Default` gives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MotorState {
    #[default]
    Idle,
    Arming,
    Armed,
    Run,
    Stopped,
}

impl MotorState {
    /// Every state, in protocol.md's order.
    pub const ALL: [MotorState; 5] = [
        MotorState::Idle,
        MotorState::Arming,
        MotorState::Armed,
        MotorState::Run,
        MotorState::Stopped,
    ];

    /// `idle`, `arming`, `armed`, `run` or `stopped`.
    pub fn word(self) -> &'static str {
        match self {
            MotorState::Idle => "idle",
            MotorState::Arming => "arming",
            MotorState::Armed => "armed",
            MotorState::Run => "run",
            MotorState::Stopped => "stopped",
        }
    }

    /// From that word; `None` for any other.
    pub fn from_word(word: &str) -> Option<MotorState> {
        find(&MotorState::ALL, word, MotorState::word)
    }
}

/// **The `experiment_state` reading**, the sequencer's (protocol.md, "Parameters", the Readings
/// row): `idle`, `running`, `waiting` after a stop, `done`; and `ended`, after `experiment end`, a
/// card failure or the supply moved from its voltage, as config.json's `state` tells `done` from
/// `ended`: reading `done` after an experiment that was cut short would hide that it was.
/// protocol.md's row lists them, with `interrupted`, which the firmware adds after a boot that
/// recovered one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ExperimentState {
    #[default]
    Idle,
    Running,
    Waiting,
    Done,
    Ended,
}

impl ExperimentState {
    /// Every state.
    pub const ALL: [ExperimentState; 5] = [
        ExperimentState::Idle,
        ExperimentState::Running,
        ExperimentState::Waiting,
        ExperimentState::Done,
        ExperimentState::Ended,
    ];

    /// `idle`, `running`, `waiting`, `done` or `ended`.
    pub fn word(self) -> &'static str {
        match self {
            ExperimentState::Idle => "idle",
            ExperimentState::Running => "running",
            ExperimentState::Waiting => "waiting",
            ExperimentState::Done => "done",
            ExperimentState::Ended => "ended",
        }
    }

    /// From that word; `None` for any other.
    pub fn from_word(word: &str) -> Option<ExperimentState> {
        find(&ExperimentState::ALL, word, ExperimentState::word)
    }
}

/// **An experiment's `state` in its config.json** (protocol.md, "config.json"): `running` from
/// Start (waiting after a stop included), `done`, `ended`, or `interrupted`, which the boot's
/// recovery writes into an experiment a reset cut short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigState {
    Running,
    Done,
    Ended,
    Interrupted,
}

impl ConfigState {
    /// Every state.
    pub const ALL: [ConfigState; 4] = [
        ConfigState::Running,
        ConfigState::Done,
        ConfigState::Ended,
        ConfigState::Interrupted,
    ];

    /// `running`, `done`, `ended` or `interrupted`.
    pub fn word(self) -> &'static str {
        match self {
            ConfigState::Running => "running",
            ConfigState::Done => "done",
            ConfigState::Ended => "ended",
            ConfigState::Interrupted => "interrupted",
        }
    }

    /// From that word; `None` for any other.
    pub fn from_word(word: &str) -> Option<ConfigState> {
        find(&ConfigState::ALL, word, ConfigState::word)
    }
}

/// **A rule of the watch** (protocol.md, "The watch").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WatchRule {
    Thrust,
    Power,
    Sound,
    Speed,
    Vibration,
}

impl WatchRule {
    /// All five, in protocol.md's order: points.csv's watch columns follow it, the vibration's
    /// last, after the room sensors' columns, as it came after them.
    pub const ALL: [WatchRule; 5] = [
        WatchRule::Thrust,
        WatchRule::Power,
        WatchRule::Sound,
        WatchRule::Speed,
        WatchRule::Vibration,
    ];

    /// As the stop line, `trip rule=` and the status line's `watch_rule` print it:
    /// `watch_thrust`, `watch_power`, `watch_sound`, `watch_speed` or `watch_vibration`.
    pub fn word(self) -> &'static str {
        match self {
            WatchRule::Thrust => "watch_thrust",
            WatchRule::Power => "watch_power",
            WatchRule::Sound => "watch_sound",
            WatchRule::Speed => "watch_speed",
            WatchRule::Vibration => "watch_vibration",
        }
    }

    /// From that word; `None` for any other.
    pub fn from_word(word: &str) -> Option<WatchRule> {
        find(&WatchRule::ALL, word, WatchRule::word)
    }
}

/// **Why the motor was stopped**: the `stop` line's `reason` (protocol.md, "Limits").
///
/// `Watch(WatchRule)` is a variant that carries a value: a stop by the watch says which rule, so
/// that `StopReason::Watch(WatchRule::Thrust)` prints `watch_thrust`. A `match` on a stop reason
/// must still name every case, each rule included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopReason {
    Overspeed,
    ForceLimit,
    EscSilent,
    Ina226Silent,
    NoRotation,
    SupplyHigh,
    SupplyLow,
    CurrentHigh,
    PowerHigh,
    VibrationHigh,
    Heartbeat,
    Watch(WatchRule),
    Trip,
    Client,
}

impl StopReason {
    /// Every reason, in protocol.md's table's order.
    pub const ALL: [StopReason; 18] = [
        StopReason::Overspeed,
        StopReason::ForceLimit,
        StopReason::EscSilent,
        StopReason::Ina226Silent,
        StopReason::NoRotation,
        StopReason::SupplyHigh,
        StopReason::SupplyLow,
        StopReason::CurrentHigh,
        StopReason::PowerHigh,
        StopReason::VibrationHigh,
        StopReason::Heartbeat,
        StopReason::Watch(WatchRule::Thrust),
        StopReason::Watch(WatchRule::Power),
        StopReason::Watch(WatchRule::Sound),
        StopReason::Watch(WatchRule::Speed),
        StopReason::Watch(WatchRule::Vibration),
        StopReason::Trip,
        StopReason::Client,
    ];

    /// As the `stop` line prints it: `overspeed`, `force_limit`, `esc_silent`, `ina226_silent`,
    /// `no_rotation`, `supply_high`, `supply_low`, `current_high`, `power_high`,
    /// `vibration_high`, `heartbeat`, `watch_thrust` ... `watch_vibration`, `trip`, `client`.
    pub fn word(self) -> &'static str {
        match self {
            StopReason::Overspeed => "overspeed",
            StopReason::ForceLimit => "force_limit",
            StopReason::EscSilent => "esc_silent",
            StopReason::Ina226Silent => "ina226_silent",
            StopReason::NoRotation => "no_rotation",
            StopReason::SupplyHigh => "supply_high",
            StopReason::SupplyLow => "supply_low",
            StopReason::CurrentHigh => "current_high",
            StopReason::PowerHigh => "power_high",
            StopReason::VibrationHigh => "vibration_high",
            StopReason::Heartbeat => "heartbeat",
            StopReason::Watch(rule) => rule.word(),
            StopReason::Trip => "trip",
            StopReason::Client => "client",
        }
    }

    /// From that word; `None` for any other.
    pub fn from_word(word: &str) -> Option<StopReason> {
        find(&StopReason::ALL, word, StopReason::word)
    }

    /// **Whether Retry must first hear that the propeller was inspected** (protocol.md, "After a
    /// stop or a reset"): after every stop but a client's own and a link-loss stop, which need
    /// nothing more. motor.rs keeps the same rule for `arm`'s `inspection_needed`.
    pub fn needs_inspection(self) -> bool {
        match self {
            StopReason::Client | StopReason::Heartbeat => false,
            _ => true,
        }
    }
}

/// **The `event` line's `kind`** for the sequencer's progress (protocol.md, "Other lines"), with
/// `stopped`, proposed beside protocol.md's kinds: it carries the stopped page's sentence, made
/// once in banner.rs, to every client and to events.csv, so that the page and the screen show
/// the same words. `clock`, `client`, `card` and `report` are the firmware's own and are not
/// here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    Start,
    Silence,
    Sweep,
    Point,
    Turn,
    Range,
    Power,
    ZeroDrift,
    Inspected,
    Retry,
    Done,
    Ended,
    Interrupted,
    Stopped,
}

impl EventKind {
    /// Every kind, protocol.md's first and `stopped` last.
    pub const ALL: [EventKind; 14] = [
        EventKind::Start,
        EventKind::Silence,
        EventKind::Sweep,
        EventKind::Point,
        EventKind::Turn,
        EventKind::Range,
        EventKind::Power,
        EventKind::ZeroDrift,
        EventKind::Inspected,
        EventKind::Retry,
        EventKind::Done,
        EventKind::Ended,
        EventKind::Interrupted,
        EventKind::Stopped,
    ];

    /// As the `event` line prints it: `start`, `silence`, `sweep`, `point`, `turn`, `range`,
    /// `power`, `zero_drift`, `inspected`, `retry`, `done`, `ended`, `interrupted`, `stopped`.
    pub fn word(self) -> &'static str {
        match self {
            EventKind::Start => "start",
            EventKind::Silence => "silence",
            EventKind::Sweep => "sweep",
            EventKind::Point => "point",
            EventKind::Turn => "turn",
            EventKind::Range => "range",
            EventKind::Power => "power",
            EventKind::ZeroDrift => "zero_drift",
            EventKind::Inspected => "inspected",
            EventKind::Retry => "retry",
            EventKind::Done => "done",
            EventKind::Ended => "ended",
            EventKind::Interrupted => "interrupted",
            EventKind::Stopped => "stopped",
        }
    }

    /// From that word; `None` for any other.
    pub fn from_word(word: &str) -> Option<EventKind> {
        find(&EventKind::ALL, word, EventKind::word)
    }
}

/// **events.csv's `kind` column** (protocol.md, "The CSV files"); record.rs says which line
/// becomes which.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventsRowKind {
    Command,
    Reply,
    Boot,
    Stop,
    Warning,
    Event,
    Note,
    Clock,
    Client,
    Card,
}

impl EventsRowKind {
    /// Every kind, in protocol.md's order.
    pub const ALL: [EventsRowKind; 10] = [
        EventsRowKind::Command,
        EventsRowKind::Reply,
        EventsRowKind::Boot,
        EventsRowKind::Stop,
        EventsRowKind::Warning,
        EventsRowKind::Event,
        EventsRowKind::Note,
        EventsRowKind::Clock,
        EventsRowKind::Client,
        EventsRowKind::Card,
    ];

    /// `command`, `reply`, `boot`, `stop`, `warning`, `event`, `note`, `clock`, `client` or
    /// `card`.
    pub fn word(self) -> &'static str {
        match self {
            EventsRowKind::Command => "command",
            EventsRowKind::Reply => "reply",
            EventsRowKind::Boot => "boot",
            EventsRowKind::Stop => "stop",
            EventsRowKind::Warning => "warning",
            EventsRowKind::Event => "event",
            EventsRowKind::Note => "note",
            EventsRowKind::Clock => "clock",
            EventsRowKind::Client => "client",
            EventsRowKind::Card => "card",
        }
    }

    /// From that word; `None` for any other.
    pub fn from_word(word: &str) -> Option<EventsRowKind> {
        find(&EventsRowKind::ALL, word, EventsRowKind::word)
    }
}

/// **points.csv's `kind` column** (protocol.md, "The CSV files"): what a row's window was for, as
/// [`WindowKind::word`] prints it, without the sweep, attempt and point the row's own columns
/// hold. points_csv.rs reads a row's kind back with it, so the words the board prints and the
/// words its report reads are one table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    Silence,
    ZeroBefore,
    ZeroTurn,
    ZeroAfter,
    Dwell,
    SilenceAfter,
}

impl RowKind {
    /// Every kind, in the order a run first writes each.
    pub const ALL: [RowKind; 6] = [
        RowKind::Silence,
        RowKind::ZeroBefore,
        RowKind::Dwell,
        RowKind::ZeroTurn,
        RowKind::ZeroAfter,
        RowKind::SilenceAfter,
    ];

    /// `silence`, `zero_before`, `zero_turn`, `zero_after`, `dwell` or `silence_after`.
    pub fn word(self) -> &'static str {
        match self {
            RowKind::Silence => "silence",
            RowKind::ZeroBefore => "zero_before",
            RowKind::ZeroTurn => "zero_turn",
            RowKind::ZeroAfter => "zero_after",
            RowKind::Dwell => "dwell",
            RowKind::SilenceAfter => "silence_after",
        }
    }

    /// From that word; `None` for any other.
    pub fn from_word(word: &str) -> Option<RowKind> {
        find(&RowKind::ALL, word, RowKind::word)
    }

    /// **Whether it is one of the three zeros**, which the zero line runs between.
    pub fn is_zero(self) -> bool {
        match self {
            RowKind::ZeroBefore | RowKind::ZeroTurn | RowKind::ZeroAfter => true,
            RowKind::Silence | RowKind::Dwell | RowKind::SilenceAfter => false,
        }
    }
}

/// **What made a recorded file**: a microphone at its position, or the vibration sensor
/// (protocol.md, "Vibration": index.csv lists its files with `vibration` as the microphone).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Microphone(Position),
    Vibration,
}

impl Source {
    /// index.csv's `microphone` column: the position's word, or `vibration`.
    pub fn word(self) -> &'static str {
        match self {
            Source::Microphone(position) => position.word(),
            Source::Vibration => "vibration",
        }
    }
}

// --- flags ----------------------------------------------------------------------------------

/// **One flag word** of points.csv, the `dwell` line, the telemetry and status lines
/// (protocol.md, "The CSV files", points.csv's `flags`; "Telemetry and status lines", the flags
/// row), and `dry_run`, proposed beside them, which marks every row and line of a dry run so
/// that no file of one can be taken for data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flag {
    Unsettled,
    Aborted,
    ThrottleLimited,
    InRange,
    NearPower,
    ZeroDrift,
    CardError,
    RoomChanged,
    Above9v,
    WatchArmed,
    NearSpeedCap,
    HeartbeatLate,
    Hx711Late,
    LostSample,
    VibrationLost,
    I2cError,
    AudioOverrun,
    LinkDrop,
    DryRun,
}

impl Flag {
    /// **Every flag, in the order [`Flags::words`] prints them**: points.csv's eight in its order,
    /// then the status line's others in theirs, then `dry_run`.
    pub const ALL: [Flag; 19] = [
        Flag::Unsettled,
        Flag::Aborted,
        Flag::ThrottleLimited,
        Flag::InRange,
        Flag::NearPower,
        Flag::ZeroDrift,
        Flag::CardError,
        Flag::RoomChanged,
        Flag::Above9v,
        Flag::WatchArmed,
        Flag::NearSpeedCap,
        Flag::HeartbeatLate,
        Flag::Hx711Late,
        Flag::LostSample,
        Flag::VibrationLost,
        Flag::I2cError,
        Flag::AudioOverrun,
        Flag::LinkDrop,
        Flag::DryRun,
    ];

    /// The word, as protocol.md writes it.
    pub fn word(self) -> &'static str {
        match self {
            Flag::Unsettled => "unsettled",
            Flag::Aborted => "aborted",
            Flag::ThrottleLimited => "throttle_limited",
            Flag::InRange => "in_range",
            Flag::NearPower => "near_power",
            Flag::ZeroDrift => "zero_drift",
            Flag::CardError => "card_error",
            Flag::RoomChanged => "room_changed",
            Flag::Above9v => "above_9v",
            Flag::WatchArmed => "watch_armed",
            Flag::NearSpeedCap => "near_speed_cap",
            Flag::HeartbeatLate => "heartbeat_late",
            Flag::Hx711Late => "hx711_late",
            Flag::LostSample => "lost_sample",
            Flag::VibrationLost => "vibration_lost",
            Flag::I2cError => "i2c_error",
            Flag::AudioOverrun => "audio_overrun",
            Flag::LinkDrop => "link_drop",
            Flag::DryRun => "dry_run",
        }
    }

    /// From that word; `None` for any other.
    pub fn from_word(word: &str) -> Option<Flag> {
        find(&Flag::ALL, word, Flag::word)
    }

    /// The flag's bit in [`Flags`]. `self as u32` is the variant's number, its place in the
    /// `enum` from 0 -- which a fieldless enum can be cast to -- so each flag has a bit of its
    /// own.
    fn bit(self) -> u32 {
        1 << (self as u32)
    }
}

/// **A set of flags**: each [`Flag`] in it or not, one bit each, so a set is one number that
/// costs nothing to copy or merge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    bits: u32,
}

impl Flags {
    /// The empty set: no flag.
    pub fn none() -> Flags {
        Flags { bits: 0 }
    }

    /// A set of these flags.
    pub fn of(flags: &[Flag]) -> Flags {
        let mut set = Flags::none();
        for &flag in flags {
            set.insert(flag);
        }
        set
    }

    /// Put `flag` in the set; already in, nothing changes.
    pub fn insert(&mut self, flag: Flag) {
        self.bits |= flag.bit();
    }

    /// Take `flag` out of the set.
    pub fn remove(&mut self, flag: Flag) {
        self.bits &= !flag.bit();
    }

    /// Whether `flag` is in the set.
    pub fn contains(self, flag: Flag) -> bool {
        self.bits & flag.bit() != 0
    }

    /// Whether the set holds no flag.
    pub fn is_empty(self) -> bool {
        self.bits == 0
    }

    /// Every flag of `other` added: how flags gather over an interval or a window.
    pub fn merge(&mut self, other: Flags) {
        self.bits |= other.bits;
    }

    /// **The words, in [`Flag::ALL`]'s order, `separator` between them**; empty for none. A
    /// line's flags take a comma ([`Flags::line_words`]), points.csv's a `;`, as its cells are
    /// separated by commas.
    pub fn words(self, separator: &str) -> String {
        let mut out = String::new();
        for flag in Flag::ALL {
            if self.contains(flag) {
                if !out.is_empty() {
                    out.push_str(separator);
                }
                out.push_str(flag.word());
            }
        }
        out
    }

    /// **A line's `flags=` value**: the words separated by commas, `-` for none (protocol.md, the
    /// flags row).
    pub fn line_words(self) -> String {
        match self.is_empty() {
            true => "-".to_string(),
            false => self.words(","),
        }
    }
}

// --- refusals, stops and an experiment's history ----------------------------------------------

/// **Why something was refused**: the error's code, as `error <command> code=<code>` prints it,
/// and its words, for `text=`. The firmware's parameters.rs keeps the same pair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: &'static str,
    pub text: String,
}

/// **A stop**, as the `stop` line has it (protocol.md, "Other lines"): `stop time_us=<n>
/// reason=<reason> value=<value>`.
#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    pub time_us: i64,
    pub reason: StopReason,
    /// The value, as the line prints it (protocol.md, "Limits"): RPM, g, ms, mV, mA, W, the
    /// excursion in % or dB, the client's name, or for `trip` the rule fired.
    pub value: String,
}

/// **Why a run waits** (protocol.md, "After a stop or a reset"): a stop; or an order motor.rs
/// refused inside the run, which protocol.md does not cover and which waits with no inspection
/// asked, as nothing failed on the stand -- an arming that failed, the motor never having turned,
/// or a speed refused, after which the frames are stopped.
#[derive(Clone, Debug, PartialEq)]
pub enum WaitReason {
    Stopped(Stop),
    /// `Motor::arm` answered with an error: `esc_silent`, `supply`, ...
    NotArmed {
        time_us: i64,
        code: String,
    },
    /// `Motor::speed` answered with an error: `not_armed`, `above_speed_cap`, ... motor.rs then
    /// keeps the target it had, so the sequence stops the frames.
    SpeedRefused {
        time_us: i64,
        code: String,
    },
}

impl WaitReason {
    /// When it happened.
    pub fn time_us(&self) -> i64 {
        match self {
            WaitReason::Stopped(stop) => stop.time_us,
            WaitReason::NotArmed { time_us, .. } | WaitReason::SpeedRefused { time_us, .. } => {
                *time_us
            }
        }
    }

    /// Whether Retry must first hear `inspected=yes`: never after a refused order, which is no
    /// fault of the propeller's.
    pub fn needs_inspection(&self) -> bool {
        match self {
            WaitReason::Stopped(stop) => stop.reason.needs_inspection(),
            WaitReason::NotArmed { .. } | WaitReason::SpeedRefused { .. } => false,
        }
    }
}

/// **A stop as config.json's `stops` keeps it** (protocol.md, "config.json"): the stop, where the
/// run was -- sweep, attempt, leg and point, each `None` where it had none, as in the silence --
/// and when its inspection was confirmed.
#[derive(Clone, Debug, PartialEq)]
pub struct StopRecord {
    pub why: WaitReason,
    pub sweep: Option<u32>,
    pub attempt: Option<u32>,
    pub leg: Option<Leg>,
    pub point: Option<u32>,
    /// When `experiment retry inspected=yes` confirmed the inspection; `None` until then, and
    /// for a stop that needs none.
    pub inspected_us: Option<i64>,
}

/// **How far an experiment has gone**: config.json's `progress` member, proposed beside
/// protocol.md's, which Retry by id reads back to resume the interrupted sweep (protocol.md,
/// "After a stop or a reset"). `Default` is where Start leaves it: nothing kept yet.
///
/// **It is never behind the card**: the sequence writes config.json again before it queues any
/// recording's files, so after a reset it names every attempt and recording whose files may be
/// on the card, and a resumed run numbers and names its own past them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// Whether the silence's row and files were kept: a resumed experiment without them records
    /// the silence first, as protocol.md's step 0 comes "once, first".
    pub silence_kept: bool,
    /// Whether the silence after's row and files were kept: a resumed run with its sweeps done
    /// records it unless they were.
    pub silence_after_kept: bool,
    /// Sweeps finished, their zero after taken.
    pub sweeps_done: u32,
    /// The sweep under way, from 1; 0 before the first.
    pub sweep: u32,
    /// Its attempt, from 1: a Retry runs the sweep again as its next attempt, whose files are
    /// named for it, so that a retried sweep never writes over the stopped attempt's.
    pub attempt: u32,
    /// Recordings made so far, the silence the first: the telemetry line's `recording` counts on
    /// from it.
    pub recordings: u32,
}

/// **The board's clock, dated** (protocol.md, "config.json", `clock`): the first `time` line
/// arrived at `set_time_us`, at the wall time `unix_ms`, `utc_offset_min` east of UTC, from the
/// client `by`. Every time in the experiment's files is dated from it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clock {
    pub set_time_us: i64,
    pub unix_ms: i64,
    pub utc_offset_min: i32,
    pub by: String,
}

// --- the telemetry record -------------------------------------------------------------------

/// **One telemetry line, as a value** (protocol.md, "Telemetry and status lines"), built every
/// `telemetry_period_ms` whether a client shows it or not: printed to the clients that asked
/// ([`Telemetry::line`]), appended to telemetry.csv ([`Telemetry::csv_row`]), and read by the
/// settle test, the watch and the window means -- one record, so the line, the file and the
/// means cannot disagree. record.rs prints it.
///
/// **The fields are the line's keys, in its order.** `None` is the line's `-`: a value the line
/// does not carry, as a sample is printed once, in the line after it was ready. A raw count
/// stays the integer the line prints, so a mean summed from it is exact.
///
/// `Default` gives a record with nothing in it, `idle` and every value `-`; a test or the
/// firmware fills what it has with *struct update syntax*: `Telemetry { time_us: 50_000,
/// cell_raw: Some(104_125), ..Telemetry::default() }`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Telemetry {
    /// Counted every period, shown or not: a gap is a dropped line.
    pub sequence: u32,
    /// When the line closed.
    pub time_us: i64,
    /// The motor's state.
    pub state: MotorState,
    /// The speed loop's target and its ramped set point, while the loop runs: printed to the
    /// whole RPM.
    pub target_rpm: Option<f32>,
    pub set_point_rpm: Option<f32>,
    /// The throttle in DShot steps, 0 to 1999.
    pub throttle: u16,
    /// The ESC's replies in the period: good and failed.
    pub good_replies: u32,
    pub bad_replies: u32,
    /// The mean electrical RPM of the good replies that carry a speed; `None` without one.
    pub electrical_rpm: Option<u32>,
    /// The HX711's sample, its 24-bit count, and when it was ready.
    pub cell_time_us: Option<i64>,
    pub cell_raw: Option<i32>,
    /// The INA226's result: when it was ready, the bus voltage register (1.25 mV a step) and the
    /// shunt voltage register (2.5 µV a step, signed).
    pub ina226_time_us: Option<i64>,
    pub ina226_bus_raw: Option<u16>,
    pub ina226_shunt_raw: Option<i16>,
    /// The ESC's telemetry packet: when it arrived, its temperature in °C; its voltage and
    /// current, from its 10 mV and 10 mA steps, which the firmware always leaves `None`: the
    /// stand's ESC does not measure them (protocol.md, "The ESC's speed and packet").
    pub esc_time_us: Option<i64>,
    pub esc_temperature_c: Option<u8>,
    pub esc_voltage_mv: Option<u32>,
    pub esc_current_ma: Option<u32>,
    /// The SDP810's mean over the period, before its zero line, in Pa: printed to 0.001.
    pub wake_pa: Option<f32>,
    /// The three axes' combined RMS over the period, each less its mean, in mg: printed to 0.1.
    pub vibration_mg: Option<f32>,
    /// **The recording in progress**, counted from 1 with the silence the first, then each
    /// dwell's, then the silence after's; `None` outside a recording. protocol.md never defines
    /// the key: this reading matches its example, `recording=7` at point 6 of sweep 1's up leg --
    /// the silence and six dwells.
    pub recording: Option<u32>,
    /// The line's flags, gathered over the period.
    pub flags: Flags,
}

// --- the board's health -----------------------------------------------------------------------

/// **The main board's health, once a second** (protocol.md, "The board's health"): how busy its
/// busier core was, the internal RAM and the PSRAM free, the chip's temperature, and how busy each
/// of its two cores was, read by the firmware's health.rs. One record, two prints, as the
/// telemetry record's: the end of the status line ([`HealthRow::status_fields`]) and a row of an
/// experiment's health.csv ([`HealthRow::csv_row`]), so that the two cannot disagree. record.rs
/// prints it.
///
/// `None` is a value the board could not read: a load before its second reading of the idle
/// task's counter, the PSRAM without PSRAM, the temperature without its sensor; printed `-` in
/// the line and an empty cell in the file, never a zero.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HealthRow {
    /// When the values were read, µs since boot: the moment the main loop's core's idle task's
    /// counter was read.
    pub time_us: i64,
    /// **The busier core's load**: the greater of [`HealthRow::cpu0_percent`] and
    /// [`HealthRow::cpu1_percent`], `None` unless both were read, in %: printed to 0.1. Before
    /// firmware 0.7, which ran one core, that core's load.
    pub cpu_percent: Option<f32>,
    /// The internal RAM free now, and the least it has been since boot, each internal heap's own
    /// low-water mark summed, in KB of 1,024 bytes, rounded down.
    pub internal_free_kb: Option<u32>,
    pub internal_min_kb: Option<u32>,
    /// The PSRAM free now, in KB of 1,024 bytes, rounded down.
    pub psram_free_kb: Option<u32>,
    /// The chip's own temperature sensor, in °C: the driver's whole degrees less its calibration's
    /// tenths, printed to 0.1.
    pub chip_c: Option<f32>,
    /// **Each core's load**: the share of core 0's time, the system's, and of core 1's, the
    /// measurement's, not spent in its FreeRTOS idle task since the reading before, a second, in
    /// %: printed to 0.1. From firmware 0.7 on, after the other values, so that every column
    /// before keeps its place.
    pub cpu0_percent: Option<f32>,
    pub cpu1_percent: Option<f32>,
}

// --- what the board measures, beside the telemetry record -------------------------------------

/// **A speed for the rules**: the settle test, the speed watch and the window's speed mean. From a
/// telemetry record, its electrical RPM ÷ `pole_pairs`, weighted by its good replies; in a dry run,
/// the simulated motor's ([`plant`](crate::plant)).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpeedSample {
    /// The record's time.
    pub time_us: i64,
    /// The shaft's speed, in RPM.
    pub rpm: f32,
    /// How much it counts in a mean: the record's good replies.
    pub weight: u32,
}

/// **A microphone's A-weighted level over one 50 ms block**, from its bus's thread, for the
/// sound rule of the watch (protocol.md, "The watch").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundBlock {
    pub position: Position,
    /// When the block ended.
    pub time_us: i64,
    /// dB SPL at the nominal sensitivity, as the recorder measures it, before the position's
    /// offset: the rule compares a block with its own median, so the offset cancels.
    pub level_db: f32,
}

/// **The vibration sensor's 50 ms block**, for the vibration rule of the watch (protocol.md, "The
/// watch"): each axis's RMS less its mean over the block's samples, in the stand's axes, in mg --
/// points.csv's `vibration_x_mg` ... `vibration_z_mg` over 50 ms instead of a window (the crate's
/// vibration.rs makes it on the main loop, from the sums the tower's thread hands over).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VibrationBlock {
    /// When the block ended: its first sample's moment plus 50 ms.
    pub time_us: i64,
    /// x, y and z, in [`Axis::ALL`]'s order.
    pub levels_mg: [f32; 3],
}

/// **One once-a-second read of the room's air**, with its time (protocol.md, "Analysis", The
/// room's air): each `None` without its sensor. `temperature_c` and `humidity_percent` are the
/// room's: the temperature the SHT45's made the room's with its offset while it answers, else the
/// BMP280's with its own (the crate's air.rs, `room_temperature`), the humidity the SHT45's alone.
/// The parts' own readings come beside them, as each measured it among the electronics, before
/// any offset: the SHT45's temperature and humidity, and the BMP280's own temperature, its die's,
/// which its pressure's compensation reads; then each made the room's with its own offset, the
/// SHT45's temperature and humidity and the BMP280's temperature, `None` with its part silent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoomRead {
    pub time_us: i64,
    pub pressure_pa: Option<f32>,
    pub temperature_c: Option<f32>,
    pub humidity_percent: Option<f32>,
    pub sht45_temperature_c: Option<f32>,
    pub sht45_humidity_percent: Option<f32>,
    pub bmp280_temperature_c: Option<f32>,
    pub sht45_room_temperature_c: Option<f32>,
    pub sht45_room_humidity_percent: Option<f32>,
    pub bmp280_room_temperature_c: Option<f32>,
}

/// **One AHT20 measurement in a run**, with the time it was read (protocol.md, "Analysis", The
/// room's air): the AHT20 of the AHT20 and BMP280 module, among the electronics, measured every
/// 2 s while an experiment runs, as its datasheet advises against its own warming. Its own
/// reading, and the same made the room's with config.json's `aht20_temperature_offset_c`, its
/// humidity moved to that temperature (the crate's air.rs, `room_air`): never the room's, whose
/// temperature is the SHT45's or the BMP280's and whose humidity is the SHT45's alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aht20Read {
    pub time_us: i64,
    pub temperature_c: f32,
    pub humidity_percent: f32,
    pub room_temperature_c: f32,
    pub room_humidity_percent: f32,
}

/// **One microphone's recording of a window, as it came back.**
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundLevel {
    pub position: Position,
    /// The recording's A-weighted level, dB SPL at the nominal sensitivity, before the position's
    /// offset (the recorder's `level_db`); `None` for a recording of zeros: a silent microphone.
    pub level_db: Option<f32>,
    /// Frames lost to DMA overruns inside it, 0 expected.
    pub dropped_frames: u32,
}

/// **The vibration recording's summary of a window** (protocol.md, "Analysis", Vibration): each
/// axis's RMS less its mean in the stand's axes, in mg; the measured rate; the samples lost.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VibrationSummary {
    pub x_mg: f64,
    pub y_mg: f64,
    pub z_mg: f64,
    pub rate_hz: f64,
    pub lost: u32,
}

/// **A window's recordings, once every one asked for is back**: each microphone's, and the
/// vibration sensor's when it recorded. A position asked for and missing here was given up on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordingsBack {
    pub sound: Vec<SoundLevel>,
    pub vibration: Option<VibrationSummary>,
}

// --- the setup and the parameters -----------------------------------------------------------

/// **The five numbers that make a sweep's points**, in RPM (protocol.md, "Points"): set at setup
/// or copied from the base.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointNumbers {
    pub start_rpm: f32,
    pub top_rpm: f32,
    pub step_up_rpm: f32,
    pub step_down_rpm: f32,
    /// `None` until set: the down step, so that the top is not measured twice.
    pub down_offset_rpm: Option<f32>,
}

/// **The propeller's fields** at setup (protocol.md, "Commands", `experiment set`): empty in a
/// baseline.
#[derive(Clone, Debug, PartialEq)]
pub struct Propeller {
    /// `propeller=`: its id, as typed.
    pub id: String,
    pub diameter_mm: Option<f32>,
    pub blades: Option<u32>,
    /// From a scale, optional; the cell weighs it as well.
    pub mass_g: Option<f32>,
    /// PLA unless another's layer strength and density are typed.
    pub material: String,
    pub layer_strength_mpa: Option<f32>,
    pub density_g_cm3: Option<f32>,
}

/// **The setup of an experiment: the draft's fields** (protocol.md, "Commands", `experiment new`
/// and `experiment set`; `dry_run` and `top_turn_zero` proposed beside them). draft.rs makes,
/// sets, checks and shows it; check.rs judges it; config.json keeps it.
#[derive(Clone, Debug, PartialEq)]
pub struct Setup {
    pub kind: Kind,
    /// The motor's spin direction, the ESC's own unless reversed.
    pub direction: Direction,
    /// 1 to 40 letters, digits, `-` and `_`.
    pub name: String,
    /// ASCII, as typed; empty for none.
    pub description: String,
    /// The room's temperature as typed, used only when neither the SHT45 nor the BMP280 gives one.
    pub room_temperature_c: Option<f32>,
    pub propeller: Propeller,
    /// The sweep's five numbers.
    pub points: PointNumbers,
    /// The dwell, 5 to 30 s.
    pub dwell_s: u32,
    /// Sweeps, 1 to 10.
    pub sweeps: u32,
    /// **A zero at the top's turn**, `top_turn_zero`, yes by default: the up leg's end comes down
    /// to the start, cuts the throttle, coasts and zeros before the down leg. With no, the motor
    /// runs on from the up leg's last point into the down leg's first under the ramp, and the
    /// sweep keeps its zero before and its zero after alone.
    pub top_turn_zero: bool,
    /// The base's id.
    pub base: Option<String>,
    /// The experiment whose points were copied (`copy_points=yes`).
    pub points_from: Option<String>,
    /// **A dry run**, a rehearsal in which the motor never turns: the ESC armed at zero throttle
    /// only, the speed simulated by plant.rs, everything else recorded for real and marked.
    pub dry_run: bool,
    /// **The vibration's watch and ceiling for this experiment**, `watch_vibration_percent`,
    /// `watch_vibration_floor_g` and `vibration_limit_g`: a new draft's from the kept parameters
    /// of the same names, as its dwell is from `dwell_s`, then set for it alone.
    pub vibration: VibrationLimits,
}

/// **The vibration's three settings** (protocol.md, "The watch" and "Limits"), the draft's
/// fields of the kept parameters' names: the watch's band, `watch_percent` of a block's running
/// median and at least `watch_floor_g` above it, and the ceiling, `limit_g` of RMS over 0.5 s on
/// any axis. A percentage or a ceiling of 0 turns its rule off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VibrationLimits {
    pub watch_percent: f32,
    pub watch_floor_g: f32,
    pub limit_g: f32,
}

/// **protocol.md's defaults**: the band twice the median -- 100 % of it above it -- and at least
/// 1 g above it, and the ceiling at 11 g. The measured levels they rest on are protocol.md's.
impl Default for VibrationLimits {
    fn default() -> VibrationLimits {
        VibrationLimits {
            watch_percent: 100.0,
            watch_floor_g: 1.0,
            limit_g: 11.0,
        }
    }
}

/// **A microphone recorded in the run**: its position, and its offset in dB from the swap test
/// (protocol.md, "config.json", `calibration`), taken off its level in points.csv.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Microphone {
    pub position: Position,
    pub offset_db: f32,
}

/// **The parameters an experiment runs with**, copied from the firmware's at Start ("an experiment
/// runs with the values it started with": protocol.md, "Parameters"). The fields are the
/// parameters' own names, so the firmware fills them one for one; only those the crate's rules
/// read are here.
#[derive(Clone, Debug, PartialEq)]
pub struct RunParameters {
    pub pole_pairs: Option<u32>,
    pub shunt_milliohm: f32,
    pub throttle_margin: f32,
    pub ramp_up_rpm_per_s: f32,
    pub ramp_down_rpm_per_s: f32,
    pub arm_ms: u32,
    pub cell_rating_g: f32,
    pub counts_per_gram: Option<f32>,
    pub empty_counts: Option<f32>,
    pub moving_mass_g: Option<f32>,
    pub range_percent: f32,
    pub force_limit_percent: f32,
    pub power_soft_percent: f32,
    pub power_hard_limit_w: f32,
    /// The charger's current at the supply's voltage, from its label: config.json's
    /// `charger_current_ma` at the setting the voltage at rest is within 10 % of.
    pub charger_current_ma: u32,
    pub telemetry_period_ms: u32,
    pub kv: f32,
    /// The positions recorded, `microphones`, each with its offset.
    pub microphones: Vec<Microphone>,
    pub watch_thrust_percent: f32,
    /// **The thrust rule's floor**, in g: an excursion must pass it as well as the percentage, so
    /// that a dry run's thrust, the load cell's noise about 0 g, is not stopped on that noise.
    pub watch_thrust_floor_g: f32,
    pub watch_power_percent: f32,
    /// **The power rule's floor**, in W: an excursion must pass it as well as the percentage, so
    /// that the motor alone's few watts are not stopped on the INA226's scatter.
    pub watch_power_floor_w: f32,
    pub watch_sound_db: f32,
    pub watch_sound_ms: u32,
    pub watch_speed_percent: f32,
    pub watch_speed_ms: u32,
    /// **The vibration rule's band**: the kept parameters' values as the firmware copies them,
    /// which the sequence replaces with the experiment's own, its setup's [`VibrationLimits`],
    /// before its watch reads them. The ceiling is not here: the motor judges it, and the
    /// firmware hands it the setup's own at the arming (motor.rs), one path for it.
    pub watch_vibration_percent: f32,
    pub watch_vibration_floor_g: f32,
}

/// **protocol.md's defaults** ("Parameters"): `pole_pairs` and the calibration not set, the three
/// microphones recorded with no offset, the charger's 3,000 mA. Implementing the standard
/// `Default` trait lets a caller write `RunParameters::default()`, or `..RunParameters::default()`
/// after the fields it changes.
impl Default for RunParameters {
    fn default() -> RunParameters {
        let mut microphones = Vec::new();
        for position in Position::ALL {
            microphones.push(Microphone {
                position,
                offset_db: 0.0,
            });
        }
        RunParameters {
            pole_pairs: None,
            shunt_milliohm: 10.0,
            throttle_margin: 1.2,
            ramp_up_rpm_per_s: 2000.0,
            ramp_down_rpm_per_s: 1000.0,
            arm_ms: 1500,
            cell_rating_g: 100.0,
            counts_per_gram: None,
            empty_counts: None,
            moving_mass_g: None,
            range_percent: 90.0,
            force_limit_percent: 110.0,
            power_soft_percent: 75.0,
            power_hard_limit_w: 40.0,
            charger_current_ma: 3000,
            telemetry_period_ms: 50,
            kv: 2900.0,
            microphones,
            watch_thrust_percent: 15.0,
            watch_thrust_floor_g: 0.1,
            watch_power_percent: 12.0,
            watch_power_floor_w: 1.0,
            watch_sound_db: 10.0,
            watch_sound_ms: 200,
            watch_speed_percent: 5.0,
            watch_speed_ms: 50,
            watch_vibration_percent: 100.0,
            watch_vibration_floor_g: 1.0,
        }
    }
}

impl RunParameters {
    /// Whether the cell is calibrated: `counts_per_gram`, `empty_counts` and `moving_mass_g` all
    /// set (protocol.md, "Parameters": `arm` is refused until then).
    pub fn calibrated(&self) -> bool {
        self.counts_per_gram.is_some()
            && self.empty_counts.is_some()
            && self.moving_mass_g.is_some()
    }

    /// The telemetry line's period, in microseconds.
    pub fn telemetry_period_us(&self) -> i64 {
        self.telemetry_period_ms as i64 * 1000
    }

    /// The positions recorded, in `microphones`' order.
    pub fn positions(&self) -> Vec<Position> {
        let mut positions = Vec::new();
        for microphone in &self.microphones {
            positions.push(microphone.position);
        }
        positions
    }
}

// --- points and windows ---------------------------------------------------------------------

/// **A point of a sweep**: a target speed held for a dwell (protocol.md, "An experiment").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// The sweep, from 1.
    pub sweep: u32,
    /// Its attempt, from 1; a Retry's is the next, whose files are named for it.
    pub attempt: u32,
    pub leg: Leg,
    /// The point's place in its leg, from 1.
    pub index: u32,
    pub target_rpm: f32,
}

/// **What a window is for**: points.csv's `kind` (protocol.md, "The CSV files"), each variant
/// carrying what its row and its files' names need. A zero belongs to a sweep and an attempt;
/// a dwell to its point; the silences to neither: the silence comes before the first sweep, the
/// silence after once the last sweep's zero after is taken.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WindowKind {
    Silence,
    ZeroBefore { sweep: u32, attempt: u32 },
    ZeroTurn { sweep: u32, attempt: u32 },
    ZeroAfter { sweep: u32, attempt: u32 },
    Dwell(Point),
    SilenceAfter,
}

impl WindowKind {
    /// points.csv's `kind`: `silence`, `zero_before`, `zero_turn`, `zero_after`, `dwell` or
    /// `silence_after`, [`RowKind`]'s words.
    pub fn word(&self) -> &'static str {
        self.row_kind().word()
    }

    /// **The row's kind**, without what the variant carries: `{ .. }` in a pattern matches a
    /// variant whatever its fields hold, and `(_)` whatever its one value is.
    pub fn row_kind(&self) -> RowKind {
        match self {
            WindowKind::Silence => RowKind::Silence,
            WindowKind::ZeroBefore { .. } => RowKind::ZeroBefore,
            WindowKind::ZeroTurn { .. } => RowKind::ZeroTurn,
            WindowKind::ZeroAfter { .. } => RowKind::ZeroAfter,
            WindowKind::Dwell(_) => RowKind::Dwell,
            WindowKind::SilenceAfter => RowKind::SilenceAfter,
        }
    }

    /// **Whether the window is a recording**: the silences and a dwell record sound and
    /// vibration; a zero averages the cell, the wake and the current, and records nothing.
    pub fn records(&self) -> bool {
        match self {
            WindowKind::Silence | WindowKind::SilenceAfter | WindowKind::Dwell(_) => true,
            WindowKind::ZeroBefore { .. }
            | WindowKind::ZeroTurn { .. }
            | WindowKind::ZeroAfter { .. } => false,
        }
    }

    /// The sweep it belongs to; `None` for the silences.
    pub fn sweep(&self) -> Option<u32> {
        match self {
            WindowKind::Silence | WindowKind::SilenceAfter => None,
            WindowKind::ZeroBefore { sweep, .. }
            | WindowKind::ZeroTurn { sweep, .. }
            | WindowKind::ZeroAfter { sweep, .. } => Some(*sweep),
            WindowKind::Dwell(point) => Some(point.sweep),
        }
    }

    /// Its attempt; `None` for the silences.
    pub fn attempt(&self) -> Option<u32> {
        match self {
            WindowKind::Silence | WindowKind::SilenceAfter => None,
            WindowKind::ZeroBefore { attempt, .. }
            | WindowKind::ZeroTurn { attempt, .. }
            | WindowKind::ZeroAfter { attempt, .. } => Some(*attempt),
            WindowKind::Dwell(point) => Some(point.attempt),
        }
    }

    /// The dwell's point; `None` for the silences and a zero.
    pub fn point(&self) -> Option<Point> {
        match self {
            WindowKind::Dwell(point) => Some(*point),
            _ => None,
        }
    }
}

/// **A window**: a silence, a zero or a dwell, `[start_us, end_us)`, the start 50 ms after it
/// was asked for, as `record`'s is. Every mean of a window is counted by window.rs's rules
/// (protocol.md, "Analysis").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    pub kind: WindowKind,
    pub start_us: i64,
    pub end_us: i64,
    /// The recording's number, the telemetry line's `recording` ([`Telemetry::recording`]);
    /// `None` for a zero.
    pub recording: Option<u32>,
}

impl Window {
    /// How long it lasts.
    pub fn duration_us(&self) -> i64 {
        self.end_us - self.start_us
    }
}

// --- what a window gives ----------------------------------------------------------------------

/// **A window's means**: points.csv's values (protocol.md, "The CSV files"; "Analysis" for the
/// rules), in its column order, each `None` where it has no value -- no sample in the window, or
/// no sensor. window.rs makes them; record.rs prints them to six significant digits, the cell's
/// mean count to 0.1 count, the levels and the vibration to 0.001.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Means {
    /// The cell samples counted.
    pub samples: u32,
    /// Thrust from the last zero, in g: each row is written at once, against the zero taken
    /// before it, and the straight line from zero to zero is left to the analyzer.
    pub thrust_g: Option<f64>,
    /// The cell's raw count and its standard deviation.
    pub cell_mean: Option<f64>,
    pub cell_deviation: Option<f64>,
    /// The speed, weighted by good replies, in RPM.
    pub rpm: Option<f64>,
    pub supply_v: Option<f64>,
    pub current_a: Option<f64>,
    /// The mean of V × I.
    pub power_w: Option<f64>,
    /// V × I less V × the last zero's idle current.
    pub power_less_idle_w: Option<f64>,
    /// Each microphone's level, less its offset, in dB(A).
    pub sound_top_dba: Option<f64>,
    pub sound_plane_dba: Option<f64>,
    pub sound_bottom_dba: Option<f64>,
    /// The wake's pressure less its zero (as read for a zero or a silence), and the standard
    /// deviation of the lines' values, in Pa.
    pub wake_pa: Option<f64>,
    pub wake_deviation_pa: Option<f64>,
    pub vibration_x_mg: Option<f64>,
    pub vibration_y_mg: Option<f64>,
    pub vibration_z_mg: Option<f64>,
    pub vibration_rate_hz: Option<f64>,
    pub vibration_lost: Option<u32>,
    pub room_pressure_pa: Option<f64>,
    pub room_temperature_c: Option<f64>,
    pub room_humidity_percent: Option<f64>,
    pub esc_temperature_c: Option<f64>,
    /// **Each room sensor's own reading**, the means of its reads inside the window, before any
    /// offset: the SHT45's temperature and humidity, the BMP280's own temperature, the AHT20's
    /// temperature and humidity -- points.csv's columns after the watch's.
    pub sht45_temperature_c: Option<f64>,
    pub sht45_humidity_percent: Option<f64>,
    pub bmp280_temperature_c: Option<f64>,
    pub aht20_temperature_c: Option<f64>,
    pub aht20_humidity_percent: Option<f64>,
    /// **Each room sensor's reading made the room's** with its own offset from config.json, the
    /// means of the same reads: the SHT45's temperature and humidity, the BMP280's temperature, the
    /// AHT20's temperature and humidity -- points.csv's columns after the parts' own, the vibration
    /// rule's `watch_vibration` after them.
    pub sht45_room_temperature_c: Option<f64>,
    pub sht45_room_humidity_percent: Option<f64>,
    pub bmp280_room_temperature_c: Option<f64>,
    pub aht20_room_temperature_c: Option<f64>,
    pub aht20_room_humidity_percent: Option<f64>,
}

/// **One microphone's room over a run** (protocol.md, "Steps", the silence after): its level in
/// each silence less its offset, in dB(A); the floor, their energy mean,
/// 10·lg((10^(before/10) + 10^(after/10)) ÷ 2); after less before, in dB; and whether the two are
/// more than 3 dB apart ([`window::ROOM_CHANGE_DB`](crate::window::ROOM_CHANGE_DB)), which flags
/// the silence after's row `room_changed`. window.rs makes one for each position recorded in
/// both silences.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoomNoise {
    pub position: Position,
    pub before_dba: f64,
    pub after_dba: f64,
    pub floor_dba: f64,
    pub change_db: f64,
    pub changed: bool,
}

/// **The last `listen` the board answered before Start** (protocol.md, "Commands", `listen`),
/// kept with the experiment for information: each position's level as the reply gave it, to
/// 0.1 dB(A), `None` for its `-`, in [`Position::ALL`]'s order; and how long before Start it was
/// answered, in whole seconds. The firmware hands over one answered within 15 minutes of Start,
/// and Retry by id the one config.json held.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listened {
    pub levels_dba: [Option<f64>; 3],
    pub age_s: u32,
}

/// **config.json's `room_noise`**, the room's noise kept with every experiment for information:
/// the last `listen` before Start, each silence's level and their floor, each in dB(A) per
/// position in [`Position::ALL`]'s order, `None` where there is none. `Default` holds nothing,
/// which is also how a config.json written before the member reads.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RoomNoiseRecord {
    /// The listen, written as `listen_dba` and `listen_age_s`; `None` when there was none within
    /// 15 minutes of Start.
    pub listen: Option<Listened>,
    /// Each position's level in the silence less its offset: none until the silence is kept.
    pub silence_dba: [Option<f64>; 3],
    /// The same in the silence after: none until it is kept.
    pub silence_after_dba: [Option<f64>; 3],
    /// The two silences' energy mean, where both have a level: none until the silence after is
    /// kept.
    pub floor_dba: [Option<f64>; 3],
}

/// **What a zero read**, which every later window is reckoned from until the next zero
/// (protocol.md, "Steps", the zero line): each row is reckoned against the last zero as it is
/// written, so that a reset loses no row, and the straight line from zero to zero is left to the
/// analyzer, which has every zero's row.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ZeroReading {
    /// The cell's mean count, still: thrust = (this − raw) ÷ `counts_per_gram`.
    pub cell_mean: Option<f64>,
    /// The armed ESC's idle current, in A: power less idle = V × I − V × this.
    pub current_a: Option<f64>,
    /// The wake's pressure at rest, in Pa: the SDP810's offset.
    pub wake_pa: Option<f64>,
}

impl ZeroReading {
    /// What a zero window's means hold for the windows after it.
    pub fn from_means(means: &Means) -> ZeroReading {
        ZeroReading {
            cell_mean: means.cell_mean,
            current_a: means.current_a,
            wake_pa: means.wake_pa,
        }
    }
}

/// **Each rule's largest excursion at a point, signed, as a share of its band**: points.csv's
/// `watch_thrust` ... `watch_vibration` (protocol.md, "The CSV files"), the headroom bring-up
/// reads. 1.0 is the band's edge, where the rule fires; `None` for a rule that was off or had no
/// sample.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Excursions {
    pub thrust: Option<f32>,
    pub power: Option<f32>,
    pub sound: Option<f32>,
    pub speed: Option<f32>,
    /// The highest of the three axes', as sound's is the highest of the microphones'.
    pub vibration: Option<f32>,
}

/// **A rule of the watch that fired** (protocol.md, "The watch"; "A stop").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fired {
    pub rule: WatchRule,
    /// The excursion, signed: % of the median (thrust, power) or of the set point (speed), dB
    /// above the median for sound -- the `stop` line's value.
    pub excursion: f32,
    /// How long the excursion took, for the banner's "in 0.3 s": from the last sample inside the
    /// band to the one that fired.
    pub over_us: i64,
    /// When it fired.
    pub time_us: i64,
    /// The axis the vibration rule fired on, for the banner's "vibration y rose 140 %"; `None`
    /// for every other rule.
    pub axis: Option<Axis>,
}

// --- rows and lines ---------------------------------------------------------------------------

/// **One points.csv row**: a dwell, a zero or a silence (protocol.md, "The CSV files"). Its
/// window gives the sweep, the attempt, the leg, the index, the kind, the target and the times;
/// record.rs prints it in protocol.md's column order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointsRow {
    pub window: Window,
    pub flags: Flags,
    pub means: Means,
    pub watch: Excursions,
}

/// **One index.csv row**: a recorded file, listed once it is whole (protocol.md, "Data files").
#[derive(Clone, Debug, PartialEq)]
pub struct IndexRow {
    /// Its path inside the experiment's folder: `audio/sweep2_down_07_plane.wav`.
    pub file: String,
    pub source: Source,
    /// The window it covers: sweep, attempt, leg, point, target and times.
    pub window: Window,
    /// The window's mean speed, in RPM.
    pub rpm: Option<f64>,
}

/// **A `dwell` line** (protocol.md, "Other lines"): what the run page draws as the sweep goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DwellLine {
    pub point: Point,
    pub rpm: Option<f64>,
    pub thrust_g: Option<f64>,
    pub power_w: Option<f64>,
    pub sound_top_dba: Option<f64>,
    pub sound_plane_dba: Option<f64>,
    pub sound_bottom_dba: Option<f64>,
    pub flags: Flags,
}

/// **One events.csv row** (protocol.md, "The CSV files"): record.rs makes one from each line.
#[derive(Clone, Debug, PartialEq)]
pub struct EventsRow {
    /// The line's own `time_us` when it has one, else when it was emitted.
    pub time_us: i64,
    /// The client: `usb`, `browser3`; `None` for the board.
    pub client: Option<String>,
    pub kind: EventsRowKind,
    /// The line verbatim, a passphrase redacted.
    pub text: String,
}

/// **The status line's experiment fields** (protocol.md, "Telemetry and status lines"), from the
/// sequence: `None` prints `-`. `rpm` is the simulated motor's in a dry run; `flags` holds the
/// experiment's own: `in_range`, `near_power`, `watch_armed`, `dry_run`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunStatus {
    /// The experiment's id.
    pub experiment: Option<String>,
    pub experiment_state: ExperimentState,
    pub phase: Option<Phase>,
    pub sweep: Option<u32>,
    pub sweeps: Option<u32>,
    pub leg: Option<Leg>,
    pub point: Option<u32>,
    /// The points in the leg.
    pub points: Option<u32>,
    pub remaining_s: Option<u32>,
    pub target_rpm: Option<f32>,
    pub rpm: Option<f32>,
    /// Live thrust, from the last zero.
    pub thrust_g: Option<f64>,
    /// The watch's nearest rule, and its excursion in % of its band.
    pub watch_rule: Option<WatchRule>,
    pub watch_percent: Option<f32>,
    pub flags: Flags,
}

// --- the step machine's interface ---------------------------------------------------------------

/// **What the motor showed in one pass**, from motor.rs; in a dry run the target and the set point
/// are the simulated motor's, the state the real ESC's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MotorSeen {
    pub state: MotorState,
    pub target_rpm: f32,
    /// The ramped set point: a ramp ends when it reaches the target.
    pub set_point_rpm: f32,
    /// The throttle held at the ceiling by the loop.
    pub throttle_limited: bool,
    /// **Every stop since boot, counted**: a stop shows as this number moving, so none is missed,
    /// an idle one included, and the sequence tells its own from the motor's.
    pub stops: u32,
    /// The latest stop.
    pub last_stop: Option<Stop>,
    /// **An arming the sequence ordered that failed**, in the pass it failed: `Motor::arm`'s
    /// error, `esc_silent`, `supply` ...
    pub arm_failed: Option<Refusal>,
    /// **A speed the sequence ordered that motor.rs refused**, in the pass after the order:
    /// `Motor::speed`'s error. In a dry run the simulated motor takes every speed, and this
    /// stays `None`.
    pub speed_failed: Option<Refusal>,
}

/// **What the board saw in one pass of the main loop**, gathered by sequencer.rs: the step
/// machine's only input.
#[derive(Clone, Debug, PartialEq)]
pub struct Observed {
    pub now_us: i64,
    /// **The telemetry record that closed in this pass**, if one did, every
    /// `telemetry_period_ms`: the settle test, the watch and the window means all read these
    /// records, the same ones telemetry.csv gets.
    pub record: Option<Telemetry>,
    /// The speed the rules use, at the record's time: the record's, or the simulated motor's in
    /// a dry run.
    pub speed: Option<SpeedSample>,
    pub motor: MotorSeen,
    /// The open window's recordings, in the pass the last of them came back.
    pub recordings: Option<RecordingsBack>,
    /// Every recording buffer is home with its bus: the last save's files written and the
    /// buffers given back, so a window may open.
    pub buffers_home: bool,
    /// No card job of the experiment's outstanding.
    pub card_idle: bool,
    /// A card write failed, or the card filled (`warning card`): the experiment ends after the
    /// dwell in progress.
    pub card_failed: bool,
    /// The page last asked for is on the glass.
    pub screen_drawn: bool,
    /// New 50 ms levels, per live microphone.
    pub sound_blocks: Vec<SoundBlock>,
    /// The vibration sensor's new 50 ms blocks, each axis's level.
    pub vibration_blocks: Vec<VibrationBlock>,
    /// A new once-a-second read of the room's air.
    pub room: Option<RoomRead>,
    /// A new AHT20 measurement, one every 2 s while the experiment runs.
    pub aht20: Option<Aht20Read>,
    /// **The supply's last second**, the INA226's bus voltage over the second before, its mean and
    /// its lowest, `None` while it reads nothing: the guard on the experiment's voltage reads it
    /// ([`VoltageGuard`](crate::supply::VoltageGuard)).
    pub supply: Option<crate::supply::Second>,
}

impl Observed {
    /// **A pass in which nothing new happened** at `now_us`: no record, no stop, the card idle,
    /// the buffers home, the screen drawn, no supply read. A test or the firmware fills in what
    /// did happen.
    pub fn at(now_us: i64) -> Observed {
        Observed {
            now_us,
            record: None,
            speed: None,
            motor: MotorSeen::default(),
            recordings: None,
            buffers_home: true,
            card_idle: true,
            card_failed: false,
            screen_drawn: true,
            sound_blocks: Vec::new(),
            vibration_blocks: Vec::new(),
            room: None,
            aht20: None,
            supply: None,
        }
    }
}

/// **A screen of the experiment's** (protocol.md, "The screen"), as display.rs draws it from
/// crates/screen.
#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    /// The run page, redrawn every `status_period_ms` outside the windows, from the status.
    Run,
    /// Drawn once before a window: the window, the points in its leg, the last dwell's result.
    Recording {
        window: Window,
        points: u32,
        last: Option<DwellLine>,
    },
    /// After a stop: the banner, word for word.
    Stopped { banner: String },
}

/// **One recorded file of a window to write**: which recording, and its index.csv row, whose
/// `file` is the path to write it at.
#[derive(Clone, Debug, PartialEq)]
pub struct SavedFile {
    pub source: Source,
    pub row: IndexRow,
}

/// **A window's save**, one card job: each recording written as `<name>.new`, synced and renamed,
/// so that a power cut leaves either the whole file or a `.new` the boot removes; then its
/// index.csv row appended, then the rows waiting, then the buffers home.
#[derive(Clone, Debug, PartialEq)]
pub struct Save {
    pub window: Window,
    pub files: Vec<SavedFile>,
}

/// **What the board must do**: the step machine's only output. sequencer.rs carries each order
/// out with a call that exists already.
///
/// An enum is as large as its largest variant, here a points.csv row of some 440 bytes, and
/// Clippy suggests boxing it. A pass makes a handful of orders, which live until the pass ends,
/// so a box would cost an allocation each and save nothing: the lint is allowed here.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    /// `speed_cap_rpm` set to the top × 1.03, then `Motor::arm`: zero throttle only in a dry run,
    /// and the spin direction sent to the ESC once it is armed, before any throttle.
    Arm {
        speed_cap_rpm: f32,
        zero_only: bool,
        direction: Direction,
    },
    /// `Motor::speed`: the target through the ramps; 0 sets zero throttle and the motor coasts,
    /// still armed.
    Speed(f32),
    /// `Motor::disarm`, and the speed cap put back as it was before the experiment: never in the
    /// pass that gives zero throttle to a turning motor, which first coasts to a stop with its
    /// frames still going, so that the ESC has had its zero.
    Disarm,
    /// `Motor::stop`: a stop the sequence decided -- a rule of the watch, `trip`, a client's stop
    /// before `experiment end`.
    Stop { reason: StopReason, value: String },
    /// A page on the screen.
    Show(Page),
    /// **A window opens**: for a recording, the microphones still recorded (one that read only
    /// zeros through the silence is left out for the rest of the run) and the vibration sensor
    /// when it is there, from `start_us` for the window's length; for a zero, nothing recorded.
    /// The display stays quiet until it ends.
    OpenWindow {
        window: Window,
        microphones: Vec<Position>,
        vibration: bool,
    },
    /// A points.csv row, to the journal.
    PointsRow(PointsRow),
    /// A `dwell` line, to every client.
    DwellLine(DwellLine),
    /// A window's files to the card, then their index.csv rows.
    Save(Save),
    /// An `event` line, to every client, and so a row of events.csv.
    Event { kind: EventKind, text: String },
    /// A `warning` line: `microphone_silent`, `pushing`, `room_changed`.
    Warning { code: &'static str, text: String },
    /// **config.json written again**: before every recording's files are queued, so that it is
    /// never behind the card; at a stop, an inspection confirmed, a sweep's end, a retry, the
    /// end. The firmware writes the sequence's state as it stands when the pass's orders are
    /// carried out, so two in one pass write the same file twice.
    WriteConfig,
    /// The journal's rows to the card now: after a stop and at the end, not a second later.
    Flush,
    /// The card held against downloads, as while running.
    HoldCard,
    /// The card free again: waiting after a stop, so that the stopped recording can be
    /// downloaded and heard before Retry or End; done; ended.
    ReleaseCard,
    /// `experiments/running.txt` removed: the experiment is done or ended. The boot finds an
    /// interrupted experiment by that one file, not by reading every folder's config.json.
    RemoveMarker,
}
