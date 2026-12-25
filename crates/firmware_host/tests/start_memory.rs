//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **What an experiment's Start makes in memory, and where** (firmware/src/sequencer.rs, `start`;
//! journal.rs, Start's job). A dry run on 2026-12-21 saw the internal RAM's summed least fall from
//! 64 KB to 4 KB within the second after Start: README.txt's text, made on the main loop and held
//! through the folder's job, beside FatFs's 32 KB for clearing the new folder's cluster, and then
//! beside config.json's text. This binary's allocator counts the board's two kinds of memory
//! apart, as tests/report_memory.rs does: a block made while `placement::placing()` says so is
//! counted as PSRAM's, any other as internal RAM's, each held until it is freed, wherever that is;
//! and the most of each held at once, each piece measured from before it is made.
//!
//! **The desktop is 64-bit and the P4 32-bit**: a pointer, a `String`'s or a `Vec`'s header take
//! twice the room here, so these are bounds of the board's, its text's bytes the same.
//!
//! - **README.txt** (crates/experiment's `files::readme`): some 14 KB of text for a dry run,
//!   13.9 KB since points.csv's five columns made the room's and then its `watch_vibration` were
//!   explained in it, built a push at a time, its `String` doubling its room as it grew: 22 KB held
//!   once done, 36 KB at its peak while it moved. Made by the folder's job through folder_texts.rs,
//!   `readme`: every byte of it PSRAM's, none of internal RAM; made as it was before, outside the
//!   placing, every byte internal RAM's.
//! - **config.json's text** (folder_texts.rs, `config_json`, around config.rs's
//!   `Config::experiment_text`), made by the job after README.txt, and again before each save and
//!   at the run's end: the device's keys as a save would write them, parsed again with the
//!   experiment's members added, rendered. With the config.json of the base run kept in the
//!   repository, 3.5 KB, as the device's file and its members: some 3.5 KB written, 22.3 KB at its
//!   peak, all of it PSRAM's.
//! - **The device's part** (journal.rs, `Device`): the board's copy of config.json, some 10 KB
//!   here, internal RAM, made once at Start on the main loop.
//! - **The CSV files' headers**: 25 to 684 bytes each, points.csv's the longest, under 2 KB at
//!   their peaks, internal RAM.
//! - **The run's step machine** (crates/experiment, `Sequence`), boxed at Start and kept through the
//!   run: some 5 KB of internal RAM.
//!
//! **What only the board shows**: journal.rs and sequencer.rs need ESP-IDF and are not compiled
//! here, so that the job's calling folder_texts.rs, rather than making either text itself, and the
//! device's part made once and shared through an `Arc` rather than copied for each job, are the
//! board's to show; and so is FatFs's buffer for a new folder's cluster, which the C component
//! fatfs_scratch puts in PSRAM. The `memory` command shows them (protocol.md, "Commands"): no
//! region's `least_bytes` falling by 20 to 32 KB at Start, and its `scratch=fatfs` line's
//! `psram_blocks` rising with `internal_blocks` at 0.
//!
//! The counting is global, so the measurements run one after another in a single test.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use experiment::files;
use experiment::json::{self, Json};
use experiment::sequence::{Begin, Sequence};
use experiment::{
    Direction, EventsRow, HealthRow, IndexRow, Kind, PointNumbers, PointsRow, Propeller,
    RoomNoiseRecord, RunParameters, Setup, Telemetry, VibrationLimits,
};
use firmware_host::config::Config;
use firmware_host::folder_texts;
use firmware_host::parameters::Parameters;
use firmware_host::placement;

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
/// board, and both are held for the moment the move takes, as on the board.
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

/// **What a piece of work took of each kind**, in bytes above what was held when it began: the
/// most held at once, and what was still held at its end, its answer's blocks among them.
#[derive(Debug, Clone, Copy)]
struct Taken {
    internal_peak: usize,
    internal_held: usize,
    psram_peak: usize,
    psram_held: usize,
}

