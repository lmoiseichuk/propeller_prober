//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The microSD card in the FireBeetle's own slot: one FAT32 volume, mounted at
//! [`MOUNT_POINT`], which holds every file of doc/protocol.md, "Data files",
//! prepared as doc/bringup.md, "Before the first run", says.
//!
//! ## The wiring (DFRobot's schematic, sheets 1 and 4)
//!
//! The slot is the P4's SDMMC slot 0 on its own IO-MUX pins, four data lines
//! wide: CLK on GPIO43, CMD on GPIO44, D0 to D3 on GPIO39 to GPIO42. Two things
//! about it are not in ESP-IDF's example, and they decide the code below:
//!
//! - **GPIO45, slot 0's fifth data pin, is the card's power switch here**: the
//!   gate of a P-channel MOSFET (Q1, an AO3401) between the board's 3.3 V and
//!   the card, with 51 kΩ (R4) to ground. The card has power while GPIO45 is
//!   low or not driven, and none while it is driven high. So the slot is set
//!   exactly 4 bits wide: a width of 0 means "the slot's widest", 8 on slot 0,
//!   and would turn GPIO45 into a data line.
//! - **GPIO39 to GPIO48 take their supply from the P4's own LDO channel 4
//!   (VO4)**, and so do the 51 kΩ pull-ups on CMD and D0 to D3. Nothing in
//!   ESP-IDF turns VO4 on by itself: [`Card::new`] takes the channel at 3.3 V
//!   and keeps it for as long as the card is in use.
//!
//! There is no card-detect line and no write-protect line: a missing card is a
//! card that does not answer. Slot 1 belongs to the C6, the Wi-Fi co-processor,
//! on SDIO at GPIO14 to GPIO19.
//!
//! ## Why ESP-IDF's own calls, and not the safe wrappers
//!
//! esp-idf-hal 0.47's SD drivers leave the slot's power out, and dropping one
//! shuts the whole SDMMC host down, slot 1 and the C6's link with it;
//! esp-idf-svc 0.53 mounts FAT lazily and ignores the answer. So the host and
//! the slot are described here field by field, as ESP-IDF's C macros would,
//! and mounted with ESP-IDF's `esp_vfs_fat_sdmmc_mount`, which shuts down only
//! its own slot when it fails or unmounts. esp-idf-hal's [`LdoChannel`] is safe
//! and right for VO4, and is used. Once mounted, every file is plain `std::fs`
//! under [`MOUNT_POINT`]: ESP-IDF's VFS hands those paths to FatFs.
//!
//! ## The shared host
//!
//! **The card and the C6 share the P4's one SDMMC host**: slot 0 is the
//! card's, slot 1 the C6's, through esp_hosted (crate::wifi). ESP-IDF counts
//! the slots in use and stops the host when the count falls to zero, so each
//! side must give back only a slot it took:
//!
//! - esp_hosted starts the host and slot 1 before `main`, from a C
//!   constructor, and never stops them while the firmware runs;
//! - the mount starts the host again, which ESP-IDF skips, and then slot 0;
//!   its unmount, and its cleanup after a failed mount, stop slot 0 alone
//!   (`deinit_p`, the slot's own deinit);
//! - **but a failed mount's cleanup stops slot 0 even when slot 0 never
//!   started**, which takes the C6's count away and stops the host under
//!   it: the next SDIO error then restarts the board. So the deinit here is
//!   [`card_deinit_slot`], which stops slot 0 only once a command has gone
//!   to the card since it started ([`card_do_transaction`] notes that), the
//!   proof that the start completed and counted.
//!
//! **Starting a slot rewrites the clock divider the two slots share**,
//! outside the driver's lock: the C6's start is therefore a job on this
//! thread (crate::wifi), and `card mount` while the Wi-Fi runs is refused
//! while the ESC is armed (console.rs).
//!
//! ## One thread owns the card
//!
//! [`spawn`] starts it: it powers the slot, mounts the card, then runs each
//! [`Job`] it is sent, one at a time, and publishes a [`Status`] after each.
//! The main loop never waits on the card: a mount can take seconds, the first
//! reading of the free space scans the whole FAT, a card may stay busy for
//! 250 ms (protocol.md, "Audio"), and `card test` takes most of a minute. The
//! main loop reads [`status`] instead, a copy of what the thread last
//! published, and [`changes`] tells it when there is a new one.

use core::ffi::{c_void, CStr};
use std::ffi::CString;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use esp_idf_svc::hal::ldo::{Adjustable, LdoChannel, LdoChannelConfig, LDO4};
use esp_idf_svc::sys::{self, EspError};

use crate::channels::{self, Sender};

// --- what the build must have --------------------------------------------------

// Two settings in sdkconfig.defaults that this file cannot work without. They
// are checked here, when the firmware is compiled, because esp-idf-sys keeps
// the sdkconfig it generated until its build directory is removed: a setting
// that silently did not take would otherwise show only on the board.
//
// `const _: () = assert!(...)` is a check the compiler runs: the `const` has no
// name and no use, and building it fails, with the message, when the condition
// is false. `sys::FF_USE_LFN` and `sys::FF_FS_NOFSINFO` are FatFs's own
// settings (ffconf.h), which bindgen turned into Rust constants.

// Long file names: protocol.md's names (config.json, telemetry.csv, the
// experiments' folders) are not 8.3, and FatFs refuses them without this.
const _: () = assert!(
    sys::FF_USE_LFN != 0,
    "FatFs has no long file names: put CONFIG_FATFS_LFN_HEAP=y in sdkconfig.defaults, then remove \
     target/riscv32imafc-esp-espidf/release/build/esp-idf-sys so that the sdkconfig is made again"
);

// FF_FS_NOFSINFO's bit 0 (bringup.md): the free space comes from one scan of
// the FAT per mount, never from the FSInfo sector, which a power cut can leave
// stale.
const _: () = assert!(
    sys::FF_FS_NOFSINFO & 1 == 1,
    "FatFs trusts the FSInfo sector's free count: put CONFIG_FATFS_DONT_TRUST_FREE_CLUSTER_CNT=1 in \
     sdkconfig.defaults, then remove target/riscv32imafc-esp-espidf/release/build/esp-idf-sys"
);

// --- the slot ------------------------------------------------------------------

/// Where the card's volume appears: every path on the card starts here.
pub const MOUNT_POINT: &str = "/card";

/// The same, as the C string ESP-IDF's calls take. `c"..."` is a literal of
/// type `&CStr`: the text with its terminating zero byte.
const MOUNT_POINT_C: &CStr = c"/card";

/// **FatFs's drive for the mounted card**, its number in FatFs's own paths
/// (`0:/experiments`), for the listings that go round ESP-IDF's VFS
/// ([`folder_bytes`]); [`NO_DRIVE`] while nothing is mounted. Set and cleared
/// by the mount and the unmount on the card's thread and read there: an atomic
/// only so that a `static` may change, as Rust allows no plain mutable one.
static DRIVE: AtomicU8 = AtomicU8::new(NO_DRIVE);

