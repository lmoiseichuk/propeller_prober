//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The load cell**: the HX711's thread, which stamps each result with the
//! moment it was ready and publishes it into [`crate::readings`]; and the main
//! loop's side of it: the zero, `zero` and `average`, thrust, the weighed
//! mass and `hx711_late` (doc/protocol.md, "Analysis", "Limits" and "Console
//! and scripting"; doc/bringup.md, "Calibrating the load cell").
//!
//! ## The thread: each result stamped
//!
//! The HX711 pulls DT low when a result is ready, at the end of its conversion
//! of about 100 ms: that moment is the telemetry line's `cell_time_us`. A
//! falling-edge interrupt on DT stamps it to the microsecond and wakes the
//! thread, `cell`, on core 1, the measurement's (crate::cores), at priority
//! 7, which clocks the result out ([`Hx711::read`]). The thread runs under
//! the tower's and above the main loop's 6, for the 50-75 µs of a read ten
//! times a second, and installs the GPIO interrupt service itself, so that
//! DT's interrupt is core 1's too.
//!
//! - ESP-IDF's GPIO driver turns the pin's interrupt off each time it fires
//!   (esp-idf-hal does, against an interrupt storm), which suits the bits that
//!   toggle DT during the read. It is turned on again after the read, or
//!   after a notification with nothing ready, and never otherwise: turning
//!   it on clears an edge pending at that moment.
//! - **The edge's stamp times the result** whenever it is at most 50 ms old,
//!   even if the wait timed out just before the edge came. A result found
//!   ready without a fresh stamp is still read, and marked unstamped: it
//!   counts for the limits and is never printed as a timed sample, as the
//!   INA226's first result after a resume is not.
//! - **A result replaced unread** shows as an interval of about twice the
//!   mean between two stamped results: counted lost, the `lost_sample` flag.
//!   No interval is measured across an unstamped result, which was read.
//!
//! ## The main loop's side ([`Cell`])
//!
//! - **thrust = (zero − raw) ÷ `counts_per_gram`**, thrust unloading the cell
//!   ([`thrust_g`]); outside experiments the zero is the boot's, or the last
//!   `zero`'s.
//! - **`zero` and `average duration_ms=<ms>`**: the window opens 50 ms after
//!   the command, as `record`'s, and a result counts when it was ready at
//!   least 100 ms after the window opened, as it covers the 100 ms before
//!   ([`in_window`]), and no later than its end. The display stays still and
//!   the card idle meanwhile, which the console sees to (console.rs,
//!   `begin_window`). The `average` line, then `ok`, to the USB console,
//!   whose commands they are.
//! - **The boot's zero**: once the HX711 has given results for a second and
//!   6 s have passed since boot, [`Cell::pass`] says it is due, and the
//!   console starts a zero of [`BOOT_ZERO_MS`] as soon as the card and the
//!   display can be kept still for it: its `average` line, and no `ok`. A
//!   `zero` given before it replaces it, and arming the motor before it
//!   gives it up ([`Cell::skip_boot_zero`]): the zero is then the user's.
//! - **The weighed mass** = (still mean − `empty_counts`) ÷ `counts_per_gram`
//!   − `moving_mass_g`, from the last zero or average ([`weighed_mass_g`]).
//! - **`hx711_late`**: no result for 300 ms, said once an episode. A cell
//!   that has given no result since boot, the HX711 not wired yet, costs that
//!   one warning and `-` in the lines, and no flag: the flag is for a cell
//!   that was there and has gone quiet.
//!
//! The force stop ([`net_load_g`], [`force_limit_g`]) is the motor's
//! ([`crate::motor`]).

use core::num::NonZeroU32;
use core::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use esp_idf_svc::hal::gpio::{AnyIOPin, InterruptType};
use esp_idf_svc::hal::task::notification::{Notification, Notifier};
use esp_idf_svc::hal::task::thread::ThreadSpawnConfiguration;
use esp_idf_svc::sys::{self, EspError};

use crate::cores;
use crate::drivers::hx711::{self, Hx711};
use crate::lines;
use crate::parameters::Parameters;
use crate::pinmap;
use crate::readings::{self, CellSample};
use crate::web::Recipients;

/// The probe's name for the HX711.
pub const PART: &str = "hx711";

/// **The thread's FreeRTOS priority: 7**: above the main loop (6) for the
/// moments of a read, and under the tower's (19), which a read never
/// preempts; only its interrupts-off windows can delay the tower's, as the
/// two share core 1.
const PRIORITY: u8 = 7;

const STACK_BYTES: usize = 6 * 1024;

/// How long the thread waits for an edge before it looks at DT itself, in
/// ticks of 1 ms: a missed edge costs at most this, its result unstamped.
const WAIT_TICKS: u32 = 50;

/// A stamp older than this is not this result's: unstamped. Half the
/// nominal interval, as the result before's edge is about 100 ms old.
const STAMP_FRESH_US: i64 = 50_000;

