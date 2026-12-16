//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's boot_button.rs on the desktop** (protocol.md, "Transport": the Wi-Fi settings
//! row): BOOT held for 5 s asks for the Wi-Fi defaults once, at 5 s, however long the hold; let go
//! sooner, nothing; a release shorter than 50 ms -- the contacts' bounce, a thumb that slipped --
//! does not restart the count, and a longer one does, a late look included; a button held through
//! the start counts only once it has been seen up. The screen counts the whole seconds down from 5
//! to 1, shows what came of the hold for 3 s, and for as long as BOOT is still held after its 5 s,
//! then nothing; a hold let go early leaves the screen at once.

use firmware_host::boot_button::{Hold, Showing, HOLD_US, OUTCOME_US, RELEASE_US};

/// The main loop looks about once a millisecond.
const LOOK_US: i64 = 1_000;

/// A second, in µs.
const SECOND_US: i64 = 1_000_000;

/// **Looks at BOOT every millisecond** from `from_us` up to, not including, `to_us`, `pressed` at
/// each: the moments the hold asked for the defaults.
fn look(hold: &mut Hold, from_us: i64, to_us: i64, pressed: bool) -> Vec<i64> {
    let mut asked = Vec::new();
    let mut now = from_us;
    while now < to_us {
        if hold.observe(now, pressed) {
            asked.push(now);
        }
        now += LOOK_US;
    }
    asked
}

/// **A hold that has seen BOOT up**, as a boot's first look does with the button untouched: up
/// for the board's first second.
fn ready() -> Hold {
    let mut hold = Hold::new();
    assert_eq!(look(&mut hold, 0, SECOND_US, false), Vec::<i64>::new());
    hold
}

// --- when the defaults are asked for -------------------------------------------------------------

#[test]
fn a_hold_of_5_s_asks_once_at_5_s() {
    let mut hold = ready();
    assert_eq!(HOLD_US, 5 * SECOND_US);
    assert_eq!(
        look(&mut hold, SECOND_US, 8 * SECOND_US, true),
        vec![6 * SECOND_US]
    );
}

#[test]
fn once_a_hold_however_long_it_lasts() {
    let mut hold = ready();
    assert_eq!(
        look(&mut hold, SECOND_US, 30 * SECOND_US, true),
        vec![6 * SECOND_US]
    );
}

#[test]
fn let_go_before_5_s_nothing_and_the_next_press_counts_from_its_own_start() {
    let mut hold = ready();
    assert_eq!(
        look(&mut hold, SECOND_US, 5_900_000, true),
        Vec::<i64>::new()
    );
    assert_eq!(
        look(&mut hold, 5_900_000, 7 * SECOND_US, false),
        Vec::<i64>::new()
    );
    assert_eq!(
        look(&mut hold, 7 * SECOND_US, 13 * SECOND_US, true),
        vec![12 * SECOND_US]
    );
}

#[test]
fn a_release_shorter_than_50_ms_does_not_restart_the_count() {
    let mut hold = ready();
    let mut asked = look(&mut hold, SECOND_US, 3 * SECOND_US, true);
    // A bounce of 30 ms at 3 s.
    asked.extend(look(&mut hold, 3 * SECOND_US, 3_030_000, false));
    asked.extend(look(&mut hold, 3_030_000, 8 * SECOND_US, true));
    assert_eq!(asked, vec![6 * SECOND_US]);
}

#[test]
fn a_release_longer_than_50_ms_restarts_the_count() {
    let mut hold = ready();
    let mut asked = look(&mut hold, SECOND_US, 3 * SECOND_US, true);
    asked.extend(look(&mut hold, 3 * SECOND_US, 3_060_000, false));
    asked.extend(look(&mut hold, 3_060_000, 9 * SECOND_US, true));
    assert_eq!(asked, vec![8_060_000]);
}

#[test]
fn the_release_that_ends_a_hold_is_50_ms_from_the_first_look_that_finds_boot_up() {
    // Up at 2 s, and the next look, 49 ms later, finds BOOT down: the same hold, asked for at
    // 6 s.
    let mut hold = ready();
    assert_eq!(RELEASE_US, 50_000);
    let mut asked = look(&mut hold, SECOND_US, 2 * SECOND_US, true);
    asked.extend(look(&mut hold, 2 * SECOND_US, 2 * SECOND_US + 1, false));
    asked.extend(look(
        &mut hold,
        2 * SECOND_US + RELEASE_US - LOOK_US,
        7 * SECOND_US,
        true,
    ));
    assert_eq!(asked, vec![6 * SECOND_US]);
    // The next look 50 ms later: the hold has ended, and that look begins a new one.
    let mut hold = ready();
    let mut asked = look(&mut hold, SECOND_US, 2 * SECOND_US, true);
    asked.extend(look(&mut hold, 2 * SECOND_US, 2 * SECOND_US + 1, false));
    asked.extend(look(
        &mut hold,
        2 * SECOND_US + RELEASE_US,
        8 * SECOND_US,
        true,
    ));
    assert_eq!(asked, vec![7 * SECOND_US + RELEASE_US]);
}

#[test]
fn a_late_look_after_a_long_release_begins_a_new_hold() {
    // The main loop stalled 200 ms between a look that found BOOT up and one that found it down.
    let mut hold = ready();
    let mut asked = look(&mut hold, SECOND_US, 2 * SECOND_US, true);
    asked.extend(look(&mut hold, 2 * SECOND_US, 2 * SECOND_US + 1, false));
    asked.extend(look(&mut hold, 2_200_000, 8 * SECOND_US, true));
    assert_eq!(asked, vec![7_200_000]);
}

