//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The two halves give what one thread gave** (src/vibration.rs, "Two halves, and why"): streams
//! of samples -- a still stand and loud resonances, wild samples, samples lost, gaps of whole
//! blocks, lone samples, the stream begun again -- replayed through firmware 0.6.0's own blocks,
//! kept here word for word as [`reference`], and through the tower's half ([`Accumulator`]), the
//! hand-over ([`Handover`]) and the main loop's half ([`Levels`]), the main loop looking at random
//! moments, every pass or after seconds away. Every block's levels, every window, the published
//! blocks the watch takes and the ceiling's every judgement are the same, to the last bit of every
//! float. And the hand-over itself: whole blocks across two threads, refused only when full.

// **The crate's own style, as src/lib.rs explains it**: an `Option`'s outcomes spelled out in a
// `match`, rather than folded into `map` or `unwrap_or`. A test file is a crate of its own, so it
// allows the same lints again; 0.6.0's code below is kept as it was.
#![allow(clippy::manual_map, clippy::manual_unwrap_or)]

use std::sync::Arc;

use experiment::vibration::{
    Accumulator, BlockSums, Blocks, Ceiling, Closed, Handover, Levels, Published, BLOCK_US,
    HANDOVER_BLOCKS, WINDOW_BLOCKS,
};
use experiment::VibrationBlock;

/// The sensor's counts per g at ±16 g.
const COUNTS_PER_G: f32 = 2048.0;

/// **The longest the main loop may be away between two looks** on a running board: two passes,
/// each within the firmware's 3 s task watchdog, a look early in the first and the next late in
/// the second ([`HANDOVER_BLOCKS`] says so).
const LONGEST_AWAY_US: i64 = 6_000_000;

/// **Firmware 0.6.0's blocks, word for word** (crates/experiment/src/vibration.rs at that
/// release): both halves in one, as the tower's thread ran them after every burst that closed a
/// block. Only its two result types, `WindowLevel` and `Closed`, are the crate's, which are the
/// same, so that the two sides' results compare directly.
mod reference {
    use experiment::vibration::{Closed, WindowLevel, BLOCK_US, MIN_BLOCK_SAMPLES, WINDOW_BLOCKS};
    use experiment::{Axis, VibrationBlock};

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
        /// One sample added: its three axes.
        fn add(&mut self, stand: [i16; 3]) {
            self.samples += 1;
            // `iter().enumerate()` gives each axis's place with its value.
            for (axis, value) in stand.iter().enumerate() {
                let value = *value as i64;
                self.sum[axis] += value;
                self.square_sum[axis] += value * value;
            }
        }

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

    /// **The blocks as the tower's thread fills them**: the one under way and the last ten closed.
    #[derive(Clone, Debug)]
    pub struct Blocks {
        /// mg per count: 1000 ÷ the sensor's counts per g.
        mg_per_count: f64,
        /// When the block under way began; `None` before the first sample and after a gap.
        began_us: Option<i64>,
        current: Sums,
        /// The last closed blocks, written round: `next` is where the next goes, `filled` how many
        /// hold one, up to [`WINDOW_BLOCKS`].
        ring: [Sums; WINDOW_BLOCKS],
        next: usize,
        filled: usize,
    }

    impl Blocks {
        /// No sample yet, for a sensor of `counts_per_g`: 2,048 at ±16 g.
        pub fn new(counts_per_g: f32) -> Blocks {
            Blocks {
                mg_per_count: 1000.0 / counts_per_g as f64,
                began_us: None,
                current: Sums::default(),
                ring: [Sums::default(); WINDOW_BLOCKS],
                next: 0,
                filled: 0,
            }
        }

        /// **Everything forgotten**: the sensor stopped streaming, and its next sample begins afresh.
        pub fn forget(&mut self) {
            self.began_us = None;
            self.current = Sums::default();
            self.forget_window();
        }

