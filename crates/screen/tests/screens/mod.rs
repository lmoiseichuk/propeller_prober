//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **Every screen the preview draws and the tests check**, with what it usually shows and the
//! worst it can be given -- one list, so that what `cargo test` holds to is exactly what the
//! preview shows -- and the checks both make of a screen beyond each label's room: no label over
//! another, none painted over, none off the glass or on a code's quiet zone, every code reading
//! back as its text.
//!
//! **Shared, not copied.** Each test file that wants it says `mod screens;`, which Cargo finds
//! here as `tests/screens/mod.rs`; the preview says the same with `#[path]`. A folder under
//! `tests/` with a `mod.rs` and no `main.rs` is not a test of its own, only a module the tests
//! take in.

// Each user takes only part of this module -- the preview has no use for one helper, a test for
// another -- and the compiler would warn of every item one of them leaves unused.
#![allow(dead_code)]

use embedded_graphics::pixelcolor::{Rgb565, Rgb888, RgbColor};
use embedded_graphics::primitives::Rectangle;
use screen::pages::codes::QUIET_ZONE;
use screen::scene::{Label, Mark, Scene};
use screen::{
    join_text, BootHeld, Check, Codes, Idle, Page, QrGrid, Recording, Refusal, Run, Screen,
    Switches, HEIGHT, WIDTH,
};

/// The boot checks, in the order the firmware lists them (protocol.md, "The screen").
pub const PARTS: [&str; 9] = [
    "card",
    "config.json",
    "HX711",
    "INA226",
    "SDP810",
    "BMP280",
    "SHT45",
    "QMI8658C",
    "Wi-Fi",
];

/// The protocol's own banner (protocol.md, "A stop"), 134 characters.
pub const BANNER: &str = "Stopped by the watch: thrust fell 48 % in 0.3 s at 13,000 RPM, \
                          sweep 2, up leg, point 11. Unplug the charger to inspect the \
                          propeller.";

/// A longer banner than any stop's words, 238 characters: the stop's words and what was kept.
pub const LONG_BANNER: &str = "Stopped by the watch: the sound at the plane microphone rose \
                               14.2 dB in 0.2 s at 23,000 RPM, sweep 10, down leg, point 59. \
                               The recording in progress is kept as it stands, with the \
                               stop's sound. Unplug the charger to inspect the propeller.";

/// **What the screens are made from**, owned here so every screen can borrow it: the codes'
/// grids, the checks, the join codes' texts for reading the codes back.
pub struct Fixtures {
    pub join_default: QrGrid,
    pub join_long: QrGrid,
    pub join_longest: QrGrid,
    pub page_default: QrGrid,
    pub page_longest: QrGrid,
    /// The texts the grids carry, by grid, for reading the drawn codes back.
    pub texts: Vec<(String, String)>,
    pub all_found: Vec<Check<'static>>,
    pub some_missing: Vec<Check<'static>>,
    pub every_missing: Vec<Check<'static>>,
    pub long_name: String,
    pub longest_name: String,
}

/// The default network's name, `propeller_<DEVID>`.
pub const DEFAULT_NAME: &str = "propeller_A1B2";
/// The default passphrase, `++<DEVID>++`, and no secret: protocol.md, "Transport".
pub const DEFAULT_PASSPHRASE: &str = "++A1B2++";
/// The default address.
pub const DEFAULT_ADDRESS: &str = "http://192.168.71.1/";
/// The longest address an IPv4 address can make.
pub const LONGEST_ADDRESS: &str = "http://255.255.255.255/";

