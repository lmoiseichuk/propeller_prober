//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **An experiment's size on the card, its duration, and the time left**, for the check's reply
//! (`up_points`, `down_points`, `minutes`, `card_mb`), its refusal of a card without room for
//! the experiment and 64 MB more (protocol.md, "Points", the findings table), and the status
//! line's `remaining_s` (protocol.md, "Telemetry and status lines").
//!
//! **The size is counted from the byte rules**, never written by hand (protocol.md, "Audio" and
//! "Vibration"): a WAV file is a 512-byte header and its samples, 144,000 bytes a second for a
//! microphone and 15,040 for the vibration sensor; one file per microphone for each silence and
//! every dwell, and one vibration file for each; telemetry.csv about 2 kB a second. The 100 mm
//! example, 23 dwells and the two silences with three microphones and the vibration sensor, makes
//! 25 × 4,472,448 = 111,811,200 bytes of WAV files, 111.8 MB: protocol.md's "112 MB" should then
//! come from here. The other files -- config.json, points.csv, index.csv, events.csv, README.txt
//! -- are a few kilobytes, inside the 64 MB margin.
//!
//! **The duration is an estimate** from protocol.md's own steps: the silence, a dwell long; the
//! arming, `arm_ms`; the zero before, 3 s still and a 5 s average; then each point's ramp at the
//! parameters' rates, a 5 s settle and the dwell; each turn and each zero after, the set point
//! down to the run's start at `ramp_down_rpm_per_s` (a leg's end comes down before its zero
//! throttle: sequence.rs), a coast to rest from there, 3 s still and a 5 s average; once the
//! sweeps are done, the silence after, the ESC idle for [`AFTER_DISARM_S`] and then a dwell long.
//! **With no zero at the turn** (`top_turn_zero=no`) the turn costs nothing of its own: the down
//! leg's first ramp starts from the top, at `ramp_down_rpm_per_s`, instead of from rest after a
//! slow-down, a coast and a zero; the card's WAV files are the same, a zero recording nothing, and
//! its telemetry follows the shorter duration.
//! A coast halves the speed in 0.29-0.37 s (protocol.md, "A stop", computed), taken here at
//! 0.33 s, until the speed reads 0 below about 100 RPM (an estimate). For the example this comes
//! to 432.0 s, 7.2 minutes, protocol.md's "about 7 minutes"; and so 863,977 bytes of telemetry,
//! and 112,675,177 bytes in all, 112.7 MB. Megabytes here are 1,000,000 bytes, as protocol.md's
//! figures are.
//!
//! **Every sweep of a plan is the same**, as planned: a leg turned early by a rule is the run's,
//! not the plan's. So a sweep's duration is worked out once and multiplied, and a plan costs the
//! same however many sweeps a draft asks for.

use crate::points::{self, Legs, TooManyPoints};
use crate::types::{RunParameters, Setup};

/// A WAV file's header, so that the samples start on a sector (protocol.md, "Audio").
pub const WAV_HEADER_BYTES: u64 = 512;

/// A microphone's samples: mono, 24-bit, 48,000 a second.
pub const AUDIO_BYTES_PER_SECOND: u64 = 144_000;

/// The vibration sensor's samples: four 16-bit channels at 1,880 a second (protocol.md,
/// "Vibration").
pub const VIBRATION_BYTES_PER_SECOND: u64 = 15_040;

/// telemetry.csv's growth, "about 2 kB/s" (protocol.md, "Audio").
pub const TELEMETRY_BYTES_PER_SECOND: u64 = 2_000;

/// The room kept free beyond the experiment: less is a refusal.
pub const MARGIN_BYTES: u64 = 64 * BYTES_PER_MEGABYTE;

/// A megabyte, as protocol.md counts them.
pub const BYTES_PER_MEGABYTE: u64 = 1_000_000;

/// A settle's estimate, in seconds: protocol.md's "5 s settles".
pub const SETTLE_ESTIMATE_S: f32 = 5.0;

