//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The run screen**, an experiment under way, redrawn every `status_period_ms` outside the
//! windows: point n of N and the phase; the measured RPM, large, with its target; thrust, power,
//! current, the ESC's temperature, the time left, the watch's nearest rule and the progress
//! (protocol.md, "The screen").
//!
//! ```text
//!   point 6 of 12                     settle
//!   8,002 RPM                                   the RPM in the doubled face
//!   target  8,000          left  10:51          a table of two columns: grey captions,
//!   thrust  23.9 g         power 3.02 W         the values in line after them
//!   current 0.34 A         ESC   27 °C
//!   watch power 18 %          [##.........]     the nearest rule's share of its band
//!   done 42 %                 [#####......]     the experiment's progress
//! ```
//!
//! **The watch's bar fills as the nearest rule nears firing**: 100 % is a stop. It is white below
//! half its band, amber from half, red from four fifths -- and its length says the same to anyone
//! who does not tell the colours apart.

use embedded_graphics::primitives::Rectangle;

use super::{bar, caption_and_value, right_of};
use crate::fonts::Face;
use crate::layout::{self, CONTENT_WIDTH, MARGIN};
use crate::palette;
use crate::scene::{rectangle, Align, Label, Scene};
use crate::words;
use crate::{Run, WIDTH};

/// The phase's room at the right of the first row: "silence", the longest phase, and some.
const PHASE_WIDTH: i32 = 100;

/// The faces a value may take, largest first: 18 point, or 14 for one too wide for its column.
const VALUE_FACES: [Face; 2] = [Face::Value, Face::Caption];

/// **The table's two columns**: where each column's captions start, and where its values start,
/// in line after the column's longest caption -- "current" in the left, "power" in the right. The
/// right column's values have 80 pixels, which "13:20:00" takes in 14 point; the left column's
/// widest, "99,999" in 18 point, ends 14 pixels before the right column's captions.
const LEFT_CAPTIONS: i32 = MARGIN;
const LEFT_VALUES: i32 = MARGIN + 80;
const RIGHT_CAPTIONS: i32 = MARGIN + 166;
const RIGHT_VALUES: i32 = MARGIN + 224;

/// The black kept between the left column's values and the right column's captions.
const COLUMN_GAP: i32 = 6;

/// The bars' height, in pixels.
const BAR_HEIGHT: i32 = 10;

/// Where the bars start: past the longest words before them, "watch thrust 100 %".
const BARS: i32 = MARGIN + 214;

/// **The run screen in `area`**: seven rows spread down it.
///
/// **A row of words is a whole cell of its face**, from the cell's top to its foot: the degree
/// sign, an accent or a bracket stands above the capitals, and the preview's measure says so
/// (STRAYS) for a row cut to the capitals alone. Only the RPM's row, digits and a comma, is cut
/// to what it draws.
pub fn scene<'a>(run: &Run<'a>, area: Rectangle) -> Scene<'a> {
    let mut scene = Scene::new();
    let row = Face::Value.height();
    let heights = [
        row,
        Face::Huge.cap_height() + Face::Huge.descent(),
        row,
        row,
        row,
        row,
        row,
    ];
    let tops = layout::spread(area, &heights);

    point_and_phase(&mut scene, run, tops[0], row);
    speed(&mut scene, run, tops[1], heights[1]);
    let table = [
        (
            ("target", words::rpm(run.target_rpm)),
            ("left", words::duration(run.remaining_s)),
        ),
        (
            ("thrust", words::thrust(run.thrust_g)),
            ("power", words::watts(run.power_w)),
        ),
        (
            ("current", words::amperes(run.current_ma)),
            ("ESC", words::celsius(run.esc_temperature_c)),
        ),
    ];
    for (index, (left, right)) in table.iter().enumerate() {
        let top = tops[2 + index];
        let left_room = rectangle(
            LEFT_CAPTIONS,
            top,
            RIGHT_CAPTIONS - COLUMN_GAP - LEFT_CAPTIONS,
            row,
        );
        let right_room = rectangle(
            RIGHT_CAPTIONS,
            top,
            WIDTH as i32 - MARGIN - RIGHT_CAPTIONS,
            row,
        );
        cell(&mut scene, left.0, &left.1, LEFT_VALUES, left_room);
        cell(&mut scene, right.0, &right.1, RIGHT_VALUES, right_room);
    }
    watch(&mut scene, run, tops[5], row);
    let done = words::percent(Some(run.progress * 100.0));
    let done_room = rectangle(MARGIN, tops[6], BARS - MARGIN - COLUMN_GAP, row);
    let baseline = tops[6] + Face::Value.baseline();
    caption_and_value(
        &mut scene,
        "done",
        &done,
        &VALUE_FACES,
        MARGIN,
        baseline,
        done_room,
        palette::TEXT,
    );
    bar(&mut scene, bar_area(baseline), run.progress, palette::TEXT);
    scene
}

