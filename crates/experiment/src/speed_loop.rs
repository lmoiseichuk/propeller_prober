//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The speed loop without the board** (protocol.md, "States", the spin-up; "Limits",
//! `no_rotation`; "Parameters", `feed_forward`, `kp`, `ki`): the spin-up that starts the motor
//! from rest, its hand-over to the loop, and the loop itself -- the set point's ramps and the PI
//! on the speed's error. The firmware's motor.rs keeps a [`SpeedLoop`], starts it with
//! [`SpeedLoop::from_open_loop`] when `speed` leaves the open loop, and calls
//! [`SpeedLoop::pass`] once a pass of its main loop with the speed of the ESC's latest reply;
//! what comes back, a [`Step`], is a throttle to send, nothing, a failed start attempt to say at
//! zero throttle, or a `no_rotation` stop. So the whole start, from the `speed` to the loop's
//! first passes, runs here on the desktop.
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
//! bounds it so that the spin-up's first throttle never asks more than the target's own
//! feed-forward throttle -- a mistyped lowest steady speed cannot send the throttle high from rest
//! -- and never turns the motor faster than the target, which the speed cap is above. Only a start
//! that fails gets more: it is tried again from zero throttle, a step higher, twice at most ("A
//! heavy propeller", below).
//!
//! An attempt's throttle is held, under the ceiling of each pass, until the latest reply has read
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
//! **An attempt not held in 2 s has failed** ([`ATTEMPT_US`]): handing a motor still in AM32's open
//! loop to the loop is the failure above. 2 s leaves room after the slowest starts seen to their
//! speed held -- manual throttle 100's at 0.85 s; the 6 g propeller below at 1.42 s at 136, and at
//! 200 a start whose replies, replayed, hold the band from 1.35 s and hand over at 1.45 s, which a
//! limit of 1.5 s would all but cut -- and comes before AM32 gives up its own open loop, 2.4 s at
//! throttle 60. **A hold under way at 2 s gets its 0.1 s**: a motor in the band from 1.95 s is
//! handed over at 2.05 s, where cutting it to zero throttle would only start it again a step
//! higher; the first reply out of the band then ends the hold and the attempt with it, so that no
//! attempt that fails lasts past 2.1 s. Every other stop is motor.rs's and acts through the spin-up
//! as through the loop, in an attempt and in a pause alike: the limits are judged first in each
//! pass. With the throttle above zero `esc_silent` stops a motor whose ESC falls silent after
//! 0.1 s; at zero throttle, in a pause, the rules that need a throttle wait, as they do armed; the
//! speed cap, the current, the power, the force and the heartbeats are judged as ever.
//! `no_rotation`'s zero-reply rule alone leaves the spin-up's zeros to the spin-up, as the next
//! section says: [`SpeedLoop::still_too_long`] is that rule's decision, which motor.rs asks with
//! the ms still and nothing else.
//!
//! **A spin-up is needed** ([`needs_spin_up`]) when the loop is entered from the open loop --
//! `speed` after arming, after `speed rpm=0`, after `throttle` -- with the speed unknown, below
//! the lowest steady speed, or above the speed cap, which no turning motor reports for long
//! before the `overspeed` stop and a garbled reply can; a motor already turning between them is
//! taken by the loop at its speed, as before. **After `throttle` the spin-up begins with zero
//! throttle**, for the pause's 0.3 s ([`SpeedLoop::from_open_loop`]'s `throttle`, the throttle the
//! open loop left), so that its first attempt rises from zero as every other does: the toroid
//! below, held at manual throttle 136, was given up by AM32 within 0.3 s with 136 still held, and a
//! `speed` then, its first attempt at 136 with no zero between, would have been a throttle AM32 no
//! longer heard. After arming or `speed rpm=0` the throttle is already zero, and the first attempt
//! begins in the first pass, with no wait.
//!
//! ## A heavy propeller: a ladder of attempts, each from zero throttle
//!
//! **A heavy propeller replies zero for longer.** AM32's reply is the period of its last six
//! commutation intervals, and reads zero once their sum passes 65.5 ms: below 917 electrical RPM,
//! 153 RPM on the bench's motor. With no back-EMF to hear, AM32 steps the motor blindly every
//! 22.5 ms, and the reply reads zero within about 0.16 s. The motor alone and the standard 1.2 g
//! propeller replied with a speed in the first 50 ms telemetry line of each of the six starts seen,
//! and were handed over at 0.15 to 0.2 s. A printed toroidal propeller of 6 g, 110 mm across,
//! started once in three at 136, about five times slower: 260 RPM at 0.42 s, 880 at 0.92 s, handed
//! over by 1.42 s. Twice AM32 lost it: a reply above zero near 0.3 s, then zeros, the cell jolted
//! by about 1 g as by a rotor rocking in place, and `no_rotation`'s zero-reply rule, every reply
//! zero for 0.5 s, stopped the motor at 0.8 s. The spin-up then took those zeros from that rule and
//! raised its throttle on them, 0.5 s of zeros a step, with no zero between -- and the steps did
//! not help.
//!
//! **What AM32 does with a start that fails**, measured on the toroid at 9.1 V, the telemetry's
//! 50 ms lines: held at 136 from rest, AM32 turned it for about 0.25 s at about 1,300 electrical
//! RPM, near 113 mA, then replied zero and drew the ESC's idle current, 24 mA, with 136 still
//! held; in two experiment starts the steps to 204 and 252 that followed changed nothing, zeros at
//! 24 mA until `no_rotation` at 2 s. After 2 s at zero throttle, 136 again: AM32 tried again,
//! 0.35 s of replies above zero, and gave up again. From rest at 200 it started: 0.7 s of
//! scattered replies, single wild ones among them, then a clean climb, 9,627 electrical RPM at
//! 2 s. **So AM32 gives a failed start up and tries again only after zero throttle**: a higher
//! throttle with no zero between is never heard. Which of its rules gives the start up is not
//! known -- its stuck-rotor protection, as written, cuts the motor until the throttle next reads
//! zero, but after 100 blind steps, 2.25 s, at an input under 300 ("The steps never pass 252",
//! below), not the 0.3 s seen -- and the ESC's own start settings, its startup power among them,
//! cannot be read in the stand's box.
//!
//! **So a start is a ladder of attempts** ([`ATTEMPTS`], three), each from zero throttle -- after
//! `throttle` the first too, once the open loop's throttle has been zero for 0.3 s: the first at
//! the start throttle, each next a step higher, by half the start throttle ([`spin_up_throttle`])
//! -- 136, 204 and 252 at 9.13 V. **An attempt has failed** when AM32 has given it up -- **every
//! reply zero, or none, for 0.25 s** ([`GIVEN_UP_US`]), counted from the later of the end of the
//! attempt's first 0.25 s ([`ATTEMPT_GRACE_US`]) and its last sign of turning -- or when it has
//! held no speed in 2 s, scattered replies or not, and holds none then. Then **zero throttle for
//! 0.3 s** ([`PAUSE_US`]), the ESC armed and its frames going on, and the next attempt; after the
//! last, the stop, `no_rotation`, its value the ms since the first attempt began. Each failure is a
//! [`Step::AttemptFailed`] or the [`Step::GiveUp`], which motor.rs says in a `no_rotation` warning
//! ([`attempt_failed_words`], [`gave_up_words`]) -- "start attempt 1 of 3 at throttle 136 failed
//! after 0.55 s, its replies zero from 0.30 s on: zero throttle for 0.3 s, then attempt 2 at 204"
//! -- so that a run's events.csv shows every attempt, and the last names them all.
//!
//! **The rule's numbers come from the traces.** The failed attempts replied above zero to 0.3 s
//! and 0.35 s, then zero steadily: judged failed at about 0.55 and 0.6 s. The start at 200 had a
//! reply above zero in every 50 ms line, so never 0.25 s without one. The toroid's good start at
//! 136 first read above zero about 0.33 s in, inside the first 0.25 s and the 0.25 s after it. A
//! motor that never turns is judged at 0.5 s, where the zero-reply rule stopped it before. **A
//! sign of turning is a run of replies above zero 5 ms long** ([`TURNING_RUN_US`]): AM32's reply
//! is the period of six commutations, which stays above zero for at least one commutation, 8 to
//! 11 ms near the slowest speed it carries, while a garbled reply lasts one frame, a millisecond at
//! 1,000 frames a second. So a single wild reply among the zeros of a start given up keeps nothing
//! alive, and a single zero among a start's replies is far from the 0.25 s that fails it; the
//! band and its 0.1 s keep a wild reply from being taken for a speed, as before.
//!
//! **The pause is 0.3 s.** AM32 reads the throttle from every frame, and its stuck-rotor
//! protection, as written, holds its cut only until the throttle next reads zero, so a few frames
//! at zero may do for AM32 itself; the pause is for the rotor, which coasts toward rest meanwhile,
//! so that each attempt starts as the first did -- it has also coasted through the 0.25 s that
//! judged its attempt failed. The retry measured came after 2 s at zero; a shorter zero has not yet
//! been tried on the bench.
//!
//! **A failure judged on zeros takes a risk it cannot see**: AM32 replies zero below 153 RPM even
//! while its open loop turns the rotor, so a heavy rotor caught but still that slow 0.5 s in reads
//! as a start given up, and the pause cuts it; the next attempt, a step higher, starts it again
//! from a rotor still turning slowly. Not yet seen on the bench: the starts it measured either
//! replied above zero by 0.35 s or were given up, at idle current, by then. The motor alone and
//! the standard propeller reply within 50 ms, and never fail an attempt.
//!
//! **The steps never pass 252** ([`STEP_CEILING_THROTTLE`]). AM32's stuck-rotor protection, when
//! on, counts its blind steps and cuts the motor, until the throttle next reads zero, once they
//! pass 100 while its input -- the DShot value, the throttle + 47 -- is under 300, or once they
//! pass 10 from 300 up. It forgets them at zero throttle, after 1,000 zero crosses since its last
//! blind step, or after 100 while its input is under 200, a throttle under 153. Each attempt starts
//! from zero throttle, its count from nothing: under 300, 100 blind steps, 2.25 s, are more than an
//! attempt lasts, 2 s at most; from 300 up, 10 are 0.23 s, which would cut a heavy rotor whose
//! replies read zero for its first 0.3 s. At 9.13 V the throttles are 136, 204 and 252; at 15 V 83,
//! 125 and 166; a start throttle of 252 or more, a supply under about 5 V, is tried three times as
//! it is. Twice the start throttle, the most, is the feed-forward throttle of the band's ceiling.
//!
//! **And after the hand-over the loop stays at 252 or below until AM32 has forgotten them**, as
//! far as the replies tell: 1,000 zero crosses ([`CLEARING_CROSSES`]), six an electrical turn,
//! about 28 revolutions on the bench's motor, counted from the hand-over at the lower of each
//! reply's speed and the set point, so that a garbled reply far above the speed counts for no
//! more than the speed asked, and a pass with no fresh reply counts nothing. An attempt may have
//! made as many blind steps as its first 0.5 s of zeros holds, which AM32 forgets only so, a raised
//! throttle's input being 200 or more; and the loop, its integral the throttle held less
//! `feed_forward` × a slow set point, asks past 252 within a fraction of a second, where AM32 would
//! cut a motor that had just started and the zeros would then stop it, `no_rotation`. On a model of
//! the toroid caught by a later attempt the loop asks past 252 within 0.25 s of the hand-over and
//! is held there about 0.8 s; the hand-over's integral then carries the motor about 8 % past a
//! first point of 2,200, as it would 12 % with no hold. The hold follows every spin-up, a raised
//! attempt or not, as one rule -- a start at 136 is forgotten sooner, after 100 crosses, and on the
//! model of the motor alone at the default ramp the loop asks more than 252 only after the 1,000,
//! so that the hold never holds it -- but one handed over above 252, whose input was 300 or more
//! all through its start, where AM32 would already have cut it after 10 blind steps. While it
//! holds, the ceiling flags it, `throttle_limited`, and the integral waits, as at any ceiling.
//!
//! **What a jammed propeller gets, then**: 136, 204 and 252 for 0.5 s each at 9.13 V, 0.3 s at zero
//! throttle between them, and the stop 2.1 s after the first, where the zero-reply rule once
//! stopped it at 0.5 s and the stepped spin-up at 2 s. At 252 the motor sees about 1.15 V at any
//! supply; held still, its windings take 1.7 to 2.9 A -- from 0.66 Ω, the effective resistance of
//! the toroid's 6,700 RPM point, to 0.4 Ω, bring-up's four-wire estimate -- under the motor plug's
//! 3 A and far under the ESC's 45 A; 6 to 10 mN·m, about half of what the toroid carried at
//! 6,700 RPM, 0.1 to 0.2 N at a 55 mm tip; 2 to 3 J over the 1.5 s the throttle is up; and 0.2 to
//! 0.4 A from a 9 V supply (estimates). The current and power stops are judged as ever, and the
//! stop asks for the propeller's inspection before the next arming.
//!
//! **The zero-reply rule waits for the whole ladder** ([`SpeedLoop::still_too_long`]): motor.rs
//! counts its zeros from the throttle's rise, which every attempt makes again from zero, and judges
//! none at zero throttle; during a spin-up its limit is 6.6 s ([`LADDER_US`]), three attempts of
//! 2 s and the two pauses between, more than any one attempt lasts -- 2.1 s at most, a hold's 0.1 s
//! included -- so that the attempts, which end first, are the ones to judge the zeros. With the
//! rule's own 0.5 s, it and an attempt that fails at 0.5 s of zeros would race within a
//! millisecond, on two clocks.
//!
//! ## The loop
//!
//! The set point moves toward the target by `ramp_up_rpm_per_s` or `ramp_down_rpm_per_s` × the
//! pass's time, and the throttle is `feed_forward` × the set point + `kp` × the error + the
//! integral, rounded, between 1 and the ceiling -- after a spin-up, no higher than 252 until its
//! 1,000 zero crosses. **The integral grows only while the throttle is inside those limits and
//! the motor reports a speed** ([`integrates`]): at a limit, as always, and while every reply
//! reads zero, so that a motor that stalls under the loop is not wound up against while
//! `no_rotation` takes its 0.5 s, which is the loop's again from the hand-over. With no fresh
//! reply the throttle stays where it was, the zero crosses are not counted, and `esc_silent`
//! decides about the silence.

