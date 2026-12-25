//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The JSON reader and writer moved from config.rs, with the tests they never had**
//! (src/json.rs; protocol.md, "config.json"): the file's order kept, numbers kept as written,
//! members another tool added kept, the writer's own text read back to itself, the reader strict
//! and bounded and its mistakes placed by line and column; and **an experiment's config.json
//! members**, written and read back for Retry by id, a dry run saying so, each resumption's boot
//! dated, and each member that is wrong named in the refusal.

mod fixtures;

use experiment::json::{self, ExperimentMembers, Json, Place, Resumption, Sensors, Supply};
use experiment::supply;
use experiment::{
    Clock, ConfigState, Direction, Kind, Leg, Listened, Position, Progress, RoomNoiseRecord, Stop,
    StopReason, StopRecord, VibrationLimits, WaitReason, WatchRule,
};

/// A text the test knows to be JSON: parsed, or the test fails with the reader's sentence.
fn parsed(text: &str) -> Json {
    match json::parse(text) {
        Ok(value) => value,
        Err(why) => panic!("{why}\n{text}"),
    }
}

/// A text the test knows to be one JSON object: its members.
fn object(text: &str) -> Vec<(String, Json)> {
    match parsed(text) {
        Json::Object(members) => members,
        other => panic!("not an object: {other:?}"),
    }
}

/// The names of an object's members, in order.
fn names(members: &[(String, Json)]) -> Vec<&str> {
    let mut names = Vec::new();
    for (name, _) in members {
        names.push(name.as_str());
    }
    names
}

/// The reader's refusal of a text that is not JSON.
fn refusal(text: &str) -> String {
    match json::parse(text) {
        Ok(value) => panic!("read as {value:?}: {text}"),
        Err(why) => why,
    }
}

// --- the reader and the writer ------------------------------------------------------------------

/// **The file's order comes back**: an object is a list of members, not a map that would sort
/// them.
#[test]
fn the_files_order_is_kept() {
    let text = "{\"zeta\": 1, \"alpha\": {\"second\": 2, \"first\": 1}, \"middle\": [3, 1, 2]}";
    let members = object(text);
    assert_eq!(names(&members), ["zeta", "alpha", "middle"]);
    match json::member(&members, "alpha") {
        Some(Json::Object(inner)) => assert_eq!(names(inner), ["second", "first"]),
        other => panic!("alpha is {other:?}"),
    }
    // An object holding an object or a list is written one member to a line; the inner ones,
    // all plain values, each on one.
    assert_eq!(
        json::render(&members),
        [
            "{",
            "  \"zeta\": 1,",
            "  \"alpha\": {\"second\": 2, \"first\": 1},",
            "  \"middle\": [3, 1, 2]",
            "}",
            "",
        ]
        .join("\n")
    );
}

/// **A number comes back as it was written**: kept as its text, never turned into a float and
/// printed again, so `1.50` stays `1.50` and `1e3` stays `1e3`.
#[test]
fn numbers_are_kept_as_written() {
    let written = [
        "1.50",
        "-0",
        "1e3",
        "2.5E-3",
        "100",
        "0.1000",
        "-12.5e+3",
        "14853.0700",
    ];
    for number in written {
        let text = format!("{{\"value\": {number}}}");
        let members = object(&text);
        assert_eq!(
            json::member(&members, "value"),
            Some(&Json::Number(number.to_string()))
        );
        assert_eq!(json::render(&members), format!("{text}\n"));
    }
}

/// **Members another tool or a person added come back on a save**, in their places, inside a
/// section the firmware writes too.
#[test]
fn members_another_tool_added_are_kept() {
    let text = "{\n  \"note\": \"added by hand\",\n  \"parameters\": {\"pole_pairs\": null, \
                \"custom\": [1, 2], \"kv\": 2900},\n  \"stand\": {\"modes_hz\": [212.5, 498]}\n}\n";
    let mut top = object(text);
    match json::object_member(&mut top, "parameters", Place::First) {
        Some(parameters) => {
            json::upsert(parameters, "pole_pairs", json::number("7"), None);
            json::upsert(
                parameters,
                "kv_source",
                Json::Text("nominal".to_string()),
                Some("kv"),
            );
        }
        None => panic!("parameters is an object"),
    }
    assert_eq!(
        json::render(&top),
        [
            "{",
            "  \"note\": \"added by hand\",",
            "  \"parameters\": {",
            "    \"pole_pairs\": 7,",
            "    \"custom\": [1, 2],",
            "    \"kv\": 2900,",
            "    \"kv_source\": \"nominal\"",
            "  },",
            "  \"stand\": {",
            "    \"modes_hz\": [212.5, 498]",
            "  }",
            "}",
            "",
        ]
        .join("\n")
    );
}

/// **The writer's text reads back to the same value, and writes again to the same text**: two
/// spaces an indent, an object or a list on one line when it fits in 100 characters, one member
/// to a line when not, plain ASCII, LF line ends, a newline at the end.
#[test]
fn the_writers_text_reads_back_to_itself() {
    let long = "x".repeat(60);
    let text = format!(
        "{{\n  \"microphone_buses\": {{\"top\": 1, \"plane\": 0, \"bottom\": 2}},\n  \"long\": {{\n    \
         \"first\": \"{long}\",\n    \"second\": \"{long}\"\n  }},\n  \"empty\": {{}},\n  \
         \"nothing\": [],\n  \"nested\": {{\n    \"list\": [true, false, null],\n    \"inner\": \
         {{\"a\": -1.5}}\n  }},\n  \"text\": \"caf\\u00e9 \\\"quoted\\\" \\\\ \\n\"\n}}\n"
    );
    let members = object(&text);
    let rendered = json::render(&members);
    assert_eq!(rendered, text);
    assert_eq!(object(&rendered), members);
    assert!(rendered.is_ascii());
    assert!(!rendered.contains('\r'));
    for line in rendered.lines() {
        assert!(line.len() <= json::LINE_WIDTH, "{line}");
    }
}

#[test]
fn an_object_that_fits_is_written_on_one_line() {
    let top = vec![(
        "microphone_buses".to_string(),
        Json::Object(vec![
            ("top".to_string(), json::number("1")),
            ("plane".to_string(), json::number("0")),
            ("bottom".to_string(), json::number("2")),
        ]),
    )];
    assert_eq!(
        json::render(&top),
        [
            "{",
            "  \"microphone_buses\": {\"top\": 1, \"plane\": 0, \"bottom\": 2}",
            "}",
            "",
        ]
        .join("\n")
    );
    // Plain values alone, and short: one line, the whole file.
    let flat = vec![
        ("top".to_string(), json::number("1")),
        ("plane".to_string(), json::number("0")),
    ];
    assert_eq!(json::render(&flat), "{\"top\": 1, \"plane\": 0}\n");
    assert_eq!(
        json::compact(&Json::Array(vec![
            Json::Null,
            Json::Bool(true),
            Json::Object(Vec::new())
        ])),
        "[null, true, {}]"
    );
}

