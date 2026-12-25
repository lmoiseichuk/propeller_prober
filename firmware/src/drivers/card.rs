//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The microSD card in the FireBeetle's own slot: one FAT32 volume, mounted at
//! [`MOUNT_POINT`], which holds every file of doc/protocol.md, "Data files",
//! prepared as doc/bringup.md, "Before the first run", says.
//!
//! ## The wiring (DFRobot's schematic, sheets 1 and 4)
//!
//! The slot is the P4's SDMMC slot 0 on its own IO-MUX pins, four data lines
//! wide: CLK on GPIO43, CMD on GPIO44, D0 to D3 on GPIO39 to GPIO42, the
//! numbers pinmap.rs's `CARD_*` constants give. Two things about it are not in
//! ESP-IDF's example, and they decide the code below:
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
//! ## Buffers the DMA cannot take
//!
//! **ESP-IDF 5.5.5 sends any buffer whose address and length fall on 64-byte
//! lines straight to the DMA**, wherever it lies, and syncs its cache lines
//! first with `esp_cache_msync`, which refuses every memory but L2MEM and the
//! window of flash and PSRAM (drivers/dma_memory.rs). On the P4, malloc()
//! also hands out the LP RAM and the TCM once L2MEM is short, so a Rust
//! `String` or `Vec` that FatFs writes from, at a run's end, can lie there:
//! one such write of an experiment's config.json was refused, "invalid addr or
//! null pointer", and ended its run. FatFs's own scratch buffer for a folder's
//! new cluster can lie there too, malloc()'s. The firmware's own buffers for
//! the card's bulk reads and writes are asked of the RAM the DMA reaches
//! first (crate::placement, `DmaBlock`), and a command that cannot have one is
//! refused `busy`, never ended by std's allocator, which aborts the program
//! when `malloc` has no piece to give -- but for `file get`'s 3 KB, which then
//! takes any internal RAM the heap gives, asked without an abort
//! (crate::files), and may lie there too. So
//! the host's buffer check is [`card_check_buffer`]: ESP-IDF's alignment
//! rule, then the memory, as ESP-IDF 5.5.6 checks it; a buffer outside goes
//! through the driver's own DMA buffer, a sector at a time. The first
//! transfer that fails in a job of this thread's is kept, buffer and all
//! ([`take_failed_transfer`]), for the `warning card` that the job's failure
//! says.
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
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use esp_idf_svc::hal::ldo::{Adjustable, LdoChannel, LdoChannelConfig, LDO4};
use esp_idf_svc::sys::{self, EspError};

use super::dma_memory;
use crate::channels::{self, Sender};
use crate::cores;
use crate::lines;
use crate::pinmap;
use crate::placement::{self, DmaBlock, Stack};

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