/// No drive: FatFs's own answer for a card it does not know, 0xFF.
const NO_DRIVE: u8 = u8::MAX;

/// SDMMC slot 0, the one with the card's IO-MUX pins.
const SLOT: i32 = sys::SDMMC_HOST_SLOT_0 as i32;

/// Slot 0's own pins (ESP-IDF's soc/esp32p4/include/soc/sdmmc_pins.h). The
/// driver takes the IO-MUX path, the only one slot 0 has, when the six match.
const CLK: sys::gpio_num_t = sys::gpio_num_t_GPIO_NUM_43;
const CMD: sys::gpio_num_t = sys::gpio_num_t_GPIO_NUM_44;
const D0: sys::gpio_num_t = sys::gpio_num_t_GPIO_NUM_39;
const D1: sys::gpio_num_t = sys::gpio_num_t_GPIO_NUM_40;
const D2: sys::gpio_num_t = sys::gpio_num_t_GPIO_NUM_41;
const D3: sys::gpio_num_t = sys::gpio_num_t_GPIO_NUM_42;

/// ESP-IDF's "no pin": D4 to D7, card detect and write protect.
const NO_PIN: sys::gpio_num_t = sys::gpio_num_t_GPIO_NUM_NC;

/// The card's power switch: low (or not driven) powers the card.
const POWER_SWITCH: sys::gpio_num_t = sys::gpio_num_t_GPIO_NUM_45;

/// VO4 at 3.3 V: ESP-IDF passes the rail straight through at exactly this
/// value (LDO_LL_RAIL_VOLTAGE_MV); any other is regulated, 0.5 to 2.7 V.
const IO_SUPPLY_MV: i32 = 3300;

/// How long VO4 is given to rise before the slot's pins are used: the time
/// esp-idf-hal's own example waits.
const IO_SUPPLY_SETTLE: Duration = Duration::from_millis(20);

/// The card's clock: 20 MHz, the SD default speed, which needs no switch to
/// high speed and gives the bus 10 MB/s, five times the 2 MB/s bringup.md asks
/// of `card test`. `sys::SDMMC_FREQ_HIGHSPEED`, 40 MHz, is the next step, if a
/// card's test falls short.
const FREQUENCY_KHZ: i32 = sys::SDMMC_FREQ_DEFAULT as i32;

/// Four data lines: never 0, which means 8 on slot 0 (see the module's notes).
const WIDTH: u8 = 4;

/// Files open at once. ESP-IDF reserves room for each at the mount, a sector
/// buffer apiece, 4 KB in this build: an experiment needs about eight (three
/// microphones, the vibration, telemetry.csv, points.csv, events.csv and one
/// more).
const MAX_OPEN_FILES: i32 = 8;

/// The allocation unit bringup.md formats with (`mkfs.fat -F 32 -s 128`).
/// ESP-IDF uses it only to format, which this firmware never does.
const CLUSTER_BYTES: usize = 64 * 1024;

// The host's and the slot's flags. In C they are `BIT(n)` macros, which
// bindgen leaves out (sd_protocol_types.h and sdmmc_host.h), so they are
// spelled out here.
const HOST_FLAG_1BIT: u32 = 1 << 0;
const HOST_FLAG_4BIT: u32 = 1 << 1;
const HOST_FLAG_8BIT: u32 = 1 << 2;
const HOST_FLAG_DDR: u32 = 1 << 4;
/// The host's `deinit_p` takes the slot: only this slot is shut down.
const HOST_FLAG_DEINIT_ARG: u32 = 1 << 5;
/// **A permanent buffer for every transfer whose buffer is not DMA's**:
/// ESP-IDF 5.5.5 otherwise allocates a temporary one for each such transfer
/// and frees it at once. FatFs reads and writes its FAT and folders through
/// its one-sector window, one such transfer each, thousands in the boot's
/// free-space scan alone: one buffer for all of them spares a malloc and a
/// free each. It went in when the first board's crashes under downloads
/// were blamed on those freed blocks, which turned out to be that board's
/// silicon (README). The buffer lives as long as the card.
const HOST_FLAG_ALLOC_ALIGNED_BUF: u32 = 1 << 6;
/// The P4's own pull-ups on CMD and D0 to D3, beside the board's 51 kΩ ones.
const SLOT_FLAG_INTERNAL_PULLUP: u32 = 1 << 0;

// --- sizes and limits -------------------------------------------------------------

/// A megabyte as protocol.md and the screen count them, and as a "64 GB" card
/// is sold: 1,000,000 bytes.
pub const MEGABYTE: u64 = 1_000_000;

/// Under this much free space, the `card_low` warning (protocol.md).
pub const LOW_FREE_MB: u64 = 1_000;

/// A write that takes longer is the `card_slow` warning (protocol.md).
pub const SLOW_WRITE: Duration = Duration::from_millis(500);

/// A card's sector.
const SECTOR_BYTES: usize = 512;

/// The test's piece: 32 KB, as protocol.md's `card test` says; 64 sectors,
/// within one cluster, so each is one multi-block write to the card.
const PIECE_BYTES: usize = 32 * 1024;

/// The P4's cache line. A buffer whose address and length are multiples of it
/// goes to the card by DMA as it is; any other is copied through a buffer of
/// the driver's first.
const CACHE_LINE_BYTES: usize = 64;

/// **A piece of memory whose bytes start on a cache line**, for bulk reads
/// and writes of the card: its DMA then takes the piece as it is, at full
/// speed and with no buffer of ESP-IDF's between (HOST_FLAG_ALLOC_ALIGNED_BUF
/// is the slow way round, a sector at a time). Kept for as long as the reads
/// and writes go on, so that the DMA's last writes always land in it.
pub struct DmaPiece {
    storage: Vec<u8>,
    start: usize,
    length: usize,
}

impl DmaPiece {
    /// `length` bytes, in a heap block a cache line longer: the piece starts
    /// at the first cache-line boundary in it. `align_offset` says how far
    /// that is; it may answer usize::MAX ("cannot tell"), which here only
    /// costs speed, so the piece then starts at 0.
    pub fn new(length: usize) -> DmaPiece {
        let storage = vec![0u8; length + CACHE_LINE_BYTES];
        let start = match storage.as_ptr().align_offset(CACHE_LINE_BYTES) {
            offset if offset < CACHE_LINE_BYTES => offset,
            _ => 0,
        };
        DmaPiece { storage, start, length }
    }

    /// The piece's bytes.
    pub fn bytes(&mut self) -> &mut [u8] {
        &mut self.storage[self.start..self.start + self.length]
    }
}

/// The largest test: under FAT32's 4 GB for one file.
pub const LARGEST_TEST_MB: u32 = 4_000;

/// The files the test and the probe write, at the card's root, and remove.
const TEST_FILE: &str = "card_test.bin";
const PROBE_FILE: &str = "card_probe.tmp";

