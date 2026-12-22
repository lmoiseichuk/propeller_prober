//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's drivers/dma_memory.rs on the desktop**: where on the ESP32-P4 ESP-IDF's
//! `esp_cache_msync` takes a buffer and where it refuses one, "invalid addr or null pointer";
//! where the card's DMA may take one as it is; and the heap's regions of the board's own boot
//! against both. The rule the card's buffer check stands on is the last test's: every buffer the
//! check lets through, the cache sync takes.

use firmware_host::dma_memory::{
    cache_sync_takes, dma_takes, failed_transfer_words, last_byte, longer_worth_asking, longest_of,
    no_piece_words, place, rerouted_words, smaller_piece, Place, CACHED_EXTERNAL, FLASH,
    INTERNAL_DMA, LP_RAM, PSRAM, TCM, UNCACHED_INTERNAL,
};

/// A sector, as the card's transfers count them.
const SECTOR: usize = 512;

/// **The heap's regions as the board's boot printed them** (`heap_init: At <address> len
/// <length>`, ESP-IDF v5.5.5 with this firmware's sdkconfig): L2MEM's three, then the LP RAM's
/// and the TCM's, which malloc() reaches too once L2MEM cannot answer.
const L2MEM_REGIONS: [(usize, usize); 3] = [
    (0x4FF1_DC40, 0x0001_D380),
    (0x4FF3_AFC0, 0x0000_4BF0),
    (0x4FF4_0000, 0x0006_0000),
];
const LP_RAM_REGION: (usize, usize) = (0x5010_808C, 0x0000_7F74);
const TCM_REGION: (usize, usize) = (0x3010_0070, 0x0000_1F90);

/// The first and the last 64-byte aligned buffer of `length` bytes inside a region.
fn first_and_last(region: (usize, usize), length: usize) -> [usize; 2] {
    let (start, size) = region;
    let first = (start + 63) & !63;
    let last = (start + size - length) & !63;
    assert!(
        first >= start && last + length <= start + size,
        "no aligned buffer of {length} bytes in the region"
    );
    [first, last]
}

// --- the cache sync's rule ------------------------------------------------------------------------
//
// The addresses below are written out, as ESP-IDF v5.5.5's headers give them, and never taken from
// dma_memory.rs's own constants: a bound moved there then fails here, on the desktop, and not only
// at the firmware's compile-time asserts. L2MEM is 0x4FF00000 to 0x4FFC0000 (soc.h's `SOC_DMA_LOW`
// and `_HIGH`, ext_mem_defs.h's `SOC_IRAM0_ADDRESS_LOW` and `_HIGH`); flash's window 0x40000000 to
// 0x44000000 and PSRAM's 0x48000000 to 0x4C000000, one range to cache_ll.h; the LP RAM 0x50108000
// to 0x50110000; the TCM 0x30100000 to 0x30102000; L2MEM's uncached alias 0x8FF00000 on.

#[test]
fn the_cache_sync_takes_internal_ram_flash_and_psram() {
    assert!(cache_sync_takes(0x4FF0_0000, SECTOR));
    assert!(cache_sync_takes(0x4FFB_FE00, SECTOR));
    assert!(cache_sync_takes(0x4000_0000, SECTOR));
    assert!(cache_sync_takes(0x4800_0000, SECTOR));
    assert!(cache_sync_takes(0x4BFF_FE00, SECTOR));
    // The gap between flash's window and PSRAM's is in the same range of cache_ll.h's.
    assert!(cache_sync_takes(0x4600_0000, SECTOR));
}

#[test]
fn the_cache_sync_refuses_the_lp_ram_the_tcm_and_the_uncached_alias() {
    assert!(!cache_sync_takes(0x5010_8000, SECTOR));
    assert!(!cache_sync_takes(0x5010_FE00, SECTOR));
    assert!(!cache_sync_takes(0x3010_0000, SECTOR));
    assert!(!cache_sync_takes(0x3010_1E00, SECTOR));
    assert!(!cache_sync_takes(0x8FF0_0000, SECTOR));
    // Just below each of its ranges, and just past them.
    assert!(!cache_sync_takes(0x3FFF_FE00, SECTOR));
    assert!(!cache_sync_takes(0x4C00_0000, SECTOR));
    assert!(!cache_sync_takes(0x4FEF_FE00, SECTOR));
    assert!(!cache_sync_takes(0x4FFC_0000, SECTOR));
}

