//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The `memory` command's arithmetic and words** (protocol.md, "Commands"): the heap's regions as
//! memory.rs reads them from ESP-IDF, summed by capability as ESP-IDF's own `heap_caps_get_info`
//! sums them, and each line's fields; and `memory command=tasks`'s, every task with its core.
//! Plain arithmetic with no ESP-IDF, so crates/firmware_host compiles this file on the desktop and
//! tests it there; memory.rs holds the reads.
//!
//! **Each region's own numbers, and their sums.** ESP-IDF keeps a heap for each region of memory
//! it hands out -- on the P4 the L2MEM's three, the LP RAM's, the TCM's and PSRAM's -- each with
//! its free bytes, its largest free block and its low-water mark, the least it has had free since
//! boot. A capability's numbers are those of the regions that answer it: free and least summed,
//! the largest block the largest of any one region, as no allocation spans two. The summed least
//! can be less than was ever free at one moment, each region's least coming at its own; a region's
//! own least is exact. So the region lines say which memory ran short, and when the sum alone
//! cannot.

/// **One heap region**, as memory.rs reads it from ESP-IDF (components/heap_regions).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Region {
    /// Its first address, as ESP-IDF's boot log prints it (`heap_init: At <start> len ...`), and
    /// the address after its last byte.
    pub start: usize,
    pub end: usize,
    /// Every `MALLOC_CAP_` flag it answers, at any of its priorities.
    pub caps: u32,
    /// Free now; the largest block one allocation can have now; the least free since boot, or
    /// since the last `memory command=reset`.
    pub free_bytes: usize,
    pub largest_bytes: usize,
    pub least_bytes: usize,
    /// How long ESP-IDF's walk of its blocks took, in µs, from before its lock was asked for to
    /// after it was given back: the interrupts were off for at most that long.
    pub walk_us: u32,
}

/// **A capability's numbers**: those of every region that answers it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Totals {
    /// The regions that answer it.
    pub regions: u32,
    /// Their free bytes and their least, summed; the largest block of any one of them.
    pub free_bytes: usize,
    pub largest_bytes: usize,
    pub least_bytes: usize,
}

/// **The regions that answer every flag of `caps`, summed**, as ESP-IDF's `heap_caps_get_info`
/// sums them: a region answers when all of `caps` is among its flags (`heap_caps_match`).
pub fn totals(regions: &[Region], caps: u32) -> Totals {
    let mut totals = Totals::default();
    for region in regions {
        // A guard clause: a region without every flag asked for is not counted.
        if region.caps & caps != caps {
            continue;
        }
        totals.regions += 1;
        totals.free_bytes += region.free_bytes;
        totals.least_bytes += region.least_bytes;
        totals.largest_bytes = totals.largest_bytes.max(region.largest_bytes);
    }
    totals
}

/// **A capability's line's fields**, after `item memory `: `caps=internal regions=5
/// free_bytes=70528 largest_bytes=31744 least_bytes=65000`.
pub fn caps_fields(word: &str, totals: &Totals) -> String {
    format!(
        "caps={word} regions={} free_bytes={} largest_bytes={} least_bytes={}",
        totals.regions, totals.free_bytes, totals.largest_bytes, totals.least_bytes
    )
}

/// **A region's line's fields**, after `item memory `: its memory in one word (drivers/
/// dma_memory.rs, `Place::region_word`), its first address in hex as the boot log prints it, its
/// size, then its numbers and its walk's time: `region=lp_ram start=0x5010808C size_bytes=32628
/// free_bytes=... walk_us=...`.
pub fn region_fields(word: &str, region: &Region) -> String {
    // `saturating_sub`: a region read wrong, its end before its start, is 0 bytes long, never a
    // wrapped number.
    let size_bytes = region.end.saturating_sub(region.start);
    format!(
        "region={word} start=0x{:08X} size_bytes={size_bytes} free_bytes={} largest_bytes={} least_bytes={} walk_us={}",
        region.start, region.free_bytes, region.largest_bytes, region.least_bytes, region.walk_us
    )
}

/// **The walks' times**: every region's together, how long the reading held the main loop, and the
/// longest one region's, the longest the interrupts were off at once.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Walks {
    pub total_us: u32,
    pub longest_us: u32,
}

/// **The regions' walks, added up and the longest found.** `saturating_add`: a sum past `u32`'s
/// range stays at its top, never wraps round to a small number.
pub fn walks(regions: &[Region]) -> Walks {
    let mut walks = Walks::default();
    for region in regions {
        walks.total_us = walks.total_us.saturating_add(region.walk_us);
        walks.longest_us = walks.longest_us.max(region.walk_us);
    }
    walks
}

