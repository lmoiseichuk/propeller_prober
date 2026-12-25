//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The sensor threads: the internal I2C bus's owner, which runs the INA226
//! and the room's air and answers probes of them and of the AHT20, and the
//! ESC telemetry pad's reader. Both publish into [`crate::readings`].
//!
//! **The AHT20 is probed, read when `sensor` asks, and measured every 2 s
//! while an experiment runs, never read for the room**: under the display's
//! stand it reads the electronics' warm air, so the room's temperature is the
//! SHT45's, or while the SHT45 does not answer the BMP280's, each made the
//! room's with its own offset, and the room's humidity the SHT45's alone:
//! without the SHT45 it is missing, as the `room_silent` warning says, never
//! the AHT20's in its place ([`crate::drivers::aht20`]). An experiment's
//! config.json names the part the room's temperature came from at Start
//! (sequencer.rs). A run's measurements go to points.csv's own columns, its own
//! and made the room's with its own offset, beside the SHT45's and the
//! BMP280's, so that the three can be set side by side, run by run, and each
//! offset judged again ([`aht20_for_run`]).
//!
//! **A run's AHT20 measurements run inside its windows too.** The rule that
//! keeps a window clean is about the card and the screen, whose 250 ms of busy
//! card and current pulses would disturb a recording (protocol.md, "Audio");
//! and `probe` and `scan` are refused in an experiment because they would hold
//! the bus for tens of milliseconds. A run's measurement is neither: three
//! short transfers to 0x38 in two halves 80 ms apart -- a status byte and the
//! 3-byte command, then the 7 bytes of its result, some 1.3 ms of the bus at
//! 100 kHz every 2 s -- beside the INA226's flag, looked at every 5 ms, and the
//! BMP280's and the SHT45's reads every second, which already run in every
//! window. It never waits on this thread ([`aht20::begin`]), so the INA226's
//! next look comes at most about a millisecond late, against its result's
//! 67.7 ms; and the part measures 4 % of the time, under the 10 % its
//! datasheet allows (aht20_frame.rs, `LEAST_INTERVAL_US`). What `sensor` reads
//! on demand stays held from a window ([`hold_aht20`]): the console's rule,
//! kept as it was.
//!
//! **Each part's reading is made the room's as it is published**, in
//! readings.rs's one place: the SHT45's ([`readings::Room::sht45_read`]), its
//! temperature plus config.json's `calibration.room_temperature_offset_c`, its
//! humidity moved to that temperature; the BMP280's
//! ([`readings::Room::bmp280_read`]), its temperature plus
//! `calibration.bmp280_temperature_offset_c`; the AHT20's
//! ([`readings::Readings::aht20_read`]), its temperature plus
//! `calibration.aht20_temperature_offset_c`, its humidity moved too. Each
//! part's own is kept beside its own made the room's. **The BMP280's offset
//! never reaches its pressure**: drivers/bmp280.rs compensates the pressure
//! with the die's temperature as the part measured it, before anything is
//! published here, and the offset is added only to the temperature published.
//!
//! **What each part last did is published too** ([`readings::BusParts`]):
//! whether it answered since boot, why it does not now, the BMP280's address
//! and its own temperature, the AHT20's last reading -- for `sensor`, which
//! reads them on the main loop and never asks the bus for them.
//!
//! **One thread owns the bus**, so no two transfers ever overlap and no lock
//! is held across one; a probe asked from the console comes to it as a
//! message and its answer goes back the same way. The thread makes the bus
//! itself, pinned to core 1, the measurement's, as the master driver needs
//! ([`crate::drivers::bus`], "Made on its owner's thread, pinned to its
//! core"), so that the bus's interrupt is core 1's too.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use esp_idf_svc::hal::i2c::I2c;
use esp_idf_svc::hal::uart::UART1;

use crate::channels::{self, Receiver, Sender};
use crate::cores;
use crate::drivers::bmp280::{self, Bmp280};
use crate::drivers::bmp280_search;
use crate::drivers::bus::{self, Bus, Owner};
use crate::drivers::esc_telemetry::{EscTelemetry, Received};
use crate::drivers::{aht20, aht20_frame, ina226, sht45};
use crate::lines;
use crate::pinmap;
use crate::placement::{self, Stack};
use crate::readings::{self, EscPacket, Ina226Result};
// A self-test's answer for one part, with the reading it took (sensor_lines.rs).
use crate::sensor_lines::ProbeAnswer;

/// The parts on the internal bus, by the names `probe` takes. The AHT20
/// last: its answer comes 80 ms after the others', its measurement's time.
pub const BUS_PARTS: [&str; 4] = ["ina226", "bmp280", "sht45", "aht20"];