/// **`hx711_late`**: no result for this long (protocol.md, the flags row).
const LATE_US: i64 = 300_000;

/// An interval this many times the mean means a result was replaced unread.
const LOST_INTERVAL_RATIO: f64 = 1.5;

/// The mean interval follows each new one by this share.
const INTERVAL_SMOOTHING: f64 = 1.0 / 16.0;

/// **How long after the command a zero's or an average's window opens**,
/// as `record`'s: the display's thread has seen the quiet by then.
const LEAD_US: i64 = 50_000;

/// **A result counts when ready at least this long after the window
/// opens**: it covers the 100 ms before it (protocol.md, "Analysis").
const COVER_US: i64 = 100_000;

/// After a window ends, this long for its last result to be read and seen.
const FINISH_US: i64 = 20_000;

/// The window a `zero` or an `average` may ask for, in ms.
pub const SHORTEST_MS: u32 = 100;
pub const LONGEST_MS: u32 = 60_000;

/// **The boot's zero**: 5 s, starting at least this long after boot, the
/// logo gone, and after a second of results.
// ASSUMPTION: protocol.md gives the boot's zero no length; 5 s, as bring-up's
// calibration takes its zero.
pub const BOOT_ZERO_MS: u32 = 5_000;
const BOOT_ZERO_EARLIEST_US: i64 = 6_000_000;
const BOOT_ZERO_RESULTS_US: i64 = 1_000_000;

// --- the thread ---------------------------------------------------------------

/// The falling edge's moment: the low 32 bits of the microsecond clock,
/// stored by the interrupt. An `AtomicU32`, as this 32-bit chip has no
/// 64-bit atomics; the thread puts the high bits back from its own clock.
static STAMP: AtomicU32 = AtomicU32::new(0);

/// The thread's view, for the probe and `hx711_late`.
static HEALTH: Mutex<hx711::Health> = Mutex::new(hx711::Health::new());

/// A lock taken even when poisoned, as [`crate::readings::lock`] explains.
fn health() -> MutexGuard<'static, hx711::Health> {
    match HEALTH.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// **Start the cell's thread**: SCK and DT on pinmap.rs's `HX711_CLOCK` and
/// `HX711_DATA` (pinmap.md, "The HX711 and the load cell"). Started whether
/// the HX711 is wired or not: a missing one is said once (`hx711_late`). A
/// thread that did not start is said at once by the same warning, and a pin
/// None in pinmap.rs by the cell's probe too.
pub fn spawn() {
    // SAFETY: HX711_CLOCK and HX711_DATA are the cell's alone, made once,
    // here at its start (pinmap.rs, "Pins made from their numbers").
    let pins = unsafe { (pinmap::take(pinmap::HX711_CLOCK, "HX711_CLOCK"), pinmap::take(pinmap::HX711_DATA, "HX711_DATA")) };
    // Both pins made, the thread; either None, no thread. `|` matches either
    // pattern, each binding `unwired` to the first None found.
    let problem = match pins {
        (Ok(clock), Ok(data)) => match spawn_thread(clock, data) {
            Ok(()) => return,
            Err(error) => error.to_string(),
        },
        (Err(unwired), _) | (_, Err(unwired)) => {
            health().problem = Some(unwired.to_string());
            unwired.to_string()
        }
    };
    lines::warning("hx711_late", &format!("the load cell's thread did not start: {problem}"));
}

/// The thread itself, for [`spawn`], on the cell's two pins.
fn spawn_thread(clock: AnyIOPin<'static>, data: AnyIOPin<'static>) -> Result<(), EspError> {
    let hx711 = Hx711::new(clock, data)?;
    drop(health());
    // Core 1, the measurement's: the thread installs DT's interrupt there
    // (`run`, the first `enable_interrupt`).
    let configuration = ThreadSpawnConfiguration {
        name: Some(c"cell"),
        stack_size: STACK_BYTES,
        priority: PRIORITY,
        pin_to_core: Some(cores::MEASUREMENT),
        ..Default::default()
    };
    configuration.set()?;
    // The stack size given to std as well: std passes its own to pthread,
    // which would override the configuration's. The name is for a panic's
    // message.
    let spawned = std::thread::Builder::new().name("cell".to_string()).stack_size(STACK_BYTES).spawn(move || run(hx711));
    // Back to the defaults for any thread spawned after this one.
    let restored = ThreadSpawnConfiguration::default().set();
    if spawned.is_err() {
        return Err(EspError::from_infallible::<{ sys::ESP_ERR_NO_MEM }>());
    }
    restored
}

/// The probe's words when DT's interrupt is refused.
fn polling_text(error: EspError) -> String {
    format!("DT's interrupt refused ({error}): results timed by polling, within 1 ms")
}