#[test]
fn the_cache_sync_refuses_a_buffer_across_the_end_of_a_range() {
    // Its first byte in the range, its last past it: cache_ll.h asks of both.
    assert!(!cache_sync_takes(0x4FFB_FFC0, SECTOR));
    assert!(!cache_sync_takes(0x4BFF_FFC0, SECTOR));
    // Its first byte before the range, its last in it.
    assert!(!cache_sync_takes(0x4FEF_FFC0, SECTOR));
    assert!(!cache_sync_takes(0x3FFF_FFC0, SECTOR));
    // Exactly to the end is inside: the last byte is the range's last. One byte more is not.
    assert!(cache_sync_takes(0x4FFB_FE00, SECTOR));
    assert!(cache_sync_takes(0x4FFB_FFC0, 64));
    assert!(!cache_sync_takes(0x4FFB_FFC0, 65));
    assert!(cache_sync_takes(0x4BFF_FFC0, 64));
    assert!(!cache_sync_takes(0x4BFF_FFC0, 65));
    // The first line past each range, and the last before it.
    assert!(!cache_sync_takes(0x4FFC_0000, 64));
    assert!(!cache_sync_takes(0x4C00_0000, 64));
    assert!(!cache_sync_takes(0x4FEF_FFC0, 64));
    assert!(!cache_sync_takes(0x3FFF_FFC0, 64));
    // To the byte: a buffer from the last byte before a range into it.
    assert!(!cache_sync_takes(0x4FEF_FFFF, 2));
    assert!(!cache_sync_takes(0x3FFF_FFFF, 2));
    assert!(cache_sync_takes(0x4FF0_0000, 1));
    assert!(cache_sync_takes(0x4000_0000, 1));
}

#[test]
fn an_empty_or_wrapping_buffer_has_no_last_byte() {
    assert_eq!(last_byte(0x4FF0_0000, 0), None);
    assert_eq!(last_byte(usize::MAX, 2), None);
    assert_eq!(last_byte(0x4FF0_0000, 1), Some(0x4FF0_0000));
    assert_eq!(last_byte(0x4FF0_0000, SECTOR), Some(0x4FF0_01FF));
    assert!(!cache_sync_takes(0x4FF0_0000, 0));
    assert!(!dma_takes(0x4FF0_0000, 0));
    assert!(!dma_takes(usize::MAX - 10, SECTOR));
}

// --- the DMA's rule -------------------------------------------------------------------------------

#[test]
fn the_dma_takes_internal_ram_and_psram_alone() {
    assert!(dma_takes(0x4FF0_0000, SECTOR));
    assert!(dma_takes(0x4FFB_FE00, SECTOR));
    assert!(dma_takes(0x4800_0000, 32 * 1024));
    assert!(dma_takes(0x4BFF_FE00, SECTOR));
    // Flash the cache sync takes, but the card is never given it here.
    assert!(cache_sync_takes(0x4000_0000, SECTOR));
    assert!(!dma_takes(0x4000_0000, SECTOR));
    assert!(!dma_takes(0x5010_8000, SECTOR));
    assert!(!dma_takes(0x3010_0000, SECTOR));
    assert!(!dma_takes(0x8FF0_0000, SECTOR));
}

