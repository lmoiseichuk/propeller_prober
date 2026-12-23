//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! DShot to the ESC on pinmap.rs's `ESC_DSHOT`, bidirectional: the commands go
//! out and the ESC's electrical speed comes back on the same wire
//! (doc/pinmap.md, "The ESC and the motor"). [`start`] sets the line up, held
//! low, and [`spawn`] starts its thread; [`super::setup`] calls each once.
//!
//! ## One frame
//!
//! Bidirectional DShot is inverted: the line rests high, and each of a
//! frame's 16 bits starts low, for 75 % of the bit for a one and 37.5 % for a
//! zero. The bits are 11 of throttle (0, or 48-2047), 1 asking for a telemetry
//! packet on the TLM pad, and 4 of checksum, inverted for this mode.
//!
//! 1. The pad is switched to push-pull and the RMT's transmit channel sends
//!    the frame, ending high.
//! 2. Its done interrupt ([`on_sent`]) switches the pad to open drain, so
//!    that the line rests on the pull-ups, the P4's own and the ESC's, and
//!    arms the receive channel on the same pin.
//! 3. About 30 µs later the ESC drives its answer: 21 bits at 5/4 of the
//!    frame's rate, GCR-coded, a level change for each one-bit. The receive
//!    channel's done interrupt ([`on_received`]) notes how many symbols came.
//! 4. Before the next frame, this module's thread decodes them ([`decode`],
//!    dshot_reply.rs): the period of one electrical revolution in µs, as a
//!    9-bit mantissa and a 3-bit exponent, and a checksum. A period shorter
//!    than any motor's, which AM32 sends after a restart from the motor's
//!    start to its first commutation, is a good reply with no speed.
//!
//! ## Holding the line low
//!
//! With no frames to send, the line is driven low, so that no current flows
//! into the signal pad of an ESC that has no supply (protocol.md, "States").
//! The first frame after that follows one period of the line high, the level
//! the ESC reads as bidirectional DShot.
//!
//! ## The interface
//!
//! The main loop and this module's thread meet in [`LINE`], a set of
//! atomics: what to send, and what was heard. **The thread keeps a lease:**
//! when the main loop has not renewed [`Shared::lease_until_ms`] in time, its
//! frames carry zero throttle, so a main loop that has stopped cannot leave
//! the motor turning.

use core::ffi::c_void;
use core::ptr;
use core::sync::atomic::{AtomicBool, AtomicU16, AtomicU32, AtomicUsize, Ordering};

use esp_idf_svc::hal::task::thread::ThreadSpawnConfiguration;
use esp_idf_svc::sys::{self, esp, EspError};

use super::dshot_reply::{self, Reply};
use crate::cores;
use crate::lines;
use crate::pinmap;

/// **The line's pin**, pinmap.rs's `ESC_DSHOT`, as ESP-IDF numbers it: a
/// constant, made by a `const fn` while compiling, so that the interrupt
/// below ([`on_sent`]) has it without reading anything. -1 for a `None`,
/// which [`start`] refuses before the line is ever set up.
const GPIO: i32 = pinmap::gpio_number(pinmap::ESC_DSHOT);

/// The line's thread: the highest priority of the firmware's own, above the
/// console's and the buses' work, and its stack.
const THREAD_PRIORITY: u8 = 20;
const THREAD_STACK_BYTES: usize = 6 * 1024;

/// The RMT's resolution: 40 MHz, 25 ns a tick.
const RESOLUTION_HZ: u32 = 40_000_000;

/// The RMT memory a channel takes, in symbols: one block, 48 on the P4.
const MEMORY_SYMBOLS: usize = 48;

/// The most symbols a reply can hold, with room for a disturbed one.
const RECEIVE_SYMBOLS: usize = 64;

/// The receive channel's glitch filter: anything shorter is not a level.
const GLITCH_NS: u32 = 150;

/// How long the line holds low, or high before the first frame, in ticks of
/// each of the two halves of the one symbol sent: 10 µs each.
const HOLD_TICKS: u32 = 400;