/// **Whether an experiment runs, so the AHT20 is measured for it**: set by the main loop after
/// every command and every pass, with [`AHT20_HELD`] ([`aht20_for_run`]). An atomic, as two
/// threads share it: the main loop writes it, the bus's owner reads it, with no lock to wait on.
static AHT20_RUN: AtomicBool = AtomicBool::new(false);

/// **The main loop's word on a run's AHT20 measurements**: `true` while an experiment runs, from
/// its Start to its last file, so that the bus's owner measures the AHT20 on every other read of
/// the room's air, every 2 s, and publishes each reading for the run's windows. `Release` and
/// `Acquire`, as [`hold_aht20`]'s.
pub fn aht20_for_run(running: bool) {
    AHT20_RUN.store(running, Ordering::Release);
}

/// Whether the AHT20 is measured for a run now.
fn aht20_run_on() -> bool {
    AHT20_RUN.load(Ordering::Acquire)
}

/// What the console asks of the bus's owner; the answer goes back on `reply`.
pub enum Request {
    /// The bus's parts' self-tests, one by name or all: a problem, or `None`,
    /// for each, with the reading the self-test took.
    Probe {
        only: Option<String>,
        reply: Sender<Vec<ProbeAnswer>>,
    },
    /// Every address from 0x08 to 0x77 that acknowledges.
    Scan { reply: Sender<Vec<u8>> },
    /// **One AHT20 measurement, for `sensor`**: started at once, read 80 ms
    /// on, the bus's other work going on meanwhile, and published as
    /// [`readings::Readings::aht20`]; the answer is `None` once a reading is,
    /// whatever the self-test's verdict on it, which goes to the part's health
    /// ([`readings::BusParts`]), else why there is none. Neither half runs
    /// while [`hold_aht20`] holds it.
    ReadAht20 { reply: Sender<Option<String>> },
}

/// **Whether `sensor` may not measure the AHT20 now**: set by the main loop
/// after every command and every pass ([`hold_aht20`]), true while an
/// experiment runs or a recording, a zero, an average or a listen does -- the
/// console's rule, `aht20_refused`. The console never asks for a read then;
/// this is for a read already asked when one begins. The bus's owner looks at
/// it before it starts the measurement and again before it reads the result,
/// so a window begun in between leaves the measurement unread: the part
/// finishes it on its own, and no transfer to it lands inside the window. An
/// atomic, as two threads share it: the main loop writes it, the bus's owner
/// reads it, with no lock to wait on.
static AHT20_HELD: AtomicBool = AtomicBool::new(false);

/// The main loop's word on [`AHT20_HELD`]: `true` while a read may not be
/// taken. `Release` makes what the main loop did before visible to the bus's
/// owner once it sees the value (its `Acquire` in [`aht20_held`]).
pub fn hold_aht20(held: bool) {
    AHT20_HELD.store(held, Ordering::Release);
}

/// Whether a read for `sensor` must not touch the AHT20 now.
fn aht20_held() -> bool {
    AHT20_HELD.load(Ordering::Acquire)
}

/// Why a read asked of the bus's owner was not begun: a window or an
/// experiment began after the console asked.
const HELD_BEFORE_START: &str = "a window or an experiment began before its measurement";

/// Why a read begun was left unread: one began during its measurement.
const HELD_BEFORE_FETCH: &str = "left unread, as a window or an experiment began during its measurement";

/// The part the board expects at an address of this bus, for `scan`, each
/// address its driver's own: the BMP280 at both of the two its search looks
/// at, whichever its module's strap sets.
pub fn part_at(address: u8) -> &'static str {
    // A constant in a pattern matches its value, as a literal would.
    match address {
        aht20::ADDRESS => "aht20",
        ina226::ADDRESS => "ina226",
        sht45::ADDRESS => "sht45",
        _ if bmp280_search::ADDRESSES.contains(&address) => "bmp280",
        _ => "-",
    }
}

/// How often the bus's owner looks at the INA226 and its other duties.
const POLL: Duration = Duration::from_millis(5);

/// How long a part that stopped answering waits before it is tried again.
const RETRY_US: i64 = 1_000_000;

/// The INA226 is tried again sooner: every limit and stop depends on it.
const INA226_RETRY_US: i64 = 100_000;

/// Failed INA226 transfers in a row before it counts as silent: one glitch
/// costs a result, not the motor's run.
const INA226_FAILURES: u32 = 3;

/// A result sooner than this after the last means the INA226 lost its
/// configuration (at the board's it gives one every 67.7 ms).
const INA226_TOO_SOON_US: i64 = 50_000;

/// The room's air is read once a second (protocol.md, "Analysis").
const ROOM_PERIOD_US: i64 = 1_000_000;

