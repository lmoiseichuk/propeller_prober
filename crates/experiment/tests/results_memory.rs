//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **What the board's report holds in memory** (src/results.rs; protocol.md, "The report"): the
//! report runs on the card's thread beside the Wi-Fi, with internal RAM only, so `results::write`
//! must hold one segment of rows, the sums of each settled target and the base's settled points,
//! never a whole file. This binary's allocator counts every byte allocated and freed, and keeps
//! the most ever held at once, which std lets a program do by naming a `#[global_allocator]` of its
//! own: each report is measured from after its inputs are built -- the two points.csv texts and
//! the two config.json's facts -- to the most it held while it wrote into `std::io::sink()`, which
//! keeps nothing.
//!
//! **The shapes**: the largest experiment the check allows -- 60 points a leg, the down leg offset
//! by half a step, ten sweeps -- against a base of the same shape, under 72 KB; protocol.md's 100 mm
//! example against a base of its shape, under 40 KB; ten sweeps each turned early at another
//! point, their down legs from each turn with a step and an offset off the up leg's grid, so that
//! the distinct targets pass `TARGETS_MOST`, under 92 KB; and the largest damaged as a hand-edited
//! file may be, against a base damaged alike, under 98 KB: every zero without its window, so that
//! no zero ends a segment and the zero line holds its most, twice a leg's dwells and one; one row
//! longer than a line the report reads; 200 rows flagged `in_range`; and a header padded with
//! empty columns. Each limit sits a little above what the shape measures, so that a change that
//! holds more is seen here first.
//!
//! **The peaks set the firmware's guard on the free heap**: the firmware is to write the report
//! only with the greatest of them and 32 KB free -- its own 4 KB buffers to read and to write, and
//! room for the rest -- rounded up to 16 KB, and never under 128 KB. The test holds the bound's
//! peak and the damaged file's to that guard: a peak past 96 KB needs a larger one.
//!
//! The counting is global, so the measurements run one after another in a single test.

use std::alloc::{GlobalAlloc, Layout, System};
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};

use experiment::json::{self, Json};
use experiment::points::{self, MOST_POINTS_IN_A_LEG};
use experiment::results::{self, Base, Source};
use experiment::{
    Excursions, Flag, Flags, Leg, Means, Point, PointNumbers, PointsRow, Window, WindowKind,
};

// --- the allocator that counts --------------------------------------------------------------------

/// The bytes held now, and the most held at once since the last [`measured`] began.
static HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

/// **The system's allocator, every block counted.** `GlobalAlloc` is the trait an allocator
/// implements; its methods are `unsafe` because a caller must hand back exactly what it was given,
/// which the compiler cannot check -- here each one only passes the call on to `System` and counts.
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

/// **The most `work` held at once**, in bytes, above what was held when it began.
fn measured(work: impl FnOnce()) -> usize {
    let before = HELD.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    work();
    PEAK.load(Ordering::SeqCst) - before
}

// --- the shapes -----------------------------------------------------------------------------------

/// One second, in µs.
const SECOND_US: i64 = 1_000_000;

/// The experiment's id and its base's.
const ID: &str = "2026-12-06_1510_p08a";
const BASE_ID: &str = "2026-12-06_1420_base01";

/// **One sweep as the board runs it**: its up targets to the top it reaches, and its down leg
/// from that top.
struct Sweep {
    up: Vec<f32>,
    down: Vec<f32>,
}

/// **A sweep that climbs to its planned top.**
fn planned(numbers: &PointNumbers) -> Sweep {
    match points::legs(numbers) {
        Ok(legs) => Sweep {
            up: legs.up,
            down: legs.down,
        },
        Err(too_many) => panic!("{too_many:?}"),
    }
}

/// **A sweep turned early** at its `points`-th up point: its down leg from that point, as a rule
/// turning the leg makes it (points.rs, `down_leg`).
fn turned(numbers: &PointNumbers, points: usize) -> Sweep {
    let full = planned(numbers);
    let up = full.up[..points].to_vec();
    let top = up[points - 1];
    match points::down_leg(numbers, top) {
        Ok(down) => Sweep { up, down },
        Err(too_many) => panic!("{too_many:?}"),
    }
}

