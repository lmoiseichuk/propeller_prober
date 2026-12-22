//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The vibration sensor's samples in 50 ms blocks, and the ceiling's 0.5 s** (protocol.md, "The
//! watch" and "Limits"), in two halves on two threads. The firmware's tower.rs hands each sample it
//! keeps to an [`Accumulator`], in the stand's axes and at its own moment, which only adds: every
//! 50 ms it closes a block and gives back the block's [`BlockSums`], integers. They cross to the
//! main loop through a [`Handover`], with no lock, and there a [`Levels`] works out the block's
//! level on each axis for the watch's vibration rule and the ceiling's level over the last 0.5 s,
//! which motor.rs judges against `vibration_limit_g` as it judges the hard power limit. [`Blocks`]
//! is the two halves on one thread, as the tests drive them.
//!
//! **One quantity, points.csv's**: each axis's RMS less its mean, in mg -- `vibration_x_mg` ...
//! `vibration_z_mg` over a block or over 0.5 s instead of a window -- worked exactly, as the
//! firmware's `rms_less_mean` works a window's, from each axis's sum and sum of squares in
//! counts: n² × variance = n × Σx² − (Σx)², in integers, then one division.
//!
//! ## The blocks
//!
//! A block begins at the first sample after the one before ended, and each next one 50 ms after
//! it, so that the blocks keep to the samples' own clock and do not drift; a sample at or after a
//! block's end closes it and begins the next. **A whole block with no sample** -- the sensor
//! silent, the stream restarted -- forgets the window: the next block begins at the sample that
//! came, and the ceiling waits for ten more. A block of fewer than two samples has no level, and
//! forgets the window too.
//!
//! ## The ceiling's window, and what one sample can do to it
//!
//! **The last ten blocks, 0.5 s, with the loudest left out** on each axis: the one whose samples
//! lie furthest from their own mean, Σ(x − mean)² the largest. The level is the RMS less the mean
//! of the other nine together, 0.45 s, and the window's level is its highest axis's.
//!
//! - **A wild sample** -- the tower's I2C has no CRC, and one corrupt byte makes one axis of one
//!   sample anything from −16 to +16 g -- lands in one block. Left out, that block takes the
//!   sample with it. Kept, it is not the loudest: another block's own Σ(x − mean)² is at least its
//!   own with the sample in it, and that block is the one left out in its place. Either way the
//!   nine kept spread no more than the true samples of nine blocks, but for the sample's share
//!   through its block's mean, 1/94 of its square, under 0.004 g² of variance: **one wild sample
//!   cannot raise the level above what nine true blocks show**, so it never stops a run on its
//!   own. Without the leaving out, one sample 17 g from the mean adds 17² ÷ 940 = 0.31 g² to the
//!   variance of 0.5 s at 1,880 samples a second: a still stand would read 0.55 g.
//! - **A phantom count** -- the lost-sample counter's jumps of 256 when a poll's byte is misread --
//!   feeds nothing here: only samples kept, with their axes read in their burst and their moment
//!   from the polls' times, are added, never a count. At worst a misread poll has its burst read
//!   the last sample again, a true value twice.
//! - **A loud vibration is not left out**: above the ceiling on every block, nine are still above
//!   it. A burst of 50 ms or less alone is, as a single wild sample would be.
//!
//! ## Two halves, and why
//!
//! **The tower's thread polls the sensor's counter back to back**, and whatever it does between a
//! burst and its next poll comes off the margin the overtaken rule leaves the next sample
//! (tower.rs): some 150 to 300 µs, by the sensor's rate and the bus's gaps. Firmware 0.6.0 worked
//! a block's levels and the ceiling's window out there, straight after the burst of the sample
//! that closed the block, and published them under a lock the main loop takes too: thousands of
//! instructions -- 128-bit products, six square roots and the divisions in double precision, all
//! in software, as the P4's core has single-precision floats only -- in some 6 KB of code run once
//! a block. **Measured**: its dry runs lost a median of 242 samples in a 10 s dwell, where 0.5.0's
//! lost 29, about one more for each of the dwell's 200 blocks. **Taken for the cause, not
//! measured**: that code's fetches from the flash, as tower.rs's `levelled` says; at the core's own
//! speed the work takes some 20 µs, which a simulation of the rule shows costs no sample.
//!
//! So **the tower's half is a few additions a sample and a few stores a block**: an [`Accumulator`]
//! sums, in integers, and a closed block's [`BlockSums`] go into a [`Handover`], which takes no
//! lock and allocates nothing. **The main loop's half does the rest**, in [`Levels`], where a slow
//! block costs no sample, as the tower's thread preempts the main loop whenever its bus has
//! finished: the same code on the same integers as before, so the same levels to the last bit,
//! which tests/vibration_handover.rs shows by replaying streams through 0.6.0's own blocks and
//! through the two halves.
//!
//! **No allocation, no lock and no print in the halves**: the [`Accumulator`] and [`Levels`] work
//! on fixed arrays alone, written in place, as [`Published::publish`] does, and the [`Handover`]'s
//! push and take on the slots it allocated once, when it was made; the firmware keeps its `Levels`
//! and `Published` behind a lock only the main loop takes. Only what the main loop reads out
//! allocates: [`Published::take`]'s blocks, and a stop's value.

