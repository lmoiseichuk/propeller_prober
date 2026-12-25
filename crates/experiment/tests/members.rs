//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **config.json's own members, as the device page edits them** (protocol.md, "config.json"; the
//! `config` command): the table's names and help, each row's name, kind and range as protocol.md
//! gives them, every member taking a value at each end of its range and refusing one just
//! outside, `-` clearing every kind, numbers kept as typed in JSON's form, the axes a right-handed
//! set, dates the calendar has, an unknown name refused with the table's first names, the
//! microphones' buses all different, the fixed buses pinmap.md's and taken by that rule, Retry by
//! id refused with other buses, offsets or axes than the experiment ran with, and a value as a
//! line carries it.

use experiment::members::{self, InUse, Member, Takes, Value, CLEAR, FIXED_BUSES, MEMBERS};

/// `config set` of one member, as its value or its refusal's words.
fn set(name: &str, text: &str) -> Result<Value, String> {
    members::check(name, text)
}

/// Whether `config set` takes `text` for `name`.
fn takes(name: &str, text: &str) -> bool {
    set(name, text).is_ok()
}

/// A number as a refusal or a range prints it: the shortest text that reads back as the same
/// `f64`, as `{}` prints one.
fn shown(value: f64) -> String {
    format!("{value}")
}

/// **The table**: thirty-three members, each name once, each a dotted path of lowercase words, letters
/// digits and `_`, each help printable ASCII without `=` -- it goes last in a line, as its `text`
/// -- and neither empty nor padded.
#[test]
fn the_table_names_each_member_once_with_its_help() {
    assert_eq!(MEMBERS.len(), 33);
    for (index, member) in MEMBERS.iter().enumerate() {
        for other in &MEMBERS[index + 1..] {
            assert_ne!(member.name, other.name);
        }
        let parts: Vec<&str> = member.name.split('.').collect();
        assert!(parts.len() >= 2, "{}", member.name);
        for part in parts {
            assert!(!part.is_empty(), "{}", member.name);
            for byte in part.bytes() {
                let allowed = byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_';
                assert!(allowed, "{}", member.name);
            }
        }
        assert!(!member.help.is_empty(), "{}", member.name);
        assert_eq!(member.help, member.help.trim(), "{}", member.name);
        for character in member.help.chars() {
            let printable = (' '..='~').contains(&character);
            assert!(
                printable && character != '=',
                "{}: {character:?}",
                member.name
            );
        }
        assert_eq!(members::member(member.name), Some(member));
    }
    // The board's order: the charger, the buses, the calibration, the motor, the ESC, the stand,
    // then kv_source.
    assert_eq!(MEMBERS[0].name, "charger_current_ma.5");
    assert_eq!(MEMBERS[5].name, "microphone_buses.top");
    assert_eq!(MEMBERS[8].name, "calibration.date");
    assert_eq!(MEMBERS[21].name, "motor.resistance_ohm");
    assert_eq!(MEMBERS[25].name, "esc.firmware");
    assert_eq!(MEMBERS[27].name, "stand.wake_radius_mm");
    assert_eq!(MEMBERS[32].name, "parameters.kv_source");
    assert_eq!(members::member("calibration"), None);
}