extern "C" {
    // ESP-IDF's GPIO driver has these, declared in its esp_private/gpio.h,
    // which esp-idf-sys's bindings leave out; the functions themselves are in
    // the driver every build links. Each sets one pad register's bit, so they
    // are safe in an interrupt.
    fn gpio_od_enable(gpio_num: sys::gpio_num_t) -> sys::esp_err_t;
    fn gpio_od_disable(gpio_num: sys::gpio_num_t) -> sys::esp_err_t;
}

/// What the main loop asks of the line, and what the line heard.
pub struct Shared {
    /// Frames go out while this is set; otherwise the line is held low.
    pub sending: AtomicBool,
    /// The throttle in DShot steps: 0, or 1-2000, which are DShot's 48-2047.
    pub throttle: AtomicU16,
    /// Set by the main loop once arming is over: from then on a missing or
    /// garbled reply counts as bad. While AM32 finds the signal and plays its
    /// armed tune it answers patchily, and that is not a fault.
    pub counting: AtomicBool,
    /// Set by the main loop once a telemetry line: the next frame asks for a
    /// packet on the TLM pad, and clears it.
    pub telemetry_request: AtomicBool,
    /// **A DShot command**, 1-47, sent in place of zero throttle for the next
    /// `command_frames` frames: set by the main loop ([`send_command`]),
    /// counted down by this module's thread. Never in place of a throttle
    /// above zero, as an ESC acts on a command only with the motor still.
    pub command: AtomicU16,
    pub command_frames: AtomicU32,
    /// DShot300 or DShot600.
    pub rate: AtomicU32,
    /// Frames a second, 500-4,000.
    pub frames_per_s: AtomicU32,
    /// Milliseconds since boot until which the main loop's throttle stands;
    /// renewed on each of its passes.
    pub lease_until_ms: AtomicU32,

    /// Frames sent since boot.
    pub frames: AtomicU32,
    /// Replies decoded, and replies missing or failing their checks, since
    /// boot: the main loop differences them per line.
    pub good_replies: AtomicU32,
    pub bad_replies: AtomicU32,
    /// The sum of the electrical speeds the good replies reported since the
    /// main loop last took it, for a line's mean, and how many there were:
    /// those with a speed, a still motor's 0 included, never an
    /// [`Reply::Unmeasured`] one.
    pub electrical_rpm_sum: AtomicU32,
    pub electrical_rpm_count: AtomicU32,
    /// Good replies in a row, up to now: the main loop arms on a steady run
    /// of them (AM32 stops answering for about 0.3 s while it plays its armed
    /// tune, which comes about a second into the frames).
    pub in_a_row: AtomicU32,
    /// The electrical speed of the latest good reply that carried one.
    pub electrical_rpm: AtomicU32,
    /// Milliseconds since boot of the latest good reply, and of the latest
    /// reporting a speed above zero.
    pub last_good_ms: AtomicU32,
    pub last_turning_ms: AtomicU32,
    /// Frames the lease turned to zero throttle.
    pub lapsed: AtomicU32,
    /// Good replies reporting a speed above zero, since boot: the main loop's
    /// no_rotation rule looks for one more since the throttle rose.
    pub turning_replies: AtomicU32,
    /// The good and the failed replies of the last whole second, for the
    /// probe and the `bad_replies` warning.
    pub good_last_second: AtomicU32,
    pub bad_last_second: AtomicU32,
}

impl Shared {
    const fn new() -> Shared {
        Shared {
            sending: AtomicBool::new(false),
            counting: AtomicBool::new(false),
            throttle: AtomicU16::new(0),
            telemetry_request: AtomicBool::new(false),
            command: AtomicU16::new(0),
            command_frames: AtomicU32::new(0),
            rate: AtomicU32::new(600),
            frames_per_s: AtomicU32::new(1000),
            lease_until_ms: AtomicU32::new(0),
            frames: AtomicU32::new(0),
            good_replies: AtomicU32::new(0),
            bad_replies: AtomicU32::new(0),
            electrical_rpm_sum: AtomicU32::new(0),
            electrical_rpm_count: AtomicU32::new(0),
            in_a_row: AtomicU32::new(0),
            electrical_rpm: AtomicU32::new(0),
            last_good_ms: AtomicU32::new(0),
            last_turning_ms: AtomicU32::new(0),
            lapsed: AtomicU32::new(0),
            turning_replies: AtomicU32::new(0),
            good_last_second: AtomicU32::new(0),
            bad_last_second: AtomicU32::new(0),
        }
    }
}

