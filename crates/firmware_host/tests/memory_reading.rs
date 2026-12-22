//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's memory_reading.rs on the desktop**: the `memory` command's sums of the heap's
//! regions by capability, as ESP-IDF's `heap_caps_get_info` sums them, against the regions of the
//! board's own boot with each one's flags as ESP-IDF v5.5.5's memory_layout.c gives the P4 them;
//! each region named by drivers/dma_memory.rs's map; and each line's fields; and `memory
//! command=tasks`'s, every task with its core.

use firmware_host::dma_memory::{place, Place};
use firmware_host::memory_reading::{
    caps_fields, chunk_fields, core_word, done_fields, region_fields, scratch_fields, task_counts,
    task_fields, task_name_word, tasks_done_fields, totals, walks, Region, Task, TaskCounts,
    Totals, Walks,
};

// --- the flags, as ESP-IDF v5.5.5's esp_heap_caps.h numbers them ------------------------------------

const EXEC: u32 = 1 << 0;
const BITS_32: u32 = 1 << 1;
const BITS_8: u32 = 1 << 2;
const DMA: u32 = 1 << 3;
const SPIRAM: u32 = 1 << 10;
const INTERNAL: u32 = 1 << 11;
const DEFAULT: u32 = 1 << 12;
const RETENTION: u32 = 1 << 14;
const RTCRAM: u32 = 1 << 15;
const SPM: u32 = 1 << 16;
const SIMD: u32 = 1 << 20;

/// **Each kind of region's flags, every priority's together**, as heap/port/esp32p4/memory_layout.c
/// gives them with this firmware's sdkconfig (no PMP split of instructions and data, so the L2MEM
/// can run code): what `get_all_caps` answers for each, and so what components/heap_regions reads.
const COMMON: u32 = DEFAULT | BITS_32 | BITS_8;
const L2MEM_BASE: u32 = COMMON | INTERNAL | DMA | EXEC;
/// The L2MEM's `RAM` regions.
const RAM_CAPS: u32 = L2MEM_BASE | SIMD;
/// The L2MEM's `RETENT_RAM` region.
const RETENT_RAM_CAPS: u32 = RETENTION | SIMD | L2MEM_BASE;
/// PSRAM's.
const SPIRAM_CAPS: u32 = SPIRAM | COMMON | SIMD;
/// The TCM's, `SPM` to ESP-IDF.
const SPM_CAPS: u32 = SPM | COMMON | INTERNAL;
/// The LP RAM's, `RTCRAM` to ESP-IDF.
const RTCRAM_CAPS: u32 = RTCRAM | COMMON | INTERNAL | EXEC;

/// **A region of the board's boot**, `heap_init: At <start> len <length>` (2026-12-21, ESP-IDF
/// v5.5.5, this firmware), with the numbers a test gives it; its walk's time a microsecond for
/// every 2 KB of its length, which only the walks' test reads.
fn region(
    start: usize,
    length: usize,
    caps: u32,
    free_bytes: usize,
    largest_bytes: usize,
    least_bytes: usize,
) -> Region {
    Region {
        start,
        end: start + length,
        caps,
        free_bytes,
        largest_bytes,
        least_bytes,
        walk_us: (length / 2048) as u32,
    }
}

/// **The board's six regions**, in the order ESP-IDF registers them (by address, PSRAM's added
/// last), each with free bytes, a largest block and a least of its own.
fn the_boards_regions() -> Vec<Region> {
    vec![
        region(0x3010_0070, 0x0000_1F90, SPM_CAPS, 5_000, 4_800, 3_000),
        region(
            0x4FF1_E120,
            0x0001_CEA0,
            RETENT_RAM_CAPS,
            9_000,
            6_000,
            1_000,
        ),
        region(0x4FF3_AFC0, 0x0000_4BF0, RAM_CAPS, 2_000, 1_500, 500),
        region(0x4FF4_0000, 0x0006_0000, RAM_CAPS, 30_000, 20_000, 200),
        region(0x5010_808C, 0x0000_7F74, RTCRAM_CAPS, 24_000, 23_000, 400),
        region(
            0x4800_0000,
            0x0200_0000,
            SPIRAM_CAPS,
            18_000_000,
            17_000_000,
            17_500_000,
        ),
    ]
}

#[test]
fn internal_ram_is_the_l2mem_the_lp_ram_and_the_tcm_summed() {
    let regions = the_boards_regions();
    // `malloc`'s internal RAM: all five but PSRAM, free and least summed, the largest of any one.
    let internal = totals(&regions, INTERNAL);
    assert_eq!(
        internal,
        Totals {
            regions: 5,
            free_bytes: 70_000,
            largest_bytes: 23_000,
            least_bytes: 5_100
        }
    );
}