/// **A window's row as the board prints it, every column filled**, so that each row is as long
/// as a real one: about 200 bytes.
fn row(
    kind: WindowKind,
    start_us: i64,
    cell_mean: f64,
    rpm: Option<f64>,
    flags: Flags,
) -> PointsRow {
    PointsRow {
        window: Window {
            kind,
            start_us,
            end_us: start_us + 10 * SECOND_US,
            recording: Some(1),
        },
        flags,
        means: Means {
            samples: 99,
            thrust_g: Some(23.904_17),
            cell_mean: Some(cell_mean),
            cell_deviation: Some(41.373_2),
            rpm,
            supply_v: Some(8.986_25),
            current_a: Some(0.336_1),
            power_w: Some(3.019_29),
            power_less_idle_w: Some(2.551_08),
            sound_top_dba: Some(68.512),
            sound_plane_dba: Some(71.245),
            sound_bottom_dba: Some(66.901),
            wake_pa: Some(21.55),
            wake_deviation_pa: Some(1.042),
            vibration_x_mg: Some(9.612),
            vibration_y_mg: Some(7.25),
            vibration_z_mg: Some(12.0),
            vibration_rate_hz: Some(1880.123),
            vibration_lost: Some(0),
            room_pressure_pa: Some(101_325.0),
            room_temperature_c: Some(21.5),
            room_humidity_percent: Some(45.25),
            esc_temperature_c: Some(27.0),
        },
        watch: Excursions {
            thrust: Some(-0.32),
            power: Some(0.18),
            sound: Some(0.05),
            speed: Some(-0.5),
        },
    }
}

/// **points.csv of a run of `sweeps`**: the silence, the zero before, each sweep's up leg, its zero
/// at the turn, its down leg and its zero after -- which the next sweep starts from -- and the
/// silence after, a window every 15 s. A leg turned early carries `in_range` at its zero.
fn points_csv(sweeps: &[Sweep], turns: bool) -> String {
    let mut rows = Vec::new();
    let mut start_us = 0;
    let mut next = |kind: WindowKind, rpm: Option<f64>, flags: Flags| {
        start_us += 15 * SECOND_US;
        // The cell's count falls as the thrust climbs: a mean of 7 digits, printed to 0.1.
        let cell_mean = match rpm {
            Some(rpm) => 1_250_000.0 - rpm * 3.7,
            None => 1_250_003.4,
        };
        rows.push(row(kind, start_us, cell_mean, rpm, flags));
    };
    next(WindowKind::Silence, None, Flags::none());
    next(
        WindowKind::ZeroBefore {
            sweep: 1,
            attempt: 1,
        },
        None,
        Flags::none(),
    );
    for (place, sweep) in sweeps.iter().enumerate() {
        let number = place as u32 + 1;
        for (index, target) in sweep.up.iter().enumerate() {
            let point = Point {
                sweep: number,
                attempt: 1,
                leg: Leg::Up,
                index: index as u32 + 1,
                target_rpm: *target,
            };
            next(
                WindowKind::Dwell(point),
                Some(*target as f64 + 2.4),
                Flags::none(),
            );
        }
        let turn_flags = match turns {
            true => Flags::of(&[Flag::InRange]),
            false => Flags::none(),
        };
        next(
            WindowKind::ZeroTurn {
                sweep: number,
                attempt: 1,
            },
            None,
            turn_flags,
        );
        for (index, target) in sweep.down.iter().enumerate() {
            let point = Point {
                sweep: number,
                attempt: 1,
                leg: Leg::Down,
                index: index as u32 + 1,
                target_rpm: *target,
            };
            next(
                WindowKind::Dwell(point),
                Some(*target as f64 - 1.7),
                Flags::none(),
            );
        }
        next(
            WindowKind::ZeroAfter {
                sweep: number,
                attempt: 1,
            },
            None,
            Flags::none(),
        );
    }
    next(WindowKind::SilenceAfter, None, Flags::none());
    let mut text = PointsRow::csv_header();
    text.push('\n');
    for row in &rows {
        text.push_str(&row.csv_row());
        text.push('\n');
    }
    text
}