/// The one line.
pub static LINE: Shared = Shared::new();

// --- what the interrupts share with the thread ------------------------------
//
// Plain statics, written before the channels are enabled or only by the
// interrupt that owns them, and read by the thread after the interrupt's flag
// says so. Atomics carry the flags and the handle, so the compiler orders the
// accesses around them.

/// The receive channel's handle, for [`on_sent`] to arm it.
static RECEIVE_CHANNEL: AtomicUsize = AtomicUsize::new(0);
/// Set just before a frame goes out, so that [`on_sent`] arms the receiver
/// after frames only, not after holding the line.
static FRAME_IN_FLIGHT: AtomicBool = AtomicBool::new(false);
/// The longest level a reply holds, in ns: past it the reception ends.
static RECEIVE_IDLE_NS: AtomicU32 = AtomicU32::new(8_000);
/// Set by [`on_sent`] when it armed the receiver, cleared by [`on_received`]:
/// still set at the next frame means no reply came, and the receiver, still
/// waiting, would take the frame itself for a reply, so it is reset first.
static RECEIVER_ARMED: AtomicBool = AtomicBool::new(false);
/// Set by [`on_received`], with the symbols' count.
static REPLY_READY: AtomicBool = AtomicBool::new(false);
static REPLY_SYMBOLS: AtomicUsize = AtomicUsize::new(0);
/// `rmt_receive` refusals in [`on_sent`]: the receiver was still busy.
static RECEIVE_REFUSED: AtomicU32 = AtomicU32::new(0);
/// The line's thread, for the pacing timer to wake.
static TASK: AtomicUsize = AtomicUsize::new(0);

/// Where the receiver writes: internal RAM, aligned as the driver asks.
#[repr(C, align(64))]
struct ReceiveBuffer([sys::rmt_symbol_word_t; RECEIVE_SYMBOLS]);

static mut RECEIVED: ReceiveBuffer = ReceiveBuffer([sys::rmt_symbol_word_t { val: 0 }; RECEIVE_SYMBOLS]);

/// One RMT symbol: two levels, each held for a number of ticks.
fn symbol(level0: u32, ticks0: u32, level1: u32, ticks1: u32) -> sys::rmt_symbol_word_t {
    // The word's layout: duration0 in bits 0-14, level0 in bit 15,
    // duration1 in bits 16-30, level1 in bit 31.
    sys::rmt_symbol_word_t { val: (ticks0 & 0x7FFF) | (level0 << 15) | ((ticks1 & 0x7FFF) << 16) | (level1 << 31) }
}

/// The transmit channel's done interrupt.
///
/// After a frame only: the pad to open drain, so that the ESC can drive the
/// line, then the receiver armed. `rmt_receive` may be called here because
/// sdkconfig.defaults puts it in IRAM (`CONFIG_RMT_RECV_FUNC_IN_IRAM`).
unsafe extern "C" fn on_sent(
    _channel: sys::rmt_channel_handle_t,
    _data: *const sys::rmt_tx_done_event_data_t,
    _context: *mut c_void,
) -> bool {
    if !FRAME_IN_FLIGHT.swap(false, Ordering::AcqRel) {
        return false;
    }
    gpio_od_enable(GPIO);
    let config = sys::rmt_receive_config_t {
        signal_range_min_ns: GLITCH_NS,
        signal_range_max_ns: RECEIVE_IDLE_NS.load(Ordering::Relaxed),
        ..Default::default()
    };
    let channel = RECEIVE_CHANNEL.load(Ordering::Relaxed) as sys::rmt_channel_handle_t;
    let buffer = ptr::addr_of_mut!(RECEIVED) as *mut c_void;
    let status = sys::rmt_receive(channel, buffer, core::mem::size_of::<ReceiveBuffer>(), &config);
    match status == sys::ESP_OK {
        true => RECEIVER_ARMED.store(true, Ordering::Release),
        false => {
            RECEIVE_REFUSED.fetch_add(1, Ordering::Relaxed);
        }
    }
    // No task was woken here.
    false
}

