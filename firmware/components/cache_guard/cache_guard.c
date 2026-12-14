/*
 * propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
 *
 * cache_guard: catches dirty data cache lines lost without being written back, and can keep an
 * invalidation from losing them.
 *
 * The P4's internal RAM is reached through the L1 data cache, PSRAM through the L1 and the L2
 * cache, and both caches write back: a store stays in the cache, the line "dirty", until the
 * line is evicted or written back on purpose. An invalidation drops lines without writing them
 * back, which is what a buffer a DMA has just filled needs. An invalidation that reaches lines
 * outside its buffer, or a lost write-back, turns memory back to what it held before: a
 * pointer becomes the zero of a fresh .bss, a handle becomes the 0xa5 of an old task stack.
 *
 * Canary lines watch for exactly that. Each is kept "armed": memory holds one pattern and the
 * line's dirty copy in the L1 cache holds another. A line whose cached copy reads back as the
 * memory pattern has lost its dirty data: it "reverted". A line holding neither pattern was
 * written by someone else: "wild". 32 lines of internal RAM are read every 2 ms, with memory's
 * own view through the uncached alias (0x8ffxxxxx); 32 lines of PSRAM the same, armed again
 * every 100 ms.
 *
 * Every cache_hal_invalidate_addr call, from any library, comes here first (the linker's
 * --wrap, CMakeLists.txt): it is recorded, and the internal canaries are compared before and
 * after it, so a call that drops lines outside its own range is caught in the act. With the
 * guard on, an invalidation of internal RAM or PSRAM writes its range back first: dirty data
 * in the range survives it, whatever the range. Lines a DMA has just written are clean by then
 * (the drivers write back before a transfer), so they lose nothing to it.
 *
 * Everything an invalidation can reach runs from IRAM and touches only internal RAM: the
 * calls come during flash operations too, with the flash cache off.
 */

#include <stdbool.h>
#include <stdint.h>
#include <string.h>
#include "sdkconfig.h"
#include "esp_attr.h"
#include "esp_cache.h"
#include "esp_cpu.h"
#include "esp_heap_caps.h"
#include "esp_log.h"
#include "esp_rom_sys.h"
#include "esp_timer.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "esp32p4/rom/cache.h"
#include "hal/cache_ll.h"
#include "hal/cpu_utility_ll.h"
#include "soc/ext_mem_defs.h"
#include "cache_guard.h"

#define LINE_BYTES 64
#define LINE_WORDS (LINE_BYTES / 4)
#define INTERNAL_LINES 32
#define PSRAM_LINES 32
#define RECENT 16
#define SWEEP_TICKS 2
#define PSRAM_REARM_SWEEPS 50
#define WATCH_STACK 4096
/* Under the DShot line's thread (20) and the tower's (19), level with esp_hosted's and lwIP's
 * (18): on one core the sweep, every 2 ms with interrupts off, never delays a frame. */
#define WATCH_PRIORITY 18

/* What memory holds under an armed line, and what the line's dirty copy in the cache holds. */
#define MEMORY_PATTERN(line) (0xA11CE000u | (uint32_t)(line))
#define CACHE_PATTERN(line) (0xB0B00000u | (uint32_t)(line))

static const char *TAG = "cache_guard";

/* One invalidation or flash operation, kept in a ring of the last RECENT. */
typedef struct {
    uint32_t time_us; /* esp_timer's clock when it came, the low 32 bits */
    uint32_t vaddr;  /* the range invalidated; 0 for a flash operation's suspension */
    uint32_t size;
    uint32_t caller; /* the return address */
    uint32_t core;
} recent_call_t;

static uint32_t s_internal[INTERNAL_LINES][LINE_WORDS] __attribute__((aligned(LINE_BYTES)));
static uint32_t (*s_psram)[LINE_WORDS]; /* PSRAM_LINES lines, or NULL when there is none */

static portMUX_TYPE s_lock = portMUX_INITIALIZER_UNLOCKED;
static volatile bool s_guard;
static volatile bool s_exclusive;
static volatile bool s_started;
static cache_guard_stats_t s_stats;
static recent_call_t s_recent[RECENT];
static uint32_t s_recent_next;

bool __real_cache_hal_invalidate_addr(uint32_t vaddr, uint32_t size);
bool __real_cache_hal_writeback_addr(uint32_t vaddr, uint32_t size);
void __real_esp_cache_suspend_ext_mem_cache(void);

/* Whether [vaddr, vaddr + size) lies inside [low, high). */
static inline __attribute__((always_inline)) bool inside(uint32_t vaddr, uint32_t size, uint32_t low, uint32_t high)
{
    return vaddr >= low && vaddr < high && size <= high - vaddr;
}

