//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **propeller_prober's screen without its hardware**: what colour each pixel of the 2.8-inch
//! ILI9341 is, drawn the same on the board and in a desktop preview. The firmware asks for a band
//! of sixteen rows at a time ([`render_band`]) and sends it over SPI; `cargo run --example
//! preview` asks for every band of every screen and writes PNGs, so a layout is seen and measured
//! on the desktop before it is flashed.
//!
//! The screens are protocol.md's, "The screen": **start**, the logo; **codes**, the join code and
//! the page's code; **idle**; **run**; **recording**; **stopped**, the run page's red banner;
//! **switches**, the PD trigger's switches while someone sets them; and **BOOT held**. Above 9 V,
//! every one of them carries the amber band.
//!
//! ## The panel, in landscape
//!
//! The ILI9341 is 240 x 320 pixels, mounted turned: **320 across and 240 down** here, the
//! firmware setting the panel's rotation. Its pixels are RGB565, two bytes each on the wire; a
//! band is handed over as embedded-graphics' [`Rgb565`] values, and the firmware puts them on
//! the wire in the order the panel takes them.
//!
//! ## The modules
//!
//! | Module | What it holds |
//! |---|---|
//! | [`band`] | some whole rows of the screen in a buffer the caller owns, as an embedded-graphics target that drops what falls outside them |
//! | [`palette`] | every colour: black, white text, grey captions, the amber band, the red banner |
//! | [`fonts`] | the faces -- ProFont at four sizes and one doubled -- and their measures, counted from the font |
//! | [`scene`] | a screen as marks -- fills, labels that know their room, a QR code's modules, the logo -- drawn into a band |
//! | [`layout`] | the margins, rows spread down the screen, a line fitted to its room, words wrapped and laid in a grid |
//! | [`words`] | numbers as the screen prints them: RPM, volts, grams, watts, amperes, degrees, durations, the card's space |
//! | [`qr`] | [`QrGrid`], a code's modules made once and drawn many times, and [`join_text`], the Wi-Fi string |
//! | [`runs`] | runs of pixels, PackBits' scheme over whole RGB565 pixels -- shared with build.rs |
//! | [`raster`] | a picture with transparency made into the panel's pixels: laid onto black, each row as runs -- shared with build.rs |
//! | [`pages`] | the eight screens and the band above 9 V, each laid out as a [`scene::Scene`] |
//!
//! ## Drawn band by band
//!
//! The firmware has no frame buffer: 320 x 240 x 2 bytes is 153,600 bytes, and a band of sixteen
//! rows is 10,240. So [`render_band`] lays the screen out as a [`scene::Scene`] -- a few dozen
//! marks -- and draws into the band only the marks that meet its rows; fifteen bands make the
//! screen. A band drawn this way is pixel for pixel the same rows of a whole-frame render: the
//! tests and the preview check that for every screen.

// **An `Option`'s two outcomes are spelled out in a `match` here**, `Some` and `None` each with its
// own arm, rather than folded into `unwrap_or`, `map` or `?`: explicit over terse, so the code
// reads plainly to someone learning the language. Clippy suggests the folds; these lints are
// allowed for the whole crate so that it does not.
#![allow(
    clippy::manual_unwrap_or,
    clippy::manual_unwrap_or_default,
    clippy::manual_map,
    clippy::question_mark
)]

pub mod band;
pub mod fonts;
pub mod layout;
pub mod pages;
pub mod palette;
pub mod qr;
pub mod raster;
pub mod runs;
pub mod scene;
pub mod words;

// `pub use` makes an item visible under a second path -- `screen::Rgb565` as well as
// `embedded_graphics::pixelcolor::Rgb565` -- so the firmware names the pixel type through this
// crate and can never pick up a different one. It is the same type, not a copy.
pub use embedded_graphics::pixelcolor::Rgb565;
pub use qr::{join_text, QrGrid};

/// The panel in landscape, in pixels: 320 across.
pub const WIDTH: u32 = 320;
/// And 240 down.
pub const HEIGHT: u32 = 240;

/// Rows drawn and sent at a time: **15 bands make the screen**, 240 / 16.
pub const BAND_ROWS: u32 = 16;

/// The pixels of one band: 320 x 16 = 5,120, 10,240 bytes on the wire.
pub const BAND_PIXELS: usize = WIDTH as usize * BAND_ROWS as usize;

/// **One boot check**: a part, or the card or the Wi-Fi, and whether it was found at start.
///
/// `'a` is a *lifetime*: the struct borrows its text, `part`, from whoever made it, for as long as
/// `'a`. The firmware keeps the words as `&'static str` constants, and a borrowed `&str` costs no
/// copy. `Clone, Copy` let a check be passed around by value: it is two words of memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Check<'a> {
    /// What was checked, as the screen names it: "card", "config.json", "HX711", "INA226",
    /// "SDP810", "BMP280", "SHT45", "QMI8658C", "Wi-Fi".
    pub part: &'a str,
    /// Whether it answered at start.
    pub found: bool,
}

