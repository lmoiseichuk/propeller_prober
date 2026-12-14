//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **A sweep's points from its five numbers** (protocol.md, "Points"). **Up:** `start_rpm`, then
//! `step_up_rpm` higher each time while below `top_rpm`, then `top_rpm`. **Down:** `top_rpm` −
//! `down_offset_rpm`, then `step_down_rpm` lower each time while at or above `start_rpm`; the
//! offset is the down step unless set, so the top is not measured twice; half a step puts the
//! down points between the up ones; 0 measures the top again.
//!
//! **The 100 mm example**, 3,000 to 14,000 RPM in steps of 1,000, down offset 500: 12 points up,
//! 3,000 ... 14,000, and 11 down, 13,500 ... 3,500.
//!
//! **A leg turned early** -- by the range rule, the power rule or two unsettled points
//! (protocol.md, "The range rule") -- ends at the last point dwelled, which becomes the sweep's
//! top: [`down_leg`] makes the down leg from it. The next sweep climbs to the planned top again.
//!
//! **Over 60 points in a leg is refused** (the findings table): a leg is counted before it is
//! built, so a step of nothing cannot make the board build points without end.
//!
//! **Each target is worked out from the leg's start, never added up step by step**: the k-th up
//! point is `start_rpm` + k × `step_up_rpm`, in `f64`, so that no rounding piles up along a leg.
//! The draft takes the five numbers as whole RPM (draft.rs), which `f32` and `f64` both hold
//! exactly, so every target is exact.

use crate::types::{Leg, PointNumbers};

/// The most points a leg may have; more is a refusal (protocol.md, "Points").
pub const MOST_POINTS_IN_A_LEG: usize = 60;

/// **A sweep's two legs**: each target in RPM, in the order they are run.
#[derive(Clone, Debug, PartialEq)]
pub struct Legs {
    pub up: Vec<f32>,
    pub down: Vec<f32>,
}

/// **A leg with more points than [`MOST_POINTS_IN_A_LEG`]**: which leg, and how many it has at
/// least -- the count stops one past the limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooManyPoints {
    pub leg: Leg,
    pub at_least: usize,
}

/// **The two legs of a sweep that climbs to its planned top.**
pub fn legs(numbers: &PointNumbers) -> Result<Legs, TooManyPoints> {
    // `Result` is either `Ok` with the value or `Err` with why not; each `match` below hands an
    // error straight back to the caller with `return`, so the second leg is only made once the
    // first is known to fit.
    let up = match up_leg(numbers) {
        Ok(up) => up,
        Err(too_many) => return Err(too_many),
    };
    let down = match down_leg(numbers, numbers.top_rpm) {
        Ok(down) => down,
        Err(too_many) => return Err(too_many),
    };
    Ok(Legs { up, down })
}

/// **The down leg from `top_rpm`**: the planned top, or the last point dwelled when a rule turned
/// the up leg early.
pub fn down_leg(numbers: &PointNumbers, top_rpm: f32) -> Result<Vec<f32>, TooManyPoints> {
    // `as f64` widens an `f32` exactly: every `f32` is also an `f64`. The sums are made in `f64`
    // and each target narrowed back with `as f32` once, at the end.
    let first = top_rpm as f64 - down_offset_rpm(numbers) as f64;
    let start = numbers.start_rpm as f64;
    let step = numbers.step_down_rpm as f64;

    // **Counted before it is built**: the points at or above the start, the count stopping one
    // past the limit. A down step of 0 or less would never pass below the start; it stops here,
    // refused, instead of filling the memory.
    let mut points = 0;
    // `points as f64 * step`: `as` binds tighter than `*`, so this is (points as f64) × step.
    while first - points as f64 * step >= start {
        points += 1;
        if points > MOST_POINTS_IN_A_LEG {
            return Err(TooManyPoints {
                leg: Leg::Down,
                at_least: points,
            });
        }
    }

    // `Vec::with_capacity` sets aside room for exactly this many targets, as the count is known.
    let mut down = Vec::with_capacity(points);
    for place in 0..points {
        down.push((first - place as f64 * step) as f32);
    }
    Ok(down)
}

/// **The down offset in use**: `down_offset_rpm` when set, else the down step.
pub fn down_offset_rpm(numbers: &PointNumbers) -> f32 {
    match numbers.down_offset_rpm {
        Some(offset) => offset,
        // Unset, the offset is the down step, so that the top is not measured twice.
        None => numbers.step_down_rpm,
    }
}

/// **The up leg**: `start_rpm`, then `step_up_rpm` higher each time while below `top_rpm`, then
/// `top_rpm` itself -- so a top that is not on the step is still the last point, and a start
/// equal to the top makes a leg of the top alone.
fn up_leg(numbers: &PointNumbers) -> Result<Vec<f32>, TooManyPoints> {
    let start = numbers.start_rpm as f64;
    let top = numbers.top_rpm as f64;
    let step = numbers.step_up_rpm as f64;

    // **Counted before it is built**: the points below the top -- the start, then a step higher
    // each time -- with the top itself one more. An up step of 0 or less never reaches the top;
    // the count stops one past the limit and the leg is refused.
    let mut below_top = 0;
    while start + below_top as f64 * step < top {
        below_top += 1;
        // With the top, the leg would have one point more than those below it.
        if below_top + 1 > MOST_POINTS_IN_A_LEG {
            return Err(TooManyPoints {
                leg: Leg::Up,
                at_least: below_top + 1,
            });
        }
    }

    let mut up = Vec::with_capacity(below_top + 1);
    for place in 0..below_top {
        up.push((start + place as f64 * step) as f32);
    }
    up.push(numbers.top_rpm);
    Ok(up)
}
