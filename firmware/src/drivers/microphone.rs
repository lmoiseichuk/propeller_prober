//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **One INMP441 microphone on one I2S bus** (doc/pinmap.md, "The
//! microphones"; doc/protocol.md, "Audio"): the bus clocked while it is
//! wanted, its samples read by a thread of its own, their A-weighted level
//! kept, the microphone judged there or not, and a recording made into PSRAM
//! when one is asked for.
//!
//! ## The bus
//!
//! Each microphone has an I2S controller of its own: bus 0 is the P4's I2S0
//! on GPIO28-30 (the plane's socket by default), bus 1 is I2S1 on GPIO49-51
//! (the top's), bus 2 is I2S2 on GPIO31-33 (the bottom's), each pin
//! pinmap.rs's `MICROPHONE_BUS_<n>_...` ([`BUS_PINS`]). The controller is
//! the master: it drives SCK at 3.072 MHz and WS at 48 kHz, and reads SD.
//! [`start_all`] starts the three, as [`super::setup`] asks once at boot.
//!
//! - **32-bit slots, read with the driver's `bit_shift` off**: WS low is the
//!   left slot. The INMP441 wants exactly 64 SCK a frame, so the slots are 32
//!   bits, not 24. Its datasheet has its first bit one SCK after WS falls, the
//!   Philips format, for which ESP-IDF turns `bit_shift` on; with it on, the
//!   controller reads this microphone one SCK late ("One sample").
//! - **The left slot only, mono**: each module's L/R pad is tied to GND, which
//!   puts it in the left slot; the right slot is never read.
//! - **The 40 MHz crystal as the clock**: below chip revision 3 the P4's I2S
//!   cannot take its 160 MHz PLL (ESP-IDF aborts), and the crystal divides
//!   exactly: 40 MHz ÷ 12.288 MHz = 3 + 49/192, a fraction its divider holds,
//!   so the rate is 48,000.000 frames a second, from the same crystal as the
//!   board's microsecond clock.
//! - **The pull-down on SD**: between the microphone's 24 bits it lets go of
//!   SD; the P4's own pull-down holds the line low then, as the datasheet asks
//!   (a resistor, 100 kΩ is enough), and an empty socket reads 0.
//!
//! **The bus runs while it is wanted** (protocol.md): while an experiment
//! runs, a `record`, a probe or a listen needs it, as the main loop says each
//! pass ([`want`]). Stopped, its controller keeps its settings and its thread
//! sleeps, looking every 10 ms; started, it begins a fresh stream: the
//! filter, the levels and the verdict from nothing. An INMP441 sends zeros
//! for 2¹⁸ SCK cycles, 85 ms, after its clock starts: the first 100 ms of
//! every start are its start-up ([`START_UP_US`]), never judged nor recorded
//! (a recording asked inside them begins after them). Its output then wanders
//! far from zero for seconds, one sign for a second at a time, which the
//! A-weighted levels never hear and the verdict takes for a live microphone
//! ([`microphone_verdict`]). All three run whether a microphone is
//! plugged in or not; an empty socket reads zeros and [`probe`] says so.
//!
//! ## One sample
//!
//! The DMA stores each 32-bit slot as a little-endian word, the first bit
//! received in bit 31. The microphone's 24 bits, two's complement, are bits 31
//! to 8; bits 7 to 0 are whatever SD held after it let go, which is not
//! reliably 0, so they are dropped. [`sample_from_word`] shifts the word right
//! by 8, keeping the sign. In the WAV file a sample is three bytes, low first:
//! those are the word's bytes 1, 2 and 3, copied as they are.
//!
//! **The lowest bit tells whether the slot is read in step.** The microphone's
//! last bit is as often 1 as 0. Up to firmware 0.8 the bus ran with
//! `bit_shift` on, and in 363 recordings, 174,240,000 samples, bit 0 was never
//! set: every slot was read one SCK late. The microphone's first bit, its
//! sign, was lost, and bit 0 was SD after the microphone's last bit. So every
//! value came out doubled, 6 dB too loud, and one beyond half of the
//! microphone's full scale, 114 dB SPL at its nominal sensitivity, came out
//! with its sign turned: 61 of those recordings, of propellers turning fast,
//! jump from one end of the range to the other, and none ever stops at its
//! end. On an ESP32-S3 with the same driver an MS3625 and an ICS-43434 did the
//! same; with `bit_shift` off all their 24 bits were alive, and a blow at the
//! microphone stopped exactly at the end of the range. The probe finds a slot
//! read late or early by the samples ([`microphone_verdict`]), and
//! tools/analyze.py puts the recordings from before right.
//!
//! ## The thread
//!
//! The driver fills one DMA buffer of 480 frames (10 ms) after another, in a
//! ring of 8; its interrupt queues each full one, up to 7. This module's
//! thread, on core 1, the measurement's (crate::cores), reads exactly one
//! buffer at a time, so a read never leaves half a buffer behind, and with
//! each one:
//!
//! - **converts and filters** every sample ([`crate::weighting`]);
//! - **keeps the levels**: the A-weighted level of each 50 ms block, the
//!   watch's, and of the last 0.5 s, the status line's ([`level_db`]);
//! - **judges the microphone** over each whole second after its first 100 ms
//!   ([`Verdict`]);
//! - **counts lost buffers** ([`FrameClock`]);
//! - **copies the samples into a recording** when one runs ([`Microphone`]);
//!
//! and publishes a [`Status`] that the main loop reads. Nothing in that loop
//! allocates memory: the buffers, the recording's PSRAM and the thread's
//! state are all made once, in [`start`]. A bus stops only with no recording
//! of its own under way: one asked for has its buffer lent, which keeps the
//! bus wanted until the buffer is back.
//!
//! ## Lost buffers
//!
//! A buffer is lost two ways. When the thread falls 7 buffers behind, the
//! driver's queue is full and it drops the oldest, and says so through a
//! callback ([`on_queue_overflow`] counts them). And when the interrupt itself
//! is held off for more than 10 ms, as a flash write does, the DMA finishes two
//! buffers but the interrupt reports only the second: the first is gone
//! without a word. The frame clock catches both from the arrival times
//! ([`FrameClock`]): the I2S clock and the board's microsecond clock run from
//! the same crystal, so the frames delivered and the time elapsed stay in
//! step for good, and a lost buffer shows as 10 ms that never come back.
//!
//! ## A recording
//!
//! Each bus has one PSRAM buffer, allocated at boot, big enough for 30 s: a
//! whole WAV file, its 512-byte header ([`crate::wav`]) and 4,320,000 bytes of
//! samples. A recording **lends the buffer to the bus's thread**, which fills
//! it from its first frame at or after the moment asked for, then hands it
//! back, the file complete, through [`Microphone::take_recorded`]; once the
//! file is on the card, [`Microphone::give_back`] returns the buffer for the
//! next. The buffer moves between the threads, so only one of them can ever
//! touch it: Rust's ownership is the lock.

use core::ffi::c_void;
use core::ptr;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;
use std::sync::{Mutex, MutexGuard};

use esp_idf_svc::hal::i2s::{I2s, I2S0, I2S1, I2S2};
use esp_idf_svc::hal::task::thread::ThreadSpawnConfiguration;
use esp_idf_svc::sys::{self, esp, EspError};

use super::microphone_verdict::{self, Health};
use crate::channels::{self, Receiver, SyncSender, TrySendError};
use crate::cores;
use crate::lines;
use crate::pinmap::{self, Unwired};
use crate::psram::Block;
use crate::wav;
use crate::weighting::AWeighting;

// Whether the microphone is there, the verdict on a second of samples
// ([`Health`], [`Verdict`]), lives in microphone_verdict.rs, which needs no
// ESP-IDF and is tested on the desktop. `pub use` makes `Verdict` this
// module's too: `microphone::Verdict` names it for the recorder as before.
pub use super::microphone_verdict::Verdict;

// --- the numbers ---------------------------------------------------------------

/// Frames a second: one sample each, as each microphone is alone in its
/// bus's left slot.
pub const RATE_HZ: u32 = 48_000;

/// **Frames in one DMA buffer: 480, 10 ms.** Five make a 50 ms block of the
/// watch. Its 1,920 bytes are 30 of the cache's 64-byte lines, as the driver
/// requires on the P4 (it would round the count otherwise).
pub const BUFFER_FRAMES: usize = 480;

/// Bytes the DMA writes for one frame: the 32-bit slot.
const WORD_BYTES: usize = 4;

/// One DMA buffer's bytes: 1,920.
const BUFFER_BYTES: usize = BUFFER_FRAMES * WORD_BYTES;

/// A buffer's time, in µs.
pub const BUFFER_US: i64 = 10_000;

/// **DMA buffers in the ring: 8, 80 ms.** The driver queues one fewer, so
/// the thread may fall 70 ms behind before a buffer is lost. In internal RAM,
/// as the driver always puts them: 15,360 bytes a bus.
const DMA_BUFFERS: u32 = 8;

/// Buffers in a 50 ms block, the watch's unit (protocol.md, "The watch").
pub const BLOCK_BUFFERS: u32 = 5;

/// Frames in a block: 2,400.
const BLOCK_FRAMES: usize = BLOCK_BUFFERS as usize * BUFFER_FRAMES;

/// Blocks in the status line's level: 10, 0.5 s.
const LEVEL_BLOCKS: usize = 10;

/// **Block levels kept: 64, 3.2 s**, for a reader that looks less often than
/// every 50 ms ([`blocks_after`]).
pub const BLOCK_RING: usize = 64;

/// **Buffers judged together: 100, one second.** [`probe`]'s "for 1 s".
const VERDICT_BUFFERS: u32 = 100;

/// **The INMP441's start-up, with a margin**: zeros for 2¹⁸ SCK cycles,
/// 85.3 ms at 3.072 MHz, after its clock starts (its datasheet). Nothing in
/// this time counts towards a verdict.
pub const START_UP_US: i64 = 100_000;

/// **The longest recording: 30 s** (protocol.md, `record`'s 30,000 ms).
pub const LONGEST_RECORDING_FRAMES: u32 = 1_440_000;

/// **How long one read waits for a buffer: 100 ms**, ten buffers' time. A
/// read that comes back empty means the bus has stopped.
const READ_TIMEOUT_MS: u32 = 100;

/// How often a stopped bus's thread looks whether it is wanted again.
const IDLE_LOOK_MS: u64 = 10;

/// **Whether the buses should run**: the main loop's answer, given each pass
/// ([`want`]), read by every bus's thread.
static WANTED: AtomicBool = AtomicBool::new(false);

