//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **`experiment check`** (protocol.md, "Points", the findings table): the example on a good
//! bench has no finding; each refusal and each warning then comes from one change to it, and
//! nothing else does; the counts in the reply; the `check` lines, refusals first; Start's
//! refusal; and the dry run's two waived refusals as notes, every other refusal standing.

mod fixtures;

use experiment::check::{self, Board, Checked, Conditions, Level};
use experiment::{draft, plan, Kind, Position, RunParameters, Setup};

/// A day, in milliseconds.
const DAY_MS: i64 = 86_400_000;

/// Today's date on the board's clock: 2026-12-13, 12:00 UTC.
const TODAY_MS: i64 = 1_797_163_200_000;

/// The base the tests compare with: a baseline's id.
const BASE_ID: &str = "2026-12-06_1510_motor";

/// **Today's conditions**, which a base run on the same bench shares.
fn today() -> Conditions {
    Conditions {
        date_unix_ms: Some(TODAY_MS),
        room_temperature_c: Some(21.0),
        supply_rest_mv: Some(9_000.0),
        firmware: Some("0.5.0".to_string()),
        pole_pairs: Some(7),
        kv: Some(2900.0),
        esc_settings: Some("coast,no_sine_start".to_string()),
        esc_rpm_range: Some("0-30000".to_string()),
    }
}

/// **A good bench**: the clock set, 30 GB free, 9 V (`supply_top_rpm` 26,059, protocol.md's
/// status line), a motor steady from 2,000 RPM, the stand's modes far from every point of the
/// example (30 Hz and 2,500 Hz), a 3 g propeller weighed, every sensor answering, no base.
fn a_good_bench() -> Board {
    Board {
        clock_set: true,
        card_free_bytes: Some(30_000_000_000),
        supply_top_rpm: Some(26_059.0),
        lowest_steady_rpm: Some(2000.0),
        modes_hz: vec![30.0, 2500.0],
        weighed_mass_g: Some(3.0),
        silent_microphones: Vec::new(),
        wake_sensor: true,
        vibration_sensor: true,
        room_sensors_missing: Vec::new(),
        today: today(),
        base: None,
    }
}

/// **A baseline's draft**, as `experiment new kind=baseline` makes it, on a bench with nothing on
/// the motor.
fn a_baseline() -> Setup {
    draft::new(Kind::Baseline, 10, None)
}

/// A bench with nothing on the motor, for a baseline.
fn a_bare_bench() -> Board {
    Board {
        weighed_mass_g: Some(0.1),
        ..a_good_bench()
    }
}

/// The example, set with `experiment set` as a page would.
fn the_example_with(assignments: &[(&str, &str)]) -> Setup {
    let mut setup = fixtures::the_100_mm_example();
    draft::set(&mut setup, assignments).unwrap();
    setup
}

/// The check of the example on a bench, with the calibrated parameters.
fn check_on(setup: &Setup, board: &Board) -> Checked {
    check::check(setup, &fixtures::calibrated(), board)
}

/// **Each finding's level and code, in the check's order**: what a test compares.
fn found(checked: &Checked) -> Vec<(Level, &'static str)> {
    let mut found = Vec::new();
    for finding in &checked.findings {
        found.push((finding.level, finding.code));
    }
    found
}

/// The text of the one finding with `code`.
fn text_of(checked: &Checked, code: &str) -> String {
    let mut texts = Vec::new();
    for finding in &checked.findings {
        if finding.code == code {
            texts.push(finding.text.clone());
        }
    }
    assert_eq!(texts.len(), 1, "{code}: {texts:?}");
    texts.remove(0)
}

// --- a clean check ------------------------------------------------------------------------------

/// **The example on a good bench has no finding**, and its reply gives the plan's figures: 12 and
/// 11 points, 7 minutes (7.0), 113 MB, the 3 g weighed.
#[test]
fn the_example_on_a_good_bench_has_no_finding() {
    let checked = check_on(&fixtures::the_100_mm_example(), &a_good_bench());
    assert_eq!(found(&checked), vec![]);
    assert_eq!(checked.refusals(), 0);
    assert_eq!(checked.warnings(), 0);
    assert!(checked.lines().is_empty());
    assert_eq!(checked.start_refusal(), None);
    assert_eq!(checked.weighed_mass_g, Some(3.0));
    let planned = checked.plan.unwrap();
    assert_eq!(planned.wav_bytes, 111_811_200);
    assert_eq!(
        checked.reply_fields(),
        "refusals=0 warnings=0 up_points=12 down_points=11 minutes=7 card_mb=113 \
         weighed_mass_g=3.00"
    );
}

/// **A baseline on a bare bench has no finding** either.
#[test]
fn a_baseline_on_a_bare_bench_has_no_finding() {
    let checked = check_on(&a_baseline(), &a_bare_bench());
    assert_eq!(found(&checked), vec![]);
}

// --- refusals -----------------------------------------------------------------------------------

