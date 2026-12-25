//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The run's step machine** (protocol.md, "An experiment", "Steps", "The range rule", "A stop",
//! "After a stop or a reset"). The firmware's sequencer.rs calls [`Sequence::pass`] once a pass
//! of its main loop with what the board saw, [`Observed`], and carries out the [`Order`]s it
//! answers; the commands that act on a run -- `experiment retry`, `experiment end`, `trip` -- are
//! methods of their own. The machine never waits and never touches a peripheral, so the tests
//! drive it through a whole experiment against the simulated motor ([`plant`](crate::plant)).
//!
//! **The steps**, while running; the second column is the status line's `phase`:
//!
//! | Step | Phase | Leaves when | To |
//! |---|---|---|---|
//! | Silence | `silence` | the window has ended and every recording is back | Arming; the silence's files and row to the card meanwhile |
//! | Arming | `arm` | the motor answers armed (`speed_cap_rpm` = top × 1.03 first) | Still; or waiting when arming fails, no inspection asked, as nothing turned |
//! | Still | `zero` | 3 s with the speed at 0 | Zero, once the card is idle |
//! | Zero (before, turn, after) | `zero` | its 5 s window has ended | the up leg's first Ramp; the down leg's; the next sweep's; or, after the last sweep's zero after, the ESC disarmed, the silence after |
//! | Ramp | `ramp` | the set point has reached the target | Settle; or the leg's end when the range rule turns the up leg |
//! | Settle | `settle`, `save` | settled, the last dwell's files written, the card idle, the recording page drawn | Dwell; at 15 s the target sent again, the point `unsettled`, then Dwell |
//! | Dwell | `dwell` | the window has ended and every recording is back | the next Ramp; or the leg's end, at its last point or when a rule turns it; a stop when the watch fires |
//! | The leg's end: Slowing | `turn` | the set point has come down to the run's start | Coast, zero throttle given; straight to Coast when the set point is at the start already; with no zero at the turn (`top_turn_zero=no`), never at an up leg's end that has a down leg to run on into, which goes straight to the down leg's first Ramp |
//! | Coast | `turn` | the speed has read 0 for 3 s | Zero (turn after the up leg, after after the down leg), once the card is idle |
//! | Silence after | `silence` | the ESC idle 3 s, then its window ended and every recording back | done; its files, row, comparison and warning meanwhile |
//!
//! **Any step: a stop** -- the last live client lost, a limit, a client's `stop`, a rule of the
//! watch, `trip` -- and the run waits, but in the silence after, where nothing is left to run:
//! there the stop is kept, the window flagged `aborted` if it records, and the run goes on to
//! its end. Waiting, the recording in progress runs to its end and is saved, its point flagged
//! `aborted`; the card is released, so that the stopped recording can be downloaded and heard
//! before Retry or End. **Retry** arms, zeros and runs the stopped sweep again from its first
//! point as its next attempt, whose files are named for it so that none of the stopped attempt's
//! is written over; **End** ends it, from waiting or, after a client's stop, while running, the
//! silence after included. A sweep turned early keeps its planned top for the next sweep; a turned
//! leg still coasts and zeros, as the zero line needs its zero, unless the setup asks for no zero
//! at the turn (below). Where protocol.md is silent --
//! an arming or a speed that motor.rs refuses inside a run, End while running, the `save` phase
//! -- each rule here is a proposal, named where it is made.
//!
//! **Any step, waiting included: the supply moved from the experiment's voltage ends the run**
//! (protocol.md, "The supply"). Each pass hands the supply's last second, its mean and its lowest
//! reading, to the guard on the experiment's voltage
//! ([`VoltageGuard`](crate::supply::VoltageGuard)), the motor's `run` taken for a load: a voltage
//! held a second at rest more than 10 % from the experiment's -- the trigger's switches turned --
//! ends the run as End does, but with no stop of its own, `event kind=ended` saying what the
//! supply did. An experiment runs at one voltage, so nothing waits for a Retry.
//!
//! **No zero at the turn** (`top_turn_zero=no`, the setup's; yes by default): at the up leg's end
//! -- its last point, or a rule's turn, the range rule's outside a dwell too -- `event kind=turn`
//! says the up leg ended and that the motor runs on, and the down leg's first point is ramped to
//! at once, the loop bringing its set point down from wherever it is at `ramp_down_rpm_per_s`:
//! no slow-down to the start, no zero throttle, no coast, no zero, no spin-up. The sweep keeps its
//! zero before and its zero after, so the down leg's rows are reckoned from the zero before the
//! up leg, and the first zero after a range turn outside a dwell, which says so, is the zero
//! after -- a stop in the down leg, which never reaches it, leaves that turn to its `range` event
//! alone. A turned leg with no point to go down to still comes down to the zero after, as every
//! sweep ends in one. Nothing else changes: Retry runs the stopped sweep again from its zero
//! before, a dry run's simulated motor follows the same targets.
//!
//! **Invariants the tests hold at every step**: no window opens unless the card is idle; no card
//! order is given while a window is open; no dwell begins before the last save is home; a slow
//! card stretches a settle (`phase=save`), never a window; config.json is written before every
//! recording's files, so that it is never behind the card.
//!
//! ## How a window opens
//!
//! A window is a silence, a zero or a dwell. **A recording** -- a silence or a dwell -- is
//! planned once the last recording's buffers are home and the card is idle: its page is asked for
//! (`Order::Show(Page::Recording)`), with the window it will open, `[start_us, end_us)`, starting
//! [`SCREEN_WAIT_US`] + [`PASS_SLACK_US`] + [`WINDOW_DELAY_US`] after the ask, so that the screen
//! shows exactly the window that opens. From that pass on the machine is
//! [`quiet`](Sequence::quiet): the journal sends no flush and the display draws nothing but that
//! page. The window is ordered (`Order::OpenWindow`) once the page is drawn, or at the first pass
//! [`SCREEN_WAIT_US`] after the ask if it never is -- a display that has failed holds every
//! recording back half a second, no more -- and only while the card is still idle and the
//! buffers home: the order always comes at least [`WINDOW_DELAY_US`] before the start, as
//! `record`'s does. **A zero** records nothing and keeps the last picture: it goes quiet at once,
//! and is ordered, starting [`WINDOW_DELAY_US`] later, in a later pass that sees the card idle.
//! Going quiet one pass before the order means no card job can slip in between the card seen
//! idle and the window.
//!
//! A window is over once its end has passed; its analysis waits for its recordings and for the
//! telemetry record that closes its sums. Then its points.csv row, and for a recording its
//! `dwell` line and its save, the files written while the next point ramps and settles.
//!
//! ## A stop, and the card
//!
//! The motor counts every stop ([`MotorSeen::stops`](crate::MotorSeen)); a count that moves is a
//! stop, the sequence's own (a rule of the watch, `trip`, a client's stop before `end`) or the
//! motor's (a limit, the heartbeat, a client's `stop`). At a stop the run waits: the window in
//! progress runs to its end and is kept, flagged `aborted` (one whose end had already passed is
//! whole, and kept unflagged); `event kind=stopped` carries the banner, the stopped page's
//! sentence made once in banner.rs; once the recording has ended the stopped page is shown,
//! config.json written and the journal flushed; once the card is idle again it is released.
//!
//! **The card is held** while the run goes: Start held it before making the folder, as Retry by
//! id does before rewriting config.json, and Retry, End and the supply's end hold it again
//! ([`Order::HoldCard`]) before they write. It is released once the run waits, is done or ended, after its last card
//! job has finished: web.rs counts its holders, so a hold and a release always pair.
//!
//! **The motor is disarmed only once it is still.** A run that ends with the motor turning -- End
//! while running, a card that fails, the supply moved in a coast or in a dry run's
//! ramp, settle or dwell -- gives zero throttle, lets the motor coast to 0 with its
//! frames still going, and disarms after, so that the ESC has had its zero throttle before the
//! line goes quiet. A card that fails brings the motor down to the run's start first, as a leg's
//! end does (below); End is a client's stop, and the supply ends a run only with its motor at rest.
//!
//! ## A planned stop comes down under the loop first
//!
//! **Zero throttle from speed brakes, and the charger cannot take it.** The bench's ESC runs AM32
//! with complementary PWM, which brakes hard at zero throttle -- 1,750 RPM to 0 in about 0.2 s --
//! and sends the motor's energy back into the supply; a USB charger shut itself off at every
//! `speed rpm=0` from 22,000 RPM with the motor alone, and stayed off until it was unplugged. The
//! energy goes as the speed squared: a turn's stop from 20,000 RPM, 83 % of it, did not trip it
//! the once it was tried, nor did stops from 10,000 RPM and below, under a quarter, ever; another
//! charger may trip lower. So **every stop the run plans** -- each leg's end, the turn's and the
//! zero after's, of every sweep and attempt, and the end a failed card makes; with no zero at the
//! turn the turn is no stop, and a sweep's one is its zero after's -- first sends the run's start
//! as the target ([`Order::Speed`]): the speed loop brings its set point down at
//! `ramp_down_rpm_per_s`, 1,000 RPM/s by default, about 18 s from 20,000 RPM to a 2,200 start,
//! slower than the motor slows by itself, so that the loop never has to brake. Measured on the
//! bench with the motor alone: every ramp down of a baseline's down leg, 1,500 RPM at a time from
//! 19,250 to 2,750 at that rate, kept the ESC's current at 74 mA or more and its throttle at 214
//! or more, the speed following the set point and the supply below its voltage at rest; a
//! propeller's drag only slows the motor faster. Once the set point is there, zero throttle, and
//! the coast is counted as ever. A set point at the start or below it already, as after a leg
//! whose last point is the start, or with the motor at rest or still spinning up from it, goes
//! straight to the zero throttle. **Nothing is recorded meanwhile**: no window, no row, no watch;
//! the telemetry records go on as through any ramp, and the status line's `phase` is `turn`, as
//! for the coast.
//!
//! **No stop that is not planned waits for it**: a limit, the heartbeat, a client's stop (End
//! while running among them), a rule of the watch and `trip` are motor.rs's stops, zero throttle at
//! once, and the run waits or ends with the motor coasting. **A card's end is still driven while
//! it comes down**, after its `event kind=ended`, so it keeps what a running step has: the
//! heartbeat judged ([`Sequence::heartbeat_judged`]), End taken as a client's stop
//! ([`Sequence::end`]), a limit's stop kept in the run's stops, and the phase `turn`.
//!
//! **The firmware calls [`Sequence::pass`] for as long as it keeps the sequence**, waiting and
//! finished too: the last files are written, the motor disarmed and the card released in those
//! passes.

use crate::banner::{self, BannerFacts};
use crate::files;
use crate::plan::{self, Plan};
use crate::points::{self, Legs};
use crate::settle::{SettleTest, SettleVerdict};
use crate::supply::{Moved, VoltageGuard};
use crate::turning::{TurnReason, Turning};
use crate::types::{
    ConfigState, Direction, DwellLine, EventKind, Excursions, ExperimentState, Fired, Flag, Flags,
    IndexRow, Kind, Leg, Means, MotorState, Observed, Order, Page, Phase, Point, PointsRow,
    Position, Progress, RecordingsBack, Refusal, RoomNoise, RoomNoiseRecord, RunParameters,
    RunStatus, Save, SavedFile, Setup, Source, Stop, StopReason, StopRecord, WaitReason, WatchRule,
    Window, WindowKind, ZeroReading,
};
use crate::watch::{self, Watch};
use crate::window::{self, WindowSums};

/// The motor still before a zero.
pub const STILL_US: i64 = 3_000_000;

/// A zero's average.
pub const ZERO_US: i64 = 5_000_000;

/// After a coast reads 0, before its zero.
pub const AFTER_COAST_US: i64 = 3_000_000;

/// **The ESC idle this long before the silence after's page is asked**: AM32 restarts 2 s after
/// its last frame and plays a 0.6 s tune, both over before the room is heard.
pub const AFTER_DISARM_US: i64 = 3_000_000;

/// A window starts this long after it is asked for, as `record` does.
pub const WINDOW_DELAY_US: i64 = 50_000;

/// The longest a window waits for the recording page to be drawn.
pub const SCREEN_WAIT_US: i64 = 500_000;

/// **How late a pass may come and still order a window on time.** A recording is planned to start
/// this much later than the page's wait and the recorder's delay need: the main loop's passes come
/// about a millisecond apart and never exactly on the wait's end, so without it the first pass
/// after a page that is never drawn would always find the start too close, plan the window again
/// and ask for the page again, for ever. A pass later still plans the window again.
pub const PASS_SLACK_US: i64 = 20_000;

/// `speed_cap_rpm` is the top times this (protocol.md, "Steps", step 1).
pub const SPEED_CAP_SHARE: f32 = 1.03;

/// **How far below zero a dwell's thrust says the propeller pushes**, as a share of the cell's
/// rating: 1 g on the 100 g cell, 7.5 g on a 750 g one -- well past the cell's noise and a zero's
/// drift, well short of the force stop.
pub const PUSHING_SHARE: f64 = 0.01;

/// **A ramp has ended** when the motor's set point is this close to the target: motor.rs clamps
/// it to the target exactly, and half an RPM allows for a value carried through a float. A planned
/// stop's slow-down ends the same way, at the run's start.
const REACHED_RPM: f32 = 0.5;

/// One second, in µs.
const SECOND_US: i64 = 1_000_000;

/// **What Start hands the machine**: the experiment's id, its setup, the parameters copied for the
/// run, whether the vibration sensor answered at Start, the moment, and -- for `experiment retry
/// id=<id>` after a reset -- how far the interrupted experiment had gone: it then starts at
/// Arming, the interrupted sweep from its start as its next attempt, without a second silence;
/// or, when no silence was kept before the reset, with the silence, as protocol.md's step 0
/// comes "once, first"; or with the silence after when its last sweep was done, or done at once
/// when that was kept too.
///
/// **What config.json holds already comes in too**, so that the machine's readers --
/// [`Sequence::stops`], [`Sequence::weighed_mass_g`], [`Sequence::room_noise`],
/// [`Sequence::supply_voltage_mv`] -- answer for the whole experiment and a config.json written
/// from them loses nothing. For Retry by id the
/// firmware reads them back with
/// [`json::read_experiment`](crate::json::read_experiment), and gives `parameters.microphones`
/// only the positions config.json's `microphones` lists, those still recorded, so that a
/// microphone left out at the silence for reading only zeros stays out.
#[derive(Clone, Debug, PartialEq)]
pub struct Begin {
    pub id: String,
    pub setup: Setup,
    pub parameters: RunParameters,
    pub vibration: bool,
    pub now_us: i64,
    pub resume: Option<Progress>,
    /// **config.json's `stops` so far**: none at Start; for Retry by id, those read back. The
    /// firmware begins Retry by id only once `inspected=yes` was given while
    /// [`inspection_needed`] holds for them ("even after a restart": protocol.md, "After a stop
    /// or a reset"), and the machine's first pass then confirms each inspection.
    pub stops: Vec<StopRecord>,
    /// **The propeller's weighed mass so far**: at Start the board's weighing at setup, which the
    /// silence weighs again; for Retry by id, the one read back, as no silence is run again.
    pub weighed_mass_g: Option<f64>,
    /// **config.json's `room_noise` so far**. At Start only its listen: the last `listen` the
    /// board answered within 15 minutes ([`Listened`](crate::types::Listened)), or `None`; the levels none, as the
    /// silences measure them. For Retry by id, the member read back: the listen carried as it
    /// was; the silence's levels, which the silence after is compared with; and, when the silence
    /// after was kept too, its levels, the room worked again from the two as the first boot
    /// worked it -- so that the config.json and the `event kind=done` of a run found done but
    /// for its last writes keep both silences and their floor. Its `floor_dba` is not read: the
    /// floor is worked from the levels, kept to 0.001 dB, so it may differ from the first boot's
    /// in that last digit.
    pub room_noise: RoomNoiseRecord,
    /// **The experiment's voltage**, in mV, config.json's `supply.voltage_mv`: at Start the
    /// voltage the supply holds steadily ([`steady_voltage`](crate::supply::steady_voltage): the
    /// second steady, and motor.rs's voltage held at rest and the newest reading both within 2 %
    /// of its mean), `None` when it does not -- a switch just turned, an outage in the second; for
    /// Retry by id the one read back, or an older config.json's `setting_v` × 1000
    /// ([`kept_voltage_mv`](crate::supply::kept_voltage_mv)). The supply held at rest more than
    /// 10 % from it ends the run (protocol.md, "The supply"); unknown, the first voltage it holds
    /// at rest is the experiment's.
    pub supply_voltage_mv: Option<f32>,
}

