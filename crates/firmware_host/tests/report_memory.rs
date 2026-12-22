//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The internal RAM the firmware's report takes** (report.rs, the module's notes, "Memory";
//! protocol.md, "The report"): on the board, every block the report makes inside
//! `placement::in_psram` goes to PSRAM, and only its three 4 KB buffers, `BUFFER_COUNT` of
//! `BUFFER_BYTES`, made before, stay in internal RAM, which the Wi-Fi shares. This binary's
//! allocator counts the two apart: a block made while `placement::placing()` says so is counted as
//! PSRAM's, any other as internal RAM's, each held until it is freed, wherever that is; and the most
//! of each held at once through a report. And the card's stand-in counts each read and write of
//! the card by where its bytes lie: in the three buffers, every one.
//!
//! **The shapes**: a run of the stand's own, the base run kept in the repository
//! (propellers/base_data); the largest run the check allows, ten sweeps of 60 points up and 59 down;
//! the largest damaged as a hand may leave it -- a header padded to the longest line the report
//! reads, a row longer than that, a flags cell of many words, a quote never closed, a last line cut
//! short, and an events.csv of a thousand warning codes -- with a config.json of the 16 KB the board
//! reads at most; and a config.json whose description a hand has made 12 KB long. Whatever the
//! files hold, the internal RAM is the buffers and nothing more on the desktop: the guard,
//! `LEAST_FREE_HEAP_BYTES`, keeps 2 KB beside them for the board's own small blocks and FatFs's. The
//! PSRAM's peaks are printed, as tests/results_memory.rs in crates/experiment bounds them.
//!
//! The counting is global, so the measurements run one after another in a single test.

use std::alloc::{GlobalAlloc, Layout, System};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use experiment::results::{self, Written};
use experiment::{
    EventsRow, EventsRowKind, Excursions, Flags, Leg, Means, Point, PointsRow, Window, WindowKind,
};
use firmware_host::drivers::card::{self, TestCard};
use firmware_host::placement;
use firmware_host::report;

// --- the allocator that counts the two kinds apart ------------------------------------------------

/// The bytes held now in each kind, and the most held at once since the last measurement began.
static INTERNAL_HELD: AtomicUsize = AtomicUsize::new(0);
static INTERNAL_PEAK: AtomicUsize = AtomicUsize::new(0);
static PSRAM_HELD: AtomicUsize = AtomicUsize::new(0);
static PSRAM_PEAK: AtomicUsize = AtomicUsize::new(0);

/// **Room before each block for its kind**, a byte at its end: as much as the block's alignment,
/// and at least 16, so that the block after it keeps the alignment asked for.
fn header(layout: Layout) -> usize {
    layout.align().max(16)
}

/// **The system's allocator, each block's kind noted before it**: in the byte just before the block,
/// 1 for PSRAM's, 0 for internal RAM's, so that a free counts it off the kind it was counted to.
/// `unsafe` because a caller must hand back exactly what it was given, which the compiler cannot
/// check. `realloc` is std's default, a new block, the bytes copied and the old freed, so that a
/// block grown inside the placing goes to PSRAM and one grown outside it to internal RAM, as on the
/// board.
struct Counting;

/// Bytes now held of a kind: its peak moved up when they pass it.
fn added(psram: bool, bytes: usize) {
    let (held, peak) = match psram {
        true => (&PSRAM_HELD, &PSRAM_PEAK),
        false => (&INTERNAL_HELD, &INTERNAL_PEAK),
    };
    let now = held.fetch_add(bytes, Ordering::SeqCst) + bytes;
    peak.fetch_max(now, Ordering::SeqCst);
}

