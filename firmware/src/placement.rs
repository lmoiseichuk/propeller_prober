//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **Where the firmware's heap blocks go**: internal RAM, as `malloc` puts them, but for the work
//! one thread runs inside [`in_psram`], whose blocks go to PSRAM.
//!
//! ## Why
//!
//! Every `Vec`, `String` and `Box` comes from Rust's *global allocator*, which std on ESP-IDF makes
//! `malloc`, and `malloc` never reaches PSRAM in this build (sdkconfig.defaults,
//! `CONFIG_SPIRAM_USE_CAPS_ALLOC`): so no buffer that ESP-IDF's drivers or the Wi-Fi take moves
//! there. But internal RAM is short beside the Wi-Fi -- some 70 KB free once the access point runs,
//! and that counts the P4's LP RAM and its TCM, some 40 KB that `malloc` hands out last and no DMA
//! reaches, so that the L2 memory, which the DMA buffers of the card and of the Wi-Fi need, has
//! less -- and the report at a run's end (crate::report) works through config.json, points.csv and
//! events.csv with the experiment crate's own types, up to some 30 KB of them for a damaged file,
//! none of it touched by a DMA; a pack (crate::pack, on web.rs's download thread) lists every
//! file it sends, a name, a path and an entry each, a few dozen KB for an experiment and its base;
//! and an experiment's README.txt and config.json are made on the card's thread at Start, and
//! config.json again before each save and at the run's end, some 33 KB and 19 KB at their peaks
//! (crate::folder_texts). Inside [`in_psram`] those blocks go to PSRAM, of which the recordings
//! leave megabytes, and internal RAM keeps only what must be there. The two texts are then written
//! to the card from PSRAM, as the recordings are, and nothing is ever read into them.
//!
//! ## How
//!
//! A program may name its own global allocator with `#[global_allocator]`: a value whose type
//! implements std's `GlobalAlloc`, whose four methods every allocation and every free of the
//! program then calls. [`Placing`] answers each with ESP-IDF's heap as std's own allocator does
//! (std's `System`, the `malloc` above), but **while one task is the placing one**, [`PLACING`],
//! a block that task asks for is taken from PSRAM with `heap_caps_malloc`, or from internal RAM
//! as before when PSRAM has none to give. Every other task, the Wi-Fi's and the main loop's
//! among them, allocates exactly as it did. A block is freed the same way wherever it lies:
//! ESP-IDF's `free` finds its heap by its address.
//!
//! **What must stay in internal RAM is made before [`in_psram`] is entered**: a buffer the card's
//! DMA reads into, or writes from, as the report's own three are (crate::report), and a download's
//! chunk (crate::web), each a [`DmaBlock`]. No read of the card ever lands in PSRAM: the SDMMC host
//! is among the masters of the P4's erratum APM-560, and card reads into PSRAM brought the board
//! down (sdkconfig.defaults, `CONFIG_FATFS_ALLOC_PREFER_EXTRAM`; web.rs, `CHUNK_BYTES`). A block
//! made inside and grown outside it moves back to internal RAM, as `realloc` there allows nothing
//! else.
//!
//! **A [`DmaBlock`] is internal RAM that the DMA reaches, on a cache line**, where `malloc` gives
//! internal RAM of any kind: on the P4 that includes the LP RAM and the TCM (ESP-IDF's heap_init,
//! "RTCRAM" and "SPM"), which `malloc` hands out once the L2 memory has no piece left for a
//! request, which no DMA reaches, and whose addresses the cache sync before a card transfer
//! refuses. drivers/card.rs's buffer check sends a buffer there through the SD driver's own one, a
//! sector at a time (`card_check_buffer`): safe, but slow, where a buffer of the L2 memory on a
//! cache line goes to the DMA as it is, whole sectors at once.
//!
//! **The cost to everyone else is one atomic load an allocation**, and a FreeRTOS call only while
//! a placing is on. The allocator itself allocates nothing and takes no lock of its own, so it can
//! never call itself again.