/* A canary word read through the cache, and the same word in memory, past the cache. */
static inline __attribute__((always_inline)) uint32_t cached_word(int line, int word)
{
    return ((volatile uint32_t *)s_internal[line])[word];
}

static inline __attribute__((always_inline)) uint32_t memory_word(int line, int word)
{
    return ((volatile uint32_t *)CACHE_LL_L2MEM_NON_CACHE_ADDR(s_internal[line]))[word];
}

/* A bit for each internal canary line whose cached copy holds the cache pattern now. */
static inline __attribute__((always_inline)) uint32_t dirty_lines(void)
{
    uint32_t mask = 0;
    for (int line = 0; line < INTERNAL_LINES; line++) {
        if (cached_word(line, 0) == CACHE_PATTERN(line)) {
            mask |= 1u << line;
        }
    }
    return mask;
}

static inline __attribute__((always_inline)) uint32_t bits(uint32_t mask)
{
    uint32_t count = 0;
    while (mask != 0) {
        mask &= mask - 1;
        count++;
    }
    return count;
}

/* Kept in the ring once the guard runs: before it, at start-up, esp_timer is not there yet
 * (the PSRAM's timing tuning makes flash operations long before it). The caller holds s_lock. */
static inline __attribute__((always_inline)) void remember(uint32_t vaddr, uint32_t size, uint32_t caller)
{
    if (!s_started) {
        return;
    }
    recent_call_t *call = &s_recent[s_recent_next % RECENT];
    s_recent_next++;
    call->time_us = (uint32_t)esp_timer_get_time();
    call->vaddr = vaddr;
    call->size = size;
    call->caller = caller;
    call->core = (uint32_t)esp_cpu_get_core_id();
}

/* No core: no stall to undo. */
#define NO_CORE 0xffffffffu

/* The other core stalled by the PMU, when exclusive: it stops where it is until unstalled.
 * The PMU's stalled bit stays clear for a core in WFI, so it is not waited for: a short spin
 * gives the stall time to take hold instead. The header-only stall, so that nothing here runs
 * from flash. */
static inline __attribute__((always_inline)) uint32_t stall_other_core(void)
{
#if CONFIG_FREERTOS_UNICORE
    /* One core: there is no other to stall. */
    return NO_CORE;
#endif
    if (!s_exclusive) {
        return NO_CORE;
    }
    uint32_t other = esp_cpu_get_core_id() == 0 ? 1 : 0;
    cpu_utility_ll_stall_cpu(other);
    for (volatile int spin = 0; spin < 64; spin++) {
    }
    s_stats.stalls++;
    return other;
}

static inline __attribute__((always_inline)) void unstall_other_core(uint32_t other)
{
    if (other != NO_CORE) {
        cpu_utility_ll_unstall_cpu(other);
    }
}

bool IRAM_ATTR __wrap_cache_hal_invalidate_addr(uint32_t vaddr, uint32_t size)
{
    uint32_t caller = (uint32_t)__builtin_return_address(0);
    bool internal = inside(vaddr, size, SOC_DRAM0_ADDRESS_LOW, SOC_DRAM0_ADDRESS_HIGH);
    bool psram = inside(vaddr, size, SOC_DRAM_PSRAM_ADDRESS_LOW, SOC_DRAM_PSRAM_ADDRESS_HIGH);
    if (!internal && !psram) {
        /* Flash: after a flash write or a change of mapping; nothing there is ever dirty. */
        __atomic_fetch_add(&s_stats.calls, 1, __ATOMIC_RELAXED);
        return __real_cache_hal_invalidate_addr(vaddr, size);
    }

    __atomic_fetch_add(&s_stats.calls, 1, __ATOMIC_RELAXED);
    portENTER_CRITICAL_SAFE(&s_lock);
    if (internal) {
        s_stats.internal_calls++;
        if (size > s_stats.largest_internal) {
            s_stats.largest_internal = size;
        }
    } else {
        s_stats.psram_calls++;
    }
    remember(vaddr, size, caller);

    uint32_t before = s_started ? dirty_lines() : 0;
    bool valid = true;
    uint32_t stalled = stall_other_core();
    if (s_guard) {
        /* The data cache written back and invalidated in one operation, then the instruction
         * cache invalidated, as cache_hal_invalidate_addr does it (CACHE_TYPE_ALL). */
        uint32_t map = internal ? CACHE_MAP_L1_DCACHE : (CACHE_MAP_L1_DCACHE | CACHE_MAP_L2_CACHE);
        Cache_WriteBack_Invalidate_Addr(map, vaddr, size);
        Cache_Invalidate_Addr(CACHE_MAP_L1_ICACHE_MASK, vaddr, size);
    } else {
        valid = __real_cache_hal_invalidate_addr(vaddr, size);
    }
    unstall_other_core(stalled);
    if (s_started) {
        uint32_t lost = before & ~dirty_lines();
        if (lost != 0) {
            s_stats.call_trips++;
            s_stats.last_call_vaddr = vaddr;
            s_stats.last_call_size = size;
            s_stats.last_call_caller = caller;
            s_stats.last_call_lines = bits(lost);
        }
    }
    portEXIT_CRITICAL_SAFE(&s_lock);
    return valid;
}