/// **The thread**: the edge's interrupt set up, the HX711 reset, then each
/// result read, stamped and published, for good.
fn run(mut hx711: Hx711) {
    // The notification belongs to this thread: the interrupt wakes it.
    let notification = Notification::new();
    let notifier = notification.notifier();
    // `mut`: a refusal of the interrupt below turns the stamping off too.
    let mut stamping = match set_up_interrupt(&mut hx711, notifier) {
        Ok(()) => true,
        Err(error) => {
            // Without the interrupt: DT looked at every millisecond, each
            // result stamped when found, within a millisecond.
            health().problem = Some(polling_text(error));
            false
        }
    };
    if let Err(error) = hx711.reset() {
        health().problem = Some(format!("SCK on {} refused: {error}", pinmap::gpio_words(pinmap::HX711_CLOCK)));
        return;
    }
    let started = lines::now_us();
    let settled_at = started + hx711::SETTLING_US;
    health().started_us = Some(started);
    // The interrupt on. The first time, esp-idf-hal also installs ESP-IDF's
    // GPIO interrupt service, on this thread's core; that is refused if some
    // other code installed the service first, and then the results are timed
    // by polling, and the probe says so. Ignored, the refusal would leave
    // every result unstamped: never printed, never in a window.
    if stamping {
        if let Err(error) = hx711.data_pin().enable_interrupt() {
            health().problem = Some(polling_text(error));
            stamping = false;
        }
    }
    let mut last_ready_us: Option<i64> = None;
    let mut mean_interval_us = hx711::NOMINAL_INTERVAL_US as f64;
    loop {
        let notified = match stamping {
            true => notification.wait(WAIT_TICKS).is_some(),
            false => {
                std::thread::sleep(Duration::from_millis(1));
                false
            }
        };
        if !hx711.ready() {
            // Nothing ready yet. After a notification the interrupt has
            // turned itself off (esp-idf-hal's handler does, against an
            // interrupt storm), so it is turned on again: a disturbed edge,
            // or the bits of a read. After a plain timeout it is still on
            // and is left alone, because turning it on clears whatever edge
            // is pending at that moment (ESP-IDF's gpio_isr_handler_add
            // turns the pin's interrupt off and clears its status before it
            // turns it on), and that result would be found 50 ms late.
            if stamping && notified {
                let _ = hx711.data_pin().enable_interrupt();
            }
            continue;
        }
        let found = lines::now_us();
        let (time_us, stamped) = match stamping {
            // **The stamp decides, not the notification.** Only DT's falling
            // edge writes it, so a stamp at most 50 ms old is this result's,
            // even when its edge came just after the wait had timed out and
            // before DT was looked at; the last result's edge, and the bits
            // of its read, are about 100 ms old.
            true => {
                // The edge's low 32 bits, put back under the clock's high
                // ones: `wrapping_sub` gives the microseconds since the edge
                // even across the low bits' wrap, every 71 minutes.
                let since = (found as u32).wrapping_sub(STAMP.load(Ordering::Acquire)) as i64;
                match since <= STAMP_FRESH_US {
                    true => (found - since, true),
                    false => (found, false),
                }
            }
            // Without the interrupt DT is looked at every millisecond: the
            // moment it was found is within a millisecond of the edge.
            false => (found, true),
        };
        let raw = hx711.read();
        if stamping {
            let _ = hx711.data_pin().enable_interrupt();
        }
        if found < settled_at {
            continue;
        }
        // The interval to the stamped result before: about twice the mean is
        // a result replaced unread.
        let mut lost = 0u32;
        match stamped {
            true => {
                if let Some(last) = last_ready_us {
                    let interval = (time_us - last) as f64;
                    match interval > LOST_INTERVAL_RATIO * mean_interval_us {
                        true => lost = ((interval / mean_interval_us).round() as u32).saturating_sub(1),
                        false => mean_interval_us += (interval - mean_interval_us) * INTERVAL_SMOOTHING,
                    }
                }
                last_ready_us = Some(time_us);
            }
            // An unstamped result was read, not replaced: no interval is
            // measured across it, or the next stamped one, about two
            // intervals after the one before it, would be counted lost.
            false => last_ready_us = None,
        }
        {
            let mut shared = readings::lock();
            shared.cell = Some(CellSample { time_us, raw, stamped });
            shared.cell_count = shared.cell_count.wrapping_add(1);
        }
        // The probe's view; the guard is dropped at the end of the pass.
        let mut seen = health();
        seen.last_ready_us = Some(time_us);
        seen.interval_us = Some(mean_interval_us.round() as i64);
        seen.raw = Some(raw);
        seen.lost = seen.lost.wrapping_add(lost);
    }
}

/// DT's falling edge: the interrupt stores the moment and wakes the thread.
fn set_up_interrupt(hx711: &mut Hx711, notifier: Arc<Notifier>) -> Result<(), EspError> {
    let data = hx711.data_pin();
    data.set_interrupt_type(InterruptType::NegEdge)?;
    // The handler: it runs in the GPIO interrupt, so it only reads the
    // clock, stores a number and notifies this thread, all allowed there.
    let on_edge = move || {
        // SAFETY: esp_timer_get_time may be called from an interrupt.
        STAMP.store(unsafe { sys::esp_timer_get_time() } as u32, Ordering::Release);
        // SAFETY: the notifier names this thread, which never ends, so the
        // task it points at is always there; from an interrupt it notifies
        // with the FreeRTOS call made for interrupts.
        unsafe { notifier.notify_and_yield(NonZeroU32::MIN) };
    };
    // SAFETY: the handler above calls nothing an interrupt may not.
    unsafe { data.subscribe(on_edge) }
}