/// The card thread's stack: FatFs, the SD driver and the jobs' own work,
/// the Wi-Fi's start among them (crate::wifi), whose `event` line says how
/// much of this it left free, and the report (crate::report), the deepest
/// of them: 8,288 bytes at its worst, summed from the stack frames this
/// image's functions set up, from the thread's start through `report`'s job
/// -- the experiment crate's `results::write` 3,168 of it, a float printed
/// to six exact digits 2,432 more, under a dwell's row -- and about 0.6 KB
/// more for an interrupt's saved registers and the save areas of the
/// floating-point and the P4's other coprocessors, which leaves some 7 KB of
/// 16 KB. Internal RAM. The paths through FatFs and the SD driver below a
/// report's reads and writes, and the parse of its config.json, are
/// shallower. Each report's `event` says the least of this the thread has had
/// free since the boot, which bring-up checks (bringup.md, "The first
/// baseline").
const STACK_BYTES: usize = 16 * 1024;

// --- what the card is ------------------------------------------------------------

/// The card's state, in protocol.md's three words (the `card` line).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    /// Mounted, its free space read: `ok`.
    Mounted,
    /// Not mounted, and nothing wrong: no card answers, or it was ejected:
    /// `none`.
    Absent,
    /// Something is wrong: a card that answers but cannot be mounted, or whose
    /// free space cannot be read: `error`.
    Failed,
}

impl State {
    /// The word the `card` line prints.
    pub fn word(&self) -> &'static str {
        match self {
            State::Mounted => "ok",
            State::Absent => "none",
            State::Failed => "error",
        }
    }
}

/// The volume's size and free space, in bytes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Space {
    /// The data area: every cluster, used or not.
    pub total_bytes: u64,
    pub free_bytes: u64,
}

/// How long the last mount took, for an `event` line at boot.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    /// The mount itself: the card woken, identified, and its volume found.
    pub mount_ms: u32,
    /// The first reading of the free space: one scan of the whole FAT,
    /// 3.9 MB on a 64 GB card of 64 KB clusters.
    pub space_ms: u32,
}

/// What `card test` measured (protocol.md, `card test`), over the size asked
/// for rounded up to whole 32 KB pieces.
#[derive(Clone, Copy, Debug)]
pub struct TestResult {
    /// Megabytes a second, the file's sync included.
    pub write_mb_per_s: f64,
    /// The longest single 32 KB write, or the sync if that took longer.
    pub longest_write_ms: u32,
    pub read_mb_per_s: f64,
}

/// The card, as its thread holds it.
///
/// **Not `Send`**: it holds a raw pointer, so Rust will not let it cross to
/// another thread, and it never needs to: [`spawn`] makes it on the card's
/// thread and keeps it there.
pub struct Card {
    /// VO4, the slot's IO supply, held for the card's whole life. Dropping a
    /// `LdoChannel` releases the channel, so it is kept here, unused, on
    /// purpose; `None` when it could not be had.
    _io_supply: Option<LdoChannel<'static, Adjustable>>,
    /// Why VO4 could not be had: nothing is tried on the slot without it.
    supply_problem: Option<String>,
    /// Why GPIO45 could not be driven low: the card is still powered through
    /// R4, so this is only said, by [`Card::probe`].
    switch_problem: Option<String>,
    /// ESP-IDF's structure for the mounted card, which ESP-IDF allocated and
    /// frees at the unmount; null while nothing is mounted.
    handle: *mut sys::sdmmc_card_t,
    state: State,
    /// Why the card is not [`State::Mounted`], as a sentence.
    problem: Option<String>,
    space: Option<Space>,
    /// Mounts tried since boot: the first `card` line waits for the first.
    attempts: u32,
    timing: Option<Timing>,
}

impl Card {
    /// Power the slot's IO bank and hold the card's power on. Nothing is
    /// mounted yet: [`Card::mount`] does that.
    pub fn new(io_supply: LDO4<'static, Adjustable>) -> Card {
        let mut card = Card {
            _io_supply: None,
            supply_problem: None,
            switch_problem: None,
            handle: core::ptr::null_mut(),
            state: State::Absent,
            problem: Some("not tried yet: the card's thread is starting".to_string()),
            space: None,
            attempts: 0,
            timing: None,
        };
        // The channel as adjustable, since the hal's LDO4 type is: then
        // nothing else can take it, or change its voltage, while it is held.
        match LdoChannel::new(io_supply, &LdoChannelConfig::new(IO_SUPPLY_MV)) {
            Ok(channel) => card._io_supply = Some(channel),
            Err(error) => {
                card.supply_problem = Some(format!("the slot's IO supply, the P4's LDO channel 4, did not start: {error}"));
                return card;
            }
        }
        std::thread::sleep(IO_SUPPLY_SETTLE);
        // GPIO45 is on that same supply, so only now can it be driven.
        if let Err(error) = hold_power_on() {
            card.switch_problem = Some(format!("GPIO45, the card's power switch, was not set low ({error}): R4 holds it on"));
        }
        card
    }

    /// Mount the card's FAT volume at [`MOUNT_POINT`], and read its free
    /// space. Never formats: a card without a FAT volume is
    /// [`State::Failed`], and its files are left as they are.
    pub fn mount(&mut self) -> State {
        if !self.handle.is_null() {
            return self.state;
        }
        self.attempts = self.attempts.saturating_add(1);
        self.space = None;
        self.timing = None;
        if let Some(problem) = &self.supply_problem {
            self.state = State::Failed;
            self.problem = Some(problem.clone());
            return self.state;
        }
        // `swap` answers what was there and leaves `true`: once a boot. A cycle that failed is
        // not tried again; the mount goes on and says what it found.
        if !POWER_CYCLED.swap(true, Ordering::AcqRel) {
            let _ = power_cycle();
        }
        let host = host();
        let slot = slot();
        let mount_config = mount_config();
        let mut handle: *mut sys::sdmmc_card_t = core::ptr::null_mut();
        let started = Instant::now();
        // SAFETY: every pointer is to a value on this stack, alive across the
        // call: ESP-IDF copies the host, the slot and the mount configuration,
        // and the mount point's text, before it returns. `handle` receives the
        // card's structure, which ESP-IDF allocated and keeps registered for
        // the volume; it stays valid until esp_vfs_fat_sdcard_unmount frees it.
        // The slot configuration is passed as `*const c_void` because the same
        // C function takes an SPI slot's too: the cast only changes the
        // pointer's type, not where it points.
        let result = unsafe {
            sys::esp_vfs_fat_sdmmc_mount(
                MOUNT_POINT_C.as_ptr(),
                &host,
                &slot as *const sys::sdmmc_slot_config_t as *const c_void,
                &mount_config,
                &mut handle,
            )
        };
        let mount_ms = milliseconds(started.elapsed());
        if result != sys::ESP_OK {
            let (state, problem) = match host_stalled() {
                true => (
                    State::Failed,
                    "the card answered its commands, then sent no data: a transfer waited 1 s for it, \
                     which leaves the SDMMC host the C6 shares unsafe, so the Wi-Fi stays off until a restart; \
                     reseat the card, or try another"
                        .to_string(),
                ),
                false => mount_problem(result),
            };
            self.state = state;
            self.problem = Some(problem);
            return self.state;
        }
        if handle.is_null() {
            self.state = State::Failed;
            self.problem = Some("mounted, but ESP-IDF gave back no card".to_string());
            return self.state;
        }
        self.handle = handle;
        // SAFETY: `handle` is the structure the mount just gave, registered with
        // FatFs's disk layer until the unmount; the call only looks it up.
        DRIVE.store(unsafe { sys::ff_diskio_get_pdrv_card(handle) }, Ordering::Release);
        // The first reading scans the FAT; later ones are FatFs's own count.
        let scan_started = Instant::now();
        let space = read_space();
        let space_ms = milliseconds(scan_started.elapsed());
        self.timing = Some(Timing { mount_ms, space_ms });
        match space {
            Ok(space) => {
                self.space = Some(space);
                self.state = State::Mounted;
                self.problem = None;
            }
            Err(error) => {
                self.state = State::Failed;
                self.problem = Some(format!("mounted, but its free space was not read: {error}"));
            }
        }
        self.state
    }