/// The motor still before a zero, and after a coast reads 0, in seconds (protocol.md, "Steps").
pub const STILL_S: f32 = 3.0;

/// A zero's average, in seconds.
pub const ZERO_S: f32 = 5.0;

/// **The ESC idle before the silence after**, in seconds, as the sequence waits
/// ([`AFTER_DISARM_US`](crate::sequence::AFTER_DISARM_US)): AM32 restarts 2 s after its last frame
/// and plays its tune before the room is heard.
pub const AFTER_DISARM_S: f32 = 3.0;

/// A coast halves the speed in this long, in seconds: protocol.md's 0.29-0.37 s ("A stop",
/// computed), taken at its middle.
const COAST_HALF_LIFE_SECONDS: f64 = 0.33;

/// A coasting motor's speed reads 0 below this, in RPM: an estimate, as AM32 reports zero speed
/// once it cannot follow the motor (protocol.md, "Limits").
const COAST_READS_ZERO_RPM: f64 = 100.0;

/// Milliseconds and microseconds in a second.
const MILLISECONDS_PER_SECOND: f64 = 1000.0;
const MICROSECONDS_PER_SECOND: f64 = 1_000_000.0;

/// Seconds in a minute.
const SECONDS_PER_MINUTE: f32 = 60.0;

/// **An experiment's plan**: its points, its bytes and its duration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    /// Points in each sweep's legs, as planned.
    pub up_points: usize,
    pub down_points: usize,
    pub sweeps: u32,
    /// Every WAV file: the two silences' and each dwell's, sound and vibration.
    pub wav_bytes: u64,
    /// telemetry.csv over the duration.
    pub telemetry_bytes: u64,
    /// The whole run's estimate, in seconds.
    pub duration_s: f32,
}

impl Plan {
    /// The experiment's size: its WAV files and its telemetry.
    pub fn bytes(&self) -> u64 {
        // `saturating_add` stops at the largest `u64` instead of overflowing, which would panic in
        // a debug build: a draft read back from a damaged config.json must not stop the board.
        self.wav_bytes.saturating_add(self.telemetry_bytes)
    }

    /// The free space Start needs: the size and [`MARGIN_BYTES`].
    pub fn needed_bytes(&self) -> u64 {
        self.bytes().saturating_add(MARGIN_BYTES)
    }

    /// The size in megabytes, for the check's `card_mb`.
    pub fn megabytes(&self) -> f32 {
        (self.bytes() as f64 / BYTES_PER_MEGABYTE as f64) as f32
    }

    /// The duration in minutes, for the check's `minutes`.
    pub fn minutes(&self) -> f32 {
        self.duration_s / SECONDS_PER_MINUTE
    }

    /// Every dwell of every sweep.
    pub fn dwells(&self) -> u32 {
        let in_a_sweep = (self.up_points + self.down_points) as u32;
        in_a_sweep.saturating_mul(self.sweeps)
    }
}

/// **The plan of `setup`**, with the parameters' ramps and `arm_ms`, `microphones` recorded and
/// the vibration sensor's files when it is there. Refused as [`points::legs`]
/// refuses a leg of over 60 points.
pub fn plan(
    setup: &Setup,
    parameters: &RunParameters,
    vibration: bool,
) -> Result<Plan, TooManyPoints> {
    let legs = match points::legs(&setup.points) {
        Ok(legs) => legs,
        Err(too_many) => return Err(too_many),
    };

    let mut plan = Plan {
        up_points: legs.up.len(),
        down_points: legs.down.len(),
        sweeps: setup.sweeps,
        wav_bytes: 0,
        telemetry_bytes: 0,
        duration_s: 0.0,
    };

    // The two silences and every dwell are recordings of the same length, each with the same
    // files.
    let recordings = 2 + plan.dwells() as u64;
    let one_recording = recording_bytes(setup.dwell_s, parameters.microphones.len(), vibration);
    plan.wav_bytes = recordings.saturating_mul(one_recording);

    let seconds = duration_seconds(setup, parameters, &legs);
    plan.duration_s = seconds as f32;
    // A float cast to an integer with `as` rounds towards zero and saturates: never a panic.
    plan.telemetry_bytes = (seconds * TELEMETRY_BYTES_PER_SECOND as f64).round() as u64;
    Ok(plan)
}

