//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The stopped page's sentence** (src/banner.rs; protocol.md, "A stop"), made once for the page
//! and the screen alike: protocol.md's own word for word, and the same four parts for every other
//! stop -- the cause and its value, the point's target, where the run was, what to do -- with the
//! inspection asked exactly where protocol.md asks for one.

use experiment::banner::{self, BannerFacts};
use experiment::{Axis, Fired, Leg, Stop, StopReason, WaitReason, WatchRule};

/// A stop at sweep 2's eleventh up point, targeting 13,000 RPM, as protocol.md's.
fn stopped(reason: StopReason, value: &str) -> BannerFacts {
    BannerFacts {
        why: WaitReason::Stopped(Stop {
            time_us: 296_512_340,
            reason,
            value: value.to_string(),
        }),
        fired: None,
        target_rpm: Some(13_000.0),
        sweep: Some(2),
        leg: Some(Leg::Up),
        point: Some(11),
    }
}

/// The rule that fired, with its excursion and how long it took.
fn fired(rule: WatchRule, excursion: f32, over_us: i64) -> Option<Fired> {
    Some(Fired {
        rule,
        excursion,
        over_us,
        time_us: 296_512_340,
        axis: None,
    })
}

/// **protocol.md's sentence, word for word** ("A stop").
#[test]
fn the_watchs_banner_is_protocols_word_for_word() {
    let facts = BannerFacts {
        fired: fired(WatchRule::Thrust, -48.0, 300_000),
        ..stopped(StopReason::Watch(WatchRule::Thrust), "-48")
    };
    assert_eq!(
        banner::banner(&facts),
        "Stopped by the watch: thrust fell 48 % in 0.3 s at 13,000 RPM, sweep 2, up leg, point 11. \
         Unplug the charger to inspect the propeller."
    );
}

/// **Each rule in its own words**: power and speed in %, sound in dB above its median; a rise
/// rises; a 50 ms excursion reads 0.05 s, not 0.1.
#[test]
fn each_rule_of_the_watch_says_its_quantity() {
    let power = BannerFacts {
        fired: fired(WatchRule::Power, 14.6, 100_000),
        ..stopped(StopReason::Watch(WatchRule::Power), "14.6")
    };
    assert_eq!(
        banner::banner(&power),
        "Stopped by the watch: power rose 15 % in 0.1 s at 13,000 RPM, sweep 2, up leg, point 11. \
         Unplug the charger to inspect the propeller."
    );
    let sound = BannerFacts {
        fired: fired(WatchRule::Sound, 12.4, 200_000),
        ..stopped(StopReason::Watch(WatchRule::Sound), "12.4")
    };
    assert!(
        banner::banner(&sound).starts_with("Stopped by the watch: sound rose 12 dB in 0.2 s at")
    );
    let speed = BannerFacts {
        fired: fired(WatchRule::Speed, -5.6, 50_000),
        ..stopped(StopReason::Watch(WatchRule::Speed), "-5.6")
    };
    assert!(banner::banner(&speed).starts_with("Stopped by the watch: speed fell 6 % in 0.05 s at"));
}

/// **The vibration rule names its axis**, from the rule's facts: "vibration y rose 140 % in
/// 0.5 s"; without the facts, the stop's value alone, with no axis and no time.
#[test]
fn the_vibration_rule_names_its_axis() {
    let mut fired = fired(WatchRule::Vibration, 140.2, 500_000);
    if let Some(found) = fired.as_mut() {
        found.axis = Some(Axis::Y);
    }
    let vibration = BannerFacts {
        fired,
        target_rpm: Some(6_700.0),
        sweep: Some(1),
        point: Some(4),
        ..stopped(StopReason::Watch(WatchRule::Vibration), "+140.2")
    };
    assert_eq!(
        banner::banner(&vibration),
        "Stopped by the watch: vibration y rose 140 % in 0.5 s at 6,700 RPM, sweep 1, up leg, \
         point 4. Unplug the charger to inspect the propeller."
    );
    let from_value = stopped(StopReason::Watch(WatchRule::Vibration), "+140.2");
    assert!(banner::banner(&from_value)
        .starts_with("Stopped by the watch: vibration rose 140 % at 13,000 RPM, sweep 2"));
}

