//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The watch** (protocol.md, "The watch"): five rules, run by the board in a dwell only, client
//! or none. Each compares each new sample with the running dwell's median, seeded with the
//! settle's last 2 s so that it is armed from the first sample; **no band is narrower than six
//! robust standard deviations**, 1.4826 × the median absolute deviation.
//!
//! | Rule | Compares | Default | Must hold for |
//! |---|---|---|---|
//! | `watch_thrust` | each thrust sample with the dwell's median; off in a baseline | ±15 % and at least 0.1 g | two samples |
//! | `watch_power` | each INA226 result of V × I with the dwell's median | ±12 % and at least 1 W | two results |
//! | `watch_sound` | each microphone's A-weighted level in 50 ms blocks with its median | +10 dB at two microphones, or at the only one kept | 200 ms |
//! | `watch_speed` | the speed with its set point | ±5 % and at least 150 RPM | 50 ms |
//! | `watch_vibration` | each axis's RMS less its mean in 50 ms blocks with its median | +100 %, twice the median, and at least 1 g, on any axis | 0.5 s |
//!
//! A threshold of 0 turns its rule off. **At an unsettled point** the speed is compared with the
//! median of the settle's last 2 s instead of the set point, so that the throttle ceiling, which
//! the range rule's third case turns from, does not stop the run -- protocol.md compares the
//! speed with its set point, which at the ceiling it never reaches: proposed there. A microphone
//! that read only zeros through the silence is left out.
//!
//! **What it reports**: a [`Fired`] rule, which the sequence makes a stop whose value is the
//! signed excursion, in % or in dB for sound; each rule's largest excursion at the point as a
//! share of its band, for points.csv ([`Excursions`]); and the nearest rule with its share in %,
//! for the status line ([`Nearest`]).
//!
//! ## How each rule reads
//!
//! - **The reference** is the median of the samples before the new one: the seed and the dwell's
//!   so far, so a sample does not pull its own reference. The speed's is the set point instead,
//!   or at an unsettled point the seed's median, fixed when the dwell begins.
//! - **The band** is the half-width about the reference: the rule's own (15 % of the median and
//!   at least `watch_thrust_floor_g`, 12 % and at least `watch_power_floor_w`, 10 dB, 5 % of the
//!   set point and at least 150 RPM, 100 % of the median and at least `watch_vibration_floor_g`),
//!   widened to six robust standard deviations of the samples when they scatter more. Thrust,
//!   power and speed are watched both ways; sound and vibration only upwards, as a rattle raises a
//!   level and a loosening or a crack a vibration. A sample *on* the edge is inside.
//! - **Thrust's floor**, `watch_thrust_floor_g`, 0.1 g by default: a dry run's thrust is the load
//!   cell's noise about 0 g -- its dwells' medians within ±0.005 g, its single samples at most
//!   0.009 g from them and their robust deviation at most 0.0035 g -- where 15 % of the median is
//!   nothing and the band was six robust deviations of the seed's few samples alone: a dry run of
//!   a propeller was stopped at "thrust fell 8,757 %", the motor never driven. 0.1 g is five times
//!   the widest six-deviation band of those dwells and eleven times their largest sample, and a
//!   third of 15 % of the standard propeller's 1.85 g at 2,200 RPM, 0.28 g, so that a propeller's
//!   band is still its 15 % from 0.67 g up; 0 leaves the percentage alone.
//! - **Power's floor**, `watch_power_floor_w`, 1 W by default: the motor alone draws 0.6 W at
//!   2,200 RPM and 3.9 W at 22,000 at 9 V, where 12 % is 0.07 to 0.5 W, and the INA226's results
//!   of its current scatter about that much -- single results up to 0.32 W from the median on the
//!   bench, and two running 0.22 W above it at 5,200 RPM and 0.61 W (+27 %) at 12,700 in a
//!   baseline and its retry, each a stop on 12 % alone. An excursion must pass both the
//!   percentage and the floor, so that the band is 12 % from 8.3 W up, where a propeller's upper
//!   points draw, and 1 W below; 0 leaves the percentage alone.
//! - **The excursion** is a sample's distance from its reference, signed: as a share of the band
//!   for points.csv and the status line (1.0 is the edge), and as the stop line's value, in % of
//!   the reference or in dB.
//! - **"Must hold for"** counts samples for thrust and power. For sound, speed and vibration it is
//!   time: each block covers the 50 ms before it, each speed sample the telemetry period before
//!   it, and a rule holds once the samples running outside its band cover its time: four blocks
//!   for 200 ms, one line at the default 50 ms period, ten blocks for vibration's 0.5 s.
//! - **Vibration** ([`VibrationBlock`], the crate's vibration.rs): each axis's RMS less its mean
//!   over a 50 ms block of the tower's samples, points.csv's quantity, judged against that axis's
//!   own running median: it fires when one axis's level has run more than twice its median --
//!   `watch_vibration_percent`, 100 % of the median above it -- and at least
//!   `watch_vibration_floor_g` above it, 1 g by default, for 0.5 s. The floor keeps the motor
//!   alone's low speeds, 0.03 to 0.4 g, from firing on a doubling of nothing; the 0.5 s, ten
//!   blocks, keeps one wild sample, which raises one block's level, from firing at all, and a
//!   gap, a block more than 1.5 blocks after the one before, breaks the run. Its
//!   largest excursion and its share now are the highest of the three axes', as sound's are of
//!   the microphones'; the stop names the axis.
//! - **Sound** fires when two microphones' runs both hold, or the only one kept: a microphone
//!   counts when its latest block, at most one block old, ends a run that has held. Its largest
//!   excursion and its share now are the highest of the microphones', on the safe side.
//!
//! ## Through a point
//!
//! [`Watch::settling`] forgets the last point and starts the seed, of which only the last 2 s are
//! kept; [`Watch::arm`] begins the dwell, and each sample is judged from then on;
//! [`Watch::disarm`] ends it and gives the excursions. **A rule fires once**: after it the watch is
//! no longer armed, judges nothing more and keeps the excursions as they were, so the coast that
//! follows the stop fires nothing. The sequence disarms the watch at any other stop in a dwell,
//! for the same reason. A sample timed before the settle began, or before the dwell began, is
//! left out of either.
//!
//! **Memory**: once a dwell begins, a sample is kept as one `f32` for the medians, about 5,300 of
//! them in a 30 s dwell with three microphones and three axes, 21 KB, and the medians are worked
//! in one buffer of `f64` the length of the longest series, about 5 KB, reused for every sample so
//! that none allocates once it has grown. With the seed's queues and the room each `Vec` keeps as
//! it doubles, a point holds some 19 KB at most in a 10 s dwell and 52 KB in a 30 s one
//! (tests/watch_memory.rs). **[`Watch::disarm`] gives all of it back**: nothing reads a point's
//! samples once its dwell ends -- its excursions are kept as numbers, and the next settle forgets
//! the samples anyway -- and on the board this is internal RAM, which the Wi-Fi and the report at
//! the run's end share, while the sequence, and its watch, live until the run's files are closed.
//! Kept, the last dwell's samples were the largest part of what a run held at its end. Through a
//! dwell they are internal RAM still, the L2 memory first, which the DMA buffers of the card and of
//! the Wi-Fi need too: the firmware's allocator, not this crate, would be the one to move them.