/// **Strict RFC 8259, every mistake placed** for whoever edits the file.
#[test]
fn a_mistake_is_answered_with_its_line_and_column() {
    assert_eq!(
        refusal("{\n  \"a\": 1,\n}"),
        "line 3, column 1: expected a member's name in double quotes"
    );
    assert_eq!(refusal("[1, 2,]"), "line 1, column 7: expected a value");
    assert_eq!(
        refusal("{\"a\": 1} // a comment"),
        "line 1, column 10: more text after the value that should end the file"
    );
    assert_eq!(
        refusal("{'a': 1}"),
        "line 1, column 2: expected a member's name in double quotes"
    );
    assert_eq!(
        refusal("{\"a\" 1}"),
        "line 1, column 6: expected ':' after a member's name"
    );
    assert_eq!(
        refusal("{\"a\": 1 \"b\": 2}"),
        "line 1, column 9: expected ',' or '}' after a member"
    );
    assert_eq!(
        refusal("\"two\nlines\""),
        "line 1, column 5: a control character in a string: write it as an escape, such as \\n"
    );
    assert_eq!(
        refusal("01"),
        "line 1, column 2: more text after the value that should end the file"
    );
    assert_eq!(
        refusal("1."),
        "line 1, column 3: expected a digit after the decimal point"
    );
    assert_eq!(refusal("tru"), "line 1, column 1: expected a value");
    assert_eq!(
        refusal(""),
        "line 1, column 1: the text ends where a value was expected"
    );
    assert_eq!(
        refusal("\"open"),
        "line 1, column 6: a string runs to the end of the text"
    );
    // A column counts characters, not bytes: the e with an accent is two bytes in UTF-8.
    assert_eq!(
        refusal("{\"caf\u{e9}\": x}"),
        "line 1, column 10: expected a value"
    );
}

/// **Bounded whatever the bytes**: 16 levels read, 17 refused; 4,096 values read, one more
/// refused.
#[test]
fn the_reader_is_bounded() {
    let deep = format!("{}{}", "[".repeat(json::DEEPEST), "]".repeat(json::DEEPEST));
    assert!(json::parse(&deep).is_ok());
    let deeper = format!(
        "{}{}",
        "[".repeat(json::DEEPEST + 1),
        "]".repeat(json::DEEPEST + 1)
    );
    assert!(refusal(&deeper).ends_with("nested too deeply for a config.json"));
    // The list is a value of its own: the list and 4,095 items are 4,096.
    let mut items = vec!["0"; json::MOST_VALUES - 1];
    assert!(json::parse(&format!("[{}]", items.join(","))).is_ok());
    items.push("0");
    assert!(
        refusal(&format!("[{}]", items.join(","))).ends_with("too many values for a config.json")
    );
}

/// **Escapes read, and written back to plain ASCII**: a character beyond ASCII as `\u` and four
/// digits, one beyond the first 65,536 as a surrogate pair, as JSON writes them.
#[test]
fn escapes_are_read_and_written_as_plain_ascii() {
    assert_eq!(
        parsed("\"caf\\u00e9 \\ud83d\\ude00 \\\"a\\\" \\\\ \\/ \\b\\f\\n\\r\\t\""),
        Json::Text("caf\u{e9} \u{1f600} \"a\" \\ / \u{8}\u{c}\n\r\t".to_string())
    );
    assert_eq!(
        json::quoted("caf\u{e9} \u{1f600} \"a\" \\ \n\r\t\u{1}"),
        "\"caf\\u00e9 \\ud83d\\ude00 \\\"a\\\" \\\\ \\n\\r\\t\\u0001\""
    );
    assert!(refusal("\"\\ud83d\"").ends_with("half of a surrogate pair"));
    assert!(refusal("\"\\ude00\"").ends_with("half of a surrogate pair"));
    assert!(refusal("\"\\x\"").contains("an unknown escape"));
    assert!(refusal("\"\\u12\"").ends_with("expected four hexadecimal digits after \\u"));
    // Characters beyond ASCII written as they are read back as they were.
    let text = "{\"name\": \"caf\u{e9}\"}";
    let rendered = json::render(&object(text));
    assert_eq!(rendered, "{\"name\": \"caf\\u00e9\"}\n");
    assert_eq!(object(&rendered), object(text));
}

#[test]
fn a_number_is_what_rfc_8259_calls_one() {
    for number in [
        "0", "-0", "7", "-12", "12.5", "12.5e3", "-12.5E+3", "1e-7", "0.000",
    ] {
        assert!(json::is_number(number), "{number}");
    }
    for not in [
        "", "-", "01", "1.", ".5", "+1", "1e", "1e+", "0x10", "NaN", "inf", "1 ", " 1", "1,5",
    ] {
        assert!(!json::is_number(not), "{not:?}");
    }
    assert_eq!(json::number("3000"), Json::Number("3000".to_string()));
}

/// **A name given twice**: the last value counts, in the first one's place, as most readers do.
#[test]
fn a_name_given_twice_keeps_the_last_value_in_the_first_place() {
    let members = object("{\"a\": 1, \"b\": 2, \"a\": 3}");
    assert_eq!(names(&members), ["a", "b"]);
    assert_eq!(json::member(&members, "a"), Some(&json::number("3")));
}

/// **What `parse` keeps of a text's members of these names**: its top-level object's members of
/// those names, in their order; `None` for a value that is not an object; its mistake as it is.
fn kept_by_parse(text: &str, names: &[&str]) -> Result<Option<Vec<(String, Json)>>, String> {
    match json::parse(text) {
        Ok(Json::Object(members)) => {
            let mut kept = Vec::new();
            for (name, value) in members {
                if names.contains(&name.as_str()) {
                    kept.push((name, value));
                }
            }
            Ok(Some(kept))
        }
        Ok(_) => Ok(None),
        Err(why) => Err(why),
    }
}