fn freed(psram: bool, bytes: usize) {
    let held = match psram {
        true => &PSRAM_HELD,
        false => &INTERNAL_HELD,
    };
    held.fetch_sub(bytes, Ordering::SeqCst);
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let psram = placement::placing();
        let room = header(layout);
        // SAFETY: the size and the alignment of a valid layout, the room before added.
        let whole = unsafe { Layout::from_size_align_unchecked(layout.size() + room, room) };
        // SAFETY: a plain allocation of a non-zero size.
        let base = unsafe { System.alloc(whole) };
        if base.is_null() {
            return base;
        }
        // SAFETY: `room` bytes of the block are this allocator's own, before the caller's.
        unsafe { *base.add(room - 1) = psram as u8 };
        added(psram, layout.size());
        // SAFETY: within the block just made.
        unsafe { base.add(room) }
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        let room = header(layout);
        // SAFETY: `block` came from `alloc` above with `layout`, `room` bytes into its base.
        let base = unsafe { block.sub(room) };
        let psram = unsafe { *base.add(room - 1) } != 0;
        freed(psram, layout.size());
        // SAFETY: the block as `alloc` made it.
        unsafe {
            System.dealloc(
                base,
                Layout::from_size_align_unchecked(layout.size() + room, room),
            )
        };
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

// --- the shapes -----------------------------------------------------------------------------------

/// One second, in µs.
const SECOND_US: i64 = 1_000_000;

/// The experiment's id, and when and by what its report is made.
const ID: &str = "2026-12-06_1510_p08a";
const MADE: &str = "2026-12-06T18:10:05+01:00";
const MADE_BY: &str = "0.1.test";

/// The largest config.json the board reads, config.rs's `LARGEST_FILE`.
const LARGEST_CONFIG_BYTES: usize = 16 * 1024;

/// **A window's row as the board prints it, every column filled**, about 200 bytes.
fn row(kind: WindowKind, start_us: i64, rpm: Option<f64>) -> PointsRow {
    PointsRow {
        window: Window {
            kind,
            start_us,
            end_us: start_us + 10 * SECOND_US,
            recording: Some(1),
        },
        flags: Flags::none(),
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
        watch: Excursions::default(),
    }
}

/// **points.csv of the largest run the check allows**: ten sweeps of 60 points up from 1,000 RPM
/// in steps of 200, and 59 down at half a step off them, each sweep between its zeros, the two
/// silences around them.
fn largest_points_csv() -> String {
    let mut text = PointsRow::csv_header();
    text.push('\n');
    let mut start_us = 0;
    let mut next = |text: &mut String, kind: WindowKind, rpm: Option<f64>| {
        start_us += 15 * SECOND_US;
        text.push_str(&row(kind, start_us, rpm).csv_row());
        text.push('\n');
    };
    next(&mut text, WindowKind::Silence, None);
    next(
        &mut text,
        WindowKind::ZeroBefore {
            sweep: 1,
            attempt: 1,
        },
        None,
    );
    for sweep in 1..=10 {
        for (leg, count, first_rpm, step_rpm) in [
            (Leg::Up, 60, 1000.0, 200.0),
            (Leg::Down, 59, 12_700.0, -200.0),
        ] {
            for index in 0..count {
                let target_rpm: f32 = first_rpm + step_rpm * index as f32;
                let point = Point {
                    sweep,
                    attempt: 1,
                    leg,
                    index: index + 1,
                    target_rpm,
                };
                next(
                    &mut text,
                    WindowKind::Dwell(point),
                    Some(target_rpm as f64 + 2.4),
                );
            }
            let zero = match leg {
                Leg::Up => WindowKind::ZeroTurn { sweep, attempt: 1 },
                Leg::Down => WindowKind::ZeroAfter { sweep, attempt: 1 },
            };
            next(&mut text, zero, None);
        }
    }
    next(&mut text, WindowKind::SilenceAfter, None);
    text
}

/// **events.csv of a run**: a line every few seconds, a warning among every fifth.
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
                format!("event time_us={number} kind=point text=sweep 1, up leg, point 3"),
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

/// **points.csv damaged as a hand may leave it**: the header padded with empty columns to the
/// longest line the report reads, a row longer than that, a flags cell of many words, a quote
/// never closed, and the last line cut short.
fn damaged_points_csv(printed: &str) -> String {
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
            3 => text.push_str(&format!("{line}{}\n", "9".repeat(results::LONGEST_ROW + 1))),
            5 => {
                let words = "unsettled;in_range;a_new_word;".repeat(60);
                let mut cells: Vec<String> = line.split(',').map(str::to_string).collect();
                cells[9] = words;
                text.push_str(&cells.join(","));
                text.push('\n');
            }
            7 => text.push_str(&format!("\"{line}\n")),
            _ => {
                text.push_str(line);
                text.push('\n');
            }
        }
    }
    text.push_str("1,1,up,9,dwell,3000,0,1");
    text
}

/// **events.csv damaged alike**: a thousand warnings of a code each, a third of them longer than
/// the report keeps.
fn damaged_events_csv() -> String {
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
    text
}

