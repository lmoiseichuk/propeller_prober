//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **What the board's report holds in memory** (src/results.rs; protocol.md, "The report"): the
//! report runs on the card's thread beside the Wi-Fi, its work in PSRAM, so `results::write` must
//! hold one line, one row and the summary's running counts, never a whole file: nothing grows with
//! the rows. This binary's allocator counts every byte allocated and freed, and keeps the most
//! ever held at once, which std lets a program do by naming a `#[global_allocator]` of its own:
//! each report is measured from after its inputs are built -- the points.csv and events.csv texts
//! and config.json's facts -- to the most it held while it wrote into `std::io::sink()`, which
//! keeps nothing.
//!
//! **The shapes**: protocol.md's 100 mm example, one sweep; the largest the check allows -- 60
//! points a leg, the down leg offset by half a step, ten sweeps; 10,000 dwell rows, past anything a
//! run plans; and the largest damaged as a hand-edited file may be: a header padded with empty
//! columns to the longest line the report reads (`results::LONGEST_ROW`), a row longer than that, a
//! flags cell of many words, a quoted cell run past its row's end, a last line cut short, and an
//! events.csv of a thousand warning codes, some longer than a code the report keeps. Each limit
//! sits a little above what the shape measures, so that a change that holds more is seen here
//! first.
//!
//! **Also measured, the facts' reading, as report.rs's `read_facts` holds it**: before
//! `results::write` begins, and with none of its memory held, the firmware reads config.json, at
//! most a byte more than a config.json may have, into a `Vec` of its own that grows as it goes --
//! `take` and `read_to_end` here -- and takes the facts by the crate's `results::read_facts`,
//! which keeps the few members the report reads, at most `results::FACTS_MOST_VALUES` values of
//! them, and reads every other through. All of that is measured here, from before the bytes are
//! read, for a config.json of the board's, about 6 KB with every device member in it, for one
//! padded to the 16 KB the board reads at most, for one of the board's after a run of many stops,
//! its stop records filling those 16 KB, and for one a hand has given kept members of the most
//! values read: the `Vec`, which grows by doubling, is most of it, and some 330 bytes are kept
//! through the write. Parsed whole, the 16 KB file would take some 118 KB. Also measured: a text
//! kept whole that a hand has made kilobytes long, as a description of 12 KB, kept through the
//! write.
//!
//! **On the board these peaks are PSRAM's** (firmware/src/report.rs, "Memory"): the firmware makes
//! every block of the report's inside its placement in PSRAM (firmware/src/placement.rs) but its
//! three 4 KB buffers, which stay in internal RAM, and which crates/firmware_host's
//! tests/report_memory.rs counts as all the internal RAM a report takes. So the guard on internal
//! RAM, report.rs's `LEAST_FREE_HEAP_BYTES`, no longer rests on these peaks, as it did when they
//! were internal RAM; they are held here still, a little above what each shape measures, so that a
//! change that makes the report hold more, or grow with the rows, is seen here first.
//!
//! The counting is global, so the measurements run one after another in a single test.

use std::alloc::{GlobalAlloc, Layout, System};
use std::io::{self, Cursor, Read};
use std::sync::atomic::{AtomicUsize, Ordering};

use experiment::json::{self, Json};
use experiment::points::{self, MOST_POINTS_IN_A_LEG};
use experiment::results::{self, Inputs, Written};
use experiment::{
    EventsRow, EventsRowKind, Excursions, Flags, Leg, Means, Point, PointNumbers, PointsRow,
    Window, WindowKind,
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

/// **The most `work` held at once, and what it still held at its end**, in bytes, above what was
/// held when it began: what a reading keeps once it is done.
fn measured_and_kept(work: impl FnOnce()) -> (usize, usize) {
    let before = HELD.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    work();
    (
        PEAK.load(Ordering::SeqCst) - before,
        HELD.load(Ordering::SeqCst) - before,
    )
}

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

/// The experiment's id.
const ID: &str = "2026-12-06_1510_p08a";

/// **The largest config.json the board reads**, the firmware's config.rs `LARGEST_FILE`: report.rs
/// reads at most a byte more, and a larger file is unreadable there.
const LARGEST_CONFIG_BYTES: usize = 16 * 1024;

/// **A sweep's two legs**, as the board runs them, from its five numbers.
fn legs(numbers: &PointNumbers) -> (Vec<f32>, Vec<f32>) {
    match points::legs(numbers) {
        Ok(legs) => (legs.up, legs.down),
        Err(too_many) => panic!("{too_many:?}"),
    }
}

/// **A window's row as the board prints it, every column filled**, so that each row is as long
/// as a real one: about 200 bytes.
fn row(kind: WindowKind, start_us: i64, rpm: Option<f64>, flags: Flags) -> PointsRow {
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
            cell_mean: Some(1_250_003.4),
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
            sht45_temperature_c: Some(24.5),
            sht45_humidity_percent: Some(37.7),
            bmp280_temperature_c: Some(24.62),
            aht20_temperature_c: Some(24.18),
            aht20_humidity_percent: Some(39.04),
            sht45_room_temperature_c: Some(21.5),
            sht45_room_humidity_percent: Some(45.25),
            bmp280_room_temperature_c: Some(21.62),
            aht20_room_temperature_c: Some(24.18),
            aht20_room_humidity_percent: Some(39.04),
        },
        watch: Excursions {
            thrust: Some(-0.32),
            power: Some(0.18),
            sound: Some(0.05),
            speed: Some(-0.5),
            vibration: Some(0.25),
        },
    }
}

