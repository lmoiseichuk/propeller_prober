//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The motor: the states of doc/protocol.md ("States"), the supply's setting
//! ("The supply"), the limits and the stops ("Limits, the watch and stops"),
//! and the speed loop. Run by the main loop, about once a millisecond; the
//! frames themselves are [`crate::drivers::dshot`]'s.

use core::sync::atomic::Ordering;

use crate::cell;
use crate::drivers::dshot::LINE;
use crate::lines;
use crate::parameters::Parameters;
use crate::readings::Ina226Result;
use crate::web::Recipients;

/// **The late reply to `arm`, to the client that sent it**: the USB console,
/// as `arm` is its alone (protocol.md, Commands). It comes in a later pass,
/// or inside another command, a browser's `stop` or `disarm`, whose own
/// lines go to that browser: routed by hand, it still reaches its asker.
fn arm_reply(say: impl FnOnce()) {
    lines::to(Recipients::USB, say);
}

/// The settings a PD trigger can ask for, in volts.
const SETTINGS_V: [u32; 5] = [5, 9, 12, 15, 20];

/// The leads' resistance in the supply's lower limit, in Ω (an estimate).
const LEADS_OHM: f32 = 0.27;

/// Arming ends after `arm_ms` once this many replies in a row have been
/// good: 0.2 s at 1,000 frames a second, after AM32's armed tune.
const STEADY_REPLIES: u32 = 200;

/// How much longer than `arm_ms` arming may wait for them.
const ARMING_GRACE_US: i64 = 3_000_000;

/// No reply at all this long into arming's frames, and the line is held low
/// for [`ARMING_PAUSE_US`] before the frames start again: AM32 answers within
/// about 0.11 s, and an ESC that does not may sit in AM32's bootloader, which
/// it enters when it starts with its signal line high and leaves when the
/// line stays low for 20 ms (its bootloader's checkForSignal and
/// serialreadChar).
const ARMING_DEAF_US: i64 = 500_000;
const ARMING_PAUSE_US: i64 = 100_000;
const ARMING_TRIES: u32 = 3;

/// The main loop renews the line's lease by this much on each pass.
const LEASE_MS: u32 = 250;

/// A reply's speed counts for this long; older, the speed is unknown.
const FRESH_REPLY_MS: u32 = 100;

/// An INA226 result this old no longer says the supply is there.
const FRESH_RESULT_US: i64 = 300_000;

/// A new supply setting is announced once it has held this long.
const SETTING_HOLD_US: i64 = 1_000_000;

/// How long ago `then_ms` was, never negative: a stamp taken on the other core
/// just after this core read the clock is "now", not 49 days ago.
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
}

/// What turns the motor: `throttle`'s open loop, or the speed loop.
#[derive(Clone, Copy, PartialEq)]
pub enum Control {
    Manual,
    Speed,
}

/// What a pass of the main loop gives the motor to act on.
pub struct Inputs {
    pub now_us: i64,
    /// The latest INA226 result, and how many there have been.
    pub ina226: Option<Ina226Result>,
    pub ina226_count: u32,
    /// The supply's voltage averaged over a second, in mV.
    pub supply_mv: Option<f32>,
    /// When the USB console last sent a line.
    pub console_line_us: i64,
    /// The newest cell result's count and its thrust in g, for the force
    /// stop; `None` before a zero and a calibration, or without a cell.
    pub thrust: Option<(u32, f32)>,
}

/// The motor's state and the timers its rules keep.
pub struct Motor {
    pub state: State,
    pub control: Control,
    /// The throttle in DShot steps, 0-1999.
    pub throttle: u16,
    /// The speed loop's target and its ramped set point, in RPM.
    pub target_rpm: f32,
    pub set_point_rpm: f32,
    integral: f32,
    /// The setting the supply matched at rest, in volts.
    pub supply_setting_v: Option<u32>,
    /// After any stop but a client's or a link's: `arm` refused until a restart.
    pub inspection_needed: bool,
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
    /// The setting the supply matches at rest, and since when: announced
    /// once it has held for a second, the first one after boot silently.
    setting_candidate: Option<(Option<u32>, i64)>,
    setting_known: bool,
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
}

