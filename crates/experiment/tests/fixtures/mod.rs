//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **What the tests start from**: protocol.md's 100 mm example as a setup, and the parameters of a
//! bench brought up -- protocol.md's defaults with `pole_pairs` and the cell's calibration set --
//! so that every test file means the same experiment by "the example".
//!
//! **Shared, not copied.** Each test file that wants it says `mod fixtures;`, which Cargo finds
//! here as `tests/fixtures/mod.rs`. A folder under `tests/` with a `mod.rs` and no `main.rs` is not
//! a test of its own, only a module the tests take in.

// Each test file takes only part of this module, and the compiler would warn of every item one of
// them leaves unused.
#![allow(dead_code)]

use experiment::{Direction, Kind, PointNumbers, Propeller, RunParameters, Setup};

/// The example's name, and its propeller's id.
pub const NAME: &str = "p08a";

/// **The 100 mm example** (protocol.md, "Points"): 3,000 to 14,000 RPM in steps of 1,000, down
/// offset 500, the default 10 s dwell, one sweep; a two-bladed PLA propeller of 100 mm.
pub fn the_100_mm_example() -> Setup {
    Setup {
        kind: Kind::Propeller,
        direction: Direction::Normal,
        name: NAME.to_string(),
        description: String::new(),
        room_temperature_c: None,
        propeller: Propeller {
            id: NAME.to_string(),
            diameter_mm: Some(100.0),
            blades: Some(2),
            mass_g: None,
            material: "PLA".to_string(),
            layer_strength_mpa: None,
            density_g_cm3: None,
        },
        points: PointNumbers {
            start_rpm: 3000.0,
            top_rpm: 14000.0,
            step_up_rpm: 1000.0,
            step_down_rpm: 1000.0,
            down_offset_rpm: Some(500.0),
        },
        dwell_s: 10,
        sweeps: 1,
        top_turn_zero: true,
        base: None,
        points_from: None,
        dry_run: false,
    }
}

/// The empty cell's reading, in counts.
pub const EMPTY_COUNTS: f32 = 80_000.0;

/// Counts per gram of downward load.
pub const COUNTS_PER_GRAM: f32 = 1000.0;

/// The motor assembly's mass, as the cell weighs it, in g.
pub const MOVING_MASS_G: f32 = 45.0;

/// The motor's pole pairs: protocol.md's example line, 56,014 electrical RPM at 8,002 RPM.
pub const POLE_PAIRS: u32 = 7;

/// **A bench brought up**: protocol.md's defaults, with `pole_pairs` and the calibration set.
/// With a 3 g propeller on, a still cell then reads 80,000 + 1,000 × (45 + 3) = 128,000 counts.
pub fn calibrated() -> RunParameters {
    RunParameters {
        pole_pairs: Some(POLE_PAIRS),
        counts_per_gram: Some(COUNTS_PER_GRAM),
        empty_counts: Some(EMPTY_COUNTS),
        moving_mass_g: Some(MOVING_MASS_G),
        ..RunParameters::default()
    }
}