/// No buffer for this long and [`probe`] says the bus has stopped.
const STALLED_US: i64 = 200_000;

/// The MCLK and BCLK ESP-IDF should derive: 256 × 48 kHz, and 2 slots × 32
/// bits × 48 kHz. [`probe`] compares them with what the driver reports.
const EXPECTED_MCLK_HZ: u32 = 12_288_000;
const EXPECTED_BCLK_HZ: u32 = 3_072_000;

/// **The reader threads' FreeRTOS priority: 10**, above the main loop's 6
/// and the sensor threads' 5, below the DShot line's 20 and the tower's 19,
/// which share their core, core 1. A pass takes about 0.15 ms of each 10 ms.
const PRIORITY: u8 = 10;

/// Each reader thread's stack: its state (about 7 KB with the samples of a
/// buffer, filtered and not) lives on it.
const STACK_BYTES: usize = 16 * 1024;

/// **The level of the nominal sensitivity**, in dB SPL for a mean square of
/// one count²: the INMP441 gives −26 dBFS at 94 dB SPL, so a 1 kHz tone of
/// 1 Pa RMS peaks at (2²³ − 1) × 10^(−26/20) = 420,426 counts (its datasheet,
/// "Understanding sensitivity"). For x counts RMS, p = x × √2 ÷ 420,426 Pa
/// (protocol.md, "Analysis"), and the level is 20·lg(p ÷ 20 µPa) =
/// 10·lg(x²) + 20·lg(√2 ÷ (420,426 × 20 µPa)) = 10·lg(x²) − 15.484091 dB.
/// A test recomputes it.
const NOMINAL_DB: f32 = -15.484_091;

// --- one sample -----------------------------------------------------------------

/// **The 24-bit sample in one DMA word**, from its four bytes as the DMA
/// wrote them (little-endian). `as i32` reinterprets the bits as signed, and
/// `>> 8` on a signed number is an arithmetic shift: it drops the low byte and
/// copies the sign bit down, so 0xFFFF_FF00 is −1 and 0x8000_0000 is −8,388,608.
#[inline]
pub fn sample_from_word(bytes: [u8; 4]) -> i32 {
    (u32::from_le_bytes(bytes) as i32) >> 8
}

/// **A level in dB SPL from a mean square in counts²**, at the nominal
/// sensitivity, before any microphone's own offset; `None` for a mean square
/// of 0 (zeros have no level). NaN compares false with everything, so it
/// gives `None` too.
pub fn level_db(mean_square: f64) -> Option<f32> {
    match mean_square > 0.0 {
        true => Some(10.0 * (mean_square as f32).log10() + NOMINAL_DB),
        false => None,
    }
}

// --- the frame clock ----------------------------------------------------------------

/// **Time in sixths of a microsecond**: a frame lasts 1,000,000 ÷ 48,000 =
/// 20.8333 µs, which is exactly 125 sixths, so every frame's time is a whole
/// number in this unit and the sums below are exact.
const SIXTHS_PER_FRAME: i64 = 125;

/// A buffer's time in sixths: 60,000.
const SIXTHS_PER_BUFFER: i64 = SIXTHS_PER_FRAME * BUFFER_FRAMES as i64;

/// **Buffers the frame clock looks back over: 10, 100 ms.** A buffer counts
/// as lost only when every one of the last ten arrived at least half a buffer
/// later than the stream's origin allows; a read that was merely late is
/// followed by prompt ones, which a lost buffer never is.
const FRAME_CLOCK_WINDOW: usize = 10;

/// **Buffers a finished recording waits before it is handed back: the frame
/// clock's window**, so that a buffer lost in its last moments is counted in
/// its `dropped`.
const SETTLE_BUFFERS: u32 = FRAME_CLOCK_WINDOW as u32;

/// **Counts the frames a bus has lost, from the times its buffers arrive.**
///
/// For each buffer, the moment frame 0 would have begun if this buffer had
/// been read the instant its last frame ended: the read's time less the frames
/// so far × 20.83 µs. A read is never early, so that moment is never before
/// the true one; the earliest seen is the stream's origin. A read that is late
/// moves it later for that one buffer; a lost buffer moves it 10 ms later for
/// good, as its frames were never counted. So the least lateness over the
/// last ten buffers, in whole buffers, is the buffers lost, which are then
/// counted in, bringing the lateness back down.
struct FrameClock {
    /// Frames the driver delivered since the bus started.
    delivered: u64,
    /// Frames found missing.
    lost: u64,
    /// The earliest moment frame 0 can have begun, in sixths of a µs since
    /// boot; `None` before the first buffer.
    origin: Option<i64>,
    /// How much later than `origin` each of the last buffers implied, in
    /// sixths; a ring, `next` the slot to write.
    lateness: [i64; FRAME_CLOCK_WINDOW],
    next: usize,
    filled: usize,
}

impl FrameClock {
    const fn new() -> FrameClock {
        FrameClock { delivered: 0, lost: 0, origin: None, lateness: [0; FRAME_CLOCK_WINDOW], next: 0, filled: 0 }
    }

    /// **A buffer arrived at `read_us`**: the frames it now finds lost, 0
    /// almost always.
    fn on_buffer(&mut self, read_us: i64) -> u64 {
        self.delivered += BUFFER_FRAMES as u64;
        let frames = (self.delivered + self.lost) as i64;
        let implied = read_us * 6 - frames * SIXTHS_PER_FRAME;
        let origin = match self.origin {
            Some(origin) if origin <= implied => origin,
            // The first buffer, or one read sooner after its end than any
            // before it: a better origin.
            _ => implied,
        };
        self.origin = Some(origin);
        self.lateness[self.next] = implied - origin;
        self.next = (self.next + 1) % FRAME_CLOCK_WINDOW;
        self.filled = (self.filled + 1).min(FRAME_CLOCK_WINDOW);
        let mut least = i64::MAX;
        for lateness in &self.lateness[..self.filled] {
            least = least.min(*lateness);
        }
        if least < SIXTHS_PER_BUFFER / 2 {
            return 0;
        }
        // Whole buffers, rounded to the nearest.
        let buffers = (least + SIXTHS_PER_BUFFER / 2) / SIXTHS_PER_BUFFER;
        for lateness in self.lateness.iter_mut() {
            *lateness -= buffers * SIXTHS_PER_BUFFER;
        }
        let frames = buffers as u64 * BUFFER_FRAMES as u64;
        self.lost += frames;
        frames
    }

    /// The index of the next frame to arrive, counting the lost ones.
    fn next_index(&self) -> u64 {
        self.delivered + self.lost
    }

    /// When frame `index` began, in µs since boot, to within the reads'
    /// least latency; 0 before the first buffer.
    fn frame_time_us(&self, index: u64) -> i64 {
        match self.origin {
            Some(origin) => (origin + index as i64 * SIXTHS_PER_FRAME).div_euclid(6),
            None => 0,
        }
    }

    /// **Where in a buffer whose first frame is `first_index` the first frame
    /// at or after `start_us` sits**: 0 to 480, 480 for none in it.
    fn first_at_or_after(&self, first_index: u64, start_us: i64) -> usize {
        let Some(origin) = self.origin else {
            return 0;
        };
        // Sixths from the buffer's first frame to the start.
        let to_start = start_us * 6 - (origin + first_index as i64 * SIXTHS_PER_FRAME);
        if to_start <= 0 {
            return 0;
        }
        // Rounded up: the first frame that begins at or after the start.
        let frames = (to_start + SIXTHS_PER_FRAME - 1) / SIXTHS_PER_FRAME;
        (frames as usize).min(BUFFER_FRAMES)
    }
}

// --- what the main loop reads ---------------------------------------------------------

/// **One bus as its thread last saw it**, copied out by [`status`].
#[derive(Clone, Copy, Debug)]
pub struct Status {
    /// The ESP-IDF error that stopped it starting, if one did.
    pub start_error: Option<i32>,
    /// The pin, None in pinmap.rs, that stopped it starting, if one did.
    pub start_unwired: Option<Unwired>,
    /// When its clock started, in µs since boot: `None` for a bus that is
    /// not running.
    pub started_us: Option<i64>,
    /// When its latest buffer arrived.
    pub last_buffer_us: Option<i64>,
    /// Reads that came back without a buffer: each is 100 ms of a stopped bus.
    pub stalls: u32,
    /// **The A-weighted level over the last 0.5 s**, in dB SPL at the nominal
    /// sensitivity, before the microphone's own offset: the status line's.
    /// `None` before the first 0.5 s, or for zeros.
    pub level_db: Option<f32>,
    /// **50 ms blocks since the start**, numbered from 1: block n's level is
    /// `block_levels[(n − 1) % BLOCK_RING]` while it is among the last 64
    /// ([`blocks_after`] does the arithmetic).
    pub blocks: u32,
    pub block_levels: [Option<f32>; BLOCK_RING],
    /// The latest whole second's verdict, `None` before the first.
    pub verdict: Option<Verdict>,
    /// Frames found lost since the start ([`FrameClock`]), and when the last
    /// were.
    pub lost_frames: u32,
    pub last_loss_us: Option<i64>,
    /// Buffers the driver dropped from its full queue since the start: lost
    /// frames are at least 480 times this.
    pub queue_overflows: u32,
    /// The rate measured since the start, frames a second, once 2 s have passed.
    pub rate_hz: Option<f32>,
    /// The MCLK and BCLK the driver set, in Hz.
    pub mclk_hz: u32,
    pub bclk_hz: u32,
}

impl Status {
    /// A bus nobody started. A `const fn`, for the statics below.
    const fn new() -> Status {
        Status {
            start_error: None,
            start_unwired: None,
            started_us: None,
            last_buffer_us: None,
            stalls: 0,
            level_db: None,
            blocks: 0,
            block_levels: [None; BLOCK_RING],
            verdict: None,
            lost_frames: 0,
            last_loss_us: None,
            queue_overflows: 0,
            rate_hz: None,
            mclk_hz: 0,
            bclk_hz: 0,
        }
    }
}

/// **Each bus's latest [`Status`]**, by bus number. The thread writes it once
/// a buffer, the main loop copies it out: a lock held for a copy either way.
static SHARED: [Mutex<Status>; 3] = [Mutex::new(Status::new()), Mutex::new(Status::new()), Mutex::new(Status::new())];

/// **Buffers each bus's driver dropped from its full queue**, counted in its
/// interrupt by [`on_queue_overflow`]: an atomic, which an interrupt may add to
/// where it could not take a lock.
static QUEUE_OVERFLOWS: [AtomicU32; 3] = [AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0)];

