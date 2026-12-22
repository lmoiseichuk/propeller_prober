//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **Where on the ESP32-P4 the card's DMA may take a buffer as it is**, and the words that say
//! where a buffer lies: the address map of ESP-IDF v5.5.5's headers, as plain arithmetic.
//!
//! ## Why the card needs it
//!
//! Before each transfer with data, ESP-IDF's SD driver writes the buffer's cache lines back to
//! memory with `esp_cache_msync` (esp_driver_sdmmc/src/sdmmc_transaction.c, 141-147), and that
//! call takes only two ranges (hal/esp32p4/include/hal/cache_ll.h,
//! `cache_ll_vaddr_to_cache_level_id`): the internal RAM, L2MEM, 0x4FF00000 to 0x4FFC0000, and
//! the cached window of flash and PSRAM, 0x40000000 to 0x4C000000. Anything else it refuses,
//! "invalid addr or null pointer", and the transfer fails with ESP_ERR_INVALID_ARG before a
//! command reaches the card.
//!
//! **malloc() reaches two other memories on this chip**: the LP RAM at 0x50108000 and the TCM
//! at 0x30100000, both in the heap as internal RAM fit for any allocation, but not for DMA
//! (heap/port/esp32p4/memory_layout.c, the RTCRAM and SPM types). The heap hands them out once
//! L2MEM cannot answer a request -- at a run's end, when internal RAM is short -- and a Rust
//! `String` or `Vec` given to `std::fs` then lands there. FatFs writes a buffer's whole sectors
//! straight from it, and reads them straight into it, and ESP-IDF 5.5.5 hands such a buffer to
//! the DMA as it is whenever its address and length fall on 64-byte lines
//! (esp_driver_sdmmc/src/sdmmc_host.c, `sdmmc_host_check_buffer_alignment`, which looks at
//! nothing else). How often that is depends on the buffer: a `String` or a `Vec` one time in
//! sixteen, as the heap aligns to 4 bytes; every time for a buffer made to start on a line,
//! as drivers/card.rs's `DmaPiece` is, which `file get` reads into; and FatFs's own scratch
//! buffer for clearing a folder's new cluster, malloc()'s too, one time in sixteen, but of up
//! to 32 KB written in one go. ESP-IDF 5.5.6 checks the memory too; drivers/card.rs gives
//! 5.5.5 the same check, from [`dma_takes`], so that any such buffer goes through the driver's
//! own DMA buffer instead.
//!
//! Plain arithmetic with no ESP-IDF, so crates/firmware_host compiles this file on the desktop
//! and tests it there; drivers/card.rs checks at compile time that its ranges are ESP-IDF's.

/// **A range of addresses**, from `low` up to, but not including, `high`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Span {
    pub low: usize,
    pub high: usize,
}

impl Span {
    /// Whether `address` lies in the range.
    pub fn holds(&self, address: usize) -> bool {
        address >= self.low && address < self.high
    }
}

/// **The internal RAM, L2MEM, which the DMA reaches**: soc/esp32p4/include/soc/soc.h's
/// `SOC_DMA_LOW` and `SOC_DMA_HIGH`, which are also the cache sync's first range,
/// ext_mem_defs.h's `SOC_IRAM0_ADDRESS_LOW` and `_HIGH`. The heap's own part of it begins higher
/// and ends lower: the top is the L2 cache's.
pub const INTERNAL_DMA: Span = Span { low: 0x4FF0_0000, high: 0x4FFC_0000 };

/// **PSRAM's window**: soc.h's `SOC_EXTRAM_LOW` and `SOC_EXTRAM_HIGH`, of which the board's
/// 32 MB fill the first half. The SD host's DMA reaches it on the P4 (soc_caps.h,
/// `SOC_SDMMC_PSRAM_DMA_CAPABLE`), and the cache sync takes it.
pub const PSRAM: Span = Span { low: 0x4800_0000, high: 0x4C00_0000 };