use std::collections::VecDeque;

use crate::types::{
    Axis, Excursions, Fired, Kind, Position, RunParameters, SoundBlock, SpeedSample,
    VibrationBlock, WatchRule,
};
use crate::vibration::BLOCK_US;

/// The settle's last stretch that seeds the dwell's medians.
pub const SEED_US: i64 = 2_000_000;

/// A median absolute deviation times this is a robust standard deviation.
pub const ROBUST_FACTOR: f64 = 1.4826;

/// No band is narrower than this many robust standard deviations.
pub const BAND_DEVIATIONS: f64 = 6.0;

/// The speed rule's band is at least this wide, in RPM.
pub const SPEED_FLOOR_RPM: f32 = 150.0;

/// Thrust samples out of the band, running, that fire `watch_thrust`.
pub const THRUST_SAMPLES: u32 = 2;

/// INA226 results out of the band, running, that fire `watch_power`.
pub const POWER_RESULTS: u32 = 2;

/// Microphones whose level must hold above the band to fire `watch_sound`, or the only one kept.
pub const SOUND_MICROPHONES: usize = 2;

/// A sound block's length.
pub const SOUND_BLOCK_US: i64 = 50_000;

/// **How long an axis's level must run above its band to fire `watch_vibration`**: 0.5 s, ten
/// blocks, so that one wild sample, which raises one block, never fires it.
pub const VIBRATION_HOLD_US: i64 = 500_000;

/// **The status line's nearest rule**: `watch_rule` and `watch_percent`, its excursion in % of
/// its band.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nearest {
    pub rule: WatchRule,
    pub percent: f32,
}

/// **Where the watch is in a point.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    /// Before the first settle, and after a dwell: samples are not looked at.
    Idle,
    /// A settle begun at `since_us`: samples seed the medians, the last 2 s kept.
    Seeding { since_us: i64 },
    /// A dwell begun at `since_us`: each sample is judged.
    Armed { since_us: i64 },
    /// A rule fired in this dwell: nothing more is judged until the next settle.
    Fired,
}

/// **Which side of its reference a band guards.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sides {
    /// Thrust, power, speed: a fall or a rise.
    Both,
    /// Sound and vibration: a rise only.
    Above,
}

/// One sample of the settle, with its time, so that only the last 2 s are kept.
#[derive(Clone, Copy, Debug)]
struct Seeded {
    time_us: i64,
    value: f32,
}

/// **A sample judged against its band.**
#[derive(Clone, Copy, Debug)]
struct Judged {
    /// The distance from the reference, signed, as a share of the band: 1.0 is the edge.
    share: f64,
    /// The excursion as the stop line gives it: % of the reference, or dB for sound.
    excursion: f64,
    /// Past the band's edge, on a side the rule guards.
    outside: bool,
}