use std::sync::atomic::{AtomicU32, Ordering};

use crate::types::{Axis, VibrationBlock};

/// A block's length.
pub const BLOCK_US: i64 = 50_000;

/// The blocks in the ceiling's window: 0.5 s.
pub const WINDOW_BLOCKS: usize = 10;

/// The ceiling's window, in µs.
pub const WINDOW_US: i64 = BLOCK_US * WINDOW_BLOCKS as i64;

/// The fewest samples in a block with a level.
pub const MIN_BLOCK_SAMPLES: u32 = 2;

/// **One block's sums, per axis**, in counts: the samples, their sum and their squares' sum.
/// A sample is an `i16`, so its square is at most 2³⁰, and an `i64` holds hours of them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Sums {
    samples: u32,
    sum: [i64; 3],
    square_sum: [i64; 3],
    /// Σ(x − mean)² on each axis, worked once when the block closes, so that the window's search
    /// for the loudest block compares numbers rather than working them again.
    spreads: [f64; 3],
}

impl Sums {
    /// No sample: a `const`, so that [`Levels::new`] can be a `const fn`, where `Default` cannot
    /// be called.
    const EMPTY: Sums = Sums {
        samples: 0,
        sum: [0; 3],
        square_sum: [0; 3],
        spreads: [0.0; 3],
    };

    /// **Σ(x − mean)² on `axis`**, in counts squared: (n × Σx² − (Σx)²) ÷ n, exact before the
    /// division. 0 for no sample.
    fn spread(&self, axis: usize) -> f64 {
        if self.samples == 0 {
            return 0.0;
        }
        let count = self.samples as i128;
        let sum = self.sum[axis] as i128;
        let scaled = count * self.square_sum[axis] as i128 - sum * sum;
        // Never negative in exact arithmetic; `max` guards a sum that could not be.
        scaled.max(0) as f64 / count as f64
    }
}

/// **The RMS less the mean** of `samples` samples from their sum and their squares' sum, in
/// counts: n² × variance = n × Σx² − (Σx)², exact in integers, then one division, as the
/// firmware's `rms_less_mean` works a window's. `None` under two samples.
pub fn rms_less_mean(samples: u64, sum: i64, square_sum: i64) -> Option<f64> {
    if samples < 2 {
        return None;
    }
    let count = samples as i128;
    let scaled = count * square_sum as i128 - (sum as i128) * (sum as i128);
    Some(((scaled.max(0)) as f64 / (count * count) as f64).sqrt())
}

/// **The ceiling's level at a block's end**: the highest axis's RMS less its mean over the last
/// 0.5 s, its loudest block left out on each axis, in mg.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowLevel {
    /// The last block's end.
    pub time_us: i64,
    pub axis: Axis,
    pub level_mg: f32,
}

/// **What a closed block gave**: its levels for the watch, and the ceiling's level once ten
/// blocks have run without a gap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Closed {
    pub block: Option<VibrationBlock>,
    pub window: Option<WindowLevel>,
}

// --- the tower's thread's half: sums ---------------------------------------------------------

