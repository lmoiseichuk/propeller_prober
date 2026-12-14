//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The settle test** (protocol.md, "Steps", step 3): a point is settled once the 0.5 s mean speed
//! has stayed within ±0.5 % of its target for 2 s. A wobble out of the band starts the 2 s again.
//! Not settled 15 s after the ramp's end, the point is `unsettled`: the target is sent again, the
//! point flagged, and the dwell taken all the same; the 15 s counted from the ramp's end, which
//! protocol.md leaves unsaid.
//!
//! **The mean is weighted by good replies**: each [`SpeedSample`] is a telemetry record's speed
//! and counts as many times as the ESC's good replies behind it, as the window's speed mean does
//! (protocol.md, "Analysis"). The first whole 0.5 s mean is 0.5 s after the ramp's end, so a
//! point settles 2.5 s after it at the soonest.
//!
//! **What the test counts.** A sample is the mean of the telemetry period before its time, so the
//! 0.5 s mean at a sample timed `t` takes the samples timed after `t` − 0.5 s, up to `t`: ten of
//! them at the default 50 ms. A sample timed at the ramp's end or before measured the ramp and is
//! left out, and the mean is *whole* once the 0.5 s it covers lies wholly after the ramp's end.
//! The 2 s are measured on the samples' own times, from the one whose mean first came into the
//! band to the latest, so a pass without a new sample never settles a point by itself.
//!
//! **The verdict is the state now**: `Settled` while the mean has been in the band for the last
//! 2 s; else `Unsettled` once 15 s have gone since the ramp's end; else `Waiting`. A point that
//! settled and then wobbles while the last dwell's files are still being written (the `save`
//! phase) is waiting again until it has held another 2 s: a dwell begins on a settled speed.

use std::collections::VecDeque;

use crate::types::SpeedSample;

/// The span of the running mean.
pub const MEAN_US: i64 = 500_000;

/// The band about the target: ±0.5 %.
pub const BAND_FRACTION: f32 = 0.005;

/// How long the mean must stay in the band.
pub const HOLD_US: i64 = 2_000_000;

/// How long after the ramp's end a point may take to settle before it is `unsettled`.
pub const GIVE_UP_US: i64 = 15_000_000;

/// **The test's answer at a moment.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettleVerdict {
    /// Not yet: keep feeding samples.
    Waiting,
    /// In the band for the whole hold: dwell.
    Settled,
    /// 15 s gone without settling: the point is flagged `unsettled` and dwelled anyway.
    Unsettled,
}

/// **One point's settle**, from the ramp's end. The fields are this module's own: the samples of
/// the last 0.5 s and when the mean entered the band.
#[derive(Clone, Debug)]
pub struct SettleTest {
    target_rpm: f32,
    ramp_end_us: i64,
    /// The samples of the last 0.5 s, oldest first. A `VecDeque` is a queue that is cheap at both
    /// ends: new samples go in at the back, and the ones the mean has left come off the front.
    samples: VecDeque<SpeedSample>,
    /// The latest sample's time: the end of the 0.5 s the mean covers.
    latest_us: Option<i64>,
    /// The time of the sample whose mean last came into the band; `None` while the mean is out of
    /// it, or not yet whole.
    in_band_since_us: Option<i64>,
}

impl SettleTest {
    /// A settle toward `target_rpm`, the ramp having ended at `ramp_end_us`.
    pub fn new(target_rpm: f32, ramp_end_us: i64) -> SettleTest {
        SettleTest {
            target_rpm,
            ramp_end_us,
            samples: VecDeque::new(),
            latest_us: None,
            in_band_since_us: None,
        }
    }