/// **The codes screen**: two QR codes side by side, the join code on the left and the page's
/// code on the right, with the network's name, the page's address and the boot checks under them
/// (pages/codes.rs).
#[derive(Clone, Copy, Debug)]
pub struct Codes<'a> {
    /// The join code: `WIFI:T:WPA;S:<name>;P:<passphrase>;;` ([`join_text`]), made at start.
    pub join: &'a QrGrid,
    /// The page's code: its address, `http://192.168.71.1/` by default.
    pub page: &'a QrGrid,
    /// The network's name -- never the passphrase, which is only ever inside the join code.
    pub network: &'a str,
    /// The page's address, as the page's code carries it.
    pub address: &'a str,
    /// The boot checks: "all parts found", or those missing.
    pub checks: &'a [Check<'a>],
}

/// **The idle screen**: the supply's voltage, large, with its setting; the weighed propeller; the
/// card's space; the last experiment; the network's name, its clients and the page's address;
/// a word for each boot check (pages/idle.rs). `None` is a reading the board does not have, and
/// the screen says so rather than showing a number it does not know.
#[derive(Clone, Copy, Debug)]
pub struct Idle<'a> {
    /// The supply's voltage, the INA226's bus voltage, in millivolts.
    pub supply_mv: Option<u32>,
    /// The setting the voltage matched at rest, 5, 9, 12, 15 or 20; `None` while it matches none.
    pub setting_v: Option<u32>,
    /// The propeller's mass as the cell weighs it, in grams.
    pub weighed_mass_g: Option<f32>,
    /// The card's free space, in megabytes; `None` without a card.
    pub card_free_mb: Option<u32>,
    /// The last experiment, as the firmware words it: its id, say.
    pub last_experiment: Option<&'a str>,
    /// The network's name; `None` with the Wi-Fi off.
    pub network: Option<&'a str>,
    /// The live clients, browsers and the USB console.
    pub clients: u32,
    /// The page's address; `None` with the Wi-Fi off.
    pub address: Option<&'a str>,
    /// Every boot check, found or not, each shown as a word.
    pub checks: &'a [Check<'a>],
}

/// **The run screen**: point n of N and the phase; the measured RPM, large, with its target;
/// thrust, power, current, the ESC's temperature, the time left, the watch's nearest rule and the
/// progress (pages/run.rs).
#[derive(Clone, Copy, Debug)]
pub struct Run<'a> {
    /// The point, counted from 1 in its leg.
    pub point: u32,
    /// The points in the leg.
    pub points: u32,
    /// The phase, as the status line names it: `silence`, `arm`, `zero`, `ramp`, `settle`,
    /// `dwell`, `save` or `turn`.
    pub phase: &'a str,
    /// The measured speed, in RPM.
    pub rpm: Option<f32>,
    /// The speed it is held at.
    pub target_rpm: Option<f32>,
    /// Thrust, in grams.
    pub thrust_g: Option<f32>,
    /// Electrical power at the ESC, in watts.
    pub power_w: Option<f32>,
    /// Current, in milliamperes.
    pub current_ma: Option<f32>,
    /// The ESC's temperature, in degrees Celsius.
    pub esc_temperature_c: Option<f32>,
    /// The time left, in seconds.
    pub remaining_s: Option<u32>,
    /// The watch's nearest rule: `watch_thrust`, `watch_power`, `watch_sound` or `watch_speed`.
    pub watch_rule: Option<&'a str>,
    /// How far along its band that rule's excursion is, in percent: 100 fires it.
    pub watch_percent: Option<f32>,
    /// The experiment's progress, 0 to 1.
    pub progress: f32,
}

/// **The recording screen**, drawn once before each window and left up through it: the point, its
/// target, when the window ends, the last point's result (pages/recording.rs).
#[derive(Clone, Copy, Debug)]
pub struct Recording<'a> {
    /// The point, counted from 1 in its leg.
    pub point: u32,
    /// The points in the leg.
    pub points: u32,
    /// The point's target, in RPM.
    pub target_rpm: f32,
    /// When the window ends, as the firmware words it: "15:12:41", say.
    pub window_ends: &'a str,
    /// The last point's result, as the firmware words it; `None` before the first.
    pub last_result: Option<&'a str>,
}

/// **The switches screen**: the supply's voltage and the setting it matches, beside the PD
/// trigger's switches -- which of them ask for which voltage, the matched setting's row marked --
/// while someone sets them (pages/switches.rs).
#[derive(Clone, Copy, Debug)]
pub struct Switches {
    /// The supply's voltage, the INA226's bus voltage averaged over 1 s, in millivolts.
    pub supply_mv: Option<u32>,
    /// The setting that voltage matches now, 5, 9, 12, 15 or 20; `None` while it matches none.
    pub setting_v: Option<u32>,
}

