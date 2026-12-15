//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **Screens the stand can really show, drawn by the hundred**, each checked as the preview checks
//! one. The preview's screens are chosen by hand -- the usual and the widest of each -- and a
//! layout can be right for those and wrong for a value between them: a speed of four digits beside
//! a phase of seven letters, a long id with a short name. So here every value is drawn at random
//! from the range the stand can give it (protocol.md), and every screen must hold everything whole:
//! no label too wide, astray, over another, painted over, off the glass or on a code, and on idle,
//! run and recording nothing cut. The codes screens must read back as their texts.
//!
//! **Random, but the same every run**: xorshift from a fixed start, so a failure repeats, and the
//! message names the screen's values.

mod screens;

use embedded_graphics::pixelcolor::Rgb565;
use screen::{
    join_text, render_band, Check, Codes, Idle, Page, QrGrid, Recording, Run, Screen, HEIGHT, WIDTH,
};

/// How many screens of each kind are drawn.
const ROUNDS: usize = 300;

/// **A small generator of numbers that look random**: xorshift, three shifts and three
/// exclusive-ors a number, enough to spread values over their ranges, and no crate for it.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        let mut state = self.0;
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        self.0 = state;
        state
    }

    /// A whole number from 0 up to, not including, `count`.
    fn below(&mut self, count: u64) -> u64 {
        self.next() % count
    }

    /// One of `items`.
    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len() as u64) as usize]
    }

    /// A number between `low` and `high`.
    fn between(&mut self, low: f32, high: f32) -> f32 {
        // The top 24 bits, which an `f32` holds exactly, as a share of their range.
        let share = (self.next() >> 40) as f32 / (1u64 << 24) as f32;
        low + (high - low) * share
    }

    /// **What `make` makes most of the time, and now and then nothing**: a reading the board does
    /// not have. `make` is handed the generator rather than borrowing it: `random.sometimes(
    /// random.below(9))` would borrow `random` mutably twice in one call, which Rust refuses.
    fn sometimes<T>(&mut self, make: impl FnOnce(&mut Random) -> T) -> Option<T> {
        match self.below(8) {
            0 => None,
            _ => Some(make(self)),
        }
    }
}

/// The nine checks, each found or missing at random -- more often found.
fn checks(random: &mut Random) -> Vec<Check<'static>> {
    let mut checks = Vec::new();
    for part in screens::PARTS {
        checks.push(Check {
            part,
            found: random.below(3) != 0,
        });
    }
    checks
}

/// **Everything wrong with `screen`**, and, when `whole` asks for it, every label cut.
fn trouble(screen: &Screen, whole: bool) -> Vec<String> {
    let scene = screen::pages::scene(screen);
    let mut found = screens::problems(&scene);
    if whole {
        for label in scene.labels() {
            if label.was_cut() {
                found.push(format!("cut: {:?} from {:?}", label.text(), label.wanted()));
            }
        }
    }
    found
}

