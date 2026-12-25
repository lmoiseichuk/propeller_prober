//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **What the watch holds, and for how long** (src/watch.rs; protocol.md, "The watch"): through a
//! point the watch keeps every sample of its dwell for the running medians -- the cell's ten a
//! second, the INA226's about fifteen, each microphone's twenty 50 ms levels, twenty speeds and
//! each vibration axis's twenty 50 ms levels -- with the settle's last 2 s before them, and a
//! buffer to work the medians in: some 20 KB for a 10 s dwell with three microphones and three
//! axes, under three times that for 30 s. On the board that is internal RAM,
//! which the Wi-Fi and the end of the run's report share (firmware/src/report.rs), and the
//! sequence holds its watch until the run's files are closed. **Once the dwell is disarmed nothing
//! reads those samples again** -- the excursions are kept as numbers, and the next settle forgets
//! the samples anyway -- so the watch gives them back there, and between points, through the
//! zeros, the silence after and the run's last files, it holds next to nothing.
//!
//! This binary's allocator counts every byte allocated and freed, as tests/results_memory.rs's
//! does: std lets a program name a `#[global_allocator]` of its own. The counting is global, so the
//! measurements run one after another in a single test.

mod fixtures;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use experiment::watch::Watch;
use experiment::{Kind, Position, RunParameters, SoundBlock, SpeedSample, VibrationBlock};

// --- the allocator that counts --------------------------------------------------------------------

/// The bytes held now, and the most held at once since the last measurement began.
static HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

/// **The system's allocator, every block counted**: each method passes the call on to `System`
/// and counts. `unsafe` because a caller must hand back exactly what it was given, which the
/// compiler cannot check.
struct Counting;

/// Bytes now held: the peak moved up when they pass it.
fn added(bytes: usize) {
    let held = HELD.fetch_add(bytes, Ordering::SeqCst) + bytes;
    PEAK.fetch_max(held, Ordering::SeqCst);
}

fn freed(bytes: usize) {
    HELD.fetch_sub(bytes, Ordering::SeqCst);
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let block = System.alloc(layout);
        if !block.is_null() {
            added(layout.size());
        }
        block
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let block = System.alloc_zeroed(layout);
        if !block.is_null() {
            added(layout.size());
        }
        block
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        System.dealloc(block, layout);
        freed(layout.size());
    }

    /// **A block grown or shrunk**: counted as a new block beside the old, then the old freed --
    /// the most a heap that must move the block holds, as the board's may.
    unsafe fn realloc(&self, block: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let moved = System.realloc(block, layout, new_size);
        if !moved.is_null() {
            added(new_size);
            freed(layout.size());
        }
        moved
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

// --- a point at the board's rates -----------------------------------------------------------------

/// One second, in µs.
const SECOND_US: i64 = 1_000_000;

/// The HX711's period: 10 samples a second.
const CELL_PERIOD_US: i64 = 100_000;

/// The INA226's: a result every 67.7 ms.
const INA226_PERIOD_US: i64 = 67_700;

/// The telemetry line's period, 50 ms by default, the speed's, and a sound block's.
const LINE_PERIOD_US: i64 = 50_000;

/// The settle before each dwell: longer than the 2 s the seed keeps.
const SETTLE_US: i64 = 5 * SECOND_US;

/// The point's speed, and the steady values every source gives: nothing fires.
const TARGET_RPM: f32 = 8000.0;
const THRUST_G: f64 = 23.9;
const POWER_W: f64 = 3.02;
const LEVEL_DB: f32 = 70.0;
const VIBRATION_MG: [f32; 3] = [1_400.0, 5_300.0, 1_000.0];

/// **Every source's samples from `first_us` to `last_us`**, at its own rate, steady: none fires.
fn feed(watch: &mut Watch, first_us: i64, last_us: i64) {
    let mut cell_us = first_us;
    while cell_us <= last_us {
        assert_eq!(watch.thrust(cell_us, THRUST_G), None);
        cell_us += CELL_PERIOD_US;
    }
    let mut ina226_us = first_us;
    while ina226_us <= last_us {
        assert_eq!(watch.power(ina226_us, POWER_W), None);
        ina226_us += INA226_PERIOD_US;
    }
    let mut line_us = first_us;
    while line_us <= last_us {
        for position in Position::ALL {
            let block = SoundBlock {
                position,
                time_us: line_us,
                level_db: LEVEL_DB,
            };
            assert_eq!(watch.sound(&block), None);
        }
        let sample = SpeedSample {
            time_us: line_us,
            rpm: TARGET_RPM,
            weight: 50,
        };
        assert_eq!(watch.speed(&sample), None);
        let block = VibrationBlock {
            time_us: line_us,
            levels_mg: VIBRATION_MG,
        };
        assert_eq!(watch.vibration(&block), None);
        line_us += LINE_PERIOD_US;
    }
}

/// **One point from `begin_us`**: the settle, then a dwell of `dwell_s`, disarmed at its end, as
/// the sequence runs one. Answers when it ended.
fn one_point(watch: &mut Watch, begin_us: i64, dwell_s: i64) -> i64 {
    watch.settling(begin_us);
    let start_us = begin_us + SETTLE_US;
    feed(watch, begin_us, start_us - 1);
    watch.arm(start_us, TARGET_RPM, true);
    let end_us = start_us + dwell_s * SECOND_US;
    feed(watch, start_us, end_us);
    let _excursions = watch.disarm();
    end_us
}

/// **What a watch of `kind` holds through points of `dwell_s`**, in bytes above what it held when
/// made: the most at once, through two points one after the other, and what it still holds after
/// the second, disarmed.
fn held_through_points(parameters: &RunParameters, kind: Kind, dwell_s: i64) -> (usize, usize) {
    let mut watch = Watch::new(parameters, kind);
    let before = HELD.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    let ended_us = one_point(&mut watch, 10 * SECOND_US, dwell_s);
    let _ended_us = one_point(&mut watch, ended_us + SECOND_US, dwell_s);
    let peak = PEAK.load(Ordering::SeqCst) - before;
    let kept = HELD.load(Ordering::SeqCst) - before;
    // The watch goes here, at the end of the measurement, as the sequence's goes with the run.
    drop(watch);
    (peak, kept)
}

#[test]
fn the_watch_gives_its_samples_back_when_the_dwell_ends() {
    let parameters = fixtures::calibrated();
    // A propeller's point, every rule on: the default 10 s dwell, then the longest, 30 s.
    for (dwell_s, most_while_dwelling) in [(10, 24 * 1024), (30, 64 * 1024)] {
        let (peak, kept) = held_through_points(&parameters, Kind::Propeller, dwell_s);
        eprintln!("a propeller's {dwell_s} s dwell: {peak} bytes at most, {kept} kept after it");
        assert!(
            peak < most_while_dwelling,
            "a {dwell_s} s dwell held {peak} bytes"
        );
        // Nothing of the point's samples is held once it is disarmed.
        assert_eq!(kept, 0, "a {dwell_s} s dwell left {kept} bytes held");
    }
    // A baseline's, thrust not watched: the same.
    let (peak, kept) = held_through_points(&parameters, Kind::Baseline, 10);
    eprintln!("a baseline's 10 s dwell: {peak} bytes at most, {kept} kept after it");
    assert_eq!(kept, 0, "a baseline's dwell left {kept} bytes held");
}