/// **One quantity watched through a point**: its samples, for the medians, and its rule's state.
#[derive(Clone, Debug)]
struct Series {
    sides: Sides,
    /// The settle's samples, oldest first, the last 2 s kept.
    seed: VecDeque<Seeded>,
    /// From the dwell's beginning: the seed's values, then each dwell sample's. Their times are
    /// no longer needed, only the values for the running median.
    values: Vec<f32>,
    /// Samples outside the band, running, and when the run began: the first one's time less the
    /// span it covers.
    outside_samples: u32,
    outside_since_us: Option<i64>,
    /// The last sample inside the band, the seed's last at first: where an excursion began.
    last_inside_us: i64,
    /// The latest judged sample: its time and its share.
    latest_us: Option<i64>,
    latest_share: Option<f64>,
    /// The largest share in the dwell, signed: by size both ways, the highest for sound.
    largest_share: Option<f64>,
}

impl Series {
    fn new(sides: Sides) -> Series {
        Series {
            sides,
            seed: VecDeque::new(),
            values: Vec::new(),
            outside_samples: 0,
            outside_since_us: None,
            last_inside_us: 0,
            latest_us: None,
            latest_share: None,
            largest_share: None,
        }
    }

    /// **Everything forgotten**: a new point, or a microphone left out.
    fn forget(&mut self) {
        // `*self = ...` replaces the whole value behind the borrow with a fresh one.
        *self = Series::new(self.sides);
    }

    /// **The samples given back once the dwell ends**, the rule's state kept: its largest share
    /// is the point's excursion. `clear` would empty the queue and the list but keep the room
    /// each had grown to; a new, empty one in its place lets the old one go with its buffer.
    fn give_back(&mut self) {
        self.seed = VecDeque::new();
        self.values = Vec::new();
    }

    /// **A settle's sample**, kept for the seed: the oldest dropped once older than 2 s.
    fn seed(&mut self, settle_began_us: i64, time_us: i64, value: f64) {
        // A sample timed before the settle began measured the ramp.
        if time_us < settle_began_us {
            return;
        }
        self.seed.push_back(Seeded {
            time_us,
            value: value as f32,
        });
        self.forget_seed_up_to(time_us - SEED_US);
    }

    /// The seed's samples timed at or before `cutoff_us` dropped.
    fn forget_seed_up_to(&mut self, cutoff_us: i64) {
        while let Some(oldest) = self.seed.front() {
            if oldest.time_us > cutoff_us {
                break;
            }
            self.seed.pop_front();
        }
    }

    /// **The dwell begins at `now_us`**: the settle's last 2 s become the first values of the
    /// running median, and the rule's state starts from nothing.
    fn start_watching(&mut self, now_us: i64) {
        self.forget_seed_up_to(now_us - SEED_US);
        self.values.clear();
        let mut last_seeded_us = None;
        // `&self.seed` lends the queue to the loop while `self.values` grows: two different
        // fields of `self`, so the two borrows do not overlap and Rust allows them together.
        for seeded in &self.seed {
            self.values.push(seeded.value);
            last_seeded_us = Some(seeded.time_us);
        }
        self.seed.clear();
        self.outside_samples = 0;
        self.outside_since_us = None;
        self.last_inside_us = match last_seeded_us {
            Some(time_us) => time_us,
            None => now_us,
        };
        self.latest_us = None;
        self.latest_share = None;
        self.largest_share = None;
    }

    /// **Thrust, power and vibration**: against the running median, a band of `percent` of it
    /// and at least `floor`, in the sample's own unit -- thrust's `watch_thrust_floor_g`, power's
    /// `watch_power_floor_w`, vibration's `watch_vibration_floor_g` in mg -- outside it on the
    /// sides the series guards. The sample joins the values after it is judged.
    fn judge_relative(
        &mut self,
        scratch: &mut Vec<f64>,
        value: f64,
        percent: f64,
        floor: f64,
    ) -> Option<Judged> {
        let statistics = statistics(&self.values, scratch);
        self.values.push(value as f32);
        let (median, deviation) = match statistics {
            Some(statistics) => statistics,
            None => return None,
        };
        // A percentage of nothing is no percentage: a zero median cannot be judged against.
        if median == 0.0 {
            return None;
        }
        // Multiplied before it is divided, so that 15 % of 50 g is exactly 7.5 g. The floor
        // widens it as the speed rule's 150 RPM does: an excursion fires only past both.
        let own_band = wider(percent * median.abs() / 100.0, floor);
        let band = wider(own_band, robust_floor(deviation));
        let difference = value - median;
        // Both ways, a sample is outside past the edge on either side; upwards only, above it.
        let outside = match self.sides {
            Sides::Both => difference.abs() > band,
            Sides::Above => difference > band,
        };
        Some(Judged {
            share: difference / band,
            excursion: difference * 100.0 / median.abs(),
            outside,
        })
    }