/// **The kinds and the ranges** as the `item member` lines name them, one word each.
#[test]
fn each_kind_and_range_is_one_word() {
    let kind_and_range = |name: &str| {
        let member = members::member(name).expect("a member");
        (member.takes.kind(), member.takes.range())
    };
    assert_eq!(
        kind_and_range("charger_current_ma.9"),
        ("whole", "500-10000".to_string())
    );
    assert_eq!(
        kind_and_range("microphone_buses.plane"),
        ("whole", "0-2".to_string())
    );
    assert_eq!(
        kind_and_range("calibration.date"),
        ("date", "YYYY-MM-DD".to_string())
    );
    assert_eq!(
        kind_and_range("calibration.known_mass_g"),
        ("number", "1-200".to_string())
    );
    assert_eq!(
        kind_and_range("calibration.averages_counts.pan"),
        ("number", "-".to_string())
    );
    assert_eq!(
        kind_and_range("calibration.room_pressure_offset_pa"),
        ("number", "-2000-2000".to_string())
    );
    assert_eq!(
        kind_and_range("calibration.room_temperature_offset_c"),
        ("number", "-10-10".to_string())
    );
    assert_eq!(
        kind_and_range("calibration.bmp280_temperature_offset_c"),
        ("number", "-10-10".to_string())
    );
    assert_eq!(
        kind_and_range("calibration.aht20_temperature_offset_c"),
        ("number", "-10-10".to_string())
    );
    assert_eq!(
        kind_and_range("calibration.microphone_offsets_db.top"),
        ("number", "-20-20".to_string())
    );
    assert_eq!(
        kind_and_range("motor.resistance_ohm"),
        ("number", "0.01-10".to_string())
    );
    assert_eq!(
        kind_and_range("motor.runs_at_5_v"),
        ("yes_no", "yes|no".to_string())
    );
    assert_eq!(
        kind_and_range("motor.lowest_steady_rpm"),
        ("number", "100-50000".to_string())
    );
    assert_eq!(
        kind_and_range("motor.pole_pairs_check"),
        ("text", "80".to_string())
    );
    assert_eq!(kind_and_range("esc.firmware"), ("text", "80".to_string()));
    assert_eq!(kind_and_range("esc.settings"), ("text", "160".to_string()));
    assert_eq!(
        kind_and_range("stand.wake_height_mm"),
        ("number", "0-300".to_string())
    );
    assert_eq!(
        kind_and_range("stand.vibration_axes"),
        ("axes", "-".to_string())
    );
    assert_eq!(
        kind_and_range("stand.modes_hz"),
        ("list", "1-5000".to_string())
    );
    assert_eq!(
        kind_and_range("stand.modes_date"),
        ("date", "YYYY-MM-DD".to_string())
    );
    assert_eq!(
        kind_and_range("parameters.kv_source"),
        ("word", "64".to_string())
    );
    for member in MEMBERS.iter() {
        assert!(!member.takes.range().contains(' '), "{}", member.name);
    }
}

/// **Every row against the document it was written from**: each member's name, kind and range,
/// written out here by hand from protocol.md -- the range its config.json table gives the member,
/// in the kind and range words of its `config` command -- never taken from MEMBERS, and compared
/// row by row in the board's order. So a range changed in the table, a kind, or a row moved or
/// left out fails here, though the test below takes each row's ends from the table itself. A
/// list's most numbers, 8, its refusal's words hold (`every_refusal_says_the_form_and_the_range`).
#[test]
fn every_row_has_the_documents_name_kind_and_range() {
    let expected: [(&str, &str, &str); 33] = [
        ("charger_current_ma.5", "whole", "500-10000"),
        ("charger_current_ma.9", "whole", "500-10000"),
        ("charger_current_ma.12", "whole", "500-10000"),
        ("charger_current_ma.15", "whole", "500-10000"),
        ("charger_current_ma.20", "whole", "500-10000"),
        ("microphone_buses.top", "whole", "0-2"),
        ("microphone_buses.plane", "whole", "0-2"),
        ("microphone_buses.bottom", "whole", "0-2"),
        ("calibration.date", "date", "YYYY-MM-DD"),
        ("calibration.known_mass_g", "number", "1-200"),
        ("calibration.averages_counts.empty", "number", "-"),
        ("calibration.averages_counts.assembly", "number", "-"),
        ("calibration.averages_counts.pan", "number", "-"),
        ("calibration.averages_counts.weight", "number", "-"),
        (
            "calibration.room_pressure_offset_pa",
            "number",
            "-2000-2000",
        ),
        ("calibration.room_temperature_offset_c", "number", "-10-10"),
        (
            "calibration.bmp280_temperature_offset_c",
            "number",
            "-10-10",
        ),
        ("calibration.aht20_temperature_offset_c", "number", "-10-10"),
        ("calibration.microphone_offsets_db.top", "number", "-20-20"),
        (
            "calibration.microphone_offsets_db.plane",
            "number",
            "-20-20",
        ),
        (
            "calibration.microphone_offsets_db.bottom",
            "number",
            "-20-20",
        ),
        ("motor.resistance_ohm", "number", "0.01-10"),
        ("motor.runs_at_5_v", "yes_no", "yes|no"),
        ("motor.lowest_steady_rpm", "number", "100-50000"),
        ("motor.pole_pairs_check", "text", "80"),
        ("esc.firmware", "text", "80"),
        ("esc.settings", "text", "160"),
        ("stand.wake_radius_mm", "number", "0-300"),
        ("stand.wake_height_mm", "number", "0-300"),
        ("stand.vibration_axes", "axes", "-"),
        ("stand.modes_hz", "list", "1-5000"),
        ("stand.modes_date", "date", "YYYY-MM-DD"),
        ("parameters.kv_source", "word", "64"),
    ];
    assert_eq!(MEMBERS.len(), expected.len());
    // `zip` walks the two side by side, a row of each at a time, and `enumerate` counts the rows,
    // so that a failure names the row it is at.
    for (index, (member, (name, kind, range))) in MEMBERS.iter().zip(expected.iter()).enumerate() {
        assert_eq!(
            (
                member.name,
                member.takes.kind(),
                member.takes.range().as_str()
            ),
            (*name, *kind, *range),
            "row {index}"
        );
    }
}