bool IRAM_ATTR __wrap_cache_hal_writeback_addr(uint32_t vaddr, uint32_t size)
{
    bool internal = inside(vaddr, size, SOC_DRAM0_ADDRESS_LOW, SOC_DRAM0_ADDRESS_HIGH);
    bool psram = inside(vaddr, size, SOC_DRAM_PSRAM_ADDRESS_LOW, SOC_DRAM_PSRAM_ADDRESS_HIGH);
    if (!internal && !psram) {
        return __real_cache_hal_writeback_addr(vaddr, size);
    }
    portENTER_CRITICAL_SAFE(&s_lock);
    s_stats.writebacks++;
    uint32_t stalled = stall_other_core();
    bool valid = __real_cache_hal_writeback_addr(vaddr, size);
    unstall_other_core(stalled);
    portEXIT_CRITICAL_SAFE(&s_lock);
    return valid;
}

void IRAM_ATTR __wrap_esp_cache_suspend_ext_mem_cache(void)
{
    portENTER_CRITICAL_SAFE(&s_lock);
    s_stats.suspensions++;
    remember(0, 0, (uint32_t)__builtin_return_address(0));
    portEXIT_CRITICAL_SAFE(&s_lock);
    __real_esp_cache_suspend_ext_mem_cache();
}

/* Memory gets the memory pattern through the uncached alias; then the line is read into the
 * cache and given the other pattern there, and stays dirty. No cache sync: esp_cache_msync
 * takes its own lock, and invalidations take s_lock inside that one, so taking it here, under
 * s_lock, could deadlock the two cores. The caller holds s_lock. */
static void arm_internal(int line)
{
    volatile uint32_t *memory = (volatile uint32_t *)CACHE_LL_L2MEM_NON_CACHE_ADDR(s_internal[line]);
    volatile uint32_t *cached = s_internal[line];
    for (int word = 0; word < LINE_WORDS; word++) {
        memory[word] = MEMORY_PATTERN(line);
    }
    __asm__ __volatile__("fence" ::: "memory");
    (void)cached[0];
    for (int word = 0; word < LINE_WORDS; word++) {
        cached[word] = CACHE_PATTERN(line);
    }
}

/* Every PSRAM line at once, outside s_lock: the pattern written back from the cache to PSRAM
 * (through the L2 cache), then the other written over it in the L1 cache. */
static void arm_psram(void)
{
    for (int line = 0; line < PSRAM_LINES; line++) {
        for (int word = 0; word < LINE_WORDS; word++) {
            ((volatile uint32_t *)s_psram[line])[word] = MEMORY_PATTERN(line);
        }
    }
    esp_cache_msync((void *)s_psram, PSRAM_LINES * LINE_BYTES, ESP_CACHE_MSYNC_FLAG_DIR_C2M);
    for (int line = 0; line < PSRAM_LINES; line++) {
        for (int word = 0; word < LINE_WORDS; word++) {
            ((volatile uint32_t *)s_psram[line])[word] = CACHE_PATTERN(line);
        }
    }
}

/* The last invalidations and flash operations, newest first, with their age. */
static void print_recent(const recent_call_t *recent, uint32_t next, uint32_t now)
{
    for (int index = 0; index < 8 && (uint32_t)index < next; index++) {
        const recent_call_t *call = &recent[(next - 1 - (uint32_t)index) % RECENT];
        ESP_LOGW(TAG, "  -%lu us core %lu: %s 0x%08lx+%lu from 0x%08lx",
                 (unsigned long)(now - call->time_us), (unsigned long)call->core,
                 call->vaddr == 0 ? "flash op" : "invalidate", (unsigned long)call->vaddr,
                 (unsigned long)call->size, (unsigned long)call->caller);
    }
}