        /// **A sample kept**, in the stand's axes, at its moment: the block it closed, if it closed
        /// one -- its levels, and the ceiling's level with ten blocks behind it.
        pub fn add(&mut self, stand: [i16; 3], sample_us: i64) -> Option<Closed> {
            let began_us = match self.began_us {
                Some(began_us) => began_us,
                None => {
                    self.began_us = Some(sample_us);
                    self.current.add(stand);
                    return None;
                }
            };
            let end_us = began_us + BLOCK_US;
            if sample_us < end_us {
                self.current.add(stand);
                return None;
            }
            let closed = self.close(end_us);
            // A whole block went by with no sample: the window starts again from this one.
            match sample_us >= end_us + BLOCK_US {
                true => {
                    self.forget_window();
                    self.began_us = Some(sample_us);
                }
                false => self.began_us = Some(end_us),
            }
            self.current = Sums::default();
            self.current.add(stand);
            Some(closed)
        }

        /// **The block under way closed at `end_us`**: its levels; into the ring, and the window's
        /// level once the ring is full. One under two samples has no level and empties the window.
        fn close(&mut self, end_us: i64) -> Closed {
            if self.current.samples < MIN_BLOCK_SAMPLES {
                self.forget_window();
                return Closed {
                    block: None,
                    window: None,
                };
            }
            let mut levels_mg = [0.0f32; 3];
            for (axis, level) in levels_mg.iter_mut().enumerate() {
                let counts = match rms_less_mean(
                    self.current.samples as u64,
                    self.current.sum[axis],
                    self.current.square_sum[axis],
                ) {
                    Some(counts) => counts,
                    None => 0.0,
                };
                *level = (counts * self.mg_per_count) as f32;
            }
            let mut closing = self.current;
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
                    time_us: end_us,
                    levels_mg,
                }),
                window: self.window(end_us),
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
                let counts = match rms_less_mean(
                    kept.samples as u64,
                    kept.sum[index],
                    kept.square_sum[index],
                ) {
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
            self.ring = [Sums::default(); WINDOW_BLOCKS];
            self.next = 0;
            self.filled = 0;
        }
    }
}

/// A small random generator (xorshift64*), so that the streams need no crate and replay the same.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A whole number in `0..bound`.
    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }

    /// A number in [0, 1).
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// `true` with `chance`.
    fn chance(&mut self, chance: f64) -> bool {
        self.unit() < chance
    }
}

/// What the tower's thread does next with its blocks.
#[derive(Clone, Copy, Debug)]
enum Event {
    /// A sample kept, in the stand's axes, at its moment.
    Sample([i16; 3], i64),
    /// The stream begun again: everything forgotten.
    Forget,
}

/// **What a stream holds** beside its samples, its wild ones and the few it loses.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// Everything the board may see: gaps of whole blocks, lone samples, the stream begun again.
    Eventful,
    /// None of those: a block closed every 50 ms, so that the main loop's longest absences find
    /// the most blocks waiting.
    Steady,
}

/// A value in counts, clipped to the sensor's `i16`, as a vibration past ±16 g clips.
fn clipped(value: f64) -> i16 {
    value.round().clamp(i16::MIN as f64, i16::MAX as f64) as i16
}

