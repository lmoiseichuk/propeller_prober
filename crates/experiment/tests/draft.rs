//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The setup's draft** (protocol.md, "Commands"): a new draft from the defaults or the last
//! setup, each field's range, a `set` that is all or none, `copy_points`, the `item draft` lines,
//! a name that never carries a dry run's mark, values shown exactly as they read back, and the
//! material a strength limit rests on.

mod fixtures;

use experiment::draft::{self, SetOutcome, DWELL_S, LINE_LONGEST, NAME_LONGEST, SETTABLE, SWEEPS};
use experiment::strength::{Material, PLA};
use experiment::{Direction, Kind, PointNumbers, Refusal, Setup, VibrationLimits};

/// `experiment set <field>=<value>` alone on the example.
fn set_one(field: &str, value: &str) -> Result<Setup, Refusal> {
    let mut setup = fixtures::the_100_mm_example();
    match draft::set(&mut setup, &[(field, value)]) {
        Ok(_) => Ok(setup),
        Err(refusal) => Err(refusal),
    }
}

/// Whether `set` takes `field=value` on the example.
fn takes(field: &str, value: &str) -> bool {
    set_one(field, value).is_ok()
}

/// A baseline's draft, made as `experiment new kind=baseline` makes it.
fn a_baseline() -> Setup {
    draft::new(Kind::Baseline, 10, VibrationLimits::default(), None)
}

/// **`SETTABLE`**: protocol.md's fields for `experiment set`, in its order -- the sweep's,
/// `top_turn_zero` last among them, the vibration's three after the propeller's -- then
/// `dry_run`, `kind` and `direction`.
#[test]
fn settable_is_protocols_fields_then_dry_run_kind_and_direction() {
    assert_eq!(SETTABLE.len(), 26);
    assert_eq!(SETTABLE[0], "start_rpm");
    assert_eq!(SETTABLE[6], "sweeps");
    assert_eq!(SETTABLE[7], "top_turn_zero");
    assert_eq!(SETTABLE[9], "copy_points");
    assert_eq!(SETTABLE[19], "density_g_cm3");
    assert_eq!(SETTABLE[20], "watch_vibration_percent");
    assert_eq!(SETTABLE[21], "watch_vibration_floor_g");
    assert_eq!(SETTABLE[22], "vibration_limit_g");
    assert_eq!(SETTABLE[23], "dry_run");
    assert_eq!(SETTABLE[24], "kind");
    assert_eq!(SETTABLE[25], "direction");
}

/// **The vibration's three start from the kept parameters**, as the dwell does from `dwell_s`,
/// with or without a last setup, whatever the last setup ran with: they are the operator's
/// defaults, which a draft changes for its own experiment alone.
#[test]
fn a_new_draft_takes_the_vibration_s_three_from_the_kept_parameters() {
    let kept = VibrationLimits {
        watch_percent: 150.0,
        watch_floor_g: 2.5,
        limit_g: 14.0,
    };
    assert_eq!(draft::new(Kind::Propeller, 10, kept, None).vibration, kept);
    let mut last = fixtures::the_100_mm_example();
    last.vibration = VibrationLimits {
        watch_percent: 0.0,
        watch_floor_g: 0.5,
        limit_g: 16.0,
    };
    assert_eq!(
        draft::new(Kind::Propeller, 10, kept, Some(&last)).vibration,
        kept
    );
    assert_eq!(
        draft::new(Kind::Baseline, 10, kept, Some(&last)).vibration,
        kept
    );
}

