//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The shared types' own behaviour** (src/types.rs): every protocol word as protocol.md writes
//! it and read back from itself, the flag sets and how they print, the parameters' defaults from
//! protocol.md's table, and the few constructors and accessors the modules rely on.

mod fixtures;

use experiment::{
    Axis, ConfigState, Direction, EventKind, EventsRowKind, ExperimentState, Flag, Flags, Kind,
    Leg, Means, MotorState, Observed, Phase, Point, Position, RowKind, RunParameters, Source, Stop,
    StopReason, Telemetry, VibrationLimits, WaitReason, WatchRule, Window, WindowKind, ZeroReading,
};

/// **Each word is protocol.md's**, in its order, and reads back as the value it came from.
#[test]
fn the_words_are_protocols_and_read_back() {
    assert_eq!(Leg::ALL.map(Leg::word), ["up", "down"]);
    assert_eq!(
        Phase::ALL.map(Phase::word),
        ["silence", "arm", "zero", "ramp", "settle", "dwell", "save", "turn"]
    );
    assert_eq!(Kind::ALL.map(Kind::word), ["propeller", "baseline"]);
    assert_eq!(
        Position::ALL.map(Position::word),
        ["top", "plane", "bottom"]
    );
    assert_eq!(
        MotorState::ALL.map(MotorState::word),
        ["idle", "arming", "armed", "run", "stopped"]
    );
    assert_eq!(
        ExperimentState::ALL.map(ExperimentState::word),
        ["idle", "running", "waiting", "done", "ended"]
    );
    assert_eq!(
        ConfigState::ALL.map(ConfigState::word),
        ["running", "done", "ended", "interrupted"]
    );
    assert_eq!(
        WatchRule::ALL.map(WatchRule::word),
        [
            "watch_thrust",
            "watch_power",
            "watch_sound",
            "watch_speed",
            "watch_vibration"
        ]
    );
    assert_eq!(
        StopReason::ALL.map(StopReason::word),
        [
            "overspeed",
            "force_limit",
            "esc_silent",
            "ina226_silent",
            "no_rotation",
            "supply_high",
            "supply_low",
            "current_high",
            "power_high",
            "vibration_high",
            "heartbeat",
            "watch_thrust",
            "watch_power",
            "watch_sound",
            "watch_speed",
            "watch_vibration",
            "trip",
            "client",
        ]
    );
    assert_eq!(
        EventKind::ALL.map(EventKind::word),
        [
            "start",
            "silence",
            "sweep",
            "point",
            "turn",
            "range",
            "power",
            "zero_drift",
            "inspected",
            "retry",
            "done",
            "ended",
            "interrupted",
            "stopped",
        ]
    );
    assert_eq!(
        EventsRowKind::ALL.map(EventsRowKind::word),
        [
            "command", "reply", "boot", "stop", "warning", "event", "note", "clock", "client",
            "card"
        ]
    );
    assert_eq!(
        RowKind::ALL.map(RowKind::word),
        [
            "silence",
            "zero_before",
            "dwell",
            "zero_turn",
            "zero_after",
            "silence_after"
        ]
    );

    // And back: a `for` over each list, the word turned into the value again.
    for leg in Leg::ALL {
        assert_eq!(Leg::from_word(leg.word()), Some(leg));
    }
    for phase in Phase::ALL {
        assert_eq!(Phase::from_word(phase.word()), Some(phase));
    }
    for kind in Kind::ALL {
        assert_eq!(Kind::from_word(kind.word()), Some(kind));
    }
    for position in Position::ALL {
        assert_eq!(Position::from_word(position.word()), Some(position));
    }
    for state in MotorState::ALL {
        assert_eq!(MotorState::from_word(state.word()), Some(state));
    }
    for state in ExperimentState::ALL {
        assert_eq!(ExperimentState::from_word(state.word()), Some(state));
    }
    for state in ConfigState::ALL {
        assert_eq!(ConfigState::from_word(state.word()), Some(state));
    }
    for rule in WatchRule::ALL {
        assert_eq!(WatchRule::from_word(rule.word()), Some(rule));
    }
    for axis in Axis::ALL {
        assert_eq!(Axis::from_word(axis.word()), Some(axis));
        assert_eq!(Axis::ALL[axis.index()], axis);
    }
    assert_eq!(Axis::ALL.map(Axis::word), ["x", "y", "z"]);
    for reason in StopReason::ALL {
        assert_eq!(StopReason::from_word(reason.word()), Some(reason));
    }
    for kind in EventKind::ALL {
        assert_eq!(EventKind::from_word(kind.word()), Some(kind));
    }
    for kind in EventsRowKind::ALL {
        assert_eq!(EventsRowKind::from_word(kind.word()), Some(kind));
    }
    for kind in RowKind::ALL {
        assert_eq!(RowKind::from_word(kind.word()), Some(kind));
    }
    for flag in Flag::ALL {
        assert_eq!(Flag::from_word(flag.word()), Some(flag));
    }

    // A word that is none of them is `None`, never a guess.
    assert_eq!(Leg::from_word("sideways"), None);
    assert_eq!(StopReason::from_word("watch"), None);
    assert_eq!(Phase::from_word(""), None);
}