impl Fixtures {
    pub fn new() -> Fixtures {
        // A long name and passphrase of plain characters: version 7.
        let long_name = String::from("propeller_prober_on_the_bench_02");
        let long_passphrase =
            "a-passphrase-of-sixty-three-characters-chosen-to-be-long-enough".to_owned();
        // The longest settings: a name of 32 characters and a passphrase of 63, every one escaped
        // -- 208 bytes, version 10 at M, the largest the firmware asks for.
        let specials = [';', ':', ',', '"', '\\'];
        let mut longest_name = String::new();
        for index in 0..32 {
            longest_name.push(specials[index % specials.len()]);
        }
        let mut longest_passphrase = String::new();
        for index in 0..63 {
            longest_passphrase.push(specials[(index + 2) % specials.len()]);
        }
        let texts = vec![
            (
                "join_default".to_owned(),
                join_text(DEFAULT_NAME, DEFAULT_PASSPHRASE),
            ),
            (
                "join_long".to_owned(),
                join_text(&long_name, &long_passphrase),
            ),
            (
                "join_longest".to_owned(),
                join_text(&longest_name, &longest_passphrase),
            ),
            ("page_default".to_owned(), DEFAULT_ADDRESS.to_owned()),
            ("page_longest".to_owned(), LONGEST_ADDRESS.to_owned()),
        ];
        let grid = |index: usize| match QrGrid::encode(&texts[index].1, 10) {
            Some(grid) => grid,
            None => panic!("{} does not fit version 10", texts[index].0),
        };
        Fixtures {
            join_default: grid(0),
            join_long: grid(1),
            join_longest: grid(2),
            page_default: grid(3),
            page_longest: grid(4),
            all_found: checks(&[]),
            some_missing: checks(&["HX711", "SDP810"]),
            every_missing: checks(&PARTS),
            long_name,
            longest_name,
            texts,
        }
    }
}

/// Every check, found but for the parts named in `missing`.
pub fn checks(missing: &[&str]) -> Vec<Check<'static>> {
    let mut checks = Vec::new();
    for part in PARTS {
        checks.push(Check {
            part,
            found: !missing.contains(&part),
        });
    }
    checks
}

/// **One screen to draw**: its file's name, the screen, and the texts its codes must read back
/// as, if it has codes.
pub struct Picture<'a> {
    pub file: String,
    pub screen: Screen<'a>,
    pub codes: Vec<String>,
}