/// **The band's floor**: at least this share of the speed the spin-up aims at...
pub const FLOOR_SHARE: f32 = 0.5;

/// ... and never below this electrical speed: about twice the fastest AM32's open-loop start
/// reported on the bench, 1,573 electrical RPM in a 50 ms mean, at throttles from 60 to 161.
pub const FLOOR_ELECTRICAL_RPM: f32 = 3_000.0;

/// **The band's ceiling**: at most this multiple of the speed aimed at.
pub const CEILING_SHARE: f32 = 2.0;

/// The speed held in the band this long hands the motor to the loop.
pub const HOLD_US: i64 = 100_000;

/// The hand-over's set point is the median of this many of the hold's latest replies.
pub const MEDIAN_OF: usize = 5;

/// **motor.rs's zero-reply rule**: every reply zero, the throttle above zero, for more than this
/// many ms stops the motor, `no_rotation` -- outside a spin-up ([`SpeedLoop::still_too_long`]).
pub const STILL_LIMIT_MS: u32 = 500;

/// Each attempt after the first starts this share of the start throttle higher...
pub const STEP_SHARE: f32 = 0.5;

/// ... this many times at most: twice the start throttle, the feed-forward throttle of the
/// band's ceiling.
pub const MAX_STEPS: u32 = 2;

