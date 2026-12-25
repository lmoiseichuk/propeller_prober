/*
 * propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
 *
 * heap_regions: ESP-IDF's heap regions one by one, for the `memory` command (src/memory.rs).
 *
 * ESP-IDF's public calls sum the regions that share a capability -- heap_caps_get_info() for
 * MALLOC_CAP_INTERNAL adds the L2MEM's regions, the LP RAM's and the TCM's together -- and its
 * least free is then a sum of each region's own low-water mark, each reached at its own moment.
 * Which region ran short, and whether a block of internal RAM could have landed where no DMA
 * reaches, needs each region alone. ESP-IDF keeps them in `registered_heaps`, a list declared
 * in the heap component's heap_private.h, beside the multi_heap handle of each; this file walks
 * that list and asks multi_heap_get_info(), a public call, of each handle.
 *
 * **A private structure, read with care.** `heap_t` is compiled here from ESP-IDF's own header,
 * so a field added, moved or renamed there moves here with it, or fails this build. What the
 * header alone does not fix is the type of each region's lock, which depends on whether
 * MULTI_HEAP_FREERTOS is defined, and whose size places the region's handle and the list's link
 * after it: CMakeLists.txt copies that option from the heap component's own target, and fails
 * the build when the heap has no such option to copy. And each entry is checked before it is
 * used: ESP-IDF makes a region's heap at the region's own first address (heap_caps_init.c,
 * multi_heap_register), so a handle that does not lie inside its region means the structure is
 * not read as it was written. The walk then stops before that handle's lock is taken, with the
 * interrupts off, on a pointer that is no heap, and before its `next` is followed, and says so.
 *
 * The list is walked as heap_caps_get_info() walks it, without a lock of its own: regions are
 * only ever added to it, never taken away, and no region is added after start-up in this
 * firmware.
 */
#include "heap_regions.h"

#include "esp_timer.h"
#include "multi_heap.h"
#include "heap_private.h"

size_t heap_regions_read(heap_regions_region_t *regions, size_t most, bool *readable)
{
    size_t count = 0;
    *readable = true;
    heap_t *heap;
    SLIST_FOREACH(heap, &registered_heaps, next) {
        /* A region whose heap was never made: too small to be one, or not enabled. */
        if (heap->heap == NULL) {
            continue;
        }
        /* The handle inside the region, the region the right way round: anything else is a
         * structure read with another layout than the heap's (the notes above). */
        intptr_t handle = (intptr_t)heap->heap;
        if (heap->start >= heap->end || handle < heap->start || handle >= heap->end) {
            *readable = false;
            return count;
        }
        if (count < most) {
            multi_heap_info_t info;
            /* One walk of the region's blocks under its lock, with interrupts off: the largest
             * block needs it, as heap_caps_get_largest_free_block() does. Timed from before the
             * lock is asked for to after it is given back, so that the time is at least as long
             * as the interrupts were off. */
            int64_t before_us = esp_timer_get_time();
            multi_heap_get_info(heap->heap, &info);
            int64_t walk_us = esp_timer_get_time() - before_us;
            regions[count].start = (uint32_t)heap->start;
            regions[count].end = (uint32_t)heap->end;
            regions[count].caps = get_all_caps(heap);
            regions[count].free_bytes = (uint32_t)info.total_free_bytes;
            regions[count].largest_bytes = (uint32_t)info.largest_free_block;
            regions[count].least_bytes = (uint32_t)info.minimum_free_bytes;
            regions[count].walk_us = (uint32_t)walk_us;
        }
        count++;
    }
    return count;
}