/// **A stream of `count` samples** at about 1,880 a second, its moments jittered as the polls'
/// middles are: stretches of a still stand and of sines up to 20 g on any axis, clipping at the
/// rails; now and then a wild sample, anything an `i16` holds on one axis; samples lost, one to
/// three; and in an eventful stream, whole blocks of samples lost, a lone sample in its block, the
/// stream begun again after a pause.
fn stream(seed: u64, count: usize, kind: Kind) -> Vec<Event> {
    let mut random = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let period_us = 1.0e6 / (1_800.0 + random.unit() * 160.0);
    let mut events = Vec::with_capacity(count + count / 100);
    let mut time_us = 1.0e6 + random.unit() * 1.0e6;
    let mut amplitudes = [0.0f64; 3];
    let mut frequencies = [157.0f64; 3];
    let mut noise = 10.0;
    let mut gravity = [0.0, 0.0, COUNTS_PER_G as f64];
    let mut stretch_left = 0;
    while events.len() < count {
        if stretch_left == 0 {
            stretch_left = 500 + random.below(4_000);
            for axis in 0..3 {
                // A still stand half the time, else up to 20 g, past the rails.
                amplitudes[axis] = match random.chance(0.5) {
                    true => random.unit() * 0.05 * COUNTS_PER_G as f64,
                    false => random.unit() * 20.0 * COUNTS_PER_G as f64,
                };
                frequencies[axis] = 20.0 + random.unit() * 400.0;
            }
            noise = random.unit() * 80.0;
            gravity = match random.below(3) {
                0 => [COUNTS_PER_G as f64, 0.0, 0.0],
                1 => [0.0, -(COUNTS_PER_G as f64), 0.0],
                _ => [0.0, 0.0, COUNTS_PER_G as f64],
            };
        }
        stretch_left -= 1;
        time_us += period_us;
        // Samples lost: a few, or whole blocks of them. `&&` draws the chance only for an
        // eventful stream.
        if random.chance(0.01) {
            time_us += period_us * (1 + random.below(3)) as f64;
        }
        if kind == Kind::Eventful && random.chance(0.000_5) {
            time_us += period_us * (60 + random.below(400)) as f64;
        }
        // The stream begun again, after its turn-on and the period measured.
        if kind == Kind::Eventful && random.chance(0.000_3) {
            events.push(Event::Forget);
            time_us += 300_000.0 + random.unit() * 1.2e6;
        }
        let seconds = time_us / 1.0e6;
        let mut sample = [0i16; 3];
        for (axis, value) in sample.iter_mut().enumerate() {
            let wave = (2.0 * std::f64::consts::PI * frequencies[axis] * seconds).sin();
            let jitter = (random.unit() - 0.5) * 2.0 * noise;
            *value = clipped(gravity[axis] + amplitudes[axis] * wave + jitter);
        }
        // A wild sample: one corrupt byte, one axis anything an i16 holds.
        if random.chance(0.002) {
            let axis = random.below(3) as usize;
            sample[axis] = random.next() as u16 as i16;
        }
        // The moment: the middle of the time the step may have happened in, within 60 µs of it.
        let moment_us = (time_us + (random.unit() - 0.5) * 120.0).round() as i64;
        events.push(Event::Sample(sample, moment_us));
        // A lone sample: the next one 60 to 90 ms on, alone in its block.
        if kind == Kind::Eventful && random.chance(0.000_3) {
            time_us += 60_000.0 + random.unit() * 30_000.0;
        }
    }
    events
}

/// **Every float of a closed block's results, as bits**: `assert_eq!` on the structs compares
/// floats by value, where -0.0 equals 0.0; the bits are the same only when the arithmetic is.
fn bits(closed: &Closed) -> Vec<u32> {
    let mut bits = Vec::new();
    if let Some(block) = closed.block {
        for level in block.levels_mg {
            bits.push(level.to_bits());
        }
    }
    if let Some(window) = closed.window {
        bits.push(window.level_mg.to_bits());
    }
    bits
}

/// The watch's blocks, their levels as bits, for the same comparison.
fn block_bits(blocks: &[VibrationBlock]) -> Vec<(i64, [u32; 3])> {
    let mut bits = Vec::new();
    for block in blocks {
        let levels = [
            block.levels_mg[0].to_bits(),
            block.levels_mg[1].to_bits(),
            block.levels_mg[2].to_bits(),
        ];
        bits.push((block.time_us, levels));
    }
    bits
}

/// **One look of the main loop, on both sides**: what the watch takes, and the ceiling's
/// judgement, the motor running, at a ceiling low enough to fire now and then.
struct Look {
    seen: u64,
    ceiling: Ceiling,
}

impl Look {
    fn new() -> Look {
        Look {
            seen: 0,
            ceiling: Ceiling::new(),
        }
    }

