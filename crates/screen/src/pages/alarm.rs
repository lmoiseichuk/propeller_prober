//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The band above 9 V**: amber across the top of every screen while the supply is above 9 V,
//! as the pages carry their banner -- protocol.md, "The supply": above 9 V full throttle nears
//! breaking a print.
//!
//! **Over every page, in the same place**: [`ALARM_HEIGHT`] rows at the top, which every
//! page leaves to it while it stands (layout.rs, `content`). The start screen's logo is 240 pixels
//! tall, the whole screen, so there the band lies over the top of the logo for its five seconds.

use crate::fonts::Face;
use crate::layout::ALARM_HEIGHT;
use crate::palette;
use crate::scene::{rectangle, Align, Label, Scene};
use crate::WIDTH;

/// What the band says, in black on amber.
pub const TEXT: &str = "SUPPLY ABOVE 9 V";

/// **The band, over whatever is drawn already**: amber, and its words centred on it in
/// [`Face::Value`], whose capitals stand in the middle of its rows -- 14 of its 24, five clear
/// above and below.
pub fn draw(scene: &mut Scene) {
    let area = rectangle(0, 0, WIDTH as i32, ALARM_HEIGHT);
    scene.fill(area, palette::AMBER);
    let face = Face::Value;
    let cap_top = (ALARM_HEIGHT - face.cap_height()) / 2;
    scene.text(Label::new(
        TEXT,
        face,
        WIDTH as i32 / 2,
        cap_top + face.cap_height(),
        Align::Centre,
        area,
        palette::ON_AMBER,
    ));
}