/// **A position's index is its place in `Position::ALL`**, for an array kept per position.
#[test]
fn a_positions_index_is_its_place() {
    for (place, position) in Position::ALL.iter().enumerate() {
        assert_eq!(position.index(), place);
    }
}

/// **index.csv's `microphone`** is the position's word, or `vibration`.
#[test]
fn a_sources_word_is_its_microphone_or_vibration() {
    assert_eq!(Source::Microphone(Position::Plane).word(), "plane");
    assert_eq!(Source::Vibration.word(), "vibration");
}

/// **Only a client's own stop and a lost link need no inspection** (protocol.md, "After a stop or
/// a reset"); nor does an order motor.rs refused inside a run, an arming or a speed, which is no
/// fault of the propeller's.
#[test]
fn inspection_is_asked_after_every_stop_but_two() {
    for reason in StopReason::ALL {
        let expected = !matches!(reason, StopReason::Client | StopReason::Heartbeat);
        assert_eq!(reason.needs_inspection(), expected, "{}", reason.word());
    }
    let stop = Stop {
        time_us: 7,
        reason: StopReason::Watch(WatchRule::Thrust),
        value: "-48".to_string(),
    };
    assert!(WaitReason::Stopped(stop).needs_inspection());
    let not_armed = WaitReason::NotArmed {
        time_us: 9,
        code: "esc_silent".to_string(),
    };
    assert!(!not_armed.needs_inspection());
    assert_eq!(not_armed.time_us(), 9);
    let speed_refused = WaitReason::SpeedRefused {
        time_us: 11,
        code: "above_speed_cap".to_string(),
    };
    assert!(!speed_refused.needs_inspection());
    assert_eq!(speed_refused.time_us(), 11);
}

/// **Every flag is protocol.md's word**: points.csv's eight in its order, `room_changed` the
/// silence after's, then the status line's, then the dry run's.
#[test]
fn the_flags_are_protocols() {
    assert_eq!(
        Flag::ALL.map(Flag::word),
        [
            "unsettled",
            "aborted",
            "throttle_limited",
            "in_range",
            "near_power",
            "zero_drift",
            "card_error",
            "room_changed",
            "above_9v",
            "watch_armed",
            "near_speed_cap",
            "heartbeat_late",
            "hx711_late",
            "lost_sample",
            "vibration_lost",
            "i2c_error",
            "audio_overrun",
            "link_drop",
            "dry_run",
        ]
    );
}