/// **A top above the propeller's strength limit**: 14,853 RPM at 100 mm in PLA. At the limit is
/// taken, a step above it refused.
#[test]
fn a_top_above_the_strength_limit_is_refused() {
    let above = the_example_with(&[("top_rpm", "15000")]);
    let checked = check_on(&above, &a_good_bench());
    assert_eq!(found(&checked), vec![(Level::Refusal, "strength")]);
    assert_eq!(
        text_of(&checked, "strength"),
        "the top, 15000 RPM, is above the strength limit of a 100 mm propeller, 14853 RPM \
         (15 MPa across its layers, 1.24 g/cm3)"
    );

    let at_the_limit = the_example_with(&[("top_rpm", "14853")]);
    assert_eq!(found(&check_on(&at_the_limit, &a_good_bench())), vec![]);
    let just_above = the_example_with(&[("top_rpm", "14854")]);
    assert_eq!(
        found(&check_on(&just_above, &a_good_bench())),
        vec![(Level::Refusal, "strength")]
    );

    // A material's typed numbers move the limit: four times PLA's strength doubles it.
    let stronger = the_example_with(&[
        ("top_rpm", "15000"),
        ("material", "PA-CF"),
        ("layer_strength_mpa", "60"),
        ("density_g_cm3", "1.24"),
    ]);
    assert_eq!(found(&check_on(&stronger, &a_good_bench())), vec![]);
}

/// **A propeller without a diameter** has no strength limit to hold its top to: refused.
#[test]
fn a_propeller_without_a_diameter_is_refused() {
    let no_diameter = the_example_with(&[("diameter_mm", "-")]);
    let checked = check_on(&no_diameter, &a_good_bench());
    assert_eq!(found(&checked), vec![(Level::Refusal, "no_diameter")]);
}

/// **A baseline's top above 23,000 RPM**, the highest a planned propeller uses, even where the
/// supply would allow it (20 V, `supply_top_rpm` 58,000).
#[test]
fn a_baseline_top_above_23000_rpm_is_refused() {
    let at_20_volts = Board {
        supply_top_rpm: Some(58_000.0),
        ..a_bare_bench()
    };
    let mut baseline = a_baseline();
    draft::set(&mut baseline, &[("top_rpm", "24000")]).unwrap();
    let checked = check_on(&baseline, &at_20_volts);
    assert_eq!(found(&checked), vec![(Level::Refusal, "baseline_top")]);

    draft::set(&mut baseline, &[("top_rpm", "23000")]).unwrap();
    assert_eq!(found(&check_on(&baseline, &at_20_volts)), vec![]);
}

/// **A baseline's top above 90 % of `supply_top_rpm`**: 22,500 RPM of 25,000.
#[test]
fn a_baseline_top_above_90_percent_of_the_supply_is_refused() {
    let low_supply = Board {
        supply_top_rpm: Some(25_000.0),
        ..a_bare_bench()
    };
    let mut baseline = a_baseline();
    draft::set(&mut baseline, &[("top_rpm", "23000")]).unwrap();
    let checked = check_on(&baseline, &low_supply);
    assert_eq!(found(&checked), vec![(Level::Refusal, "baseline_supply")]);

    draft::set(&mut baseline, &[("top_rpm", "22500")]).unwrap();
    assert_eq!(found(&check_on(&baseline, &low_supply)), vec![]);
}

/// **No clock**: no `time` line has set it, and the folder could not be dated.
#[test]
fn no_clock_is_refused() {
    let unset = Board {
        clock_set: false,
        ..a_good_bench()
    };
    let checked = check_on(&fixtures::the_100_mm_example(), &unset);
    assert_eq!(found(&checked), vec![(Level::Refusal, "no_clock")]);
}

/// **No card.**
#[test]
fn no_card_is_refused() {
    let no_card = Board {
        card_free_bytes: None,
        ..a_good_bench()
    };
    let checked = check_on(&fixtures::the_100_mm_example(), &no_card);
    assert_eq!(found(&checked), vec![(Level::Refusal, "no_card")]);
}

/// **Less free space than the experiment and 64 MB more**: one byte short is refused, exactly
/// enough is taken.
#[test]
fn less_room_than_the_experiment_and_64_mb_is_refused() {
    let example = fixtures::the_100_mm_example();
    let needed = plan::plan(&example, &fixtures::calibrated(), true)
        .unwrap()
        .needed_bytes();
    let one_short = Board {
        card_free_bytes: Some(needed - 1),
        ..a_good_bench()
    };
    let checked = check_on(&example, &one_short);
    assert_eq!(found(&checked), vec![(Level::Refusal, "card_full")]);
    assert_eq!(
        text_of(&checked, "card_full"),
        "the card has 176 MB free, and the experiment needs 177 MB: its 113 MB and 64 MB more"
    );

    let enough = Board {
        card_free_bytes: Some(needed),
        ..a_good_bench()
    };
    assert_eq!(found(&check_on(&example, &enough)), vec![]);
}

