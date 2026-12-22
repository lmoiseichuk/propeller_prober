//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The heap, region by region: the `memory` command** (protocol.md, "Commands"). The status
//! line's `internal_free_kb` and `internal_min_kb` (health.rs) sum every internal region: the
//! L2MEM's, which the DMA reaches, with the LP RAM's and the TCM's, which `malloc` hands out once
//! the L2MEM cannot answer and which no DMA reaches (drivers/dma_memory.rs). Which region ran short,
//! and how far, takes each region alone, and its largest free block: this command's lines.
//!
//! - **`memory`**, or `memory command=get`: an `item memory caps=...` line for `MALLOC_CAP_INTERNAL`, `MALLOC_CAP_DMA` and
//!   `MALLOC_CAP_SPIRAM`, each the free bytes, the largest block and the least since boot or the
//!   last reset, summed over the regions that answer it as ESP-IDF sums them; an `item memory
//!   region=...` line for each region, named from drivers/dma_memory.rs's map, with its first
//!   address, as ESP-IDF's boot log prints it, the same three numbers, its own, and how long its
//!   walk took; an `item memory scratch=fatfs` line, FatFs's blocks moved to PSRAM while the card's
//!   thread made a folder or wrote a file (drivers/fatfs_scratch.rs); an `item memory
//!   chunk=download` line, the length of the download thread's chunk (crate::web), which takes the
//!   longest piece of the L2MEM the heap gives, up to 64 KB, and so may hold RAM freed there before
//!   it shows as free; then `ok memory regions=<n>
//!   least_since_us=<n> walk_us=<n> longest_walk_us=<n>`, the moment the low-water marks count
//!   from, 0 for boot, and the walks' times, all of them and the longest.
//! - **`memory command=reset`**: every region's low-water mark set to its free bytes now, ESP-IDF's
//!   `heap_caps_monitor_local_minimum_free_size_start`, so that the least from then on is a window's
//!   own: a reset before `experiment start` makes the next `memory` say what Start took, region by
//!   region. The status line's `internal_min_kb` and health.csv's are the same counters, and count
//!   from the reset too, which is why an experiment refuses it (console.rs,
//!   `refused_in_an_experiment`). ESP-IDF keeps the marks of before in a block of 4 bytes a region,
//!   taken once, at the first reset, and kept.
//!
//! **Every number is read before any line is printed**, into a fixed array on the stack: the
//! lines' own `String`s, allocated as they are printed, are not in them.
//!
//! **What a reading costs**: ESP-IDF walks each region's blocks once, as for
//! `heap_caps_get_largest_free_block`, holding that region's lock, a critical section with the
//! interrupts off, for as long as the walk takes: on the board, 2 µs for the TCM, about 10 µs for the
//! LP RAM and 150-190 µs for the L2MEM's largest region, through a dry run. So each walk is
//! timed with esp_timer and its time printed, each region's on its line and the longest on `ok
//! memory`. The status line's health never walks a region; this command does, once per region,
//! only when asked.
//!
//! **A reading that cannot be trusted is not printed**: the component reads a structure private to
//! ESP-IDF, and stops, saying so, at a region whose heap does not lie inside it
//! (components/heap_regions); `memory` then answers `error memory code=failed` and nothing else.
//!
//! ## The tasks: `memory command=tasks`
//!
//! **Every FreeRTOS task, with the core it runs on** (crate::cores): an `item memory task=...` line
//! for each, its name, its core, `0`, `1`, or `any` for one that may run on either, its priority
//! and the least its stack has had free since it started, then `ok memory command=tasks` with the
//! tasks counted by core and how long the listing took. The stacks are most of the internal RAM in
//! use (crate::placement), hence this command's.
//!
//! **What it costs**: FreeRTOS's `uxTaskGetSystemState` lists the tasks inside its dual-core
//! critical section, the interrupts off on this core, the main loop's core 1, and the other core's
//! scheduler held, and finds each stack's least free by scanning it from its end, a byte at a time:
//! a millisecond or so for some forty tasks, estimated, some of their stacks in PSRAM. The tower's
//! stream and the DShot line would lose that time, so it is refused while the ESC is armed, while
//! a recording runs and in an experiment (console.rs), and its time is printed, `walk_us`, as the
//! regions' walks are.

use core::ffi::c_char;

use esp_idf_svc::sys;

use crate::drivers::dma_memory;
use crate::drivers::fatfs_scratch;
use crate::lines;
use crate::memory_reading::{self, Region, Task};
use crate::web;