/// **Every member takes a value at each end of its range, and refuses one just outside**: a whole
/// number one past each end, a number a thousandth past, a text or a word one character longer, a
/// list one number longer or with a number past an end, a date a day past a month's end.
#[test]
fn every_member_takes_each_end_of_its_range_and_refuses_one_just_outside() {
    for member in MEMBERS.iter() {
        let name = member.name;
        let (inside, outside): (Vec<String>, Vec<String>) = match member.takes {
            Takes::Whole { lowest, highest } => {
                let below = match lowest {
                    0 => "-1".to_string(),
                    _ => (lowest - 1).to_string(),
                };
                (
                    vec![lowest.to_string(), highest.to_string()],
                    vec![below, (highest + 1).to_string()],
                )
            }
            Takes::Number { lowest, highest } => (
                vec![shown(lowest), shown(highest)],
                vec![shown(lowest - 0.001), shown(highest + 0.001)],
            ),
            Takes::AnyNumber => (
                vec!["-123456789.5".to_string(), "98765432".to_string()],
                vec!["1e999".to_string(), "-1e999".to_string()],
            ),
            Takes::Date => (
                vec!["2026-01-01".to_string(), "2026-12-31".to_string()],
                vec!["2026-12-32".to_string(), "2026-00-31".to_string()],
            ),
            Takes::YesNo => (
                vec!["yes".to_string(), "no".to_string()],
                vec!["maybe".to_string()],
            ),
            Takes::Text { longest } | Takes::Word { longest } => (
                vec!["a".to_string(), "b".repeat(longest)],
                vec![String::new(), "c".repeat(longest + 1)],
            ),
            Takes::Axes => (
                vec!["x,y,z".to_string(), "-x,y,-z".to_string()],
                vec!["x,y,-z".to_string()],
            ),
            Takes::List {
                most,
                lowest,
                highest,
            } => {
                let full = vec![shown(highest); most].join(",");
                let over = vec![shown(lowest); most + 1].join(",");
                (
                    vec![shown(lowest), full],
                    vec![over, shown(lowest - 0.001), shown(highest + 0.001)],
                )
            }
        };
        for text in &inside {
            assert!(
                takes(name, text),
                "{name} refused {text}: {:?}",
                set(name, text)
            );
        }
        for text in &outside {
            assert!(!takes(name, text), "{name} took {text}");
        }
    }
}

/// **`-` alone clears every member**, spaces around it or not: the file then holds `null`.
#[test]
fn a_dash_clears_every_kind() {
    for member in MEMBERS.iter() {
        assert_eq!(set(member.name, CLEAR), Ok(Value::Null), "{}", member.name);
        assert_eq!(
            set(member.name, "  -  "),
            Ok(Value::Null),
            "{}",
            member.name
        );
    }
    assert_eq!(Value::Null.line(), "-");
}

/// **A number is kept as it was typed**, in JSON's form: `+` dropped, leading zeros but the one
/// before a point dropped, a bare point given its `0`, a point with nothing after it dropped;
/// trailing zeros, the digits and an exponent left as they were. A whole number the same, its
/// leading zeros and `+` dropped.
#[test]
fn numbers_keep_the_text_typed_in_jsons_form() {
    let kept = |name: &str, text: &str| match set(name, text) {
        Ok(Value::Number(kept)) => kept,
        other => panic!("{name} {text}: {other:?}"),
    };
    let mass = "calibration.known_mass_g";
    assert_eq!(kept(mass, "50"), "50");
    assert_eq!(kept(mass, "50.000"), "50.000");
    assert_eq!(kept(mass, "49.9871"), "49.9871");
    assert_eq!(kept(mass, "+50"), "50");
    assert_eq!(kept(mass, "50."), "50");
    assert_eq!(kept(mass, "050.5"), "50.5");
    assert_eq!(kept(mass, " 20 "), "20");
    assert_eq!(kept(mass, "5e1"), "5e1");
    assert_eq!(kept(mass, "1.5E+1"), "1.5E+1");
    let offset = "calibration.microphone_offsets_db.top";
    assert_eq!(kept(offset, ".5"), "0.5");
    assert_eq!(kept(offset, "-.25"), "-0.25");
    assert_eq!(kept(offset, "-0"), "-0");
    assert_eq!(kept(offset, "0.0"), "0.0");
    assert_eq!(kept(offset, "-1.70"), "-1.70");
    assert_eq!(
        kept("calibration.averages_counts.empty", "-81234.5"),
        "-81234.5"
    );
    assert_eq!(kept("charger_current_ma.9", "3000"), "3000");
    assert_eq!(kept("charger_current_ma.9", "+03000"), "3000");
    assert_eq!(kept("microphone_buses.top", "0"), "0");
    assert_eq!(Value::Number("49.9871".to_string()).line(), "49.9871");
    // Not numbers, or not finite: a decimal comma (the page turns "0,5" into "0.5" first),
    // words, a sign alone, a lone point, an exponent without digits, and Rust's own words for the
    // floats JSON has no text for.
    for text in [
        "1,5", "abc", "-", "+", ".", "-.", "1e", "1e+", "--1", "1.2.3", "inf", "NaN", "infinity",
        "0x10", "1 5",
    ] {
        let result = set(offset, text);
        match text {
            // `-` alone clears.
            "-" => assert_eq!(result, Ok(Value::Null)),
            _ => assert!(result.is_err(), "{text}: {result:?}"),
        }
    }
    // A whole member takes no fraction and no sign but `+`.
    for text in ["2.0", "1e0", "-0", "1,000", " "] {
        assert!(!takes("microphone_buses.top", text), "{text}");
    }
    assert!(!takes("charger_current_ma.9", "99999999999999999999999"));
}