/// **A closed block's sums**, as the tower's thread hands them to the main loop: integers, in
/// counts, nothing worked out yet. [`Levels::close`] makes its levels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlockSums {
    /// The block's end: its beginning plus [`BLOCK_US`].
    pub end_us: i64,
    pub samples: u32,
    /// Each axis's samples summed, and their squares, x, y and z.
    pub sum: [i64; 3],
    pub square_sum: [i64; 3],
    /// **The window begins again with this block**: since the block before it was handed over, a
    /// whole block went by with no sample, the stream began again ([`Accumulator::forget`]), or a
    /// block could not be handed over ([`Accumulator::begin_window_again`]). The first block is
    /// fresh too.
    pub fresh: bool,
}

/// **The tower's thread's half**: the block under way, summed sample by sample, closed every
/// 50 ms of the samples' own clock. Integers only, a few additions a sample: no division, no
/// float, no lock and no allocation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Accumulator {
    /// When the block under way began; `None` before the first sample and after a `forget`.
    began_us: Option<i64>,
    samples: u32,
    sum: [i64; 3],
    square_sum: [i64; 3],
    /// Whether the next block closed begins the window again ([`BlockSums::fresh`]).
    fresh: bool,
}

impl Accumulator {
    /// No sample yet. A `const fn`, as [`Published::new`] is.
    pub const fn new() -> Accumulator {
        Accumulator {
            began_us: None,
            samples: 0,
            sum: [0; 3],
            square_sum: [0; 3],
            fresh: true,
        }
    }

    /// **Everything forgotten**: the sensor stopped streaming, and its next sample begins afresh,
    /// the ceiling's window with it.
    pub fn forget(&mut self) {
        self.began_us = None;
        self.clear();
        self.fresh = true;
    }

    /// **The window begins again at the next block closed**, the block under way kept: a block
    /// that could not be handed over is a hole in the window, as a block with no sample is.
    pub fn begin_window_again(&mut self) {
        self.fresh = true;
    }

    /// **A sample kept**, in the stand's axes, at its moment: the block it closed, if it closed
    /// one, its sums.
    pub fn add(&mut self, stand: [i16; 3], sample_us: i64) -> Option<BlockSums> {
        let began_us = match self.began_us {
            Some(began_us) => began_us,
            None => {
                self.began_us = Some(sample_us);
                self.take_in(stand);
                return None;
            }
        };
        let end_us = began_us + BLOCK_US;
        if sample_us < end_us {
            self.take_in(stand);
            return None;
        }
        let closed = BlockSums {
            end_us,
            samples: self.samples,
            sum: self.sum,
            square_sum: self.square_sum,
            fresh: self.fresh,
        };
        self.fresh = false;
        // A whole block went by with no sample: the window starts again from this one, which
        // begins at its own moment.
        match sample_us >= end_us + BLOCK_US {
            true => {
                self.fresh = true;
                self.began_us = Some(sample_us);
            }
            false => self.began_us = Some(end_us),
        }
        self.clear();
        self.take_in(stand);
        Some(closed)
    }

    /// One sample added: its three axes, and their squares. An `i16` squared fits an `i64` with
    /// room for hours of them.
    fn take_in(&mut self, stand: [i16; 3]) {
        self.samples += 1;
        // `iter().enumerate()` gives each axis's place with its value.
        for (axis, value) in stand.iter().enumerate() {
            let value = *value as i64;
            self.sum[axis] += value;
            self.square_sum[axis] += value * value;
        }
    }

    /// The block under way emptied.
    fn clear(&mut self) {
        self.samples = 0;
        self.sum = [0; 3];
        self.square_sum = [0; 3];
    }
}

/// `Default` is [`Accumulator::new`], no sample yet.
impl Default for Accumulator {
    fn default() -> Accumulator {
        Accumulator::new()
    }
}

// --- from one thread to the other ---------------------------------------------------------------

/// **Blocks the hand-over holds**: 128, 6.4 s of them. The firmware's main loop takes every block
/// waiting each time it reads the ceiling's window, once a pass at least, and its task watchdog
/// restarts the board when the main loop goes 3 s without a pass. A read may come early in one
/// pass and the next late in the pass after, so two reads are at most 6 s apart, and at most 122
/// blocks close between them, 120 and one more at each end: a running board never has a block
/// refused, with 0.3 s to spare (the firmware's tower.rs checks the two when it compiles).
pub const HANDOVER_BLOCKS: usize = 128;

