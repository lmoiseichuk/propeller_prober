//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The cache guard**: the C component `components/cache_guard` watches canary lines of the
//! data cache for dirty data lost without a write-back, which the first board's memory
//! corruption under Wi-Fi traffic was taken for (it was that board's silicon, README), and can
//! make every invalidation of internal RAM and PSRAM write back first. This module
//! is its Rust face: start it, switch the guard, read its counters (the `cache` command).

/// The component's counters: `cache_guard_stats_t` in `cache_guard.h`, field for field and in
/// the same order, which `#[repr(C)]` keeps.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Stats {
    guard: u32,
    calls: u32,
    internal_calls: u32,
    psram_calls: u32,
    largest_internal: u32,
    suspensions: u32,
    sweeps: u32,
    rearms: u32,
    armed: u32,
    sweep_trips: u32,
    call_trips: u32,
    reverted_internal: u32,
    reverted_psram: u32,
    wild: u32,
    last_call_vaddr: u32,
    last_call_size: u32,
    last_call_caller: u32,
    last_call_lines: u32,
    exclusive: u32,
    writebacks: u32,
    stalls: u32,
}

extern "C" {
    fn cache_guard_start(guard: bool, exclusive: bool) -> esp_idf_svc::sys::esp_err_t;
    fn cache_guard_set(guard: bool);
    fn cache_guard_set_exclusive(exclusive: bool);
    fn cache_guard_stats(out: *mut Stats);
}

/// Arms the canaries and starts the task that watches them, the guard and the exclusive mode
/// on or off.
pub fn start(guard: bool, exclusive: bool) -> Result<(), esp_idf_svc::sys::EspError> {
    // SAFETY: a plain C call; the component keeps its own state.
    let code = unsafe { cache_guard_start(guard, exclusive) };
    esp_idf_svc::sys::EspError::convert(code)
}

/// Every invalidation of internal RAM and PSRAM writes back first (`true`), or runs as ESP-IDF
/// does it (`false`).
pub fn set(guard: bool) {
    // SAFETY: a plain C call, under the component's own lock.
    unsafe { cache_guard_set(guard) }
}

/// The other core is stalled through every cache invalidation and write-back of internal RAM and
/// PSRAM (`true`), or runs on (`false`).
pub fn set_exclusive(exclusive: bool) {
    // SAFETY: a plain C call, under the component's own lock.
    unsafe { cache_guard_set_exclusive(exclusive) }
}

/// The counters as the `cache status` line's fields.
pub fn status_fields() -> String {
    let mut stats = Stats::default();
    // SAFETY: the component copies its counters into the struct it is given, which has its
    // layout.
    unsafe { cache_guard_stats(&mut stats) };
    let guard = match stats.guard {
        0 => "off",
        _ => "on",
    };
    let exclusive = match stats.exclusive {
        0 => "off",
        _ => "on",
    };
    format!(
        "guard={guard} exclusive={exclusive} stalls={} writebacks={} invalidations={} internal={} psram={} largest_internal={} flash_ops={} sweeps={} armed={} rearms={} \
         lost_internal={} lost_psram={} wild={} sweep_trips={} call_trips={} last_call=0x{:08x}+{} last_caller=0x{:08x} last_lines={}",
        stats.stalls,
        stats.writebacks,
        stats.calls,
        stats.internal_calls,
        stats.psram_calls,
        stats.largest_internal,
        stats.suspensions,
        stats.sweeps,
        stats.armed,
        stats.rearms,
        stats.reverted_internal,
        stats.reverted_psram,
        stats.wild,
        stats.sweep_trips,
        stats.call_trips,
        stats.last_call_vaddr,
        stats.last_call_size,
        stats.last_call_caller,
        stats.last_call_lines,
    )
}
