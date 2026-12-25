//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The motor: the states of doc/protocol.md ("States"), the supply's voltage
//! held at rest and the limits an arming takes from it ("The supply"), the
//! limits and the stops ("Limits, the watch and stops"), and the speed loop.
//! Run by the main loop, about once a millisecond; the frames themselves are
//! [`crate::drivers::dshot`]'s.
//!
//! ## The supply, from the voltage the INA226 measures
//!
//! **Nothing here assumes the supply is at one of the PD trigger's five
//! settings**: a charger need not offer every one. The voltage at rest is
//! held from the second's mean ([`Motor::rest_mv`]), and an arming takes any
//! voltage from 4 V to 21 V, its limits from the voltage then -- the upper
//! stop 5 % above it, at least 0.5 V; the lower stop, while the throttle is
//! up, under it by 0.5 V and 0.54 Ω × the INA226's own current, so that a
//! 15 V setting turned to 12 V stops the motor at once at any load. The
//! rules and their numbers are crates/experiment's supply.rs, tested on the
//! desktop; the settings stay a label ([`Motor::supply_setting_v`]).
//!
//! ## Who may turn the motor
//!
//! **The USB console**, with `arm`, `speed` and `throttle` (manual control),
//! and **an experiment**, through [`RunControl`], the one handle the
//! experiment's code (crate::sequencer) is given: it never holds the
//! [`Motor`] itself, so it can call nothing here that the handle does not
//! offer.
//!
//! **A dry run's arming is zero throttle only, and the guarantee is this
//! module's** (doc/protocol.md, "The dry run"): [`RunControl::arm_zero_only`]
//! marks the ESC armed for a dry run ([`ArmedBy::DryRun`]), and from then on
//! until [`Motor::disarm`] -- a stop and an arming again included -- every
//! speed and manual throttle above zero is refused, from any caller, and the
//! one writer of the line's throttle, `set_throttle`, sends 0 whatever it is
//! asked. Nothing the sequencer does can turn the motor in a dry run: the
//! handle has no other arming that succeeds while the sequencer's
//! `REAL_RUNS` is off ([`RunControl::arm_turning`] refuses), and no speed
//! above zero for an arming it did not make turning.
//!
//! ## The speed loop, and its spin-up from rest
//!
//! **The loop does not start the motor** (doc/protocol.md, "States"): its
//! throttle climbs from 1 with the set point's ramp, and a throttle that keeps
//! moving through AM32's open-loop start loses the motor. So `speed` from the
//! open loop with the motor at rest, or below config.json's
//! `motor.lowest_steady_rpm`, starts a spin-up first: a ladder of three
//! attempts at most, each from zero throttle -- after `throttle` the first too,
//! the throttle zero for 0.3 s before it -- the first at `feed_forward` × the
//! lower of that speed and the target, 136 on the bench, the next two a step
//! higher, 204 and 252, never past 252. An attempt holds its throttle until the
//! ESC reports a speed held, then the loop takes over from that speed with no
//! bump, its throttle at 252 or below for the next 1,000 zero crosses. An
//! attempt has failed once AM32 has given it up -- every reply zero for 0.25 s
//! after its first 0.25 s and since its last sign of turning -- or once it has
//! held no speed in 2 s and holds none then: then zero throttle for 0.3 s, the
//! ESC armed, and the next attempt, each failure said in a `no_rotation`
//! warning; after the third, a `no_rotation` stop. **Each from zero, because
//! AM32 gives a failed start up and tries again only after zero throttle**:
//! measured on a 6 g printed propeller, whose start at 136 AM32 gave up after
//! about 0.3 s, which the throttle stepped to 204 and 252 with no zero between
//! did not revive, and which started at 200 from rest. The spin-up and the loop
//! -- its ramps, its PI, when its integral may grow -- are crates/experiment's
//! speed_loop.rs, a [`SpeedLoop`] kept here, tested on the desktop with the
//! bench's starts, the heavy propeller's among them. What stays here has no
//! host test, only the build: `speed` entering it from the open loop with the
//! speed of the latest reply and the throttle the open loop left, each pass
//! handing it that speed and sending the throttle it answers -- zero for a
//! failed attempt, with its warning, and through the pause after -- or stopping
//! the motor, the zero-reply rule's ms handed to it, and every stop, arming,
//! `throttle` and `speed rpm=0` setting it off. Every stop acts through the
//! spin-up as through the loop, in an attempt and in a pause alike: the limits
//! are judged first in each pass. A pause is zero throttle in `run`, the
//! control still the loop's: the rules that need the throttle above zero --
//! `esc_silent`, the zero-reply rule, the lower supply stop -- wait in it as
//! they do armed, and the next attempt's rise starts the zero-reply rule's
//! count afresh. **The zero-reply rule waits for the whole ladder**: its 0.5 s
//! becomes the ladder's 6.6 s while a spin-up is under way, as the loop decides
//! (`SpeedLoop::still_too_long`), so that the attempts, which fail on those
//! zeros and end first, judge them; with its own 0.5 s it would race an attempt
//! that fails at 0.5 s of zeros, on two clocks.

use core::sync::atomic::Ordering;

// The supply's rules -- the stand's range, the limits from the voltage at rest, steadiness, a
// move, a voltage's label -- come from crates/experiment's supply.rs, shared with the switches'
// watch (console.rs) and an experiment's guard, and tested on the desktop. `self` in the braces
// brings in the module's own name too, so that its items read `supply::floor_mv` here.
use experiment::supply::{self, matching_setting};
// The speed loop and its spin-up from rest, crates/experiment's speed_loop.rs;
// `self` brings in the module's name too, for the words of its warnings.
use experiment::speed_loop::{self, LoopParameters, SpeedLoop, Step};
// The vibration ceiling's judgement and its stop's value, crates/experiment's vibration.rs.
use experiment::vibration::{self, Ceiling, WindowLevel};
use experiment::{Direction, MotorState, Stop, StopReason};

use crate::cell;
use crate::drivers::dshot::{self, LINE};
use crate::lines;
use crate::parameters::Parameters;
use crate::readings::Ina226Result;
use crate::sequencer;
use crate::web::Recipients;

/// **The late reply to `arm`, to the client that sent it**: the USB console,
/// as `arm` is its alone (protocol.md, Commands). It comes in a later pass,
/// or inside another command, a browser's `stop` or `disarm`, whose own
/// lines go to that browser: routed by hand, it still reaches its asker.
fn arm_reply(say: impl FnOnce()) {
    lines::to(Recipients::USB, say);
}

/// Arming ends after `arm_ms` once this many replies in a row have been
/// good: 0.2 s at 1,000 frames a second, after AM32's armed tune.
const STEADY_REPLIES: u32 = 200;

/// How much longer than `arm_ms` arming may wait for them.
const ARMING_GRACE_US: i64 = 3_000_000;

