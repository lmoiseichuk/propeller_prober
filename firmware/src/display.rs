//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The display: the 2.8-inch ILI9341 over the perfboard, on SPI2 with DMA, in
//! mode 0 at 10 MHz (doc/pinmap.md, "The display"), drawn by its own thread
//! from what the main loop last asked it to show.
//!
//! **What a screen shows is the `screen` crate's** (crates/screen): it draws
//! any page band by band, the same on the board and in its desktop preview.
//! This module only moves bands to the glass:
//!
//! - the main loop puts the latest [`Shown`] into [`ASKED`] and goes on; the
//!   display's thread takes the latest one, so a slow redraw never holds the
//!   main loop and never falls behind by more than one picture;
//! - each band is drawn into one buffer, and **sent only when its pixels
//!   changed** since it was last sent, judged by a hash of them: a voltage's
//!   digits changing cost their band, not the screen;
//! - nothing is drawn while [`Shown`] says a recording, a zero or an average
//!   runs (protocol.md, "The screen": no update inside them), as the SPI's
//!   currents would reach the microphones and the cell;
//! - **each picture asked has a number** ([`show`] answers it), and the
//!   thread publishes the number of the last one it put whole on the glass
//!   ([`drawn`]): an experiment opens a recording's window once its recording
//!   page is there (crate::sequencer).
//!
//! **Its pins are pinmap.rs's `DISPLAY_*`**, which [`start`] makes on core 0.
//! The RESET pin is the header's RC network and the backlight is tied to the
//! module's VCC, both None there, so `init` resets by command and nothing
//! drives the light; given pins, they are driven ([`drive_light_and_reset`]).
//! With no data in, `DISPLAY_DATA_IN` None, the panel is drawn and never read.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use esp_idf_svc::hal::delay::Ets;
use esp_idf_svc::hal::task::thread::ThreadSpawnConfiguration;
use esp_idf_svc::hal::gpio::{AnyIOPin, AnyOutputPin, PinDriver};
use esp_idf_svc::hal::spi::config::{Config as SpiConfig, DriverConfig, MODE_0};
use esp_idf_svc::hal::spi::{Dma, SpiAnyPins, SpiDeviceDriver, SpiDriver};
use esp_idf_svc::hal::units::Hertz;
use esp_idf_svc::sys::{self, EspError};
// The band above 9 V from the voltage held at rest, the crate's rule (crates/experiment's
// supply.rs), never from the setting the voltage matches.
use experiment::supply;
use mipidsi::models::ILI9341Rgb565;
use mipidsi::options::{ColorOrder, Orientation, Rotation};
use mipidsi::{Builder, NoResetPin};
use screen::{BootHeld, Check, Codes, Idle, Page, Recording, Rgb565, Run, Screen, Switches, BAND_ROWS, HEIGHT, WIDTH};

use crate::cores;
use crate::drivers::ili9341::{self, PanelLink};
use crate::lines;
use crate::pinmap;
use crate::placement::{self, Stack};
use crate::wifi::JoinCodes;

/// The SPI clock: the ILI9341's 100 ns write cycle (its datasheet, 18.3.4).
const CLOCK_HZ: u32 = 10_000_000;

/// Reads go slower: its serial read cycle is 150 ns at best.
const READ_CLOCK_HZ: u32 = 1_000_000;

/// The panel's SDO comes in on this pin, pulled up, so that no panel reads
/// 0xFF: pinmap.rs's `DISPLAY_DATA_IN`, -1 for a `None`, when nothing is read.
const DATA_IN_GPIO: i32 = pinmap::gpio_number(pinmap::DISPLAY_DATA_IN);

/// What `probe` says of a panel with no data in, which is never read.
const NOT_READ_BACK: &str = "not read back: DISPLAY_DATA_IN is None in pinmap.rs, so the panel cannot say it is there";

/// How long RESET is held low, when it has a pin: far past the ILI9341's
/// 10 µs; and how long the panel is then given before its first command,
/// the longest its datasheet asks after a reset.
const RESET_LOW: Duration = Duration::from_millis(1);
const RESET_SETTLE: Duration = Duration::from_millis(120);

/// How often the display's thread runs the panel's probe, between pictures.
const PROBE_EVERY: Duration = Duration::from_secs(1);