    /// Unmount the volume: `card eject`. Every file must be closed first,
    /// which every job does before it ends.
    pub fn unmount(&mut self) -> Result<(), String> {
        if self.handle.is_null() {
            return Ok(());
        }
        // SAFETY: `handle` is the structure the mount gave, not yet freed. The
        // call unmounts FatFs, shuts slot 0 down (never the host while the
        // C6's slot 1 is in use: "The shared host") and frees the structure,
        // so it is forgotten right after.
        DRIVE.store(NO_DRIVE, Ordering::Release);
        let result = unsafe { sys::esp_vfs_fat_sdcard_unmount(MOUNT_POINT_C.as_ptr(), self.handle) };
        self.handle = core::ptr::null_mut();
        self.space = None;
        self.state = State::Absent;
        self.problem = Some("ejected; `card mount` mounts it again".to_string());
        match EspError::from(result) {
            None => Ok(()),
            Some(error) => Err(format!("unmounted, with an error: {error}")),
        }
    }

    /// Whether a volume is mounted, even one whose free space was not read.
    pub fn mounted(&self) -> bool {
        !self.handle.is_null()
    }

    /// Why the card is not mounted and well, when it is not.
    pub fn problem(&self) -> Option<&str> {
        match &self.problem {
            Some(problem) => Some(problem.as_str()),
            None => None,
        }
    }

    /// How long the last mount took; `None` when it failed.
    pub fn timing(&self) -> Option<Timing> {
        self.timing
    }

    /// Read the free space again, after a job has written or removed files.
    /// After the mount's scan FatFs keeps the count as it goes, so this is
    /// quick and does not touch the card.
    pub fn refresh_space(&mut self) {
        if self.handle.is_null() || self.state != State::Mounted {
            return;
        }
        // A failed reading leaves the last count: one failure says little.
        if let Ok(space) = read_space() {
            self.space = Some(space);
        }
    }

    /// Whether the card answers its status command, CMD13. There is no
    /// card-detect line, so this is how a card pulled out shows.
    pub fn answering(&mut self) -> Result<(), String> {
        if self.handle.is_null() {
            return Err("not mounted".to_string());
        }
        // SAFETY: `handle` is the mounted card's structure, valid until the
        // unmount; only this thread uses the card, so no transfer of FatFs's
        // is running on the bus meanwhile.
        let result = unsafe { sys::sdmmc_get_status(self.handle) };
        match EspError::from(result) {
            None => Ok(()),
            Some(error) => Err(error.to_string()),
        }
    }

    /// `card test`: write a file of `size_mb` megabytes in 32 KB pieces, read
    /// it back and check every byte, then remove it. `stop_when` is asked
    /// before each piece: an answer stops the test, with that answer as the
    /// reason.
    pub fn test(&mut self, size_mb: u32, stop_when: &dyn Fn() -> Option<String>) -> Result<TestResult, String> {
        if self.handle.is_null() || self.state != State::Mounted {
            return Err("no card mounted".to_string());
        }
        if size_mb == 0 || size_mb > LARGEST_TEST_MB {
            return Err(format!("size_mb takes 1 to {LARGEST_TEST_MB}"));
        }
        let pieces = (size_mb as u64 * MEGABYTE).div_ceil(PIECE_BYTES as u64);
        let bytes = pieces * PIECE_BYTES as u64;
        match read_space() {
            Ok(space) if space.free_bytes >= bytes + MEGABYTE => {}
            Ok(space) => {
                return Err(format!("{} MB free, the test needs {}", space.free_bytes / MEGABYTE, bytes / MEGABYTE + 1));
            }
            Err(error) => return Err(format!("the free space was not read: {error}")),
        }
        let test_path = path(TEST_FILE);
        // A test cut short by a reset may have left its file.
        let _ = fs::remove_file(&test_path);

        let mut storage = DmaPiece::new(PIECE_BYTES);
        let piece = storage.bytes();

        let outcome = match write_pieces(&test_path, piece, pieces, stop_when) {
            Ok(writing) => match read_pieces(&test_path, piece, pieces, stop_when) {
                Ok(reading) => Ok(TestResult {
                    write_mb_per_s: rate(bytes, writing.seconds),
                    longest_write_ms: writing.longest_ms,
                    read_mb_per_s: rate(bytes, reading.seconds),
                }),
                Err(error) => Err(format!("reading back: {error}")),
            },
            Err(error) => Err(format!("writing: {error}")),
        };
        // The file goes, whatever happened: left behind, it would be space
        // the experiments do not have.
        let _ = fs::remove_file(&test_path);
        outcome
    }

    /// The self-test: `None` when the card is mounted, answers its status
    /// command and takes a 512-byte file that reads back the same; otherwise
    /// a sentence saying what is wrong, as every driver's probe answers.
    pub fn probe(&mut self) -> Option<String> {
        if let Some(problem) = &self.supply_problem {
            return Some(problem.clone());
        }
        if self.handle.is_null() {
            let why = match &self.problem {
                Some(problem) => problem.clone(),
                None => "not mounted".to_string(),
            };
            return Some(format!("not mounted: {why}"));
        }
        if self.state != State::Mounted {
            return Some(match &self.problem {
                Some(problem) => problem.clone(),
                None => "mounted, but not well".to_string(),
            });
        }
        if let Err(error) = self.answering() {
            return Some(format!("mounted, but the card does not answer its status command (pulled out?): {error}"));
        }
        if let Err(problem) = write_check() {
            return Some(format!("mounted and answering, but a 512-byte file {problem}"));
        }
        // Last: the card works, but through R4 alone.
        if let Some(problem) = &self.switch_problem {
            return Some(problem.clone());
        }
        None
    }