use core::alloc::{GlobalAlloc, Layout};
use core::ffi::c_void;
use core::ptr;
use core::sync::atomic::{AtomicPtr, Ordering};
use std::alloc::System;

use esp_idf_svc::sys;

use crate::drivers::dma_memory;

/// **The firmware's global allocator.** `#[global_allocator]` makes this static the one every
/// allocation of the program goes through, std's own included.
#[global_allocator]
static ALLOCATOR: Placing = Placing;

/// **The task whose blocks go to PSRAM now**, as FreeRTOS names a task, by its handle; null when
/// none. Set and cleared by [`in_psram`] on that task, read by every allocation.
static PLACING: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

/// **PSRAM, byte-addressable**: what psram.rs asks for its blocks.
const PSRAM: u32 = sys::MALLOC_CAP_SPIRAM | sys::MALLOC_CAP_8BIT;

/// **The alignment ESP-IDF's heap gives every block**: 4 bytes, as std's allocator for ESP-IDF
/// counts on (its `MIN_ALIGN`). A block that needs more is asked for with its alignment.
const HEAP_ALIGN: usize = 4;

/// **std's allocator, with one task's blocks in PSRAM** (the module's notes). A type with no
/// fields: the state is [`PLACING`].
pub struct Placing;

// SAFETY: every method hands out or takes back blocks exactly as `GlobalAlloc` requires: a block
// of at least `layout.size()` bytes, aligned to `layout.align()`, or null; and a block freed or
// grown only as it was given. The PSRAM path asks ESP-IDF for that alignment itself, and falls back
// to std's allocator, which keeps the contract on its own, whenever it has none to give.
unsafe impl GlobalAlloc for Placing {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if placing_here() {
            // SAFETY: `layout` is the caller's, non-zero in size as `GlobalAlloc` requires.
            let block = unsafe { psram_alloc(layout) };
            if !block.is_null() {
                return block;
            }
        }
        // SAFETY: the same contract, passed on.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if placing_here() {
            // SAFETY: as in `alloc`.
            let block = unsafe { psram_alloc(layout) };
            if !block.is_null() {
                // SAFETY: the block is `layout.size()` bytes of this caller's.
                unsafe { ptr::write_bytes(block, 0, layout.size()) };
                return block;
            }
        }
        // SAFETY: as in `alloc`.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        // std's `free`, for a block of either kind: ESP-IDF's `free` finds the heap a block came
        // from by its address, internal RAM or PSRAM, aligned or not.
        // SAFETY: `block` came from this allocator with `layout`, as the caller guarantees.
        unsafe { System.dealloc(block, layout) }
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if placing_here() {
            // SAFETY: the caller's block and layout, and a non-zero `new_size`, as `GlobalAlloc`
            // requires.
            let moved = unsafe { psram_realloc(block, layout, new_size) };
            if !moved.is_null() {
                return moved;
            }
        }
        // Outside a placing, or without PSRAM to give: std's `realloc`, which keeps a block in
        // internal RAM and moves one from PSRAM there.
        // SAFETY: as above.
        unsafe { System.realloc(block, layout, new_size) }
    }
}

/// **Whether the calling task's blocks go to PSRAM now**: it is the placing task. One atomic load
/// while none is; FreeRTOS's handle of the running task only while one is.
fn placing_here() -> bool {
    let placing = PLACING.load(Ordering::Acquire);
    if placing.is_null() {
        return false;
    }
    current_task() == placing
}

/// **The running task's handle**, as a plain pointer, to compare.
fn current_task() -> *mut c_void {
    // SAFETY: a FreeRTOS query of the running task; it reads one variable and changes nothing.
    unsafe { sys::xTaskGetCurrentTaskHandle() as *mut c_void }
}