/// **One recording's files**, in bytes: a dwell's or a silence's, `dwell_s` long, each
/// microphone's and the vibration sensor's when it records: 4,321,536 bytes for three microphones
/// and 10 s, 4,472,448 with the vibration sensor's 150,912.
pub fn recording_bytes(dwell_s: u32, microphones: usize, vibration: bool) -> u64 {
    let seconds = dwell_s as u64;
    // Each microphone's file: the header, then 144,000 bytes a second (protocol.md, "Audio").
    let one_microphone = WAV_HEADER_BYTES + AUDIO_BYTES_PER_SECOND * seconds;
    let microphones_bytes = one_microphone * microphones as u64;
    // The vibration file: the same header, then 15,040 bytes a second (protocol.md, "Vibration").
    let vibration_bytes = match vibration {
        true => WAV_HEADER_BYTES + VIBRATION_BYTES_PER_SECOND * seconds,
        false => 0,
    };
    microphones_bytes + vibration_bytes
}

/// **The status line's `remaining_s`**: the points to come at the mean time a point has taken --
/// `elapsed_us` since the first point began over the `points_done` -- or at the plan's estimate
/// before any is done.
pub fn remaining_s(plan: &Plan, points_to_come: u32, points_done: u32, elapsed_us: i64) -> u32 {
    let seconds_a_point = match points_done {
        // Before any point is done, the plan's own: its whole duration spread over its dwells, so
        // that the time left at the start is the plan's duration.
        0 => match plan.dwells() {
            0 => 0.0,
            dwells => plan.duration_s as f64 / dwells as f64,
        },
        // Any other count: the pattern `done` takes the value and names it for this arm.
        // `elapsed_us.max(0)` is the larger of the two: a time from before the first point counts
        // as none.
        done => elapsed_us.max(0) as f64 / MICROSECONDS_PER_SECOND / done as f64,
    };
    (seconds_a_point * points_to_come as f64).round() as u32
}

/// **The whole run's estimate, in seconds**: the silence, the arming and the zero before once,
/// then every sweep alike, then the silence after once.
fn duration_seconds(setup: &Setup, parameters: &RunParameters, legs: &Legs) -> f64 {
    // 0. The silence: each microphone and the vibration sensor record a dwell's length.
    let silence = setup.dwell_s as f64;
    // 1. The arming: zero throttle for `arm_ms`.
    let arming = parameters.arm_ms as f64 / MILLISECONDS_PER_SECOND;
    // 2. The zero before: the motor is still already, so 3 s still and the 5 s average.
    let zero_before = zero_seconds(0.0);
    // 6. The silence after: the ESC disarmed and idle for 3 s, then a dwell's length recorded.
    let silence_after = AFTER_DISARM_S as f64 + setup.dwell_s as f64;
    silence
        + arming
        + zero_before
        + setup.sweeps as f64 * sweep_seconds(setup, parameters, legs)
        + silence_after
}

/// **One sweep**: the up leg from rest, the turn's zero, the down leg from rest, the zero after;
/// with no zero at the turn, the down leg straight from the top, and the zero after. A down leg
/// with no point has no turn either way: the up leg comes down to the zero after.
fn sweep_seconds(setup: &Setup, parameters: &RunParameters, legs: &Legs) -> f64 {
    let start_rpm = setup.points.start_rpm as f64;
    // A tuple gives two answers at once; `let (a, b) = ...` takes them apart.
    let (up_seconds, top_rpm) = leg_seconds(&legs.up, 0.0, setup.dwell_s, parameters);
    // 4. The turn: down to the start, speed 0, a coast from there, 3 s still, a zero, the down
    // leg then from rest; or, with no zero at the turn or no down leg, nothing of its own, the
    // down leg -- or the zero after -- from the top.
    let (turn_seconds, down_from_rpm) = match (setup.top_turn_zero, legs.down.is_empty()) {
        (true, false) => (leg_end_seconds(top_rpm, start_rpm, parameters), 0.0),
        (true, true) | (false, _) => (0.0, top_rpm),
    };
    // 5. The down leg; then the zero after, as at the turn.
    let (down_seconds, last_rpm) =
        leg_seconds(&legs.down, down_from_rpm, setup.dwell_s, parameters);
    let after_seconds = leg_end_seconds(last_rpm, start_rpm, parameters);
    up_seconds + turn_seconds + down_seconds + after_seconds
}

