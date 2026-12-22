//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The firmware's sensor_lines.rs on the desktop** (protocol.md, "Commands", `sensor`): the
//! command's `key=value` arguments read, and refused with the code and the words that name what
//! it takes; its thirteen parts, each once; the `list` and `get` lines as a client parses them --
//! every field one word, `-` for none, the words last as `text` -- and short enough that a whole
//! answer stays well inside a browser's 8 KB queue; a value's space and percent sign written as
//! crates/experiment's `line_value` writes them; a rate only for a running part; `probe`'s items
//! with the reading the self-test took; and a moment's age.

use experiment::members::line_value;
use firmware_host::sensor_lines::{
    self, age_ms, fixed, get_line, list_line, one_word, parse, part, probe_item, Asked, Command,
    ProbeAnswer, Snapshot, State, PARTS, USAGE,
};

/// **A line split as the pages' lines.js and the firmware's lines.rs read it**: the name, the
/// words without `=` (`sensor` after `item`), then each `key=value` word, `text=` taking the rest
/// of the line.
fn fields(line: &str) -> (String, Vec<String>, Vec<(String, String)>) {
    let (name, mut rest) = match line.split_once(' ') {
        Some((name, rest)) => (name.to_string(), rest),
        None => (line.to_string(), ""),
    };
    let mut words = Vec::new();
    let mut found = Vec::new();
    while !rest.is_empty() {
        if let Some(text) = rest.strip_prefix("text=") {
            found.push(("text".to_string(), text.to_string()));
            break;
        }
        let (word, after) = match rest.split_once(' ') {
            Some((word, after)) => (word, after),
            None => (rest, ""),
        };
        match word.split_once('=') {
            Some((key, value)) => found.push((key.to_string(), value.to_string())),
            None => words.push(word.to_string()),
        }
        rest = after;
    }
    (name, words, found)
}

/// A field's value in a split line.
fn value<'a>(split: &'a [(String, String)], key: &str) -> Option<&'a str> {
    for (name, value) in split {
        if name == key {
            return Some(value.as_str());
        }
    }
    None
}

/// **The SHT45 as the bench's evening had it**: 28.06 °C and 41.20 % among the electronics, -3 °C
/// of offset, made the room's 25.06 °C and 49.16 %, which are the room's (`room=yes`).
fn sht45() -> Snapshot {
    Snapshot {
        name: "sht45",
        bus: "internal".to_string(),
        address: "0x44".to_string(),
        found: Some(true),
        state: State::Running,
        age_ms: Some(431),
        rate_hz: Some(1.0),
        fields: vec![
            ("temperature_c", "28.06".to_string()),
            ("humidity_percent", "41.20".to_string()),
            ("offset_c", "-3.00".to_string()),
            ("room_temperature_c", "25.06".to_string()),
            ("room_humidity_percent", "49.16".to_string()),
            ("room", "yes".to_string()),
        ],
        note: None,
    }
}

// --- the arguments ------------------------------------------------------------------------------

/// **Each command, with a part or without**: `list` and `get` take a part of their own table,
/// `probe` any name, which the console checks as `probe` checks its own.
#[test]
fn the_three_commands_are_read_with_or_without_a_part() {
    assert_eq!(
        parse("command=list"),
        Ok(Asked {
            command: Command::List,
            name: None
        })
    );
    assert_eq!(
        parse("command=get"),
        Ok(Asked {
            command: Command::Get,
            name: None
        })
    );
    assert_eq!(
        parse("command=get name=sht45"),
        Ok(Asked {
            command: Command::Get,
            name: Some("sht45".to_string())
        })
    );
    // In either order, and with the runs of spaces a hand may type.
    assert_eq!(
        parse("  name=aht20   command=get "),
        Ok(Asked {
            command: Command::Get,
            name: Some("aht20".to_string())
        })
    );
    assert_eq!(
        parse("command=list name=chip"),
        Ok(Asked {
            command: Command::List,
            name: Some("chip".to_string())
        })
    );
    assert_eq!(
        parse("command=probe"),
        Ok(Asked {
            command: Command::Probe,
            name: None
        })
    );
    assert_eq!(
        parse("command=probe name=card"),
        Ok(Asked {
            command: Command::Probe,
            name: Some("card".to_string())
        })
    );
    assert_eq!(Command::List.word(), "list");
    assert_eq!(Command::Get.word(), "get");
    assert_eq!(Command::Probe.word(), "probe");
}