/// **Every screen**, each with what it usually shows and the worst it can be given, and every one
/// of them again under the band above 9 V.
pub fn pictures(fixtures: &Fixtures) -> Vec<Picture<'_>> {
    let mut list = Vec::new();
    // `push` files a screen under its name, once plain and once more above 9 V: the band goes on
    // every screen, so every screen is checked with it. A nested `fn` rather than a closure: it
    // names the lifetime `'f` its pages borrow for -- the fixtures' own -- and the list's, as one,
    // which a closure's elided lifetimes would not.
    fn push<'f>(
        list: &mut Vec<Picture<'f>>,
        texts: &[(String, String)],
        file: &str,
        page: Page<'f>,
        codes: &[&str],
    ) {
        let mut codes_texts = Vec::new();
        for code in codes {
            for (name, text) in texts {
                if name == code {
                    codes_texts.push(text.clone());
                }
            }
        }
        list.push(Picture {
            file: file.to_owned(),
            screen: Screen {
                page,
                above_9v: false,
            },
            codes: codes_texts.clone(),
        });
        list.push(Picture {
            file: format!("{file}_above_9v"),
            screen: Screen {
                page,
                above_9v: true,
            },
            codes: codes_texts,
        });
    }
    let texts = &fixtures.texts;

    push(&mut list, texts, "start", Page::Start, &[]);

    // The codes: the defaults; some parts missing; every part missing; a long name; the longest
    // join code with every part missing.
    let codes_default = Codes {
        join: &fixtures.join_default,
        page: &fixtures.page_default,
        network: DEFAULT_NAME,
        address: DEFAULT_ADDRESS,
        checks: &fixtures.all_found,
    };
    push(
        &mut list,
        texts,
        "codes",
        Page::Codes(codes_default),
        &["join_default", "page_default"],
    );
    push(
        &mut list,
        texts,
        "codes_missing",
        Page::Codes(Codes {
            checks: &fixtures.some_missing,
            ..codes_default
        }),
        &["join_default", "page_default"],
    );
    push(
        &mut list,
        texts,
        "codes_every_missing",
        Page::Codes(Codes {
            checks: &fixtures.every_missing,
            ..codes_default
        }),
        &["join_default", "page_default"],
    );
    push(
        &mut list,
        texts,
        "codes_long",
        Page::Codes(Codes {
            join: &fixtures.join_long,
            network: &fixtures.long_name,
            ..codes_default
        }),
        &["join_long", "page_default"],
    );
    push(
        &mut list,
        texts,
        "codes_longest",
        Page::Codes(Codes {
            join: &fixtures.join_longest,
            page: &fixtures.page_longest,
            network: &fixtures.longest_name,
            address: LONGEST_ADDRESS,
            checks: &fixtures.every_missing,
        }),
        &["join_longest", "page_longest"],
    );

    // Idle: as it usually is; the widest of everything; nothing known.
    push(
        &mut list,
        texts,
        "idle",
        Page::Idle(Idle {
            supply_mv: Some(8986),
            setting_v: Some(9),
            weighed_mass_g: Some(2.44),
            card_free_mb: Some(58_312),
            last_experiment: Some("2026-12-06_1510_p08a"),
            network: Some(DEFAULT_NAME),
            clients: 1,
            address: Some(DEFAULT_ADDRESS),
            checks: &fixtures.all_found,
        }),
        &[],
    );
    push(
        &mut list,
        texts,
        "idle_widest",
        Page::Idle(Idle {
            supply_mv: Some(20_050),
            setting_v: Some(20),
            weighed_mass_g: Some(-123.4),
            card_free_mb: Some(999_999),
            last_experiment: Some("2026-12-06_1510_a_name_of_forty_letters_digits_and_dash"),
            network: Some(fixtures.long_name.as_str()),
            clients: 4,
            address: Some(LONGEST_ADDRESS),
            checks: &fixtures.every_missing,
        }),
        &[],
    );
    push(
        &mut list,
        texts,
        "idle_unknown",
        Page::Idle(Idle {
            supply_mv: None,
            setting_v: None,
            weighed_mass_g: None,
            card_free_mb: None,
            last_experiment: None,
            network: None,
            clients: 0,
            address: None,
            checks: &fixtures.some_missing,
        }),
        &[],
    );

    // Run: the status line's example; the widest of every value; nothing known yet.
    push(
        &mut list,
        texts,
        "run",
        Page::Run(Run {
            point: 6,
            points: 12,
            phase: "settle",
            rpm: Some(8002.0),
            target_rpm: Some(8000.0),
            thrust_g: Some(23.9),
            power_w: Some(3.019),
            current_ma: Some(336.0),
            esc_temperature_c: Some(27.0),
            remaining_s: Some(651),
            watch_rule: Some("watch_power"),
            watch_percent: Some(18.0),
            progress: 0.42,
        }),
        &[],
    );
    push(
        &mut list,
        texts,
        "run_widest",
        Page::Run(Run {
            point: 60,
            points: 60,
            phase: "silence",
            rpm: Some(99_999.0),
            target_rpm: Some(99_999.0),
            thrust_g: Some(-110.4),
            power_w: Some(39.96),
            current_ma: Some(12_340.0),
            esc_temperature_c: Some(105.0),
            remaining_s: Some(13 * 3600 + 20 * 60),
            watch_rule: Some("watch_thrust"),
            watch_percent: Some(96.0),
            progress: 1.0,
        }),
        &[],
    );
    push(
        &mut list,
        texts,
        "run_unknown",
        Page::Run(Run {
            point: 1,
            points: 23,
            phase: "arm",
            rpm: None,
            target_rpm: None,
            thrust_g: None,
            power_w: None,
            current_ma: None,
            esc_temperature_c: None,
            remaining_s: None,
            watch_rule: None,
            watch_percent: None,
            progress: 0.0,
        }),
        &[],
    );

    // Recording: an ordinary one; the first, with no result yet; the silence, which has no
    // point; the widest.
    push(
        &mut list,
        texts,
        "recording",
        Page::Recording(Recording {
            point: 6,
            points: 12,
            target_rpm: 8000.0,
            window_ends: "15:12:41",
            last_result: Some("7,998 RPM, 23.9 g, 3.02 W"),
        }),
        &[],
    );
    push(
        &mut list,
        texts,
        "recording_first",
        Page::Recording(Recording {
            point: 1,
            points: 12,
            target_rpm: 3000.0,
            window_ends: "15:10:58",
            last_result: None,
        }),
        &[],
    );
    push(
        &mut list,
        texts,
        "recording_silence",
        Page::Recording(Recording {
            point: 0,
            points: 0,
            target_rpm: 0.0,
            window_ends: "15:10:41",
            last_result: None,
        }),
        &[],
    );
    push(
        &mut list,
        texts,
        "recording_widest",
        Page::Recording(Recording {
            point: 60,
            points: 60,
            target_rpm: 99_999.0,
            window_ends: "23:59:59",
            last_result: Some(
                "99,998 RPM, -110.4 g, 39.96 W, 12.34 A, 105 °C, flags unsettled, throttle_limited",
            ),
        }),
        &[],
    );

    // Stopped: the protocol's banner, and a longer one.
    push(
        &mut list,
        texts,
        "stopped",
        Page::Stopped { banner: BANNER },
        &[],
    );
    push(
        &mut list,
        texts,
        "stopped_long",
        Page::Stopped {
            banner: LONG_BANNER,
        },
        &[],
    );

    // The switches: at a setting, each of the five marked in turn; between two settings, none
    // marked and the setting "none"; no reading at all.
    for (file, supply_mv, setting_v) in [
        ("switches_5v", Some(5_020), Some(5)),
        ("switches", Some(9_010), Some(9)),
        ("switches_12v", Some(12_030), Some(12)),
        ("switches_15v", Some(14_960), Some(15)),
        ("switches_20v", Some(20_050), Some(20)),
        ("switches_between", Some(7_120), None),
        ("switches_unknown", None, None),
    ] {
        push(
            &mut list,
            texts,
            file,
            Page::Switches(Switches {
                supply_mv,
                setting_v,
            }),
            &[],
        );
    }

    // BOOT held: counting, done, and each refusal, which says why.
    push(
        &mut list,
        texts,
        "boot_held",
        Page::BootHeld(BootHeld::Counting { seconds_left: 3 }),
        &[],
    );
    push(
        &mut list,
        texts,
        "boot_held_done",
        Page::BootHeld(BootHeld::Done),
        &[],
    );
    for (file, refusal) in [
        ("boot_held_refused_experiment", Refusal::Experiment),
        ("boot_held_refused_armed", Refusal::Armed),
        ("boot_held_refused_busy", Refusal::Busy),
        ("boot_held_refused_flash", Refusal::Flash),
    ] {
        push(
            &mut list,
            texts,
            file,
            Page::BootHeld(BootHeld::Refused(refusal)),
            &[],
        );
    }
    list
}