    /// The card as the main loop may see it.
    fn status(&self) -> Status {
        Status { state: self.state, mounted: !self.handle.is_null(), space: self.space, attempts: self.attempts }
    }
}

impl Drop for Card {
    /// The volume is unmounted before the IO supply goes: the fields, the
    /// `LdoChannel` among them, are dropped after this runs.
    fn drop(&mut self) {
        let _ = self.unmount();
    }
}

/// A path on the card: `path("config.json")` is "/card/config.json".
pub fn path(relative: &str) -> String {
    format!("{MOUNT_POINT}/{relative}")
}

/// **The bytes of every file under a folder of the card**, `relative` to its
/// root, its subfolders' too, each counted when `counted` takes its path inside
/// the folder, `/` between the parts: the experiment crate's
/// `results::counted_on_card` for a report's `card_bytes` (crate::report).
///
/// **FatFs's own listing of each folder** (`f_readdir`), whose every entry
/// carries its size, so that a folder is read through once. `std::fs` would
/// ask ESP-IDF's VFS for each file's size by its path, and FatFs finds a name
/// by reading its folder from the start: for the thousands of recordings of a
/// long run, the square of that, minutes of card reads at a run's end, where
/// this takes one read of each folder's entries. A list of the folders still to
/// list rather than a call for each, so that no depth of folders deepens the
/// card thread's stack. On the card's thread, as every card job is: FatFs locks
/// the volume itself for each call. Why not, in words that name the folder: no
/// card mounted, or FatFs's error.
pub fn folder_bytes(relative: &str, counted: fn(&str) -> bool) -> Result<u64, String> {
    let drive = DRIVE.load(Ordering::Acquire);
    if drive == NO_DRIVE {
        return Err(format!("{relative}: no card mounted"));
    }
    // FatFs's description of one entry, its name of up to 255 bytes among it:
    // on the heap, off the card thread's stack, one for the whole walk.
    let mut entry: Box<sys::FILINFO> = Box::default();
    let mut total: u64 = 0;
    // Each folder still to list, by its path inside `relative`, empty for
    // `relative` itself.
    let mut pending: Vec<String> = vec![String::new()];
    // `while let` runs while `pop` answers a folder, the last one pushed.
    while let Some(inside) = pending.pop() {
        let listed = match inside.is_empty() {
            true => relative.to_string(),
            false => format!("{relative}/{inside}"),
        };
        // FatFs's path: the drive's number, a colon, then the path from the
        // volume's root.
        let path = match CString::new(format!("{drive}:/{listed}")) {
            Ok(path) => path,
            Err(_) => return Err(format!("{listed}: a name holding a zero byte")),
        };
        let mut folder = sys::FF_DIR::default();
        // SAFETY: `folder` is FatFs's structure for an open folder, on this
        // stack, and `path` a C string alive across the call: FatFs fills the
        // one and only reads the other.
        let opened = unsafe { sys::f_opendir(&mut folder, path.as_ptr()) };
        if opened != sys::FRESULT_FR_OK {
            return Err(format!("{listed}: FatFs could not open it (error {opened})"));
        }
        let mut problem = None;
        loop {
            // SAFETY: `folder` is open, and closed below; `entry` is a FILINFO
            // that FatFs writes whole, its name ended by a zero byte.
            let read = unsafe { sys::f_readdir(&mut folder, &mut *entry) };
            if read != sys::FRESULT_FR_OK {
                problem = Some(format!("{listed}: FatFs could not read it (error {read})"));
                break;
            }
            // An empty name is the folder's end.
            if entry.fname[0] == 0 {
                break;
            }
            // SAFETY: FatFs ended the name with a zero byte within its 256.
            let name = unsafe { CStr::from_ptr(entry.fname.as_ptr()) }.to_string_lossy();
            let named = match inside.is_empty() {
                true => name.to_string(),
                false => format!("{inside}/{name}"),
            };
            // `fattrib` holds the entry's attributes, a bit each: AM_DIR's
            // marks a folder, listed in its turn.
            if (entry.fattrib & sys::AM_DIR as u8) != 0 {
                pending.push(named);
                continue;
            }
            if counted(&named) {
                total = total.saturating_add(entry.fsize as u64);
            }
        }
        // SAFETY: the folder opened above, closed once, whatever the listing
        // found; its answer adds nothing to a listing already read.
        unsafe { sys::f_closedir(&mut folder) };
        if let Some(problem) = problem {
            return Err(problem);
        }
    }
    Ok(total)
}

// --- ESP-IDF's structures, filled in ---------------------------------------------------

/// The host: ESP-IDF's `SDMMC_HOST_DEFAULT()` (sdmmc_default_configs.h),
/// field by field, but for the slot: the macro names slot 1, the C6's.
///
/// Every field is written out, with no `..Default::default()`, so that a field
/// a later ESP-IDF adds stops the build here instead of arriving as a zero.
fn host() -> sys::sdmmc_host_t {
    sys::sdmmc_host_t {
        flags: HOST_FLAG_8BIT | HOST_FLAG_4BIT | HOST_FLAG_1BIT | HOST_FLAG_DDR | HOST_FLAG_DEINIT_ARG | HOST_FLAG_ALLOC_ALIGNED_BUF,
        slot: SLOT,
        max_freq_khz: FREQUENCY_KHZ,
        io_voltage: 3.3,
        driver_strength: sys::sdmmc_driver_strength_t_SDMMC_DRIVER_STRENGTH_B,
        current_limit: sys::sdmmc_current_limit_t_SDMMC_CURRENT_LIMIT_200MA,
        // The driver's functions, by name: a function's name in Rust is a
        // value of a function pointer type, and `Some(...)` fills C's
        // nullable pointer.
        init: Some(sys::sdmmc_host_init),
        set_bus_width: Some(sys::sdmmc_host_set_bus_width),
        get_bus_width: Some(sys::sdmmc_host_get_slot_width),
        set_bus_ddr_mode: Some(sys::sdmmc_host_set_bus_ddr_mode),
        set_card_clk: Some(sys::sdmmc_host_set_card_clk),
        set_cclk_always_on: Some(sys::sdmmc_host_set_cclk_always_on),
        // The driver's own, noting that slot 0 really started ("The shared
        // host", above).
        do_transaction: Some(card_do_transaction),
        // A C union of `deinit` and `deinit_p`; HOST_FLAG_DEINIT_ARG says
        // which is meant: the one that shuts down this slot alone, and here
        // only a slot that started.
        __bindgen_anon_1: sys::sdmmc_host_t__bindgen_ty_1 { deinit_p: Some(card_deinit_slot) },
        io_int_enable: Some(sys::sdmmc_host_io_int_enable),
        io_int_wait: Some(sys::sdmmc_host_io_int_wait),
        // 0: the driver's own timeouts.
        command_timeout_ms: 0,
        get_real_freq: Some(sys::sdmmc_host_get_real_freq),
        input_delay_phase: sys::sdmmc_delay_phase_t_SDMMC_DELAY_PHASE_0,
        set_input_delay: Some(sys::sdmmc_host_set_input_delay),
        // An unaligned transfer goes through the driver's buffer 16 sectors
        // at a time.
        unaligned_multi_block_rw_max_chunk_size: 16,
        dma_aligned_buffer: core::ptr::null_mut(),
        // No power control: VO4 is held by Card::new, at 3.3 V for good.
        pwr_ctrl_handle: core::ptr::null_mut(),
        get_dma_info: None,
        check_buffer_alignment: Some(sys::sdmmc_host_check_buffer_alignment),
        is_slot_set_to_uhs1: Some(sys::sdmmc_host_is_slot_set_to_uhs1),
    }
}