impl Motor {
    pub fn new() -> Motor {
        Motor {
            state: State::Idle,
            control: Control::Manual,
            throttle: 0,
            target_rpm: 0.0,
            set_point_rpm: 0.0,
            integral: 0.0,
            supply_setting_v: None,
            inspection_needed: false,
            arm_waiting: false,
            throttle_limited: false,
            runaway: false,
            good_at_frames: 0,
            arming_pause_until_us: None,
            arming_tries: 0,
            runaway_checked: false,
            throttle_rose_ms: None,
            turning_at_rise: 0,
            setting_candidate: None,
            setting_known: false,
            current_high_since_us: None,
            power_high_since_us: None,
            overspeed_since_us: None,
            last_ina226_count: 0,
            last_ina226_us: 0,
            last_pass_us: 0,
            last_cell_count: 0,
            force_over: 0,
        }
    }

    /// Whether the ESC is armed in the protocol's sense: frames go to it.
    pub fn armed(&self) -> bool {
        !matches!(self.state, State::Idle)
    }

    /// The motor's speed from the latest good reply, in RPM, with the pole
    /// pairs known.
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

    /// `arm`: refused, or started; its answer comes when arming ends.
    pub fn arm(&mut self, parameters: &mut Parameters, inputs: &Inputs) -> Result<(), (&'static str, String)> {
        if self.inspection_needed {
            return Err(("inspection_needed", "a limit stopped the motor: unplug the charger and inspect the propeller".to_string()));
        }
        if matches!(self.state, State::Arming { .. } | State::Armed | State::Run) {
            return Err(("armed", "already armed".to_string()));
        }
        let Some(supply_mv) = inputs.supply_mv else {
            return Err(("supply", "no INA226 reading: the supply is unknown".to_string()));
        };
        let Some(setting) = matching_setting(supply_mv) else {
            return Err(("supply", format!("{supply_mv:.0} mV is near no setting")));
        };
        self.supply_setting_v = Some(setting);
        self.setting_known = true;
        // The limits from the setting (protocol.md, "The supply").
        parameters.current_max_ma = parameters.charger_current_ma.saturating_sub(200);
        let setting_mv = setting as f32 * 1000.0;
        parameters.supply_max_mv = round_up_500(setting_mv * 1.05 + 500.0);
        parameters.supply_min_mv =
            round_down_500(setting_mv * 0.95 - 500.0 - parameters.current_max_ma as f32 * LEADS_OHM);
        let volts = supply_mv / 1000.0;
        parameters.feed_forward = 1999.0 / (parameters.kv * volts);
        parameters.throttle_max = ceiling(parameters, volts);

        LINE.rate.store(parameters.dshot_rate, Ordering::Relaxed);
        LINE.frames_per_s.store(parameters.dshot_frames_per_s, Ordering::Relaxed);
        self.set_throttle(0);
        self.control = Control::Manual;
        self.target_rpm = 0.0;
        self.set_point_rpm = 0.0;
        self.integral = 0.0;
        self.runaway = false;
        self.clear_holds();
        // The last session's speed is not this one's.
        LINE.electrical_rpm.store(0, Ordering::Relaxed);
        self.good_at_frames = LINE.good_replies.load(Ordering::Relaxed);
        self.arming_pause_until_us = None;
        self.arming_tries = 1;
        self.state = State::Arming { since_us: inputs.now_us };
        self.arm_waiting = true;
        Ok(())
    }

    /// `disarm`: no more frames; the ESC's own failsafe stops a turning motor.
    pub fn disarm(&mut self) {
        if self.arm_waiting {
            self.arm_waiting = false;
            arm_reply(|| lines::error("arm", "stopped", "disarmed while arming"));
        }
        self.set_throttle(0);
        self.control = Control::Manual;
        self.arming_pause_until_us = None;
        self.state = State::Idle;
    }