    /// **Sound**: against the microphone's running median, `rise_db` above it at the least.
    fn judge_level(
        &mut self,
        scratch: &mut Vec<f64>,
        level_db: f64,
        rise_db: f64,
    ) -> Option<Judged> {
        let statistics = statistics(&self.values, scratch);
        self.values.push(level_db as f32);
        let (median, deviation) = match statistics {
            Some(statistics) => statistics,
            None => return None,
        };
        let band = wider(rise_db, robust_floor(deviation));
        let rise = level_db - median;
        Some(Judged {
            share: rise / band,
            excursion: rise,
            outside: rise > band,
        })
    }

    /// **Speed**: against `reference_rpm`, a band of `percent` of it and at least 150 RPM, and of
    /// six robust standard deviations of the speeds when they scatter more.
    fn judge_speed(
        &mut self,
        scratch: &mut Vec<f64>,
        rpm: f64,
        reference_rpm: f64,
        percent: f64,
    ) -> Option<Judged> {
        let statistics = statistics(&self.values, scratch);
        self.values.push(rpm as f32);
        if reference_rpm == 0.0 {
            return None;
        }
        // The reference is not a median here, so the speed is judged from the first sample on;
        // only the floor needs samples before it.
        let deviation = match statistics {
            Some((_, deviation)) => deviation,
            None => 0.0,
        };
        let own_band = wider(
            percent * reference_rpm.abs() / 100.0,
            SPEED_FLOOR_RPM as f64,
        );
        let band = wider(own_band, robust_floor(deviation));
        let difference = rpm - reference_rpm;
        Some(Judged {
            share: difference / band,
            excursion: difference * 100.0 / reference_rpm.abs(),
            outside: difference.abs() > band,
        })
    }

    /// **A judged sample noted** at `time_us`, covering `covers_us` before it: its share, the
    /// largest so far, and the run of samples outside the band.
    fn note(&mut self, time_us: i64, judged: &Judged, covers_us: i64) {
        self.latest_us = Some(time_us);
        self.latest_share = Some(judged.share);
        self.largest_share = match self.largest_share {
            Some(largest) if !further(self.sides, judged.share, largest) => Some(largest),
            _ => Some(judged.share),
        };
        if judged.outside {
            self.outside_samples += 1;
            if self.outside_since_us.is_none() {
                self.outside_since_us = Some(time_us - covers_us);
            }
        } else {
            self.outside_samples = 0;
            self.outside_since_us = None;
            self.last_inside_us = time_us;
        }
    }

    /// **A run outside the band broken by a gap**: the sample at `time_us` more than one and a half
    /// spans after the latest, so that the time between counts for nothing.
    fn broken_by_gap(&mut self, time_us: i64, covers_us: i64) {
        if let Some(latest_us) = self.latest_us {
            if time_us - latest_us > covers_us + covers_us / 2 {
                self.outside_samples = 0;
                self.outside_since_us = None;
            }
        }
    }

    /// **How long the run outside the band has lasted**, to the latest sample; `None` inside it.
    fn outside_for_us(&self) -> Option<i64> {
        match (self.outside_since_us, self.latest_us) {
            (Some(since_us), Some(latest_us)) => Some(latest_us - since_us),
            _ => None,
        }
    }

    /// **The rule that fired** on the judged sample at `time_us`.
    fn fired(&self, rule: WatchRule, judged: &Judged, time_us: i64) -> Fired {
        Fired {
            rule,
            excursion: judged.excursion as f32,
            over_us: time_us - self.last_inside_us,
            time_us,
            // The vibration rule names its axis itself, once it knows which fired.
            axis: None,
        }
    }

    /// **Thrust and power's ending**: the sample noted; fired on `samples_to_fire` outside running.
    fn counted(
        &mut self,
        rule: WatchRule,
        judged: Option<Judged>,
        time_us: i64,
        samples_to_fire: u32,
    ) -> Option<Fired> {
        let judged = match judged {
            Some(judged) => judged,
            None => return None,
        };
        // A count needs no span: each sample is one.
        self.note(time_us, &judged, 0);
        if self.outside_samples < samples_to_fire {
            return None;
        }
        Some(self.fired(rule, &judged, time_us))
    }

    /// The latest share. A method can be passed where a function is wanted:
    /// `Series::latest` is a `fn(&Series) -> Option<f64>`.
    fn latest(&self) -> Option<f64> {
        self.latest_share
    }

    /// The largest share in the dwell.
    fn largest(&self) -> Option<f64> {
        self.largest_share
    }
}

/// **Whether `share` is further toward firing than `than`**: by size for a rule watched both
/// ways, the higher for one watched upwards only.
fn further(sides: Sides, share: f64, than: f64) -> bool {
    match sides {
        Sides::Both => share.abs() > than.abs(),
        Sides::Above => share > than,
    }
}

/// The larger of two widths.
fn wider(one: f64, other: f64) -> f64 {
    if other > one {
        other
    } else {
        one
    }
}

