//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's modules that need no ESP-IDF, built and tested on the host.** The firmware
//! builds for the ESP32-P4 alone, and its `#[cfg(test)]` modules have nothing to run them there,
//! so a rule in one of its files that touches no peripheral and no ESP-IDF would go untested --
//! config.json's, in config.rs, among them: what an experiment's config.json records of the
//! members the board reads itself, and `config set`'s writer. This crate compiles such files
//! from firmware/src on the desktop, and its tests run their rules there: tests/config.rs
//! config.rs's, with parameters.rs, which config.rs uses; tests/captive.rs captive.rs's, the
//! captive portal's DNS answer and its redirect; tests/boot_button.rs boot_button.rs's, the BOOT
//! button's 5 s hold; tests/report.rs report.rs's, the board's results.json written on the card;
//! tests/aht20.rs the AHT20's frame, its self-test's verdict, the CRC-8 it shares with the
//! SHT45 and how often it may measure, drivers/aht20_frame.rs and drivers/crc8.rs;
//! tests/bmp280_search.rs drivers/bmp280_search.rs's, which of its two addresses the BMP280
//! answers at;
//! tests/microphone_verdict.rs drivers/microphone_verdict.rs's, what a second of a microphone's
//! samples says about it, against the board's own recordings too; tests/dshot_reply.rs
//! drivers/dshot_reply.rs's, the ESC's answer to a DShot frame as AM32 sends it, a speed or none;
//! tests/esc_telemetry.rs drivers/esc_telemetry_packet.rs's, the ESC's telemetry packet as AM32
//! builds it, its CRC and the finding of its start; tests/qmi8658_health.rs
//! drivers/qmi8658_health.rs's, the vibration sensor's self-test from what the tower's thread saw
//! of its stream; tests/channels.rs channels.rs's, the
//! firmware's channels between threads, std's interface on a lock and a condition variable, both
//! ends on threads of their own as on the board's two cores, and run again under Miri for the
//! memory orderings a desktop cannot show, `cargo +nightly miri test --test channels`;
//! tests/dma_memory.rs
//! drivers/dma_memory.rs's, where on the P4 the card's DMA may take a buffer as it is and where
//! ESP-IDF's cache sync refuses one, against the heap's regions of the board's
//! own boot, and the search for a buffer for the card, `card test`'s and a download's, its length
//! halved down to the least, run against a heap of the test's own that counts the asks, a short
//! download chunk's ask for a longer one, and the words of the `busy` that ends the search;
//! tests/health_reading.rs health_reading.rs's, the board's health: a core's load from two
//! readings of its FreeRTOS idle counter across its wrap, the busier core's, bytes as KB, the
//! chip's temperature kept or not; tests/memory_reading.rs memory_reading.rs's, the `memory`
//! command's sums of the heap's regions by capability, as ESP-IDF sums them, its walks' times and
//! its lines, and `memory command=tasks`'s lines; tests/pinmap.rs pinmap.rs's, every GPIO the
//! firmware uses, held to doc/pinmap.md's table "The P4's pins" both ways, every constant in its
//! list once, and the build's check that no two pins share a GPIO run on lists made to break it;
//! tests/start_memory.rs, with an allocator that counts PSRAM's blocks and internal RAM's apart,
//! what an experiment's Start makes in memory and where: README.txt and config.json's text
//! through folder_texts.rs, in PSRAM, and the CSV headers, the device's part and the run's step
//! machine, in internal RAM; tests/sensor_lines.rs sensor_lines.rs's, the `sensor` command's
//! arguments read and refused, its parts, and its lines as a client gets them; tests/readings.rs
//! readings.rs's, each room sensor's reading made the room's with its own offset, worked again
//! when an offset changes and gone with its part, and the room's temperature the SHT45's, else the
//! BMP280's.
//! examples/report.rs
//! runs report.rs on a card's folder, for tools/test_results.py. Nothing here goes into the board's
//! image.
//!
//! ## `#[path]`: the firmware's own files, not copies
//!
//! `mod config;` makes rustc read src/config.rs; `#[path = "..."]` names another file instead,
//! relative to the folder of the file that declares the module, here src/. So `crate::config` in
//! this crate *is* firmware/src/config.rs, compiled a second time, for the host: no copy that
//! could drift from it, and a change there is tested here at the next `cargo test`. The paths are
//! relative, so they hold in any clone of the repository.
//!
//! config.rs's own `use crate::...` lines then find what they need in this crate:
//! `crate::parameters` is firmware/src/parameters.rs, included the same way, and
//! `crate::drivers::card` is a stand-in, [`drivers::card`], a folder for the card. Whatever
//! else it and parameters.rs use comes from crates/experiment, as it does in the firmware.
//! report.rs uses config.rs's bound and the same card, its files through the card's
//! `CardFile`, which counts where each read and write lands, and `crate::placement`, the other
//! stand-in, [`placement`], which only marks the work that the board's allocator puts in PSRAM
//! and makes the report's DMA buffers as plain `Vec`s, noted by their addresses; folder_texts.rs
//! uses config.rs, parameters.rs and the same stand-in;
//! captive.rs, boot_button.rs, channels.rs, health_reading.rs, sensor_lines.rs,
//! bmp280_search.rs, microphone_verdict.rs, dshot_reply.rs, esc_telemetry_packet.rs,
//! dma_memory.rs and memory_reading.rs use nothing but the standard library; so does pinmap.rs,
//! whose parts that need esp-idf-hal or ESP-IDF's settings are compiled for the board alone
//! (`#[cfg(target_os = "espidf")]`, which the desktop's target is not); readings.rs uses
//! the standard library and crates/experiment's air.rs and supply.rs; aht20_frame.rs uses
//! crc8.rs, both drivers' files, compiled at this crate's root; qmi8658_health.rs uses
//! sensor_lines.rs's `whole_or_dash`.