/// **No reply at all this long into arming's frames**, and the line is held
/// low for [`ARMING_PAUSE_US`] before the frames start again, up to
/// [`ARMING_TRIES`] times.
///
/// **When AM32 answers.** It answers a bidirectional frame only once it has
/// told the inverted signal from plain DShot, which it does only while
/// unarmed, from 101 frames that find its pin high after their last edge
/// (AM32's dshot.c, `high_pin_count`); and it arms itself a second after it
/// first hears frames at zero throttle, whether any passed its checksum or
/// not (its main.c, `armed_timeout_count`). Measured on the stand, frames at
/// 1,000 a second from the line going high: the first reply came after 416
/// to 434 frames in ten armings out of ten, about 0.42 s. An ESC with no
/// reply by its own arming, a second in, has armed without telling the
/// signals apart; from then on it checks every bidirectional frame against
/// the plain checksum, never passes one and answers nothing, while each
/// frame still clears its signal timeout, so it stays so as long as frames
/// come. Hence 1 s: more than twice the usual first reply, and the moment
/// after which no first reply comes.
///
/// **Why it happens is not known.** Firmware 0.7.1 met it in four armings of
/// fourteen, and 0.7.2 in three of its first; earlier images never did, in
/// two weeks of runs. A traced image showed the board's side whole in the
/// failures as in the passes -- frames at 1,000 a second, the pacing exact,
/// the line released and the receiver armed after every frame -- and the ESC
/// deaf even through 2 s of frames with no pause in them. So the board ends
/// the state rather than avoiding it.
///
/// **The pause, 3 s, ends it.** Only 0.5 s without a frame restarts an armed
/// AM32, followed by its 0.6 s start-up tune (its main.c, `signaltimeout`;
/// the tune is heard in the status lines' sound during the pause); a Retry
/// 2.8 s after such a stop armed at once. 3 s is past that (1.1 s), past an
/// unarmed AM32's restart, 2 s without a frame and the tune (2.6 s;
/// doc/bringup.md, "The ESC's settings"), and past the 20 ms of a low line
/// that AM32's bootloader needs to let go, the other state frames alone
/// never end, which it enters when it starts with its signal line high (its
/// bootloader's checkForSignal and serialreadChar).
const ARMING_DEAF_US: i64 = 1_000_000;
const ARMING_PAUSE_US: i64 = 3_000_000;
/// Five tries: on firmware 0.7.2's stand, eighteen armings out of eighteen
/// armed, three of them after a deaf first try, one of those deaf on its
/// second try too and arming on its third; a try costs 4 s only when the ESC
/// is deaf, so two more leave room at no cost to an ESC that answers.
const ARMING_TRIES: u32 = 5;

/// The main loop renews the line's lease by this much on each pass.
const LEASE_MS: u32 = 250;

/// A reply's speed counts for this long; older, the speed is unknown. `sensor`
/// shows the ESC's speed by the same rule (console.rs).
pub const FRESH_REPLY_MS: u32 = 100;

/// An INA226 result this old no longer says the supply is there.
const FRESH_RESULT_US: i64 = 300_000;

/// How long ago `then_ms` was, never negative: a stamp another thread took
/// just after this one read the clock is "now", not 49 days ago.
pub fn age_ms(now_ms: u32, then_ms: u32) -> u32 {
    (now_ms.wrapping_sub(then_ms) as i32).max(0) as u32
}

/// The states.
#[derive(Clone, Copy, PartialEq)]
pub enum State {
    Idle,
    Arming { since_us: i64 },
    Armed,
    Run,
    Stopped { at_us: i64, electrical_rpm_at_stop: u32 },
}

impl State {
    /// Its name in the lines.
    pub fn name(&self) -> &'static str {
        match self {
            State::Idle => "idle",
            State::Arming { .. } => "arming",
            State::Armed => "armed",
            State::Run => "run",
            State::Stopped { .. } => "stopped",
        }
    }

    /// **The state in the experiment crate's words**, for the telemetry record and the step
    /// machine: the same five, without the moments some of them carry.
    pub fn experiment_state(&self) -> MotorState {
        match self {
            State::Idle => MotorState::Idle,
            State::Arming { .. } => MotorState::Arming,
            State::Armed => MotorState::Armed,
            State::Run => MotorState::Run,
            State::Stopped { .. } => MotorState::Stopped,
        }
    }
}

/// What turns the motor: `throttle`'s open loop, or the speed loop.
#[derive(Clone, Copy, PartialEq)]
pub enum Control {
    Manual,
    Speed,
}

/// **Who armed the ESC**, and so what may drive it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ArmedBy {
    /// Nobody: the ESC is disarmed, or its arming failed.
    Nobody,
    /// The USB console's `arm`: manual control, `speed` and `throttle`.
    Console,
    /// **An experiment's dry run: zero throttle only.** Kept through a stop
    /// and an arming again, until `disarm`: while it holds, no speed and no
    /// manual throttle above zero is taken, and the throttle sent is 0.
    DryRun,
    /// An experiment that turns the motor: armed only while the sequencer's
    /// `REAL_RUNS` is on ([`RunControl::arm_turning`]).
    Experiment,
}

/// **Whose silence stops the motor** (protocol.md, "Limits", the `heartbeat`
/// row): under manual control the USB console's; in an experiment the last
/// live client's, which console.rs judges.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Heartbeat {
    /// Manual control: when the USB console last sent a line. Armed, the
    /// motor stops after `heartbeat_usb_ms` without one.
    Console { last_line_us: i64 },
    /// An experiment: `lost` holds the stop's value -- the ms since the last
    /// client's last sign of life, 0 when its connection closed -- in the pass
    /// the last live client was lost; `None` in every other pass. The USB
    /// console's silence alone stops nothing then: a run started from a page
    /// needs no console.
    Experiment { lost: Option<i64> },
}

/// **A voltage at rest being held** ([`Motor::rest_mv`]): the second's mean
/// that began it, since when, and whether it has held -- a second within 2 %
/// of that mean. `Copy`: three plain values, replaced whole.
#[derive(Clone, Copy)]
struct RestCandidate {
    began_mv: f32,
    since_us: i64,
    held: bool,
}

/// What a pass of the main loop gives the motor to act on.
pub struct Inputs {
    pub now_us: i64,
    /// The latest INA226 result, and how many there have been.
    pub ina226: Option<Ina226Result>,
    pub ina226_count: u32,
    /// The supply's voltage averaged over a second, in mV.
    pub supply_mv: Option<f32>,
    /// Whose silence stops the motor, and in an experiment whether the last
    /// live client was lost in this pass.
    pub heartbeat: Heartbeat,
    /// The newest cell result's count and its thrust in g, for the force
    /// stop; `None` before a zero and a calibration, or without a cell.
    pub thrust: Option<(u32, f32)>,
    /// The propeller's weight as the cell last weighed it, in g, 0 before
    /// it has or below zero: the force stop counts it when a propeller
    /// pushes (the experiment crate's `turning::net_load_g`).
    pub propeller_g: f32,
    /// **The vibration ceiling's newest level and its count** (tower.rs's
    /// `ceiling_window`): the highest axis's RMS less its mean over the last
    /// 0.5 s; `None` without the sensor, or before ten blocks have run.
    pub vibration: Option<(u32, WindowLevel)>,
}