/// **`work` run and measured**: its answer, and what it took of each kind.
fn measured<T>(work: impl FnOnce() -> T) -> (T, Taken) {
    let internal_before = INTERNAL_HELD.load(Ordering::SeqCst);
    let psram_before = PSRAM_HELD.load(Ordering::SeqCst);
    INTERNAL_PEAK.store(internal_before, Ordering::SeqCst);
    PSRAM_PEAK.store(psram_before, Ordering::SeqCst);
    let made = work();
    let taken = Taken {
        internal_peak: INTERNAL_PEAK.load(Ordering::SeqCst) - internal_before,
        internal_held: INTERNAL_HELD.load(Ordering::SeqCst) - internal_before,
        psram_peak: PSRAM_PEAK.load(Ordering::SeqCst) - psram_before,
        psram_held: PSRAM_HELD.load(Ordering::SeqCst) - psram_before,
    };
    (made, taken)
}

// --- the shapes -----------------------------------------------------------------------------------

/// The dry run's id, as the board dated it.
const ID: &str = "2026-12-21_2211_dry_health";

/// **The config.json of the base run kept in the repository** (propellers/base_data), as the board
/// wrote it at its end: the device's keys, then the experiment's members. Read here as the device's
/// file and as the members a Start writes, which have the same shape at Start but for the state and
/// the progress.
const BASELINE_CONFIG: &str = include_str!("../../../propellers/base_data/config.json");

/// **The dry run's sweep**, as the stand's setup page sent it: 2,200 to 20,000 RPM, 1,500 up and
/// down, offset 750, a 10 s dwell, one sweep, a dry run.
fn the_dry_runs_setup() -> Setup {
    Setup {
        kind: Kind::Baseline,
        direction: Direction::Normal,
        name: "health".to_string(),
        description: String::new(),
        room_temperature_c: None,
        propeller: Propeller {
            id: String::new(),
            diameter_mm: None,
            blades: None,
            mass_g: None,
            material: "PLA".to_string(),
            layer_strength_mpa: None,
            density_g_cm3: None,
        },
        points: PointNumbers {
            start_rpm: 2200.0,
            top_rpm: 20000.0,
            step_up_rpm: 1500.0,
            step_down_rpm: 1500.0,
            down_offset_rpm: Some(750.0),
        },
        dwell_s: 10,
        sweeps: 1,
        top_turn_zero: true,
        base: None,
        points_from: None,
        dry_run: true,
        vibration: VibrationLimits::default(),
    }
}

/// The baseline's config.json as the device's file, read as the board reads it.
fn device() -> Config {
    match Config::from_bytes(BASELINE_CONFIG.as_bytes()) {
        Ok(config) => config,
        Err(why) => panic!("the baseline's config.json does not read: {why}"),
    }
}

/// The baseline's own members, read back as Retry by id reads them.
fn members() -> json::ExperimentMembers {
    let top = match json::parse(BASELINE_CONFIG) {
        Ok(Json::Object(top)) => top,
        _ => panic!("the baseline's config.json is not an object"),
    };
    match json::read_experiment(&top) {
        Ok(members) => members,
        Err(why) => panic!("the baseline's members do not read: {why}"),
    }
}

// --- the measurements -----------------------------------------------------------------------------

