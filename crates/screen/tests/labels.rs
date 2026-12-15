//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **Every label on every screen fits its room**, overlaps no other, is painted over by nothing,
//! stays on the glass and off the codes' quiet zones -- the preview's checks, held by `cargo test`
//! on the same screens -- and **cut only
//! where a screen is given more than it can hold**: the longest settings' codes, whose text loses
//! lines under the band above 9 V, and the widest recording, whose result is cut at two lines.
//! A cut anywhere else fails here, so a layout that starts to cut is seen.
//!
//! **Legible from a seat**: the screens read across the bench -- run, recording, stopped, BOOT
//! held, and the switches, read with a hand on the trigger -- set nothing in the 12-point face,
//! the one face here below 14 points.

mod screens;

use screen::fonts::Face;

/// The screens allowed a cut label, by file name.
const CUT_ALLOWED: [&str; 4] = [
    "codes_longest",
    "codes_longest_above_9v",
    "recording_widest",
    "recording_widest_above_9v",
];

/// The screens read from a seat, by the start of their file names.
const READ_FROM_A_SEAT: [&str; 5] = ["run", "recording", "stopped", "boot_held", "switches"];

#[test]
fn every_label_fits_and_is_cut_only_where_allowed() {
    let fixtures = screens::Fixtures::new();
    for picture in screens::pictures(&fixtures) {
        let scene = screen::pages::scene(&picture.screen);
        let problems = screens::problems(&scene);
        assert!(problems.is_empty(), "{}: {problems:#?}", picture.file);
        let mut cut = false;
        for label in scene.labels() {
            if label.was_cut() {
                cut = true;
            }
        }
        let allowed = CUT_ALLOWED.contains(&picture.file.as_str());
        assert!(!cut || allowed, "{}: a label was cut", picture.file);
    }
}

#[test]
fn nothing_read_from_a_seat_is_set_in_12_point() {
    let fixtures = screens::Fixtures::new();
    for picture in screens::pictures(&fixtures) {
        let mut from_a_seat = false;
        for start in READ_FROM_A_SEAT {
            if picture.file.starts_with(start) {
                from_a_seat = true;
            }
        }
        if !from_a_seat {
            continue;
        }
        let scene = screen::pages::scene(&picture.screen);
        for label in scene.labels() {
            assert_ne!(
                label.face(),
                Face::Small,
                "{}: {:?}",
                picture.file,
                label.text()
            );
        }
    }
}