/// **The refusals' words say the form and the range**, and what was typed.
#[test]
fn every_refusal_says_the_form_and_the_range() {
    assert_eq!(
        set("charger_current_ma.12", "12000"),
        Err("charger_current_ma.12 takes a whole number from 500 to 10000, or - to clear it, not 12000".to_string())
    );
    assert_eq!(
        set("motor.resistance_ohm", "0"),
        Err(
            "motor.resistance_ohm takes a number from 0.01 to 10, or - to clear it, not 0"
                .to_string()
        )
    );
    assert_eq!(
        set("calibration.averages_counts.weight", "lots"),
        Err(
            "calibration.averages_counts.weight takes a number, or - to clear it, not lots"
                .to_string()
        )
    );
    assert_eq!(
        set("calibration.date", "2026-02-30"),
        Err("calibration.date takes a date as YYYY-MM-DD, a day the calendar has, or - to clear it, not 2026-02-30".to_string())
    );
    assert_eq!(
        set("motor.runs_at_5_v", "Yes"),
        Err("motor.runs_at_5_v takes yes or no, or - to clear it, not Yes".to_string())
    );
    assert_eq!(
        set("esc.firmware", &"x".repeat(81)),
        Err("esc.firmware takes 1 to 80 characters of printable ASCII, no \" or \\, or - to clear it, not 81 characters".to_string())
    );
    assert_eq!(
        set("stand.modes_hz", "0.5,120"),
        Err("stand.modes_hz takes 1 to 8 numbers from 1 to 5000, separated by commas, or - to clear it, not 0.5,120".to_string())
    );
    // Nothing typed: said so, never a bare "not".
    assert_eq!(
        set("charger_current_ma.9", "  "),
        Err("charger_current_ma.9 takes a whole number from 500 to 10000, or - to clear it, not an empty text".to_string())
    );
    assert_eq!(
        set("stand.vibration_axes", ""),
        Err("stand.vibration_axes takes x, y and z each once, separated by commas, a - before one turned round, or - to clear it, not an empty text".to_string())
    );
    assert_eq!(
        set("parameters.kv_source", "my base"),
        Err("parameters.kv_source takes one word of 1 to 64 letters, digits and - _ . : +, or - to clear it, not my base".to_string())
    );
}

/// **The axes**: `x`, `y` and `z` each once, each with an optional `-`, comma-separated, spaces
/// around each allowed and dropped; a right-handed set only, as any mounting gives: `-x,y,-z`
/// (stand.md's) and `x,y,z` taken, `x,x,z` and `x,y` refused as not the form, `x,y,-z` refused as
/// left-handed, a mirror.
#[test]
fn the_axes_are_each_axis_once_and_right_handed() {
    let name = "stand.vibration_axes";
    assert_eq!(set(name, "-x,y,-z"), Ok(Value::Text("-x,y,-z".to_string())));
    assert_eq!(set(name, "x,y,z"), Ok(Value::Text("x,y,z".to_string())));
    assert_eq!(
        set(name, " -x , y , -z "),
        Ok(Value::Text("-x,y,-z".to_string()))
    );
    // Every rotation of the axes: an even order with an even count of axes turned round, an odd
    // order with an odd count.
    for text in [
        "y,z,x", "z,x,y", "y,x,-z", "-y,x,z", "x,-y,-z", "-x,-y,z", "-x,-z,-y", "z,-y,x", "-z,-x,y",
    ] {
        assert!(takes(name, text), "{text}");
    }
    for text in [
        "x,x,z", "x,y", "x,y,z,x", "x,y,w", "X,Y,Z", "x;y;z", "+x,y,z", "--x,y,-z", "", "xyz",
    ] {
        let refusal = set(name, text).expect_err(text);
        assert!(
            refusal.starts_with("stand.vibration_axes takes x, y and z each once"),
            "{text}: {refusal}"
        );
    }
    for text in ["x,y,-z", "y,x,z", "-x,-y,-z", "-x,y,z", "z,y,x"] {
        assert_eq!(
            set(name, text),
            Err(format!(
                "stand.vibration_axes takes a right-handed set, and {text} is left-handed, a mirror: turn one axis round, or swap two"
            ))
        );
    }
}

