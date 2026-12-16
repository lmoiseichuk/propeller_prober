//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The interface the firmware is written against, held still.** firmware/src/display.rs builds
//! a [`Screen`] and hands it to [`render_band`] a band at a time, and makes the two codes with
//! [`QrGrid::encode`] and [`join_text`] at each start. Every name, field and type it relies on is
//! spelled out below with its type, so a change to any of them -- a field renamed, retyped, added
//! or removed, a parameter changed, a screen added -- stops this test from compiling, here, rather
//! than the firmware's build later.
//!
//! **How a test can hold a type still.** A typed `let` takes a value of exactly that type: `let
//! encode: fn(&str, u8) -> Option<QrGrid> = QrGrid::encode;` compiles only while `encode` takes a
//! `&str` and a `u8` and answers an `Option<QrGrid>`. A literal with a suffix -- `8986u32`,
//! `2.4f32` -- has exactly that type, so a field it is given to must be of it. And a `match` must
//! name every variant of an enum, so one added to [`Page`] is a compile error in `page_name`.

use screen::{
    join_text, render_band, BootHeld, Check, Codes, Idle, Page, QrGrid, Recording, Refusal, Rgb565,
    Run, Screen, Switches, BAND_ROWS, HEIGHT, WIDTH,
};

/// **The panel's size and the band's rows**: 320 across, 240 down, 16 rows a band, and 15 bands
/// make the screen with no row over.
#[test]
fn the_constants_are_the_panels() {
    let width: u32 = WIDTH;
    let height: u32 = HEIGHT;
    let band_rows: u32 = BAND_ROWS;
    assert_eq!((width, height, band_rows), (320, 240, 16));
    assert_eq!(height / band_rows, 15);
    assert_eq!(height % band_rows, 0);
}

/// **`screen::Rgb565` is embedded-graphics' own**, not a type of the same name: the firmware
/// hands these pixels to mipidsi, which takes embedded-graphics' type.
#[test]
fn the_pixel_is_embedded_graphics_rgb565() {
    let pixel: embedded_graphics::pixelcolor::Rgb565 = Rgb565::new(31, 63, 31);
    let ours: Rgb565 = pixel;
    assert_eq!(ours, pixel);
}

/// **The functions' signatures.** A function coerces to a function pointer of its own signature
/// and of no other, so each line fails to compile if a parameter or the result changes type.
#[test]
fn the_functions_keep_their_signatures() {
    let encode: fn(&str, u8) -> Option<QrGrid> = QrGrid::encode;
    let size: fn(&QrGrid) -> u32 = QrGrid::size;
    let module: fn(&QrGrid, u32, u32) -> bool = QrGrid::module;
    let join: fn(&str, &str) -> String = join_text;
    let render: fn(&Screen, u32, &mut [Rgb565]) = render_band;

    // And each one called through its pointer, so the test also runs them.
    let grid = match encode("http://192.168.71.1/", 10) {
        Some(grid) => grid,
        None => panic!("the default address fits version 10"),
    };
    assert_eq!(size(&grid), 25);
    assert!(module(&grid, 0, 0), "a finder pattern's corner is dark");
    assert_eq!(
        join("propeller_A1B2", "++A1B2++"),
        "WIFI:T:WPA;S:propeller_A1B2;P:++A1B2++;;"
    );
    let mut band = vec![Rgb565::new(31, 0, 31); WIDTH as usize * BAND_ROWS as usize];
    render(
        &Screen {
            page: Page::Start,
            above_9v: false,
        },
        0,
        &mut band,
    );
}

/// **Every screen, made with every field named and typed** -- the literals carry their types --
/// and drawn.
#[test]
fn every_struct_keeps_its_fields() {
    let grid: QrGrid = match QrGrid::encode("http://192.168.71.1/", 10) {
        Some(grid) => grid,
        None => panic!("the default address fits version 10"),
    };
    let checks: [Check; 2] = [
        Check {
            part: "card",
            found: true,
        },
        Check {
            part: "HX711",
            found: false,
        },
    ];
    let codes = Codes {
        join: &grid,
        page: &grid,
        network: "propeller_A1B2",
        address: "http://192.168.71.1/",
        checks: &checks,
    };
    let idle = Idle {
        supply_mv: Some(8986u32),
        setting_v: Some(9u32),
        weighed_mass_g: Some(2.4f32),
        card_free_mb: Some(58_312u32),
        last_experiment: Some("2026-12-06_1510_p08a"),
        network: Some("propeller_A1B2"),
        clients: 1u32,
        address: Some("http://192.168.71.1/"),
        checks: &checks,
    };
    let run = Run {
        point: 6u32,
        points: 12u32,
        phase: "dwell",
        rpm: Some(8002.0f32),
        target_rpm: Some(8000.0f32),
        thrust_g: Some(23.9f32),
        power_w: Some(3.019f32),
        current_ma: Some(336.0f32),
        esc_temperature_c: Some(27.0f32),
        remaining_s: Some(651u32),
        watch_rule: Some("watch_power"),
        watch_percent: Some(18.0f32),
        progress: 0.42f32,
    };
    let recording = Recording {
        point: 6u32,
        points: 12u32,
        target_rpm: 8000.0f32,
        window_ends: "15:12:41",
        last_result: Some("7,998 RPM, 23.9 g, 3.02 W"),
    };
    let switches = Switches {
        supply_mv: Some(12_030u32),
        setting_v: Some(12u32),
    };
    let pages = [
        Page::Start,
        Page::Codes(codes),
        Page::Idle(idle),
        Page::Run(run),
        Page::Recording(recording),
        Page::Stopped {
            banner: "Stopped by the watch.",
        },
        Page::Switches(switches),
        Page::BootHeld(BootHeld::Counting { seconds_left: 3u32 }),
        Page::BootHeld(BootHeld::Done),
        Page::BootHeld(BootHeld::Refused(Refusal::Experiment)),
    ];
    let mut names = Vec::new();
    for page in pages {
        names.push(page_name(&page));
        for above_9v in [false, true] {
            let screen = Screen { page, above_9v };
            let mut band = vec![Rgb565::new(31, 0, 31); WIDTH as usize * BAND_ROWS as usize];
            render_band(&screen, 0, &mut band);
        }
    }
    assert_eq!(
        names,
        [
            "start",
            "codes",
            "idle",
            "run",
            "recording",
            "stopped",
            "switches",
            "BOOT held",
            "BOOT held",
            "BOOT held"
        ]
    );
}

/// **The eight screens, by name**: a `match` with an arm for every variant and no catch-all, so a
/// variant added to [`Page`] does not compile here until it is named. The struct variants'
/// fields are bound with their types.
fn page_name(page: &Page) -> &'static str {
    match page {
        Page::Start => "start",
        Page::Codes(_) => "codes",
        Page::Idle(_) => "idle",
        Page::Run(_) => "run",
        Page::Recording(_) => "recording",
        Page::Stopped { banner } => {
            let _: &str = banner;
            "stopped"
        }
        Page::Switches(switches) => {
            let _: Option<u32> = switches.supply_mv;
            let _: Option<u32> = switches.setting_v;
            "switches"
        }
        Page::BootHeld(held) => {
            match held {
                BootHeld::Counting { seconds_left } => {
                    let _: u32 = *seconds_left;
                }
                BootHeld::Done => {}
                BootHeld::Refused(refusal) => match refusal {
                    Refusal::Experiment | Refusal::Armed | Refusal::Busy | Refusal::Flash => {}
                },
            }
            "BOOT held"
        }
    }
}
