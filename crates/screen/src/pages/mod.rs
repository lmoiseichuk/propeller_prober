//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The seven screens, and the band above 9 V**, each laid out as a [`Scene`]: protocol.md,
//! "The screen".
//!
//! | Module | Screen |
//! |---|---|
//! | [`start`] | the logo, 240 pixels tall, at every start |
//! | [`codes`] | the join code and the page's code side by side, the network's name, the page's address, the boot checks |
//! | [`idle`] | the supply's voltage, large, and its setting; the propeller; the card; the last experiment; the network; a word for each check |
//! | [`run`] | point n of N and the phase; the RPM, large, and its target; thrust, power, current, the ESC's temperature, the time left, the watch, the progress |
//! | [`recording`] | before each window: the point, its target, when the window ends, the last point's result |
//! | [`stopped`] | the run page's red banner, word for word |
//! | [`boot_held`] | the seconds left until the Wi-Fi defaults come back |
//! | [`alarm`] | the amber band across the top of every screen above 9 V |
//! | [`colour_bars`] | not a screen of its own: `screen test`'s colour bars, for bring-up |
//!
//! **One visual grammar throughout**: what a value is in grey, [`Face::Caption`]; the value in
//! white, larger; the one number that matters most on a screen in [`Face::Huge`]; amber for what
//! needs attention, red for a stop. Each page spreads its rows down the room it has
//! ([`layout::spread`]), so the same page fits under the band above 9 V and uses the whole
//! screen without it.

pub mod alarm;
pub mod boot_held;
pub mod codes;
pub mod colour_bars;
pub mod idle;
pub mod recording;
pub mod run;
pub mod start;
pub mod stopped;

use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::primitives::Rectangle;

use crate::fonts::Face;
use crate::layout;
use crate::palette;
use crate::scene::{rectangle, Align, Label, Scene};
use crate::{Page, Screen};

/// **The screen laid out**: its page in the room the band above 9 V leaves, and the band over it
/// when the supply is above 9 V.
///
/// `screen.page` is `Copy`, so `match` takes a copy of it and each arm gets the page's values;
/// the scene borrows what the page borrows -- the codes' grids -- for as long as `'a`.
pub fn scene<'a>(screen: &Screen<'a>) -> Scene<'a> {
    let area = layout::content(screen.above_9v);
    let mut scene = match screen.page {
        Page::Start => start::scene(),
        Page::Codes(codes) => codes::scene(&codes, area),
        Page::Idle(idle) => idle::scene(&idle, area),
        Page::Run(run) => run::scene(&run, area),
        Page::Recording(recording) => recording::scene(&recording, area),
        Page::Stopped { banner } => stopped::scene(banner, area),
        Page::BootHeld { seconds_left } => boot_held::scene(seconds_left, area),
    };
    // Drawn last, so it lies over anything under it: on the start screen, the top of the logo.
    if screen.above_9v {
        alarm::draw(&mut scene);
    }
    scene
}

/// **A caption and its value on one baseline**: `caption` in grey [`Face::Caption`] from `x`, a
/// space, then `value` in `colour` -- both inside `room`. Answers where the pair ends, for
/// whatever follows on the line.
///
/// The value is set in the first of `faces` that holds it in the rest of the room, else cut to fit
/// in the last ([`layout::fit_line`]).
#[allow(clippy::too_many_arguments)]
pub fn caption_and_value(
    scene: &mut Scene,
    caption: &str,
    value: &str,
    faces: &[Face],
    x: i32,
    baseline: i32,
    room: Rectangle,
    colour: Rgb565,
) -> i32 {
    let caption_label = Label::new(
        caption,
        Face::Caption,
        x,
        baseline,
        Align::Left,
        room,
        palette::CAPTION,
    );
    let value_x = x + caption_label.width() + Face::Caption.advance();
    scene.text(caption_label);
    let (face, text) = layout::fit_line(faces, value, right_of(room) - value_x);
    let value_label =
        Label::new(&text, face, value_x, baseline, Align::Left, room, colour).cut_from(value);
    let end = value_x + value_label.width();
    scene.text(value_label);
    end
}

/// **A caption and its value as one line in one face**: the first of `faces` in which "caption
/// value" fits `room` across, or the last with the value cut. `top` is the line's top: its cell's,
/// so an accent or a bracket in a name stays inside. Answers the face taken.
#[allow(clippy::too_many_arguments)]
pub fn line_of(
    scene: &mut Scene,
    caption: &str,
    value: &str,
    faces: &[Face],
    x: i32,
    top: i32,
    room: Rectangle,
    colour: Rgb565,
) -> Face {
    let whole = format!("{caption} {value}");
    let width = right_of(room) - x;
    // The first face the whole line fits in; failing all, the last.
    let mut face = match faces.last() {
        Some(face) => *face,
        None => Face::Small,
    };
    for candidate in faces {
        if candidate.width(&whole) <= width {
            face = *candidate;
            break;
        }
    }
    let baseline = top + face.baseline();
    let caption_label = Label::new(
        caption,
        face,
        x,
        baseline,
        Align::Left,
        room,
        palette::CAPTION,
    );
    let value_x = x + caption_label.width() + face.advance();
    scene.text(caption_label);
    let text = crate::fonts::fit(face, value, right_of(room) - value_x);
    scene.text(
        Label::new(&text, face, value_x, baseline, Align::Left, room, colour).cut_from(value),
    );
    face
}

/// **A bar**: a track of [`palette::TRACK`] `area` wide, its first `share` -- 0 to 1 -- filled with
/// `colour`. A share below 0 is an empty bar, above 1 a full one, and not a number an empty one.
pub fn bar(scene: &mut Scene, area: Rectangle, share: f32, colour: Rgb565) {
    scene.fill(area, palette::TRACK);
    let share = match share {
        share if share.is_nan() => 0.0,
        share => share.clamp(0.0, 1.0),
    };
    let filled = (area.size.width as f32 * share).round() as i32;
    if filled > 0 {
        scene.fill(
            rectangle(
                area.top_left.x,
                area.top_left.y,
                filled,
                area.size.height as i32,
            ),
            colour,
        );
    }
}

/// The right edge of `area`: one past its last column.
pub fn right_of(area: Rectangle) -> i32 {
    area.top_left.x + area.size.width as i32
}