/// **The cell as its thread last saw it**, copied out for `sensor`: its last
/// result and when, its mean interval, why it does not run.
pub fn health_now() -> hx711::Health {
    health().clone()
}

/// **The probe of the HX711**, from what its thread has seen.
pub fn probe() -> Option<String> {
    let health = health().clone();
    hx711::probe(&health, lines::now_us())
}

/// **Whether the cell is late**: no result for 300 ms, counted from its
/// settling when none has come yet. `false` before its thread has started.
pub fn late(now_us: i64) -> bool {
    let health = health();
    let Some(started) = health.started_us else {
        return false;
    };
    let since = match health.last_ready_us {
        Some(last) => last,
        None => started + hx711::SETTLING_US,
    };
    now_us - since > LATE_US
}

/// **The screen's boot check**: a result within the last 300 ms.
pub fn running(now_us: i64) -> bool {
    match health().last_ready_us {
        Some(last) => now_us - last <= LATE_US,
        None => false,
    }
}

/// Results replaced unread since boot.
fn lost() -> u32 {
    health().lost
}

// --- the arithmetic -----------------------------------------------------------------

/// **Thrust from a count**, in g: (zero − raw) ÷ `counts_per_gram`, as
/// thrust unloads the cell. `None` without a usable calibration.
pub fn thrust_g(zero: f64, raw: i32, counts_per_gram: f32) -> Option<f32> {
    if counts_per_gram == 0.0 || !counts_per_gram.is_finite() {
        return None;
    }
    Some(((zero - raw as f64) / counts_per_gram as f64) as f32)
}

/// **The cell's net load**, in g, on the safe side both ways: lifting, the
/// thrust less the moving mass, the propeller's weight left out; pushing,
/// the moving mass and the propeller's weight with the push (protocol.md,
/// "The range rule"). The experiment crate's formula, which its range rule
/// uses too, so that the two rules can never disagree on the load.
pub fn net_load_g(thrust_g: f32, moving_mass_g: f32, propeller_g: f32) -> f32 {
    experiment::turning::net_load_g(thrust_g as f64, moving_mass_g, propeller_g as f64) as f32
}

/// **The force stop's load**, in g: `force_limit_percent` of `cell_rating_g`.
pub fn force_limit_g(parameters: &Parameters) -> f32 {
    parameters.cell_rating_g * parameters.force_limit_percent / 100.0
}

/// **The weighed mass**, in g: (still mean − `empty_counts`) ÷
/// `counts_per_gram` − `moving_mass_g`: what was added to the empty cell
/// beyond the motor's assembly, the propeller.
pub fn weighed_mass_g(still_mean: f64, empty_counts: f32, counts_per_gram: f32, moving_mass_g: f32) -> Option<f32> {
    if counts_per_gram == 0.0 || !counts_per_gram.is_finite() {
        return None;
    }
    Some(((still_mean - empty_counts as f64) / counts_per_gram as f64) as f32 - moving_mass_g)
}

/// **Whether a result counts in a window**: ready at least 100 ms after the
/// window opened, as it covers the 100 ms before, and no later than its end.
pub fn in_window(ready_us: i64, start_us: i64, end_us: i64) -> bool {
    ready_us >= start_us + COVER_US && ready_us <= end_us
}

/// **A mean and a standard deviation**, from sums kept exactly in integers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Moments {
    samples: u32,
    sum: i64,
    square_sum: i128,
}

impl Moments {
    pub fn new() -> Moments {
        Moments { samples: 0, sum: 0, square_sum: 0 }
    }

    pub fn add(&mut self, value: i32) {
        self.samples += 1;
        self.sum += value as i64;
        self.square_sum += value as i128 * value as i128;
    }

    pub fn samples(&self) -> u32 {
        self.samples
    }

    /// The mean, `None` with no sample.
    pub fn mean(&self) -> Option<f64> {
        match self.samples {
            0 => None,
            samples => Some(self.sum as f64 / samples as f64),
        }
    }

    /// The standard deviation about the mean, over the samples themselves
    /// (n, not n − 1, as the vibration's RMS less its mean is), `None` with
    /// no sample: n² × variance = n × Σx² − (Σx)², exact, then one division.
    pub fn deviation(&self) -> Option<f64> {
        if self.samples == 0 {
            return None;
        }
        let count = self.samples as i128;
        let scaled = count * self.square_sum - (self.sum as i128) * (self.sum as i128);
        Some((scaled.max(0) as f64 / (count * count) as f64).sqrt())
    }
}