/// The receive channel's done interrupt: the reply's symbols are in
/// [`RECEIVED`]; their count is noted for the thread.
unsafe extern "C" fn on_received(
    _channel: sys::rmt_channel_handle_t,
    data: *const sys::rmt_rx_done_event_data_t,
    _context: *mut c_void,
) -> bool {
    REPLY_SYMBOLS.store((*data).num_symbols, Ordering::Relaxed);
    RECEIVER_ARMED.store(false, Ordering::Release);
    REPLY_READY.store(true, Ordering::Release);
    false
}

/// The pacing timer: wakes the line's thread once a frame period.
unsafe extern "C" fn tick(_argument: *mut c_void) {
    let task = TASK.load(Ordering::Relaxed) as sys::TaskHandle_t;
    if !task.is_null() {
        sys::xTaskGenericNotify(task, 0, 0, sys::eNotifyAction_eIncrement, ptr::null_mut());
    }
}

/// The frame's bit timing for a rate, in ticks: (period, a one's low time, a
/// zero's low time).
fn bit_timing(rate: u32) -> (u32, u32, u32) {
    match rate {
        300 => (133, 100, 50),
        // DShot600: 1.675 µs bits, a one low for 1.25 µs, a zero for 0.625 µs.
        _ => (67, 50, 25),
    }
}

/// A reply's bit, in ticks: 5/4 of the frame's rate.
fn reply_bit_ticks(rate: u32) -> f32 {
    RESOLUTION_HZ as f32 / (rate as f32 * 1000.0 * 1.25)
}

/// The frame for a throttle in DShot steps (0, or 1-2000) and the telemetry
/// request, with the checksum inverted, as bidirectional DShot has it.
pub fn frame(throttle: u16, telemetry: bool) -> u16 {
    let value: u16 = match throttle {
        0 => 0,
        steps => steps.min(2000) + 47,
    };
    packet(value, telemetry)
}

/// **The frame for a DShot command**, 1-47: the value as it is, not a
/// throttle's step, with no telemetry request, which AM32 does not need for
/// one.
pub fn command_frame(command: u16) -> u16 {
    packet(command.clamp(1, 47), false)
}

/// An 11-bit value and the telemetry bit, with their checksum inverted, as
/// bidirectional DShot has it.
fn packet(value: u16, telemetry: bool) -> u16 {
    let word = (value << 1) | telemetry as u16;
    let checksum = !(word ^ (word >> 4) ^ (word >> 8)) & 0x0F;
    (word << 4) | checksum
}

/// **The spin direction's commands**, DShot's numbering as AM32 takes them:
/// the ESC's own direction, the one its settings hold (set at bring-up to
/// counter-clockwise seen from above), and the reverse of it. Neither is
/// saved: the ESC keeps it until it loses power, so every arming sends one.
pub const SPIN_DIRECTION_NORMAL: u16 = 20;
pub const SPIN_DIRECTION_REVERSED: u16 = 21;

/// How many frames a command takes: AM32 acts on one that came in six frames
/// running, armed and with the motor still; ten leave a margin for a frame
/// lost.
pub const COMMAND_FRAMES: u32 = 10;

/// **Queue a DShot command** for the next `frames` frames that carry zero
/// throttle.
pub fn send_command(command: u16, frames: u32) {
    // The command before its count, which the thread reads first.
    LINE.command.store(command, Ordering::Relaxed);
    LINE.command_frames.store(frames, Ordering::Release);
}

/// Whether a queued command still has frames to go.
pub fn command_pending() -> bool {
    LINE.command_frames.load(Ordering::Acquire) > 0
}

/// **Decode a reply from its received symbols** (dshot_reply.rs, which
/// unpacks each word's two levels and says why a reply may carry no speed):
/// the words' raw values copied out of the RMT's union, 256 bytes on the
/// line thread's 6 KB stack.
pub fn decode(symbols: &[sys::rmt_symbol_word_t], bit_ticks: f32) -> Reply {
    let mut words = [0u32; RECEIVE_SYMBOLS];
    let mut count = 0;
    for symbol in symbols.iter().take(RECEIVE_SYMBOLS) {
        // SAFETY: every bit pattern of the union is a valid u32.
        words[count] = unsafe { symbol.val };
        count += 1;
    }
    dshot_reply::decode(&words[..count], bit_ticks)
}