// **A power of two**, so that the slot a count names, `count % HANDOVER_BLOCKS`, moves on by one
// across the counts' wrap at 2³² as everywhere else: 2³² is then a whole number of rounds. Checked
// when the crate compiles: `const _` names no value, and a failed `assert!` in it stops the build.
const _: () = assert!(HANDOVER_BLOCKS.is_power_of_two());

/// A slot's 32-bit words: a [`BlockSums`] in pieces ([`BlockSums::store`]).
const SLOT_WORDS: usize = 16;

/// **Where each piece of a [`BlockSums`] lies in a slot**: the end, the samples, whether it is
/// fresh, then each axis's sum and each axis's squares' sum, every `i64` in two words.
const END_AT: usize = 0;
const SAMPLES_AT: usize = 2;
const FRESH_AT: usize = 3;
const SUM_AT: usize = 4;
const SQUARE_SUM_AT: usize = 10;

/// A slot: its words, each an atomic, so that two threads may share it with no `unsafe`.
type Slot = [AtomicU32; SLOT_WORDS];

impl BlockSums {
    /// **Into a [`Handover`]'s slot**, word by word, straight from the fields: a store each and
    /// nothing else, with no array built first and copied after, as this runs on the tower's
    /// thread. Each store `Relaxed`: the hand-over's counts order them ([`Handover`]).
    fn store(&self, slot: &Slot) {
        store_i64(slot, END_AT, self.end_us);
        slot[SAMPLES_AT].store(self.samples, Ordering::Relaxed);
        let fresh = match self.fresh {
            true => 1,
            false => 0,
        };
        slot[FRESH_AT].store(fresh, Ordering::Relaxed);
        for axis in 0..3 {
            store_i64(slot, SUM_AT + 2 * axis, self.sum[axis]);
            store_i64(slot, SQUARE_SUM_AT + 2 * axis, self.square_sum[axis]);
        }
    }

    /// **Out of a slot**, as [`BlockSums::store`] laid it out.
    fn load(slot: &Slot) -> BlockSums {
        let mut sums = BlockSums {
            end_us: load_i64(slot, END_AT),
            samples: slot[SAMPLES_AT].load(Ordering::Relaxed),
            fresh: slot[FRESH_AT].load(Ordering::Relaxed) != 0,
            ..BlockSums::default()
        };
        for axis in 0..3 {
            sums.sum[axis] = load_i64(slot, SUM_AT + 2 * axis);
            sums.square_sum[axis] = load_i64(slot, SQUARE_SUM_AT + 2 * axis);
        }
        sums
    }
}

/// **An `i64` into two of a slot's words** from `at`, the low half first: `as u32` keeps the low
/// 32 bits, and the arithmetic shift brings the high ones down, sign and all, which `as u32` then
/// keeps as bits. `#[inline]` lets the compiler put the two stores where they are called, where it
/// also sees that `at` is in the slot and drops the bounds checks.
#[inline]
fn store_i64(slot: &Slot, at: usize, value: i64) {
    slot[at].store(value as u32, Ordering::Relaxed);
    slot[at + 1].store((value >> 32) as u32, Ordering::Relaxed);
}

/// **An `i64` out of two of a slot's words** from `at`: the high half shifted back up and the low
/// one or'ed in, in `u64` so that no sign spreads, then the bits read as an `i64` again.
#[inline]
fn load_i64(slot: &Slot, at: usize) -> i64 {
    let low = slot[at].load(Ordering::Relaxed);
    let high = slot[at + 1].load(Ordering::Relaxed);
    (((high as u64) << 32) | low as u64) as i64
}