/// **A flag set**: in or out, merged, printed in `Flag::ALL`'s order whatever order the flags went
/// in, `-` in a line for none and nothing in a CSV cell.
#[test]
fn a_flag_set_holds_merges_and_prints() {
    let mut flags = Flags::none();
    assert!(flags.is_empty());
    assert_eq!(flags.line_words(), "-");
    assert_eq!(flags.words(";"), "");

    flags.insert(Flag::DryRun);
    flags.insert(Flag::Unsettled);
    flags.insert(Flag::Unsettled);
    assert!(flags.contains(Flag::Unsettled));
    assert!(!flags.contains(Flag::Aborted));
    assert_eq!(flags.words(";"), "unsettled;dry_run");
    assert_eq!(flags.line_words(), "unsettled,dry_run");

    let mut other = Flags::of(&[Flag::Aborted, Flag::WatchArmed]);
    other.merge(flags);
    assert_eq!(other.words(";"), "unsettled;aborted;watch_armed;dry_run");

    other.remove(Flag::WatchArmed);
    assert_eq!(other.words(","), "unsettled,aborted,dry_run");
    assert_eq!(Flags::default(), Flags::none());
}

/// **protocol.md's defaults** ("Parameters"): nothing calibrated, the three microphones recorded.
#[test]
fn the_parameters_default_to_protocols_table() {
    let parameters = RunParameters::default();
    assert_eq!(parameters.pole_pairs, None);
    assert_eq!(parameters.shunt_milliohm, 10.0);
    assert_eq!(parameters.throttle_margin, 1.2);
    assert_eq!(parameters.ramp_up_rpm_per_s, 2000.0);
    assert_eq!(parameters.ramp_down_rpm_per_s, 1000.0);
    assert_eq!(parameters.arm_ms, 1500);
    assert_eq!(parameters.cell_rating_g, 100.0);
    assert_eq!(parameters.range_percent, 90.0);
    assert_eq!(parameters.force_limit_percent, 110.0);
    assert_eq!(parameters.power_soft_percent, 75.0);
    assert_eq!(parameters.power_hard_limit_w, 40.0);
    assert_eq!(parameters.charger_current_ma, 3000);
    assert_eq!(parameters.telemetry_period_ms, 50);
    assert_eq!(parameters.kv, 2900.0);
    assert_eq!(parameters.watch_thrust_percent, 15.0);
    assert_eq!(parameters.watch_thrust_floor_g, 0.1);
    assert_eq!(parameters.watch_power_percent, 12.0);
    assert_eq!(parameters.watch_power_floor_w, 1.0);
    assert_eq!(parameters.watch_sound_db, 10.0);
    assert_eq!(parameters.watch_sound_ms, 200);
    assert_eq!(parameters.watch_speed_percent, 5.0);
    assert_eq!(parameters.watch_speed_ms, 50);
    assert_eq!(parameters.watch_vibration_percent, 100.0);
    assert_eq!(parameters.watch_vibration_floor_g, 1.0);
    // The setup's own three start as the kept parameters do.
    let limits = VibrationLimits::default();
    assert_eq!(
        (limits.watch_percent, limits.watch_floor_g, limits.limit_g),
        (100.0, 1.0, 11.0)
    );
    assert!(!parameters.calibrated());
    assert_eq!(parameters.telemetry_period_us(), 50_000);
    assert_eq!(parameters.positions(), Position::ALL.to_vec());

    // The fixture's bench is calibrated; take one of the three away and it is not.
    let mut bench = fixtures::calibrated();
    assert!(bench.calibrated());
    bench.moving_mass_g = None;
    assert!(!bench.calibrated());
}

/// **A pass in which nothing happened**: the card idle, the buffers home, the screen drawn, no
/// record and no stop.
#[test]
fn a_quiet_pass_is_idle_and_home() {
    let observed = Observed::at(1_000_000);
    assert_eq!(observed.now_us, 1_000_000);
    assert!(observed.card_idle && observed.buffers_home && observed.screen_drawn);
    assert!(!observed.card_failed);
    assert_eq!(observed.record, None);
    assert_eq!(observed.recordings, None);
    assert_eq!(observed.motor.stops, 0);
    assert_eq!(observed.motor.state, MotorState::Idle);
}