/// **points.csv of a run of `sweeps` sweeps of these legs**: the silence, the zero before, each
/// sweep's up leg, its zero at the turn, its down leg and its zero after, and the silence after, a
/// window every 15 s; at most `dwells` dwells in all, the run cut there.
fn points_csv(up: &[f32], down: &[f32], sweeps: u32, dwells: usize) -> String {
    let mut rows = Vec::new();
    let mut start_us = 0;
    let mut written = 0;
    let mut next = |kind: WindowKind, rpm: Option<f64>| {
        start_us += 15 * SECOND_US;
        rows.push(row(kind, start_us, rpm, Flags::none()));
    };
    next(WindowKind::Silence, None);
    next(
        WindowKind::ZeroBefore {
            sweep: 1,
            attempt: 1,
        },
        None,
    );
    for sweep in 1..=sweeps {
        for (leg, targets) in [(Leg::Up, up), (Leg::Down, down)] {
            for (index, target) in targets.iter().enumerate() {
                if written >= dwells {
                    break;
                }
                written += 1;
                let point = Point {
                    sweep,
                    attempt: 1,
                    leg,
                    index: index as u32 + 1,
                    target_rpm: *target,
                };
                next(WindowKind::Dwell(point), Some(*target as f64 + 2.4));
            }
            let zero = match leg {
                Leg::Up => WindowKind::ZeroTurn { sweep, attempt: 1 },
                Leg::Down => WindowKind::ZeroAfter { sweep, attempt: 1 },
            };
            next(zero, None);
        }
    }
    next(WindowKind::SilenceAfter, None);
    let mut text = PointsRow::csv_header();
    text.push('\n');
    for row in &rows {
        text.push_str(&row.csv_row());
        text.push('\n');
    }
    text
}

/// **events.csv of a run**: a line said every few seconds, a warning among every fifth.
fn events_csv(lines: usize) -> String {
    let mut text = EventsRow::csv_header();
    text.push('\n');
    for number in 0..lines {
        let (kind, line) = match number % 5 {
            0 => (
                EventsRowKind::Warning,
                format!("warning time_us={number} code=card_slow text=a write took 612 ms"),
            ),
            _ => (
                EventsRowKind::Event,
                format!(
                    "event time_us={number} kind=point text=sweep 1, up leg, point 3, 5000 RPM"
                ),
            ),
        };
        let row = EventsRow {
            time_us: number as i64,
            client: None,
            kind,
            text: line,
        };
        text.push_str(&row.csv_row());
        text.push('\n');
    }
    text
}

