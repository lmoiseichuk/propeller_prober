//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The speed loop without the board** (protocol.md, "States", the spin-up; "Limits",
//! `no_rotation`; "Parameters", `feed_forward`, `kp`, `ki`): the spin-up that starts the motor
//! from rest, its hand-over to the loop, and the loop itself -- the set point's ramps and the PI
//! on the speed's error. The firmware's motor.rs keeps a [`SpeedLoop`], starts it with
//! [`SpeedLoop::from_open_loop`] when `speed` leaves the open loop, and calls
//! [`SpeedLoop::pass`] once a pass of its main loop with the speed of the ESC's latest reply;
//! what comes back, a [`Step`], is a throttle to send, nothing, or a `no_rotation` stop. So the
//! whole start, from the `speed` to the loop's first passes, runs here on the desktop.
//!
//! ## Why a spin-up
//!
//! **The loop cannot start the motor from rest.** Its throttle is `feed_forward` × the set point,
//! plus the PI on the speed's error, and from rest the set point climbs from 0 at
//! `ramp_up_rpm_per_s`, so the throttle climbs from 1 in small steps. AM32 starts a still motor in
//! an open loop of its own -- it steps the phases blindly and reports a slow speed, about 1,000 to
//! 1,500 electrical RPM on the bench's motor -- until it hears the back-EMF, and a throttle that
//! keeps moving through that start can lose the motor: on the bench the loop's throttle went 1,
//! 14, 32, 50, 65, 86, 115, 161 in 0.3 s, AM32 lost the motor still in its start, and the
//! integral then wound the throttle up to 572 against a still motor until `no_rotation` stopped
//! it. A fixed throttle starts it cleanly: 100 left AM32's open loop in 0.25 s, 140 in under
//! 0.1 s, and 140 then held 1,795 RPM.
//!
//! **So from rest the motor is started at one fixed throttle**, [`start_throttle`]:
//! `feed_forward` × the speed the spin-up aims at, the lower of config.json's
//! `motor.lowest_steady_rpm` and the target. By the loop's own model that throttle turns the
//! unloaded motor at that speed: 136 at 9.13 V for the bench's motor, 2,900 kv and 1,800 RPM,
//! between the 100 that started it and the 140 that held 1,795 RPM. `feed_forward` is
//! 1999 ÷ (kv × V), so the throttle puts the same voltage on the motor at any supply. The target
//! bounds it so that the spin-up never asks more than the target's own feed-forward throttle --
//! a mistyped lowest steady speed cannot send the throttle high from rest -- and never turns the
//! motor faster than the target, which the speed cap is above.
//!
//! It is held, unchanged, under the throttle ceiling of each pass, until the latest reply has read
//! a speed in the **band** at every pass for 0.1 s: from half the speed aimed at, and never below
//! [`FLOOR_ELECTRICAL_RPM`] ÷ `pole_pairs` -- twice the fastest AM32's open-loop start has
//! reported, so a motor still in that start is never taken for a started one, whatever the lowest
//! steady speed -- to twice it, so that a reply AM32 garbles as its start changes mode (one read
//! 30,000,000 electrical RPM, a period of 2 µs) starts the 0.1 s again rather than being taken for
//! the speed. The band cannot tell every false report from a speed: at throttle 40, too low to
//! start the bench's motor, AM32 also reported about 23,000 electrical RPM for a second, drawing
//! less than half the current of the motor turning at 1,730 RPM -- just above the bench's band,
//! 5,400 to 21,600. The spin-up's throttle starts that motor within a tenth of a second, far from
//! such a stall; were one held in the band, the loop would take a motor that is not turning, and
//! the zeros that followed such a report would stop it, `no_rotation`, as before. Then the loop
//! takes over **with no bump**: its set point the median of the last five replies of the 0.1 s --
//! the speed now, two passes late at most, where a mean of the 0.1 s would lag a motor still
//! speeding up and drop the throttle by 10 or more, and one that no garbled reply in the band, nor
//! the same one read in two passes, can set; its integral the throttle held less `feed_forward` ×
//! that set point, so that the loop's own throttle at that speed is the throttle held.
//!
//! **Not held in 2 s, the spin-up gives up** and the motor stops (`no_rotation`, protocol.md's
//! "a motor that does not start"): handing a motor still in AM32's open loop to the loop is the
//! failure above. 2 s is three times the slowest clean start seen, 0.65 s at throttle 100 to the
//! speed held, and comes before AM32 gives up its own open loop, 2.4 s at throttle 60. Every
//! other stop is motor.rs's and acts through the spin-up as through the loop: the throttle is
//! above zero, so `no_rotation` stops a motor whose replies all read zero after 0.5 s,
//! `esc_silent` one whose ESC falls silent after 0.1 s, and the speed cap, the limits and the
//! heartbeats are judged as ever.
//!
//! **A spin-up is needed** ([`needs_spin_up`]) when the loop is entered from the open loop --
//! `speed` after arming, after `speed rpm=0`, after `throttle` -- with the speed unknown, below
//! the lowest steady speed, or above the speed cap, which no turning motor reports for long
//! before the `overspeed` stop and a garbled reply can; a motor already turning between them is
//! taken by the loop at its speed, as before.
//!
//! ## The loop
//!
//! The set point moves toward the target by `ramp_up_rpm_per_s` or `ramp_down_rpm_per_s` × the
//! pass's time, and the throttle is `feed_forward` × the set point + `kp` × the error + the
//! integral, rounded, between 1 and the ceiling. **The integral grows only while the throttle is
//! inside those limits and the motor reports a speed** ([`integrates`]): at a limit, as always,
//! and while every reply reads zero, so that a motor that stalls under the loop is not wound up
//! against while `no_rotation` takes its 0.5 s. With no fresh reply the throttle stays where it
//! was, and `esc_silent` decides about the silence.

