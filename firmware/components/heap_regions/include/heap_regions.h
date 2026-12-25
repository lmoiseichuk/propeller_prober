/*
 * propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
 *
 * heap_regions: every heap region ESP-IDF's allocator holds, read one by one, for the `memory`
 * command (src/memory.rs). See heap_regions.c.
 */
#pragma once

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* One heap region as heap_regions_read() fills it. Every field 32 bits, as the P4's addresses
 * and sizes are: the Rust side (src/memory.rs) mirrors this layout field for field. */
typedef struct {
    uint32_t start;         /* the region's first address, as ESP-IDF's boot log names it */
    uint32_t end;           /* the address after its last byte */
    uint32_t caps;          /* every MALLOC_CAP_ flag the region answers, at any priority */
    uint32_t free_bytes;    /* free now */
    uint32_t largest_bytes; /* the largest block one allocation can have now */
    uint32_t least_bytes;   /* the least free since boot, or since the last minimum reset */
    uint32_t walk_us;       /* how long its walk took, its lock held and interrupts off for at
                             * most that long */
} heap_regions_region_t;

/* Fills `regions` with up to `most` regions, in ESP-IDF's own order, and answers how many
 * regions there are, which may be more than `most`: only the first `most` are filled. Walks
 * each region's blocks once, with its heap's lock held, as heap_caps_get_info() does.
 * `*readable` false when a region's heap did not lie inside the region, which means ESP-IDF's
 * list was not read with the layout it was written with: the walk stopped there, and only the
 * regions before it, the count answered, were read (heap_regions.c). */
size_t heap_regions_read(heap_regions_region_t *regions, size_t most, bool *readable);

#ifdef __cplusplus
}
#endif