/// **A run's AHT20: one measurement every this many reads of the room's air**, 2, so that it
/// measures every 2 s, its datasheet's least interval ([`aht20::LEAST_INTERVAL_US`]): a `const`,
/// worked out as the firmware is compiled.
const AHT20_ROOM_READS: u32 = (aht20::LEAST_INTERVAL_US / ROOM_PERIOD_US) as u32;

// Checked as the firmware is compiled: that many reads of the room's air apart is no sooner than
// the AHT20's least interval, which a period that does not divide it evenly would break.
const _: () = assert!(AHT20_ROOM_READS as i64 * ROOM_PERIOD_US >= aht20::LEAST_INTERVAL_US);

/// The bus's owner thread: on core 1, the measurement's (crate::cores), under
/// the main loop, which outranks it, and the DShot line, the tower and the
/// microphones; at the threads' default priority, 5, under the main loop's 6,
/// and with the 10 KB of stack it always had. Its transfers wait on the bus
/// asleep, so it takes little of the core. **Its stack in PSRAM** (crate::placement,
/// "Threads on PSRAM stacks"): it reaches no flash operation and reads no
/// card, and the INA226's results, a reading every 67.7 ms, wait for the bus,
/// not for a cache miss on the thread's stack.
const OWNER: Owner = Owner { name: c"sensors", core: cores::MEASUREMENT, priority: 5, stack_bytes: 10 * 1024, stack: Stack::Psram };

/// **Start the bus's owner** on I2C0 and its two pins, pinmap.rs's
/// `INTERNAL_I2C_DATA` and `INTERNAL_I2C_CLOCK` (drivers/bus.rs, "Made on its
/// owner's thread, pinned to its core"); the sender takes probe requests to
/// it. A bus that did not start is said by the `i2c` warning, and the sender
/// answered then is one nobody listens to: every probe of the bus then says
/// so.
pub fn spawn_bus<Controller: I2c>(controller: Controller) -> Sender<Request> {
    match start_bus(controller) {
        Ok(requests) => requests,
        Err(error) => {
            lines::warning("i2c", &format!("the internal bus did not start: {error}"));
            channels::channel().0
        }
    }
}

/// The owner itself, for [`spawn_bus`]: why it did not start, in words.
///
/// The controller is taken as the proof that nothing else owns it, and the
/// pins are checked ([`bus::Wiring::claim`]); the owner's thread then makes
/// the internal bus itself ([`bus::spawn_owner`]), and this waits for it to
/// say whether the bus started.
fn start_bus<Controller: I2c>(controller: Controller) -> Result<Sender<Request>, String> {
    bus::INTERNAL.claim(controller)?;
    let (requests, incoming) = channels::channel();
    // `move` hands `incoming` to the closure, which the thread calls with
    // the bus once it has made it.
    if let Err(error) = bus::spawn_owner(&bus::INTERNAL, &OWNER, move |bus| run_bus(bus, incoming)) {
        return Err(error.to_string());
    }
    Ok(requests)
}

/// **Start the ESC telemetry pad's reader** on UART1 and pinmap.rs's
/// `ESC_TELEMETRY`: UART1's driver installed here, on the calling task's
/// core, the main task's, core 1, the measurement's (crate::cores), so that
/// its interrupt is core 1's, where the reader's thread runs
/// ([`EscTelemetry::start`]). The thread at pthread's default priority, on a
/// PSRAM stack (crate::placement, "Threads on PSRAM stacks"): UART1's driver
/// copies the pad's bytes to it with the CPU, from a ring buffer of its own.
///
/// With no pin in pinmap.rs the pad is not read, said once by the
/// `esc_telemetry` warning; so is a UART that did not start.
pub fn spawn_esc_telemetry(uart: UART1<'static>) {
    // A guard clause: no pin, no pad to read.
    if pinmap::ESC_TELEMETRY.is_none() {
        lines::warning("esc_telemetry", "ESC_TELEMETRY is None in pinmap.rs: the ESC's telemetry pad is not read, and its temperature is missing");
        return;
    }
    let mut pad = match EscTelemetry::start(uart) {
        Ok(pad) => pad,
        Err(error) => {
            lines::warning("esc_telemetry", &format!("UART1 did not start: {error}"));
            return;
        }
    };
    placement::spawn("esc_telemetry", c"esc_telemetry", 6 * 1024, placement::DEFAULT_PRIORITY, cores::MEASUREMENT, Stack::Psram, move || loop {
        match pad.poll(20) {
            Received::Packet(packet) => {
                let mut shared = readings::lock();
                shared.esc = Some(EscPacket {
                    time_us: lines::now_us(),
                    temperature_c: packet.temperature_c,
                    voltage_mv: packet.voltage_centivolts as u32 * 10,
                    current_ma: packet.current_centiamps as u32 * 10,
                });
                shared.esc_count = shared.esc_count.wrapping_add(1);
            }
            Received::BadChecksum => {
                let mut shared = readings::lock();
                shared.esc_bad = shared.esc_bad.wrapping_add(1);
            }
            Received::Nothing => {}
        }
    })
    .expect("the ESC telemetry thread");
}