/// Whether the card's power was cycled this boot ([`power_cycle`], before the first mount).
static POWER_CYCLED: AtomicBool = AtomicBool::new(false);

/// How long the card is left without power, and then given to come up.
const POWER_OFF_TIME: Duration = Duration::from_millis(250);
const POWER_ON_SETTLE: Duration = Duration::from_millis(20);

/// **The card's power, cycled**, before the first mount of a boot. A card keeps its state
/// until it loses power, and a restart of the P4 does not take its power away (GPIO45
/// undriven is the card on): a card left in SPI mode, or in the middle of a transfer, by the
/// boot before answers the next boot's first commands and then never finishes its
/// initialisation (measured: a card put in SPI mode failed every mount after, until this). The
/// slot's six lines are driven low meanwhile, so that their pull-ups to VO4 do not keep the
/// card half powered.
fn power_cycle() -> Result<(), EspError> {
    let lines = [CLK, CMD, D0, D1, D2, D3];
    let mut mask = 0u64;
    for line in lines {
        mask |= 1u64 << line;
    }
    let config = sys::gpio_config_t {
        pin_bit_mask: mask,
        mode: sys::gpio_mode_t_GPIO_MODE_OUTPUT,
        pull_up_en: sys::gpio_pullup_t_GPIO_PULLUP_DISABLE,
        pull_down_en: sys::gpio_pulldown_t_GPIO_PULLDOWN_DISABLE,
        intr_type: sys::gpio_int_type_t_GPIO_INTR_DISABLE,
        ..Default::default()
    };
    // SAFETY: the slot's own pins and its power switch, which nothing else drives before
    // the bus is set up; each level is set before its output is turned on.
    unsafe {
        for line in lines {
            sys::esp!(sys::gpio_set_level(line, 0))?;
        }
        sys::esp!(sys::gpio_config(&config))?;
        sys::esp!(sys::gpio_set_level(POWER_SWITCH, 1))?;
    }
    std::thread::sleep(POWER_OFF_TIME);
    // SAFETY: as above; the lines go back to inputs, for the slot to take at its start.
    unsafe {
        sys::esp!(sys::gpio_set_level(POWER_SWITCH, 0))?;
        for line in lines {
            sys::esp!(sys::gpio_reset_pin(line))?;
        }
    }
    std::thread::sleep(POWER_ON_SETTLE);
    Ok(())
}

/// Set by the card's first command after slot 0 started: the proof that the
/// start completed, and so that ESP-IDF counted the slot.
static CARD_SLOT_STARTED: AtomicBool = AtomicBool::new(false);

/// How much short of its timeout a transfer still counts as stalled: FreeRTOS
/// can end a timed wait a tick early ([`card_do_transaction`]).
const STALL_MARGIN: Duration = Duration::from_millis(50);

/// Set, for the rest of the boot, when a card transfer stalled the host
/// ([`card_do_transaction`]): the C6 must then stay off it ([`host_stalled`]).
static HOST_STALLED: AtomicBool = AtomicBool::new(false);

/// **Whether a card transfer stalled the SDMMC host this boot.** The host is
/// the C6's too, and a stalled host hands the C6's next read back as success
/// with garbage in it, which esp_hosted answers with an assert and a restart:
/// the Wi-Fi does not start once this is true (crate::wifi).
pub fn host_stalled() -> bool {
    HOST_STALLED.load(Ordering::Acquire)
}

/// **The host's `do_transaction`**: ESP-IDF's own, after noting that slot 0
/// started, and with a stall made an error. ESP-IDF calls it for every
/// command to the card, from the card's thread.
///
/// **A stall is otherwise reported as success.** ESP-IDF 5.5.5 waits for
/// each of the controller's events at most the command's `timeout_ms`, and
/// on the P4, after a transfer with data, it syncs the cache and returns that
/// sync's result in place of the transfer's: a read that had no answer comes
/// back `ESP_OK`, its buffer never written. So a transfer with data that took
/// its whole timeout is taken as stalled here: its events, a few per
/// transfer, each come within milliseconds from a working card, so only a
/// stall adds up to the 1 s of an ordinary command, or the 5 s of a write.
///
/// `unsafe extern "C"`: a function with C's calling convention, so ESP-IDF
/// can call it through its function pointer; `unsafe` because it takes a raw
/// pointer, which it reads and hands on.
unsafe extern "C" fn card_do_transaction(slot: i32, command: *mut sys::sdmmc_command_t) -> sys::esp_err_t {
    CARD_SLOT_STARTED.store(true, Ordering::Release);
    let started = Instant::now();
    let result = sys::sdmmc_host_do_transaction(slot, command);
    // SAFETY: ESP-IDF's own command structure, which it passed in and still
    // owns; it is read and its error field set, as the driver itself does.
    let command = &mut *command;
    let timeout = Duration::from_millis(command.timeout_ms as u64);
    let has_data = !command.data.is_null();
    // FreeRTOS ends a timed wait at the timeout's last tick interrupt, which
    // can come up to a tick (1 ms) before the full time: a margin of 50 ms
    // catches every stall, and a working card's events come in milliseconds.
    if result == sys::ESP_OK && has_data && command.timeout_ms > 0 && started.elapsed() + STALL_MARGIN >= timeout {
        HOST_STALLED.store(true, Ordering::Release);
        command.error = sys::ESP_ERR_TIMEOUT;
        return sys::ESP_ERR_TIMEOUT;
    }
    result
}

/// **The host's `deinit_p`**: slot 0 stopped only when it started ("The
/// shared host", above). A mount that failed before its first command leaves
/// nothing to stop, and stopping it would take the C6's count away.
unsafe extern "C" fn card_deinit_slot(slot: i32) -> sys::esp_err_t {
    // `swap` answers the value before, and leaves `false`: each start is
    // stopped once.
    match CARD_SLOT_STARTED.swap(false, Ordering::AcqRel) {
        true => sys::sdmmc_host_deinit_slot(slot),
        false => sys::ESP_OK,
    }
}

