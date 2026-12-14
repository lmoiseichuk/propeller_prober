//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **A simulated motor**, for the tests and the dry run, in which the motor never turns. It
//! follows the targets it is given through the parameters' ramps, `ramp_up_rpm_per_s` and
//! `ramp_down_rpm_per_s`, and a first-order lag, with a little noise from a seeded generator, so
//! that a test run is the same every time. A target of 0 is zero throttle, as `Motor::speed`'s
//! is: the motor coasts, halving its speed in about a third of a second (protocol.md, "A stop":
//! 0.29-0.37 s, computed), and reads exactly 0 once nearly still, as AM32 reports zero speed when
//! it is not turning the motor.
//!
//! **In a dry run** the firmware sends the sequence's speed orders here instead of to the ESC,
//! which is armed at zero throttle only; the settle test, the speed watch, the status line's
//! `rpm` and the dwells' `rpm` read this motor. Everything else in a dry run is real.
//!
//! **The model, step by step** (each step at most `STEP_US` long, however far
//! [`Plant::advance`] is asked to go, so the caller's pace does not change the motion):
//!
//! | While | The set point | The shaft |
//! |---|---|---|
//! | driven, a target above 0 | ramps towards the target, as motor.rs's speed loop does: up at `ramp_up_rpm_per_s`, down at `ramp_down_rpm_per_s`, stopping exactly on it | follows the set point through a first-order lag of [`LAG_US`]: each step closes the share 1 − e^(−step ÷ lag) of the gap |
//! | coasting, after a target of 0 or a stop | 0 | halves every [`COAST_HALF_LIFE_US`], and is still below [`STILL_BELOW_RPM`] |
//!
//! **What it reads**: the shaft's speed times 1 + [`NOISE_SHARE`] × u, u drawn evenly from −1 to
//! 1 at each [`Plant::advance`]; exactly 0 below [`STILL_BELOW_RPM`]. A sample carries
//! [`REPLIES_PER_SAMPLE`] good replies, a telemetry period's worth, so that it weighs in a mean as
//! a real record does.
//!
//! **A new target while coasting** starts the set point at the speed the shaft has, as motor.rs
//! does when its loop takes over from the open loop, so a ramp never starts with a jump.

use crate::types::{RunParameters, SpeedSample};

/// The lag between the set point and the speed.
pub const LAG_US: i64 = 150_000;

/// A coast halves the speed in this long.
pub const COAST_HALF_LIFE_US: i64 = 330_000;

/// Below this the motor reads 0.
pub const STILL_BELOW_RPM: f32 = 100.0;

/// The noise on the speed, as a share of it.
pub const NOISE_SHARE: f32 = 0.001;

/// The good replies behind each sample: a telemetry period's at 1,000 frames a second.
pub const REPLIES_PER_SAMPLE: u32 = 50;

/// **The longest step of the model**, in µs: a caller that advances every 50 ms moves the motor
/// as one that advances every millisecond does.
const STEP_US: i64 = 1_000;

/// **The generator's state for a seed of 0**, which would leave xorshift at 0 for ever: an odd
/// constant with its bits well mixed (2⁶⁴ ÷ the golden ratio, the usual choice).
const SEED_FOR_ZERO: u64 = 0x9E37_79B9_7F4A_7C15;

/// **xorshift64\*'s multiplier**, which turns the generator's state into a well-mixed output.
const NOISE_MULTIPLIER: u64 = 0x2545_F491_4F6C_DD1D;

/// **The simulated motor.** The fields are this module's own.
#[derive(Clone, Debug)]
pub struct Plant {
    ramp_up_rpm_per_s: f32,
    ramp_down_rpm_per_s: f32,
    /// The target it was last given; 0 while it coasts.
    target_rpm: f32,
    /// The ramped set point; 0 while it coasts.
    set_point_rpm: f32,
    /// The shaft's speed, without the noise.
    shaft_rpm: f32,
    /// The speed as last read, the noise included: what [`Plant::speed_rpm`] answers.
    read_rpm: f32,
    /// **Whether the speed loop drives the motor**: a target above zero. Otherwise it coasts.
    driven: bool,
    /// The noise generator's state, never 0.
    noise_state: u64,
    /// The moment the model has reached.
    last_us: i64,
}

impl Plant {
    /// A motor at rest at `now_us`, ramping as `parameters` say, its noise from `seed`.
    pub fn new(parameters: &RunParameters, seed: u64, now_us: i64) -> Plant {
        // A guard clause in a `match`: a seed of 0 is the one xorshift cannot use.
        let noise_state = match seed {
            0 => SEED_FOR_ZERO,
            seed => seed,
        };
        Plant {
            ramp_up_rpm_per_s: parameters.ramp_up_rpm_per_s,
            ramp_down_rpm_per_s: parameters.ramp_down_rpm_per_s,
            target_rpm: 0.0,
            set_point_rpm: 0.0,
            shaft_rpm: 0.0,
            read_rpm: 0.0,
            driven: false,
            noise_state,
            last_us: now_us,
        }
    }