/// The line's RMT channels and encoders.
pub struct Line {
    transmit: sys::rmt_channel_handle_t,
    /// The frame encoders, for DShot300 and DShot600.
    frames_300: sys::rmt_encoder_handle_t,
    frames_600: sys::rmt_encoder_handle_t,
    /// For the one symbol that holds the line low, or high.
    copy: sys::rmt_encoder_handle_t,
    /// The frame being sent: it has to stay put until the channel is done.
    frame_bytes: [u8; 2],
    hold_symbol: sys::rmt_symbol_word_t,
}

// SAFETY: the handles are used by the line's thread alone once it is started.
unsafe impl Send for Line {}

impl Line {
    /// Set up the channels on the line's pin, the line held low.
    fn new() -> Result<Line, EspError> {
        // SAFETY: ESP-IDF calls with configurations that live through each call.
        unsafe {
            let mut transmit: sys::rmt_channel_handle_t = ptr::null_mut();
            let mut transmit_config = sys::rmt_tx_channel_config_t {
                gpio_num: GPIO,
                clk_src: sys::soc_periph_rmt_clk_src_t_RMT_CLK_SRC_DEFAULT,
                resolution_hz: RESOLUTION_HZ,
                mem_block_symbols: MEMORY_SYMBOLS,
                trans_queue_depth: 4,
                intr_priority: 0,
                flags: Default::default(),
            };
            // Low from the start: no frames yet.
            transmit_config.flags.set_init_level(0);
            esp!(sys::rmt_new_tx_channel(&transmit_config, &mut transmit))?;
            let sent = sys::rmt_tx_event_callbacks_t { on_trans_done: Some(on_sent) };
            esp!(sys::rmt_tx_register_event_callbacks(transmit, &sent, ptr::null_mut()))?;
            esp!(sys::rmt_enable(transmit))?;

            // The receiver on the same pin: it takes the pin's input path and
            // turns on the P4's pull-up there; the transmitter keeps its output.
            let mut receive: sys::rmt_channel_handle_t = ptr::null_mut();
            let receive_config = sys::rmt_rx_channel_config_t {
                gpio_num: GPIO,
                clk_src: sys::soc_periph_rmt_clk_src_t_RMT_CLK_SRC_DEFAULT,
                resolution_hz: RESOLUTION_HZ,
                mem_block_symbols: MEMORY_SYMBOLS,
                intr_priority: 0,
                flags: Default::default(),
            };
            esp!(sys::rmt_new_rx_channel(&receive_config, &mut receive))?;
            let received = sys::rmt_rx_event_callbacks_t { on_recv_done: Some(on_received) };
            esp!(sys::rmt_rx_register_event_callbacks(receive, &received, ptr::null_mut()))?;
            esp!(sys::rmt_enable(receive))?;
            RECEIVE_CHANNEL.store(receive as usize, Ordering::Relaxed);

            let frames_300 = Self::frame_encoder(300)?;
            let frames_600 = Self::frame_encoder(600)?;
            let mut copy: sys::rmt_encoder_handle_t = ptr::null_mut();
            let copy_config: sys::rmt_copy_encoder_config_t = Default::default();
            esp!(sys::rmt_new_copy_encoder(&copy_config, &mut copy))?;

            Ok(Line {
                transmit,
                frames_300,
                frames_600,
                copy,
                frame_bytes: [0; 2],
                hold_symbol: symbol(0, HOLD_TICKS, 0, HOLD_TICKS),
            })
        }
    }

    /// A bytes encoder that sends each bit as one inverted DShot bit.
    unsafe fn frame_encoder(rate: u32) -> Result<sys::rmt_encoder_handle_t, EspError> {
        let (period, one_low, zero_low) = bit_timing(rate);
        let mut config = sys::rmt_bytes_encoder_config_t {
            bit0: symbol(0, zero_low, 1, period - zero_low),
            bit1: symbol(0, one_low, 1, period - one_low),
            flags: Default::default(),
        };
        config.flags.set_msb_first(1);
        let mut encoder: sys::rmt_encoder_handle_t = ptr::null_mut();
        esp!(sys::rmt_new_bytes_encoder(&config, &mut encoder))?;
        Ok(encoder)
    }