/// **What each label paints**, worked out once for all the checks below: finding a label's ink
/// means drawing its text, and the overlap check compares every label with every other, so a
/// label's ink worked out again for each pair is most of the checks' time.
pub fn painted(labels: &[&Label]) -> Vec<Option<Rectangle>> {
    let mut painted = Vec::with_capacity(labels.len());
    for label in labels {
        painted.push(label.painted());
    }
    painted
}

/// Whether what label `index` paints meets what any other label paints.
pub fn overlaps_another(index: usize, painted: &[Option<Rectangle>]) -> bool {
    let Some(mine) = painted[index] else {
        return false;
    };
    for (other_index, other) in painted.iter().enumerate() {
        if other_index == index {
            continue;
        }
        let Some(other) = other else {
            continue;
        };
        if !mine.intersection(other).is_zero_sized() {
            return true;
        }
    }
    false
}

/// **Whether a mark drawn after `label` paints over `painted`, what the label paints**: a fill, a
/// code, a dot or a picture laid down later in the scene. A label drawn over a fill is how a block
/// or a banner is made; a fill drawn over a label hides it.
pub fn covered(label: &Label, painted: &Rectangle, scene: &Scene) -> bool {
    let mut after = false;
    for mark in scene.marks() {
        // Find the label first: only the marks after it can cover it.
        if let Mark::Text(text) = mark {
            if std::ptr::eq(text, label) {
                after = true;
            }
            continue;
        }
        if !after {
            continue;
        }
        let bounds: Rectangle = mark.bounds();
        if !bounds.intersection(painted).is_zero_sized() {
            return true;
        }
    }
    false
}

/// **Whether `painted`, what a label paints, reaches past the screen's edges**: a room that itself
/// runs off the glass would let a label be clipped there without any other check seeing it.
pub fn off_screen(painted: &Rectangle) -> bool {
    !screen::scene::within(painted, &screen::scene::screen())
}