/// **The closed blocks' sums on their way from the tower's thread to the main loop**: a ring of
/// [`HANDOVER_BLOCKS`] slots that one thread fills and one side empties, with no lock, so that the
/// thread that pushes never waits, never lends its priority and never runs a lock's code.
///
/// **Two counts, each written by one side alone**: `pushed`, the blocks the pushing thread has put
/// in, and `taken`, those the other side has taken out. A push writes its slot, then moves
/// `pushed` on with `Release`: whoever then reads the count with `Acquire` sees the slot as it was
/// written. A take reads the slot, then moves `taken` on with `Release`, which a push reads with
/// `Acquire` before it writes over a slot: so no slot is written while it is read, and none is
/// read before it is written. A push into a full ring is refused, never written over the oldest.
///
/// **The slots are atomic words**, each read and written `Relaxed` -- a plain load or store on
/// the P4's RISC-V core, no more than a plain variable costs -- so that the ring needs no
/// `unsafe`: the two counts' order is what keeps a slot whole.
///
/// **One thread pushes** -- the tower's -- **and takes come one at a time** -- the firmware's,
/// under the main loop's lock: two pushes, or two takes, at once could hand a block over twice or
/// lose one, though never read memory unsafely.
#[derive(Debug)]
pub struct Handover {
    /// [`HANDOVER_BLOCKS`] slots, in one allocation of their own ([`Handover::new`]).
    slots: Box<[Slot]>,
    /// Blocks pushed since boot, wrapping: the pushing thread's.
    pushed: AtomicU32,
    /// Blocks taken since boot, wrapping: the taking side's.
    taken: AtomicU32,
}

impl Handover {
    /// **An empty ring**, its 8 KB of slots allocated here, once: the firmware makes its own in
    /// PSRAM, where they are easier to spare, by calling this inside `in_psram`. The slots are
    /// collected straight into their allocation, 64 bytes at a time: an array of them returned by
    /// value would be built whole on the caller's stack first, and then copied.
    pub fn new() -> Handover {
        // `repeat_with` makes each slot afresh, as an atomic is not `Copy`, and `take` stops at
        // the count; `collect` into a `Vec`, then `into_boxed_slice` keeps the allocation as it is.
        let slots: Vec<Slot> = std::iter::repeat_with(Slot::default)
            .take(HANDOVER_BLOCKS)
            .collect();
        Handover {
            slots: slots.into_boxed_slice(),
            pushed: AtomicU32::new(0),
            taken: AtomicU32::new(0),
        }
    }

    /// **A closed block's sums in**, for the other side to take: `false`, and nothing written, when
    /// the ring is full, [`HANDOVER_BLOCKS`] blocks waiting.
    pub fn push(&self, closed: BlockSums) -> bool {
        let pushed = self.pushed.load(Ordering::Relaxed);
        let taken = self.taken.load(Ordering::Acquire);
        // `wrapping_sub` counts the blocks waiting across the counts' wrap at 2³².
        if pushed.wrapping_sub(taken) as usize >= HANDOVER_BLOCKS {
            return false;
        }
        // `%` by a power of two, which the compiler makes a mask.
        let slot = &self.slots[pushed as usize % HANDOVER_BLOCKS];
        closed.store(slot);
        self.pushed.store(pushed.wrapping_add(1), Ordering::Release);
        true
    }

    /// **The oldest block waiting**, taken out; `None` when none waits.
    pub fn take(&self) -> Option<BlockSums> {
        let taken = self.taken.load(Ordering::Relaxed);
        let pushed = self.pushed.load(Ordering::Acquire);
        if pushed == taken {
            return None;
        }
        let slot = &self.slots[taken as usize % HANDOVER_BLOCKS];
        // Read whole before `taken` moves on: `Release` keeps these loads before that store, and
        // only then may a push write over the slot.
        let sums = BlockSums::load(slot);
        self.taken.store(taken.wrapping_add(1), Ordering::Release);
        Some(sums)
    }
}

/// `Default` is [`Handover::new`], empty.
impl Default for Handover {
    fn default() -> Handover {
        Handover::new()
    }
}

// --- the main loop's half: levels ---------------------------------------------------------------

/// **The main loop's half**: each closed block's levels, and the ceiling's level over the last ten
/// blocks, from the sums the tower's thread handed over: the last ten closed in a ring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Levels {
    /// mg per count: 1000 ÷ the sensor's counts per g.
    mg_per_count: f64,
    /// The last closed blocks, written round: `next` is where the next goes, `filled` how many
    /// hold one, up to [`WINDOW_BLOCKS`].
    ring: [Sums; WINDOW_BLOCKS],
    next: usize,
    filled: usize,
}