/// **A date is a day the calendar has**: 30 February never, 29 February in a leap year -- every
/// fourth year, but not a century's, unless it is a fourth century's -- and the form exactly.
#[test]
fn dates_are_days_the_calendar_has() {
    let name = "calibration.date";
    assert_eq!(
        set(name, "2026-12-16"),
        Ok(Value::Text("2026-12-16".to_string()))
    );
    for text in ["2024-02-29", "2000-02-29", "2026-04-30", "2026-01-31"] {
        assert!(takes(name, text), "{text}");
    }
    for text in [
        "2026-02-30",
        "2026-02-29",
        "2100-02-29",
        "2026-04-31",
        "2026-13-01",
        "2026-1-01",
        "26-12-16",
        "2026/12/16",
        "2026-12-16T10:00",
        "today",
    ] {
        assert!(!takes(name, text), "{text}");
    }
    assert!(takes("stand.modes_date", "2026-12-02"));
    assert!(!takes("stand.modes_date", "2026-02-30"));
}

/// **A text**: its ends trimmed, spaces inside kept; printable ASCII but `"` and `\`; empty
/// refused, `-` being the way to clear it.
#[test]
fn a_text_keeps_its_words_and_refuses_what_a_file_must_escape() {
    let name = "esc.settings";
    let settings = "3D off, reversed off, brake on stop, sine start-up off, beacon off: timing=16";
    assert_eq!(
        set(name, &format!("  {settings} ")),
        Ok(Value::Text(settings.to_string()))
    );
    for text in ["a \"quoted\" word", "a\\b", "tab\there", "caf\u{e9}"] {
        assert!(!takes(name, text), "{text}");
    }
    assert!(takes(name, &"x".repeat(160)));
    assert!(!takes(name, &"x".repeat(161)));
    assert!(!takes(name, "   "));
    assert_eq!(
        set("motor.runs_at_5_v", "no"),
        Ok(Value::Text("no".to_string()))
    );
    assert_eq!(
        set("parameters.kv_source", "2026-12-20_1010_base1"),
        Ok(Value::Text("2026-12-20_1010_base1".to_string()))
    );
    assert!(takes("parameters.kv_source", "nominal"));
}

/// **A list**: 1 to 8 numbers separated by commas, spaces around each allowed, each kept as typed
/// in JSON's form; none at all is `-`.
#[test]
fn a_list_holds_one_to_eight_numbers() {
    let name = "stand.modes_hz";
    assert_eq!(
        set(name, "42.5, 118 ,260,+1200.0"),
        Ok(Value::List(vec![
            "42.5".to_string(),
            "118".to_string(),
            "260".to_string(),
            "1200.0".to_string()
        ]))
    );
    assert_eq!(
        Value::List(vec!["42.5".to_string(), "118".to_string()]).line(),
        "42.5,118"
    );
    for text in ["", "120,", ",120", "120,,340", "120;340", "120 340"] {
        assert!(!takes(name, text), "{text}");
    }
}

/// **An unknown name is refused with the table's first few names**, and how many more there are.
#[test]
fn an_unknown_name_is_refused_with_the_first_few_names() {
    let expected = "no member stand.modes here: charger_current_ma.5, charger_current_ma.9, charger_current_ma.12, charger_current_ma.15, and 29 more, which config lists";
    assert_eq!(set("stand.modes", "1"), Err(expected.to_string()));
    assert!(set("parameters.kv", "2900")
        .expect_err("not a member")
        .starts_with("no member parameters.kv here"));
    assert!(set("", "1").is_err());
}