#[test]
fn the_dma_refuses_a_buffer_across_two_memories_or_past_one() {
    assert!(!dma_takes(0x4FFB_FFC0, SECTOR));
    assert!(!dma_takes(0x4BFF_FFC0, SECTOR));
    assert!(!dma_takes(0x4FEF_FFC0, SECTOR));
    // From the gap into PSRAM: the cache sync takes it as one range, the DMA does not.
    assert!(cache_sync_takes(0x47FF_FFC0, SECTOR));
    assert!(!dma_takes(0x47FF_FFC0, SECTOR));
    // The last line of each memory alone is still the memory's; one byte more is not, nor the
    // line just before PSRAM's.
    assert!(dma_takes(0x4FFB_FFC0, 64));
    assert!(!dma_takes(0x4FFB_FFC0, 65));
    assert!(dma_takes(0x4BFF_FFC0, 64));
    assert!(!dma_takes(0x4BFF_FFC0, 65));
    assert!(dma_takes(0x4800_0000, 64));
    assert!(!dma_takes(0x47FF_FFC0, 64));
    assert!(!dma_takes(0x4FEF_FFC0, 64));
    // To the byte, as the cache sync's.
    assert!(!dma_takes(0x4FEF_FFFF, 2));
    assert!(!dma_takes(0x47FF_FFFF, 2));
}

// --- the map against ESP-IDF's headers ---------------------------------------------------------------

#[test]
fn the_map_is_esp_idfs() {
    // The same addresses as the rules' tests, said once of the constants, so that a failure there
    // names the range that moved.
    assert_eq!(
        (INTERNAL_DMA.low, INTERNAL_DMA.high),
        (0x4FF0_0000, 0x4FFC_0000)
    );
    assert_eq!((PSRAM.low, PSRAM.high), (0x4800_0000, 0x4C00_0000));
    assert_eq!((FLASH.low, FLASH.high), (0x4000_0000, 0x4400_0000));
    assert_eq!(
        (CACHED_EXTERNAL.low, CACHED_EXTERNAL.high),
        (0x4000_0000, 0x4C00_0000)
    );
    assert_eq!((LP_RAM.low, LP_RAM.high), (0x5010_8000, 0x5011_0000));
    assert_eq!((TCM.low, TCM.high), (0x3010_0000, 0x3010_2000));
    assert_eq!(
        (UNCACHED_INTERNAL.low, UNCACHED_INTERNAL.high),
        (0x8FF0_0000, 0x8FFC_0000)
    );
}

// --- the board's heap ---------------------------------------------------------------------------

#[test]
fn every_l2mem_region_is_taken_by_both() {
    for region in L2MEM_REGIONS {
        for length in [SECTOR, 6 * SECTOR] {
            for start in first_and_last(region, length) {
                assert!(cache_sync_takes(start, length), "0x{start:08X}+{length}");
                assert!(dma_takes(start, length), "0x{start:08X}+{length}");
                assert_eq!(place(start), Place::InternalDma);
            }
        }
    }
}

#[test]
fn the_lp_ram_and_the_tcm_regions_are_refused_by_both() {
    for (region, expected) in [(LP_RAM_REGION, Place::LpRam), (TCM_REGION, Place::Tcm)] {
        for length in [SECTOR, 6 * SECTOR] {
            for start in first_and_last(region, length) {
                assert!(!cache_sync_takes(start, length), "0x{start:08X}+{length}");
                assert!(!dma_takes(start, length), "0x{start:08X}+{length}");
                assert_eq!(place(start), expected);
            }
        }
    }
}

#[test]
fn the_failed_write_was_refused_where_the_heap_put_it() {
    // An experiment's config.json is about 3.1 KB: FatFs writes its first six sectors, 3072
    // bytes, straight from the caller's String, and ESP-IDF 5.5.5 sends a String on a 64-byte
    // line to the DMA as it is. In the LP RAM, the cache sync refuses it before the command goes:
    // "invalid addr or null pointer", ESP_ERR_INVALID_ARG, the card still idle (status 0x900).
    let in_lp_ram = first_and_last(LP_RAM_REGION, 6 * SECTOR)[0];
    assert!(!cache_sync_takes(in_lp_ram, 6 * SECTOR));
    // The card's check now sends it through the driver's buffer instead.
    assert!(!dma_takes(in_lp_ram, 6 * SECTOR));
    // The same String in L2MEM went to the DMA as it is, and still does.
    let in_l2mem = first_and_last(L2MEM_REGIONS[0], 6 * SECTOR)[0];
    assert!(dma_takes(in_l2mem, 6 * SECTOR));
}

// --- the rule the card's check stands on -----------------------------------------------------------