/// **The attempts of a start**: the first at the start throttle, then one a step for each of
/// [`MAX_STEPS`]. `as usize` widens the `u32` in a constant's expression, where a conversion
/// function cannot run; `usize` as it sizes an array of the attempts' throttles.
pub const ATTEMPTS: usize = MAX_STEPS as usize + 1;

/// **An attempt's first 0.25 s**: its zeros count nothing, as AM32 steps a still rotor blindly and
/// a heavy one's replies read zero until it turns at 153 RPM -- the toroid's good start's from
/// about 0.33 s.
pub const ATTEMPT_GRACE_US: i64 = 250_000;

/// **AM32 has given the attempt up**: every reply zero, or none, this long after its first
/// [`ATTEMPT_GRACE_US`] and since its last sign of turning. The start at 200 had a reply above
/// zero in every 50 ms line; the failed ones replied zero steadily once AM32 had given up.
pub const GIVEN_UP_US: i64 = 250_000;

/// **A sign of turning**: replies above zero, with no zero or silence between, for this long. A
/// reading lasts at least one commutation, 8 to 11 ms near the slowest AM32's reply carries; a
/// garbled one lasts a frame, 0.25 to 2 ms at 4,000 to 500 frames a second.
pub const TURNING_RUN_US: i64 = 5_000;