/// **Whether Retry must first hear `inspected=yes`**: a stop among `stops` that needs an
/// inspection whose confirmation is not yet recorded (protocol.md, "After a stop or a reset": after
/// any stop but a client's own or a lost link's, even after a restart). The machine asks it of its
/// own stops at [`Sequence::retry`]; the firmware asks it of the stops config.json holds before
/// `experiment retry id=<id>`, and answers `inspection_needed` while it holds without
/// `inspected=yes`.
pub fn inspection_needed(stops: &[StopRecord]) -> bool {
    for record in stops {
        if record.why.needs_inspection() && record.inspected_us.is_none() {
            return true;
        }
    }
    false
}

/// **Whether the motor may have been turning when the board reset**, from config.json's setup and
/// progress: not a dry run, past the silence, and not yet past the last sweep's zero after, from
/// which on the ESC is disarmed. The firmware's Retry by id then asks for the propeller's
/// inspection whatever the stops say, as the board cannot know what reset it.
pub fn may_have_turned(setup: &Setup, progress: &Progress) -> bool {
    !setup.dry_run && progress.sweep > 0 && progress.sweeps_done < setup.sweeps
}

// --- a window, from its planning to its analysis ------------------------------------------------

/// **Which zero** a zero step takes: before the up leg, at the turn, or after the down leg, which
/// also starts the next sweep (protocol.md, "Steps", step 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Zero {
    Before,
    Turn,
    After,
}

/// **Which silence** a silence step records: the one before the first sweep, or the one after
/// the last sweep's zero after (protocol.md, "Steps", 0 and 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Silence {
    Before,
    After,
}

impl Silence {
    /// Its window's kind.
    fn kind(self) -> WindowKind {
        match self {
            Silence::Before => WindowKind::Silence,
            Silence::After => WindowKind::SilenceAfter,
        }
    }
}

/// **Where a window is.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WindowStage {
    /// Planned, not yet ordered: since `asked_us`, a recording's page asked for, or a zero quiet.
    Opening { asked_us: i64 },
    /// Ordered: the recording runs, or the zero averages; `started` once its start has passed.
    Open { started: bool },
    /// Its end has passed: its recordings and the record that closes its sums are awaited.
    Over,
}

/// **What a window did in one pass**, for the step that holds it to act on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WindowNews {
    Nothing,
    /// Ordered in this pass.
    Opened,
    /// Its start passed in this pass.
    Started,
    /// Its end passed in this pass.
    Ended,
    /// Its analysis can be made: over, its recordings back, its sums complete.
    Complete,
}

/// **A window, from its planning to its analysis**: the window, what it records, where it is, its
/// sums from the moment it is ordered, its recordings once back, and what its points.csv row will
/// carry besides its means.
#[derive(Debug)]
struct WindowRun {
    window: Window,
    /// The positions recorded and whether the vibration sensor records; none for a zero.
    microphones: Vec<Position>,
    vibration: bool,
    /// The points in its leg, for the recording page: 0 for the silence.
    page_points: u32,
    stage: WindowStage,
    sums: Option<WindowSums>,
    recordings: Option<RecordingsBack>,
    /// Flags its row carries besides the window's own: `unsettled`, `in_range`, `aborted`.
    flags: Flags,
    /// The watch's excursions over a dwell, taken when the watch is disarmed; none otherwise.
    excursions: Excursions,
}

impl WindowRun {
    /// **A zero's window, quiet from `now_us`**: its times are set when it is ordered.
    fn zero(kind: WindowKind, now_us: i64) -> WindowRun {
        let start_us = now_us + WINDOW_DELAY_US;
        WindowRun {
            window: Window {
                kind,
                start_us,
                end_us: start_us + ZERO_US,
                recording: None,
            },
            microphones: Vec::new(),
            vibration: false,
            page_points: 0,
            stage: WindowStage::Opening { asked_us: now_us },
            sums: None,
            recordings: None,
            flags: Flags::none(),
            excursions: Excursions::default(),
        }
    }

    /// Whether it records: the silence or a dwell.
    fn records(&self) -> bool {
        self.window.kind.records()
    }

    /// **Whether its recordings are awaited**: a recording that asked for any.
    fn expects_recordings(&self) -> bool {
        self.records() && (!self.microphones.is_empty() || self.vibration)
    }

    /// Whether `Order::OpenWindow` has been given.
    fn ordered(&self) -> bool {
        match self.stage {
            WindowStage::Opening { .. } => false,
            WindowStage::Open { .. } | WindowStage::Over => true,
        }
    }

    /// **Whether the card and the screen must be left alone**: from the plan to the end.
    fn quiet(&self) -> bool {
        match self.stage {
            WindowStage::Opening { .. } | WindowStage::Open { .. } => true,
            WindowStage::Over => false,
        }
    }

    /// The telemetry line's `recording` while it records.
    fn recording_now(&self) -> Option<u32> {
        match self.stage {
            WindowStage::Open { started: true } => self.window.recording,
            WindowStage::Opening { .. } | WindowStage::Open { started: false } => None,
            WindowStage::Over => None,
        }
    }

    /// **This pass's samples into its sums**, once it is ordered: each counts or not by
    /// window.rs's rules, which read each sample's own time.
    fn feed(&mut self, observed: &Observed) {
        let records = self.window.kind.records();
        // `match &mut self.sums` lends the sums mutably to the arm: `Some(sums)` binds a
        // `&mut WindowSums`, so they are fed where they live. Only the `sums` field is lent,
        // which leaves `self.recordings` free to be set below.
        let sums = match &mut self.sums {
            Some(sums) => sums,
            None => return,
        };
        // `if let` runs its block only when the pattern matches: here, when the pass brought a
        // record. It is a `match` with one arm that does something and another that does
        // nothing, written shorter.
        if let Some(record) = &observed.record {
            sums.add_record(record);
        }
        if let Some(sample) = &observed.speed {
            sums.add_speed(sample);
        }
        if let Some(read) = &observed.room {
            sums.add_room(read);
        }
        if let Some(read) = &observed.aht20 {
            sums.add_aht20(read);
        }
        // The recordings come back once, in the pass the last of them does.
        match (&observed.recordings, &self.recordings) {
            (Some(back), None) if records => {
                sums.add_recordings(back);
                self.recordings = Some(back.clone());
            }
            _ => {}
        }
    }
}

// --- the steps ----------------------------------------------------------------------------------

/// **The step the run is at**, one variant per row of the steps' table, each carrying what that
/// step needs; then `Waiting`, `Done` and `Ended`, once it no longer runs.
///
/// An `enum` is as large as its largest variant, here a window with its sums, and Clippy suggests
/// boxing it. A sequence holds one step, so a box would save nothing: the lint is allowed here.
#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
enum Step {
    /// 0 and 6. A silence, before the first sweep or after the last: its window, once planned.
    Silence {
        which: Silence,
        run: Option<WindowRun>,
    },
    /// 1. Arming: `ordered` once `Order::Arm` has been given.
    Arming { ordered: bool },
    /// 2. The motor still before the zero before, since `since_us`.
    Still { since_us: i64 },
    /// 2, 4, 5. A zero's window.
    Zero { which: Zero, run: WindowRun },
    /// 3. A point's ramp.
    Ramp { point: Point },
    /// 3. A point's settle, its verdict once given, then its window's opening.
    Settle {
        point: Point,
        test: SettleTest,
        verdict: SettleVerdict,
        opening: Option<WindowRun>,
    },
    /// 3. A point's dwell: its window, ordered.
    Dwell { point: Point, run: WindowRun },
    /// **4. A leg's end, slowing**: the run's start sent as the target, the loop bringing its set
    /// point down to it; then zero throttle and the coast to the zero that follows, `then`.
    Slowing { then: Zero },
    /// 4. The coast to the zero that follows: its 3 s at 0 counted from `still_since_us`.
    ///
    /// [`Sequence::still_since`] moves the count's start on; `None` until the coast's first
    /// pass, which starts it.
    Coast {
        then: Zero,
        still_since_us: Option<i64>,
    },
    /// After a stop: the banner; whether the stopped page is shown; whether config.json and the
    /// flush have been ordered.
    Waiting {
        banner: String,
        shown: bool,
        written: bool,
    },
    /// The silence after kept, or a resumed run found with nothing left to run: `event
    /// kind=done`, config.json, the flush and the marker ordered at once.
    Done,
    /// **After `experiment end`, a card failure or the supply moved**: `written` once
    /// config.json, the flush and the
    /// marker are ordered; `wind_down`, where the motor is on its way to rest, its disarming
    /// waiting for it.
    Ended { written: bool, wind_down: WindDown },
}

/// **A run's motor on its way to rest after the run ended**, before its disarming.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WindDown {
    /// Nothing to wait for: the motor was still, and is disarmed already.
    Still,
    /// **Coming down to the run's start under the loop**, after a card that failed with the motor
    /// above it: zero throttle once the set point is there, as at a leg's end.
    Slowing,
    /// **Zero throttle given**: disarmed once the motor has read 0 for 3 s, counted from
    /// `still_since_us`, as a turn's coast counts them.
    Coasting { still_since_us: i64 },
}

impl Step {
    /// **The step's window, taken out of it**: a silence's, a zero's, a dwell's, or a settle's
    /// being opened. `self` is taken by value, so the step is used up and its window moves out.
    fn into_window(self) -> Option<WindowRun> {
        match self {
            Step::Silence { run, .. } => run,
            Step::Zero { run, .. } | Step::Dwell { run, .. } => Some(run),
            Step::Settle { opening, .. } => opening,
            Step::Arming { .. }
            | Step::Still { .. }
            | Step::Ramp { .. }
            | Step::Slowing { .. }
            | Step::Coast { .. }
            | Step::Waiting { .. }
            | Step::Done
            | Step::Ended { .. } => None,
        }
    }
}

// --- the sequence -------------------------------------------------------------------------------

/// **An experiment, running or waiting.** The fields are this module's own: the step, as an `enum`
/// with one variant per row of the steps' table, each carrying what that step needs, stepped with
/// a `match` and `std::mem::replace`, as recorder.rs steps its stages; and what the run keeps
/// from step to step.
#[derive(Debug)]
pub struct Sequence {
    begin: Begin,
    step: Step,
    /// The plan, for `remaining_s`; `None` if the setup's points were refused.
    plan: Option<Plan>,
    /// A sweep's legs as planned.
    legs: Legs,
    /// The leg under way and its targets.
    leg: Option<Leg>,
    targets: Vec<f32>,
    /// The down leg's targets, made when the up leg ends: from the planned top, or from the last
    /// point dwelled when a rule turned the leg.
    down_targets: Vec<f32>,
    /// The point under way, from its ramp to its dwell's end.
    point: Option<Point>,
    /// The last point dwelled in the up leg: the sweep's top when a rule turns the leg.
    last_up_dwelled: Option<f32>,
    /// The rule that turned this sweep's up leg, for the status line's flags.
    turned: Option<TurnReason>,
    /// The range rule turned the leg outside a dwell: the first zero after the turn carries
    /// `in_range` on its row. Cleared at each arming, so a stop before that zero -- in the turn's
    /// slow-down, or with no zero at the turn anywhere in the down leg -- leaves the turn to its
    /// `range` event alone.
    range_outside_dwell: bool,
    /// Whether the silence's row and files were kept: until then, Retry and Retry by id record the
    /// silence first.
    silence_kept: bool,
    /// Whether the silence after's row and files were kept: until then, Retry by id after the
    /// last sweep records it.
    silence_after_kept: bool,
    /// Each position's level in the silence less its offset, which the silence after is
    /// compared with: as the silence measured it, or as Retry by id read it back.
    silence_dba: [Option<f64>; 3],
    /// The same in the silence after, once it is kept.
    silence_after_dba: [Option<f64>; 3],
    /// The room over the run, once the silence after is kept: each microphone recorded in both
    /// silences.
    room: Vec<RoomNoise>,
    /// The first pass of the silence after that saw the motor idle: its page waits
    /// [`AFTER_DISARM_US`] from there.
    idle_since_us: Option<i64>,
    /// The sweep under way and its attempt, from 1; 0 before the first.
    sweep: u32,
    attempt: u32,
    sweeps_done: u32,
    /// Recordings ordered so far, the silence the first.
    recordings: u32,
    /// This attempt's dwells done and planned, for `remaining_s`.
    sweep_dwells: u32,
    sweep_planned: u32,
    /// Dwells done since the last arming, and when its first point began: the mean time a point
    /// takes, for `remaining_s`, which a wait after a stop must not lengthen.
    points_done: u32,
    first_point_us: Option<i64>,
    turning: Turning,
    watch: Watch,
    /// The positions still recorded: one that read only zeros through the silence is left out.
    microphones: Vec<Position>,
    /// The positions whose dwell recording read only zeros, warned of once, in
    /// [`Position::ALL`]'s order.
    silent_warned: [bool; 3],
    /// `warning pushing` given: once a run.
    pushing_warned: bool,
    /// The last zero, which every later window is reckoned from as its row is written.
    last_zero: Option<ZeroReading>,
    /// This attempt's zeros' mean counts, for `zero_drift`.
    zero_means: Vec<f64>,
    weighed_mass_g: Option<f64>,
    stops: Vec<StopRecord>,
    /// The motor's count of stops as last seen; `None` before the first pass.
    motor_stops_seen: Option<u32>,
    /// A stop the sequence ordered, until the motor's count shows it.
    own_stop: Option<(StopReason, String)>,
    /// **The window a stop left open**: it runs to its end and is kept, flagged `aborted`.
    closing: Option<WindowRun>,
    /// Whether the card is held against downloads.
    card_held: bool,
    /// A card write failed or the card filled: the run ends after the window in progress.
    card_failed: bool,
    /// **The experiment's voltage, and the guard that ends the run when the supply moves from it**.
    supply: VoltageGuard,
    /// Whether the first pass has been made.
    started: bool,
    /// The last dwell's line, for the recording page.
    last_dwell: Option<DwellLine>,
    /// The live speed and thrust, for the status line.
    rpm: Option<f32>,
    thrust_g: Option<f64>,
    /// **The speed loop's set point as this pass saw it**, in RPM: 0 with the motor at rest, while
    /// it spins up, coasts or is stopped. A planned stop comes down to the run's start first only
    /// from above it.
    set_point_rpm: f32,
}