/// **The AHT20 measuring**, for a probe, a read or a run, and when it started.
struct Waiting {
    after: AfterAht20,
    started_us: i64,
}

/// What its measurement is for, with where the answer goes.
enum AfterAht20 {
    /// A probe: the other parts' answers, already found, and the console's
    /// channel for the whole.
    Probe { answers: Vec<ProbeAnswer>, reply: Sender<Vec<ProbeAnswer>> },
    /// A read for `sensor`: `None` once the reading is published, else why not.
    Read { reply: Sender<Option<String>> },
    /// **A run's measurement**: its reading published and counted for the run's windows
    /// ([`readings::Readings::aht20_read`]), no answer to send.
    Run,
}

/// A part's health as the bus's owner last saw it, so that a warning is said
/// once when it stops answering, not on every look.
struct Health {
    answering: bool,
    retry_at_us: i64,
}

impl Health {
    fn new() -> Health {
        Health { answering: false, retry_at_us: 0 }
    }
}

/// The bus's owner.
fn run_bus(mut bus: Bus, requests: Receiver<Request>) {
    let mut ina226_health = Health::new();
    let mut ina226_failures = 0u32;
    let mut ina226_last_us: Option<i64> = None;
    // Set when the INA226 resumes: its next result's moment is unknown.
    let mut ina226_resumed = false;
    let mut bmp280: Option<Bmp280> = None;
    let mut bmp280_health = Health::new();
    // Why the BMP280 is not running, its last failed start or read in the
    // words of its warning, for a probe; `None` until a start has failed.
    let mut bmp280_problem: Option<String> = None;
    let mut sht45_health = Health::new();
    // Said once at the first failure, so that a missing part is named at boot.
    let mut ina226_warned = false;
    let mut bmp280_warned = false;
    let mut sht45_warned = false;
    let mut next_room_us = lines::now_us() + 200_000;
    let mut sht45_fetch_at_us: Option<i64> = None;
    let mut waiting: Option<Waiting> = None;
    // The room's reads since the AHT20's last measurement began, a run's, a probe's or a read's:
    // at AHT20_ROOM_READS from the start, so that a run measures it at its first read of the
    // room's air, unless a probe or a `get` has just measured it.
    let mut room_reads_since_aht20 = AHT20_ROOM_READS;

    // Each part reset by its own command, never by a general call, which
    // would clear the INA226's calibration (pinmap.md).
    if let Err(error) = sht45::reset(&mut bus) {
        let text = format!("SHT45 at 0x44 not answering: {error}");
        readings::lock().bus_parts.sht45.fails(&text);
        note_failure(&mut sht45_warned, "room_silent", &text);
    }
    match aht20::reset(&mut bus) {
        Ok(()) => readings::lock().bus_parts.aht20.answers(),
        Err(error) => {
            let text = format!("AHT20 at 0x38 not answering: {error}");
            readings::lock().bus_parts.aht20.fails(&text);
            lines::warning("i2c", &text);
        }
    }

    loop {
        let now = lines::now_us();

        // The INA226: a result every 67.7 ms, read when its flag says so. A
        // failed transfer is a glitch until INA226_FAILURES come in a row.
        match ina226_health.answering {
            true => match read_ina226(&mut bus, now, &mut ina226_last_us, &mut ina226_resumed) {
                Ok(()) => ina226_failures = 0,
                Err(problem) => {
                    ina226_failures += 1;
                    readings::lock().i2c_error = true;
                    // Clocked free after every failure. A clearing that
                    // fails is left to show in the next transfer, which then
                    // fails too, and the driver prints its own line about it,
                    // so its answer is not kept here.
                    let _ = bus.recover();
                    if ina226_failures >= INA226_FAILURES {
                        ina226_health = Health { answering: false, retry_at_us: now + INA226_RETRY_US };
                        let text = format!("INA226 at 0x40: {problem}");
                        {
                            // Its last second is not the supply now.
                            let mut shared = readings::lock();
                            shared.ina226_answering = false;
                            shared.ina226_second.clear();
                            shared.bus_parts.ina226.fails(&text);
                        }
                        note_failure(&mut ina226_warned, "i2c", &text);
                    }
                }
            },
            false if now >= ina226_health.retry_at_us => match resume_ina226(&mut bus) {
                Ok(ina226::Start::Running) => {
                    ina226_health.answering = true;
                    ina226_resumed = true;
                    ina226_failures = 0;
                    ina226_warned = false;
                    let mut shared = readings::lock();
                    shared.ina226_answering = true;
                    shared.bus_parts.ina226.answers();
                }
                Ok(ina226::Start::WrongPart(manufacturer)) => {
                    ina226_health.retry_at_us = now + RETRY_US;
                    let text = format!("0x40 answers manufacturer 0x{manufacturer:04X}, not an INA226");
                    readings::lock().bus_parts.ina226.fails(&text);
                    note_failure(&mut ina226_warned, "i2c", &text);
                }
                Err(error) => {
                    ina226_health.retry_at_us = now + INA226_RETRY_US;
                    let text = format!("INA226 at 0x40 not answering: {error}");
                    readings::lock().bus_parts.ina226.fails(&text);
                    note_failure(&mut ina226_warned, "i2c", &text);
                }
            },
            false => {}
        }

        // The room's air, once a second.
        if now >= next_room_us {
            // Behind by more than a period (a long probe): start again from now.
            next_room_us = match now - next_room_us > ROOM_PERIOD_US {
                true => now + ROOM_PERIOD_US,
                false => next_room_us + ROOM_PERIOD_US,
            };
            read_bmp280(&mut bus, &mut bmp280, &mut bmp280_health, &mut bmp280_warned, &mut bmp280_problem, now);
            match sht45::start(&mut bus) {
                // Counted from the command, not from the top of this pass: the
                // BMP280's read above took time of its own.
                Ok(()) => sht45_fetch_at_us = Some(lines::now_us() + sht45::MEASURE_TIME.as_micros() as i64),
                Err(error) => {
                    sht45_failed(&mut sht45_health, &mut sht45_warned, &format!("SHT45 at 0x44 not answering: {error}"));
                    // The read ends here, with the BMP280's pressure alone.
                    readings::lock().room.read_ended(lines::now_us());
                }
            }
            // A run's AHT20, on every other read of the room's air, when no other
            // measurement of it is under way. `saturating_add` stops at the
            // largest `u32` rather than wrap back below the count between runs.
            room_reads_since_aht20 = room_reads_since_aht20.saturating_add(1);
            if aht20_run_on() && room_reads_since_aht20 >= AHT20_ROOM_READS && waiting.is_none() {
                room_reads_since_aht20 = 0;
                waiting = begin_run_aht20(&mut bus);
            }
        }
        if let Some(at) = sht45_fetch_at_us {
            if now >= at {
                sht45_fetch_at_us = None;
                match sht45::fetch(&mut bus) {
                    Ok(sht45::Fetched::Air { temperature_c, humidity_percent }) => {
                        sht45_health.answering = true;
                        sht45_warned = false;
                        // Kept as measured, and made the room's with the
                        // offset in use (readings.rs, `Room::sht45_read`).
                        let mut shared = readings::lock();
                        shared.room.sht45_read(temperature_c, humidity_percent, lines::now_us());
                        shared.bus_parts.sht45.answers();
                    }
                    Ok(sht45::Fetched::BadChecksum) => {
                        readings::lock().i2c_error = true;
                    }
                    Err(error) => sht45_failed(&mut sht45_health, &mut sht45_warned, &format!("SHT45 at 0x44: {error}")),
                }
                // The read of the room's air has ended, the SHT45's fetch
                // last: counted, and timed, for an experiment's windows.
                readings::lock().room.read_ended(lines::now_us());
            }
        }

        // The AHT20's measurement, a probe's, a read's or a run's, once it is due.
        // `take` empties `waiting` and hands over what it held;
        // `finish_aht20` gives it back while the part still measures.
        if let Some(pending) = waiting.take() {
            waiting = finish_aht20(&mut bus, pending, now);
        }

        // A probe, a scan or a read, between measurements: never while the
        // SHT45's is pending, nor while the AHT20 measures.
        if sht45_fetch_at_us.is_none() && waiting.is_none() {
            // A console that stopped waiting is no reason to stop the bus, so
            // a failed send of the answer is ignored.
            match requests.try_recv() {
                Ok(Request::Probe { only, reply }) => {
                    let mut answers = probe(&mut bus, &bmp280, bmp280_problem.as_deref(), only.as_deref());
                    // The AHT20's measurement started now, its answer sent
                    // with the others' once it is read; a problem before
                    // that is its answer at once.
                    let aht20_wanted = only.as_deref().is_none_or(|name| name == "aht20");
                    match aht20_wanted {
                        true => match aht20::start(&mut bus) {
                            None => {
                                let after = AfterAht20::Probe { answers, reply };
                                waiting = Some(Waiting { after, started_us: lines::now_us() });
                                // A run's next measurement two reads of the room's air on.
                                room_reads_since_aht20 = 0;
                            }
                            Some(problem) => {
                                readings::lock().bus_parts.aht20.fails(&problem);
                                answers.push(ProbeAnswer::plain("aht20", Some(problem)));
                                let _ = reply.send(answers);
                            }
                        },
                        false => {
                            let _ = reply.send(answers);
                        }
                    }
                }
                Ok(Request::Scan { reply }) => {
                    let found: Vec<u8> = (0x08..=0x77).filter(|&address| bus.answers(address)).collect();
                    let _ = reply.send(found);
                }
                // Not begun once a window or an experiment holds the AHT20:
                // the part is well, so its health stays as it was. A guard
                // on an arm that binds `reply` by move is allowed, as the
                // guard does not use it.
                Ok(Request::ReadAht20 { reply }) if aht20_held() => {
                    let _ = reply.send(Some(HELD_BEFORE_START.to_string()));
                }
                // The same first half as a probe's; the second publishes the
                // reading (`finish_aht20`).
                Ok(Request::ReadAht20 { reply }) => match aht20::start(&mut bus) {
                    // A run's next measurement two reads of the room's air on, as after its own:
                    // a `get` just before Start is not measured again within the second after.
                    None => {
                        waiting = Some(Waiting { after: AfterAht20::Read { reply }, started_us: lines::now_us() });
                        room_reads_since_aht20 = 0;
                    }
                    Some(problem) => {
                        readings::lock().bus_parts.aht20.fails(&problem);
                        let _ = reply.send(Some(problem));
                    }
                },
                Err(_) => {}
            }
        }

        std::thread::sleep(POLL);
    }
}