/// **`parse_members` reads as `parse` reads**: the same members of the names asked for, a name
/// given twice its last value, `None` for a value that is not an object, and every mistake in a
/// member it reads through the same words at the same place -- a comma too many, an escape, half
/// a surrogate pair, a control character, a number, a word, a colon, a name, text after the end
/// -- and the same bounds, a level or a value past them inside a member read through.
#[test]
fn parse_members_reads_as_parse_does() {
    let names = ["a", "c"];
    let deep = |levels: usize| {
        format!(
            "{{\"skip\": {}{}, \"a\": 1}}",
            "[".repeat(levels),
            "]".repeat(levels)
        )
    };
    // The object and the list are two values of their own.
    let many = |zeros: usize| format!("{{\"skip\": [{}], \"a\": 1}}", vec!["0"; zeros].join(","));
    let mut texts = vec![
        "{\"a\": 1, \"b\": {\"x\": [1, 2, {\"y\": \"z\"}]}, \"c\": \"t\\u00e9\", \"a\": [3]}"
            .to_string(),
        "{\"b\": \"\\ud83d\\ude00 \\\" \\\\ \\/ \\b\\f\\n\\r\\t\", \"c\": {\"a\": 9}}".to_string(),
        "{}".to_string(),
        " { \"a\" : true , \"skip\" : null } ".to_string(),
        "[1, {\"a\": 2}]".to_string(),
        "\"a\"".to_string(),
        "-12.5e3".to_string(),
        "null".to_string(),
    ];
    let mistakes = [
        "{\"skip\": {\"a\": 1,}, \"a\": 1}",
        "{\"skip\": \"\\x\", \"a\": 1}",
        "{\"skip\": \"\\ud83d\", \"a\": 1}",
        "{\"skip\": \"\\ude00\"}",
        "{\"skip\": \"\\u12\"}",
        "{\"skip\": \"two\nlines\"}",
        "{\"skip\": 01}",
        "{\"skip\": 1.}",
        "{\"skip\": -}",
        "{\"skip\": 1e+}",
        "{\"skip\": tru}",
        "{\"skip\": [1 2]}",
        "{\"skip\": {\"k\" 1}}",
        "{\"skip\": {1: 2}}",
        "{\"skip\": \"open",
        "{\"skip\": [",
        "{\"a\": 1} x",
        "{\"a\": 1,}",
        "[1, 2,]",
        "",
    ];
    for text in mistakes {
        texts.push(text.to_string());
    }
    for levels in [json::DEEPEST - 1, json::DEEPEST] {
        texts.push(deep(levels));
    }
    for zeros in [json::MOST_VALUES - 3, json::MOST_VALUES - 2] {
        texts.push(many(zeros));
    }
    let mut refused = 0;
    for text in &texts {
        let expected = kept_by_parse(text, &names);
        if expected.is_err() {
            refused += 1;
        }
        assert_eq!(
            json::parse_members(text, &names, usize::MAX),
            expected,
            "{text}"
        );
    }
    // Every mistake, the level past the deepest and the value past the most are refused.
    assert_eq!(refused, mistakes.len() + 2);
    assert_eq!(
        json::parse_members(&texts[0], &names, usize::MAX),
        Ok(Some(vec![
            ("a".to_string(), parsed("[3]")),
            ("c".to_string(), Json::Text("t\u{e9}".to_string()))
        ]))
    );
}

/// **`parse_members` keeps at most so many values**: every value of the members kept counted, an
/// object's and a list's own among them and a name given twice each time; the bound reached is
/// read, one value past it refused at the start of the member that passes it, with nothing of
/// that member copied; and a mistake inside a member past the bound is the mistake, as `parse`
/// words it, not the bound.
#[test]
fn parse_members_keeps_at_most_so_many_values() {
    let names = ["a", "c"];
    // `a` holds four values, the list and its three zeros, `c` one; `skip` is read through and
    // never counted against the bound.
    let text = "{\"a\": [0,0,0], \"skip\": [0,0,0,0,0,0], \"c\": 1}";
    assert_eq!(
        json::parse_members(text, &names, 5),
        Ok(Some(vec![
            ("a".to_string(), parsed("[0,0,0]")),
            ("c".to_string(), parsed("1"))
        ]))
    );
    // A single-line text's column is its byte's place, counted from 1.
    let at_c = text.rfind('1').map(|place| place + 1);
    assert_eq!(
        json::parse_members(text, &names, 4),
        Err(format!(
            "line 1, column {}: kept members hold more than 4 values",
            at_c.unwrap_or(0)
        ))
    );
    let at_a = text.find('[').map(|place| place + 1);
    assert_eq!(
        json::parse_members(text, &names, 3),
        Err(format!(
            "line 1, column {}: kept members hold more than 3 values",
            at_a.unwrap_or(0)
        ))
    );

    // A name given twice: both of its values counted, the last one kept.
    let twice = "{\"a\": [0,0], \"a\": 1}";
    assert_eq!(
        json::parse_members(twice, &names, 4),
        Ok(Some(vec![("a".to_string(), parsed("1"))]))
    );
    assert!(json::parse_members(twice, &names, 3).is_err());

    // A mistake inside a kept member is said as `parse` says it, past the bound or not.
    let broken = "{\"a\": [0, 0, 0, tru]}";
    for most in [1, usize::MAX] {
        assert_eq!(
            json::parse_members(broken, &names, most),
            Err(json::parse(broken).err().unwrap_or_default())
        );
    }
}

/// **Members by name**: found, set in place, put after another, made when missing.
#[test]
fn members_are_found_set_and_made_by_name() {
    let mut members = object("{\"a\": 1, \"b\": 2}");
    assert_eq!(json::position(&members, "b"), Some(1));
    assert_eq!(json::position(&members, "c"), None);
    assert_eq!(json::member(&members, "c"), None);

    // In place when there, after `after` when not, at the start for `None`, at the end when
    // `after` is missing too.
    json::upsert(&mut members, "a", json::number("10"), None);
    json::upsert(&mut members, "after_a", json::number("11"), Some("a"));
    json::upsert(&mut members, "first", json::number("0"), None);
    json::upsert(
        &mut members,
        "last",
        json::number("99"),
        Some("no_such_member"),
    );
    assert_eq!(names(&members), ["first", "a", "after_a", "b", "last"]);
    assert_eq!(json::member(&members, "a"), Some(&json::number("10")));

    // An object member made where asked, then filled in place.
    match json::object_member(&mut members, "made_first", Place::First) {
        Some(inner) => inner.push(("x".to_string(), Json::Bool(true))),
        None => panic!("made"),
    }
    match json::object_member(&mut members, "made_last", Place::Last) {
        Some(inner) => assert!(inner.is_empty()),
        None => panic!("made"),
    }
    assert_eq!(
        names(&members),
        [
            "made_first",
            "first",
            "a",
            "after_a",
            "b",
            "last",
            "made_last"
        ]
    );
    assert_eq!(
        json::member(&members, "made_first"),
        Some(&Json::Object(vec![("x".to_string(), Json::Bool(true))]))
    );
    // A member that is not an object is left as it is.
    assert_eq!(json::object_member(&mut members, "a", Place::Last), None);
    assert_eq!(json::member(&members, "a"), Some(&json::number("10")));
}

// --- an experiment's members ------------------------------------------------------------------