/// **Flash's window**, read through the cache: ext_mem_defs.h's `SOC_IRAM_FLASH_ADDRESS_LOW`
/// and `_HIGH`, where `include_bytes!` data and the firmware's constants live.
pub const FLASH: Span = Span { low: 0x4000_0000, high: 0x4400_0000 };

/// **The cache sync's second range**: flash's window, the gap after it and PSRAM's, one range
/// to cache_ll.h (`SOC_DRAM_FLASH_ADDRESS_LOW` to `SOC_DRAM_PSRAM_ADDRESS_HIGH`).
pub const CACHED_EXTERNAL: Span = Span { low: 0x4000_0000, high: 0x4C00_0000 };

/// **The LP RAM**, 32 KB: soc.h's `SOC_RTC_DRAM_LOW` and `SOC_RTC_DRAM_HIGH`. In the heap
/// (`CONFIG_ESP_SYSTEM_ALLOW_RTC_FAST_MEM_AS_HEAP`, ESP-IDF's default), for malloc() too.
pub const LP_RAM: Span = Span { low: 0x5010_8000, high: 0x5011_0000 };

/// **The TCM**, 8 KB beside the core: memory_layout.c's SPM region, always in the heap, for
/// malloc() too.
pub const TCM: Span = Span { low: 0x3010_0000, high: 0x3010_2000 };

/// **L2MEM again, past the cache**: hal/esp32p4/include/hal/cache_ll.h's
/// `CACHE_LL_L2MEM_NON_CACHE_ADDR`, the internal RAM's address plus 0x40000000.
pub const UNCACHED_INTERNAL: Span = Span { low: 0x8FF0_0000, high: 0x8FFC_0000 };

/// **Which memory an address lies in**, as far as the card's DMA and the cache sync care.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    /// L2MEM: the DMA reaches it and the cache sync takes it.
    InternalDma,
    /// PSRAM: the same.
    Psram,
    /// Flash, mapped through the cache: the cache sync takes it, the DMA is not given it here.
    Flash,
    /// The LP RAM: internal, in malloc()'s reach, out of the DMA's and the cache sync's.
    LpRam,
    /// The TCM: the same.
    Tcm,
    /// L2MEM through its uncached alias: no cache to sync, and the cache sync refuses it.
    UncachedInternal,
    /// None of these: no memory the heap or the firmware's data ever use.
    Elsewhere,
}

/// **The memory that `address` lies in.**
pub fn place(address: usize) -> Place {
    if INTERNAL_DMA.holds(address) {
        return Place::InternalDma;
    }
    if PSRAM.holds(address) {
        return Place::Psram;
    }
    if FLASH.holds(address) {
        return Place::Flash;
    }
    if LP_RAM.holds(address) {
        return Place::LpRam;
    }
    if TCM.holds(address) {
        return Place::Tcm;
    }
    if UNCACHED_INTERNAL.holds(address) {
        return Place::UncachedInternal;
    }
    Place::Elsewhere
}

impl Place {
    /// **The memory in words**, for a line that names where a buffer lay.
    pub fn words(&self) -> &'static str {
        match self {
            Place::InternalDma => "internal RAM the DMA reaches",
            Place::Psram => "PSRAM",
            Place::Flash => "flash, through the cache",
            Place::LpRam => "LP RAM, internal but out of the DMA's and the cache sync's reach",
            Place::Tcm => "TCM, internal but out of the DMA's and the cache sync's reach",
            Place::UncachedInternal => "internal RAM through its uncached alias, out of the cache sync's reach",
            Place::Elsewhere => "no memory the heap gives",
        }
    }
}

/// **The address of a buffer's last byte**; `None` for an empty buffer, or one that would run
/// past the end of the address space.
pub fn last_byte(start: usize, length: usize) -> Option<usize> {
    // A guard clause: an empty buffer has no last byte.
    if length == 0 {
        return None;
    }
    // `checked_add` answers `None` where the sum would wrap round.
    start.checked_add(length - 1)
}