impl Sequence {
    /// **The experiment begins**: its folder is made, so the silence first (or Arming, resumed).
    pub fn new(mut begin: Begin) -> Sequence {
        // `std::mem::take` moves the list out of `begin` and leaves an empty one in its place: the
        // run keeps the one copy, which it adds its own stops to. `mut begin` lets the function
        // change the value it was handed, which it owns.
        let stops = std::mem::take(&mut begin.stops);
        // **The vibration's watch is the experiment's own**, its setup's, put over the kept
        // parameters' values the firmware copied, so that the watch reads it as it reads every
        // other threshold and Retry by id runs with what its config.json kept. Its ceiling the
        // firmware hands the motor at the arming, from the same setup.
        let vibration = begin.setup.vibration;
        begin.parameters.watch_vibration_percent = vibration.watch_percent;
        begin.parameters.watch_vibration_floor_g = vibration.watch_floor_g;
        // Start refuses a leg of over 60 points; should one get here all the same, the run has
        // no points rather than a panic.
        let legs = match points::legs(&begin.setup.points) {
            Ok(legs) => legs,
            Err(_) => Legs {
                up: Vec::new(),
                down: Vec::new(),
            },
        };
        // Start refused the plan's error already; should one get here, the status line has no
        // time left to show.
        let plan = match plan::plan(&begin.setup, &begin.parameters, begin.vibration) {
            Ok(plan) => Some(plan),
            Err(_) => None,
        };
        let turning = Turning::new(&begin.parameters);
        let watch = Watch::new(&begin.parameters, begin.setup.kind);
        let supply = VoltageGuard::new(begin.supply_voltage_mv);
        let microphones = begin.parameters.positions();
        let sweep_planned = (legs.up.len() + legs.down.len()) as u32;
        // Retry by id: the interrupted sweep from its start as its next attempt, without a second
        // silence; one whose silence was kept but whose first sweep had not begun starts that
        // sweep; one whose silence was never kept -- the reset came before its files were
        // queued -- records the silence first, as Start does; one whose every sweep was done
        // records the silence after, its sweep and attempt as they were, or is done at once in
        // its first pass when the silence after was kept too.
        let progress = match begin.resume {
            Some(progress) => progress,
            None => Progress::default(),
        };
        let swept = progress.sweeps_done >= begin.setup.sweeps;
        let (step, sweep, attempt) =
            match (begin.resume, progress.silence_kept, swept, progress.sweep) {
                (None, _, _, _) | (Some(_), false, _, _) => (
                    Step::Silence {
                        which: Silence::Before,
                        run: None,
                    },
                    0,
                    0,
                ),
                (Some(_), true, true, _) => (
                    Step::Silence {
                        which: Silence::After,
                        run: None,
                    },
                    progress.sweep,
                    progress.attempt,
                ),
                (Some(_), true, false, 0) => (Step::Arming { ordered: false }, 1, 1),
                (Some(_), true, false, sweep) => {
                    (Step::Arming { ordered: false }, sweep, progress.attempt + 1)
                }
            };
        let weighed_mass_g = begin.weighed_mass_g;
        let silence_dba = begin.room_noise.silence_dba;
        // The silence after's levels come back only with the silence after kept: a run that has
        // it still to record measures them again. With both silences back, the room is worked
        // again from them, for config.json's floor and `event kind=done`'s words.
        let (silence_after_dba, room) = match progress.silence_after_kept {
            true => {
                let after_dba = begin.room_noise.silence_after_dba;
                let room = window::room_noise(&silence_dba, &after_dba, &microphones);
                (after_dba, room)
            }
            false => ([None; 3], Vec::new()),
        };
        Sequence {
            begin,
            step,
            plan,
            legs,
            leg: None,
            targets: Vec::new(),
            down_targets: Vec::new(),
            point: None,
            last_up_dwelled: None,
            turned: None,
            range_outside_dwell: false,
            silence_kept: progress.silence_kept,
            silence_after_kept: progress.silence_after_kept,
            silence_dba,
            silence_after_dba,
            room,
            idle_since_us: None,
            sweep,
            attempt,
            sweeps_done: progress.sweeps_done,
            recordings: progress.recordings,
            sweep_dwells: 0,
            sweep_planned,
            points_done: 0,
            first_point_us: None,
            turning,
            watch,
            microphones,
            silent_warned: [false; 3],
            pushing_warned: false,
            last_zero: None,
            zero_means: Vec::new(),
            weighed_mass_g,
            stops,
            motor_stops_seen: None,
            own_stop: None,
            closing: None,
            card_held: true,
            card_failed: false,
            supply,
            started: false,
            last_dwell: None,
            rpm: None,
            thrust_g: None,
            set_point_rpm: 0.0,
        }
    }

    /// **One step forward**: what the board saw in this pass in, what it must do out -- several
    /// orders at once when a step needs them, as a dwell's end does (the row, the `dwell` line,
    /// the save, the next ramp).
    pub fn pass(&mut self, observed: &Observed) -> Vec<Order> {
        let mut orders = Vec::new();
        if !self.started {
            self.first_pass(observed, &mut orders);
        }
        self.read_live(observed);
        self.motor_stops(observed, &mut orders);
        self.speed_refused(observed, &mut orders);
        self.supply_moved(observed, &mut orders);
        if observed.card_failed {
            self.card_failed = true;
        }
        // A card that failed ends the run now, unless a window is under way: that one runs to
        // its end first, and the run ends when it is analysed.
        if self.card_failed && self.running() && !self.window_ordered() {
            let turning_since_us = match self.motor_may_turn() {
                true => Some(observed.now_us),
                false => None,
            };
            self.step = self.end_for_the_card(turning_since_us, &mut orders);
        }
        self.close_window(observed, &mut orders);
        // The step is moved out of `self` (see `take_step`): each arm then owns the step's values
        // and gives back the step it ends in, as recorder.rs steps its stages.
        self.step = match self.take_step() {
            Step::Silence { which, run } => self.silence(which, run, observed, &mut orders),
            Step::Arming { ordered } => self.arming(ordered, observed, &mut orders),
            Step::Still { since_us } => self.still(since_us, observed),
            Step::Zero { which, run } => self.zero(which, run, observed, &mut orders),
            Step::Ramp { point } => self.ramp(point, observed, &mut orders),
            Step::Settle {
                point,
                test,
                verdict,
                opening,
            } => self.settle(point, test, verdict, opening, observed, &mut orders),
            Step::Dwell { point, run } => self.dwell(point, run, observed, &mut orders),
            Step::Slowing { then } => self.slowing(then, observed, &mut orders),
            Step::Coast {
                then,
                still_since_us,
            } => self.coast(then, still_since_us, observed),
            Step::Waiting {
                banner,
                shown,
                written,
            } => self.waiting(banner, shown, written, &mut orders),
            Step::Done => Step::Done,
            Step::Ended { written, wind_down } => {
                self.ended(written, wind_down, observed, &mut orders)
            }
        };
        self.release_card(observed, &mut orders);
        orders
    }

    /// **`experiment retry [inspected=yes]`** while waiting: `inspection_needed` after a stop
    /// that needs it and no `inspected`; `busy` while the stopped point's recording is still
    /// being saved. Not waiting, it is refused with protocol.md's words for a command that cannot
    /// act now -- `experiment_running` while the run goes, `refused` once it is over -- which its
    /// row for `experiment retry`, naming only `inspection_needed`, does not list: proposed there.
    pub fn retry(&mut self, inspected: bool, now_us: i64) -> Result<Vec<Order>, Refusal> {
        let written = match &self.step {
            Step::Waiting { written, .. } => *written,
            Step::Done | Step::Ended { .. } => {
                return Err(Refusal {
                    code: "refused",
                    text: "the experiment is over: retry acts on one waiting after a stop"
                        .to_string(),
                })
            }
            _ => {
                return Err(Refusal {
                    code: "experiment_running",
                    text: "the experiment is running: retry acts on one waiting after a stop"
                        .to_string(),
                })
            }
        };
        // The stopped point's recording is kept: it runs to its end and is written first.
        if self.closing.is_some() || !written {
            return Err(Refusal {
                code: "busy",
                text: "the stopped point's recording is still being saved".to_string(),
            });
        }
        if inspection_needed(&self.stops) && !inspected {
            return Err(Refusal {
                code: "inspection_needed",
                text: "unplug the charger, inspect the propeller, then retry with inspected=yes"
                    .to_string(),
            });
        }
        let mut orders = Vec::new();
        self.confirm_inspections(now_us, &mut orders);
        self.next_attempt();
        self.own_stop = None;
        orders.push(Order::Event {
            kind: EventKind::Retry,
            text: self.retry_words(),
        });
        if !self.card_held {
            orders.push(Order::HoldCard);
            self.card_held = true;
        }
        write_config(&mut orders);
        orders.push(Order::Show(Page::Run));
        // Without a silence kept, the silence comes first, the ESC still unarmed as it must be.
        self.step = match self.silence_kept {
            true => self.arm(&mut orders),
            false => Step::Silence {
                which: Silence::Before,
                run: None,
            },
        };
        Ok(orders)
    }

    /// **`experiment end`**: while running, a stop for `client` first -- End while running is
    /// proposed beside protocol.md, which names End after a stop only; then ended, config.json
    /// `ended`, the marker removed, `event kind=ended`; disarmed at once, or, when the motor may be
    /// turning, once it has coasted to 0. The card, free while the run waited, is held again
    /// before the last writes. In the silence after, the words say that every sweep ran. Ended
    /// by a card that failed, with the motor still coming down to the start, the client's stop
    /// alone; otherwise over, no orders.
    pub fn end(&mut self, client: &str, now_us: i64) -> Vec<Order> {
        let mut orders = Vec::new();
        let coast_first = self.motor_may_turn();
        // The words, taken while the step is still there to tell them: the step is moved out
        // below.
        let words = match &self.step {
            Step::Silence {
                which: Silence::After,
                ..
            } => format!("ended by {client} in the silence after, every sweep run"),
            _ => format!("ended by {client}"),
        };
        match &self.step {
            // **A card's end still bringing its motor down** (the module's "A planned stop comes
            // down under the loop first"): over, but driven, so End is a client's stop there as
            // while running -- zero throttle at once -- and the coast to the disarming is counted
            // from now. `event kind=ended` was said as the card's end began: nothing more to say.
            Step::Ended {
                written,
                wind_down: WindDown::Slowing,
            } => {
                // `*written` copies the `bool` out of the borrowed step, so that `self` may be
                // lent mutably below.
                let written = *written;
                self.client_stop(client, now_us, &mut orders);
                self.step = Step::Ended {
                    written,
                    wind_down: WindDown::Coasting {
                        still_since_us: now_us,
                    },
                };
                return orders;
            }
            Step::Done | Step::Ended { .. } => return orders,
            Step::Waiting { .. } => {}
            _ => {
                // Running: the client's stop first, as the STOP button's.
                self.client_stop(client, now_us, &mut orders);
                let old = self.take_step();
                self.keep_window(old.into_window());
            }
        }
        // Released while the run waited, so that a download could run: config.json, the
        // journal's rows and the marker must not be written under one.
        if !self.card_held {
            orders.push(Order::HoldCard);
            self.card_held = true;
        }
        // The client's stop gave the zero throttle at once, as every client's stop does; a
        // turning motor coasts before its disarming.
        let wind_down = match coast_first {
            true => WindDown::Coasting {
                still_since_us: now_us,
            },
            false => WindDown::Still,
        };
        self.step = self.end_now(words, wind_down, &mut orders);
        orders
    }

    /// **A client's stop for End**, as the STOP button's: motor.rs's stop ordered, zero throttle
    /// at once; its count, when [`Sequence::motor_stops`] sees it, known as the run's own; and the
    /// stop kept in the run's stops, where the run was.
    fn client_stop(&mut self, client: &str, now_us: i64, orders: &mut Vec<Order>) {
        let value = client.to_string();
        orders.push(Order::Stop {
            reason: StopReason::Client,
            value: value.clone(),
        });
        self.own_stop = Some((StopReason::Client, value.clone()));
        let record = self.stop_record(WaitReason::Stopped(Stop {
            time_us: now_us,
            reason: StopReason::Client,
            value,
        }));
        self.stops.push(record);
    }

    /// **`trip rule=<rule>`**, in a dwell: the rule fires with every consequence, the stop
    /// `trip` with the rule as its value; `not_armed` outside a dwell.
    pub fn trip(&mut self, rule: WatchRule, now_us: i64) -> Result<Vec<Order>, Refusal> {
        let in_dwell = match &self.step {
            Step::Dwell { run, .. } => run.stage == WindowStage::Open { started: true },
            _ => false,
        };
        if !in_dwell || !self.watch.armed() {
            return Err(Refusal {
                code: "not_armed",
                text: "trip acts in a dwell, while the watch is armed".to_string(),
            });
        }
        let mut orders = Vec::new();
        let value = rule.word().to_string();
        orders.push(Order::Stop {
            reason: StopReason::Trip,
            value: value.clone(),
        });
        self.own_stop = Some((StopReason::Trip, value.clone()));
        let stop = Stop {
            time_us: now_us,
            reason: StopReason::Trip,
            value,
        };
        let old = self.take_step();
        self.step = self.wait(
            WaitReason::Stopped(stop),
            None,
            old.into_window(),
            &mut orders,
        );
        Ok(orders)
    }

    /// The `experiment_state` reading.
    pub fn state(&self) -> ExperimentState {
        match self.step {
            Step::Waiting { .. } => ExperimentState::Waiting,
            Step::Done => ExperimentState::Done,
            Step::Ended { .. } => ExperimentState::Ended,
            _ => ExperimentState::Running,
        }
    }

    /// config.json's `state`.
    pub fn config_state(&self) -> ConfigState {
        match self.state() {
            ExperimentState::Done => ConfigState::Done,
            ExperimentState::Ended => ConfigState::Ended,
            // Waiting after a stop is still a running experiment on the card.
            ExperimentState::Running | ExperimentState::Waiting | ExperimentState::Idle => {
                ConfigState::Running
            }
        }
    }

    /// The status line's `phase`; `None` while not running.
    pub fn phase(&self) -> Option<Phase> {
        match &self.step {
            Step::Silence { .. } => Some(Phase::Silence),
            Step::Arming { .. } => Some(Phase::Arm),
            Step::Still { .. } | Step::Zero { .. } => Some(Phase::Zero),
            Step::Ramp { .. } => Some(Phase::Ramp),
            // Settled, its window not yet planned: waiting for the last dwell's files.
            Step::Settle {
                verdict, opening, ..
            } => match (verdict, opening) {
                (SettleVerdict::Waiting, _) => Some(Phase::Settle),
                (_, None) => Some(Phase::Save),
                (_, Some(_)) => Some(Phase::Settle),
            },
            Step::Dwell { .. } => Some(Phase::Dwell),
            // A leg's end, its slow-down and its coast alike: the motor on its way to a zero.
            Step::Slowing { .. } | Step::Coast { .. } => Some(Phase::Turn),
            // A card's end bringing its motor down, ended but still driven: shown as a leg's.
            Step::Ended {
                wind_down: WindDown::Slowing,
                ..
            } => Some(Phase::Turn),
            Step::Waiting { .. } | Step::Done | Step::Ended { .. } => None,
        }
    }

    /// **The status line's experiment fields** at `now_us`.
    pub fn status(&self, now_us: i64) -> RunStatus {
        let mut flags = Flags::none();
        if self.begin.setup.dry_run {
            flags.insert(Flag::DryRun);
        }
        if self.watch.armed() {
            flags.insert(Flag::WatchArmed);
        }
        match self.turned {
            Some(TurnReason::Range) => flags.insert(Flag::InRange),
            Some(TurnReason::Power) => flags.insert(Flag::NearPower),
            Some(TurnReason::Unsettled) | None => {}
        }
        let (watch_rule, watch_percent) = match self.watch.nearest() {
            Some(nearest) => (Some(nearest.rule), Some(nearest.percent)),
            None => (None, None),
        };
        // Where the run is, or where it stopped; the target only while one is being driven.
        let (point, target_rpm) = match (self.point, self.running()) {
            (Some(point), true) => (Some(point.index), Some(point.target_rpm)),
            (Some(point), false) => (Some(point.index), None),
            (None, _) => (None, None),
        };
        let points = match self.leg {
            Some(_) => Some(self.targets.len() as u32),
            None => None,
        };
        let sweep = match self.sweep {
            0 => None,
            sweep => Some(sweep),
        };
        RunStatus {
            experiment: Some(self.begin.id.clone()),
            experiment_state: self.state(),
            phase: self.phase(),
            sweep,
            sweeps: Some(self.begin.setup.sweeps),
            leg: self.leg,
            point,
            points,
            remaining_s: self.remaining_s(now_us),
            target_rpm,
            rpm: self.rpm,
            thrust_g: self.thrust_g,
            watch_rule,
            watch_percent,
            flags,
        }
    }

    /// The telemetry line's `recording`: the recording in progress.
    pub fn recording(&self) -> Option<u32> {
        // The window a stop left open records to its end.
        if let Some(run) = &self.closing {
            return run.recording_now();
        }
        match &self.step {
            Step::Silence { run: Some(run), .. } | Step::Dwell { run, .. } => run.recording_now(),
            _ => None,
        }
    }