/// **A block of PSRAM** for `layout`, or null: as std's allocator asks ESP-IDF, with
/// `heap_caps_malloc` when the heap's own 4 bytes align it, and `heap_caps_aligned_alloc` when
/// it needs more.
///
/// SAFETY for callers: `layout.size()` is not zero.
unsafe fn psram_alloc(layout: Layout) -> *mut u8 {
    let pointer = match layout.align() <= HEAP_ALIGN && layout.align() <= layout.size() {
        // SAFETY: plain ESP-IDF allocations; a null answer is handled by the caller.
        true => unsafe { sys::heap_caps_malloc(layout.size(), PSRAM) },
        // `Layout` keeps its alignment a power of two, as `heap_caps_aligned_alloc` asks.
        false => unsafe { sys::heap_caps_aligned_alloc(layout.align().max(HEAP_ALIGN), layout.size(), PSRAM) },
    };
    pointer as *mut u8
}

/// **A block grown or shrunk into PSRAM**, or null with the block untouched: `heap_caps_realloc`
/// when the heap's own alignment is enough -- it moves a block of internal RAM to PSRAM too --
/// and otherwise a new block, the bytes copied and the old block freed, as std's allocator does it
/// for a block that needs more.
///
/// SAFETY for callers: `block` came from this allocator with `layout`; `new_size` is not zero.
unsafe fn psram_realloc(block: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
    if layout.align() <= HEAP_ALIGN && layout.align() <= new_size {
        // SAFETY: `block` is a block of ESP-IDF's heap; on failure it is left as it was.
        return unsafe { sys::heap_caps_realloc(block as *mut c_void, new_size, PSRAM) } as *mut u8;
    }
    // SAFETY: `Layout`'s alignment came from a valid layout, and `new_size` rounded up to it
    // cannot overflow, as the caller's `realloc` contract says.
    let new_layout = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
    // SAFETY: `new_size` is not zero.
    let moved = unsafe { psram_alloc(new_layout) };
    if moved.is_null() {
        return moved;
    }
    // SAFETY: both blocks are at least the smaller size long, and distinct.
    unsafe { ptr::copy_nonoverlapping(block, moved, layout.size().min(new_size)) };
    // SAFETY: the old block, given with `layout`, freed once.
    unsafe { System.dealloc(block, layout) };
    moved
}

/// **`work` run with the calling task's heap blocks in PSRAM** (the module's notes): every
/// `Vec`, `String` and `Box` it makes, and every one it grows, goes to PSRAM while PSRAM has room,
/// and to internal RAM as before when it has none. Its answer is handed back as it is; the blocks
/// in it stay where they were made.
///
/// **One task at a time**: the card's thread's report and an experiment's texts
/// (crate::folder_texts), and the download thread's packs, are the users, and never run at once,
/// as a report and an experiment each hold the card against downloads, and a download against
/// them (crate::web, `hold_card` and `begin_download`). Were a second task to call it while the first's work runs,
/// it would run its work with no placing of its own, its blocks in internal RAM as before, rather
/// than take the first's away from it. A call nested inside `work`, on the placing task, changes nothing: its
/// blocks go to PSRAM too, and the place is given back only when the outer call returns.
pub fn in_psram<T>(work: impl FnOnce() -> T) -> T {
    let task = current_task();
    // `compare_exchange` takes the place only while it is empty, in one step that no other task
    // can split, and says whether it did.
    let taken = PLACING.compare_exchange(ptr::null_mut(), task, Ordering::AcqRel, Ordering::Acquire).is_ok();
    // The place given back when `work` is done, by `Drop`, which Rust runs when the value goes,
    // at the end of this function.
    let _placed = Placed { taken };
    work()
}

/// **What gives the place back**: a value whose `Drop` clears [`PLACING`], when its placing took
/// it.
struct Placed {
    taken: bool,
}

impl Drop for Placed {
    fn drop(&mut self) {
        if self.taken {
            PLACING.store(ptr::null_mut(), Ordering::Release);
        }
    }
}

/// **The cache line of the P4**, 64 bytes: a buffer that starts on one, and whose length is a whole
/// number of them, is handed to the card's DMA as it is.
const CACHE_LINE_BYTES: usize = 64;