    /// `throttle value=<n>`: the open loop, the speed loop off until the next `speed`.
    pub fn manual(&mut self, value: u16, parameters: &Parameters) -> Result<(), (&'static str, String)> {
        match self.state {
            State::Armed | State::Run => {}
            State::Stopped { .. } => return Err(("stopped", "stopped: arm again first".to_string())),
            _ => return Err(("not_armed", "arm first".to_string())),
        }
        if value as u32 > parameters.throttle_manual_max {
            return Err(("bad_argument", format!("{value} is above throttle_manual_max, {}", parameters.throttle_manual_max)));
        }
        self.control = Control::Manual;
        self.target_rpm = 0.0;
        self.set_throttle(value);
        self.state = match value {
            0 => State::Armed,
            _ => State::Run,
        };
        Ok(())
    }

    /// `speed rpm=<target>`: the speed loop's target, through the ramps.
    pub fn speed(&mut self, target: f32, parameters: &Parameters) -> Result<(), (&'static str, String)> {
        if !target.is_finite() {
            return Err(("bad_argument", "the target is not a number".to_string()));
        }
        if parameters.pole_pairs.is_none() {
            return Err(("no_pole_pairs", "set pole_pairs first (bringup.md, The pole count)".to_string()));
        }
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
            self.set_point_rpm = 0.0;
            self.integral = 0.0;
            self.control = Control::Manual;
            self.set_throttle(0);
            self.state = State::Armed;
            return Ok(());
        }
        if self.control != Control::Speed {
            // From the open loop: the set point starts at the speed the motor has.
            self.set_point_rpm = Motor::rpm(parameters).unwrap_or(0.0);
            self.integral = 0.0;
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
    pub fn stop(&mut self, reason: &str, value: &str, now_us: i64) {
        self.set_throttle(0);
        self.control = Control::Manual;
        self.target_rpm = 0.0;
        self.set_point_rpm = 0.0;
        self.integral = 0.0;
        self.throttle_limited = false;
        self.clear_holds();
        self.arming_pause_until_us = None;
        if !matches!(reason, "client" | "heartbeat") {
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
        lines::say!("stop time_us={now_us} reason={reason} value={value}");
        if self.arm_waiting {
            self.arm_waiting = false;
            arm_reply(|| lines::error("arm", "stopped", &format!("stopped by {reason}")));
        }
    }

    fn set_throttle(&mut self, value: u16) {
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
        // The supply's setting, matched at rest, once a match has held for a
        // second; a change is said once (protocol.md's `supply` warning).
        if self.throttle == 0 {
            let matched = inputs.supply_mv.and_then(matching_setting);
            match self.setting_candidate {
                Some((candidate, since)) if candidate == matched => {
                    let settled = now - since >= SETTING_HOLD_US;
                    let changed = matched != self.supply_setting_v;
                    // The first settle after boot is said only when it matches
                    // no setting; later, every change is said.
                    let first_unmatched = !self.setting_known && matched.is_none() && settled;
                    if settled && (changed || first_unmatched) {
                        self.supply_setting_v = matched;
                        if self.setting_known || matched.is_none() {
                            let text = match (matched, inputs.supply_mv) {
                                (Some(volts), Some(millivolts)) => format!("the supply reads {millivolts:.0} mV: the {volts} V setting"),
                                (None, Some(millivolts)) => format!("the supply reads {millivolts:.0} mV, near no setting"),
                                (_, None) => "the supply is not read: the INA226 is silent".to_string(),
                            };
                            lines::warning("supply", &text);
                        }
                        self.setting_known = true;
                    }
                }
                _ => self.setting_candidate = Some((matched, now)),
            }
        } else {
            // Under load the voltage sags: a setting holds only at rest.
            self.setting_candidate = None;
        }

        // Arming ends after arm_ms of zero throttle, once the ESC answers
        // steadily: AM32 arms about a second into the frames and is silent
        // while it plays its tune, so a steady run after arm_ms means it has.
        // An ESC deaf to the first half second of frames: the line low a moment,
        // then the frames again, arm_ms counted afresh.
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
                            &format!("no reply half a second into arming: the line held low 0.1 s, then try {} of {ARMING_TRIES}", self.arming_tries),
                        );
                    }
                }
            }
        }
        if let State::Arming { since_us } = self.state {
            let waited = now - since_us;
            let steady = LINE.in_a_row.load(Ordering::Relaxed) >= STEADY_REPLIES;
            if waited >= parameters.arm_ms as i64 * 1000 && steady {
                self.arm_waiting = false;
                self.state = State::Armed;
                arm_reply(|| lines::ok("arm", ""));
            } else if waited >= parameters.arm_ms as i64 * 1000 + ARMING_GRACE_US {
                self.arm_waiting = false;
                self.state = State::Idle;
                let text = match LINE.good_replies.load(Ordering::Relaxed) {
                    0 => "no reply from the ESC: the DShot lead, then the pull-up of pinmap.md",
                    _ => "the ESC's replies never ran steady: the DShot lead, then the pull-up of pinmap.md",
                };
                arm_reply(|| lines::error("arm", "esc_silent", text));
            }
        }

        self.limits(parameters, inputs, now, now_ms);

        // The speed loop.
        if self.control == Control::Speed && self.state == State::Run {
            self.speed_loop(parameters, elapsed_s);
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
        // lowest (the ESC unpowered) or a runaway stopped them.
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
            (Some(result), _) => result.bus_mv() >= parameters.supply_min_mv as f32,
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

        // Under manual control, the console's silence.
        let silent_ms = (now - inputs.console_line_us) / 1000;
        if silent_ms > parameters.heartbeat_usb_ms as i64 {
            self.stop("heartbeat", &silent_ms.to_string(), now);
            return;
        }
        // No INA226 result for 300 ms: every power limit is blind.
        let since_result_ms = (now - self.last_ina226_us) / 1000;
        if since_result_ms > 300 {
            self.stop("ina226_silent", &since_result_ms.to_string(), now);
            return;
        }
        if let Some(result) = inputs.ina226 {
            let voltage_mv = result.bus_mv();
            if voltage_mv > parameters.supply_max_mv as f32 {
                self.stop("supply_high", &format!("{voltage_mv:.0}"), now);
                return;
            }
            if running && voltage_mv < parameters.supply_min_mv as f32 {
                self.stop("supply_low", &format!("{voltage_mv:.0}"), now);
                return;
            }
            let current_ma = result.current_ma(parameters.shunt_milliohm);
            match held(&mut self.current_high_since_us, current_ma > parameters.current_max_ma as f32, now, 200_000) {
                true => {
                    self.stop("current_high", &format!("{current_ma:.0}"), now);
                    return;
                }
                false => {}
            }
            let power_w = voltage_mv * current_ma / 1.0e6;
            match held(&mut self.power_high_since_us, power_w > parameters.power_hard_limit_w, now, 200_000) {
                true => {
                    self.stop("power_high", &format!("{power_w:.1}"), now);
                    return;
                }
                false => {}
            }
        }
        // The cell's net load above `force_limit_percent` of `cell_rating_g`
        // in two results running (protocol.md, "Limits"), judged once a
        // result: |thrust − moving_mass_g|, the propeller's weight left out.
        // Without a zero and a calibration there is no thrust, and the rule
        // cannot act; `arm` does not wait for them yet, so that the bench
        // runs without a cell.
        if let Some((count, thrust)) = inputs.thrust {
            if count != self.last_cell_count {
                self.last_cell_count = count;
                // No moving mass measured yet: none taken off.
                let moving_mass_g = parameters.moving_mass_g.unwrap_or(0.0);
                let load = cell::net_load_g(thrust, moving_mass_g);
                self.force_over = match load > cell::force_limit_g(parameters) {
                    true => self.force_over + 1,
                    false => 0,
                };
                if self.force_over >= 2 {
                    self.stop("force_limit", &format!("{load:.1}"), now);
                    return;
                }
            }
        }
        if running {
            // No good reply for 100 ms. The stamp is the other core's, so the
            // age is taken signed: one newer than this pass's clock is fresh.
            let since_good_ms = age_ms(now_ms, LINE.last_good_ms.load(Ordering::Acquire));
            if since_good_ms > 100 {
                self.stop("esc_silent", &since_good_ms.to_string(), now);
                return;
            }
            // Every good reply at zero speed for 500 ms since the throttle rose:
            // no turning reply since the rise counts from the rise, one counts
            // from the last.
            if let Some(rose_ms) = self.throttle_rose_ms {
                let turned_since_rise = LINE.turning_replies.load(Ordering::Acquire) != self.turning_at_rise;
                let still_ms = match turned_since_rise {
                    true => age_ms(now_ms, LINE.last_turning_ms.load(Ordering::Acquire)),
                    false => age_ms(now_ms, rose_ms),
                };
                if still_ms > 500 {
                    self.stop("no_rotation", &still_ms.to_string(), now);
                    return;
                }
            }
        }
        // Above 105 % of the speed cap for 100 ms.
        if parameters.speed_cap_rpm > 0 {
            if let Some(rpm) = Motor::rpm(parameters) {
                let over = rpm > 1.05 * parameters.speed_cap_rpm as f32;
                if held(&mut self.overspeed_since_us, over, now, 100_000) {
                    self.stop("overspeed", &format!("{rpm:.0}"), now);
                }
            }
        }
    }

    /// The speed loop: the set point ramps to the target, and the throttle is
    /// its feed-forward plus a PI on the speed's error, held to the ceiling.
    fn speed_loop(&mut self, parameters: &Parameters, elapsed_s: f32) {
        let step_up = parameters.ramp_up_rpm_per_s * elapsed_s;
        let step_down = parameters.ramp_down_rpm_per_s * elapsed_s;
        self.set_point_rpm = match self.target_rpm > self.set_point_rpm {
            true => (self.set_point_rpm + step_up).min(self.target_rpm),
            false => (self.set_point_rpm - step_down).max(self.target_rpm),
        };
        // An unknown speed (no reply for 100 ms) is not zero: the throttle
        // stays where it was, and esc_silent decides about the silence.
        let Some(rpm) = Motor::rpm(parameters) else {
            return;
        };
        let error = self.set_point_rpm - rpm;
        let wanted = parameters.feed_forward * self.set_point_rpm + parameters.kp * error + self.integral;
        let ceiling = parameters.throttle_max as f32;
        self.throttle_limited = wanted >= ceiling;
        // The integral is held while the throttle is at a limit.
        if wanted > 1.0 && wanted < ceiling {
            self.integral += parameters.ki * error * elapsed_s;
        }
        // `clamp` panics when its low end is above its high end; the ceiling
        // is at least 1 (`ceiling`), and `max` makes sure.
        let throttle = wanted.clamp(1.0, ceiling.max(1.0)).round() as u16;
        self.set_throttle(throttle);
    }
}

/// The setting a voltage is within 10 % of, if any.
pub fn matching_setting(supply_mv: f32) -> Option<u32> {
    SETTINGS_V
        .into_iter()
        .find(|&setting| (supply_mv - setting as f32 * 1000.0).abs() <= setting as f32 * 100.0)
}

/// The throttle ceiling: 1999 × cap × margin ÷ (kv × V), at most 1999; 1999
/// without a speed cap, when only `throttle` turns the motor.
fn ceiling(parameters: &Parameters, volts: f32) -> u32 {
    if parameters.speed_cap_rpm == 0 || volts <= 0.0 {
        return 1999;
    }
    let ceiling = 1999.0 * parameters.speed_cap_rpm as f32 * parameters.throttle_margin / (parameters.kv * volts);
    // At least 1: the loop clamps between 1 and the ceiling.
    (ceiling.round() as u32).clamp(1, 1999)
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

fn round_up_500(millivolts: f32) -> u32 {
    ((millivolts / 500.0).ceil() * 500.0) as u32
}

fn round_down_500(millivolts: f32) -> u32 {
    ((millivolts.max(0.0) / 500.0).floor() * 500.0) as u32
}