/// **A config.json of the board's**, its description `description` long, padded to `bytes` with
/// members the report does not read, as the device's are.
fn config_json(bytes: usize, description: usize) -> String {
    let mut text = format!(
        "{{\"kind\": \"propeller\", \"direction\": \"normal\", \"id\": \"{ID}\", \"name\": \"p08a\", \
         \"state\": \"done\", \"dry_run\": \"no\", \"firmware\": \"0.9.0\", \"description\": \"{}\", \
         \"started\": \"2026-12-06T15:10:00+01:00\", \"finished\": \"2026-12-06T18:10:00+01:00\", \
         \"sweep\": {{\"start_rpm\": 1000, \"top_rpm\": 12800, \"step_up_rpm\": 200, \
         \"step_down_rpm\": 200, \"down_offset_rpm\": 100, \"dwell_s\": 10, \"sweeps\": 10}}, \
         \"device\": {{",
        "d".repeat(description)
    );
    let mut number = 0;
    while text.len() + 40 < bytes {
        text.push_str(&format!("\"member_{number}\": {}, ", 1000 + number));
        number += 1;
    }
    text.push_str("\"last\": null}}");
    text
}

/// **The base run kept in the repository**, the stand's own files, its folder.
fn base_data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../propellers/base_data")
}

/// A file of the base run, read whole.
fn base_file(name: &str) -> String {
    let path = base_data().join(name);
    match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => panic!("{}: {error}", path.display()),
    }
}

/// **The experiment's folder on a card of its own**: its config.json, points.csv and events.csv.
fn card_with(name: &str, config: &str, points: &str, events: &str) -> TestCard {
    let card = TestCard::new(name);
    let folder = card.file(&format!("experiments/{ID}"));
    if let Err(error) = fs::create_dir_all(&folder) {
        panic!("{}: {error}", folder.display());
    }
    for (file, text) in [
        ("config.json", config),
        ("points.csv", points),
        ("events.csv", events),
    ] {
        if let Err(error) = fs::write(folder.join(file), text) {
            panic!("{file}: {error}");
        }
    }
    card
}

/// **The most internal RAM and the most PSRAM a report of this card's folder holds at once**, in
/// bytes above what each held when it began, and what it answered.
fn peaks_of_a_report() -> (usize, usize, Written) {
    // Made before the count begins, as the board's callers make it before the job.
    let made = Some(MADE.to_string());
    let internal_before = INTERNAL_HELD.load(Ordering::SeqCst);
    let psram_before = PSRAM_HELD.load(Ordering::SeqCst);
    INTERNAL_PEAK.store(internal_before, Ordering::SeqCst);
    PSRAM_PEAK.store(psram_before, Ordering::SeqCst);
    let answer = report::write(ID, made, MADE_BY);
    let internal = INTERNAL_PEAK.load(Ordering::SeqCst) - internal_before;
    let psram = PSRAM_PEAK.load(Ordering::SeqCst) - psram_before;
    match answer {
        Ok(written) => (internal, psram, written),
        Err(refused) => panic!("not written: {refused:?}"),
    }
}

#[test]
fn the_report_takes_its_buffers_of_internal_ram_and_no_more() {
    let buffers = report::BUFFER_COUNT * report::BUFFER_BYTES;
    let config = config_json(6 * 1024, 200);
    let largest = largest_points_csv();
    let shapes = [
        (
            "the stand's base run",
            base_file("config.json"),
            base_file("points.csv"),
            base_file("events.csv"),
        ),
        (
            "the largest the check allows",
            config.clone(),
            largest.clone(),
            events_csv(3000),
        ),
        (
            "the largest damaged, its config.json of 16 KB",
            config_json(LARGEST_CONFIG_BYTES - 64, 200),
            damaged_points_csv(&largest),
            damaged_events_csv(),
        ),
        (
            "a description of 12 KB by hand",
            config_json(14 * 1024, 12 * 1024),
            largest.clone(),
            events_csv(60),
        ),
    ];
    for (number, (what, config, points, events)) in shapes.iter().enumerate() {
        assert!(
            config.len() <= LARGEST_CONFIG_BYTES,
            "{what}: {}",
            config.len()
        );
        let _card = card_with(&format!("memory_{number}"), config, points, events);
        // The reads and writes counted by the card's stand-in from here, the earlier let go.
        let _ = card::take_transfers();
        let (internal, psram, written) = peaks_of_a_report();
        let transfers = card::take_transfers();
        eprintln!(
            "{what}: {} dwells; internal RAM {internal} bytes at most, PSRAM {psram}",
            written.dwells
        );
        assert!(written.dwells > 0, "{what}: {written:?}");
        // The buffers, and nothing beside them: every other block of the report's is PSRAM's.
        assert_eq!(
            internal, buffers,
            "{what}: {internal} bytes of internal RAM"
        );
        // The work went to PSRAM, and there was some: its peak is at least the facts' bytes.
        assert!(psram > 0, "{what}: nothing placed in PSRAM");
        // And the card was read into the buffers and written from them, and from nothing else.
        assert!(transfers.inside > 0, "{what}: {transfers:?}");
        assert_eq!(transfers.outside, 0, "{what}: {transfers:?}");
    }
}