/// **The band's floor**: at least this share of the speed the spin-up aims at...
pub const FLOOR_SHARE: f32 = 0.5;

/// ... and never below this electrical speed: about twice the fastest AM32's open-loop start
/// reported on the bench, 1,573 electrical RPM in a 50 ms mean, at throttles from 60 to 161.
pub const FLOOR_ELECTRICAL_RPM: f32 = 3_000.0;

/// **The band's ceiling**: at most this multiple of the speed aimed at.
pub const CEILING_SHARE: f32 = 2.0;

/// The speed held in the band this long hands the motor to the loop.
pub const HOLD_US: i64 = 100_000;

/// The spin-up gives up after this long without a speed held, and the motor stops.
pub const TIMEOUT_US: i64 = 2_000_000;

/// The hand-over's set point is the median of this many of the hold's latest replies.
pub const MEDIAN_OF: usize = 5;

/// **What the loop reads of the firmware's parameters in a pass**, under the same names
/// (protocol.md, "Parameters"): `feed_forward`, set at every arming; the gains; the ramps; and
/// the throttle ceiling, which each INA226 result sets again.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoopParameters {
    pub feed_forward: f32,
    pub kp: f32,
    pub ki: f32,
    pub ramp_up_rpm_per_s: f32,
    pub ramp_down_rpm_per_s: f32,
    pub throttle_max: u32,
}

/// **What the motor does in a pass.**
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Send this throttle; `limited` when the ceiling holds it down, the status line's
    /// `throttle_limited`.
    Throttle { throttle: u16, limited: bool },
    /// No fresh reply: the throttle stays where it was.
    Keep,
    /// The spin-up held no speed in [`TIMEOUT_US`]: stop the motor, `no_rotation`, its value the
    /// ms since the spin-up's first pass.
    GiveUp { waited_ms: i64 },
}

/// **Whether `speed` from the open loop starts with a spin-up**: the speed unknown -- no fresh
/// reply -- below the lowest steady speed, or above the speed cap. A guard on a `match` arm, `if`
/// after the pattern, takes the arm only when the condition holds; otherwise the next arm is
/// tried.
pub fn needs_spin_up(rpm: Option<f32>, lowest_steady_rpm: f32, speed_cap_rpm: u32) -> bool {
    match rpm {
        Some(rpm) if rpm > speed_cap_rpm as f32 => true,
        Some(rpm) => rpm < lowest_steady_rpm,
        None => true,
    }
}