#[test]
fn the_dma_reaches_the_l2mem_alone() {
    let regions = the_boards_regions();
    // The LP RAM and the TCM answer no DMA, PSRAM none here either.
    let dma = totals(&regions, DMA);
    assert_eq!(
        dma,
        Totals {
            regions: 3,
            free_bytes: 41_000,
            largest_bytes: 20_000,
            least_bytes: 1_700
        }
    );
    // Asked with internal too, as a DMA buffer of internal RAM is: the same three.
    assert_eq!(totals(&regions, DMA | INTERNAL), dma);
}

#[test]
fn psram_is_one_region() {
    let regions = the_boards_regions();
    let psram = totals(&regions, SPIRAM);
    assert_eq!(
        psram,
        Totals {
            regions: 1,
            free_bytes: 18_000_000,
            largest_bytes: 17_000_000,
            least_bytes: 17_500_000
        }
    );
}

#[test]
fn a_region_answers_only_with_every_flag_asked() {
    let regions = the_boards_regions();
    // Each low-priority kind alone by its own flag: the LP RAM, the TCM, the retention RAM.
    assert_eq!(totals(&regions, RTCRAM).regions, 1);
    assert_eq!(totals(&regions, SPM).regions, 1);
    assert_eq!(totals(&regions, RETENTION).regions, 1);
    // Internal and PSRAM together: no region is both.
    assert_eq!(totals(&regions, INTERNAL | SPIRAM), Totals::default());
    // No regions, no numbers.
    assert_eq!(totals(&[], INTERNAL), Totals::default());
}

#[test]
fn a_summed_least_can_be_far_below_any_moment() {
    // Each region short at its own moment: a quarter of each region taken in turn, never two at
    // once. The sum of the leasts reads three quarters below the free bytes, though no moment had
    // less than a quarter of them gone; each region's own least is what is exact.
    let regions = vec![
        region(0x4FF4_0000, 0x0006_0000, RAM_CAPS, 40_000, 40_000, 0),
        region(0x5010_808C, 0x0000_7F74, RTCRAM_CAPS, 20_000, 20_000, 0),
        region(0x3010_0070, 0x0000_1F90, SPM_CAPS, 7_000, 7_000, 0),
    ];
    assert_eq!(totals(&regions, INTERNAL).least_bytes, 0);
    assert_eq!(totals(&regions, INTERNAL).free_bytes, 67_000);
}

#[test]
fn each_region_is_named_by_the_map() {
    let mut words = Vec::new();
    for region in the_boards_regions() {
        words.push(place(region.start).region_word());
    }
    assert_eq!(words, ["tcm", "l2mem", "l2mem", "l2mem", "lp_ram", "psram"]);
}

#[test]
fn every_place_has_one_word() {
    // Every memory of the map, each word with no space, as a line's value holds none.
    let places = [
        (Place::InternalDma, "l2mem"),
        (Place::Psram, "psram"),
        (Place::Flash, "flash"),
        (Place::LpRam, "lp_ram"),
        (Place::Tcm, "tcm"),
        (Place::UncachedInternal, "l2mem_uncached"),
        (Place::Elsewhere, "elsewhere"),
    ];
    for (place, word) in places {
        assert_eq!(place.region_word(), word);
        assert!(!word.contains(' '));
    }
}

#[test]
fn the_lines_fields() {
    let regions = the_boards_regions();
    assert_eq!(
        caps_fields("internal", &totals(&regions, INTERNAL)),
        "caps=internal regions=5 free_bytes=70000 largest_bytes=23000 least_bytes=5100"
    );
    // The first address in hex as the boot log prints it, eight digits, capitals.
    assert_eq!(
        region_fields("lp_ram", &regions[4]),
        "region=lp_ram start=0x5010808C size_bytes=32628 free_bytes=24000 largest_bytes=23000 least_bytes=400 walk_us=15"
    );
    assert_eq!(
        region_fields("tcm", &regions[0]),
        "region=tcm start=0x30100070 size_bytes=8080 free_bytes=5000 largest_bytes=4800 least_bytes=3000 walk_us=3"
    );
    // A region read wrong, its end before its start: 0 bytes long, never a wrapped number.
    let backwards = Region {
        start: 0x4FF4_0000,
        end: 0x4FF3_0000,
        ..Region::default()
    };
    assert!(region_fields("l2mem", &backwards).contains(" size_bytes=0 "));
    assert_eq!(
        scratch_fields(9, 32_768, 0),
        "scratch=fatfs psram_blocks=9 largest_bytes=32768 internal_blocks=0"
    );
    // The download chunk at its longest, and none held.
    assert_eq!(chunk_fields(65_536), "chunk=download bytes=65536");
    assert_eq!(chunk_fields(0), "chunk=download bytes=0");
    assert_eq!(
        done_fields(
            6,
            0,
            &Walks {
                total_us: 210,
                longest_us: 120
            }
        ),
        "regions=6 least_since_us=0 walk_us=210 longest_walk_us=120"
    );
}