/// **The example run's members**, a stop by the watch, an arming that failed and a speed refused
/// among its stops, the board's clock set by a page, and one resumption after a reset.
fn the_examples_members(dry_run: bool) -> ExperimentMembers {
    let mut setup = fixtures::the_100_mm_example();
    setup.dry_run = dry_run;
    setup.description = "PLA, \"first print\", 0.2 mm layers".to_string();
    setup.room_temperature_c = Some(21.5);
    setup.base = Some("2026-12-01_0930_base".to_string());
    let stopped = StopRecord {
        why: WaitReason::Stopped(Stop {
            time_us: 296_512_340,
            reason: StopReason::Watch(WatchRule::Thrust),
            value: "-48".to_string(),
        }),
        sweep: Some(2),
        attempt: Some(1),
        leg: Some(Leg::Up),
        point: Some(11),
        inspected_us: Some(400_000_000),
    };
    let not_armed = StopRecord {
        why: WaitReason::NotArmed {
            time_us: 410_000_000,
            code: "esc_silent".to_string(),
        },
        sweep: Some(2),
        attempt: Some(2),
        leg: None,
        point: None,
        inspected_us: None,
    };
    let speed_refused = StopRecord {
        why: WaitReason::SpeedRefused {
            time_us: 12_000_000,
            code: "above_speed_cap".to_string(),
        },
        sweep: Some(2),
        attempt: Some(2),
        leg: Some(Leg::Up),
        point: Some(3),
        inspected_us: None,
    };
    ExperimentMembers {
        id: "2026-12-06_1510_p08a".to_string(),
        setup,
        state: ConfigState::Running,
        firmware: "0.12.0".to_string(),
        room_temperature_c: Some(21.5),
        started: "2026-12-06T15:10:00+01:00".to_string(),
        finished: None,
        clock: Some(Clock {
            set_time_us: 2_000_000,
            unix_ms: 1_796_566_056_500,
            utc_offset_min: 60,
            by: "browser1".to_string(),
        }),
        // A reset in sweep 2's first attempt, resumed as its second the next day.
        resumptions: vec![Resumption {
            time_us: 3_400_000,
            sweep: 2,
            attempt: 2,
            stops: 1,
            clock: Some(Clock {
                set_time_us: 1_900_000,
                unix_ms: 1_796_652_456_500,
                utc_offset_min: 60,
                by: "browser2".to_string(),
            }),
        }],
        supply: Supply {
            voltage_mv: Some(8986),
            setting_v: Some(9),
            start_mv: Some(8986),
            end_mv: None,
        },
        weighed_mass_g: Some(3.021),
        strength_limit_rpm: Some(14_853.07),
        speed_cap_rpm: 14_420.0,
        stops: vec![stopped, not_armed, speed_refused],
        progress: Progress {
            silence_kept: true,
            silence_after_kept: false,
            sweeps_done: 1,
            sweep: 2,
            attempt: 2,
            recordings: 26,
        },
        sensors: Sensors {
            wake_sensor: Some("SDP810-500Pa".to_string()),
            wake_scale: Some(60),
            vibration_sensor: None,
            vibration_scale: None,
            room_sensors: vec!["BMP280".to_string(), "SHT45".to_string()],
            room_temperature_from: Some("SHT45".to_string()),
        },
        microphones: vec![Position::Top, Position::Bottom],
        // A listen 41 s before Start that heard the bottom microphone alone, and the silence's
        // levels; the silence after not yet recorded.
        room_noise: RoomNoiseRecord {
            listen: Some(Listened {
                levels_dba: [None, None, Some(38.2)],
                age_s: 41,
            }),
            silence_dba: [Some(38.212), Some(36.904), None],
            silence_after_dba: [None; 3],
            floor_dba: [None; 3],
        },
    }
}

/// **The device's keys** an experiment's config.json starts with, members a person added among
/// them.
fn the_devices_keys() -> Vec<(String, Json)> {
    object(
        "{\"parameters\": {\"pole_pairs\": 7, \"kv\": 2900, \"kv_source\": \"nominal\", \
         \"added_by_hand\": true}, \"microphone_buses\": {\"top\": 1, \"plane\": 0, \"bottom\": 2}, \
         \"stand\": {\"modes_hz\": [212.5, 498], \"vibration_axes\": \"-x,y,-z\"}, \"note\": \"kept\"}",
    )
}

/// The experiment's config.json as the firmware writes it: the device's keys, then each of the
/// experiment's members set after the last.
fn the_experiments_file(members: &ExperimentMembers) -> String {
    let mut top = the_devices_keys();
    for (key, value) in json::experiment_members(members) {
        // The name is copied out of `top` first: `upsert` changes `top`, which Rust allows only
        // while nothing else borrows from it.
        let last = match top.last() {
            Some((name, _)) => name.clone(),
            None => String::new(),
        };
        json::upsert(&mut top, &key, value, Some(&last));
    }
    json::render(&top)
}

/// **protocol.md's members, and those proposed beside them**, in the order written:
/// `dry_run` after `state`, `room_temperature_from` after `room_temperature_c`, `resumptions` after
/// `clock`, `vibration` after `sweep`, `progress` after `base`, `microphones` and `room_noise` last.
#[test]
fn the_experiments_members_are_protocols_and_those_proposed() {
    let members = json::experiment_members(&the_examples_members(false));
    assert_eq!(
        names(&members),
        [
            "kind",
            "direction",
            "id",
            "name",
            "state",
            "dry_run",
            "firmware",
            "description",
            "room_temperature_c",
            "room_temperature_from",
            "started",
            "finished",
            "clock",
            "resumptions",
            "supply",
            "propeller",
            "sweep",
            "vibration",
            "base",
            "progress",
            "stops",
            "wake_sensor",
            "wake_scale",
            "vibration_sensor",
            "vibration_scale",
            "room_sensors",
            "microphones",
            "room_noise",
        ]
    );
}

/// **Written, then read back**, through the file's text, the device's keys and a member a person
/// added around them: Retry by id gets the run it left.
#[test]
fn the_experiments_members_are_written_and_read_back() {
    for dry_run in [false, true] {
        let members = the_examples_members(dry_run);
        let text = the_experiments_file(&members);
        let read = match json::read_experiment(&object(&text)) {
            Ok(read) => read,
            Err(why) => panic!("{why}\n{text}"),
        };
        assert_eq!(read, members, "{text}");
    }
}

/// **A setup with nothing optional**: a baseline, no clock, no stops, no sensors, every
/// optional value `null` and read back as none.
#[test]
fn a_bare_baselines_members_are_read_back() {
    let mut members = the_examples_members(false);
    members.setup.kind = Kind::Baseline;
    members.setup.propeller.id = String::new();
    members.setup.propeller.diameter_mm = None;
    members.setup.propeller.blades = None;
    members.setup.propeller.material = String::new();
    members.setup.points.down_offset_rpm = None;
    members.setup.base = None;
    members.setup.room_temperature_c = None;
    members.room_temperature_c = None;
    members.clock = None;
    members.resumptions = Vec::new();
    members.progress.silence_kept = false;
    members.supply = Supply::default();
    members.weighed_mass_g = None;
    members.strength_limit_rpm = None;
    members.stops = Vec::new();
    members.sensors = Sensors::default();
    members.microphones = Vec::new();
    members.room_noise = RoomNoiseRecord::default();
    members.state = ConfigState::Interrupted;
    members.finished = Some("2026-12-06T15:40:12+01:00".to_string());
    let text = the_experiments_file(&members);
    assert!(text.contains("\"clock\": null"), "{text}");
    assert!(text.contains("\"resumptions\": []"), "{text}");
    assert!(text.contains("\"silence_kept\": \"no\""), "{text}");
    assert!(text.contains("\"down_offset_rpm\": null"), "{text}");
    // The room's noise with nothing known: every level `null`, and no listen.
    assert!(text.contains("\"listen_age_s\": null"), "{text}");
    for key in [
        "listen_dba",
        "silence_dba",
        "silence_after_dba",
        "floor_dba",
    ] {
        let nothing = format!("\"{key}\": {{\"top\": null, \"plane\": null, \"bottom\": null}}");
        assert!(text.contains(&nothing), "{key}: {text}");
    }
    assert_eq!(json::read_experiment(&object(&text)), Ok(members));
}