/// **The vibration's three are set for one experiment**: each a number in its range, 0 turning
/// its rule off, shown back as the shortest text of its value; one out of range, empty or not a
/// number refused with its range, and nothing set.
#[test]
fn the_vibration_s_three_are_set_within_their_ranges() {
    let setup = match set_one("vibration_limit_g", "15.5") {
        Ok(setup) => setup,
        Err(refusal) => panic!("{refusal:?}"),
    };
    assert_eq!(setup.vibration.limit_g, 15.5);
    assert_eq!(
        draft::value(&setup, "vibration_limit_g"),
        Some("15.5".to_string())
    );
    let mut setup = fixtures::the_100_mm_example();
    let outcome = draft::set(
        &mut setup,
        &[
            ("watch_vibration_percent", "0"),
            ("watch_vibration_floor_g", "0.25"),
            ("vibration_limit_g", "0"),
        ],
    );
    assert_eq!(outcome, Ok(SetOutcome { copy_points: false }));
    assert_eq!(
        setup.vibration,
        VibrationLimits {
            watch_percent: 0.0,
            watch_floor_g: 0.25,
            limit_g: 0.0,
        }
    );
    assert_eq!(
        draft::value(&setup, "watch_vibration_percent"),
        Some("0".to_string())
    );
    assert_eq!(
        draft::value(&setup, "watch_vibration_floor_g"),
        Some("0.25".to_string())
    );
    // The ends are in, a step past them out.
    assert!(set_one("watch_vibration_percent", "1000").is_ok());
    assert!(set_one("watch_vibration_floor_g", "16").is_ok());
    assert!(set_one("vibration_limit_g", "16").is_ok());
    for (field, text) in [
        ("watch_vibration_percent", "1000.5"),
        ("watch_vibration_percent", "-1"),
        ("watch_vibration_floor_g", "16.5"),
        ("vibration_limit_g", "17"),
        ("vibration_limit_g", "-"),
        ("vibration_limit_g", "inf"),
        ("vibration_limit_g", "eleven"),
    ] {
        match set_one(field, text) {
            Err(refusal) => {
                assert_eq!(refusal.code, "bad_argument");
                assert!(refusal.text.contains(field), "{}", refusal.text);
            }
            Ok(_) => panic!("{field}={text} taken"),
        }
    }
    match set_one("vibration_limit_g", "17") {
        Err(refusal) => assert_eq!(
            refusal.text,
            "vibration_limit_g takes a number from 0 to 16, not 17"
        ),
        Ok(_) => panic!("17 g taken"),
    }
    // All or none: a good field before a bad one is not kept.
    let mut setup = fixtures::the_100_mm_example();
    let refused = draft::set(
        &mut setup,
        &[
            ("vibration_limit_g", "15"),
            ("watch_vibration_percent", "2000"),
        ],
    );
    assert!(refused.is_err());
    assert_eq!(setup.vibration, VibrationLimits::default());
}

/// **A new draft without a last setup**: the dwell from the parameter, protocol.md's example's
/// points with the offset left to the step, one sweep with a zero at its turn, PLA, no base, not a
/// dry run.
#[test]
fn a_new_draft_without_a_last_setup_starts_from_the_defaults() {
    let propeller = draft::new(Kind::Propeller, 12, VibrationLimits::default(), None);
    assert_eq!(propeller.kind, Kind::Propeller);
    assert_eq!(propeller.name, "propeller");
    assert!(draft::is_name(&propeller.name));
    assert_eq!(propeller.dwell_s, 12);
    assert_eq!(propeller.sweeps, 1);
    assert!(propeller.top_turn_zero);
    assert_eq!(
        propeller.points,
        PointNumbers {
            start_rpm: 3000.0,
            top_rpm: 14_000.0,
            step_up_rpm: 1000.0,
            step_down_rpm: 1000.0,
            down_offset_rpm: None,
        }
    );
    assert_eq!(propeller.propeller.material, "PLA");
    assert_eq!(propeller.propeller.diameter_mm, None);
    assert_eq!(propeller.description, "");
    assert_eq!(propeller.room_temperature_c, None);
    assert_eq!(propeller.base, None);
    assert_eq!(propeller.points_from, None);
    assert!(!propeller.dry_run);

    let baseline = a_baseline();
    assert_eq!(baseline.kind, Kind::Baseline);
    assert!(baseline.top_turn_zero);
    assert_eq!(baseline.name, "baseline");
    assert_eq!(baseline.propeller.material, "");
    assert_eq!(baseline.propeller.id, "");
}

/// **A new draft from the last setup**: its points, sweeps, zero at the turn, base, name,
/// propeller and dry run carried; the dwell from the parameter; its description and typed room
/// temperature, its own, left behind. The zero at the turn goes with the sweep to a draft of the
/// other kind too, where the check then speaks of it.
#[test]
fn a_new_draft_takes_the_last_setup_but_its_own_words() {
    let last = Setup {
        description: "the first print".to_string(),
        room_temperature_c: Some(21.5),
        dwell_s: 20,
        sweeps: 3,
        top_turn_zero: false,
        base: Some("2026-12-06_1510_motor".to_string()),
        points_from: Some("2026-12-06_1510_motor".to_string()),
        dry_run: true,
        ..fixtures::the_100_mm_example()
    };
    let next = draft::new(Kind::Propeller, 15, VibrationLimits::default(), Some(&last));
    assert_eq!(next.dwell_s, 15);
    assert_eq!(next.description, "");
    assert_eq!(next.room_temperature_c, None);
    assert_eq!(next.points, last.points);
    assert_eq!(next.sweeps, 3);
    assert!(!next.top_turn_zero);
    assert_eq!(next.base, last.base);
    assert_eq!(next.points_from, last.points_from);
    assert!(next.dry_run);
    assert_eq!(next.name, "p08a");
    assert_eq!(next.propeller, last.propeller);
    assert!(!draft::new(Kind::Baseline, 15, VibrationLimits::default(), Some(&last)).top_turn_zero);
}