/// **Internal RAM that the DMA reaches, aligned to the cache line** (the module's notes): ESP-IDF's
/// `heap_caps_aligned_calloc` asked for `MALLOC_CAP_DMA` with `MALLOC_CAP_INTERNAL`, which only the
/// L2 memory answers on the P4. The report's three buffers are these (crate::report), and so are
/// the buffers of `card test` (drivers/card.rs), of `file get` while the heap has one for it
/// (crate::files) and of the downloads (crate::web): the card's DMA reads a whole sector straight
/// into one and writes one straight from it, with no buffer of the SD driver's between. A raw
/// pointer and a length, as psram.rs keeps a PSRAM block, freed when the value is dropped;
/// [`DmaBlock::bytes_mut`] hands out an ordinary slice over it.
///
/// **Asked for, never assumed**: a block the heap cannot give is `None`, which each caller answers
/// with a refusal. A `Vec` would not do: std's allocator ends the program, `abort()` and a
/// restart, when `malloc` has no piece for it -- as `card test`'s 32 KB once did right after boot,
/// "memory allocation of 32832 bytes failed" -- and `malloc` may also hand out the LP RAM or the
/// TCM, which no DMA reaches.
pub struct DmaBlock {
    start: ptr::NonNull<u8>,
    length: usize,
}

impl DmaBlock {
    /// `length` zeroed bytes, or `None` when the heap has no free piece of the RAM the DMA reaches
    /// that holds them on a cache line.
    pub fn allocate(length: usize) -> Option<DmaBlock> {
        let caps = sys::MALLOC_CAP_DMA | sys::MALLOC_CAP_INTERNAL | sys::MALLOC_CAP_8BIT;
        // SAFETY: a plain ESP-IDF allocation; a null answer is handled below.
        let pointer = unsafe { sys::heap_caps_aligned_calloc(CACHE_LINE_BYTES, 1, length, caps) };
        // `NonNull::new` answers `None` for a null pointer: the heap had no such piece.
        match ptr::NonNull::new(pointer as *mut u8) {
            Some(start) => Some(DmaBlock { start, length }),
            None => None,
        }
    }

    /// **The longest block the heap gives of `most` bytes, or of half that, and so on down to
    /// `least`** (drivers/dma_memory.rs, `longest_of`, the search, host-tested there against a
    /// heap of the test's own): `card test`'s piece and a download's chunk work in any of these
    /// lengths, only more slowly in a short one, where one of the full length may be missing from
    /// the RAM the DMA reaches, its free RAM lying in pieces between the Wi-Fi's blocks. `None`
    /// when not even `least` is free in one piece. A failed ask costs the heap a look and nothing
    /// more.
    pub fn longest(most: usize, least: usize) -> Option<DmaBlock> {
        // `DmaBlock::allocate` is passed as the search's ask, a function taking a length and
        // answering `Option<DmaBlock>`, the shape `longest_of` takes. The block knows its own
        // length, so the length the search answers beside it is not kept.
        match dma_memory::longest_of(most, least, DmaBlock::allocate) {
            Some((block, _length)) => Some(block),
            None => None,
        }
    }

    /// Its length in bytes.
    pub fn length(&self) -> usize {
        self.length
    }

    /// The bytes, to read the card into and write it from.
    pub fn bytes_mut(&mut self) -> &mut [u8] {
        // SAFETY: `start` points at `length` zeroed bytes that this value alone owns, and `&mut
        // self` lends them to one borrower at a time.
        unsafe { core::slice::from_raw_parts_mut(self.start.as_ptr(), self.length) }
    }
}

impl Drop for DmaBlock {
    fn drop(&mut self) {
        // SAFETY: the block came from `heap_caps_aligned_calloc` and is freed once, here;
        // `heap_caps_free` frees aligned blocks too.
        unsafe { sys::heap_caps_free(self.start.as_ptr() as *mut c_void) };
    }
}
