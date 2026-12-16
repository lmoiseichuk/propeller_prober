//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The BOOT button's 5 s hold, as a rule** (doc/protocol.md, "Transport": the Wi-Fi settings
//! row; doc/pinmap.md: GPIO35). BOOT held for 5 s while the board runs is `wifi defaults`: the
//! main loop looks at GPIO35 on every pass and hands each look to [`Hold::observe`], which
//! answers `true` at the look that completes a hold, once a hold; [`Hold::showing`] says what the
//! screen shows of it meanwhile, the seconds left, then what came of it. Let go sooner, and
//! nothing happens.
//!
//! **A release shorter than [`RELEASE_US`] does not end a hold**: a button's contacts bounce as
//! they move, and a thumb slips, and the 5 s still count from the press. A longer one ends it,
//! and the next press counts again from its own start.
//!
//! **A hold counts only once BOOT has been seen up since boot**, so that a button held through
//! the start, or stuck, never brings the defaults back by itself. Held through a power-up, BOOT
//! starts the chip's download mode instead, and this firmware does not run at all.
//!
//! No ESP-IDF here, so crates/firmware_host tests the rule on the desktop.

/// How long BOOT is held for the defaults: 5 s, in µs, the clock every line carries.
pub const HOLD_US: i64 = 5_000_000;

/// The shortest release that ends a hold: 50 ms.
pub const RELEASE_US: i64 = 50_000;

/// **How long what came of a hold stays on the screen**: 3 s from the hold's 5 s, and for as long
/// as BOOT is still held after them.
pub const OUTCOME_US: i64 = 3_000_000;

/// A second, in µs.
const SECOND_US: i64 = 1_000_000;

/// **What the screen shows of a hold.** `Copy` and `PartialEq`: the main loop keeps the last one
/// it drew and draws again at once when the next differs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Showing {
    /// BOOT held: the seconds left until the defaults, rounded up, 5 at the press and 1 in the
    /// last second.
    Counting(u32),
    /// The hold's 5 s are done: what came of them.
    Outcome,
}

/// **A hold of BOOT**, as the looks at GPIO35 have found it.
pub struct Hold {
    /// Whether BOOT has been seen up since boot: no hold counts before.
    seen_up: bool,
    /// When the hold under way began, µs since boot; `None` while BOOT is up.
    began_us: Option<i64>,
    /// When BOOT was first seen up again during the hold under way: the release that ends it
    /// once it has lasted [`RELEASE_US`], or a bounce if BOOT goes down again sooner.
    released_us: Option<i64>,
    /// When the last hold reached its 5 s: once a hold, and kept after it ends, for
    /// [`OUTCOME_US`] on the screen. A new hold clears it.
    done_us: Option<i64>,
}

impl Hold {
    /// No hold, and BOOT not seen yet. A `const fn` can build the value where the compiler
    /// evaluates it, as a `static`'s; here it only makes the main loop's.
    pub const fn new() -> Hold {
        Hold { seen_up: false, began_us: None, released_us: None, done_us: None }
    }

    /// **One look at BOOT**, `pressed` while GPIO35 reads low, at `now_us`: `true` at the look
    /// that finds a hold 5 s old, the moment the defaults are asked for, and never again in the
    /// same hold.
    pub fn observe(&mut self, now_us: i64, pressed: bool) -> bool {
        if !pressed {
            self.seen_up = true;
            // Nothing to end while no hold is under way.
            if self.began_us.is_none() {
                return false;
            }
            match self.released_us {
                // The first look that finds BOOT up: the release begins.
                None => self.released_us = Some(now_us),
                // Up for long enough: the hold has ended, done or not.
                Some(released) if now_us - released >= RELEASE_US => {
                    self.began_us = None;
                    self.released_us = None;
                }
                // Up, not for long yet: a bounce, perhaps.
                Some(_) => {}
            }
            return false;
        }
        // Pressed, and never seen up: held through the start, or stuck.
        if !self.seen_up {
            return false;
        }
        // The hold under way goes on after a release shorter than RELEASE_US. A longer one,
        // which a late look may find only now, ended it: this press begins the next, with its
        // own 5 s and nothing done yet.
        let began = match (self.began_us, self.released_us) {
            (Some(began), None) => began,
            (Some(began), Some(released)) if now_us - released < RELEASE_US => began,
            _ => {
                self.done_us = None;
                now_us
            }
        };
        self.began_us = Some(began);
        self.released_us = None;
        // Once a hold: the look that finds it held for HOLD_US, and no later one.
        if self.done_us.is_none() && now_us - began >= HOLD_US {
            self.done_us = Some(now_us);
            return true;
        }
        false
    }

    /// **What the screen shows of the hold at `now_us`**: `None` for nothing, the screen's own
    /// page then.
    pub fn showing(&self, now_us: i64) -> Option<Showing> {
        match (self.began_us, self.done_us) {
            // Done, and BOOT still held.
            (Some(_), Some(_)) => Some(Showing::Outcome),
            (Some(began), None) => {
                // The µs left as whole seconds, rounded up; at least 1 while a short release
                // keeps a hold open past its 5 s, as the look that completes it must find BOOT
                // down.
                let left_us = HOLD_US - (now_us - began);
                let seconds = (left_us + SECOND_US - 1) / SECOND_US;
                Some(Showing::Counting(seconds.clamp(1, HOLD_US / SECOND_US) as u32))
            }
            // Let go: what came of it, until OUTCOME_US after its 5 s.
            (None, Some(done)) if now_us - done < OUTCOME_US => Some(Showing::Outcome),
            (None, _) => None,
        }
    }
}