    /// **Whether the card and the screen must be left alone**: a window is open or about to open.
    /// The journal sends no flush and display.rs draws nothing while it holds -- nothing but the
    /// recording page the machine asked for before the window, which is why the firmware must ask
    /// this after [`Sequence::pass`] and before it sends a flush.
    pub fn quiet(&self) -> bool {
        // While a stop's window runs to its end, the step has no window of its own.
        if let Some(run) = &self.closing {
            return run.quiet();
        }
        match &self.step {
            Step::Silence { run: Some(run), .. }
            | Step::Zero { run, .. }
            | Step::Dwell { run, .. } => run.quiet(),
            Step::Settle {
                opening: Some(run), ..
            } => run.quiet(),
            _ => false,
        }
    }

    /// **How far the experiment has gone**: config.json's `progress`. Where a run resumed by
    /// Retry by id begins, for config.json's `resumptions`, is [`Sequence::resumes_at`]'s.
    pub fn progress(&self) -> Progress {
        Progress {
            silence_kept: self.silence_kept,
            silence_after_kept: self.silence_after_kept,
            sweeps_done: self.sweeps_done,
            sweep: self.sweep,
            attempt: self.attempt,
            recordings: self.recordings,
        }
    }

    /// **Where a run resumed by Retry by id begins**, asked before its first pass, as config.json's
    /// `resumptions` keeps it ([`json::Resumption`](crate::json::Resumption)): (0, 0) for the
    /// silence; the sweep after the last and 0 for the silence after; the sweep after the last and
    /// 1 when nothing was left to run, the silence after kept; else the sweep and attempt it runs.
    /// A row belongs to the last resumption at or before its place in the run.
    pub fn resumes_at(&self) -> (u32, u32) {
        let after_the_last = self.begin.setup.sweeps + 1;
        match (self.silence_kept, self.swept(), self.silence_after_kept) {
            (false, _, _) => (0, 0),
            (true, true, false) => (after_the_last, 0),
            (true, true, true) => (after_the_last, 1),
            (true, false, _) => (self.sweep, self.attempt),
        }
    }

    /// **Whether the heartbeat is judged** (protocol.md, "Limits"): while the run goes, but not in
    /// the silence after, where the ESC is disarmed and nothing is left to arm, so that a browser
    /// closed after the last dwell stops nothing; and while a card's end still brings its motor
    /// down to the start, over but driven, so that a client lost there stops it at once.
    pub fn heartbeat_judged(&self) -> bool {
        match &self.step {
            Step::Silence {
                which: Silence::After,
                ..
            } => false,
            Step::Ended {
                wind_down: WindDown::Slowing,
                ..
            } => true,
            _ => self.running(),
        }
    }

    /// **The silence's levels**, each position's less its offset, in [`Position::ALL`]'s order:
    /// as the silence measured them, or as Retry by id brought them ([`Begin::room_noise`]).
    pub fn silence_dba(&self) -> [Option<f64>; 3] {
        self.silence_dba
    }

    /// **The room over the run**, once the silence after is kept: each microphone recorded in
    /// both silences, in [`Position::ALL`]'s order, with its two levels, their floor and the
    /// change between them; empty before.
    pub fn room(&self) -> &[RoomNoise] {
        &self.room
    }

    /// **config.json's `room_noise`**: the listen [`Begin::room_noise`] brought; the silence's
    /// levels; once the silence after is kept, its levels, and the floor where both silences have
    /// one. A run that Retry by id finds done but for its last writes records no silence after:
    /// both silences' levels come back in [`Begin::room_noise`], and the floor is worked from them.
    pub fn room_noise(&self) -> RoomNoiseRecord {
        let mut floor_dba = [None; 3];
        for noise in &self.room {
            floor_dba[noise.position.index()] = Some(noise.floor_dba);
        }
        RoomNoiseRecord {
            listen: self.begin.room_noise.listen,
            silence_dba: self.silence_dba,
            silence_after_dba: self.silence_after_dba,
            floor_dba,
        }
    }

    /// Every stop of the experiment, those it was begun with first: config.json's `stops`.
    pub fn stops(&self) -> &[StopRecord] {
        &self.stops
    }

    /// **The positions still recorded**, config.json's `microphones`: the parameters' own, less
    /// any microphone that read only zeros through the silence, which is not recorded for the rest
    /// of the run: no files of zeros, its columns empty.
    pub fn microphones(&self) -> &[Position] {
        &self.microphones
    }

    /// The stopped page's sentence while waiting; `None` otherwise.
    pub fn banner(&self) -> Option<String> {
        match &self.step {
            Step::Waiting { banner, .. } => Some(banner.clone()),
            _ => None,
        }
    }

    /// **The propeller's weighed mass**, config.json's `weighed_mass_g`: as the cell weighed it
    /// through the silence, else as Start or Retry by id brought it ([`Begin::weighed_mass_g`]);
    /// `None` without the calibration.
    pub fn weighed_mass_g(&self) -> Option<f64> {
        self.weighed_mass_g
    }

    /// **The experiment's voltage**, in mV, config.json's `supply.voltage_mv`: Start's, or, when
    /// Start had none, the first the supply held at rest after. Its `setting_v` is the label of
    /// it, the setting it is within 10 % of, if any.
    pub fn supply_voltage_mv(&self) -> Option<f32> {
        self.supply.voltage_mv()
    }

    /// The setup it runs.
    pub fn setup(&self) -> &Setup {
        &self.begin.setup
    }

    /// Its id.
    pub fn id(&self) -> &str {
        &self.begin.id
    }

    // --- each pass ------------------------------------------------------------------------------

    /// **The first pass**: the motor's count of stops taken as it stands, so only later stops
    /// count; `event kind=start`, or for Retry by id the page, the inspections it was begun with
    /// confirmed (`event kind=inspected`), `event kind=retry` and config.json.
    fn first_pass(&mut self, observed: &Observed, orders: &mut Vec<Order>) {
        self.started = true;
        self.motor_stops_seen = Some(observed.motor.stops);
        match self.begin.resume {
            None => orders.push(Order::Event {
                kind: EventKind::Start,
                text: self.start_words(),
            }),
            Some(_) => {
                orders.push(Order::Show(Page::Run));
                // The firmware began Retry by id with `inspected=yes` wherever an inspection was
                // asked for: confirmed at the retry's moment.
                self.confirm_inspections(self.begin.now_us, orders);
                orders.push(Order::Event {
                    kind: EventKind::Retry,
                    text: format!("{}, after a reset", self.retry_words()),
                });
                write_config(orders);
                // Interrupted with every sweep done and the silence after kept: nothing is left
                // to run.
                if self.swept() && self.silence_after_kept {
                    self.step = self.done(orders);
                }
            }
        }
    }

    /// **The live speed and thrust**, for the status line, and the speed loop's set point, which a
    /// planned stop in this pass comes down from.
    fn read_live(&mut self, observed: &Observed) {
        if let Some(sample) = &observed.speed {
            self.rpm = Some(sample.rpm);
        }
        if let Some((_, thrust_g)) = self.thrust_sample(observed) {
            self.thrust_g = Some(thrust_g);
        }
        self.set_point_rpm = observed.motor.set_point_rpm;
    }

    /// **A stop the motor counted**: the sequence's own, ordered in an earlier pass, or one of the
    /// motor's -- a limit, the heartbeat, a client's `stop` -- which makes the run wait.
    fn motor_stops(&mut self, observed: &Observed, orders: &mut Vec<Order>) {
        let count = observed.motor.stops;
        let seen = match self.motor_stops_seen {
            Some(seen) => seen,
            None => {
                self.motor_stops_seen = Some(count);
                return;
            }
        };
        self.motor_stops_seen = Some(count);
        // The same count, or one that went back as after motor.rs started again: no new stop.
        if count <= seen {
            return;
        }
        let stop = match &observed.motor.last_stop {
            Some(stop) => stop.clone(),
            None => return,
        };
        let own = match &self.own_stop {
            Some((reason, value)) => *reason == stop.reason && *value == stop.value,
            None => false,
        };
        if own {
            self.own_stop = None;
            return;
        }
        match &self.step {
            // **A card's end still bringing its motor down**: the stop gave the zero throttle, and
            // [`Sequence::ended`] counts the coast from it. Kept in the run's stops, as a stop
            // while waiting is, for `experiment state`; config.json was written as the run ended,
            // and motor.rs's own latch asks for an inspection a limit needs.
            Step::Ended {
                wind_down: WindDown::Slowing,
                ..
            } => {
                let record = self.stop_record(WaitReason::Stopped(stop));
                self.stops.push(record);
            }
            // Over: nothing more to tell.
            Step::Done | Step::Ended { .. } => {}
            // Already waiting: kept for config.json and for the inspection it may ask.
            Step::Waiting { .. } => {
                let record = self.stop_record(WaitReason::Stopped(stop));
                self.stops.push(record);
            }
            // **The silence after**, where nothing is left to run: the stop makes no wait. It is
            // kept for config.json, a window that records is flagged `aborted` and runs on to its
            // end, and the run is done after it. motor.rs's own `stop` line has told the clients.
            Step::Silence {
                which: Silence::After,
                ..
            } => {
                let record = self.stop_record(WaitReason::Stopped(stop));
                self.stops.push(record);
                // `&mut self.step` lends the step mutably, so the flag goes into the window where
                // it lives.
                if let Step::Silence { run: Some(run), .. } = &mut self.step {
                    match run.stage {
                        WindowStage::Open { .. } => run.flags.insert(Flag::Aborted),
                        WindowStage::Opening { .. } | WindowStage::Over => {}
                    }
                }
            }
            _ => {
                let old = self.take_step();
                self.step = self.wait(WaitReason::Stopped(stop), None, old.into_window(), orders);
            }
        }
    }

    /// **A speed motor.rs refused** (proposed beside protocol.md, which does not cover it):
    /// motor.rs keeps the target it had, so the run cannot follow its steps, and a ramp would wait
    /// for a set point that never comes, the motor turning at the last point unwatched. The
    /// frames are stopped -- `disarm` is the one order motor.rs never refuses, and a zero could
    /// be refused as the speed was, as `speed` checks `pole_pairs` and the cap before it looks at
    /// the target; without frames, AM32's signal-loss failsafe stops a turning motor, as after
    /// `esc_runaway` (protocol.md, "A stop") -- and the run waits, no inspection asked: nothing
    /// failed on the stand. A run that has ended already only has its disarming brought forward.
    fn speed_refused(&mut self, observed: &Observed, orders: &mut Vec<Order>) {
        let refusal = match &observed.motor.speed_failed {
            Some(refusal) => refusal,
            None => return,
        };
        match &self.step {
            // Waiting, done, or in the silence after: no speed was ordered, nothing to act on.
            Step::Waiting { .. }
            | Step::Done
            | Step::Silence {
                which: Silence::After,
                ..
            } => {}
            Step::Ended { written, wind_down } => match wind_down {
                WindDown::Still => {}
                WindDown::Slowing | WindDown::Coasting { .. } => {
                    orders.push(Order::Disarm);
                    self.step = Step::Ended {
                        written: *written,
                        wind_down: WindDown::Still,
                    };
                }
            },
            _ => {
                orders.push(Order::Disarm);
                let why = WaitReason::SpeedRefused {
                    time_us: observed.now_us,
                    code: refusal.code.to_string(),
                };
                let old = self.take_step();
                self.step = self.wait(why, None, old.into_window(), orders);
            }
        }
    }

    /// **The supply moved from the experiment's voltage** (protocol.md, "The supply"): a voltage
    /// held a second at rest more than 10 % from it -- the trigger's switches turned -- ends the
    /// run at once, in any step, waiting included, the silence after too. At rest is the motor not
    /// `run`, its throttle zero for two seconds: under load the voltage sags. Done or ended,
    /// nothing is left to end.
    fn supply_moved(&mut self, observed: &Observed, orders: &mut Vec<Order>) {
        // The throttle is above zero only in `run`: armed at zero throttle, as through a whole
        // dry run, stopped or disarmed, the ESC draws next to nothing.
        let driven = observed.motor.state == MotorState::Run;
        let moved = match self
            .supply
            .observe(observed.now_us, observed.supply, driven)
        {
            Some(moved) => moved,
            None => return,
        };
        let over = match &self.step {
            Step::Done | Step::Ended { .. } => true,
            _ => false,
        };
        if over {
            return;
        }
        self.step = self.end_for_the_supply(moved, observed.now_us, orders);
    }

    /// **The window a stop left open**: fed until it is over and its recordings are back, then
    /// kept -- its row flagged `aborted`, its files saved.
    fn close_window(&mut self, observed: &Observed, orders: &mut Vec<Order>) {
        // `Option::take` moves the window out and leaves `None`: the window is owned here, and
        // put back if it is not yet complete.
        let mut run = match self.closing.take() {
            Some(run) => run,
            None => return,
        };
        match self.advance_window(&mut run, observed, orders) {
            WindowNews::Complete => self.keep_files(run, orders),
            WindowNews::Nothing | WindowNews::Opened | WindowNews::Started | WindowNews::Ended => {
                self.closing = Some(run)
            }
        }
    }

    /// **The card released**, once the run waits or has finished, its last card jobs given in an
    /// earlier pass and done: the card's idleness this pass cannot yet count this pass's jobs.
    fn release_card(&mut self, observed: &Observed, orders: &mut Vec<Order>) {
        if !self.card_held || self.closing.is_some() {
            return;
        }
        let finished = match &self.step {
            Step::Waiting { written, .. } => *written,
            Step::Done => true,
            Step::Ended { written, .. } => *written,
            _ => false,
        };
        if !finished || !observed.card_idle {
            return;
        }
        for order in orders.iter() {
            if is_card_order(order) {
                return;
            }
        }
        orders.push(Order::ReleaseCard);
        self.card_held = false;
    }

    // --- the steps ------------------------------------------------------------------------------

    /// **0. The silence, and 6. the silence after**: the silence after's page waits until the ESC
    /// has been idle [`AFTER_DISARM_US`]; then each silence's page is asked once the card is idle
    /// and its window ordered once drawn. Once it is complete, the silence weighs the propeller,
    /// leaves out a microphone that read only zeros, keeps its row, config.json and files, and the
    /// first sweep is armed; the silence after is compared with it, its row, config.json and
    /// files kept, and the run is done.
    fn silence(
        &mut self,
        which: Silence,
        run: Option<WindowRun>,
        observed: &Observed,
        orders: &mut Vec<Order>,
    ) -> Step {
        let mut run = match run {
            Some(run) => run,
            None => {
                if which == Silence::After && !self.disarm_settled(observed) {
                    return Step::Silence { which, run: None };
                }
                let run = self.ask_page(which.kind(), 0, observed, orders);
                return Step::Silence { which, run };
            }
        };
        match self.advance_window(&mut run, observed, orders) {
            WindowNews::Opened => {
                let dwell_s = self.begin.setup.dwell_s;
                let text = match which {
                    Silence::Before => format!("the silence, {dwell_s} s"),
                    Silence::After => format!("the silence after the sweeps, {dwell_s} s"),
                };
                orders.push(Order::Event {
                    kind: EventKind::Silence,
                    text,
                });
                Step::Silence {
                    which,
                    run: Some(run),
                }
            }
            WindowNews::Ended => {
                orders.push(Order::Show(Page::Run));
                Step::Silence {
                    which,
                    run: Some(run),
                }
            }
            WindowNews::Complete => match which {
                Silence::Before => {
                    // The first sweep's first attempt begins here, and the config.json written
                    // ahead of the silence's files says so: a reset in the sweep then resumes it
                    // as attempt 2, whose files no name of attempt 1's can be.
                    self.sweep = 1;
                    self.attempt = 1;
                    self.keep_files(run, orders);
                    if self.card_failed {
                        return self.end_for_the_card(None, orders);
                    }
                    orders.push(Order::Event {
                        kind: EventKind::Sweep,
                        text: self.sweep_words(),
                    });
                    self.arm(orders)
                }
                Silence::After => {
                    // Its row, the room compared, config.json and its files; then done, as
                    // nothing is left to run.
                    self.keep_files(run, orders);
                    if self.card_failed {
                        return self.end_for_the_card(None, orders);
                    }
                    self.done(orders)
                }
            },
            WindowNews::Nothing | WindowNews::Started => Step::Silence {
                which,
                run: Some(run),
            },
        }
    }