/// **Whether `painted`, what a label paints, lies on a code's white square** -- the code and its
/// quiet zone of [`QUIET_ZONE`] modules round it. Text is drawn after the codes, so nothing else
/// catches a line laid over a quiet zone, and a reader needs that zone clear: the codes may still
/// decode here and fail on a phone.
pub fn on_a_code(painted: &Rectangle, scene: &Scene) -> bool {
    for mark in scene.marks() {
        // Only the codes: a guard clause passes every other mark by.
        let Mark::Code {
            grid,
            top_left,
            module,
            ..
        } = mark
        else {
            continue;
        };
        let zone = QUIET_ZONE * module;
        let side = grid.size() as i32 * module + 2 * zone;
        let square = screen::scene::rectangle(top_left.x - zone, top_left.y - zone, side, side);
        if !painted.intersection(&square).is_zero_sized() {
            return true;
        }
    }
    false
}

/// **What a decoder reads off a drawn screen**: each code's version and text, as a phone would read
/// them, and how many codes it found that would not decode.
pub struct Read {
    pub codes: Vec<(usize, String)>,
    pub unreadable: usize,
}

/// **The codes on a drawn frame, read back** by rqrr, a QR decoder that knows nothing of how they
/// were drawn: the frame turned to greyscale, its codes found and decoded.
pub fn read_codes(frame: &[Rgb565]) -> Read {
    // A greyscale picture of the frame, the decoder's input: each pixel's luma, its channels
    // weighed as the eye weighs them. `Rgb888::from` widens each channel to eight bits.
    let mut image =
        rqrr::PreparedImage::prepare_from_greyscale(WIDTH as usize, HEIGHT as usize, |x, y| {
            let colour = Rgb888::from(frame[y * WIDTH as usize + x]);
            let luma = (u32::from(colour.r()) * 299
                + u32::from(colour.g()) * 587
                + u32::from(colour.b()) * 114)
                / 1000;
            luma as u8
        });
    let mut read = Read {
        codes: Vec::new(),
        unreadable: 0,
    };
    for grid in image.detect_grids() {
        match grid.decode() {
            Ok((meta, text)) => read.codes.push((meta.version.0, text)),
            Err(_) => read.unreadable += 1,
        }
    }
    read
}

/// **Whether `text` is among the codes read**.
pub fn was_read(read: &Read, text: &str) -> bool {
    for (_, read_text) in &read.codes {
        if read_text == text {
            return true;
        }
    }
    false
}

/// **Everything wrong with a scene beyond the bands**: each label wider than its room
/// (OVERFLOW), painting outside it (STRAYS), over another label (OVERLAPS), painted over by a
/// mark drawn after it (COVERED), past the screen's edges (OFF SCREEN) or on a code's white
/// square (ON A CODE). One line each, naming the label.
pub fn problems(scene: &Scene) -> Vec<String> {
    let mut found = Vec::new();
    let labels = scene.labels();
    let painted = painted(&labels);
    for (index, label) in labels.iter().enumerate() {
        for problem in label_problems(label, index, &painted, scene) {
            found.push(format!(
                "{problem}: {:?} in {:?}",
                label.text(),
                label.room()
            ));
        }
    }
    found
}

/// **What is wrong with one label**, the scene's label `index`, by name: OVERFLOW, STRAYS,
/// OVERLAPS, COVERED, OFF SCREEN, ON A CODE, or nothing. `painted` is every label's, from
/// [`painted`].
pub fn label_problems(
    label: &Label,
    index: usize,
    painted: &[Option<Rectangle>],
    scene: &Scene,
) -> Vec<&'static str> {
    let mut status = Vec::new();
    if label.overflows() {
        status.push("OVERFLOW");
    }
    // A guard clause: a label that paints nothing -- no text, or only spaces -- can stray,
    // overlap, be covered or leave the screen no more than it can fill its room.
    let Some(mine) = painted[index] else {
        return status;
    };
    if !screen::scene::within(&mine, &label.room()) {
        status.push("STRAYS");
    }
    if overlaps_another(index, painted) {
        status.push("OVERLAPS");
    }
    if covered(label, &mine, scene) {
        status.push("COVERED");
    }
    if off_screen(&mine) {
        status.push("OFF SCREEN");
    }
    if on_a_code(&mine, scene) {
        status.push("ON A CODE");
    }
    status
}