/// **A config.json written before the silence after and the room's noise** has neither
/// `progress.silence_after_kept` nor `room_noise`: it reads as no silence after kept and nothing
/// known of the room, so that an older interrupted run still resumes. A `room_noise` with some of
/// its members reads the others as nothing known.
#[test]
fn an_older_config_json_reads_the_silence_after_as_not_kept() {
    let mut members = the_examples_members(false);
    members.progress.silence_after_kept = true;
    let mut top = object(&the_experiments_file(&members));
    match json::position(&top, "room_noise") {
        Some(index) => {
            top.remove(index);
        }
        None => panic!("no room_noise"),
    }
    let progress = inside(&mut top, "progress");
    match json::position(progress, "silence_after_kept") {
        Some(index) => {
            progress.remove(index);
        }
        None => panic!("no silence_after_kept"),
    }
    let read = match json::read_experiment(&top) {
        Ok(read) => read,
        Err(why) => panic!("{why}"),
    };
    assert!(!read.progress.silence_after_kept);
    assert_eq!(read.room_noise, RoomNoiseRecord::default());
    assert_eq!(read.progress.sweeps_done, members.progress.sweeps_done);

    let some = changed(|top| {
        json::upsert(
            top,
            "room_noise",
            parsed("{\"silence_dba\": {\"top\": 40.5, \"plane\": null, \"bottom\": 41}}"),
            None,
        )
    });
    match some {
        Ok(read) => assert_eq!(
            read.room_noise,
            RoomNoiseRecord {
                silence_dba: [Some(40.5), None, Some(41.0)],
                ..RoomNoiseRecord::default()
            }
        ),
        Err(why) => panic!("{why}"),
    }
}

/// **The supply's member**: the experiment's voltage first, in whole millivolts, then its label,
/// the setting, and the voltages at the start and the end. **A config.json written before the
/// experiment's voltage was kept** has no `voltage_mv`: it reads as none, its `setting_v` kept,
/// and the setting × 1000 stands in for the voltage (`supply::kept_voltage_mv`), so that an older
/// interrupted run still resumes. A `voltage_mv` that is there must be a whole number or `null`.
#[test]
fn the_supplys_voltage_is_kept_and_an_older_file_reads_it_as_none() {
    let members = the_examples_members(false);
    let written = json::experiment_members(&members);
    match json::member(&written, "supply") {
        Some(supply) => assert_eq!(
            json::compact(supply),
            "{\"voltage_mv\": 8986, \"setting_v\": 9, \"start_mv\": 8986, \"end_mv\": null}"
        ),
        None => panic!("no supply"),
    }

    let older = changed(|top| {
        let supply = inside(top, "supply");
        match json::position(supply, "voltage_mv") {
            Some(index) => {
                supply.remove(index);
            }
            None => panic!("no voltage_mv"),
        }
    });
    let read = match older {
        Ok(read) => read,
        Err(why) => panic!("{why}"),
    };
    assert_eq!(
        read.supply,
        Supply {
            voltage_mv: None,
            ..members.supply
        }
    );
    assert_eq!(
        supply::kept_voltage_mv(read.supply.voltage_mv, read.supply.setting_v),
        Some(9_000.0)
    );

    // Near no setting: the voltage kept, the label `null`.
    let near_none = changed(|top| {
        let supply = inside(top, "supply");
        json::upsert(supply, "voltage_mv", json::number("10500"), None);
        json::upsert(supply, "setting_v", Json::Null, None);
    });
    match near_none {
        Ok(read) => {
            assert_eq!(read.supply.voltage_mv, Some(10_500));
            assert_eq!(read.supply.setting_v, None);
        }
        Err(why) => panic!("{why}"),
    }

    let not_whole = changed(|top| {
        json::upsert(
            inside(top, "supply"),
            "voltage_mv",
            json::number("8986.5"),
            None,
        )
    });
    assert_eq!(
        not_whole,
        Err("config.json's supply.voltage_mv is 8986.5, not a whole number from 0".to_string())
    );
}

/// **The room's levels to their decimals**: each silence's and their floor to 0.001 dB, as
/// points.csv prints a level; a listen's to 0.1 dB, as its reply gave them; a value that is not a
/// number as `null`; a listen that heard no microphone still has its age.
#[test]
fn the_silences_levels_are_kept_to_a_thousandth() {
    let mut members = the_examples_members(false);
    members.room_noise = RoomNoiseRecord {
        listen: Some(Listened {
            levels_dba: [None; 3],
            age_s: 0,
        }),
        silence_dba: [Some(38.2124), None, Some(f64::NAN)],
        silence_after_dba: [Some(38.2126), None, None],
        floor_dba: [Some(40.0), None, None],
    };
    let written = json::experiment_members(&members);
    let room_noise = match json::member(&written, "room_noise") {
        Some(value) => json::compact(value),
        None => panic!("no room_noise"),
    };
    assert_eq!(
        room_noise,
        "{\"listen_dba\": {\"top\": null, \"plane\": null, \"bottom\": null}, \"listen_age_s\": 0, \
         \"silence_dba\": {\"top\": 38.212, \"plane\": null, \"bottom\": null}, \
         \"silence_after_dba\": {\"top\": 38.213, \"plane\": null, \"bottom\": null}, \
         \"floor_dba\": {\"top\": 40.000, \"plane\": null, \"bottom\": null}}"
    );
    members.room_noise.listen = Some(Listened {
        levels_dba: [Some(38.24), None, Some(36.96)],
        age_s: 41,
    });
    let written = json::experiment_members(&members);
    match json::member(&written, "room_noise") {
        Some(Json::Object(room_noise)) => match json::member(room_noise, "listen_dba") {
            Some(listen_dba) => assert_eq!(
                json::compact(listen_dba),
                "{\"top\": 38.2, \"plane\": null, \"bottom\": 37.0}"
            ),
            None => panic!("no listen_dba"),
        },
        other => panic!("room_noise is {other:?}"),
    }
    // Read back, the listen with no level heard keeps its age.
    let mut quiet = the_examples_members(false);
    quiet.room_noise.listen = Some(Listened {
        levels_dba: [None; 3],
        age_s: 7,
    });
    let text = the_experiments_file(&quiet);
    assert_eq!(json::read_experiment(&object(&text)), Ok(quiet));
}

/// **The spin direction is written and read back**, and a config.json from before it was a
/// setting, with no `direction`, reads as the ESC's own, `normal`; a word that is neither is
/// refused, naming the member.
#[test]
fn the_direction_is_read_back_and_a_file_without_one_is_normal() {
    let mut members = the_examples_members(false);
    members.setup.direction = Direction::Reversed;
    let text = the_experiments_file(&members);
    assert!(text.contains("\"direction\": \"reversed\""), "{text}");
    assert_eq!(json::read_experiment(&object(&text)), Ok(members.clone()));

    let older: Vec<(String, Json)> = object(&text)
        .into_iter()
        .filter(|(name, _)| name != "direction")
        .collect();
    let read = json::read_experiment(&older).unwrap();
    assert_eq!(read.setup.direction, Direction::Normal);

    let odd = text.replace("\"direction\": \"reversed\"", "\"direction\": \"sideways\"");
    let refused = json::read_experiment(&object(&odd)).unwrap_err();
    assert!(refused.contains("direction"), "{refused}");
}