/// **A record with nothing in it** is `idle`, every value `-`, no flag.
#[test]
fn an_empty_record_carries_nothing() {
    let record = Telemetry::default();
    assert_eq!(record.state, MotorState::Idle);
    assert_eq!(record.electrical_rpm, None);
    assert_eq!(record.cell_raw, None);
    assert_eq!(record.recording, None);
    assert!(record.flags.is_empty());
}

/// **A window's kind**: its word, whether it records, and its sweep, attempt and point. The
/// silence after records, as the silence does, and belongs to no sweep; its word starts with no
/// `zero`, which the analyzer keys on.
#[test]
fn a_windows_kind_knows_its_place() {
    let point = Point {
        sweep: 2,
        attempt: 1,
        leg: Leg::Down,
        index: 7,
        target_rpm: 7500.0,
    };
    let kinds = [
        WindowKind::Silence,
        WindowKind::ZeroBefore {
            sweep: 2,
            attempt: 1,
        },
        WindowKind::ZeroTurn {
            sweep: 2,
            attempt: 1,
        },
        WindowKind::ZeroAfter {
            sweep: 2,
            attempt: 1,
        },
        WindowKind::Dwell(point),
        WindowKind::SilenceAfter,
    ];
    assert_eq!(
        kinds.map(|kind| kind.word()),
        [
            "silence",
            "zero_before",
            "zero_turn",
            "zero_after",
            "dwell",
            "silence_after"
        ]
    );
    assert_eq!(
        kinds.map(|kind| kind.records()),
        [true, false, false, false, true, true]
    );
    assert_eq!(
        kinds.map(|kind| kind.sweep()),
        [None, Some(2), Some(2), Some(2), Some(2), None]
    );
    assert_eq!(kinds[0].attempt(), None);
    assert_eq!(kinds[4].attempt(), Some(1));
    assert_eq!(kinds[5].attempt(), None);
    assert_eq!(kinds[4].point(), Some(point));
    assert_eq!(kinds[1].point(), None);
    assert_eq!(kinds[5].point(), None);
    assert!(!WindowKind::SilenceAfter.word().starts_with("zero"));
    // The row's kind: its word the window's, read back by points.csv's reader; the three zeros
    // the zero line's.
    assert_eq!(
        kinds.map(|kind| kind.row_kind()),
        [
            RowKind::Silence,
            RowKind::ZeroBefore,
            RowKind::ZeroTurn,
            RowKind::ZeroAfter,
            RowKind::Dwell,
            RowKind::SilenceAfter
        ]
    );
    for kind in kinds {
        assert_eq!(RowKind::from_word(kind.word()), Some(kind.row_kind()));
    }
    assert_eq!(
        kinds.map(|kind| kind.row_kind().is_zero()),
        [false, true, true, true, false, false]
    );
    assert_eq!(RowKind::from_word("zero"), None);

    let window = Window {
        kind: WindowKind::Dwell(point),
        start_us: 2_000_000,
        end_us: 12_000_000,
        recording: Some(7),
    };
    assert_eq!(window.duration_us(), 10_000_000);
}

/// **A zero's reading** is its cell mean, its idle current and its wake, nothing else.
#[test]
fn a_zero_keeps_what_later_windows_need() {
    let means = Means {
        samples: 50,
        cell_mean: Some(128_000.0),
        current_a: Some(0.084),
        wake_pa: Some(0.012),
        thrust_g: Some(0.0),
        power_w: Some(0.75),
        ..Means::default()
    };
    let zero = ZeroReading::from_means(&means);
    assert_eq!(zero.cell_mean, Some(128_000.0));
    assert_eq!(zero.current_a, Some(0.084));
    assert_eq!(zero.wake_pa, Some(0.012));
}