/// Look at the INA226's flag, and read a result that is ready.
///
/// **A result too soon after the last** means the INA226 reset itself and
/// runs at its defaults, one unaveraged conversion after another: it gets the
/// board's configuration back, and that result is dropped, not published as a
/// 67.7 ms mean.
fn read_ina226(bus: &mut Bus, now: i64, last_us: &mut Option<i64>, resumed: &mut bool) -> Result<(), String> {
    let ready = ina226::ready(bus).map_err(|error| error.to_string())?;
    if !ready {
        return Ok(());
    }
    let (bus_raw, shunt_raw) = ina226::result(bus).map_err(|error| error.to_string())?;
    // Right after a resume the last result is from before the gap: no
    // cadence to judge, and this result's moment is not known.
    let stamped = !core::mem::take(resumed);
    let too_soon = stamped && last_us.is_some_and(|last| now - last < INA226_TOO_SOON_US);
    *last_us = Some(now);
    if too_soon && !ina226::configured(bus).map_err(|error| error.to_string())? {
        ina226::configure(bus).map_err(|error| error.to_string())?;
        readings::lock().i2c_error = true;
        lines::warning("i2c", "INA226 at 0x40 had lost its configuration: set again, its result dropped");
        return Ok(());
    }
    readings::lock().add_ina226(Ina226Result { time_us: now, bus_raw, shunt_raw, stamped });
    Ok(())
}