/// **Whether `esp_cache_msync` takes the buffer**: its first and last byte both in L2MEM, or both
/// in the window of flash and PSRAM, as cache_ll.h's `cache_ll_vaddr_to_cache_level_id` decides;
/// esp_cache_msync.c refuses an address sum that wraps before it asks. An empty buffer is
/// answered `false`: no transfer has one.
pub fn cache_sync_takes(start: usize, length: usize) -> bool {
    let last = match last_byte(start, length) {
        Some(last) => last,
        None => return false,
    };
    if INTERNAL_DMA.holds(start) && INTERNAL_DMA.holds(last) {
        return true;
    }
    CACHED_EXTERNAL.holds(start) && CACHED_EXTERNAL.holds(last)
}

/// **Whether the card's DMA may take the buffer as it is**: its first and last byte both in
/// L2MEM, or both in PSRAM, as ESP-IDF 5.5.6's `sdmmc_dma_accessible` asks of both ends. Both
/// memories are ones the cache sync takes too. Anything else -- the LP RAM, the TCM, flash, a
/// buffer across two memories -- goes through the SD driver's own buffer. Alignment is not
/// asked here: ESP-IDF's own check answers that, and drivers/card.rs asks it first.
pub fn dma_takes(start: usize, length: usize) -> bool {
    let last = match last_byte(start, length) {
        Some(last) => last,
        None => return false,
    };
    match (place(start), place(last)) {
        (Place::InternalDma, Place::InternalDma) => true,
        (Place::Psram, Place::Psram) => true,
        _ => false,
    }
}

/// **A card command's name**, for the words: CMD17 and CMD18 read, CMD24 and CMD25 write.
pub fn command_name(opcode: u32) -> String {
    match opcode {
        17 => "CMD17, a one-sector read".to_string(),
        18 => "CMD18, a read of several sectors".to_string(),
        24 => "CMD24, a one-sector write".to_string(),
        25 => "CMD25, a write of several sectors".to_string(),
        other => format!("CMD{other}"),
    }
}

/// **A failed transfer in words**, for the `warning card` line of the job it failed in: the
/// command, its length, its buffer's address, the memory there, whether the cache sync takes
/// the buffer, and ESP-IDF's error, such as "the card's first failed transfer: CMD25, a write of
/// several sectors, 3072 bytes from 0x501089C0, in LP RAM, internal but out of the DMA's and
/// the cache sync's reach, which the cache sync refuses: ESP_ERR_INVALID_ARG". `length` is what
/// the card was to send or take, `buffer_length` what the driver syncs, the same but for the
/// driver's own buffer, which it syncs whole.
pub fn failed_transfer_words(opcode: u32, address: usize, length: usize, buffer_length: usize, reading: bool, error: &str) -> String {
    let direction = match reading {
        true => "into",
        false => "from",
    };
    let sync = match cache_sync_takes(address, buffer_length) {
        true => "",
        false => ", which the cache sync refuses",
    };
    format!(
        "the card's first failed transfer: {}, {length} bytes {direction} 0x{address:08X}, in {}{sync}: {error}",
        command_name(opcode),
        place(address).words(),
    )
}

/// **Buffers sent round through the driver's own buffer, in words**, for the `event kind=card`
/// line after the job that gave them: how many, and where the first lay.
pub fn rerouted_words(count: u32, first_address: usize) -> String {
    let memory = place(first_address).words();
    match count {
        1 => format!(
            "a buffer given to the card lay where its DMA cannot take it, at 0x{first_address:08X}, in {memory}: \
             copied through the SD driver's own buffer"
        ),
        many => format!(
            "{many} buffers given to the card lay where its DMA cannot take them, the first at 0x{first_address:08X}, \
             in {memory}: copied through the SD driver's own buffer"
        ),
    }
}