// --- the main loop's side ------------------------------------------------------------

/// What a window is for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// `zero`: its mean becomes the zero.
    Zero,
    /// `average`: its mean is only reported, and weighs the propeller.
    Average,
    /// The boot's own zero: no command to answer.
    BootZero,
}

impl Kind {
    /// The command's word, for its reply.
    fn word(&self) -> &'static str {
        match self {
            Kind::Average => "average",
            Kind::Zero | Kind::BootZero => "zero",
        }
    }
}

/// A zero or an average under way.
struct Averaging {
    kind: Kind,
    start_us: i64,
    end_us: i64,
    moments: Moments,
}

/// Where the boot's zero is.
#[derive(Clone, Copy, PartialEq)]
enum BootZero {
    Waiting,
    Running,
    Done,
}

/// What a pass found: the lines' flags, and whether the boot's zero is due.
#[derive(Clone, Copy, Default)]
pub struct CellFlags {
    /// `hx711_late`: no result for 300 ms, from a cell that has given results
    /// since boot.
    pub late: bool,
    /// `lost_sample`: a result replaced unread since the last pass.
    pub lost: bool,
    /// **The boot's zero may start**: the console starts it
    /// ([`Kind::BootZero`]) once the card and the display can be kept still,
    /// and asks again at the next pass until then.
    pub boot_zero_due: bool,
}

/// **The replies of `zero` and `average`, to the USB console**, whose
/// commands they are (protocol.md, "Commands"): they come in a later pass,
/// when the window ends, routed by hand as motor.rs routes `arm`'s, so that
/// they reach the console whatever else runs then.
fn reply(say: impl FnOnce()) {
    lines::to(Recipients::USB, say);
}

/// **The cell as the main loop keeps it.**
pub struct Cell {
    /// The zero, in counts: thrust's origin.
    zero: Option<f64>,
    /// The last zero's or average's mean, the motor still: the weighed mass's.
    still_mean: Option<f64>,
    averaging: Option<Averaging>,
    boot_zero: BootZero,
    /// The result count last seen by a pass, and last printed in a line.
    seen_count: u32,
    printed_count: u32,
    /// When results started coming, for the boot's zero.
    results_since_us: Option<i64>,
    late_said: bool,
    lost_seen: u32,
    /// The status interval's thrust: its sum and samples.
    thrust_sum_g: f64,
    thrust_samples: u32,
}

impl Cell {
    pub fn new() -> Cell {
        Cell {
            zero: None,
            still_mean: None,
            averaging: None,
            boot_zero: BootZero::Waiting,
            seen_count: 0,
            printed_count: 0,
            results_since_us: None,
            late_said: false,
            lost_seen: 0,
            thrust_sum_g: 0.0,
            thrust_samples: 0,
        }
    }

    /// **A zero or an average runs**: the display stays still, the card idle.
    pub fn averaging(&self) -> bool {
        self.averaging.is_some()
    }

    /// **Thrust from a count**, with this zero and the calibration; `None`
    /// before either.
    pub fn thrust_of(&self, raw: i32, parameters: &Parameters) -> Option<f32> {
        let zero = self.zero?;
        let counts_per_gram = parameters.counts_per_gram?;
        thrust_g(zero, raw, counts_per_gram)
    }

    /// **`weighed_mass_g`**, from the last zero's or average's mean.
    pub fn weighed_mass_g(&self, parameters: &Parameters) -> Option<f32> {
        let still_mean = self.still_mean?;
        let empty_counts = parameters.empty_counts?;
        let counts_per_gram = parameters.counts_per_gram?;
        let moving_mass_g = parameters.moving_mass_g?;
        weighed_mass_g(still_mean, empty_counts, counts_per_gram, moving_mass_g)
    }

    /// **Why a window of `duration_ms` may not start**, as far as the cell
    /// itself goes: one runs already, or the length is out of range. `None`
    /// when it may; the console adds the motor's, the card's and the
    /// display's conditions (console.rs, `begin_window`).
    pub fn refusal(&self, duration_ms: u32) -> Option<(&'static str, String)> {
        if self.averaging.is_some() {
            return Some(("busy", "a zero or an average runs".to_string()));
        }
        if !(SHORTEST_MS..=LONGEST_MS).contains(&duration_ms) {
            return Some(("bad_argument", format!("duration_ms is {SHORTEST_MS} to {LONGEST_MS}")));
        }
        None
    }

    /// **`zero`, `average` or the boot's zero**: the window opens 50 ms from
    /// now. The `average` line and the reply come from [`Cell::pass`] once it
    /// ends. An `Err` is the error to answer now.
    pub fn start(&mut self, kind: Kind, duration_ms: u32, now_us: i64) -> Result<(), (&'static str, String)> {
        if let Some(refused) = self.refusal(duration_ms) {
            return Err(refused);
        }
        let start_us = now_us + LEAD_US;
        let end_us = start_us + duration_ms as i64 * 1000;
        self.averaging = Some(Averaging { kind, start_us, end_us, moments: Moments::new() });
        self.boot_zero = match kind {
            Kind::BootZero => BootZero::Running,
            // **A user's zero replaces the boot's**, which would otherwise
            // open by itself later and keep a mean taken with the pan or the
            // weight on (bringup.md, "Calibrating the load cell").
            Kind::Zero => BootZero::Done,
            // An average sets no zero: the boot's still comes.
            Kind::Average => self.boot_zero,
        };
        Ok(())
    }