/// **A config.json's facts**: protocol.md's parameters, the bench's calibration, a description of
/// the longest a line takes.
fn facts(id: &str, kind: &str, base: Option<&str>) -> results::Facts {
    let base = match base {
        Some(base) => format!("\"{base}\""),
        None => "null".to_string(),
    };
    let description = "d".repeat(200);
    let text = format!(
        r#"{{"kind": "{kind}", "direction": "normal", "id": "{id}", "name": "p08a", "state": "done",
  "dry_run": "no", "firmware": "0.9.0", "description": "{description}",
  "room_temperature_c": 21.5, "started": "2026-12-06T15:10:00+01:00",
  "finished": "2026-12-06T18:10:00+01:00",
  "supply": {{"voltage_mv": 8986, "setting_v": 9, "start_mv": 8986, "end_mv": 8979}},
  "parameters": {{"pole_pairs": 7, "kv": 2900, "throttle_margin": 1.2, "cell_rating_g": 100,
    "counts_per_gram": 412.5, "moving_mass_g": 45, "range_percent": 90, "force_limit_percent": 110,
    "power_soft_percent": 75, "power_hard_limit_w": 40}},
  "charger_current_ma": {{"5": 3000, "9": 3000, "12": 3000, "15": 3000, "20": 3000}},
  "esc": {{"settings": "coast,no_sine_start"}},
  "propeller": {{"id": "p08a", "diameter_mm": 100, "blades": 2, "material": "PLA",
    "weighed_mass_g": 3.021, "strength_limit_rpm": 14853.07}},
  "sweep": {{"start_rpm": 1000, "top_rpm": 6900, "step_up_rpm": 100, "step_down_rpm": 100,
    "down_offset_rpm": 50, "dwell_s": 10, "sweeps": 10, "speed_cap_rpm": 7107}},
  "base": {base}, "stops": []}}"#
    );
    match json::parse(&text) {
        Ok(Json::Object(top)) => results::facts(&top),
        other => panic!("{other:?}"),
    }
}

/// **An experiment's files and its base's**, as `write` takes them.
fn sources<'a>(experiment_csv: &'a str, base_csv: &'a str) -> (Source<&'a [u8]>, Source<&'a [u8]>) {
    let experiment = Source {
        id: ID.to_string(),
        facts: Ok(facts(ID, "propeller", Some(BASE_ID))),
        points: experiment_csv.as_bytes(),
        base: Base::Recorded,
    };
    let base = Source {
        id: BASE_ID.to_string(),
        facts: Ok(facts(BASE_ID, "baseline", None)),
        points: base_csv.as_bytes(),
        base: Base::None,
    };
    (experiment, base)
}

/// **One report's peak**: the inputs built first, then `write` measured, its counts kept.
fn peak_of(experiment_csv: &str, base_csv: &str) -> (usize, results::Written) {
    let (experiment, base) = sources(experiment_csv, base_csv);
    let mut written = None;
    let peak = measured(|| {
        written = match results::write(
            io::sink(),
            experiment,
            Some(base),
            Some("2026-12-06T18:10:00+01:00"),
            "test",
        ) {
            Ok(counts) => Some(counts),
            Err(problem) => panic!("{}", problem.words()),
        };
    });
    match written {
        Some(written) => (peak, written),
        None => panic!("nothing written"),
    }
}

