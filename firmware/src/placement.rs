//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **Where the firmware's heap blocks go**: internal RAM, as `malloc` puts them, but for the work
//! one thread runs inside [`in_psram`], and for the threads whose stacks are in PSRAM ([`Stack`]),
//! whose blocks go to PSRAM. And **where a thread's stack goes** ([`thread_configuration`]).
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
//! config.json again before each save and at the run's end, some 36 KB and 23 KB at their peaks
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
//! as before when PSRAM has none to give; and so is every block of a thread whose stack is in
//! PSRAM (below, "Threads on PSRAM stacks"). Every other task, the Wi-Fi's and the main loop's
//! among them, allocates exactly as it did. A block is freed the same way wherever it lies:
//! ESP-IDF's `free` finds its heap by its address.
//!
//! **What must stay in internal RAM is made before [`in_psram`] is entered**: a buffer the card's
//! DMA reads into, or writes from, as the report's own three are (crate::report), and a download's
//! chunk (crate::web), each a [`DmaBlock`]. No read of the card ever lands in PSRAM: the SDMMC host
//! is among the masters of the P4's erratum APM-560, which covers this chip's revision
//! (sdkconfig.defaults, `CONFIG_FATFS_ALLOC_PREFER_EXTRAM`). A block made inside and grown outside
//! it moves back to internal RAM, as `realloc` there allows nothing else.
//!
//! **A [`DmaBlock`] is internal RAM that the DMA reaches, on a cache line**, where `malloc` gives
//! internal RAM of any kind: on the P4 that includes the LP RAM and the TCM (ESP-IDF's heap_init,
//! "RTCRAM" and "SPM"), which `malloc` hands out once the L2 memory has no piece left for a
//! request, which no DMA reaches, and whose addresses the cache sync before a card transfer
//! refuses. drivers/card.rs's buffer check sends a buffer there through the SD driver's own one, a
//! sector at a time (`card_check_buffer`): safe, but slow, where a buffer of the L2 memory on a
//! cache line goes to the DMA as it is, whole sectors at once.
//!
//! **The cost to everyone else is a read of the stack pointer and one atomic load an
//! allocation**, and a FreeRTOS call only while a placing is on. The allocator itself allocates
//! nothing and takes no lock of its own, so it can never call itself again.
//!
//! ## Threads on PSRAM stacks
//!
//! **A thread's stack is internal RAM by default**, as pthread allocates it, and the threads' stacks
//! are the largest part of internal RAM in use: about 204 KB of the L2 memory's 519 KB of heap, by
//! the sizes the firmware and ESP-IDF give them, all internal but ESP-Hosted's. A thread off the
//! real-time path can have its stack in PSRAM instead ([`Stack::Psram`]): pthread allocates it
//! there when the thread's settings ask for `MALLOC_CAP_SPIRAM` (ESP-IDF 5.3 and later), as
//! [`thread_configuration`] does. **Every heap block such a thread makes goes to PSRAM with it**:
//! the stack pointer is the marker, one register read in [`placing_here`], with no list of threads
//! to keep. Its blocks fall back to internal RAM when PSRAM has none, as above.
//!
//! **Which threads may**, each checked against three rules:
//!
//! - **It never runs while the cache is off.** The cache is off only inside a flash operation --
//!   an NVS read or write, which the Wi-Fi's settings make -- and before it turns the cache off,
//!   the task that makes one stops the scheduler on its own core and holds the other core in
//!   ESP-IDF's IPC task, which spins in internal RAM with its interrupts off until the cache is
//!   back: no other task runs on either core meanwhile, and a task the IPC task preempted saved
//!   its registers to its stack while the cache was still on. So a thread that never makes a flash
//!   operation itself, and only such a thread, never meets a cache-off window. ESP-IDF checks the
//!   rule on two cores: a flash operation from a task whose stack is in PSRAM stops the board at
//!   an assertion. wifi.rs's NVS reads and writes, the firmware's only flash operations after the
//!   boot's, each refuse with a warning on such a thread ([`stack_in_psram`]) first, so that a call
//!   added later is a refusal in place of a restart.
//! - **No DMA writes into what it owns**: no card read lands in PSRAM (the P4's erratum APM-560,
//!   above), so such a thread never reads the card, into its stack or into its heap blocks. A DMA
//!   may read from them: card writes come from PSRAM already, the recordings'.
//! - **It is off the real-time path**: a stack in PSRAM is reached through the cache, as flash's
//!   code is, and a miss costs more than in the L2 memory. The DShot line, the tower's bus, the
//!   load cell and the main loop keep internal stacks.
//!
//! The threads this firmware starts on PSRAM stacks, each saying why where it starts: the
//! display's (crate::display), the internal bus's and the ESC pad's (crate::sensors), the web
//! server's task and its pages and WebSocket sender (crate::web), the DNS responder (crate::dns)
//! and the telnet console's listener and readers (crate::telnet). Not the card's thread or the
//! download thread, which read the card; not the Wi-Fi's, which reads and writes NVS.

use core::alloc::{GlobalAlloc, Layout};
use core::ffi::{c_void, CStr};
use core::ptr;
use core::sync::atomic::{AtomicPtr, Ordering};
use std::alloc::System;
use std::thread::JoinHandle;

use esp_idf_svc::hal::cpu::Core;
use esp_idf_svc::hal::task::thread::{MallocCap, ThreadSpawnConfiguration};
use esp_idf_svc::sys;

use crate::drivers::dma_memory;
use crate::lines;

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