    /// **The boot's zero given up**, if it has not started: the motor has
    /// been armed since boot. Disarmed, the propeller may still be coasting
    /// when the window would open, and protocol.md's own zeros wait for the
    /// speed to read 0 and 3 s more ("Steps"); so the zero waits for a
    /// `zero` instead. One that runs already ran disarmed, as `arm` is
    /// refused while a window is open.
    pub fn skip_boot_zero(&mut self) {
        match self.boot_zero {
            BootZero::Waiting => self.boot_zero = BootZero::Done,
            BootZero::Running | BootZero::Done => {}
        }
    }

    /// **Once a main-loop pass**: a new result into the running window and
    /// the status interval's thrust; a window that has ended, its line and
    /// reply; whether the boot's zero is due; `hx711_late`, said once an
    /// episode.
    pub fn pass(&mut self, now_us: i64, sample: Option<CellSample>, count: u32, parameters: &Parameters) -> CellFlags {
        if count != self.seen_count {
            self.seen_count = count;
            if let Some(sample) = sample {
                self.take(sample, parameters);
            }
        }
        if let Some(averaging) = &self.averaging {
            if now_us >= averaging.end_us + FINISH_US {
                self.finish();
            }
        }
        // Whether the cell has given a result since boot: the count of them
        // is above 0. Before that it is not "late", it is not wired.
        let seen_since_boot = count > 0;
        let late = late(now_us);
        match (late, self.late_said) {
            (true, false) => {
                self.late_said = true;
                self.results_since_us = None;
                // The pins' rows from pinmap.rs, `row 20` and `row 21`.
                let rows = format!("DT on {}, SCK on {}", pinmap::row_words(pinmap::HX711_DATA), pinmap::row_words(pinmap::HX711_CLOCK));
                let text = match seen_since_boot {
                    true => format!("no cell sample for 300 ms: the HX711's {rows}, or its 3V3"),
                    false => format!("no cell sample since boot: the HX711's {rows}, or its 3V3; the lines go on without the cell"),
                };
                lines::warning("hx711_late", &text);
            }
            (false, true) => self.late_said = false,
            _ => {}
        }
        if !late && self.results_since_us.is_none() && sample.is_some() {
            self.results_since_us = Some(now_us);
        }
        // A second of results, at least 6 s after boot, and no window yet.
        let results_for_a_second = match self.results_since_us {
            Some(since) => now_us - since >= BOOT_ZERO_RESULTS_US,
            None => false,
        };
        let boot_zero_due = self.boot_zero == BootZero::Waiting
            && self.averaging.is_none()
            && now_us >= BOOT_ZERO_EARLIEST_US
            && results_for_a_second;
        let lost_now = lost();
        let lost_grew = lost_now != self.lost_seen;
        self.lost_seen = lost_now;
        CellFlags { late: late && seen_since_boot, lost: lost_grew, boot_zero_due }
    }

    /// A new result: into the window when it counts there, and into the
    /// status interval's thrust.
    fn take(&mut self, sample: CellSample, parameters: &Parameters) {
        if let Some(averaging) = self.averaging.as_mut() {
            // An unstamped result's moment is unknown: it is left out.
            if sample.stamped && in_window(sample.time_us, averaging.start_us, averaging.end_us) {
                averaging.moments.add(sample.raw);
            }
        }
        if let Some(thrust) = self.thrust_of(sample.raw, parameters) {
            self.thrust_sum_g += thrust as f64;
            self.thrust_samples += 1;
        }
    }

    /// **A window ended**: the `average` line; a zero's mean kept as the
    /// zero; the reply, but for the boot's own zero.
    fn finish(&mut self) {
        let Some(averaging) = self.averaging.take() else {
            return;
        };
        if averaging.kind == Kind::BootZero {
            self.boot_zero = BootZero::Done;
        }
        let mean = averaging.moments.mean();
        // The mean and the deviation to one decimal, or `-` with no sample:
        // matched by hand rather than mapped, as everywhere here.
        let mean_text = match mean {
            Some(mean) => format!("{mean:.1}"),
            None => "-".to_string(),
        };
        let deviation_text = match averaging.moments.deviation() {
            Some(deviation) => format!("{deviation:.1}"),
            None => "-".to_string(),
        };
        reply(|| {
            lines::say!(
                "average start_us={} end_us={} samples={} mean={mean_text} deviation={deviation_text}",
                averaging.start_us,
                averaging.end_us,
                averaging.moments.samples()
            )
        });
        let Some(mean) = mean else {
            if averaging.kind != Kind::BootZero {
                let text = match averaging.kind {
                    Kind::Zero => "no cell sample in the window: the zero is unchanged",
                    _ => "no cell sample in the window",
                };
                reply(|| lines::error(averaging.kind.word(), "hx711_late", text));
            }
            return;
        };
        self.still_mean = Some(mean);
        if averaging.kind != Kind::Average {
            self.zero = Some(mean);
        }
        if averaging.kind != Kind::BootZero {
            reply(|| lines::ok(averaging.kind.word(), ""));
        }
    }