/// The motor's state and the timers its rules keep.
pub struct Motor {
    pub state: State,
    pub control: Control,
    /// The throttle in DShot steps, 0-1999. **Private**: it changes only
    /// through `set_throttle`, which holds it at 0 in a dry run; read it with
    /// [`Motor::throttle`].
    throttle: u16,
    /// The speed loop's target, in RPM.
    pub target_rpm: f32,
    /// **The speed loop**: its ramped set point, its integral, and the spin-up
    /// from rest while there is one (crates/experiment's speed_loop.rs). Off
    /// from every arming, stop, `throttle` and `speed rpm=0`.
    speed_loop: SpeedLoop,
    /// **The supply's voltage held at rest**, in mV: at zero throttle, the
    /// second's mean once the means have stayed within 2 % of the one that
    /// began them for a second, kept while they stay so. `None` before the
    /// first, from a mean under 4 V -- the supply gone -- until one holds
    /// again, and once the INA226 has been silent a second at rest. Start's
    /// steady voltage, the check, the charger's current at an arming and the
    /// `above_9v` alarm read it.
    pub rest_mv: Option<f32>,
    /// **Its label**: the setting the voltage held at rest is within 10 % of,
    /// in volts, `None` near none or with none held -- for the status line,
    /// `get` and the screen. No rule reads it.
    pub supply_setting_v: Option<u32>,
    /// After any stop but a client's or a link's: `arm` refused until a
    /// Retry confirms the inspection, or a restart.
    inspection_needed: bool,
    /// **Who armed the ESC** ([`ArmedBy`]): private, so that only this
    /// module's arming and disarming change it.
    armed_by: ArmedBy,
    /// **Every stop since boot, counted, and the latest**, an idle one
    /// included, so that an experiment sees each stop whatever pass it came
    /// in and tells its own from the others (the crate's `MotorSeen`).
    stops: u32,
    last_stop: Option<Stop>,
    /// **Every arming that failed after it began** (no steady reply in time),
    /// counted, with its code and words, for an experiment's arming.
    arming_failures: u32,
    last_arming_failure: Option<(&'static str, String)>,
    /// The speed cap as it was before an experiment set its own at arming:
    /// put back when that experiment disarms ([`RunControl::disarm`]).
    speed_cap_before: Option<u32>,
    /// An `arm` waits for its answer until arming ends.
    arm_waiting: bool,
    /// The throttle held at the ceiling by the loop: the `throttle_limited` flag.
    pub throttle_limited: bool,
    /// The esc_runaway rule: frames stopped, the line held low.
    runaway: bool,
    /// Arming's retries: good replies counted when the frames began, until
    /// when the line is held low between tries, and how many tries so far.
    good_at_frames: u32,
    arming_pause_until_us: Option<i64>,
    arming_tries: u32,
    runaway_checked: bool,
    /// When the throttle last rose from zero, and how many turning replies
    /// there had been then: no_rotation looks for one more since.
    throttle_rose_ms: Option<u32>,
    turning_at_rise: u32,
    /// **The voltage at rest being held**; `None` under load, while the
    /// INA226 is silent and from the supply's going, so that a voltage starts
    /// its second afresh.
    rest_candidate: Option<RestCandidate>,
    /// **The voltage last held at rest, for the `supply` warning**: kept
    /// through the INA226's silence, so that a voltage held after it is
    /// compared with the one before; `None` before the first and from the
    /// supply's going, whose next voltage is never warned of.
    last_held_mv: Option<f32>,
    /// When the INA226's silence at rest began, and whether it was said.
    silent_since_us: Option<i64>,
    silence_said: bool,
    /// **The supply's voltage at rest when the ESC was last armed**, which
    /// the lower stop is worked from at each result's current; `None` before
    /// the first arming.
    armed_rest_mv: Option<f32>,
    current_high_since_us: Option<i64>,
    power_high_since_us: Option<i64>,
    overspeed_since_us: Option<i64>,
    last_ina226_count: u32,
    last_ina226_us: i64,
    last_pass_us: i64,
    /// The cell result last judged by the force stop, and how many in a row
    /// were over its load.
    last_cell_count: u32,
    force_over: u32,
    /// **The vibration ceiling's side here**: the experiment's own ceiling,
    /// its setup's `vibration_limit_g`, from its arming to the next
    /// disarming, and the window last judged (the crate's
    /// `vibration::Ceiling`, where its decisions are tested).
    ceiling: Ceiling,
    /// **The spin direction this arming sends**, and whether its command is
    /// out: arming ends only once it is (`pass`).
    direction: Direction,
    direction_sent: bool,
}

impl Motor {
    pub fn new() -> Motor {
        Motor {
            state: State::Idle,
            control: Control::Manual,
            throttle: 0,
            target_rpm: 0.0,
            speed_loop: SpeedLoop::off(),
            rest_mv: None,
            supply_setting_v: None,
            inspection_needed: false,
            armed_by: ArmedBy::Nobody,
            stops: 0,
            last_stop: None,
            arming_failures: 0,
            last_arming_failure: None,
            speed_cap_before: None,
            arm_waiting: false,
            throttle_limited: false,
            runaway: false,
            good_at_frames: 0,
            arming_pause_until_us: None,
            arming_tries: 0,
            runaway_checked: false,
            throttle_rose_ms: None,
            turning_at_rise: 0,
            rest_candidate: None,
            last_held_mv: None,
            silent_since_us: None,
            silence_said: false,
            armed_rest_mv: None,
            current_high_since_us: None,
            power_high_since_us: None,
            overspeed_since_us: None,
            last_ina226_count: 0,
            last_ina226_us: 0,
            last_pass_us: 0,
            last_cell_count: 0,
            force_over: 0,
            ceiling: Ceiling::new(),
            direction: Direction::Normal,
            direction_sent: false,
        }
    }

    /// Whether the ESC is armed in the protocol's sense: frames go to it.
    pub fn armed(&self) -> bool {
        !matches!(self.state, State::Idle)
    }

    /// The throttle now, in DShot steps: 0 whenever a dry run armed the ESC.
    pub fn throttle(&self) -> u16 {
        self.throttle
    }

    /// Whether `arm` waits for a Retry's confirmed inspection, or a restart.
    pub fn inspection_needed(&self) -> bool {
        self.inspection_needed
    }

    /// The motor's speed from the latest good reply that carried one, in RPM,
    /// with the pole pairs known, while good replies keep coming: a reply
    /// with no speed (drivers/dshot_reply.rs) keeps the line fresh and leaves
    /// the speed before it, 0 at a run's start.
    pub fn rpm(parameters: &Parameters) -> Option<f32> {
        let pairs = parameters.pole_pairs?;
        // The stamp first, then the clock: the age is never negative.
        let last_good = LINE.last_good_ms.load(Ordering::Acquire);
        if LINE.good_replies.load(Ordering::Relaxed) == 0 || age_ms(machine::uptime_ms(), last_good) > FRESH_REPLY_MS {
            return None;
        }
        Some(LINE.electrical_rpm.load(Ordering::Relaxed) as f32 / pairs as f32)
    }

    /// Forget every rule's running start: a timer left from before must not
    /// fire on the first pass after a stop or an arm.
    fn clear_holds(&mut self) {
        self.current_high_since_us = None;
        self.power_high_since_us = None;
        self.overspeed_since_us = None;
        self.force_over = 0;
    }

    /// `arm [direction=normal|reversed]`, the USB console's: refused, or
    /// started; its answer comes to the console when arming ends.
    pub fn arm(&mut self, parameters: &mut Parameters, inputs: &Inputs, direction: Direction) -> Result<(), (&'static str, String)> {
        self.arm_as(parameters, inputs, ArmedBy::Console, true, direction)
    }