/// **`pole_pairs` not set**, then **the calibration not set**: each refused.
#[test]
fn pole_pairs_or_the_calibration_not_set_is_refused() {
    let example = fixtures::the_100_mm_example();
    let no_pole_pairs = RunParameters {
        pole_pairs: None,
        ..fixtures::calibrated()
    };
    let checked = check::check(&example, &no_pole_pairs, &a_good_bench());
    assert_eq!(found(&checked), vec![(Level::Refusal, "no_pole_pairs")]);

    let not_calibrated = RunParameters {
        moving_mass_g: None,
        ..fixtures::calibrated()
    };
    let checked = check::check(&example, &not_calibrated, &a_good_bench());
    assert_eq!(found(&checked), vec![(Level::Refusal, "not_calibrated")]);

    let neither = RunParameters::default();
    let checked = check::check(&example, &neither, &a_good_bench());
    assert_eq!(
        found(&checked),
        vec![
            (Level::Refusal, "no_pole_pairs"),
            (Level::Refusal, "not_calibrated")
        ]
    );
}

/// **Over 60 points in a leg**: refused, and with no plan the reply's figures are `-`.
#[test]
fn over_60_points_in_a_leg_is_refused() {
    let too_fine = the_example_with(&[("step_up_rpm", "100")]);
    let checked = check_on(&too_fine, &a_good_bench());
    assert_eq!(found(&checked), vec![(Level::Refusal, "too_many_points")]);
    assert_eq!(
        text_of(&checked, "too_many_points"),
        "the up leg would have over 60 points: at least 61"
    );
    assert_eq!(checked.plan, None);
    assert_eq!(
        checked.reply_fields(),
        "refusals=1 warnings=0 up_points=- down_points=- minutes=- card_mb=- weighed_mass_g=3.00"
    );
}

/// **A field out of range**, as a draft read back from a config.json could hold one: each held to
/// draft.rs's range, named in the text.
#[test]
fn a_field_out_of_range_is_refused() {
    let long_dwell = Setup {
        dwell_s: 40,
        ..fixtures::the_100_mm_example()
    };
    let checked = check_on(&long_dwell, &a_good_bench());
    assert_eq!(found(&checked), vec![(Level::Refusal, "out_of_range")]);
    assert!(text_of(&checked, "out_of_range").starts_with("dwell_s"));

    let no_sweep = Setup {
        sweeps: 0,
        ..fixtures::the_100_mm_example()
    };
    assert_eq!(
        found(&check_on(&no_sweep, &a_good_bench())),
        vec![(Level::Refusal, "out_of_range")]
    );

    let no_name = Setup {
        name: String::new(),
        ..fixtures::the_100_mm_example()
    };
    let checked = check_on(&no_name, &a_good_bench());
    assert_eq!(found(&checked), vec![(Level::Refusal, "out_of_range")]);
    assert!(text_of(&checked, "out_of_range").starts_with("name"));

    // A diameter of 10 mm typed for 100 would lift the strength limit tenfold: out of range.
    let mut short_diameter = fixtures::the_100_mm_example();
    short_diameter.propeller.diameter_mm = Some(10.0);
    let checked = check_on(&short_diameter, &a_good_bench());
    assert_eq!(found(&checked), vec![(Level::Refusal, "out_of_range")]);
    assert!(text_of(&checked, "out_of_range").starts_with("diameter_mm"));

    // A baseline read back with a propeller in it.
    let mut baseline = a_baseline();
    baseline.propeller.id = "p08a".to_string();
    let checked = check_on(&baseline, &a_bare_bench());
    assert_eq!(found(&checked), vec![(Level::Refusal, "out_of_range")]);
    assert!(text_of(&checked, "out_of_range").starts_with("propeller"));
}

/// **A start above the top**: refused; its down leg has no point, a note.
#[test]
fn a_start_above_the_top_is_refused() {
    let upside_down = the_example_with(&[("start_rpm", "15000")]);
    let checked = check_on(&upside_down, &a_good_bench());
    assert_eq!(
        found(&checked),
        vec![
            (Level::Refusal, "start_above_top"),
            (Level::Note, "no_down_points")
        ]
    );
}

// --- warnings -----------------------------------------------------------------------------------

/// **A top above `supply_top_rpm`**, the unloaded top speed: warned for a propeller.
#[test]
fn a_top_above_the_supply_is_warned() {
    let at_5_volts = Board {
        supply_top_rpm: Some(13_000.0),
        ..a_good_bench()
    };
    let checked = check_on(&fixtures::the_100_mm_example(), &at_5_volts);
    assert_eq!(found(&checked), vec![(Level::Warning, "above_supply")]);
}

/// **A supply the INA226 does not read**: the top cannot be compared with it, warned.
#[test]
fn a_supply_not_read_is_warned() {
    let unread = Board {
        supply_top_rpm: None,
        ..a_good_bench()
    };
    let checked = check_on(&fixtures::the_100_mm_example(), &unread);
    assert_eq!(found(&checked), vec![(Level::Warning, "no_supply")]);
}