/// A bus's shared status, locked. **A poisoned lock is taken anyway**, as in
/// `readings`: the data is plain numbers, and a panic restarts the board.
fn shared(mutex: &'static Mutex<Status>) -> MutexGuard<'static, Status> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// Put a thread's status where the main loop finds it.
fn publish(bus: usize, status: &Status) {
    if let Some(mutex) = SHARED.get(bus) {
        *shared(mutex) = *status;
    }
}

/// **A bus's latest status**, copied; a bus that does not exist reads as
/// one never started.
pub fn status(bus: u8) -> Status {
    match SHARED.get(bus as usize) {
        Some(mutex) => *shared(mutex),
        None => Status::new(),
    }
}

/// **The 50 ms block levels after block `seen`**, oldest first, for the
/// watch: `each(block, level)` for every block numbered above `seen` still
/// kept, and the number of the newest, to pass as `seen` next time. A level
/// is `None` for a block of zeros.
#[allow(dead_code)]
pub fn blocks_after(bus: u8, seen: u32, mut each: impl FnMut(u32, Option<f32>)) -> u32 {
    let status = status(bus);
    // The oldest still in the ring: the newest less 63, and never before 0.
    let oldest = status.blocks.saturating_sub(BLOCK_RING as u32);
    let mut block = seen.max(oldest);
    while block < status.blocks {
        each(block + 1, status.block_levels[block as usize % BLOCK_RING]);
        block += 1;
    }
    status.blocks
}

/// **Blocks a `listen` takes: 40 of 50 ms, 2 s**, the newest. Their energy
/// mean is the level over the 2 s, as the blocks are equally long, and the
/// level the silences measure over theirs (protocol.md, "Commands", `listen`).
pub const LISTEN_BLOCKS: u32 = 40;

/// **A bus's first blocks, never listened to: 3, 150 ms**, the INMP441's 85 ms
/// of zeros after its clock starts and the A-weighting filter's settling. A
/// bus started for a listen has 40 blocks past them after 2.15 s.
pub const START_BLOCKS: u32 = 3;

/// **The newest `count` block levels**, oldest first, in dB as the crate's
/// energy mean takes them: blocks `blocks - count` to `blocks - 1` counted
/// from 0, each at its slot in the ring. `None` for a count of 0 or more than
/// the ring keeps, for a bus fewer than [`START_BLOCKS`] + `count` blocks past
/// its start (a stopped bus has none), and for a block of zeros among them,
/// whose level is `None`.
pub fn newest_block_levels(status: &Status, count: u32) -> Option<Vec<f64>> {
    if count == 0 || count as usize > BLOCK_RING {
        return None;
    }
    if status.blocks < START_BLOCKS + count {
        return None;
    }
    // `with_capacity` reserves room for every level at once: the loop below
    // never grows the vector.
    let mut levels = Vec::with_capacity(count as usize);
    let mut block = status.blocks - count;
    while block < status.blocks {
        match status.block_levels[block as usize % BLOCK_RING] {
            // `f64::from` widens the `f32` exactly, for the mean's sums.
            Some(level) => levels.push(f64::from(level)),
            // A block of zeros: the microphone did not hear the whole 2 s.
            None => return None,
        }
        block += 1;
    }
    Some(levels)
}

// --- the self-test ----------------------------------------------------------------------

/// **The self-test**: `None` while samples arrive and vary, a sentence saying
/// what is wrong otherwise.
pub fn probe(bus: u8) -> Option<String> {
    probe_text(&status(bus), now_us())
}

/// The self-test from a status at `now_us`: [`probe`] without the clock, so
/// that the tests can give it any moment.
pub fn probe_text(status: &Status, now_us: i64) -> Option<String> {
    if let Some(code) = status.start_error {
        return Some(format!("did not start: {}", error_name(code)));
    }
    if let Some(unwired) = status.start_unwired {
        return Some(format!("did not start: {unwired}"));
    }
    let Some(started_us) = status.started_us else {
        return Some("not running: the buses run while an experiment, a record, a probe or a listen needs them".to_string());
    };
    match status.last_buffer_us {
        None if now_us - started_us > STALLED_US => {
            return Some(format!("no samples in the {} ms since its start: its I2S channel or its DMA", (now_us - started_us) / 1000));
        }
        None => return Some("just started: no samples yet".to_string()),
        Some(last) if now_us - last > STALLED_US => {
            return Some(format!(
                "no samples for {} ms, {} reads empty since its start: its I2S channel has stopped",
                (now_us - last) / 1000,
                status.stalls
            ));
        }
        Some(_) => {}
    }
    if status.mclk_hz != EXPECTED_MCLK_HZ || status.bclk_hz != EXPECTED_BCLK_HZ {
        return Some(format!(
            "the driver set MCLK {} Hz and BCLK {} Hz, not {EXPECTED_MCLK_HZ} and {EXPECTED_BCLK_HZ}: its clock settings",
            status.mclk_hz, status.bclk_hz
        ));
    }
    // Losses before the rate: the rate counts the frames that arrived, so a
    // few lost buffers lower it a little. A clock far off shows here too, as
    // losses again and again, and the rate in the sentence says which.
    if let Some(last_loss) = status.last_loss_us {
        if now_us - last_loss < 10_000_000 {
            let arriving = match status.rate_hz {
                Some(rate) => format!("{rate:.0}"),
                None => "-".to_string(),
            };
            return Some(format!(
                "{} frames lost since its start, the last {} s ago, {} buffers of them dropped by the driver, \
                 {arriving} frames a second arriving: its reader held off, or its clock",
                status.lost_frames,
                (now_us - last_loss) / 1_000_000,
                status.queue_overflows
            ));
        }
    }
    if let Some(rate) = status.rate_hz {
        // 1 %: a wrong divider is off by far more (44.1 kHz is 8 %), and a
        // lost buffer now and then by far less.
        if (rate - RATE_HZ as f32).abs() > RATE_HZ as f32 / 100.0 {
            return Some(format!("{rate:.1} frames a second, not {RATE_HZ}: its clock"));
        }
    }
    // The samples themselves last: their sentences are microphone_verdict.rs's.
    microphone_verdict::problem(status.verdict)
}

/// An ESP-IDF error code as its name.
fn error_name(code: i32) -> String {
    match EspError::from(code) {
        Some(error) => error.to_string(),
        None => code.to_string(),
    }
}

// --- the recording's memory ---------------------------------------------------------------

/// **The most frames of a microphone file a buffer can hold**, header and
/// all: the file is the 512-byte header, then three bytes a frame.
fn capacity_frames(buffer: &Block) -> u32 {
    let length = buffer.bytes().len();
    let frames = (length.saturating_sub(wav::HEADER_BYTES) / wav::AUDIO_SAMPLE_BYTES).min(u32::MAX as usize) as u32;
    // An odd count needs a pad byte after its samples: one frame fewer
    // when that byte would not fit.
    match wav::file_bytes(frames) > length {
        true => frames - 1,
        false => frames,
    }
}

/// **A recording asked of a bus's thread**: the buffer to fill, from the
/// first frame at or after `start_us`, `frames` long.
pub struct Request {
    buffer: Block,
    start_us: i64,
    frames: u32,
}

/// **A finished recording**, its WAV file complete in its buffer.
pub struct Recorded {
    /// The bus it came from.
    pub bus: u8,
    /// The moment it was asked to start at, to match it with its request.
    pub requested_us: i64,
    /// When its first frame began, in µs since boot.
    pub first_frame_us: i64,
    /// When it ended: the first frame's time and its frames' time, the lost
    /// ones included.
    pub end_us: i64,
    /// Frames in the file.
    pub frames: u32,
    /// **Frames lost inside it** ([`FrameClock`]): 0 expected. A lost buffer
    /// leaves a 10 ms gap the file does not show.
    pub dropped_frames: u32,
    /// Its A-weighted level, dB SPL at the nominal sensitivity, `None` for
    /// zeros: protocol.md's Sound row, before the swap test's offset. An
    /// experiment's window takes it into points.csv (recorder.rs); `record`
    /// does not print it.
    pub level_db: Option<f32>,
    /// What its samples say about the microphone: `Zeros` is protocol.md's
    /// `microphone_silent`.
    pub verdict: Verdict,
    buffer: Block,
}

impl Recorded {
    /// **The whole WAV file**: the 512-byte header, then the samples, to
    /// write to the card as it is.
    pub fn wav(&self) -> &[u8] {
        &self.buffer.bytes()[..wav::file_bytes(self.frames)]
    }

    /// Only the samples: three bytes each, low first ([`wav::unpack`]).
    #[allow(dead_code)]
    pub fn samples(&self) -> &[u8] {
        let end = wav::HEADER_BYTES + self.frames as usize * wav::AUDIO_SAMPLE_BYTES;
        &self.buffer.bytes()[wav::HEADER_BYTES..end]
    }
}

/// A recording under way, in its bus's thread.
struct Recording {
    buffer: Block,
    start_us: i64,
    frames: u32,
    /// Frames written so far.
    written: u32,
    /// When the first frame began, and the frame clock's lost count then.
    first_frame_us: i64,
    lost_at_start: u64,
    /// The A-weighted squares of its samples, summed.
    square_sum: f64,
    health: Health,
    /// Buffers since its last frame: it waits [`SETTLE_BUFFERS`].
    after_end: u32,
}

// --- the stream: what the thread does with each buffer -----------------------------------------

/// **Everything a bus's thread keeps between buffers**, without the
/// hardware, so that the tests can feed it buffers of their own.
pub struct Stream {
    bus: u8,
    filter: AWeighting,
    clock: FrameClock,
    /// The buffer's samples, and their A-weighted values: kept here, not on
    /// the stack, and reused.
    samples: [i32; BUFFER_FRAMES],
    weighted: [f32; BUFFER_FRAMES],
    /// The 50 ms block being summed: its squares, and its buffers so far.
    block_sum: f64,
    block_buffers: u32,
    /// The last ten blocks' sums, for the 0.5 s level: a ring.
    level_sums: [f64; LEVEL_BLOCKS],
    level_next: usize,
    level_filled: usize,
    /// The second being judged, and its buffers so far.
    window: Health,
    window_buffers: u32,
    /// The first buffer's time and the frames delivered then, for the rate.
    first_read: Option<(i64, u64)>,
    recording: Option<Recording>,
    finished: Option<Recorded>,
    status: Status,
}

impl Stream {
    /// A stream for bus `bus`, nothing read yet.
    pub fn new(bus: u8) -> Stream {
        Stream {
            bus,
            filter: AWeighting::new(),
            clock: FrameClock::new(),
            samples: [0; BUFFER_FRAMES],
            weighted: [0.0; BUFFER_FRAMES],
            block_sum: 0.0,
            block_buffers: 0,
            level_sums: [0.0; LEVEL_BLOCKS],
            level_next: 0,
            level_filled: 0,
            window: Health::new(),
            window_buffers: 0,
            first_read: None,
            recording: None,
            finished: None,
            status: Status::new(),
        }
    }

    /// The status to publish.
    pub fn status(&self) -> &Status {
        &self.status
    }

    /// The clocks the driver set, from its channel's information.
    fn set_clocks(&mut self, mclk_hz: u32, bclk_hz: u32) {
        self.status.mclk_hz = mclk_hz;
        self.status.bclk_hz = bclk_hz;
    }

    /// The bus's clock started at `now_us`.
    pub fn started(&mut self, now_us: i64) {
        self.status.started_us = Some(now_us);
    }

    /// A read came back without a buffer.
    fn stalled(&mut self) {
        self.status.stalls = self.status.stalls.wrapping_add(1);
    }

    /// Whether a new recording may begin: none under way, none waiting to
    /// be handed back.
    fn ready_to_record(&self) -> bool {
        self.recording.is_none() && self.finished.is_none()
    }

    /// **Begin a recording**, from the first frame at or after its start.
    pub fn begin_recording(&mut self, request: Request) {
        let Request { buffer, start_us, frames } = request;
        // Never inside the microphone's start-up: its zeros are no sound. A
        // window asked of a bus that has only just started begins after it.
        let start_us = match self.status.started_us {
            Some(started_us) => start_us.max(started_us + START_UP_US + BUFFER_US),
            None => start_us,
        };
        // The handle checked the length; this keeps the copy below inside
        // the buffer whatever it was sent.
        let frames = frames.min(capacity_frames(&buffer));
        self.recording = Some(Recording {
            buffer,
            start_us,
            frames,
            written: 0,
            first_frame_us: 0,
            lost_at_start: 0,
            square_sum: 0.0,
            health: Health::new(),
            after_end: 0,
        });
    }

    /// A finished recording, once, when there is one.
    pub fn take_finished(&mut self) -> Option<Recorded> {
        self.finished.take()
    }

    /// **One DMA buffer, read at `read_us`**; `queue_overflows` is the
    /// driver's count of dropped buffers so far.
    pub fn on_buffer(&mut self, bytes: &[u8; BUFFER_BYTES], read_us: i64, queue_overflows: u32) {
        // Where its frames sit: the clock first, so that a loss it finds now
        // is already counted in this buffer's place.
        let newly_lost = self.clock.on_buffer(read_us);
        let first_index = self.clock.next_index() - BUFFER_FRAMES as u64;
        if newly_lost > 0 {
            self.status.lost_frames = self.status.lost_frames.saturating_add(newly_lost as u32);
            self.status.last_loss_us = Some(read_us);
        }
        self.status.queue_overflows = queue_overflows;
        self.status.last_buffer_us = Some(read_us);
        self.measure_rate(read_us);

        // The samples and their A-weighted values. `chunks_exact(4)` walks
        // the bytes four at a time; `zip` pairs each word with its slot.
        let words = bytes.chunks_exact(WORD_BYTES);
        let slots = self.samples.iter_mut().zip(self.weighted.iter_mut());
        let mut square_sum = 0.0f32;
        for (word, (sample, weighted)) in words.zip(slots) {
            *sample = sample_from_word([word[0], word[1], word[2], word[3]]);
            *weighted = self.filter.filter(*sample as f32);
            // In f32 within a buffer, in f64 across them: within 0.0001 dB of
            // an all-f64 sum, and f64 is slow on this chip (no hardware for it).
            square_sum += *weighted * *weighted;
        }

        self.add_to_block(square_sum);
        self.judge(read_us);
        self.record(bytes, first_index);
    }

    /// The rate since the first buffer, from the frames delivered (the lost
    /// ones are reckoned at 48 kHz, so they would only agree with it).
    fn measure_rate(&mut self, read_us: i64) {
        let Some((first_us, first_delivered)) = self.first_read else {
            self.first_read = Some((read_us, self.clock.delivered));
            return;
        };
        let elapsed_us = read_us - first_us;
        if elapsed_us < 2_000_000 {
            return;
        }
        let frames = (self.clock.delivered - first_delivered) as f64;
        self.status.rate_hz = Some((frames * 1e6 / elapsed_us as f64) as f32);
    }

    /// Add a buffer's squares to the 50 ms block, and close the block when
    /// it is whole: its level, then the 0.5 s level.
    fn add_to_block(&mut self, square_sum: f32) {
        self.block_sum += square_sum as f64;
        self.block_buffers += 1;
        if self.block_buffers < BLOCK_BUFFERS {
            return;
        }
        let slot = self.status.blocks as usize % BLOCK_RING;
        self.status.block_levels[slot] = level_db(self.block_sum / BLOCK_FRAMES as f64);
        self.status.blocks = self.status.blocks.wrapping_add(1);
        self.level_sums[self.level_next] = self.block_sum;
        self.level_next = (self.level_next + 1) % LEVEL_BLOCKS;
        self.level_filled = (self.level_filled + 1).min(LEVEL_BLOCKS);
        if self.level_filled == LEVEL_BLOCKS {
            let total: f64 = self.level_sums.iter().sum();
            self.status.level_db = level_db(total / (LEVEL_BLOCKS * BLOCK_FRAMES) as f64);
        }
        self.block_sum = 0.0;
        self.block_buffers = 0;
    }

    /// Add a buffer to the second being judged, once all its frames are past
    /// the microphone's start-up, and give the verdict once it is whole.
    fn judge(&mut self, read_us: i64) {
        let Some(started_us) = self.status.started_us else {
            return;
        };
        // The buffer's frames began about 10 ms before it was read.
        if read_us - BUFFER_US < started_us + START_UP_US {
            return;
        }
        for &sample in self.samples.iter() {
            self.window.add(sample);
        }
        self.window_buffers += 1;
        if self.window_buffers < VERDICT_BUFFERS {
            return;
        }
        self.status.verdict = Some(self.window.verdict());
        self.window = Health::new();
        self.window_buffers = 0;
    }

    /// **Copy this buffer's part of a recording**, and finish the recording
    /// once whole and settled.
    fn record(&mut self, bytes: &[u8; BUFFER_BYTES], first_index: u64) {
        // `as_mut()` borrows the recording inside the `Option`; the other
        // fields of `self` used below are borrowed apart from it, which Rust
        // allows within one function.
        let Some(recording) = self.recording.as_mut() else {
            return;
        };
        if recording.written == recording.frames {
            recording.after_end += 1;
        } else {
            // Where in this buffer to begin: at its first frame once the
            // recording runs, else at the first frame at or after its start.
            let from = match recording.written {
                0 => self.clock.first_at_or_after(first_index, recording.start_us),
                _ => 0,
            };
            let remaining = (recording.frames - recording.written) as usize;
            let count = (BUFFER_FRAMES - from).min(remaining);
            if count > 0 {
                if recording.written == 0 {
                    recording.first_frame_us = self.clock.frame_time_us(first_index + from as u64);
                    recording.lost_at_start = self.clock.lost;
                }
                let at = wav::HEADER_BYTES + recording.written as usize * wav::AUDIO_SAMPLE_BYTES;
                let target = &mut recording.buffer.bytes_mut()[at..at + count * wav::AUDIO_SAMPLE_BYTES];
                let source = &bytes[from * WORD_BYTES..(from + count) * WORD_BYTES];
                // Each sample's three file bytes are its word's bytes 1 to 3.
                for (packed, word) in target.chunks_exact_mut(wav::AUDIO_SAMPLE_BYTES).zip(source.chunks_exact(WORD_BYTES)) {
                    packed.copy_from_slice(&word[1..4]);
                }
                let mut square_sum = 0.0f32;
                for index in from..from + count {
                    square_sum += self.weighted[index] * self.weighted[index];
                    recording.health.add(self.samples[index]);
                }
                recording.square_sum += square_sum as f64;
                recording.written += count as u32;
            }
        }
        let done = recording.written == recording.frames && recording.after_end >= SETTLE_BUFFERS;
        if !done {
            return;
        }
        // `take()` moves the recording out of the `Option`, leaving `None`.
        if let Some(recording) = self.recording.take() {
            self.finished = Some(self.finish(recording));
        }
    }

    /// **A whole recording, as its WAV file**: the header written in front,
    /// the pad byte after an odd count of data bytes zeroed, the numbers
    /// worked out.
    fn finish(&self, recording: Recording) -> Recorded {
        let Recording { mut buffer, start_us, frames, first_frame_us, lost_at_start, square_sum, health, .. } = recording;
        let dropped = self.clock.lost - lost_at_start;
        let bytes = buffer.bytes_mut();
        bytes[..wav::HEADER_BYTES].copy_from_slice(&wav::audio_header(frames));
        let data_end = wav::HEADER_BYTES + frames as usize * wav::AUDIO_SAMPLE_BYTES;
        if wav::file_bytes(frames) > data_end {
            bytes[data_end] = 0;
        }
        // The frames' time, lost ones included, in sixths, then in µs.
        let length_us = ((frames as u64 + dropped) as i64 * SIXTHS_PER_FRAME).div_euclid(6);
        let level_db = match frames {
            0 => None,
            frames => level_db(square_sum / frames as f64),
        };
        Recorded {
            bus: self.bus,
            requested_us: start_us,
            first_frame_us,
            end_us: first_frame_us + length_us,
            frames,
            dropped_frames: dropped.min(u32::MAX as u64) as u32,
            level_db,
            verdict: health.verdict(),
            buffer,
        }
    }
}

// --- the hardware ---------------------------------------------------------------------------

/// Microseconds since boot: the same clock as `lines::now_us`.
fn now_us() -> i64 {
    // SAFETY: a plain ESP-IDF call returning a counter, valid from early boot.
    unsafe { sys::esp_timer_get_time() }
}

/// **The driver's queue-overflow callback**, run in its interrupt when the
/// queue of full buffers is full and it drops the oldest. Only an atomic
/// count: nothing here may wait.
///
/// It may live in flash: `CONFIG_I2S_ISR_IRAM_SAFE` is off, so this
/// interrupt waits out any flash write. `context` is the bus number, passed
/// at registration as a pointer-sized number and never dereferenced.
unsafe extern "C" fn on_queue_overflow(
    _channel: sys::i2s_chan_handle_t,
    _event: *mut sys::i2s_event_data_t,
    context: *mut c_void,
) -> bool {
    if let Some(count) = QUEUE_OVERFLOWS.get(context as usize) {
        count.fetch_add(1, Ordering::Relaxed);
    }
    // No task was woken here.
    false
}

/// **The channel**: the controller as master, receiving; 8 DMA buffers of
/// 480 frames. The rest zeroed: no automatic clearing (it is for sending),
/// no power-down, the interrupt at the driver's usual low level.
fn channel_config(port: sys::i2s_port_t) -> sys::i2s_chan_config_t {
    sys::i2s_chan_config_t {
        id: port,
        role: sys::i2s_role_t_I2S_ROLE_MASTER,
        dma_desc_num: DMA_BUFFERS,
        dma_frame_num: BUFFER_FRAMES as u32,
        ..Default::default()
    }
}

/// **Standard mode for one INMP441** ([the module's notes](self)).
fn standard_config(bit_clock: i32, word_select: i32, data: i32) -> sys::i2s_std_config_t {
    sys::i2s_std_config_t {
        clk_cfg: sys::i2s_std_clk_config_t {
            sample_rate_hz: RATE_HZ,
            // The 40 MHz crystal: the P4 below revision 3 has no other
            // source the driver accepts, and it divides 48 kHz exactly.
            clk_src: sys::soc_periph_i2s_clk_src_t_I2S_CLK_SRC_XTAL,
            ext_clk_freq_hz: 0,
            // MCLK = 256 × 48 kHz = 12.288 MHz, BCLK = MCLK ÷ 4.
            mclk_multiple: sys::i2s_mclk_multiple_t_I2S_MCLK_MULTIPLE_256,
            // Only a slave's; a master works it out. ESP-IDF's default.
            bclk_div: 8,
        },
        slot_cfg: sys::i2s_std_slot_config_t {
            // 32 bits of data in 32-bit slots: 64 SCK a frame, as the
            // INMP441 requires. Never 24 here: that is 48 SCK a frame.
            data_bit_width: sys::i2s_data_bit_width_t_I2S_DATA_BIT_WIDTH_32BIT,
            slot_bit_width: sys::i2s_slot_bit_width_t_I2S_SLOT_BIT_WIDTH_32BIT,
            // One slot read, the left: ESP-IDF's own default sets both on
            // the P4, so it is said explicitly.
            slot_mode: sys::i2s_slot_mode_t_I2S_SLOT_MODE_MONO,
            slot_mask: sys::i2s_std_slot_mask_t_I2S_STD_SLOT_LEFT,
            // WS low for 32 SCK, then high for 32: low is the left slot.
            ws_width: 32,
            ws_pol: false,
            // Off, although the INMP441 is a Philips part: with it on, each
            // slot is read one SCK late and the sign is lost ("One sample").
            bit_shift: false,
            // No effect with data and slot both 32 bits; ESP-IDF's default.
            left_align: true,
            big_endian: false,
            bit_order_lsb: false,
        },
        gpio_cfg: sys::i2s_std_gpio_config_t {
            // No MCLK pin: the INMP441 has none.
            mclk: sys::gpio_num_t_GPIO_NUM_NC,
            bclk: bit_clock,
            ws: word_select,
            dout: sys::gpio_num_t_GPIO_NUM_NC,
            din: data,
            invert_flags: Default::default(),
        },
    }
}

/// Note a failure to start in the bus's status, for [`probe`], and pass the
/// error on.
fn failed(bus: usize, error: EspError) -> EspError {
    let mut status = status(bus as u8);
    status.start_error = Some(error.code());
    publish(bus, &status);
    error
}

/// **The buses wanted, or not**: the main loop's word each pass. A stopped
/// bus starts within [`IDLE_LOOK_MS`]; a running one stops once its own
/// recording, if one runs, is handed back.
pub fn want(wanted: bool) {
    WANTED.store(wanted, Ordering::Relaxed);
}

/// **Each bus's pins, by the bus's number**: its bit clock, its word select
/// and its data line, each with its constant's name in pinmap.rs, for the
/// warning that names one that is None. A bus cannot run without any of the
/// three.
const BUS_PINS: [[(Option<u8>, &str); 3]; 3] = [
    [
        (pinmap::MICROPHONE_BUS_0_BIT_CLOCK, "MICROPHONE_BUS_0_BIT_CLOCK"),
        (pinmap::MICROPHONE_BUS_0_WORD_SELECT, "MICROPHONE_BUS_0_WORD_SELECT"),
        (pinmap::MICROPHONE_BUS_0_DATA, "MICROPHONE_BUS_0_DATA"),
    ],
    [
        (pinmap::MICROPHONE_BUS_1_BIT_CLOCK, "MICROPHONE_BUS_1_BIT_CLOCK"),
        (pinmap::MICROPHONE_BUS_1_WORD_SELECT, "MICROPHONE_BUS_1_WORD_SELECT"),
        (pinmap::MICROPHONE_BUS_1_DATA, "MICROPHONE_BUS_1_DATA"),
    ],
    [
        (pinmap::MICROPHONE_BUS_2_BIT_CLOCK, "MICROPHONE_BUS_2_BIT_CLOCK"),
        (pinmap::MICROPHONE_BUS_2_WORD_SELECT, "MICROPHONE_BUS_2_WORD_SELECT"),
        (pinmap::MICROPHONE_BUS_2_DATA, "MICROPHONE_BUS_2_DATA"),
    ],
];

/// **Start the three buses** (doc/pinmap.md, "The microphones"), each with
/// its clock off until it is wanted ([`want`]), a microphone plugged in or
/// not: an empty socket reads zeros, which `probe` reports. Bus 2, the
/// bottom's socket, first, then 0 and 1. Each channel is made on the calling
/// task, the main task, on core 1, so that its interrupt is core 1's, where
/// its reader runs.
///
/// The microphones by bus, `None` for one that did not start, with the
/// `microphone` warning that says why.
pub fn start_all(bus_0: I2S0<'static>, bus_1: I2S1<'static>, bus_2: I2S2<'static>) -> [Option<Microphone>; 3] {
    let mut microphones: [Option<Microphone>; 3] = [None, None, None];
    let started = [(2, start(bus_2)), (0, start(bus_0)), (1, start(bus_1))];
    for (bus, result) in started {
        match result {
            Ok(started) => microphones[bus] = Some(started),
            Err(error) => lines::warning("microphone", &format!("I2S bus {bus} did not start: {error}")),
        }
    }
    microphones
}

/// **Start one bus**: its controller set up and its thread waiting to be
/// wanted ([`want`]), the clock off until then; why not, in words.
///
/// The controller is the HAL's value for it, taken by value as proof that
/// nothing else owns it; its number is the bus's, and picks the bus's pins
/// from [`BUS_PINS`]. ESP-IDF's I2S driver is called directly (esp-idf-hal's
/// would hide the queue-overflow callback), with the pins' numbers.
fn start<I2S: I2s>(controller: I2S) -> Result<Microphone, String> {
    // `I2S::port()` is the trait's function for this controller's type: 0,
    // 1 or 2. Its value kept, the HAL value is let go.
    let port = I2S::port();
    let bus = port as usize;
    drop(controller);
    // The bus's three pins, a guard clause each: without any one of them the
    // bus is not set up, and its probe says which.
    let mut numbers = [0i32; 3];
    let mut place = 0;
    for (pin, name) in BUS_PINS[bus] {
        match pinmap::required(pin, name) {
            Ok(number) => numbers[place] = i32::from(number),
            Err(unwired) => {
                let mut status = status(bus as u8);
                status.start_unwired = Some(unwired);
                publish(bus, &status);
                return Err(unwired.to_string());
            }
        }
        place += 1;
    }
    match start_on_pins(port, numbers[0], numbers[1], numbers[2]) {
        Ok(microphone) => Ok(microphone),
        Err(error) => Err(error.to_string()),
    }
}

/// **One bus set up on its pins' numbers**, for [`start`].
///
/// The PSRAM buffer is allocated here; without PSRAM the bus still runs,
/// levels and all, and only [`Microphone::record`] refuses.
fn start_on_pins(port: sys::i2s_port_t, bit_clock_gpio: i32, word_select_gpio: i32, data_gpio: i32) -> Result<Microphone, EspError> {
    let bus = port as usize;

    // The first lock of a std Mutex on ESP-IDF allocates its pthread mutex:
    // taken once here, so that the thread's loop never allocates.
    if let Some(mutex) = SHARED.get(bus) {
        drop(shared(mutex));
    }

    let mut channel: sys::i2s_chan_handle_t = ptr::null_mut();
    let channel_settings = channel_config(port);
    // SAFETY: the configuration lives through the call; no transmit channel
    // is asked for (null), the receive channel's handle is written to ours.
    unsafe { esp!(sys::i2s_new_channel(&channel_settings, ptr::null_mut(), &mut channel)) }.map_err(|error| failed(bus, error))?;

    let standard = standard_config(bit_clock_gpio, word_select_gpio, data_gpio);
    // SAFETY: the channel was just made; the configuration lives through the call.
    let mut result = unsafe { esp!(sys::i2s_channel_init_std_mode(channel, &standard)) };
    if result.is_ok() {
        let callbacks = sys::i2s_event_callbacks_t {
            on_recv: None,
            on_recv_q_ovf: Some(on_queue_overflow),
            on_sent: None,
            on_send_q_ovf: None,
        };
        // SAFETY: registered before the channel is enabled, as the driver
        // requires (it copies the structure); the context is the bus number,
        // a number dressed as a pointer, never dereferenced.
        result = unsafe { esp!(sys::i2s_channel_register_event_callback(channel, &callbacks, bus as *mut c_void)) };
    }
    if let Err(error) = result {
        // SAFETY: our channel, not enabled: deleting it frees the controller.
        unsafe {
            sys::i2s_del_channel(channel);
        }
        return Err(failed(bus, error));
    }

    // The pull-down on SD, after the driver set the pad up as an input
    // (it sets no pull of its own).
    // SAFETY: two pad register bits of the pin the I2S driver now owns.
    unsafe {
        sys::gpio_pullup_dis(data_gpio);
        sys::gpio_pulldown_en(data_gpio);
    }

    // The clocks the driver chose, for the probe.
    let mut information = sys::i2s_chan_info_t::default();
    // SAFETY: our channel, and a structure for the driver to fill.
    let (mclk_hz, bclk_hz) = match unsafe { esp!(sys::i2s_channel_get_info(channel, &mut information)) } {
        Ok(()) => (information.mclk_hz, information.bclk_hz),
        Err(_) => (0, 0),
    };

    let buffer = Block::allocate(wav::file_bytes(LONGEST_RECORDING_FRAMES));
    let capacity_frames = match &buffer {
        Some(buffer) => capacity_frames(buffer),
        None => 0,
    };

    // Two channels of one message each, made now so that sending on them
    // never allocates: requests to the thread, recordings back.
    let (requests, requested) = channels::sync_channel(1);
    let (finished, recorded) = channels::sync_channel(1);
    let reader = Reader { bus, channel, mclk_hz, bclk_hz, requested, finished };

    let name = match bus {
        0 => c"microphone0",
        1 => c"microphone1",
        _ => c"microphone2",
    };
    // On core 1, the measurement's (crate::cores), under the DShot line's
    // and the tower's threads, which outrank it, and above the main loop's.
    // The channel's interrupt is core 1's too: ESP-IDF allocated it above,
    // in `i2s_channel_init_std_mode`, on the core of the task that set the
    // channel up, the main task, which runs on core 1 (sdkconfig.defaults).
    let configuration = ThreadSpawnConfiguration {
        name: Some(name),
        stack_size: STACK_BYTES,
        priority: PRIORITY,
        pin_to_core: Some(cores::MEASUREMENT),
        ..Default::default()
    };
    configuration.set().map_err(|error| failed(bus, error))?;
    let spawned = std::thread::Builder::new().stack_size(STACK_BYTES).spawn(move || reader.run());
    // Back to the defaults for any thread spawned after this one.
    let restored = ThreadSpawnConfiguration::default().set();
    if spawned.is_err() {
        return Err(failed(bus, EspError::from_infallible::<{ sys::ESP_ERR_NO_MEM }>()));
    }
    restored?;

    Ok(Microphone { bus: bus as u8, requests, recorded, buffer, capacity_frames })
}

/// **What a bus's thread owns**: the channel, and its ends of the two
/// message channels.
struct Reader {
    bus: usize,
    channel: sys::i2s_chan_handle_t,
    mclk_hz: u32,
    bclk_hz: u32,
    requested: Receiver<Request>,
    finished: SyncSender<Recorded>,
}

// SAFETY: the channel handle is used by the reader's thread alone once the
// value has moved there; ESP-IDF's driver allows any one task to read.
unsafe impl Send for Reader {}

impl Reader {
    /// **The bus's thread**: asleep while the bus is not wanted; wanted, the
    /// clock enabled and buffer after buffer read, until it is not wanted and
    /// no recording of its own is under way. Returns only if the clock will
    /// not start.
    fn run(self) {
        let mut bytes = [0u8; BUFFER_BYTES];
        loop {
            while !WANTED.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(IDLE_LOOK_MS));
            }
            if let Err(error) = self.listen(&mut bytes) {
                failed(self.bus, error);
                return;
            }
        }
    }

    /// **One run of the bus**, from its clock's start to its stop: a fresh
    /// stream, so that the filter, the levels and the verdict begin again.
    fn listen(&self, bytes: &mut [u8; BUFFER_BYTES]) -> Result<(), EspError> {
        let mut stream = Stream::new(self.bus as u8);
        stream.set_clocks(self.mclk_hz, self.bclk_hz);
        if let Some(count) = QUEUE_OVERFLOWS.get(self.bus) {
            count.store(0, Ordering::Relaxed);
        }
        // SAFETY: the channel is set up and not enabled; only this thread
        // uses it. Enabling it empties the driver's queue of what an earlier
        // run left.
        unsafe { esp!(sys::i2s_channel_enable(self.channel)) }?;
        stream.started(now_us());
        publish(self.bus, stream.status());

        // A recording under way, or finished and not yet handed back, keeps
        // the bus going: `ready_to_record` is false then.
        while WANTED.load(Ordering::Relaxed) || !stream.ready_to_record() {
            let mut got: usize = 0;
            // SAFETY: `bytes` is ours and BUFFER_BYTES long, the channel
            // enabled; the driver copies one whole buffer, or nothing.
            let result = unsafe {
                sys::i2s_channel_read(self.channel, bytes.as_mut_ptr() as *mut c_void, BUFFER_BYTES, &mut got, READ_TIMEOUT_MS)
            };
            let read_us = now_us();
            if result != sys::ESP_OK || got != BUFFER_BYTES {
                // No whole buffer in 100 ms: the bus has stopped. Said once a
                // timeout, through the status; the probe reads it.
                stream.stalled();
                publish(self.bus, stream.status());
                continue;
            }
            // A recording asked for begins with this buffer. `try_recv` never
            // waits, and with nothing sent it returns an error, ignored.
            if stream.ready_to_record() {
                if let Ok(request) = self.requested.try_recv() {
                    stream.begin_recording(request);
                }
            }
            let overflows = match QUEUE_OVERFLOWS.get(self.bus) {
                Some(count) => count.load(Ordering::Relaxed),
                None => 0,
            };
            stream.on_buffer(bytes, read_us, overflows);
            publish(self.bus, stream.status());
            if let Some(done) = stream.take_finished() {
                // Never full: one recording at a time, in a channel of one.
                // With the handle gone, nobody wants it, and it is dropped.
                let _ = self.finished.try_send(done);
            }
        }

        // SAFETY: our channel, enabled above; disabling it stops its clock
        // and its DMA, and keeps its settings for the next start.
        unsafe { esp!(sys::i2s_channel_disable(self.channel)) }?;
        // A stopped bus: no start, no levels, no verdict; the clocks kept for
        // the probe.
        let mut stopped = Status::new();
        stopped.mclk_hz = self.mclk_hz;
        stopped.bclk_hz = self.bclk_hz;
        publish(self.bus, &stopped);
        Ok(())
    }
}