// **The firmware's style, which Clippy would fold**: its files spell out an `Option`'s and a
// `Result`'s outcomes in a `match`, each with its own arm, rather than in `map`, `ok()` or `?`, as
// crates/experiment does (its src/lib.rs says why), and `Parameters::new` and `Hold::new` build
// their values with no `Default` beside them, which nothing asks for. Here, where Clippy lints the
// firmware's files, the lints that push the other way are allowed for the whole crate: the
// experiment crate's list, and `new_without_default`.
#![allow(
    clippy::manual_unwrap_or,
    clippy::manual_unwrap_or_default,
    clippy::manual_map,
    clippy::manual_ok_err,
    clippy::question_mark,
    clippy::match_like_matches_macro,
    clippy::manual_find,
    clippy::new_without_default
)]

// `#[rustfmt::skip]` keeps `cargo fmt` here out of the firmware's files: rustfmt follows a
// `#[path]` into the file it names, and these keep the firmware's own formatting, which is not
// this crate's.
#[rustfmt::skip]
#[path = "../../../firmware/src/parameters.rs"]
pub mod parameters;

#[rustfmt::skip]
#[path = "../../../firmware/src/config.rs"]
pub mod config;

#[rustfmt::skip]
#[path = "../../../firmware/src/captive.rs"]
pub mod captive;

#[rustfmt::skip]
#[path = "../../../firmware/src/boot_button.rs"]
pub mod boot_button;

#[rustfmt::skip]
#[path = "../../../firmware/src/report.rs"]
pub mod report;

#[rustfmt::skip]
#[path = "../../../firmware/src/channels.rs"]
pub mod channels;

#[rustfmt::skip]
#[path = "../../../firmware/src/health_reading.rs"]
pub mod health_reading;

#[rustfmt::skip]
#[path = "../../../firmware/src/memory_reading.rs"]
pub mod memory_reading;

#[rustfmt::skip]
#[path = "../../../firmware/src/folder_texts.rs"]
pub mod folder_texts;

#[rustfmt::skip]
#[path = "../../../firmware/src/sensor_lines.rs"]
pub mod sensor_lines;

#[rustfmt::skip]
#[path = "../../../firmware/src/readings.rs"]
pub mod readings;

#[rustfmt::skip]
#[path = "../../../firmware/src/pinmap.rs"]
pub mod pinmap;

// Eight of the drivers' files, at the crate's root: a `#[path]` inside an inline module is read
// from a folder named after it, src/drivers/, which does not exist here. aht20_frame.rs's
// `super::crc8` is then this crate's `crc8`, as it is the firmware's `drivers::crc8` there.
#[rustfmt::skip]
#[path = "../../../firmware/src/drivers/crc8.rs"]
pub mod crc8;

#[rustfmt::skip]
#[path = "../../../firmware/src/drivers/aht20_frame.rs"]
pub mod aht20_frame;

#[rustfmt::skip]
#[path = "../../../firmware/src/drivers/bmp280_search.rs"]
pub mod bmp280_search;

#[rustfmt::skip]
#[path = "../../../firmware/src/drivers/microphone_verdict.rs"]
pub mod microphone_verdict;

#[rustfmt::skip]
#[path = "../../../firmware/src/drivers/dshot_reply.rs"]
pub mod dshot_reply;