/// **A start below 1.2 times the motor's lowest steady speed**: 3,000 RPM against 2,600 × 1.2 =
/// 3,120 is warned; against 2,500 × 1.2 = 3,000 it is not below.
#[test]
fn a_start_below_the_lowest_steady_speed_is_warned() {
    let example = fixtures::the_100_mm_example();
    let unsteady = Board {
        lowest_steady_rpm: Some(2600.0),
        ..a_good_bench()
    };
    let checked = check_on(&example, &unsteady);
    assert_eq!(found(&checked), vec![(Level::Warning, "below_steady")]);

    let just_steady = Board {
        lowest_steady_rpm: Some(2500.0),
        ..a_good_bench()
    };
    assert_eq!(found(&check_on(&example, &just_steady)), vec![]);

    let not_measured = Board {
        lowest_steady_rpm: None,
        ..a_good_bench()
    };
    assert_eq!(found(&check_on(&example, &not_measured)), vec![]);
}

/// **A point near a mode of the stand**: a mode at 200 Hz meets the example's 3,000 RPM at its
/// blade-passing frequency's 2nd harmonic (2 blades × 50 Hz × 2), 6,000 at its blade-passing
/// frequency, 12,000 at its rotation; on the way down 12,500 (208.3 Hz) and 11,500 (191.7 Hz)
/// are within 5 %, and 6,500's 216.7 Hz is not.
#[test]
fn a_point_near_a_mode_of_the_stand_is_warned() {
    let mode_at_200 = Board {
        modes_hz: vec![200.0],
        ..a_good_bench()
    };
    let checked = check_on(&fixtures::the_100_mm_example(), &mode_at_200);
    assert_eq!(found(&checked), vec![(Level::Warning, "near_mode"); 5]);
    let mut points = Vec::new();
    for finding in &checked.findings {
        let rpm = finding.text.split(' ').next().unwrap().to_string();
        points.push(rpm);
    }
    assert_eq!(points, ["3000", "6000", "12000", "12500", "11500"]);
    assert_eq!(
        checked.findings[0].text,
        "3000 RPM: the blade-passing frequency's 2nd harmonic, 200.0 Hz, is within 5 % of the \
         stand's mode at 200.0 Hz"
    );

    // Blades not known: the rotation alone.
    let mut no_blades = fixtures::the_100_mm_example();
    no_blades.propeller.blades = None;
    let checked = check_on(&no_blades, &mode_at_200);
    assert_eq!(found(&checked), vec![(Level::Warning, "near_mode"); 3]);

    // An offset of 0 measures the top twice: one warning for it.
    let top_twice = the_example_with(&[("down_offset_rpm", "0"), ("top_rpm", "12000")]);
    let checked = check_on(&top_twice, &mode_at_200);
    let mut at_12000 = 0;
    for finding in &checked.findings {
        if finding.text.starts_with("12000 RPM") {
            at_12000 += 1;
        }
    }
    assert_eq!(at_12000, 1);
}

/// **A base whose conditions differ**: each condition a warning of its own -- the date over 30
/// days, the room over 5 °C, the supply, the firmware, `pole_pairs`, kv, the ESC's settings and
/// its RPM range -- and nothing where they agree or one side is not known.
#[test]
fn a_base_whose_conditions_differ_is_warned_for_each() {
    let with_base = the_example_with(&[("base", BASE_ID)]);
    let same = Board {
        base: Some(today()),
        ..a_good_bench()
    };
    assert_eq!(found(&check_on(&with_base, &same)), vec![]);

    let differing = Conditions {
        date_unix_ms: Some(TODAY_MS - 31 * DAY_MS),
        room_temperature_c: Some(27.0),
        supply_rest_mv: Some(12_000.0),
        firmware: Some("0.4.0".to_string()),
        pole_pairs: Some(14),
        kv: Some(2850.0),
        esc_settings: Some("brake".to_string()),
        esc_rpm_range: Some("0-20000".to_string()),
    };
    let board = Board {
        base: Some(differing),
        ..a_good_bench()
    };
    let checked = check_on(&with_base, &board);
    assert_eq!(
        found(&checked),
        vec![
            (Level::Warning, "base_date"),
            (Level::Warning, "base_room"),
            (Level::Warning, "base_supply"),
            (Level::Warning, "base_firmware"),
            (Level::Warning, "base_pole_pairs"),
            (Level::Warning, "base_kv"),
            (Level::Warning, "base_esc_settings"),
            (Level::Warning, "base_esc_rpm_range"),
        ]
    );
    assert_eq!(
        text_of(&checked, "base_supply"),
        "the supply is at 9000 mV today and was 12000 mV at the base, over 10 % apart"
    );

    // At the edges: 30 days, 5 °C and 10 % of the base's voltage apart are not over.
    let at_the_edges = Conditions {
        date_unix_ms: Some(TODAY_MS - 30 * DAY_MS),
        room_temperature_c: Some(26.0),
        supply_rest_mv: Some(10_000.0),
        ..today()
    };
    let board = Board {
        base: Some(at_the_edges),
        ..a_good_bench()
    };
    assert_eq!(found(&check_on(&with_base, &board)), vec![]);
    // A charger's drift at rest, a few millivolts, is no difference: compared within 10 %, not
    // for equality.
    let drifted = Conditions {
        supply_rest_mv: Some(9_030.0),
        ..today()
    };
    let board = Board {
        base: Some(drifted),
        ..a_good_bench()
    };
    assert_eq!(found(&check_on(&with_base, &board)), vec![]);
    // Just over 10 % of the base's voltage: warned, near a setting or not.
    let just_over = Conditions {
        supply_rest_mv: Some(10_500.0),
        ..today()
    };
    let board = Board {
        today: Conditions {
            supply_rest_mv: Some(9_449.0),
            ..today()
        },
        base: Some(just_over),
        ..a_good_bench()
    };
    let checked = check_on(&with_base, &board);
    assert_eq!(found(&checked), vec![(Level::Warning, "base_supply")]);
    assert_eq!(
        text_of(&checked, "base_supply"),
        "the supply is at 9449 mV today and was 10500 mV at the base, over 10 % apart"
    );

    // Not known on one side: never a difference.
    let unknown = Conditions::default();
    let board = Board {
        base: Some(unknown),
        ..a_good_bench()
    };
    assert_eq!(found(&check_on(&with_base, &board)), vec![]);

    // No SHT45 today: the draft's typed temperature stands in for it.
    let typed = the_example_with(&[("base", BASE_ID), ("room_temperature_c", "14")]);
    let no_sht45 = Board {
        today: Conditions {
            room_temperature_c: None,
            ..today()
        },
        base: Some(today()),
        ..a_good_bench()
    };
    assert_eq!(
        found(&check_on(&typed, &no_sht45)),
        vec![(Level::Warning, "base_room")]
    );

    // Without a base in the draft, the board's conditions are not compared.
    assert_eq!(
        found(&check_on(
            &fixtures::the_100_mm_example(),
            &board_with_old_base()
        )),
        vec![]
    );
}