static void watch(void *argument)
{
    (void)argument;
    portENTER_CRITICAL(&s_lock);
    for (int line = 0; line < INTERNAL_LINES; line++) {
        arm_internal(line);
    }
    portEXIT_CRITICAL(&s_lock);
    if (s_psram != NULL) {
        arm_psram();
    }
    s_started = true;

    uint32_t sweeps_since_psram_armed = 0;
    for (;;) {
        vTaskDelay(SWEEP_TICKS);

        uint32_t reverted = 0;
        uint32_t wild = 0;
        uint32_t armed = 0;
        uint32_t rearmed = 0;
        int first = -1;
        recent_call_t recent[RECENT];
        uint32_t next = 0;
        uint32_t now = 0;

        portENTER_CRITICAL(&s_lock);
        for (int line = 0; line < INTERNAL_LINES; line++) {
            uint32_t cached = cached_word(line, 0);
            uint32_t last = cached_word(line, LINE_WORDS - 1);
            uint32_t memory = memory_word(line, 0);
            if (cached == CACHE_PATTERN(line) && last == CACHE_PATTERN(line)) {
                if (memory == MEMORY_PATTERN(line)) {
                    armed++;
                    continue;
                }
                /* Written back: memory holds the cache pattern too. */
                rearmed++;
            } else if (cached == MEMORY_PATTERN(line) || cached == memory) {
                reverted++;
                if (first < 0) {
                    first = line;
                }
            } else {
                wild++;
            }
            arm_internal(line);
        }
        s_stats.sweeps++;
        s_stats.armed = armed;
        s_stats.rearms += rearmed;
        s_stats.reverted_internal += reverted;
        s_stats.wild += wild;
        if (reverted != 0) {
            memcpy(recent, s_recent, sizeof recent);
            next = s_recent_next;
            now = (uint32_t)esp_timer_get_time();
        }
        portEXIT_CRITICAL(&s_lock);

        uint32_t psram_reverted = 0;
        uint32_t psram_wild = 0;
        if (s_psram != NULL) {
            for (int line = 0; line < PSRAM_LINES; line++) {
                uint32_t cached = ((volatile uint32_t *)s_psram[line])[0];
                if (cached == CACHE_PATTERN(line)) {
                    continue;
                }
                if (cached == MEMORY_PATTERN(line)) {
                    psram_reverted++;
                } else {
                    psram_wild++;
                }
            }
            sweeps_since_psram_armed++;
            if (psram_reverted != 0 || psram_wild != 0 || sweeps_since_psram_armed >= PSRAM_REARM_SWEEPS) {
                arm_psram();
                sweeps_since_psram_armed = 0;
            }
            portENTER_CRITICAL(&s_lock);
            s_stats.reverted_psram += psram_reverted;
            s_stats.wild += psram_wild;
            portEXIT_CRITICAL(&s_lock);
        }

        if (reverted != 0 || psram_reverted != 0) {
            portENTER_CRITICAL(&s_lock);
            s_stats.sweep_trips++;
            portEXIT_CRITICAL(&s_lock);
        }
        if (reverted != 0 || wild != 0 || psram_reverted != 0 || psram_wild != 0) {
            ESP_LOGW(TAG, "lost dirty lines: internal %lu (first %d) psram %lu, wild %lu",
                     (unsigned long)reverted, first, (unsigned long)psram_reverted,
                     (unsigned long)(wild + psram_wild));
            if (reverted != 0) {
                print_recent(recent, next, now);
            }
        }
    }
}

esp_err_t cache_guard_start(bool guard, bool exclusive)
{
    s_guard = guard;
    s_stats.guard = guard ? 1 : 0;
    s_exclusive = exclusive;
    s_stats.exclusive = exclusive ? 1 : 0;
    s_psram = heap_caps_aligned_alloc(LINE_BYTES, PSRAM_LINES * LINE_BYTES, MALLOC_CAP_SPIRAM);
    BaseType_t created = xTaskCreate(watch, "cache_guard", WATCH_STACK, NULL, WATCH_PRIORITY, NULL);
    if (created != pdPASS) {
        return ESP_ERR_NO_MEM;
    }
    ESP_LOGI(TAG, "watching %d internal and %d PSRAM lines; guard %s, exclusive %s", INTERNAL_LINES,
             s_psram != NULL ? PSRAM_LINES : 0, guard ? "on" : "off", exclusive ? "on" : "off");
    return ESP_OK;
}

void cache_guard_set(bool guard)
{
    portENTER_CRITICAL(&s_lock);
    s_guard = guard;
    s_stats.guard = guard ? 1 : 0;
    portEXIT_CRITICAL(&s_lock);
}

void cache_guard_set_exclusive(bool exclusive)
{
    portENTER_CRITICAL(&s_lock);
    s_exclusive = exclusive;
    s_stats.exclusive = exclusive ? 1 : 0;
    portEXIT_CRITICAL(&s_lock);
}

void cache_guard_stats(cache_guard_stats_t *out)
{
    portENTER_CRITICAL(&s_lock);
    *out = s_stats;
    portEXIT_CRITICAL(&s_lock);
}