    /// **Whether the ESC has been idle [`AFTER_DISARM_US`]**, before the silence after: counted
    /// from the first pass that sees the motor idle -- the pass after the disarming, or a resumed
    /// run's first -- so that AM32, which restarts 2 s after its last frame and plays its tune, is
    /// quiet again when the room is heard.
    fn disarm_settled(&mut self, observed: &Observed) -> bool {
        if observed.motor.state != MotorState::Idle {
            return false;
        }
        let idle_since_us = match self.idle_since_us {
            Some(since_us) => since_us,
            None => {
                self.idle_since_us = Some(observed.now_us);
                observed.now_us
            }
        };
        observed.now_us - idle_since_us >= AFTER_DISARM_US
    }

    /// **1. Arming**: the order given, then armed, or failed. An arming that fails inside a run
    /// is not covered by protocol.md; proposed: the run waits, no inspection asked, as nothing
    /// turned.
    fn arming(&mut self, ordered: bool, observed: &Observed, orders: &mut Vec<Order>) -> Step {
        if !ordered {
            return self.arm(orders);
        }
        if let Some(refusal) = &observed.motor.arm_failed {
            let why = WaitReason::NotArmed {
                time_us: observed.now_us,
                code: refusal.code.to_string(),
            };
            return self.wait(why, None, None, orders);
        }
        match observed.motor.state {
            MotorState::Armed => Step::Still {
                since_us: observed.now_us,
            },
            MotorState::Idle | MotorState::Arming | MotorState::Run | MotorState::Stopped => {
                Step::Arming { ordered: true }
            }
        }
    }

    /// **2. Still**: 3 s with the speed at 0, counted again from any speed read above it; then
    /// the zero before.
    fn still(&mut self, since_us: i64, observed: &Observed) -> Step {
        let now_us = observed.now_us;
        let mut since_us = since_us;
        match &observed.speed {
            Some(sample) if sample.rpm > 0.0 => since_us = now_us,
            _ => {}
        }
        match now_us - since_us >= STILL_US {
            true => self.zero_step(Zero::Before, now_us),
            false => Step::Still { since_us },
        }
    }

    /// **A zero's window**: ordered once the card is idle; its row, the new zero, and what
    /// follows it.
    fn zero(
        &mut self,
        which: Zero,
        mut run: WindowRun,
        observed: &Observed,
        orders: &mut Vec<Order>,
    ) -> Step {
        match self.advance_window(&mut run, observed, orders) {
            WindowNews::Ended => {
                // The run page, frozen through the zero, is drawn again.
                orders.push(Order::Show(Page::Run));
                Step::Zero { which, run }
            }
            WindowNews::Complete => self.zero_done(which, run, orders),
            WindowNews::Nothing | WindowNews::Opened | WindowNews::Started => {
                Step::Zero { which, run }
            }
        }
    }

    /// **3. Ramp**: until the set point reaches the target; the range rule turns the up leg on
    /// the way, the ramp stopped.
    fn ramp(&mut self, point: Point, observed: &Observed, orders: &mut Vec<Order>) -> Step {
        // The time a point takes is counted from the first point's ramp, for `remaining_s`.
        if self.first_point_us.is_none() {
            self.first_point_us = Some(observed.now_us);
        }
        if point.leg == Leg::Up && self.range_rule(observed) {
            self.range_outside_dwell = true;
            return self.end_up_leg(&[TurnReason::Range], orders);
        }
        let motor = &observed.motor;
        let reached = (motor.target_rpm - point.target_rpm).abs() <= REACHED_RPM
            && (motor.set_point_rpm - point.target_rpm).abs() <= REACHED_RPM;
        match reached {
            true => {
                // The settle begins: its samples seed the watch.
                self.watch.settling(observed.now_us);
                Step::Settle {
                    point,
                    test: SettleTest::new(point.target_rpm, observed.now_us),
                    verdict: SettleVerdict::Waiting,
                    opening: None,
                }
            }
            false => Step::Ramp { point },
        }
    }

    /// **3. Settle**: the test fed until its verdict -- settled, or unsettled at 15 s, when the
    /// target is sent again -- then the dwell's window planned once the last save is home and the
    /// card idle (`phase=save` meanwhile), and ordered once its page is drawn.
    fn settle(
        &mut self,
        point: Point,
        mut test: SettleTest,
        verdict: SettleVerdict,
        opening: Option<WindowRun>,
        observed: &Observed,
        orders: &mut Vec<Order>,
    ) -> Step {
        let now_us = observed.now_us;
        if let Some(sample) = &observed.speed {
            test.add(sample);
        }
        // The settle's samples seed the watch, whatever their times: none can fire before it is
        // armed.
        let _seeding = self.watch_samples(observed, i64::MIN, i64::MAX);
        if point.leg == Leg::Up && self.range_rule(observed) {
            // The recording page was asked for: back to the run page.
            if opening.is_some() {
                orders.push(Order::Show(Page::Run));
            }
            self.range_outside_dwell = true;
            return self.end_up_leg(&[TurnReason::Range], orders);
        }
        // The verdict, once given, holds.
        let mut verdict = verdict;
        if verdict == SettleVerdict::Waiting {
            verdict = test.verdict(now_us);
            if verdict == SettleVerdict::Unsettled {
                orders.push(Order::Speed(point.target_rpm));
            }
        }
        if verdict == SettleVerdict::Waiting {
            return Step::Settle {
                point,
                test,
                verdict,
                opening,
            };
        }
        match opening {
            None => {
                let points = self.targets.len() as u32;
                let opening = self.ask_page(WindowKind::Dwell(point), points, observed, orders);
                Step::Settle {
                    point,
                    test,
                    verdict,
                    opening,
                }
            }
            Some(mut run) => match self.advance_window(&mut run, observed, orders) {
                WindowNews::Opened => {
                    if verdict == SettleVerdict::Unsettled {
                        run.flags.insert(Flag::Unsettled);
                    }
                    Step::Dwell { point, run }
                }
                WindowNews::Nothing
                | WindowNews::Started
                | WindowNews::Ended
                | WindowNews::Complete => Step::Settle {
                    point,
                    test,
                    verdict,
                    opening: Some(run),
                },
            },
        }
    }

    /// **3. Dwell**: the watch armed from the window's start to its end; the range rule marks
    /// the point and turns the leg after it; the watch's firing is a stop. Once analysed: the
    /// row, the `dwell` line, the save, and the next point or the turn.
    ///
    /// **Each sample reaches the watch by its own time** (protocol.md, "The watch": "in a dwell
    /// only"), not by the pass that brings it: a cell sample is ready tens of milliseconds before
    /// the record that carries it, so one pass can hold samples from both sides of an edge.
    /// Before the window's start a sample still seeds the medians; inside `[start_us, end_us)` it
    /// is judged, the watch armed at the start in the pass that reaches it, between the two; after
    /// the end it is no part of the dwell, and cannot stop it or flag its row `aborted`.
    fn dwell(
        &mut self,
        point: Point,
        mut run: WindowRun,
        observed: &Observed,
        orders: &mut Vec<Order>,
    ) -> Step {
        let start_us = run.window.start_us;
        let end_us = run.window.end_us;
        if run.stage == (WindowStage::Open { started: false }) {
            let _seeding = self.watch_samples(observed, i64::MIN, start_us);
            if observed.now_us >= start_us {
                let settled = !run.flags.contains(Flag::Unsettled);
                self.watch.arm(start_us, point.target_rpm, settled);
            }
        }
        // Armed from the pass that reaches the start to the pass that reaches the end, which
        // disarms it below once this pass's samples inside the window are judged.
        if self.watch.armed() {
            // A rule that fires is a stop: the sequence's own, the dwell kept to its end.
            if let Some(fired) = self.watch_samples(observed, start_us, end_us) {
                let reason = StopReason::Watch(fired.rule);
                let value = watch::stop_value(&fired);
                orders.push(Order::Stop {
                    reason,
                    value: value.clone(),
                });
                self.own_stop = Some((reason, value.clone()));
                let stop = Stop {
                    time_us: observed.now_us,
                    reason,
                    value,
                };
                return self.wait(WaitReason::Stopped(stop), Some(fired), Some(run), orders);
            }
        }
        // The range rule in a dwell: the dwell finishes, then the leg turns.
        if point.leg == Leg::Up && self.range_rule(observed) {
            run.flags.insert(Flag::InRange);
        }
        match self.advance_window(&mut run, observed, orders) {
            WindowNews::Ended => {
                run.excursions = self.watch.disarm();
                orders.push(Order::Show(Page::Run));
                Step::Dwell { point, run }
            }
            WindowNews::Complete => self.dwell_done(point, run, observed.now_us, orders),
            // The watch was armed above, in the pass that reached the start.
            WindowNews::Nothing | WindowNews::Opened | WindowNews::Started => {
                Step::Dwell { point, run }
            }
        }
    }

    /// **4. Slowing**, a leg's end: the run's start sent as the target; once the loop's set point
    /// has come down to it, zero throttle and the coast.
    fn slowing(&mut self, then: Zero, observed: &Observed, orders: &mut Vec<Order>) -> Step {
        match self.came_down(observed) {
            true => self.begin_coast(then, orders),
            false => Step::Slowing { then },
        }
    }

    /// **Whether the slow-down is over**: the motor's target and its set point both at the run's
    /// start, as a ramp ends ([`Sequence::ramp`]).
    fn came_down(&self, observed: &Observed) -> bool {
        let start_rpm = self.start_rpm();
        let motor = &observed.motor;
        (motor.target_rpm - start_rpm).abs() <= REACHED_RPM
            && (motor.set_point_rpm - start_rpm).abs() <= REACHED_RPM
    }

    /// **4. Coast**: zero throttle given; once the speed has read 0 for 3 s, the zero.
    fn coast(&mut self, then: Zero, still_since_us: Option<i64>, observed: &Observed) -> Step {
        let counted_from_us = match still_since_us {
            Some(since_us) => since_us,
            None => observed.now_us,
        };
        let still_since_us = self.still_since(counted_from_us, observed);
        match observed.now_us - still_since_us >= AFTER_COAST_US {
            true => self.zero_step(then, observed.now_us),
            false => Step::Coast {
                then,
                still_since_us: Some(still_since_us),
            },
        }
    }

    /// **Where a coast's 3 s at 0 count from**, moved on by this pass's speed: from the coast's
    /// start, then from the record after each speed read above 0 -- the one that brings the first
    /// read of 0, protocol.md's "once the speed reads 0, 3 s more" ("Steps", step 4).
    ///
    /// **A pass without a speed counts as still**, as [`Sequence::still`]'s 3 s do. The speed
    /// comes with the ESC's replies, and at zero throttle no limit stops a motor whose ESC has
    /// fallen silent (`esc_silent` and `no_rotation` need a throttle above zero): counted only
    /// from a read of 0, such a coast would hold the run in `phase=turn` for ever. A motor whose
    /// replies stop while it still turns has been coasting for 3 s since its last read -- a coast
    /// halves the speed in 0.3 s (protocol.md, "A stop") -- before it is taken as still.
    fn still_since(&self, still_since_us: i64, observed: &Observed) -> i64 {
        match &observed.speed {
            Some(sample) if sample.rpm > 0.0 => {
                sample.time_us + self.begin.parameters.telemetry_period_us()
            }
            _ => still_since_us,
        }
    }

    /// **Waiting**: the stopped page once the recording has ended, config.json and the flush once
    /// it is kept.
    fn waiting(
        &mut self,
        banner: String,
        shown: bool,
        written: bool,
        orders: &mut Vec<Order>,
    ) -> Step {
        let mut shown = shown;
        let mut written = written;
        let recording_over = match &self.closing {
            Some(run) => !run.quiet(),
            None => true,
        };
        if recording_over && !shown {
            orders.push(Order::Show(Page::Stopped {
                banner: banner.clone(),
            }));
            shown = true;
        }
        if self.closing.is_none() && !written {
            write_config(orders);
            orders.push(Order::Flush);
            written = true;
        }
        Step::Waiting {
            banner,
            shown,
            written,
        }
    }

    /// **Ended**: the last writes, once the window a stop left open is kept; the disarming, once a
    /// motor that was turning has come down to the run's start, if it was above it, then been
    /// given zero throttle and read 0 for 3 s, as a turn's coast counts them.
    fn ended(
        &mut self,
        written: bool,
        wind_down: WindDown,
        observed: &Observed,
        orders: &mut Vec<Order>,
    ) -> Step {
        let now_us = observed.now_us;
        let wind_down = match wind_down {
            WindDown::Still => WindDown::Still,
            // A stop since -- a limit, a client's `stop` -- gave the zero throttle already, and
            // the target with it: the coast is counted from now, with no order of its own.
            WindDown::Slowing if observed.motor.target_rpm <= 0.0 => WindDown::Coasting {
                still_since_us: now_us,
            },
            WindDown::Slowing => match self.came_down(observed) {
                true => {
                    orders.push(Order::Speed(0.0));
                    WindDown::Coasting {
                        still_since_us: now_us,
                    }
                }
                false => WindDown::Slowing,
            },
            WindDown::Coasting { still_since_us } => {
                let still_since_us = self.still_since(still_since_us, observed);
                match now_us - still_since_us >= AFTER_COAST_US {
                    true => {
                        orders.push(Order::Disarm);
                        WindDown::Still
                    }
                    false => WindDown::Coasting { still_since_us },
                }
            }
        };
        let mut written = written;
        if !written && self.closing.is_none() {
            finishing_writes(orders);
            written = true;
        }
        Step::Ended { written, wind_down }
    }

    // --- the transitions ------------------------------------------------------------------------

    /// **The step moved out of the sequence**, so that a function can own it and hand back the
    /// step that follows. `std::mem::replace` moves the value out of `self.step` and leaves
    /// another in its place, as a field cannot be left empty: a finished step, which orders
    /// nothing, and which every caller replaces.
    fn take_step(&mut self) -> Step {
        std::mem::replace(
            &mut self.step,
            Step::Ended {
                written: true,
                wind_down: WindDown::Still,
            },
        )
    }

    /// **The attempt a Retry runs**: the stopped sweep's next, or the first sweep's first after a
    /// silence kept but stopped before the sweep began. Without a silence kept the silence comes
    /// first and the first sweep is begun after it, as at Start.
    fn next_attempt(&mut self) {
        match (self.silence_kept, self.sweep) {
            (false, _) => {}
            (true, 0) => {
                self.sweep = 1;
                self.attempt = 1;
            }
            (true, _) => self.attempt += 1,
        }
    }

    /// **The motor asked to arm** for an attempt: the speed cap the top × 1.03, zero throttle
    /// only in a dry run, where the motor never turns. The attempt's counts start again, and so
    /// does the mean time a point takes.
    fn arm(&mut self, orders: &mut Vec<Order>) -> Step {
        self.leg = None;
        self.point = None;
        self.turned = None;
        self.range_outside_dwell = false;
        self.zero_means.clear();
        self.sweep_dwells = 0;
        self.sweep_planned = (self.legs.up.len() + self.legs.down.len()) as u32;
        // The time a point takes is measured afresh: a wait after a stop is no point's time.
        self.points_done = 0;
        self.first_point_us = None;
        orders.push(Order::Arm {
            speed_cap_rpm: self.begin.setup.points.top_rpm * SPEED_CAP_SHARE,
            zero_only: self.begin.setup.dry_run,
            direction: self.begin.setup.direction,
        });
        Step::Arming { ordered: true }
    }

    /// **A zero's step**, quiet from `now_us`.
    fn zero_step(&self, which: Zero, now_us: i64) -> Step {
        let kind = match which {
            Zero::Before => WindowKind::ZeroBefore {
                sweep: self.sweep,
                attempt: self.attempt,
            },
            Zero::Turn => WindowKind::ZeroTurn {
                sweep: self.sweep,
                attempt: self.attempt,
            },
            Zero::After => WindowKind::ZeroAfter {
                sweep: self.sweep,
                attempt: self.attempt,
            },
        };
        Step::Zero {
            which,
            run: WindowRun::zero(kind, now_us),
        }
    }