/// **The microphones' buses as the board takes them**: the three set, each 0 to 2, all
/// different; else why not, for the `config` warning.
#[test]
fn the_buses_are_three_and_all_different() {
    assert_eq!(
        members::microphone_buses([Some("1"), Some("0"), Some("2")]),
        Ok([1, 0, 2])
    );
    assert_eq!(
        members::microphone_buses([Some("0"), Some("2"), Some("1")]),
        Ok([0, 2, 1])
    );
    assert_eq!(
        members::microphone_buses([Some("1"), Some("1"), Some("2")]),
        Err("microphone_buses puts both the top and the plane microphone on bus 1".to_string())
    );
    assert_eq!(
        members::microphone_buses([Some("2"), Some("0"), Some("2")]),
        Err("microphone_buses puts both the top and the bottom microphone on bus 2".to_string())
    );
    assert_eq!(
        members::microphone_buses([Some("1"), None, Some("2")]),
        Err("microphone_buses.plane is not set".to_string())
    );
    assert_eq!(
        members::microphone_buses([Some("1"), Some("0"), Some("3")]),
        Err(
            "microphone_buses.bottom takes a whole number from 0 to 2, or - to clear it, not 3"
                .to_string()
        )
    );
    assert_eq!(
        members::microphone_buses([Some("1.0"), Some("0"), Some("2")]),
        Err(
            "microphone_buses.top takes a whole number from 0 to 2, or - to clear it, not 1.0"
                .to_string()
        )
    );
}

/// **The fixed buses**, which the board records on where `microphone_buses` cannot be taken: the top
/// on bus 1, the plane on 0, the bottom on 2, as pinmap.md wires the sockets -- three buses the
/// rule above takes, written as config.json's defaults write them.
#[test]
fn the_fixed_buses_are_pinmaps_and_the_rule_takes_them() {
    assert_eq!(FIXED_BUSES, [1, 0, 2]);
    let texts = [
        FIXED_BUSES[0].to_string(),
        FIXED_BUSES[1].to_string(),
        FIXED_BUSES[2].to_string(),
    ];
    let taken = members::microphone_buses([Some(&texts[0]), Some(&texts[1]), Some(&texts[2])]);
    assert_eq!(taken, Ok([1, 0, 2]));
}