/// **The most regions read**: the P4's boot makes six, the L2MEM's three, the LP RAM's, the TCM's
/// and PSRAM's (`heap_init` in the boot log). More are counted in `ok memory`'s `regions` but
/// neither listed nor summed.
const MOST_REGIONS: usize = 16;

/// One region as the component fills it: `heap_regions_region_t` in `heap_regions.h`, field for
/// field and in the same order, which `#[repr(C)]` keeps; every field 32 bits there and here.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct RawRegion {
    start: u32,
    end: u32,
    caps: u32,
    free_bytes: u32,
    largest_bytes: u32,
    least_bytes: u32,
    walk_us: u32,
}

extern "C" {
    /// `readable` is C's `bool`, which Rust's `bool` matches: one byte, 0 or 1.
    fn heap_regions_read(regions: *mut RawRegion, most: usize, readable: *mut bool) -> usize;
}

/// **The capabilities the command sums**, each with its word: internal RAM of every kind, what
/// `malloc` takes from; RAM the DMA reaches, on the P4 the L2MEM alone; PSRAM.
const CAPS: [(&str, u32); 3] = [
    ("internal", sys::MALLOC_CAP_INTERNAL),
    ("dma", sys::MALLOC_CAP_DMA),
    ("psram", sys::MALLOC_CAP_SPIRAM),
];

/// **One reading of the heap**: the regions, how many there are, whether ESP-IDF's list read as
/// this firmware was built to read it, the FatFs scratch's counts and the download chunk's length.
pub struct Reading {
    regions: [Region; MOST_REGIONS],
    /// Regions ESP-IDF holds; the first `MOST_REGIONS` of them are read.
    count: usize,
    /// False when the component stopped at a region whose heap lies outside it.
    readable: bool,
    scratch: fatfs_scratch::Counts,
    chunk_bytes: usize,
}

impl Reading {
    /// The regions read, at most `MOST_REGIONS`.
    fn regions(&self) -> &[Region] {
        &self.regions[..self.count.min(MOST_REGIONS)]
    }
}

/// **The heap now**: every region's numbers, the FatFs scratch's counts and the download chunk's
/// length, read without allocating anything.
pub fn read() -> Reading {
    let mut raw = [RawRegion::default(); MOST_REGIONS];
    let mut readable = false;
    // SAFETY: the component fills at most MOST_REGIONS structures of the array and the flag, all
    // of which outlive the call, and answers how many regions there are.
    let count = unsafe { heap_regions_read(raw.as_mut_ptr(), MOST_REGIONS, &mut readable) };
    let mut regions = [Region::default(); MOST_REGIONS];
    for (index, region) in raw.iter().enumerate().take(count.min(MOST_REGIONS)) {
        // `as usize` widens the component's 32 bits, a no-op on the P4.
        regions[index] = Region {
            start: region.start as usize,
            end: region.end as usize,
            caps: region.caps,
            free_bytes: region.free_bytes as usize,
            largest_bytes: region.largest_bytes as usize,
            least_bytes: region.least_bytes as usize,
            walk_us: region.walk_us,
        };
    }
    Reading { regions, count, readable, scratch: fatfs_scratch::counts(), chunk_bytes: web::chunk_held_bytes() }
}

/// **`memory`'s lines**: a line for each capability, one for each region, the FatFs scratch's, the
/// download chunk's, then `ok memory`. `least_since_us` is when the low-water marks were last
/// reset, 0 for boot.
pub fn say(reading: &Reading, least_since_us: i64) {
    // A guard clause: a list not read as it was written is no reading, and none of it is printed.
    if !reading.readable {
        lines::error(
            "memory",
            "failed",
            &format!(
                "ESP-IDF's list of heap regions does not read as this firmware was built to read it: a region's heap lies outside the region, after {} read well",
                reading.count
            ),
        );
        return;
    }
    for (word, caps) in CAPS {
        let totals = memory_reading::totals(reading.regions(), caps);
        lines::say!("item memory {}", memory_reading::caps_fields(word, &totals));
    }
    for region in reading.regions() {
        let word = dma_memory::place(region.start).region_word();
        lines::say!("item memory {}", memory_reading::region_fields(word, region));
    }
    let scratch = reading.scratch;
    lines::say!(
        "item memory {}",
        memory_reading::scratch_fields(scratch.psram_blocks, scratch.largest_bytes, scratch.internal_blocks)
    );
    lines::say!("item memory {}", memory_reading::chunk_fields(reading.chunk_bytes));
    let walks = memory_reading::walks(reading.regions());
    lines::ok("memory", &memory_reading::done_fields(reading.count, least_since_us, &walks));
}