    /// **A zero analysed**: its row, `zero_drift` judged at the zero after, the new zero line;
    /// then the up leg, the down leg, the next sweep, or after the last sweep the disarming and
    /// the silence after.
    fn zero_done(&mut self, which: Zero, run: WindowRun, orders: &mut Vec<Order>) -> Step {
        let means = self.means_of(&run);
        let mut flags = Flags::none();
        if let Some(mean) = means.cell_mean {
            self.zero_means.push(mean);
        }
        // The sweep's zeros more than 0.1 g apart flag the zero after (protocol.md, step 5).
        let drifted = match (which, self.begin.parameters.counts_per_gram) {
            (Zero::After, Some(counts_per_gram)) => {
                window::zero_drift(&self.zero_means, counts_per_gram)
            }
            _ => false,
        };
        if drifted {
            flags.insert(Flag::ZeroDrift);
        }
        // A leg the range rule turned outside a dwell has no row of that point: the first zero
        // after the turn says so -- the zero at the turn, or the zero after when the leg turned
        // before its first dwell and has no down leg, or when the sweep has no zero at the turn
        // -- and only that one. A stop before it, then Retry, which arms afresh, or End, writes
        // no such row: the turn is then in events.csv's `range` event alone.
        if self.range_outside_dwell && which != Zero::Before {
            flags.insert(Flag::InRange);
            self.range_outside_dwell = false;
        }
        orders.push(Order::PointsRow(self.row(&run, means, flags)));
        if drifted {
            orders.push(Order::Event {
                kind: EventKind::ZeroDrift,
                text: format!(
                    "{}: the zeros are more than 0.1 g apart",
                    self.sweep_words()
                ),
            });
        }
        self.last_zero = Some(ZeroReading::from_means(&means));
        // At a zero the motor is still.
        if self.card_failed {
            return self.end_for_the_card(None, orders);
        }
        match which {
            Zero::Before => self.start_up_leg(orders),
            Zero::Turn => self.start_down_leg(orders),
            Zero::After => self.sweep_done(means.cell_mean, orders),
        }
    }

    /// **A sweep's zero after taken**: the silence after once the last sweep is done; else this
    /// zero starts the next sweep (protocol.md, step 5), whose up leg climbs to the planned top
    /// again.
    fn sweep_done(&mut self, zero_cell_mean: Option<f64>, orders: &mut Vec<Order>) -> Step {
        self.sweeps_done += 1;
        if self.sweep >= self.begin.setup.sweeps {
            return self.after_the_sweeps(orders);
        }
        self.sweep += 1;
        self.attempt = 1;
        self.sweep_dwells = 0;
        self.sweep_planned = (self.legs.up.len() + self.legs.down.len()) as u32;
        self.zero_means.clear();
        if let Some(mean) = zero_cell_mean {
            self.zero_means.push(mean);
        }
        // The new sweep and its attempt on the card before any of its files.
        write_config(orders);
        orders.push(Order::Event {
            kind: EventKind::Sweep,
            text: self.sweep_words(),
        });
        self.start_up_leg(orders)
    }

    /// **The up leg begins**: its targets, the turning rules counted afresh, its first ramp.
    fn start_up_leg(&mut self, orders: &mut Vec<Order>) -> Step {
        self.leg = Some(Leg::Up);
        self.targets = self.legs.up.clone();
        self.turning.new_leg();
        self.last_up_dwelled = None;
        self.turned = None;
        self.range_outside_dwell = false;
        // `first().copied()` would be shorter; the match says what each case does.
        match self.targets.first() {
            Some(&target_rpm) => self.ramp_to(
                Point {
                    sweep: self.sweep,
                    attempt: self.attempt,
                    leg: Leg::Up,
                    index: 1,
                    target_rpm,
                },
                orders,
            ),
            None => self.end_up_leg(&[], orders),
        }
    }

    /// **The down leg begins**, from the top the up leg ended at: after the zero at the turn, or
    /// straight from the up leg's end with none.
    fn start_down_leg(&mut self, orders: &mut Vec<Order>) -> Step {
        self.leg = Some(Leg::Down);
        self.targets = self.down_targets.clone();
        match self.targets.first() {
            Some(&target_rpm) => self.ramp_to(
                Point {
                    sweep: self.sweep,
                    attempt: self.attempt,
                    leg: Leg::Down,
                    index: 1,
                    target_rpm,
                },
                orders,
            ),
            None => self.bring_to_rest(Zero::After, orders),
        }
    }

    /// **A point's ramp begins**: the target to the motor, `event kind=point`.
    fn ramp_to(&mut self, point: Point, orders: &mut Vec<Order>) -> Step {
        self.point = Some(point);
        orders.push(Order::Speed(point.target_rpm));
        orders.push(Order::Event {
            kind: EventKind::Point,
            text: self.point_words(&point),
        });
        Step::Ramp { point }
    }

    /// **After a dwell**: the next point of the leg, or its end.
    fn next_point(&mut self, done: Point, orders: &mut Vec<Order>) -> Step {
        // A point's index counts from 1, so the next point's target is at `done.index` from 0.
        match self.targets.get(done.index as usize) {
            // *Struct update syntax*: `..done` copies the fields not named -- the sweep, the
            // attempt, the leg -- from the point just done.
            Some(&target_rpm) => self.ramp_to(
                Point {
                    index: done.index + 1,
                    target_rpm,
                    ..done
                },
                orders,
            ),
            None => match done.leg {
                Leg::Up => self.end_up_leg(&[], orders),
                Leg::Down => self.bring_to_rest(Zero::After, orders),
            },
        }
    }

    /// **The up leg ends**, at its last point or turned by the rules in `reasons`: each rule's
    /// event, the down leg made from the top -- the planned one, or the last point dwelled when a
    /// rule turned it (protocol.md, "The range rule") -- then the slow-down, the coast and its
    /// zero, a turned leg too: protocol.md's turn ends in "speed 0, the motor coasts ... then a
    /// zero", and the zero line needs that zero. A down leg with no point goes straight to the
    /// zero after. **With no zero at the turn** (`top_turn_zero=no`), a down leg with points is
    /// ramped to at once from wherever the loop's set point is: no slow-down, no zero throttle,
    /// no coast, no zero, the turn's event saying that the motor runs on.
    fn end_up_leg(&mut self, reasons: &[TurnReason], orders: &mut Vec<Order>) -> Step {
        let at_rpm = match self.point {
            Some(point) => point.target_rpm,
            None => 0.0,
        };
        // `for &reason in reasons` takes each reason out of the slice by copy: the `&` in the
        // pattern matches the reference the loop hands over.
        for &reason in reasons {
            // Two unsettled points have no event of their own in protocol.md.
            if let Some(kind) = reason.event_kind() {
                orders.push(Order::Event {
                    kind,
                    text: format!(
                        "{}: {} at {:.0} RPM: the up leg turns",
                        self.sweep_words(),
                        rule_words(reason),
                        at_rpm
                    ),
                });
            }
        }
        if let Some(&reason) = reasons.first() {
            self.turned = Some(reason);
        }
        self.down_targets = match (reasons.is_empty(), self.last_up_dwelled) {
            (true, _) => self.legs.down.clone(),
            (false, Some(top_rpm)) => match points::down_leg(&self.begin.setup.points, top_rpm) {
                Ok(targets) => targets,
                Err(_) => Vec::new(),
            },
            (false, None) => Vec::new(),
        };
        self.sweep_planned = self.sweep_dwells + self.down_targets.len() as u32;
        let top_words = match self.last_up_dwelled {
            Some(top_rpm) => format!("the up leg ends at {top_rpm:.0} RPM"),
            None => "the up leg ends before its first dwell".to_string(),
        };
        // **Where the turn goes**, a tuple of the two answers matched at once: no down leg, down
        // to the zero after, which every sweep ends in; a down leg and a zero at the turn, down to
        // that zero; a down leg and no zero at the turn, straight on into it.
        let run_on = match (self.down_targets.is_empty(), self.begin.setup.top_turn_zero) {
            (true, _) => false,
            (false, true) => false,
            (false, false) => true,
        };
        let text = match run_on {
            true => format!(
                "{}: {}; no zero at the turn: the motor runs on into the down leg without \
                 stopping",
                self.sweep_words(),
                top_words
            ),
            false => format!("{}: {}", self.sweep_words(), top_words),
        };
        orders.push(Order::Event {
            kind: EventKind::Turn,
            text,
        });
        if run_on {
            // The down leg's first target goes to the loop in this very pass: the motor never
            // stops, so no spin-up follows either.
            return self.start_down_leg(orders);
        }
        let then = match self.down_targets.is_empty() {
            true => Zero::After,
            false => Zero::Turn,
        };
        self.bring_to_rest(then, orders)
    }

    /// **A leg's end, a stop the run plans** (the module's "A planned stop comes down under the
    /// loop first"): the run's start sent as the target when the loop's set point is above it, the
    /// slow-down to follow; else zero throttle and the coast at once -- the set point at the start
    /// already, or 0 with the motor at rest or still spinning up.
    fn bring_to_rest(&mut self, then: Zero, orders: &mut Vec<Order>) -> Step {
        self.point = None;
        match self.above_the_start() {
            true => {
                orders.push(Order::Speed(self.start_rpm()));
                Step::Slowing { then }
            }
            false => self.begin_coast(then, orders),
        }
    }

    /// **The coast begins**: zero throttle, the motor coasting, still armed.
    fn begin_coast(&mut self, then: Zero, orders: &mut Vec<Order>) -> Step {
        orders.push(Order::Speed(0.0));
        Step::Coast {
            then,
            still_since_us: None,
        }
    }

    /// **The speed a planned stop comes down to** before its zero throttle, in RPM: the run's
    /// start, `start_rpm`, a speed its first point held under the loop. A braking stop from a
    /// 2,200 RPM start gives back a hundredth of the energy of one from 22,000 RPM.
    fn start_rpm(&self) -> f32 {
        self.begin.setup.points.start_rpm
    }

    /// **Whether the loop's set point, as this pass saw it, is above the run's start**, by more
    /// than a ramp's end allows: a planned stop then comes down to the start first.
    fn above_the_start(&self) -> bool {
        self.set_point_rpm > self.start_rpm() + REACHED_RPM
    }

    /// **A dwell analysed**: the power rule and the two-unsettled rule judged on its means (up leg
    /// only), its row, its `dwell` line, its save; then the turn, the next point, or the end
    /// after a card failure, the motor brought to rest from `now_us` before its disarming.
    fn dwell_done(
        &mut self,
        point: Point,
        run: WindowRun,
        now_us: i64,
        orders: &mut Vec<Order>,
    ) -> Step {
        let means = self.means_of(&run);
        let unsettled = run.flags.contains(Flag::Unsettled);
        let mut flags = Flags::none();
        let mut reasons = Vec::new();
        if run.flags.contains(Flag::InRange) {
            reasons.push(TurnReason::Range);
        }
        if point.leg == Leg::Up {
            if let Some(reason) = self.turning.dwell_done(&means, unsettled) {
                flags.insert(reason.flag());
                reasons.push(reason);
            }
        }
        let row = self.row(&run, means, flags);
        self.dwell_row(row, orders);
        self.warn_of_pushing(&point, &means, orders);
        self.warn_of_silent_microphones(&run, orders);
        self.save(&run, means.rpm, orders);
        self.points_done += 1;
        self.sweep_dwells += 1;
        if point.leg == Leg::Up {
            self.last_up_dwelled = Some(point.target_rpm);
        }
        if self.card_failed {
            return self.end_for_the_card(Some(now_us), orders);
        }
        match reasons.is_empty() {
            true => self.next_point(point, orders),
            false => self.end_up_leg(&reasons, orders),
        }
    }

    /// **Every sweep done** (protocol.md, step 5, "after the last, `disarm`"): the leg and the
    /// point cleared, as the silence after has neither; the ESC disarmed, the motor having been
    /// still for the zero's 8 s; config.json written, so that the card says every sweep is done
    /// before anything else; then the silence after.
    fn after_the_sweeps(&mut self, orders: &mut Vec<Order>) -> Step {
        self.leg = None;
        self.point = None;
        orders.push(Order::Disarm);
        write_config(orders);
        Step::Silence {
            which: Silence::After,
            run: None,
        }
    }

    /// **Done**: `event kind=done` with the room's floor, config.json, the flush and the marker
    /// removed; the card released once they are written. The ESC is idle already: disarmed before
    /// the silence after, or never armed by a resumed run that is done at once.
    fn done(&mut self, orders: &mut Vec<Order>) -> Step {
        self.point = None;
        orders.push(Order::Event {
            kind: EventKind::Done,
            text: self.done_words(),
        });
        finishing_writes(orders);
        Step::Done
    }

    /// **Ended**, by a client, by the card or by the supply: `event kind=ended`; config.json, the
    /// flush and the
    /// marker once no window is left open; disarmed at once with the motor still, or -- with a
    /// motor that may be turning, `wind_down` where it is on its way to rest -- once it has come
    /// down, been given zero throttle and read 0 for 3 s ([`Sequence::ended`]). Disarming in the
    /// pass that gives the zero could stop the frames before one carried it, and the ESC would
    /// then hold its last throttle until its signal-loss failsafe acts.
    fn end_now(&mut self, words: String, wind_down: WindDown, orders: &mut Vec<Order>) -> Step {
        let _excursions = self.watch.disarm();
        match wind_down {
            WindDown::Still => orders.push(Order::Disarm),
            WindDown::Slowing | WindDown::Coasting { .. } => {}
        }
        orders.push(Order::Event {
            kind: EventKind::Ended,
            text: words,
        });
        let written = self.closing.is_none();
        if written {
            finishing_writes(orders);
        }
        Step::Ended { written, wind_down }
    }

    /// **The run ended by a card that failed** (protocol.md, `warning card`: "the experiment ends
    /// after the dwell"), `turning_since_us` the moment when the motor may be turning: a stop the
    /// run plans, so with the loop's set point above the run's start the start is sent and the
    /// motor comes down to it first, as at a leg's end; else speed 0 at once. Then the coast and
    /// the disarming, as [`Sequence::end_now`] says.
    fn end_for_the_card(&mut self, turning_since_us: Option<i64>, orders: &mut Vec<Order>) -> Step {
        let wind_down = match (turning_since_us, self.above_the_start()) {
            (None, _) => WindDown::Still,
            (Some(_), true) => {
                orders.push(Order::Speed(self.start_rpm()));
                WindDown::Slowing
            }
            (Some(since_us), false) => {
                orders.push(Order::Speed(0.0));
                WindDown::Coasting {
                    still_since_us: since_us,
                }
            }
        };
        self.end_now("the card failed".to_string(), wind_down, orders)
    }

    /// **The run ended by the supply moving from its voltage** ([`Sequence::supply_moved`]), as End
    /// ends it but with no stop of its own, a real run's motor having had zero throttle two
    /// seconds and more: the window in progress kept to its end and flagged `aborted`, as a stop
    /// keeps it; speed 0 when the motor may be turning -- a dry run's simulated one, or a coast,
    /// neither driven, so nothing to slow down -- and the coast and the disarming as
    /// [`Sequence::end_now`] says. The card, free while the run waited, is held again before the
    /// last writes. In the silence after, the words say that every sweep ran.
    fn end_for_the_supply(&mut self, moved: Moved, now_us: i64, orders: &mut Vec<Order>) -> Step {
        // The words, and whether the motor may turn, taken while the step is still there to tell
        // them: the step is moved out below.
        let words = match &self.step {
            Step::Silence {
                which: Silence::After,
                ..
            } => format!(
                "ended by the supply in the silence after, every sweep run: {}",
                moved.words()
            ),
            _ => format!("ended by the supply: {}", moved.words()),
        };
        let coast_first = self.motor_may_turn();
        // Waiting, the step holds no window: a stop's is in `closing` already.
        let old = self.take_step();
        self.keep_window(old.into_window());
        if !self.card_held {
            orders.push(Order::HoldCard);
            self.card_held = true;
        }
        let wind_down = match coast_first {
            true => {
                orders.push(Order::Speed(0.0));
                WindDown::Coasting {
                    still_since_us: now_us,
                }
            }
            false => WindDown::Still,
        };
        self.end_now(words, wind_down, orders)
    }

