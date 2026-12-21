//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The sensor threads: the internal I2C bus's owner, which runs the INA226
//! and the room's air and answers probes of them and of the AHT20, and the
//! ESC telemetry pad's reader. Both publish into [`crate::readings`].
//!
//! **The AHT20 is probed, never read for the room**: under the display's
//! stand it reads the electronics' warm air, so the room's temperature and
//! humidity are the SHT45's alone, and without the SHT45 they are missing,
//! as the `room_silent` warning says, never the AHT20's in their place
//! ([`crate::drivers::aht20`]). An experiment's config.json relies on it:
//! its `room_sensors` names the SHT45 whenever a temperature is present
//! (sequencer.rs).
//!
//! **One thread owns the bus**, so no two transfers ever overlap and no lock
//! is held across one; a probe asked from the console comes to it as a
//! message and its answer goes back the same way. The thread makes the bus
//! itself, pinned to the one core, as the master driver needs
//! ([`crate::drivers::bus`], "Made on its owner's thread, pinned to one
//! core").

use std::time::Duration;

use esp_idf_svc::hal::cpu::Core;
use esp_idf_svc::hal::gpio::{InputPin, OutputPin};
use esp_idf_svc::hal::i2c::I2c;
use esp_idf_svc::sys::EspError;

use crate::channels::{self, Receiver, Sender};
use crate::drivers::bmp280::{self, Bmp280};
use crate::drivers::bmp280_search;
use crate::drivers::bus::{self, Bus, Owner};
use crate::drivers::esc_telemetry::{EscTelemetry, Received};
use crate::drivers::{aht20, ina226, sht45};
use crate::lines;
use crate::readings::{self, EscPacket, Ina226Result};

/// The parts on the internal bus, by the names `probe` takes. The AHT20
/// last: its answer comes 80 ms after the others', its measurement's time.
pub const BUS_PARTS: [&str; 4] = ["ina226", "bmp280", "sht45", "aht20"];