// drivers/dma_memory.rs's address map, which [`card_check_buffer`] decides
// by, is ESP-IDF's own (soc/esp32p4/include/soc/soc.h): the internal RAM the
// DMA reaches, PSRAM's window and the LP RAM. dma_memory.rs is plain
// arithmetic, tested on the desktop, so it cannot read these itself; here a
// later ESP-IDF that moved one would stop the build. `as usize` widens the
// bindings' u32, a no-op on the P4.
const _: () = assert!(
    dma_memory::INTERNAL_DMA.low == sys::SOC_DMA_LOW as usize && dma_memory::INTERNAL_DMA.high == sys::SOC_DMA_HIGH as usize,
    "dma_memory.rs's INTERNAL_DMA is not ESP-IDF's SOC_DMA_LOW..SOC_DMA_HIGH"
);
const _: () = assert!(
    dma_memory::PSRAM.low == sys::SOC_EXTRAM_LOW as usize && dma_memory::PSRAM.high == sys::SOC_EXTRAM_HIGH as usize,
    "dma_memory.rs's PSRAM is not ESP-IDF's SOC_EXTRAM_LOW..SOC_EXTRAM_HIGH"
);
const _: () = assert!(
    dma_memory::LP_RAM.low == sys::SOC_RTC_DRAM_LOW as usize && dma_memory::LP_RAM.high == sys::SOC_RTC_DRAM_HIGH as usize,
    "dma_memory.rs's LP_RAM is not ESP-IDF's SOC_RTC_DRAM_LOW..SOC_RTC_DRAM_HIGH"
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

/// Slot 0's own pins (ESP-IDF's soc/esp32p4/include/soc/sdmmc_pins.h), from
/// pinmap.rs, as ESP-IDF numbers them: each made by a `const fn` while
/// compiling, -1 for a `None`, which [`Card::new`] refuses before the slot is
/// ever used ([`SLOT_PINS`]). The driver takes the IO-MUX path, the only one
/// slot 0 has, when the six match.
const CLK: sys::gpio_num_t = pinmap::gpio_number(pinmap::CARD_CLOCK);
const CMD: sys::gpio_num_t = pinmap::gpio_number(pinmap::CARD_COMMAND);
const D0: sys::gpio_num_t = pinmap::gpio_number(pinmap::CARD_DATA_0);
const D1: sys::gpio_num_t = pinmap::gpio_number(pinmap::CARD_DATA_1);
const D2: sys::gpio_num_t = pinmap::gpio_number(pinmap::CARD_DATA_2);
const D3: sys::gpio_num_t = pinmap::gpio_number(pinmap::CARD_DATA_3);

/// **The slot's six lines, which it cannot run without**, each with its
/// constant's name in pinmap.rs, for the problem that names one that is None.
const SLOT_PINS: [(Option<u8>, &str); 6] = [
    (pinmap::CARD_CLOCK, "CARD_CLOCK"),
    (pinmap::CARD_COMMAND, "CARD_COMMAND"),
    (pinmap::CARD_DATA_0, "CARD_DATA_0"),
    (pinmap::CARD_DATA_1, "CARD_DATA_1"),
    (pinmap::CARD_DATA_2, "CARD_DATA_2"),
    (pinmap::CARD_DATA_3, "CARD_DATA_3"),
];

/// ESP-IDF's "no pin": D4 to D7, card detect and write protect.
const NO_PIN: sys::gpio_num_t = sys::gpio_num_t_GPIO_NUM_NC;

/// The card's power switch: low (or not driven) powers the card. From
/// pinmap.rs, -1 for a `None`: then nothing drives it, and R4 alone holds the
/// card's power on ([`Card::new`], [`power_cycle`]).
const POWER_SWITCH: sys::gpio_num_t = pinmap::gpio_number(pinmap::CARD_POWER_SWITCH);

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
/// buffer apiece, 512 bytes in this build, the card's sector (552 bytes a
/// file in all): an experiment needs about eight (three microphones, the
/// vibration, telemetry.csv, points.csv, events.csv and one more).
const MAX_OPEN_FILES: i32 = 8;

// **FatFs's buffers sized for the card's 512-byte sectors, in the sdkconfig
// this build was made with** (sdkconfig.defaults, `CONFIG_WL_SECTOR_SIZE_512`):
// with 4,096 there, the mount's block for its context and these files would be
// 41,920 bytes of internal RAM, not 9,660. bindgen copies the option's value
// into `sys` as a constant; a `const _` is an unnamed constant, and its
// `assert!` is checked while compiling, never at run time. A build kept on an
// older sdkconfig fails here: remove the target's esp-idf-sys build folder,
// target/riscv32imafc-esp-espidf/release/build/esp-idf-sys, and build again.
const _: () = assert!(sys::CONFIG_WL_SECTOR_SIZE == 512, "FatFs's buffers are sized for 4 KB sectors: rebuild esp-idf-sys");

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
/// free each. The buffer lives as long as the card.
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

/// **The test's piece: 32 KB**, as protocol.md's `card test` says; 64
/// sectors, within one cluster, so each is one multi-block write to the card.
/// The size asked for is counted in whole pieces of it, whatever piece the
/// test then runs with ([`LEAST_PIECE_BYTES`]).
const PIECE_BYTES: usize = 32 * 1024;

/// **The shortest piece the test runs with: 4 KB**, eight sectors, as the
/// report's buffers are (crate::report). The piece is internal RAM that the
/// DMA reaches, on a cache line (crate::placement, `DmaBlock`), and that RAM
/// is the Wi-Fi's too, free in pieces between its blocks: right after a boot
/// it once had no 32 KB in one piece, and std's allocator, asked for a `Vec`
/// of it, ended the program. So the test takes the longest piece the heap
/// gives, 32 KB, else 16, 8 or 4, says which in its `ok` line (`piece_kb`),
/// and is refused `busy` with no 4 KB in one piece. A shorter piece means
/// more, shorter writes for the same bytes, so a lower rate: a card that
/// passes bring-up's 2 MB/s with one passes it with 32 KB.
const LEAST_PIECE_BYTES: usize = 4 * 1024;

// Halving 32 KB reaches 4 KB, and every length on the way divides 32 KB: the
// test's bytes are then a whole number of pieces of whichever it runs with.
// Checked when the firmware is compiled; `is_power_of_two` is a `const fn`,
// which a constant's check may call.
const _: () = assert!(
    PIECE_BYTES.is_power_of_two() && LEAST_PIECE_BYTES.is_power_of_two() && LEAST_PIECE_BYTES <= PIECE_BYTES,
    "the test's pieces are no longer powers of two from 4 KB to 32 KB"
);

/// The P4's cache line. A buffer whose address and length are multiples of it
/// goes to the card by DMA as it is; any other is copied through a buffer of
/// the driver's first.
const CACHE_LINE_BYTES: usize = 64;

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
    /// The piece the file was written and read in: 32 KB, or 16, 8 or 4 when
    /// the heap had no longer one to give ([`LEAST_PIECE_BYTES`]).
    pub piece_bytes: usize,
    /// Megabytes a second, the file's sync included.
    pub write_mb_per_s: f64,
    /// The longest single piece's write, or the sync if that took longer.
    pub longest_write_ms: u32,
    pub read_mb_per_s: f64,
}

