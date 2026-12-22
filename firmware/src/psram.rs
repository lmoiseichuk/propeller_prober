//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **One block of PSRAM** (doc/protocol.md, "Audio": a 30 s recording, its vibration and
//! telemetry's 256 KB need 13.7 MB of it): each microphone's recording buffer
//! ([`crate::drivers::microphone`]), the vibration sensor's ([`crate::tower`]) and the journal's
//! telemetry rows ([`crate::journal`]), each allocated once and then moved between the threads
//! that fill it and the card's thread that writes it.
//!
//! **Why not a `Vec`**: std's allocator, `malloc`, never reaches PSRAM in this build
//! (sdkconfig.defaults, `CONFIG_SPIRAM_USE_CAPS_ALLOC`, so that no other buffer moves there): only
//! ESP-IDF's `heap_caps_aligned_calloc` asked for `MALLOC_CAP_SPIRAM` does -- and the firmware's
//! own allocator for the work of one task at a time inside `placement::in_psram`, on the card's
//! thread the report's and an experiment's README.txt and config.json texts (crate::folder_texts),
//! and a pack's on the download thread, never at once (crate::placement). No DMA reads into those
//! blocks; the two texts, like the recordings, are written to the card from them, and never read
//! into. So a block is a raw pointer and a length, as ESP-IDF gives them, aligned to the cache
//! line for the card's DMA, and its methods hand out ordinary slices over it: the rest of the code
//! never sees the pointer.
//!
//! **A block moves, it is never shared**: whoever owns the value is the only one that can reach
//! its bytes, and sending it to another thread moves that ownership with it. Rust's ownership is
//! the lock, so no `Mutex` is needed around the bytes.

use core::ffi::c_void;
use core::ptr::NonNull;

use esp_idf_svc::sys;

/// **A block of PSRAM**, zeroed when it is made, freed when the value is dropped.
pub struct Block {
    start: NonNull<u8>,
    length: usize,
}

// SAFETY: the block is plain bytes that only its owner can reach (the methods take `&self` or
// `&mut self`); moving the value to another thread moves that ownership with it, which is what
// `Send` promises.
unsafe impl Send for Block {}

impl Block {
    /// **`length` bytes of PSRAM, zeroed**, aligned to the 64-byte cache line (the card's DMA
    /// likes whole lines); `None` without PSRAM (`CONFIG_SPIRAM` off) or without that much free.
    pub fn allocate(length: usize) -> Option<Block> {
        // SAFETY: a plain allocation; its result is checked below. Zeroed, because a slice over
        // memory never written is not allowed in Rust.
        let pointer = unsafe { sys::heap_caps_aligned_calloc(64, 1, length, sys::MALLOC_CAP_SPIRAM | sys::MALLOC_CAP_8BIT) };
        // `NonNull::new` is `None` for a null pointer: the allocation failed.
        let start = NonNull::new(pointer as *mut u8)?;
        Some(Block { start, length })
    }

    /// The bytes, to read.
    pub fn bytes(&self) -> &[u8] {
        // SAFETY: `start` points at `length` zeroed-then-written bytes this value owns; the
        // slice borrows `self`, so it cannot outlive them.
        unsafe { core::slice::from_raw_parts(self.start.as_ptr(), self.length) }
    }

    /// The bytes, to write.
    pub fn bytes_mut(&mut self) -> &mut [u8] {
        // SAFETY: as in `bytes`, and `&mut self` makes this the only borrow.
        unsafe { core::slice::from_raw_parts_mut(self.start.as_ptr(), self.length) }
    }
}

impl Drop for Block {
    fn drop(&mut self) {
        // SAFETY: the pointer came from heap_caps_aligned_calloc, and this is its only owner;
        // `heap_caps_free` frees aligned blocks too.
        unsafe { sys::heap_caps_free(self.start.as_ptr() as *mut c_void) }
    }
}