#[test]
fn what_start_makes_and_where() {
    // README.txt, for a dry run and a real one: 13.9 KB and 13.8 KB since points.csv's columns made
    // the room's were explained in it, its column of names five characters wider for their longest
    // name, and then `watch_vibration`, 105 bytes more; 35.7 KB at its peak, which those 105 bytes
    // left where it was; made by the job in PSRAM, not a byte of internal RAM; its text, the
    // answer, is PSRAM's too. **The bounds leave room for the next columns**, 16 KB of text and
    // 40 KB at the peak: PSRAM has megabytes to spare, and the bounds are here to show the text
    // growing, which a bound a few hundred bytes above today's would trip at the next column
    // explained.
    for dry_run in [true, false] {
        let (text, taken) = measured(|| folder_texts::readme(files::readme, ID, dry_run));
        assert!(text.len() < 16 * 1024, "README.txt is {} bytes", text.len());
        assert_eq!(
            taken.internal_peak, 0,
            "README.txt took internal RAM: {taken:?}"
        );
        assert_eq!(taken.psram_held, text.capacity());
        assert!(
            taken.psram_peak < 40 * 1024,
            "README.txt peaked at {} bytes",
            taken.psram_peak
        );
        // The same text made outside the placing, as the main loop made it before: every byte
        // internal RAM's, the same peak. The allocator tells the two apart, so that the check
        // above fails were folder_texts.rs's placing taken away.
        let (again, outside) = measured(|| files::readme(ID, dry_run));
        assert_eq!(again, text);
        assert_eq!(outside.psram_peak, 0);
        assert_eq!(outside.internal_peak, taken.psram_peak);
        drop(again);
        drop(text);
    }

    // The CSV files' headers, each with its line end as Start writes it, by the crate's own
    // `record::header_line`, which journal.rs calls (the header, then the line in one block of its
    // exact length): a few hundred bytes of internal RAM, made on the card's thread outside any
    // placing.
    let headers: [fn() -> String; 5] = [
        Telemetry::csv_header,
        PointsRow::csv_header,
        IndexRow::csv_header,
        EventsRow::csv_header,
        HealthRow::csv_header,
    ];
    for header in headers {
        let (line, taken) = measured(|| experiment::record::header_line(&header()));
        assert!(
            line.len() < 1024 && taken.internal_peak < 2 * 1024,
            "a header of {} bytes peaked at {}",
            line.len(),
            taken.internal_peak
        );
        // The header and its line beside it, and nothing more: a copy grown by doubling, as
        // `format!` grows one, would peak at three times the line, some 2.1 KB for points.csv's.
        assert!(
            taken.internal_peak <= 2 * line.len(),
            "a header line of {} bytes peaked at {}",
            line.len(),
            taken.internal_peak
        );
        assert_eq!(taken.psram_peak, 0);
    }

    // The device's part, copied once at Start from the board's copy, on the main loop: internal
    // RAM, then shared.
    let device = device();
    let parameters = Parameters::new();
    let kv_source = device.kv_source();
    let (copy, taken) = measured(|| device.clone());
    assert!(
        taken.internal_held < 12 * 1024,
        "the device's config.json copied takes {} bytes",
        taken.internal_held
    );
    assert_eq!(taken.psram_peak, 0);
    drop(copy);

    // config.json's text, on the card's thread: 3.5 KB written, 22.3 KB at its peak, under the
    // 24 KB bound, the parsed tree of the device's part most of it; PSRAM's, every byte, the text
    // among them. The base's file has all 34 members at its top already, `room_temperature_from`
    // and `vibration` the newest, so that its parse gives the tree's list of members its 64 places
    // and each member put in replaces its own, in its place. A file of 32, written before those
    // two came, puts the 33rd in, which doubles the list from 32 places to 64 as it goes in, the
    // old list held beside the new for a moment: the base's file without the two peaks at 23.6 KB,
    // in PSRAM, which has megabytes to spare. The next top-level member adds a place, not another
    // doubling, until the 65th.
    let members = members();
    let (text, taken) =
        measured(|| folder_texts::config_json(&device, &parameters, &kv_source, &members));
    assert!(
        text.len() > 2 * 1024 && text.len() < 6 * 1024,
        "config.json is {} bytes",
        text.len()
    );
    assert_eq!(
        taken.internal_peak, 0,
        "config.json's text took internal RAM: {taken:?}"
    );
    assert!(
        taken.psram_peak < 24 * 1024,
        "config.json's text peaked at {} bytes",
        taken.psram_peak
    );
    assert_eq!(taken.psram_held, text.capacity());
    // The same text made outside the placing: internal RAM's, every byte, the same peak.
    let (again, outside) = measured(|| device.experiment_text(&parameters, &kv_source, &members));
    assert_eq!(again, text);
    assert_eq!(outside.psram_peak, 0);
    assert_eq!(outside.internal_peak, taken.psram_peak);
    drop(again);
    drop(text);

    // The run's step machine, boxed at Start and kept through the run: about 5 KB of internal RAM,
    // 5.0 KB since the watch's vibration rule came, a running series of its own for each axis, and
    // 4.5 KB before.
    let begin = Begin {
        id: ID.to_string(),
        setup: the_dry_runs_setup(),
        parameters: RunParameters::default(),
        vibration: true,
        now_us: 0,
        resume: None,
        stops: Vec::new(),
        weighed_mass_g: None,
        room_noise: RoomNoiseRecord::default(),
        supply_voltage_mv: Some(9_000.0),
    };
    let (sequence, taken) = measured(move || Box::new(Sequence::new(begin)));
    assert!(
        taken.internal_held < 6 * 1024 && taken.internal_peak < 6 * 1024,
        "the step machine holds {} bytes, {} at its peak",
        taken.internal_held,
        taken.internal_peak
    );
    assert_eq!(taken.psram_peak, 0);
    drop(sequence);
}