/// **The fixture is protocol.md's example**: 3,000 to 14,000 in 1,000, offset 500, 10 s, PLA.
#[test]
fn the_fixture_is_the_100_mm_example() {
    let setup = fixtures::the_100_mm_example();
    assert_eq!(setup.points.start_rpm, 3000.0);
    assert_eq!(setup.points.top_rpm, 14000.0);
    assert_eq!(setup.points.step_up_rpm, 1000.0);
    assert_eq!(setup.points.step_down_rpm, 1000.0);
    assert_eq!(setup.points.down_offset_rpm, Some(500.0));
    assert_eq!(setup.dwell_s, 10);
    assert_eq!(setup.propeller.diameter_mm, Some(100.0));
    assert!(!setup.dry_run);
}

// --- the interface, held still --------------------------------------------------------------
//
// **The firmware's sequencer.rs, journal.rs and config.rs are written against this crate**, and
// its modules against each other. Each module's test file therefore holds that module's public
// items still -- every function and method named with its exact signature, every public struct
// built field by field, every enum the firmware matches on matched in full -- and this file holds
// the shared types' still: a function renamed or retyped, a field added or removed, a variant
// added, and the test stops compiling, here, rather than the firmware's build later. A change to
// the interface is made in such a test on purpose, with API.md, or not at all.
//
// **How a test can hold a type still.** A typed `let` takes a value of exactly that type: `let _:
// fn(&PointNumbers) -> f32 = points::down_offset_rpm;` compiles only while `down_offset_rpm` takes
// a `&PointNumbers` and answers an `f32`. Nothing is called -- the other tests do that -- only
// named and typed, so such a test passes as soon as it compiles. A signature whose answer borrows
// from an argument is written with `for<'a>`, a *higher-ranked* lifetime: the pointer works for
// every lifetime `'a` the caller picks, as the function does.

/// A window to build rows and orders with: protocol.md's point 6 of the example's up leg.
fn a_window() -> Window {
    Window {
        kind: WindowKind::Dwell(Point {
            sweep: 1,
            attempt: 1,
            leg: Leg::Up,
            index: 6,
            target_rpm: 8000.0,
        }),
        start_us: 296_000_000,
        end_us: 306_000_000,
        recording: Some(7),
    }
}

/// **The telemetry record, every field typed**: the line's keys in its order.
#[test]
fn the_telemetry_record_keeps_its_fields() {
    let record = Telemetry {
        sequence: 5925u32,
        time_us: 296_512_340i64,
        state: MotorState::Run,
        target_rpm: Some(8000f32),
        set_point_rpm: Some(8000f32),
        throttle: 671u16,
        good_replies: 50u32,
        bad_replies: 0u32,
        electrical_rpm: Some(56_014u32),
        cell_time_us: Some(296_471_902i64),
        cell_raw: Some(104_125i32),
        ina226_time_us: Some(296_498_117i64),
        ina226_bus_raw: Some(7189u16),
        ina226_shunt_raw: Some(1344i16),
        esc_time_us: Some(296_463_519i64),
        esc_temperature_c: Some(27u8),
        esc_voltage_mv: Some(8960u32),
        esc_current_ma: Some(330u32),
        wake_pa: Some(21.55f32),
        vibration_mg: Some(9.6f32),
        recording: Some(7u32),
        flags: Flags::none(),
    };
    let keys: [&str; 22] = Telemetry::KEYS;
    let line: fn(&Telemetry) -> String = Telemetry::line;
    let header: fn() -> String = Telemetry::csv_header;
    let row: fn(&Telemetry) -> String = Telemetry::csv_row;
    let _ = (record, keys, line, header, row);
}

