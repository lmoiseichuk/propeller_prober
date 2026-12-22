//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **Folders and files made on the card with FatFs's scratch in PSRAM**: the C component
//! `components/fatfs_scratch`, which sends FatFs's own allocations to PSRAM while one task makes a
//! folder or writes a file, and this module, its Rust face: [`create_dir`] and [`create_dir_all`],
//! `std::fs`'s two with the place taken around them; [`writing`], for the work that makes, writes,
//! removes and renames a file; and [`counts`] for the `memory` command.
//!
//! **Why** (fatfs_scratch.c says it in full): FatFs clears a new folder's cluster from a buffer of
//! its own, 32 KB on this card's 64 KB clusters, which ESP-IDF takes with `malloc`, from the
//! internal RAM the Wi-Fi and every other task share, for the tens of milliseconds the zeros take
//! to write. Start makes the experiment's folder, its first save `audio/` and `vibration/`, a
//! `record`'s first `manual/`: each was 32 KB of internal RAM at once, at the moment Start's other
//! work, the main loop's and the card's, took its own. A file made or renamed in a folder whose
//! cluster is full takes the same, rarely: after some hundreds of files in one folder. In PSRAM
//! the buffer is only ever written to the card, as a recording is, and never read into: the
//! card's reads stay out of PSRAM (sdkconfig.defaults, `CONFIG_FATFS_ALLOC_PREFER_EXTRAM`).
//!
//! **Only around writes**: a folder's making, and a file's making, writing, removal and renaming,
//! in which FatFs allocates the clearing buffer and a long name's 512 bytes and nothing else
//! (fatfs_scratch.c, which names ESP-IDF's other allocations and why none of them is here). Never
//! around a read of the card: every other call into FatFs allocates as ESP-IDF does, the mount's
//! buffers, which card reads land in, among them. Rust's own allocations inside the work, a path's
//! `String` among them, are untouched: the place is FatFs's alone.

use std::fs;
use std::io;
use std::path::Path;

/// The component's counts: `fatfs_scratch_counts_t` in `fatfs_scratch.h`, field for field and in
/// the same order, which `#[repr(C)]` keeps.
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Counts {
    /// Allocations FatFs made in PSRAM while a folder was made or a file written, since boot.
    pub psram_blocks: u32,
    /// The largest of them, in bytes: 32,768 for a folder's cluster on this card.
    pub largest_bytes: u32,
    /// Allocations made then that PSRAM could not give, which went to internal RAM as before.
    pub internal_blocks: u32,
}

extern "C" {
    fn fatfs_scratch_begin() -> bool;
    fn fatfs_scratch_end();
    fn fatfs_scratch_counts(out: *mut Counts);
}

/// **What gives the place back**: a value whose `Drop` ends the placing when its own call took
/// it. Rust runs `Drop` when the value goes out of scope, on every path out of the function that
/// holds it, an early return or a panic's unwinding included.
struct Placed {
    taken: bool,
}

impl Drop for Placed {
    fn drop(&mut self) {
        if self.taken {
            // SAFETY: a plain C call; the component gives the place back only to the task that
            // holds it, this one.
            unsafe { fatfs_scratch_end() }
        }
    }
}

/// **`work` run with FatFs's allocations of this task in PSRAM**: for work that makes folders and
/// makes, writes, removes or renames files on the card, and never for work that reads it or
/// mounts it, whose blocks card reads land in (the module's notes). A second task asking while one
/// holds the place runs its work as ESP-IDF would, its FatFs blocks in internal RAM: it never
/// takes the place from the first. A call nested inside `work`, on the same task, changes nothing:
/// the outer call gives the place back. Only the card's thread calls it.
pub fn writing<T>(work: impl FnOnce() -> T) -> T {
    // SAFETY: a plain C call that takes the place for the calling task, or says it could not.
    let taken = unsafe { fatfs_scratch_begin() };
    let _placed = Placed { taken };
    work()
}

/// **A folder made**, as `std::fs::create_dir` makes it, its cluster cleared from PSRAM. `impl
/// AsRef<Path>` takes what std's takes, a `&str`, a `String` or a `&Path`.
pub fn create_dir(path: impl AsRef<Path>) -> io::Result<()> {
    writing(|| fs::create_dir(path))
}

/// **A folder made with every folder above it that is missing**, as `std::fs::create_dir_all`
/// makes them: nothing at all, and nothing allocated for a cluster, when it is there already.
pub fn create_dir_all(path: impl AsRef<Path>) -> io::Result<()> {
    writing(|| fs::create_dir_all(path))
}

/// **The counts since boot**, for the `memory` command.
pub fn counts() -> Counts {
    let mut counts = Counts::default();
    // SAFETY: the component writes the structure, a local that outlives the call.
    unsafe { fatfs_scratch_counts(&mut counts) };
    counts
}