/// **The zero at the top's turn is written in the sweep and read back**, `"top_turn_zero":
/// "yes"` or `"no"`; a config.json from before it was a choice, which zeroed at every turn, has
/// none and reads as yes; a word that is neither is refused, naming the member.
#[test]
fn the_zero_at_the_turn_is_read_back_and_a_file_without_one_has_it() {
    for (zero, word) in [(true, "yes"), (false, "no")] {
        let mut members = the_examples_members(false);
        members.setup.top_turn_zero = zero;
        let text = the_experiments_file(&members);
        assert!(
            text.contains(&format!("\"top_turn_zero\": \"{word}\"")),
            "{text}"
        );
        assert_eq!(json::read_experiment(&object(&text)), Ok(members.clone()));
    }

    let older = changed(|top| {
        let sweep = inside(top, "sweep");
        let index = match json::position(sweep, "top_turn_zero") {
            Some(index) => index,
            None => panic!("no top_turn_zero"),
        };
        sweep.remove(index);
    });
    match older {
        Ok(read) => assert!(read.setup.top_turn_zero),
        Err(why) => panic!("{why}"),
    }

    for odd in [
        Json::Text("maybe".to_string()),
        Json::Bool(false),
        Json::Null,
    ] {
        let refused = changed(|top| {
            json::upsert(inside(top, "sweep"), "top_turn_zero", odd, None);
        });
        match refused {
            Err(why) => assert!(why.contains("sweep.top_turn_zero"), "{why}"),
            Ok(_) => panic!("an odd top_turn_zero was read"),
        }
    }
}

/// **The vibration's watch and ceiling are the experiment's own, written and read back**, in
/// their member `vibration` under the draft's names; a config.json from before them, whose run
/// had neither, reads as both off, its floor the default; a number out of the draft's range, or
/// not a number, is refused, naming the member.
#[test]
fn the_vibration_s_three_are_read_back_and_a_file_without_them_has_them_off() {
    let mut members = the_examples_members(false);
    members.setup.vibration = VibrationLimits {
        watch_percent: 137.5,
        watch_floor_g: 0.25,
        limit_g: 15.5,
    };
    let written = json::experiment_members(&members);
    match json::member(&written, "vibration") {
        Some(value) => assert_eq!(
            json::compact(value),
            "{\"watch_vibration_percent\": 137.5, \"watch_vibration_floor_g\": 0.25, \
             \"vibration_limit_g\": 15.5}"
        ),
        None => panic!("no vibration"),
    }
    let text = the_experiments_file(&members);
    assert_eq!(json::read_experiment(&object(&text)), Ok(members.clone()));

    let older = changed(|top| {
        let index = match json::position(top, "vibration") {
            Some(index) => index,
            None => panic!("no vibration"),
        };
        top.remove(index);
    });
    match older {
        Ok(read) => assert_eq!(
            read.setup.vibration,
            VibrationLimits {
                watch_percent: 0.0,
                watch_floor_g: 1.0,
                limit_g: 0.0,
            }
        ),
        Err(why) => panic!("{why}"),
    }

    for (key, odd) in [
        ("vibration_limit_g", json::number("17")),
        ("watch_vibration_percent", json::number("-5")),
        ("watch_vibration_floor_g", Json::Text("1".to_string())),
        ("vibration_limit_g", Json::Null),
    ] {
        let refused = changed(|top| {
            json::upsert(inside(top, "vibration"), key, odd, None);
        });
        match refused {
            Err(why) => assert!(why.contains(&format!("vibration.{key}")), "{why}"),
            Ok(_) => panic!("an odd {key} was read"),
        }
    }
}

/// **A dry run's config.json says so**, `"dry_run": "yes"`, so that its folder is never taken
/// for data.
#[test]
fn a_dry_runs_config_says_so() {
    for (dry_run, word) in [(true, "yes"), (false, "no")] {
        let members = json::experiment_members(&the_examples_members(dry_run));
        assert_eq!(
            json::member(&members, "dry_run"),
            Some(&Json::Text(word.to_string()))
        );
    }
}

/// **Numbers as the shortest text that reads back as the same number**; the weighed mass to
/// 0.001 g; none as `null`.
#[test]
fn the_numbers_are_written_as_they_were_set() {
    let members = json::experiment_members(&the_examples_members(false));
    let sweep = match json::member(&members, "sweep") {
        Some(Json::Object(sweep)) => sweep.clone(),
        other => panic!("sweep is {other:?}"),
    };
    assert_eq!(
        json::compact(&Json::Object(sweep)),
        "{\"start_rpm\": 3000, \"top_rpm\": 14000, \"step_up_rpm\": 1000, \"step_down_rpm\": \
         1000, \"down_offset_rpm\": 500, \"dwell_s\": 10, \"sweeps\": 1, \"top_turn_zero\": \
         \"yes\", \"speed_cap_rpm\": 14420, \"points_from\": null}"
    );
    let propeller = match json::member(&members, "propeller") {
        Some(value) => json::compact(value),
        None => panic!("no propeller"),
    };
    assert_eq!(
        propeller,
        "{\"id\": \"p08a\", \"diameter_mm\": 100, \"blades\": 2, \"mass_g\": null, \"material\": \
         \"PLA\", \"layer_strength_mpa\": null, \"density_g_cm3\": null, \"weighed_mass_g\": \
         3.021, \"strength_limit_rpm\": 14853.07}"
    );
    let mut heavier = the_examples_members(false);
    heavier.weighed_mass_g = Some(3.021_49);
    let written = json::experiment_members(&heavier);
    match json::member(&written, "propeller") {
        Some(Json::Object(propeller)) => assert_eq!(
            json::member(propeller, "weighed_mass_g"),
            Some(&json::number("3.021"))
        ),
        other => panic!("propeller is {other:?}"),
    }
}

/// **The stops**: each with the same members, a failed arming's reason `not_armed`, a refused
/// speed's `speed_refused`, each with motor.rs's answer as its value.
#[test]
fn the_stops_are_written_with_their_reasons() {
    let members = json::experiment_members(&the_examples_members(false));
    let stops = match json::member(&members, "stops") {
        Some(value) => json::compact(value),
        None => panic!("no stops"),
    };
    assert_eq!(
        stops,
        "[{\"time_us\": 296512340, \"reason\": \"watch_thrust\", \"value\": \"-48\", \"sweep\": 2, \
         \"attempt\": 1, \"leg\": \"up\", \"point\": 11, \"inspected_us\": 400000000}, \
         {\"time_us\": 410000000, \"reason\": \"not_armed\", \"value\": \"esc_silent\", \
         \"sweep\": 2, \"attempt\": 2, \"leg\": null, \"point\": null, \"inspected_us\": null}, \
         {\"time_us\": 12000000, \"reason\": \"speed_refused\", \"value\": \"above_speed_cap\", \
         \"sweep\": 2, \"attempt\": 2, \"leg\": \"up\", \"point\": 3, \"inspected_us\": null}]"
    );
}

/// **Each resumption after a reset, in order, with its boot's clock** (proposed beside
/// protocol.md's one `clock`): where the resumed run began, and when, in the new boot's
/// microseconds; `progress` says whether each silence was kept.
#[test]
fn the_resumptions_and_the_progress_are_written() {
    let members = json::experiment_members(&the_examples_members(false));
    let resumptions = match json::member(&members, "resumptions") {
        Some(value) => json::compact(value),
        None => panic!("no resumptions"),
    };
    assert_eq!(
        resumptions,
        "[{\"time_us\": 3400000, \"sweep\": 2, \"attempt\": 2, \"stops\": 1, \"clock\": \
         {\"set_time_us\": 1900000, \"unix_ms\": 1796652456500, \"utc_offset_min\": 60, \"by\": \
         \"browser2\"}}]"
    );
    let progress = match json::member(&members, "progress") {
        Some(value) => json::compact(value),
        None => panic!("no progress"),
    };
    assert_eq!(
        progress,
        "{\"silence_kept\": \"yes\", \"silence_after_kept\": \"no\", \"sweeps_done\": 1, \
         \"sweep\": 2, \"attempt\": 2, \"recordings\": 26}"
    );
}