    /// **`Motor::speed`**: a new target through the ramps; 0 is zero throttle, and it coasts.
    pub fn speed(&mut self, target_rpm: f32) {
        // A target that is not a number (NaN) compares false with everything, `<= 0.0`
        // included: it is asked for by name, and coasts too, the safe answer.
        if target_rpm <= 0.0 || target_rpm.is_nan() {
            self.coast();
            return;
        }
        if !self.driven {
            // From a coast or from rest: the set point starts at the speed the shaft has, as
            // motor.rs's loop does when it takes over, so the ramp starts without a jump.
            self.set_point_rpm = self.shaft_rpm;
            self.driven = true;
        }
        self.target_rpm = target_rpm;
    }

    /// **A stop**: zero throttle at once, and it coasts.
    pub fn stop(&mut self) {
        self.coast();
    }

    /// **The motor moved on to `now_us`**: its speed then, as a sample weighted
    /// [`REPLIES_PER_SAMPLE`].
    pub fn advance(&mut self, now_us: i64) -> SpeedSample {
        // The model moves in steps of at most STEP_US. A moment before the last one moves
        // nothing: time never runs backwards in the model.
        while self.last_us < now_us {
            let step_us = (now_us - self.last_us).min(STEP_US);
            self.step(step_us);
            self.last_us += step_us;
        }
        self.read_rpm = self.reading();
        SpeedSample {
            time_us: now_us,
            rpm: self.read_rpm,
            weight: REPLIES_PER_SAMPLE,
        }
    }

    /// The target it was last given.
    pub fn target_rpm(&self) -> f32 {
        self.target_rpm
    }

    /// The ramped set point: a ramp ends when it reaches the target.
    pub fn set_point_rpm(&self) -> f32 {
        self.set_point_rpm
    }

    /// The speed now, noise included; exactly 0 when still.
    pub fn speed_rpm(&self) -> f32 {
        self.read_rpm
    }

    /// Zero throttle: the loop lets go, and the shaft coasts.
    fn coast(&mut self) {
        self.target_rpm = 0.0;
        self.set_point_rpm = 0.0;
        self.driven = false;
    }

    /// **One step of the model**, `step_us` long.
    fn step(&mut self, step_us: i64) {
        let step_s = step_us as f32 / 1_000_000.0;
        match self.driven {
            true => {
                // The set point ramps towards the target and stops exactly on it, as motor.rs's
                // speed loop does: `min` and `max` clamp the last step.
                self.set_point_rpm = match self.target_rpm > self.set_point_rpm {
                    true => {
                        (self.set_point_rpm + self.ramp_up_rpm_per_s * step_s).min(self.target_rpm)
                    }
                    false => (self.set_point_rpm - self.ramp_down_rpm_per_s * step_s)
                        .max(self.target_rpm),
                };
                // A first-order lag: in each step the shaft closes the share 1 − e^(−step ÷ lag)
                // of its gap to the set point, which is exact for any step length.
                let share = 1.0 - (-(step_us as f32) / LAG_US as f32).exp();
                self.shaft_rpm += (self.set_point_rpm - self.shaft_rpm) * share;
            }
            false => {
                // A coast: the speed halves every COAST_HALF_LIFE_US; `powf` raises 0.5 to the
                // step's share of a half-life.
                self.shaft_rpm *= 0.5f32.powf(step_us as f32 / COAST_HALF_LIFE_US as f32);
                if self.shaft_rpm < STILL_BELOW_RPM {
                    self.shaft_rpm = 0.0;
                }
            }
        }
    }

    /// **The speed as the ESC would report it**: exactly 0 below [`STILL_BELOW_RPM`], else the
    /// shaft's speed with its noise.
    fn reading(&mut self) -> f32 {
        if self.shaft_rpm < STILL_BELOW_RPM {
            return 0.0;
        }
        self.shaft_rpm * (1.0 + NOISE_SHARE * self.noise())
    }

    /// **A number drawn evenly from −1 to 1**, from xorshift64\*: the state's bits shifted and
    /// mixed with exclusive-or, then multiplied. Its top 24 bits make the number, as many as an
    /// `f32`'s mantissa holds exactly.
    fn noise(&mut self) -> f32 {
        let mut state = self.noise_state;
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        self.noise_state = state;
        // `wrapping_mul` multiplies modulo 2⁶⁴: the overflow is the mixing, not an error, and a
        // plain `*` would panic on it in a debug build.
        let mixed = state.wrapping_mul(NOISE_MULTIPLIER);
        let fraction = (mixed >> 40) as f32 / (1u64 << 24) as f32;
        2.0 * fraction - 1.0
    }
}
