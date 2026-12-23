//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The tower's bus and its owner thread**: the SDP810 in the wake and the
//! QMI8658C under the motor's seat, on I2C1 at 384 kHz (doc/pinmap.md, "The
//! SDP810" and "The QMI8658C"; doc/protocol.md, "Analysis", the wake's
//! pressure and vibration rows). The parts' own commands are in
//! [`crate::drivers::sdp810`] and [`crate::drivers::qmi8658`]; this module
//! keeps the timing rules and publishes what they read into
//! [`crate::readings`].
//!
//! ## One thread owns the bus
//!
//! Its thread, `tower`, runs on core 1, the measurement's (crate::cores), at
//! priority 19, under the DShot line's (20) and above the microphones' (10),
//! and makes the bus itself ([`bus::spawn_owner`]), so that the bus's
//! interrupt is core 1's too, as the internal bus's owner does
//! ([`crate::sensors`]). The Wi-Fi, the card and the web server are on core
//! 0 and never preempt it. On core 1 the cell's reads, which turn the
//! interrupts off for a few microseconds a bit, can delay its interrupt by as
//! much (a thing to watch on the bench).
//! **Its transfers are its own**, not ESP-IDF's master driver's: one
//! interrupt and one task notification each, written into the controller at
//! once ([`TowerBus`]; drivers/tower_bus.rs says why: firmware 0.7.0, on the
//! master driver, lost 13 % of the vibration samples on two cores, most
//! likely to the driver's critical sections, each a spinlock there, which
//! the board has still to confirm). Each poll's and burst's time, call to
//! return, and each gap between two are summed for their means over ten
//! seconds, the status's and `sensor`'s, beside the longest of each; and the
//! thread measures what a critical section costs on its core once, as it
//! starts ([`tower_bus::critical_section_costs`]).
//! **It never prints**: a console line can block, and every microsecond counts
//! here. What it has to say goes to [`take_warnings`], which the main loop
//! prints, and into [`Status`], which the probes read.
//!
//! ## The vibration sensor: polled, each sample read once and whole
//!
//! No interrupt line: the thread polls the sample counter's low byte, back to
//! back, and when it steps reads that sample in one burst of 6 bytes. Its
//! [`Counter`] keeps protocol.md's rules:
//!
//! - **The count**: the poll's byte, extended by the board's clock to the full
//!   count, as the byte wraps every 136 ms; anchored at the start to the chip's
//!   own 24-bit counter, so that a recording's counter channel is the chip's.
//! - **A step of more than one** counts the samples between as lost.
//! - **The overtaken rule**: a burst must end before the next update, which
//!   would mix two samples. A step's earliest moment is the later of the last
//!   poll that missed it, at the moment that poll's byte was loaded (75 µs
//!   after its call, at 384 kHz), and the previous step's earliest moment plus
//!   the rule's constant for each step; a burst that ends more than the
//!   constant after its step's earliest moment is dropped, and counted lost.
//! - **The constant is the measured period less 2 µs**, not protocol.md's
//!   fixed 531: revision 0.9 of the datasheet allows the rate ±5 %, up to
//!   1,974 Hz, a period of 507 µs, for which 531 would accept mixed bursts.
//!   Until the period is measured the constant is 505 µs, and no sample is
//!   kept: the stream keeps its samples once its turn-on is over and half a
//!   second of steps has measured the period.
//! - **Nothing between a poll and its burst**: the SDP810's reads, and any
//!   other transaction, go straight after a burst, and only when the burst
//!   left room for one more before the next sample's burst must end
//!   ([`room_after_burst`]); otherwise after the next burst. While the
//!   stream starts and keeps no sample, they also go after a poll that found
//!   nothing, as its counter may then stand still for the gyroscope.
//! - **Nor any work of the thread's own between two polls**: the status,
//!   published once a second ([`Tower::publish`]), and a recording asked for
//!   or overdue go in the same place, straight after a burst; the status only
//!   after a burst that no wake's read or step follows, with room for
//!   [`PUBLISH_CPU_US`], or after the first such burst once it is
//!   [`PUBLISH_FORCED_US`] late. Between two polls a pause of that size lets
//!   a step go unseen for as long, and its burst ends late, overtaken;
//!   straight after a burst the next step is still most of a period away.
//!   The bench's longest gap between transactions, 211-222 µs in every ten
//!   seconds, and the telemetry lines flagged `vibration_lost` in one and the
//!   same twentieth of the second, 26 of 68 in 413 s and all 5 with the motor
//!   disarmed, were taken for the status, published then after whichever
//!   transaction came first.
//!
//! ## The wake probe: an exact mean, a whole number of reads a line
//!
//! The SDP810 averages until read, exactly while the reads come at most 25 ms
//! apart. The thread reads it on the telemetry line's grid, which the main
//! loop publishes ([`telemetry_grid`]): n reads a line, n the fewest that keep
//! them at most 20 ms apart (3 at 50 ms), the last [`READ_LEAD_US`] before the
//! line, so that every line's `wake_pa` is the mean of the same number of
//! reads, covering its period evenly.
//!
//! ## The blocks: sums here, the watch's levels and the ceiling's on the main loop
//!
//! Every sample kept also goes, in the stand's axes, into the sums of its
//! 50 ms block, the experiment crate's vibration.rs [`Accumulator`]: a few
//! integer additions, nothing else. A block closed, after the burst of the
//! sample that closed it, goes to the main loop in a few stores, through a
//! [`Handover`] that takes no lock and allocates nothing. **The arithmetic
//! runs on the main loop**: each block's level on each axis, for the watch's
//! vibration rule, and the ceiling's level over the last 0.5 s, its loudest
//! block left out on each axis, for motor.rs's `vibration_limit_g`
//! (protocol.md, "The watch" and "Limits"), worked out by the crate's
//! [`Levels`] as the main loop reads them ([`take_blocks`],
//! [`ceiling_window`]). Firmware 0.6.0 worked them out here, straight after
//! the burst that closed a block, and its dry runs lost about one sample a
//! block more than 0.5.0's: 242 a 10 s dwell, the median, against 29
//! (vibration.rs, "Two halves, and why"); why that work cost samples is
//! inferred, not measured ([`levelled`]). **Only kept samples go in**: a
//! sample lost, overtaken or unread adds nothing, and the lost-sample
//! counter's jumps of 256 when a poll's byte is misread are counts, never
//! values; one wild sample, a corrupt byte of a burst, lands in one block,
//! which the ceiling leaves out and the watch's 0.5 s outlasts (vibration.rs
//! says why).
//!
//! ## The recording
//!
//! A [`Vibration`] handle, kept by the recorder as each microphone's is,
//! lends a PSRAM buffer to the thread for one window; the thread fills it
//! with the samples whose moment falls in the window, then hands it back with
//! its WAV header written (protocol.md, "Vibration").

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Duration;

use esp_idf_svc::hal::i2c::I2c;

// The sensor's axes in the stand's, the rule config.json's text is read by, and stand.md's set:
// crates/experiment's axes.rs, where `cargo test` runs them on the desktop.
use experiment::axes::{Axes, FIXED_AXES};
// The 50 ms blocks and the ceiling's 0.5 s, crates/experiment's vibration.rs, tested there: the
// sums kept here, the hand-over to the main loop, and the levels worked out there.
use experiment::vibration::{Accumulator, Handover, Levels, Published, WindowLevel, BLOCK_US, HANDOVER_BLOCKS};
use experiment::VibrationBlock;

use crate::channels::{self, Receiver, SyncSender, TrySendError};
use crate::cores;
use crate::drivers::bus::{self, Owner};
use crate::drivers::qmi8658::{self, Found};
use crate::drivers::sdp810::{self, Reading};
use crate::drivers::tower_bus::{self, TowerBus};
use crate::lines;
use crate::placement::{self, Stack};
use crate::psram::Block;
use crate::readings::{self, VibrationSums, WakeSums};
use crate::wav;

// --- the numbers ---------------------------------------------------------------

/// The probe's names for the tower's parts.
pub const PARTS: [&str; 2] = ["sdp810", "qmi8658c"];

/// **The thread's FreeRTOS priority: 19**, under the DShot line's 20 on the
/// same core, core 1, above the microphones' 10. A microphone thread runs
/// while this one waits on the bus, which is most of the time.
const PRIORITY: u8 = 19;

const STACK_BYTES: usize = 10 * 1024;

/// How often a part that is not answering is looked for again.
const RETRY_US: i64 = 1_000_000;

/// **`vibration_silent`**: its counter still this long (protocol.md).
const SILENT_US: i64 = 100_000;

/// During the turn-on the counter may wait for the gyroscope: longer then.
const TURN_ON_SILENT_US: i64 = 300_000;

/// **When a poll's byte is loaded into the chip's shift register**: no sooner
/// than this after the poll's call. START, the address and the register, a
/// repeated START and the address again come first: 29 bit-times at the
/// tower bus's 2.6 µs a bit (drivers/tower_bus.rs), 75.4 µs, rounded down, as
/// a lower bound must be.
const LATCH_AFTER_CALL_US: i64 = 75;

/// And no later than this before the poll's return: the data byte and the
/// STOP still to come, 10.5 bit-times, 27.3 µs, rounded down.
const LATCH_BEFORE_RETURN_US: i64 = 27;

/// The rule's constant until the period is measured: under the fastest
/// period revision 0.9's ±5 % allows (1,974 Hz, 507 µs).
const PROVISIONAL_RULE_US: i64 = 505;

/// The rule's constant is the measured period less this.
// ASSUMPTION: a sample's data registers change no earlier than its counter
// steps; neither revision of the datasheet says which comes first. A look at
// bring-up settles it: DRDY on INT2 (revision A drives it as configured
// here, revision 0.9 needs INT2 enabled in CTRL1) on a logic analyser beside
// SDA and SCL. If the polls see the step more than a couple of µs after
// DRDY rises, widen this margin by that much.
const RULE_MARGIN_US: i64 = 2;

/// Before its period is measured, the counter is extended with the nominal
/// one, 1,880 samples a second, in ns: ±5 % off it, a second without a poll
/// still lands on the right count.
const NOMINAL_PERIOD_NS: i64 = 531_915;

/// Steps measured before the period counts as known: about half a second.
const MEASURED_STEPS: u64 = 940;

/// A step's moment is the middle of the time it may have happened in; only
/// steps found within this long of the poll before them measure the period.
const MEASURE_INTERVAL_MAX_US: i64 = 300;

/// Failed transactions in a row, in a running stream, before the bus is
/// clocked free and an `i2c` warning names the part.
const FAILURES_BEFORE_RECOVERY: u32 = 3;

/// **The wake's reads**: the last of a line this long before it, so that it
/// is in before the main loop prints the line.
const READ_LEAD_US: i64 = 2_000;

/// At most this far apart: n reads a line is the fewest that keep to it.
const READ_SPACING_MAX_US: i64 = 20_000;

/// A read may go this long before its due time, after a burst with room for
/// it, and is taken after the first burst past this long after it, room or
/// not: a read late by a millisecond still makes its line.
const READ_EARLY_US: i64 = 500;
const READ_FORCED_US: i64 = 1_000;

/// The line's period until the main loop publishes its grid.
const DEFAULT_LINE_PERIOD_US: i64 = 50_000;

/// **`wake_silent`**: no good read for 1 s restarts the stream; no good read
/// for 1 s more says so (protocol.md).
const WAKE_SILENT_US: i64 = 1_000_000;

/// **What a transaction may take, for [`room_after_burst`]**, in µs at
/// 384 kHz, 2.6 µs a bit, rounded up: a poll (4 bytes, 40 bit-times), a
/// burst (9 bytes, 85 bit-times), and the gap the bus's code and the thread
/// leave between two transactions, generously.
const POLL_BUS_US: i64 = 104;
const BURST_BUS_US: i64 = 221;
const GAP_ALLOWANCE_US: i64 = 60;

/// The bus time of an SDP810 short read (4 bytes, 38.5 bit-times), and of a
/// 2-byte command (3 bytes, 29.5 bit-times), at 384 kHz, rounded up.
const SDP_READ_BUS_US: i64 = 101;
const SDP_COMMAND_BUS_US: i64 = 77;

/// The wake probe's start-up steps wait after bursts for room for a command;
/// this long past their due time, they go after the next burst regardless.
/// Its once-a-second retry while it is unplugged is a command that is not
/// acknowledged, short enough never to cost a vibration sample.
const SDP_STEP_FORCED_US: i64 = 20_000;

/// **A recording's buffer**: 30 s at up to 2,100 samples a second, 8 bytes a
/// frame after the 512-byte header: about 0.5 MB of PSRAM.
const CAPACITY_FRAMES: u32 = 63_000;

/// Bytes of one frame in the file: x, y, z and the counter's low 16 bits.
const FRAME_BYTES: usize = 8;

/// A recording whose window ended this long ago without a sample past it is
/// handed back as it stands.
const RECORDING_PATIENCE_US: i64 = 500_000;

/// The status is published this often.
const PUBLISH_US: i64 = 1_000_000;

/// **What publishing the status may take**, for [`room_after_burst`], in µs.
// ASSUMPTION: an estimate, not a measurement. The status touches no bus, but
// its code runs once a second, so it is likely fetched from the flash anew
// each time, through a cache that the faster loops have refilled since: the
// bench's longest gap between transactions, 211-222 µs, when the status was
// still counted in it, is taken for it, the gap itself included. A logic
// analyser settles it: the pause after one burst each second (bringup.md).
// From about 250 µs, the status costs samples even after a burst, at some
// rates (computed with the simulation in the tests below).
const PUBLISH_CPU_US: i64 = 200;

/// The status waits for a burst with room for it this long at most; then it
/// goes after the next burst, room or not, which still leaves the next step
/// most of a period away. A probe's status a few milliseconds late changes
/// nothing.
const PUBLISH_FORCED_US: i64 = 20_000;

/// At most one `wake_full_scale` or `vibration_full_scale` a second.
const FULL_SCALE_WARNING_US: i64 = 1_000_000;