    /// **An arming, by `by`**: the console's, a dry run's or an experiment's.
    /// `answer` sends the late `ok arm` or `error arm` to the USB console when
    /// arming ends, as the `arm` command's; an experiment's arming is no
    /// command, and is told through its count of failures instead.
    ///
    /// **A dry run's mark is kept**: arming again from `stopped` after a dry
    /// run's stop stays zero throttle only, whoever asks, until a `disarm`
    /// puts the ESC back to idle. A stop never ends a dry run's guarantee.
    ///
    /// No arming here waives `not_calibrated`, which `arm` does not refuse
    /// yet (the cell's milestone brings it); once it does, the dry run's
    /// arming is its one waiver (protocol.md, "The dry run").
    fn arm_as(&mut self, parameters: &mut Parameters, inputs: &Inputs, by: ArmedBy, answer: bool, direction: Direction) -> Result<(), (&'static str, String)> {
        if self.inspection_needed {
            return Err(("inspection_needed", "a limit stopped the motor: unplug the charger and inspect the propeller".to_string()));
        }
        if matches!(self.state, State::Arming { .. } | State::Armed | State::Run) {
            return Err(("armed", "already armed".to_string()));
        }
        // From `stopped` after a dry run's stop, the mark stays; from idle,
        // the arming's own. A `match` on the pair names each case.
        let by = match (self.state, self.armed_by) {
            (State::Stopped { .. }, ArmedBy::DryRun) => ArmedBy::DryRun,
            _ => by,
        };
        let Some(supply_mv) = inputs.supply_mv else {
            return Err(("supply", "no INA226 reading: the supply is unknown".to_string()));
        };
        // **Any voltage the stand takes arms**, near a setting or not: only no
        // supply, under 4 V, or one above the stand's 21 V is refused.
        if let Some(why) = supply::arming_refusal(supply_mv) {
            return Err(("supply", why));
        }
        // **Only a settled supply arms**: the second's mean may still hold a
        // load that just ended or a charger just plugged in, and limits taken
        // from it would stop the motor at the next reading. The newest result
        // must agree with the mean within 2 % (crates/experiment's
        // `settling_refusal`). `match &...` borrows the result where it lies,
        // as `inputs` is only borrowed here.
        let newest_mv = match &inputs.ina226 {
            Some(result) => Some(result.bus_mv()),
            None => None,
        };
        if let Some(why) = supply::settling_refusal(supply_mv, newest_mv) {
            return Err(("supply", why));
        }
        // **The limits from the voltage at rest now**, the second's mean
        // (protocol.md, "The supply"): kept for the lower stop, which `limits`
        // and the frames judge at each result's own current; `supply_max_mv`
        // and `supply_min_mv`, the floor at no current, for `get` and the
        // pages, `supply_max_mv` judged as it is.
        self.armed_rest_mv = Some(supply_mv);
        parameters.current_max_ma = parameters.charger_current_ma.saturating_sub(200);
        parameters.supply_max_mv = supply::high_limit_mv(supply_mv);
        parameters.supply_min_mv = supply::low_limit_mv(supply_mv);
        let volts = supply_mv / 1000.0;
        parameters.feed_forward = 1999.0 / (parameters.kv * volts);
        parameters.throttle_max = ceiling(parameters, volts);

        LINE.rate.store(parameters.dshot_rate, Ordering::Relaxed);
        LINE.frames_per_s.store(parameters.dshot_frames_per_s, Ordering::Relaxed);
        // The mark first, so that the throttle below, and every one after it,
        // is held to what the arming allows.
        self.armed_by = by;
        self.set_throttle(0);
        self.control = Control::Manual;
        self.target_rpm = 0.0;
        self.speed_loop = SpeedLoop::off();
        self.runaway = false;
        self.clear_holds();
        // The last session's speed is not this one's.
        LINE.electrical_rpm.store(0, Ordering::Relaxed);
        self.good_at_frames = LINE.good_replies.load(Ordering::Relaxed);
        self.arming_pause_until_us = None;
        self.arming_tries = 1;
        self.direction = direction;
        self.direction_sent = false;
        self.state = State::Arming { since_us: inputs.now_us };
        self.arm_waiting = answer;
        Ok(())
    }

    /// `disarm`: no more frames; the ESC's own failsafe stops a turning motor.
    /// The one way out of a dry run's zero-only arming.
    pub fn disarm(&mut self) {
        if self.arm_waiting {
            self.arm_waiting = false;
            arm_reply(|| lines::error("arm", "stopped", "disarmed while arming"));
        }
        self.set_throttle(0);
        self.control = Control::Manual;
        self.speed_loop = SpeedLoop::off();
        self.arming_pause_until_us = None;
        self.state = State::Idle;
        // An experiment's ceiling ends with its arming: the parameter's again.
        self.ceiling.experiment_limit_g = None;
        // Idle, no frames: nobody's arming any more. Last, after the throttle
        // above was set under the old mark.
        self.armed_by = ArmedBy::Nobody;
    }

    /// **Whether a dry run holds the ESC at zero throttle**: every target and
    /// throttle above zero is refused, from any caller, while it does.
    fn zero_only(&self) -> bool {
        self.armed_by == ArmedBy::DryRun
    }

    /// `throttle value=<n>`: the open loop, the speed loop off until the next `speed`.
    pub fn manual(&mut self, value: u16, parameters: &Parameters) -> Result<(), (&'static str, String)> {
        match self.state {
            State::Armed | State::Run => {}
            State::Stopped { .. } => return Err(("stopped", "stopped: arm again first".to_string())),
            _ => return Err(("not_armed", "arm first".to_string())),
        }
        // A dry run's ESC takes zero throttle and nothing else (the module's
        // comment): 0 is allowed, as it changes nothing.
        if self.zero_only() && value > 0 {
            return Err(("zero_only", "a dry run armed the ESC at zero throttle only: nothing above 0 until it is disarmed".to_string()));
        }
        if value as u32 > parameters.throttle_manual_max {
            return Err(("bad_argument", format!("{value} is above throttle_manual_max, {}", parameters.throttle_manual_max)));
        }
        self.control = Control::Manual;
        self.target_rpm = 0.0;
        self.speed_loop = SpeedLoop::off();
        self.set_throttle(value);
        self.state = match value {
            0 => State::Armed,
            _ => State::Run,
        };
        Ok(())
    }

    /// `speed rpm=<target>`: the speed loop's target, through the ramps; from
    /// the open loop, with the motor at rest or below `lowest_steady_rpm`,
    /// config.json's `motor.lowest_steady_rpm`, after a spin-up (the module's
    /// comment). A target above zero is refused while config.json holds no
    /// lowest steady speed, which the spin-up aims at.
    pub fn speed(&mut self, target: f32, parameters: &Parameters, lowest_steady_rpm: Option<f32>) -> Result<(), (&'static str, String)> {
        if !target.is_finite() {
            return Err(("bad_argument", "the target is not a number".to_string()));
        }
        // A dry run's ESC turns nothing, whoever asks (the module's comment).
        if self.zero_only() && target > 0.0 {
            return Err(("zero_only", "a dry run armed the ESC at zero throttle only: no speed above 0 until it is disarmed".to_string()));
        }
        let Some(pole_pairs) = parameters.pole_pairs else {
            return Err(("no_pole_pairs", "set pole_pairs first (bringup.md, The pole count)".to_string()));
        };
        if parameters.speed_cap_rpm == 0 {
            return Err(("no_speed_cap", "set speed_cap_rpm first".to_string()));
        }
        if target > parameters.speed_cap_rpm as f32 {
            return Err(("above_speed_cap", format!("{target:.0} is above speed_cap_rpm, {}", parameters.speed_cap_rpm)));
        }
        match self.state {
            State::Armed | State::Run => {}
            State::Stopped { .. } => return Err(("stopped", "stopped: arm again first".to_string())),
            _ => return Err(("not_armed", "arm first".to_string())),
        }
        if target <= 0.0 {
            // Zero at once: the motor coasts, still armed.
            self.target_rpm = 0.0;
            self.speed_loop = SpeedLoop::off();
            self.control = Control::Manual;
            self.set_throttle(0);
            self.state = State::Armed;
            return Ok(());
        }
        let Some(lowest_steady_rpm) = lowest_steady_rpm else {
            return Err(("no_lowest_steady", "set config.json's motor.lowest_steady_rpm first (bringup.md, The pole count)".to_string()));
        };
        if self.control != Control::Speed {
            // From the open loop -- after arming, `speed rpm=0` or `throttle`:
            // the loop at the motor's speed, or a spin-up first, as the crate's
            // rule decides from the latest fresh reply. The throttle the open
            // loop left goes with it: above zero, after `throttle`, the
            // spin-up begins at zero throttle, so that its first attempt rises
            // from zero as the others do. Under speed control already, a new
            // target changes the target alone, a spin-up under way included.
            self.speed_loop = SpeedLoop::from_open_loop(Motor::rpm(parameters), self.throttle, target, lowest_steady_rpm, pole_pairs, parameters.speed_cap_rpm);
        }
        self.control = Control::Speed;
        self.target_rpm = target;
        self.state = State::Run;
        Ok(())
    }