/// A board holding a month-old base's conditions.
fn board_with_old_base() -> Board {
    Board {
        base: Some(Conditions {
            date_unix_ms: Some(TODAY_MS - 60 * DAY_MS),
            ..today()
        }),
        ..a_good_bench()
    }
}

/// **A microphone reading only zeros**, as an unplugged one does: warned, by position.
#[test]
fn a_microphone_reading_only_zeros_is_warned() {
    let unplugged = Board {
        silent_microphones: vec![Position::Top, Position::Plane],
        ..a_good_bench()
    };
    let checked = check_on(&fixtures::the_100_mm_example(), &unplugged);
    assert_eq!(
        found(&checked),
        vec![(Level::Warning, "microphone_silent"); 2]
    );
    assert!(checked.findings[0].text.starts_with("the top microphone"));
    assert!(checked.findings[1].text.starts_with("the plane microphone"));
}

/// **The SDP810, the vibration sensor, a room sensor not answering**: each warned, the experiment
/// then running without it; without the vibration sensor, its files leave the plan.
#[test]
fn a_sensor_not_answering_is_warned() {
    let example = fixtures::the_100_mm_example();
    let no_wake = Board {
        wake_sensor: false,
        ..a_good_bench()
    };
    assert_eq!(
        found(&check_on(&example, &no_wake)),
        vec![(Level::Warning, "wake_silent")]
    );

    let no_vibration = Board {
        vibration_sensor: false,
        ..a_good_bench()
    };
    let checked = check_on(&example, &no_vibration);
    assert_eq!(found(&checked), vec![(Level::Warning, "vibration_silent")]);
    assert_eq!(checked.plan.unwrap().wav_bytes, 25 * 4_321_536);

    let no_room = Board {
        room_sensors_missing: vec!["BMP280".to_string(), "SHT45".to_string()],
        ..a_good_bench()
    };
    let checked = check_on(&example, &no_room);
    assert_eq!(found(&checked), vec![(Level::Warning, "room_silent"); 2]);
    assert!(checked.findings[1].text.contains("SHT45"));
}

/// **The weighed mass**: under −0.5 g or over 20 g in any experiment, over 0.5 g in a baseline,
/// under 0.3 g with a propeller -- one warning at most; the edges themselves are not warned.
#[test]
fn a_weighed_mass_out_of_its_band_is_warned() {
    let propeller = fixtures::the_100_mm_example();
    let baseline = a_baseline();
    let cases: [(&Setup, Option<f32>, bool); 12] = [
        (&propeller, Some(-0.6), true),
        (&propeller, Some(20.5), true),
        (&propeller, Some(0.2), true),
        (&propeller, Some(0.3), false),
        (&propeller, Some(20.0), false),
        (&propeller, None, false),
        (&baseline, Some(-0.6), true),
        (&baseline, Some(-0.5), false),
        (&baseline, Some(0.6), true),
        (&baseline, Some(0.5), false),
        (&baseline, Some(25.0), true),
        (&baseline, Some(0.0), false),
    ];
    for (setup, mass, warned) in cases {
        let board = Board {
            weighed_mass_g: mass,
            ..a_good_bench()
        };
        let expected = match warned {
            true => vec![(Level::Warning, "weighed_mass")],
            false => vec![],
        };
        assert_eq!(
            found(&check_on(setup, &board)),
            expected,
            "{:?} {mass:?}",
            setup.kind
        );
    }
}

// --- notes, and the dry run -----------------------------------------------------------------------