/// Microseconds since boot, as every line carries them.
fn now_us() -> i64 {
    lines::now_us()
}

// --- the counter and its rule ---------------------------------------------------

/// What a poll of the counter's low byte showed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seen {
    /// The same byte as before: no new sample.
    Same,
    /// A new sample: its full count, and how far the count moved, 1 unless
    /// samples were missed between two polls.
    Step { count: u64, steps: u64 },
}

/// What the rule made of a burst.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Judged {
    /// It ended before the next update could reach it: its sample's moment,
    /// the middle of the time the step may have happened in.
    Clean { sample_us: i64 },
    /// It may have ended after the next update: dropped, and lost.
    Overtaken,
}

/// A step a poll found, its burst not yet judged.
#[derive(Clone, Copy)]
struct Pending {
    steps: u64,
    /// The finding poll's call.
    call_us: i64,
    /// The step happened after this (the missed poll's byte loaded) and no
    /// later than this (the finding poll's byte loaded).
    after_us: i64,
    before_us: i64,
}

/// **The sample counter as the tower's thread follows it**: each poll's byte
/// extended to the full count, each step's moment, the period, and the
/// overtaken rule. No hardware: the tests drive it with simulated polls.
pub struct Counter {
    /// The newest count seen, and the call of the poll that first saw it.
    count: u64,
    seen_call_us: i64,
    /// The newest poll that still saw the count before the newest one: its
    /// call. Its byte was loaded at least [`LATCH_AFTER_CALL_US`] later, and
    /// the next step came after that.
    missed_call_us: Option<i64>,
    /// The newest step's earliest moment by the rule.
    earliest_us: Option<i64>,
    pending: Option<Pending>,
    /// Whether steps now measure the period, and the first and newest
    /// measured: (count, moment).
    measuring: bool,
    first_measured: Option<(u64, i64)>,
    last_measured: Option<(u64, i64)>,
    /// The newest step's moment.
    last_step_us: i64,
}

impl Counter {
    /// A counter anchored at the chip's own count, read by a transaction
    /// called at `call_us`: that read is the first poll to have missed the
    /// next step.
    pub fn new(count: u64, call_us: i64) -> Counter {
        Counter {
            count,
            seen_call_us: call_us,
            missed_call_us: Some(call_us),
            earliest_us: None,
            pending: None,
            measuring: false,
            first_measured: None,
            last_measured: None,
            last_step_us: call_us,
        }
    }

    /// The newest count, for the tests.
    #[cfg(test)]
    pub fn count(&self) -> u64 {
        self.count
    }

    /// The newest step's moment, or the anchor's.
    pub fn last_step_us(&self) -> i64 {
        self.last_step_us
    }

    /// From now on, steps measure the period: after the turn-on, whose
    /// samples may not come at the chip's steady rate.
    pub fn start_measuring(&mut self) {
        self.measuring = true;
    }

    /// **The period, in ns**, once [`MEASURED_STEPS`] steps have measured it:
    /// the time between the first and the newest measured step over the
    /// steps between them. Each moment is within about ±60 µs, so after half
    /// a second the period is within about 0.15 µs, and better with every step.
    pub fn period_ns(&self) -> Option<i64> {
        let (Some((first_count, first_us)), Some((last_count, last_us))) = (self.first_measured, self.last_measured) else {
            return None;
        };
        let steps = last_count - first_count;
        if steps < MEASURED_STEPS {
            return None;
        }
        Some((last_us - first_us) * 1000 / steps as i64)
    }

    /// The measured rate, in samples a second.
    pub fn rate_hz(&self) -> Option<f32> {
        match self.period_ns() {
            Some(period) if period > 0 => Some((1.0e9 / period as f64) as f32),
            _ => None,
        }
    }

    /// **The rule's constant**, in µs: the measured period less
    /// [`RULE_MARGIN_US`], or [`PROVISIONAL_RULE_US`] before it is measured.
    pub fn rule_us(&self) -> i64 {
        match self.period_ns() {
            Some(period) => period / 1000 - RULE_MARGIN_US,
            None => PROVISIONAL_RULE_US,
        }
    }

    /// **A poll's byte**, from a transaction called at `call_us` that
    /// returned at `return_us`.
    pub fn poll(&mut self, byte: u8, call_us: i64, return_us: i64) -> Seen {
        // `as u8` keeps the count's low byte; `wrapping_sub` steps across
        // 255 to 0 as the chip's byte does.
        let delta = byte.wrapping_sub(self.count as u8) as u64;
        if delta == 0 {
            self.missed_call_us = Some(call_us);
            return Seen::Same;
        }
        let steps = delta + 256 * self.wraps(delta, call_us);
        let after_us = match self.missed_call_us {
            Some(call) => call + LATCH_AFTER_CALL_US,
            None => self.seen_call_us + LATCH_AFTER_CALL_US,
        };
        let before_us = return_us - LATCH_BEFORE_RETURN_US;
        self.count += steps;
        self.seen_call_us = call_us;
        let middle_us = (after_us + before_us) / 2;
        self.last_step_us = middle_us;
        if self.measuring && before_us - after_us <= MEASURE_INTERVAL_MAX_US {
            if self.first_measured.is_none() {
                self.first_measured = Some((self.count, middle_us));
            }
            self.last_measured = Some((self.count, middle_us));
        }
        self.pending = Some(Pending { steps, call_us, after_us, before_us });
        Seen::Step { count: self.count, steps }
    }

    /// **Whole wraps of the byte** beyond its own step since the count was
    /// last seen, from the time gone by: the nearest whole number, never
    /// negative. 0 while polls come often, as they do.
    fn wraps(&self, delta: u64, call_us: i64) -> u64 {
        let period_ns = match self.period_ns() {
            Some(period) => period,
            None => NOMINAL_PERIOD_NS,
        };
        let predicted = (call_us - self.seen_call_us) * 1000 / period_ns;
        let excess = predicted - delta as i64;
        // `div_euclid` rounds towards minus infinity, so adding half of 256
        // first rounds to the nearest, negative excesses included.
        let wraps = (excess + 128).div_euclid(256);
        match wraps > 0 {
            true => wraps as u64,
            false => 0,
        }
    }

    /// **The rule, for the burst of the step the last poll found**, which
    /// returned at `burst_return_us`; called for a failed burst too, as its
    /// step still moves the earliest moments on.
    pub fn judge(&mut self, burst_return_us: i64) -> Judged {
        let Some(pending) = self.pending.take() else {
            return Judged::Overtaken;
        };
        let rule = self.rule_us();
        let from_poll = match self.missed_call_us {
            Some(call) => Some(call + LATCH_AFTER_CALL_US),
            None => None,
        };
        let from_previous = match self.earliest_us {
            Some(earliest) => Some(earliest + pending.steps as i64 * rule),
            None => None,
        };
        let earliest = match (from_poll, from_previous) {
            (Some(poll), Some(previous)) => Some(poll.max(previous)),
            (Some(poll), None) => Some(poll),
            (None, Some(previous)) => Some(previous),
            (None, None) => None,
        };
        // The poll that found this step saw its count: it missed the next one.
        self.missed_call_us = Some(pending.call_us);
        let Some(earliest) = earliest else {
            return Judged::Overtaken;
        };
        self.earliest_us = Some(earliest);
        match burst_return_us - earliest > rule {
            true => Judged::Overtaken,
            false => Judged::Clean { sample_us: (pending.after_us + pending.before_us) / 2 },
        }
    }

    /// How long ago, at `now_us`, the newest step's earliest moment was: the
    /// age [`room_after_burst`] weighs.
    pub fn age_us(&self, now_us: i64) -> i64 {
        match self.earliest_us {
            Some(earliest) => now_us - earliest,
            None => i64::MAX,
        }
    }
}

/// **Whether a transaction of `bus_us` on the bus fits straight after a
/// burst** whose step's earliest moment was `age_us` ago: if the next step
/// came at once, the transaction, a poll and a burst, with a gap before each,
/// must still end within twice the rule's constant of this step's earliest
/// moment, or the next burst would be dropped.
///
/// The age is `i64::MAX` before the counter's first step
/// ([`Counter::age_us`]): `saturating_add` stops at that largest value
/// instead of wrapping round to a negative one, so it leaves no room. A plain
/// `+` would panic there in a debug build and wrap to "room" in a release
/// one.
pub fn room_after_burst(age_us: i64, bus_us: i64, rule_us: i64) -> bool {
    let busy_us = bus_us + POLL_BUS_US + BURST_BUS_US + 3 * GAP_ALLOWANCE_US;
    age_us.saturating_add(busy_us) <= 2 * rule_us
}

/// **Whether the status is published straight after this burst**, at
/// `now_us`, its step's earliest moment `age_us` ago: not before it is due at
/// `due_us`; then after a burst with room for [`PUBLISH_CPU_US`], as if it
/// were a transaction of that length; and once it is [`PUBLISH_FORCED_US`]
/// late, after this burst whatever its room. Never between two polls, nor
/// after a wake's read: the thread calls this only after a burst that no
/// read or step of the wake follows ([`Tower::after_burst`]).
pub fn publish_now(now_us: i64, due_us: i64, age_us: i64, rule_us: i64) -> bool {
    if now_us < due_us {
        return false;
    }
    if now_us >= due_us + PUBLISH_FORCED_US {
        return true;
    }
    room_after_burst(age_us, PUBLISH_CPU_US, rule_us)
}

// --- the wake's schedule ---------------------------------------------------------

/// **The telemetry line's grid**, as the main loop last published it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub next_line_us: i64,
    pub period_us: i64,
}

/// The grid the main loop publishes, `None` before its first line.
static GRID: Mutex<Option<Grid>> = Mutex::new(None);

/// **The main loop's line grid**, published at each telemetry line: the
/// next line's moment and the period. The wake's reads follow it.
pub fn telemetry_grid(next_line_us: i64, period_us: i64) {
    let grid = Grid { next_line_us, period_us: period_us.max(1) };
    match GRID.lock() {
        Ok(mut published) => *published = Some(grid),
        Err(poisoned) => *poisoned.into_inner() = Some(grid),
    }
}

/// The grid in use: the main loop's, or a 50 ms one of the thread's own.
fn grid_in_use(own_start_us: i64) -> Grid {
    let published = match GRID.lock() {
        Ok(published) => *published,
        Err(poisoned) => *poisoned.into_inner(),
    };
    match published {
        Some(grid) => grid,
        None => Grid { next_line_us: own_start_us, period_us: DEFAULT_LINE_PERIOD_US },
    }
}

/// **Reads a line**: the fewest that keep them at most 20 ms apart, at least
/// one: 3 at 50 ms, 2 at 40 and 30, 1 at 20 and below.
pub fn reads_per_line(period_us: i64) -> i64 {
    ((period_us + READ_SPACING_MAX_US - 1) / READ_SPACING_MAX_US).max(1)
}

/// **The first read due after `after_us`.** The reads lie on a lattice: the
/// n of each line equally spaced, the last [`READ_LEAD_US`] before it, so
/// read q is due at `line − lead + ⌊q × period ÷ n⌋` for any whole q, and every
/// line's period holds exactly n of them.
pub fn next_read_due(grid: Grid, after_us: i64) -> i64 {
    let reads = reads_per_line(grid.period_us);
    let base = grid.next_line_us - READ_LEAD_US;
    // The lattice point that starts the line period holding `after_us`, or
    // one before it; then forward to the first strictly after it.
    let mut q = (after_us - base).div_euclid(grid.period_us) * reads;
    loop {
        let due = base + (q * grid.period_us).div_euclid(reads);
        if due > after_us {
            return due;
        }
        q += 1;
    }
}

// --- the stand's axes -------------------------------------------------------------

/// **The axes in use**: config.json's `stand.vibration_axes`, set by the console
/// from its copy ([`use_axes`]), read by the thread as each recording begins;
/// stand.md's, [`FIXED_AXES`], until the card's config.json is read, and while
/// that member cannot be taken (console.rs says why). The type, its rule and
/// [`Axes::stand`], which turns each sample into the stand's axes, are
/// crates/experiment's.
static AXES: Mutex<Axes> = Mutex::new(FIXED_AXES);

/// **The axes from now on**: the next recording is written in them. They change
/// only between recordings: `config set` is refused while one runs, and in an
/// experiment.
pub fn use_axes(axes: Axes) {
    *locked(&AXES) = axes;
}

/// **The vibration sensor's axes**, config.json's `stand.vibration_axes`, as in
/// use ([`use_axes`]).
pub fn vibration_axes() -> Axes {
    *locked(&AXES)
}

// --- what a line carries ------------------------------------------------------------

/// **The RMS less the mean** of n samples from their sum and their squares'
/// sum, in counts: n² × variance = n × Σx² − (Σx)², exact in integers, then
/// one division. `None` under two samples.
pub fn rms_less_mean(samples: u64, sum: i64, square_sum: i64) -> Option<f64> {
    if samples < 2 {
        return None;
    }
    let count = samples as i128;
    let scaled = count * square_sum as i128 - (sum as i128) * (sum as i128);
    // Never negative in exact arithmetic; `max` guards a corrupted sum.
    Some(((scaled.max(0)) as f64 / (count * count) as f64).sqrt())
}

/// **`vibration_mg`**: the three axes' combined RMS, each less its mean, over
/// the samples between two looks at the sums, in mg. `None` under two samples.
pub fn vibration_mg(before: &VibrationSums, now: &VibrationSums) -> Option<f32> {
    let samples = now.samples.wrapping_sub(before.samples);
    let mut variance_sum = 0.0f64;
    for axis in 0..3 {
        let sum = now.sum[axis].wrapping_sub(before.sum[axis]);
        let square_sum = now.square_sum[axis].wrapping_sub(before.square_sum[axis]);
        let rms = rms_less_mean(samples, sum, square_sum)?;
        variance_sum += rms * rms;
    }
    Some((variance_sum.sqrt() * 1000.0 / qmi8658::COUNTS_PER_G as f64) as f32)
}