/// What the console asks of the bus's owner; the answer goes back on `reply`.
pub enum Request {
    /// The bus's parts' self-tests, one by name or all: a problem, or `None`,
    /// for each.
    Probe {
        only: Option<String>,
        reply: Sender<Vec<(&'static str, Option<String>)>>,
    },
    /// Every address from 0x08 to 0x77 that acknowledges.
    Scan { reply: Sender<Vec<u8>> },
}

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

/// The bus's owner thread: under the main loop, which outranks it, and the
/// DShot line and the microphones; at
/// the threads' default priority, 5, under the main loop's 6, and with the
/// 10 KB of stack it always had. Its transfers wait on the bus asleep, so it
/// takes little of the core.
const OWNER: Owner = Owner { name: c"sensors", core: Core::Core0, priority: 5, stack_bytes: 10 * 1024 };

/// **Start the bus's owner** on I2C0 and its two pins; the sender takes probe
/// requests to it.
///
/// The controller and the pins are taken as the proof that nothing else owns
/// them ([`bus::Wiring::claim`]); the owner's thread then makes the internal
/// bus itself ([`bus::spawn_owner`]), and this waits for it to say whether
/// the bus started.
pub fn spawn_bus<Controller: I2c>(
    controller: Controller,
    sda: impl InputPin + OutputPin,
    scl: impl InputPin + OutputPin,
) -> Result<Sender<Request>, EspError> {
    bus::INTERNAL.claim(controller, sda, scl)?;
    let (requests, incoming) = channels::channel();
    // `move` hands `incoming` to the closure, which the thread calls with
    // the bus once it has made it.
    bus::spawn_owner(&bus::INTERNAL, &OWNER, move |bus| run_bus(bus, incoming))?;
    Ok(requests)
}

/// Start the ESC telemetry pad's reader.
pub fn spawn_esc_telemetry(mut pad: EscTelemetry) {
    std::thread::Builder::new()
        .name("esc_telemetry".into())
        .stack_size(6 * 1024)
        .spawn(move || loop {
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

/// **A probe waiting for the AHT20's measurement**: the other parts'
/// answers, already found, the console's channel for the whole, and when the
/// measurement started.
struct Waiting {
    answers: Vec<(&'static str, Option<String>)>,
    reply: Sender<Vec<(&'static str, Option<String>)>>,
    started_us: i64,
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

    // Each part reset by its own command, never by a general call, which
    // would clear the INA226's calibration (pinmap.md).
    if let Err(error) = sht45::reset(&mut bus) {
        note_failure(&mut sht45_warned, "room_silent", &format!("SHT45 at 0x44 not answering: {error}"));
    }
    if let Err(error) = aht20::reset(&mut bus) {
        lines::warning("i2c", &format!("AHT20 at 0x38 not answering: {error}"));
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
                        {
                            // Its last second is not the supply now.
                            let mut shared = readings::lock();
                            shared.ina226_answering = false;
                            shared.ina226_second.clear();
                        }
                        note_failure(&mut ina226_warned, "i2c", &format!("INA226 at 0x40: {problem}"));
                    }
                }
            },
            false if now >= ina226_health.retry_at_us => match resume_ina226(&mut bus) {
                Ok(ina226::Start::Running) => {
                    ina226_health.answering = true;
                    ina226_resumed = true;
                    ina226_failures = 0;
                    ina226_warned = false;
                    readings::lock().ina226_answering = true;
                }
                Ok(ina226::Start::WrongPart(manufacturer)) => {
                    ina226_health.retry_at_us = now + RETRY_US;
                    note_failure(&mut ina226_warned, "i2c", &format!("0x40 answers manufacturer 0x{manufacturer:04X}, not an INA226"));
                }
                Err(error) => {
                    ina226_health.retry_at_us = now + INA226_RETRY_US;
                    note_failure(&mut ina226_warned, "i2c", &format!("INA226 at 0x40 not answering: {error}"));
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
        }
        if let Some(at) = sht45_fetch_at_us {
            if now >= at {
                sht45_fetch_at_us = None;
                match sht45::fetch(&mut bus) {
                    Ok(sht45::Fetched::Air { temperature_c, humidity_percent }) => {
                        sht45_health.answering = true;
                        sht45_warned = false;
                        let mut shared = readings::lock();
                        shared.room.temperature_c = Some(temperature_c);
                        shared.room.humidity_percent = Some(humidity_percent);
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

        // A waiting probe's last answer, the AHT20's, once its measurement
        // is due. `take` empties `waiting` and hands over what it held;
        // `finish_probe` gives it back while the part still measures.
        if let Some(pending) = waiting.take() {
            waiting = finish_probe(&mut bus, pending, now);
        }

        // A probe, between measurements: never while the SHT45's is pending,
        // nor while a probe waits for the AHT20's.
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
                            None => waiting = Some(Waiting { answers, reply, started_us: lines::now_us() }),
                            Some(problem) => {
                                answers.push(("aht20", Some(problem)));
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
        Ok(Some(pressure_pa)) => {
            health.answering = true;
            *warned = false;
            readings::lock().room.pressure_pa = Some(pressure_pa);
        }
        // No measurement yet, just after its start.
        Ok(None) => {}
        Err(error) => {
            *device = None;
            health.answering = false;
            health.retry_at_us = now + RETRY_US;
            readings::lock().room.pressure_pa = None;
            readings::lock().i2c_error = true;
            let text = format!("BMP280 at 0x{address:02X}: {error}");
            note_failure(warned, "room_silent", &text);
            *problem = Some(text);
        }
    }
}

/// The SHT45 failed: its readings go, and a warning is said once.
fn sht45_failed(health: &mut Health, warned: &mut bool, problem: &str) {
    health.answering = false;
    {
        let mut shared = readings::lock();
        shared.room.temperature_c = None;
        shared.room.humidity_percent = None;
        shared.i2c_error = true;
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
/// its answer once it is read ([`finish_probe`]). `bmp280_problem` is why
/// the BMP280 is not running, `None` before its first start.
fn probe(bus: &mut Bus, bmp280: &Option<Bmp280>, bmp280_problem: Option<&str>, only: Option<&str>) -> Vec<(&'static str, Option<String>)> {
    let mut answers = Vec::new();
    for name in BUS_PARTS {
        if only.is_some_and(|wanted| wanted != name) {
            continue;
        }
        let problem = match name {
            "ina226" => ina226::probe(bus),
            "bmp280" => match (bmp280, bmp280_problem) {
                (Some(device), _) => device.probe(bus),
                // Started at the first room read, 200 ms after boot.
                (None, None) => Some("not started yet: probe again in a second".to_string()),
                (None, Some(problem)) => Some(format!("not running, tried again each second: {problem}")),
            },
            "sht45" => sht45::probe(bus),
            // Its measurement is started by the bus's owner after these.
            "aht20" => continue,
            // A part named in BUS_PARTS with no arm here: said, so that a
            // probe never passes over it in silence.
            _ => Some(format!("no self-test for {name} on this bus")),
        };
        answers.push((name, problem));
    }
    answers
}

/// **A waiting probe's AHT20, once its measurement is due**: its answer
/// added and the whole sent to the console. The probe comes back, still
/// waiting, while the measurement is not due or the part still measures,
/// until [`aht20::MEASURE_LIMIT_US`] makes that its problem.
fn finish_probe(bus: &mut Bus, waiting: Waiting, now: i64) -> Option<Waiting> {
    let since_us = now - waiting.started_us;
    if since_us < aht20::MEASURE_US {
        return Some(waiting);
    }
    let problem = match aht20::fetch(bus) {
        aht20::Fetched::Done(problem) => problem,
        aht20::Fetched::Measuring if since_us < aht20::MEASURE_LIMIT_US => return Some(waiting),
        aht20::Fetched::Measuring => Some(format!("still measuring {} ms after its start", aht20::MEASURE_LIMIT_US / 1000)),
    };
    // The struct taken apart into its fields: `answers` and `reply` move
    // out, and `..` lets go of the rest.
    let Waiting { mut answers, reply, .. } = waiting;
    answers.push(("aht20", problem));
    // A console that stopped waiting is no reason to stop the bus.
    let _ = reply.send(answers);
    None
}