/// **One report's notes**, the report written again into memory, unmeasured: its last member,
/// read alone, as the whole document holds more values than `json::parse` takes.
fn notes_of(experiment_csv: &str, base_csv: &str) -> Vec<String> {
    let (experiment, base) = sources(experiment_csv, base_csv);
    let mut out = Vec::new();
    if let Err(problem) = results::write(&mut out, experiment, Some(base), None, "test") {
        panic!("{}", problem.words());
    }
    let text = match String::from_utf8(out) {
        Ok(text) => text,
        Err(error) => panic!("{error}"),
    };
    let opening = "\n \"notes\": ";
    let list = match text.rfind(opening) {
        Some(at) => text[at + opening.len()..].trim_end(),
        None => panic!("no notes in {text}"),
    };
    // The list, without the document's closing brace after it.
    let list = match list.strip_suffix('}') {
        Some(list) => list,
        None => panic!("the notes are not last: {list}"),
    };
    let mut notes = Vec::new();
    match json::parse(list) {
        Ok(Json::Array(items)) => {
            for item in items {
                match item {
                    Json::Text(note) => notes.push(note),
                    other => panic!("a note that is not a text: {other:?}"),
                }
            }
        }
        other => panic!("{other:?}"),
    }
    notes
}

/// **A points.csv damaged as a hand-edited file may be**, from one the board wrote: every zero's
/// `start_us` emptied, so that no zero has a window and every dwell waits on the zero line for a
/// zero after that never comes; the first 200 dwells flagged `in_range`; the 300th dwell's flags
/// cell 100,000 bytes long; and the header padded with empty columns to 4,096 bytes, the longest
/// line the report reads.
fn damaged(printed: &str) -> String {
    let mut lines = Vec::new();
    let mut dwells = 0;
    for (place, line) in printed.lines().enumerate() {
        if place == 0 {
            lines.push(format!("{line}{}", ",".repeat(4096 - line.len())));
            continue;
        }
        // The board quotes no cell, so its cells are its commas' pieces: the kind the fifth,
        // `start_us` the seventh, the flags the tenth.
        let mut cells: Vec<String> = Vec::new();
        for cell in line.split(',') {
            cells.push(cell.to_string());
        }
        match cells[4].as_str() {
            "zero_before" | "zero_turn" | "zero_after" => cells[6] = String::new(),
            "dwell" => {
                dwells += 1;
                if dwells <= 200 {
                    cells[9] = "in_range".to_string();
                }
                if dwells == 300 {
                    cells[9] = "x".repeat(100_000);
                }
            }
            _ => {}
        }
        lines.push(cells.join(","));
    }
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

/// **The four shapes, measured one after another**: the largest under 72 KB, the example under
/// 40 KB, the turned shape at the bound under 92 KB, and the largest damaged under 98 KB, the last
/// two within the firmware's guard on the free heap.
#[test]
fn the_report_holds_little_in_memory() {
    // The largest: 1,000 to 6,900 RPM in steps of 100 -- 60 up -- and the down leg half a step
    // below them, 59 points, ten sweeps: 1,190 dwells at 119 targets.
    let largest = PointNumbers {
        start_rpm: 1000.0,
        top_rpm: 6900.0,
        step_up_rpm: 100.0,
        step_down_rpm: 100.0,
        down_offset_rpm: Some(50.0),
    };
    let one = planned(&largest);
    assert_eq!(
        (one.up.len(), one.down.len()),
        (MOST_POINTS_IN_A_LEG, MOST_POINTS_IN_A_LEG - 1)
    );
    let mut sweeps = Vec::new();
    for _ in 0..10 {
        sweeps.push(planned(&largest));
    }
    let largest_csv = points_csv(&sweeps, false);
    let (peak, written) = peak_of(&largest_csv, &largest_csv);
    assert_eq!((written.dwells, written.base_dwells), (1190, 1190));
    assert_eq!(written.points, 6 * 119);
    assert_eq!(written.deltas, 6 * 119);
    assert_eq!(written.notes, 0);
    eprintln!(
        "the largest, {} bytes of points.csv a side, its results.json {} bytes: peak {peak} bytes",
        largest_csv.len(),
        written.bytes
    );
    assert!(peak < 72 * 1024, "the largest held {peak} bytes");

    // protocol.md's 100 mm example: 3,000 to 14,000 RPM, 12 up and 11 down, one sweep.
    let example = PointNumbers {
        start_rpm: 3000.0,
        top_rpm: 14_000.0,
        step_up_rpm: 1000.0,
        step_down_rpm: 1000.0,
        down_offset_rpm: Some(500.0),
    };
    let example_csv = points_csv(&[planned(&example)], false);
    let (peak, written) = peak_of(&example_csv, &example_csv);
    assert_eq!((written.dwells, written.points), (23, 6 * 23));
    eprintln!(
        "the example, {} bytes of points.csv, its results.json {} bytes: peak {peak} bytes",
        example_csv.len(),
        written.bytes
    );
    assert!(peak < 40 * 1024, "the example held {peak} bytes");

    // Turned: 1,000 to 6,900 RPM in steps of 100 up, 99 down with an offset of 49, each of ten
    // sweeps turned at another of its up points, 51 to 60, so that each down leg has targets of
    // its own: far more than the bound, which keeps the first TARGETS_MOST.
    let turned_numbers = PointNumbers {
        start_rpm: 1000.0,
        top_rpm: 6900.0,
        step_up_rpm: 100.0,
        step_down_rpm: 99.0,
        down_offset_rpm: Some(49.0),
    };
    let mut sweeps = Vec::new();
    let mut targets: Vec<f32> = Vec::new();
    for points in 51..=60 {
        let sweep = turned(&turned_numbers, points);
        for target in sweep.up.iter().chain(sweep.down.iter()) {
            if !targets.contains(target) {
                targets.push(*target);
            }
        }
        sweeps.push(sweep);
    }
    assert!(targets.len() > results::TARGETS_MOST);
    let turned_csv = points_csv(&sweeps, true);
    let (peak, written) = peak_of(&turned_csv, &turned_csv);
    assert_eq!(written.points, 6 * results::TARGETS_MOST as u32);
    assert_eq!(written.notes, 2);
    eprintln!(
        "turned, {} distinct targets, {} bytes of points.csv a side, its results.json {} bytes: \
         peak {peak} bytes at the bound of {}",
        targets.len(),
        turned_csv.len(),
        written.bytes,
        results::TARGETS_MOST
    );
    assert!(peak < 92 * 1024, "the bound held {peak} bytes");
    assert!(
        peak + 32 * 1024 <= 128 * 1024,
        "the bound's peak, {peak} bytes, and 32 KB pass the firmware's 128 KB guard on the free \
         heap: raise the guard, or bring the peak down"
    );

    // The largest, damaged, against a base damaged alike: the zero line holds at most its bound
    // of dwells, the long row is never held, the flagged rows past 64 are counted, and the
    // padded header holds no more than the board's. The most of these shapes: the zero line's
    // room grows from a leg's to its bound, the old room held beside the new while it moves.
    let damaged_csv = damaged(&largest_csv);
    let (peak, written) = peak_of(&damaged_csv, &damaged_csv);
    assert_eq!((written.dwells, written.base_dwells), (1189, 1189));
    assert_eq!(written.points, 6 * 119);
    assert_eq!(
        notes_of(&damaged_csv, &damaged_csv),
        [
            "the base's points.csv holds a line longer than 4096 bytes: left out",
            "points.csv holds a line longer than 4096 bytes: left out",
            "136 more flagged rows past the first 64 are left out of flagged",
        ]
    );
    eprintln!(
        "damaged, {} bytes of points.csv a side, its results.json {} bytes: peak {peak} bytes",
        damaged_csv.len(),
        written.bytes
    );
    assert!(peak < 98 * 1024, "the damaged held {peak} bytes");
    assert!(
        peak + 32 * 1024 <= 128 * 1024,
        "the damaged file's peak, {peak} bytes, and 32 KB pass the firmware's 128 KB guard on the \
         free heap: raise the guard, or bring the peak down"
    );
}