/// The slot: ESP-IDF's `SDMMC_SLOT_CONFIG_DEFAULT()` for the P4, 4 bits wide,
/// with D4 to D7 unused, so that GPIO45 stays the card's power switch.
fn slot() -> sys::sdmmc_slot_config_t {
    sys::sdmmc_slot_config_t {
        clk: CLK,
        cmd: CMD,
        d0: D0,
        d1: D1,
        d2: D2,
        d3: D3,
        d4: NO_PIN,
        d5: NO_PIN,
        d6: NO_PIN,
        d7: NO_PIN,
        // Two C unions, each of two names for one field: card detect, write
        // protect. Neither line exists on this board.
        __bindgen_anon_1: sys::sdmmc_slot_config_t__bindgen_ty_1 { cd: NO_PIN },
        __bindgen_anon_2: sys::sdmmc_slot_config_t__bindgen_ty_2 { wp: NO_PIN },
        width: WIDTH,
        flags: SLOT_FLAG_INTERNAL_PULLUP,
    }
}

/// FatFs's side of the mount: never format, a card that holds no FAT volume
/// is said so and left as it is.
fn mount_config() -> sys::esp_vfs_fat_mount_config_t {
    sys::esp_vfs_fat_mount_config_t {
        format_if_mount_failed: false,
        max_files: MAX_OPEN_FILES,
        allocation_unit_size: CLUSTER_BYTES,
        // true would ask the card's status before every FatFs call.
        disk_status_check_enable: false,
        use_one_fat: false,
    }
}

/// The state and the sentence for a mount that failed, from ESP-IDF's error.
fn mount_problem(code: sys::esp_err_t) -> (State, String) {
    match code {
        // Nothing answered the commands that wake a card (ACMD41, then
        // MMC's CMD1): there is no card-detect line to tell more.
        sys::ESP_ERR_TIMEOUT => (State::Absent, "no card answers: none in the slot, or its contacts".to_string()),
        // The card started, and FatFs found no volume it can mount on it.
        sys::ESP_FAIL => (
            State::Failed,
            "the card answers, but holds no FAT volume this firmware can mount: exFAT, as a new 64 GB card \
             ships, unformatted, or damaged; bringup.md makes it FAT32 with mkfs.fat -F 32 -s 128"
                .to_string(),
        ),
        other => (State::Failed, format!("the card did not start: {}", error_name(other))),
    }
}

/// ESP-IDF's name for an error code, such as ESP_ERR_INVALID_CRC.
fn error_name(code: sys::esp_err_t) -> String {
    match EspError::from(code) {
        Some(error) => error.to_string(),
        None => "ESP_OK".to_string(),
    }
}

/// The mounted volume's size and free space. The first call after a mount
/// scans the FAT; after that FatFs keeps the count as files grow and go.
fn read_space() -> Result<Space, EspError> {
    let mut total_bytes: u64 = 0;
    let mut free_bytes: u64 = 0;
    // SAFETY: the mount point is a C string; the two outputs are u64s on this
    // stack, which ESP-IDF writes before it returns.
    sys::esp!(unsafe { sys::esp_vfs_fat_info(MOUNT_POINT_C.as_ptr(), &mut total_bytes, &mut free_bytes) })?;
    Ok(Space { total_bytes, free_bytes })
}

/// Drive GPIO45 low: the card's power on, firmly, rather than through R4
/// alone. DFRobot's own Arduino setup does the same (BOARD_SDMMC_POWER_PIN
/// 45, BOARD_SDMMC_POWER_ON_LEVEL LOW).
///
/// **Never `gpio_reset_pin(45)`**: it turns the pin's pull-up on, about
/// 45 kΩ against R4's 51 kΩ, which leaves the switch's gate near 1.75 V and the
/// card half powered.
fn hold_power_on() -> Result<(), EspError> {
    let config = sys::gpio_config_t {
        // A mask of pins, one bit each: GPIO45 alone.
        pin_bit_mask: 1u64 << POWER_SWITCH,
        mode: sys::gpio_mode_t_GPIO_MODE_OUTPUT,
        pull_up_en: sys::gpio_pullup_t_GPIO_PULLUP_DISABLE,
        pull_down_en: sys::gpio_pulldown_t_GPIO_PULLDOWN_DISABLE,
        intr_type: sys::gpio_int_type_t_GPIO_INTR_DISABLE,
        // The rest, the pad's hysteresis on the P4, off: zero.
        ..Default::default()
    };
    // SAFETY: GPIO45 is the card's power switch, and nothing else in the
    // firmware drives it. Its output level is set low before the output is
    // turned on, so it never drives high, not even for an instant.
    unsafe {
        sys::esp!(sys::gpio_set_level(POWER_SWITCH, 0))?;
        sys::esp!(sys::gpio_config(&config))?;
    }
    Ok(())
}

// --- the test's pieces ----------------------------------------------------------------

/// One half of the test: how long it took in all, and its longest step.
struct Phase {
    seconds: f64,
    longest_ms: u32,
}

/// Write `pieces` pieces, each filled with its own pattern, then sync: the
/// time counts the writes and the sync, not the filling.
fn write_pieces(test_path: &str, piece: &mut [u8], pieces: u64, stop_when: &dyn Fn() -> Option<String>) -> io::Result<Phase> {
    let mut file = File::create(test_path)?;
    let mut total = Duration::ZERO;
    let mut longest = Duration::ZERO;
    for index in 0..pieces {
        if let Some(reason) = stop_when() {
            return Err(io::Error::new(io::ErrorKind::Interrupted, reason));
        }
        fill(piece, index);
        let started = Instant::now();
        file.write_all(piece)?;
        let took = started.elapsed();
        total += took;
        if took > longest {
            longest = took;
        }
    }
    // The FAT and the directory entry reach the card here.
    let started = Instant::now();
    file.sync_all()?;
    let took = started.elapsed();
    total += took;
    if took > longest {
        longest = took;
    }
    Ok(Phase { seconds: total.as_secs_f64(), longest_ms: milliseconds(longest) })
}

/// Read the pieces back, each checked against the pattern it was written with.
fn read_pieces(test_path: &str, piece: &mut [u8], pieces: u64, stop_when: &dyn Fn() -> Option<String>) -> io::Result<Phase> {
    let mut file = File::open(test_path)?;
    let mut total = Duration::ZERO;
    let mut longest = Duration::ZERO;
    for index in 0..pieces {
        if let Some(reason) = stop_when() {
            return Err(io::Error::new(io::ErrorKind::Interrupted, reason));
        }
        let started = Instant::now();
        file.read_exact(piece)?;
        let took = started.elapsed();
        total += took;
        if took > longest {
            longest = took;
        }
        if let Some(offset) = first_difference(piece, index) {
            let at = index * PIECE_BYTES as u64 + offset as u64;
            return Err(io::Error::new(io::ErrorKind::InvalidData, format!("byte {at} differs from what was written")));
        }
    }
    Ok(Phase { seconds: total.as_secs_f64(), longest_ms: milliseconds(longest) })
}

/// Fill a piece with the pattern of [`expected_byte`].
fn fill(piece: &mut [u8], index: u64) {
    for (sector_number, sector) in piece.chunks_mut(SECTOR_BYTES).enumerate() {
        for (offset, byte) in sector.iter_mut().enumerate() {
            *byte = expected_byte(index, sector_number, offset);
        }
    }
}