/// **A baseline has no propeller**: a baseline drafted after a propeller keeps the points but
/// not the propeller nor its name; a propeller after a baseline starts from PLA.
#[test]
fn a_draft_of_the_other_kind_starts_its_name_and_propeller_afresh() {
    let after_a_propeller = draft::new(
        Kind::Baseline,
        10,
        VibrationLimits::default(),
        Some(&fixtures::the_100_mm_example()),
    );
    assert_eq!(after_a_propeller.kind, Kind::Baseline);
    assert_eq!(after_a_propeller.name, "baseline");
    assert_eq!(after_a_propeller.propeller, a_baseline().propeller);
    assert_eq!(
        after_a_propeller.points,
        fixtures::the_100_mm_example().points
    );

    let after_a_baseline = draft::new(
        Kind::Propeller,
        10,
        VibrationLimits::default(),
        Some(&a_baseline()),
    );
    assert_eq!(after_a_baseline.kind, Kind::Propeller);
    assert_eq!(after_a_baseline.name, "propeller");
    assert_eq!(after_a_baseline.propeller.material, "PLA");
}

/// **`kind` says what is on the shaft**, so that one draft serves both: a propeller's draft set to
/// a baseline drops its propeller and takes the baseline's name while it still had the default
/// one; back to a propeller, it starts from PLA; a typed name is kept both ways; the same kind
/// again changes nothing; and only the two words are taken.
#[test]
fn kind_switches_the_draft_between_a_propeller_and_the_motor_alone() {
    let mut draft = draft::new(Kind::Propeller, 10, VibrationLimits::default(), None);
    assert_eq!(draft.name, "propeller");
    draft::set(&mut draft, &[("diameter_mm", "100"), ("blades", "3")]).unwrap();
    draft::set(&mut draft, &[("kind", "baseline")]).unwrap();
    assert_eq!(draft.kind, Kind::Baseline);
    assert_eq!(draft.name, "baseline");
    assert_eq!(draft.propeller, a_baseline().propeller);
    draft::set(&mut draft, &[("kind", "propeller")]).unwrap();
    assert_eq!(draft.kind, Kind::Propeller);
    assert_eq!(draft.name, "propeller");
    assert_eq!(draft.propeller.material, "PLA");
    assert_eq!(draft.propeller.diameter_mm, None);

    let mut named = fixtures::the_100_mm_example();
    draft::set(&mut named, &[("kind", "baseline")]).unwrap();
    assert_eq!(named.name, "p08a");
    draft::set(&mut named, &[("kind", "propeller")]).unwrap();
    assert_eq!(named.name, "p08a");

    let example = fixtures::the_100_mm_example();
    assert_eq!(set_one("kind", "propeller").unwrap(), example);
    // In one set, the kind first, then the fields it allows.
    let mut baseline = a_baseline();
    draft::set(
        &mut baseline,
        &[("kind", "propeller"), ("diameter_mm", "120")],
    )
    .unwrap();
    assert_eq!(baseline.propeller.diameter_mm, Some(120.0));
    for word in ["", "Baseline", "motor", "-"] {
        assert_eq!(
            set_one("kind", word).unwrap_err().code,
            "bad_argument",
            "{word}"
        );
    }
}

/// **`direction` is the ESC's own, `normal`, or `reversed`**, in a propeller's draft or a
/// baseline's, and a new draft keeps the last setup's; any other word is refused.
#[test]
fn direction_is_normal_or_reversed() {
    assert_eq!(
        draft::new(Kind::Propeller, 10, VibrationLimits::default(), None).direction,
        Direction::Normal
    );
    let reversed = set_one("direction", "reversed").unwrap();
    assert_eq!(reversed.direction, Direction::Reversed);
    let mut baseline = a_baseline();
    draft::set(&mut baseline, &[("direction", "reversed")]).unwrap();
    assert_eq!(baseline.direction, Direction::Reversed);
    assert_eq!(
        draft::new(
            Kind::Propeller,
            10,
            VibrationLimits::default(),
            Some(&reversed)
        )
        .direction,
        Direction::Reversed
    );
    for word in ["", "Reversed", "clockwise", "-"] {
        assert_eq!(
            set_one("direction", word).unwrap_err().code,
            "bad_argument",
            "{word}"
        );
    }
}