impl Levels {
    /// No block yet, for a sensor of `counts_per_g`: 2,048 at ±16 g. A `const fn`, as
    /// [`Published::new`] is, so that one can be a `static`.
    pub const fn new(counts_per_g: f32) -> Levels {
        Levels {
            mg_per_count: 1000.0 / counts_per_g as f64,
            ring: [Sums::EMPTY; WINDOW_BLOCKS],
            next: 0,
            filled: 0,
        }
    }

    /// **A block closed**, its sums as the tower's thread handed them over: its levels; into the
    /// ring, and the window's level once the ring is full. A fresh block empties the ring first;
    /// one under two samples has no level and empties it.
    pub fn close(&mut self, closed: BlockSums) -> Closed {
        if closed.fresh {
            self.forget_window();
        }
        let mut closing = Sums {
            samples: closed.samples,
            sum: closed.sum,
            square_sum: closed.square_sum,
            spreads: [0.0; 3],
        };
        if closing.samples < MIN_BLOCK_SAMPLES {
            self.forget_window();
            return Closed {
                block: None,
                window: None,
            };
        }
        let mut levels_mg = [0.0f32; 3];
        for (axis, level) in levels_mg.iter_mut().enumerate() {
            let counts = match rms_less_mean(
                closing.samples as u64,
                closing.sum[axis],
                closing.square_sum[axis],
            ) {
                Some(counts) => counts,
                None => 0.0,
            };
            *level = (counts * self.mg_per_count) as f32;
        }
        for axis in 0..3 {
            closing.spreads[axis] = closing.spread(axis);
        }
        self.ring[self.next] = closing;
        self.next = (self.next + 1) % WINDOW_BLOCKS;
        if self.filled < WINDOW_BLOCKS {
            self.filled += 1;
        }
        Closed {
            block: Some(VibrationBlock {
                time_us: closed.end_us,
                levels_mg,
            }),
            window: self.window(closed.end_us),
        }
    }

    /// **The ceiling's level** at `end_us`, once ten blocks have run: per axis, the RMS less the
    /// mean of the nine blocks left when the loudest is left out (the module's notes), and the
    /// highest axis.
    fn window(&self, end_us: i64) -> Option<WindowLevel> {
        if self.filled < WINDOW_BLOCKS {
            return None;
        }
        let mut highest: Option<WindowLevel> = None;
        for axis in Axis::ALL {
            let index = axis.index();
            // The loudest block on this axis: the first of the largest, on a tie.
            let mut loudest = 0;
            for (place, sums) in self.ring.iter().enumerate() {
                if sums.spreads[index] > self.ring[loudest].spreads[index] {
                    loudest = place;
                }
            }
            let mut kept = Sums::default();
            for (place, sums) in self.ring.iter().enumerate() {
                if place == loudest {
                    continue;
                }
                kept.samples += sums.samples;
                kept.sum[index] += sums.sum[index];
                kept.square_sum[index] += sums.square_sum[index];
            }
            let counts =
                match rms_less_mean(kept.samples as u64, kept.sum[index], kept.square_sum[index]) {
                    Some(counts) => counts,
                    None => continue,
                };
            let level_mg = (counts * self.mg_per_count) as f32;
            highest = match highest {
                Some(best) if best.level_mg >= level_mg => Some(best),
                _ => Some(WindowLevel {
                    time_us: end_us,
                    axis,
                    level_mg,
                }),
            };
        }
        highest
    }

    /// The ring emptied: the ceiling waits for ten blocks again.
    fn forget_window(&mut self) {
        self.ring = [Sums::EMPTY; WINDOW_BLOCKS];
        self.next = 0;
        self.filled = 0;
    }
}

// --- both halves on one thread ------------------------------------------------------------------

/// **The blocks, both halves on one thread**: an [`Accumulator`] whose closed blocks go straight to
/// [`Levels`]. What the board works out across its two threads, sample by sample, as the tests
/// drive it.
#[derive(Clone, Debug)]
pub struct Blocks {
    accumulator: Accumulator,
    levels: Levels,
}

impl Blocks {
    /// No sample yet, for a sensor of `counts_per_g`: 2,048 at ±16 g.
    pub fn new(counts_per_g: f32) -> Blocks {
        Blocks {
            accumulator: Accumulator::new(),
            levels: Levels::new(counts_per_g),
        }
    }