/// **The room's temperature, one member** (protocol.md, "config.json"): the measured one, or
/// the one typed at setup when none was measured.
#[test]
fn the_room_temperature_is_the_measured_one_or_the_typed_one() {
    let mut members = the_examples_members(false);
    members.setup.room_temperature_c = Some(22.0);
    members.room_temperature_c = Some(21.25);
    let written = json::experiment_members(&members);
    assert_eq!(
        json::member(&written, "room_temperature_c"),
        Some(&json::number("21.25"))
    );
    members.room_temperature_c = None;
    let written = json::experiment_members(&members);
    assert_eq!(
        json::member(&written, "room_temperature_c"),
        Some(&json::number("22"))
    );
}

/// **The part the room's temperature came from**, beside it: the SHT45 or, while it was silent at
/// Start, the BMP280, as Start found it; `typed` for the setup's typed one, which stands in only
/// without either; `null` with no temperature at all. Each is read back as written, so that Retry
/// by id writes the folder's own again, a typed one too; a file from a firmware before the member
/// reads as none.
#[test]
fn the_room_temperatures_part_is_written_beside_it() {
    let from = |written: &[(String, Json)]| json::member(written, "room_temperature_from").cloned();
    let mut members = the_examples_members(false);
    members.room_temperature_c = Some(21.25);
    for part in ["SHT45", "BMP280"] {
        members.sensors.room_temperature_from = Some(part.to_string());
        let written = json::experiment_members(&members);
        assert_eq!(from(&written), Some(Json::Text(part.to_string())));
        let text = the_experiments_file(&members);
        let read = json::read_experiment(&object(&text)).expect("read back");
        assert_eq!(read.sensors, members.sensors);
        assert_eq!(read.room_temperature_c, Some(21.25));
    }
    // Typed: none measured, so the setup's stands in, and the part is the word `typed`.
    members.room_temperature_c = None;
    members.sensors.room_temperature_from = None;
    members.setup.room_temperature_c = Some(22.0);
    let written = json::experiment_members(&members);
    assert_eq!(from(&written), Some(Json::Text(json::TYPED.to_string())));
    assert_eq!(json::TYPED, "typed");
    // Read back, the one member is both the setup's and the measured one, and the part the word
    // read, so that the file is written again as it was.
    let text = the_experiments_file(&members);
    let read = json::read_experiment(&object(&text)).expect("read back");
    assert_eq!(read.room_temperature_c, Some(22.0));
    assert_eq!(
        read.sensors.room_temperature_from,
        Some("typed".to_string())
    );
    assert_eq!(
        json::render(&json::experiment_members(&read)),
        json::render(&json::experiment_members(&members))
    );
    // Neither measured nor typed: null.
    members.setup.room_temperature_c = None;
    let written = json::experiment_members(&members);
    assert_eq!(from(&written), Some(Json::Null));
    // A file without the member, as every firmware before it wrote: none, and the rest as it was.
    let without = changed(|top| {
        top.retain(|(name, _)| name != "room_temperature_from");
    })
    .expect("read without the member");
    assert_eq!(without.sensors.room_temperature_from, None);
    assert_eq!(without.room_temperature_c, Some(21.5));
}

/// The example's file with one change: `change` gets the experiment's members' tree to edit.
fn changed(change: impl FnOnce(&mut Vec<(String, Json)>)) -> Result<ExperimentMembers, String> {
    let mut top = object(&the_experiments_file(&the_examples_members(false)));
    change(&mut top);
    json::read_experiment(&top)
}

/// The members of object member `key`, to change one.
fn inside<'a>(top: &'a mut Vec<(String, Json)>, key: &str) -> &'a mut Vec<(String, Json)> {
    match json::object_member(top, key, Place::Last) {
        Some(inner) => inner,
        None => panic!("{key} is not an object"),
    }
}