/// **The spin-up's throttle**: `feed_forward` × the speed aimed at, rounded to a DShot step, at
/// least 1 and at most the throttle ceiling, `throttle_max`.
pub fn start_throttle(feed_forward: f32, aim_rpm: f32, throttle_max: u32) -> u16 {
    let wanted = (feed_forward * aim_rpm).round();
    // The ceiling is at least 1 and at most 1999 (supply.rs's `throttle_ceiling`); `max(1)` makes
    // sure of the first.
    let ceiling = throttle_max.max(1) as f32;
    // `max` and `min` rather than `clamp`: a float's `clamp` passes a NaN through, where `max`
    // answers the other number, so a throttle that is not a number comes out 1. `as u16` then
    // drops the fraction `round` already took off.
    wanted.max(1.0).min(ceiling) as u16
}

/// **The band a spin-up's speed must hold**, (floor, ceiling) in RPM: from half the speed aimed
/// at, but never below [`FLOOR_ELECTRICAL_RPM`] ÷ `pole_pairs`, to twice it. A band whose floor is
/// above its ceiling -- a speed aimed at below a quarter of that electrical speed -- holds no
/// speed, and the spin-up gives up.
pub fn band(aim_rpm: f32, pole_pairs: u32) -> (f32, f32) {
    // `max(1)`: `pole_pairs` is never 0 (`set` refuses it), and a division by it never is either.
    let open_loop_floor_rpm = FLOOR_ELECTRICAL_RPM / pole_pairs.max(1) as f32;
    let floor_rpm = (FLOOR_SHARE * aim_rpm).max(open_loop_floor_rpm);
    (floor_rpm, CEILING_SHARE * aim_rpm)
}

/// **The loop's integral may grow in this pass**: its throttle above 1 and below the ceiling,
/// and the motor reporting a speed above zero.
pub fn integrates(wanted: f32, ceiling: f32, rpm: f32) -> bool {
    wanted > 1.0 && wanted < ceiling && rpm > 0.0
}

/// **What the spin-up answers in a pass**, for [`SpeedLoop::pass`] to act on. `Copy`, so that
/// the answer outlives the loan of the spin-up that gave it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum SpinUpNews {
    /// Hold this throttle.
    Holding { throttle: u16, limited: bool },
    /// The speed is held: the loop takes over at this set point; the throttle held this pass.
    HandOver {
        set_point_rpm: f32,
        throttle: u16,
        limited: bool,
    },
    /// No speed held in [`TIMEOUT_US`].
    TimedOut { waited_ms: i64 },
}

/// **One spin-up**, from the `speed` that needs it to its hand-over or its timeout: the speed it
/// aims at and its band, fixed when it begins, when it began, and the run of replies in the band.
#[derive(Clone, Debug, PartialEq)]
struct SpinUp {
    aim_rpm: f32,
    floor_rpm: f32,
    ceiling_rpm: f32,
    /// The first pass's time: the spin-up begins when the motor first acts on it, not when the
    /// command came, so that `speed` needs no clock.
    began_us: Option<i64>,
    /// The time of the first reply of the run of replies in the band; `None` while the latest is
    /// out of it or there is none.
    held_since_us: Option<i64>,
    /// The run's latest replies, a ring: `next` is where the next one goes, `filled` how many of
    /// the slots hold one of this run's, up to [`MEDIAN_OF`].
    latest_rpm: [f32; MEDIAN_OF],
    next: usize,
    filled: usize,
}

impl SpinUp {
    /// A spin-up toward the lower of the lowest steady speed and the target.
    fn new(target_rpm: f32, lowest_steady_rpm: f32, pole_pairs: u32) -> SpinUp {
        let aim_rpm = target_rpm.min(lowest_steady_rpm);
        // A *tuple pattern* takes the pair apart into two names.
        let (floor_rpm, ceiling_rpm) = band(aim_rpm, pole_pairs);
        SpinUp {
            aim_rpm,
            floor_rpm,
            ceiling_rpm,
            began_us: None,
            held_since_us: None,
            latest_rpm: [0.0; MEDIAN_OF],
            next: 0,
            filled: 0,
        }
    }