/// **Why `card test` gave no result**: the error's code and its words, as
/// files.rs's commands answer them -- `busy` for a buffer the heap could not
/// give, `card_error` for everything else.
pub type TestRefusal = (&'static str, String);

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
    /// Why the slot cannot be used: one of its lines None in pinmap.rs, or
    /// VO4 not had. Nothing is tried on the slot then.
    slot_problem: Option<String>,
    /// Why the power switch could not be driven low: the card is still
    /// powered through R4, so this is only said, by [`Card::probe`].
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
            slot_problem: None,
            switch_problem: None,
            handle: core::ptr::null_mut(),
            state: State::Absent,
            problem: Some("not tried yet: the card's thread is starting".to_string()),
            space: None,
            attempts: 0,
            timing: None,
        };
        // The slot's six lines first, a guard clause each: without any one of
        // them nothing is tried on the slot, and VO4 is not taken.
        for (pin, name) in SLOT_PINS {
            if let Err(unwired) = pinmap::required(pin, name) {
                card.slot_problem = Some(format!("{unwired}: the card's slot cannot be used"));
                return card;
            }
        }
        // The channel as adjustable, since the hal's LDO4 type is: then
        // nothing else can take it, or change its voltage, while it is held.
        match LdoChannel::new(io_supply, &LdoChannelConfig::new(IO_SUPPLY_MV)) {
            Ok(channel) => card._io_supply = Some(channel),
            Err(error) => {
                card.slot_problem = Some(format!("the slot's IO supply, the P4's LDO channel 4, did not start: {error}"));
                return card;
            }
        }
        std::thread::sleep(IO_SUPPLY_SETTLE);
        // The power switch is on that same supply, so only now can it be
        // driven. With no pin for it, R4 alone holds the card on: said once.
        match pinmap::CARD_POWER_SWITCH {
            None => lines::warning("card", "CARD_POWER_SWITCH is None in pinmap.rs: R4 holds the card's power on, and it is never cycled"),
            Some(_) => {
                if let Err(error) = hold_power_on() {
                    let switch = pinmap::gpio_words(pinmap::CARD_POWER_SWITCH);
                    card.switch_problem = Some(format!("{switch}, the card's power switch, was not set low ({error}): R4 holds it on"));
                }
            }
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
        if let Some(problem) = &self.slot_problem {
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

    /// `card test`: write a file of `size_mb` megabytes, rounded up to whole
    /// 32 KB pieces, in pieces of 32 KB or the longest the heap gives down to
    /// 4 KB ([`LEAST_PIECE_BYTES`]), read it back and check every byte, then
    /// remove it. `stop_when` is asked before each piece: an answer stops the
    /// test, with that answer as the reason. Refused `busy` when the RAM the
    /// DMA reaches has no 4 KB in one piece, before the card is touched:
    /// never an end of the program.
    pub fn test(&mut self, size_mb: u32, stop_when: &dyn Fn() -> Option<String>) -> Result<TestResult, TestRefusal> {
        if self.handle.is_null() || self.state != State::Mounted {
            return Err(("card_error", "no card mounted".to_string()));
        }
        if size_mb == 0 || size_mb > LARGEST_TEST_MB {
            return Err(("card_error", format!("size_mb takes 1 to {LARGEST_TEST_MB}")));
        }
        let bytes = (size_mb as u64 * MEGABYTE).div_ceil(PIECE_BYTES as u64) * PIECE_BYTES as u64;
        // **The piece, asked of the heap first** (crate::placement,
        // `DmaBlock`): the longest of 32, 16, 8 and 4 KB of the RAM the DMA
        // reaches that is free in one piece, or `busy`, the caller adding what
        // the heap holds -- before the card is asked anything, not even its
        // free space, which FatFs may count by reading the FAT.
        let mut storage = match DmaBlock::longest(PIECE_BYTES, LEAST_PIECE_BYTES) {
            Some(block) => block,
            None => {
                return Err(("busy", dma_memory::no_piece_words(LEAST_PIECE_BYTES, "the test's buffer")));
            }
        };
        // The block is freed on these early returns as on every other: it is
        // dropped when `storage` goes out of scope, as the function returns.
        match read_space() {
            Ok(space) if space.free_bytes >= bytes + MEGABYTE => {}
            Ok(space) => {
                return Err(("card_error", format!("{} MB free, the test needs {}", space.free_bytes / MEGABYTE, bytes / MEGABYTE + 1)));
            }
            Err(error) => return Err(("card_error", format!("the free space was not read: {error}"))),
        }
        let piece_bytes = storage.length();
        // Every length the heap may give divides 32 KB, so the bytes are a
        // whole number of pieces of it.
        let pieces = bytes / piece_bytes as u64;
        let piece = storage.bytes_mut();

        let test_path = path(TEST_FILE);
        // A test cut short by a reset may have left its file.
        let _ = fs::remove_file(&test_path);

        let outcome = match write_pieces(&test_path, piece, pieces, stop_when) {
            Ok(writing) => match read_pieces(&test_path, piece, pieces, stop_when) {
                Ok(reading) => Ok(TestResult {
                    piece_bytes,
                    write_mb_per_s: rate(bytes, writing.seconds),
                    longest_write_ms: writing.longest_ms,
                    read_mb_per_s: rate(bytes, reading.seconds),
                }),
                Err(error) => Err(("card_error", format!("reading back: {error}"))),
            },
            Err(error) => Err(("card_error", format!("writing: {error}"))),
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
        if let Some(problem) = &self.slot_problem {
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
        // The same from the two memories malloc() reaches that the card's
        // DMA does not ("Buffers the DMA cannot take", above). Their buffers
        // are counted as any job's are, and the count is how the probe sees
        // that the buffer check copied them; but they are the probe's own
        // test buffers, not memory the heap gave a job, so the job's counts
        // go back to what they were and the job says no `event kind=card` of
        // them.
        let rerouted_before = REROUTED.load(Ordering::Acquire);
        let first_before = REROUTED_FIRST.load(Ordering::Acquire);
        let outside = [(sys::MALLOC_CAP_RTCRAM, "LP RAM"), (sys::MALLOC_CAP_SPM, "TCM")];
        let mut found = None;
        for (caps, memory) in outside {
            if let Err(problem) = write_check_from(caps, memory) {
                found = Some(format!("mounted and answering, but a 512-byte file {problem}"));
                break;
            }
        }
        REROUTED.store(rerouted_before, Ordering::Release);
        REROUTED_FIRST.store(first_before, Ordering::Release);
        if let Some(problem) = found {
            return Some(problem);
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

/// **A file of the card**: std's own, as every file under [`MOUNT_POINT`] is.
/// report.rs opens its files by this name, so that crates/firmware_host's
/// stand-in, which notes where each read and write lands, takes its place on
/// the desktop; a type alias, `type`, is only another name, and costs nothing.
pub type CardFile = File;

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
        // ESP-IDF's alignment rule and the memory too: a buffer outside
        // what the DMA reaches goes through the driver's buffer ("Buffers the
        // DMA cannot take", above).
        check_buffer_alignment: Some(card_check_buffer),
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
/// card half powered. Nothing, with no power switch in pinmap.rs: the card's power cannot be cut.
fn power_cycle() -> Result<(), EspError> {
    // A guard clause: no switch, no cycle.
    if pinmap::CARD_POWER_SWITCH.is_none() {
        return Ok(());
    }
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
/// command to the card, from the thread that reads or writes it: the card's
/// own, or web.rs's download thread, which reads the card while no job holds
/// it. A failed transfer with data is kept for the card's own thread alone
/// ([`remember_failed_transfer`]).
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
        remember_failed_transfer(command, sys::ESP_ERR_TIMEOUT);
        return sys::ESP_ERR_TIMEOUT;
    }
    if result != sys::ESP_OK && has_data {
        remember_failed_transfer(command, result);
    }
    result
}

/// **The host's buffer check**: whether ESP-IDF's SD driver may give the
/// buffer to the DMA as it is. `false` sends it through the driver's own DMA
/// buffer instead (HOST_FLAG_ALLOC_ALIGNED_BUF), a sector at a time, copied
/// before a write and after a read: sdmmc_read_sectors and
/// sdmmc_write_sectors (sdmmc/sdmmc_cmd.c) ask this for every transfer
/// FatFs makes, its window's, its file buffers' and a caller's whole sectors
/// alike.
///
/// **ESP-IDF's own check first**, which asks the 64-byte cache line of the
/// address and of the length; **then the memory, which ESP-IDF 5.5.5 never
/// asks**: both ends of the buffer in the internal RAM the DMA reaches, or
/// both in PSRAM ([`dma_memory::dma_takes`]), so that `esp_cache_msync`,
/// which the driver calls before the transfer, always takes it ("Buffers the
/// DMA cannot take", above). ESP-IDF 5.5.6's check asks the same.
///
/// A buffer ESP-IDF would have sent as it is, and this does not, is counted
/// for the `event kind=card` that [`spawn`] says after the job, when it is
/// the card's own thread that gave it ([`on_card_thread`]): a download's
/// buffers are copied the same way, but not counted in a job's line.
///
/// `unsafe extern "C"`: C's calling convention, for ESP-IDF's function
/// pointer; `unsafe` because it hands a raw pointer on. It only reads the
/// pointer's value, never the memory behind it, and runs on the thread that
/// reads or writes the card, the card's own or web.rs's download thread,
/// before the driver's lock is taken.
unsafe extern "C" fn card_check_buffer(slot: i32, buffer: *const c_void, size: usize) -> bool {
    // A guard clause: not on cache lines, the driver copies it whatever
    // memory it lies in.
    if !sys::sdmmc_host_check_buffer_alignment(slot, buffer, size) {
        return false;
    }
    let start = buffer as usize;
    match dma_memory::dma_takes(start, size) {
        true => true,
        false => {
            // Counted for the card's own jobs alone, whose line it is.
            if on_card_thread() {
                // `compare_exchange` stores the address only while none is
                // kept: the job's first such buffer is the one named.
                let _ = REROUTED_FIRST.compare_exchange(0, start, Ordering::AcqRel, Ordering::Acquire);
                REROUTED.fetch_add(1, Ordering::AcqRel);
            }
            false
        }
    }
}

/// **Buffers of the running job that [`card_check_buffer`] sent through the
/// driver's buffer** although ESP-IDF's own check passed them, and the first
/// one's address; both set back to 0 as each job begins ([`spawn`]), and
/// counted on the card's own thread alone. Atomics, as a `static` may only
/// change through them or a lock.
static REROUTED: AtomicU32 = AtomicU32::new(0);
static REROUTED_FIRST: AtomicUsize = AtomicUsize::new(0);

/// **The card thread's FreeRTOS task**, as a number, kept as the thread
/// starts ([`spawn`]); 0 before. Each ESP-IDF thread, std's too, is a
/// FreeRTOS task, and its handle is the one cheap name that asks no lock
/// and no allocation inside the SD driver's calls.
static CARD_TASK: AtomicUsize = AtomicUsize::new(0);

/// **Whether the caller is the card's own thread**, whose jobs the counts and
/// the failed transfer are for; `false` for web.rs's download thread, which
/// reads the card through the same host while no job holds it.
fn on_card_thread() -> bool {
    // SAFETY: FreeRTOS's question about the task that asks it, with no
    // argument and nothing changed; `as usize` keeps the pointer's value as
    // a number, which is all that is compared.
    let current = unsafe { sys::xTaskGetCurrentTaskHandle() } as usize;
    current != 0 && current == CARD_TASK.load(Ordering::Acquire)
}

/// **A transfer with data that failed**: its command, its buffer, ESP-IDF's
/// error. Plain values, so `Copy`.
#[derive(Clone, Copy, Debug)]
struct FailedTransfer {
    opcode: u32,
    address: usize,
    /// The bytes the card was to send or take, and the length of the buffer
    /// the cache sync was asked for: the same but for the driver's own buffer.
    length: usize,
    buffer_length: usize,
    reading: bool,
    error: sys::esp_err_t,
}

/// **The running job's first failed transfer**, kept until the next job
/// begins ([`spawn`]) or [`take_failed_transfer`] takes it: the first, as a
/// failed write is followed by the driver's own status and count commands,
/// whose failures would only hide its cause. The card's own thread's alone:
/// a download's failed read is the download's to answer, and is never a
/// job's.
static FAILED_TRANSFER: Mutex<Option<FailedTransfer>> = Mutex::new(None);

/// The failed transfer's lock, taken when poisoned too: plain values a panic
/// cannot leave half-built, as [`lock`]'s.
fn failed_transfer() -> MutexGuard<'static, Option<FailedTransfer>> {
    match FAILED_TRANSFER.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// Keep a failed transfer, unless the job has one already or the transfer is
/// not the card's own thread's ([`on_card_thread`]). `datalen` is what the
/// card was to send or take, `buflen` what the driver syncs; `SCF_CMD_READ`
/// in its flags marks a read (sd_protocol_types.h).
fn remember_failed_transfer(command: &sys::sdmmc_command_t, error: sys::esp_err_t) {
    // A guard clause: a download's transfer is never a job's.
    if !on_card_thread() {
        return;
    }
    let mut kept = failed_transfer();
    if kept.is_some() {
        return;
    }
    *kept = Some(FailedTransfer {
        opcode: command.opcode,
        address: command.data as usize,
        length: command.datalen,
        buffer_length: command.buflen,
        reading: command.flags & sys::SCF_CMD_READ as i32 != 0,
        error,
    });
}

/// **The running job's first failed transfer, in words**, taken: its
/// command, its length, its buffer's address and the memory there, and
/// ESP-IDF's error, for the `warning card` that says why a job's write
/// failed (crate::journal); `None` when no transfer failed. Any thread may
/// take it, the main loop too when a save never came back.
pub fn take_failed_transfer() -> Option<String> {
    let taken = failed_transfer().take();
    match taken {
        Some(transfer) => Some(dma_memory::failed_transfer_words(
            transfer.opcode,
            transfer.address,
            transfer.length,
            transfer.buffer_length,
            transfer.reading,
            &error_name(transfer.error),
        )),
        None => None,
    }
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
///
/// Nothing, with no power switch in pinmap.rs; [`Card::new`] says so.
fn hold_power_on() -> Result<(), EspError> {
    // A guard clause, which also gives the mask below a number that is never
    // -1: a shift by a constant -1 would not compile.
    let Some(switch) = pinmap::CARD_POWER_SWITCH else {
        return Ok(());
    };
    let config = sys::gpio_config_t {
        // A mask of pins, one bit each: GPIO45 alone.
        pin_bit_mask: 1u64 << switch,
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
            let at = index * piece.len() as u64 + offset as u64;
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

/// **The probe's write again, from memory the card's DMA cannot take**: a
/// 512-byte buffer on a cache line in the memory `caps` names, the LP RAM or
/// the TCM, as malloc() hands them out once internal RAM is short. FatFs
/// writes its one whole sector straight from it and reads it back straight
/// into it, so each way the SD driver gets this very buffer, and must copy it
/// through its own ([`card_check_buffer`]): without that check, ESP-IDF 5.5.5
/// sends it to the DMA as it is, and the write fails, "invalid addr or null
/// pointer". **A file that reads back is not enough**: the buffer must also
/// have been counted as copied ([`REROUTED`]), or the probe no longer tests
/// the check -- FatFs copying the bytes into a buffer of its own first, say.
/// A piece the heap gave from memory the DMA does take would need no copy,
/// and is not asked for one. Runs on the card's thread, as the probe does,
/// so its buffers are counted; [`Card::probe`] puts the job's counts back
/// afterwards. Nothing is checked when that memory has no 512 bytes free
/// just now. The error, if any, reads after "a 512-byte file".
fn write_check_from(caps: u32, memory: &str) -> Result<(), String> {
    let mut piece = match HeapPiece::allocate(SECTOR_BYTES, caps) {
        Some(piece) => piece,
        None => return Ok(()),
    };
    let bytes = piece.bytes();
    let address = bytes.as_ptr() as usize;
    // Whether the buffer check must copy this piece: `false` only were the
    // heap to give these capabilities from memory the DMA takes.
    let outside = !dma_memory::dma_takes(address, SECTOR_BYTES);
    // Piece 1's pattern, not the stack's piece 0, so that a read that
    // missed this buffer cannot pass on the other file's bytes.
    fill(bytes, 1);
    let probe_path = path(PROBE_FILE);
    let rerouted_before = REROUTED.load(Ordering::Acquire);
    let outcome = write_and_read_in_place(&probe_path, bytes);
    let rerouted = REROUTED.load(Ordering::Acquire).wrapping_sub(rerouted_before);
    let _ = fs::remove_file(&probe_path);
    match outcome {
        // A guard on the match arm: read back, but never copied.
        Ok(true) if outside && rerouted == 0 => Err(format!(
            "written from {memory} at 0x{address:08X} read back, but never went through the card's buffer check, \
             which the probe is there to test"
        )),
        Ok(true) => Ok(()),
        Ok(false) => Err(format!("written from {memory} read back differently")),
        // The failed transfer's words after the error: the buffer's address and its memory, and
        // ESP-IDF's error, the facts that name a buffer the card could not be given.
        Err(error) => match take_failed_transfer() {
            Some(transfer) => Err(format!("written from {memory} could not be written and read back: {error}; {transfer}")),
            None => Err(format!("written from {memory} could not be written and read back: {error}")),
        },
    }
}

/// Write a file from `buffer`, sync it and close it; then clear the buffer,
/// read the file back into it, and say whether it holds piece 1's pattern
/// again ([`fill`]).
fn write_and_read_in_place(file_path: &str, buffer: &mut [u8]) -> io::Result<bool> {
    // The braces end the file's life, and so close it, before the read.
    {
        let mut file = File::create(file_path)?;
        file.write_all(buffer)?;
        file.sync_all()?;
    }
    buffer.fill(0);
    let mut file = File::open(file_path)?;
    file.read_exact(buffer)?;
    Ok(first_difference(buffer, 1).is_none())
}

/// **A piece of heap memory of the capabilities asked for**, on a 64-byte
/// cache line, zeroed, freed when the value is dropped: the probe's buffer in
/// the LP RAM or the TCM, which a `Vec` cannot ask for, as std's allocator is
/// malloc() (crate::psram's `Block` is the same for PSRAM).
struct HeapPiece {
    start: core::ptr::NonNull<u8>,
    length: usize,
}

impl HeapPiece {
    /// `length` bytes from the heap's regions that have `caps`; `None` when
    /// none has that much free.
    fn allocate(length: usize, caps: u32) -> Option<HeapPiece> {
        // SAFETY: a plain allocation, its result checked below; zeroed,
        // as a slice over memory never written is not allowed in Rust.
        let pointer = unsafe { sys::heap_caps_aligned_calloc(CACHE_LINE_BYTES, 1, length, caps) };
        // `NonNull::new` is `None` for a null pointer: nothing free there.
        match core::ptr::NonNull::new(pointer as *mut u8) {
            Some(start) => Some(HeapPiece { start, length }),
            None => None,
        }
    }

    /// The bytes.
    fn bytes(&mut self) -> &mut [u8] {
        // SAFETY: `start` points at `length` zeroed bytes this value owns,
        // and `&mut self` makes this the only borrow while the slice lives.
        unsafe { core::slice::from_raw_parts_mut(self.start.as_ptr(), self.length) }
    }
}

impl Drop for HeapPiece {
    fn drop(&mut self) {
        // SAFETY: the pointer came from heap_caps_aligned_calloc, and this
        // is its only owner; `heap_caps_free` frees aligned blocks too.
        unsafe { sys::heap_caps_free(self.start.as_ptr() as *mut c_void) }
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

/// **An `event kind=card` line when the job just run gave the card buffers
/// its DMA cannot take** ([`card_check_buffer`]): how many, and where the
/// first lay. Rare, and the proof on the board that a run's end hands the
/// card memory from the LP RAM or the TCM; nothing when there were none.
/// The job's own, with the `refresh_space` after it, or the boot's mount:
/// never a download's, and never the probe's test buffers ([`Card::probe`]).
fn say_rerouted() {
    let count = REROUTED.load(Ordering::Acquire);
    // A guard clause: the usual job, every buffer the DMA's.
    if count == 0 {
        return;
    }
    let first = REROUTED_FIRST.load(Ordering::Acquire);
    lines::say!("event time_us={} kind=card text={}", lines::now_us(), dma_memory::rerouted_words(count, first));
}

/// Start the card's thread: it powers the slot, mounts the card, publishes
/// what it found, then runs the jobs it is sent, one at a time, for as long
/// as the firmware runs. VO4's peripheral is moved into the thread, which
/// makes the [`Card`] there.
///
/// **On core 0, the system's** (crate::cores), at pthread's default priority,
/// on an internal stack, as it reads the card (crate::placement, "Threads on
/// PSRAM stacks"): the mount installs the SDMMC host's driver there, and with
/// it the host's interrupt, which the C6's SDIO link shares (the module's
/// notes, "The shared host"). `None` when it did not start, with the `card`
/// warning saying why. The card's pins are pinmap.rs's: [`Card::new`] checks
/// them on the thread, and a card that cannot be mounted says why in its state.
///
/// The `card` line comes when the mount has ended (console::Stand::pass).
pub fn spawn(io_supply: LDO4<'static, Adjustable>) -> Option<Jobs> {
    match spawn_thread(io_supply) {
        Ok(jobs) => Some(jobs),
        Err(error) => {
            lines::warning("card", &format!("the card's thread did not start: {error}"));
            None
        }
    }
}

/// The thread itself, for [`spawn`]: why it did not start, in words.
fn spawn_thread(io_supply: LDO4<'static, Adjustable>) -> Result<Jobs, String> {
    let (sender, incoming) = channels::channel::<Job>();
    placement::spawn("card", c"card", STACK_BYTES, placement::DEFAULT_PRIORITY, cores::SYSTEM, Stack::Internal, move || {
        // This thread's task, first, so that the mount's transfers are
        // already its own ([`on_card_thread`]).
        // SAFETY: FreeRTOS's question about the task that asks it.
        let task = unsafe { sys::xTaskGetCurrentTaskHandle() } as usize;
        CARD_TASK.store(task, Ordering::Release);
        let mut card = Card::new(io_supply);
        card.mount();
        // The mount and its free-space scan are counted as a job is.
        say_rerouted();
        publish(&card);
        // A `for` over a Receiver waits for each job in turn, and ends
        // only when every `Jobs` has been dropped.
        for job in incoming {
            // Each job's own record: a failed transfer, and the buffers
            // sent round, are said for the job that made them. A failed
            // transfer of the boot's mount, or of `refresh_space`'s, is
            // cleared here unsaid: the mount says its failure as the
            // card's state, which [`publish`] carries, and
            // `refresh_space` reads nothing from the card once the
            // mount's scan is done, a failure leaving the last count.
            *failed_transfer() = None;
            REROUTED.store(0, Ordering::Release);
            REROUTED_FIRST.store(0, Ordering::Release);
            job(&mut card);
            card.refresh_space();
            // After `refresh_space`, so that its transfers, too, are said
            // with the job's.
            say_rerouted();
            publish(&card);
        }
    })?;
    Ok(Jobs { sender })
}