/// **A config.json of the board's**, a description of the longest a line takes, padded to `bytes`
/// with members the report does not read, as the device's are: a short text or a number each.
fn config_json(bytes: usize) -> String {
    let description = "d".repeat(200);
    let start = format!(
        r#"{{"kind": "propeller", "direction": "normal", "id": "{ID}", "name": "p08a", "state": "done",
  "dry_run": "no", "firmware": "0.9.0", "description": "{description}",
  "started": "2026-12-06T15:10:00+01:00", "finished": "2026-12-06T18:10:00+01:00",
  "propeller": {{"id": "p08a", "diameter_mm": 100, "blades": 2, "material": "PLA",
    "weighed_mass_g": 3.021, "strength_limit_rpm": 14853.07}},
  "sweep": {{"start_rpm": 3000, "top_rpm": 14000, "step_up_rpm": 1000, "step_down_rpm": 1000,
    "down_offset_rpm": 500, "dwell_s": 10, "sweeps": 10, "speed_cap_rpm": 14420}},
  "base": "2026-12-06_1420_base01",
  "stops": [{{"time_us": 1234567890123, "reason": "watch_thrust", "value": "-48"}}],
  "device": {{"#
    );
    let mut text = start;
    let mut number = 0;
    // The device's members: a name and a value each, a text or a number, about 30 bytes.
    while text.len() + 40 < bytes {
        match number % 2 {
            0 => text.push_str(&format!("\"member_{number}\": \"a setting\", ")),
            _ => text.push_str(&format!("\"member_{number}\": {}, ", 1000 + number)),
        }
        number += 1;
    }
    text.push_str("\"last\": null}}");
    text
}

/// **A config.json of the board's after a run of many stops**: [`config_json`]'s 6 KB, its one
/// stop record made as many as reach `bytes`, as the board writes them, one for each stop.
fn config_with_stops(bytes: usize) -> String {
    let one = r#"{"time_us": 1234567890123, "reason": "watch_thrust", "value": "-48"}"#;
    let text = config_json(6 * 1024);
    let room = bytes - text.len();
    let records = room / (one.len() + 2);
    text.replace(
        &format!("\"stops\": [{one}]"),
        &format!("\"stops\": [{}]", vec![one; records + 1].join(", ")),
    )
}

/// **A config.json only a hand makes, its kept members at the bound**: [`config_json`]'s 6 KB, its
/// propeller given small members until the members the report keeps hold
/// `results::FACTS_MOST_VALUES` values, the most it reads.
fn config_at_the_bound() -> String {
    let text = config_json(6 * 1024);
    let kept =
        |text: &str, most: usize| json::parse_members(text, &results::FACT_MEMBERS, most).is_ok();
    // The values the board's own members keep, the most a reading of them passes.
    let mut own = 0;
    while !kept(&text, own) {
        own += 1;
    }
    let members: Vec<String> = (0..results::FACTS_MOST_VALUES - own)
        .map(|number| format!("\"m{number}\": {number}"))
        .collect();
    let crowded = text.replace(
        "\"propeller\": {",
        &format!("\"propeller\": {{{}, ", members.join(", ")),
    );
    assert!(kept(&crowded, results::FACTS_MOST_VALUES));
    assert!(!kept(&crowded, results::FACTS_MOST_VALUES - 1));
    crowded
}

/// **A config.json only a hand makes, its description of `characters`**, in place of the line's
/// worth the board keeps at most.
fn config_with_description(characters: usize) -> String {
    config_json(2_000).replace(&"d".repeat(200), &"d".repeat(characters))
}

/// A config.json's facts.
fn facts_of(text: &str) -> results::Facts {
    match json::parse(text) {
        Ok(Json::Object(top)) => results::facts(&top),
        other => panic!("{other:?}"),
    }
}

/// **A config.json's facts read as report.rs's `read_facts` reads them**: the file's bytes through
/// `take` and `read_to_end` into a `Vec` of their own, at most a byte more than
/// [`LARGEST_CONFIG_BYTES`], as report.rs reads them -- the `Vec` grows as it goes, so it may hold
/// more room than the file has bytes -- then the crate's
/// `results::read_facts`, which keeps the members the report reads and reads the rest through. A
/// `Cursor` stands for the file on the card, whose bytes take none of the board's memory until
/// they are read.
fn read_facts(file: &[u8]) -> results::Facts {
    let mut bytes = Vec::new();
    if let Err(error) = Cursor::new(file)
        .take(LARGEST_CONFIG_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
    {
        panic!("{error}");
    }
    assert!(bytes.len() <= LARGEST_CONFIG_BYTES, "{} bytes", bytes.len());
    let text = match std::str::from_utf8(&bytes) {
        Ok(text) => text,
        Err(error) => panic!("{error}"),
    };
    match results::read_facts(text) {
        Ok(facts) => facts,
        Err(why) => panic!("{why}"),
    }
}

/// **The most a report of these files holds**, from after its inputs are built, and what it
/// answered.
fn peak_of(points: &str, events: &str) -> (usize, Written) {
    let facts = facts_of(&config_json(2_000));
    let inputs = Inputs {
        facts: Ok(facts),
        points: Cursor::new(points.as_bytes()),
        events: Ok(Cursor::new(events.as_bytes())),
        card_bytes: Ok(412_000_000),
    };
    let mut written = None;
    let peak = measured(|| {
        written = match results::write(
            io::sink(),
            inputs,
            Some("2026-12-06T18:10:05+01:00"),
            "0.9.0",
        ) {
            Ok(written) => Some(written),
            Err(problem) => panic!("{}", problem.words()),
        };
    });
    match written {
        Some(written) => (peak, written),
        None => panic!("nothing written"),
    }
}

/// **The largest damaged as a hand may leave it**: the header padded with empty columns to the
/// longest line the report reads, a row longer than that, a flags cell of many words, a quoted cell
/// run past its row's end, and the last line cut short.
fn damaged(printed: &str) -> String {
    let mut lines = printed.lines();
    let header = match lines.next() {
        Some(header) => header.to_string(),
        None => panic!("no header"),
    };
    let padded = format!(
        "{header}{}",
        ",".repeat(results::LONGEST_ROW - header.len())
    );
    let mut text = format!("{padded}\n");
    for (number, line) in lines.enumerate() {
        match number % 97 {
            // A row longer than the report reads.
            3 => text.push_str(&format!("{line}{}\n", "9".repeat(results::LONGEST_ROW + 1))),
            // Many words in its flags: the dwell's flags cell is the tenth.
            5 => {
                let words = "unsettled;in_range;a_new_word;".repeat(60);
                let mut cells: Vec<String> = line.split(',').map(str::to_string).collect();
                cells[9] = words;
                text.push_str(&cells.join(","));
                text.push('\n');
            }
            // A quote that never closes.
            7 => text.push_str(&format!("\"{line}\n")),
            _ => {
                text.push_str(line);
                text.push('\n');
            }
        }
    }
    // The last line cut by a reset.
    text.push_str("1,1,up,9,dwell,3000,0,1");
    text
}

/// **events.csv damaged alike**: a thousand warnings of a code each, some of them longer than the
/// report keeps, and a stop with no reason.
fn damaged_events() -> String {
    let mut text = EventsRow::csv_header();
    text.push('\n');
    for number in 0..1000 {
        let code = match number % 3 {
            0 => format!("code_{number}_{}", "x".repeat(100)),
            _ => format!("code_{number}"),
        };
        let row = EventsRow {
            time_us: number,
            client: None,
            kind: EventsRowKind::Warning,
            text: format!("warning time_us={number} code={code} text=no such warning"),
        };
        text.push_str(&row.csv_row());
        text.push('\n');
    }
    let stop = EventsRow {
        time_us: 1001,
        client: None,
        kind: EventsRowKind::Stop,
        text: "stop time_us=1001".to_string(),
    };
    text.push_str(&stop.csv_row());
    text.push('\n');
    text
}

#[test]
fn the_report_holds_little_in_memory() {
    // protocol.md's 100 mm example: 12 points up and 11 down, one sweep.
    let example = PointNumbers {
        start_rpm: 3000.0,
        top_rpm: 14000.0,
        step_up_rpm: 1000.0,
        step_down_rpm: 1000.0,
        down_offset_rpm: Some(500.0),
    };
    let (up, down) = legs(&example);
    let (peak, written) = peak_of(&points_csv(&up, &down, 1, usize::MAX), &events_csv(60));
    eprintln!("the 100 mm example, one sweep: {peak} bytes");
    assert_eq!((written.dwells, written.notes), (23, 0));
    assert!(peak < 12 * 1024, "the example held {peak} bytes");

    // The largest the check allows: 60 points up, 59 down at half a step off them, ten sweeps.
    let largest = PointNumbers {
        start_rpm: 1000.0,
        top_rpm: 1000.0 + 59.0 * 200.0,
        step_up_rpm: 200.0,
        step_down_rpm: 200.0,
        down_offset_rpm: Some(100.0),
    };
    let (up, down) = legs(&largest);
    assert_eq!((up.len(), down.len()), (MOST_POINTS_IN_A_LEG, 59));
    let largest_csv = points_csv(&up, &down, 10, usize::MAX);
    let (peak, written) = peak_of(&largest_csv, &events_csv(3000));
    eprintln!("the largest the check allows, ten sweeps: {peak} bytes");
    assert_eq!((written.dwells, written.notes), (1190, 0));
    assert!(peak < 12 * 1024, "the largest held {peak} bytes");

    // 10,000 dwell rows: as many as nothing plans, held no more than the example's.
    let many = points_csv(&up, &down, 100, 10_000);
    let (peak, written) = peak_of(&many, &events_csv(20_000));
    eprintln!("10,000 dwell rows: {peak} bytes");
    assert_eq!(written.dwells, 10_000);
    assert!(peak < 12 * 1024, "10,000 dwells held {peak} bytes");

    // The largest damaged, with events.csv damaged alike: the notes say what was left out.
    let (peak, written) = peak_of(&damaged(&largest_csv), &damaged_events());
    let damaged_peak = peak;
    eprintln!("the largest, damaged: {peak} bytes");
    // The last line cut, the long lines, the rows that do not read, the warnings left out.
    assert_eq!(written.notes, 4, "{written:?}");
    assert!(written.dwells < 1190, "{written:?}");
    assert!(peak < 32 * 1024, "the damaged held {peak} bytes");

    // The facts' reading in report.rs, from before the bytes are read: a config.json of the
    // board's, about 6 KB, then one padded to the 16 KB the board reads at most. Each holds its
    // bytes' `Vec` as `read_to_end` grew it -- the last doubling holds the old room beside the new
    // -- and the few members kept: about 12 KB and 24 KB.
    for (bytes, most) in [(6 * 1024, 14 * 1024), (LARGEST_CONFIG_BYTES, 28 * 1024)] {
        let config = config_json(bytes);
        assert!(
            config.len() <= LARGEST_CONFIG_BYTES,
            "{} bytes",
            config.len()
        );
        let mut taken = None;
        let peak = measured(|| taken = Some(read_facts(config.as_bytes())));
        eprintln!(
            "the facts of a {} byte config.json: {peak} bytes",
            config.len()
        );
        assert_eq!(taken, Some(facts_of(&config)));
        assert!(peak < most, "the facts' reading held {peak} bytes");
    }

    // The board's own after a run of many stops, its stop records filling the 16 KB the board
    // reads, then one only a hand makes, the members the report keeps holding the most values it
    // reads: each read at about 24 KB and 21 KB, the records and the device's members read
    // through, and some 330 bytes kept through the write.
    for (what, config, most) in [
        (
            "the board's own, stops to 16 KB",
            config_with_stops(LARGEST_CONFIG_BYTES - 64),
            28 * 1024,
        ),
        (
            "by hand, its kept members at the bound",
            config_at_the_bound(),
            24 * 1024,
        ),
    ] {
        assert!(
            config.len() <= LARGEST_CONFIG_BYTES,
            "{what}: {} bytes",
            config.len()
        );
        let mut taken = None;
        let (peak, kept) = measured_and_kept(|| taken = Some(read_facts(config.as_bytes())));
        eprintln!(
            "the facts of {what}, {} bytes: {peak} bytes, {kept} kept",
            config.len()
        );
        assert_eq!(taken, Some(facts_of(&config)));
        assert!(peak < most, "{what}: the facts' reading held {peak} bytes");
        assert!(kept < 1024, "{what}: the facts kept {kept} bytes");
    }

    // **A text kept whole**, which only a hand makes long -- the board's own are a line or less. A
    // description of 12 KB is read at some 47 KB, and its 12 KB stay through the write. On the
    // board all of it is PSRAM's, with the rest of the report's work: the guard on internal RAM,
    // which once left it uncovered, does not need to cover it.
    let config = config_with_description(12 * 1024);
    assert!(
        config.len() <= LARGEST_CONFIG_BYTES,
        "{} bytes",
        config.len()
    );
    let mut taken = None;
    let (peak, kept) = measured_and_kept(|| taken = Some(read_facts(config.as_bytes())));
    eprintln!(
        "the facts of a 12 KB description by hand, {} bytes: {peak} bytes, {kept} kept",
        config.len()
    );
    assert_eq!(taken, Some(facts_of(&config)));
    assert!(peak < 52 * 1024, "the facts' reading held {peak} bytes");
    assert!(kept < 13 * 1024, "the facts kept {kept} bytes");
    // The most PSRAM a report then holds: the damaged file's write beside the long text.
    assert!(
        kept + damaged_peak < 48 * 1024,
        "{kept} kept beside {damaged_peak}"
    );
}