#[test]
fn two_holds_ask_twice() {
    let mut hold = ready();
    let mut asked = look(&mut hold, SECOND_US, 7 * SECOND_US, true);
    asked.extend(look(&mut hold, 7 * SECOND_US, 8 * SECOND_US, false));
    asked.extend(look(&mut hold, 8 * SECOND_US, 14 * SECOND_US, true));
    assert_eq!(asked, vec![6 * SECOND_US, 13 * SECOND_US]);
}

#[test]
fn a_button_held_through_the_start_counts_only_once_seen_up() {
    let mut hold = Hold::new();
    assert_eq!(look(&mut hold, 0, 20 * SECOND_US, true), Vec::<i64>::new());
    assert_eq!(hold.showing(20 * SECOND_US), None);
    // Let go, then held again: a hold like any other.
    assert_eq!(
        look(&mut hold, 20 * SECOND_US, 21 * SECOND_US, false),
        Vec::<i64>::new()
    );
    assert_eq!(
        look(&mut hold, 21 * SECOND_US, 27 * SECOND_US, true),
        vec![26 * SECOND_US]
    );
}

// --- what the screen shows -----------------------------------------------------------------------

#[test]
fn the_screen_counts_the_seconds_down_then_shows_what_came_of_the_hold() {
    let mut hold = ready();
    assert_eq!(hold.showing(SECOND_US), None);
    look(&mut hold, SECOND_US, SECOND_US + 1, true);
    // 5 from the press, each count for a whole second, 1 in the last.
    for (at_us, seconds_left) in [
        (SECOND_US, 5),
        (2 * SECOND_US - 1, 5),
        (2 * SECOND_US, 4),
        (3 * SECOND_US, 3),
        (4 * SECOND_US, 2),
        (5 * SECOND_US, 1),
        (6 * SECOND_US - 1, 1),
    ] {
        assert_eq!(
            hold.showing(at_us),
            Some(Showing::Counting(seconds_left)),
            "at {at_us} µs"
        );
    }
    // Asked for at 6 s; held to 7 s, then let go.
    assert_eq!(
        look(&mut hold, SECOND_US + LOOK_US, 7 * SECOND_US, true),
        vec![6 * SECOND_US]
    );
    assert_eq!(hold.showing(6 * SECOND_US), Some(Showing::Outcome));
    look(&mut hold, 7 * SECOND_US, 8 * SECOND_US, false);
    // What came of it, until 3 s after the 5 s; then the screen's own page.
    assert_eq!(OUTCOME_US, 3 * SECOND_US);
    assert_eq!(hold.showing(9 * SECOND_US - 1), Some(Showing::Outcome));
    assert_eq!(hold.showing(9 * SECOND_US), None);
}

#[test]
fn what_came_of_a_hold_stays_while_boot_is_still_held() {
    let mut hold = ready();
    assert_eq!(
        look(&mut hold, SECOND_US, 12 * SECOND_US, true),
        vec![6 * SECOND_US]
    );
    assert_eq!(hold.showing(12 * SECOND_US), Some(Showing::Outcome));
    // Let go at 12 s: the release ends the hold 50 ms on, long after its 3 s.
    look(
        &mut hold,
        12 * SECOND_US,
        12 * SECOND_US + RELEASE_US,
        false,
    );
    assert_eq!(
        hold.showing(12 * SECOND_US + RELEASE_US - LOOK_US),
        Some(Showing::Outcome)
    );
    look(
        &mut hold,
        12 * SECOND_US + RELEASE_US,
        12 * SECOND_US + RELEASE_US + 1,
        false,
    );
    assert_eq!(hold.showing(12 * SECOND_US + RELEASE_US), None);
}

#[test]
fn a_hold_let_go_early_leaves_the_screen_once_its_release_has_lasted() {
    let mut hold = ready();
    look(&mut hold, SECOND_US, 3_500_000, true);
    assert_eq!(hold.showing(3_499_000), Some(Showing::Counting(3)));
    // A bounce's length, and the count goes on; past it, the screen's own page.
    look(&mut hold, 3_500_000, 3_520_000, false);
    assert_eq!(hold.showing(3_519_000), Some(Showing::Counting(3)));
    look(&mut hold, 3_520_000, 3_600_000, false);
    assert_eq!(hold.showing(3_600_000), None);
}

#[test]
fn a_new_hold_counts_again_in_place_of_the_last_ones_outcome() {
    let mut hold = ready();
    look(&mut hold, SECOND_US, 6_500_000, true);
    look(&mut hold, 6_500_000, 7 * SECOND_US, false);
    assert_eq!(
        hold.showing(7 * SECOND_US - LOOK_US),
        Some(Showing::Outcome)
    );
    look(&mut hold, 7 * SECOND_US, 7 * SECOND_US + 1, true);
    assert_eq!(hold.showing(7 * SECOND_US), Some(Showing::Counting(5)));
}

#[test]
fn a_hold_kept_open_past_5_s_by_a_bounce_still_shows_1() {
    // Up at 5.99 s for 20 ms: the 5 s pass during the bounce, and the count shows 1 until the
    // look that finds BOOT down again asks for the defaults.
    let mut hold = ready();
    let mut asked = look(&mut hold, SECOND_US, 5_990_000, true);
    asked.extend(look(&mut hold, 5_990_000, 6_010_000, false));
    assert_eq!(hold.showing(6_009_000), Some(Showing::Counting(1)));
    asked.extend(look(&mut hold, 6_010_000, 6_100_000, true));
    assert_eq!(asked, vec![6_010_000]);
}