    /// **Everything forgotten**: the sensor stopped streaming, and its next sample begins afresh.
    pub fn forget(&mut self) {
        self.accumulator.forget();
    }

    /// **A sample kept**, in the stand's axes, at its moment: the block it closed, if it closed
    /// one -- its levels, and the ceiling's level with ten blocks behind it.
    pub fn add(&mut self, stand: [i16; 3], sample_us: i64) -> Option<Closed> {
        match self.accumulator.add(stand, sample_us) {
            Some(closed) => Some(self.levels.close(closed)),
            None => None,
        }
    }
}

// --- what the main loop's readers take --------------------------------------------------------

/// **How many closed blocks wait for the watch** in [`Published`]: 0.8 s of them, many more than
/// a pass's longest gap; an older one is written over.
pub const BLOCKS_KEPT: usize = 16;

/// **The levelled blocks, as the main loop's readers take them**: the newest [`BLOCKS_KEPT`]
/// blocks' levels, for the watch, and the ceiling's level at the newest, for motor.rs, each
/// counted so that a reader tells a new one. The firmware keeps one beside its [`Levels`], behind a
/// lock only the main loop takes: each look first takes the blocks the tower's thread has handed
/// over since, closes each in [`Levels::close`] and [`Published::publish`]es what it gave, then
/// reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Published {
    blocks: [VibrationBlock; BLOCKS_KEPT],
    /// Blocks closed since boot: the newest is at `(count - 1) % BLOCKS_KEPT`.
    count: u64,
    window: Option<WindowLevel>,
    /// Windows since boot, wrapping: motor.rs judges each new one once.
    windows: u32,
}

impl Published {
    /// Nothing closed yet. A `const fn`, so that one can be a `static`, built when the program
    /// compiles; the firmware keeps its own beside its [`Levels`], made once in PSRAM.
    pub const fn new() -> Published {
        Published {
            blocks: [VibrationBlock {
                time_us: 0,
                levels_mg: [0.0; 3],
            }; BLOCKS_KEPT],
            count: 0,
            window: None,
            windows: 0,
        }
    }

    /// **A closed block published**: its levels into the ring, the window's level beside them
    /// when it has one.
    pub fn publish(&mut self, closed: Closed) {
        if let Some(block) = closed.block {
            let place = (self.count % BLOCKS_KEPT as u64) as usize;
            self.blocks[place] = block;
            self.count += 1;
        }
        if let Some(window) = closed.window {
            self.window = Some(window);
            // `wrapping_add`: after four billion windows, 6.8 years, the count wraps, as motor.rs
            // compares counts for change, not size.
            self.windows = self.windows.wrapping_add(1);
        }
    }

    /// **The blocks closed since `seen`**, oldest first -- at most the newest [`BLOCKS_KEPT`],
    /// should the main loop have been away longer -- and `seen` moved on to the newest.
    pub fn take(&self, seen: &mut u64) -> Vec<VibrationBlock> {
        let mut first = *seen;
        if self.count > first + BLOCKS_KEPT as u64 {
            first = self.count - BLOCKS_KEPT as u64;
        }
        let mut blocks = Vec::new();
        for number in first..self.count {
            blocks.push(self.blocks[(number % BLOCKS_KEPT as u64) as usize]);
        }
        *seen = self.count;
        blocks
    }

    /// The blocks closed since boot, for a run to take only those after its start.
    pub fn count(&self) -> u64 {
        self.count
    }

    /// **The ceiling's newest level and its count**; `None` before ten blocks have run.
    pub fn window(&self) -> Option<(u32, WindowLevel)> {
        match self.window {
            Some(window) => Some((self.windows, window)),
            None => None,
        }
    }
}

/// `Default` is [`Published::new`], nothing closed.
impl Default for Published {
    fn default() -> Published {
        Published::new()
    }
}

/// **The motor's side of the ceiling** (the firmware's motor.rs): the experiment's own ceiling while
/// it holds the motor, and which window was judged last, so that each is judged once. motor.rs
/// keeps one, hands it each pass's newest window and acts on the answer, so that every decision
/// here is tested on the desktop, as the speed loop's are.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ceiling {
    /// The window last judged, by its count: [`Published`] counts them from 1, so 0 is none.
    last_count: u32,
    /// **The experiment's own ceiling**, its setup's `vibration_limit_g`, from its arming to the
    /// next disarming; `None` outside one, when the kept parameter's applies.
    pub experiment_limit_g: Option<f32>,
}