/// **An attempt that holds no speed this long has failed**, scattered replies or not -- unless a
/// hold is under way then, which gets its [`HOLD_US`].
pub const ATTEMPT_US: i64 = 2_000_000;

/// **Zero throttle this long after a failed attempt**, the ESC armed, before the next; and before
/// the first, after `throttle`, when the open loop left a throttle above zero.
pub const PAUSE_US: i64 = 300_000;

/// **The ladder's length, every attempt run to its time limit**, and the two pauses between them,
/// 6.6 s (`as i64`: 3 fits). During a spin-up motor.rs's zero-reply rule waits this long: more than
/// any one attempt lasts, [`ATTEMPT_US`] and a hold's [`HOLD_US`] at most, as each attempt's rise
/// from zero throttle starts that rule's count afresh.
pub const LADDER_US: i64 = ATTEMPTS as i64 * ATTEMPT_US + (ATTEMPTS as i64 - 1) * PAUSE_US;

/// **The highest throttle an attempt sends**: AM32's input, the throttle + 47, stays under 300,
/// where its stuck-rotor rule allows a start 100 blind steps, 2.25 s, rather than the 10 it allows
/// from 300 up (the module's comment). The loop stays at it or below after a spin-up, until
/// [`CLEARING_CROSSES`].
pub const STEP_CEILING_THROTTLE: u16 = 252;

/// **AM32 forgets its blind steps after this many zero crosses** since its last, whatever its
/// input: the loop's throttle stays at or below [`STEP_CEILING_THROTTLE`] after a spin-up's
/// hand-over until the replies' speeds have made this many (the module's comment).
pub const CLEARING_CROSSES: f32 = 1_000.0;

/// AM32 commutates, and hears a zero cross, six times an electrical turn.
pub const CROSSES_PER_ELECTRICAL_TURN: f32 = 6.0;

/// **An attempt's throttle after `steps` steps**, attempt `steps + 1`: the start throttle raised
/// by [`STEP_SHARE`] of itself a step, [`MAX_STEPS`] at most; never above
/// [`STEP_CEILING_THROTTLE`] unless the start throttle itself is -- a supply under about 5 V --
/// and then never above it; never above the ceiling, `throttle_max`, as the start throttle never
/// is.
pub fn spin_up_throttle(start: u16, steps: u32, throttle_max: u32) -> u16 {
    let start = f32::from(start);
    let raised = (start * (1.0 + STEP_SHARE * steps.min(MAX_STEPS) as f32)).round();
    // `min` then `max`: down to the step's ceiling, then back up to the start throttle, so that a
    // start throttle above that ceiling is kept as it is and never lowered by a step.
    let stepped = raised.min(f32::from(STEP_CEILING_THROTTLE)).max(start);
    // The ceiling is at least 1 (supply.rs's `throttle_ceiling`); `max(1)` makes sure. `as u16`
    // then drops the fraction `round` already took off.
    let ceiling = throttle_max.max(1) as f32;
    stepped.min(ceiling) as u16
}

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

/// **Why a start attempt failed.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// AM32 gave it up: every reply zero, or none, for [`GIVEN_UP_US`] after the attempt's first
    /// [`ATTEMPT_GRACE_US`] and since its last sign of turning.
    GivenUp,
    /// No speed held in the band in [`ATTEMPT_US`], and none holding then.
    NotHeld,
}

/// **A start attempt that failed**, as the `no_rotation` warning says it. `Copy`: plain numbers,
/// handed out of the pass that judged it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FailedAttempt {
    /// Which attempt, from 1.
    pub attempt: usize,
    /// Its throttle, as its last pass sent it.
    pub throttle: u16,
    /// How long it ran, from its first pass to the one that judged it, in µs.
    pub ran_us: i64,
    /// Its last sign of turning, in µs from its first pass; `None` when it showed none.
    pub turned_us: Option<i64>,
    /// Why it failed.
    pub why: Failure,
}