#[test]
fn realistic_idle_run_and_recording_screens_hold_everything_whole() {
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    // Experiment ids: the date, the time and a name of 1 to 40 letters, digits, `-` and `_`.
    let experiments = [
        "2026-12-06_1510_p08a",
        "2026-12-06_1510_baseline",
        "2026-12-06_1510_a_name_of_forty_letters_digits_and_dash_",
        "2026-12-06_1510_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    ];
    // Network names of 1 to 32 characters; every address an IPv4 address can make.
    let names = [
        "propeller_A1B2",
        "p",
        "propeller_prober_on_the_bench_02",
        "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW",
    ];
    let addresses = [
        "http://192.168.71.1/",
        "http://255.255.255.255/",
        "http://1.1.1.1/",
    ];
    let phases = [
        "silence", "arm", "zero", "ramp", "settle", "dwell", "save", "turn",
    ];
    let rules = ["watch_thrust", "watch_power", "watch_sound", "watch_speed"];
    let results = [
        "7,998 RPM, 23.9 g, 3.02 W",
        "13,002 RPM, -110.4 g, 39.96 W",
        "57,998 RPM, 199.9 g, 59.99 W, 2.80 A",
        "aborted",
    ];
    let mut failures = Vec::new();
    for _ in 0..ROUNDS {
        let checks = checks(&mut random);
        let above_9v = random.below(2) == 0;
        let idle = Idle {
            supply_mv: random.sometimes(|random| random.below(25_001) as u32),
            setting_v: random.pick(&[None, Some(5), Some(9), Some(12), Some(15), Some(20)]),
            weighed_mass_g: random.sometimes(|random| random.between(-200.0, 200.0)),
            card_free_mb: random.sometimes(|random| random.below(128_001) as u32),
            last_experiment: random.sometimes(|random| random.pick(&experiments)),
            network: random.sometimes(|random| random.pick(&names)),
            clients: random.below(6) as u32,
            address: random.sometimes(|random| random.pick(&addresses)),
            checks: &checks,
        };
        let screen = Screen {
            page: Page::Idle(idle),
            above_9v,
        };
        for problem in trouble(&screen, true) {
            failures.push(format!("{problem} on {screen:?}"));
        }

        let points = 1 + random.below(200) as u32;
        let run = Run {
            point: 1 + random.below(u64::from(points)) as u32,
            points,
            phase: random.pick(&phases),
            rpm: random.sometimes(|random| random.between(0.0, 70_000.0)),
            target_rpm: random.sometimes(|random| random.between(0.0, 70_000.0)),
            thrust_g: random.sometimes(|random| random.between(-200.0, 200.0)),
            power_w: random.sometimes(|random| random.between(-1.0, 60.0)),
            current_ma: random.sometimes(|random| random.between(-50.0, 9_999.0)),
            esc_temperature_c: random.sometimes(|random| random.between(-40.0, 150.0)),
            remaining_s: random.sometimes(|random| random.below(100_000) as u32),
            watch_rule: random.sometimes(|random| random.pick(&rules)),
            watch_percent: random.sometimes(|random| random.between(-150.0, 250.0)),
            progress: random.between(0.0, 1.0),
        };
        let screen = Screen {
            page: Page::Run(run),
            above_9v,
        };
        for problem in trouble(&screen, true) {
            failures.push(format!("{problem} on {screen:?}"));
        }

        let recording = Recording {
            point: 1 + random.below(u64::from(points)) as u32,
            points,
            target_rpm: random.between(0.0, 99_999.0),
            window_ends: random.pick(&["15:12:41", "23:59:59", "9:05:00"]),
            last_result: random.sometimes(|random| random.pick(&results)),
        };
        let screen = Screen {
            page: Page::Recording(recording),
            above_9v,
        };
        for problem in trouble(&screen, true) {
            failures.push(format!("{problem} on {screen:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// **Codes screens from realistic settings**: names of 1 to 32 characters and passphrases of 12 to
/// 63, some of them full of the characters the join code escapes, any parts missing but the Wi-Fi
/// -- the codes are not shown without it. Every one laid out without a problem, and every fifth
/// drawn and its two codes read back.
#[test]
fn realistic_codes_screens_read_back() {
    let mut random = Random(0x1234_5678_9ABC_DEF1);
    let plain: Vec<char> = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-. "
        .chars()
        .collect();
    let escaped: Vec<char> = ";:,\"\\".chars().collect();
    let addresses = ["http://192.168.71.1/", "http://255.255.255.255/"];
    let mut failures = Vec::new();
    for round in 0..ROUNDS / 2 {
        // How many in a hundred of the characters are ones the join code escapes.
        let share = random.pick(&[0, 0, 5, 30, 100]);
        // A setting of `least` to `most` characters. The closure borrows `share` and the two
        // alphabets, and is handed the generator, which it changes.
        let setting = |least: u64, most: u64, random: &mut Random| {
            let length = least + random.below(most - least + 1);
            let mut text = String::new();
            for _ in 0..length {
                match random.below(100) < share {
                    true => text.push(random.pick(&escaped)),
                    false => text.push(random.pick(&plain)),
                }
            }
            text
        };
        let name = setting(1, 32, &mut random);
        let passphrase = setting(12, 63, &mut random);
        let address = random.pick(&addresses);
        let text = join_text(&name, &passphrase);
        let Some(join) = QrGrid::encode(&text, 10) else {
            failures.push(format!("past version 10: {text}"));
            continue;
        };
        let page = match QrGrid::encode(address, 10) {
            Some(page) => page,
            None => panic!("{address} fits version 10"),
        };
        let mut checks = checks(&mut random);
        for check in &mut checks {
            if check.part == "Wi-Fi" {
                check.found = true;
            }
        }
        let codes = Codes {
            join: &join,
            page: &page,
            network: &name,
            address,
            checks: &checks,
        };
        let screen = Screen {
            page: Page::Codes(codes),
            above_9v: random.below(2) == 0,
        };
        for problem in trouble(&screen, false) {
            failures.push(format!("{problem} on {screen:?}, {text}"));
        }
        // protocol.md: 4 pixels a module, or 3 for the longest settings. Never fewer than 3 up to
        // version 10; and 4 for a join code of version 4 or less (the defaults' is 3) wherever the
        // band leaves the room -- without it, five lines of 12 point always fit under 4 pixels.
        let area = screen::layout::content(screen.above_9v);
        let module = screen::pages::codes::plan(&codes, area).module;
        let defaults_size = join.version() <= 4 && !screen.above_9v;
        if module < 3 || (defaults_size && module != 4) {
            failures.push(format!(
                "{module} pixels a module for version {}",
                join.version()
            ));
        }
        // A guard clause: reading codes back is slow, so one screen in five.
        if round % 5 != 0 {
            continue;
        }
        let mut frame = vec![Rgb565::new(0, 0, 0); WIDTH as usize * HEIGHT as usize];
        render_band(&screen, 0, &mut frame);
        let read = screens::read_codes(&frame);
        let both = screens::was_read(&read, &text) && screens::was_read(&read, address);
        if read.unreadable > 0 || !both {
            failures.push(format!("not read back: {text} and {address}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