    /// **The telemetry line's cell sample**: the newest stamped result, once,
    /// in the line after it was ready; `None` (`-`) in the lines after.
    pub fn telemetry(&mut self, sample: Option<CellSample>, count: u32) -> Option<CellSample> {
        let new = count != self.printed_count;
        self.printed_count = count;
        match (new, sample) {
            (true, Some(sample)) if sample.stamped => Some(sample),
            _ => None,
        }
    }

    /// **The status interval's thrust**, its mean in g, the sums begun again.
    pub fn close_status_interval(&mut self) -> Option<f32> {
        let mean = match self.thrust_samples {
            0 => None,
            samples => Some((self.thrust_sum_g / samples as f64) as f32),
        };
        self.thrust_sum_g = 0.0;
        self.thrust_samples = 0;
        mean
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Thrust from counts**, bring-up's numbers: 12,000 counts per gram of
    /// downward load, a zero of 104,125; 24,000 counts less is 2 g of thrust.
    /// A negative calibration, of either sign as bring-up allows, flips it
    /// back.
    #[test]
    fn thrust_from_counts() {
        assert_eq!(thrust_g(104_125.0, 104_125, 12_000.0), Some(0.0));
        assert_eq!(thrust_g(104_125.0, 80_125, 12_000.0), Some(2.0));
        assert_eq!(thrust_g(104_125.0, 128_125, -12_000.0), Some(2.0));
        assert_eq!(thrust_g(104_125.0, 80_125, 0.0), None);
    }

    /// **The net load and the force stop**: the moving parts' 20 g pressing,
    /// thrust lifting; 110 % of 100 g is 110 g.
    #[test]
    fn the_net_load() {
        assert_eq!(net_load_g(0.0, 20.0, 0.0), 20.0);
        assert_eq!(net_load_g(20.0, 20.0, 0.0), 0.0);
        assert_eq!(net_load_g(110.0, 20.0, 0.0), 90.0);
        // Pushing, a 5 g propeller's weight counts: −85 g of thrust presses with 110 g.
        assert_eq!(net_load_g(-85.0, 20.0, 5.0), 110.0);
        let parameters = Parameters::new();
        assert!((force_limit_g(&parameters) - 110.0).abs() < 1e-4);
    }

    /// **The weighed mass**: the empty cell E, the assembly's 20 g, a 3 g
    /// propeller: (E + 23 × cpg − E) ÷ cpg − 20 = 3.
    #[test]
    fn the_weighed_mass() {
        let (empty, counts_per_gram) = (50_000.0f32, 12_000.0f32);
        let still = empty as f64 + 23.0 * counts_per_gram as f64;
        let mass = weighed_mass_g(still, empty, counts_per_gram, 20.0).expect("calibrated");
        assert!((mass - 3.0).abs() < 1e-4, "{mass}");
        assert_eq!(weighed_mass_g(still, empty, 0.0, 20.0), None);
    }

    /// **The window**: a result counts from 100 ms after the window opened,
    /// to its end.
    #[test]
    fn the_window() {
        assert!(!in_window(1_099_999, 1_000_000, 2_000_000));
        assert!(in_window(1_100_000, 1_000_000, 2_000_000));
        assert!(in_window(2_000_000, 1_000_000, 2_000_000));
        assert!(!in_window(2_000_001, 1_000_000, 2_000_000));
    }

    /// **Mean and deviation**: 35 counts of noise about 104,125, exactly.
    #[test]
    fn mean_and_deviation() {
        let mut moments = Moments::new();
        assert_eq!(moments.mean(), None);
        for value in [104_090, 104_160, 104_090, 104_160] {
            moments.add(value);
        }
        assert_eq!(moments.mean(), Some(104_125.0));
        assert_eq!(moments.deviation(), Some(35.0));
        // The rails, far apart, stay exact in the 128-bit square sum.
        let mut wide = Moments::new();
        wide.add(hx711::RAIL_HIGH);
        wide.add(hx711::RAIL_LOW);
        assert_eq!(wide.mean(), Some(-0.5));
        assert_eq!(wide.deviation(), Some(8_388_607.5));
    }

    /// **The telemetry's sample**: printed once, stamped only.
    #[test]
    fn a_sample_is_printed_once() {
        let mut cell = Cell::new();
        let sample = CellSample { time_us: 1_000, raw: 104_125, stamped: true };
        assert_eq!(cell.telemetry(Some(sample), 1).map(|printed| printed.raw), Some(104_125));
        assert!(cell.telemetry(Some(sample), 1).is_none());
        let unstamped = CellSample { stamped: false, ..sample };
        assert!(cell.telemetry(Some(unstamped), 2).is_none());
    }

    /// **A cell missing since boot, then the boot's zero**, through
    /// [`Cell::pass`]: no result since boot is one warning and no flag; once
    /// results come, the boot's zero is due a second later, and only once;
    /// its window sets the zero; results stopping then raise the flag.
    ///
    /// The thread's view is the shared `HEALTH`, set here by hand; no other
    /// test touches it.
    #[test]
    fn a_missing_cell_then_the_boot_zero() {
        let parameters = Parameters::new();
        let mut cell = Cell::new();
        *health() = hx711::Health::new();
        // The thread started at 1 s; at 2 s nothing has come.
        health().started_us = Some(1_000_000);
        let flags = cell.pass(2_000_000, None, 0, &parameters);
        assert!(!flags.late, "no flag for a cell not seen since boot");
        assert!(cell.late_said, "its warning, once");
        assert!(!flags.boot_zero_due);
        // Results every 100 ms from 6 s, each seen a millisecond later; the
        // boot's zero started as soon as it is due, as the console does.
        let mut count = 0;
        let mut started_at = None;
        let mut last = None;
        for step in 0..65 {
            let time_us = 6_000_000 + step * 100_000;
            count += 1;
            health().last_ready_us = Some(time_us);
            // 35 counts either side of 104,125, alternately.
            let raw = match step % 2 {
                0 => 104_090,
                _ => 104_160,
            };
            let sample = CellSample { time_us, raw, stamped: true };
            last = Some(sample);
            let now = time_us + 1_000;
            let flags = cell.pass(now, Some(sample), count, &parameters);
            assert!(!flags.late);
            if flags.boot_zero_due {
                assert!(started_at.is_none(), "due once");
                assert!(cell.start(Kind::BootZero, BOOT_ZERO_MS, now).is_ok());
                started_at = Some(now);
            }
        }
        // A second after the first result, seen at 6.001 s.
        assert_eq!(started_at, Some(7_001_000));
        // Its window, 7.051 to 12.051 s, ended: its mean is the zero.
        assert!(!cell.averaging());
        let zero = cell.zero.expect("the boot's zero");
        assert!((104_090.0..=104_160.0).contains(&zero), "{zero}");
        // Then the results stop: 400 ms after the last, the flag.
        let flags = cell.pass(12_400_000 + 400_000, last, count, &parameters);
        assert!(flags.late, "the flag for a cell that was there");
        assert!(!flags.boot_zero_due, "the boot's zero is done");
    }

    /// **A zero's window**, by hand: results before the window's first 100 ms
    /// and after its end left out; its mean becomes the zero, and thrust
    /// follows it.
    #[test]
    fn a_zero_window() {
        let mut cell = Cell::new();
        let mut parameters = Parameters::new();
        parameters.counts_per_gram = Some(12_000.0);
        assert!(cell.start(Kind::Zero, 1_000, 0).is_ok());
        assert!(cell.start(Kind::Average, 1_000, 0).is_err());
        // The window: 50,000 to 1,050,000; results count from 150,000.
        for (time_us, raw) in [(100_000, 1), (150_000, 104_100), (600_000, 104_150), (1_050_000, 104_125), (1_060_000, 2)] {
            cell.take(CellSample { time_us, raw, stamped: true }, &parameters);
        }
        cell.finish();
        assert_eq!(cell.zero, Some((104_100.0 + 104_150.0 + 104_125.0) / 3.0));
        assert_eq!(cell.thrust_of(104_125 - 24_000, &parameters), Some(2.0));
        assert!(!cell.averaging());
    }

    /// **The boot's zero retired**: an `average` leaves it waiting, a user's
    /// `zero` replaces it, and arming the motor gives it up before it starts,
    /// never once it runs. (`BootZero` has no `Debug`, so these compare with
    /// `==` inside `assert!` rather than with `assert_eq!`.)
    #[test]
    fn a_users_zero_or_an_arm_retires_the_boot_zero() {
        let mut cell = Cell::new();
        assert!(cell.start(Kind::Average, 1_000, 0).is_ok());
        cell.finish();
        assert!(cell.boot_zero == BootZero::Waiting, "an average sets no zero");
        assert!(cell.start(Kind::Zero, 1_000, 2_000_000).is_ok());
        assert!(cell.boot_zero == BootZero::Done, "a zero replaces the boot's");
        let mut armed = Cell::new();
        armed.skip_boot_zero();
        assert!(armed.boot_zero == BootZero::Done, "arming gives it up");
        let mut running = Cell::new();
        assert!(running.start(Kind::BootZero, BOOT_ZERO_MS, 0).is_ok());
        running.skip_boot_zero();
        assert!(running.boot_zero == BootZero::Running, "one that runs goes on");
    }
}