/// **What the motor does in a pass.**
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Send this throttle; `limited` when the ceiling holds it down, the status line's
    /// `throttle_limited`. A spin-up's pause sends 0.
    Throttle { throttle: u16, limited: bool },
    /// No fresh reply: the throttle stays where it was.
    Keep,
    /// **A start attempt failed, and another follows**: zero throttle from this pass, for
    /// [`PAUSE_US`], then the next attempt at `next_throttle` -- the pass's ceiling allowing --
    /// and a `no_rotation` warning, [`attempt_failed_words`].
    AttemptFailed {
        failed: FailedAttempt,
        next_throttle: u16,
    },
    /// **The last attempt failed too**: stop the motor, `no_rotation`, its value the ms since the
    /// first attempt's first pass, `waited_ms`, then say a `no_rotation` warning,
    /// [`gave_up_words`], which names every attempt's throttle.
    GiveUp {
        waited_ms: i64,
        failed: FailedAttempt,
        throttles: [u16; ATTEMPTS],
    },
}

/// **Seconds from µs, to two decimals**, as the warnings print them: 550,000 is "0.55".
fn seconds(us: i64) -> String {
    format!("{:.2}", us as f64 / 1.0e6)
}

/// **A failed attempt in words**: "start attempt 1 of 3 at throttle 136 failed after 0.55 s, its
/// replies zero from 0.30 s on".
fn failed_words(failed: FailedAttempt) -> String {
    let why = match (failed.why, failed.turned_us) {
        (Failure::GivenUp, Some(turned_us)) => {
            format!("its replies zero from {} s on", seconds(turned_us))
        }
        (Failure::GivenUp, None) => "its replies zero throughout".to_string(),
        (Failure::NotHeld, _) => "no speed held".to_string(),
    };
    format!(
        "start attempt {} of {ATTEMPTS} at throttle {} failed after {} s, {why}",
        failed.attempt,
        failed.throttle,
        seconds(failed.ran_us)
    )
}

/// **The `no_rotation` warning of an attempt that another follows**: "start attempt 1 of 3 at
/// throttle 136 failed after 0.55 s, its replies zero from 0.30 s on: zero throttle for 0.3 s,
/// then attempt 2 at 204". Built only in the pass that judged the failure, as every warning's
/// words are.
pub fn attempt_failed_words(failed: FailedAttempt, next_throttle: u16) -> String {
    format!(
        "{}: zero throttle for {:.1} s, then attempt {} at {next_throttle}",
        failed_words(failed),
        PAUSE_US as f64 / 1.0e6,
        failed.attempt + 1
    )
}

/// **The `no_rotation` warning after the stop**: the last attempt's failure, then every
/// attempt's throttle -- "...: the motor did not start in 3 attempts, at throttle 136, 204 and
/// 252".
pub fn gave_up_words(failed: FailedAttempt, throttles: [u16; ATTEMPTS]) -> String {
    let mut listed = String::new();
    // `enumerate` pairs each throttle with its place: the first takes no separator, the last
    // "and", the others a comma.
    for (index, throttle) in throttles.iter().enumerate() {
        let separator = match index {
            0 => "",
            index if index + 1 == ATTEMPTS => " and ",
            _ => ", ",
        };
        listed.push_str(separator);
        listed.push_str(&throttle.to_string());
    }
    format!(
        "{}: the motor did not start in {ATTEMPTS} attempts, at throttle {listed}",
        failed_words(failed)
    )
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

/// **The spin-up's first throttle**: `feed_forward` × the speed aimed at, rounded to a DShot
/// step, at least 1 and at most the throttle ceiling, `throttle_max`.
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
/// speed, and every attempt fails.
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
    /// The speed is held: the loop takes over at this set point; the throttle held this pass; the
    /// motor's pole pairs, for the zero crosses the loop counts after.
    HandOver {
        set_point_rpm: f32,
        throttle: u16,
        limited: bool,
        pole_pairs: u32,
    },
    /// An attempt failed, and the pause before the next begins in this pass.
    Failed {
        failed: FailedAttempt,
        next_throttle: u16,
    },
    /// The pause goes on: zero throttle.
    Pausing,
    /// The last attempt failed.
    GaveUp {
        waited_ms: i64,
        failed: FailedAttempt,
        throttles: [u16; ATTEMPTS],
    },
}

/// **Where a spin-up's ladder stands.** `Copy`: plain numbers, read whole in a pass.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Rung {
    /// Before the first pass, which begins the first attempt -- or, with `zero_first`, after
    /// `throttle`, the pause before it.
    NotBegun { zero_first: bool },
    /// Attempt `attempt`, from 1, since its first pass.
    Attempt { attempt: usize, since_us: i64 },
    /// Zero throttle since `since_us`, after attempt `failed` failed -- or, `failed` 0, before the
    /// first, after `throttle`.
    Pause { since_us: i64, failed: usize },
}