/// **What the command does not take is refused, naming what it takes**: no `command=` and a word
/// that is not `key=value` are `syntax`, as is another key or one given twice; an unknown command,
/// or for `list` and `get` an unknown part, `bad_argument`, with the commands or the parts.
#[test]
fn what_it_does_not_take_is_refused_naming_what_it_does() {
    let refusal = |arguments: &str| match parse(arguments) {
        Err(refusal) => refusal,
        Ok(asked) => panic!("{arguments}: {asked:?}"),
    };
    let (code, words) = refusal("");
    assert_eq!(code, "syntax");
    assert!(words.starts_with(&format!("sensor {USAGE}")), "{words}");
    assert_eq!(USAGE, "command=list|get|probe [name=<part>]");
    assert_eq!(refusal("name=sht45").0, "syntax");
    assert_eq!(
        refusal("list"),
        ("syntax", format!("list is not key=value: sensor {USAGE}"))
    );
    assert_eq!(
        refusal("command="),
        (
            "syntax",
            format!("command= is not key=value: sensor {USAGE}")
        )
    );
    assert_eq!(
        refusal("command=get part=sht45"),
        (
            "syntax",
            format!("sensor takes command= and name=, not part=: sensor {USAGE}")
        )
    );
    assert_eq!(
        refusal("command=get command=list"),
        ("syntax", format!("command= given twice: sensor {USAGE}"))
    );
    assert_eq!(
        refusal("command=show"),
        (
            "bad_argument",
            "no command show: list, get or probe".to_string()
        )
    );
    let (code, words) = refusal("command=get name=sht40");
    assert_eq!(code, "bad_argument");
    assert_eq!(
        words,
        format!("no part sht40: {}", sensor_lines::part_names())
    );
    assert!(
        words.contains("ina226, bmp280, sht45, aht20, hx711"),
        "{words}"
    );
    // A character no line may carry is named as `?`.
    assert_eq!(
        refusal("command=g\u{e9}t").1,
        "no command g?t: list, get or probe"
    );
}

// --- the parts ----------------------------------------------------------------------------------

/// **Thirteen parts, each once, in the order the lines give them**, each with a bus word and
/// what it gives in printable ASCII without `=`, as its line's `text`.
#[test]
fn the_parts_are_named_once_each() {
    let names: Vec<&str> = PARTS.iter().map(|known| known.name).collect();
    assert_eq!(
        names,
        [
            "ina226",
            "bmp280",
            "sht45",
            "aht20",
            "hx711",
            "sdp810",
            "qmi8658c",
            "microphone_top",
            "microphone_plane",
            "microphone_bottom",
            "esc",
            "chip",
            "supply"
        ]
    );
    for known in PARTS.iter() {
        assert_eq!(part(known.name), Some(known));
        assert!(
            ["internal", "tower", "gpio", "i2s", "dshot", "-"].contains(&known.bus),
            "{}",
            known.name
        );
        for character in known.what.chars() {
            assert!(
                (' '..='~').contains(&character) && character != '=',
                "{}: {character:?}",
                known.name
            );
        }
    }
    assert_eq!(part("display"), None);
    // The ESC's line says its voltage and current are left out, and why.
    assert!(part("esc")
        .expect("the ESC")
        .what
        .contains("meaningless on this ESC"));
}

// --- the lines ----------------------------------------------------------------------------------