    /// **The run waits**, after a stop or an order motor.rs refused: the stop recorded where the
    /// run was, the window in progress kept to its end, `event kind=stopped` with the banner,
    /// the stopped page's sentence made once in banner.rs; the stopped page and the files at once
    /// when no window is open.
    fn wait(
        &mut self,
        why: WaitReason,
        fired: Option<Fired>,
        window: Option<WindowRun>,
        orders: &mut Vec<Order>,
    ) -> Step {
        let record = self.stop_record(why.clone());
        self.stops.push(record);
        self.keep_window(window);
        let (target_rpm, point) = match self.point {
            Some(point) => (Some(point.target_rpm), Some(point.index)),
            None => (None, None),
        };
        let facts = BannerFacts {
            why,
            fired,
            target_rpm,
            sweep: self.sweep_if_begun(),
            leg: self.leg,
            point,
        };
        let banner = banner::banner(&facts);
        orders.push(Order::Event {
            kind: EventKind::Stopped,
            text: banner.clone(),
        });
        self.waiting(banner, false, false, orders)
    }

    /// **The window in progress at a stop**: one still open runs to its end and is kept, flagged
    /// `aborted` -- a dwell with the watch's excursions so far, none before its start, as the
    /// watch only seeded until then; one already over, its recording whole, is kept as it is; one
    /// not yet ordered is dropped. The watch stops either way.
    fn keep_window(&mut self, window: Option<WindowRun>) {
        let mut run = match window {
            Some(run) => run,
            None => {
                let _excursions = self.watch.disarm();
                return;
            }
        };
        // `disarm` answers the excursions whatever the watch's stage, a rule that has just fired
        // included, when `armed` already answers false.
        match (run.stage, run.window.kind) {
            (WindowStage::Opening { .. }, _) => {
                let _excursions = self.watch.disarm();
                return;
            }
            (WindowStage::Open { .. }, WindowKind::Dwell(_)) => {
                run.excursions = self.watch.disarm();
                run.flags.insert(Flag::Aborted);
            }
            (WindowStage::Open { .. }, _) => {
                let _excursions = self.watch.disarm();
                run.flags.insert(Flag::Aborted);
            }
            (WindowStage::Over, _) => {
                let _excursions = self.watch.disarm();
            }
        }
        self.closing = Some(run);
    }

    /// **A window's files kept** without a step to follow: the silence's (weighed, a silent
    /// microphone left out, its levels kept for the silence after), a dwell's row, line and
    /// files, a zero's row, the silence after's (the room compared). Used for both silences and
    /// for every window a stop left open. Once a silence is kept, no Retry and no Retry by id
    /// records it again, so that its files are never written twice.
    fn keep_files(&mut self, run: WindowRun, orders: &mut Vec<Order>) {
        let means = self.means_of(&run);
        match run.window.kind {
            WindowKind::Silence => {
                // The propeller weighed: the still cell's load less the moving mass, in place of
                // the weighing at setup. Without the calibration there is nothing to weigh with,
                // and the mass Start brought stays.
                if let Some(mean) = means.cell_mean {
                    if let Some(mass_g) = window::weighed_mass_g(mean, &self.begin.parameters) {
                        self.weighed_mass_g = Some(mass_g);
                    }
                }
                // A microphone that read only zeros through the silence is not recorded for the
                // rest of the run: unplugged, or its lead broken (protocol.md, `warning
                // microphone_silent`). The positions are gathered first, as `leave_out` changes
                // `self` while `run` is still lent to the loop.
                let mut silent = Vec::new();
                if let Some(back) = &run.recordings {
                    for level in &back.sound {
                        if level.level_db.is_none() {
                            silent.push(level.position);
                        }
                    }
                }
                for position in silent {
                    self.leave_out(position, orders);
                }
                self.silence_kept = true;
                // The room as the silence heard it, which the silence after is compared with.
                self.silence_dba = window::sound_levels(&means);
                orders.push(Order::PointsRow(self.row(&run, means, Flags::none())));
                self.save(&run, means.rpm, orders);
            }
            WindowKind::Dwell(_) => {
                let row = self.row(&run, means, Flags::none());
                self.dwell_row(row, orders);
                self.warn_of_silent_microphones(&run, orders);
                self.save(&run, means.rpm, orders);
            }
            WindowKind::SilenceAfter => {
                // The room compared with the silence's at each microphone recorded in both: more
                // than 3 dB apart at any of them flags the row.
                let after_dba = window::sound_levels(&means);
                self.room = window::room_noise(&self.silence_dba, &after_dba, &self.microphones);
                self.silence_after_dba = after_dba;
                let mut flags = Flags::none();
                for noise in &self.room {
                    if noise.changed {
                        flags.insert(Flag::RoomChanged);
                    }
                }
                self.silence_after_kept = true;
                orders.push(Order::PointsRow(self.row(&run, means, flags)));
                self.warn_of_a_changed_room(orders);
                self.warn_of_silent_microphones(&run, orders);
                self.save(&run, means.rpm, orders);
            }
            WindowKind::ZeroBefore { .. }
            | WindowKind::ZeroTurn { .. }
            | WindowKind::ZeroAfter { .. } => {
                orders.push(Order::PointsRow(self.row(&run, means, Flags::none())));
            }
        }
    }

    /// **A dwell's row and its `dwell` line**, the line kept for the next recording page.
    fn dwell_row(&mut self, row: PointsRow, orders: &mut Vec<Order>) {
        orders.push(Order::PointsRow(row));
        if let Some(line) = DwellLine::from_row(&row) {
            orders.push(Order::DwellLine(line));
            self.last_dwell = Some(line);
        }
    }

    /// **The propeller's weight for the rules**, in g: as weighed, and none before it is or when
    /// the weighing read below zero (a stale calibration), so that it never lightens the load.
    fn propeller_g(&self) -> f64 {
        match self.weighed_mass_g {
            Some(mass_g) if mass_g > 0.0 => mass_g,
            _ => 0.0,
        }
    }

    /// **A propeller that pushes**: a dwell's mean thrust below zero by more than
    /// [`PUSHING_SHARE`] of the cell's rating, the propeller pressing the motor down instead of
    /// lifting it -- it turns the wrong way for its blades, or sits upside down. `warning pushing`
    /// once a run, with the thrust and the speed, as the outcome of the spin direction chosen; the
    /// run goes on, the force stop guarding the cell both ways. A baseline has no propeller to
    /// push.
    fn warn_of_pushing(&mut self, point: &Point, means: &Means, orders: &mut Vec<Order>) {
        if self.pushing_warned || self.begin.setup.kind == Kind::Baseline {
            return;
        }
        let thrust_g = match means.thrust_g {
            Some(thrust_g) => thrust_g,
            None => return,
        };
        let pushing_g = PUSHING_SHARE * self.begin.parameters.cell_rating_g as f64;
        if thrust_g >= -pushing_g {
            return;
        }
        self.pushing_warned = true;
        let speed = match means.rpm {
            Some(rpm) => format!("{rpm:.0} RPM"),
            None => format!("a target of {:.0} RPM", point.target_rpm),
        };
        orders.push(Order::Warning {
            code: "pushing",
            text: format!(
                "the propeller pushes: {thrust_g:.1} g at {speed}, the thrust below zero, turning {} \
                 seen from above: the wrong way for its blades, or it sits upside down; the run goes \
                 on, the force stop guarding the cell both ways",
                match self.begin.setup.direction {
                    Direction::Normal => "counter-clockwise",
                    Direction::Reversed => "clockwise",
                }
            ),
        });
    }

    /// **A silent microphone left out** for the rest of the run: not asked for again, out of the
    /// watch, and `warning microphone_silent` (protocol.md, "Other lines").
    fn leave_out(&mut self, position: Position, orders: &mut Vec<Order>) {
        let mut kept = Vec::new();
        let mut was_kept = false;
        for &recorded in &self.microphones {
            match recorded == position {
                true => was_kept = true,
                false => kept.push(recorded),
            }
        }
        if !was_kept {
            return;
        }
        self.microphones = kept;
        self.watch.leave_out(position);
        orders.push(Order::Warning {
            code: "microphone_silent",
            text: format!(
                "the {} microphone read only zeros through the silence: the run goes on without it",
                position.word()
            ),
        });
    }

    /// **A room that changed between the two silences**, `warning room_changed`: each microphone
    /// whose levels are more than 3 dB apart, louder or quieter, from and to; their energy mean,
    /// the room's floor, held at neither end. Said once the run is over, for whoever reads its
    /// sound against the floor.
    fn warn_of_a_changed_room(&self, orders: &mut Vec<Order>) {
        let mut parts = Vec::new();
        for noise in &self.room {
            if !noise.changed {
                continue;
            }
            let direction = match noise.change_db > 0.0 {
                true => "louder",
                false => "quieter",
            };
            parts.push(format!(
                "the {} microphone {:.1} dB {direction}, {:.1} to {:.1} dB(A)",
                noise.position.word(),
                noise.change_db.abs(),
                noise.before_dba,
                noise.after_dba
            ));
        }
        if parts.is_empty() {
            return;
        }
        orders.push(Order::Warning {
            code: "room_changed",
            text: format!(
                "the room changed between the silence and the silence after: {}; equipment \
                 started or stopped nearby? The room's floor, their energy mean, held at neither \
                 end",
                parts.join(", ")
            ),
        });
    }

    /// **A dwell's or the silence after's microphone that read only zeros**, `warning
    /// microphone_silent` once a run for each position. protocol.md defines the warning for the
    /// silence, where such a microphone is left out; one that falls silent later -- a plug pulled,
    /// a lead broken, a loose contact that may come back -- stays recorded, its file of zeros kept
    /// as the evidence (protocol.md, "Data files": one WAV file per dwell and microphone) and its
    /// level empty in points.csv, which keeps its zeros out of the analysis.
    fn warn_of_silent_microphones(&mut self, run: &WindowRun, orders: &mut Vec<Order>) {
        let back = match &run.recordings {
            Some(back) => back,
            None => return,
        };
        let where_words = match run.window.kind {
            WindowKind::Dwell(point) => format!(
                "sweep {}, {} leg, point {}",
                point.sweep,
                point.leg.word(),
                point.index
            ),
            WindowKind::SilenceAfter => "the silence after".to_string(),
            WindowKind::Silence
            | WindowKind::ZeroBefore { .. }
            | WindowKind::ZeroTurn { .. }
            | WindowKind::ZeroAfter { .. } => return,
        };
        for level in &back.sound {
            let index = level.position.index();
            if level.level_db.is_some() || self.silent_warned[index] {
                continue;
            }
            self.silent_warned[index] = true;
            orders.push(Order::Warning {
                code: "microphone_silent",
                text: format!(
                    "the {} microphone read only zeros through {where_words}: its file is kept, \
                     check its plug and lead",
                    level.position.word()
                ),
            });
        }
    }

    /// **A recording's files to the card, config.json first.** Written before the files are
    /// queued, config.json is never behind the card: after a reset it names every attempt and
    /// recording whose files may be there, and Retry by id runs the next attempt, whose files
    /// carry names of their own, and numbers its recordings past them. A reset between the two
    /// jobs loses that one recording, protocol.md's "only an unwritten recording is lost".
    fn save(&self, run: &WindowRun, rpm: Option<f64>, orders: &mut Vec<Order>) {
        write_config(orders);
        orders.push(Order::Save(self.save_of(run, rpm)));
    }

    // --- windows --------------------------------------------------------------------------------

    /// **A recording's window planned and its page asked for**, once the last recording's buffers
    /// are home and the card is idle; `None` until then.
    fn ask_page(
        &mut self,
        kind: WindowKind,
        points: u32,
        observed: &Observed,
        orders: &mut Vec<Order>,
    ) -> Option<WindowRun> {
        if !observed.buffers_home || !observed.card_idle {
            return None;
        }
        let window = self.planned_recording(kind, observed.now_us);
        orders.push(Order::Show(Page::Recording {
            window,
            points,
            last: self.last_dwell,
        }));
        Some(WindowRun {
            window,
            microphones: self.microphones.clone(),
            vibration: self.begin.vibration,
            page_points: points,
            stage: WindowStage::Opening {
                asked_us: observed.now_us,
            },
            sums: None,
            recordings: None,
            flags: Flags::none(),
            excursions: Excursions::default(),
        })
    }

    /// **A recording's window as its page shows it**: starting after the longest wait for the
    /// page, a pass's slack and the recorder's delay, a dwell long, the next recording's number.
    fn planned_recording(&self, kind: WindowKind, now_us: i64) -> Window {
        let start_us = now_us + SCREEN_WAIT_US + PASS_SLACK_US + WINDOW_DELAY_US;
        Window {
            kind,
            start_us,
            end_us: start_us + self.begin.setup.dwell_s as i64 * SECOND_US,
            recording: Some(self.recordings + 1),
        }
    }

    /// **A window moved on by one pass**: ordered once it may open, fed while it is open, and
    /// reported over, then complete. At most one step of the window per pass.
    fn advance_window(
        &mut self,
        run: &mut WindowRun,
        observed: &Observed,
        orders: &mut Vec<Order>,
    ) -> WindowNews {
        let now_us = observed.now_us;
        match run.stage {
            WindowStage::Opening { asked_us } => self.open_window(run, asked_us, observed, orders),
            WindowStage::Open { started } => {
                run.feed(observed);
                match (
                    started,
                    now_us >= run.window.start_us,
                    now_us >= run.window.end_us,
                ) {
                    (false, true, _) => {
                        run.stage = WindowStage::Open { started: true };
                        WindowNews::Started
                    }
                    (true, _, true) => {
                        run.stage = WindowStage::Over;
                        WindowNews::Ended
                    }
                    _ => WindowNews::Nothing,
                }
            }
            WindowStage::Over => {
                run.feed(observed);
                let back = !run.expects_recordings() || run.recordings.is_some();
                let complete = match &run.sums {
                    Some(sums) => sums.complete(),
                    None => true,
                };
                match back && complete {
                    true => WindowNews::Complete,
                    false => WindowNews::Nothing,
                }
            }
        }
    }

    /// **A window ordered**, if it may open: a recording's page drawn or the wait for it over, the
    /// card idle, a recording's buffers home. A recording whose planned start has come too close
    /// -- the card or the buffers held it past its slack -- is planned again and its page asked
    /// again, so the screen never shows another window; a zero's starts [`WINDOW_DELAY_US`] after
    /// its order.
    fn open_window(
        &mut self,
        run: &mut WindowRun,
        asked_us: i64,
        observed: &Observed,
        orders: &mut Vec<Order>,
    ) -> WindowNews {
        let now_us = observed.now_us;
        let records = run.records();
        if records && !observed.screen_drawn && now_us < asked_us + SCREEN_WAIT_US {
            return WindowNews::Nothing;
        }
        if !observed.card_idle || (records && !observed.buffers_home) {
            return WindowNews::Nothing;
        }
        match records {
            true => {
                if now_us + WINDOW_DELAY_US > run.window.start_us {
                    run.window = self.planned_recording(run.window.kind, now_us);
                    run.stage = WindowStage::Opening { asked_us: now_us };
                    orders.push(Order::Show(Page::Recording {
                        window: run.window,
                        points: run.page_points,
                        last: self.last_dwell,
                    }));
                    return WindowNews::Nothing;
                }
                self.recordings += 1;
            }
            false => {
                let duration_us = run.window.duration_us();
                run.window.start_us = now_us + WINDOW_DELAY_US;
                run.window.end_us = run.window.start_us + duration_us;
            }
        }
        run.sums = Some(WindowSums::new(run.window, &self.begin.parameters));
        run.stage = WindowStage::Open { started: false };
        orders.push(Order::OpenWindow {
            window: run.window,
            microphones: run.microphones.clone(),
            vibration: run.vibration,
        });
        WindowNews::Opened
    }