/// **A dry run waives two refusals, each then a note**: `pole_pairs` and the calibration, which
/// bring-up has not set before the cell and the motor are in. Start may then go.
#[test]
fn a_dry_run_waives_pole_pairs_and_the_calibration_as_notes() {
    let bench_today = RunParameters::default();
    let real = fixtures::the_100_mm_example();
    let checked = check::check(&real, &bench_today, &a_good_bench());
    assert_eq!(checked.refusals(), 2);

    let dry = the_example_with(&[("dry_run", "yes")]);
    let checked = check::check(&dry, &bench_today, &a_good_bench());
    assert_eq!(
        found(&checked),
        vec![
            (Level::Note, "no_pole_pairs"),
            (Level::Note, "not_calibrated")
        ]
    );
    assert_eq!(checked.refusals(), 0);
    assert_eq!(checked.start_refusal(), None);
    assert_eq!(
        text_of(&checked, "no_pole_pairs"),
        "pole_pairs is not set: waived in a dry run, whose speed is simulated"
    );
}

/// **Every other refusal stands in a dry run**: the strength limit, the clock, the card and its
/// space, a baseline's tops, the points, the fields.
#[test]
fn every_other_refusal_stands_in_a_dry_run() {
    let bench_today = RunParameters::default();
    let dry_and_too_fast = the_example_with(&[("dry_run", "yes"), ("top_rpm", "15000")]);
    let no_clock_no_card = Board {
        clock_set: false,
        card_free_bytes: None,
        ..a_good_bench()
    };
    let checked = check::check(&dry_and_too_fast, &bench_today, &no_clock_no_card);
    assert_eq!(
        found(&checked),
        vec![
            (Level::Refusal, "strength"),
            (Level::Refusal, "no_clock"),
            (Level::Refusal, "no_card"),
            (Level::Note, "no_pole_pairs"),
            (Level::Note, "not_calibrated"),
        ]
    );

    let mut dry_baseline = a_baseline();
    draft::set(
        &mut dry_baseline,
        &[("dry_run", "yes"), ("top_rpm", "24000")],
    )
    .unwrap();
    let checked = check::check(&dry_baseline, &bench_today, &a_bare_bench());
    assert_eq!(checked.refusals(), 2);
    assert_eq!(
        found(&checked)[..2],
        [
            (Level::Refusal, "baseline_top"),
            (Level::Refusal, "baseline_supply")
        ]
    );

    let dry_and_too_fine = the_example_with(&[("dry_run", "yes"), ("step_up_rpm", "100")]);
    let checked = check::check(&dry_and_too_fine, &bench_today, &a_good_bench());
    assert_eq!(found(&checked)[0], (Level::Refusal, "too_many_points"));
}

/// **A down leg with no point**: a start equal to the top, the offset left to the step -- a note.
#[test]
fn a_down_leg_without_a_point_is_noted() {
    let one_speed = the_example_with(&[("start_rpm", "8000"), ("top_rpm", "8000")]);
    let checked = check_on(&one_speed, &a_good_bench());
    assert_eq!(found(&checked), vec![(Level::Note, "no_down_points")]);
    assert_eq!(checked.refusals(), 0);
    assert_eq!(checked.warnings(), 0);
}

/// **A material named but its numbers not both typed**: the limit is PLA's, a note.
#[test]
fn a_material_without_its_numbers_is_noted() {
    let petg = the_example_with(&[("material", "PETG")]);
    assert_eq!(
        found(&check_on(&petg, &a_good_bench())),
        vec![(Level::Note, "material_as_pla")]
    );
    let half_typed = the_example_with(&[("material", "PETG"), ("layer_strength_mpa", "20")]);
    assert_eq!(
        found(&check_on(&half_typed, &a_good_bench())),
        vec![(Level::Note, "material_as_pla")]
    );
    let typed = the_example_with(&[
        ("material", "PETG"),
        ("layer_strength_mpa", "20"),
        ("density_g_cm3", "1.27"),
    ]);
    assert_eq!(found(&check_on(&typed, &a_good_bench())), vec![]);
    let pla = the_example_with(&[("material", "pla")]);
    assert_eq!(found(&check_on(&pla, &a_good_bench())), vec![]);
}

// --- the lines, the reply and Start -------------------------------------------------------------

/// **The `check` lines**: refusals first, then warnings, then notes, each `check level=<level>
/// code=<code> text=<words>`; the reply counts refusals and warnings, not notes.
#[test]
fn the_lines_put_refusals_first_and_the_reply_counts_them() {
    let dry_and_too_fast = the_example_with(&[("dry_run", "yes"), ("top_rpm", "15000")]);
    let unread = Board {
        supply_top_rpm: None,
        ..a_good_bench()
    };
    let checked = check::check(&dry_and_too_fast, &RunParameters::default(), &unread);
    let lines = checked.lines();
    assert_eq!(lines.len(), 4);
    assert_eq!(
        lines[0],
        "check level=refusal code=strength text=the top, 15000 RPM, is above the strength limit \
         of a 100 mm propeller, 14853 RPM (15 MPa across its layers, 1.24 g/cm3)"
    );
    assert!(lines[1].starts_with("check level=warning code=no_supply text="));
    assert!(lines[2].starts_with("check level=note code=no_pole_pairs text="));
    assert!(lines[3].starts_with("check level=note code=not_calibrated text="));

    assert_eq!(checked.refusals(), 1);
    assert_eq!(checked.warnings(), 1);
    let planned = checked.plan.unwrap();
    assert_eq!(planned.up_points, 13);
    assert_eq!(planned.down_points, 12);
    let reply = checked.reply_fields();
    assert!(
        reply.starts_with("refusals=1 warnings=1 up_points=13 down_points=12 minutes="),
        "{reply}"
    );
    assert!(reply.ends_with(" weighed_mass_g=3.00"), "{reply}");

    // No cell: the weighed mass is `-`.
    let no_cell = Board {
        weighed_mass_g: None,
        ..a_good_bench()
    };
    let checked = check_on(&fixtures::the_100_mm_example(), &no_cell);
    assert!(checked.reply_fields().ends_with(" weighed_mass_g=-"));
}