/// **The dwell takes 5 to 30 s**, whole seconds, the microphones' buffers holding 30 s.
#[test]
fn the_dwell_takes_5_to_30_s() {
    assert_eq!(DWELL_S, 5..=30);
    assert!(!takes("dwell_s", "4"));
    assert!(takes("dwell_s", "5"));
    assert!(takes("dwell_s", "30"));
    assert!(!takes("dwell_s", "31"));
    assert!(!takes("dwell_s", "10.5"));
    assert!(!takes("dwell_s", "-"));
    assert!(!takes("dwell_s", "ten"));
    assert_eq!(set_one("dwell_s", "25").unwrap().dwell_s, 25);
}

/// **Sweeps take 1 to 10.**
#[test]
fn sweeps_take_1_to_10() {
    assert_eq!(SWEEPS, 1..=10);
    assert!(!takes("sweeps", "0"));
    assert!(takes("sweeps", "1"));
    assert!(takes("sweeps", "10"));
    assert!(!takes("sweeps", "11"));
    assert_eq!(set_one("sweeps", "4").unwrap().sweeps, 4);
}

/// **A name is 1 to 40 letters, digits, `-` and `_`**; `-` alone is a line's "no value".
#[test]
fn a_name_is_1_to_40_letters_digits_dashes_and_underscores() {
    assert_eq!(NAME_LONGEST, 40);
    assert!(draft::is_name("p08a"));
    assert!(draft::is_name("p08a-v2_long"));
    assert!(draft::is_name(&"a".repeat(40)));
    assert!(!draft::is_name(&"a".repeat(41)));
    assert!(!draft::is_name(""));
    assert!(!draft::is_name("-"));
    assert!(!draft::is_name("p08a.v2"));
    assert!(!draft::is_name("p08/a"));
    assert!(!draft::is_name("hélice"));
    assert!(takes("name", "p08b"));
    assert!(!takes("name", &"a".repeat(41)));
    assert!(!takes("name", "-"));
    assert_eq!(set_one("name", "p08b").unwrap().name, "p08b");
}

/// **A description is printable ASCII that fits the 200-byte line**: `experiment set
/// description=` and at most 173 characters; `-` clears it.
#[test]
fn a_description_is_printable_ascii_that_fits_the_line() {
    assert_eq!(LINE_LONGEST, 200);
    let longest = "x".repeat(173);
    assert_eq!(
        format!("experiment set description={longest}").len(),
        LINE_LONGEST
    );
    assert!(takes("description", &longest));
    assert!(!takes("description", &"x".repeat(174)));
    let words = "a quiet print, 2 blades; 100% infill (v2) ~ ok";
    assert_eq!(set_one("description", words).unwrap().description, words);
    assert!(!takes("description", "tab\there"));
    assert!(!takes("description", "café"));
    let mut cleared = set_one("description", "words").unwrap();
    draft::set(&mut cleared, &[("description", "-")]).unwrap();
    assert_eq!(cleared.description, "");
}

/// **The five numbers are whole RPM**, 1 to 100,000; the offset 0 to 100,000, or `-` for the
/// down step.
#[test]
fn the_five_numbers_are_whole_rpm() {
    for field in ["start_rpm", "top_rpm", "step_up_rpm", "step_down_rpm"] {
        assert!(takes(field, "1"), "{field}");
        assert!(takes(field, "100000"), "{field}");
        assert!(!takes(field, "0"), "{field}");
        assert!(!takes(field, "100001"), "{field}");
        assert!(!takes(field, "2500.5"), "{field}");
        assert!(!takes(field, "-"), "{field}");
        assert!(!takes(field, "-1000"), "{field}");
    }
    assert_eq!(
        set_one("start_rpm", "2500").unwrap().points.start_rpm,
        2500.0
    );
    assert_eq!(
        set_one("down_offset_rpm", "0")
            .unwrap()
            .points
            .down_offset_rpm,
        Some(0.0)
    );
    assert_eq!(
        set_one("down_offset_rpm", "-")
            .unwrap()
            .points
            .down_offset_rpm,
        None
    );
    assert!(!takes("down_offset_rpm", "-500"));
}