/// **One spin-up**, from the `speed` that needs it to its hand-over or its last attempt's
/// failure: the speed it aims at and its band, fixed when it begins; when its first attempt
/// began; where its ladder stands; and, for the attempt under way, the run of replies in the band,
/// its signs of turning, and each attempt's throttle.
#[derive(Clone, Debug, PartialEq)]
struct SpinUp {
    aim_rpm: f32,
    floor_rpm: f32,
    ceiling_rpm: f32,
    /// The motor's pole pairs, handed to the loop at the hand-over.
    pole_pairs: u32,
    /// **The first attempt's first pass**: the spin-up counts its time from the passes, when the
    /// motor acts on it, not from when the command came, so that `speed` needs no clock. A
    /// give-up's value counts from it. `None` before it.
    first_attempt_us: Option<i64>,
    /// The attempt under way, or the pause after one -- or before the first.
    rung: Rung,
    /// The time of the first reply of the run of replies in the band; `None` while the latest is
    /// out of it or there is none.
    held_since_us: Option<i64>,
    /// The run's latest replies, a ring: `next` is where the next one goes, `filled` how many of
    /// the slots hold one of this run's, up to [`MEDIAN_OF`].
    latest_rpm: [f32; MEDIAN_OF],
    next: usize,
    filled: usize,
    /// **Since when the replies have read above zero**, with no zero or silence between; `None`
    /// while the latest reads zero, or there is none.
    above_zero_since_us: Option<i64>,
    /// **The attempt's last sign of turning**: the latest pass of a run above zero at least
    /// [`TURNING_RUN_US`] long; `None` before one.
    turned_us: Option<i64>,
    /// Each attempt's throttle as its latest pass sent it, 0 for one not yet made.
    throttles: [u16; ATTEMPTS],
}

impl SpinUp {
    /// A spin-up toward the lower of the lowest steady speed and the target; `zero_first` when the
    /// open loop left a throttle above zero, which a pause at zero ends before the first attempt.
    fn new(target_rpm: f32, lowest_steady_rpm: f32, pole_pairs: u32, zero_first: bool) -> SpinUp {
        let aim_rpm = target_rpm.min(lowest_steady_rpm);
        // A *tuple pattern* takes the pair apart into two names.
        let (floor_rpm, ceiling_rpm) = band(aim_rpm, pole_pairs);
        SpinUp {
            aim_rpm,
            floor_rpm,
            ceiling_rpm,
            pole_pairs,
            first_attempt_us: None,
            rung: Rung::NotBegun { zero_first },
            held_since_us: None,
            latest_rpm: [0.0; MEDIAN_OF],
            next: 0,
            filled: 0,
            above_zero_since_us: None,
            turned_us: None,
            throttles: [0; ATTEMPTS],
        }
    }

    /// **An attempt begins at `now_us`**, in the spin-up's first pass or after a pause: nothing of
    /// the last one's hold or signs of turning carries over. The first marks when the ladder's
    /// time began.
    fn begin_attempt(&mut self, attempt: usize, now_us: i64) {
        self.rung = Rung::Attempt {
            attempt,
            since_us: now_us,
        };
        if attempt == 1 {
            self.first_attempt_us = Some(now_us);
        }
        self.held_since_us = None;
        self.above_zero_since_us = None;
        self.turned_us = None;
    }

    /// **The signs of turning, in a pass at `now_us` with the latest reply's speed**: a reply
    /// above zero continues the run, or begins one, and a run [`TURNING_RUN_US`] long or more is
    /// a sign of turning in each of its passes; a zero, no reply, or a speed that is not a number
    /// -- `>` is false for a NaN -- ends the run.
    fn watch_turning(&mut self, now_us: i64, rpm: Option<f32>) {
        match rpm {
            Some(rpm) if rpm > 0.0 => {
                let above_zero_since_us = match self.above_zero_since_us {
                    Some(above_zero_since_us) => above_zero_since_us,
                    None => {
                        self.above_zero_since_us = Some(now_us);
                        now_us
                    }
                };
                if now_us - above_zero_since_us >= TURNING_RUN_US {
                    self.turned_us = Some(now_us);
                }
            }
            _ => self.above_zero_since_us = None,
        }
    }