/// **`get`'s line**: the part's name, its state and age, then each reading with its unit in its
/// name, the SHT45's own beside the room's; and no `text` without a note.
#[test]
fn a_get_line_gives_the_readings_with_their_units_and_age() {
    let line = get_line(&sht45());
    assert_eq!(
        line,
        "item sensor name=sht45 state=running age_ms=431 temperature_c=28.06 humidity_percent=41.20 offset_c=-3.00 room_temperature_c=25.06 room_humidity_percent=49.16 room=yes"
    );
    let (name, words, split) = fields(&line);
    assert_eq!((name.as_str(), words), ("item", vec!["sensor".to_string()]));
    assert_eq!(value(&split, "room_temperature_c"), Some("25.06"));
    assert_eq!(value(&split, "text"), None);
}

/// **The BMP280's and the AHT20's lines, each part's own beside it made the room's**, as the
/// SHT45's: the BMP280's die at 27.71 °C with -3 °C, 24.71 °C, and `room=yes` while the SHT45 is
/// silent; the AHT20 at 27.46 °C and 43.00 % with no offset, its own two back, and no `room`, as it
/// is never the room's.
#[test]
fn the_bmp280s_and_the_aht20s_lines_carry_their_offsets() {
    let bmp280 = Snapshot {
        name: "bmp280",
        bus: "internal".to_string(),
        address: "0x77".to_string(),
        found: Some(true),
        state: State::Running,
        age_ms: Some(212),
        rate_hz: Some(1.0),
        fields: vec![
            ("pressure_pa", "101325.0".to_string()),
            ("temperature_c", "27.71".to_string()),
            ("offset_c", "-3.00".to_string()),
            ("room_temperature_c", "24.71".to_string()),
            ("room", "yes".to_string()),
        ],
        note: None,
    };
    assert_eq!(
        get_line(&bmp280),
        "item sensor name=bmp280 state=running age_ms=212 pressure_pa=101325.0 temperature_c=27.71 offset_c=-3.00 room_temperature_c=24.71 room=yes"
    );
    let aht20 = Snapshot {
        name: "aht20",
        bus: "internal".to_string(),
        address: "0x38".to_string(),
        found: Some(true),
        state: State::Idle,
        age_ms: Some(1800),
        rate_hz: None,
        fields: vec![
            ("temperature_c", "27.46".to_string()),
            ("humidity_percent", "43.00".to_string()),
            ("offset_c", "0.00".to_string()),
            ("room_temperature_c", "27.46".to_string()),
            ("room_humidity_percent", "43.00".to_string()),
        ],
        note: None,
    };
    assert_eq!(
        get_line(&aht20),
        "item sensor name=aht20 state=idle age_ms=1800 temperature_c=27.46 humidity_percent=43.00 offset_c=0.00 room_temperature_c=27.46 room_humidity_percent=43.00"
    );
    // Each part's list words name its offset's member, and the BMP280's when it is the room's.
    let what = |name: &str| part(name).expect("a part").what;
    assert!(what("sht45").contains("calibration.room_temperature_offset_c"));
    assert!(what("bmp280").contains("calibration.bmp280_temperature_offset_c"));
    assert!(what("bmp280").contains("the room's temperature while the SHT45 does not answer"));
    assert!(what("aht20").contains("calibration.aht20_temperature_offset_c"));
    assert!(what("aht20").contains("never the room's"));
}

/// **A note goes last, as `text`**, its spaces kept: a part not read, a failed one's words.
#[test]
fn a_note_is_the_last_field() {
    let mut aht20 = Snapshot {
        name: "aht20",
        bus: "internal".to_string(),
        address: "0x38".to_string(),
        found: Some(true),
        state: State::Idle,
        age_ms: None,
        rate_hz: None,
        fields: vec![("temperature_c", "-".to_string()), ("humidity_percent", "-".to_string())],
        note: Some("not read now: an experiment runs, and owns the internal bus until its end; its last reading shown".to_string()),
    };
    let line = get_line(&aht20);
    assert_eq!(
        line,
        "item sensor name=aht20 state=idle age_ms=- temperature_c=- humidity_percent=- text=not read now: an experiment runs, and owns the internal bus until its end; its last reading shown"
    );
    let (_, _, split) = fields(&line);
    assert_eq!(split.last().map(|(key, _)| key.as_str()), Some("text"));
    // A value with a space or a percent sign, or none at all, still one word, as the pages read
    // it back (js/lines.js, `wordText`).
    aht20.fields = vec![
        ("temperature_c", "29 .1".to_string()),
        ("humidity_percent", String::new()),
        ("level_dba", "5%".to_string()),
    ];
    aht20.note = None;
    assert_eq!(
        get_line(&aht20),
        "item sensor name=aht20 state=idle age_ms=- temperature_c=29%20.1 humidity_percent=- level_dba=5%25"
    );
}

