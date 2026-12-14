/*
 * propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
 *
 * cache_guard: catches dirty data cache lines that are lost without being written back, and
 * can keep an invalidation from losing them. See cache_guard.c.
 */
#pragma once

#include <stdbool.h>
#include <stdint.h>
#include "esp_err.h"

#ifdef __cplusplus
extern "C" {
#endif

/* The counters, read whole by cache_guard_stats(). The Rust side (src/cache_guard.rs) mirrors
 * this layout field for field. */
typedef struct {
    uint32_t guard;             /* 1: invalidations of internal RAM and PSRAM write back first */
    uint32_t calls;             /* cache_hal_invalidate_addr calls */
    uint32_t internal_calls;    /* ... on internal RAM */
    uint32_t psram_calls;       /* ... on PSRAM */
    uint32_t largest_internal;  /* the largest internal range, in bytes */
    uint32_t suspensions;       /* flash operations' suspensions of the external memory cache */
    uint32_t sweeps;            /* canary sweeps by the watch task */
    uint32_t rearms;            /* internal canary lines found written back and armed again */
    uint32_t armed;             /* internal canary lines armed at the last sweep */
    uint32_t sweep_trips;       /* sweeps that found canary lines reverted */
    uint32_t call_trips;        /* invalidations during which internal canary lines reverted */
    uint32_t reverted_internal; /* internal canary lines found reverted, in all */
    uint32_t reverted_psram;    /* PSRAM canary lines found reverted, in all */
    uint32_t wild;              /* canary lines found holding neither pattern, in all */
    uint32_t last_call_vaddr;   /* the invalidation at the last call trip: its range, */
    uint32_t last_call_size;
    uint32_t last_call_caller;  /* where it was called from, */
    uint32_t last_call_lines;   /* and how many internal canary lines it reverted */
    uint32_t exclusive;         /* 1: the other core is stalled through each cache operation */
    uint32_t writebacks;        /* cache_hal_writeback_addr calls on internal RAM or PSRAM */
    uint32_t stalls;            /* cache operations the other core was stalled through */
} cache_guard_stats_t;

/* Arms the canaries and starts the task that watches them. `guard` as cache_guard_set,
 * `exclusive` as cache_guard_set_exclusive. */
esp_err_t cache_guard_start(bool guard, bool exclusive);

/* true: every invalidation of internal RAM or PSRAM writes the range back first, so dirty
 * data in it survives; false: invalidations run as ESP-IDF does them. */
void cache_guard_set(bool guard);

/* true: the other core is stalled while a cache invalidation or write-back of internal RAM or
 * PSRAM runs, so that no access of its own meets the operation inside the shared L1 cache. */
void cache_guard_set_exclusive(bool exclusive);

/* A copy of the counters. */
void cache_guard_stats(cache_guard_stats_t *out);

#ifdef __cplusplus
}
#endif
