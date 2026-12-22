//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The vibration sensor's samples in 50 ms blocks, and the ceiling's 0.5 s** (protocol.md, "The
//! watch" and "Limits"): the firmware's tower.rs hands each sample it keeps to a [`Blocks`], in
//! the stand's axes and at its own moment, and gets back, every 50 ms, the block's level on each
//! axis for the watch's vibration rule and the ceiling's level over the last 0.5 s, which motor.rs
//! judges against `vibration_limit_g` as it judges the hard power limit.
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
//! **No allocation**: a [`Blocks`] holds the block being filled and the last ten closed ones in
//! fixed arrays, and every call works on those alone, so the tower's thread may call it between
//! two polls; [`Published`], what the thread hands the main loop, is fixed arrays too, written in
//! place. Nothing here prints or locks: the firmware keeps a `Published` behind its own lock.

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
        self.ring = [Sums::default(); WINDOW_BLOCKS];
        self.next = 0;
        self.filled = 0;
    }
}

/// **How many closed blocks wait for the main loop** in [`Published`]: 0.8 s of them, many more
/// than a pass's longest gap; an older one is written over.
pub const BLOCKS_KEPT: usize = 16;

/// **What the tower's thread hands the main loop**: the newest [`BLOCKS_KEPT`] blocks' levels, for
/// the watch, and the ceiling's level at the newest, for motor.rs, each counted so that the main
/// loop tells a new one. The firmware keeps one behind a lock, the thread [`Published::publish`]ing
/// into it, the main loop taking from it.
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
    /// Nothing closed yet. A `const fn`, so that the firmware's shared copy is built when it
    /// compiles, with no allocation at all.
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