#[rustfmt::skip]
#[path = "../../../firmware/src/drivers/esc_telemetry_packet.rs"]
pub mod esc_telemetry_packet;

#[rustfmt::skip]
#[path = "../../../firmware/src/drivers/dma_memory.rs"]
pub mod dma_memory;

#[rustfmt::skip]
#[path = "../../../firmware/src/drivers/qmi8658_health.rs"]
pub mod qmi8658_health;

/// **The firmware's drivers, as far as config.rs and report.rs reach into them**: the card's paths,
/// and the bytes of a folder of it.
pub mod drivers {
    /// **The card, stood in for by a folder**: where the firmware's card.rs answers a file's path
    /// on the microSD card, mounted at `/card`, [`path`](card::path) answers it in a folder of the
    /// test's own under the system's temporary folder, which
    /// [`TestCard::new`](card::TestCard::new) makes. A test that reads or writes the card holds a
    /// `TestCard` while it runs. An example works on a folder of the caller's instead, which
    /// [`use_folder`](card::use_folder) makes the card and keeps.
    pub mod card {
        use std::cell::{Cell, RefCell};
        use std::fs;
        use std::io::{self, Read, Seek, SeekFrom, Write};
        use std::path::{Path, PathBuf};
        use std::sync::atomic::{AtomicUsize, Ordering};

        // `thread_local!` gives each thread its own `FOLDER`. The test harness runs each test on
        // a thread of its own, so each test's card is its own while tests run side by side, and
        // config.rs, which calls `path` on the test's thread, never sees another's. `RefCell`
        // lets the one thread change the value through a shared reference, its borrows checked
        // as it runs; `const { ... }` builds the first value at compile time.
        thread_local! {
            static FOLDER: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
        }

        /// How many cards this run has made: each folder's name carries the next, so that no two
        /// tests share one, whatever names they give.
        static MADE: AtomicUsize = AtomicUsize::new(0);

        /// **A card of the test's own**: an empty folder, the card of every path this thread asks
        /// for while it is held, removed when it is dropped -- at the test's end, a failing one's
        /// too, as a panic unwinds through it -- unless [`use_folder`] made it of a folder that
        /// is the caller's, which stays.
        pub struct TestCard {
            folder: PathBuf,
            /// The folder stays when the card is let go: it was the caller's before.
            kept: bool,
        }

        impl TestCard {
            /// An empty folder under the system's temporary folder, named after this run, the
            /// card's number and the test, made this thread's card.
            pub fn new(test: &str) -> TestCard {
                // `fetch_add` answers the count before its addition, in one step no other thread
                // can split.
                let number = MADE.fetch_add(1, Ordering::Relaxed);
                let name = format!("firmware_host_{}_{number}_{test}", std::process::id());
                let folder = std::env::temp_dir().join(name);
                // A folder left by an earlier run of the same process number goes first; none
                // there is no error, so the answer is let go.
                let _ = fs::remove_dir_all(&folder);
                if let Err(error) = fs::create_dir_all(&folder) {
                    panic!("{} not made: {error}", folder.display());
                }
                FOLDER.with(|current| *current.borrow_mut() = Some(folder.clone()));
                TestCard {
                    folder,
                    kept: false,
                }
            }

            /// A file's path on this card, for a test to put a file there or read one back.
            pub fn file(&self, relative: &str) -> PathBuf {
                self.folder.join(relative)
            }
        }

        /// **A folder of the caller's own as this thread's card**, as it is, kept when the card
        /// is dropped: examples/report.rs writes a report into a card that tools/test_results.py
        /// made, `experiments/` in it, and the script reads it back.
        pub fn use_folder(folder: &Path) -> TestCard {
            FOLDER.with(|current| *current.borrow_mut() = Some(folder.to_path_buf()));
            TestCard {
                folder: folder.to_path_buf(),
                kept: true,
            }
        }

        // `Drop` runs when the value goes out of scope, a panic's unwinding included: the card
        // is let go and its folder removed, whatever the test ended with, but for a folder that
        // was the caller's.
        impl Drop for TestCard {
            fn drop(&mut self) {
                FOLDER.with(|current| *current.borrow_mut() = None);
                if !self.kept {
                    let _ = fs::remove_dir_all(&self.folder);
                }
            }
        }