    /// A stop: the throttle to zero at once, the motor coasting (protocol.md,
    /// "A stop"). Prints the `stop` line.
    ///
    /// **The throttle goes to zero before the line is printed**, so a console
    /// that is slow to take the line cannot delay the stop. A stop while
    /// already stopped changes nothing but the inspection it may ask for: the
    /// coast check keeps counting from the first stop, so repeating a stop
    /// can never put off the esc_runaway rule.
    ///
    /// **Every stop is counted**, an idle one too, with the latest kept: an
    /// experiment waits at a stop that comes in any of its steps, its silence
    /// included, and tells the stops it ordered from the others by them.
    ///
    /// The reason is the experiment crate's `StopReason`, the same words the
    /// `stop` line prints and an experiment's config.json keeps, so that no
    /// stop can carry a word the experiment does not know.
    pub fn stop(&mut self, reason: StopReason, value: &str, now_us: i64) {
        self.set_throttle(0);
        self.control = Control::Manual;
        self.target_rpm = 0.0;
        self.speed_loop = SpeedLoop::off();
        self.throttle_limited = false;
        self.clear_holds();
        self.arming_pause_until_us = None;
        // Every stop but a client's own or a lost link's asks for the
        // propeller's inspection (protocol.md, "After a stop or a reset"): the
        // crate's rule, so that the motor and the experiment agree.
        if reason.needs_inspection() {
            self.inspection_needed = true;
        }
        match self.state {
            State::Idle | State::Stopped { .. } => {}
            _ => {
                self.state = State::Stopped {
                    at_us: now_us,
                    electrical_rpm_at_stop: LINE.electrical_rpm.load(Ordering::Relaxed),
                };
                self.runaway_checked = false;
            }
        }
        // `wrapping_add`: the count wraps after four billion stops rather than
        // panic; the experiment compares counts for change, not size.
        self.stops = self.stops.wrapping_add(1);
        self.last_stop = Some(Stop { time_us: now_us, reason, value: value.to_string() });
        lines::say!("stop time_us={now_us} reason={} value={value}", reason.word());
        if self.arm_waiting {
            self.arm_waiting = false;
            arm_reply(|| lines::error("arm", "stopped", &format!("stopped by {}", reason.word())));
        }
    }

    /// **The one writer of the line's throttle** (`LINE.throttle`, which the
    /// DShot thread sends). In a dry run it sends 0 whatever it is asked: the
    /// last of the dry run's guards, below every check that refuses a target.
    fn set_throttle(&mut self, value: u16) {
        let value = match self.zero_only() {
            true => 0,
            false => value,
        };
        if self.throttle == 0 && value > 0 {
            self.throttle_rose_ms = Some(machine::uptime_ms());
            self.turning_at_rise = LINE.turning_replies.load(Ordering::Acquire);
        }
        if value == 0 {
            self.throttle_rose_ms = None;
        }
        self.throttle = value;
        LINE.throttle.store(value, Ordering::Relaxed);
    }

    /// One pass: arming's end, the limits, the speed loop, and the line's
    /// orders. Prints any `stop`, `warning` and deferred `arm` answer.
    pub fn pass(&mut self, parameters: &mut Parameters, inputs: &Inputs) {
        let now = inputs.now_us;
        let now_ms = machine::uptime_ms();
        let elapsed_s = match self.last_pass_us {
            0 => 0.0,
            last => ((now - last) as f32 / 1.0e6).clamp(0.0, 0.05),
        };
        self.last_pass_us = now;

        // A new INA226 result: the ceiling follows its voltage.
        let new_result = inputs.ina226_count != self.last_ina226_count;
        if new_result {
            self.last_ina226_count = inputs.ina226_count;
            self.last_ina226_us = now;
            if let Some(result) = inputs.ina226 {
                if self.armed() {
                    parameters.throttle_max = ceiling(parameters, result.bus_mv() / 1000.0);
                }
            }
        }
        // The supply's voltage, held at rest; a move said once (protocol.md's
        // `supply` warning).
        self.hold_rest(inputs, now);

        // Arming ends after arm_ms of zero throttle, once the ESC answers
        // steadily: AM32 arms about a second into the frames and is silent
        // while it plays its tune, so a steady run after arm_ms means it has.
        // An ESC deaf to the first second of frames (ARMING_DEAF_US): the line
        // low 3 s, long enough for AM32 to restart, then the frames again,
        // arm_ms counted afresh.
        if let State::Arming { since_us } = self.state {
            match self.arming_pause_until_us {
                Some(until) if now >= until => {
                    self.arming_pause_until_us = None;
                    self.good_at_frames = LINE.good_replies.load(Ordering::Relaxed);
                    self.state = State::Arming { since_us: now };
                }
                Some(_) => {}
                None => {
                    let deaf = LINE.good_replies.load(Ordering::Relaxed) == self.good_at_frames;
                    if deaf && now - since_us >= ARMING_DEAF_US && self.arming_tries < ARMING_TRIES {
                        self.arming_tries += 1;
                        self.arming_pause_until_us = Some(now + ARMING_PAUSE_US);
                        lines::warning(
                            "esc_silent",
                            &format!(
                                "no reply {} s into arming: the line held low {} s, then try {} of {ARMING_TRIES}",
                                ARMING_DEAF_US / 1_000_000,
                                ARMING_PAUSE_US / 1_000_000,
                                self.arming_tries
                            ),
                        );
                    }
                }
            }
        }
        if let State::Arming { since_us } = self.state {
            let waited = now - since_us;
            let steady = LINE.in_a_row.load(Ordering::Relaxed) >= STEADY_REPLIES;
            if waited >= parameters.arm_ms as i64 * 1000 && steady {
                // **The spin direction first**, the throttle still zero:
                // AM32 takes a direction command only armed and still, once
                // it has come in six frames running, and keeps it until it
                // loses power, so every arming sends one. Armed only once its
                // frames are out, so that no throttle can overtake it.
                if !self.direction_sent {
                    let command = match self.direction {
                        Direction::Normal => dshot::SPIN_DIRECTION_NORMAL,
                        Direction::Reversed => dshot::SPIN_DIRECTION_REVERSED,
                    };
                    dshot::send_command(command, dshot::COMMAND_FRAMES);
                    self.direction_sent = true;
                } else if !dshot::command_pending() {
                    self.state = State::Armed;
                    // The `arm` command's answer; an experiment's arming
                    // asked none, and sees the state.
                    if self.arm_waiting {
                        self.arm_waiting = false;
                        let direction = self.direction.word();
                        arm_reply(|| lines::ok("arm", &format!("direction={direction}")));
                    }
                }
            } else if self.arming_pause_until_us.is_none() && waited >= parameters.arm_ms as i64 * 1000 + ARMING_GRACE_US {
                // Never while the line is held low between tries: `since_us`
                // is still the last try's start then, and the pause, 3 s,
                // outlasts the grace, so the arming would be given up
                // before the try that the pause is there for. Each try's
                // own count starts when its frames do.
                self.state = State::Idle;
                self.armed_by = ArmedBy::Nobody;
                let text = match LINE.good_replies.load(Ordering::Relaxed) {
                    0 => "no reply from the ESC: the DShot lead, then the pull-up of pinmap.md",
                    _ => "the ESC's replies never ran steady: the DShot lead, then the pull-up of pinmap.md",
                };
                // Counted for an experiment's arming, which asked no command;
                // answered to the console for its own `arm`.
                self.arming_failures = self.arming_failures.wrapping_add(1);
                self.last_arming_failure = Some(("esc_silent", text.to_string()));
                if self.arm_waiting {
                    self.arm_waiting = false;
                    arm_reply(|| lines::error("arm", "esc_silent", text));
                }
            }
        }

        // **In an experiment, the last live client lost** (protocol.md,
        // "Limits"): a stop in any state but `stopped`, idle included, so that
        // a run in its silence, the ESC never armed, waits all the same.
        // Stopped already, nothing more is stopped.
        if let Heartbeat::Experiment { lost: Some(value_ms) } = inputs.heartbeat {
            if !matches!(self.state, State::Stopped { .. }) {
                self.stop(StopReason::Heartbeat, &value_ms.to_string(), now);
            }
        }

        self.limits(parameters, inputs, now, now_ms);

        // The speed loop, its spin-up from rest first while there is one. Run
        // after the limits, so that a stop in this pass leaves the throttle
        // at zero: a stop sets the control to manual.
        if self.control == Control::Speed && self.state == State::Run {
            self.speed_loop_pass(parameters, now, elapsed_s);
        }

        // After a stop: the coast checked once, 0.5 s on.
        if let State::Stopped { at_us, electrical_rpm_at_stop } = self.state {
            if !self.runaway_checked && now - at_us >= 500_000 {
                self.runaway_checked = true;
                let electrical_rpm = LINE.electrical_rpm.load(Ordering::Relaxed);
                if electrical_rpm_at_stop > 0 && electrical_rpm as f32 > 0.9 * electrical_rpm_at_stop as f32 {
                    self.runaway = true;
                    lines::warning("esc_runaway", "no slowing 0.5 s after a stop: the frames stopped; unplug the charger");
                }
            }
        }

        // The line's orders: frames while armed, unless the supply is below its
        // floor at the result's own current (the ESC unpowered, or a switch
        // turned down) or a runaway stopped them.
        //
        // Without a fresh INA226 result nothing says the ESC still has its
        // supply: frames stop, except after a stop until its coast is checked,
        // which reads the ESC's replies.
        //
        // Fresh by the same stamp the ina226_silent rule reads (the pass that
        // first saw the result), so that rule always stops the motor before
        // this drops the line: the stop must record the speed the coast check
        // compares with, and a dropped line would zero it first.
        let fresh = inputs.ina226.filter(|_| now - self.last_ina226_us <= FRESH_RESULT_US);
        let supply_up = match (fresh, self.state) {
            (Some(result), _) => result.bus_mv() >= self.floor_mv(result.current_ma(parameters.shunt_milliohm)),
            (None, State::Stopped { .. }) => !self.runaway_checked,
            (None, _) => false,
        };
        let pausing = self.arming_pause_until_us.is_some();
        let sending = self.armed() && supply_up && !self.runaway && !pausing;
        LINE.sending.store(sending, Ordering::Release);
        // Replies count from the end of arming on (dshot::Shared::counting).
        let counting = sending && !matches!(self.state, State::Arming { .. });
        LINE.counting.store(counting, Ordering::Relaxed);
        LINE.lease_until_ms.store(now_ms.wrapping_add(LEASE_MS), Ordering::Relaxed);
    }