    /// **A window's means**, reckoned against the last zero as the row is written; the straight
    /// line from zero to zero is the analyzer's.
    fn means_of(&self, run: &WindowRun) -> Means {
        // `as_ref` turns a `&Option<ZeroReading>` into an `Option<&ZeroReading>`: the zero is
        // lent to the sums, not copied or moved.
        match &run.sums {
            Some(sums) => sums.means(self.last_zero.as_ref()),
            None => Means::default(),
        }
    }

    /// **A window's points.csv row**: its means, the flags gathered -- the window's, its sums',
    /// those given -- `dry_run` in a dry run and `card_error` after a card failure.
    fn row(&self, run: &WindowRun, means: Means, flags: Flags) -> PointsRow {
        let mut flags = flags;
        flags.merge(run.flags);
        if let Some(sums) = &run.sums {
            flags.merge(sums.flags());
        }
        if self.begin.setup.dry_run {
            flags.insert(Flag::DryRun);
        }
        if self.card_failed {
            flags.insert(Flag::CardError);
        }
        PointsRow {
            window: run.window,
            flags,
            means,
            watch: run.excursions,
        }
    }

    /// **A recording's save**: each microphone's file and the vibration sensor's, with their
    /// index.csv rows. The silence's recording of zeros is not kept, its microphone being left out
    /// for the run; a dwell's is, as the evidence of a microphone that fell silent. The save is
    /// ordered whatever it holds, as it gives every buffer back.
    fn save_of(&self, run: &WindowRun, rpm: Option<f64>) -> Save {
        let mut files = Vec::new();
        let back = match &run.recordings {
            Some(back) => back,
            // Nothing came back: nothing to write, the buffers given back all the same.
            None => {
                return Save {
                    window: run.window,
                    files,
                }
            }
        };
        for level in &back.sound {
            if level.level_db.is_none() && run.window.kind == WindowKind::Silence {
                continue;
            }
            if let Some(file) = files::audio_path(&run.window.kind, level.position) {
                let source = Source::Microphone(level.position);
                files.push(saved_file(source, file, run.window, rpm));
            }
        }
        if back.vibration.is_some() {
            if let Some(file) = files::vibration_path(&run.window.kind) {
                files.push(saved_file(Source::Vibration, file, run.window, rpm));
            }
        }
        Save {
            window: run.window,
            files,
        }
    }

    // --- samples --------------------------------------------------------------------------------

    /// **The record's cell sample as thrust**, in g from the last zero, with the time it was
    /// ready; `None` without a new sample, a zero or the calibration.
    fn thrust_sample(&self, observed: &Observed) -> Option<(i64, f64)> {
        let record = match &observed.record {
            Some(record) => record,
            None => return None,
        };
        let (time_us, raw) = match (record.cell_time_us, record.cell_raw) {
            (Some(time_us), Some(raw)) => (time_us, raw),
            _ => return None,
        };
        let zero_mean = match &self.last_zero {
            Some(zero) => match zero.cell_mean {
                Some(mean) => mean,
                None => return None,
            },
            None => return None,
        };
        let counts_per_gram = match self.begin.parameters.counts_per_gram {
            Some(counts_per_gram) => counts_per_gram,
            None => return None,
        };
        Some((
            time_us,
            window::thrust_g(zero_mean, raw as f64, counts_per_gram),
        ))
    }

    /// **The record's INA226 result as power**, V × I in W, with the time it was ready.
    fn power_sample(&self, observed: &Observed) -> Option<(i64, f64)> {
        let record = match &observed.record {
            Some(record) => record,
            None => return None,
        };
        match (
            record.ina226_time_us,
            record.ina226_bus_raw,
            record.ina226_shunt_raw,
        ) {
            (Some(time_us), Some(bus_raw), Some(shunt_raw)) => {
                let volts = window::volts(bus_raw);
                let amperes = window::amperes(shunt_raw, self.begin.parameters.shunt_milliohm);
                Some((time_us, volts * amperes))
            }
            _ => None,
        }
    }

    /// **This pass's samples timed in `[from_us, until_us)` to the watch** -- thrust, power, each
    /// microphone's blocks, the speed, the vibration's blocks, each by its own time: when its cell
    /// sample or its INA226 result was ready, when its block ended, its record's -- seeding
    /// through a settle, watched through a dwell: the first rule that fires.
    fn watch_samples(&mut self, observed: &Observed, from_us: i64, until_us: i64) -> Option<Fired> {
        // `contains` on a range `from..until` is `from <= time && time < until`.
        let span = from_us..until_us;
        let mut fired = None;
        if let Some((time_us, thrust_g)) = self.thrust_sample(observed) {
            if span.contains(&time_us) {
                fired = first_fired(fired, self.watch.thrust(time_us, thrust_g));
            }
        }
        if let Some((time_us, power_w)) = self.power_sample(observed) {
            if span.contains(&time_us) {
                fired = first_fired(fired, self.watch.power(time_us, power_w));
            }
        }
        for block in &observed.sound_blocks {
            if span.contains(&block.time_us) {
                fired = first_fired(fired, self.watch.sound(block));
            }
        }
        if let Some(sample) = &observed.speed {
            if span.contains(&sample.time_us) {
                fired = first_fired(fired, self.watch.speed(sample));
            }
        }
        for block in &observed.vibration_blocks {
            if span.contains(&block.time_us) {
                fired = first_fired(fired, self.watch.vibration(block));
            }
        }
        fired
    }

    /// **The range rule**, on the up leg: whether this pass's thrust sample turned it.
    fn range_rule(&mut self, observed: &Observed) -> bool {
        match self.thrust_sample(observed) {
            Some((_, thrust_g)) => match self.turning.thrust(thrust_g, self.propeller_g()) {
                Some(TurnReason::Range) => true,
                Some(TurnReason::Power) | Some(TurnReason::Unsettled) | None => false,
            },
            None => false,
        }
    }

    // --- what the run reads back ----------------------------------------------------------------

    /// Whether the run goes on: not waiting, done or ended.
    fn running(&self) -> bool {
        self.state() == ExperimentState::Running
    }

    /// Whether the step's window has been ordered: it runs to its end before a card failure ends
    /// the run.
    fn window_ordered(&self) -> bool {
        match &self.step {
            Step::Silence { run: Some(run), .. }
            | Step::Zero { run, .. }
            | Step::Dwell { run, .. } => run.ordered(),
            _ => false,
        }
    }

    /// **Whether every sweep is done**, its zero after taken: from there on, only the silence
    /// after is left.
    fn swept(&self) -> bool {
        self.sweeps_done >= self.begin.setup.sweeps
    }

    /// Whether the motor may be turning: from a point's ramp to the coast's end, a leg's
    /// slow-down included.
    fn motor_may_turn(&self) -> bool {
        match &self.step {
            Step::Ramp { .. }
            | Step::Settle { .. }
            | Step::Dwell { .. }
            | Step::Slowing { .. }
            | Step::Coast { .. } => true,
            _ => false,
        }
    }

    /// **Each inspection asked for confirmed at `now_us`**, and `event kind=inspected` when there
    /// was one: Retry heard `inspected=yes`, or the firmware asked for it before Retry by id.
    fn confirm_inspections(&mut self, now_us: i64, orders: &mut Vec<Order>) {
        if !inspection_needed(&self.stops) {
            return;
        }
        // `&mut self.stops` lends each record mutably in turn, so it is changed in place.
        for record in &mut self.stops {
            if record.why.needs_inspection() && record.inspected_us.is_none() {
                record.inspected_us = Some(now_us);
            }
        }
        orders.push(Order::Event {
            kind: EventKind::Inspected,
            text: "the propeller was inspected".to_string(),
        });
    }

    /// **A stop as config.json keeps it**, where the run was.
    fn stop_record(&self, why: WaitReason) -> StopRecord {
        let (attempt, point) = match (self.sweep, self.point) {
            (0, _) => (None, None),
            (_, Some(point)) => (Some(self.attempt), Some(point.index)),
            (_, None) => (Some(self.attempt), None),
        };
        StopRecord {
            why,
            sweep: self.sweep_if_begun(),
            attempt,
            leg: self.leg,
            point,
            inspected_us: None,
        }
    }

    /// The sweep under way; `None` before the first.
    fn sweep_if_begun(&self) -> Option<u32> {
        match self.sweep {
            0 => None,
            sweep => Some(sweep),
        }
    }

    /// **The status line's `remaining_s`** while running: the points to come at the mean time a
    /// point has taken, from plan.rs.
    fn remaining_s(&self, now_us: i64) -> Option<u32> {
        if !self.running() {
            return None;
        }
        let plan = match &self.plan {
            Some(plan) => plan,
            None => return None,
        };
        let elapsed_us = match self.first_point_us {
            Some(first_us) => now_us - first_us,
            None => 0,
        };
        Some(plan::remaining_s(
            plan,
            self.points_to_come(),
            self.points_done,
            elapsed_us,
        ))
    }

    /// **The dwells still to come**: this attempt's not yet done, and every later sweep's; none
    /// once every sweep is done, as the silence after has no point.
    fn points_to_come(&self) -> u32 {
        if self.swept() {
            return 0;
        }
        let per_sweep = (self.legs.up.len() + self.legs.down.len()) as u32;
        let sweeps = self.begin.setup.sweeps;
        match self.sweep {
            0 => sweeps * per_sweep,
            sweep => {
                // `saturating_sub` stops at 0 instead of wrapping round below it.
                let this_sweep = self.sweep_planned.saturating_sub(self.sweep_dwells);
                this_sweep + sweeps.saturating_sub(sweep) * per_sweep
            }
        }
    }

    // --- words for the event lines --------------------------------------------------------------

    /// `event kind=start`'s words: what runs.
    fn start_words(&self) -> String {
        let setup = &self.begin.setup;
        let mut words = format!(
            "{} {}: {} of {} up and {} down, dwell {} s",
            setup.kind.word(),
            setup.name,
            plural(setup.sweeps, "sweep"),
            plural(self.legs.up.len() as u32, "point"),
            self.legs.down.len(),
            setup.dwell_s
        );
        if setup.dry_run {
            words.push_str(", a dry run: the motor is never driven");
        }
        words
    }

    /// **What a Retry runs**, for its event: the sweep and its attempt; the silence first when
    /// none was kept; once every sweep is done, the silence after, or nothing when that was kept
    /// too.
    fn retry_words(&self) -> String {
        match (self.silence_kept, self.swept(), self.silence_after_kept) {
            (false, _, _) => "the silence first, as none was kept".to_string(),
            (true, true, false) => "the silence after, as none was kept".to_string(),
            (true, true, true) => "nothing left to run, the silence after kept".to_string(),
            (true, false, _) => self.sweep_words(),
        }
    }

    /// **`event kind=done`'s words**: the sweeps; then the room's floor at each microphone
    /// recorded in both silences, and whether the two agree -- "done: 1 sweep; the room's floor,
    /// the energy mean of the two silences: top 38.3, plane 36.9, bottom 37.4 dB(A), the two
    /// within 3 dB of each other". Without a microphone in both, the sweeps alone.
    fn done_words(&self) -> String {
        let mut words = format!("done: {}", plural(self.sweeps_done, "sweep"));
        if self.room.is_empty() {
            return words;
        }
        let mut floors = Vec::new();
        let mut changed = Vec::new();
        for noise in &self.room {
            floors.push(format!("{} {:.1}", noise.position.word(), noise.floor_dba));
            if noise.changed {
                changed.push(noise.position.word());
            }
        }
        words.push_str(&format!(
            "; the room's floor, the energy mean of the two silences: {} dB(A), ",
            floors.join(", ")
        ));
        // `{}` prints the 3.0 of `ROOM_CHANGE_DB` as `3`, the words' number.
        let apart_db = window::ROOM_CHANGE_DB;
        match changed.len() {
            0 => words.push_str(&format!("the two within {apart_db} dB of each other")),
            1 => words.push_str(&format!(
                "the two more than {apart_db} dB apart at the {} microphone",
                changed[0]
            )),
            _ => words.push_str(&format!(
                "the two more than {apart_db} dB apart at the {} microphones",
                and_words(&changed)
            )),
        }
        words
    }

    /// "sweep 2 of 3", with the attempt from the second: "sweep 2 of 3, attempt 2".
    fn sweep_words(&self) -> String {
        match self.attempt > 1 {
            true => format!(
                "sweep {} of {}, attempt {}",
                self.sweep, self.begin.setup.sweeps, self.attempt
            ),
            false => format!("sweep {} of {}", self.sweep, self.begin.setup.sweeps),
        }
    }

    /// "sweep 1 of 1, up leg, point 6 of 12: 8000 RPM".
    fn point_words(&self, point: &Point) -> String {
        format!(
            "{}, {} leg, point {} of {}: {:.0} RPM",
            self.sweep_words(),
            point.leg.word(),
            point.index,
            self.targets.len(),
            point.target_rpm
        )
    }
}

// --- helpers ------------------------------------------------------------------------------------

/// **Whether an order is a card job**: a window's files, config.json, the journal's flush, the
/// marker's removal. None is given while a window is open.
fn is_card_order(order: &Order) -> bool {
    match order {
        Order::Save(_) | Order::WriteConfig | Order::Flush | Order::RemoveMarker => true,
        Order::Arm { .. }
        | Order::Speed(_)
        | Order::Disarm
        | Order::Stop { .. }
        | Order::Show(_)
        | Order::OpenWindow { .. }
        | Order::PointsRow(_)
        | Order::DwellLine(_)
        | Order::Event { .. }
        | Order::Warning { .. }
        | Order::HoldCard
        | Order::ReleaseCard => false,
    }
}

/// **config.json written again, once a pass**: the firmware writes the sequence's state as it
/// stands once the pass's orders are carried out, so a second order in the same pass would only
/// write the same file again. The first stays where it was given, before any save that needs it.
fn write_config(orders: &mut Vec<Order>) {
    for order in orders.iter() {
        if *order == Order::WriteConfig {
            return;
        }
    }
    orders.push(Order::WriteConfig);
}

/// **The last writes of a run**: config.json in its final state, the journal's rows, then the
/// running marker removed, the last of the step machine's, so that a reset before it leaves the
/// experiment found by the boot, which looks for that one file rather than read every folder's
/// config.json. The firmware's report, results.json, follows it as the run closes.
fn finishing_writes(orders: &mut Vec<Order>) {
    write_config(orders);
    orders.push(Order::Flush);
    orders.push(Order::RemoveMarker);
}

/// **One file of a save**, with its index.csv row: written at the row's `file`.
fn saved_file(source: Source, file: String, window: Window, rpm: Option<f64>) -> SavedFile {
    SavedFile {
        source,
        row: IndexRow {
            file,
            source,
            window,
            rpm,
        },
    }
}

/// The first rule that fired in a pass: kept once there is one.
fn first_fired(kept: Option<Fired>, new: Option<Fired>) -> Option<Fired> {
    match kept {
        Some(fired) => Some(fired),
        None => new,
    }
}

/// "1 sweep", "2 sweeps".
fn plural(count: u32, word: &str) -> String {
    match count {
        1 => format!("1 {word}"),
        count => format!("{count} {word}s"),
    }
}

/// "top", "top and bottom", "top, plane and bottom".
fn and_words(words: &[&str]) -> String {
    let mut out = String::new();
    // `enumerate` pairs each word with its place, counted from 0.
    for (place, word) in words.iter().enumerate() {
        if place > 0 {
            match place + 1 == words.len() {
                true => out.push_str(" and "),
                false => out.push_str(", "),
            }
        }
        out.push_str(word);
    }
    out
}

/// What a rule that turned the up leg reached, for its event.
fn rule_words(reason: TurnReason) -> &'static str {
    match reason {
        TurnReason::Range => "the cell's range reached",
        TurnReason::Power => "the soft power limit reached",
        TurnReason::Unsettled => "two points in a row unsettled",
    }
}