    /// Send one symbol of a level, and leave the line at it, push-pull.
    fn hold(&mut self, level: u32) {
        self.hold_symbol = symbol(level, HOLD_TICKS, level, HOLD_TICKS);
        let mut config = sys::rmt_transmit_config_t { loop_count: 0, flags: Default::default() };
        config.flags.set_eot_level(level);
        // SAFETY: the symbol lives in `self` until the wait below says the
        // channel is done with it.
        unsafe {
            gpio_od_disable(GPIO);
            sys::rmt_transmit(
                self.transmit,
                self.copy,
                ptr::addr_of!(self.hold_symbol) as *const c_void,
                core::mem::size_of::<sys::rmt_symbol_word_t>(),
                &config,
            );
            sys::rmt_tx_wait_all_done(self.transmit, 5);
        }
    }

    /// A receiver still armed from the last frame, which got no reply, is
    /// disabled and enabled again: that ends its wait, so [`on_sent`] can arm
    /// it for this frame's reply.
    fn reset_receiver(&mut self) {
        if !RECEIVER_ARMED.swap(false, Ordering::AcqRel) {
            return;
        }
        let channel = RECEIVE_CHANNEL.load(Ordering::Relaxed) as sys::rmt_channel_handle_t;
        // SAFETY: the receive channel's own handle, from this thread only.
        unsafe {
            sys::rmt_disable(channel);
            sys::rmt_enable(channel);
        }
    }

    /// Send one frame, push-pull, ending high; [`on_sent`] then lets the ESC answer.
    fn send(&mut self, frame: u16, rate: u32) {
        self.reset_receiver();
        // SAFETY: the previous frame was done long before (a frame takes
        // 27 µs, the period is at least 250 µs); the wait makes sure before
        // its bytes are overwritten.
        unsafe {
            sys::rmt_tx_wait_all_done(self.transmit, 2);
        }
        self.frame_bytes = frame.to_be_bytes();
        let encoder = match rate {
            300 => self.frames_300,
            _ => self.frames_600,
        };
        let mut config = sys::rmt_transmit_config_t { loop_count: 0, flags: Default::default() };
        config.flags.set_eot_level(1);
        RECEIVE_IDLE_NS.store(6 * (1_000_000 / (rate * 5 / 4)), Ordering::Relaxed);
        FRAME_IN_FLIGHT.store(true, Ordering::Release);
        // SAFETY: the bytes stay in `self` until the next send's wait.
        unsafe {
            gpio_od_disable(GPIO);
            let status = sys::rmt_transmit(
                self.transmit,
                encoder,
                self.frame_bytes.as_ptr() as *const c_void,
                self.frame_bytes.len(),
                &config,
            );
            if status != sys::ESP_OK {
                FRAME_IN_FLIGHT.store(false, Ordering::Release);
            }
        }
        LINE.frames.fetch_add(1, Ordering::Relaxed);
    }

    /// Account for the reply to the frame sent last, or its absence.
    fn take_reply(&mut self, rate: u32) {
        if !REPLY_READY.swap(false, Ordering::Acquire) {
            LINE.in_a_row.store(0, Ordering::Relaxed);
            // Missing: counted once arming is over ([`Shared::counting`]).
            if LINE.counting.load(Ordering::Relaxed) {
                LINE.bad_replies.fetch_add(1, Ordering::Relaxed);
            }
            return;
        }
        let count = REPLY_SYMBOLS.load(Ordering::Relaxed).min(RECEIVE_SYMBOLS);
        // SAFETY: the receiver finished writing before it set REPLY_READY, and
        // it is not armed again until the next frame is sent, after this.
        let buffer: &ReceiveBuffer = unsafe { &*ptr::addr_of!(RECEIVED) };
        let symbols = &buffer.0[..count];
        match decode(symbols, reply_bit_ticks(rate)) {
            Reply::Speed(electrical_rpm) => {
                LINE.in_a_row.fetch_add(1, Ordering::Relaxed);
                let now = machine::uptime_ms();
                LINE.good_replies.fetch_add(1, Ordering::Relaxed);
                LINE.electrical_rpm.store(electrical_rpm, Ordering::Relaxed);
                LINE.electrical_rpm_sum.fetch_add(electrical_rpm, Ordering::Relaxed);
                LINE.electrical_rpm_count.fetch_add(1, Ordering::Relaxed);
                LINE.last_good_ms.store(now, Ordering::Release);
                if electrical_rpm > 0 {
                    LINE.last_turning_ms.store(now, Ordering::Release);
                    LINE.turning_replies.fetch_add(1, Ordering::Release);
                }
            }
            // Whole and with its checksum right, so the line is well, but no
            // speed (dshot_reply.rs): counted good, and kept out of the
            // speed's mean, the latest speed and the turning replies, which
            // would otherwise take AM32's 2 µs placeholder for 30,000,000
            // electrical RPM.
            Reply::Unmeasured => {
                LINE.in_a_row.fetch_add(1, Ordering::Relaxed);
                LINE.good_replies.fetch_add(1, Ordering::Relaxed);
                LINE.last_good_ms.store(machine::uptime_ms(), Ordering::Release);
            }
            Reply::Invalid => {
                LINE.in_a_row.store(0, Ordering::Relaxed);
                if LINE.counting.load(Ordering::Relaxed) {
                    LINE.bad_replies.fetch_add(1, Ordering::Relaxed);
                }
            }
        }
    }