#[test]
fn every_buffer_the_dma_takes_the_cache_sync_takes() {
    // Every 4 KB step of the 4 GB address space, at the lengths the card's transfers have: a
    // buffer the check lets through can never meet the cache sync's refusal.
    let lengths = [1, 64, SECTOR, 6 * SECTOR, 16 * SECTOR, 32 * 1024];
    let mut taken = 0u32;
    let mut start: usize = 0;
    while start <= 0xFFFF_F000 {
        for length in lengths {
            for offset in [0, 4096 - 64] {
                let address = start + offset;
                if dma_takes(address, length) {
                    taken += 1;
                    assert!(
                        cache_sync_takes(address, length),
                        "0x{address:08X}+{length}"
                    );
                }
            }
        }
        start += 4096;
    }
    // L2MEM's 768 KB and PSRAM's 64 MB windows, at each length: the scan did reach them.
    assert!(taken > 16_000, "only {taken} buffers taken");
}

// --- the words --------------------------------------------------------------------------------------

#[test]
fn a_failed_write_from_lp_ram_is_named_in_full() {
    let words = failed_transfer_words(25, 0x5010_89C0, 3072, 3072, false, "ESP_ERR_INVALID_ARG");
    assert_eq!(
        words,
        "the card's first failed transfer: CMD25, a write of several sectors, 3072 bytes from 0x501089C0, \
         in LP RAM, internal but out of the DMA's and the cache sync's reach, which the cache sync refuses: \
         ESP_ERR_INVALID_ARG"
    );
}

#[test]
fn a_failed_read_into_internal_ram_says_nothing_of_the_sync() {
    let words = failed_transfer_words(17, 0x4FF4_1000, 512, 512, true, "ESP_ERR_TIMEOUT");
    assert_eq!(
        words,
        "the card's first failed transfer: CMD17, a one-sector read, 512 bytes into 0x4FF41000, \
         in internal RAM the DMA reaches: ESP_ERR_TIMEOUT"
    );
}

#[test]
fn rerouted_buffers_are_counted_and_the_first_named() {
    assert_eq!(
        rerouted_words(1, 0x3010_0080),
        "a buffer given to the card lay where its DMA cannot take it, at 0x30100080, in TCM, \
         internal but out of the DMA's and the cache sync's reach: copied through the SD driver's own buffer"
    );
    assert_eq!(
        rerouted_words(3, 0x5010_8100),
        "3 buffers given to the card lay where its DMA cannot take them, the first at 0x50108100, in LP RAM, \
         internal but out of the DMA's and the cache sync's reach: copied through the SD driver's own buffer"
    );
}

#[test]
fn every_place_has_its_words() {
    let places = [
        (0x4FF0_0000, Place::InternalDma),
        (0x4FFB_FFFF, Place::InternalDma),
        (0x4800_0000, Place::Psram),
        (0x4BFF_FFFF, Place::Psram),
        (0x4000_0000, Place::Flash),
        (0x5010_8000, Place::LpRam),
        (0x5010_FFFF, Place::LpRam),
        (0x3010_0000, Place::Tcm),
        (0x3010_1FFF, Place::Tcm),
        (0x8FF0_0000, Place::UncachedInternal),
        (0x4FFC_0000, Place::Elsewhere),
        (0x4FEF_FFFF, Place::Elsewhere),
        (0x4C00_0000, Place::Elsewhere),
        (0x47FF_FFFF, Place::Elsewhere),
        (0x3FFF_FFFF, Place::Elsewhere),
        (0x4400_0000, Place::Elsewhere),
        (0x5010_7FFF, Place::Elsewhere),
        (0x5011_0000, Place::Elsewhere),
        (0x3010_2000, Place::Elsewhere),
        (0x300F_FFFF, Place::Elsewhere),
        (0x8FEF_FFFF, Place::Elsewhere),
        (0x8FFC_0000, Place::Elsewhere),
        (0x4600_0000, Place::Elsewhere),
        (0x6000_0000, Place::Elsewhere),
    ];
    for (address, expected) in places {
        assert_eq!(place(address), expected, "0x{address:08X}");
        assert!(!expected.words().is_empty());
    }
}