/// Bring a silent INA226 back: one still configured as the board left it
/// resumes at once, its results keeping their cadence; any other is reset and
/// configured.
fn resume_ina226(bus: &mut Bus) -> Result<ina226::Start, esp_idf_svc::sys::EspError> {
    match ina226::configured(bus) {
        Ok(true) => Ok(ina226::Start::Running),
        Ok(false) | Err(_) => ina226::start(bus),
    }
}

/// Read the BMP280's latest pressure, starting it first when it is not
/// running. A failure is kept in `problem`, its warning's words, for a probe
/// while it is not running.
fn read_bmp280(bus: &mut Bus, device: &mut Option<Bmp280>, health: &mut Health, warned: &mut bool, problem: &mut Option<String>, now: i64) {
    if device.is_none() {
        if now < health.retry_at_us {
            return;
        }
        let failure = match Bmp280::start(bus) {
            Ok(bmp280::Start::Running(started)) => {
                *device = Some(started);
                None
            }
            Ok(bmp280::Start::WrongPart { address, chip }) => {
                Some(format!("no BMP280 at 0x76 or 0x77: 0x{address:02X} answers chip id 0x{chip:02X}"))
            }
            Err(error) => Some(format!("BMP280 not answering at 0x76 or 0x77: {error}")),
        };
        if let Some(text) = failure {
            health.retry_at_us = now + RETRY_US;
            readings::lock().bus_parts.bmp280.fails(&text);
            note_failure(warned, "room_silent", &text);
            *problem = Some(text);
            return;
        }
    }
    let Some(running) = device.as_ref() else {
        return;
    };
    let address = running.address();
    match running.read(bus) {
        Ok(Some(measured)) => {
            health.answering = true;
            *warned = false;
            let mut shared = readings::lock();
            // The pressure as the driver compensated it, with the die's own temperature; that
            // temperature kept as measured, and made the room's with its offset in readings.rs
            // alone, the room's while the SHT45 does not answer.
            shared.room.bmp280_read(measured.pressure_pa, measured.temperature_c, lines::now_us());
            shared.bus_parts.bmp280.answers();
            shared.bus_parts.bmp280_address = Some(address);
        }
        // No measurement yet, just after its start.
        Ok(None) => {}
        Err(error) => {
            *device = None;
            health.answering = false;
            health.retry_at_us = now + RETRY_US;
            let text = format!("BMP280 at 0x{address:02X}: {error}");
            {
                let mut shared = readings::lock();
                // Its readings go, and a room's temperature that was its own with them.
                shared.room.bmp280_lost();
                shared.i2c_error = true;
                shared.bus_parts.bmp280.fails(&text);
            }
            note_failure(warned, "room_silent", &text);
            *problem = Some(text);
        }
    }
}