    fn look(&mut self, published: &Published) -> (Vec<VibrationBlock>, Option<u32>) {
        let blocks = published.take(&mut self.seen);
        let judged = self.ceiling.judge(published.window(), true, 2.0);
        let fired = match judged {
            Some((window, _)) => Some(window.level_mg.to_bits()),
            None => None,
        };
        (blocks, fired)
    }
}

/// **What one replay counted**, to show that the streams exercised every path.
#[derive(Debug, Default)]
struct Replayed {
    blocks: u64,
    levelled: u64,
    windows: u64,
    fired: u64,
    looks: u64,
    longest_wait: usize,
}

/// **How long the main loop stays away before its next look**, in µs: mostly a pass, its
/// millisecond's sleep and a little more, one to a few samples; now and then up to a second;
/// rarely up to [`LONGEST_AWAY_US`], when as many blocks wait as can on a running board.
fn away_us(random: &mut Random) -> i64 {
    match random.below(1_000) {
        0..=2 => 1 + random.below(LONGEST_AWAY_US as u64) as i64,
        3..=30 => 1 + random.below(1_000_000) as i64,
        _ => 500 + random.below(2_000) as i64,
    }
}

/// **One stream replayed both ways**, the main loop looking at the first event once it has been
/// away for [`away_us`] on the samples' clock: as many blocks wait for it as close in that time, up
/// to some 120 after the longest. Every block closed, every look's published blocks and the
/// ceiling's every judgement compared.
fn replay(seed: u64, count: usize, kind: Kind) -> Replayed {
    let events = stream(seed, count, kind);
    // The looks' own generator, apart from the stream's, never seeded with 0, which xorshift
    // would keep at 0.
    let mut random = Random((seed ^ 0x5DEE_CE66D) | 1);
    let mut replayed = Replayed::default();

    // Firmware 0.6.0: the blocks and the published copy on the tower's thread.
    let mut old_blocks = reference::Blocks::new(COUNTS_PER_G);
    let mut old_published = Published::new();
    let mut old_look = Look::new();
    let mut old_closed: Vec<Closed> = Vec::new();

    // The two halves: sums on the tower's thread, levels where the main loop looks.
    let mut accumulator = Accumulator::new();
    let handover = Handover::new();
    let mut levels = Levels::new(COUNTS_PER_G);
    let mut new_published = Published::new();
    let mut new_look = Look::new();
    let mut new_closed: Vec<Closed> = Vec::new();
    let mut waiting = 0usize;

    // The crate's own one-thread composition, beside them.
    let mut both = Blocks::new(COUNTS_PER_G);

    // The samples' clock, the newest sample's moment, and when the main loop looks next: `None`
    // until its first look, at the first event.
    let mut now_us = 0i64;
    let mut look_at_us: Option<i64> = None;
    for event in events {
        match event {
            Event::Forget => {
                old_blocks.forget();
                accumulator.forget();
                both.forget();
            }
            Event::Sample(stand, moment_us) => {
                now_us = moment_us;
                let old = old_blocks.add(stand, moment_us);
                let sums = accumulator.add(stand, moment_us);
                let one_thread = both.add(stand, moment_us);
                assert_eq!(
                    old.is_some(),
                    sums.is_some(),
                    "seed {seed}: a block closed on one side only"
                );
                assert_eq!(old, one_thread, "seed {seed}: the crate's Blocks");
                if let Some(old) = old {
                    old_published.publish(old);
                    old_closed.push(old);
                }
                if let Some(sums) = sums {
                    assert!(
                        handover.push(sums),
                        "seed {seed}: a push refused with {waiting} waiting"
                    );
                    waiting += 1;
                    replayed.longest_wait = replayed.longest_wait.max(waiting);
                }
            }
        }
        let due = match look_at_us {
            Some(look_at_us) => now_us >= look_at_us,
            None => true,
        };
        if !due {
            continue;
        }
        // The main loop's look: the hand-over emptied into the levels, then both sides read.
        while let Some(sums) = handover.take() {
            let closed = levels.close(sums);
            new_published.publish(closed);
            new_closed.push(closed);
        }
        waiting = 0;
        assert_eq!(old_closed, new_closed, "seed {seed}: the blocks closed");
        let old_bits: Vec<Vec<u32>> = old_closed.iter().map(bits).collect();
        let new_bits: Vec<Vec<u32>> = new_closed.iter().map(bits).collect();
        assert_eq!(old_bits, new_bits, "seed {seed}: the levels' bits");
        for closed in &old_closed {
            replayed.blocks += 1;
            if closed.block.is_some() {
                replayed.levelled += 1;
            }
            if closed.window.is_some() {
                replayed.windows += 1;
            }
        }
        old_closed.clear();
        new_closed.clear();
        assert_eq!(
            old_published, new_published,
            "seed {seed}: the published copy"
        );
        let (old_taken, old_fired) = old_look.look(&old_published);
        let (new_taken, new_fired) = new_look.look(&new_published);
        assert_eq!(
            block_bits(&old_taken),
            block_bits(&new_taken),
            "seed {seed}: the watch's blocks"
        );
        assert_eq!(old_fired, new_fired, "seed {seed}: the ceiling's judgement");
        if old_fired.is_some() {
            replayed.fired += 1;
        }
        replayed.looks += 1;
        look_at_us = Some(now_us + away_us(&mut random));
    }
    replayed
}