    /// A new speed sample.
    pub fn add(&mut self, sample: &SpeedSample) {
        // A sample timed at the ramp's end or before covers the ramp, not the settle.
        if sample.time_us <= self.ramp_end_us {
            return;
        }
        // Each sample once and in time order: one no later than the latest is a repeat. A `match`
        // arm may carry a guard, `if ...`: this one is taken only when the condition holds too.
        match self.latest_us {
            Some(latest_us) if sample.time_us <= latest_us => return,
            _ => {}
        }
        // `*sample` copies the sample out of the borrow: `SpeedSample` is `Copy`, so the test
        // keeps a copy of its own and the caller keeps theirs.
        self.samples.push_back(*sample);
        self.latest_us = Some(sample.time_us);
        self.forget_up_to(sample.time_us - MEAN_US);
        match self.mean() {
            Some(mean_rpm) if self.in_band(mean_rpm) => {
                // Still in the band: the 2 s keep running from when it came in.
                if self.in_band_since_us.is_none() {
                    self.in_band_since_us = Some(sample.time_us);
                }
            }
            // Out of the band, or no whole mean yet: the 2 s start again at the next mean in it.
            _ => self.in_band_since_us = None,
        }
    }

    /// **The verdict at `now_us`.**
    pub fn verdict(&self, now_us: i64) -> SettleVerdict {
        if self.held() {
            return SettleVerdict::Settled;
        }
        // Not settled 15 s after the ramp's end (protocol.md, "Steps", step 3): the point is
        // flagged and the leg goes on.
        if now_us - self.ramp_end_us >= GIVE_UP_US {
            return SettleVerdict::Unsettled;
        }
        SettleVerdict::Waiting
    }

    /// The latest 0.5 s mean, weighted by good replies; `None` before a whole 0.5 s.
    pub fn mean_rpm(&self) -> Option<f32> {
        match self.mean() {
            Some(mean_rpm) => Some(mean_rpm as f32),
            None => None,
        }
    }

    /// **Whether the mean has stayed in the band for the hold**, judged on the samples' times.
    fn held(&self) -> bool {
        match (self.in_band_since_us, self.latest_us) {
            (Some(since_us), Some(latest_us)) => latest_us - since_us >= HOLD_US,
            _ => false,
        }
    }

    /// **The 0.5 s mean, in `f64`**: Σ(speed × good replies) ÷ Σ good replies over the samples
    /// kept; `None` until the 0.5 s it covers lies after the ramp's end, or when no sample in it
    /// had a good reply.
    fn mean(&self) -> Option<f64> {
        let latest_us = match self.latest_us {
            Some(latest_us) => latest_us,
            None => return None,
        };
        if latest_us - MEAN_US < self.ramp_end_us {
            return None;
        }
        let mut weighted_sum = 0.0;
        let mut weights: u64 = 0;
        // `&self.samples` lends the queue to the loop, which reads each sample in place.
        for sample in &self.samples {
            weighted_sum += sample.rpm as f64 * sample.weight as f64;
            weights += sample.weight as u64;
        }
        if weights == 0 {
            return None;
        }
        Some(weighted_sum / weights as f64)
    }

    /// **Within ±0.5 % of the target**, the edge included. The band is worked out in `f32`, the
    /// parameters' own type, where 0.5 % of 10,000 RPM is exactly 50: the same product widened to
    /// `f64` first would be 49.999999 and put a mean exactly on the edge outside.
    fn in_band(&self, mean_rpm: f64) -> bool {
        let band_rpm = (BAND_FRACTION * self.target_rpm.abs()) as f64;
        (mean_rpm - self.target_rpm as f64).abs() <= band_rpm
    }

    /// The samples timed at or before `cutoff_us` dropped: they have left the 0.5 s.
    fn forget_up_to(&mut self, cutoff_us: i64) {
        // `while let` loops for as long as the pattern matches: here, while the queue has a front
        // sample. The loop ends at the first sample still inside the 0.5 s, or an empty queue.
        while let Some(oldest) = self.samples.front() {
            if oldest.time_us > cutoff_us {
                break;
            }
            self.samples.pop_front();
        }
    }
}