/// **The propeller's numbers take their ranges**, each cleared by `-`; `inf` and `NaN`, which
/// `parse` reads, are refused.
#[test]
fn the_propellers_fields_take_their_ranges() {
    assert_eq!(
        set_one("diameter_mm", "76.2")
            .unwrap()
            .propeller
            .diameter_mm,
        Some(76.2)
    );
    assert!(!takes("diameter_mm", "10"));
    assert!(!takes("diameter_mm", "300"));
    assert!(!takes("diameter_mm", "inf"));
    assert!(!takes("diameter_mm", "NaN"));
    assert_eq!(
        set_one("diameter_mm", "-").unwrap().propeller.diameter_mm,
        None
    );
    assert_eq!(set_one("blades", "3").unwrap().propeller.blades, Some(3));
    assert!(!takes("blades", "0"));
    assert!(!takes("blades", "2.5"));
    assert_eq!(
        set_one("mass_g", "3.25").unwrap().propeller.mass_g,
        Some(3.25)
    );
    assert!(!takes("mass_g", "-1"));
    assert_eq!(
        set_one("layer_strength_mpa", "20")
            .unwrap()
            .propeller
            .layer_strength_mpa,
        Some(20.0)
    );
    assert!(!takes("layer_strength_mpa", "0.5"));
    assert_eq!(
        set_one("density_g_cm3", "1.27")
            .unwrap()
            .propeller
            .density_g_cm3,
        Some(1.27)
    );
    // A density of 0.124 typed for 1.24 would raise the limit √10 times: out of range.
    assert!(!takes("density_g_cm3", "0.124"));
    assert_eq!(set_one("propeller", "p09").unwrap().propeller.id, "p09");
    assert!(!takes("propeller", "p/09"));
    assert_eq!(
        set_one("material", "PETG").unwrap().propeller.material,
        "PETG"
    );
    assert_eq!(set_one("material", "-").unwrap().propeller.material, "");
}

/// **The room's temperature** as typed, used only without an SHT45: a number, or `-`.
#[test]
fn the_rooms_temperature_is_a_number_or_none() {
    assert_eq!(
        set_one("room_temperature_c", "21.5")
            .unwrap()
            .room_temperature_c,
        Some(21.5)
    );
    assert_eq!(
        set_one("room_temperature_c", "-3")
            .unwrap()
            .room_temperature_c,
        Some(-3.0)
    );
    assert!(!takes("room_temperature_c", "120"));
    assert_eq!(
        set_one("room_temperature_c", "-")
            .unwrap()
            .room_temperature_c,
        None
    );
}

/// **A baseline measures the motor alone**: a propeller's field is refused in it, but may be
/// cleared.
#[test]
fn a_propeller_field_is_refused_in_a_baseline_but_may_be_cleared() {
    let mut baseline = a_baseline();
    let refused = draft::set(&mut baseline, &[("diameter_mm", "100")]).unwrap_err();
    assert_eq!(refused.code, "bad_argument");
    assert!(refused.text.contains("baseline"), "{}", refused.text);
    for field in [
        "propeller",
        "diameter_mm",
        "blades",
        "mass_g",
        "material",
        "layer_strength_mpa",
        "density_g_cm3",
    ] {
        assert!(
            draft::set(&mut baseline, &[(field, "-")]).is_ok(),
            "{field}"
        );
    }
    assert!(draft::set(&mut baseline, &[("top_rpm", "20000")]).is_ok());
}

/// **`top_turn_zero` is yes or no**, shown as it is set: a zero at the top's turn, or the motor
/// running on into the down leg. A baseline takes either, as its motor turns all the same.
#[test]
fn top_turn_zero_is_yes_or_no() {
    let without = set_one("top_turn_zero", "no").unwrap();
    assert!(!without.top_turn_zero);
    assert_eq!(
        draft::value(&without, "top_turn_zero"),
        Some("no".to_string())
    );
    let with = set_one("top_turn_zero", "yes").unwrap();
    assert!(with.top_turn_zero);
    assert_eq!(
        draft::value(&with, "top_turn_zero"),
        Some("yes".to_string())
    );
    for typed in ["true", "1", "off", "", "-"] {
        match set_one("top_turn_zero", typed) {
            Err(refusal) => {
                assert_eq!(refusal.code, "bad_argument");
                assert_eq!(
                    refusal.text,
                    format!("top_turn_zero takes yes or no, not {typed}")
                );
            }
            Ok(_) => panic!("{typed} taken"),
        }
    }
    let mut baseline = a_baseline();
    assert!(draft::set(&mut baseline, &[("top_turn_zero", "no")]).is_ok());
    assert!(!baseline.top_turn_zero);
}

