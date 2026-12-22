//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **`experiment check`** (protocol.md, "Points", the findings table): the example on a good
//! bench has no finding; each refusal and each warning then comes from one change to it, and
//! nothing else does; the counts in the reply; the `check` lines, refusals first; Start's
//! refusal; and the dry run's two waived refusals as notes, every other refusal standing. The
//! base's conditions read from its config.json, each warning at its edge from such a file, the
//! note while they are read and the warning when they could not be, and their lines beside
//! today's.

mod fixtures;

use experiment::check::{self, BaseConditions, Board, Checked, Conditions, Level, ThrustLimits};
use experiment::json::{self, Json};
use experiment::{draft, plan, Kind, Position, RunParameters, Setup, VibrationLimits};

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
    draft::new(Kind::Baseline, 10, VibrationLimits::default(), None)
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
/// 11 points, 7 minutes (7.2), 113 MB, the 3 g weighed.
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
}

/// **No lowest steady speed is refused in a real run, and a note in a dry run**: the speed loop's
/// spin-up starts the motor from rest toward it, and the board refuses `speed` without it, so a
/// run would arm, zero, and stop at its first point; a dry run's speed is simulated, and it is
/// waived there, as `pole_pairs` is.
#[test]
fn no_lowest_steady_speed_is_refused_in_a_real_run() {
    let not_measured = Board {
        lowest_steady_rpm: None,
        ..a_good_bench()
    };
    let checked = check_on(&fixtures::the_100_mm_example(), &not_measured);
    assert_eq!(found(&checked), vec![(Level::Refusal, "no_lowest_steady")]);
    assert_eq!(
        text_of(&checked, "no_lowest_steady"),
        "motor.lowest_steady_rpm is not set, and the motor's start from rest needs it"
    );
    assert_eq!(checked.refusals(), 1);

    let dry = the_example_with(&[("dry_run", "yes")]);
    let checked = check_on(&dry, &not_measured);
    assert_eq!(found(&checked), vec![(Level::Note, "no_lowest_steady")]);
    assert_eq!(
        text_of(&checked, "no_lowest_steady"),
        "motor.lowest_steady_rpm is not set, and the motor's start from rest needs it: waived in \
         a dry run, whose speed is simulated"
    );
    assert_eq!(checked.refusals(), 0);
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
        base: Some(BaseConditions::Read(today())),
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
        base: Some(BaseConditions::Read(differing)),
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
        base: Some(BaseConditions::Read(at_the_edges)),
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
        base: Some(BaseConditions::Read(drifted)),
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
        base: Some(BaseConditions::Read(just_over)),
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
        base: Some(BaseConditions::Read(unknown)),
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
        base: Some(BaseConditions::Read(today())),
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
        base: Some(BaseConditions::Read(Conditions {
            date_unix_ms: Some(TODAY_MS - 60 * DAY_MS),
            ..today()
        })),
        ..a_good_bench()
    }
}

// --- the base's conditions from its config.json -------------------------------------------------

/// **A base's config.json as the board writes one** (protocol.md, "config.json"): the device's
/// keys, then the experiment's members, a placeholder in capitals where each condition goes.
const BASE_FILE: &str = r#"{
  "parameters": {"pole_pairs": POLE_PAIRS, "shunt_milliohm": 10, "kv": KV, "kv_source": "nominal",
                 "dwell_s": 10, "microphones": "top,plane,bottom"},
  "microphone_buses": {"top": 1, "plane": 0, "bottom": 2},
  "motor": {"lowest_steady_rpm": 2000, "runs_at_5_v": "yes"},
  "esc": {"firmware": "AM32 2.18", "settings": ESC_SETTINGS},
  "kind": "baseline", "direction": "normal", "id": "2026-12-06_1510_motor", "name": "motor",
  "state": "done", "dry_run": "no", "firmware": FIRMWARE, "description": "",
  "room_temperature_c": ROOM, "started": STARTED, "finished": "2026-12-06T15:18:00+01:00",
  "clock": {"set_time_us": 2000000, "unix_ms": 1796566056500, "utc_offset_min": 60, "by": "usb"},
  "supply": SUPPLY,
  "base": null
}"#;