/// Where a piece read back differs from its pattern, if it does.
fn first_difference(piece: &[u8], index: u64) -> Option<usize> {
    for (sector_number, sector) in piece.chunks(SECTOR_BYTES).enumerate() {
        for (offset, byte) in sector.iter().enumerate() {
            if *byte != expected_byte(index, sector_number, offset) {
                return Some(sector_number * SECTOR_BYTES + offset);
            }
        }
    }
    None
}

/// The test's byte at an offset in a sector of a piece: the piece's number in
/// the sector's first four bytes and the sector's in the next four, then a
/// pattern that differs from sector to sector and piece to piece, so a sector
/// written or read in the wrong place shows, not only a wrong bit.
fn expected_byte(index: u64, sector_number: usize, offset: usize) -> u8 {
    match offset {
        0..=3 => (index as u32).to_le_bytes()[offset],
        4..=7 => (sector_number as u32).to_le_bytes()[offset - 4],
        // `as u8` keeps the low eight bits: the pattern wraps.
        _ => (offset as u64 * 7 + sector_number as u64 * 13 + index * 31) as u8,
    }
}

/// The probe's write: a 512-byte file written, synced, read back, removed.
/// The error, if any, reads after "a 512-byte file".
fn write_check() -> Result<(), String> {
    let probe_path = path(PROBE_FILE);
    let mut written = [0u8; SECTOR_BYTES];
    for (offset, byte) in written.iter_mut().enumerate() {
        *byte = expected_byte(0, 0, offset);
    }
    let outcome = write_and_read(&probe_path, &written);
    let _ = fs::remove_file(&probe_path);
    match outcome {
        Ok(true) => Ok(()),
        Ok(false) => Err("read back differently".to_string()),
        Err(error) => Err(format!("could not be written and read back: {error}")),
    }
}

/// Write a file, sync it, close it, and say whether it reads back the same.
fn write_and_read(file_path: &str, written: &[u8]) -> io::Result<bool> {
    // The braces end the file's life, and so close it, before the read.
    {
        let mut file = File::create(file_path)?;
        file.write_all(written)?;
        file.sync_all()?;
    }
    let read = fs::read(file_path)?;
    Ok(read == written)
}

/// Megabytes a second.
fn rate(bytes: u64, seconds: f64) -> f64 {
    match seconds > 0.0 {
        true => bytes as f64 / MEGABYTE as f64 / seconds,
        false => 0.0,
    }
}

/// A duration in whole milliseconds, for the lines.
fn milliseconds(duration: Duration) -> u32 {
    match u32::try_from(duration.as_millis()) {
        Ok(value) => value,
        Err(_) => u32::MAX,
    }
}

// --- the card's thread ----------------------------------------------------------------

/// What the card's thread is asked to do: a closure, run there with the card.
///
/// `Box<dyn FnOnce(&mut Card) + Send>` is "some function, of any concrete type,
/// that takes the card once": `dyn` lets jobs of different types travel in one
/// channel, `Box` puts each on the heap, since their sizes differ, and `Send`
/// lets it cross to the card's thread. A job prints its own reply, as a
/// command's would, and closes every file it opens before it ends.
pub type Job = Box<dyn FnOnce(&mut Card) + Send + 'static>;

/// The way to the card's thread. Cheap to clone: each holder sends its own
/// jobs, and they run in the order they arrive.
#[derive(Clone)]
pub struct Jobs {
    sender: Sender<Job>,
}

impl Jobs {
    /// Queue a job; `false` when the card's thread has gone. Taking
    /// `impl FnOnce(&mut Card)` lets the caller write a plain closure, its
    /// argument's type known from here, and boxes it on the way.
    pub fn send(&self, job: impl FnOnce(&mut Card) + Send + 'static) -> bool {
        self.sender.send(Box::new(job)).is_ok()
    }
}

/// What the main loop knows of the card without waiting for its thread. All
/// plain values, so it is `Copy`: reading it copies it, no clone needed.
#[derive(Clone, Copy, Debug)]
pub struct Status {
    pub state: State,
    /// Whether a volume is mounted: `card status`'s `mounted`.
    pub mounted: bool,
    pub space: Option<Space>,
    /// Mounts tried since boot: 0 until the boot's mount has ended.
    pub attempts: u32,
}

impl Status {
    /// Before the thread has published anything.
    const BEFORE_START: Status = Status { state: State::Absent, mounted: false, space: None, attempts: 0 };

    /// The free space in megabytes, while the card is well.
    pub fn free_mb(&self) -> Option<u64> {
        match (self.state, self.space) {
            (State::Mounted, Some(space)) => Some(space.free_bytes / MEGABYTE),
            _ => None,
        }
    }

    /// The volume's size in megabytes, while the card is well.
    pub fn total_mb(&self) -> Option<u64> {
        match (self.state, self.space) {
            (State::Mounted, Some(space)) => Some(space.total_bytes / MEGABYTE),
            _ => None,
        }
    }
}

/// The last status the thread published, shared with the main loop.
static STATUS: Mutex<Status> = Mutex::new(Status::BEFORE_START);

/// Counts every publication, so the main loop copies the status only when
/// there is a new one: a load of one atomic each pass, no lock.
static CHANGES: AtomicU32 = AtomicU32::new(0);

/// A copy of the card's status as last published.
pub fn status() -> Status {
    *lock()
}

/// How many times the status has been published: a new number, a new status.
pub fn changes() -> u32 {
    CHANGES.load(Ordering::Acquire)
}

/// The shared status, locked. **A poisoned lock is taken anyway**, as in
/// readings.rs: the data is plain values a panic cannot leave half-built.
fn lock() -> MutexGuard<'static, Status> {
    match STATUS.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// Publish the card's status: copied in under the lock, then counted, so a
/// reader that sees the new count finds the new status (Release here pairs
/// with Acquire in [`changes`]).
fn publish(card: &Card) {
    let status = card.status();
    *lock() = status;
    CHANGES.fetch_add(1, Ordering::Release);
}

/// Start the card's thread: it powers the slot, mounts the card, publishes
/// what it found, then runs the jobs it is sent, one at a time, for as long
/// as the firmware runs. VO4's peripheral is moved into the thread, which
/// makes the [`Card`] there.
pub fn spawn(io_supply: LDO4<'static, Adjustable>) -> io::Result<Jobs> {
    let (sender, incoming) = channels::channel::<Job>();
    std::thread::Builder::new()
        .name("card".into())
        .stack_size(STACK_BYTES)
        .spawn(move || {
            let mut card = Card::new(io_supply);
            card.mount();
            publish(&card);
            // A `for` over a Receiver waits for each job in turn, and ends
            // only when every `Jobs` has been dropped.
            for job in incoming {
                job(&mut card);
                card.refresh_space();
                publish(&card);
            }
        })?;
    Ok(Jobs { sender })
}