// --- the handle the main loop keeps ------------------------------------------------------------

/// **Why a recording was refused.**
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Refusal {
    /// This bus's last recording has not been given back yet.
    Busy,
    /// No PSRAM buffer: `CONFIG_SPIRAM` off, or the allocation failed.
    NoMemory,
    /// No frames, or more than the buffer holds.
    BadLength,
    /// The bus's thread has gone.
    NotRunning,
}

/// **One bus, as the main loop holds it**: the way to ask for a recording
/// and to get it back. The levels and the health are in [`status`].
pub struct Microphone {
    bus: u8,
    requests: SyncSender<Request>,
    recorded: Receiver<Recorded>,
    /// The PSRAM buffer, while no recording has it.
    buffer: Option<Block>,
    capacity_frames: u32,
}

impl Microphone {
    /// The bus's number: 0, 1 or 2.
    #[allow(dead_code)]
    pub fn bus(&self) -> u8 {
        self.bus
    }

    /// The most frames a recording can hold: 1,440,000, or 0 without PSRAM.
    pub fn capacity_frames(&self) -> u32 {
        self.capacity_frames
    }

    /// Whether the buffer is here: no recording out.
    pub fn idle(&self) -> bool {
        self.buffer.is_some()
    }

    /// **Record `frames` frames from the first at or after `start_us`.**
    /// The buffer goes to the bus's thread; [`Microphone::take_recorded`]
    /// brings it back once the file is whole, about 100 ms after its end.
    pub fn record(&mut self, start_us: i64, frames: u32) -> Result<(), Refusal> {
        if self.capacity_frames == 0 {
            return Err(Refusal::NoMemory);
        }
        if frames == 0 || frames > self.capacity_frames {
            return Err(Refusal::BadLength);
        }
        let Some(buffer) = self.buffer.take() else {
            return Err(Refusal::Busy);
        };
        match self.requests.try_send(Request { buffer, start_us, frames }) {
            Ok(()) => Ok(()),
            // The request comes back with the error: keep its buffer.
            Err(TrySendError::Full(request)) => {
                self.buffer = Some(request.buffer);
                Err(Refusal::Busy)
            }
            Err(TrySendError::Disconnected(request)) => {
                self.buffer = Some(request.buffer);
                Err(Refusal::NotRunning)
            }
        }
    }