        /// **A file's path on the card**, as the firmware's `card::path` answers
        /// `/card/<relative>`: here in the folder of the [`TestCard`] this thread holds. A path
        /// asked for with none held is a test's mistake, and panics, rather than reach a folder
        /// some other test may be writing.
        pub fn path(relative: &str) -> String {
            // `borrow` answers a guard that reads the `Option` inside the `RefCell`; `&*` makes
            // it a plain reference to it, for `match` to look into.
            FOLDER.with(|current| match &*current.borrow() {
                Some(folder) => format!("{}/{relative}", folder.display()),
                None => panic!("no TestCard held: card::path({relative}) has no card to answer on"),
            })
        }

        /// **The bytes of every file under a folder of the card**, `relative` to its root, those
        /// `counted` takes, as the firmware's `card::folder_bytes` counts them through FatFs's
        /// own listing: here the experiment crate's count of a folder on the desktop,
        /// `results::folder_bytes`, by the same rule of what counts, on this thread's card.
        pub fn folder_bytes(relative: &str, counted: fn(&str) -> bool) -> Result<u64, String> {
            experiment::results::folder_bytes(Path::new(&path(relative)), counted)
        }

        /// **A file of the card**, as report.rs opens one: std's `File` on the board
        /// (drivers/card.rs, `CardFile`); here std's `File` inside, and every read and write
        /// counted by where its bytes lie ([`take_transfers`]), so that a test can hold the report
        /// to its rule that the card is read into and written from its DMA buffers alone, never
        /// from memory the board would have put in PSRAM (report.rs, the module's notes,
        /// "Memory").
        pub struct CardFile {
            file: fs::File,
        }

        impl CardFile {
            /// A file of the card opened to read, as `File::open`.
            pub fn open<P: AsRef<Path>>(path: P) -> io::Result<CardFile> {
                match fs::File::open(path) {
                    Ok(file) => Ok(CardFile { file }),
                    Err(error) => Err(error),
                }
            }

            /// A file of the card made, or emptied, to write, as `File::create`.
            pub fn create<P: AsRef<Path>>(path: P) -> io::Result<CardFile> {
                match fs::File::create(path) {
                    Ok(file) => Ok(CardFile { file }),
                    Err(error) => Err(error),
                }
            }

            /// Its bytes on the disk, as `File::sync_all`.
            pub fn sync_all(&self) -> io::Result<()> {
                self.file.sync_all()
            }
        }

        /// **A read, counted** by where the bytes are read into.
        impl Read for CardFile {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                counted(buffer.as_ptr() as usize, buffer.len());
                self.file.read(buffer)
            }
        }

        /// **A write, counted** by where the bytes are written from.
        impl Write for CardFile {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                counted(bytes.as_ptr() as usize, bytes.len());
                self.file.write(bytes)
            }

            fn flush(&mut self) -> io::Result<()> {
                self.file.flush()
            }
        }

        impl Seek for CardFile {
            fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
                self.file.seek(to)
            }
        }

        /// **The reads and writes of the card on this thread** since the last
        /// [`take_transfers`]: how many lay inside a DMA buffer the thread holds
        /// (`placement::DmaBlock`), and how many did not.
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub struct Transfers {
            pub inside: usize,
            pub outside: usize,
        }

        // Each thread its own count, as each test's card is its own. A `Cell` of a `Copy` value,
        // so that counting allocates nothing for tests/report_memory.rs's allocator to count.
        thread_local! {
            static TRANSFERS: Cell<Transfers> = const {
                Cell::new(Transfers {
                    inside: 0,
                    outside: 0,
                })
            };
        }

        /// One read or write of `length` bytes at `start` counted; none of no bytes.
        fn counted(start: usize, length: usize) {
            if length == 0 {
                return;
            }
            let inside = crate::placement::inside_a_dma_block(start, length);
            TRANSFERS.with(|transfers| {
                let mut now = transfers.get();
                match inside {
                    true => now.inside += 1,
                    false => now.outside += 1,
                }
                transfers.set(now);
            });
        }

        /// **The reads and writes counted on this thread**, the count begun again.
        pub fn take_transfers() -> Transfers {
            TRANSFERS.with(|transfers| transfers.replace(Transfers::default()))
        }
    }
}

/// **The firmware's placement.rs, as report.rs reaches into it**: on the board, the work inside
/// [`in_psram`](placement::in_psram) has its heap blocks in PSRAM, through the firmware's global
/// allocator. The desktop has no PSRAM and keeps its own allocator: here the work runs as it is,
/// and the thread is only marked as placing while it runs, so that a test's allocator, which asks
/// [`placing`](placement::placing), can count apart what the board would put in PSRAM and what it
/// keeps in internal RAM (tests/report_memory.rs).
pub mod placement {
    use std::cell::Cell;