/// **The vibration ceiling says its axis, its level, the ceiling and the motor's speed**, from
/// its stop's value, and never the point's target, which a ramp had not reached; without a speed,
/// none; a value of another form is said as it is. It asks for the inspection.
#[test]
fn the_vibration_ceiling_says_where_it_stopped() {
    let ceiling = BannerFacts {
        target_rpm: Some(5_950.0),
        sweep: Some(1),
        leg: Some(Leg::Down),
        point: Some(4),
        ..stopped(StopReason::VibrationHigh, "y:11.42:11:5937")
    };
    assert_eq!(
        banner::banner(&ceiling),
        "Stopped by the vibration ceiling: the y axis at 11.42 g RMS over 0.5 s, above its 11 g, \
         at 5,937 RPM, sweep 1, down leg, point 4. Unplug the charger to inspect the propeller."
    );
    assert_eq!(
        banner::banner(&stopped(StopReason::VibrationHigh, "z:16.00:15.5:-")),
        "Stopped by the vibration ceiling: the z axis at 16.00 g RMS over 0.5 s, above its 15.5 \
         g, sweep 2, up leg, point 11. Unplug the charger to inspect the propeller."
    );
    assert_eq!(
        banner::banner(&stopped(StopReason::VibrationHigh, "loud")),
        "Stopped by the vibration ceiling: loud, sweep 2, up leg, point 11. Unplug the charger to \
         inspect the propeller."
    );
}

/// **Without the rule's facts** the stop's value gives the excursion, with no time; a value that
/// is no number leaves the rule named.
#[test]
fn a_watch_stop_without_its_facts_says_what_it_can() {
    let from_value = stopped(StopReason::Watch(WatchRule::Thrust), "-48");
    assert!(banner::banner(&from_value)
        .starts_with("Stopped by the watch: thrust fell 48 % at 13,000 RPM, sweep 2"));
    let no_number = stopped(StopReason::Watch(WatchRule::Power), "-");
    assert!(banner::banner(&no_number)
        .starts_with("Stopped by the watch's power rule at 13,000 RPM, sweep 2"));
}

/// **A client's own stop and a lost link need nothing more** (protocol.md, "After a stop or a
/// reset"): no inspection asked.
#[test]
fn a_clients_stop_and_a_lost_link_ask_for_no_inspection() {
    assert_eq!(
        banner::banner(&stopped(StopReason::Client, "browser1")),
        "Stopped by browser1's stop at 13,000 RPM, sweep 2, up leg, point 11."
    );
    assert_eq!(
        banner::banner(&stopped(StopReason::Heartbeat, "3012")),
        "Stopped: no sign of life from the last client for 3,012 ms at 13,000 RPM, sweep 2, up \
         leg, point 11."
    );
    // 0 when the connection closed (protocol.md, "Limits").
    assert_eq!(
        banner::banner(&stopped(StopReason::Heartbeat, "0")),
        "Stopped: the last client's connection closed at 13,000 RPM, sweep 2, up leg, point 11."
    );
}

/// **Every other stop asks for the inspection**, and every sentence ends as a sentence does.
#[test]
fn every_stop_but_a_clients_or_a_lost_links_asks_for_the_inspection() {
    for reason in StopReason::ALL {
        let text = banner::banner(&stopped(reason, "100"));
        let asks = text.ends_with(". Unplug the charger to inspect the propeller.");
        let needs = !matches!(reason, StopReason::Client | StopReason::Heartbeat);
        assert_eq!(asks, needs, "{}: {text}", reason.word());
        assert!(text.ends_with('.'), "{text}");
        assert!(text.is_ascii(), "{text}");
    }
}

/// **A limit's value as protocol.md writes numbers**: thousands separated by commas, the unit
/// after a space.
#[test]
fn a_limits_value_is_written_as_the_documents_write_numbers() {
    assert_eq!(
        banner::banner(&stopped(StopReason::SupplyHigh, "10512")),
        "Stopped: the supply rose to 10,512 mV at 13,000 RPM, sweep 2, up leg, point 11. \
         Unplug the charger to inspect the propeller."
    );
    // The speed is the overspeed's value itself: the target beside it would only confuse.
    assert_eq!(
        banner::banner(&stopped(StopReason::Overspeed, "14916")),
        "Stopped for overspeed: 14,916 RPM, sweep 2, up leg, point 11. Unplug the charger to \
         inspect the propeller."
    );
    assert!(banner::banner(&stopped(StopReason::ForceLimit, "112.4"))
        .starts_with("Stopped by the force limit: 112.4 g on the cell at 13,000 RPM"));
    assert!(banner::banner(&stopped(StopReason::PowerHigh, "41.25"))
        .starts_with("Stopped by the hard power limit: 41.25 W at"));
    assert!(banner::banner(&stopped(StopReason::Trip, "watch_thrust"))
        .starts_with("Stopped by trip: watch_thrust fired at 13,000 RPM"));
}