/// The panel's orientation: landscape, the module's header at the right seen
/// from the front (assembly.md, stage 9), which keeps its pins clear of the
/// stand.
///
/// **Mirrored, in mipidsi's terms, because this module scans its columns the
/// other way from mipidsi's ILI9341 model.** mipidsi's 90 degrees sends MADCTL
/// MX and MV, its 270 degrees MY and MV; this red module's two landscapes are
/// MV alone and MX, MY and MV (the values Adafruit's driver uses for it), so
/// both of mipidsi's came out mirror-written. Its mirror flag toggles MX:
/// 270 degrees mirrored is MX, MY and MV, upright as the display stands.
/// The other way up is 90 degrees, mirrored: MV alone.
const ORIENTATION: Orientation = Orientation { rotation: Rotation::Deg270, mirrored: true };

/// How long the logo stays at every start (protocol.md, "The screen").
pub const LOGO_SECONDS: u64 = 5;

/// The display thread's stack: the screen crate's text layout runs on it.
const STACK_BYTES: usize = 12 * 1024;

/// How often the thread looks for a new picture to draw.
const LOOK: Duration = Duration::from_millis(20);

/// The idle screen's contents, owned, so the main loop can hand them over.
#[derive(Clone, PartialEq)]
pub struct IdleShown {
    pub supply_mv: Option<u32>,
    /// The label of the voltage held at rest: the setting it is within 10 % of.
    pub setting_v: Option<u32>,
    /// The voltage held at rest, in mV, for the band above 9 V.
    pub rest_mv: Option<f32>,
    pub weighed_mass_g: Option<f32>,
    pub card_free_mb: Option<u32>,
    pub last_experiment: Option<String>,
    pub network: Option<String>,
    pub clients: u32,
    pub address: Option<String>,
    /// Each boot check, by the name the screen prints, and whether it passed.
    pub checks: Vec<(&'static str, bool)>,
}

/// The codes screen's contents: the two codes, made once when the Wi-Fi
/// started (crate::wifi) and shared, not copied, through the `Arc`.
#[derive(Clone, PartialEq)]
pub struct CodesShown {
    pub codes: Arc<JoinCodes>,
    /// The supply's voltage held at rest, in mV, for the band above 9 V.
    pub rest_mv: Option<f32>,
    /// Each boot check, by the name the screen prints, and whether it passed.
    pub checks: Vec<(&'static str, bool)>,
}

/// **The recording page's contents** (crates/screen, `Recording`), drawn once
/// before an experiment's window and left up through it: the point, its
/// target, when the window ends, the last point's result; for the silence or
/// the silence after, no point (0 of 0), which the page shows as the silence.
#[derive(Clone, PartialEq)]
pub struct RecordingShown {
    pub point: u32,
    pub points: u32,
    pub target_rpm: f32,
    /// When the window ends, local time: "15:12:41".
    pub window_ends: String,
    pub last_result: Option<String>,
    /// The supply's voltage held at rest, in mV, for the band above 9 V.
    pub rest_mv: Option<f32>,
}

/// **The run page's contents** (crates/screen, `Run`), an experiment under
/// way outside its windows, redrawn every status period: the point and the
/// phase, the speed with its target, thrust, power, current, the ESC's
/// temperature, the time left, the watch's nearest rule and the progress. The
/// experiment's part comes from the sequencer, the measured part from the
/// status line's interval (console.rs).
#[derive(Clone, PartialEq)]
pub struct RunShown {
    pub point: u32,
    pub points: u32,
    /// The phase as the status line words it, "dry " before it in a dry run.
    pub phase: String,
    pub rpm: Option<f32>,
    pub target_rpm: Option<f32>,
    pub thrust_g: Option<f32>,
    pub power_w: Option<f32>,
    pub current_ma: Option<f32>,
    pub esc_temperature_c: Option<f32>,
    pub remaining_s: Option<u32>,
    pub watch_rule: Option<String>,
    pub watch_percent: Option<f32>,
    /// The experiment's progress, 0 to 1.
    pub progress: f32,
    /// The supply's voltage held at rest, in mV, for the band above 9 V.
    pub rest_mv: Option<f32>,
}

/// **The stopped page's contents**: the run page's red banner, word for word
/// (protocol.md, "The screen"), the same sentence `event kind=stopped` carries.
#[derive(Clone, PartialEq)]
pub struct StoppedShown {
    pub banner: String,
    /// The supply's voltage held at rest, in mV, for the band above 9 V.
    pub rest_mv: Option<f32>,
}

/// **The switches page's contents** (crates/screen, `Switches`): the supply's
/// voltage and the setting it matches now, beside the PD trigger's switches,
/// from a change of the supply between two levels until 30 s after the last
/// (crates/experiment's supply.rs). The setting is the voltage's own match of
/// this moment, not the one held for a second, so the marked row follows a
/// switch at once; the band above 9 V follows the voltage now too.
#[derive(Clone, PartialEq)]
pub struct SwitchesShown {
    pub supply_mv: Option<u32>,
    pub setting_v: Option<u32>,
}

/// **The BOOT held page's contents** (crates/screen, `BootHeld`): the seconds left of the BOOT
/// button's 5 s hold, then what came of it (console.rs, boot_button.rs).
#[derive(Clone, PartialEq)]
pub struct BootHeldShown {
    pub held: BootHeld,
    /// The supply's voltage held at rest, in mV, for the band above 9 V.
    pub rest_mv: Option<f32>,
}

/// What the main loop asks the display to show.
#[derive(Clone, PartialEq)]
pub enum Shown {
    Start,
    /// The join code and the page's code, until a client makes contact.
    Codes(CodesShown),
    Idle(IdleShown),
    /// Before an experiment's window, and through it.
    Recording(RecordingShown),
    /// An experiment under way, outside its windows.
    Run(RunShown),
    /// After a stop in an experiment, until Retry or End.
    Stopped(StoppedShown),
    /// The PD trigger's switches, while someone sets them, in place of the
    /// codes and the idle screen.
    Switches(SwitchesShown),
    /// The BOOT button held, and for a moment after its 5 s: in place of
    /// any page but the recording page, and never while quiet (console.rs).
    BootHeld(BootHeldShown),
    /// Colour bars, for the first power-on: red, green, blue, white, black.
    Test,
    /// A recording, a zero, an average or a listen runs: nothing is drawn.
    Quiet,
}

/// The latest picture asked for, with its number; the display's thread takes
/// it.
static ASKED: Mutex<Option<(u32, Shown)>> = Mutex::new(None);

/// **The number of the last picture asked for**: counted by [`show`], from 1.
static ASKS: AtomicU32 = AtomicU32::new(0);

/// **The number of the last picture on the glass whole**: set by the
/// display's thread when it has sent every band of it, or found it already
/// there; a picture abandoned for a recording never sets it.
static DRAWN: AtomicU32 = AtomicU32::new(0);

/// Set while a recording, a zero or an average runs: the thread looks at it
/// before every band and stops at once, so at most one band's SPI follows.
static QUIET: AtomicBool = AtomicBool::new(false);

/// The panel's latest probe, with when it ran (microseconds since boot):
/// `None` before the first.
static PROBED: Mutex<Option<(i64, Option<String>)>> = Mutex::new(None);

/// The display's probe for the console's `probe`: the latest check's answer,
/// or why there is none fresh.
pub fn probe() -> Option<String> {
    let probed = match PROBED.lock() {
        Ok(guard) => guard.clone(),
        Err(poisoned) => poisoned.into_inner().clone(),
    };
    match probed {
        Some((at, answer)) if lines::now_us() - at < 3_000_000 => answer,
        Some((at, _)) => Some(format!("not checked for {} s: the display's thread is stuck", (lines::now_us() - at) / 1_000_000)),
        // In the first seconds the thread has not checked it yet; later, a
        // thread that never checked is one whose panel never started.
        None if lines::now_us() < 3_000_000 => Some("not checked yet: probe again in a second".to_string()),
        None => Some("not checked: the display did not start".to_string()),
    }
}

/// **Ask for a picture**, and answer its number, which [`drawn`] reaches once
/// it is on the glass. Cheap: the main loop calls it on every status period,
/// and the thread sends only the bands that changed.
pub fn show(shown: Shown) -> u32 {
    QUIET.store(shown == Shown::Quiet, Ordering::Release);
    // `fetch_add` answers the count before it added one: this picture's
    // number is that plus one. Wrapping, as the counts are compared only for
    // being at or past one another, within days.
    let number = ASKS.fetch_add(1, Ordering::AcqRel).wrapping_add(1);
    let mut asked = match ASKED.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    *asked = Some((number, shown));
    number
}

/// **Whether the picture numbered `number` is on the glass**, or a later one
/// is: [`show`]'s answer, compared with what the thread last drew whole.
pub fn drawn(number: u32) -> bool {
    // A difference that wrapped round would be huge: within half the range,
    // the drawn number is at or past the one asked.
    DRAWN.load(Ordering::Acquire).wrapping_sub(number) < u32::MAX / 2
}

/// The ILI9341, as mipidsi drives it here.
type Panel = mipidsi::Display<PanelLink, ILI9341Rgb565, NoResetPin>;

/// The stack of the short thread that installs the display's drivers on core
/// 0 ([`start`]).
const SET_UP_STACK_BYTES: usize = 8 * 1024;

/// **Start the display** (pinmap.md, "The display"): the start's picture
/// asked for, then the SPI bus and the panel, then the display's thread, all
/// on core 0, the system's (crate::cores): the SPI driver's interrupt, which
/// ends each of the display's transfers, is allocated on the core that
/// installs the driver, and the main task, which calls this, runs on core 1.
/// So the drivers are installed by a short thread on core 0 ([`set_up`]),
/// which makes the pins and starts the display's thread there too. A display
/// that did not start is said by the `display` warning.
///
/// The peripheral moves to that thread: `Send` says its type may, as
/// esp-idf-hal's peripherals' types all may.
pub fn start(spi: impl SpiAnyPins + Send + 'static) {
    show(Shown::Start);
    let set = cores::run_on(cores::SYSTEM, c"display_up", SET_UP_STACK_BYTES, move || set_up(spi));
    let problem = match set {
        Ok(Ok(())) => return,
        Ok(Err(error)) => error,
        Err(error) => error,
    };
    lines::warning("display", &format!("SPI2 did not start: {problem}"));
}

/// **The display's pins**, made from pinmap.rs; `Err` names the first that
/// is None. `data_in` is `None` when `DISPLAY_DATA_IN` is.
struct Pins {
    clock: AnyIOPin<'static>,
    data_out: AnyIOPin<'static>,
    data_in: Option<AnyIOPin<'static>>,
    chip_select: AnyIOPin<'static>,
    data_command: AnyIOPin<'static>,
}

impl Pins {
    fn take() -> Result<Pins, pinmap::Unwired> {
        // SAFETY: the DISPLAY_* pins are the display's alone, each made once,
        // here at its start (pinmap.rs, "Pins made from their numbers"). `?`
        // returns the first None's error from this function.
        unsafe {
            let data_in = match pinmap::take(pinmap::DISPLAY_DATA_IN, "DISPLAY_DATA_IN") {
                Ok(pin) => Some(pin),
                Err(_) => None,
            };
            Ok(Pins {
                clock: pinmap::take(pinmap::DISPLAY_CLOCK, "DISPLAY_CLOCK")?,
                data_out: pinmap::take(pinmap::DISPLAY_DATA_OUT, "DISPLAY_DATA_OUT")?,
                data_in,
                chip_select: pinmap::take(pinmap::DISPLAY_CHIP_SELECT, "DISPLAY_CHIP_SELECT")?,
                data_command: pinmap::take(pinmap::DISPLAY_DATA_COMMAND, "DISPLAY_DATA_COMMAND")?,
            })
        }
    }
}

/// **The SPI bus, the panel's link and the display's thread**, made on the
/// thread [`start`] runs on core 0; why not, in words.
fn set_up(spi: impl SpiAnyPins + 'static) -> Result<(), String> {
    let pins = match Pins::take() {
        Ok(pins) => pins,
        Err(unwired) => return Err(unwired.to_string()),
    };
    match set_up_on(spi, pins) {
        Ok(()) => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}

/// [`set_up`] on its pins.
fn set_up_on(spi: impl SpiAnyPins + 'static, pins: Pins) -> Result<(), EspError> {
    let bus_config = DriverConfig::new().dma(Dma::Auto(4096));
    let reading = pins.data_in.is_some();
    let bus = SpiDriver::new(spi, pins.clock, pins.data_out, pins.data_in, &bus_config)?;
    match reading {
        // SAFETY: a pad register's bit on the pin the SPI driver now owns.
        true => unsafe {
            sys::gpio_pullup_en(DATA_IN_GPIO);
        },
        false => lines::warning(
            "display",
            "DISPLAY_DATA_IN is None in pinmap.rs: the panel is drawn and never read back, so probe cannot tell that it is there",
        ),
    }
    // Two devices share the bus: leaked, so that both can borrow it for the
    // life of the program.
    let bus: &'static SpiDriver<'static> = Box::leak(Box::new(bus));
    // Not polling: a transfer waits on its DMA's end asleep, not spinning.
    let writes = SpiConfig::new().baudrate(Hertz(CLOCK_HZ)).data_mode(MODE_0).polling(false);
    let reads = SpiConfig::new().baudrate(Hertz(READ_CLOCK_HZ)).data_mode(MODE_0).polling(false);
    // No chip select of their own: the link drives it (drivers/ili9341.rs).
    let writer = SpiDeviceDriver::new(bus, None::<AnyOutputPin<'static>>, &writes)?;
    let reader = SpiDeviceDriver::new(bus, None::<AnyOutputPin<'static>>, &reads)?;
    // The link's buffer, which the SPI's DMA sends from, made here on a
    // thread with an internal stack: internal RAM, as the display thread's
    // own blocks are not (crate::placement).
    let interface = PanelLink::new(writer, reader, PinDriver::output(pins.data_command)?, PinDriver::output(pins.chip_select)?, 4096)?;

    // A low priority, the lowest of core 0's threads: the Wi-Fi, the card
    // and the web server come first. **On a PSRAM stack** (crate::placement, "Threads on
    // PSRAM stacks"): off the real-time path, it reaches no flash operation
    // and reads no card, and its SPI's DMA sends from the link's buffer
    // above, internal RAM; its band, 10 KB, and the text layout's blocks go
    // to PSRAM with its stack.
    let configuration = placement::thread_configuration(c"display", STACK_BYTES, 3, cores::SYSTEM, Stack::Psram);
    configuration.set()?;
    // The stack size given to std too: std passes its own (about 3 KB by
    // default) to pthread, which overrides the configuration's, and a
    // picture's text needs more.
    let spawned = std::thread::Builder::new()
        .stack_size(STACK_BYTES)
        .spawn(move || {
            drive_light_and_reset();
            let mut delay = Ets;
            let built = Builder::new(ILI9341Rgb565, interface)
                .display_size(240, 320)
                .color_order(ColorOrder::Bgr)
                .orientation(ORIENTATION)
                .init(&mut delay);
            match built {
                Ok(panel) => run(panel),
                Err(error) => lines::warning("display", &format!("the display did not start: {error:?}")),
            }
        });
    // Back to the defaults for any thread spawned after this one.
    ThreadSpawnConfiguration::default().set()?;
    spawned.map_err(|_| EspError::from_infallible::<{ esp_idf_svc::sys::ESP_ERR_NO_MEM }>())?;
    Ok(())
}

/// **The backlight and RESET, when pinmap.rs gives them pins** (`DISPLAY_LED`,
/// `DISPLAY_RESET`), on the display's thread before the panel's set-up. On the
/// stand's module both are wired in hardware, `None`, and nothing is done.
/// A pin given is driven -- the backlight high; RESET low for [`RESET_LOW`],
/// then high, and [`RESET_SETTLE`] to come out of it -- and its driver is kept
/// for good with `Box::leak`, which gives a value up so that it is never
/// dropped: dropping a `PinDriver` resets its pin, which would turn the
/// backlight off or leave RESET floating. A pin refused is said by a
/// `display` warning, and the panel's set-up goes on.
fn drive_light_and_reset() {
    // SAFETY: DISPLAY_LED is the display's alone, made once, here (pinmap.rs,
    // "Pins made from their numbers"). `if let Ok`: a None is wired in
    // hardware, nothing to do.
    if let Ok(pin) = unsafe { pinmap::take(pinmap::DISPLAY_LED, "DISPLAY_LED") } {
        match PinDriver::output(pin) {
            Ok(mut light) => {
                if let Err(error) = light.set_high() {
                    lines::warning("display", &format!("the backlight not turned on: {error}"));
                }
                Box::leak(Box::new(light));
            }
            Err(error) => lines::warning("display", &format!("the backlight's pin refused: {error}")),
        }
    }
    // SAFETY: DISPLAY_RESET, as DISPLAY_LED above.
    if let Ok(pin) = unsafe { pinmap::take(pinmap::DISPLAY_RESET, "DISPLAY_RESET") } {
        match PinDriver::output(pin) {
            Ok(mut reset) => {
                // The pulse: low, then high again.
                if let Err(error) = reset.set_low() {
                    lines::warning("display", &format!("RESET not pulled low: {error}"));
                }
                std::thread::sleep(RESET_LOW);
                if let Err(error) = reset.set_high() {
                    lines::warning("display", &format!("RESET not let go: {error}"));
                }
                std::thread::sleep(RESET_SETTLE);
                Box::leak(Box::new(reset));
            }
            Err(error) => lines::warning("display", &format!("RESET's pin refused: {error}")),
        }
    }
}

/// The display's thread: draw what is asked, band by band, sending only the
/// bands that changed.
fn run(mut panel: Panel) {
    let rows = BAND_ROWS as usize;
    let mut band = vec![Rgb565::new(0, 0, 0); rows * WIDTH as usize];
    let bands = (HEIGHT / BAND_ROWS) as usize;
    // The hash of what each band last sent, `None` before it ever has.
    let mut sent: Vec<Option<u64>> = vec![None; bands];
    let mut current: Option<Shown> = None;
    // The number of the picture `current` is.
    let mut current_number: u32 = 0;
    let mut probed_at = std::time::Instant::now() - PROBE_EVERY;
    loop {
        std::thread::sleep(LOOK);
        // While quiet the panel is left alone; its last answer stands, freshly
        // stamped, so `probe` does not take the thread for stuck.
        if QUIET.load(Ordering::Acquire) {
            let mut probed = match PROBED.lock() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            if let Some((at, _)) = probed.as_mut() {
                *at = lines::now_us();
            }
        }
        if probed_at.elapsed() >= PROBE_EVERY && !QUIET.load(Ordering::Acquire) && current.as_ref() != Some(&Shown::Quiet) {
            probed_at = std::time::Instant::now();
            // With no data in, the panel is never read: `probe` says so, and
            // a reset of its own goes unseen.
            let (answer, reset_mode) = match pinmap::DISPLAY_DATA_IN {
                None => (Some(NOT_READ_BACK.to_string()), None),
                // SAFETY: a read of one register changes nothing in the panel's
                // state that mipidsi keeps (`dcs` is unsafe for writes that would).
                Some(_) => unsafe { (ili9341::probe(panel.dcs()), ili9341::power_mode_if_reset(panel.dcs())) },
            };
            // A panel that answers but is not running reset itself (a knocked
            // VCC lead, a dip): it is set up again and drawn whole.
            if let Some(mode) = reset_mode {
                lines::warning("display", &format!("the panel reset itself (power mode 0x{mode:02X}): set up again"));
                let (link, model, _) = panel.release();
                match Builder::new(model, link).display_size(240, 320).color_order(ColorOrder::Bgr).orientation(ORIENTATION).init(&mut Ets) {
                    Ok(again) => panel = again,
                    Err(error) => {
                        lines::warning("display", &format!("the panel could not be set up again: {error:?}"));
                        return;
                    }
                }
                sent.iter_mut().for_each(|band| *band = None);
                current = None;
            }
            let mut probed = match PROBED.lock() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            *probed = Some((lines::now_us(), answer));
        }
        let asked = {
            let mut asked = match ASKED.lock() {
                Ok(guard) => guard,
                Err(poisoned) => poisoned.into_inner(),
            };
            asked.take()
        };
        // Nothing new asked: retry the last picture if a band of it failed.
        let (number, asked) = match (asked, &current) {
            (Some(asked), _) => asked,
            (None, Some(last)) if sent.iter().any(|band| band.is_none()) => (current_number, last.clone()),
            (None, _) => continue,
        };
        // The same picture again needs nothing, unless a band failed to go:
        // it is on the glass, under its new number too.
        let incomplete = sent.iter().any(|band| band.is_none());
        if current.as_ref() == Some(&asked) && !incomplete {
            current_number = number;
            DRAWN.store(number, Ordering::Release);
            continue;
        }
        if asked == Shown::Quiet {
            current = Some(asked);
            current_number = number;
            continue;
        }
        let mut failed = 0;
        let mut first_error = String::new();
        let mut abandoned = false;
        for index in 0..bands {
            // A recording begins: the rest of this picture waits. The bands
            // not sent keep the hash of what the glass still shows.
            if QUIET.load(Ordering::Acquire) {
                abandoned = true;
                break;
            }
            let first_row = index as u32 * BAND_ROWS;
            paint(&asked, first_row, &mut band);
            let mut hasher = DefaultHasher::new();
            for pixel in &band {
                pixel.hash(&mut hasher);
            }
            let hash = hasher.finish();
            if sent[index] == Some(hash) {
                continue;
            }
            let last_row = first_row + BAND_ROWS - 1;
            let pixels = band.iter().copied();
            match panel.set_pixels(0, first_row as u16, (WIDTH - 1) as u16, last_row as u16, pixels) {
                Ok(()) => sent[index] = Some(hash),
                Err(error) => {
                    if failed == 0 {
                        first_error = format!("{error:?}");
                    }
                    failed += 1;
                    sent[index] = None;
                }
            }
        }
        if abandoned {
            current = Some(Shown::Quiet);
            current_number = number;
            continue;
        }
        // Said once per picture that failed, not once per band.
        if failed > 0 {
            lines::warning("display", &format!("{failed} bands not sent ({first_error}): tried again with the next picture"));
        }
        if failed == 0 {
            DRAWN.store(number, Ordering::Release);
        }
        current = Some(asked);
        current_number = number;
    }
}

/// One band of a picture.
fn paint(shown: &Shown, first_row: u32, band: &mut [Rgb565]) {
    match shown {
        Shown::Start => {
            let screen = Screen { page: Page::Start, above_9v: false };
            screen::render_band(&screen, first_row, band);
        }
        Shown::Codes(shown) => {
            let checks: Vec<Check> = shown.checks.iter().map(|&(part, found)| Check { part, found }).collect();
            let page = Page::Codes(Codes {
                join: &shown.codes.join,
                page: &shown.codes.page,
                network: &shown.codes.network,
                address: &shown.codes.address,
                checks: &checks,
            });
            let above_9v = supply::above_9v(shown.rest_mv);
            screen::render_band(&Screen { page, above_9v }, first_row, band);
        }
        Shown::Idle(idle) => {
            let checks: Vec<Check> = idle.checks.iter().map(|&(part, found)| Check { part, found }).collect();
            let page = Page::Idle(Idle {
                supply_mv: idle.supply_mv,
                setting_v: idle.setting_v,
                weighed_mass_g: idle.weighed_mass_g,
                card_free_mb: idle.card_free_mb,
                last_experiment: idle.last_experiment.as_deref(),
                network: idle.network.as_deref(),
                clients: idle.clients,
                address: idle.address.as_deref(),
                checks: &checks,
            });
            let above_9v = supply::above_9v(idle.rest_mv);
            screen::render_band(&Screen { page, above_9v }, first_row, band);
        }
        Shown::Recording(recording) => {
            let page = Page::Recording(Recording {
                point: recording.point,
                points: recording.points,
                target_rpm: recording.target_rpm,
                window_ends: &recording.window_ends,
                last_result: recording.last_result.as_deref(),
            });
            let above_9v = supply::above_9v(recording.rest_mv);
            screen::render_band(&Screen { page, above_9v }, first_row, band);
        }
        Shown::Run(run) => {
            let page = Page::Run(Run {
                point: run.point,
                points: run.points,
                phase: &run.phase,
                rpm: run.rpm,
                target_rpm: run.target_rpm,
                thrust_g: run.thrust_g,
                power_w: run.power_w,
                current_ma: run.current_ma,
                esc_temperature_c: run.esc_temperature_c,
                remaining_s: run.remaining_s,
                watch_rule: run.watch_rule.as_deref(),
                watch_percent: run.watch_percent,
                progress: run.progress,
            });
            let above_9v = supply::above_9v(run.rest_mv);
            screen::render_band(&Screen { page, above_9v }, first_row, band);
        }
        Shown::Stopped(stopped) => {
            let page = Page::Stopped { banner: &stopped.banner };
            let above_9v = supply::above_9v(stopped.rest_mv);
            screen::render_band(&Screen { page, above_9v }, first_row, band);
        }
        Shown::Switches(switches) => {
            let page = Page::Switches(Switches { supply_mv: switches.supply_mv, setting_v: switches.setting_v });
            // The voltage now, as the marked row: the page follows a switch at once.
            let supply_mv = match switches.supply_mv {
                Some(millivolts) => Some(millivolts as f32),
                None => None,
            };
            let above_9v = supply::above_9v(supply_mv);
            screen::render_band(&Screen { page, above_9v }, first_row, band);
        }
        Shown::BootHeld(boot) => {
            let page = Page::BootHeld(boot.held);
            let above_9v = supply::above_9v(boot.rest_mv);
            screen::render_band(&Screen { page, above_9v }, first_row, band);
        }
        Shown::Test => screen::render_colour_bars(first_row, band),
        // Never drawn: the thread skips it before painting.
        Shown::Quiet => {}
    }
}
