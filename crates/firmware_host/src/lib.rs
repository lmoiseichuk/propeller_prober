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
//! tests/aht20.rs the AHT20's frame, its self-test's verdict and the CRC-8 it shares with the
//! SHT45, drivers/aht20_frame.rs and drivers/crc8.rs; tests/bmp280_search.rs
//! drivers/bmp280_search.rs's, which of its two addresses the BMP280 answers at;
//! tests/microphone_verdict.rs drivers/microphone_verdict.rs's, what a second of a microphone's
//! samples says about it, against the board's own recordings too; tests/dshot_reply.rs
//! drivers/dshot_reply.rs's, the ESC's answer to a DShot frame as AM32 sends it, a speed or none;
//! tests/esc_telemetry.rs drivers/esc_telemetry_packet.rs's, the ESC's telemetry packet as AM32
//! builds it, its CRC and the finding of its start; tests/channels.rs channels.rs's, the
//! firmware's channels between threads, std's interface on a lock and a condition variable;
//! tests/dma_memory.rs drivers/dma_memory.rs's, where on the P4 the card's DMA may take a buffer
//! as it is and where ESP-IDF's cache sync refuses one, against the heap's regions of the board's
//! own boot;
//! tests/health_reading.rs health_reading.rs's, the board's health: the core's load from two
//! readings of FreeRTOS's idle counter across its wrap, bytes as KB, the chip's temperature kept
//! or not.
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
//! `crate::drivers::card` is the one stand-in, [`drivers::card`], a folder for the card. Whatever
//! else it and parameters.rs use comes from crates/experiment, as it does in the firmware.
//! report.rs uses config.rs's bounded read and the same card; captive.rs, boot_button.rs,
//! channels.rs, health_reading.rs, bmp280_search.rs, microphone_verdict.rs, dshot_reply.rs,
//! esc_telemetry_packet.rs and dma_memory.rs use nothing but the standard library; aht20_frame.rs
//! uses crc8.rs, both drivers' files, compiled at this crate's root.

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

// Seven of the drivers' files, at the crate's root: a `#[path]` inside an inline module is read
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
        use std::cell::RefCell;
        use std::fs;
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
    }
}