/// **A stop in the silence**: no sweep, no target, so the cause alone.
#[test]
fn a_stop_in_the_silence_says_its_cause_alone() {
    let facts = BannerFacts {
        target_rpm: None,
        sweep: None,
        leg: None,
        point: None,
        ..stopped(StopReason::Client, "usb")
    };
    assert_eq!(banner::banner(&facts), "Stopped by usb's stop.");
    // A zero's target is no speed to name.
    let zero = BannerFacts {
        target_rpm: Some(0.0),
        leg: None,
        point: None,
        ..stopped(StopReason::EscSilent, "104")
    };
    assert_eq!(
        banner::banner(&zero),
        "Stopped: no reply from the ESC for 104 ms, sweep 2. Unplug the charger to inspect the \
         propeller."
    );
}

/// **An arming that failed in the run** (proposed beside protocol.md, which does not cover it)
/// says what the ESC answered, and that nothing turned, so no inspection is needed.
#[test]
fn an_arming_that_failed_says_what_the_esc_answered() {
    let facts = BannerFacts {
        why: WaitReason::NotArmed {
            time_us: 410_000_000,
            code: "esc_silent".to_string(),
        },
        fired: None,
        target_rpm: None,
        sweep: Some(2),
        leg: None,
        point: None,
    };
    assert_eq!(
        banner::banner(&facts),
        "The ESC did not arm: it did not answer, sweep 2. Nothing turned, so no inspection is \
         needed."
    );
    let supply = BannerFacts {
        why: WaitReason::NotArmed {
            time_us: 410_000_000,
            code: "supply".to_string(),
        },
        ..facts.clone()
    };
    assert_eq!(
        banner::banner(&supply),
        "The ESC did not arm: the supply was not read, not there, or above the stand's \
         21,000 mV, sweep 2. Nothing turned, so no inspection is needed."
    );
    let other = BannerFacts {
        why: WaitReason::NotArmed {
            time_us: 410_000_000,
            code: "dshot".to_string(),
        },
        ..facts
    };
    assert!(banner::banner(&other).starts_with("The ESC did not arm: arm answered dshot, sweep 2."));
}

/// **A speed refused in the run** (proposed beside protocol.md, which does not cover it) says
/// what motor.rs answered, at the point's target, and that the frames were stopped with nothing
/// failed, so no inspection is needed.
#[test]
fn a_refused_speed_says_what_the_motor_answered() {
    let facts = BannerFacts {
        why: WaitReason::SpeedRefused {
            time_us: 12_000_000,
            code: "not_armed".to_string(),
        },
        fired: None,
        target_rpm: Some(9000.0),
        sweep: Some(1),
        leg: Some(Leg::Up),
        point: Some(7),
    };
    assert_eq!(
        banner::banner(&facts),
        "The motor refused the speed: the ESC was not armed at 9,000 RPM, sweep 1, up leg, point \
         7. The frames to the ESC were stopped; nothing failed on the stand, so no inspection is \
         needed."
    );
    let other = BannerFacts {
        why: WaitReason::SpeedRefused {
            time_us: 12_000_000,
            code: "busy".to_string(),
        },
        ..facts
    };
    assert!(banner::banner(&other).starts_with("The motor refused the speed: speed answered busy"));
    let no_lowest_steady = BannerFacts {
        why: WaitReason::SpeedRefused {
            time_us: 12_000_000,
            code: "no_lowest_steady".to_string(),
        },
        ..other
    };
    assert!(banner::banner(&no_lowest_steady).starts_with(
        "The motor refused the speed: motor.lowest_steady_rpm is not set at 9,000 RPM"
    ));
}

/// **banner.rs's interface, held still** (tests/types.rs says how): the stopped page's sentence.
#[test]
fn banner_keeps_its_signature() {
    use experiment::banner::{self, BannerFacts};
    use experiment::{Fired, Leg, Stop, StopReason, WaitReason, WatchRule};
    let _: fn(&BannerFacts) -> String = banner::banner;
    let _ = BannerFacts {
        why: WaitReason::Stopped(Stop {
            time_us: 0,
            reason: StopReason::Watch(WatchRule::Thrust),
            value: "-48".to_string(),
        }),
        fired: Some(Fired {
            rule: WatchRule::Thrust,
            excursion: -48f32,
            over_us: 300_000i64,
            time_us: 0i64,
            axis: None,
        }),
        target_rpm: Some(13_000f32),
        sweep: Some(2u32),
        leg: Some(Leg::Up),
        point: Some(11u32),
    };
}