/// **One cell of the table**: its caption in grey at the room's left, its value in white from
/// `value_x`, both on the row's baseline -- the value in 18 point, or 14 if 18 does not fit.
fn cell(scene: &mut Scene, caption: &str, value: &str, value_x: i32, room: Rectangle) {
    let baseline = room.top_left.y + Face::Value.baseline();
    scene.text(Label::new(
        caption,
        Face::Caption,
        room.top_left.x,
        baseline,
        Align::Left,
        room,
        palette::CAPTION,
    ));
    let (face, text) = layout::fit_line(&VALUE_FACES, value, right_of(room) - value_x);
    scene.text(
        Label::new(
            &text,
            face,
            value_x,
            baseline,
            Align::Left,
            room,
            palette::TEXT,
        )
        .cut_from(value),
    );
}

/// "point 6 of 12" at the left, the phase at the right.
fn point_and_phase(scene: &mut Scene, run: &Run, top: i32, height: i32) {
    let baseline = top + Face::Value.baseline();
    let phase_room = rectangle(
        WIDTH as i32 - MARGIN - PHASE_WIDTH,
        top,
        PHASE_WIDTH,
        height,
    );
    let point_room = rectangle(
        MARGIN,
        top,
        CONTENT_WIDTH - PHASE_WIDTH - COLUMN_GAP,
        height,
    );
    let point = format!("{} of {}", run.point, run.points);
    caption_and_value(
        scene,
        "point",
        &point,
        &VALUE_FACES,
        MARGIN,
        baseline,
        point_room,
        palette::TEXT,
    );
    let (face, phase) = layout::fit_line(&VALUE_FACES, run.phase, PHASE_WIDTH);
    scene.text(
        Label::new(
            &phase,
            face,
            right_of(phase_room),
            baseline,
            Align::Right,
            phase_room,
            palette::TEXT,
        )
        .cut_from(run.phase),
    );
}

/// **The measured RPM in the doubled face**, "RPM" beside it on its baseline. The row reaches
/// below the baseline for the thousands' comma.
fn speed(scene: &mut Scene, run: &Run, top: i32, height: i32) {
    let room = rectangle(MARGIN, top, CONTENT_WIDTH, height);
    let baseline = top + Face::Huge.cap_height();
    let rpm = Label::new(
        &words::rpm(run.rpm),
        Face::Huge,
        MARGIN,
        baseline,
        Align::Left,
        room,
        palette::TEXT,
    );
    let unit_x = MARGIN + rpm.width() + Face::Large.advance() / 2;
    scene.text(rpm);
    scene.text(Label::new(
        "RPM",
        Face::Large,
        unit_x,
        baseline,
        Align::Left,
        room,
        palette::TEXT,
    ));
}

/// The rule's name as the screen says it: "watch_power" is "power".
fn rule_name(rule: &str) -> &str {
    match rule.strip_prefix("watch_") {
        Some(name) => name,
        None => rule,
    }
}

/// A bar beside a row of words whose baseline is `baseline`: as tall as [`BAR_HEIGHT`], in the
/// middle of the capitals, from [`BARS`] to the right margin.
fn bar_area(baseline: i32) -> Rectangle {
    let top = baseline - (Face::Value.cap_height() + BAR_HEIGHT) / 2;
    rectangle(BARS, top, WIDTH as i32 - MARGIN - BARS, BAR_HEIGHT)
}

/// **The watch's nearest rule and its share of its band**, in words and as a bar.
fn watch(scene: &mut Scene, run: &Run, top: i32, height: i32) {
    let baseline = top + Face::Value.baseline();
    let words_room = rectangle(MARGIN, top, BARS - MARGIN - COLUMN_GAP, height);
    let value = match run.watch_rule {
        Some(rule) => format!("{} {}", rule_name(rule), words::percent(run.watch_percent)),
        None => words::NONE.to_owned(),
    };
    caption_and_value(
        scene,
        "watch",
        &value,
        &VALUE_FACES,
        MARGIN,
        baseline,
        words_room,
        palette::TEXT,
    );
    let share = match (run.watch_rule, run.watch_percent) {
        (Some(_), Some(percent)) => percent / 100.0,
        _ => 0.0,
    };
    let colour = match share {
        share if share >= 0.8 => palette::RED,
        share if share >= 0.5 => palette::AMBER,
        _ => palette::TEXT,
    };
    bar(scene, bar_area(baseline), share, colour);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::content;

    #[test]
    fn a_rule_is_named_without_its_prefix() {
        assert_eq!(rule_name("watch_power"), "power");
        assert_eq!(rule_name("trip"), "trip");
    }

    /// **The widest of every value still fits, under the band**: every label inside its room,
    /// none cut.
    #[test]
    fn the_widest_run_screen_fits_under_the_band() {
        let run = Run {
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
            watch_percent: Some(100.0),
            progress: 1.0,
        };
        for above_9v in [false, true] {
            let laid = scene(&run, content(above_9v));
            for label in laid.labels() {
                assert!(label.fits(), "{:?} in {:?}", label.text(), label.room());
                assert!(
                    !label.was_cut(),
                    "{:?} cut from {:?}",
                    label.text(),
                    label.wanted()
                );
            }
        }
    }
}