/// **The orders, the pages, the windows and the reasons to wait the firmware matches on, each in
/// full**: a variant added is a compile error in these `match`es, and so in sequencer.rs's, until
/// it is handled.
#[test]
fn the_orders_and_pages_keep_their_variants() {
    use experiment::{
        DwellLine, EventKind, Excursions, IndexRow, Order, Page, PointsRow, Save, SavedFile,
    };
    let window = a_window();
    let row = PointsRow {
        window,
        flags: Flags::none(),
        means: Means::default(),
        watch: Excursions::default(),
    };
    let index_row = IndexRow {
        file: "audio/sweep1_up_06_top.wav".to_string(),
        source: Source::Microphone(Position::Top),
        window,
        rpm: Some(8002f64),
    };
    let dwell = DwellLine {
        point: Point {
            sweep: 1,
            attempt: 1,
            leg: Leg::Up,
            index: 6,
            target_rpm: 8000.0,
        },
        rpm: Some(8002f64),
        thrust_g: Some(23.9f64),
        power_w: Some(3.02f64),
        sound_top_dba: Some(68.5f64),
        sound_plane_dba: None,
        sound_bottom_dba: None,
        flags: Flags::none(),
    };
    let orders = vec![
        Order::Arm {
            speed_cap_rpm: 14_420f32,
            zero_only: true,
            direction: Direction::Reversed,
        },
        Order::Speed(8000f32),
        Order::Disarm,
        Order::Stop {
            reason: StopReason::Trip,
            value: "watch_thrust".to_string(),
        },
        Order::Show(Page::Run),
        Order::Show(Page::Recording {
            window,
            points: 12u32,
            last: Some(dwell),
        }),
        Order::Show(Page::Stopped {
            banner: String::new(),
        }),
        Order::OpenWindow {
            window,
            microphones: vec![Position::Top],
            vibration: false,
        },
        Order::PointsRow(row),
        Order::DwellLine(dwell),
        Order::Save(Save {
            window,
            files: vec![SavedFile {
                source: Source::Microphone(Position::Top),
                row: index_row,
            }],
        }),
        Order::Event {
            kind: EventKind::Point,
            text: String::new(),
        },
        Order::Warning {
            code: "microphone_silent",
            text: String::new(),
        },
        Order::WriteConfig,
        Order::Flush,
        Order::HoldCard,
        Order::ReleaseCard,
        Order::RemoveMarker,
    ];
    for order in &orders {
        match order {
            Order::Arm { .. }
            | Order::Speed(_)
            | Order::Disarm
            | Order::Stop { .. }
            | Order::Show(_)
            | Order::OpenWindow { .. }
            | Order::PointsRow(_)
            | Order::DwellLine(_)
            | Order::Save(_)
            | Order::Event { .. }
            | Order::Warning { .. }
            | Order::WriteConfig
            | Order::Flush
            | Order::HoldCard
            | Order::ReleaseCard
            | Order::RemoveMarker => {}
        }
    }
    match window.kind {
        WindowKind::Silence
        | WindowKind::ZeroBefore { .. }
        | WindowKind::ZeroTurn { .. }
        | WindowKind::ZeroAfter { .. }
        | WindowKind::Dwell(_)
        | WindowKind::SilenceAfter => {}
    }
    let _: fn(&WindowKind) -> RowKind = WindowKind::row_kind;
    let _: fn(RowKind) -> bool = RowKind::is_zero;
    match RowKind::Dwell {
        RowKind::Silence
        | RowKind::ZeroBefore
        | RowKind::ZeroTurn
        | RowKind::ZeroAfter
        | RowKind::Dwell
        | RowKind::SilenceAfter => {}
    }
    let reasons = [
        WaitReason::NotArmed {
            time_us: 0,
            code: "esc_silent".to_string(),
        },
        WaitReason::SpeedRefused {
            time_us: 0,
            code: "not_armed".to_string(),
        },
    ];
    for why in &reasons {
        match why {
            WaitReason::Stopped(_)
            | WaitReason::NotArmed { .. }
            | WaitReason::SpeedRefused { .. } => {}
        }
    }
}