    /// **Whether the attempt begun at `attempt_us` has failed by `now_us`**, and why: AM32 has
    /// given it up -- every reply zero, or none, for [`GIVEN_UP_US`], counted from the later of
    /// the end of its first [`ATTEMPT_GRACE_US`] and its last sign of turning -- or it has held
    /// no speed in [`ATTEMPT_US`] and is not holding one in this pass.
    fn failure(&self, now_us: i64, attempt_us: i64) -> Option<Failure> {
        let grace_over_us = attempt_us + ATTEMPT_GRACE_US;
        let still_from_us = match self.turned_us {
            Some(turned_us) => turned_us.max(grace_over_us),
            None => grace_over_us,
        };
        if now_us - still_from_us >= GIVEN_UP_US {
            return Some(Failure::GivenUp);
        }
        // **A hold under way gets its 0.1 s**: it hands over, or its first reply out of the band
        // ends it, and the attempt then fails in that same pass. `Some(_)` matches a hold whatever
        // its start, `_` binding nothing; the guard, `if` after the pattern, takes the `None` arm
        // only once the attempt's time is up, and the last arm answers otherwise.
        match self.held_since_us {
            Some(_) => None,
            None if now_us - attempt_us >= ATTEMPT_US => Some(Failure::NotHeld),
            None => None,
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
    /// no fresh one: in a pause, zero throttle until it is over, then the next attempt; in an
    /// attempt, hold its throttle, hand over, or judge it failed -- and then pause, or give up
    /// after the last.
    fn pass(&mut self, now_us: i64, rpm: Option<f32>, parameters: &LoopParameters) -> SpinUpNews {
        // **Which attempt, and since when.** A guard on the `Pause` arm takes it only once the
        // pause is over: the next attempt then begins in this pass and sends its throttle in it.
        let (attempt, attempt_us) = match self.rung {
            Rung::Attempt { attempt, since_us } => (attempt, since_us),
            // The first pass after `throttle`: the pause, zero throttle, from here, so that the
            // first attempt too rises from zero.
            Rung::NotBegun { zero_first: true } => {
                self.rung = Rung::Pause {
                    since_us: now_us,
                    failed: 0,
                };
                return SpinUpNews::Pausing;
            }
            // The first pass from zero throttle: the first attempt begins in it.
            Rung::NotBegun { zero_first: false } => {
                self.begin_attempt(1, now_us);
                (1, now_us)
            }
            Rung::Pause { since_us, failed } if now_us - since_us >= PAUSE_US => {
                self.begin_attempt(failed + 1, now_us);
                (failed + 1, now_us)
            }
            Rung::Pause { .. } => return SpinUpNews::Pausing,
        };
        self.watch_turning(now_us, rpm);
        // Under this pass's ceiling, which each INA226 result sets again.
        let start = start_throttle(
            parameters.feed_forward,
            self.aim_rpm,
            parameters.throttle_max,
        );
        // Attempt 1 is the start throttle, each next one a step higher: its steps, 0 to 2, the
        // attempt less one. `as u32` narrows the `usize`, whose value fits.
        let throttle = spin_up_throttle(start, (attempt - 1) as u32, parameters.throttle_max);
        self.throttles[attempt - 1] = throttle;
        // `u32::from` widens the `u16` with no cast, as no value is lost.
        let limited = u32::from(throttle) >= parameters.throttle_max;
        // A reply in the band, or none: the guard takes the `Some` arm only when the speed lies
        // between the floor and the ceiling; a speed outside, or no reply, starts the hold again.
        match rpm {
            Some(rpm) if rpm >= self.floor_rpm && rpm <= self.ceiling_rpm => {
                let held_since_us = match self.held_since_us {
                    Some(held_since_us) => held_since_us,
                    None => {
                        // A new run: none of the last run's replies counts in its median, and it
                        // fills the ring from its first slot, so that the slots its median reads,
                        // the first `filled`, are its own until it wraps.
                        self.held_since_us = Some(now_us);
                        self.filled = 0;
                        self.next = 0;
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
                        pole_pairs: self.pole_pairs,
                    };
                }
            }
            _ => self.held_since_us = None,
        }
        let why = match self.failure(now_us, attempt_us) {
            Some(why) => why,
            None => return SpinUpNews::Holding { throttle, limited },
        };
        // The last sign of turning, from the attempt's first pass.
        let turned_us = match self.turned_us {
            Some(turned_us) => Some(turned_us - attempt_us),
            None => None,
        };
        let failed = FailedAttempt {
            attempt,
            throttle,
            ran_us: now_us - attempt_us,
            turned_us,
            why,
        };
        match attempt < ATTEMPTS {
            true => {
                self.rung = Rung::Pause {
                    since_us: now_us,
                    failed: attempt,
                };
                SpinUpNews::Failed {
                    failed,
                    // The next attempt's steps are this one's number, 1 or 2.
                    next_throttle: spin_up_throttle(start, attempt as u32, parameters.throttle_max),
                }
            }
            false => {
                // The first attempt's first pass, which `begin_attempt` marked before any later
                // attempt could begin; this one's own stands in were it ever missing.
                let first_attempt_us = match self.first_attempt_us {
                    Some(first_attempt_us) => first_attempt_us,
                    None => attempt_us,
                };
                SpinUpNews::GaveUp {
                    waited_ms: (now_us - first_attempt_us) / 1000,
                    failed,
                    throttles: self.throttles,
                }
            }
        }
    }
}

/// **After a spin-up's hand-over, until AM32 has forgotten its blind steps, as far as the
/// replies tell**: the loop's throttle no higher than [`STEP_CEILING_THROTTLE`], while the
/// replies' speeds count the zero crosses since the hand-over up to [`CLEARING_CROSSES`] (the
/// module's comment).
#[derive(Clone, Copy, Debug, PartialEq)]
struct AfterSpinUp {
    /// The zero crosses counted since the hand-over.
    crosses: f32,
    /// The motor's pole pairs: an RPM is `pole_pairs` electrical turns a minute.
    pole_pairs: u32,
}

/// **The speed loop's state**: its set point, its integral, the spin-up while there is one, and
/// the hold on the throttle after it.
/// The target stays the motor's, given to each pass, as `speed` changes it.
#[derive(Clone, Debug, PartialEq)]
pub struct SpeedLoop {
    set_point_rpm: f32,
    integral: f32,
    /// `Some` from a `speed` that needs one until its hand-over; the set point is 0 meanwhile.
    spin_up: Option<SpinUp>,
    /// `Some` from a spin-up's hand-over until its zero crosses are counted.
    after_spin_up: Option<AfterSpinUp>,
}

impl SpeedLoop {
    /// **The loop off**: no set point, no integral, no spin-up and no hold after one -- after
    /// arming, a stop, `throttle` or `speed rpm=0`.
    pub fn off() -> SpeedLoop {
        SpeedLoop {
            set_point_rpm: 0.0,
            integral: 0.0,
            spin_up: None,
            after_spin_up: None,
        }
    }

    /// **The loop entered from the open loop** by a `speed` above zero, the motor's speed `rpm`
    /// from the latest fresh reply and `throttle` the throttle the open loop left: a motor turning
    /// between the lowest steady speed and the speed cap is taken at its speed, the integral 0; any
    /// other starts with a spin-up toward the lower of `lowest_steady_rpm` and `target_rpm`, the
    /// set point 0 until its hand-over -- and, with `throttle` above zero, after `throttle`, zero
    /// throttle for [`PAUSE_US`] before its first attempt.
    pub fn from_open_loop(
        rpm: Option<f32>,
        throttle: u16,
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
                after_spin_up: None,
            },
            _ => SpeedLoop {
                set_point_rpm: 0.0,
                integral: 0.0,
                spin_up: Some(SpinUp::new(
                    target_rpm,
                    lowest_steady_rpm,
                    pole_pairs,
                    throttle > 0,
                )),
                after_spin_up: None,
            },
        }
    }