/// **A value in the middle of a line is written as the experiment crate writes one**
/// (`members::line_value`, which the pages' `wordText` undoes): a space `%20`, a percent sign
/// `%25`, a character no line may carry `?`, and nothing at all `-`.
#[test]
fn a_value_is_written_as_line_value_writes_it() {
    for text in [
        "",
        "28.06",
        "a b",
        "100%",
        "50 % of 2",
        "caf\u{e9}",
        "tab\there",
        "%20",
    ] {
        assert_eq!(one_word(text), line_value(text), "{text:?}");
    }
    assert_eq!(one_word("a b%"), "a%20b%25");
}

/// **`list`'s line**: name, bus, address, found, state, age and rate, then the note before what
/// the part gives, as `text`.
#[test]
fn a_list_line_gives_the_part_and_its_state() {
    let what = part("sht45").expect("the SHT45").what;
    let line = list_line(&sht45(), what);
    assert_eq!(line, format!("item sensor name=sht45 bus=internal address=0x44 found=yes state=running age_ms=431 rate_hz=1.0 text={what}"));
    let failed = Snapshot {
        name: "bmp280",
        bus: "internal".to_string(),
        address: "-".to_string(),
        found: Some(false),
        state: State::Absent,
        age_ms: None,
        rate_hz: None,
        fields: Vec::new(),
        note: Some("BMP280 not answering at 0x76 or 0x77: ESP_ERR_TIMEOUT".to_string()),
    };
    let line = list_line(&failed, "the room's pressure");
    assert_eq!(
        line,
        "item sensor name=bmp280 bus=internal address=- found=no state=absent age_ms=- rate_hz=- text=BMP280 not answering at 0x76 or 0x77: ESP_ERR_TIMEOUT; the room's pressure"
    );
    // A microphone whose bus is stopped: whether it is there is not known.
    let mut idle = failed.clone();
    idle.found = None;
    idle.state = State::Idle;
    assert!(list_line(&idle, "x").contains(" found=- state=idle "));
    // **A rate for a running part alone**: a part that is not read now, or only tried again now
    // and then, is not read at the rate its snapshot names.
    for state in [State::Idle, State::Absent, State::Failed] {
        let mut not_running = failed.clone();
        not_running.state = state;
        not_running.rate_hz = Some(14.8);
        assert!(
            list_line(&not_running, "x").contains(" rate_hz=- text="),
            "{state:?}"
        );
    }
    let mut running = failed.clone();
    running.state = State::Running;
    running.rate_hz = Some(14.77);
    assert!(list_line(&running, "x").contains(" state=running age_ms=- rate_hz=14.8 text="));
    let words: Vec<&str> = [State::Running, State::Idle, State::Absent, State::Failed]
        .iter()
        .map(|state| state.word())
        .collect();
    assert_eq!(words, ["running", "idle", "absent", "failed"]);
}