    /// **The median of the run's latest replies**: the middle one once sorted -- of fewer than
    /// five, only when the main loop's passes come more than 25 ms apart, the upper of the two
    /// middle ones for an even count. A copy is sorted, an array being `Copy`; `total_cmp` orders
    /// floats totally, where `<` has no answer for a NaN, which the band never lets in anyway.
    fn median_rpm(&self) -> f32 {
        let mut sorted = self.latest_rpm;
        let held = &mut sorted[..self.filled];
        held.sort_by(|a, b| a.total_cmp(b));
        held[self.filled / 2]
    }

    /// **One pass**, at `now_us`, with the speed of the ESC's latest reply, `None` when there is
    /// no fresh one: hold the throttle, hand over, or give up.
    fn pass(&mut self, now_us: i64, rpm: Option<f32>, parameters: &LoopParameters) -> SpinUpNews {
        let began_us = match self.began_us {
            Some(began_us) => began_us,
            None => {
                self.began_us = Some(now_us);
                now_us
            }
        };
        // Under this pass's ceiling, which each INA226 result sets again.
        let throttle = start_throttle(
            parameters.feed_forward,
            self.aim_rpm,
            parameters.throttle_max,
        );
        // `u32::from` widens the `u16` with no cast, as no value is lost.
        let limited = u32::from(throttle) >= parameters.throttle_max;
        // A reply in the band, or none: the guard takes the `Some` arm only when the speed lies
        // between the floor and the ceiling; a speed outside, or no reply, starts the hold again.
        match rpm {
            Some(rpm) if rpm >= self.floor_rpm && rpm <= self.ceiling_rpm => {
                let held_since_us = match self.held_since_us {
                    Some(held_since_us) => held_since_us,
                    None => {
                        // A new run: none of the last run's replies counts in its median.
                        self.held_since_us = Some(now_us);
                        self.filled = 0;
                        now_us
                    }
                };
                self.latest_rpm[self.next] = rpm;
                self.next = (self.next + 1) % MEDIAN_OF;
                self.filled = (self.filled + 1).min(MEDIAN_OF);
                if now_us - held_since_us >= HOLD_US {
                    return SpinUpNews::HandOver {
                        set_point_rpm: self.median_rpm(),
                        throttle,
                        limited,
                    };
                }
            }
            _ => self.held_since_us = None,
        }
        if now_us - began_us >= TIMEOUT_US {
            return SpinUpNews::TimedOut {
                waited_ms: (now_us - began_us) / 1000,
            };
        }
        SpinUpNews::Holding { throttle, limited }
    }
}

/// **The speed loop's state**: its set point, its integral, and the spin-up while there is one.
/// The target stays the motor's, given to each pass, as `speed` changes it.
#[derive(Clone, Debug, PartialEq)]
pub struct SpeedLoop {
    set_point_rpm: f32,
    integral: f32,
    /// `Some` from a `speed` that needs one until its hand-over; the set point is 0 meanwhile.
    spin_up: Option<SpinUp>,
}

impl SpeedLoop {
    /// **The loop off**: no set point, no integral, no spin-up -- after arming, a stop, `throttle`
    /// or `speed rpm=0`.
    pub fn off() -> SpeedLoop {
        SpeedLoop {
            set_point_rpm: 0.0,
            integral: 0.0,
            spin_up: None,
        }
    }

    /// **The loop entered from the open loop** by a `speed` above zero, the motor's speed `rpm`
    /// from the latest fresh reply: a motor turning between the lowest steady speed and the speed
    /// cap is taken at its speed, the integral 0; any other starts with a spin-up toward the lower
    /// of `lowest_steady_rpm` and `target_rpm`, the set point 0 until its hand-over.
    pub fn from_open_loop(
        rpm: Option<f32>,
        target_rpm: f32,
        lowest_steady_rpm: f32,
        pole_pairs: u32,
        speed_cap_rpm: u32,
    ) -> SpeedLoop {
        // The guard: taken only when the speed known needs no spin-up.
        match rpm {
            Some(rpm) if !needs_spin_up(Some(rpm), lowest_steady_rpm, speed_cap_rpm) => SpeedLoop {
                set_point_rpm: rpm,
                integral: 0.0,
                spin_up: None,
            },
            _ => SpeedLoop {
                set_point_rpm: 0.0,
                integral: 0.0,
                spin_up: Some(SpinUp::new(target_rpm, lowest_steady_rpm, pole_pairs)),
            },
        }
    }

