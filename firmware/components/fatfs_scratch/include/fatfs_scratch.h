/*
 * propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
 *
 * fatfs_scratch: FatFs's own allocations, while one task makes a folder or writes a file, taken
 * from PSRAM. See fatfs_scratch.c; its Rust face is src/drivers/fatfs_scratch.rs.
 */
#pragma once

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* The counts since boot, read whole by fatfs_scratch_counts(). The Rust side mirrors this layout
 * field for field. */
typedef struct {
    uint32_t psram_blocks;    /* allocations FatFs made in PSRAM inside a begin and its end */
    uint32_t largest_bytes;   /* the largest of them */
    uint32_t internal_blocks; /* allocations made then that PSRAM could not give: internal RAM */
} fatfs_scratch_counts_t;

/* From now on, FatFs's allocations made by the calling task go to PSRAM, on a cache line; false,
 * and nothing changed, when another task holds the place. */
bool fatfs_scratch_begin(void);

/* FatFs's allocations go to internal RAM again, as ESP-IDF makes them. Called by the task that
 * began, once its work is done. */
void fatfs_scratch_end(void);

/* A copy of the counts. */
void fatfs_scratch_counts(fatfs_scratch_counts_t *out);

#ifdef __cplusplus
}
#endif