/// **`wake_pa`**: the mean of the reads between two looks at the sums, raw ÷
/// 60, in Pa. `None` with no read.
pub fn wake_pa(before: &WakeSums, now: &WakeSums) -> Option<f32> {
    let reads = now.reads.wrapping_sub(before.reads);
    if reads == 0 {
        return None;
    }
    let sum = now.raw_sum.wrapping_sub(before.raw_sum);
    Some((sum as f64 / reads as f64 / sdp810::COUNTS_PER_PA as f64) as f32)
}

/// **The main loop's side of a telemetry line**: the sums at the last line,
/// and this line's means from their growth.
pub struct LineSums {
    wake: WakeSums,
    vibration: VibrationSums,
}

/// What a line takes from the tower.
#[derive(Clone, Copy)]
pub struct LineValues {
    pub wake_pa: Option<f32>,
    pub vibration_mg: Option<f32>,
    /// **Each axis's mean over the line's period**, in counts, in the
    /// sensor's own axes: the acceleration the stand holds it at, gravity
    /// among it, which `sensor` shows in the stand's axes; `None` with no
    /// sample. The line itself does not print it.
    pub axes_mean_counts: Option<[f64; 3]>,
}

/// **Each axis's mean** over the samples between two looks at the sums, in
/// counts, the sensor's own axes; `None` with no sample.
pub fn axes_mean_counts(before: &VibrationSums, now: &VibrationSums) -> Option<[f64; 3]> {
    let samples = now.samples.wrapping_sub(before.samples);
    if samples == 0 {
        return None;
    }
    let mut means = [0.0f64; 3];
    for (axis, mean) in means.iter_mut().enumerate() {
        *mean = now.sum[axis].wrapping_sub(before.sum[axis]) as f64 / samples as f64;
    }
    Some(means)
}

impl LineSums {
    pub fn new() -> LineSums {
        LineSums { wake: WakeSums::new(), vibration: VibrationSums::new() }
    }

    /// This line's values, and the sums kept for the next.
    pub fn take(&mut self, wake: WakeSums, vibration: VibrationSums) -> LineValues {
        let values = LineValues {
            wake_pa: wake_pa(&self.wake, &wake),
            vibration_mg: vibration_mg(&self.vibration, &vibration),
            axes_mean_counts: axes_mean_counts(&self.vibration, &vibration),
        };
        self.wake = wake;
        self.vibration = vibration;
        values
    }
}

// --- the vibration's blocks, for the watch and the ceiling ------------------------------

/// **The closed blocks' sums on their way to the main loop**, the experiment crate's
/// [`Handover`]: the thread pushes each block it closes, a few stores and no lock
/// ([`Tower::take_sample`]), and the readers below take them out ([`levelled`]). Made once, by
/// [`spawn`], in PSRAM: its 8 KB are more than the internal RAM has to spare (crate::placement),
/// and nothing reaches it but plain loads and stores, a block's few every 50 ms. A `OnceLock` is
/// set once and read with one atomic load: `None` before `spawn`, with nothing to take.
static HANDOVER: OnceLock<&'static Handover> = OnceLock::new();

// **The hand-over never refuses a block on a running board**: the main loop takes every block
// waiting each time it reads `ceiling_window`, which console.rs's pass does every time, and the
// task watchdog restarts the board when the main loop goes main.rs's `WATCHDOG`, 3 s, without a
// pass. The bound is between two feeds, not two reads: a read early in one pass and the next late
// in the pass after can be two watchdog periods apart, 6 s, in which 120 blocks close, and one
// more at each end. Checked when the firmware compiles: `const _` names no value, and a failed
// `assert!` in it stops the build.
//
// Were a block refused all the same -- the main loop away longer, which happens only on a board
// the watchdog is restarting -- the blocks would part from 0.6.0's: the first look after it
// levels the oldest blocks waiting and publishes the window of the last of them, seconds old,
// which the ceiling judges once; the next block begins the window again, and the ceiling waits
// ten blocks for it.
const _: () = assert!(
    (HANDOVER_BLOCKS as u128) >= 2 * crate::WATCHDOG.as_micros() / BLOCK_US as u128 + 2,
    "the hand-over must hold every block that can close between two of the main loop's reads"
);

/// **The main loop's side of the blocks**: the crate's [`Levels`], the last ten blocks' sums for
/// the ceiling's window, and its [`Published`], the newest blocks' levels for the watch and the
/// ceiling's newest level. Fixed arrays, written in place.
struct Levelled {
    levels: Levels,
    published: Published,
}

/// **The blocks levelled**, behind a lock that only the main loop takes: the tower's thread never
/// does, so it never waits for it, nor lends it its priority. Made by [`spawn`] in PSRAM, as the
/// hand-over is, about 1.2 KB; `None` before, when every reader answers as if no block had closed.
static LEVELLED: Mutex<Option<Box<Levelled>>> = Mutex::new(None);

/// **Every block the thread has handed over since the last look, levelled**, then `read` on
/// them: each block taken out of the hand-over, oldest first, its levels and the ceiling's window
/// worked out by the crate's [`Levels::close`] and published. `None` before [`spawn`] made them.
///
/// **This is the vibration's arithmetic**, on the main loop's thread: 128-bit products, square
/// roots and divisions in software doubles, some 7,000 instructions a block through some 6 KB of
/// code, about 20 µs at the core's 360 MHz and up to a few hundred microseconds when that code
/// comes from the flash. Here a slow block costs no sample, as the tower's thread preempts the main
/// loop whenever its bus has finished. **So no caller may hold a lock the tower's thread takes** --
/// readings.rs's, which it takes for every sample, among them: it would wait for the arithmetic to
/// finish, with its priority lent to it, and lose samples as 0.6.0 did.
// ASSUMPTION: why the same work cost 0.6.0 about a sample a block is inferred, not measured. Its
// 20 µs alone would cost none: a simulation of the overtaken rule loses nothing to a pause after
// a burst of up to 150 to 300 µs, by the sensor's rate and the bus's gaps. But its code runs
// once every 50 ms, so the other threads have likely pushed it out of the caches in between, and
// each block fetches it from the flash again: some 96 lines of 64 bytes, each some 3.5 µs in the
// flash's DIO mode at 80 MHz, up to some 330 µs. The status's pause was taken for the same
// (`PUBLISH_CPU_US`). A logic analyser settles it, or 0.6.1's dry runs: their losses back near
// 0.5.0's, and `probe qmi8658c`'s longest gap between transactions back to the bus's own.
fn levelled<T>(read: impl FnOnce(&Levelled) -> T) -> Option<T> {
    let mut guard = locked(&LEVELLED);
    // `as_deref_mut` reaches through the `Option` and the `Box` to the value itself.
    let side = match guard.as_deref_mut() {
        Some(side) => side,
        None => return None,
    };
    if let Some(handover) = HANDOVER.get() {
        // `while let` takes the blocks one at a time until the hand-over has none waiting.
        while let Some(sums) = handover.take() {
            let closed = side.levels.close(sums);
            side.published.publish(closed);
        }
    }
    Some(read(side))
}

/// **The blocks closed since `seen`**, oldest first, at most the newest the crate keeps, and
/// `seen` moved on to the newest: an experiment's watch takes them each pass (crate::sequencer).
/// `Published` is `Copy`, a few hundred bytes: the closure copies it out, the lock is let go as
/// `levelled` returns, and the `Vec` is made from the copy. Never with a lock the tower's thread
/// takes held ([`levelled`]).
pub fn take_blocks(seen: &mut u64) -> Vec<VibrationBlock> {
    match levelled(|side| side.published) {
        Some(published) => published.take(seen),
        None => Vec::new(),
    }
}

/// The blocks closed since boot, for a run to take only those after its start. Never with a lock
/// the tower's thread takes held ([`levelled`]).
pub fn blocks_count() -> u64 {
    match levelled(|side| side.published.count()) {
        Some(count) => count,
        None => 0,
    }
}

/// **The ceiling's newest level and its count**, for motor.rs's `vibration_high`; `None` before
/// ten blocks have run. The main loop's pass reads it every time, which takes over every block
/// the thread has closed since the last pass; never with a lock the tower's thread takes held
/// ([`levelled`]).
pub fn ceiling_window() -> Option<(u32, WindowLevel)> {
    match levelled(|side| side.published.window()) {
        Some(window) => window,
        None => None,
    }
}

// --- what the thread tells the main loop --------------------------------------------

/// **The tower as its thread last published it**, once a second, for the
/// probes and the screen's checks.
#[derive(Clone)]
pub struct Status {
    /// Why the bus did not start, if it did not.
    pub bus_problem: Option<String>,
    pub sdp: sdp810::Health,
    pub qmi: qmi8658::Health,
    /// What a critical section cost on the thread's core, measured once as
    /// it started, for `sensor` (drivers/tower_bus.rs, "How to read it on the
    /// board").
    pub critical_sections: Option<tower_bus::CriticalSectionCosts>,
}

impl Status {
    /// Nothing published yet. A `const fn`, so that the shared copy below is
    /// built at compile time.
    const fn new() -> Status {
        Status { bus_problem: None, sdp: sdp810::Health::new(), qmi: qmi8658::Health::new(), critical_sections: None }
    }
}

static STATUS: Mutex<Status> = Mutex::new(Status::new());