/// **Every block, window, published copy and judgement the same as 0.6.0's**, to the bit, over
/// streams of a minute and more each, six eventful and two steady, the main loop looking every
/// pass or after up to 6 s away; and the streams reach every path: levels, windows, blocks
/// without a level, the ceiling fired, the hand-over holding over a hundred blocks.
#[test]
fn the_two_halves_give_0_6_0_s_levels_to_the_bit() {
    let mut total = Replayed::default();
    for seed in 1..=8 {
        let kind = match seed {
            1..=6 => Kind::Eventful,
            _ => Kind::Steady,
        };
        let replayed = replay(seed, 150_000, kind);
        total.blocks += replayed.blocks;
        total.levelled += replayed.levelled;
        total.windows += replayed.windows;
        total.fired += replayed.fired;
        total.looks += replayed.looks;
        total.longest_wait = total.longest_wait.max(replayed.longest_wait);
    }
    println!("{total:?}");
    assert!(total.blocks > 8_000, "{total:?}");
    assert!(
        total.levelled < total.blocks,
        "no block without a level: {total:?}"
    );
    assert!(
        total.windows > 3_000 && total.windows < total.levelled,
        "{total:?}"
    );
    assert!(total.fired > 10, "the ceiling never fired: {total:?}");
    assert!(
        total.longest_wait > 100 && total.longest_wait < HANDOVER_BLOCKS,
        "the hand-over never held many: {total:?}"
    );
}

/// **A block's sums cross whole**: every `i64` and the count at their extremes, and the fresh
/// flag, come out as they went in, in order.
#[test]
fn a_block_s_sums_cross_whole() {
    let handover = Handover::new();
    let extremes = [
        BlockSums {
            end_us: i64::MIN,
            samples: u32::MAX,
            sum: [i64::MAX, -1, 0],
            square_sum: [i64::MAX, 1 << 40, 0],
            fresh: true,
        },
        BlockSums {
            end_us: i64::MAX,
            samples: 0,
            sum: [i64::MIN, 1, -(1 << 33)],
            square_sum: [0, (1 << 32) - 1, 1 << 32],
            fresh: false,
        },
        BlockSums::default(),
    ];
    for sums in extremes {
        assert!(handover.push(sums));
    }
    for sums in extremes {
        assert_eq!(handover.take(), Some(sums));
    }
    assert_eq!(handover.take(), None);
}