/// **Start's refusal**: `no_clock`, `no_card` and `card_full` by name, in that order, each saying
/// what to do; any other refusal `refused`, with the first one's words and how many there are.
#[test]
fn start_names_the_clock_the_card_and_its_space_else_refused() {
    let too_fast = the_example_with(&[("top_rpm", "15000")]);
    let no_clock_no_card = Board {
        clock_set: false,
        card_free_bytes: None,
        ..a_good_bench()
    };
    let refused = check_on(&too_fast, &no_clock_no_card)
        .start_refusal()
        .unwrap();
    assert_eq!(refused.code, "no_clock");

    let no_card = Board {
        card_free_bytes: None,
        ..a_good_bench()
    };
    let refused = check_on(&too_fast, &no_card).start_refusal().unwrap();
    assert_eq!(refused.code, "no_card");

    let full = Board {
        card_free_bytes: Some(1_000_000),
        ..a_good_bench()
    };
    let refused = check_on(&too_fast, &full).start_refusal().unwrap();
    assert_eq!(refused.code, "card_full");

    let checked = check_on(&too_fast, &a_good_bench());
    let refused = checked.start_refusal().unwrap();
    assert_eq!(refused.code, "refused");
    assert_eq!(refused.text, text_of(&checked, "strength"));

    let too_fast_and_long = Setup {
        dwell_s: 40,
        ..too_fast.clone()
    };
    let refused = check_on(&too_fast_and_long, &a_good_bench())
        .start_refusal()
        .unwrap();
    assert_eq!(refused.code, "refused");
    assert!(
        refused
            .text
            .starts_with("2 refusals, the first: the top, 15000 RPM"),
        "{}",
        refused.text
    );

    // Warnings and notes never refuse Start.
    let warned = Board {
        wake_sensor: false,
        ..a_good_bench()
    };
    assert_eq!(
        check_on(&fixtures::the_100_mm_example(), &warned).start_refusal(),
        None
    );
}

// --- the setup page's limits --------------------------------------------------------------------

/// **The example's limits on a good bench**: `supply_top_rpm` as the board read it; the strength
/// limit of a 100 mm PLA propeller, 14,853 RPM, rounded down as the `strength` refusal has it; the
/// ceiling, 14,000 × 1.03 × 1.2 = 17,304 RPM; and the range rule's and the force stop's thrusts,
/// 90 and 110 g of the 100 g cell, each plus the 45 g moving mass.
#[test]
fn the_examples_limits_on_a_good_bench() {
    let setup = fixtures::the_100_mm_example();
    let limits = check::limits(&setup, &fixtures::calibrated(), &a_good_bench());
    assert_eq!(limits.supply_top_rpm, Some(26_059.0));
    assert_eq!(
        limits.strength_limit_rpm,
        Some(experiment::strength::speed_limit_rpm(
            100.0,
            experiment::strength::PLA
        ))
    );
    assert_eq!(limits.range_thrust_g, Some(135.0));
    assert_eq!(limits.force_thrust_g, Some(155.0));
    assert_eq!(
        limits.reply_fields(),
        "supply_top_rpm=26059 strength_limit_rpm=14853 ceiling_rpm=17304 range_thrust_g=135.00 \
         force_thrust_g=155.00 range_push_g=-42.00 force_push_g=-62.00"
    );
    // Pushing, the cell is pressed by the 45 g moving mass, the 3 g propeller and the push: the
    // range's 90 g at 42 g of push, the force stop's 110 g at 62 g.
    assert_eq!(limits.range_push_g, Some(-42.0));
    assert_eq!(limits.force_push_g, Some(-62.0));
}

/// **The ceiling follows the top and the margin**: 10,000 × 1.03 × 1.5 = 15,450 RPM; and the
/// thrusts follow the rating and the percentages: 80 % and 120 % of a 50 g cell, plus 45 g.
#[test]
fn the_limits_follow_the_top_and_the_parameters() {
    let setup = the_example_with(&[("top_rpm", "10000")]);
    let parameters = RunParameters {
        throttle_margin: 1.5,
        cell_rating_g: 50.0,
        range_percent: 80.0,
        force_limit_percent: 120.0,
        ..fixtures::calibrated()
    };
    let limits = check::limits(&setup, &parameters, &a_good_bench());
    assert_eq!(
        limits.reply_fields(),
        "supply_top_rpm=26059 strength_limit_rpm=14853 ceiling_rpm=15450 range_thrust_g=85.00 \
         force_thrust_g=105.00 range_push_g=8.00 force_push_g=-12.00"
    );
}