    /// **The voltage at rest, held** (protocol.md, "The supply"): at zero
    /// throttle, the second's mean at 4 V or above begins a candidate, which
    /// holds once the means have stayed within 2 % of it for a second (the
    /// crate's `supply::STEADY_PERCENT` and `HOLD_US`): the mean then is the
    /// voltage held, kept while the means stay in that band -- so a few
    /// millivolts of noise neither change it nor redraw the screen -- and a
    /// mean outside it begins a candidate of its own. A mean under 4 V is the
    /// supply gone, at once, with no hold. Under load the voltage sags:
    /// nothing is taken while the throttle is up.
    ///
    /// **The `supply` warning** is said once when a newly held voltage has
    /// moved more than 10 % from the one held before it -- never for the
    /// first after boot or after the supply was gone, so that a board started
    /// on USB alone, the charger out, says nothing -- and once when the INA226
    /// has been silent a second at rest.
    fn hold_rest(&mut self, inputs: &Inputs, now: i64) {
        // Under load the voltage sags: a voltage holds only at rest.
        if self.throttle != 0 {
            self.rest_candidate = None;
            self.silent_since_us = None;
            return;
        }
        let mean_mv = match inputs.supply_mv {
            Some(mean_mv) => mean_mv,
            None => {
                self.silent_at_rest(now);
                return;
            }
        };
        // A reading again: a silence, if there was one, is over.
        self.silent_since_us = None;
        self.silence_said = false;
        // Gone at once: the charger out, or its voltage dying away. The next
        // voltage held comes from nothing, and is said nothing of.
        if mean_mv < supply::PRESENT_MV {
            self.rest_candidate = None;
            self.last_held_mv = None;
            self.set_rest(None);
            return;
        }
        // A `match` with a guard after `if`: the first arm is taken only while
        // the mean stays within 2 % of the one that began the candidate.
        match self.rest_candidate {
            Some(candidate) if supply::within_steady(candidate.began_mv, mean_mv) => {
                if !candidate.held && now - candidate.since_us >= supply::HOLD_US {
                    // *Struct update syntax*: `..candidate` copies the fields
                    // not named.
                    self.rest_candidate = Some(RestCandidate { held: true, ..candidate });
                    self.held_at_rest(mean_mv);
                }
            }
            // The first mean, or one outside the band: a candidate of its own.
            _ => self.rest_candidate = Some(RestCandidate { began_mv: mean_mv, since_us: now, held: false }),
        }
    }

    /// **A voltage newly held at rest in this pass**: said when it has moved
    /// more than 10 % from the one held before it, then kept, with its label.
    fn held_at_rest(&mut self, mean_mv: f32) {
        if let Some(before_mv) = self.last_held_mv {
            if supply::moved(before_mv, mean_mv) {
                lines::warning("supply", &supply::rest_moved_words(before_mv, mean_mv));
            }
        }
        self.last_held_mv = Some(mean_mv);
        self.set_rest(Some(mean_mv));
    }

    /// **The voltage held at rest and its label, set together**, so that the
    /// label never describes another voltage.
    fn set_rest(&mut self, rest_mv: Option<f32>) {
        self.rest_mv = rest_mv;
        self.supply_setting_v = match rest_mv {
            Some(rest_mv) => matching_setting(rest_mv),
            None => None,
        };
    }

    /// **The INA226 silent at rest**: no voltage holds across the gap; once
    /// the silence has lasted a second the supply is unknown, nothing held,
    /// and it is said, once a silence.
    fn silent_at_rest(&mut self, now: i64) {
        self.rest_candidate = None;
        let since_us = match self.silent_since_us {
            Some(since_us) => since_us,
            None => {
                self.silent_since_us = Some(now);
                now
            }
        };
        if now - since_us >= supply::HOLD_US && !self.silence_said {
            self.silence_said = true;
            self.set_rest(None);
            lines::warning("supply", "the supply is not read: the INA226 is silent");
        }
    }

    /// **The lower stop at a current** (the crate's `supply::floor_mv`): the
    /// voltage at rest when the ESC was last armed, less 0.54 Ω × the current
    /// and 0.5 V. Before the first arming no frames go and no limit is judged,
    /// and the floor is 0.
    fn floor_mv(&self, current_ma: f32) -> f32 {
        match self.armed_rest_mv {
            Some(rest_mv) => supply::floor_mv(rest_mv, current_ma),
            None => 0.0,
        }
    }