/// The SHT45 failed: its readings go, the room's humidity with them and the
/// room's temperature to the BMP280's, and a warning is said once.
fn sht45_failed(health: &mut Health, warned: &mut bool, problem: &str) {
    health.answering = false;
    {
        let mut shared = readings::lock();
        shared.room.sht45_lost();
        shared.i2c_error = true;
        shared.bus_parts.sht45.fails(problem);
    }
    note_failure(warned, "room_silent", problem);
}

/// Say a part's failure once, until it answers again.
fn note_failure(warned: &mut bool, code: &str, problem: &str) {
    if *warned {
        return;
    }
    *warned = true;
    lines::warning(code, problem);
}

/// Probe the bus's parts, all or the one named, but the AHT20, whose
/// measurement takes 80 ms: the bus's owner starts it after these and adds
/// its answer once it is read ([`finish_aht20`]). `bmp280_problem` is why
/// the BMP280 is not running, `None` before its first start. The BMP280's and
/// the SHT45's answers carry the reading their self-test took, as a line's
/// fields; the INA226's self-test reads its identity and its configuration,
/// no result.
fn probe(bus: &mut Bus, bmp280: &Option<Bmp280>, bmp280_problem: Option<&str>, only: Option<&str>) -> Vec<ProbeAnswer> {
    let mut answers = Vec::new();
    for name in BUS_PARTS {
        if only.is_some_and(|wanted| wanted != name) {
            continue;
        }
        let answer = match name {
            "ina226" => ProbeAnswer::plain(name, ina226::probe(bus)),
            "bmp280" => match (bmp280, bmp280_problem) {
                (Some(device), _) => {
                    let (problem, measured) = device.probe(bus);
                    let reading = match measured {
                        Some(measured) => {
                            format!("pressure_pa={:.1} temperature_c={:.2}", measured.pressure_pa, measured.temperature_c)
                        }
                        None => String::new(),
                    };
                    ProbeAnswer { part: name, problem, reading }
                }
                // Started at the first room read, 200 ms after boot.
                (None, None) => ProbeAnswer::plain(name, Some("not started yet: probe again in a second".to_string())),
                (None, Some(problem)) => ProbeAnswer::plain(name, Some(format!("not running, tried again each second: {problem}"))),
            },
            "sht45" => {
                // The SHT45's own reading, before any offset: the self-test's.
                let (problem, measured) = sht45::probe(bus);
                let reading = match measured {
                    Some((temperature_c, humidity_percent)) => {
                        format!("temperature_c={temperature_c:.2} humidity_percent={humidity_percent:.2}")
                    }
                    None => String::new(),
                };
                ProbeAnswer { part: name, problem, reading }
            }
            // Its measurement is started by the bus's owner after these.
            "aht20" => continue,
            // A part named in BUS_PARTS with no arm here: said, so that a
            // probe never passes over it in silence.
            _ => ProbeAnswer::plain(name, Some(format!("no self-test for {name} on this bus"))),
        };
        answers.push(answer);
    }
    answers
}

