//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **Nothing the firmware can hand over makes the screen panic**: empty words and words far longer
//! than any room, readings that are not numbers, infinite or absurd, a code of version 40, two
//! hundred checks or none, rows past the screen's foot, and band buffers of odd sizes. A panic in
//! `render_band` would stop the board; a screen given nonsense draws something, and the bands
//! still agree with the whole frame.

mod screens;

use embedded_graphics::pixelcolor::Rgb565;
use screen::{
    render_band, BootHeld, Check, Codes, Idle, Page, QrGrid, Recording, Run, Screen, Switches,
    BAND_PIXELS, BAND_ROWS, HEIGHT, WIDTH,
};

/// Every band of `screen`, laid end to end, and the screen drawn whole: the two must agree.
fn draws_the_same_in_bands(screen: &Screen, what: &str) {
    let mut banded = Vec::new();
    let mut band = vec![Rgb565::new(31, 0, 31); BAND_PIXELS];
    for first_row in (0..HEIGHT).step_by(BAND_ROWS as usize) {
        render_band(screen, first_row, &mut band);
        banded.extend_from_slice(&band);
    }
    let mut whole = vec![Rgb565::new(0, 63, 0); WIDTH as usize * HEIGHT as usize];
    render_band(screen, 0, &mut whole);
    assert!(
        banded == whole,
        "{what}: the bands differ from the whole frame"
    );
}

/// `count` checks of `part`, every one missing.
fn missing(part: &str, count: usize) -> Vec<Check<'_>> {
    let mut checks = Vec::with_capacity(count);
    for _ in 0..count {
        checks.push(Check { part, found: false });
    }
    checks
}

/// Both ways, plain and above 9 V.
fn check(page: Page, what: &str) {
    for above_9v in [false, true] {
        draws_the_same_in_bands(&Screen { page, above_9v }, what);
    }
}

#[test]
fn odd_words_and_readings_draw_without_a_panic() {
    let long = "x".repeat(500);
    let spaced = "word ".repeat(400);
    let many = missing("QMI8658C", 200);
    let none: Vec<Check> = Vec::new();
    for checks in [&many, &none] {
        check(
            Page::Idle(Idle {
                supply_mv: Some(u32::MAX),
                setting_v: Some(u32::MAX),
                weighed_mass_g: Some(f32::NAN),
                card_free_mb: Some(u32::MAX),
                last_experiment: Some(&long),
                network: Some(""),
                clients: u32::MAX,
                address: Some(&spaced),
                checks,
            }),
            "idle, odd",
        );
    }
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0e30, 1.0e30] {
        check(
            Page::Run(Run {
                point: u32::MAX,
                points: 0,
                phase: &long,
                rpm: Some(value),
                target_rpm: Some(value),
                thrust_g: Some(value),
                power_w: Some(value),
                current_ma: Some(value),
                esc_temperature_c: Some(value),
                remaining_s: Some(u32::MAX),
                watch_rule: Some(""),
                watch_percent: Some(value),
                progress: value,
            }),
            "run, odd",
        );
        check(
            Page::Recording(Recording {
                point: 0,
                points: u32::MAX,
                target_rpm: value,
                window_ends: "",
                last_result: Some(&spaced),
            }),
            "recording, odd",
        );
    }
    for banner in ["", long.as_str(), spaced.as_str()] {
        check(Page::Stopped { banner }, "stopped, odd");
    }
    for seconds_left in [0, u32::MAX] {
        check(
            Page::BootHeld(BootHeld::Counting { seconds_left }),
            "BOOT held, odd",
        );
    }
    // A voltage past any reading, a setting no trigger has, nothing at all.
    for (supply_mv, setting_v) in [
        (Some(u32::MAX), Some(u32::MAX)),
        (Some(0), Some(0)),
        (Some(u32::MAX), None),
        (None, Some(12)),
    ] {
        check(
            Page::Switches(Switches {
                supply_mv,
                setting_v,
            }),
            "switches, odd",
        );
    }
}

#[test]
fn odd_codes_draw_without_a_panic() {
    // A code near the standard's largest, version 38 for 2,000 bytes: far past the version 10 the
    // firmware asks for, so drawn at one pixel a module to stay on the screen.
    let huge = QrGrid::encode(&"x".repeat(2000), 40).expect("fits version 40");
    assert!(huge.version() > 30, "version {}", huge.version());
    let small = QrGrid::encode("", 1).expect("nothing fits version 1");
    let many = missing("config.json", 200);
    let long = "y".repeat(300);
    for (join, page) in [(&huge, &small), (&small, &huge), (&small, &small)] {
        check(
            Page::Codes(Codes {
                join,
                page,
                network: &long,
                address: "",
                checks: &many,
            }),
            "codes, odd",
        );
    }
}

#[test]
fn odd_rows_and_buffers_draw_without_a_panic() {
    let fixtures = screens::Fixtures::new();
    for picture in screens::pictures(&fixtures) {
        // Rows past the foot, and a band that runs over it.
        for first_row in [232, 239, 240, 1000, u32::MAX] {
            let mut band = vec![Rgb565::new(0, 0, 0); BAND_PIXELS];
            render_band(&picture.screen, first_row, &mut band);
        }
        // Buffers of no row, part of a row, a row and a bit.
        for length in [0, 1, 319, 321] {
            let mut band = vec![Rgb565::new(0, 0, 0); length];
            render_band(&picture.screen, 0, &mut band);
        }
    }
}