/// **The band's floor**: six robust standard deviations, 6 × 1.4826 × the median absolute
/// deviation. For normally scattered samples 1.4826 × the MAD is their standard deviation, and
/// unlike the standard deviation it is not moved by the very excursion the rule looks for.
fn robust_floor(deviation: f64) -> f64 {
    BAND_DEVIATIONS * ROBUST_FACTOR * deviation
}

/// **The median and the median absolute deviation of `values`**, worked in `scratch`, a buffer
/// the watch keeps so that no sample allocates; `None` with no value.
fn statistics(values: &[f32], scratch: &mut Vec<f64>) -> Option<(f64, f64)> {
    scratch.clear();
    for &value in values {
        scratch.push(value as f64);
    }
    let middle = match median_in_place(scratch) {
        Some(middle) => middle,
        None => return None,
    };
    // `iter_mut()` lends each item mutably in turn: `*distance` is the item itself, replaced by
    // its distance from the median.
    for distance in scratch.iter_mut() {
        *distance = (*distance - middle).abs();
    }
    match median_in_place(scratch) {
        Some(deviation) => Some((middle, deviation)),
        None => None,
    }
}

/// **The median of `values`, which it sorts in place**; `None` for none. The mean of the middle
/// two for an even count.
fn median_in_place(values: &mut [f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    // `f64` has no total order of its own (NaN compares with nothing), so it cannot be sorted
    // with `sort()`. `f64::total_cmp` is one: every value, NaN included, has a place. Passing the
    // method itself as the comparison is the same as `|a, b| a.total_cmp(b)`. `sort_unstable_by`
    // sorts in place, with no buffer of its own; equal values may swap, which a median ignores.
    values.sort_unstable_by(f64::total_cmp);
    let half = values.len() / 2;
    if values.len() % 2 == 1 {
        Some(values[half])
    } else {
        Some((values[half - 1] + values[half]) / 2.0)
    }
}

/// **The watch through one point**: seeded while it settles, armed through its dwell. The fields
/// are this module's own.
#[derive(Clone, Debug)]
pub struct Watch {
    kind: Kind,
    parameters: RunParameters,
    /// The positions watched: recorded, and not left out.
    positions: Vec<Position>,
    stage: Stage,
    /// The speed's reference in the dwell: the set point, or at an unsettled point the seed's
    /// median.
    speed_reference_rpm: Option<f64>,
    thrust: Series,
    power: Series,
    /// One per position, in [`Position::ALL`]'s order.
    sound: [Series; 3],
    speed: Series,
    /// One per axis, in [`Axis::ALL`]'s order.
    vibration: [Series; 3],
    /// Where the medians are worked, kept between samples.
    scratch: Vec<f64>,
}

impl Watch {
    /// The watch of an experiment of `kind` run with `parameters`: its thresholds and the
    /// positions recorded.
    pub fn new(parameters: &RunParameters, kind: Kind) -> Watch {
        Watch {
            kind,
            parameters: parameters.clone(),
            positions: parameters.positions(),
            stage: Stage::Idle,
            speed_reference_rpm: None,
            thrust: Series::new(Sides::Both),
            power: Series::new(Sides::Both),
            sound: [
                Series::new(Sides::Above),
                Series::new(Sides::Above),
                Series::new(Sides::Above),
            ],
            speed: Series::new(Sides::Both),
            vibration: [
                Series::new(Sides::Above),
                Series::new(Sides::Above),
                Series::new(Sides::Above),
            ],
            scratch: Vec::new(),
        }
    }

    /// **A microphone left out** of the sound rule for the rest of the run, having read only
    /// zeros through the silence.
    pub fn leave_out(&mut self, position: Position) {
        let mut kept = Vec::new();
        for &watched in &self.positions {
            if watched != position {
                kept.push(watched);
            }
        }
        self.positions = kept;
        self.sound[position.index()].forget();
    }

    /// **A settle begins at `now_us`**: the last point's samples forgotten. Samples fed until
    /// [`Watch::arm`] seed the medians; only the last [`SEED_US`] of them are kept.
    pub fn settling(&mut self, now_us: i64) {
        self.thrust.forget();
        self.power.forget();
        // `for series in &mut self.sound` lends each microphone's series mutably in turn.
        for series in &mut self.sound {
            series.forget();
        }
        self.speed.forget();
        for series in &mut self.vibration {
            series.forget();
        }
        self.speed_reference_rpm = None;
        self.stage = Stage::Seeding { since_us: now_us };
    }

    /// **The dwell begins**: armed from the first sample. `settled` is false at an unsettled point,
    /// whose speed is then compared with the seed's median, not `set_point_rpm`.
    pub fn arm(&mut self, now_us: i64, set_point_rpm: f32, settled: bool) {
        self.thrust.start_watching(now_us);
        self.power.start_watching(now_us);
        for series in &mut self.sound {
            series.start_watching(now_us);
        }
        self.speed.start_watching(now_us);
        for series in &mut self.vibration {
            series.start_watching(now_us);
        }
        // At the throttle ceiling the speed never reaches its set point; compared with it, the
        // dwell would stop the run where two unsettled points should only turn the leg.
        self.speed_reference_rpm = if settled {
            Some(set_point_rpm as f64)
        } else {
            match statistics(&self.speed.values, &mut self.scratch) {
                Some((median, _)) => Some(median),
                None => Some(set_point_rpm as f64),
            }
        };
        self.stage = Stage::Armed { since_us: now_us };
    }

    /// **The dwell ended**: disarmed, and each rule's largest excursion at the point. The point's
    /// samples, and the buffer the medians were worked in, are given back here (the module's
    /// notes, "Memory"): the excursions are taken first, and nothing reads the samples again
    /// before the next settle, which forgets them.
    pub fn disarm(&mut self) -> Excursions {
        self.stage = Stage::Idle;
        let excursions = self.excursions();
        self.thrust.give_back();
        self.power.give_back();
        // `for series in &mut self.sound` lends each microphone's series mutably in turn.
        for series in &mut self.sound {
            series.give_back();
        }
        self.speed.give_back();
        for series in &mut self.vibration {
            series.give_back();
        }
        // `Vec::new()` holds no memory: putting it in the old one's place drops the old, and its
        // buffer goes back to the heap.
        self.scratch = Vec::new();
        excursions
    }

    /// Whether a dwell is being watched: the `watch_armed` flag.
    pub fn armed(&self) -> bool {
        match self.stage {
            Stage::Armed { .. } => true,
            Stage::Idle | Stage::Seeding { .. } | Stage::Fired => false,
        }
    }

    /// A thrust sample, in g from the last zero: `Some` when `watch_thrust` fires.
    pub fn thrust(&mut self, time_us: i64, thrust_g: f64) -> Option<Fired> {
        if !self.thrust_on() {
            return None;
        }
        match self.stage {
            Stage::Idle | Stage::Fired => None,
            Stage::Seeding { since_us } => {
                self.thrust.seed(since_us, time_us, thrust_g);
                None
            }
            Stage::Armed { since_us } if time_us < since_us => None,
            Stage::Armed { .. } => {
                let percent = self.parameters.watch_thrust_percent as f64;
                let floor_g = self.parameters.watch_thrust_floor_g as f64;
                // `self.thrust` and `self.scratch` are two fields of `self`, so the method may
                // borrow one mutably as its receiver and the other as its argument.
                let judged =
                    self.thrust
                        .judge_relative(&mut self.scratch, thrust_g, percent, floor_g);
                let fired = self
                    .thrust
                    .counted(WatchRule::Thrust, judged, time_us, THRUST_SAMPLES);
                self.fire(fired)
            }
        }
    }

    /// An INA226 result's V × I, in W: `Some` when `watch_power` fires.
    pub fn power(&mut self, time_us: i64, power_w: f64) -> Option<Fired> {
        if !self.power_on() {
            return None;
        }
        match self.stage {
            Stage::Idle | Stage::Fired => None,
            Stage::Seeding { since_us } => {
                self.power.seed(since_us, time_us, power_w);
                None
            }
            Stage::Armed { since_us } if time_us < since_us => None,
            Stage::Armed { .. } => {
                let percent = self.parameters.watch_power_percent as f64;
                let floor_w = self.parameters.watch_power_floor_w as f64;
                let judged =
                    self.power
                        .judge_relative(&mut self.scratch, power_w, percent, floor_w);
                let fired = self
                    .power
                    .counted(WatchRule::Power, judged, time_us, POWER_RESULTS);
                self.fire(fired)
            }
        }
    }

    /// A microphone's 50 ms level: `Some` when `watch_sound` fires.
    pub fn sound(&mut self, block: &SoundBlock) -> Option<Fired> {
        if !self.sound_on() || !self.positions.contains(&block.position) {
            return None;
        }
        let index = block.position.index();
        let level_db = block.level_db as f64;
        match self.stage {
            Stage::Idle | Stage::Fired => None,
            Stage::Seeding { since_us } => {
                self.sound[index].seed(since_us, block.time_us, level_db);
                None
            }
            Stage::Armed { since_us } if block.time_us < since_us => None,
            Stage::Armed { .. } => {
                let rise_db = self.parameters.watch_sound_db as f64;
                let judged = self.sound[index].judge_level(&mut self.scratch, level_db, rise_db);
                let judged = match judged {
                    Some(judged) => judged,
                    None => return None,
                };
                self.sound[index].note(block.time_us, &judged, SOUND_BLOCK_US);
                if !judged.outside || !self.sound_holds(block.time_us) {
                    return None;
                }
                let fired = self.sound[index].fired(WatchRule::Sound, &judged, block.time_us);
                self.fire(Some(fired))
            }
        }
    }

    /// A speed sample: `Some` when `watch_speed` fires.
    pub fn speed(&mut self, sample: &SpeedSample) -> Option<Fired> {
        // No good reply behind a sample: there was no speed to judge.
        if !self.speed_on() || sample.weight == 0 {
            return None;
        }
        let rpm = sample.rpm as f64;
        match self.stage {
            Stage::Idle | Stage::Fired => None,
            Stage::Seeding { since_us } => {
                self.speed.seed(since_us, sample.time_us, rpm);
                None
            }
            Stage::Armed { since_us } if sample.time_us < since_us => None,
            Stage::Armed { .. } => {
                let reference_rpm = match self.speed_reference_rpm {
                    Some(reference_rpm) => reference_rpm,
                    None => return None,
                };
                let percent = self.parameters.watch_speed_percent as f64;
                let judged = self
                    .speed
                    .judge_speed(&mut self.scratch, rpm, reference_rpm, percent);
                let judged = match judged {
                    Some(judged) => judged,
                    None => return None,
                };
                let covers_us = self.parameters.telemetry_period_us();
                self.speed.note(sample.time_us, &judged, covers_us);
                let hold_us = self.parameters.watch_speed_ms as i64 * 1000;
                match self.speed.outside_for_us() {
                    Some(lasted_us) if lasted_us >= hold_us => {
                        let fired = self.speed.fired(WatchRule::Speed, &judged, sample.time_us);
                        self.fire(Some(fired))
                    }
                    _ => None,
                }
            }
        }
    }

    /// **A vibration block**, each axis's 50 ms level in mg: `Some` when `watch_vibration` fires,
    /// on the first axis, in x, y, z order, whose level has run above its band for 0.5 s.
    pub fn vibration(&mut self, block: &VibrationBlock) -> Option<Fired> {
        if !self.vibration_on() {
            return None;
        }
        match self.stage {
            Stage::Idle | Stage::Fired => None,
            Stage::Seeding { since_us } => {
                for axis in Axis::ALL {
                    let level_mg = block.levels_mg[axis.index()] as f64;
                    self.vibration[axis.index()].seed(since_us, block.time_us, level_mg);
                }
                None
            }
            Stage::Armed { since_us } if block.time_us < since_us => None,
            Stage::Armed { .. } => {
                let percent = self.parameters.watch_vibration_percent as f64;
                // The floor in g, the levels in mg.
                let floor_mg = self.parameters.watch_vibration_floor_g as f64 * 1000.0;
                let mut fired = None;
                // Every axis is judged and noted, so that each one's largest excursion is kept,
                // even after another has fired in this block.
                for axis in Axis::ALL {
                    let series = &mut self.vibration[axis.index()];
                    let level_mg = block.levels_mg[axis.index()] as f64;
                    let judged =
                        match series.judge_relative(&mut self.scratch, level_mg, percent, floor_mg)
                        {
                            Some(judged) => judged,
                            None => continue,
                        };
                    // A block missing -- the stream begun again, a block of fewer than two
                    // samples, or the main loop away longer than the blocks kept -- breaks the
                    // run: the hold counts only blocks seen, so that one wild sample on each side
                    // of a gap is never 0.5 s.
                    series.broken_by_gap(block.time_us, BLOCK_US);
                    series.note(block.time_us, &judged, BLOCK_US);
                    let held = match series.outside_for_us() {
                        Some(lasted_us) => lasted_us >= VIBRATION_HOLD_US,
                        None => false,
                    };
                    if held && fired.is_none() {
                        let mut found = series.fired(WatchRule::Vibration, &judged, block.time_us);
                        found.axis = Some(axis);
                        fired = Some(found);
                    }
                }
                self.fire(fired)
            }
        }
    }

    /// Each rule's largest excursion so far in the dwell, as a share of its band.
    pub fn excursions(&self) -> Excursions {
        Excursions {
            thrust: narrow(self.thrust.largest()),
            power: narrow(self.power.largest()),
            sound: narrow(self.highest_sound(Series::largest)),
            speed: narrow(self.speed.largest()),
            vibration: narrow(self.highest_vibration(Series::largest)),
        }
    }

    /// The rule nearest its band's edge now; `None` while disarmed.
    ///
    /// Nearness is the share's size for a rule watched both ways, its rise for sound; the percent
    /// is the share itself, signed as points.csv's are. On a tie the rule first in protocol.md's
    /// order is named.
    pub fn nearest(&self) -> Option<Nearest> {
        if !self.armed() {
            return None;
        }
        // The best so far: the rule, its share, its nearness.
        let mut nearest: Option<(WatchRule, f64, f64)> = None;
        for rule in WatchRule::ALL {
            let share = match self.share_now(rule) {
                Some(share) => share,
                None => continue,
            };
            let nearness = match rule {
                WatchRule::Sound | WatchRule::Vibration => wider(share, 0.0),
                WatchRule::Thrust | WatchRule::Power | WatchRule::Speed => share.abs(),
            };
            match nearest {
                Some((_, _, best)) if best >= nearness => {}
                _ => nearest = Some((rule, share, nearness)),
            }
        }
        match nearest {
            Some((rule, share, _)) => Some(Nearest {
                rule,
                percent: (share * 100.0) as f32,
            }),
            None => None,
        }
    }

    /// **A rule fired**: the watch fires no more in this dwell. Hands the answer back unchanged.
    fn fire(&mut self, fired: Option<Fired>) -> Option<Fired> {
        if fired.is_some() {
            self.stage = Stage::Fired;
        }
        fired
    }

    /// Whether `watch_thrust` runs: not in a baseline, where nothing lifts, nor at a threshold
    /// of 0.
    fn thrust_on(&self) -> bool {
        match self.kind {
            Kind::Baseline => false,
            Kind::Propeller => self.parameters.watch_thrust_percent > 0.0,
        }
    }

    fn power_on(&self) -> bool {
        self.parameters.watch_power_percent > 0.0
    }

    fn sound_on(&self) -> bool {
        self.parameters.watch_sound_db > 0.0
    }

    fn speed_on(&self) -> bool {
        self.parameters.watch_speed_percent > 0.0
    }

    fn vibration_on(&self) -> bool {
        self.parameters.watch_vibration_percent > 0.0
    }

    /// **Whether enough microphones hold above their bands at `now_us`**: two, or every one kept
    /// when fewer are. A microphone counts when its latest block, at most one block old, ends a
    /// run above the band that covers `watch_sound_ms`.
    fn sound_holds(&self, now_us: i64) -> bool {
        let hold_us = self.parameters.watch_sound_ms as i64 * 1000;
        let mut holding = 0;
        for position in &self.positions {
            let series = &self.sound[position.index()];
            let fresh = match series.latest_us {
                Some(latest_us) => now_us - latest_us <= SOUND_BLOCK_US,
                None => false,
            };
            let held = match series.outside_for_us() {
                Some(lasted_us) => lasted_us >= hold_us,
                None => false,
            };
            if fresh && held {
                holding += 1;
            }
        }
        let needed = if self.positions.len() < SOUND_MICROPHONES {
            self.positions.len()
        } else {
            SOUND_MICROPHONES
        };
        needed > 0 && holding >= needed
    }

    /// **The highest share among the microphones watched**, by `share_of`: `Series::latest` or
    /// `Series::largest`, passed in as a function.
    fn highest_sound(&self, share_of: fn(&Series) -> Option<f64>) -> Option<f64> {
        let mut highest: Option<f64> = None;
        for position in &self.positions {
            let share = match share_of(&self.sound[position.index()]) {
                Some(share) => share,
                None => continue,
            };
            highest = match highest {
                Some(best) if best >= share => Some(best),
                _ => Some(share),
            };
        }
        highest
    }

    /// **The highest share among the three axes**, by `share_of`, as [`Watch::highest_sound`].
    fn highest_vibration(&self, share_of: fn(&Series) -> Option<f64>) -> Option<f64> {
        let mut highest: Option<f64> = None;
        for series in &self.vibration {
            let share = match share_of(series) {
                Some(share) => share,
                None => continue,
            };
            highest = match highest {
                Some(best) if best >= share => Some(best),
                _ => Some(share),
            };
        }
        highest
    }

    /// A rule's latest share; `None` for a rule that is off or has judged nothing yet.
    fn share_now(&self, rule: WatchRule) -> Option<f64> {
        match rule {
            WatchRule::Thrust => self.thrust.latest(),
            WatchRule::Power => self.power.latest(),
            WatchRule::Sound => self.highest_sound(Series::latest),
            WatchRule::Speed => self.speed.latest(),
            WatchRule::Vibration => self.highest_vibration(Series::latest),
        }
    }
}

/// A share as [`Excursions`] holds it, in `f32`.
fn narrow(share: Option<f64>) -> Option<f32> {
    match share {
        Some(share) => Some(share as f32),
        None => None,
    }
}

/// **The `stop` line's value for a rule that fired**: the signed excursion, in % or in dB for
/// sound; the vibration rule's axis is the banner's, not the value's.
///
/// To a tenth, the sign always written: `-48.0` for a 48 % fall of thrust, `+10.4` for a level
/// 10.4 dB over its median. The `+` in a format asks for the sign of a positive number too.
pub fn stop_value(fired: &Fired) -> String {
    format!("{:+.1}", fired.excursion)
}

/// **The median** of `values`; `None` for none. The mean of the middle two for an even count.
pub fn median(values: &[f64]) -> Option<f64> {
    // `to_vec()` copies the borrowed slice into a vector of our own, which may be sorted.
    let mut sorted = values.to_vec();
    median_in_place(&mut sorted)
}

/// **The median absolute deviation**: the median of each value's distance from the median.
pub fn median_absolute_deviation(values: &[f64]) -> Option<f64> {
    let middle = match median(values) {
        Some(middle) => middle,
        None => return None,
    };
    let mut distances = Vec::with_capacity(values.len());
    for value in values {
        distances.push((value - middle).abs());
    }
    median_in_place(&mut distances)
}