/// **`dry_run` is yes or no**: a rehearsal in which the motor never turns, or a real run.
#[test]
fn dry_run_is_yes_or_no() {
    assert!(set_one("dry_run", "yes").unwrap().dry_run);
    assert!(!set_one("dry_run", "no").unwrap().dry_run);
    assert!(!takes("dry_run", "true"));
    assert!(!takes("dry_run", "1"));
}

/// **A base is an experiment's id**: its date, its time and its name, a dry run's with `dry_`;
/// `-` clears it.
#[test]
fn a_base_is_an_experiment_id() {
    assert_eq!(
        set_one("base", "2026-12-06_1510_p08a").unwrap().base,
        Some("2026-12-06_1510_p08a".to_string())
    );
    assert!(takes("base", "2026-12-06_1510_dry_p08a"));
    let forty = "a".repeat(40);
    assert!(takes("base", &format!("2026-12-06_1510_dry_{forty}")));
    assert!(takes("base", &format!("2026-12-06_1510_{forty}")));
    assert!(!takes("base", &format!("2026-12-06_1510_{forty}a")));
    assert!(!takes("base", "p08a"));
    assert!(!takes("base", "2026-12-06_151_p08a"));
    assert!(!takes("base", "2026-12-6_1510_p08a"));
    assert!(!takes("base", "2026-12-06_1510_"));
    assert!(!takes("base", "2026-12-06T1510_p08a"));
    assert_eq!(set_one("base", "-").unwrap().base, None);
}

/// **A `set` is all or none**: one field out of range among good ones and nothing changes; the
/// refusal is that field's, `bad_argument`.
#[test]
fn a_set_is_all_or_none() {
    let mut setup = fixtures::the_100_mm_example();
    let refused = draft::set(
        &mut setup,
        &[("start_rpm", "2000"), ("dwell_s", "40"), ("sweeps", "2")],
    )
    .unwrap_err();
    assert_eq!(refused.code, "bad_argument");
    assert!(refused.text.starts_with("dwell_s"), "{}", refused.text);
    assert_eq!(setup, fixtures::the_100_mm_example());

    let outcome = draft::set(
        &mut setup,
        &[("start_rpm", "2000"), ("dwell_s", "20"), ("sweeps", "2")],
    )
    .unwrap();
    assert_eq!(outcome, SetOutcome { copy_points: false });
    assert_eq!(setup.points.start_rpm, 2000.0);
    assert_eq!(setup.dwell_s, 20);
    assert_eq!(setup.sweeps, 2);

    // The first refusal is the one answered.
    let first = draft::set(&mut setup, &[("sweeps", "0"), ("dwell_s", "0")]).unwrap_err();
    assert!(first.text.starts_with("sweeps"), "{}", first.text);
}

/// **A field `set` does not take** is refused: an unknown one and `points_from`.
#[test]
fn a_field_set_does_not_take_is_refused() {
    for field in ["nonsense", "points_from", "id"] {
        let refused = set_one(field, "x").unwrap_err();
        assert_eq!(refused.code, "bad_argument", "{field}");
    }
}

/// **`copy_points=yes`** needs a base, in the same `set` or before; it asks the firmware for the
/// base's numbers, and [`draft::copy_points`] puts them in, still editable, with `points_from`.
#[test]
fn copy_points_asks_for_the_bases_numbers_and_puts_them_in() {
    let mut setup = fixtures::the_100_mm_example();
    assert!(draft::set(&mut setup, &[("copy_points", "yes")]).is_err());
    assert!(draft::set(&mut setup, &[("copy_points", "maybe")]).is_err());

    let base = "2026-12-06_1510_motor";
    let outcome = draft::set(&mut setup, &[("base", base), ("copy_points", "yes")]).unwrap();
    assert_eq!(outcome, SetOutcome { copy_points: true });
    // Nothing copied yet: the firmware reads the base's config.json first.
    assert_eq!(setup.points, fixtures::the_100_mm_example().points);

    let bases = PointNumbers {
        start_rpm: 5000.0,
        top_rpm: 19_000.0,
        step_up_rpm: 2000.0,
        step_down_rpm: 2000.0,
        down_offset_rpm: Some(1000.0),
    };
    draft::copy_points(&mut setup, base, &bases);
    assert_eq!(setup.points, bases);
    assert_eq!(setup.points_from, Some(base.to_string()));

    // Still editable.
    draft::set(&mut setup, &[("top_rpm", "18000")]).unwrap();
    assert_eq!(setup.points.top_rpm, 18_000.0);

    // With the base already set, `copy_points=yes` alone is taken; `no` asks nothing.
    assert_eq!(
        draft::set(&mut setup, &[("copy_points", "yes")]).unwrap(),
        SetOutcome { copy_points: true }
    );
    assert_eq!(
        draft::set(&mut setup, &[("copy_points", "no")]).unwrap(),
        SetOutcome { copy_points: false }
    );
}