/// **A member that is wrong is named**, so that whoever edited the file finds it.
#[test]
fn a_member_that_is_wrong_is_named() {
    let missing = changed(|top| {
        let index = match json::position(top, "sweep") {
            Some(index) => index,
            None => panic!("no sweep"),
        };
        top.remove(index);
    });
    assert_eq!(missing, Err("config.json has no sweep".to_string()));

    let kind = changed(|top| json::upsert(top, "kind", Json::Text("boat".to_string()), None));
    assert_eq!(
        kind,
        Err("config.json's kind is \"boat\", not propeller or baseline".to_string())
    );

    let dry_run = changed(|top| json::upsert(top, "dry_run", Json::Bool(true), None));
    assert_eq!(
        dry_run,
        Err("config.json's dry_run is not a string".to_string())
    );

    // A dwell the microphones' 30 s buffers cannot hold, as Retry by id would run it.
    let dwell =
        changed(|top| json::upsert(inside(top, "sweep"), "dwell_s", json::number("600"), None));
    assert_eq!(
        dwell,
        Err("config.json's sweep.dwell_s is 600, not 5 to 30".to_string())
    );

    let sweeps =
        changed(|top| json::upsert(inside(top, "sweep"), "sweeps", json::number("2.5"), None));
    assert_eq!(
        sweeps,
        Err("config.json's sweep.sweeps is 2.5, not a whole number from 0".to_string())
    );

    let top_rpm = changed(|top| json::upsert(inside(top, "sweep"), "top_rpm", Json::Null, None));
    assert_eq!(
        top_rpm,
        Err("config.json's sweep.top_rpm is null".to_string())
    );

    let huge =
        changed(|top| json::upsert(inside(top, "sweep"), "top_rpm", json::number("1e99"), None));
    assert_eq!(
        huge,
        Err("config.json's sweep.top_rpm is too large for a number here".to_string())
    );

    let progress = changed(|top| {
        json::upsert(
            inside(top, "progress"),
            "attempt",
            Json::Text("2".to_string()),
            None,
        )
    });
    assert_eq!(
        progress,
        Err("config.json's progress.attempt is not a whole number from 0 or null".to_string())
    );

    let clock = changed(|top| json::upsert(top, "clock", json::number("0"), None));
    assert_eq!(
        clock,
        Err("config.json's clock is not an object or null".to_string())
    );

    let silence = changed(|top| {
        json::upsert(
            inside(top, "progress"),
            "silence_kept",
            Json::Text("maybe".to_string()),
            None,
        )
    });
    assert_eq!(
        silence,
        Err("config.json's progress.silence_kept is \"maybe\", not yes or no".to_string())
    );

    // A member that may be missing must be right when it is there.
    let silence_after = changed(|top| {
        json::upsert(
            inside(top, "progress"),
            "silence_after_kept",
            Json::Text("maybe".to_string()),
            None,
        )
    });
    assert_eq!(
        silence_after,
        Err("config.json's progress.silence_after_kept is \"maybe\", not yes or no".to_string())
    );

    let room_noise = changed(|top| json::upsert(top, "room_noise", json::number("5"), None));
    assert_eq!(
        room_noise,
        Err("config.json's room_noise is not an object".to_string())
    );

    let silence_dba = changed(|top| {
        json::upsert(
            inside(top, "room_noise"),
            "silence_dba",
            json::number("5"),
            None,
        )
    });
    assert_eq!(
        silence_dba,
        Err("config.json's room_noise.silence_dba is not an object".to_string())
    );

    let level = changed(|top| {
        let floor = inside(inside(top, "room_noise"), "floor_dba");
        json::upsert(floor, "plane", Json::Text("quiet".to_string()), None)
    });
    assert_eq!(
        level,
        Err("config.json's room_noise.floor_dba.plane is not a number or null".to_string())
    );

    let position = changed(|top| {
        json::upsert(
            inside(top, "room_noise"),
            "silence_dba",
            parsed("{\"top\": 38.2}"),
            None,
        )
    });
    assert_eq!(
        position,
        Err("config.json has no room_noise.silence_dba.plane".to_string())
    );

    let loud = changed(|top| {
        let silence_after = inside(inside(top, "room_noise"), "silence_after_dba");
        json::upsert(silence_after, "top", json::number("1e999"), None)
    });
    assert_eq!(
        loud,
        Err(
            "config.json's room_noise.silence_after_dba.top is too large for a number here"
                .to_string()
        )
    );

    let age = changed(|top| {
        json::upsert(
            inside(top, "room_noise"),
            "listen_age_s",
            json::number("-1"),
            None,
        )
    });
    assert_eq!(
        age,
        Err("config.json's room_noise.listen_age_s is -1, not a whole number from 0".to_string())
    );

    let resumptions = changed(|top| json::upsert(top, "resumptions", Json::Null, None));
    assert_eq!(
        resumptions,
        Err("config.json's resumptions is not a list".to_string())
    );

    let resumed_clock = changed(|top| {
        json::upsert(
            top,
            "resumptions",
            parsed(
                "[{\"time_us\": 1, \"sweep\": 1, \"attempt\": 2, \"stops\": 0, \
                 \"clock\": {\"unix_ms\": 0}}]",
            ),
            None,
        )
    });
    assert_eq!(
        resumed_clock,
        Err("config.json has no resumptions.clock.set_time_us".to_string())
    );

    let microphone = changed(|top| {
        json::upsert(
            top,
            "microphones",
            Json::Array(vec![Json::Text("side".to_string())]),
            None,
        )
    });
    assert_eq!(
        microphone,
        Err("config.json's microphones holds \"side\", not top, plane or bottom".to_string())
    );

    let reason = changed(|top| {
        json::upsert(
            top,
            "stops",
            parsed(
                "[{\"time_us\": 1, \"reason\": \"bored\", \"value\": \"-\", \"sweep\": null, \
                 \"attempt\": null, \"leg\": null, \"point\": null, \"inspected_us\": null}]",
            ),
            None,
        )
    });
    assert_eq!(
        reason,
        Err(
            "config.json's stops.reason is \"bored\", not a stop's reason, not_armed or \
             speed_refused"
                .to_string()
        )
    );
}

/// **json.rs's interface, held still** (tests/types.rs says how): the reader, the writer, an
/// experiment's members. A signature whose answer borrows from an argument is written with
/// `for<'a>`; Clippy would have such a long type named with a `type` alias, but here it is spelled
/// out whole on purpose, as the signature it holds still.
#[test]
#[allow(clippy::type_complexity)]
fn json_keeps_its_signatures() {
    use experiment::json::{ExperimentMembers, Place, Resumption, Sensors, Supply};
    let _: [usize; 3] = [json::MOST_VALUES, json::DEEPEST, json::LINE_WIDTH];
    let _: fn(&str) -> Result<Json, String> = json::parse;
    let _: fn(&str, &[&str], usize) -> Result<Option<Vec<(String, Json)>>, String> =
        json::parse_members;
    let _: fn(&str) -> bool = json::is_number;
    let _: fn(&str) -> Json = json::number;
    let _: for<'a, 'b> fn(&'a [(String, Json)], &'b str) -> Option<&'a Json> = json::member;
    let _: fn(&[(String, Json)], &str) -> Option<usize> = json::position;
    let _: for<'a, 'b, 'c> fn(&'a mut Vec<(String, Json)>, &'b str, Json, Option<&'c str>) =
        json::upsert;
    let _: for<'a, 'b> fn(
        &'a mut Vec<(String, Json)>,
        &'b str,
        Place,
    ) -> Option<&'a mut Vec<(String, Json)>> = json::object_member;
    let _: fn(&[(String, Json)]) -> String = json::render;
    let _: fn(&Json) -> String = json::compact;
    let _: fn(&str) -> String = json::quoted;
    let _: fn(&ExperimentMembers) -> Vec<(String, Json)> = json::experiment_members;
    let _: fn(&[(String, Json)]) -> Result<ExperimentMembers, String> = json::read_experiment;
    let clock = Clock {
        set_time_us: 1_000_000i64,
        unix_ms: 1_796_000_000_000i64,
        utc_offset_min: 60i32,
        by: "browser1".to_string(),
    };
    let _ = ExperimentMembers {
        id: "2026-12-06_1510_p08a".to_string(),
        setup: fixtures::the_100_mm_example(),
        state: ConfigState::Running,
        firmware: String::new(),
        room_temperature_c: Some(21.5f32),
        started: String::new(),
        finished: None,
        clock: Some(clock.clone()),
        resumptions: vec![Resumption {
            time_us: 5_000i64,
            sweep: 1u32,
            attempt: 2u32,
            stops: 0u32,
            clock: Some(clock),
        }],
        supply: Supply {
            voltage_mv: Some(8986u32),
            setting_v: Some(9u32),
            start_mv: Some(8986u32),
            end_mv: None,
        },
        weighed_mass_g: Some(3f64),
        strength_limit_rpm: Some(14_853f32),
        speed_cap_rpm: 14_420f32,
        stops: Vec::<StopRecord>::new(),
        progress: Progress {
            silence_kept: true,
            silence_after_kept: false,
            sweeps_done: 0u32,
            sweep: 1u32,
            attempt: 1u32,
            recordings: 1u32,
        },
        sensors: Sensors {
            wake_sensor: None,
            wake_scale: None,
            vibration_sensor: None,
            vibration_scale: None,
            room_sensors: vec!["BMP280".to_string()],
            room_temperature_from: Some("BMP280".to_string()),
        },
        microphones: Position::ALL.to_vec(),
        room_noise: RoomNoiseRecord {
            listen: Some(Listened {
                levels_dba: [Some(38.2f64), None, None],
                age_s: 41u32,
            }),
            silence_dba: [None; 3],
            silence_after_dba: [None; 3],
            floor_dba: [None; 3],
        },
    };
    let value = Json::Null;
    match value {
        Json::Null
        | Json::Bool(_)
        | Json::Number(_)
        | Json::Text(_)
        | Json::Array(_)
        | Json::Object(_) => {}
    }
    match Place::First {
        Place::First | Place::Last => {}
    }
}