/// **The BOOT held screen**: while the board's BOOT button is held, the seconds left until the
/// Wi-Fi defaults come back; at the end of the 5 s, what came of them (pages/boot_held.rs).
///
/// An enum, so that the screen is one of the three and never a count with an outcome beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BootHeld {
    /// BOOT held: the seconds left, 5 at the press and 1 in the last second.
    Counting { seconds_left: u32 },
    /// The 5 s are done: the defaults are back, for the next restart.
    Done,
    /// The 5 s are done, and the defaults did not come back: why.
    Refused(Refusal),
}

/// **Why the Wi-Fi defaults did not come back** at the end of a BOOT hold: the refusals of `wifi
/// defaults`, whose work the hold is, each with its words on the screen
/// ([`pages::boot_held::reason`]), so that the preview measures every one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// An experiment runs, and owns the flash until its end: `experiment_running`.
    Experiment,
    /// The motor is armed, and a write to the flash would hold up its frames: `armed`.
    Armed,
    /// A recording runs, or its files are looked for or written, or a zero or an average runs:
    /// `busy`.
    Busy,
    /// The flash did not take them: `nvs`.
    Flash,
}

impl Refusal {
    /// Every refusal, for the tests and the preview.
    pub const ALL: [Refusal; 4] = [
        Refusal::Experiment,
        Refusal::Armed,
        Refusal::Busy,
        Refusal::Flash,
    ];
}

/// **Which screen**, and what it shows.
///
/// An `enum` whose variants carry data: `Page::Run(run)` is a page that *is* the run screen and
/// holds its values, so a page can never be the run screen with the idle screen's numbers. A
/// `match` on it must name every variant, so a screen added here cannot be forgotten by
/// [`pages::scene`].
#[derive(Clone, Copy, Debug)]
pub enum Page<'a> {
    /// The logo, 240 pixels tall, for 5 s at every start.
    Start,
    /// The two codes, until a client makes contact.
    Codes(Codes<'a>),
    /// Between experiments.
    Idle(Idle<'a>),
    /// An experiment running, outside its windows.
    Run(Run<'a>),
    /// Before each window.
    Recording(Recording<'a>),
    /// After a stop: the run page's red banner, word for word.
    Stopped { banner: &'a str },
    /// The PD trigger's switches, from a change of the supply until 30 s after the last.
    Switches(Switches),
    /// The BOOT button held: the seconds left until the Wi-Fi defaults come back, then what came
    /// of them.
    BootHeld(BootHeld),
}

/// **What the screen shows**: a page, and whether the supply is above 9 V -- the voltage held at
/// rest above 9.9 V, as the firmware judges it -- which puts the amber band over every page
/// (pages/alarm.rs).
#[derive(Clone, Copy, Debug)]
pub struct Screen<'a> {
    pub page: Page<'a>,
    pub above_9v: bool,
}

/// **Draw rows `first_row .. first_row + BAND_ROWS` of the screen into `band`**, `BAND_ROWS` x
/// `WIDTH` pixels, row-major: the top row's 320 pixels first, left to right.
///
/// **Every pixel of the band is painted**, the black background first, so the buffer need not be
/// cleared beforehand and nothing of the band drawn before it is left behind.
///
/// A buffer that holds more whole rows is drawn as far as it goes -- a whole frame, 320 x 240,
/// with `first_row` 0, is the whole screen, which is how the tests and the preview check the
/// bands. Pixels after the last whole row are left as they are.
///
/// The screen is laid out again for each band ([`pages::scene`]): a few dozen marks, some
/// numbers formatted, and nothing measured that a band does not need -- far less than drawing
/// the band's 5,120 pixels.
pub fn render_band(screen: &Screen, first_row: u32, band: &mut [Rgb565]) {
    let scene = pages::scene(screen);
    let mut target = band::Band::new(band, first_row);
    // The band's own rows: every one of them is painted, the background first.
    let rows = target.area();
    scene.draw(&mut target, &rows);
}

/// **Draw rows `first_row .. first_row + BAND_ROWS` of `screen test`'s colour bars into `band`**,
/// as [`render_band`] draws a screen: red, green, blue, white and black from the left
/// (pages/colour_bars.rs). For bring-up, and not a [`Page`]: the band above 9 V is not drawn over
/// it.
pub fn render_colour_bars(first_row: u32, band: &mut [Rgb565]) {
    let scene = pages::colour_bars::scene();
    let mut target = band::Band::new(band, first_row);
    let rows = target.area();
    scene.draw(&mut target, &rows);
}
