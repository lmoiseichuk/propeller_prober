//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The codes, read back off the drawn screen as a phone would read them** (pages/codes.rs):
//! rqrr, a decoder that knows nothing of how they were drawn, finds both codes on every codes
//! screen and reads each as its text -- the defaults, a long name, the longest settings at version
//! 10, names and passphrases with every character the join code escapes, and one that could be
//! read as hexadecimal -- with and without the band above 9 V. And each code stands on its quiet
//! zone, four modules of white all round.

mod screens;

use embedded_graphics::pixelcolor::Rgb565;
use screen::layout::content;
use screen::pages::codes::{self, QUIET_ZONE};
use screen::{join_text, render_band, Check, Codes, Page, QrGrid, Screen, HEIGHT, WIDTH};

/// The codes screen drawn whole.
fn drawn(codes: Codes, above_9v: bool) -> Vec<Rgb565> {
    let screen = Screen {
        page: Page::Codes(codes),
        above_9v,
    };
    let mut frame = vec![Rgb565::new(31, 0, 31); WIDTH as usize * HEIGHT as usize];
    render_band(&screen, 0, &mut frame);
    frame
}

/// **Every codes screen the preview draws reads back**: both its codes, as their texts.
#[test]
fn every_codes_screen_reads_back() {
    let fixtures = screens::Fixtures::new();
    let mut screens_read = 0;
    for picture in screens::pictures(&fixtures) {
        let Page::Codes(_) = picture.screen.page else {
            continue;
        };
        let mut frame = vec![Rgb565::new(0, 0, 0); WIDTH as usize * HEIGHT as usize];
        render_band(&picture.screen, 0, &mut frame);
        let read = screens::read_codes(&frame);
        assert_eq!(read.unreadable, 0, "{}", picture.file);
        assert_eq!(picture.codes.len(), 2, "{}", picture.file);
        for text in &picture.codes {
            assert!(screens::was_read(&read, text), "{}: {text}", picture.file);
        }
        screens_read += 1;
    }
    assert!(screens_read >= 10, "{screens_read} codes screens");
}

/// **What the join code escapes reads back as it was written**: a name and a passphrase with each
/// of `\ ; , : "`, and a name that could be read as hexadecimal, quoted.
#[test]
fn escaped_and_quoted_settings_read_back() {
    let page = QrGrid::encode("http://192.168.71.1/", 10).expect("fits");
    let checks = [Check {
        part: "card",
        found: true,
    }];
    let settings = [
        ("lab;bench,2", "pass\\word:\"with\";all,five"),
        ("CAFE1234", "0123456789abcdef"),
    ];
    for (name, passphrase) in settings {
        let text = join_text(name, passphrase);
        let join = QrGrid::encode(&text, 10).expect("fits");
        let frame = drawn(
            Codes {
                join: &join,
                page: &page,
                network: name,
                address: "http://192.168.71.1/",
                checks: &checks,
            },
            false,
        );
        let read = screens::read_codes(&frame);
        assert!(screens::was_read(&read, &text), "{text}");
    }
}

/// **Each code stands on four modules of white all round**, at the module size the screen chose:
/// every pixel of the quiet zone is the codes' light, for the defaults and the longest settings.
#[test]
fn each_code_has_its_quiet_zone() {
    let fixtures = screens::Fixtures::new();
    let pairs = [
        (&fixtures.join_default, &fixtures.page_default, 4),
        (&fixtures.join_longest, &fixtures.page_longest, 3),
    ];
    for (join, page, module) in pairs {
        let codes = Codes {
            join,
            page,
            network: "n",
            address: "a",
            checks: &fixtures.all_found,
        };
        for above_9v in [false, true] {
            let area = content(above_9v);
            let plan = codes::plan(&codes, area);
            assert_eq!(plan.module, module, "version {}", join.version());
            let frame = drawn(codes, above_9v);
            let scene = screen::pages::scene(&Screen {
                page: Page::Codes(codes),
                above_9v,
            });
            let mut squares = 0;
            for mark in scene.marks() {
                let screen::scene::Mark::Code {
                    grid,
                    top_left,
                    module,
                    ..
                } = mark
                else {
                    continue;
                };
                squares += 1;
                let zone = QUIET_ZONE * module;
                let side = grid.size() as i32 * module;
                // Every pixel within `zone` of the code, outside it, is light.
                for y in top_left.y - zone..top_left.y + side + zone {
                    for x in top_left.x - zone..top_left.x + side + zone {
                        let inside_code = x >= top_left.x
                            && x < top_left.x + side
                            && y >= top_left.y
                            && y < top_left.y + side;
                        if inside_code {
                            continue;
                        }
                        let pixel = frame[y as usize * WIDTH as usize + x as usize];
                        assert_eq!(pixel, screen::palette::QR_LIGHT, "({x}, {y})");
                    }
                }
            }
            assert_eq!(squares, 2);
        }
    }
}