/// **Whether the calling task's blocks go to PSRAM now**: its stack is in PSRAM, or it is the
/// placing task. A register read, then one atomic load while none is placing; FreeRTOS's handle of
/// the running task only while one is.
fn placing_here() -> bool {
    // A guard clause: a thread on a PSRAM stack places every block of its own there (the module's
    // notes, "Threads on PSRAM stacks").
    if stack_in_psram() {
        return true;
    }
    let placing = PLACING.load(Ordering::Acquire);
    if placing.is_null() {
        return false;
    }
    current_task() == placing
}

/// **Whether the calling thread's stack is in PSRAM**: the stack pointer against PSRAM's window
/// (drivers/dma_memory.rs, `PSRAM`, which drivers/card.rs checks against ESP-IDF's own at compile
/// time). An interrupt's code runs on the interrupt stack, internal RAM, and answers `false`. Also
/// wifi.rs's refusal of NVS on such a thread (the module's notes). `#[inline(always)]` puts the one
/// instruction in each caller, the allocator's every call among them, with no call around it.
#[inline(always)]
pub(crate) fn stack_in_psram() -> bool {
    let stack: usize;
    // SAFETY: `asm!` runs the one RISC-V instruction written, `mv`, which copies the stack pointer
    // register `sp` into the register the compiler picks for `stack` (`out(reg)`). The options
    // promise what it does not do -- read or write memory (`nomem`), push to the stack (`nostack`),
    // change flags (`preserves_flags`; RISC-V has none) -- so the compiler keeps all else as it was.
    unsafe { core::arch::asm!("mv {}, sp", out(reg) stack, options(nomem, nostack, preserves_flags)) };
    dma_memory::PSRAM.holds(stack)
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

/// **Where a thread's stack lives** (the module's notes, "Threads on PSRAM stacks").
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stack {
    /// Internal RAM, pthread's default: a thread on the real-time path, or one that reads the
    /// card, or one that reaches NVS, whose flash operations turn the cache off.
    Internal,
    /// PSRAM, and every heap block the thread makes with it.
    Psram,
}

/// **pthread's default priority**, `CONFIG_PTHREAD_TASK_PRIO_DEFAULT`, 5: the one a thread started
/// with std's own `spawn` gets, kept for the threads that had it before their stacks moved.
pub const DEFAULT_PRIORITY: u8 = sys::CONFIG_PTHREAD_TASK_PRIO_DEFAULT as u8;

/// **The settings a thread is started with**: its FreeRTOS name, its stack's size and memory, its
/// priority, and its core (crate::cores). esp-idf-hal hands these to pthread through
/// `esp_pthread_set_cfg`, which keeps them for the calling thread's next `std::thread` spawn;
/// the caller sets them, spawns, and sets the defaults back
/// (`ThreadSpawnConfiguration::default().set()`), as every thread's start in this firmware does.
/// The fields not given here are pthread's defaults: today only whether the new thread's own
/// threads inherit these settings, which none does.
pub fn thread_configuration(name: &'static CStr, stack_bytes: usize, priority: u8, core: Core, stack: Stack) -> ThreadSpawnConfiguration {
    let defaults = ThreadSpawnConfiguration::default();
    let stack_alloc_caps = match stack {
        Stack::Internal => defaults.stack_alloc_caps,
        // `MallocCap` is one capability; `|` of two makes the set of them that the field holds
        // (the enumset crate's `EnumSet`, through esp-idf-hal): MALLOC_CAP_SPIRAM and
        // MALLOC_CAP_8BIT, PSRAM that takes byte writes, as a stack's does.
        Stack::Psram => MallocCap::Spiram | MallocCap::Cap8bit,
    };
    // `..defaults` fills every field not named from `defaults`, Rust's struct update syntax.
    // `Some(core)`: pinned to that core. `None` would be pthread's default core, which
    // sdkconfig.defaults makes core 0; every thread here names its own instead.
    ThreadSpawnConfiguration { name: Some(name), stack_size: stack_bytes, priority, pin_to_core: Some(core), stack_alloc_caps, ..defaults }
}

/// **Start a thread**: `name` as FreeRTOS and std's panic messages give it, `stack_bytes` of
/// stack in `stack`'s memory, at `priority`, pinned to `core` (crate::cores): the settings set,
/// the thread spawned, the defaults set back. Its handle, or why it did not start. `code` is the
/// caller's warning code (protocol.md, the `warning` line), for settings that could not be set
/// back.
///
/// `Body` is the thread's work, a closure called once (`FnOnce`), which may move to another thread
/// (`Send`) and borrows nothing that could end before it does (`'static`); `Answer` is what it
/// gives back, which the handle's `join` hands over.
pub fn spawn<Body, Answer>(
    code: &str,
    name: &'static CStr,
    stack_bytes: usize,
    priority: u8,
    core: Core,
    stack: Stack,
    body: Body,
) -> Result<JoinHandle<Answer>, String>
where
    Body: FnOnce() -> Answer + Send + 'static,
    Answer: Send + 'static,
{
    if let Err(error) = thread_configuration(name, stack_bytes, priority, core, stack).set() {
        return Err(format!("thread settings refused: {error}"));
    }
    // The stack's size given to std too: std passes its own to pthread, which would override the
    // settings'.
    let spawned = std::thread::Builder::new().name(name.to_string_lossy().into_owned()).stack_size(stack_bytes).spawn(body);
    // Back to the defaults for any thread spawned after this one. A thread that started is
    // answered as started even when this fails: its caller acts on that.
    if let Err(error) = ThreadSpawnConfiguration::default().set() {
        lines::warning(code, &format!("thread settings not restored after {}: {error}", name.to_string_lossy()));
    }
    match spawned {
        Ok(handle) => Ok(handle),
        Err(error) => Err(error.to_string()),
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