/// **Retry by id with the members it ran with, and only with them**: the buses, the offsets, the
/// axes and the three room sensors' temperature offsets the board records with now, against those
/// the experiment's config.json says it ran with -- each after the board's fallbacks, which the
/// firmware applies before asking. Each one that differs is named with both values, the buses
/// first, then each offset by position, then the axes, then the SHT45's, the BMP280's and the
/// AHT20's temperature offsets, and the words end with what to do.
#[test]
fn a_resume_is_refused_with_other_buses_offsets_or_axes() {
    let ran_with = InUse {
        buses: [1, 0, 2],
        offsets_db: [2.5, 0.0, -1.7],
        axes: "-x,y,-z".to_string(),
        room_temperature_offset_c: -3.0,
        bmp280_temperature_offset_c: -3.0,
        aht20_temperature_offset_c: 0.0,
    };
    assert_eq!(members::resume_refusal(&ran_with, &ran_with.clone()), None);
    let advice =
        "set the device's config.json back as it ran, then retry, or start a new experiment";
    let mut axes = ran_with.clone();
    axes.axes = "y,-x,z".to_string();
    assert_eq!(
        members::resume_refusal(&ran_with, &axes),
        Some(format!(
            "it ran with stand.vibration_axes -x,y,-z, the board's now y,-x,z: {advice}"
        ))
    );
    let mut buses = ran_with.clone();
    buses.buses = [2, 0, 1];
    assert_eq!(
        members::resume_refusal(&ran_with, &buses),
        Some(format!("it ran with microphone_buses top on bus 1, plane on 0, bottom on 2, the board's now top on bus 2, plane on 0, bottom on 1: {advice}"))
    );
    let mut offset = ran_with.clone();
    offset.offsets_db[2] = 0.0;
    assert_eq!(
        members::resume_refusal(&ran_with, &offset),
        Some(format!("it ran with calibration.microphone_offsets_db.bottom -1.7 dB, the board's now 0 dB: {advice}"))
    );
    // An offset is compared exactly: a hundredth of a dB is a difference.
    let mut nearly = ran_with.clone();
    nearly.offsets_db[0] = 2.51;
    assert_eq!(
        members::resume_refusal(&ran_with, &nearly),
        Some(format!("it ran with calibration.microphone_offsets_db.top 2.5 dB, the board's now 2.51 dB: {advice}"))
    );
    // The top on its own bus, the plane's and the bottom's swapped.
    let mut swapped = ran_with.clone();
    swapped.buses = [1, 2, 0];
    assert_eq!(
        members::resume_refusal(&ran_with, &swapped),
        Some(format!("it ran with microphone_buses top on bus 1, plane on 0, bottom on 2, the board's now top on bus 1, plane on 2, bottom on 0: {advice}"))
    );
    // Another right-handed set, as long as the one it ran with.
    let mut turned = ran_with.clone();
    turned.axes = "x,-y,-z".to_string();
    assert_eq!(
        members::resume_refusal(&ran_with, &turned),
        Some(format!(
            "it ran with stand.vibration_axes -x,y,-z, the board's now x,-y,-z: {advice}"
        ))
    );
    // The room's temperature offset, compared exactly as the microphones' are: the SHT45's
    // temperature plus another offset would give the later rows another room.
    let mut room = ran_with.clone();
    room.room_temperature_offset_c = -2.5;
    assert_eq!(
        members::resume_refusal(&ran_with, &room),
        Some(format!("it ran with calibration.room_temperature_offset_c -3 C, the board's now -2.5 C: {advice}"))
    );
    // The BMP280's offset, as the SHT45's: its temperature made the room's is a column of its own,
    // and the room's while the SHT45 is silent, so another offset would give the later rows another.
    let mut bmp280 = ran_with.clone();
    bmp280.bmp280_temperature_offset_c = -2.75;
    assert_eq!(
        members::resume_refusal(&ran_with, &bmp280),
        Some(format!("it ran with calibration.bmp280_temperature_offset_c -3 C, the board's now -2.75 C: {advice}"))
    );
    // The AHT20's, the same way, a tenth of a degree a difference: its columns made the room's
    // would move by it. A folder from before the offset reads it as 0, as one set now is not.
    let mut aht20 = ran_with.clone();
    aht20.aht20_temperature_offset_c = -0.1;
    assert_eq!(
        members::resume_refusal(&ran_with, &aht20),
        Some(format!("it ran with calibration.aht20_temperature_offset_c 0 C, the board's now -0.1 C: {advice}"))
    );
    // All six at once: the buses, each offset that differs by its position, the axes, then the
    // three room sensors' offsets in the members' order, the SHT45's first.
    let all = InUse {
        buses: [0, 1, 2],
        offsets_db: [0.0, 0.5, -1.7],
        axes: "x,y,z".to_string(),
        room_temperature_offset_c: 0.0,
        bmp280_temperature_offset_c: 0.0,
        aht20_temperature_offset_c: 1.5,
    };
    let words = members::resume_refusal(&ran_with, &all).expect("a refusal");
    assert_eq!(
        words,
        format!("it ran with microphone_buses top on bus 1, plane on 0, bottom on 2, the board's now top on bus 0, plane on 1, bottom on 2; with calibration.microphone_offsets_db.top 2.5 dB, the board's now 0 dB; with calibration.microphone_offsets_db.plane 0 dB, the board's now 0.5 dB; with stand.vibration_axes -x,y,-z, the board's now x,y,z; with calibration.room_temperature_offset_c -3 C, the board's now 0 C; with calibration.bmp280_temperature_offset_c -3 C, the board's now 0 C; with calibration.aht20_temperature_offset_c 0 C, the board's now 1.5 C: {advice}")
    );
    // The words go last in an `error` line, as its `text`: printable ASCII, and no `=`.
    for character in words.chars() {
        assert!(
            (' '..='~').contains(&character) && character != '=',
            "{character:?}"
        );
    }
}