// --- the lengths a buffer for the card is asked for in ----------------------------------------------
//
// `card test`'s piece and a download's chunk are asked of the RAM the DMA reaches at their full
// length, then at half of it, and so on down to the least (`longest_of`, which the firmware's
// placement.rs, `DmaBlock::longest`, runs with the board's heap); a heap that cannot give even that
// is a `busy` refusal, never the end of the program that a `Vec` std's allocator cannot have is.
// Here the heap is the test's own: it notes every length asked of it, and gives a block of any
// length up to its largest free piece.

/// **A heap of the test's own**: its largest free piece, `largest`, and every length asked of it,
/// in order, in `asks`.
struct Heap {
    largest: usize,
    asks: Vec<usize>,
}

impl Heap {
    fn with_largest(largest: usize) -> Heap {
        Heap {
            largest,
            asks: Vec::new(),
        }
    }

    /// **One ask**, as `DmaBlock::allocate` is one: the length noted, and a "block" -- here the
    /// length itself -- when the largest piece holds it, `None` otherwise.
    fn allocate(&mut self, length: usize) -> Option<usize> {
        self.asks.push(length);
        match length <= self.largest {
            true => Some(length),
            false => None,
        }
    }
}

/// **The search run on a heap whose largest piece is `largest`**: its answer, the block's length
/// beside the block, and every length it asked for. The closure borrows `heap` mutably for the
/// search, which `FnMut` allows; the borrow ends with the search, and the asks are read after.
fn search(most: usize, least: usize, largest: usize) -> (Option<(usize, usize)>, Vec<usize>) {
    let mut heap = Heap::with_largest(largest);
    let found = longest_of(most, least, |length| heap.allocate(length));
    (found, heap.asks)
}

#[test]
fn a_heap_that_gives_nothing_is_asked_32_16_8_and_4_kb_then_the_search_gives_up() {
    // `card test`'s piece on a heap with no 4 KB in one piece: four asks, and `None`, which the
    // command answers `busy`.
    let (found, asks) = search(32 * 1024, 4 * 1024, 4 * 1024 - 1);
    assert_eq!(found, None);
    assert_eq!(asks, vec![32_768, 16_384, 8_192, 4_096]);
    // Each a whole number of sectors and of the cache's 64-byte lines, as the DMA takes a buffer
    // as it is, and each dividing 32 KB, so that the test's bytes, whole 32 KB pieces, are a whole
    // number of pieces of any of them.
    for length in asks {
        assert_eq!(length % SECTOR, 0, "{length}");
        assert_eq!(length % 64, 0, "{length}");
        assert_eq!((32 * 1024) % length, 0, "{length}");
    }
}

#[test]
fn the_search_ends_at_the_first_length_the_heap_gives() {
    // The bench's case right after a boot: no 32 KB in one piece, 16 KB free in one. Two asks, and
    // the 16 KB block, its length said beside it.
    let (found, asks) = search(32 * 1024, 4 * 1024, 20 * 1024);
    assert_eq!(found, Some((16_384, 16_384)));
    assert_eq!(asks, vec![32_768, 16_384]);
    // A heap with room for the whole piece is asked once.
    let (found, asks) = search(32 * 1024, 4 * 1024, 100 * 1024);
    assert_eq!(found, Some((32_768, 32_768)));
    assert_eq!(asks, vec![32_768]);
    // The least itself is given when it is the longest free.
    let (found, asks) = search(32 * 1024, 4 * 1024, 4 * 1024);
    assert_eq!(found, Some((4_096, 4_096)));
    assert_eq!(asks, vec![32_768, 16_384, 8_192, 4_096]);
}

#[test]
fn a_downloads_chunk_is_asked_for_from_64_kb_down_to_4_kb() {
    let (found, asks) = search(64 * 1024, 4 * 1024, 0);
    assert_eq!(found, None);
    assert_eq!(asks, vec![65_536, 32_768, 16_384, 8_192, 4_096]);
    let (found, asks) = search(64 * 1024, 4 * 1024, 40 * 1024);
    assert_eq!(found, Some((32_768, 32_768)));
    assert_eq!(asks, vec![65_536, 32_768]);
}

