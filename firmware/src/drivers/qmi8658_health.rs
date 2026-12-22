//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The QMI8658C's health and its self-test**: what the tower's thread last
//! saw of its stream, and the `probe` that reads it, the part of its driver
//! (qmi8658.rs) that never touches the bus, as a register read would cost
//! the stream its margin.
//!
//! Plain logic with no ESP-IDF, so crates/firmware_host compiles this file
//! on the desktop and tests it there.

use crate::sensor_lines::whole_or_dash;

/// The rates protocol.md's bring-up accepts (bringup.md, "The vibration
/// sensor"), in Hz.
const RATE_LOWEST_HZ: f32 = 1_700.0;
const RATE_HIGHEST_HZ: f32 = 1_975.0;

/// **The stream as the tower's thread last saw it**, for [`probe`]. Counts
/// and the longest times are of the last ten seconds.
#[derive(Clone, Default)]
pub struct Health {
    /// Where it answers, and its REVISION_ID, raw.
    pub address: Option<u8>,
    pub revision: Option<u8>,
    /// Past its turn-on, its samples kept.
    pub streaming: bool,
    /// Its measured rate, in samples a second.
    pub rate_hz: Option<f32>,
    /// Samples lost: missed between two polls, or dropped.
    pub lost: u64,
    /// Of those, dropped as overtaken (protocol.md's rule).
    pub overtaken: u64,
    /// The longest poll and burst, call to return, and the longest time
    /// between two calls, in µs: what bring-up's logic analyser checks.
    pub longest_poll_us: i64,
    pub longest_burst_us: i64,
    pub longest_gap_us: i64,
    /// **The same three's means**, in µs, `None` with none in the last ten
    /// seconds: a poll's and a burst's call to return, the bus's 104 µs and
    /// 221 µs and the software's time around them; and the thread's own time
    /// from a transfer's return to the next one's call (tower_bus.rs, "How to
    /// read it on the board").
    pub mean_poll_us: Option<i64>,
    pub mean_burst_us: Option<i64>,
    pub mean_gap_us: Option<i64>,
    /// When its counter last stepped, in µs since boot.
    pub last_step_us: Option<i64>,
    /// Why the stream does not run, when it does not.
    pub problem: Option<String>,
}

impl Health {
    /// Nothing seen yet; a `const fn`, as sdp810.rs's `Health::new`.
    pub const fn new() -> Health {
        Health {
            address: None,
            revision: None,
            streaming: false,
            rate_hz: None,
            lost: 0,
            overtaken: 0,
            longest_poll_us: 0,
            longest_burst_us: 0,
            longest_gap_us: 0,
            mean_poll_us: None,
            mean_burst_us: None,
            mean_gap_us: None,
            last_step_us: None,
            problem: None,
        }
    }
}

/// **The thread publishes once a second** and stops a stream whose counter
/// stands still for 100 ms itself: a last step older than this means the
/// thread has stopped.
const STALE_US: i64 = 2_000_000;

/// **The self-test**, from what the tower's thread has seen, without touching
/// the bus: a register read would cost the stream its margin. `None` when it
/// streams as it should.
pub fn probe(health: &Health, now_us: i64) -> Option<String> {
    if !health.streaming {
        return match &health.problem {
            Some(problem) => Some(problem.clone()),
            None => Some("starting: probe again in a second".to_string()),
        };
    }
    if let Some(last) = health.last_step_us {
        if now_us - last > STALE_US {
            return Some(format!("no sample for {} ms: the tower's thread has stopped?", (now_us - last) / 1000));
        }
    }
    if let Some(rate) = health.rate_hz {
        if !(RATE_LOWEST_HZ..=RATE_HIGHEST_HZ).contains(&rate) {
            return Some(format!("{rate:.1} samples a second, outside 1,700-1,975"));
        }
    }
    if health.lost > 0 {
        return Some(format!(
            "{} samples lost in the last 10 s, {} of them dropped as overtaken: the longest poll took {} µs, the longest burst {} µs, the longest gap between transactions {} µs; the mean poll {} µs, burst {} µs and gap {} µs",
            health.lost,
            health.overtaken,
            health.longest_poll_us,
            health.longest_burst_us,
            health.longest_gap_us,
            whole_or_dash(health.mean_poll_us),
            whole_or_dash(health.mean_burst_us),
            whole_or_dash(health.mean_gap_us)
        ));
    }
    None
}