impl Ceiling {
    /// No window judged, no experiment's ceiling. A `const fn`, as [`Published::new`] is.
    pub const fn new() -> Ceiling {
        Ceiling {
            last_count: 0,
            experiment_limit_g: None,
        }
    }

    /// **The ceiling in force**, in g RMS: the experiment's own, else the kept parameter's,
    /// `kept_limit_g`; 0 is off.
    pub fn limit_g(&self, kept_limit_g: f32) -> f32 {
        match self.experiment_limit_g {
            Some(limit_g) => limit_g,
            None => kept_limit_g,
        }
    }

    /// **One pass's judgement**: the newest window, `(count, level)` as [`Published::window`] gives
    /// it, judged once, when its count is new, against the ceiling in force -- and only while the
    /// throttle turns the motor, `running`: at zero throttle a stop could do no more, and a dry
    /// run's throttle never rises. A window that comes while the motor is not running is used up
    /// all the same, never judged later. The window and the ceiling it passed when the motor must
    /// stop, for the stop's value ([`stop_value`]); `None` otherwise.
    pub fn judge(
        &mut self,
        newest: Option<(u32, WindowLevel)>,
        running: bool,
        kept_limit_g: f32,
    ) -> Option<(WindowLevel, f32)> {
        let (count, window) = match newest {
            Some(newest) => newest,
            None => return None,
        };
        // The same count is the same window: the sensor stopped, or no block has closed since.
        if count == self.last_count {
            return None;
        }
        self.last_count = count;
        if !running {
            return None;
        }
        let limit_g = self.limit_g(kept_limit_g);
        match above_ceiling(&window, limit_g) {
            true => Some((window, limit_g)),
            false => None,
        }
    }
}

/// **Whether the ceiling stops the motor**: a window's level above `limit_g`, g RMS; never with
/// a ceiling of 0, which turns it off. A level *at* the ceiling is under it.
pub fn above_ceiling(window: &WindowLevel, limit_g: f32) -> bool {
    if limit_g <= 0.0 {
        return false;
    }
    window.level_mg > limit_g * 1000.0
}

/// **The `stop` line's value for `vibration_high`** (protocol.md, "Limits"): the axis, its level
/// in g RMS to 0.01, the ceiling in g and the speed in whole RPM, separated by colons, `-` for a
/// speed not known: `y:11.42:11:5950`. One word, as a line's value must be, and every part the
/// banner says.
pub fn stop_value(window: &WindowLevel, limit_g: f32, rpm: Option<f32>) -> String {
    let speed = match rpm {
        Some(rpm) if rpm.is_finite() => format!("{}", rpm.round() as i64),
        _ => "-".to_string(),
    };
    format!(
        "{}:{:.2}:{}:{}",
        window.axis.word(),
        window.level_mg / 1000.0,
        limit_g,
        speed
    )
}

/// **A `vibration_high` stop's value read back**: the axis, the level and the ceiling in g, and
/// the speed in RPM when there was one; `None` for a value not of that form.
pub fn read_stop_value(value: &str) -> Option<(Axis, f32, f32, Option<f32>)> {
    let parts: Vec<&str> = value.split(':').collect();
    if parts.len() != 4 {
        return None;
    }
    // A tuple matched whole: every part must read, or the value is not of the form.
    let (axis, level_g, limit_g) = match (
        Axis::from_word(parts[0]),
        finite(parts[1]),
        finite(parts[2]),
    ) {
        (Some(axis), Some(level_g), Some(limit_g)) => (axis, level_g, limit_g),
        _ => return None,
    };
    let speed = match (parts[3], finite(parts[3])) {
        ("-", _) => None,
        (_, Some(rpm)) => Some(rpm),
        (_, None) => return None,
    };
    Some((axis, level_g, limit_g, speed))
}

/// A finite number from its text; `None` otherwise.
fn finite(text: &str) -> Option<f32> {
    match text.parse::<f32>() {
        Ok(value) if value.is_finite() => Some(value),
        _ => None,
    }
}