    /// The set point, in RPM: 0 while the motor spins up.
    pub fn set_point_rpm(&self) -> f32 {
        self.set_point_rpm
    }

    /// Whether a spin-up is under way: an attempt, or a pause, between two or, after `throttle`,
    /// before the first.
    pub fn spinning_up(&self) -> bool {
        self.spin_up.is_some()
    }

    /// **motor.rs's zero-reply rule, decided**: whether every reply zero, the throttle above
    /// zero, for `still_ms` -- counted from the throttle's rise, or from the last reply above zero
    /// since -- stops the motor, `no_rotation`. More than [`STILL_LIMIT_MS`]; during a spin-up
    /// more than the whole ladder's [`LADDER_US`], so that its attempts, which fail on those zeros
    /// and end first, are the ones to judge them (the module's comment). The loop decides rather
    /// than motor.rs, so that the rule is tested here whole: motor.rs hands it the ms and acts on
    /// the answer.
    pub fn still_too_long(&self, still_ms: u32) -> bool {
        let limit_ms = match self.spin_up {
            // `as u32`: 6,600 fits.
            Some(_) => (LADDER_US / 1_000) as u32,
            None => STILL_LIMIT_MS,
        };
        still_ms > limit_ms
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
            // held, which the loop's next pass works out again; and the hold after a spin-up
            // begins, its zero crosses counted from here.
            SpinUpNews::HandOver {
                set_point_rpm,
                throttle,
                limited,
                pole_pairs,
            } => {
                self.spin_up = None;
                self.set_point_rpm = set_point_rpm;
                self.integral = f32::from(throttle) - parameters.feed_forward * set_point_rpm;
                // A throttle held above 252 -- a supply under about 5 V -- had AM32's input at 300
                // or more all through the start, where AM32 would already have cut the motor
                // after 10 blind steps: no hold, which would only pull the throttle down.
                self.after_spin_up = match throttle > STEP_CEILING_THROTTLE {
                    true => None,
                    false => Some(AfterSpinUp {
                        crosses: 0.0,
                        pole_pairs,
                    }),
                };
                Step::Throttle { throttle, limited }
            }
            // The pause's zero throttle; the spin-up stays, as its next attempt follows.
            SpinUpNews::Failed {
                failed,
                next_throttle,
            } => Step::AttemptFailed {
                failed,
                next_throttle,
            },
            SpinUpNews::Pausing => Step::Throttle {
                throttle: 0,
                limited: false,
            },
            SpinUpNews::GaveUp {
                waited_ms,
                failed,
                throttles,
            } => Step::GiveUp {
                waited_ms,
                failed,
                throttles,
            },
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
        let ceiling = self.ceiling(rpm, elapsed_s, parameters.throttle_max);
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

    /// **This pass's ceiling**: `throttle_max`, and after a spin-up no higher than
    /// [`STEP_CEILING_THROTTLE`] until the zero crosses since its hand-over pass
    /// [`CLEARING_CROSSES`]. This pass's crosses are counted first, `elapsed_s` at the lower of
    /// the reply's speed and the set point: a garbled reply, read far above the motor's speed,
    /// counts for no more than the speed the loop asks.
    fn ceiling(&mut self, rpm: f32, elapsed_s: f32, throttle_max: u32) -> f32 {
        let throttle_max = throttle_max as f32;
        let set_point_rpm = self.set_point_rpm;
        // `as_mut` lends the hold inside the `Option`, to count in place.
        let after_spin_up = match self.after_spin_up.as_mut() {
            Some(after_spin_up) => after_spin_up,
            None => return throttle_max,
        };
        // A speed above zero counts, at most the set point; zero, or a speed that is not a
        // number, for which `>` is false, counts nothing. `max`: never below zero.
        let counted_rpm = match rpm > 0.0 {
            true => rpm.min(set_point_rpm).max(0.0),
            false => 0.0,
        };
        let electrical_turns = counted_rpm * after_spin_up.pole_pairs as f32 / 60.0 * elapsed_s;
        after_spin_up.crosses += CROSSES_PER_ELECTRICAL_TURN * electrical_turns;
        if after_spin_up.crosses > CLEARING_CROSSES {
            self.after_spin_up = None;
            return throttle_max;
        }
        throttle_max.min(f32::from(STEP_CEILING_THROTTLE))
    }
}