#[test]
fn the_walks_add_up_and_the_longest_is_one_regions() {
    let regions = the_boards_regions();
    // The boot's six: 3 + 57 + 9 + 192 + 15 + 16384 µs by the test's rule, PSRAM's the longest.
    assert_eq!(
        walks(&regions),
        Walks {
            total_us: 16_660,
            longest_us: 16_384
        }
    );
    // The longest is one region's, never a sum: the five internal ones alone.
    assert_eq!(walks(&regions[..5]).longest_us, 192);
    // No regions, no time; a sum past the range stays at its top.
    assert_eq!(walks(&[]), Walks::default());
    let slow = Region {
        walk_us: u32::MAX,
        ..Region::default()
    };
    assert_eq!(walks(&[slow, slow]).total_us, u32::MAX);
}

// --- the tasks: `memory command=tasks` -------------------------------------------------------------

/// A task of the board's, as memory.rs copies it out of FreeRTOS's list.
fn task(name: &str, core: Option<u32>, priority: u32, stack_least_bytes: u32) -> Task {
    Task {
        name: name.to_string(),
        core,
        priority,
        stack_least_bytes,
    }
}

/// **A task's name as one word**: up to its NUL, every byte a line could not carry made `_`, and
/// an empty name `-`.
#[test]
fn a_task_s_name_as_one_word() {
    // FreeRTOS keeps a name in 16 bytes, NUL after it.
    let mut kept = [0u8; 16];
    kept[..5].copy_from_slice(b"dshot");
    assert_eq!(task_name_word(&kept), "dshot");
    assert_eq!(task_name_word(b"sdio_process_rx\0"), "sdio_process_rx");
    // A name that fills the 16 bytes, no NUL: all of them, never a byte past.
    assert_eq!(task_name_word(b"0123456789abcdef"), "0123456789abcdef");
    // A space, an `=` and a byte that is not ASCII would break the line's key=value fields.
    assert_eq!(task_name_word(b"two words=x\xff\0"), "two_words_x_");
    assert_eq!(task_name_word(b"\0garbage"), "-");
    assert_eq!(task_name_word(b""), "-");
}

/// **Each task's line, and the tasks counted by core**: the board's own, a few of each core's and
/// one that may run on either.
#[test]
fn the_task_lines_and_the_counts_by_core() {
    assert_eq!(core_word(Some(0)), "0");
    assert_eq!(core_word(Some(1)), "1");
    assert_eq!(core_word(None), "any");
    let tasks = [
        task("dshot", Some(1), 20, 3_412),
        task("tower", Some(1), 19, 2_208),
        task("main", Some(1), 6, 21_000),
        task("card", Some(0), 5, 9_800),
        task("sdio_read", Some(0), 18, 1_900),
        task("IDLE0", Some(0), 0, 600),
        task("IDLE1", Some(1), 0, 640),
        task("floating", None, 5, 1_000),
    ];
    assert_eq!(
        task_fields(&tasks[0]),
        "task=dshot core=1 priority=20 stack_least_bytes=3412"
    );
    assert_eq!(
        task_fields(&tasks[7]),
        "task=floating core=any priority=5 stack_least_bytes=1000"
    );
    let counts = task_counts(&tasks);
    assert_eq!(
        counts,
        TaskCounts {
            tasks: 8,
            core0: 3,
            core1: 4,
            any: 1
        }
    );
    assert_eq!(
        tasks_done_fields(&counts, 850),
        "command=tasks tasks=8 core0=3 core1=4 any=1 walk_us=850"
    );
    // No tasks, nothing counted; a core past 1 counts as neither.
    assert_eq!(task_counts(&[]), TaskCounts::default());
    let odd = task_counts(&[task("odd", Some(7), 1, 1)]);
    assert_eq!(
        odd,
        TaskCounts {
            tasks: 1,
            core0: 0,
            core1: 0,
            any: 0
        }
    );
}