/// **The AHT20's measurement, once it is due**, for a probe, a read or a run:
/// its seven bytes read, a reading published and counted
/// ([`readings::Readings::aht20_read`]) -- a probe's or a read's whatever the
/// verdict, a run's only when its self-test passed it -- the self-test's
/// verdict made the part's health, and the answer sent -- a probe's with the
/// others' and the verdict ([`aht20::Fetched`]), a read's as `None`, or why
/// there is no reading; a run's has none to send. The
/// measurement comes back, still waiting, while it is not due or the part
/// still measures, until [`aht20::MEASURE_LIMIT_US`] makes that its problem;
/// a read's is left unread once [`hold_aht20`] holds the part.
fn finish_aht20(bus: &mut Bus, waiting: Waiting, now: i64) -> Option<Waiting> {
    let since_us = now - waiting.started_us;
    if since_us < aht20::MEASURE_US {
        return Some(waiting);
    }
    // A read for `sensor` whose window began meanwhile: its result left in
    // the part, unread, and its health as it was. A probe's goes on, as a
    // probe is not held back by a window (console.rs), and so does a run's,
    // which the hold is not for.
    if aht20_held() {
        if let AfterAht20::Read { reply } = &waiting.after {
            let _ = reply.send(Some(HELD_BEFORE_FETCH.to_string()));
            return None;
        }
    }
    // The verdict, and the reading when the bytes hold one: a frame whose CRC
    // is good, whatever its temperature, which the verdict judges. `answered`:
    // the seven bytes came, so the part is there, whatever they say.
    let (verdict, reading, answered) = match aht20::fetch(bus) {
        Ok(bytes) => {
            let reading = match aht20_frame::decode(&bytes) {
                aht20_frame::Frame::Air { temperature_c, humidity_percent } => Some((temperature_c, humidity_percent)),
                _ => None,
            };
            match aht20_frame::judge(&bytes) {
                aht20::Fetched::Measuring if since_us < aht20::MEASURE_LIMIT_US => return Some(waiting),
                aht20::Fetched::Measuring => (Some(format!("still measuring {} ms after its start", aht20::MEASURE_LIMIT_US / 1000)), None, true),
                aht20::Fetched::Done(problem) => (problem, reading, true),
            }
        }
        Err(problem) => (Some(problem), None, false),
    };
    // **What is published**: a probe's or a read's reading whatever the
    // verdict, a reading outside what a bench can have shown beside the
    // verdict's words, as `probe` gives both; a run's only when the self-test
    // passed it, as every reading published is counted into the run's windows
    // (sequencer.rs), where one -50 C frame would move a mean by degrees. The
    // part's health below says why a run's was left out.
    let published = match (&waiting.after, &verdict) {
        (AfterAht20::Run, Some(_)) => None,
        _ => reading,
    };
    {
        let mut shared = readings::lock();
        // Kept as measured, and made the room's with its offset (readings.rs).
        if let Some((temperature_c, humidity_percent)) = published {
            shared.aht20_read(lines::now_us(), temperature_c, humidity_percent);
        }
        // **Its health is the self-test's verdict**, the same for a read as
        // for a probe: well, or failed with the verdict's words, which
        // `sensor` shows as `state=failed`; a part that sent its bytes was
        // found, whatever they held.
        let health = &mut shared.bus_parts.aht20;
        match (&verdict, answered) {
            (None, _) => health.answers(),
            (Some(problem), true) => health.found_failing(problem),
            (Some(problem), false) => health.fails(problem),
        }
    }
    // A console that stopped waiting is no reason to stop the bus.
    match waiting.after {
        AfterAht20::Probe { mut answers, reply } => {
            let reading = match reading {
                Some((temperature_c, humidity_percent)) => {
                    format!("temperature_c={temperature_c:.2} humidity_percent={humidity_percent:.2}")
                }
                None => String::new(),
            };
            answers.push(ProbeAnswer { part: "aht20", problem: verdict, reading });
            let _ = reply.send(answers);
        }
        // `None` once a reading is published, whatever the verdict: that is in
        // the part's health, which the `get` line shows as its state and its
        // words, beside the reading; else why no reading came.
        AfterAht20::Read { reply } => {
            let answer = match reading {
                Some(_) => None,
                None => match verdict {
                    Some(problem) => Some(problem),
                    None => Some("no reading in its frame".to_string()),
                },
            };
            let _ = reply.send(answer);
        }
        // Published above for the run's windows when its self-test passed it; its
        // verdict in the part's health either way.
        AfterAht20::Run => {}
    }
    None
}

/// **A run's AHT20 measurement begun** ([`aht20::begin`]): waiting to be read [`aht20::MEASURE_US`]
/// on, or `None` -- the part initialising, to be measured at the next turn, or not answering,
/// which goes to its health as a read's failure does, with no warning: its columns are empty
/// then, and `sensor command=list` says why.
fn begin_run_aht20(bus: &mut Bus) -> Option<Waiting> {
    match aht20::begin(bus) {
        aht20::Begun::Measuring => Some(Waiting { after: AfterAht20::Run, started_us: lines::now_us() }),
        aht20::Begun::Initialising => None,
        aht20::Begun::Problem(problem) => {
            readings::lock().bus_parts.aht20.fails(&problem);
            None
        }
    }
}