/// **A whole answer fits a browser's queue**: thirteen `get` lines, each with every field at its
/// longest and a long note, stay under 4 KB, half of the 8 KB past which a browser's status lines
/// are dropped, as the page asks for them every few seconds; thirteen `list` lines, asked once by
/// hand, under 6 KB, a status line's room to spare; and every line is printable ASCII, under the
/// 4,200 bytes a board's line may have.
#[test]
fn a_whole_answer_fits_a_clients_queue() {
    let note =
        "no samples for 12345 ms, 987 reads empty since its start: its I2S channel has stopped";
    let mut list_bytes = 0;
    let mut get_bytes = 0;
    for known in PARTS.iter() {
        let snapshot = Snapshot {
            name: known.name,
            bus: "internal".to_string(),
            address: "0x77".to_string(),
            found: Some(true),
            state: State::Failed,
            age_ms: Some(86_400_000),
            rate_hz: Some(48_000.0),
            fields: vec![
                ("pressure_pa", "110000.0".to_string()),
                ("temperature_c", "-123.45".to_string()),
                ("humidity_percent", "100.00".to_string()),
                ("offset_c", "-10.00".to_string()),
                ("room_temperature_c", "-133.45".to_string()),
                ("room_humidity_percent", "100.00".to_string()),
                ("room", "yes".to_string()),
            ],
            note: Some(note.to_string()),
        };
        let listed = list_line(&snapshot, known.what);
        let got = get_line(&snapshot);
        for line in [&listed, &got] {
            assert!(line.len() < 4_200, "{line}");
            assert!(
                line.chars()
                    .all(|character| (' '..='~').contains(&character)),
                "{line}"
            );
        }
        // Each line and its line end.
        list_bytes += listed.len() + 1;
        get_bytes += got.len() + 1;
    }
    assert!(list_bytes < 6 * 1024, "{list_bytes}");
    assert!(get_bytes < 4 * 1024, "{get_bytes}");
}

/// **`probe`'s items**: a problem as before, with `problem=yes` and the reading the self-test took
/// before its words; a well part whose self-test took a reading, `problem=no` and `text=well`; a
/// well part that took none, no line, as before.
#[test]
fn a_probes_items_carry_the_reading_taken() {
    let well = ProbeAnswer {
        part: "sht45",
        problem: None,
        reading: "temperature_c=28.06 humidity_percent=41.20".to_string(),
    };
    assert_eq!(
        probe_item(&well),
        Some(
            "item probe part=sht45 problem=no temperature_c=28.06 humidity_percent=41.20 text=well"
                .to_string()
        )
    );
    let warm = ProbeAnswer {
        part: "aht20",
        problem: Some("temperature 61.2 C, outside -10 to 60 C".to_string()),
        reading: "temperature_c=61.20 humidity_percent=12.00".to_string(),
    };
    assert_eq!(
        probe_item(&warm),
        Some("item probe part=aht20 problem=yes temperature_c=61.20 humidity_percent=12.00 text=temperature 61.2 C, outside -10 to 60 C".to_string())
    );
    assert_eq!(
        probe_item(&ProbeAnswer::plain("card", Some("not mounted".to_string()))),
        Some("item probe part=card problem=yes text=not mounted".to_string())
    );
    assert_eq!(probe_item(&ProbeAnswer::plain("ina226", None)), None);
}

/// **A number and an age as the lines give them**: `-` for none or for one that is not finite;
/// an age in whole milliseconds, never below 0.
#[test]
fn numbers_and_ages_as_the_lines_give_them() {
    assert_eq!(fixed(Some(28.0625), 2), "28.06");
    assert_eq!(fixed(Some(-3.0), 2), "-3.00");
    assert_eq!(fixed(None, 2), "-");
    assert_eq!(fixed(Some(f32::NAN), 1), "-");
    assert_eq!(fixed(Some(f32::INFINITY), 1), "-");
    assert_eq!(age_ms(5_000_000, Some(4_568_500)), Some(431));
    assert_eq!(age_ms(5_000_000, Some(5_000_400)), Some(0));
    assert_eq!(age_ms(5_000_000, None), None);
    assert_eq!(sensor_lines::whole_or_dash(Some(-7)), "-7");
    assert_eq!(sensor_lines::whole_or_dash(None), "-");
    assert_eq!(sensor_lines::printable("caf\u{e9}\n"), "caf??");
}