    /// The line's thread: one frame a period while [`Shared::sending`], the
    /// line held low otherwise. Never returns.
    pub fn run(mut self) -> ! {
        // SAFETY: this thread's own handle, for the timer to wake it.
        TASK.store(unsafe { sys::xTaskGetCurrentTaskHandle() } as usize, Ordering::Relaxed);
        let timer = Self::pacing_timer();
        let mut period_us = 0u32;
        let mut held_low = true;
        let mut frame_out = false;
        let mut rate = LINE.rate.load(Ordering::Relaxed);
        // The counts at the start of the current second.
        let mut second_start_ms = machine::uptime_ms();
        let mut good_at_start = 0u32;
        let mut bad_at_start = 0u32;
        loop {
            // The period follows `dshot_frames_per_s`, which changes only while
            // disarmed.
            let wanted = 1_000_000 / LINE.frames_per_s.load(Ordering::Relaxed).clamp(500, 4000);
            if wanted != period_us {
                period_us = wanted;
                // SAFETY: the timer handle is valid for the life of the thread.
                unsafe {
                    sys::esp_timer_stop(timer);
                    sys::esp_timer_start_periodic(timer, period_us as u64);
                }
            }
            // Wait for the timer's tick, or 10 ms if it has stopped.
            // SAFETY: a FreeRTOS call on this thread's own notification.
            unsafe {
                sys::ulTaskGenericNotifyTake(0, 1, 10);
            }

            if frame_out {
                self.take_reply(rate);
                frame_out = false;
            }
            let now_ms = machine::uptime_ms();
            if now_ms.wrapping_sub(second_start_ms) >= 1000 {
                let good = LINE.good_replies.load(Ordering::Relaxed);
                let bad = LINE.bad_replies.load(Ordering::Relaxed);
                LINE.good_last_second.store(good.wrapping_sub(good_at_start), Ordering::Relaxed);
                LINE.bad_last_second.store(bad.wrapping_sub(bad_at_start), Ordering::Relaxed);
                good_at_start = good;
                bad_at_start = bad;
                second_start_ms = now_ms;
            }
            if !LINE.sending.load(Ordering::Acquire) {
                if !held_low {
                    self.hold(0);
                    held_low = true;
                    // No frames, no speed: the last one heard is not current.
                    LINE.electrical_rpm.store(0, Ordering::Relaxed);
                }
                continue;
            }
            if held_low {
                // One period high before the first frame: the ESC's rest.
                self.hold(1);
                held_low = false;
                continue;
            }
            rate = LINE.rate.load(Ordering::Relaxed);
            let lease_held = machine::uptime_ms().wrapping_sub(LINE.lease_until_ms.load(Ordering::Relaxed)) as i32 <= 0;
            let throttle = match lease_held {
                true => LINE.throttle.load(Ordering::Relaxed),
                false => {
                    LINE.lapsed.fetch_add(1, Ordering::Relaxed);
                    0
                }
            };
            // A command in place of zero throttle, while it has frames to go:
            // `try_update` takes one off in a single step, so a command the
            // main loop queues meanwhile is not lost, and answers Err at 0.
            // The telemetry request waits for the next throttle's frame.
            let command_due = throttle == 0
                && LINE
                    .command_frames
                    .try_update(Ordering::AcqRel, Ordering::Acquire, |left| left.checked_sub(1))
                    .is_ok();
            match command_due {
                true => self.send(command_frame(LINE.command.load(Ordering::Relaxed)), rate),
                false => {
                    let telemetry = LINE.telemetry_request.swap(false, Ordering::AcqRel);
                    self.send(frame(throttle, telemetry), rate);
                }
            }
            frame_out = true;
        }
    }