/// **The three room sensors' temperature offsets, one rule**: the SHT45's, the BMP280's and the
/// AHT20's each take a number from -10 to 10 °C, kept as typed in JSON's form -- the bench's -3, a
/// phone's " -2.5 ", a hundredth, 0.01, as a later calibration may set one -- and each refuses 12,
/// -10.5, a word and nothing with the same words but its name. Each one's help names its part and
/// what the board does with it: the SHT45's the room's, the BMP280's the room's only while the
/// SHT45 is silent and never its pressure's compensation, the AHT20's never the room's.
#[test]
fn the_three_temperature_offsets_share_one_rule() {
    let names = [
        "calibration.room_temperature_offset_c",
        "calibration.bmp280_temperature_offset_c",
        "calibration.aht20_temperature_offset_c",
    ];
    for name in names {
        assert_eq!(
            set(name, "-3"),
            Ok(Value::Number("-3".to_string())),
            "{name}"
        );
        assert_eq!(
            set(name, " -2.5 "),
            Ok(Value::Number("-2.5".to_string())),
            "{name}"
        );
        assert_eq!(
            set(name, "0.01"),
            Ok(Value::Number("0.01".to_string())),
            "{name}"
        );
        assert_eq!(
            set(name, "-10"),
            Ok(Value::Number("-10".to_string())),
            "{name}"
        );
        assert_eq!(
            set(name, "10"),
            Ok(Value::Number("10".to_string())),
            "{name}"
        );
        for typed in ["12", "-10.5", "warm", "true"] {
            assert_eq!(
                set(name, typed),
                Err(format!(
                    "{name} takes a number from -10 to 10, or - to clear it, not {typed}"
                )),
                "{name}"
            );
        }
        assert_eq!(set(name, "-"), Ok(Value::Null), "{name}");
    }
    // Each help says whose offset it is first, and the reference thermometer it is found against.
    let help = |name: &str| members::member(name).expect("a member").help;
    assert!(help(names[0]).starts_with("The SHT45's: a reference thermometer's temperature"));
    assert!(help(names[0]).contains("the room's temperature and humidity while it answers"));
    assert!(help(names[1]).starts_with("The BMP280's: a reference thermometer's temperature"));
    assert!(help(names[1]).contains("the room's while the SHT45 does not answer"));
    assert!(help(names[1]).contains("its pressure's compensation keeps the die's own temperature"));
    assert!(help(names[2]).starts_with("The AHT20's: a reference thermometer's temperature"));
    assert!(help(names[2]).contains("never the room's"));
}

/// **A value as a line carries it**: one word, each space `%20` and each `%` `%25`, which the
/// device page turns back; anything outside printable ASCII `?`; nothing, `-`.
#[test]
fn a_value_in_a_line_is_one_word() {
    assert_eq!(members::line_value("AM32 2.18"), "AM32%202.18");
    assert_eq!(
        members::line_value("100% duty, timing=16"),
        "100%25%20duty,%20timing=16"
    );
    assert_eq!(members::line_value("-x,y,-z"), "-x,y,-z");
    assert_eq!(members::line_value("caf\u{e9}\tbar"), "caf??bar");
    assert_eq!(members::line_value(""), "-");
    assert_eq!(Value::Text("AM32 2.18".to_string()).line(), "AM32%202.18");
}

/// **members.rs's interface, held still** (tests/types.rs says how): the table, the check, the
/// buses, a value in a line. A signature whose argument borrows is written with `for<'a>`; Clippy
/// would have such a long type named with a `type` alias, but here it is spelled out whole on
/// purpose, as the signature it holds still.
#[test]
#[allow(clippy::type_complexity)]
fn members_keeps_its_signatures() {
    let _: [Member; 33] = MEMBERS;
    let _: &str = CLEAR;
    let _: fn(&str) -> Option<&'static Member> = members::member;
    let _: fn(&str, &str) -> Result<Value, String> = members::check;
    let _: for<'a> fn([Option<&'a str>; 3]) -> Result<[u8; 3], String> = members::microphone_buses;
    let _: fn(&str) -> String = members::line_value;
    let _: fn(&InUse, &InUse) -> Option<String> = members::resume_refusal;
    let _: [usize; 3] = FIXED_BUSES;
    let in_use = InUse {
        buses: [1, 0, 2],
        offsets_db: [0.0; 3],
        axes: "-x,y,-z".to_string(),
        room_temperature_offset_c: 0.0,
        bmp280_temperature_offset_c: 0.0,
        aht20_temperature_offset_c: 0.0,
    };
    let _: ([usize; 3], [f32; 3], String, f32, f32, f32) = (
        in_use.buses,
        in_use.offsets_db,
        in_use.axes,
        in_use.room_temperature_offset_c,
        in_use.bmp280_temperature_offset_c,
        in_use.aht20_temperature_offset_c,
    );
    let _: fn(&Value) -> String = Value::line;
    let _: fn(Takes) -> &'static str = Takes::kind;
    let _: fn(Takes) -> String = Takes::range;
    let member = Member {
        name: "stand.modes_hz",
        takes: Takes::List {
            most: 8,
            lowest: 1.0,
            highest: 5000.0,
        },
        help: "x",
    };
    let _: (&str, Takes, &str) = (member.name, member.takes, member.help);
    let _ = [
        Takes::Whole {
            lowest: 0,
            highest: 2,
        },
        Takes::Number {
            lowest: 0.0,
            highest: 1.0,
        },
        Takes::AnyNumber,
        Takes::Date,
        Takes::YesNo,
        Takes::Text { longest: 80 },
        Takes::Word { longest: 64 },
        Takes::Axes,
    ];
    let _ = [
        Value::Null,
        Value::Number("1".to_string()),
        Value::Text("a".to_string()),
        Value::List(Vec::new()),
    ];
}