/// **The FatFs scratch's line's fields**, after `item memory ` (drivers/fatfs_scratch.rs): the
/// blocks FatFs took from PSRAM while the card's thread made a folder or wrote a file, since boot,
/// the largest of them, and those PSRAM could not give, which went to internal RAM.
pub fn scratch_fields(psram_blocks: u32, largest_bytes: u32, internal_blocks: u32) -> String {
    format!("scratch=fatfs psram_blocks={psram_blocks} largest_bytes={largest_bytes} internal_blocks={internal_blocks}")
}

/// **The download chunk's line's fields**, after `item memory ` (web.rs, `CHUNK_BYTES`): the
/// length of the block of the RAM the DMA reaches that the download thread holds for good, 0 while
/// it holds none. It grows whenever the heap has a longer piece, up to 64 KB, so RAM freed in the
/// L2MEM may show here before it shows as free bytes: the L2MEM's `free_bytes` and this length
/// together are what a change in the firmware's use of that memory moved.
pub fn chunk_fields(bytes: usize) -> String {
    format!("chunk=download bytes={bytes}")
}

/// **`ok memory`'s fields**: how many regions ESP-IDF holds, when the low-water marks count from,
/// µs since boot, 0 for boot itself, and the walks' times.
pub fn done_fields(regions: usize, least_since_us: i64, walks: &Walks) -> String {
    format!(
        "regions={regions} least_since_us={least_since_us} walk_us={} longest_walk_us={}",
        walks.total_us, walks.longest_us
    )
}

// --- the tasks: `memory command=tasks` ----------------------------------------------------------

/// **One task as FreeRTOS lists it** (memory.rs, `uxTaskGetSystemState`): its name, the core it is
/// pinned to, `None` for one that may run on either, its own priority, and the least its stack has
/// had free since it started, FreeRTOS's high-water mark, which ESP-IDF counts in bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Task {
    pub name: String,
    pub core: Option<u32>,
    pub priority: u32,
    pub stack_least_bytes: u32,
}

/// **A task's name as one word of a line**: its bytes up to the first NUL, at most
/// `CONFIG_FREERTOS_MAX_TASK_NAME_LEN` of them as FreeRTOS keeps them; every byte that is not a
/// printable ASCII character, or that is `=`, which would end a key, made `_`; `-` for an empty
/// name. A task that ended while it was listed may leave bytes that are not its name's: they print
/// as what they are, never past the bytes given.
pub fn task_name_word(bytes: &[u8]) -> String {
    let mut word = String::with_capacity(bytes.len());
    for &byte in bytes {
        if byte == 0 {
            break;
        }
        // `is_ascii_graphic`: `!` to `~`, every printable character but the space.
        match byte.is_ascii_graphic() && byte != b'=' {
            true => word.push(byte as char),
            false => word.push('_'),
        }
    }
    if word.is_empty() {
        return "-".to_string();
    }
    word
}

/// **A task's core in a word**: its number, or `any` for a task that may run on either core.
pub fn core_word(core: Option<u32>) -> String {
    match core {
        Some(number) => number.to_string(),
        None => "any".to_string(),
    }
}

/// **A task's line's fields**, after `item memory `: `task=dshot core=1 priority=20
/// stack_least_bytes=3412`.
pub fn task_fields(task: &Task) -> String {
    format!(
        "task={} core={} priority={} stack_least_bytes={}",
        task_name_word(task.name.as_bytes()),
        core_word(task.core),
        task.priority,
        task.stack_least_bytes
    )
}

/// **The tasks counted by core**: on core 0, on core 1, and on either.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TaskCounts {
    pub tasks: u32,
    pub core0: u32,
    pub core1: u32,
    pub any: u32,
}

/// **How many tasks there are on each core**; a core numbered past 1, which no task of this
/// board's has, counts with neither.
pub fn task_counts(tasks: &[Task]) -> TaskCounts {
    let mut counts = TaskCounts::default();
    for task in tasks {
        counts.tasks += 1;
        match task.core {
            Some(0) => counts.core0 += 1,
            Some(1) => counts.core1 += 1,
            Some(_) => {}
            None => counts.any += 1,
        }
    }
    counts
}

/// **`ok memory command=tasks`'s fields**: the tasks listed and by core, and how long FreeRTOS's
/// listing held the scheduler, in µs.
pub fn tasks_done_fields(counts: &TaskCounts, walk_us: u32) -> String {
    format!(
        "command=tasks tasks={} core0={} core1={} any={} walk_us={walk_us}",
        counts.tasks, counts.core0, counts.core1, counts.any
    )
}
