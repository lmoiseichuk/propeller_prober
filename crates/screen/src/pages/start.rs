//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The start screen: the logo, 240 pixels tall**, for 5 s at every start (protocol.md, "The
//! screen"; the firmware keeps the time). m2, the projects' mascot -- a ginger cat in a slate-blue
//! felt hat with a red band, winking, a crook in its paw, in a bold dark outline and a cream
//! sticker rim -- in colour on the screen's black, centred: the screen's full height, 39 pixels in
//! from the left and 39 from the right for its 242 across.
//!
//! **Its pixels**: the raster, `assets/logo.png`, is turned into runs of pixels while the crate is
//! built (build.rs, raster.rs): its alpha laid onto black, narrowed to RGB565, each row encoded on
//! its own, and a table of where each row starts. tests/start.rs checks every pixel drawn against
//! the raster itself, and counts what the image carries.

use embedded_graphics::prelude::{Point, Size};

use crate::scene::{Mark, Runs, Scene};
use crate::{HEIGHT, WIDTH};

// **The logo's size and the table of its row starts**, written by build.rs from the raster:
// `LOGO_WIDTH`, `LOGO_HEIGHT` and `LOGO_ROW_STARTS`. `include!` pastes the file's items here as if
// written in this module; `concat!(env!("OUT_DIR"), ...)` names the file where Cargo built it, so
// no path of the computer doing the build is written in the source.
include!(concat!(env!("OUT_DIR"), "/logo.rs"));

/// **Where its top-left pixel lands**: centred on the screen. Integer halves of the space left: an
/// odd space would put the extra pixel on the right and at the foot.
pub const TOP_LEFT: Point = Point::new(
    (WIDTH as i32 - LOGO_WIDTH as i32) / 2,
    (HEIGHT as i32 - LOGO_HEIGHT as i32) / 2,
);

/// **The logo**: its packets from build.rs, `include_bytes!` putting them in the firmware's image,
/// in flash, and its row starts from the generated table.
///
/// A `static`, made by the compiler: `Runs::new` checks the table against the packets as it does,
/// so a table that disagreed would stop the build. `&LOGO_ROW_STARTS` lends the generated constant
/// array for the program's whole life.
pub static LOGO: Runs = Runs::new(
    TOP_LEFT,
    Size::new(LOGO_WIDTH, LOGO_HEIGHT),
    include_bytes!(concat!(env!("OUT_DIR"), "/logo.runs")),
    &LOGO_ROW_STARTS,
);

/// **The start screen**: the logo, its one mark, on black.
pub fn scene() -> Scene<'static> {
    let mut scene = Scene::new();
    scene.push(Mark::Picture(LOGO));
    scene
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The logo is the screen's height, and centred across it.
    #[test]
    fn the_logo_is_the_screens_height_and_centred() {
        assert_eq!(LOGO_HEIGHT, HEIGHT);
        let area = LOGO.area();
        assert_eq!(area.top_left.y, 0);
        let left = area.top_left.x;
        let right = WIDTH as i32 - left - LOGO_WIDTH as i32;
        assert!((left - right).abs() <= 1, "{left} and {right}");
    }
}