    /// The most DMA blocks one thread holds at once: the report's three, and one to spare.
    const MOST_BLOCKS: usize = 4;

    // Each thread its own mark, as the board places one task's blocks alone; its own DMA blocks,
    // each by its first address and its length, (0, 0) an empty place; and how many more DMA blocks
    // the heap gives it, `None` for as many as are asked. `const { ... }` builds the first value at
    // compile time, so that reading it from inside an allocator allocates nothing; the blocks are a
    // fixed array, so that noting one allocates nothing either, for tests/report_memory.rs's
    // allocator to count.
    thread_local! {
        static PLACING: Cell<bool> = const { Cell::new(false) };
        static BLOCKS: Cell<[(usize, usize); MOST_BLOCKS]> = const { Cell::new([(0, 0); MOST_BLOCKS]) };
        static BLOCKS_LEFT: Cell<Option<usize>> = const { Cell::new(None) };
    }

    /// **The report's buffer**, internal RAM that the DMA reaches on the board (the firmware's
    /// placement.rs, `DmaBlock`); here a `Vec`, made outside the placing, so that
    /// tests/report_memory.rs's allocator counts it as internal RAM, and noted by its addresses,
    /// so that the card's stand-in can tell a read into it from any other
    /// (`drivers::card::take_transfers`).
    pub struct DmaBlock {
        bytes: Vec<u8>,
    }

    impl DmaBlock {
        /// `length` zeroed bytes, or `None` once the heap has given the blocks a test allowed
        /// ([`dma_blocks_left`]), as the board's heap with no piece left.
        pub fn allocate(length: usize) -> Option<DmaBlock> {
            let given = BLOCKS_LEFT.with(|left| match left.get() {
                None => true,
                Some(0) => false,
                Some(count) => {
                    left.set(Some(count - 1));
                    true
                }
            });
            if !given {
                return None;
            }
            let block = DmaBlock {
                bytes: vec![0; length],
            };
            let start = block.bytes.as_ptr() as usize;
            BLOCKS.with(|blocks| {
                let mut now = blocks.get();
                // The first empty place takes it.
                for place in now.iter_mut() {
                    if place.1 == 0 {
                        *place = (start, length);
                        blocks.set(now);
                        return;
                    }
                }
                panic!("more than {MOST_BLOCKS} DMA blocks held at once");
            });
            Some(block)
        }

        /// The bytes, to read the card into and write it from.
        pub fn bytes_mut(&mut self) -> &mut [u8] {
            &mut self.bytes
        }
    }

    /// The block's place given up as it goes.
    impl Drop for DmaBlock {
        fn drop(&mut self) {
            let start = self.bytes.as_ptr() as usize;
            // `try_with`: a block dropped as its thread ends finds the storage gone, and has no
            // place left to give up.
            let _ = BLOCKS.try_with(|blocks| {
                let mut now = blocks.get();
                for place in now.iter_mut() {
                    if place.0 == start && place.1 > 0 {
                        *place = (0, 0);
                    }
                }
                blocks.set(now);
            });
        }
    }

    /// **Whether `length` bytes at `start` lie inside one DMA block this thread holds.**
    pub fn inside_a_dma_block(start: usize, length: usize) -> bool {
        let blocks = BLOCKS.with(|blocks| blocks.get());
        for (first, held) in blocks {
            if held > 0 && start >= first && start + length <= first + held {
                return true;
            }
        }
        false
    }

    /// **How many more DMA blocks this thread's heap gives**: `Some(2)`, and the third
    /// [`DmaBlock::allocate`] answers `None`, as the board's heap does with no piece left; `None`,
    /// as many as are asked, as at a test's start.
    pub fn dma_blocks_left(count: Option<usize>) {
        BLOCKS_LEFT.with(|left| left.set(count));
    }

    /// **`work` run with this thread marked as placing**, the mark as it was again after: as the
    /// firmware's `in_psram`, a call inside `work` changes nothing.
    pub fn in_psram<T>(work: impl FnOnce() -> T) -> T {
        // `replace` sets the new value and answers the old one.
        let before = PLACING.with(|placing| placing.replace(true));
        let answer = work();
        PLACING.with(|placing| placing.set(before));
        answer
    }

    /// **Whether this thread's blocks would go to PSRAM on the board now**: inside
    /// [`in_psram`]. False once the thread's own storage has gone, as its last frees run.
    pub fn placing() -> bool {
        // `try_with` answers an error, rather than panic, for a thread whose storage is gone.
        match PLACING.try_with(|placing| placing.get()) {
            Ok(placing) => placing,
            Err(_) => false,
        }
    }
}