#[test]
fn a_search_with_its_least_above_its_most_asks_nothing() {
    // A download's chunk already 64 KB long asks for none longer (`longer_worth_asking`), and a
    // search from 64 KB that must give at least 128 KB has no length to ask for.
    let (found, asks) = search(64 * 1024, 128 * 1024, usize::MAX);
    assert_eq!(found, None);
    assert_eq!(asks, Vec::<usize>::new());
    let (found, asks) = search(0, 0, usize::MAX);
    assert_eq!(found, None);
    assert_eq!(asks, Vec::<usize>::new());
}

#[test]
fn a_buffer_of_one_length_alone_is_asked_for_once() {
    // `file get`'s 3,072 bytes and the report's 4 KB: no shorter one will do.
    let (found, asks) = search(3_072, 3_072, 0);
    assert_eq!(found, None);
    assert_eq!(asks, vec![3_072]);
    assert_eq!(smaller_piece(4_096, 4_096), None);
    // Under the least, or nothing left to halve: the search is over.
    assert_eq!(smaller_piece(4_096, 4_097), None);
    assert_eq!(smaller_piece(7_000, 4_096), None);
    assert_eq!(smaller_piece(1, 0), None);
    assert_eq!(smaller_piece(0, 0), None);
    assert_eq!(smaller_piece(2, 0), Some(1));
}

#[test]
fn a_short_chunk_asks_for_the_next_length_up_and_a_whole_one_for_none() {
    let most = 64 * 1024;
    let least = 4 * 1024;
    // None held, at the access point's start or after a heap that had nothing: the least will do.
    assert_eq!(longer_worth_asking(None, most, least), Some(4_096));
    // A short chunk: twice its length at least, the next on the halving rule's ladder, so that a
    // heap with no longer piece leaves it as it is.
    assert_eq!(longer_worth_asking(Some(4_096), most, least), Some(8_192));
    assert_eq!(longer_worth_asking(Some(16_384), most, least), Some(32_768));
    assert_eq!(longer_worth_asking(Some(32_768), most, least), Some(65_536));
    // The whole chunk: nothing to ask for, the heap not even looked at.
    assert_eq!(longer_worth_asking(Some(65_536), most, least), None);
    assert_eq!(longer_worth_asking(Some(131_072), most, least), None);
    // Never more than the whole chunk, whatever was held.
    assert_eq!(
        longer_worth_asking(Some(48 * 1024), most, least),
        Some(65_536)
    );
}

#[test]
fn a_short_chunk_is_replaced_only_by_a_longer_one() {
    // The download thread's steps (the firmware's web.rs, `longer_chunk`) on the test's heap: a
    // chunk of 16 KB held, a heap whose largest piece is 40 KB: one ask of 64 KB, one of 32 KB,
    // which it gives. With only 20 KB in one piece, 64 and 32 KB are asked and refused, and the
    // search stops there, the 16 KB chunk kept, never traded for another of its own length.
    let held = 16 * 1024;
    let least = match longer_worth_asking(Some(held), 64 * 1024, 4 * 1024) {
        Some(least) => least,
        None => panic!("a 16 KB chunk asks for a longer one"),
    };
    let (found, asks) = search(64 * 1024, least, 40 * 1024);
    assert_eq!(found, Some((32_768, 32_768)));
    assert_eq!(asks, vec![65_536, 32_768]);
    let (found, asks) = search(64 * 1024, least, 20 * 1024);
    assert_eq!(found, None);
    assert_eq!(asks, vec![65_536, 32_768]);
}

#[test]
fn the_refusal_says_the_least_it_needed_and_for_what() {
    assert_eq!(
        no_piece_words(4 * 1024, "the test's buffer"),
        "no 4 KB of DMA-capable internal RAM in one piece for the test's buffer"
    );
    assert_eq!(
        no_piece_words(4 * 1024, "a download's buffer"),
        "no 4 KB of DMA-capable internal RAM in one piece for a download's buffer"
    );
}