    /// The limits, each a stop.
    ///
    /// **Only while arming, armed or running.** Once stopped the throttle is
    /// already zero and no rule can do more; the coast check is the one
    /// escalation, and a rule firing again would only repeat the stop.
    fn limits(&mut self, parameters: &Parameters, inputs: &Inputs, now: i64, now_ms: u32) {
        if !matches!(self.state, State::Arming { .. } | State::Armed | State::Run) {
            return;
        }
        let running = self.throttle > 0;

        // Under manual control, the console's silence. In an experiment the
        // clients' liveness rules instead, judged in `pass`.
        if let Heartbeat::Console { last_line_us } = inputs.heartbeat {
            let silent_ms = (now - last_line_us) / 1000;
            if silent_ms > parameters.heartbeat_usb_ms as i64 {
                self.stop(StopReason::Heartbeat, &silent_ms.to_string(), now);
                return;
            }
        }
        // No INA226 result for 300 ms: every power limit is blind.
        let since_result_ms = (now - self.last_ina226_us) / 1000;
        if since_result_ms > 300 {
            self.stop(StopReason::Ina226Silent, &since_result_ms.to_string(), now);
            return;
        }
        if let Some(result) = inputs.ina226 {
            let voltage_mv = result.bus_mv();
            // The current first: the lower stop is judged at the result's own.
            let current_ma = result.current_ma(parameters.shunt_milliohm);
            if voltage_mv > parameters.supply_max_mv as f32 {
                self.stop(StopReason::SupplyHigh, &format!("{voltage_mv:.0}"), now);
                return;
            }
            // While the throttle is up, under the voltage at rest at arming
            // less 0.5 V and 0.54 Ω × this current: the supply fell more than
            // the leads and the charger's droop explain -- a switch turned
            // down, at any load.
            if running && voltage_mv < self.floor_mv(current_ma) {
                self.stop(StopReason::SupplyLow, &format!("{voltage_mv:.0}"), now);
                return;
            }
            match held(&mut self.current_high_since_us, current_ma > parameters.current_max_ma as f32, now, 200_000) {
                true => {
                    self.stop(StopReason::CurrentHigh, &format!("{current_ma:.0}"), now);
                    return;
                }
                false => {}
            }
            let power_w = voltage_mv * current_ma / 1.0e6;
            match held(&mut self.power_high_since_us, power_w > parameters.power_hard_limit_w, now, 200_000) {
                true => {
                    self.stop(StopReason::PowerHigh, &format!("{power_w:.1}"), now);
                    return;
                }
                false => {}
            }
        }
        // The cell's net load above `force_limit_percent` of `cell_rating_g`
        // in two results running (protocol.md, "Limits"), judged once a
        // result, both ways: lifting, the thrust less the moving mass;
        // pushing, the moving mass and the propeller's weight with the push.
        // Without a zero and a calibration there is no thrust, and the rule
        // cannot act; `arm` does not wait for them yet, so that the bench
        // runs without a cell.
        if let Some((count, thrust)) = inputs.thrust {
            if count != self.last_cell_count {
                self.last_cell_count = count;
                // No moving mass measured yet: none taken off.
                let moving_mass_g = parameters.moving_mass_g.unwrap_or(0.0);
                let load = cell::net_load_g(thrust, moving_mass_g, inputs.propeller_g);
                self.force_over = match load > cell::force_limit_g(parameters) {
                    true => self.force_over + 1,
                    false => 0,
                };
                if self.force_over >= 2 {
                    self.stop(StopReason::ForceLimit, &format!("{load:.1}"), now);
                    return;
                }
            }
        }
        // **The vibration ceiling** (protocol.md, "Limits"): any axis's RMS
        // less its mean over the last 0.5 s, its loudest 50 ms left out, above
        // `vibration_limit_g` -- the experiment's own while it holds the motor
        // -- in any phase the throttle turns the motor, a ramp's included,
        // where the watch is not armed: judged once a window, as the tower's
        // thread closes one every 50 ms. At zero throttle a stop could do no
        // more, and a dry run's never rises. The crate's `Ceiling::judge`
        // decides; its value says the axis, the level, the ceiling and the
        // motor's speed (`vibration::stop_value`).
        if let Some((window, limit_g)) = self.ceiling.judge(inputs.vibration, running, parameters.vibration_limit_g) {
            let value = vibration::stop_value(&window, limit_g, Motor::rpm(parameters));
            self.stop(StopReason::VibrationHigh, &value, now);
            return;
        }
        if running {
            // No good reply for 100 ms. The stamp is the DShot thread's, so the
            // age is taken signed: one newer than this pass's clock is fresh.
            let since_good_ms = age_ms(now_ms, LINE.last_good_ms.load(Ordering::Acquire));
            if since_good_ms > 100 {
                self.stop(StopReason::EscSilent, &since_good_ms.to_string(), now);
                return;
            }
            // Every good reply at zero speed for 500 ms since the throttle rose:
            // no turning reply since the rise counts from the rise, one counts
            // from the last. During a spin-up, 6.6 s, its three attempts' 2 s
            // and the two pauses between: its attempts fail on these zeros and
            // end first, each then pausing at zero throttle, where this rule is
            // not judged, and each next attempt's rise counts afresh (the
            // module's comment).
            // The loop decides, so that the rule is host-tested whole: this
            // hands it the ms and acts on the answer.
            if let Some(rose_ms) = self.throttle_rose_ms {
                let turned_since_rise = LINE.turning_replies.load(Ordering::Acquire) != self.turning_at_rise;
                let still_ms = match turned_since_rise {
                    true => age_ms(now_ms, LINE.last_turning_ms.load(Ordering::Acquire)),
                    false => age_ms(now_ms, rose_ms),
                };
                if self.speed_loop.still_too_long(still_ms) {
                    self.stop(StopReason::NoRotation, &still_ms.to_string(), now);
                    return;
                }
            }
        }
        // Above 105 % of the speed cap for 100 ms.
        if parameters.speed_cap_rpm > 0 {
            if let Some(rpm) = Motor::rpm(parameters) {
                let over = rpm > 1.05 * parameters.speed_cap_rpm as f32;
                if held(&mut self.overspeed_since_us, over, now, 100_000) {
                    self.stop(StopReason::Overspeed, &format!("{rpm:.0}"), now);
                }
            }
        }
    }

    /// **The speed loop's pass** (crates/experiment's speed_loop.rs): the
    /// spin-up's while there is one, then the ramps and the PI. It answers a
    /// throttle, sent here with its `throttle_limited` flag -- a spin-up's
    /// attempts, the zero of its pauses, and the hold at 252 after its
    /// hand-over, included; nothing, with no fresh reply, the throttle staying
    /// where it was; a start attempt that failed: zero throttle, then its
    /// `no_rotation` warning, the pause's passes answering zero after it; or,
    /// once the last attempt has failed, a `no_rotation` stop, its value the
    /// ms since the first attempt began -- a motor that did not start -- then
    /// the warning that names every attempt.
    ///
    /// **The throttle goes to zero before a warning is printed**, as a stop's
    /// does before its line, so that a console slow to take the line cannot
    /// hold the throttle up; the words are built only in that pass, as every
    /// warning's are.
    fn speed_loop_pass(&mut self, parameters: &Parameters, now: i64, elapsed_s: f32) {
        let loop_parameters = LoopParameters {
            feed_forward: parameters.feed_forward,
            kp: parameters.kp,
            ki: parameters.ki,
            ramp_up_rpm_per_s: parameters.ramp_up_rpm_per_s,
            ramp_down_rpm_per_s: parameters.ramp_down_rpm_per_s,
            throttle_max: parameters.throttle_max,
        };
        let step = self.speed_loop.pass(now, Motor::rpm(parameters), elapsed_s, self.target_rpm, &loop_parameters);
        match step {
            Step::Throttle { throttle, limited } => {
                self.throttle_limited = limited;
                self.set_throttle(throttle);
            }
            Step::Keep => {}
            // The pause: zero throttle, the ESC armed, the state `run` and the
            // control the loop's, which answers zero in the passes after this
            // until the next attempt.
            Step::AttemptFailed { failed, next_throttle } => {
                self.throttle_limited = false;
                self.set_throttle(0);
                lines::warning("no_rotation", &speed_loop::attempt_failed_words(failed, next_throttle));
            }
            // The stop first, its zero throttle before any line; then the words
            // that name the attempts, after the `stop` line they explain.
            Step::GiveUp { waited_ms, failed, throttles } => {
                self.stop(StopReason::NoRotation, &waited_ms.to_string(), now);
                lines::warning("no_rotation", &speed_loop::gave_up_words(failed, throttles));
            }
        }
    }