/// **`experiment show`**: `kind`, every field `set` takes but `copy_points`, then `points_from`,
/// one `item draft` line each, `-` for none.
#[test]
fn show_lists_kind_every_field_and_points_from() {
    let lines = draft::show(&fixtures::the_100_mm_example());
    let expected = [
        "item draft kind=propeller",
        "item draft start_rpm=3000",
        "item draft top_rpm=14000",
        "item draft step_up_rpm=1000",
        "item draft step_down_rpm=1000",
        "item draft down_offset_rpm=500",
        "item draft dwell_s=10",
        "item draft sweeps=1",
        "item draft top_turn_zero=yes",
        "item draft base=-",
        "item draft name=p08a",
        "item draft room_temperature_c=-",
        "item draft description=-",
        "item draft propeller=p08a",
        "item draft diameter_mm=100",
        "item draft blades=2",
        "item draft mass_g=-",
        "item draft material=PLA",
        "item draft layer_strength_mpa=-",
        "item draft density_g_cm3=-",
        "item draft watch_vibration_percent=100",
        "item draft watch_vibration_floor_g=1",
        "item draft vibration_limit_g=11",
        "item draft dry_run=no",
        "item draft direction=normal",
        "item draft points_from=-",
    ];
    assert_eq!(lines, expected);
}

/// **What is shown is what `set` takes back**: every value `show` prints, set again, is taken and
/// leaves the draft as it was -- the check relies on it to hold a draft read back to the ranges.
#[test]
fn every_value_shown_is_taken_back_unchanged() {
    let mut full = fixtures::the_100_mm_example();
    draft::set(
        &mut full,
        &[
            ("base", "2026-12-06_1510_motor"),
            ("room_temperature_c", "21.5"),
            ("mass_g", "3.25"),
            ("material", "PETG"),
            ("layer_strength_mpa", "20"),
            ("density_g_cm3", "1.27"),
            ("dry_run", "yes"),
            ("top_turn_zero", "no"),
            ("description", "a description with spaces, and commas"),
            ("watch_vibration_percent", "137.5"),
            ("watch_vibration_floor_g", "0.3"),
            ("vibration_limit_g", "15.25"),
        ],
    )
    .unwrap();
    for setup in [fixtures::the_100_mm_example(), full, a_baseline()] {
        for field in SETTABLE {
            if field == "copy_points" {
                continue;
            }
            let shown = draft::value(&setup, field).unwrap();
            let mut again = setup.clone();
            assert!(
                draft::set(&mut again, &[(field, shown.as_str())]).is_ok(),
                "{field}={shown}"
            );
            assert_eq!(again, setup, "{field}={shown}");
        }
    }
}

/// **`value`** is `None` for a name that is not a field, and for `copy_points`, an action.
#[test]
fn value_is_none_for_a_name_that_is_not_a_field() {
    let example = fixtures::the_100_mm_example();
    assert_eq!(draft::value(&example, "nonsense"), None);
    assert_eq!(draft::value(&example, "copy_points"), None);
    assert_eq!(
        draft::value(&example, "kind"),
        Some("propeller".to_string())
    );
    assert_eq!(draft::value(&example, "points_from"), Some("-".to_string()));
}

/// **The material for the strength limit**: PLA unless both the layer strength and the density
/// are typed (protocol.md, "The pages").
#[test]
fn the_material_is_pla_unless_both_numbers_are_typed() {
    let mut propeller = fixtures::the_100_mm_example().propeller;
    assert_eq!(draft::material(&propeller), PLA);
    propeller.material = "PETG".to_string();
    assert_eq!(draft::material(&propeller), PLA);
    propeller.layer_strength_mpa = Some(20.0);
    assert_eq!(draft::material(&propeller), PLA);
    propeller.density_g_cm3 = Some(1.27);
    assert_eq!(
        draft::material(&propeller),
        Material {
            layer_strength_mpa: 20.0,
            density_g_cm3: 1.27,
        }
    );
    propeller.layer_strength_mpa = None;
    assert_eq!(draft::material(&propeller), PLA);
}