/// **Every region's low-water mark set to its free bytes now** (`memory command=reset`); ESP-IDF's error's
/// name if it refused.
pub fn reset() -> Result<(), String> {
    // SAFETY: a plain ESP-IDF call. Its first call takes a block of 4 bytes a region for the marks
    // of before, and keeps it; later calls take nothing.
    let answer = unsafe { sys::heap_caps_monitor_local_minimum_free_size_start() };
    match answer {
        sys::ESP_OK => Ok(()),
        error => {
            // SAFETY: esp_err_to_name answers a pointer to a static C string for any code.
            let name = unsafe { core::ffi::CStr::from_ptr(sys::esp_err_to_name(error)) };
            Err(name.to_string_lossy().to_string())
        }
    }
}

/// **Room for tasks made between the count and the list**: FreeRTOS fills nothing when its list
/// does not fit the room given.
const SPARE_TASKS: usize = 8;

/// **The tasks as FreeRTOS lists them now**, each copied out at once (`memory command=tasks`, the
/// module's notes), and how long the listing took, in µs; `None` when FreeRTOS's list did not fit
/// its room, more than [`SPARE_TASKS`] tasks made between the count and the list, which no boot of
/// this board comes near.
pub fn tasks() -> Option<(Vec<Task>, u32)> {
    // SAFETY: a FreeRTOS count, a word read.
    let count = unsafe { sys::uxTaskGetNumberOfTasks() } as usize;
    let room = count + SPARE_TASKS;
    // Room for `room` entries, none of them made yet: FreeRTOS writes them, and `set_len` below
    // makes the ones it wrote the vector's.
    let mut listed: Vec<sys::TaskStatus_t> = Vec::with_capacity(room);
    let started_us = lines::now_us();
    // SAFETY: FreeRTOS writes at most `room` entries into the vector's room, which holds them, and
    // answers how many it wrote, 0 when they did not fit; the total run time it may also answer
    // is not asked for (null).
    let written = unsafe { sys::uxTaskGetSystemState(listed.as_mut_ptr(), room as u32, core::ptr::null_mut()) } as usize;
    // `as u32`: a walk of milliseconds; `max(0)` against a clock that cannot go back anyway.
    let walk_us = (lines::now_us() - started_us).max(0) as u32;
    if written == 0 || written > room {
        return None;
    }
    // SAFETY: FreeRTOS wrote the first `written` entries, within the vector's room.
    unsafe { listed.set_len(written) };
    let mut tasks = Vec::with_capacity(written);
    for status in &listed {
        // tskNO_AFFINITY, or anything but a core's number, is a task that may run on either.
        let core = match status.xCoreID {
            0 => Some(0),
            1 => Some(1),
            _ => None,
        };
        tasks.push(Task {
            name: task_name(status.pcTaskName),
            core,
            // Its own priority, not one a mutex lends it for a moment.
            priority: status.uxBasePriority,
            stack_least_bytes: status.usStackHighWaterMark,
        });
    }
    Some((tasks, walk_us))
}

/// **A task's name, copied out of its control block**: at most FreeRTOS's longest name's bytes,
/// up to the first NUL. FreeRTOS hands a pointer into the task's own block, which a task that
/// ends meanwhile frees: the copy is taken at once and never reads past those bytes, so at worst
/// such a task's name prints as other bytes (memory_reading.rs, `task_name_word`).
fn task_name(name: *const c_char) -> String {
    // A guard clause: no name at all.
    if name.is_null() {
        return "-".to_string();
    }
    let mut bytes = [0u8; sys::CONFIG_FREERTOS_MAX_TASK_NAME_LEN as usize];
    for (index, byte) in bytes.iter_mut().enumerate() {
        // SAFETY: FreeRTOS keeps a task's name in its control block, in an array of
        // CONFIG_FREERTOS_MAX_TASK_NAME_LEN bytes, so these reads stay inside it; they stop at its
        // NUL. `add` steps the pointer by `index` bytes.
        let value = unsafe { *name.add(index) } as u8;
        if value == 0 {
            break;
        }
        *byte = value;
    }
    memory_reading::task_name_word(&bytes)
}

/// **`memory command=tasks`'s lines**: one for each task, then `ok memory command=tasks`; or the
/// error when FreeRTOS's list did not fit.
pub fn say_tasks(listed: Option<(Vec<Task>, u32)>) {
    let Some((tasks, walk_us)) = listed else {
        lines::error("memory", "failed", "FreeRTOS's list of the tasks did not fit the room given for it");
        return;
    };
    for task in &tasks {
        lines::say!("item memory {}", memory_reading::task_fields(task));
    }
    let counts = memory_reading::task_counts(&tasks);
    lines::ok("memory", &memory_reading::tasks_done_fields(&counts, walk_us));
}