/// **The base file's conditions on today's bench**, each placeholder's JSON: started a week
/// before today, at 21 °C, 9 V, the same firmware, pole pairs, kv and ESC settings.
const SAME_BENCH: [(&str, &str); 7] = [
    ("STARTED", r#""2026-12-06T15:10:00+01:00""#),
    ("ROOM", "21"),
    (
        "SUPPLY",
        r#"{"voltage_mv": 9000, "setting_v": 9, "start_mv": 8986, "end_mv": 8990}"#,
    ),
    ("FIRMWARE", r#""0.5.0""#),
    ("POLE_PAIRS", "7"),
    ("KV", "2900"),
    ("ESC_SETTINGS", r#""coast,no_sine_start""#),
];

/// **A base's config.json's top-level members**, read as the board reads the file: [`BASE_FILE`]
/// with `changes` in their placeholders, each a placeholder and the JSON that takes its place,
/// and today's bench's in the rest.
fn base_file(changes: &[(&str, &str)]) -> Vec<(String, Json)> {
    let mut text = BASE_FILE.to_string();
    // `chain` runs the changes first, so that a placeholder they fill is gone before
    // SAME_BENCH's value for it comes.
    for (placeholder, value) in changes.iter().chain(SAME_BENCH.iter()) {
        text = text.replace(placeholder, value);
    }
    top_of(&text)
}

/// A JSON text's top-level members.
fn top_of(text: &str) -> Vec<(String, Json)> {
    match json::parse(text) {
        Ok(Json::Object(top)) => top,
        other => panic!("not a JSON object: {other:?}"),
    }
}

/// The base's conditions from a file with `changes`, which must read.
fn base_with(changes: &[(&str, &str)]) -> Conditions {
    check::base_conditions(&base_file(changes)).unwrap()
}

/// **The example with the base, on a good bench**, its base's conditions read from a config.json
/// with `changes`: the check's findings.
fn found_with_base_file(changes: &[(&str, &str)]) -> Vec<(Level, &'static str)> {
    let with_base = the_example_with(&[("base", BASE_ID)]);
    let board = Board {
        base: Some(BaseConditions::Read(base_with(changes))),
        ..a_good_bench()
    };
    found(&check_on(&with_base, &board))
}

/// **A base's config.json gives each condition**: the date its `started` names, in Unix
/// milliseconds, the room's temperature, the voltage the supply kept, the firmware, `pole_pairs`,
/// kv and the ESC's settings; the ESC's RPM range, which no member holds, none. On today's bench,
/// a week later, none differs.
#[test]
fn a_bases_config_json_gives_its_conditions() {
    assert_eq!(
        base_with(&[]),
        Conditions {
            // 2026-12-06 14:10 UTC.
            date_unix_ms: Some(1_796_566_200_000),
            room_temperature_c: Some(21.0),
            supply_rest_mv: Some(9_000.0),
            firmware: Some("0.5.0".to_string()),
            pole_pairs: Some(7),
            kv: Some(2900.0),
            esc_settings: Some("coast,no_sine_start".to_string()),
            esc_rpm_range: None,
        }
    );
    assert_eq!(found_with_base_file(&[]), vec![]);
}

/// **An older config.json, without `supply.voltage_mv`**, gives its setting × 1000 as the voltage
/// it kept (`supply::kept_voltage_mv`), as Retry by id takes it.
#[test]
fn an_older_file_gives_its_setting_as_the_voltage() {
    let older = base_with(&[(
        "SUPPLY",
        r#"{"setting_v": 12, "start_mv": 11990, "end_mv": null}"#,
    )]);
    assert_eq!(older.supply_rest_mv, Some(12_000.0));
    // A setting of none, near no setting, kept no voltage that a file without one could tell.
    let neither = base_with(&[("SUPPLY", r#"{"setting_v": null}"#)]);
    assert_eq!(neither.supply_rest_mv, None);
}

/// **A member missing, or not the value it should be, is no condition, never an error**: the
/// check compares it with nothing, and every other condition still reads. A voltage that does not
/// read leaves its setting to stand in for it, as in an older file.
#[test]
fn a_member_missing_or_unreadable_gives_no_condition() {
    // Nothing but the kind: an experiment's, every condition unknown.
    let bare = check::base_conditions(&top_of(r#"{"kind": "propeller"}"#)).unwrap();
    assert_eq!(bare, Conditions::default());

    let unreadable = check::base_conditions(&top_of(
        r#"{"kind": "propeller", "started": 20261206, "room_temperature_c": "warm",
            "supply": {"voltage_mv": -9000, "setting_v": 9.5}, "firmware": null,
            "parameters": {"pole_pairs": 7.5, "kv": "2900"}, "esc": {"settings": ""}}"#,
    ))
    .unwrap();
    assert_eq!(unreadable, Conditions::default());

    let objects_not_objects = check::base_conditions(&top_of(
        r#"{"kind": "baseline", "supply": 9000, "parameters": [7, 2900], "esc": "coast",
            "room_temperature_c": 1e99, "firmware": ""}"#,
    ))
    .unwrap();
    assert_eq!(objects_not_objects, Conditions::default());

    // One member wrong, the rest read. A voltage written as a text is no voltage, so its
    // setting stands in for it: 9,000 mV, not the text's 9,100.
    let one_wrong = base_with(&[
        ("KV", r#""fast""#),
        ("SUPPLY", r#"{"voltage_mv": "9100", "setting_v": 9}"#),
    ]);
    assert_eq!(one_wrong.kv, None);
    assert_eq!(one_wrong.supply_rest_mv, Some(9_000.0));
    assert_eq!(one_wrong.pole_pairs, Some(7));
    assert_eq!(one_wrong.firmware, Some("0.5.0".to_string()));
    // Nor is a whole number written as a text a number.
    assert_eq!(base_with(&[("POLE_PAIRS", r#""7""#)]).pole_pairs, None);
}

/// **A text no line could carry is no condition**: the ESC's settings held to the rule `config
/// set` holds the device's to -- 1 to 160 characters of printable ASCII, no `"` or `\`, trimmed --
/// and the firmware to 1 to 160 printable characters, trimmed, as the check's lines quote both,
/// and a line is one line of at most 4,200 bytes; `-`, a line's "no value", is none for both.
#[test]
fn a_text_no_line_could_carry_is_no_condition() {
    let esc_settings = |json: &str| base_with(&[("ESC_SETTINGS", json)]).esc_settings;
    let longest = "x".repeat(160);
    assert_eq!(
        esc_settings(&format!("\"{longest}\"")),
        Some(longest.clone())
    );
    assert_eq!(esc_settings(r#"" brake ""#), Some("brake".to_string()));
    for refused in [
        format!("\"{longest}x\""),
        r#""say \"hi\"""#.to_string(),
        r#""two\nlines""#.to_string(),
        r#""-""#.to_string(),
        r#""""#.to_string(),
        "5".to_string(),
    ] {
        assert_eq!(esc_settings(&refused), None, "{refused}");
    }

    let firmware = |json: &str| base_with(&[("FIRMWARE", json)]).firmware;
    assert_eq!(firmware(&format!("\"{longest}\"")), Some(longest.clone()));
    assert_eq!(
        firmware(r#""0.5.0 dirty""#),
        Some("0.5.0 dirty".to_string())
    );
    assert_eq!(firmware(r#"" 0.5.0 ""#), Some("0.5.0".to_string()));
    for refused in [
        format!("\"{longest}x\""),
        r#""0.5\n0""#.to_string(),
        r#""0.5.0\u00e9""#.to_string(),
        r#""-""#.to_string(),
        r#""""#.to_string(),
        "5".to_string(),
    ] {
        assert_eq!(firmware(&refused), None, "{refused}");
    }
}

/// **A file that is not an experiment's config.json** -- the device's, with no `kind`, or a kind
/// of no experiment -- is an error, in the words the check's `base_unread` warning gives.
#[test]
fn a_file_that_is_not_an_experiments_is_an_error() {
    let device =
        top_of(r#"{"parameters": {"pole_pairs": 7, "kv": 2900}, "esc": {"settings": "x"}}"#);
    assert_eq!(
        check::base_conditions(&device),
        Err("its config.json has no kind, so it is not an experiment's".to_string())
    );
    for kind in [r#""propellor""#, "7", "null", r#"["baseline"]"#] {
        let text = format!(r#"{{"kind": {kind}, "firmware": "0.5.0"}}"#);
        assert_eq!(
            check::base_conditions(&top_of(&text)),
            Err(
                "its config.json's kind is neither propeller nor baseline, so it is not an \
                 experiment's"
                    .to_string()
            ),
            "{kind}"
        );
    }
}

/// **The date reads its offset**: a moment written west of UTC, and one whose local day is not
/// UTC's, east and west, are the moments they name; `Z` is UTC; a leap day in a leap year reads.
#[test]
fn the_bases_date_reads_its_offset() {
    let date_of = |started: &str| base_with(&[("STARTED", started)]).date_unix_ms;
    // Five hours west: 07:00 there is 12:00 UTC, 30 days before today.
    assert_eq!(
        date_of(r#""2026-11-13T07:00:00-05:00""#),
        Some(TODAY_MS - 30 * DAY_MS)
    );
    // Half past midnight on the 14th an hour east is 23:30 UTC on the 13th.
    assert_eq!(
        date_of(r#""2026-11-14T00:30:00+01:00""#),
        Some(1_794_612_600_000)
    );
    // Half past ten on the 12th five hours west is 03:30 UTC on the 13th.
    assert_eq!(
        date_of(r#""2026-11-12T22:30:00-05:00""#),
        Some(1_794_540_600_000)
    );
    assert_eq!(
        date_of(r#""2026-11-13T12:00:00Z""#),
        Some(TODAY_MS - 30 * DAY_MS)
    );
    assert_eq!(
        date_of(r#""2028-02-29T23:30:00+00:00""#),
        Some(1_835_479_800_000)
    );
}

/// **A damaged date is no date**: a day or an hour the calendar and the clock do not have, a leap
/// day in a year without one, a separator, a zone or a digit missing or out of place, a fraction of
/// a second, a space after it. The rest of the file still reads.
#[test]
fn a_damaged_date_is_none() {
    for started in [
        "2026-11-31T12:00:00+00:00",
        "2026-02-29T12:00:00+00:00",
        "2026-13-01T12:00:00+00:00",
        "2026-11-00T12:00:00+00:00",
        "2026-11-13T24:00:00+00:00",
        "2026-11-13T12:60:00+00:00",
        "2026-11-13T12:00:60+00:00",
        "2026-11-13 12:00:00+00:00",
        "2026-11-13T12:00:00",
        "2026-11-13T12:00:00+0100",
        "2026-11-13T12:00:00+01:60",
        "2026-11-13T12:00:00.5+01:00",
        "2026-11-13T12:00:00+01:00 ",
        "+026-11-13T12:00:00+00:00",
        "2026-11-13T12:00:00z",
        "",
        "yesterday",
    ] {
        let text = format!("\"{started}\"");
        let read = base_with(&[("STARTED", text.as_str())]);
        assert_eq!(read.date_unix_ms, None, "{started}");
        assert_eq!(read.room_temperature_c, Some(21.0), "{started}");
    }
}

/// **Each warning at its edge, from a base's config.json** as the board reads it: a date 30 days
/// from today's, before it or after it, a room 5 °C from today's and a supply 10 % of the base's
/// voltage from today's are not over, and a second, a hundredth of a degree and a millivolt past
/// them are, either way, the second past the 30 days said as a 31st day; the firmware,
/// `pole_pairs`, kv and the ESC's settings are warned when they differ at all; and the ESC's RPM
/// range, which no file holds, never is.
#[test]
fn each_warning_at_its_edge_from_a_bases_config_json() {
    // Today is 2026-12-13 12:00 UTC: an hour east, 13:00 on 2026-11-13 is 30 days before, and
    // 13:00 on 2027-01-12 30 days after.
    assert_eq!(
        found_with_base_file(&[("STARTED", r#""2026-11-13T13:00:00+01:00""#)]),
        vec![]
    );
    assert_eq!(
        found_with_base_file(&[("STARTED", r#""2026-11-13T12:59:59+01:00""#)]),
        vec![(Level::Warning, "base_date")]
    );
    // A base dated after today -- its clock set ahead then, or today's behind -- is as far away.
    assert_eq!(
        found_with_base_file(&[("STARTED", r#""2027-01-12T13:00:00+01:00""#)]),
        vec![]
    );
    assert_eq!(
        found_with_base_file(&[("STARTED", r#""2027-01-12T13:00:01+01:00""#)]),
        vec![(Level::Warning, "base_date")]
    );
    // A second past the 30 days begins a 31st: the warning never says "30 days, over 30".
    let with_base = the_example_with(&[("base", BASE_ID)]);
    let a_second_over = Board {
        base: Some(BaseConditions::Read(base_with(&[(
            "STARTED",
            r#""2026-11-13T12:59:59+01:00""#,
        )]))),
        ..a_good_bench()
    };
    assert_eq!(
        text_of(&check_on(&with_base, &a_second_over), "base_date"),
        "the base is 31 days from today, over 30"
    );
    // Today's room is 21 °C. A hundredth of a degree over is over: a tenth alone would let a
    // threshold of 5.1 °C pass, as 26.1 - 21 is a little over 5.1 in an `f32`.
    for (room, expected) in [
        ("26", vec![]),
        ("26.01", vec![(Level::Warning, "base_room")]),
        ("26.1", vec![(Level::Warning, "base_room")]),
        ("16", vec![]),
        ("15.99", vec![(Level::Warning, "base_room")]),
        ("15.9", vec![(Level::Warning, "base_room")]),
    ] {
        assert_eq!(found_with_base_file(&[("ROOM", room)]), expected, "{room}");
    }
    // Today's supply is at 9,000 mV: within 10 % of 10,000 and of 8,182 mV, not of 10,001 or
    // 8,181.
    for (voltage_mv, expected) in [
        ("10000", vec![]),
        ("10001", vec![(Level::Warning, "base_supply")]),
        ("8182", vec![]),
        ("8181", vec![(Level::Warning, "base_supply")]),
    ] {
        let supply = format!(r#"{{"voltage_mv": {voltage_mv}, "setting_v": null}}"#);
        assert_eq!(
            found_with_base_file(&[("SUPPLY", supply.as_str())]),
            expected,
            "{voltage_mv}"
        );
    }
    assert_eq!(
        found_with_base_file(&[("FIRMWARE", r#""0.5.1""#)]),
        vec![(Level::Warning, "base_firmware")]
    );
    assert_eq!(
        found_with_base_file(&[("POLE_PAIRS", "14")]),
        vec![(Level::Warning, "base_pole_pairs")]
    );
    assert_eq!(
        found_with_base_file(&[("KV", "2900.1")]),
        vec![(Level::Warning, "base_kv")]
    );
    assert_eq!(
        found_with_base_file(&[("ESC_SETTINGS", r#""brake""#)]),
        vec![(Level::Warning, "base_esc_settings")]
    );
    // Each condition with its own verb: "settings" is a plural.
    let differing = Board {
        base: Some(BaseConditions::Read(base_with(&[
            ("FIRMWARE", r#""0.5.1""#),
            ("ESC_SETTINGS", r#""brake""#),
        ]))),
        ..a_good_bench()
    };
    let checked = check_on(&with_base, &differing);
    assert_eq!(
        text_of(&checked, "base_firmware"),
        "the firmware differs from the base's: 0.5.0 today, 0.5.1 then"
    );
    assert_eq!(
        text_of(&checked, "base_esc_settings"),
        "the ESC's settings differ from the base's: coast,no_sine_start today, brake then"
    );
    // Every one at once, in the check's order; never the RPM range, which no file holds.
    assert_eq!(
        found_with_base_file(&[
            ("STARTED", r#""2026-10-01T09:00:00+02:00""#),
            ("ROOM", "28.5"),
            ("SUPPLY", r#"{"voltage_mv": 12010, "setting_v": 12}"#),
            ("FIRMWARE", r#""0.4.0""#),
            ("POLE_PAIRS", "6"),
            ("KV", "2850"),
            ("ESC_SETTINGS", r#""brake""#),
        ]),
        vec![
            (Level::Warning, "base_date"),
            (Level::Warning, "base_room"),
            (Level::Warning, "base_supply"),
            (Level::Warning, "base_firmware"),
            (Level::Warning, "base_pole_pairs"),
            (Level::Warning, "base_kv"),
            (Level::Warning, "base_esc_settings"),
        ]
    );
}

/// **While the board reads the base's config.json** the check notes it and compares nothing; **a
/// read that failed** is a warning that says why, counted with the others, and the check goes on
/// as without a base. Neither without a base in the draft.
#[test]
fn a_base_being_read_is_noted_and_one_not_read_is_warned() {
    let with_base = the_example_with(&[("base", BASE_ID)]);
    let reading = Board {
        base: Some(BaseConditions::Reading),
        ..a_good_bench()
    };
    let checked = check_on(&with_base, &reading);
    assert_eq!(found(&checked), vec![(Level::Note, "base_reading")]);
    assert_eq!(
        text_of(&checked, "base_reading"),
        "the base's conditions are still being read from its config.json: check again in a \
         moment; Start waits for them"
    );
    assert_eq!(checked.start_refusal(), None);

    let why = "the card has no experiment 2026-12-06_1510_motor";
    let unread = Board {
        base: Some(BaseConditions::Unread(why.to_string())),
        ..a_good_bench()
    };
    let checked = check_on(&with_base, &unread);
    assert_eq!(found(&checked), vec![(Level::Warning, "base_unread")]);
    assert_eq!(
        text_of(&checked, "base_unread"),
        format!("the base's conditions were not read, so none is compared with today's: {why}")
    );
    assert!(checked.reply_fields().starts_with("refusals=0 warnings=1 "));
    assert_eq!(checked.start_refusal(), None);

    assert_eq!(
        found(&check_on(&fixtures::the_100_mm_example(), &reading)),
        vec![]
    );
    assert_eq!(
        found(&check_on(&fixtures::the_100_mm_example(), &unread)),
        vec![]
    );
}

/// **The conditions side by side**: an `item condition` line for each one either side knows, in
/// order, the dates as days at the clock's offset, the room as its warning words it and a text's
/// spaces as `%20`, `-` for a side not known; each base warning's code is a line's, as the page
/// marks the line by it. None without a base, nor while its conditions are read, nor when they
/// could not be.
#[test]
fn the_conditions_are_set_side_by_side() {
    let with_base = the_example_with(&[("base", BASE_ID)]);
    let base = base_with(&[
        ("STARTED", r#""2026-11-12T22:30:00-05:00""#),
        ("ROOM", "26.1"),
        ("ESC_SETTINGS", r#""coast, 30% start""#),
    ]);
    let board = Board {
        base: Some(BaseConditions::Read(base)),
        ..a_good_bench()
    };
    // 03:30 UTC on 2026-11-13: that day an hour east, the 12th five hours west.
    let lines = check::condition_lines(&with_base, &board, 60);
    assert_eq!(
        lines,
        vec![
            "item condition code=base_date today=2026-12-13 base=2026-11-13",
            "item condition code=base_room today=21 base=26.1",
            "item condition code=base_supply today=9000 base=9000",
            "item condition code=base_firmware today=0.5.0 base=0.5.0",
            "item condition code=base_pole_pairs today=7 base=7",
            "item condition code=base_kv today=2900 base=2900",
            "item condition code=base_esc_settings today=coast,no_sine_start \
             base=coast,%2030%25%20start",
            "item condition code=base_esc_rpm_range today=0-30000 base=-",
        ]
    );
    assert_eq!(
        check::condition_lines(&with_base, &board, -300)[0],
        "item condition code=base_date today=2026-12-13 base=2026-11-12"
    );
    // Every base warning names a line, by its code: the date, 30 days and 8.5 hours before today,
    // the room and the ESC's settings.
    let checked = check_on(&with_base, &board);
    assert_eq!(
        found(&checked),
        vec![
            (Level::Warning, "base_date"),
            (Level::Warning, "base_room"),
            (Level::Warning, "base_esc_settings")
        ]
    );
    for finding in &checked.findings {
        let named = format!("item condition code={} ", finding.code);
        assert!(lines.iter().any(|line| line.starts_with(&named)), "{named}");
    }

    // A supply with a fraction of a millivolt is shown in whole mV, and kv to the decimal it
    // has, so that 2900.1 does not read as the 2900 beside it; today's date is at the clock's
    // offset too: twelve hours east, today's noon in UTC is the next day's midnight.
    let fractional = Board {
        today: Conditions {
            supply_rest_mv: Some(8_986.4),
            ..today()
        },
        base: Some(BaseConditions::Read(base_with(&[("KV", "2900.1")]))),
        ..a_good_bench()
    };
    let fractional_lines = check::condition_lines(&with_base, &fractional, 60);
    assert_eq!(
        fractional_lines[2],
        "item condition code=base_supply today=8986 base=9000"
    );
    assert_eq!(
        fractional_lines[5],
        "item condition code=base_kv today=2900 base=2900.1"
    );
    assert_eq!(
        check::condition_lines(&with_base, &fractional, 720)[0],
        "item condition code=base_date today=2026-12-14 base=2026-12-07"
    );

    // Neither side knows the RPM range on the board, nor today's room without an SHT45 or a
    // typed one: those are left out; a typed room stands in for the SHT45.
    let board_as_it_is = Board {
        today: Conditions {
            room_temperature_c: None,
            esc_rpm_range: None,
            ..today()
        },
        ..board.clone()
    };
    let lines = check::condition_lines(&with_base, &board_as_it_is, 60);
    assert_eq!(lines.len(), 7);
    assert_eq!(lines[1], "item condition code=base_room today=- base=26.1");
    let typed = the_example_with(&[("base", BASE_ID), ("room_temperature_c", "19.5")]);
    assert_eq!(
        check::condition_lines(&typed, &board_as_it_is, 60)[1],
        "item condition code=base_room today=19.5 base=26.1"
    );
    let no_room = Board {
        base: Some(BaseConditions::Read(Conditions {
            room_temperature_c: None,
            ..base_with(&[])
        })),
        ..board_as_it_is.clone()
    };
    let lines = check::condition_lines(&with_base, &no_room, 60);
    assert_eq!(lines.len(), 6);
    assert!(lines[1].starts_with("item condition code=base_supply "));

    // No base, a base still read, or one not read: no line.
    assert!(check::condition_lines(&fixtures::the_100_mm_example(), &board, 60).is_empty());
    for read in [
        BaseConditions::Reading,
        BaseConditions::Unread("its config.json has no kind".to_string()),
    ] {
        let board = Board {
            base: Some(read),
            ..a_good_bench()
        };
        assert!(check::condition_lines(&with_base, &board, 60).is_empty());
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
    // Both silent: the plain words for each, the typed temperature the setup's to ask for.
    assert_eq!(
        checked.findings[1].text,
        "the SHT45 does not answer: the experiment runs without it"
    );

    // The SHT45 alone silent: the words name the BMP280's temperature and its offset standing in,
    // and the humidity missing.
    let no_sht45 = Board {
        room_sensors_missing: vec!["SHT45".to_string()],
        ..a_good_bench()
    };
    let checked = check_on(&example, &no_sht45);
    assert_eq!(found(&checked), vec![(Level::Warning, "room_silent")]);
    assert_eq!(
        checked.findings[0].text,
        "the SHT45 does not answer: the experiment runs without it, the room's temperature the \
         BMP280's plus calibration.bmp280_temperature_offset_c, and no humidity"
    );
    // The BMP280 alone silent: its plain words.
    let no_bmp280 = Board {
        room_sensors_missing: vec!["BMP280".to_string()],
        ..a_good_bench()
    };
    let checked = check_on(&example, &no_bmp280);
    assert_eq!(
        checked.findings[0].text,
        "the BMP280 does not answer: the experiment runs without it"
    );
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

/// **No zero at the top's turn** (`top_turn_zero=no`): a warning on a propeller's run, whose
/// down leg's thrust then rests on the zero before the up leg; a note on a baseline, under the
/// same code; nothing with a zero at the turn, nor with no down leg to run on into. A warning
/// lets Start go: it is counted, never a refusal.
#[test]
fn no_zero_at_the_turn_is_warned_and_noted_in_a_baseline() {
    let without = the_example_with(&[("top_turn_zero", "no")]);
    let checked = check_on(&without, &a_good_bench());
    assert_eq!(found(&checked), vec![(Level::Warning, "no_turn_zero")]);
    assert_eq!(checked.warnings(), 1);
    assert_eq!(checked.refusals(), 0);
    assert_eq!(checked.start_refusal(), None);
    assert_eq!(
        text_of(&checked, "no_turn_zero"),
        "no zero at the top's turn: the motor runs from the up leg straight into the down leg, so \
         the down leg's thrust rests on the zero before the up leg, and the zero line on two zeros \
         a whole sweep apart: a mount that settles or a cell that drifts in the sweep is spread \
         over all of it; top_turn_zero=yes stops for a zero at the turn"
    );
    // A dry run of a propeller is warned the same: the cell it reads is real.
    let dry = the_example_with(&[("top_turn_zero", "no"), ("dry_run", "yes")]);
    assert!(found(&check_on(&dry, &a_good_bench())).contains(&(Level::Warning, "no_turn_zero")));

    let mut baseline = a_baseline();
    draft::set(&mut baseline, &[("top_turn_zero", "no")]).unwrap();
    let checked = check_on(&baseline, &a_bare_bench());
    assert_eq!(found(&checked), vec![(Level::Note, "no_turn_zero")]);
    assert_eq!(checked.warnings(), 0);
    assert_eq!(
        text_of(&checked, "no_turn_zero"),
        "no zero at the top's turn: the motor runs from the up leg straight into the down leg, so \
         the down leg's thrust rests on the zero before the up leg, and the zero line on two zeros \
         a whole sweep apart, which in a baseline is the motor's alone; the analyzer warns where \
         the zeros either side are more than 0.1 g apart"
    );

    // No down leg: no turn to run on from, nothing said of it.
    let one_speed = the_example_with(&[
        ("start_rpm", "8000"),
        ("top_rpm", "8000"),
        ("top_turn_zero", "no"),
    ]);
    assert_eq!(
        found(&check_on(&one_speed, &a_good_bench())),
        vec![(Level::Note, "no_down_points")]
    );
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

/// **The four thrusts on their own**, as the setup page's limits and the report's head both take
/// them: the example's 135 and 155 g lifting, −42 and −62 g pushing with a 3 g propeller; a
/// propeller weighed at 0 or less counted as none, and one of half a gram counted; none without
/// the moving mass.
#[test]
fn the_thrust_limits() {
    let thrusts = check::thrust_limits(&fixtures::calibrated(), Some(3.0));
    assert_eq!(
        thrusts,
        ThrustLimits {
            range_thrust_g: Some(135.0),
            force_thrust_g: Some(155.0),
            range_push_g: Some(-42.0),
            force_push_g: Some(-62.0),
        }
    );
    let unweighed = check::thrust_limits(&fixtures::calibrated(), Some(-0.4));
    assert_eq!(unweighed.range_push_g, Some(-45.0));
    assert_eq!(
        unweighed,
        check::thrust_limits(&fixtures::calibrated(), None)
    );
    let uncalibrated = check::thrust_limits(&RunParameters::default(), Some(3.0));
    assert_eq!(
        (
            uncalibrated.range_thrust_g,
            uncalibrated.force_thrust_g,
            uncalibrated.range_push_g,
            uncalibrated.force_push_g
        ),
        (None, None, None, None)
    );
    // The `f64` form, each rule apart: without its percentage, one rule has neither thrust.
    let report = check::thrust_limits_f64(None, Some(110.0), Some(100.0), Some(45.0), Some(3.021));
    assert_eq!((report.range_thrust_g, report.range_push_g), (None, None));
    assert_eq!(report.force_thrust_g, Some(155.0));
    assert_eq!(report.force_push_g, Some(-(110.0 - 45.0 - 3.021)));
    let no_rating = check::thrust_limits_f64(Some(90.0), Some(110.0), None, Some(45.0), None);
    assert_eq!(
        (no_rating.range_thrust_g, no_rating.force_thrust_g),
        (None, None)
    );
    // A propeller weighed at half a gram is above 0, and counts pushing.
    let light =
        check::thrust_limits_f64(Some(90.0), Some(110.0), Some(100.0), Some(45.0), Some(0.5));
    assert_eq!(light.range_push_g, Some(-(90.0 - 45.0 - 0.5)));
    assert_eq!(light.force_push_g, Some(-(110.0 - 45.0 - 0.5)));
}

/// **The thrusts' two forms agree within `f32` precision**: the setup's, from the firmware's `f32`
/// parameters, and the report's, from config.json's text read as `f64`s, over a sweep of typed
/// values -- each read from the same text both ways.
#[test]
fn the_thrusts_two_forms_agree() {
    let mut compared = 0;
    for rating in ["100", "50", "750", "99.9"] {
        for (range, force) in [("90", "110"), ("80.5", "120.25"), ("95", "105")] {
            for moving in ["45", "38.217", "12.5"] {
                for weighed in ["3.021", "0.457", "-0.2", "11.75"] {
                    let parameters = RunParameters {
                        cell_rating_g: rating.parse().expect("a number"),
                        range_percent: range.parse().expect("a number"),
                        force_limit_percent: force.parse().expect("a number"),
                        moving_mass_g: Some(moving.parse().expect("a number")),
                        ..fixtures::calibrated()
                    };
                    let as_f32 =
                        check::thrust_limits(&parameters, Some(weighed.parse().expect("a number")));
                    let as_f64 = check::thrust_limits_f64(
                        Some(range.parse().expect("a number")),
                        Some(force.parse().expect("a number")),
                        Some(rating.parse().expect("a number")),
                        Some(moving.parse().expect("a number")),
                        Some(weighed.parse().expect("a number")),
                    );
                    let pairs = [
                        (as_f32.range_thrust_g, as_f64.range_thrust_g),
                        (as_f32.force_thrust_g, as_f64.force_thrust_g),
                        (as_f32.range_push_g, as_f64.range_push_g),
                        (as_f32.force_push_g, as_f64.force_push_g),
                    ];
                    for (single, double) in pairs {
                        match (single, double) {
                            // Each input's `f32` rounding moves a thrust by at most its share of
                            // the largest of them, the rating's share.
                            (Some(single), Some(double)) => assert!(
                                (single - double).abs() <= 1000.0 * 4.0 * f32::EPSILON as f64,
                                "{rating} {range} {force} {moving} {weighed}: {single} {double}"
                            ),
                            other => panic!("{other:?}"),
                        }
                    }
                    compared += 1;
                }
            }
        }
    }
    assert_eq!(compared, 4 * 3 * 3 * 4);
    // Inputs an `f32` holds exactly give the very same numbers: one formula.
    assert_eq!(
        check::thrust_limits(&fixtures::calibrated(), Some(3.0)),
        check::thrust_limits_f64(Some(90.0), Some(110.0), Some(100.0), Some(45.0), Some(3.0))
    );
}

/// **The conditions in which two experiments differ**, as codes: the one rule of the setup's
/// check and the board's report. Each condition at its edge, a condition either side does not
/// know never a difference, and the codes in the conditions' order.
#[test]
fn the_differing_conditions_are_codes() {
    assert_eq!(
        check::differing_conditions(&today(), &today()),
        Vec::<&str>::new()
    );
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
    assert_eq!(
        check::differing_conditions(&today(), &differing),
        [
            "base_date",
            "base_room",
            "base_supply",
            "base_firmware",
            "base_pole_pairs",
            "base_kv",
            "base_esc_settings",
            "base_esc_rpm_range"
        ]
    );
    let at_the_edges = Conditions {
        date_unix_ms: Some(TODAY_MS + 30 * DAY_MS),
        room_temperature_c: Some(16.0),
        supply_rest_mv: Some(10_000.0),
        ..today()
    };
    assert_eq!(
        check::differing_conditions(&today(), &at_the_edges),
        Vec::<&str>::new()
    );
    let past_them = Conditions {
        date_unix_ms: Some(TODAY_MS + 30 * DAY_MS + 1),
        room_temperature_c: Some(15.9),
        supply_rest_mv: Some(8_181.0),
        ..today()
    };
    assert_eq!(
        check::differing_conditions(&today(), &past_them),
        ["base_date", "base_room", "base_supply"]
    );
    assert_eq!(
        check::differing_conditions(&Conditions::default(), &differing),
        Vec::<&str>::new()
    );
}

/// **check.rs's interface, held still** (tests/types.rs says how): the findings, and the board's
/// facts the firmware hands the check. Clippy would have the base's reader's long type named with
/// a `type` alias, but here it is spelled out whole on purpose, as the signature it holds still.
#[test]
#[allow(clippy::type_complexity)]
fn check_keeps_its_signatures() {
    use experiment::check::{
        self, BaseConditions, Board, Checked, Conditions, Finding, Level, Limits, ThrustLimits,
    };
    use experiment::json::Json;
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
    let _: fn(&[(String, Json)]) -> Result<Conditions, String> = check::base_conditions;
    let _: fn(&Setup, &Board, i32) -> Vec<String> = check::condition_lines;
    let _: fn(&Conditions, &Conditions) -> Vec<&'static str> = check::differing_conditions;
    let _: fn(&RunParameters, Option<f32>) -> ThrustLimits = check::thrust_limits;
    let _: fn(Option<f64>, Option<f64>, Option<f64>, Option<f64>, Option<f64>) -> ThrustLimits =
        check::thrust_limits_f64;
    let _ = ThrustLimits {
        range_thrust_g: Some(135f64),
        force_thrust_g: None::<f64>,
        range_push_g: Some(-42f64),
        force_push_g: None::<f64>,
    };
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
        base: Some(BaseConditions::Read(conditions)),
    };
    let _ = Checked {
        findings: vec![finding],
        plan: None,
        weighed_mass_g: None,
    };
    match Level::Note {
        Level::Refusal | Level::Warning | Level::Note => {}
    }
    match BaseConditions::Reading {
        BaseConditions::Reading => {}
        BaseConditions::Read(_) => {}
        BaseConditions::Unread(_) => {}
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