    /// The speed loop's ramped set point, in RPM: 0 while the motor spins up.
    pub fn set_point_rpm(&self) -> f32 {
        self.speed_loop.set_point_rpm()
    }
}

// --- an experiment's hold on the motor -----------------------------------------------------

/// An error's code and its words, as `error <command> code= text=` prints them.
pub type Refused = (&'static str, String);

/// **What an experiment may do with the motor, and all it may do** (doc/protocol.md, "An
/// experiment"; crate::sequencer). console.rs makes one each pass from the Stand's motor, its
/// parameters and the pass's inputs, and lends it to the sequencer, which never holds the
/// [`Motor`] itself: its fields are private to this module, so the sequencer can reach the motor
/// only through the methods below.
///
/// **No method here can turn the motor while the sequencer's `REAL_RUNS` is off**:
/// [`RunControl::arm_zero_only`] arms for a dry run, at zero throttle only until a disarm;
/// [`RunControl::arm_turning`] refuses; and [`RunControl::speed`] refuses a target above zero to
/// any arming but an experiment's turning one. Below them, [`Motor::speed`], [`Motor::manual`] and
/// the one writer of the throttle hold a dry run's ESC at zero whoever calls them.
///
/// `<'a>` is the *lifetime* of the borrows inside: the handle lives no longer than the pass that
/// lent it the Stand's fields, which the compiler holds every use of it to.
pub struct RunControl<'a> {
    motor: &'a mut Motor,
    parameters: &'a mut Parameters,
    inputs: &'a Inputs,
}

impl<'a> RunControl<'a> {
    /// The handle, for one pass.
    pub fn new(motor: &'a mut Motor, parameters: &'a mut Parameters, inputs: &'a Inputs) -> RunControl<'a> {
        RunControl { motor, parameters, inputs }
    }

    /// **A dry run's arming**: the speed cap and the supply's limits set as for any arming
    /// (protocol.md, "Steps", step 1), the frames real, and the ESC held at zero throttle until
    /// it is disarmed, whatever is asked of it after (the module's comment). Refused as `arm` is
    /// refused: `inspection_needed`, `armed`, `supply`.
    pub fn arm_zero_only(&mut self, speed_cap_rpm: f32, charger_current_ma: Option<u32>, direction: Direction, vibration_limit_g: f32) -> Result<(), Refused> {
        self.arm(ArmedBy::DryRun, speed_cap_rpm, charger_current_ma, direction, vibration_limit_g)
    }

    /// **An arming that may turn the motor**, for a run that is not a dry run: refused, here,
    /// below the sequencer, while its `REAL_RUNS` switch is off -- the first runs with the motor
    /// and the cell (milestones M7 and M8) turn it on.
    pub fn arm_turning(&mut self, speed_cap_rpm: f32, charger_current_ma: Option<u32>, direction: Direction, vibration_limit_g: f32) -> Result<(), Refused> {
        if !sequencer::REAL_RUNS {
            return Err(("refused", "real runs are off in this firmware: only a dry run arms the ESC, at zero throttle".to_string()));
        }
        self.arm(ArmedBy::Experiment, speed_cap_rpm, charger_current_ma, direction, vibration_limit_g)
    }

    /// **An experiment's arming**: the charger's current at the voltage at rest, as `arm` takes it
    /// from config.json; the speed cap the experiment's, the one before it kept for its disarming
    /// (only the first arming's: a Retry arms again over the experiment's own); its own vibration
    /// ceiling, `vibration_limit_g` from its setup, in force until the disarming; then the arming,
    /// which answers no command. An arming refused at once puts the cap back at once, and the
    /// ceiling.
    fn arm(&mut self, by: ArmedBy, speed_cap_rpm: f32, charger_current_ma: Option<u32>, direction: Direction, vibration_limit_g: f32) -> Result<(), Refused> {
        if let Some(current_ma) = charger_current_ma {
            if let Err((_, why)) = self.parameters.set("charger_current_ma", &current_ma.to_string(), false) {
                lines::warning("config", &format!("charger_current_ma: {why}"));
            }
        }
        let first = self.motor.speed_cap_before.is_none();
        if first {
            self.motor.speed_cap_before = Some(self.parameters.speed_cap_rpm);
        }
        // A cap below the top would refuse the top's own target: rounded up, never down
        // (crates/experiment's supply.rs, the rule the report's head shares).
        self.parameters.speed_cap_rpm = supply::rounded_speed_cap_rpm(speed_cap_rpm);
        let ceiling_before = self.motor.ceiling.experiment_limit_g;
        self.motor.ceiling.experiment_limit_g = Some(vibration_limit_g);
        let armed = self.motor.arm_as(self.parameters, self.inputs, by, false, direction);
        if armed.is_err() {
            self.motor.ceiling.experiment_limit_g = ceiling_before;
            if first {
                self.put_back_speed_cap();
            }
        }
        armed
    }

    /// **A speed**, the speed loop's target through the ramps, from rest after a spin-up toward
    /// the lower of the target and `lowest_steady_rpm`, config.json's `motor.lowest_steady_rpm`;
    /// 0 is zero throttle, and the motor coasts. A target above zero only to an experiment's
    /// turning arming: a dry run's speeds go to the simulated motor, never here, and one that
    /// came here all the same is refused.
    pub fn speed(&mut self, target_rpm: f32, lowest_steady_rpm: Option<f32>) -> Result<(), Refused> {
        if target_rpm > 0.0 && self.motor.armed_by != ArmedBy::Experiment {
            return Err(("zero_only", "this ESC was not armed to turn the motor: no speed above 0".to_string()));
        }
        self.motor.speed(target_rpm, self.parameters, lowest_steady_rpm)
    }

    /// **A stop the experiment decided** -- a rule of the watch, `trip`, a client's stop before
    /// `experiment end` -- as every stop is: zero throttle at once, the motor coasting.
    pub fn stop(&mut self, reason: StopReason, value: &str) {
        let now_us = self.inputs.now_us;
        self.motor.stop(reason, value, now_us);
    }

    /// **The experiment's disarming**: no more frames, and the speed cap put back as it was
    /// before the experiment.
    pub fn disarm(&mut self) {
        self.motor.disarm();
        self.put_back_speed_cap();
    }

    /// The speed cap as it was before the experiment's first arming, if it set one.
    fn put_back_speed_cap(&mut self) {
        if let Some(before) = self.motor.speed_cap_before.take() {
            self.parameters.speed_cap_rpm = before;
        }
    }

    /// **Retry heard `inspected=yes`**: `arm` refuses no longer (protocol.md, "After a stop or a
    /// reset": "until then or a restart").
    pub fn confirm_inspection(&mut self) {
        self.motor.inspection_needed = false;
    }

    /// The motor's state.
    pub fn state(&self) -> State {
        self.motor.state
    }

    /// The speed loop's target, its ramped set point, and whether the throttle is held at its
    /// ceiling.
    pub fn target_rpm(&self) -> f32 {
        self.motor.target_rpm
    }

    pub fn set_point_rpm(&self) -> f32 {
        self.motor.set_point_rpm()
    }

    pub fn throttle_limited(&self) -> bool {
        self.motor.throttle_limited
    }

    /// Every stop since boot, counted, and the latest.
    pub fn stops(&self) -> u32 {
        self.motor.stops
    }

    pub fn last_stop(&self) -> Option<Stop> {
        self.motor.last_stop.clone()
    }

    /// Every arming that failed after it began, counted, and the latest's code and words.
    pub fn arming_failures(&self) -> u32 {
        self.motor.arming_failures
    }

    pub fn last_arming_failure(&self) -> Option<(&'static str, String)> {
        self.motor.last_arming_failure.clone()
    }

    /// The parameters in use, to read: `pole_pairs` for a real run's speed.
    pub fn parameters(&self) -> &Parameters {
        self.parameters
    }

}

/// The throttle ceiling: 1999 × cap × margin ÷ (kv × V), at most 1999; 1999
/// without a speed cap, when only `throttle` turns the motor. The rule is
/// crates/experiment's supply.rs, in `f32` as it always was here, shared with
/// the report's head and tested on the desktop.
fn ceiling(parameters: &Parameters, volts: f32) -> u32 {
    supply::throttle_ceiling(parameters.speed_cap_rpm as f32, parameters.throttle_margin, parameters.kv, volts)
}

/// Whether a condition has held for `limit_us`, keeping when it began.
fn held(since: &mut Option<i64>, condition: bool, now: i64, limit_us: i64) -> bool {
    match (condition, *since) {
        (false, _) => {
            *since = None;
            false
        }
        (true, None) => {
            *since = Some(now);
            false
        }
        (true, Some(began)) => now - began >= limit_us,
    }
}