/// **What the board hands the machine each pass, every field typed**, what config.json's
/// `progress` and `room_noise` hold, and the room the two silences give.
#[test]
fn the_observation_keeps_its_fields() {
    use experiment::{
        Aht20Read, EventsRow, Listened, Progress, RecordingsBack, Refusal, RoomNoise,
        RoomNoiseRecord, RoomRead, RunStatus, SoundBlock, SpeedSample, VibrationBlock,
    };
    let _ = Observed {
        now_us: 296_512_340i64,
        record: Some(Telemetry::default()),
        speed: Some(SpeedSample {
            time_us: 296_512_340i64,
            rpm: 8002f32,
            weight: 50u32,
        }),
        motor: experiment::MotorSeen {
            state: MotorState::Run,
            target_rpm: 8000f32,
            set_point_rpm: 8000f32,
            throttle_limited: false,
            stops: 0u32,
            last_stop: None,
            arm_failed: Some(Refusal {
                code: "esc_silent",
                text: String::new(),
            }),
            speed_failed: Some(Refusal {
                code: "above_speed_cap",
                text: String::new(),
            }),
        },
        recordings: Some(RecordingsBack {
            sound: Vec::new(),
            vibration: None,
        }),
        buffers_home: true,
        card_idle: true,
        card_failed: false,
        screen_drawn: true,
        sound_blocks: vec![SoundBlock {
            position: Position::Top,
            time_us: 296_500_000i64,
            level_db: 68.5f32,
        }],
        vibration_blocks: vec![VibrationBlock {
            time_us: 296_550_000i64,
            levels_mg: [1_400.0f32, 5_600.0f32, 1_000.0f32],
        }],
        room: Some(RoomRead {
            time_us: 296_000_000i64,
            pressure_pa: Some(101_325f32),
            temperature_c: None,
            humidity_percent: None,
            sht45_temperature_c: None,
            sht45_humidity_percent: None,
            bmp280_temperature_c: Some(24.62f32),
            sht45_room_temperature_c: None,
            sht45_room_humidity_percent: None,
            bmp280_room_temperature_c: Some(21.62f32),
        }),
        aht20: Some(Aht20Read {
            time_us: 296_100_000i64,
            temperature_c: 24.18f32,
            humidity_percent: 43.05f32,
            room_temperature_c: 24.18f32,
            room_humidity_percent: 43.05f32,
        }),
        supply: Some(experiment::supply::Second {
            mean_mv: 9_012f32,
            lowest_mv: 8_990f32,
        }),
    };
    let _ = RunStatus {
        experiment: Some("2026-12-06_1510_p08a".to_string()),
        experiment_state: ExperimentState::Running,
        phase: Some(Phase::Dwell),
        sweep: Some(1u32),
        sweeps: Some(2u32),
        leg: Some(Leg::Up),
        point: Some(6u32),
        points: Some(12u32),
        remaining_s: Some(651u32),
        target_rpm: Some(8000f32),
        rpm: Some(8002f32),
        thrust_g: Some(23.9f64),
        watch_rule: Some(WatchRule::Power),
        watch_percent: Some(18f32),
        flags: Flags::none(),
    };
    let _ = EventsRow {
        time_us: 0i64,
        client: Some("usb".to_string()),
        kind: EventsRowKind::Command,
        text: String::new(),
    };
    let _ = Progress {
        silence_kept: true,
        silence_after_kept: false,
        sweeps_done: 0u32,
        sweep: 1u32,
        attempt: 1u32,
        recordings: 7u32,
    };
    let _ = RoomNoise {
        position: Position::Bottom,
        before_dba: 65f64,
        after_dba: 69f64,
        floor_dba: 67.445f64,
        change_db: 4f64,
        changed: true,
    };
    let listened = Listened {
        levels_dba: [None, None, Some(38.2f64)],
        age_s: 41u32,
    };
    let _ = RoomNoiseRecord {
        listen: Some(listened),
        silence_dba: [Some(38.212f64), Some(36.904f64), None],
        silence_after_dba: [None; 3],
        floor_dba: [None; 3],
    };
    assert_eq!(RoomNoiseRecord::default().listen, None);
}