/// **draft.rs's interface, held still** (tests/types.rs says how): the setup's fields. A
/// signature whose answer borrows from an argument is written with `for<'a>`; Clippy would have
/// such a long type named with a `type` alias, but here it is spelled out whole on purpose, as
/// the signature it holds still.
#[test]
#[allow(clippy::type_complexity)]
fn draft_keeps_its_signatures() {
    use experiment::draft::{self, SetOutcome};
    use experiment::strength::Material;
    use experiment::{Kind, PointNumbers, Propeller, Refusal, Setup};
    let _: [&str; 26] = draft::SETTABLE;
    let _: std::ops::RangeInclusive<u32> = draft::DWELL_S;
    let _: std::ops::RangeInclusive<u32> = draft::SWEEPS;
    let _: usize = draft::NAME_LONGEST;
    let _: usize = draft::LINE_LONGEST;
    let _: &str = draft::DRY_RUN_MARK;
    let _: std::ops::RangeInclusive<f32> = draft::VIBRATION_PERCENT;
    let _: std::ops::RangeInclusive<f32> = draft::VIBRATION_FLOOR_G;
    let _: std::ops::RangeInclusive<f32> = draft::VIBRATION_LIMIT_G;
    let _: for<'a> fn(Kind, u32, VibrationLimits, Option<&'a Setup>) -> Setup = draft::new;
    let _: for<'a, 'b, 'c, 'd> fn(
        &'a mut Setup,
        &'b [(&'c str, &'d str)],
    ) -> Result<SetOutcome, Refusal> = draft::set;
    let _: fn(&Setup, &str) -> Option<String> = draft::value;
    let _: fn(&Setup) -> Vec<String> = draft::show;
    let _: fn(&mut Setup, &str, &PointNumbers) = draft::copy_points;
    let _: fn(&str) -> bool = draft::is_name;
    let _: fn(&str) -> bool = draft::has_dry_run_mark;
    let _: fn(&Propeller) -> Material = draft::material;
    let _ = SetOutcome { copy_points: true };
}

/// **A name never begins with `dry_`, in any case**: a dry run's id is
/// `<YYYY-MM-DD>_<HHMM>_dry_<name>`, and a real experiment named `dry_p08a` would carry the
/// rehearsal's mark, or share a folder on the card's FAT, which tells no case apart, with a dry
/// run of `p08a` started in the same minute. A name that merely starts with the word is a name.
#[test]
fn a_name_never_begins_with_the_dry_runs_mark() {
    for name in ["dry_p08a", "DRY_p08a", "Dry_", "dRy_x"] {
        assert!(draft::has_dry_run_mark(name), "{name}");
        match set_one("name", name) {
            Err(refusal) => {
                assert_eq!(refusal.code, "bad_argument");
                assert_eq!(
                    refusal.text,
                    format!("name may not begin with dry_, which marks a dry run's id, not {name}")
                );
            }
            Ok(_) => panic!("{name} taken"),
        }
    }
    for name in ["dry", "dryer", "dry-run", "p08a_dry_", "d"] {
        assert!(!draft::has_dry_run_mark(name), "{name}");
        assert!(takes("name", name), "{name}");
    }
    // A propeller's id and a material are words, not the experiment's name.
    assert!(takes("propeller", "dry_p08a"));
    // A dry run's id is still a base.
    assert!(takes("base", "2026-12-06_1510_dry_p08a"));
}

/// **A value is shown exactly as it reads back**, never rounded: the shortest text that is the
/// same `f32`, so that a page sending back the fields it was shown changes nothing, and the check
/// holds a read-back value just outside its range to it.
#[test]
fn a_value_is_shown_exactly_as_it_reads_back() {
    let mut setup = fixtures::the_100_mm_example();
    draft::set(
        &mut setup,
        &[
            ("room_temperature_c", "21.55"),
            ("mass_g", "3.0001"),
            ("material", "PETG"),
            ("layer_strength_mpa", "17.25"),
            ("density_g_cm3", "1.2345"),
            ("diameter_mm", "76.123"),
        ],
    )
    .unwrap();
    for (field, typed) in [
        ("room_temperature_c", "21.55"),
        ("mass_g", "3.0001"),
        ("layer_strength_mpa", "17.25"),
        ("density_g_cm3", "1.2345"),
        ("diameter_mm", "76.123"),
    ] {
        assert_eq!(draft::value(&setup, field), Some(typed.to_string()));
    }
    // Read back from a config.json, a diameter just under 20 mm shows as it is, and `set` refuses
    // it; rounded, it would have shown 20 and passed.
    setup.propeller.diameter_mm = Some(19.999);
    let shown = draft::value(&setup, "diameter_mm").unwrap();
    assert_eq!(shown, "19.999");
    let mut again = setup.clone();
    assert!(draft::set(&mut again, &[("diameter_mm", shown.as_str())]).is_err());
}