/// **A leg's end from `from_rpm`** (protocol.md, "Steps", 4): the set point down to the run's
/// start at `ramp_down_rpm_per_s` when it is above it, as every stop a run plans comes down before
/// its zero throttle -- 19.8 s from 22,000 RPM to 2,200 at the default 1,000 RPM/s -- then the
/// zero from the speed it cut at.
fn leg_end_seconds(from_rpm: f64, start_rpm: f64, parameters: &RunParameters) -> f64 {
    match from_rpm > start_rpm {
        true => ramp_seconds(from_rpm, start_rpm, parameters) + zero_seconds(start_rpm),
        false => zero_seconds(from_rpm),
    }
}

/// **A leg's points from `from_rpm`**, 0 from rest: for each, a ramp from the speed before, a
/// settle and a dwell. Gives the leg's seconds and the speed it ends at, which the coast after it
/// starts from -- `from_rpm` itself for a leg of no point.
fn leg_seconds(
    targets: &[f32],
    from_rpm: f64,
    dwell_s: u32,
    parameters: &RunParameters,
) -> (f64, f64) {
    let mut seconds = 0.0;
    let mut speed_rpm = from_rpm;
    // `for &target in targets` takes each `f32` out of the slice by value: the `&` in the pattern
    // matches the reference the loop hands over, as an `f32` is copied like a number.
    for &target in targets {
        let target_rpm = target as f64;
        seconds += ramp_seconds(speed_rpm, target_rpm, parameters);
        seconds += SETTLE_ESTIMATE_S as f64 + dwell_s as f64;
        speed_rpm = target_rpm;
    }
    (seconds, speed_rpm)
}

/// **A ramp's seconds**: the set point climbs at `ramp_up_rpm_per_s` and falls at
/// `ramp_down_rpm_per_s`, gently, so that no braking energy reaches the charger -- between points
/// and at each leg's end alike.
fn ramp_seconds(from_rpm: f64, to_rpm: f64, parameters: &RunParameters) -> f64 {
    let (change_rpm, rate_rpm_per_s) = match to_rpm >= from_rpm {
        true => (to_rpm - from_rpm, parameters.ramp_up_rpm_per_s as f64),
        false => (from_rpm - to_rpm, parameters.ramp_down_rpm_per_s as f64),
    };
    // parameters.rs takes 10 RPM/s at the least; a rate of nothing would take forever, and is
    // counted as no time rather than as an infinite estimate.
    match rate_rpm_per_s > 0.0 {
        true => change_rpm / rate_rpm_per_s,
        false => 0.0,
    }
}

/// **A zero from `from_rpm`**: the coast to rest, 3 s still, the 5 s average (protocol.md,
/// "Steps": the turn, the zero after and, from rest, the zero before).
fn zero_seconds(from_rpm: f64) -> f64 {
    coast_seconds(from_rpm) + STILL_S as f64 + ZERO_S as f64
}

/// **A coast from `from_rpm` until the speed reads 0**: a halving every 0.33 s.
fn coast_seconds(from_rpm: f64) -> f64 {
    match from_rpm > COAST_READS_ZERO_RPM {
        // `log2` counts the halvings from the speed down to where it reads 0.
        true => COAST_HALF_LIFE_SECONDS * (from_rpm / COAST_READS_ZERO_RPM).log2(),
        false => 0.0,
    }
}