    /// **A finished recording**, when the thread has handed one back.
    pub fn take_recorded(&mut self) -> Option<Recorded> {
        self.recorded.try_recv().ok()
    }

    /// **Give the buffer back** once its file is written (or abandoned),
    /// for the next recording.
    pub fn give_back(&mut self, recorded: Recorded) {
        self.buffer = Some(recorded.buffer);
    }
}

/// **For the tests of modules that hold a [`Microphone`]**: a handle on bus
/// `bus` with a buffer for `frames` frames, and a function that plays that
/// bus's thread for the request it was sent, a 1 kHz tone of 1 Pa from frame
/// 0 at 0 µs, until the recording is handed back. It returns false when no
/// request was waiting. Only in test builds.
#[cfg(test)]
pub fn pretend(bus: u8, frames: u32) -> (Microphone, impl FnMut() -> bool) {
    let buffer = Block::allocate(wav::file_bytes(frames)).expect("memory for a test");
    let (requests, requested) = channels::sync_channel::<Request>(1);
    let (finished, recorded) = channels::sync_channel::<Recorded>(1);
    let microphone = Microphone { bus, requests, recorded, capacity_frames: capacity_frames(&buffer), buffer: Some(buffer) };
    let play = move || {
        let Ok(request) = requested.try_recv() else {
            return false;
        };
        let mut stream = Stream::new(bus);
        stream.set_clocks(EXPECTED_MCLK_HZ, EXPECTED_BCLK_HZ);
        stream.started(0);
        stream.begin_recording(request);
        let mut number: i64 = 0;
        while stream.finished.is_none() && number < 100_000 {
            let mut bytes = [0u8; BUFFER_BYTES];
            for frame in 0..BUFFER_FRAMES {
                let index = (number * BUFFER_FRAMES as i64 + frame as i64) as f64;
                let phase = 2.0 * core::f64::consts::PI * 1000.0 * index / RATE_HZ as f64;
                let sample = (420_426.0 * phase.sin()).round() as i32;
                bytes[frame * 4..frame * 4 + 4].copy_from_slice(&((sample as u32) << 8).to_le_bytes());
            }
            stream.on_buffer(&bytes, (number + 1) * BUFFER_US + 50, 0);
            number += 1;
        }
        match stream.take_finished() {
            Some(done) => finished.try_send(done).is_ok(),
            None => false,
        }
    };
    (microphone, play)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    /// The DMA bytes of a sample, with a low byte of noise (what SD held
    /// after the microphone let go), as the controller stores them.
    fn word_bytes(sample: i32, low: u8) -> [u8; 4] {
        (((sample as u32) << 8) | low as u32).to_le_bytes()
    }

    /// A DMA buffer from a function of the frame's index.
    fn buffer_of(first_frame: u64, sample: impl Fn(u64) -> i32) -> [u8; BUFFER_BYTES] {
        let mut bytes = [0u8; BUFFER_BYTES];
        for frame in 0..BUFFER_FRAMES {
            let index = first_frame + frame as u64;
            let word = word_bytes(sample(index), (index * 37 % 256) as u8);
            bytes[frame * 4..frame * 4 + 4].copy_from_slice(&word);
        }
        bytes
    }

    /// A tone of `peak` counts at `frequency`, frame by frame.
    fn tone(frequency: f64, peak: f64) -> impl Fn(u64) -> i32 {
        move |index| (peak * (2.0 * PI * frequency * index as f64 / RATE_HZ as f64).sin()).round() as i32
    }

    /// Feed `buffers` buffers to a stream started at 1 s, each read 10 ms
    /// after the last plus `latency` µs; the buffer numbered `skip` is lost
    /// on the way, its frames never delivered. Returns the next buffer's
    /// number.
    fn feed(stream: &mut Stream, from: u64, buffers: u64, skip: Option<u64>, sample: &impl Fn(u64) -> i32) -> u64 {
        let mut number = from;
        for _ in 0..buffers {
            if Some(number) == skip {
                number += 1;
            }
            let first_frame = number * BUFFER_FRAMES as u64;
            let bytes = buffer_of(first_frame, sample);
            // The buffer's last frame ends at 1 s + (number + 1) × 10 ms;
            // it is read 20-200 µs later.
            let latency = 20 + (number as i64 * 37) % 180;
            let read_us = 1_000_000 + (number as i64 + 1) * BUFFER_US + latency;
            stream.on_buffer(&bytes, read_us, 0);
            number += 1;
        }
        number
    }

    fn started_stream() -> Stream {
        let mut stream = Stream::new(2);
        stream.set_clocks(EXPECTED_MCLK_HZ, EXPECTED_BCLK_HZ);
        stream.started(1_000_000);
        stream
    }

    /// **Words to samples**: the arithmetic shift keeps the sign, the low
    /// byte is dropped.
    #[test]
    fn words_to_samples() {
        assert_eq!(sample_from_word(0x7FFF_FF00u32.to_le_bytes()), 8_388_607);
        assert_eq!(sample_from_word(0x8000_0000u32.to_le_bytes()), -8_388_608);
        assert_eq!(sample_from_word(0xFFFF_FF00u32.to_le_bytes()), -1);
        assert_eq!(sample_from_word(0xFFFF_FFFFu32.to_le_bytes()), -1);
        assert_eq!(sample_from_word(0x0000_01FFu32.to_le_bytes()), 1);
        assert_eq!(sample_from_word([0x00, 0x01, 0x00, 0x00]), 1);
    }

    /// **The file's three bytes are the word's bytes 1 to 3**: the same as
    /// shifting the sample out and packing it, for any word.
    #[test]
    fn the_copy_is_the_packing() {
        let mut state: u32 = 0x1234_5678;
        for _ in 0..100_000 {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            let bytes = state.to_le_bytes();
            assert_eq!([bytes[1], bytes[2], bytes[3]], wav::pack(sample_from_word(bytes)));
        }
    }

    /// **The nominal sensitivity's constant**, from 420,426 counts and 20 µPa.
    #[test]
    fn the_level_constant() {
        let constant = 20.0 * (2f64.sqrt() / (420_426.0 * 20e-6)).log10();
        assert!((constant - NOMINAL_DB as f64).abs() < 1e-5, "{constant}");
        // 420,426 is (2^23 − 1) × 10^(−26/20).
        assert!((8_388_607.0 * 10f64.powf(-26.0 / 20.0) - 420_426.0).abs() < 0.5);
        assert_eq!(level_db(0.0), None);
        assert_eq!(level_db(f64::NAN), None);
    }

    /// **A 1 kHz tone of 1 Pa RMS reads 93.98 dB(A)** through the stream:
    /// 0.5 s level and 50 ms blocks alike, A-weighting leaving 1 kHz alone.
    #[test]
    fn one_pascal_at_1_khz() {
        let mut stream = started_stream();
        // 3 s: the rate is measured from 2 s after the first buffer.
        feed(&mut stream, 0, 300, None, &tone(1000.0, 420_426.0));
        let level = stream.status().level_db.expect("a level");
        println!("1 Pa at 1 kHz: {level:.4} dB(A)");
        assert!((level - 93.979).abs() < 0.01);
        let status = stream.status();
        assert_eq!(status.blocks, 60);
        let block = status.block_levels[(status.blocks as usize - 1) % BLOCK_RING].expect("a block level");
        assert!((block - 93.979).abs() < 0.01);
        assert_eq!(status.verdict, Some(Verdict::Live));
        assert_eq!(status.lost_frames, 0);
        // The reads' latency varies by 180 µs here: 60 ppm over 3 s, 3 Hz.
        let rate = status.rate_hz.expect("a rate");
        println!("rate {rate:.2} frames a second");
        assert!((rate - 48_000.0).abs() < 5.0, "{rate}");
    }

    /// **A 100 Hz tone reads 19.1 dB lower than its unweighted level**: the
    /// A-weighting at work in the stream.
    #[test]
    fn a_100_hz_tone_is_weighted_down() {
        let mut stream = started_stream();
        feed(&mut stream, 0, 200, None, &tone(100.0, 420_426.0));
        let level = stream.status().level_db.expect("a level");
        println!("1 Pa at 100 Hz: {level:.3} dB(A)");
        assert!((level - (93.979 - 19.148)).abs() < 0.02);
    }

    /// **The verdicts**: zeros, zeros with a few ones, stuck, an early read,
    /// a late one, live of one sign or both. crates/firmware_host holds them
    /// to the board's own recordings too (tests/microphone_verdict.rs).
    #[test]
    fn verdicts() {
        let judge = |samples: &[i32]| {
            let mut health = Health::new();
            for &sample in samples {
                health.add(sample);
            }
            health.verdict()
        };
        assert_eq!(judge(&[0; 48_000]), Verdict::Zeros { others: 0 });
        let mut picked_up = [0; 48_000];
        picked_up[100] = 64;
        picked_up[9_000] = -3;
        assert_eq!(judge(&picked_up), Verdict::Zeros { others: 2 });
        assert_eq!(judge(&[-1; 48_000]), Verdict::Stuck(-1));
        assert_eq!(judge(&[5, 7, 0, 3]), Verdict::Live);
        assert_eq!(judge(&[-5, -7, 0, -3]), Verdict::Live);
        assert_eq!(judge(&[5, 7_000_000, 0, 3]), Verdict::EarlyRead);
        assert_eq!(judge(&[10, -14, 0, 6]), Verdict::LateRead);
        assert_eq!(judge(&[5, -7, 0, 3]), Verdict::Live);
        assert_eq!(judge(&[]), Verdict::Zeros { others: 0 });
    }

    /// **An empty socket**: zeros, judged after the start-up, said by the probe.
    #[test]
    fn an_empty_socket_reads_zeros() {
        let mut stream = started_stream();
        feed(&mut stream, 0, 150, None, &|_| 0);
        assert_eq!(stream.status().verdict, Some(Verdict::Zeros { others: 0 }));
        assert_eq!(stream.status().level_db, None);
        let now = stream.status().last_buffer_us.unwrap_or(0) + 5_000;
        let text = probe_text(stream.status(), now).expect("a problem");
        assert!(text.starts_with("only zeros for 1 s"), "{text}");
    }

    /// **The start-up's zeros do not count**: 85 ms of zeros, then a sound,
    /// is a live microphone from the first verdict.
    #[test]
    fn the_start_up_is_not_judged() {
        let mut stream = started_stream();
        // Zeros for the first 9 buffers (90 ms), then noise.
        let sound = |index: u64| match index < 9 * BUFFER_FRAMES as u64 {
            true => 0,
            false => tone(440.0, 3_000.0)(index) + ((index * 7919) % 601) as i32 - 300,
        };
        feed(&mut stream, 0, 120, None, &sound);
        assert_eq!(stream.status().verdict, Some(Verdict::Live));
        let now = stream.status().last_buffer_us.unwrap_or(0) + 5_000;
        assert_eq!(probe_text(stream.status(), now), None);
    }

    /// **A microphone still settling is live**: after its start an INMP441's
    /// samples sit on an offset far larger than the room's sound, below zero
    /// for whole seconds (microphone_verdict.rs); the probe passes it, and
    /// not the same sound read one SCK early or late.
    #[test]
    fn a_settling_microphone_is_live() {
        let settling = |index: u64| -150_000 + tone(440.0, 3_000.0)(index) + ((index * 7919) % 601) as i32 - 300;
        let mut stream = started_stream();
        feed(&mut stream, 0, 120, None, &settling);
        assert_eq!(stream.status().verdict, Some(Verdict::Live));
        let now = stream.status().last_buffer_us.unwrap_or(0) + 5_000;
        assert_eq!(probe_text(stream.status(), now), None);
        // Read one SCK early: the microphone's 24 bits one place lower, its
        // last lost, and the idle 0 before its first on top.
        let early = |index: u64| ((settling(index) as u32 & 0x00FF_FFFF) >> 1) as i32;
        let mut stream = started_stream();
        feed(&mut stream, 0, 120, None, &early);
        assert_eq!(stream.status().verdict, Some(Verdict::EarlyRead));
        // Read one SCK late: one place higher, the sign lost, a 0 below.
        let late = |index: u64| settling(index) * 2;
        let mut stream = started_stream();
        feed(&mut stream, 0, 120, None, &late);
        assert_eq!(stream.status().verdict, Some(Verdict::LateRead));
    }

    /// **A lost buffer is counted, once, within the frame clock's window**,
    /// and three late reads in a row are not a loss.
    #[test]
    fn a_lost_buffer_is_counted() {
        let mut clock = FrameClock::new();
        let mut number: i64 = 0;
        let read = |clock: &mut FrameClock, number: i64, extra: i64| {
            let latency = 20 + (number * 37) % 180 + extra;
            clock.on_buffer(1_000_000 + (number + 1) * BUFFER_US + latency)
        };
        let mut lost = 0;
        for _ in 0..300 {
            lost += read(&mut clock, number, 0);
            number += 1;
        }
        assert_eq!(lost, 0);
        // Three reads in a row 9 ms late, as after a long hold-off.
        for step in 0..3 {
            lost += read(&mut clock, number, 9_000 - step * 1_000);
            number += 1;
        }
        for _ in 0..30 {
            lost += read(&mut clock, number, 0);
            number += 1;
        }
        assert_eq!(lost, 0, "late reads are not a loss");
        // Buffer `number` never arrives.
        number += 1;
        let mut found_after = None;
        for step in 0..50 {
            let found = read(&mut clock, number, 0);
            if found > 0 {
                found_after = Some(step);
            }
            lost += found;
            number += 1;
        }
        assert_eq!(lost, BUFFER_FRAMES as u64);
        assert!(found_after.expect("found") < FRAME_CLOCK_WINDOW, "{found_after:?}");
        // Frame 0's time is the start, 1 s, within the least latency.
        let first = clock.frame_time_us(0);
        assert!((1_000_000..1_000_060).contains(&first), "{first}");
    }

    /// **A recording**: it starts at the first frame at or after the time
    /// asked, holds exactly the samples, its file is whole, its level the
    /// tone's, nothing dropped.
    #[test]
    fn a_recording() {
        let mut stream = started_stream();
        let sound = tone(1000.0, 420_426.0);
        let mut number = feed(&mut stream, 0, 100, None, &sound);
        let buffer = Block::allocate(wav::file_bytes(96_000)).expect("memory");
        // The clock's origin: buffer 0, read 20 µs after its last frame
        // ended, puts frame 0 at 1,000,020 µs, the least latency fed. Frame k
        // then begins at 1,000,020 + k × 20.8333 µs, and the first at or after
        // 2,023,450 µs is frame 49,125 (49,124.6 rounded up), at 2,023,457.5.
        let start_us = 2_023_450;
        stream.begin_recording(Request { buffer, start_us, frames: 96_000 });
        while stream.finished.is_none() {
            number = feed(&mut stream, number, 1, None, &sound);
        }
        let recorded = stream.take_finished().expect("finished");
        assert_eq!(recorded.frames, 96_000);
        assert_eq!(recorded.dropped_frames, 0);
        assert_eq!(recorded.verdict, Verdict::Live);
        assert_eq!(recorded.requested_us, start_us);
        println!("first frame at {} µs, end at {} µs", recorded.first_frame_us, recorded.end_us);
        assert_eq!(recorded.first_frame_us, 2_023_457);
        // At or after the start, by less than a frame.
        assert!(recorded.first_frame_us >= start_us && recorded.first_frame_us - start_us < 21);
        assert_eq!(recorded.end_us - recorded.first_frame_us, 2_000_000);
        let level = recorded.level_db.expect("a level");
        assert!((level - 93.979).abs() < 0.01, "{level}");
        // The file: its header, then the tone's own samples from frame 49,125.
        let file = recorded.wav();
        assert_eq!(file.len(), 288_512);
        assert_eq!(&file[..wav::HEADER_BYTES], &wav::audio_header(96_000)[..]);
        for (offset, packed) in recorded.samples().chunks_exact(3).enumerate() {
            let expected = sound(49_125 + offset as u64);
            assert_eq!(wav::unpack([packed[0], packed[1], packed[2]]), expected, "frame {offset}");
        }
    }

    /// **A buffer lost inside a recording** shows in its `dropped`, and its
    /// end moves 10 ms later.
    #[test]
    fn a_loss_inside_a_recording() {
        let mut stream = started_stream();
        let sound = tone(440.0, 50_000.0);
        let mut number = feed(&mut stream, 0, 100, None, &sound);
        let buffer = Block::allocate(wav::file_bytes(48_000)).expect("memory");
        stream.begin_recording(Request { buffer, start_us: 2_015_000, frames: 48_000 });
        number = feed(&mut stream, number, 50, None, &sound);
        // The next buffer is lost.
        number = feed(&mut stream, number, 1, Some(number), &sound);
        while stream.finished.is_none() {
            number = feed(&mut stream, number, 1, None, &sound);
        }
        let recorded = stream.take_finished().expect("finished");
        assert_eq!(recorded.dropped_frames, 480);
        assert_eq!(recorded.end_us - recorded.first_frame_us, 1_010_000);
        assert_eq!(stream.status().lost_frames, 480);
        // The probe says so for 10 s.
        let now = stream.status().last_buffer_us.unwrap_or(0) + 5_000;
        let text = probe_text(stream.status(), now).expect("a problem");
        assert!(text.starts_with("480 frames lost"), "{text}");
    }

    /// **The handle**: no PSRAM, a bad length, busy while the buffer is out,
    /// and the buffer back after `give_back`.
    #[test]
    fn the_handle() {
        // Without PSRAM: refused.
        let (requests, _requested) = channels::sync_channel(1);
        let (_finished, recorded) = channels::sync_channel(1);
        let mut without = Microphone { bus: 2, requests, recorded, buffer: None, capacity_frames: 0 };
        assert_eq!(without.record(0, 100), Err(Refusal::NoMemory));

        // With a buffer for 0.1 s: lengths, then one recording out at a time.
        let buffer = Block::allocate(wav::file_bytes(4_800)).expect("memory");
        assert_eq!(capacity_frames(&buffer), 4_800);
        let (requests, requested) = channels::sync_channel(1);
        let (finished, recorded) = channels::sync_channel(1);
        let mut microphone = Microphone { bus: 2, requests, recorded, capacity_frames: capacity_frames(&buffer), buffer: Some(buffer) };
        assert_eq!(microphone.record(0, 4_801), Err(Refusal::BadLength));
        assert_eq!(microphone.record(0, 0), Err(Refusal::BadLength));
        assert_eq!(microphone.record(5, 4_800), Ok(()));
        assert!(!microphone.idle());
        assert_eq!(microphone.record(5, 4_800), Err(Refusal::Busy));

        // The thread's side, as Reader::run does it.
        let mut stream = started_stream();
        stream.begin_recording(requested.try_recv().expect("a request"));
        let mut number = 0;
        while stream.finished.is_none() {
            number = feed(&mut stream, number, 1, None, &tone(1000.0, 1000.0));
        }
        assert!(finished.try_send(stream.take_finished().expect("finished")).is_ok());

        // The main loop's side again: the file comes back, then the buffer.
        let back = microphone.take_recorded().expect("handed back");
        assert_eq!(back.frames, 4_800);
        assert_eq!(back.requested_us, 5);
        assert_eq!(back.wav().len(), wav::file_bytes(4_800));
        microphone.give_back(back);
        assert!(microphone.idle());

        // The thread gone: refused, and the buffer stays.
        drop(requested);
        assert_eq!(microphone.record(0, 480), Err(Refusal::NotRunning));
        assert!(microphone.idle());
    }

    /// **The probe's other sentences**: never started, a start error, a
    /// stopped bus, a wrong clock, a wrong rate, stuck, read early.
    #[test]
    fn probe_sentences() {
        let never = Status::new();
        assert_eq!(probe_text(&never, 0).as_deref(), Some("not running: the buses run while an experiment, a record, a probe or a listen needs them"));
        let mut status = Status::new();
        status.started_us = Some(1_000_000);
        status.mclk_hz = EXPECTED_MCLK_HZ;
        status.bclk_hz = EXPECTED_BCLK_HZ;
        status.last_buffer_us = Some(1_500_000);
        status.verdict = Some(Verdict::Live);
        assert_eq!(probe_text(&status, 1_505_000), None);
        let stopped = probe_text(&status, 2_000_000).expect("stopped");
        assert!(stopped.starts_with("no samples for 500 ms"), "{stopped}");
        let mut clocked = status;
        clocked.bclk_hz = 3_000_000;
        assert!(probe_text(&clocked, 1_505_000).expect("clock").contains("BCLK 3000000 Hz"));
        let mut slow = status;
        slow.rate_hz = Some(44_100.0);
        assert!(probe_text(&slow, 1_505_000).expect("rate").starts_with("44100.0 frames a second"));
        let mut stuck = status;
        stuck.verdict = Some(Verdict::Stuck(-1));
        assert_eq!(probe_text(&stuck, 1_505_000).as_deref(), Some("-1 on every sample for 1 s: SD held high"));
        let mut early = status;
        early.verdict = Some(Verdict::EarlyRead);
        assert!(probe_text(&early, 1_505_000).expect("read early").starts_with("no sample negative for 1 s"));
        let mut late = status;
        late.verdict = Some(Verdict::LateRead);
        assert!(probe_text(&late, 1_505_000).expect("read late").starts_with("no sample odd for 1 s"));
    }

    /// **`blocks_after`**: a reader that looked at block 30 gets 31 onwards,
    /// one that fell more than 64 behind gets the last 64.
    #[test]
    fn block_levels_for_the_watch() {
        let mut stream = started_stream();
        feed(&mut stream, 0, 400, None, &tone(1000.0, 4_204.26));
        // A stream not published to the shared slots: read the ring directly
        // as `blocks_after` does, from a copy.
        let status = *stream.status();
        assert_eq!(status.blocks, 80);
        let oldest = status.blocks.saturating_sub(BLOCK_RING as u32);
        assert_eq!(oldest, 16);
        let level = status.block_levels[79 % BLOCK_RING].expect("a level");
        // A hundredth of a pascal: 40 dB less than 1 Pa.
        assert!((level - 53.979).abs() < 0.02, "{level}");
        publish(1, &status);
        let mut seen = Vec::new();
        let newest = blocks_after(1, 70, |block, level| seen.push((block, level.is_some())));
        assert_eq!(newest, 80);
        assert_eq!(seen.len(), 10);
        assert_eq!(seen[0].0, 71);
        let mut all = 0;
        blocks_after(1, 0, |_, _| all += 1);
        assert_eq!(all, BLOCK_RING);
    }

    /// **`newest_block_levels`, for a listen**: a bus 45 blocks past its
    /// start gives its newest 40; one only 42 past gives none, as its first 3
    /// are its start-up's; a block of zeros among them gives none.
    #[test]
    fn newest_block_levels_for_a_listen() {
        let mut stream = started_stream();
        // 225 buffers of 10 ms: 45 blocks of 50 ms.
        feed(&mut stream, 0, 225, None, &tone(1000.0, 4_204.26));
        let status = *stream.status();
        assert_eq!(status.blocks, 45);
        let levels = newest_block_levels(&status, LISTEN_BLOCKS).expect("40 levels");
        assert_eq!(levels.len(), 40);
        // A hundredth of a pascal, as in block_levels_for_the_watch.
        assert!((levels[39] - 53.979).abs() < 0.02, "{}", levels[39]);
        let mut young = status;
        young.blocks = 42;
        assert_eq!(newest_block_levels(&young, LISTEN_BLOCKS), None);
        let mut zeros = status;
        zeros.block_levels[44 % BLOCK_RING] = None;
        assert_eq!(newest_block_levels(&zeros, LISTEN_BLOCKS), None);
        assert_eq!(newest_block_levels(&status, 0), None);
        assert_eq!(newest_block_levels(&status, BLOCK_RING as u32 + 1), None);
    }
}