    /// A periodic esp_timer that wakes the thread: FreeRTOS's 1 ms tick
    /// cannot pace more than 1,000 frames a second.
    fn pacing_timer() -> sys::esp_timer_handle_t {
        let arguments = sys::esp_timer_create_args_t {
            callback: Some(tick),
            arg: ptr::null_mut(),
            dispatch_method: sys::esp_timer_dispatch_t_ESP_TIMER_TASK,
            name: c"dshot".as_ptr(),
            skip_unhandled_events: true,
        };
        let mut timer: sys::esp_timer_handle_t = ptr::null_mut();
        // SAFETY: the arguments live through the call; the name is static.
        unsafe {
            sys::esp_timer_create(&arguments, &mut timer);
        }
        timer
    }
}

/// **Set up the line, held low**: called first of all at boot, so that the
/// line is low from the earliest moment. Its RMT channels' interrupts are
/// allocated on the calling task's core, the main task's, core 1, where the
/// line's thread runs ([`spawn`]). `None`, with the `dshot` warning saying
/// why, when the line has no pin in pinmap.rs or the RMT refused it: no
/// frames at all then.
pub fn start() -> Option<Line> {
    // A guard clause: the line cannot run without its pin.
    if let Err(unwired) = pinmap::required(pinmap::ESC_DSHOT, "ESC_DSHOT") {
        lines::warning("dshot", &format!("the DShot line did not start: {unwired}"));
        return None;
    }
    match Line::new() {
        Ok(line) => Some(line),
        Err(error) => {
            lines::warning("dshot", &format!("the DShot line did not start: {error}"));
            None
        }
    }
}

/// **Start the line's thread**, when [`start`] made the line: the highest
/// priority of the firmware's own, on core 1, the measurement's
/// (crate::cores), with its RMT's interrupts. Its refusals are said as
/// `dshot` warnings.
pub fn spawn(line: Option<Line>) {
    // A guard clause: no line, no thread; [`start`] has said why.
    let Some(line) = line else {
        return;
    };
    let configuration = ThreadSpawnConfiguration {
        name: Some(c"dshot"),
        stack_size: THREAD_STACK_BYTES,
        priority: THREAD_PRIORITY,
        pin_to_core: Some(cores::MEASUREMENT),
        ..Default::default()
    };
    if let Err(error) = configuration.set() {
        lines::warning("dshot", &format!("thread settings refused: {error}"));
    }
    // The size given to std as well: std's own default would override it.
    let spawned = std::thread::Builder::new().stack_size(THREAD_STACK_BYTES).spawn(move || line.run());
    // Back to the defaults for any thread spawned after this one.
    if let Err(error) = ThreadSpawnConfiguration::default().set() {
        lines::warning("dshot", &format!("thread settings not restored: {error}"));
    }
    if let Err(error) = spawned {
        lines::warning("dshot", &format!("the line's thread did not start: {error}"));
    }
}

/// How often the receiver could not be armed after a frame since boot.
pub fn receive_refusals() -> u32 {
    RECEIVE_REFUSED.load(Ordering::Relaxed)
}

/// The self-test, from the last whole second: `None` while the line is held
/// low, or while the ESC answers at least nine frames in ten.
pub fn probe() -> Option<String> {
    if !LINE.sending.load(Ordering::Relaxed) {
        return None;
    }
    let good = LINE.good_last_second.load(Ordering::Relaxed);
    let bad = LINE.bad_last_second.load(Ordering::Relaxed);
    if good == 0 {
        return Some(format!(
            "no reply decoded in the last second, {bad} missing or failed, the receiver refused {} times since boot: \
             the DShot lead, then the 1 kOhm pull-up of pinmap.md",
            receive_refusals()
        ));
    }
    if bad * 10 > good + bad {
        return Some(format!("{bad} of {} replies failed in the last second", good + bad));
    }
    None
}