/// **A limit that cannot be known is `-`**: no supply read, a baseline's strength limit, the
/// thrusts without the calibration's moving mass; the ceiling is always known.
#[test]
fn the_limits_not_known_are_dashes() {
    let no_supply = Board {
        supply_top_rpm: None,
        ..a_good_bench()
    };
    let limits = check::limits(&a_baseline(), &RunParameters::default(), &no_supply);
    assert_eq!(
        limits.reply_fields(),
        "supply_top_rpm=- strength_limit_rpm=- ceiling_rpm=17304 range_thrust_g=- \
         force_thrust_g=- range_push_g=- force_push_g=-"
    );

    // A propeller whose diameter is not set has no strength limit either.
    let no_diameter = the_example_with(&[("diameter_mm", "-")]);
    let limits = check::limits(&no_diameter, &fixtures::calibrated(), &a_good_bench());
    assert_eq!(limits.strength_limit_rpm, None);
    assert!(limits.reply_fields().contains(" strength_limit_rpm=- "));
}

/// **check.rs's interface, held still** (tests/types.rs says how): the findings, and the board's
/// facts the firmware hands the check.
#[test]
fn check_keeps_its_signatures() {
    use experiment::check::{self, Board, Checked, Conditions, Finding, Level, Limits};
    use experiment::{Position, Refusal, RunParameters, Setup};
    let _: [f32; 4] = [
        check::BASELINE_TOP_RPM,
        check::BASELINE_SUPPLY_SHARE,
        check::START_OVER_LOWEST_STEADY,
        check::MODE_NEARNESS,
    ];
    let _: u32 = check::BLADE_HARMONICS;
    let _: i64 = check::BASE_DAYS;
    let _: [f32; 5] = [
        check::BASE_ROOM_C,
        check::MASS_LOWEST_G,
        check::MASS_HIGHEST_G,
        check::BASELINE_MASS_HIGHEST_G,
        check::PROPELLER_MASS_LOWEST_G,
    ];
    let _: fn(&Setup, &RunParameters, &Board) -> Checked = check::check;
    let _: fn(Level) -> &'static str = Level::word;
    let _: fn(&Finding) -> String = Finding::line;
    let _: fn(&Checked) -> usize = Checked::refusals;
    let _: fn(&Checked) -> usize = Checked::warnings;
    let _: fn(&Checked) -> Vec<String> = Checked::lines;
    let _: fn(&Checked) -> String = Checked::reply_fields;
    let _: fn(&Checked) -> Option<Refusal> = Checked::start_refusal;
    let _: fn(&Setup, &RunParameters, &Board) -> Limits = check::limits;
    let _: fn(&Limits) -> String = Limits::reply_fields;
    let _ = Limits {
        supply_top_rpm: Some(26_059f32),
        strength_limit_rpm: None,
        ceiling_rpm: 17_304f32,
        range_thrust_g: Some(135f64),
        force_thrust_g: None,
        range_push_g: Some(-42f64),
        force_push_g: None,
    };
    let finding = Finding {
        level: Level::Refusal,
        code: "strength",
        text: String::new(),
    };
    let conditions = Conditions {
        date_unix_ms: None,
        room_temperature_c: None,
        supply_rest_mv: Some(9_000f32),
        firmware: None,
        pole_pairs: None,
        kv: None,
        esc_settings: None,
        esc_rpm_range: None,
    };
    let _ = Board {
        clock_set: true,
        card_free_bytes: Some(1u64 << 30),
        supply_top_rpm: Some(26_059f32),
        lowest_steady_rpm: None,
        modes_hz: Vec::<f32>::new(),
        weighed_mass_g: Some(3f32),
        silent_microphones: Vec::<Position>::new(),
        wake_sensor: false,
        vibration_sensor: false,
        room_sensors_missing: Vec::<String>::new(),
        today: conditions.clone(),
        base: Some(conditions),
    };
    let _ = Checked {
        findings: vec![finding],
        plan: None,
        weighed_mass_g: None,
    };
    match Level::Note {
        Level::Refusal | Level::Warning | Level::Note => {}
    }
}

/// **A field just outside its range is refused, however little**: a diameter read back as 19.999
/// mm is out of draft.rs's 20 to 250, as the check holds the value shown exactly, never rounded.
#[test]
fn a_field_just_outside_its_range_is_refused() {
    let mut setup = fixtures::the_100_mm_example();
    setup.propeller.diameter_mm = Some(19.999);
    let checked = check_on(&setup, &a_good_bench());
    assert_eq!(found(&checked), vec![(Level::Refusal, "out_of_range")]);
    assert_eq!(
        text_of(&checked, "out_of_range"),
        "diameter_mm takes a number from 20 to 250, or -, not 19.999"
    );
}