    /// The set point, in RPM: 0 while the motor spins up.
    pub fn set_point_rpm(&self) -> f32 {
        self.set_point_rpm
    }

    /// Whether a spin-up is under way.
    pub fn spinning_up(&self) -> bool {
        self.spin_up.is_some()
    }

    /// **One pass of the loop**, at `now_us`, `elapsed_s` after the last, with the speed of the
    /// ESC's latest reply (`None` when there is no fresh one), toward `target_rpm`: the spin-up's
    /// pass while there is one, the ramps and the PI after.
    pub fn pass(
        &mut self,
        now_us: i64,
        rpm: Option<f32>,
        elapsed_s: f32,
        target_rpm: f32,
        parameters: &LoopParameters,
    ) -> Step {
        // `as_mut` lends the spin-up inside the `Option`, to change it in place; the news it
        // answers is `Copy`, so the loan ends with this `match`, and `self` may change after it.
        let news = match self.spin_up.as_mut() {
            Some(spin_up) => spin_up.pass(now_us, rpm, parameters),
            None => return self.regulate(rpm, elapsed_s, target_rpm, parameters),
        };
        match news {
            SpinUpNews::Holding { throttle, limited } => Step::Throttle { throttle, limited },
            // The loop's set point and integral from the speed held; the throttle stays the one
            // held, which the loop's next pass works out again.
            SpinUpNews::HandOver {
                set_point_rpm,
                throttle,
                limited,
            } => {
                self.spin_up = None;
                self.set_point_rpm = set_point_rpm;
                self.integral = f32::from(throttle) - parameters.feed_forward * set_point_rpm;
                Step::Throttle { throttle, limited }
            }
            SpinUpNews::TimedOut { waited_ms } => Step::GiveUp { waited_ms },
        }
    }

    /// **The loop's own pass**: the set point ramps to the target, and the throttle is its
    /// feed-forward plus a PI on the speed's error, held to the ceiling.
    fn regulate(
        &mut self,
        rpm: Option<f32>,
        elapsed_s: f32,
        target_rpm: f32,
        parameters: &LoopParameters,
    ) -> Step {
        let step_up = parameters.ramp_up_rpm_per_s * elapsed_s;
        let step_down = parameters.ramp_down_rpm_per_s * elapsed_s;
        self.set_point_rpm = match target_rpm > self.set_point_rpm {
            true => (self.set_point_rpm + step_up).min(target_rpm),
            false => (self.set_point_rpm - step_down).max(target_rpm),
        };
        // An unknown speed (no reply for 100 ms) is not zero: the throttle stays where it was,
        // and esc_silent decides about the silence.
        let rpm = match rpm {
            Some(rpm) => rpm,
            None => return Step::Keep,
        };
        let error = self.set_point_rpm - rpm;
        let wanted =
            parameters.feed_forward * self.set_point_rpm + parameters.kp * error + self.integral;
        let ceiling = parameters.throttle_max as f32;
        let limited = wanted >= ceiling;
        // The integral is held while the throttle is at a limit, and while every reply reads
        // zero: a motor that stalls under the loop is not wound up against while no_rotation
        // takes its 0.5 s.
        if integrates(wanted, ceiling, rpm) {
            self.integral += parameters.ki * error * elapsed_s;
        }
        // `clamp` panics when its low end is above its high end; the ceiling is at least 1
        // (supply.rs's `throttle_ceiling`), and `max` makes sure.
        let throttle = wanted.clamp(1.0, ceiling.max(1.0)).round() as u16;
        Step::Throttle { throttle, limited }
    }
}
