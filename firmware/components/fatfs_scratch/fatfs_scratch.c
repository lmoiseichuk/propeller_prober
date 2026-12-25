/*
 * propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
 *
 * fatfs_scratch: FatFs's own allocations, while one task makes a folder or writes a file, taken
 * from PSRAM.
 *
 * **A folder's making takes 32 KB of internal RAM.** FatFs gives a new folder a cluster and
 * clears it (ff.c, f_mkdir and dir_clear): with long file names on the heap
 * (CONFIG_FATFS_LFN_HEAP, sdkconfig.defaults) it asks ff_memalloc() for a buffer of the cluster's
 * size, at most 32 KB (ff.c, MAX_MALLOC), halving the request until one is given, fills it with
 * zeros and writes it over the cluster: on this card, 64 KB clusters (bringup.md), 32 KB twice.
 * Every FatFs call with a path also asks for 512 bytes for the long name (ff.c, INIT_NAMBUF).
 * ESP-IDF's ff_memalloc() is malloc() (port/freertos/ffsystem.c), internal RAM alone, as
 * CONFIG_FATFS_ALLOC_PREFER_EXTRAM is off. So each folder made takes 32 KB of the internal RAM
 * that the Wi-Fi, lwIP and the firmware share, for the tens of milliseconds its zeros take to
 * write: at Start, the experiment's own folder; at its first save, audio/ and vibration/; at a
 * `record`'s first, manual/. Where L2MEM has no 32 KB in one piece, the request halves and may
 * land in the LP RAM, which no DMA reaches (src/drivers/dma_memory.rs).
 *
 * **A file's making can take the same 32 KB, rarely.** A folder whose cluster has no free entry
 * left for a new name is given one more cluster, cleared the same way (ff.c, dir_next with its
 * stretch, from dir_alloc and dir_register): when f_open makes a file, or f_rename gives one its
 * new name, in a full folder. On 64 KB clusters a folder holds some 2,000 entries, a file of a
 * long name three or four of them, so it comes after some hundreds of files in one folder:
 * manual/ gathers every `record`'s, and a run's audio/ and vibration/ gather each save's.
 *
 * **In PSRAM those blocks harm nothing.** The clearing buffer is only ever written to the card:
 * the SD host's DMA reads it, as it reads every recording from PSRAM, and no card read ever lands
 * in it, which is what the P4's erratum APM-560 forbids the SDMMC host (sdkconfig.defaults,
 * CONFIG_FATFS_ALLOC_PREFER_EXTRAM). The long name's buffer is the CPU's alone. Each is put on a
 * 64-byte cache line, so that the DMA takes the clearing buffer as it is, whole sectors at once,
 * as it takes a recording (src/drivers/card.rs, `card_check_buffer`).
 *
 * **Only one task's, and only while it makes a folder or writes a file.** Every other
 * ff_memalloc() goes to internal RAM as before: the mount's context, whose sector buffers card
 * reads land in (vfs/vfs_fat.c), and every FatFs call of any other task, the download thread's
 * among them. The task says so around its work (fatfs_scratch_begin, fatfs_scratch_end; the Rust
 * side, src/drivers/fatfs_scratch.rs, wraps only folders made and files made, written, removed
 * and renamed). In those calls FatFs and ESP-IDF's FAT layer allocate the two buffers above and
 * nothing else (ESP-IDF v5.5.5: ff.c's other ff_memalloc() calls are for dynamic sector buffers,
 * CONFIG_FATFS_USE_DYN_BUFFERS, off in this build, and for formatting, which the firmware never
 * does; vfs_fat.c's, for its mount, for fast seek, which is off and for files opened to read
 * alone, for a directory listing, for a link's copy, for truncating, for setting a file's times
 * and for testing whether a file is contiguous; vfs_fat_sdmmc.c's, for formatting: none of them
 * a folder's or a write's). A later ESP-IDF that read the card into a block
 * of its own in such a call, a dynamic sector buffer among them, would break that rule, and must
 * have this file looked at again.
 *
 * **How.** The linker's --wrap (CMakeLists.txt) sends every call of ff_memalloc() in the image
 * to __wrap_ff_memalloc() below, which calls ESP-IDF's own as __real_ff_memalloc(). ff_memfree()
 * is free(), which finds a block's heap by its address, PSRAM's or internal RAM's.
 */
#include "fatfs_scratch.h"

#include <stdatomic.h>
#include <stddef.h>
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "esp_heap_caps.h"

/* The P4's cache line: a buffer on one, of whole lines, goes to the card's DMA as it is. */
#define CACHE_LINE_BYTES 64

/* ESP-IDF's ff_memalloc(), under the name the linker gives it beside the wrap. */
void *__real_ff_memalloc(unsigned msize);

/* The task whose FatFs allocations go to PSRAM now; NULL when none. */
static _Atomic(TaskHandle_t) s_placing = NULL;

/* The counts since boot. Written by the placing task alone, read by anyone. */
static _Atomic uint32_t s_psram_blocks = 0;
static _Atomic uint32_t s_largest_bytes = 0;
static _Atomic uint32_t s_internal_blocks = 0;

void *__wrap_ff_memalloc(unsigned msize)
{
    TaskHandle_t placing = atomic_load(&s_placing);
    /* Every other task, and every call outside a folder's making or a file's: ESP-IDF's own. */
    if (placing == NULL || placing != xTaskGetCurrentTaskHandle()) {
        return __real_ff_memalloc(msize);
    }
    void *block = heap_caps_aligned_alloc(CACHE_LINE_BYTES, msize, MALLOC_CAP_SPIRAM | MALLOC_CAP_8BIT);
    if (block == NULL) {
        /* No PSRAM to give: internal RAM, as without this file. */
        atomic_fetch_add(&s_internal_blocks, 1);
        return __real_ff_memalloc(msize);
    }
    atomic_fetch_add(&s_psram_blocks, 1);
    if (msize > atomic_load(&s_largest_bytes)) {
        atomic_store(&s_largest_bytes, msize);
    }
    return block;
}

bool fatfs_scratch_begin(void)
{
    TaskHandle_t none = NULL;
    /* The place taken only while it is empty, in one step no other task can split. */
    return atomic_compare_exchange_strong(&s_placing, &none, xTaskGetCurrentTaskHandle());
}

void fatfs_scratch_end(void)
{
    TaskHandle_t mine = xTaskGetCurrentTaskHandle();
    /* Given back only by the task that holds it. */
    atomic_compare_exchange_strong(&s_placing, &mine, NULL);
}

void fatfs_scratch_counts(fatfs_scratch_counts_t *out)
{
    out->psram_blocks = atomic_load(&s_psram_blocks);
    out->largest_bytes = atomic_load(&s_largest_bytes);
    out->internal_blocks = atomic_load(&s_internal_blocks);
}