/// **A full hand-over refuses, and never writes over**: [`HANDOVER_BLOCKS`] blocks wait, one more
/// is refused, those waiting come out in order, and it fills and empties again, round and round.
#[test]
fn a_full_hand_over_refuses_and_keeps_its_blocks() {
    let handover = Handover::default();
    let block = |number: i64| BlockSums {
        end_us: number * BLOCK_US,
        samples: number as u32,
        ..BlockSums::default()
    };
    let mut next_in = 0i64;
    let mut next_out = 0i64;
    for _round in 0..5 {
        for _ in 0..HANDOVER_BLOCKS {
            assert!(handover.push(block(next_in)));
            next_in += 1;
        }
        assert!(
            !handover.push(block(next_in)),
            "a block taken into a full hand-over"
        );
        for _ in 0..HANDOVER_BLOCKS / 2 {
            assert_eq!(handover.take(), Some(block(next_out)));
            next_out += 1;
        }
        for _ in 0..HANDOVER_BLOCKS / 2 {
            assert!(handover.push(block(next_in)));
            next_in += 1;
        }
        while let Some(taken) = handover.take() {
            assert_eq!(taken, block(next_out));
            next_out += 1;
        }
        assert_eq!(next_in, next_out);
    }
}

/// **A block the hand-over refused begins the window again**: the tower's thread marks the next
/// block fresh, and the ceiling waits ten blocks, as after a gap.
#[test]
fn a_refused_block_begins_the_window_again() {
    let mut accumulator = Accumulator::new();
    let mut levels = Levels::new(COUNTS_PER_G);
    let period_us = 1_000_000 / 1_880;
    let mut windows = Vec::new();
    for index in 0..1_880i64 * 2 {
        let sample = [0, (index % 7) as i16 * 100, 2048];
        let moment_us = 1_000_000 + index * period_us;
        let Some(sums) = accumulator.add(sample, moment_us) else {
            continue;
        };
        // The 25th block's push refused: it never reaches the levels.
        if windows.len() == 24 {
            accumulator.begin_window_again();
            windows.push(None);
            continue;
        }
        windows.push(levels.close(sums).window);
    }
    assert!(windows[WINDOW_BLOCKS - 1].is_some(), "{windows:?}");
    assert!(windows[23].is_some(), "{windows:?}");
    for (place, window) in windows.iter().enumerate().skip(24).take(WINDOW_BLOCKS) {
        assert!(window.is_none(), "block {place}: {windows:?}");
    }
    assert!(windows[24 + WINDOW_BLOCKS].is_some(), "{windows:?}");
}

/// **Across two threads**, as on the board: one thread pushes 200,000 numbered blocks, waiting
/// whenever the hand-over is full, while another takes them; every block arrives whole, once, in
/// order.
#[test]
fn blocks_cross_two_threads_whole_and_in_order() {
    let handover = Arc::new(Handover::new());
    let total = 200_000i64;
    let pusher = {
        // `Arc::clone` gives the thread its own handle to the same hand-over.
        let handover = Arc::clone(&handover);
        std::thread::spawn(move || {
            for number in 0..total {
                let sums = BlockSums {
                    end_us: number,
                    samples: number as u32,
                    sum: [number, -number, number << 20],
                    square_sum: [number * number, number << 31, !number],
                    fresh: number % 3 == 0,
                };
                while !handover.push(sums) {
                    std::thread::yield_now();
                }
            }
        })
    };
    let mut expected = 0i64;
    while expected < total {
        match handover.take() {
            Some(sums) => {
                assert_eq!(sums.end_us, expected);
                assert_eq!(sums.samples, expected as u32);
                assert_eq!(sums.sum, [expected, -expected, expected << 20]);
                assert_eq!(
                    sums.square_sum,
                    [expected * expected, expected << 31, !expected]
                );
                assert_eq!(sums.fresh, expected % 3 == 0);
                expected += 1;
            }
            None => std::thread::yield_now(),
        }
    }
    pusher.join().expect("the pushing thread");
    assert_eq!(handover.take(), None);
}