/// Warnings waiting for the main loop: code and text.
static WARNINGS: Mutex<VecDeque<(&'static str, String)>> = Mutex::new(VecDeque::new());

/// At most this many warnings wait; older ones go first.
const WARNINGS_KEPT: usize = 16;

/// A lock taken even when poisoned: plain data, and a panic restarts the
/// board anyway ([`crate::readings::lock`] says why).
fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// The thread's warning, for the main loop to say.
fn warn(code: &'static str, text: String) {
    let mut waiting = locked(&WARNINGS);
    if waiting.len() >= WARNINGS_KEPT {
        waiting.pop_front();
    }
    waiting.push_back((code, text));
}

/// **The main loop's part**: say each warning the thread left, as a
/// `warning` line. Called every pass; nothing waits, most of the time.
pub fn take_warnings() {
    let waiting: Vec<(&'static str, String)> = locked(&WARNINGS).drain(..).collect();
    for (code, text) in waiting {
        lines::warning(code, &text);
    }
}

/// The status as last published.
pub fn status() -> Status {
    locked(&STATUS).clone()
}

/// **The screen's boot checks**: whether the SDP810 and the QMI8658C stream.
pub fn running() -> (bool, bool) {
    let status = locked(&STATUS);
    (status.sdp.streaming, status.qmi.streaming)
}

/// **The probe of one of [`PARTS`]**, from the status: the bus is never
/// touched for it.
pub fn probe(part: &str) -> Option<String> {
    let status = status();
    let now = now_us();
    if let Some(problem) = &status.bus_problem {
        return Some(format!("the tower's bus did not start: {problem}"));
    }
    match part {
        "sdp810" => sdp810::probe(&status.sdp, now),
        _ => qmi8658::probe(&status.qmi, now),
    }
}

// --- the recording ------------------------------------------------------------------

/// **The vibration file's length** for `frames` frames: the header, then 8
/// bytes a frame (an even count: no pad byte).
pub fn file_bytes(frames: u32) -> usize {
    wav::HEADER_BYTES + frames as usize * FRAME_BYTES
}

/// A recording asked of the thread.
struct Request {
    buffer: Block,
    start_us: i64,
    end_us: i64,
}

/// **A finished recording**, its WAV file complete in its buffer.
///
/// Its losses, its rate and each axis's sums are for an experiment's window,
/// which puts them into points.csv (recorder.rs; protocol.md, "The CSV
/// files"): `record` writes only the file.
pub struct Recorded {
    /// The window's start it was asked for, to match it with its request.
    pub requested_us: i64,
    /// The first and last samples' moments.
    #[allow(dead_code)]
    pub first_sample_us: Option<i64>,
    #[allow(dead_code)]
    pub last_sample_us: Option<i64>,
    /// Frames in the file.
    pub frames: u32,
    /// Samples lost inside it, 0 expected: points.csv's `vibration_lost`.
    pub lost: u64,
    /// Its measured rate, the counter's steps over the board's time between
    /// its first and last samples: points.csv's `vibration_rate_hz`; the
    /// header has it rounded to 1 Hz.
    pub rate_hz: Option<f64>,
    /// **Each axis's samples summed, and their squares**, in the stand's axes,
    /// as they were appended: a window's RMS less its mean comes from these
    /// at once ([`rms_less_mean`]), with no second pass over the file.
    pub sums: [i64; 3],
    pub square_sums: [i64; 3],
    buffer: Block,
}

impl Recorded {
    /// **The whole WAV file**: the 512-byte header, then the frames.
    pub fn wav(&self) -> &[u8] {
        &self.buffer.bytes()[..file_bytes(self.frames)]
    }
}

/// **Why a recording was refused.**
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Refusal {
    /// The last recording has not been given back.
    Busy,
    /// No PSRAM buffer.
    NoMemory,
    /// The sensor does not stream, or the thread has gone.
    NotRunning,
    /// A window of no length, or longer than the buffer holds at the fastest rate.
    BadLength,
}

/// **The vibration sensor, as the recorder holds it**: the way to ask for a
/// recording and to get it back, as a microphone's handle.
pub struct Vibration {
    requests: SyncSender<Request>,
    recorded: Receiver<Recorded>,
    /// The PSRAM buffer, while no recording has it.
    buffer: Option<Block>,
    /// Whether the buffer was allocated at all: without PSRAM there is none.
    memory: bool,
}

impl Vibration {
    /// Whether the buffer is here: no recording out.
    pub fn idle(&self) -> bool {
        self.buffer.is_some()
    }

    /// **Whether no buffer is out**: it is here, or there never was one, as
    /// without PSRAM. An experiment's window waits for every buffer home.
    pub fn home(&self) -> bool {
        self.buffer.is_some() || !self.memory
    }

    /// **Record the samples whose moment is in `[start_us, end_us)`.** The
    /// buffer goes to the thread; [`Vibration::take_recorded`] brings it back
    /// with its file once a sample past the window has come.
    pub fn record(&mut self, start_us: i64, end_us: i64) -> Result<(), Refusal> {
        if !self.memory {
            return Err(Refusal::NoMemory);
        }
        if end_us <= start_us || end_us - start_us > 30_000_000 {
            return Err(Refusal::BadLength);
        }
        if !running().1 {
            return Err(Refusal::NotRunning);
        }
        let Some(buffer) = self.buffer.take() else {
            return Err(Refusal::Busy);
        };
        match self.requests.try_send(Request { buffer, start_us, end_us }) {
            Ok(()) => Ok(()),
            // The request comes back with the error: its buffer is kept.
            Err(TrySendError::Full(request)) => {
                self.buffer = Some(request.buffer);
                Err(Refusal::Busy)
            }
            Err(TrySendError::Disconnected(request)) => {
                self.buffer = Some(request.buffer);
                Err(Refusal::NotRunning)
            }
        }
    }

    /// **A finished recording**, when the thread has handed one back.
    pub fn take_recorded(&mut self) -> Option<Recorded> {
        self.recorded.try_recv().ok()
    }

    /// **Give the buffer back** once its file is written, for the next.
    pub fn give_back(&mut self, recorded: Recorded) {
        self.buffer = Some(recorded.buffer);
    }
}

/// A recording under way, in the thread.
struct Recording {
    request: Request,
    frames: u32,
    first: Option<(u64, i64)>,
    last: Option<(u64, i64)>,
    /// The stream's lost count when the window opened.
    lost_at_start: Option<u64>,
    /// Each axis's samples and squares summed so far ([`Recorded::sums`]).
    sums: [i64; 3],
    square_sums: [i64; 3],
}

impl Recording {
    /// A sample for the recording: appended when its moment is in the
    /// window. `true` once one past the window has come: the file is done.
    fn add(&mut self, count: u64, stand: [i16; 3], sample_us: i64, lost_so_far: u64) -> bool {
        if sample_us >= self.request.end_us {
            return true;
        }
        if sample_us < self.request.start_us {
            return false;
        }
        let at = file_bytes(self.frames);
        if at + FRAME_BYTES > self.request.buffer.bytes().len() {
            // Full: past 30 s at 2,100 Hz, which no window asks for.
            return true;
        }
        if self.lost_at_start.is_none() {
            self.lost_at_start = Some(lost_so_far);
        }
        let bytes = self.request.buffer.bytes_mut();
        bytes[at..at + 2].copy_from_slice(&stand[0].to_le_bytes());
        bytes[at + 2..at + 4].copy_from_slice(&stand[1].to_le_bytes());
        bytes[at + 4..at + 6].copy_from_slice(&stand[2].to_le_bytes());
        // The counter's low 16 bits: each file shows its own gaps.
        bytes[at + 6..at + 8].copy_from_slice(&(count as u16).to_le_bytes());
        // The sums of the window's samples, as written: an i16 squared is at
        // most 2^30, so an i64 holds hours of them.
        for (axis, value) in stand.iter().enumerate() {
            let value = *value as i64;
            self.sums[axis] += value;
            self.square_sums[axis] += value * value;
        }
        self.frames += 1;
        if self.first.is_none() {
            self.first = Some((count, sample_us));
        }
        self.last = Some((count, sample_us));
        false
    }

    /// **The file closed**: its header, with the window's measured rate
    /// rounded to 1 Hz, or the stream's when it holds under two samples.
    fn finish(mut self, lost_so_far: u64, stream_rate_hz: Option<f32>) -> Recorded {
        let rate_hz = match (self.first, self.last) {
            (Some((first_count, first_us)), Some((last_count, last_us))) if last_us > first_us => {
                Some((last_count - first_count) as f64 * 1.0e6 / (last_us - first_us) as f64)
            }
            _ => None,
        };
        let header_rate = match (rate_hz, stream_rate_hz) {
            (Some(rate), _) => rate.round() as u32,
            (None, Some(rate)) => rate.round() as u32,
            (None, None) => 1_880,
        };
        let header = wav::header(4, header_rate, 16, self.frames);
        self.request.buffer.bytes_mut()[..wav::HEADER_BYTES].copy_from_slice(&header);
        let lost = match self.lost_at_start {
            Some(at_start) => lost_so_far - at_start,
            None => 0,
        };
        Recorded {
            requested_us: self.request.start_us,
            first_sample_us: self.first.map(|(_, moment)| moment),
            last_sample_us: self.last.map(|(_, moment)| moment),
            frames: self.frames,
            lost,
            rate_hz,
            sums: self.sums,
            square_sums: self.square_sums,
            buffer: self.request.buffer,
        }
    }
}

// --- the thread -------------------------------------------------------------------

/// **The tower's thread**: on core 1, the measurement's, under the DShot
/// line's thread, as [`PRIORITY`] says; the bus is made on it
/// ([`bus::spawn_owner`]). Its stack in internal RAM: it is on the real-time
/// path (crate::placement, "Threads on PSRAM stacks").
const OWNER: Owner = Owner { name: c"tower", core: cores::MEASUREMENT, priority: PRIORITY, stack_bytes: STACK_BYTES, stack: Stack::Internal };

/// **Start the tower's thread** on I2C1 and its two pins, pinmap.rs's
/// `TOWER_I2C_DATA` and `TOWER_I2C_CLOCK` (pinmap.md, "The QMI8658C"), at
/// 384 kHz (drivers/tower_bus.rs says why not 400), and answer the vibration
/// sensor's handle for the recorder: the SDP810 and the QMI8658C, owned by
/// the thread.
///
/// Started whether they are plugged in or not: a missing part is no error,
/// said once (`wake_silent`, `vibration_silent`) and looked for every second.
/// A bus that did not start is `None`, with the `i2c` warning saying why, and
/// the probes of both parts say so too.
pub fn spawn<Controller: I2c>(controller: Controller) -> Option<Vibration> {
    match start(controller) {
        Ok(vibration) => Some(vibration),
        Err(error) => {
            lines::warning("i2c", &format!("the tower's bus did not start: {error}"));
            None
        }
    }
}

/// The thread itself, for [`spawn`]: why it did not start, in words.
///
/// The controller is taken as the proof that nothing else owns it, and the
/// pins are checked ([`bus::Wiring::claim`]); the thread then makes the bus
/// itself ([`bus::spawn_owner`]), and this waits for it to say whether the
/// bus started.
fn start<Controller: I2c>(controller: Controller) -> Result<Vibration, String> {
    if let Err(error) = tower_bus::WIRING.claim(controller) {
        return Err(failed(error));
    }

    // The status and the warnings made now, and their first locks taken
    // here, so that the thread's loop does not allocate for them.
    drop(locked(&STATUS));
    drop(locked(&WARNINGS));
    drop(locked(&GRID));
    drop(locked(&AXES));

    // The blocks' hand-over and the main loop's side of them, made once,
    // in PSRAM (crate::placement, `in_psram`), the levelled blocks' lock
    // taken here first as the others are. `Box::leak` gives the box up for
    // good, which a `'static` reference needs: the hand-over lasts as long
    // as the firmware runs, shared by the thread and the main loop's
    // readers. `get_or_init` makes it on the first call only.
    // `Handover::new` allocates its 8 KB of slots itself, inside `in_psram`
    // here, so that they land in PSRAM without passing through this stack.
    let handover: &'static Handover = HANDOVER.get_or_init(|| placement::in_psram(|| Box::leak(Box::new(Handover::new()))));
    let levelled_blocks =
        placement::in_psram(|| Box::new(Levelled { levels: Levels::new(qmi8658::COUNTS_PER_G), published: Published::new() }));
    *locked(&LEVELLED) = Some(levelled_blocks);

    let buffer = Block::allocate(file_bytes(CAPACITY_FRAMES));
    // Channels of one: one recording at a time goes out, and one comes back.
    let (requests, requested) = channels::sync_channel(1);
    let (finished, recorded) = channels::sync_channel(1);

    // `move` hands the channels' ends to the closure, which the new thread
    // calls with the bus once it has made it; `run` never returns.
    let started = bus::spawn_owner(&tower_bus::WIRING, &OWNER, move |bus| {
        // Measured here, on core 1 at the thread's own priority, before the
        // stream starts: a fraction of a millisecond, once.
        let costs = tower_bus::critical_section_costs();
        locked(&STATUS).critical_sections = Some(costs);
        let mut tower = Tower::new(bus, requested, finished, handover);
        tower.run();
    });
    if let Err(error) = started {
        return Err(failed(error.to_string()));
    }
    let memory = buffer.is_some();
    Ok(Vibration { requests, recorded, buffer, memory })
}

/// **The bus did not start**: kept in the status, where both parts' probes
/// read it, and handed back for [`spawn`]'s `i2c` warning.
fn failed(problem: String) -> String {
    locked(&STATUS).bus_problem = Some(problem.clone());
    problem
}

/// What a poll of a streaming sensor came to.
enum Polled {
    /// The same count: no new sample.
    Nothing,
    /// A new sample, read and judged: the step's count, how many it moved,
    /// the axes, and the rule's verdict; or its burst failed (`None`).
    Sample { count: u64, steps: u64, axes: Option<[i16; 3]>, judged: Judged },
    /// The poll failed.
    Failed,
}

/// Where the vibration sensor is.
enum Qmi {
    /// Not found, or given up on: looked for again at `retry_at_us`.
    Absent { retry_at_us: i64 },
    /// Reset; its turn-on ends at `ready_at_us`.
    Resetting { address: u8, ready_at_us: i64 },
    /// Configured and polled.
    Streaming(Stream),
}

/// Where the stream is in its start.
#[derive(Clone, Copy, PartialEq)]
enum Phase {
    /// Its turn-on, until `enabled + TURN_ON_US`: samples dropped.
    TurningOn,
    /// Its settling samples dropped, then the period measured: samples dropped.
    Measuring { settling_left: u64 },
    /// Samples kept.
    Keeping,
}

/// A streaming vibration sensor.
struct Stream {
    address: u8,
    revision: u8,
    counter: Counter,
    enabled_us: i64,
    phase: Phase,
    /// Polls that failed in a row, and bursts: a good poll does not clear
    /// the bursts' count, so that bursts failing after good polls still add up.
    failed_polls: u32,
    failed_bursts: u32,
}

/// Where the wake probe is.
enum Sdp {
    /// Not streaming: tried again at `retry_at_us`.
    Idle { retry_at_us: i64 },
    /// The stop command sent; the next command after `ready_at_us`.
    Stopped { ready_at_us: i64 },
    /// The stream started; its first full read at `read_at_us`.
    Starting { read_at_us: i64, tries: u32 },
    /// Streaming: short reads on the grid, the next due at `due_us`; the last
    /// read header at `last_header_us`, for the exact mean's 25 ms.
    Streaming { due_us: i64, last_header_us: i64 },
}

/// Counts of the last ten seconds, a second at a time.
struct TenSeconds {
    seconds: [u64; 10],
    next: usize,
}

impl TenSeconds {
    fn new() -> TenSeconds {
        TenSeconds { seconds: [0; 10], next: 0 }
    }

    /// Close a second with its count; answer the last ten's sum.
    fn close(&mut self, count: u64) -> u64 {
        self.seconds[self.next] = count;
        self.next = (self.next + 1) % self.seconds.len();
        self.seconds.iter().sum()
    }
}

/// The longest of something over the last ten seconds, a second at a time.
struct TenSecondsLongest {
    seconds: [i64; 10],
    next: usize,
}

impl TenSecondsLongest {
    fn new() -> TenSecondsLongest {
        TenSecondsLongest { seconds: [0; 10], next: 0 }
    }

    fn close(&mut self, longest: i64) -> i64 {
        self.seconds[self.next] = longest;
        self.next = (self.next + 1) % self.seconds.len();
        let mut longest = 0;
        for second in self.seconds {
            longest = longest.max(second);
        }
        longest
    }
}

/// **A second's times, summed**: each transfer's microseconds added, and
/// how many, a few additions a transfer, for [`TenSecondsMean`].
#[derive(Clone, Copy, Default)]
struct Sum {
    total_us: u64,
    count: u64,
}

impl Sum {
    /// One time more. The board's clock never runs back, so a time below 0
    /// is no time at all, and is left out.
    fn add(&mut self, us: i64) {
        if let Ok(us) = u64::try_from(us) {
            self.total_us += us;
            self.count += 1;
        }
    }
}

/// **The mean of a time over the last ten seconds**, a second at a time:
/// each second's sum and count kept, the mean their totals' quotient. In
/// `u32`s, half the room of `u64`s on the thread's stack: a second's
/// microseconds summed fit one many times over, as a second holds a million
/// of them however many transfers share it; a count is far smaller still.
struct TenSecondsMean {
    sums_us: [u32; 10],
    counts: [u32; 10],
    next: usize,
}

impl TenSecondsMean {
    fn new() -> TenSecondsMean {
        TenSecondsMean { sums_us: [0; 10], counts: [0; 10], next: 0 }
    }

    /// Close a second with its sum; answer the last ten's mean in µs, `None`
    /// with nothing counted in them.
    fn close(&mut self, second: Sum) -> Option<i64> {
        // `try_from` refuses what a `u32` cannot hold; the most it can is kept then.
        self.sums_us[self.next] = match u32::try_from(second.total_us) {
            Ok(sum) => sum,
            Err(_) => u32::MAX,
        };
        self.counts[self.next] = match u32::try_from(second.count) {
            Ok(count) => count,
            Err(_) => u32::MAX,
        };
        self.next = (self.next + 1) % self.sums_us.len();
        let mut total_us: u64 = 0;
        let mut count: u64 = 0;
        // `zip` walks the two arrays side by side, a second's sum with its count.
        for (sum_us, second_count) in self.sums_us.iter().zip(self.counts.iter()) {
            total_us += u64::from(*sum_us);
            count += u64::from(*second_count);
        }
        match count {
            0 => None,
            // At most a u32's worth of microseconds a transfer, which an i64 holds.
            count => Some((total_us / count) as i64),
        }
    }
}

/// **Everything the thread keeps.**
struct Tower {
    bus: TowerBus,
    qmi: Qmi,
    sdp: Sdp,
    requested: Receiver<Request>,
    finished: SyncSender<Recorded>,
    recording: Option<Recording>,
    axes: Axes,
    started_us: i64,
    /// The samples lost since boot, as published.
    lost: u64,
    /// What this second has seen: lost, overtaken, the SDP810's failures,
    /// and the longest poll, burst and gap.
    second_lost: u64,
    second_overtaken: u64,
    second_bad_checksums: u64,
    second_failed_reads: u64,
    second_late_reads: u64,
    second_longest_poll_us: i64,
    second_longest_burst_us: i64,
    second_longest_gap_us: i64,
    /// And every poll's, burst's and gap's time summed, for their means over
    /// ten seconds (tower_bus.rs, "How to read it on the board").
    second_poll: Sum,
    second_burst: Sum,
    second_gap: Sum,
    ten_lost: TenSeconds,
    ten_overtaken: TenSeconds,
    ten_bad_checksums: TenSeconds,
    ten_failed_reads: TenSeconds,
    ten_late_reads: TenSeconds,
    ten_poll: TenSecondsLongest,
    ten_burst: TenSecondsLongest,
    ten_gap: TenSecondsLongest,
    ten_mean_poll: TenSecondsMean,
    ten_mean_burst: TenSecondsMean,
    ten_mean_gap: TenSecondsMean,
    /// The parts' health, published once a second.
    sdp_health: sdp810::Health,
    qmi_health: qmi8658::Health,
    /// Whether each part's silence has been said, for once an episode.
    wake_silent_said: bool,
    vibration_silent_said: bool,
    i2c_said: bool,
    /// When the SDP810's stream was last restarted for its silence.
    wake_restarted_us: Option<i64>,
    /// When a full-scale warning was last left for the main loop.
    wake_full_scale_us: i64,
    vibration_full_scale_us: i64,
    /// When the last transaction returned, for the gap before the next.
    last_return_us: i64,
    next_publish_us: i64,
    /// **The 50 ms block under way**, the samples kept summed in the stand's axes: integers only.
    /// Each block closed goes through `handover` ([`HANDOVER`]) to the main loop, which levels it.
    blocks: Accumulator,
    handover: &'static Handover,
}

impl Tower {
    fn new(bus: TowerBus, requested: Receiver<Request>, finished: SyncSender<Recorded>, handover: &'static Handover) -> Tower {
        let now = now_us();
        Tower {
            bus,
            qmi: Qmi::Absent { retry_at_us: now },
            sdp: Sdp::Idle { retry_at_us: now },
            requested,
            finished,
            recording: None,
            axes: vibration_axes(),
            started_us: now,
            lost: 0,
            second_lost: 0,
            second_overtaken: 0,
            second_bad_checksums: 0,
            second_failed_reads: 0,
            second_late_reads: 0,
            second_longest_poll_us: 0,
            second_longest_burst_us: 0,
            second_longest_gap_us: 0,
            second_poll: Sum::default(),
            second_burst: Sum::default(),
            second_gap: Sum::default(),
            ten_lost: TenSeconds::new(),
            ten_overtaken: TenSeconds::new(),
            ten_bad_checksums: TenSeconds::new(),
            ten_failed_reads: TenSeconds::new(),
            ten_late_reads: TenSeconds::new(),
            ten_poll: TenSecondsLongest::new(),
            ten_burst: TenSecondsLongest::new(),
            ten_gap: TenSecondsLongest::new(),
            ten_mean_poll: TenSecondsMean::new(),
            ten_mean_burst: TenSecondsMean::new(),
            ten_mean_gap: TenSecondsMean::new(),
            sdp_health: sdp810::Health::default(),
            qmi_health: qmi8658::Health::default(),
            wake_silent_said: false,
            vibration_silent_said: false,
            i2c_said: false,
            wake_restarted_us: None,
            wake_full_scale_us: i64::MIN / 2,
            vibration_full_scale_us: i64::MIN / 2,
            last_return_us: now,
            next_publish_us: now + PUBLISH_US,
            blocks: Accumulator::new(),
            handover,
        }
    }

    /// **The loop**: while the vibration sensor streams, poll after poll with
    /// no sleep, and everything else straight after a burst, the wake's reads,
    /// the recording's requests and the status ([`Tower::after_burst`]);
    /// otherwise each part's next step when due, the recording's requests and
    /// the status after it, and sleep between.
    fn run(&mut self) -> ! {
        loop {
            let now = now_us();
            match &self.qmi {
                Qmi::Streaming(_) => self.stream_once(),
                _ => {
                    self.take_request();
                    self.qmi_step(now);
                    self.sdp_step(now);
                    self.sleep_until_due();
                    let now = now_us();
                    self.recording_patience(now);
                    if now >= self.next_publish_us {
                        self.next_publish_us = now + PUBLISH_US;
                        self.publish();
                    }
                }
            }
        }
    }

    /// A recording asked for, taken when none runs.
    fn take_request(&mut self) {
        if self.recording.is_some() {
            return;
        }
        // `try_recv` never waits; with nothing sent it answers an error.
        let Ok(request) = self.requested.try_recv() else {
            return;
        };
        let streaming = matches!(&self.qmi, Qmi::Streaming(stream) if stream.phase == Phase::Keeping);
        // The axes as config.json gives them now, kept for the whole recording:
        // a file is written in one set of axes from its first sample to its last.
        self.axes = vibration_axes();
        let recording =
            Recording { request, frames: 0, first: None, last: None, lost_at_start: None, sums: [0; 3], square_sums: [0; 3] };
        match streaming {
            true => self.recording = Some(recording),
            // Not streaming: handed back at once, empty.
            false => self.finish_recording(Some(recording)),
        }
    }

    /// A recording whose window ended without a sample past it: handed back.
    fn recording_patience(&mut self, now: i64) {
        let overdue = match &self.recording {
            Some(recording) => now > recording.request.end_us + RECORDING_PATIENCE_US,
            None => false,
        };
        if overdue {
            let recording = self.recording.take();
            self.finish_recording(recording);
        }
    }

    /// Close a recording and hand it back.
    fn finish_recording(&mut self, recording: Option<Recording>) {
        let Some(recording) = recording else {
            return;
        };
        let rate = match &self.qmi {
            Qmi::Streaming(stream) => stream.counter.rate_hz(),
            _ => None,
        };
        let done = recording.finish(self.lost, rate);
        // A channel of one, and one recording at a time: never full. With
        // the handle gone, nobody wants it.
        let _ = self.finished.try_send(done);
    }

    // --- the vibration sensor, streaming ---

    /// **One poll**, and when it found a step, its burst, the sample kept or
    /// dropped, and then the wake's read, the recording's requests and the
    /// status, each when it is due and there is room ([`Tower::after_burst`]).
    fn stream_once(&mut self) {
        let polled = self.poll_and_burst();
        let now = now_us();
        match polled {
            Polled::Nothing => {
                self.check_silence(now);
                // While the stream starts its counter may stand still, up to
                // TURN_ON_SILENT_US for the gyroscope's turn-on, and no
                // sample is kept anyway: the wake's reads and steps, the
                // recording's requests and the status go on between polls
                // then, rather than wait for a burst.
                if self.stream_starting() {
                    self.after_burst(now);
                }
            }
            Polled::Failed => self.transaction_failed(now),
            Polled::Sample { count, steps, axes, judged } => {
                let burst_failed = axes.is_none();
                self.take_sample(count, steps, axes, judged, now);
                // The clock read again: the room after the burst is weighed
                // at the moment it is used, after whatever the sample cost
                // (the shared readings' lock, a recording's end, a warning).
                let now = now_us();
                match burst_failed {
                    true => self.transaction_failed(now),
                    false => self.after_burst(now),
                }
            }
        }
    }

    /// The poll and, on a step, the burst, timed.
    fn poll_and_burst(&mut self) -> Polled {
        let Qmi::Streaming(stream) = &mut self.qmi else {
            return Polled::Nothing;
        };
        let address = stream.address;
        let call = now_us();
        let gap = call - self.last_return_us;
        let byte = qmi8658::poll(&mut self.bus, address);
        let returned = now_us();
        self.last_return_us = returned;
        self.second_longest_gap_us = self.second_longest_gap_us.max(gap);
        self.second_longest_poll_us = self.second_longest_poll_us.max(returned - call);
        self.second_gap.add(gap);
        self.second_poll.add(returned - call);
        let byte = match byte {
            Ok(byte) => byte,
            Err(_) => {
                stream.failed_polls += 1;
                return Polled::Failed;
            }
        };
        stream.failed_polls = 0;
        let (count, steps) = match stream.counter.poll(byte, call, returned) {
            Seen::Same => return Polled::Nothing,
            Seen::Step { count, steps } => (count, steps),
        };
        // Straight to the burst: nothing between a poll and its burst.
        let burst_call = now_us();
        let axes = qmi8658::burst(&mut self.bus, address);
        let burst_return = now_us();
        self.second_longest_gap_us = self.second_longest_gap_us.max(burst_call - returned);
        self.second_longest_burst_us = self.second_longest_burst_us.max(burst_return - burst_call);
        self.second_gap.add(burst_call - returned);
        self.second_burst.add(burst_return - burst_call);
        self.last_return_us = burst_return;
        let judged = stream.counter.judge(burst_return);
        let axes = match axes {
            Ok(axes) => {
                stream.failed_bursts = 0;
                Some(axes)
            }
            Err(_) => {
                stream.failed_bursts += 1;
                None
            }
        };
        Polled::Sample { count, steps, axes, judged }
    }

    /// **A sample found**: kept, dropped or lost, by the stream's phase and
    /// the rule; published, and recorded when a recording runs.
    fn take_sample(&mut self, count: u64, steps: u64, axes: Option<[i16; 3]>, judged: Judged, now: i64) {
        let Qmi::Streaming(stream) = &mut self.qmi else {
            return;
        };
        // The start: samples dropped, unseen, until the period is measured.
        match stream.phase {
            Phase::TurningOn => {
                if now >= stream.enabled_us + qmi8658::TURN_ON_US {
                    stream.phase = Phase::Measuring { settling_left: qmi8658::SETTLING_SAMPLES };
                    stream.counter.start_measuring();
                }
                return;
            }
            Phase::Measuring { settling_left } => {
                stream.phase = match (settling_left, stream.counter.period_ns()) {
                    (0, Some(_)) => Phase::Keeping,
                    (0, None) => Phase::Measuring { settling_left: 0 },
                    (left, _) => Phase::Measuring { settling_left: left - 1 },
                };
                if stream.phase == Phase::Keeping {
                    self.vibration_silent_said = false;
                }
                return;
            }
            Phase::Keeping => {}
        }
        // Lost: those the poll stepped over, and this one if dropped or unread.
        let mut lost = steps - 1;
        let kept = match (axes, judged) {
            (Some(axes), Judged::Clean { sample_us }) => Some((axes, sample_us)),
            (Some(_), Judged::Overtaken) => {
                self.second_overtaken += 1;
                lost += 1;
                None
            }
            (None, _) => {
                lost += 1;
                None
            }
        };
        if lost > 0 {
            self.lost += lost;
            self.second_lost += lost;
            readings::lock().vibration.lost += lost;
        }
        let Some((axes, sample_us)) = kept else {
            return;
        };
        let full_scale = qmi8658::at_full_scale(axes);
        {
            let mut shared = readings::lock();
            shared.vibration.add(axes);
            if full_scale {
                shared.vibration.full_scale += 1;
            }
        }
        if full_scale && now - self.vibration_full_scale_us >= FULL_SCALE_WARNING_US {
            self.vibration_full_scale_us = now;
            warn("vibration_full_scale", "a sample at ±16 g: this window's vibration RMS is a bound".to_string());
        }
        let stand = self.axes.stand(axes);
        // The sample into its block's sums, in the stand's axes, at its own moment: a few integer
        // additions. A block it closed goes to the main loop in a few stores, with no lock, for
        // its levels and the ceiling's window to be worked out there ([`levelled`]). A block the
        // hand-over refuses -- the main loop away longer than the watchdog lets it be -- leaves a
        // hole, so the window begins again after it, as after a block with no sample.
        if let Some(closed) = self.blocks.add(stand, sample_us) {
            let handed_over = self.handover.push(closed);
            if !handed_over {
                self.blocks.begin_window_again();
            }
        }
        let lost_so_far = self.lost;
        let done = match self.recording.as_mut() {
            Some(recording) => recording.add(count, stand, sample_us, lost_so_far),
            None => false,
        };
        if done {
            let recording = self.recording.take();
            self.finish_recording(recording);
        }
    }

    /// Whether the vibration sensor streams but keeps no sample yet: its
    /// turn-on, its settling samples and the measurement of its rate.
    fn stream_starting(&self) -> bool {
        match &self.qmi {
            Qmi::Streaming(stream) => stream.phase != Phase::Keeping,
            _ => false,
        }
    }

    /// **After a burst**, the one place for anything else while the
    /// vibration sensor streams: a recording asked for, or one whose window
    /// has ended, looked at after every burst; then one thing at most: the
    /// wake's read when due, if the burst left room for it, or the wake's
    /// start-up steps; or else the status, once a second, when the burst left
    /// room for it ([`publish_now`]). The wake goes first, as its reads keep
    /// each line's mean exact and one overdue goes whatever the room; the
    /// status, which can wait, never shares a burst with it, so that an
    /// overdue read never follows the status's pause. While the stream starts
    /// ([`Tower::stream_starting`]) also after a poll that found nothing, as
    /// its counter may then stand still for a while. Until its first step
    /// there is no age to weigh the room by ([`Counter::age_us`]), so a read
    /// goes once it is [`READ_FORCED_US`] past its due time and the status
    /// once it is [`PUBLISH_FORCED_US`] late, about that late.
    fn after_burst(&mut self, now: i64) {
        // A few comparisons and a channel's `try_recv`, which never waits;
        // a request taken, or a recording closed, now and then.
        self.take_request();
        self.recording_patience(now);
        // The clock read again: the room is weighed at the moment the next
        // transaction would start, after whatever those two cost.
        let now = now_us();
        let (age, rule) = self.age_and_rule(now);
        // `true` when the wake had a transaction here.
        let wake_went = match &self.sdp {
            Sdp::Streaming { due_us, .. } => {
                let due = *due_us;
                let open = now >= due - READ_EARLY_US;
                let forced = now >= due + READ_FORCED_US;
                match forced || (open && room_after_burst(age, SDP_READ_BUS_US, rule)) {
                    true => {
                        self.sdp_read(now);
                        true
                    }
                    false => false,
                }
            }
            // Its start's steps, when due: after a burst with room for a
            // command, or past their time by 20 ms regardless. A present
            // sensor's identifier and first full read are longer, and may cost
            // a vibration sample, counted lost: once a start.
            _ => {
                let due = self.sdp_step_due();
                let forced = now >= due + SDP_STEP_FORCED_US;
                match now >= due && (forced || room_after_burst(age, SDP_COMMAND_BUS_US, rule)) {
                    true => {
                        self.sdp_step(now);
                        true
                    }
                    false => false,
                }
            }
        };
        if wake_went {
            self.last_return_us = now_us();
            // The status waits for the next burst: the wake's next read, or
            // its start's next step, is a millisecond or more away.
            return;
        }
        if publish_now(now, self.next_publish_us, age, rule) {
            self.next_publish_us = now + PUBLISH_US;
            self.publish();
            // The bus idles here on purpose, as it does for a wake's read,
            // with the next step still most of a period away: not a gap
            // between the stream's transactions.
            self.last_return_us = now_us();
        }
    }

    /// The newest step's age at `now` and the rule's constant, which the room
    /// after a burst is weighed by; a stream that is not running leaves no
    /// room ([`room_after_burst`] on an age of `i64::MAX`).
    fn age_and_rule(&self, now: i64) -> (i64, i64) {
        match &self.qmi {
            Qmi::Streaming(stream) => (stream.counter.age_us(now), stream.counter.rule_us()),
            _ => (i64::MAX, PROVISIONAL_RULE_US),
        }
    }

    /// When the wake probe's next step is due.
    fn sdp_step_due(&self) -> i64 {
        match &self.sdp {
            Sdp::Idle { retry_at_us } => *retry_at_us,
            Sdp::Stopped { ready_at_us } => *ready_at_us,
            Sdp::Starting { read_at_us, .. } => *read_at_us,
            Sdp::Streaming { due_us, .. } => *due_us,
        }
    }

    /// No step for too long: `vibration_silent`, and the sensor looked for
    /// again.
    fn check_silence(&mut self, now: i64) {
        let Qmi::Streaming(stream) = &self.qmi else {
            return;
        };
        let limit = match stream.phase {
            Phase::TurningOn => TURN_ON_SILENT_US,
            _ => SILENT_US,
        };
        let still = now - stream.counter.last_step_us();
        if still > limit {
            let text = format!("its counter still for {} ms: the experiment runs on without vibration", still / 1000);
            self.lose_stream(now, text);
        }
    }

    /// **A failed poll or burst**: the `i2c_error` flag; after
    /// [`FAILURES_BEFORE_RECOVERY`] in a row of either, the bus clocked free,
    /// the `i2c` warning once, and the sensor looked for again.
    fn transaction_failed(&mut self, now: i64) {
        readings::lock().i2c_error = true;
        let (address, why) = match &self.qmi {
            Qmi::Streaming(stream) if stream.failed_polls >= FAILURES_BEFORE_RECOVERY => (stream.address, "polls"),
            Qmi::Streaming(stream) if stream.failed_bursts >= FAILURES_BEFORE_RECOVERY => (stream.address, "bursts"),
            _ => return,
        };
        let recovered = self.bus.recover();
        if !self.i2c_said {
            self.i2c_said = true;
            let clocked = match recovered {
                Ok(()) => "the tower's bus clocked free",
                Err(_) => "the tower's bus not clocked free",
            };
            warn("i2c", format!("QMI8658C at 0x{address:02X}: {FAILURES_BEFORE_RECOVERY} {why} in a row failed, {clocked}"));
        }
        self.lose_stream(now, format!("{FAILURES_BEFORE_RECOVERY} {why} in a row failed"));
    }

    /// The stream is over: said once, a recording handed back as it stands,
    /// and the sensor looked for again at once.
    fn lose_stream(&mut self, now: i64, why: String) {
        if !self.vibration_silent_said {
            self.vibration_silent_said = true;
            warn("vibration_silent", format!("the vibration sensor: {why}"));
        }
        self.qmi_health.problem = Some(why);
        self.qmi_health.streaming = false;
        self.qmi = Qmi::Absent { retry_at_us: now };
        let recording = self.recording.take();
        self.finish_recording(recording);
    }

    // --- the vibration sensor, starting ---

    /// The vibration sensor's next step while it does not stream: look for
    /// it, reset it, configure it.
    fn qmi_step(&mut self, now: i64) {
        match &self.qmi {
            Qmi::Absent { retry_at_us } if now >= *retry_at_us => match qmi8658::find(&mut self.bus) {
                Found::At(address) => {
                    qmi8658::reset(&mut self.bus, address);
                    self.qmi_health.address = Some(address);
                    self.qmi = Qmi::Resetting { address, ready_at_us: now_us() + qmi8658::TURN_ON_US };
                }
                Found::WrongPart(address, value) => {
                    self.qmi_not_running(now, format!("0x{address:02X} answers WHO_AM_I 0x{value:02X}, not a QMI8658's 0x05"));
                }
                Found::Nothing => {
                    self.qmi_not_running(now, "not answering at 0x6B or 0x6A: the ribbon, or TOWER_I2C_SOCKET's plug".to_string());
                }
            },
            Qmi::Resetting { address, ready_at_us } if now >= *ready_at_us => {
                let address = *address;
                match qmi8658::configure(&mut self.bus, address) {
                    Ok(revision) => self.begin_stream(address, revision),
                    Err(why) => self.qmi_not_running(now, format!("at 0x{address:02X}: {why}")),
                }
            }
            _ => {}
        }
    }

    /// Configured: anchor the counter to the chip's own, and stream.
    fn begin_stream(&mut self, address: u8, revision: u8) {
        let enabled = now_us();
        let call = now_us();
        let counter = match qmi8658::counter(&mut self.bus, address) {
            Ok(count) => Counter::new(count as u64, call),
            Err(error) => {
                self.qmi_not_running(enabled, format!("at 0x{address:02X}: its counter unread: {error}"));
                return;
            }
        };
        self.last_return_us = now_us();
        // A stream begun again starts its blocks afresh: no window runs across the gap.
        self.blocks.forget();
        self.qmi_health.address = Some(address);
        self.qmi_health.revision = Some(revision);
        self.qmi_health.problem = None;
        self.i2c_said = false;
        self.qmi = Qmi::Streaming(Stream {
            address,
            revision,
            counter,
            enabled_us: enabled,
            phase: Phase::TurningOn,
            failed_polls: 0,
            failed_bursts: 0,
        });
    }

    /// Not running: said once as `vibration_silent`, looked for again in a
    /// second.
    fn qmi_not_running(&mut self, now: i64, why: String) {
        if !self.vibration_silent_said {
            self.vibration_silent_said = true;
            warn("vibration_silent", format!("the vibration sensor {why}: the experiment runs on without vibration"));
        }
        self.qmi_health.problem = Some(why);
        self.qmi_health.streaming = false;
        self.qmi = Qmi::Absent { retry_at_us: now + RETRY_US };
    }

    // --- the wake probe ---

    /// The wake probe's next step when due, outside a read: stop, identify
    /// and start, the first full read; or a read when the vibration sensor
    /// is not streaming.
    fn sdp_step(&mut self, now: i64) {
        match &self.sdp {
            Sdp::Idle { retry_at_us } if now >= *retry_at_us => {
                // A stream left running by a restart of the board is
                // stopped first; an idle sensor may NACK it, which is no news.
                let _ = sdp810::stop(&mut self.bus);
                self.sdp = Sdp::Stopped { ready_at_us: now_us() + sdp810::STOP_SETTLE_US };
            }
            Sdp::Stopped { ready_at_us } if now >= *ready_at_us => self.sdp_start(now),
            Sdp::Starting { read_at_us, tries } if now >= *read_at_us => {
                let tries = *tries;
                match sdp810::read_full(&mut self.bus) {
                    Ok(Some(full)) => {
                        self.sdp_health.scale = Some(full.scale);
                        self.sdp_health.temperature_c = Some(full.temperature_c);
                        let header = now_us();
                        self.sdp_health.temperature_us = Some(header);
                        let due = next_read_due(grid_in_use(self.started_us), header);
                        self.sdp = Sdp::Streaming { due_us: due, last_header_us: header };
                        self.sdp_health.streaming = true;
                        self.sdp_health.problem = None;
                        self.sdp_health.last_good_us = Some(header);
                    }
                    // A first result not ready yet, or a bad checksum: again
                    // shortly, a few times.
                    _ if tries < 5 => self.sdp = Sdp::Starting { read_at_us: now_us() + 5_000, tries: tries + 1 },
                    _ => self.sdp_not_running(now, "it started, but its first read failed five times".to_string()),
                }
            }
            Sdp::Streaming { due_us, .. } if now >= *due_us => {
                // Here only while the vibration sensor does not stream: the
                // read at its due time, no burst to wait for.
                if !matches!(&self.qmi, Qmi::Streaming(_)) {
                    self.sdp_read(now);
                }
            }
            _ => {}
        }
    }

    /// Identify it and start its stream.
    fn sdp_start(&mut self, now: i64) {
        match sdp810::identify(&mut self.bus) {
            Ok(Some(identity)) => self.sdp_health.product = Some(identity.product),
            // It answered, but a checksum failed: the stream may still run.
            Ok(None) => readings::lock().i2c_error = true,
            Err(_) => {
                self.sdp_not_running(now, "not answering at 0x25: its lead, or TOWER_I2C_SOCKET's plug".to_string());
                return;
            }
        }
        match sdp810::start(&mut self.bus) {
            Ok(()) => self.sdp = Sdp::Starting { read_at_us: now_us() + sdp810::START_SETTLE_US, tries: 0 },
            Err(error) => self.sdp_not_running(now, format!("its start command refused: {error}")),
        }
    }

    /// **A short read**, published; its successor scheduled on the grid.
    fn sdp_read(&mut self, now: i64) {
        let Sdp::Streaming { due_us, last_header_us } = self.sdp else {
            return;
        };
        let header = now_us();
        let read = sdp810::read_pressure(&mut self.bus);
        if header - last_header_us > sdp810::EXACT_MEAN_US {
            self.second_late_reads += 1;
        }
        // A failed read raises the `i2c_error` flag and nothing more: a part
        // holding the bus low silences the vibration sensor's polls too, whose
        // failures clock the bus free, and the wake probe's own silence is
        // `wake_silent`'s, below.
        match read {
            Ok(Reading::Pressure(raw)) => {
                {
                    let mut shared = readings::lock();
                    shared.wake.add(raw);
                    if raw.unsigned_abs() as i32 > sdp810::FULL_SCALE_COUNTS {
                        shared.wake.full_scale_reads += 1;
                    }
                }
                if raw.unsigned_abs() as i32 > sdp810::FULL_SCALE_COUNTS && now - self.wake_full_scale_us >= FULL_SCALE_WARNING_US {
                    self.wake_full_scale_us = now;
                    let pascals = raw as f32 / sdp810::COUNTS_PER_PA;
                    warn("wake_full_scale", format!("a read of {pascals:.1} Pa, beyond the SDP810's ±500 Pa: this window's mean is a bound"));
                }
                self.sdp_health.last_good_us = Some(header);
                self.wake_restarted_us = None;
                self.wake_silent_said = false;
            }
            Ok(Reading::BadChecksum) => {
                self.second_bad_checksums += 1;
                readings::lock().i2c_error = true;
            }
            Err(_) => {
                self.second_failed_reads += 1;
                readings::lock().i2c_error = true;
            }
        }
        let grid = grid_in_use(self.started_us);
        // The next on the lattice after this one's due time; or, when this
        // thread fell behind, after now: never a burst of reads to catch up.
        let next = next_read_due(grid, due_us.max(now_us() - READ_FORCED_US));
        self.sdp = Sdp::Streaming { due_us: next, last_header_us: header };
        self.sdp_silence(now);
    }

    /// No good read for a second: the stream restarted; a second more:
    /// `wake_silent`.
    fn sdp_silence(&mut self, now: i64) {
        let last_good = match self.sdp_health.last_good_us {
            Some(last) => last,
            None => self.started_us,
        };
        if now - last_good <= WAKE_SILENT_US {
            return;
        }
        match self.wake_restarted_us {
            None => {
                self.wake_restarted_us = Some(now);
                self.sdp_health.streaming = false;
                self.sdp = Sdp::Idle { retry_at_us: now };
            }
            Some(restarted) if now - restarted > WAKE_SILENT_US => {
                self.sdp_not_running(now, format!("no good read for {} ms although its stream was restarted", (now - last_good) / 1000));
            }
            Some(_) => {}
        }
    }

    /// Not streaming: said once as `wake_silent`, tried again in a second.
    fn sdp_not_running(&mut self, now: i64, why: String) {
        if !self.wake_silent_said {
            self.wake_silent_said = true;
            warn("wake_silent", format!("the SDP810 {why}: the experiment goes on without the wake's pressure"));
        }
        self.sdp_health.problem = Some(why);
        self.sdp_health.streaming = false;
        self.sdp = Sdp::Idle { retry_at_us: now + RETRY_US };
    }

    // --- the rest ---

    /// **Sleep until the next step is due**, while the vibration sensor does
    /// not stream: whole ticks only. ESP-IDF's `usleep`, under std's
    /// `sleep`, busy-waits for less than a tick and gives a wait of n ticks
    /// anywhere from n − 1 to n; so the sleep is one tick short of the wait,
    /// and the last tick or two is a sleep of one, a step being at most a
    /// millisecond late.
    fn sleep_until_due(&self) {
        let now = now_us();
        let qmi_due = match &self.qmi {
            Qmi::Absent { retry_at_us } => *retry_at_us,
            Qmi::Resetting { ready_at_us, .. } => *ready_at_us,
            Qmi::Streaming(_) => now,
        };
        let sdp_due = self.sdp_step_due();
        // At most 10 ms, so that a recording's patience and the status keep time.
        let next = qmi_due.min(sdp_due).min(now + 10_000);
        let wait_ms = (next - now) / 1000;
        let ticks = match wait_ms >= 2 {
            true => wait_ms - 1,
            false => 1,
        };
        std::thread::sleep(Duration::from_millis(ticks as u64));
    }

    /// **The status, once a second**: the last ten seconds' counts and
    /// longest times, each part's health.
    fn publish(&mut self) {
        let lost = self.ten_lost.close(core::mem::take(&mut self.second_lost));
        let overtaken = self.ten_overtaken.close(core::mem::take(&mut self.second_overtaken));
        let bad_checksums = self.ten_bad_checksums.close(core::mem::take(&mut self.second_bad_checksums));
        let failed_reads = self.ten_failed_reads.close(core::mem::take(&mut self.second_failed_reads));
        let late_reads = self.ten_late_reads.close(core::mem::take(&mut self.second_late_reads));
        let longest_poll = self.ten_poll.close(core::mem::take(&mut self.second_longest_poll_us));
        let longest_burst = self.ten_burst.close(core::mem::take(&mut self.second_longest_burst_us));
        let longest_gap = self.ten_gap.close(core::mem::take(&mut self.second_longest_gap_us));
        // `mem::take` hands over the second's sum and leaves a zeroed one, its `Default`.
        let mean_poll = self.ten_mean_poll.close(core::mem::take(&mut self.second_poll));
        let mean_burst = self.ten_mean_burst.close(core::mem::take(&mut self.second_burst));
        let mean_gap = self.ten_mean_gap.close(core::mem::take(&mut self.second_gap));
        match &self.qmi {
            Qmi::Streaming(stream) => {
                let keeping = stream.phase == Phase::Keeping;
                self.qmi_health.streaming = keeping;
                self.qmi_health.address = Some(stream.address);
                self.qmi_health.revision = Some(stream.revision);
                self.qmi_health.rate_hz = stream.counter.rate_hz();
                self.qmi_health.last_step_us = Some(stream.counter.last_step_us());
                self.qmi_health.problem = match keeping {
                    true => None,
                    false => Some("starting: its turn-on and the measurement of its rate take under a second".to_string()),
                };
            }
            _ => {
                self.qmi_health.streaming = false;
                self.qmi_health.rate_hz = None;
            }
        }
        self.qmi_health.lost = lost;
        self.qmi_health.overtaken = overtaken;
        self.qmi_health.longest_poll_us = longest_poll;
        self.qmi_health.longest_burst_us = longest_burst;
        self.qmi_health.longest_gap_us = longest_gap;
        self.qmi_health.mean_poll_us = mean_poll;
        self.qmi_health.mean_burst_us = mean_burst;
        self.qmi_health.mean_gap_us = mean_gap;
        self.sdp_health.bad_checksums = bad_checksums as u32;
        self.sdp_health.failed_reads = failed_reads as u32;
        self.sdp_health.late_reads = late_reads as u32;
        let mut status = locked(&STATUS);
        status.sdp = self.sdp_health.clone();
        status.qmi = self.qmi_health.clone();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- the counter, driven by a simulated chip and bus ---

    /// A small random generator (xorshift), so that the simulation needs no
    /// crate.
    struct Random(u64);

    impl Random {
        fn next(&mut self) -> f64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    /// The simulation's settings.
    #[derive(Clone, Copy)]
    struct Setup {
        /// The chip's true period, µs.
        period_us: f64,
        /// The time between two transactions, µs, and now and then a longer
        /// one (a preemption): up to `extra_us`, in `extra_chance` of them.
        gap_us: f64,
        extra_us: f64,
        extra_chance: f64,
        /// An SDP810 read after a burst every this long (0: none), deferred
        /// as the thread defers it.
        read_every_us: f64,
        /// The thread's status, a pause of `status_us` every `status_every_us`
        /// (0: none): straight after a burst that no read follows, as
        /// [`publish_now`] places it, or else after whichever transaction
        /// comes first once it is due, a poll that found nothing included.
        status_us: f64,
        status_every_us: f64,
        status_after_burst: bool,
        seconds: f64,
        seed: u64,
    }

    /// What the simulation counted.
    #[derive(Default, Debug)]
    struct Outcome {
        steps: u64,
        kept: u64,
        overtaken: u64,
        /// Of those, once the period was measured: the rule at its own constant.
        overtaken_measured: u64,
        lost_between: u64,
        /// Kept although an update fell inside the burst: must stay 0.
        kept_but_mixed: u64,
        /// Kept with a count that is not the sample's own: must stay 0.
        kept_but_miscounted: u64,
        reads: u64,
        statuses: u64,
    }

    /// **The tower's loop in simulation**: polls and bursts at the P4's bus
    /// times, the board's clock read at each call and return, the chip's
    /// updates at the true period; the counter judges, the truth checks it.
    fn simulate(setup: Setup) -> Outcome {
        let mut random = Random(setup.seed | 1);
        // The P4's bus times at 384 kHz, 2.6 µs a bit: a poll 104 µs, its
        // byte loaded 76.7 µs in; a burst of 6 bytes 221 µs, its first byte
        // loaded 76.7 µs in and its last 45 bit-times (117 µs) later.
        let poll_us = 104.0;
        let latch_us = 76.7;
        let burst_us = 221.0;
        let burst_last_load_us = latch_us + 117.0;
        let read_us = 100.1;
        let phase = random.next() * setup.period_us;
        let count_at = |time: f64| -> i64 {
            match time < phase {
                true => -1,
                false => ((time - phase) / setup.period_us).floor() as i64,
            }
        };
        let gap = |random: &mut Random| -> f64 {
            let extra = match random.next() < setup.extra_chance {
                true => random.next() * setup.extra_us,
                false => 0.0,
            };
            setup.gap_us + extra
        };
        // The board's clock reads whole microseconds; a call is half a gap
        // before the bus starts and a return half a gap after it ends.
        let clock = |time: f64| -> i64 { time.floor() as i64 };
        let mut outcome = Outcome::default();
        let mut now = 10_000.0;
        // The anchor: a 3-byte read of the counter.
        let anchor_call = now - setup.gap_us / 2.0;
        let anchor_count = count_at(now + latch_us);
        let mut counter = Counter::new(anchor_count.max(0) as u64 + 1_000_000, clock(anchor_call));
        let offset = counter.count() as i64 - anchor_count;
        counter.start_measuring();
        now += 150.0 + gap(&mut random);
        let mut next_read = setup.read_every_us;
        // The first status once the period is measured, at a random moment
        // of the period.
        let mut next_status = 700_000.0 + random.next() * setup.period_us;
        let status_between_polls = setup.status_every_us > 0.0 && !setup.status_after_burst;
        let end = setup.seconds * 1.0e6;
        while now < end {
            let call = now - setup.gap_us / 2.0;
            let seen = count_at(now + latch_us) + offset;
            let poll_end = now + poll_us;
            let returned = poll_end + setup.gap_us / 2.0;
            now = poll_end + gap(&mut random);
            let steps = match counter.poll(seen as u8, clock(call), clock(returned)) {
                Seen::Same => {
                    // The status after whichever transaction comes first, a
                    // poll that found nothing included: what the thread avoids.
                    if status_between_polls && now >= next_status {
                        outcome.statuses += 1;
                        next_status = now + setup.status_every_us;
                        now += setup.status_us;
                    }
                    continue;
                }
                Seen::Step { count, steps } => {
                    assert_eq!(count as i64, seen, "the extended count is the chip's");
                    steps
                }
            };
            outcome.steps += steps;
            outcome.lost_between += steps - 1;
            let burst_start = now;
            let first = count_at(burst_start + latch_us) + offset;
            let last = count_at(burst_start + burst_last_load_us) + offset;
            let burst_end = burst_start + burst_us;
            let burst_return = burst_end + setup.gap_us / 2.0;
            now = burst_end + gap(&mut random);
            let measured = counter.period_ns().is_some();
            let judged = counter.judge(clock(burst_return));
            match judged {
                Judged::Overtaken => {
                    outcome.overtaken += 1;
                    if measured {
                        outcome.overtaken_measured += 1;
                    }
                }
                Judged::Clean { .. } => {
                    outcome.kept += 1;
                    if first != last {
                        outcome.kept_but_mixed += 1;
                    }
                    if first != seen {
                        outcome.kept_but_miscounted += 1;
                    }
                }
            }
            // The wake's read, as the thread decides it.
            let mut read_went = false;
            if setup.read_every_us > 0.0 && burst_end >= next_read {
                let age = counter.age_us(clock(burst_return));
                if room_after_burst(age, SDP_READ_BUS_US, counter.rule_us()) || burst_end >= next_read + 1_000.0 {
                    next_read += setup.read_every_us;
                    outcome.reads += 1;
                    now += read_us + gap(&mut random);
                    read_went = true;
                }
            }
            // The status, as the thread places it: straight after a burst
            // that no read follows, with room for it, or after the first
            // such burst once it is late.
            if setup.status_every_us > 0.0 && setup.status_after_burst && !read_went {
                let age = counter.age_us(clock(burst_return));
                if publish_now(clock(burst_return), clock(next_status), age, counter.rule_us()) {
                    outcome.statuses += 1;
                    next_status = burst_return + setup.status_every_us;
                    now += setup.status_us;
                }
            }
            // The status after whichever transaction comes first: here,
            // after the burst and its read.
            if status_between_polls && now >= next_status {
                outcome.statuses += 1;
                next_status = now + setup.status_every_us;
                now += setup.status_us;
            }
        }
        outcome
    }

    fn base(period_us: f64) -> Setup {
        Setup {
            period_us,
            gap_us: 25.0,
            extra_us: 0.0,
            extra_chance: 0.0,
            read_every_us: 50_000.0 / 3.0,
            status_us: 0.0,
            status_every_us: 0.0,
            status_after_burst: true,
            seconds: 3.0,
            seed: 1,
        }
    }

    /// **The rule never keeps a mixed or miscounted burst**, at both
    /// revisions' rates and the fastest revision 0.9 allows, whatever the gap.
    #[test]
    fn no_mixed_burst_is_ever_kept() {
        for period in [1.0e6 / 1_880.0, 1.0e6 / 1_793.6, 1.0e6 / 1_974.0, 1.0e6 / 1_786.0] {
            for gap in [5.0, 20.0, 40.0, 60.0, 90.0, 150.0] {
                for seed in 1..=4 {
                    let outcome = simulate(Setup { gap_us: gap, seed, ..base(period) });
                    assert_eq!(outcome.kept_but_mixed, 0, "period {period:.1}, gap {gap}: {outcome:?}");
                    assert_eq!(outcome.kept_but_miscounted, 0, "period {period:.1}, gap {gap}: {outcome:?}");
                }
            }
        }
    }

    /// **With the driver's gaps small, nothing is dropped**: at 25 µs
    /// between transactions, the wake's reads included, every sample is kept
    /// once the period is measured, at 60 reads a second.
    #[test]
    fn small_gaps_keep_every_sample() {
        for period in [1.0e6 / 1_880.0, 1.0e6 / 1_793.6, 1.0e6 / 1_974.0] {
            for seed in 1..=5 {
                let outcome = simulate(Setup { seed, ..base(period) });
                assert_eq!(outcome.lost_between, 0, "{outcome:?}");
                assert_eq!(outcome.overtaken_measured, 0, "{outcome:?}");
                assert!(outcome.reads >= 170, "{outcome:?}");
            }
        }
    }

    /// **The largest gap with nothing dropped once the period is measured**,
    /// for bring-up's check of the gaps (printed with `--nocapture`): at
    /// 384 kHz, 46 µs at 1,880 Hz with the wake's reads, 62 at 1,793.6, and
    /// 38 at 1,974, the fastest revision 0.9 allows; at least 35 everywhere.
    /// The bus at 400 kHz would leave up to 6 µs more, with SCL's low phase
    /// out of the QMI8658C's specification (drivers/tower_bus.rs).
    #[test]
    fn the_gap_budget() {
        for (name, period) in [("1,880 Hz", 1.0e6 / 1_880.0), ("1,793.6 Hz", 1.0e6 / 1_793.6), ("1,974 Hz", 1.0e6 / 1_974.0)] {
            for read_every in [50_000.0 / 3.0, 0.0] {
                let mut largest = 0.0;
                let mut gap = 19.0;
                while gap < 150.0 {
                    gap += 1.0;
                    let mut dropped = 0;
                    for seed in 1..=4 {
                        let setup = Setup { gap_us: gap, read_every_us: read_every, seconds: 1.5, seed, ..base(period) };
                        let outcome = simulate(setup);
                        dropped += outcome.overtaken_measured + outcome.lost_between;
                    }
                    if dropped > 0 {
                        break;
                    }
                    largest = gap;
                }
                println!("{name}, wake reads {}: nothing dropped up to a gap of {largest} µs", read_every > 0.0);
                assert!(largest >= 35.0, "{name}: {largest}");
            }
        }
    }

    /// **Preemptions**: a gap of 25 µs, now and then much longer; samples may
    /// be lost, never mixed.
    #[test]
    fn preemptions_lose_samples_but_never_mix_them() {
        for (extra, chance) in [(50.0, 0.1), (200.0, 0.01), (2_000.0, 0.001)] {
            let mut total = Outcome::default();
            for seed in 1..=5 {
                let outcome = simulate(Setup { extra_us: extra, extra_chance: chance, seconds: 5.0, seed, ..base(1.0e6 / 1_880.0) });
                total.steps += outcome.steps;
                total.overtaken += outcome.overtaken;
                total.lost_between += outcome.lost_between;
                total.kept_but_mixed += outcome.kept_but_mixed;
                total.kept_but_miscounted += outcome.kept_but_miscounted;
            }
            println!(
                "extra up to {extra} µs in {:.1} % of gaps: {} steps, {} overtaken, {} lost between polls",
                chance * 100.0,
                total.steps,
                total.overtaken,
                total.lost_between
            );
            assert_eq!(total.kept_but_mixed, 0);
            assert_eq!(total.kept_but_miscounted, 0);
        }
    }

    /// **The status between two polls costs samples**: a pause of 200 µs once
    /// a second after whichever transaction comes first drops a sample in some
    /// of those seconds (about one in three, printed with `--nocapture`), as
    /// the bench saw at the same moment of the second; never a mixed one.
    #[test]
    fn the_status_between_polls_drops_samples() {
        let mut overtaken = 0;
        let mut statuses = 0;
        for seed in 1..=4 {
            let setup = Setup {
                status_us: 200.0,
                status_every_us: 1.0e6,
                status_after_burst: false,
                seconds: 30.0,
                seed,
                ..base(1.0e6 / 1_797.0)
            };
            let outcome = simulate(setup);
            assert_eq!(outcome.kept_but_mixed, 0, "{outcome:?}");
            assert_eq!(outcome.lost_between, 0, "{outcome:?}");
            overtaken += outcome.overtaken_measured;
            statuses += outcome.statuses;
        }
        println!("the status between polls: {overtaken} samples dropped in {statuses} seconds");
        assert!(overtaken > 0, "{overtaken} of {statuses}");
    }

    /// **The status after a burst costs none**: the same pause, placed by
    /// [`publish_now`] after a burst that no read follows, drops nothing with
    /// 25 µs between transactions or 35-39: up to 300 µs at either revision's
    /// rate and the bench's, up to 200 µs anywhere from 1,790 to 1,885
    /// samples/s (from 1,830 to 1,860, at 35 µs, 250 µs already costs
    /// samples); the wake's reads still made, every status published. At
    /// 1,880 samples/s and 35 µs the wake's reads are often overdue, and one
    /// that followed the status straight away would cost a sample.
    #[test]
    fn the_status_after_a_burst_drops_nothing() {
        // (rate, pause, seeds): 300 µs at the three rates, 200 across the range.
        let mut cases = Vec::new();
        for rate in [1_880.0, 1_793.6, 1_797.0] {
            cases.push((rate, 300.0, 4));
        }
        let mut rate = 1_790.0;
        while rate <= 1_885.0 {
            cases.push((rate, 200.0, 2));
            rate += 5.0;
        }
        for (gap, spread) in [(25.0, 0.0), (35.0, 4.0)] {
            for (rate, status, seeds) in &cases {
                for seed in 1..=*seeds {
                    let setup = Setup {
                        gap_us: gap,
                        extra_us: spread,
                        extra_chance: 1.0,
                        status_us: *status,
                        status_every_us: 1.0e6,
                        status_after_burst: true,
                        seconds: 30.0,
                        seed,
                        ..base(1.0e6 / rate)
                    };
                    let outcome = simulate(setup);
                    assert_eq!(outcome.kept_but_mixed, 0, "{outcome:?}");
                    assert_eq!(outcome.overtaken_measured, 0, "gap {gap}, {rate} Hz, status {status}: {outcome:?}");
                    assert_eq!(outcome.lost_between, 0, "gap {gap}, {rate} Hz, status {status}: {outcome:?}");
                    assert!(outcome.statuses >= 29, "{outcome:?}");
                    assert!(outcome.reads >= 1_790, "{outcome:?}");
                }
            }
        }
    }

    /// **When the status goes**: not before it is due; after a burst with
    /// room for its 200 µs; after any burst once 20 ms late; and before the
    /// counter's first step only then.
    #[test]
    fn when_the_status_goes() {
        let rule = 553;
        // 2 × 553 − (200 + 104 + 221 + 3 × 60) = 401 µs of age at most.
        assert!(!publish_now(999_999, 1_000_000, 300, rule));
        assert!(publish_now(1_000_000, 1_000_000, 300, rule));
        assert!(publish_now(1_000_000, 1_000_000, 401, rule));
        assert!(!publish_now(1_000_000, 1_000_000, 402, rule));
        assert!(!publish_now(1_019_999, 1_000_000, 500, rule));
        assert!(publish_now(1_020_000, 1_000_000, 500, rule));
        let unstepped = Counter::new(10, 0);
        assert!(!publish_now(1_000_000, 1_000_000, unstepped.age_us(1_000_000), rule));
        assert!(publish_now(1_020_000, 1_000_000, unstepped.age_us(1_020_000), rule));
    }

    /// **The counter's extension**: an ordinary step, none, across the byte's
    /// wrap, and a stall of 300 ms that the byte alone would misread.
    #[test]
    fn the_counter_extends_the_byte() {
        let mut counter = Counter::new(1_000, 0);
        assert_eq!(counter.poll((1_000u64 & 0xFF) as u8, 100, 200), Seen::Same);
        assert_eq!(counter.poll((1_001u64 & 0xFF) as u8, 532, 632), Seen::Step { count: 1_001, steps: 1 });
        let mut counter = Counter::new(255, 0);
        assert_eq!(counter.poll(0, 532, 632), Seen::Step { count: 256, steps: 1 });
        // 564 samples in 300 ms: the byte says 52, the clock says 2 wraps more.
        let mut counter = Counter::new(1_000, 0);
        let later = 1_000u64 + 564;
        let call = (564.0 * 1.0e6 / 1_880.0) as i64;
        assert_eq!(counter.poll((later & 0xFF) as u8, call, call + 100), Seen::Step { count: later, steps: 564 });
    }

    /// **The rule's arithmetic**, by hand: a step found by a poll right after
    /// a missed one, its burst in time, then one too late.
    #[test]
    fn the_rule_by_hand() {
        let mut counter = Counter::new(10, 0);
        // A poll at 125 µs still saw 10: the next step came after 200.
        assert_eq!(counter.poll(10, 125, 225), Seen::Same);
        assert_eq!(counter.poll(11, 250, 350), Seen::Step { count: 11, steps: 1 });
        // Earliest moment 125 + 75 = 200, latest 350 − 27 = 323; the burst
        // returned at 600: 400 µs later, within the provisional 505.
        assert_eq!(counter.judge(600), Judged::Clean { sample_us: (200 + 323) / 2 });
        // The next step: its earliest moment is now 200 + 505 = 705 at least,
        // and the poll called at 250 missed it: 325.
        assert_eq!(counter.poll(12, 650, 750), Seen::Step { count: 12, steps: 1 });
        // A burst returning at 1,300 is 595 µs after 705: overtaken.
        assert_eq!(counter.judge(1_300), Judged::Overtaken);
        // A step of three moves the earliest moment three constants on.
        assert_eq!(counter.poll(15, 2_400, 2_500), Seen::Step { count: 15, steps: 3 });
        // 705 + 3 × 505 = 2,220, later than the poll at 650's 725.
        assert_eq!(counter.judge(2_700), Judged::Clean { sample_us: (725 + 2_473) / 2 });
    }

    /// **The period**: measured from the steps after `start_measuring`, each
    /// found by a poll 125 µs after one that missed it; then the rule's
    /// constant is it less 2 µs.
    #[test]
    fn the_period_is_measured() {
        let period = 1.0e6 / 1_793.6;
        let mut counter = Counter::new(0, 0);
        counter.start_measuring();
        assert_eq!(counter.rule_us(), PROVISIONAL_RULE_US);
        let mut time = 0.0;
        for step in 1..=2_000u64 {
            time += period;
            let call = time as i64 + 10;
            assert_eq!(counter.poll((step - 1) as u8, call - 125, call - 25), Seen::Same);
            assert_eq!(counter.poll(step as u8, call, call + 100), Seen::Step { count: step, steps: 1 });
            let _ = counter.judge(call + 330);
        }
        let measured = counter.period_ns().expect("measured") as f64 / 1000.0;
        assert!((measured - period).abs() < 0.2, "{measured} against {period}");
        assert_eq!(counter.rule_us(), (counter.period_ns().unwrap_or(0) / 1000) - 2);
        assert!((counter.rate_hz().unwrap_or(0.0) - 1_793.6).abs() < 0.5);
    }

    // --- the wake's schedule ---

    /// **Reads a line**: 3 at 50 ms, 2 at 40 and 30 and 21, 1 at 20 and 10.
    #[test]
    fn reads_per_line_keep_them_20_ms_apart() {
        assert_eq!(reads_per_line(50_000), 3);
        assert_eq!(reads_per_line(40_000), 2);
        assert_eq!(reads_per_line(30_000), 2);
        assert_eq!(reads_per_line(21_000), 2);
        assert_eq!(reads_per_line(20_000), 1);
        assert_eq!(reads_per_line(10_000), 1);
    }

    /// **Every line period holds exactly n reads**, the last 2 ms before its
    /// line, all at most 20 ms apart, for every period protocol.md allows.
    #[test]
    fn each_line_gets_a_whole_number_of_reads() {
        for period_ms in 10..=50i64 {
            let period = period_ms * 1000;
            let grid = Grid { next_line_us: 7_777_777, period_us: period };
            let reads = reads_per_line(period);
            let mut due = next_read_due(grid, grid.next_line_us - 3 * period);
            let mut previous: Option<i64> = None;
            let mut per_line = std::collections::BTreeMap::new();
            while due < grid.next_line_us + 5 * period {
                // The line it belongs to: the first at or after it.
                let line = grid.next_line_us + (due - grid.next_line_us).div_euclid(period) * period
                    + match (due - grid.next_line_us).rem_euclid(period) {
                        0 => 0,
                        _ => period,
                    };
                *per_line.entry(line).or_insert(0) += 1;
                if let Some(before) = previous {
                    assert!(due - before <= READ_SPACING_MAX_US, "period {period_ms} ms: {} µs apart", due - before);
                }
                previous = Some(due);
                due = next_read_due(grid, due);
            }
            // The first and last lines are cut by the walk's ends.
            let counts: Vec<i64> = per_line.values().copied().collect();
            for count in &counts[1..counts.len() - 1] {
                assert_eq!(*count, reads, "period {period_ms} ms: {counts:?}");
            }
            // The last read of a line is 2 ms before it.
            assert_eq!(next_read_due(grid, grid.next_line_us - 2 * READ_LEAD_US), grid.next_line_us - READ_LEAD_US);
        }
    }

    /// **The room after a burst**: a read fits after a burst with time to
    /// spare, not after a late one; a slower chip leaves more; a counter
    /// that has not stepped yet, its age `i64::MAX`, leaves none.
    #[test]
    fn room_after_a_burst() {
        assert!(room_after_burst(400, SDP_READ_BUS_US, 529));
        assert!(!room_after_burst(490, SDP_READ_BUS_US, 529));
        assert!(room_after_burst(490, SDP_READ_BUS_US, 555));
        let unstepped = Counter::new(10, 0);
        assert!(!room_after_burst(unstepped.age_us(1_000), SDP_READ_BUS_US, 529));
    }

    // --- what a line carries ---

    /// **The RMS less the mean**: a constant has none; ±a has a; a mean
    /// offset changes nothing.
    #[test]
    fn rms_less_the_mean() {
        assert_eq!(rms_less_mean(4, 4 * 2048, 4 * 2048 * 2048), Some(0.0));
        // 100, −100, 100, −100: RMS 100.
        assert_eq!(rms_less_mean(4, 0, 4 * 10_000), Some(100.0));
        // The same about a mean of 2,048 (1 g).
        let samples = [2_148i64, 1_948, 2_148, 1_948];
        let sum: i64 = samples.iter().sum();
        let squares: i64 = samples.iter().map(|sample| sample * sample).sum();
        assert_eq!(rms_less_mean(4, sum, squares), Some(100.0));
        assert_eq!(rms_less_mean(1, 5, 25), None);
    }

    /// **`vibration_mg` over a line**: 100 counts RMS on z alone, the rest
    /// still, is 48.8 mg; the combined RMS of 100 on each axis, √3 times it.
    #[test]
    fn vibration_over_a_line() {
        let mut before = VibrationSums::new();
        before.add([10, -20, 2048]);
        let mut now = VibrationSums { ..before };
        for index in 0..20 {
            let swing = match index % 2 {
                0 => 100,
                _ => -100,
            };
            now.add([0, 0, 2048 + swing]);
        }
        let value = vibration_mg(&before, &now).expect("samples");
        assert!((value - 100.0 * 1000.0 / 2048.0).abs() < 0.01, "{value}");
        let mut all = VibrationSums::new();
        for index in 0..20 {
            let swing: i16 = match index % 2 {
                0 => 100,
                _ => -100,
            };
            all.add([swing, -swing, 2048 + swing]);
        }
        let value = vibration_mg(&VibrationSums::new(), &all).expect("samples");
        assert!((value - 3f32.sqrt() * 48.828_125).abs() < 0.01, "{value}");
        assert_eq!(vibration_mg(&all, &all), None);
    }

    /// **`wake_pa` over a line**: three reads' mean ÷ 60; none, `-`.
    #[test]
    fn the_wake_over_a_line() {
        let mut sums = WakeSums::new();
        let before = sums;
        for raw in [1290i16, 1293, 1296] {
            sums.add(raw);
        }
        assert!((wake_pa(&before, &sums).unwrap_or(0.0) - 21.55).abs() < 1e-4);
        assert_eq!(wake_pa(&sums, &sums), None);
        let mut lines = LineSums::new();
        let first = lines.take(sums, VibrationSums::new());
        assert!(first.wake_pa.is_some());
        assert!(lines.take(sums, VibrationSums::new()).wake_pa.is_none());
    }

    /// **The file's size**: 512 + 8 a frame; protocol.md's 150,912 bytes for
    /// 10 s at 1,880 Hz.
    #[test]
    fn the_files_size() {
        assert_eq!(file_bytes(18_800), 150_912);
        assert_eq!(file_bytes(56_400), 451_712);
        assert!(file_bytes(CAPACITY_FRAMES) >= file_bytes((30.0 * 2_074.0) as u32));
    }
}
