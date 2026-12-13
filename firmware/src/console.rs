//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The USB console's commands and lines (doc/protocol.md, "Console and
//! scripting"): the command table, read and dispatched by garden's
//! `terminal`, and the `telemetry` and `status` lines.
//!
//! **One reply per command**: `ok <command> ...` or `error <command> code=...
//! text=...`, after any `item` lines. `arm` and `probe` answer a little later,
//! from [`Stand::pass`]: arming takes `arm_ms`, and a probe of the bus's parts
//! runs on the bus's own thread.

use core::sync::atomic::Ordering;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::time::Instant;

use terminal::Command;

use crate::config::{self, Config};
use crate::display::{self, IdleShown, Shown};
use crate::files;
use crate::drivers::card::{self, Card};
use crate::drivers::dshot::{self, LINE};
use crate::drivers::esc_telemetry;
use crate::drivers::microphone::Microphone;
use crate::lines::{self, Fixed, Maybe};
use crate::motor::{Control, Inputs, Motor, State};
use crate::parameters::Parameters;
use crate::readings::{self, EscPacket, Ina226Result};
use crate::recorder::{self, Recorder};
use crate::sensors::{self as bus_owner, Request, BUS_PARTS};

/// The console's protocol version, in `boot` and `hello`.
pub const PROTOCOL: u32 = 1;

/// Every part `probe` knows besides the bus's: the ESC's two and the display.
const ESC_PARTS: [&str; 3] = ["esc", "esc_telemetry", "display"];

/// A `restart` is waiting for the card's work to end: a running card test
/// stops for it, and no new card work starts.
static RESTART_PENDING: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// The card's name for `probe`, beside the bus's parts and the ESC's.
const CARD_PART: &str = "card";

/// The flags a line gathers over its interval (protocol.md, the flags row).
#[derive(Default, Clone, Copy)]
struct Flags {
    throttle_limited: bool,
    above_9v: bool,
    near_speed_cap: bool,
    heartbeat_late: bool,
    i2c_error: bool,
    /// Frames lost on a microphone's bus (protocol.md, the flags row).
    audio_overrun: bool,
}

impl Flags {
    fn merge(&mut self, other: Flags) {
        self.throttle_limited |= other.throttle_limited;
        self.above_9v |= other.above_9v;
        self.near_speed_cap |= other.near_speed_cap;
        self.heartbeat_late |= other.heartbeat_late;
        self.i2c_error |= other.i2c_error;
        self.audio_overrun |= other.audio_overrun;
    }

    /// The words, separated by commas, or `-` for none.
    fn words(&self) -> String {
        let named = [
            (self.throttle_limited, "throttle_limited"),
            (self.above_9v, "above_9v"),
            (self.near_speed_cap, "near_speed_cap"),
            (self.heartbeat_late, "heartbeat_late"),
            (self.i2c_error, "i2c_error"),
            (self.audio_overrun, "audio_overrun"),
        ];
        let words: Vec<&str> = named.iter().filter(|(set, _)| *set).map(|(_, word)| *word).collect();
        match words.is_empty() {
            true => "-".to_string(),
            false => words.join(","),
        }
    }
}

/// One status interval's means and flags, as its line prints them.
#[derive(Clone, Copy, Default)]
struct StatusValues {
    current_ma: Option<i64>,
    power_mw: Option<i64>,
    rpm: Option<i64>,
    flags: Flags,
}

/// A `probe` waiting for the bus's thread, and for the card's when the card
/// was asked.
struct ProbeWaiting {
    answers: Receiver<Vec<(&'static str, Option<String>)>>,
    /// The bus's answers, kept once they are in.
    bus_answers: Option<Vec<(&'static str, Option<String>)>>,
    /// The ESC's parts, answered here when the probe was asked.
    esc_answers: Vec<(&'static str, Option<String>)>,
    /// The channel the card's answer comes on, when the card was asked, and
    /// the answer once it is in.
    card: Option<Receiver<Option<String>>>,
    card_answer: Option<Option<String>>,
    asked_us: i64,
}

/// A `scan` waiting for the bus's thread.
struct ScanWaiting {
    addresses: Receiver<Vec<u8>>,
    asked_us: i64,
}

/// Everything the console and the main loop share: the commands' context.
pub struct Stand {
    pub parameters: Parameters,
    pub motor: Motor,
    probes: Sender<Request>,
    probe_waiting: Option<ProbeWaiting>,
    scan_waiting: Option<ScanWaiting>,
    /// The microphones' handles, `record`'s recordings and their files.
    recorder: Recorder,
    show_telemetry: bool,
    show_status: bool,
    /// When the console last sent a line; its longest silence; when it first spoke.
    console_line_us: i64,
    console_longest_gap_ms: i64,
    console_since_us: Option<i64>,
    /// The wall clock: Unix milliseconds at boot, and the minutes east of UTC.
    wall: Option<(i64, i32)>,
    telemetry_sequence: u32,
    status_sequence: u32,
    next_telemetry_us: i64,
    next_status_us: i64,
    /// Replies counted at the last telemetry line.
    good_at_line: u32,
    bad_at_line: u32,
    /// The INA226 result and the ESC packet already printed in a telemetry line.
    ina226_printed: u32,
    esc_printed: u32,
    /// The status interval's sums: current, power, speed.
    current_sum_ma: f32,
    power_sum_mw: f32,
    electrical_sum: f32,
    samples: u32,
    rpm_passes: u32,
    status_ina226_seen: u32,
    /// The last closed status interval: `status` prints it.
    last_status: Option<StatusValues>,
    /// Since when frames go to the ESC, for the telemetry pad's checks.
    sending_since_us: Option<i64>,
    telemetry_flags: Flags,
    status_flags: Flags,
    /// The ESC's packets: when one last came, and the bad ones a second ago.
    esc_count_seen: u32,
    esc_last_packet_us: Option<i64>,
    esc_bad_seen: u32,
    esc_bad_last_second: u32,
    next_second_us: i64,
    telemetry_silent_warned: bool,
    bad_replies_warned: bool,
    restart_at_us: Option<i64>,
    /// When the next picture is due, and until when the test bars stay.
    next_screen_us: i64,
    screen_test_until_us: Option<i64>,
    /// The card's thread, where every card job runs; `None` if it did not start.
    card_jobs: Option<card::Jobs>,
    /// The card as its thread last published it, and the publication's count.
    card: card::Status,
    card_changes_seen: u32,
    /// The state the last `card` line gave: another line when it changes.
    card_state_said: Option<card::State>,
    /// Whether `card_low` has been said for this stretch under 1 GB free.
    card_low_warned: bool,
    /// The device's config.json as read at boot, for `kv_source` and the
    /// charger's currents; empty without one.
    config: Config,
    /// Whether config.json was read at boot, for the screen's check.
    config_read: bool,
    /// The boot job's reading of config.json, until it comes; `None` in it
    /// means no card.
    config_waiting: Option<Receiver<Option<config::Loaded>>>,
    /// Whether the mounted card's config.json has been read since its mount,
    /// whatever it held: `save` waits for it, so it can never write the
    /// built-in defaults over a file it has not read.
    config_settled: bool,
    /// The kept parameters a client has `set` since boot: config.json read
    /// late does not undo them.
    set_since_boot: Vec<String>,
    /// `restart` answered, waiting for the recorder and the card's jobs.
    restart_pending: bool,
}

impl Stand {
    pub fn new(probes: Sender<Request>, card_jobs: Option<card::Jobs>, microphones: [Option<Microphone>; 3]) -> Stand {
        // The boot job: the card's thread runs it as soon as its mount has
        // ended, and the answer is taken in a pass (Stand::take_config).
        let config_waiting = match card_jobs.as_ref() {
            Some(jobs) => {
                let (reply, waiting) = mpsc::channel();
                let sent = jobs.send(move |card| {
                    // The main loop may have stopped listening: nothing to do then.
                    let _ = reply.send(read_config(card));
                });
                match sent {
                    true => Some(waiting),
                    false => None,
                }
            }
            None => None,
        };
        Stand {
            parameters: Parameters::new(),
            recorder: Recorder::new(microphones),
            motor: Motor::new(),
            probes,
            probe_waiting: None,
            scan_waiting: None,
            show_telemetry: false,
            show_status: false,
            console_line_us: 0,
            console_longest_gap_ms: 0,
            console_since_us: None,
            wall: None,
            telemetry_sequence: 0,
            status_sequence: 0,
            next_telemetry_us: 0,
            next_status_us: 0,
            good_at_line: 0,
            bad_at_line: 0,
            ina226_printed: 0,
            esc_printed: 0,
            current_sum_ma: 0.0,
            power_sum_mw: 0.0,
            electrical_sum: 0.0,
            samples: 0,
            rpm_passes: 0,
            status_ina226_seen: 0,
            last_status: None,
            sending_since_us: None,
            telemetry_flags: Flags::default(),
            status_flags: Flags::default(),
            esc_count_seen: 0,
            esc_last_packet_us: None,
            esc_bad_seen: 0,
            esc_bad_last_second: 0,
            next_second_us: 0,
            telemetry_silent_warned: false,
            bad_replies_warned: false,
            restart_at_us: None,
            next_screen_us: 0,
            screen_test_until_us: None,
            card_jobs,
            // The count before the status: see watch_card.
            card_changes_seen: card::changes(),
            card: card::status(),
            card_state_said: None,
            card_low_warned: false,
            config: Config::empty(),
            config_read: false,
            config_waiting,
            config_settled: false,
            set_since_boot: Vec::new(),
            restart_pending: false,
        }
    }

    /// A line from the console: dispatched through garden's table, with
    /// `help` and an unknown word answered in this protocol's words.
    pub fn line(&mut self, line: &str) {
        let now = lines::now_us();
        if let Some(since) = self.console_since_us {
            self.console_longest_gap_ms = self.console_longest_gap_ms.max((now - self.console_line_us) / 1000);
            let _ = since;
        } else {
            self.console_since_us = Some(now);
        }
        self.console_line_us = now;
        let word = line.split_whitespace().next().unwrap_or("");
        if word.is_empty() {
            return;
        }
        if word == "help" {
            for entry in COMMANDS.iter() {
                let text = match entry.usage.is_empty() {
                    true => entry.word.to_string(),
                    false => format!("{} {}", entry.word, entry.usage),
                };
                terminal::say!("item command text={text}");
            }
            lines::ok("help", "");
            return;
        }
        // garden's dispatch would take `?` for its own help; protocol.md has
        // no such command, so it is answered as unknown before dispatch.
        if word == "?" || !terminal::dispatch(line, self, &COMMANDS) {
            lines::error(word, "unknown_command", "no such command in this firmware");
        }
    }

    /// One pass of the main loop: the motor's rules, the lines, the warnings
    /// and the answers that were waiting.
    pub fn pass(&mut self) {
        let now = lines::now_us();
        let (inputs, room_i2c_error, esc, esc_count, esc_bad) = {
            let mut shared = readings::lock();
            let inputs = Inputs {
                now_us: now,
                ina226: shared.ina226,
                ina226_count: shared.ina226_count,
                supply_mv: shared.supply_mv(now),
                console_line_us: self.console_line_us,
            };
            let i2c_error = core::mem::take(&mut shared.i2c_error);
            (inputs, i2c_error, shared.esc, shared.esc_count, shared.esc_bad)
        };
        self.motor.pass(&mut self.parameters, &inputs);
        // When the frames began: the ESC's packets are not missing before it
        // has had a second of them.
        match (LINE.sending.load(Ordering::Relaxed), self.sending_since_us) {
            (true, None) => self.sending_since_us = Some(now),
            (false, Some(_)) => self.sending_since_us = None,
            _ => {}
        }

        // The ESC's packets: the age of the last, and the bad ones per second.
        if esc_count != self.esc_count_seen {
            self.esc_count_seen = esc_count;
            self.esc_last_packet_us = esc.map(|packet| packet.time_us);
            self.telemetry_silent_warned = false;
        }
        if now >= self.next_second_us {
            self.next_second_us = now + 1_000_000;
            self.esc_bad_last_second = esc_bad.wrapping_sub(self.esc_bad_seen);
            self.esc_bad_seen = esc_bad;
            self.second_warnings(now);
        }

        // The flags of this pass, into both lines' intervals.
        let rpm = Motor::rpm(&self.parameters);
        let mut flags = Flags {
            throttle_limited: self.motor.throttle_limited,
            above_9v: self.motor.supply_setting_v.is_some_and(|volts| volts > 9),
            near_speed_cap: self.parameters.speed_cap_rpm > 0
                && rpm.is_some_and(|rpm| rpm > 0.95 * self.parameters.speed_cap_rpm as f32),
            heartbeat_late: false,
            i2c_error: room_i2c_error,
            audio_overrun: false,
        };
        if self.motor.armed() {
            let silent_ms = (now - self.console_line_us) / 1000;
            flags.heartbeat_late = silent_ms > self.parameters.heartbeat_usb_ms as i64 / 2;
        }
        self.telemetry_flags.merge(flags);
        self.status_flags.merge(flags);

        // The status interval's sums.
        if inputs.ina226_count != self.status_ina226_seen {
            self.status_ina226_seen = inputs.ina226_count;
            if let Some(result) = inputs.ina226 {
                let current_ma = result.current_ma(self.parameters.shunt_milliohm);
                self.current_sum_ma += current_ma;
                self.power_sum_mw += result.bus_mv() * current_ma / 1000.0;
                self.samples += 1;
            }
        }
        if let Some(rpm) = rpm {
            self.electrical_sum += rpm;
            self.rpm_passes += 1;
        }

        // Once a telemetry period: ask the ESC for a packet, and the line.
        if now >= self.next_telemetry_us {
            self.next_telemetry_us = now + self.parameters.telemetry_period_ms as i64 * 1000;
            LINE.telemetry_request.store(true, Ordering::Release);
            self.telemetry_line(now, &inputs, esc, esc_count);
        }
        // The status interval closes every period, shown or not, so that
        // `status` reports a whole period, never everything since boot.
        if self.parameters.status_period_ms > 0 && now >= self.next_status_us {
            self.next_status_us = now + self.parameters.status_period_ms as i64 * 1000;
            let values = self.close_status_interval();
            self.last_status = Some(values);
            if self.show_status {
                self.status_line(now, &inputs, esc, values);
            }
        }

        self.watch_card();
        self.take_config();
        self.recorder.pass(now, self.card_jobs.as_ref());
        self.answer_probe(now);
        self.answer_scan(now);
        self.screen(now, &inputs);

        // A restart waiting: once the recorder is idle, sent as the card's
        // last job, so every job queued before it has closed its files.
        if self.restart_pending && self.restart_at_us.is_none() && self.recorder.idle() {
            let now = lines::now_us();
            match self.card_jobs.as_ref() {
                Some(jobs) => {
                    let sent = jobs.send(|card| {
                        let _ = card.unmount();
                        // A moment for the `ok restart` to reach the host.
                        std::thread::sleep(std::time::Duration::from_millis(100));
                        // SAFETY: restarts the chip; nothing after it runs.
                        unsafe { esp_idf_svc::sys::esp_restart() };
                    });
                    // If the card's thread never gets to it, restart anyway.
                    self.restart_at_us = Some(now + if sent { 10_000_000 } else { 100_000 });
                }
                None => self.restart_at_us = Some(now + 100_000),
            }
        }
        if let Some(at) = self.restart_at_us {
            if now >= at {
                // SAFETY: restarts the chip; nothing after it runs.
                unsafe { esp_idf_svc::sys::esp_restart() };
            }
        }
    }

    /// What the display shows: the logo for its first seconds, the test bars
    /// while asked for, then the idle screen, refreshed every status period
    /// (the display's thread sends only the bands that changed).
    fn screen(&mut self, now: i64, inputs: &Inputs) {
        if now < self.next_screen_us {
            return;
        }
        let period = self.parameters.status_period_ms.max(100) as i64 * 1000;
        self.next_screen_us = now + period;
        // Nothing drawn while a recording runs (protocol.md, "The screen").
        if self.recorder.recording() {
            display::show(Shown::Quiet);
            return;
        }
        if now < display::LOGO_SECONDS as i64 * 1_000_000 {
            display::show(Shown::Start);
            return;
        }
        if let Some(until) = self.screen_test_until_us {
            if now < until {
                display::show(Shown::Test);
                return;
            }
            self.screen_test_until_us = None;
        }
        let shared = readings::lock();
        // The boot checks, in protocol.md's order; a part this firmware does
        // not run yet is not found.
        let checks = vec![
            ("card", self.card.state == card::State::Mounted),
            ("config.json", self.config_read),
            ("HX711", false),
            ("INA226", shared.ina226_answering),
            ("SDP810", false),
            ("BMP280", shared.room.pressure_pa.is_some()),
            ("SHT45", shared.room.temperature_c.is_some()),
            ("QMI8658C", false),
            ("Wi-Fi", false),
        ];
        drop(shared);
        let clients = match self.console_since_us {
            Some(_) => ((now - self.console_line_us) / 1000 <= self.parameters.heartbeat_usb_ms as i64) as u32,
            None => 0,
        };
        let card_free_mb = card_free_mb(&self.card);
        display::show(Shown::Idle(IdleShown {
            supply_mv: inputs.supply_mv.map(|millivolts| millivolts.round() as u32),
            setting_v: self.motor.supply_setting_v,
            weighed_mass_g: None,
            card_free_mb,
            last_experiment: None,
            network: None,
            clients,
            address: None,
            checks,
        }));
    }

    /// The warnings decided once a second.
    fn second_warnings(&mut self, now: i64) {
        let sending = LINE.sending.load(Ordering::Relaxed);
        // No good telemetry packet for 1 s while frames go to the ESC,
        // counted from the later of the last packet and the frames' start.
        let silent = match self.sending_since_us {
            Some(since) if sending => now - self.esc_last_packet_us.unwrap_or(since).max(since) > 1_000_000,
            _ => false,
        };
        if silent && !self.telemetry_silent_warned {
            self.telemetry_silent_warned = true;
            lines::warning("esc_telemetry_silent", "no telemetry packet for 1 s: the lead on row 34, or its return");
        }
        if !sending {
            self.telemetry_silent_warned = false;
        }
        // Over 10 % of the ESC's replies failed in the last second.
        let good = LINE.good_last_second.load(Ordering::Relaxed);
        let bad = LINE.bad_last_second.load(Ordering::Relaxed);
        let failing = sending && good + bad > 0 && bad * 10 > good + bad;
        if failing && !self.bad_replies_warned {
            lines::warning("bad_replies", &format!("{bad} of {} replies failed in the last second", good + bad));
        }
        self.bad_replies_warned = failing;
        // Frames lost on a microphone's bus since the last second.
        if self.recorder.overruns() {
            self.telemetry_flags.audio_overrun = true;
            self.status_flags.audio_overrun = true;
        }
    }

    /// The `telemetry` line, if shown; the counts move on either way.
    fn telemetry_line(&mut self, now: i64, inputs: &Inputs, esc: Option<EscPacket>, esc_count: u32) {
        let good = LINE.good_replies.load(Ordering::Relaxed);
        let bad = LINE.bad_replies.load(Ordering::Relaxed);
        let good_replies = good.wrapping_sub(self.good_at_line);
        let bad_replies = bad.wrapping_sub(self.bad_at_line);
        self.good_at_line = good;
        self.bad_at_line = bad;
        let sum = LINE.electrical_rpm_sum.swap(0, Ordering::AcqRel);
        let count = LINE.electrical_rpm_count.swap(0, Ordering::AcqRel);
        let flags = core::mem::take(&mut self.telemetry_flags);
        // A sample is printed once, in the line after it was ready.
        let ina226: Option<Ina226Result> = match inputs.ina226_count != self.ina226_printed {
            true => inputs.ina226.filter(|result| result.stamped),
            false => None,
        };
        self.ina226_printed = inputs.ina226_count;
        let packet: Option<EscPacket> = match esc_count != self.esc_printed {
            true => esc,
            false => None,
        };
        self.esc_printed = esc_count;
        if !self.show_telemetry {
            return;
        }
        let speed = self.motor.control == Control::Speed && self.motor.state == State::Run;
        let electrical_rpm = match count {
            0 => None,
            count => Some(sum / count),
        };
        self.telemetry_sequence = self.telemetry_sequence.wrapping_add(1);
        terminal::say!(
            "telemetry sequence={} time_us={now} state={} target_rpm={} set_point_rpm={} throttle={} \
             good_replies={good_replies} bad_replies={bad_replies} electrical_rpm={} cell_time_us=- cell_raw=- \
             ina226_time_us={} ina226_bus_raw={} ina226_shunt_raw={} esc_time_us={} esc_temperature_c={} \
             esc_voltage_mv={} esc_current_ma={} wake_pa=- vibration_mg=- recording=- flags={}",
            self.telemetry_sequence,
            self.motor.state.name(),
            Maybe(speed.then_some(self.motor.target_rpm.round() as i64)),
            Maybe(speed.then_some(self.motor.set_point_rpm.round() as i64)),
            self.motor.throttle,
            Maybe(electrical_rpm),
            Maybe(ina226.map(|result| result.time_us)),
            Maybe(ina226.map(|result| result.bus_raw)),
            Maybe(ina226.map(|result| result.shunt_raw)),
            Maybe(packet.map(|packet| packet.time_us)),
            Maybe(packet.map(|packet| packet.temperature_c)),
            Maybe(packet.map(|packet| packet.voltage_mv)),
            Maybe(packet.map(|packet| packet.current_ma)),
            flags.words(),
        );
    }

    /// Close the running status interval: its means and flags, the sums
    /// begun again.
    fn close_status_interval(&mut self) -> StatusValues {
        let flags = core::mem::take(&mut self.status_flags);
        let (current_ma, power_mw) = match self.samples {
            0 => (None, None),
            samples => (
                Some((self.current_sum_ma / samples as f32).round() as i64),
                Some((self.power_sum_mw / samples as f32).round() as i64),
            ),
        };
        let rpm = match self.rpm_passes {
            0 => None,
            passes => Some((self.electrical_sum / passes as f32).round() as i64),
        };
        self.current_sum_ma = 0.0;
        self.power_sum_mw = 0.0;
        self.electrical_sum = 0.0;
        self.samples = 0;
        self.rpm_passes = 0;
        StatusValues { current_ma, power_mw, rpm, flags }
    }

    /// The `status` line, for a closed interval's values.
    fn status_line(&mut self, now: i64, inputs: &Inputs, esc: Option<EscPacket>, values: StatusValues) {
        let StatusValues { current_ma, power_mw, rpm, flags } = values;
        // The ESC's temperature from a packet of the last second only.
        let esc = esc.filter(|packet| now - packet.time_us <= 1_000_000);
        let supply_top_rpm = inputs
            .supply_mv
            .map(|millivolts| (self.parameters.kv * millivolts / 1000.0).round() as i64);
        let speed = self.motor.control == Control::Speed && self.motor.state == State::Run;
        let console_live = self.console_since_us.is_some()
            && (now - self.console_line_us) / 1000 <= self.parameters.heartbeat_usb_ms as i64;
        self.status_sequence = self.status_sequence.wrapping_add(1);
        terminal::say!(
            "status sequence={} time_us={now} clock={} supply_mv={} supply_setting_v={} supply_top_rpm={} \
             state={} experiment=- experiment_state=idle phase=- sweep=- sweeps=- leg=- point=- points=- \
             remaining_s=- target_rpm={} rpm={} throttle={} thrust_g=- current_ma={} power_mw={} \
             esc_temperature_c={} sound_top_dba={} sound_plane_dba={} sound_bottom_dba={} watch_rule=- \
             watch_percent=- clients={} flags={}",
            self.status_sequence,
            self.clock_text(now),
            Maybe(inputs.supply_mv.map(|millivolts| millivolts.round() as i64)),
            Maybe(self.motor.supply_setting_v),
            Maybe(supply_top_rpm),
            self.motor.state.name(),
            Maybe(speed.then_some(self.motor.target_rpm.round() as i64)),
            Maybe(rpm),
            self.motor.throttle,
            Maybe(current_ma),
            Maybe(power_mw),
            Maybe(esc.map(|packet| packet.temperature_c)),
            Fixed(self.recorder.level_db("top", &self.parameters.microphones), 1),
            Fixed(self.recorder.level_db("plane", &self.parameters.microphones), 1),
            Fixed(self.recorder.level_db("bottom", &self.parameters.microphones), 1),
            console_live as u32,
            flags.words(),
        );
    }

    /// The wall clock as ISO 8601 with its offset, or `-` before `time`.
    fn clock_text(&self, now: i64) -> String {
        let Some((unix_ms_at_boot, offset_min)) = self.wall else {
            return "-".to_string();
        };
        let local_s = (unix_ms_at_boot + now / 1000) / 1000 + offset_min as i64 * 60;
        let civil = clock::civil_from(local_s.max(0) as u32);
        let sign = match offset_min < 0 {
            true => '-',
            false => '+',
        };
        let offset = offset_min.unsigned_abs();
        format!(
            "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{sign}{:02}:{:02}",
            civil.year,
            civil.month,
            civil.day,
            civil.hour,
            civil.minute,
            civil.second,
            offset / 60,
            offset % 60
        )
    }

    /// Print a scan's answer once the bus's thread has given it.
    fn answer_scan(&mut self, now: i64) {
        let Some(waiting) = self.scan_waiting.as_ref() else {
            return;
        };
        let addresses = match waiting.addresses.try_recv() {
            Ok(addresses) => addresses,
            Err(TryRecvError::Empty) if now - waiting.asked_us < 3_000_000 => return,
            Err(_) => {
                self.scan_waiting = None;
                lines::error("scan", "busy", "the bus's thread did not answer");
                return;
            }
        };
        self.scan_waiting = None;
        for &address in &addresses {
            terminal::say!("item device address=0x{address:02X} part={}", bus_owner::part_at(address));
        }
        lines::ok("scan", &format!("devices={}", addresses.len()));
    }

    /// The card's status as its thread last published it: a `card` line when
    /// its state changes, and `card_low` once on falling under 1 GB free.
    fn watch_card(&mut self) {
        let changes = card::changes();
        if changes == self.card_changes_seen {
            return;
        }
        // The count first, then the status: a publication between the two
        // shows as a new count at the next pass, never as one missed.
        self.card_changes_seen = changes;
        self.card = card::status();
        // The first line once the boot's mount has ended, whatever it found
        // (protocol.md: after `boot`), then one at each change of state.
        if self.card.attempts > 0 && self.card_state_said != Some(self.card.state) {
            self.card_state_said = Some(self.card.state);
            card_line(&self.card);
        }
        let free_mb = self.card.free_mb();
        let low = match free_mb {
            Some(free_mb) => free_mb < card::LOW_FREE_MB,
            None => false,
        };
        if low && !self.card_low_warned {
            lines::warning("card_low", &format!("{} MB free on the card, under 1 GB", Maybe(free_mb)));
        }
        self.card_low_warned = low;
    }

    /// The boot job's reading of config.json, once it has come: the kept
    /// parameters set from it, and a `config` warning for what was not taken.
    fn take_config(&mut self) {
        let Some(waiting) = self.config_waiting.as_ref() else {
            return;
        };
        let loaded = match waiting.try_recv() {
            Ok(loaded) => loaded,
            Err(TryRecvError::Empty) => return,
            // The card's thread went without answering: as without a card.
            Err(TryRecvError::Disconnected) => None,
        };
        self.config_waiting = None;
        // A card answered, whatever its file held: `save` may now write.
        self.config_settled = loaded.is_some();
        match loaded {
            // No card: the `card` line says so, and the defaults stay.
            None => {}
            Some(config::Loaded::Missing) => {
                lines::warning("config", "no config.json on the card: the built-in defaults in use until save writes one");
            }
            Some(config::Loaded::Unreadable(why)) => {
                lines::warning("config", &format!("config.json unreadable, {why}: the built-in defaults in use"));
            }
            Some(config::Loaded::Read(read)) => {
                // Armed already, if a client was that quick: the parameters
                // that change only while disarmed are then refused, as `set`
                // refuses them.
                let problems = read.apply(&mut self.parameters, self.motor.armed(), &self.set_since_boot);
                if !problems.is_empty() {
                    lines::warning("config", &format!("config.json: {}; those keep their values", problems.join("; ")));
                }
                self.config = read;
                self.config_read = true;
            }
        }
    }

    /// Print a probe's answer once every part asked has answered: the bus's
    /// thread, and the card's when the card was asked. What has not come in
    /// 2 s is said so.
    fn answer_probe(&mut self, now: i64) {
        let Some(waiting) = self.probe_waiting.as_mut() else {
            return;
        };
        let late = now - waiting.asked_us >= 2_000_000;
        if waiting.bus_answers.is_none() {
            match waiting.answers.try_recv() {
                Ok(answers) => waiting.bus_answers = Some(answers),
                Err(TryRecvError::Empty) if !late => {}
                // No answer in 2 s, or the thread has gone: say so for its parts.
                Err(_) => {
                    let silent = BUS_PARTS.iter().map(|&name| (name, Some("the bus's thread did not answer".to_string())));
                    waiting.bus_answers = Some(silent.collect());
                }
            }
        }
        if waiting.card_answer.is_none() {
            if let Some(card_answers) = waiting.card.as_ref() {
                match card_answers.try_recv() {
                    Ok(answer) => waiting.card_answer = Some(answer),
                    Err(TryRecvError::Empty) if !late => {}
                    Err(_) => {
                        let text = "the card's thread did not answer in 2 s: a card test running?";
                        waiting.card_answer = Some(Some(text.to_string()));
                    }
                }
            }
        }
        let card_done = waiting.card.is_none() || waiting.card_answer.is_some();
        if waiting.bus_answers.is_none() || !card_done {
            return;
        }
        let Some(waiting) = self.probe_waiting.take() else {
            return;
        };
        let mut answers = waiting.bus_answers.unwrap_or_default();
        answers.extend(waiting.esc_answers);
        if let Some(answer) = waiting.card_answer {
            answers.push((CARD_PART, answer));
        }
        let mut problems = 0;
        for (name, problem) in answers {
            if let Some(text) = problem {
                problems += 1;
                terminal::say!("item probe part={name} text={text}");
            }
        }
        lines::ok("probe", &format!("problems={problems}"));
    }
}

// --- the commands -------------------------------------------------------------

/// The table garden's `terminal::dispatch` runs; `help` lists it.
static COMMANDS: [Command<Stand>; 21] = [
    command("arm", "", "zero throttle for arm_ms, armed if the ESC answers (USB)", arm),
    command("disarm", "", "no more frames: the ESC disarms (USB)", disarm),
    command("speed", "rpm=<target>", "the speed loop's target, through the ramps (USB)", speed),
    command("throttle", "value=<n>", "open-loop throttle, 0 to throttle_manual_max (USB)", throttle),
    command("record", "id=<n> duration_ms=<ms>", "the kept microphones for 100-30000 ms into manual/<id>_<position>.wav (USB)", record),
    command("stop", "", "stop the motor: zero throttle, it coasts", stop),
    command("probe", "[part]", "each part's self-test: only the problems are listed", probe),
    command("scan", "", "every address on the internal I2C bus that answers", scan),
    command("screen", "test", "colour bars on the display for 5 s: red, green, blue, white, black", screen_command),
    command("hello", "", "greet the board", hello),
    command("heartbeat", "", "keep the console live", heartbeat),
    command("time", "unix_ms=<n> utc_offset_min=<n>", "the wall time", time),
    command("status", "", "a status line now", status),
    command("show", "telemetry=on|off status=on|off", "which lines this console gets", show),
    command("get", "<name>", "a parameter or a reading", get),
    command("set", "<name>=<value> ...", "set parameters", set),
    command("save", "", "keep the parameters in config.json", save),
    command(
        "card",
        "status | test size_mb=<n> | eject | mount",
        "the card: its state; n MB written and read back, not while armed; unmount it; mount it again",
        card_command,
    ),
    command(
        "file",
        "list folder=<path> | get path=<path> | delete path=<path>",
        "the card's files: list a folder; send a file as file_data lines; delete a file or a folder",
        file_command,
    ),
    command("clients", "", "the live clients", clients),
    command("restart", "", "restart the board", restart),
];

/// A table entry: garden's `Command`, always enabled.
const fn command(word: &'static str, usage: &'static str, help: &'static str, run: fn(&mut Stand, &str)) -> Command<Stand> {
    Command { word, aliases: &[], usage, help, run, enabled: terminal::always::<Stand> }
}

/// The value of one `key=value` field, if the arguments hold it.
fn field<'a>(rest: &'a str, key: &str) -> Option<&'a str> {
    let fields = lines::fields(rest)?;
    fields.into_iter().find(|(name, _)| *name == key).map(|(_, value)| value)
}

fn arm(stand: &mut Stand, _rest: &str) {
    if stand.restart_pending {
        lines::error("arm", "busy", "a restart is waiting");
        return;
    }
    // The charger's current at the setting matched at rest, from config.json's
    // `charger_current_ma` (protocol.md, "The supply"); the parameter keeps its
    // value when the file has none for that setting.
    if let Some(setting_v) = stand.motor.supply_setting_v {
        if let Some(current_ma) = stand.config.charger_current_ma(setting_v) {
            if let Err((_, why)) = stand.parameters.set("charger_current_ma", &current_ma.to_string(), false) {
                lines::warning("config", &format!("charger_current_ma for {setting_v} V: {why}"));
            }
        }
    }
    let inputs = current_inputs(stand);
    match stand.motor.arm(&mut stand.parameters, &inputs) {
        // The answer comes when arming ends: Motor::pass.
        Ok(()) => {}
        Err((code, text)) => lines::error("arm", code, &text),
    }
}

fn disarm(stand: &mut Stand, _rest: &str) {
    stand.motor.disarm();
    lines::ok("disarm", "");
}

fn speed(stand: &mut Stand, rest: &str) {
    let parsed = field(rest, "rpm").and_then(|text| text.parse::<f32>().ok());
    let Some(target) = parsed.filter(|target| target.is_finite()) else {
        lines::error("speed", "syntax", "speed rpm=<target>");
        return;
    };
    match stand.motor.speed(target, &stand.parameters) {
        Ok(()) => lines::ok("speed", &format!("rpm={target:.0}")),
        Err((code, text)) => lines::error("speed", code, &text),
    }
}

fn throttle(stand: &mut Stand, rest: &str) {
    let Some(value) = field(rest, "value").and_then(|text| text.parse::<u16>().ok()) else {
        lines::error("throttle", "syntax", "throttle value=<n>");
        return;
    };
    match stand.motor.manual(value, &stand.parameters) {
        Ok(()) => lines::ok("throttle", &format!("value={value}")),
        Err((code, text)) => lines::error("throttle", code, &text),
    }
}

fn record(stand: &mut Stand, rest: &str) {
    let id = field(rest, "id").and_then(|text| text.parse::<u32>().ok());
    let duration_ms = field(rest, "duration_ms").and_then(|text| text.parse::<u32>().ok());
    let (Some(id), Some(duration_ms)) = (id, duration_ms) else {
        lines::error("record", "syntax", "record id=<n> duration_ms=<ms>");
        return;
    };
    if !(1..=65_535).contains(&id) {
        lines::error("record", "bad_argument", "the id is 1 to 65535");
        return;
    }
    if !(100..=30_000).contains(&duration_ms) {
        lines::error("record", "bad_argument", "duration_ms is 100 to 30000");
        return;
    }
    if stand.restart_pending {
        lines::error("record", "busy", "a restart is waiting");
        return;
    }
    // `Ok`: the card's thread looks for the files first; `ok record`, or
    // `exists`, comes with its answer (recorder::Recorder::pass).
    let jobs = stand.card_jobs.as_ref();
    let started = stand.recorder.start(id, duration_ms, &stand.parameters.microphones, lines::now_us(), jobs, &stand.card);
    if let Err((code, text)) = started {
        lines::error("record", code, &text);
    }
}

fn stop(stand: &mut Stand, _rest: &str) {
    stand.motor.stop("client", "usb", lines::now_us());
    lines::ok("stop", "");
}

fn probe(stand: &mut Stand, rest: &str) {
    let only = rest.split_whitespace().next().filter(|word| *word != "all").map(str::to_string);
    if let Some(name) = only.as_deref() {
        if !BUS_PARTS.contains(&name) && !ESC_PARTS.contains(&name) && name != CARD_PART && !recorder::PARTS.contains(&name) {
            let known = [BUS_PARTS.as_slice(), ESC_PARTS.as_slice(), &[CARD_PART], recorder::PARTS.as_slice()].concat().join(", ");
            lines::error("probe", "bad_argument", &format!("no part {name}: {known}"));
            return;
        }
    }
    if stand.probe_waiting.is_some() {
        lines::error("probe", "busy", "a probe is running");
        return;
    }
    // The ESC's two, from what the line and the pad have seen.
    let mut esc_answers = Vec::new();
    if only.as_deref().is_none_or(|name| name == "esc") {
        esc_answers.push(("esc", dshot::probe()));
    }
    if only.as_deref().is_none_or(|name| name == "esc_telemetry") {
        // Packets are asked for once the frames have gone for a second; their
        // age counts from the later of the last packet and the frames' start.
        let now = lines::now_us();
        let (asking, age_ms) = match stand.sending_since_us {
            Some(since) if now - since >= 1_000_000 => {
                let from = stand.esc_last_packet_us.unwrap_or(since).max(since);
                let age = ((now - from) / 1000) as u32;
                (true, stand.esc_last_packet_us.map(|_| age).or(Some(age)))
            }
            _ => (false, None),
        };
        esc_answers.push(("esc_telemetry", esc_telemetry::probe(asking, age_ms, stand.esc_bad_last_second)));
    }
    if only.as_deref().is_none_or(|name| name == "display") {
        esc_answers.push(("display", display::probe()));
    }
    for part in recorder::PARTS {
        if only.as_deref().is_none_or(|name| name == part) {
            esc_answers.push((part, recorder::probe(part)));
        }
    }
    // The bus's, on its own thread.
    let (reply, answers) = mpsc::channel();
    let bus_wanted = only.as_deref().is_none_or(|name| BUS_PARTS.contains(&name));
    match bus_wanted {
        true => {
            let request = Request::Probe { only: only.clone(), reply };
            if stand.probes.send(request).is_err() {
                lines::error("probe", "busy", "the bus's thread has gone");
                return;
            }
        }
        // Nothing to ask of the bus: an empty answer is ready at once.
        false => {
            let _ = reply.send(Vec::new());
        }
    }
    // The card's, on its own thread: mounted, answering, and a 512-byte file
    // written and read back (drivers::card::Card::probe).
    let mut card_answers = None;
    // While a recording holds the card, or its boot's mount (with its long
    // free-space scan) is not over, the card's thread is not asked.
    let card_held = stand.recorder.holds_card() || stand.card.attempts == 0;
    if card_held && only.as_deref().is_none_or(|name| name == CARD_PART) {
        let why = match stand.card.attempts {
            0 => "not checked yet: the card is still mounting",
            _ => "not checked while a recording runs",
        };
        esc_answers.push((CARD_PART, Some(why.to_string())));
    }
    if !card_held && only.as_deref().is_none_or(|name| name == CARD_PART) {
        let (reply, answer) = mpsc::channel();
        let sent = match stand.card_jobs.as_ref() {
            Some(jobs) => jobs.send(move |card| {
                let _ = reply.send(card.probe());
            }),
            None => false,
        };
        match sent {
            true => card_answers = Some(answer),
            false => esc_answers.push((CARD_PART, Some("the card's thread is not running".to_string()))),
        }
    }
    stand.probe_waiting = Some(ProbeWaiting {
        answers,
        bus_answers: None,
        esc_answers,
        card: card_answers,
        card_answer: None,
        asked_us: lines::now_us(),
    });
}

fn scan(stand: &mut Stand, _rest: &str) {
    if stand.scan_waiting.is_some() {
        lines::error("scan", "busy", "a scan is running");
        return;
    }
    let (reply, addresses) = mpsc::channel();
    if stand.probes.send(Request::Scan { reply }).is_err() {
        lines::error("scan", "busy", "the bus's thread has gone");
        return;
    }
    stand.scan_waiting = Some(ScanWaiting { addresses, asked_us: lines::now_us() });
}

fn screen_command(stand: &mut Stand, rest: &str) {
    if rest.trim() != "test" {
        lines::error("screen", "syntax", "screen test");
        return;
    }
    let now = lines::now_us();
    stand.screen_test_until_us = Some(now + 5_000_000);
    stand.next_screen_us = now;
    lines::ok("screen", "test");
}

fn hello(stand: &mut Stand, _rest: &str) {
    // Before the boot's mount has ended there is nothing true to say: the
    // card line comes from watch_card when it ends.
    if stand.card.attempts > 0 {
        card_line(&stand.card);
    }
    let firmware = env!("FIRMWARE_VERSION");
    lines::ok("hello", &format!("protocol={PROTOCOL} firmware={firmware} time_us={}", lines::now_us()));
}

fn heartbeat(_stand: &mut Stand, _rest: &str) {
    // No reply: the line itself is the sign of life, noted in Stand::line.
}

fn time(stand: &mut Stand, rest: &str) {
    let unix_ms = field(rest, "unix_ms").and_then(|text| text.parse::<i64>().ok());
    let offset_min = field(rest, "utc_offset_min").and_then(|text| text.parse::<i32>().ok());
    let (Some(unix_ms), Some(offset_min)) = (unix_ms, offset_min) else {
        lines::error("time", "syntax", "time unix_ms=<n> utc_offset_min=<n>");
        return;
    };
    let now = lines::now_us();
    stand.wall = Some((unix_ms - now / 1000, offset_min));
    machine::set_system_time((unix_ms / 1000) as u32);
    lines::ok("time", &format!("time_us={now}"));
}

fn status(stand: &mut Stand, _rest: &str) {
    let inputs = current_inputs(stand);
    let esc = readings::lock().esc;
    // The last closed interval; with status_period_ms at 0 there is none on
    // a timer, and the interval since the last `status` closes now.
    let values = match (stand.parameters.status_period_ms, stand.last_status) {
        (period, Some(values)) if period > 0 => values,
        _ => stand.close_status_interval(),
    };
    stand.status_line(lines::now_us(), &inputs, esc, values);
    lines::ok("status", "");
}

fn show(stand: &mut Stand, rest: &str) {
    let Some(fields) = lines::fields(rest) else {
        lines::error("show", "syntax", "show telemetry=on|off status=on|off");
        return;
    };
    let mut telemetry = stand.show_telemetry;
    let mut status = stand.show_status;
    for (key, value) in fields {
        let on = match value {
            "on" => true,
            "off" => false,
            _ => {
                lines::error("show", "bad_argument", &format!("{key} takes on or off"));
                return;
            }
        };
        match key {
            "telemetry" => telemetry = on,
            "status" => status = on,
            _ => {
                lines::error("show", "bad_argument", &format!("no line {key}"));
                return;
            }
        }
    }
    stand.show_telemetry = telemetry;
    stand.show_status = status;
    let word = |on: bool| match on {
        true => "on",
        false => "off",
    };
    lines::ok("show", &format!("telemetry={} status={}", word(telemetry), word(status)));
}

fn get(stand: &mut Stand, rest: &str) {
    let name = rest.trim();
    if name.is_empty() {
        lines::error("get", "syntax", "get <name>");
        return;
    }
    let value = match stand.parameters.get(name) {
        Some(value) => Some(value),
        None => reading(stand, name),
    };
    match value {
        Some(value) => lines::ok("get", &format!("{name}={value}")),
        None => lines::error("get", "bad_argument", &format!("no parameter or reading {name}")),
    }
}

/// The readings `get` answers (protocol.md, the Readings row).
fn reading(stand: &Stand, name: &str) -> Option<String> {
    let shared = readings::lock();
    let room = shared.room;
    let supply_mv = shared.supply_mv(lines::now_us());
    drop(shared);
    let text = match name {
        "supply_mv" => Maybe(supply_mv.map(|millivolts| millivolts.round() as i64)).to_string(),
        "supply_setting_v" => Maybe(stand.motor.supply_setting_v).to_string(),
        "supply_top_rpm" => {
            Maybe(supply_mv.map(|millivolts| (stand.parameters.kv * millivolts / 1000.0).round() as i64)).to_string()
        }
        "kv_source" => stand.config.kv_source(),
        "weighed_mass_g" => "-".to_string(),
        "room_pressure_pa" => Fixed(room.pressure_pa, 0).to_string(),
        "room_temperature_c" => Fixed(room.temperature_c, 2).to_string(),
        "room_humidity_percent" => Fixed(room.humidity_percent, 1).to_string(),
        "firmware" => env!("FIRMWARE_VERSION").to_string(),
        "uptime_s" => (lines::now_us() / 1_000_000).to_string(),
        "reset_reason" => restart::reset_reason_name().to_string(),
        "clock" => stand.clock_text(lines::now_us()),
        "card_free_mb" => Maybe(stand.card.free_mb()).to_string(),
        "experiment" => "-".to_string(),
        "experiment_state" => "idle".to_string(),
        _ => return None,
    };
    Some(text)
}

fn set(stand: &mut Stand, rest: &str) {
    let Some(fields) = lines::fields(rest) else {
        lines::error("set", "syntax", "set <name>=<value> ...");
        return;
    };
    if fields.is_empty() {
        lines::error("set", "syntax", "set <name>=<value> ...");
        return;
    }
    // All or none: tried on a copy, kept only if every one is accepted.
    let armed = stand.motor.armed();
    let mut trial = stand.parameters.clone();
    for (name, value) in &fields {
        if let Err((code, text)) = trial.set(name, value, armed) {
            lines::error("set", code, &text);
            return;
        }
    }
    stand.parameters = trial;
    for (name, _) in &fields {
        if !stand.set_since_boot.iter().any(|known| known == name) {
            stand.set_since_boot.push(name.to_string());
        }
    }
    let shown: Vec<String> = fields
        .iter()
        .map(|(name, _)| format!("{name}={}", stand.parameters.get(name).unwrap_or_default()))
        .collect();
    lines::ok("set", &shown.join(" "));
}

/// `save`: the kept parameters in use into config.json, on the card's thread
/// (config::save), every other member of the file kept.
fn save(stand: &mut Stand, _rest: &str) {
    if let Some(why) = card_busy(stand) {
        lines::error("save", "busy", why);
        return;
    }
    if stand.card.mounted && (stand.config_waiting.is_some() || !stand.config_settled) {
        lines::error("save", "busy", "config.json not read yet: a save now would write the defaults over it");
        return;
    }
    if !stand.card.mounted {
        lines::error("save", "no_card", "no card mounted: the parameters hold until a restart");
        return;
    }
    // The values in use now, copied: the job writes them on the card's thread.
    let parameters = stand.parameters.clone();
    let kv_source = stand.config.kv_source();
    send_card_job(stand, "save", "no_card", move |card| {
        if !card.mounted() {
            lines::error("save", "no_card", "no card mounted: the parameters hold until a restart");
            return;
        }
        let started = Instant::now();
        let saved = config::save(&parameters, &kv_source);
        let took = started.elapsed();
        if took > card::SLOW_WRITE {
            lines::warning("card_slow", &format!("config.json took {} ms to save", took.as_millis()));
        }
        match saved {
            Ok(saved) => {
                if saved.replaced_unreadable {
                    lines::warning("config", "config.json was unreadable: kept as config.json.bad, and a new one written");
                }
                lines::ok("save", "");
            }
            Err(problem) => lines::error("save", "card_error", &problem),
        }
    });
}

/// `card status`, `card test size_mb=<n>`, `card eject` and `card mount`
/// (protocol.md, "Commands"). `status` answers at once from what the card's
/// thread last published; the others run there, and their reply comes when
/// the work is done.
fn card_command(stand: &mut Stand, rest: &str) {
    let (action, arguments) = match rest.trim().split_once(' ') {
        Some((action, arguments)) => (action, arguments.trim()),
        None => (rest.trim(), ""),
    };
    if action != "status" {
        if let Some(why) = card_busy(stand) {
            lines::error("card", "busy", why);
            return;
        }
    }
    match action {
        "status" => card_status(stand),
        "test" => card_test(stand, arguments),
        "eject" => card_eject(stand),
        "mount" => card_mount(stand),
        _ => lines::error("card", "syntax", "card status | card test size_mb=<n> | card eject | card mount"),
    }
}

fn card_status(stand: &mut Stand) {
    let mounted = match stand.card.mounted {
        true => "yes",
        false => "no",
    };
    let total_mb = Maybe(stand.card.total_mb());
    let free_mb = Maybe(stand.card.free_mb());
    lines::ok("card", &format!("status mounted={mounted} total_mb={total_mb} free_mb={free_mb}"));
}

/// `card test size_mb=<n>`: n MB written and read back in 32 KB pieces; not
/// while armed, and stopped if the ESC is armed while it runs.
fn card_test(stand: &mut Stand, arguments: &str) {
    let size_mb = match field(arguments, "size_mb") {
        Some(text) => match text.parse::<u32>() {
            Ok(size_mb) if (1..=card::LARGEST_TEST_MB).contains(&size_mb) => size_mb,
            _ => 0,
        },
        None => 0,
    };
    if size_mb == 0 {
        lines::error("card", "syntax", &format!("card test size_mb=<1 to {}>", card::LARGEST_TEST_MB));
        return;
    }
    if stand.motor.armed() {
        lines::error("card", "card_error", "not while armed: disarm first");
        return;
    }
    if !stand.card.mounted {
        lines::error("card", "card_error", "no card mounted");
        return;
    }
    send_card_job(stand, "card", "card_error", move |card| {
        // Asked before each piece: frames going to the ESC stop the test.
        let stop_when = || match LINE.sending.load(Ordering::Relaxed) || RESTART_PENDING.load(Ordering::Relaxed) {
            true => Some("stopped: the ESC was armed, or a restart was asked".to_string()),
            false => None,
        };
        match card.test(size_mb, &stop_when) {
            Ok(result) => {
                let fields = format!(
                    "test size_mb={size_mb} write_mb_per_s={:.2} longest_write_ms={} read_mb_per_s={:.2}",
                    result.write_mb_per_s, result.longest_write_ms, result.read_mb_per_s
                );
                lines::ok("card", &fields);
            }
            Err(problem) => lines::error("card", "card_error", &problem),
        }
    });
}

/// `card eject`: unmount, so that the card can come out. Every job closes its
/// files before it ends, so none is open when this one runs.
fn card_eject(stand: &mut Stand) {
    stand.config_settled = false;
    send_card_job(stand, "card", "card_error", |card| match card.unmount() {
        Ok(()) => lines::ok("card", "eject"),
        Err(problem) => lines::error("card", "card_error", &problem),
    });
}

/// `card mount`: mount it again, after an eject or a card put in.
fn card_mount(stand: &mut Stand) {
    stand.config_settled = false;
    send_card_job(stand, "card", "card_error", |card| match card.mount() {
        card::State::Mounted => lines::ok("card", "mount"),
        _ => {
            let problem = match card.problem() {
                Some(problem) => problem.to_string(),
                None => "not mounted".to_string(),
            };
            lines::error("card", "card_error", &problem);
        }
    });
    // A newly mounted card's config.json is read, as at boot, before any
    // `save` may write it (take_config applies it).
    if let Some(jobs) = stand.card_jobs.as_ref() {
        let (reply, waiting) = mpsc::channel();
        let sent = jobs.send(move |card| {
            let _ = reply.send(read_config(card));
        });
        if sent {
            stand.config_waiting = Some(waiting);
        }
    }
}

/// `file list|get|delete` (protocol.md, "Commands"), on the card's thread:
/// each answers there when its work is done (files.rs).
fn file_command(stand: &mut Stand, rest: &str) {
    let (action, arguments) = match rest.trim().split_once(' ') {
        Some((action, arguments)) => (action.to_string(), arguments.trim().to_string()),
        None => (rest.trim().to_string(), String::new()),
    };
    let key = match action.as_str() {
        "list" => "folder",
        "get" | "delete" => "path",
        _ => {
            lines::error("file", "syntax", "file list folder=<path> | file get path=<path> | file delete path=<path>");
            return;
        }
    };
    // `file list` takes the card's root when no folder is named.
    let path = match (field(&arguments, key), action.as_str()) {
        (Some(path), _) => path.to_string(),
        (None, "list") => String::new(),
        (None, _) => {
            lines::error("file", "syntax", &format!("file {action} {key}=<path>"));
            return;
        }
    };
    if let Some(why) = card_busy(stand) {
        lines::error("file", "busy", why);
        return;
    }
    if !stand.card.mounted {
        lines::error("file", "no_card", "no card mounted");
        return;
    }
    send_card_job(stand, "file", "no_card", move |_card| {
        let done = match action.as_str() {
            "list" => files::list(&path).map(|count| format!("list folder={path} files={count}")),
            "get" => files::get(&path).map(|(bytes, crc)| format!("get path={path} bytes={bytes} crc32={crc:08x}")),
            _ => files::delete(&path).map(|()| format!("delete path={path}")),
        };
        match done {
            Ok(fields) => lines::ok("file", &fields),
            Err((code, text)) => lines::error("file", code, &text),
        }
    });
}

/// Why the card must not take new work now, if it must not: a recording
/// holds it, or a restart waits.
fn card_busy(stand: &Stand) -> Option<&'static str> {
    if stand.restart_pending {
        return Some("a restart is waiting for the card's work to end");
    }
    if stand.recorder.holds_card() {
        return Some("not while a recording runs");
    }
    if stand.card.attempts == 0 {
        return Some("the card is still mounting");
    }
    None
}

/// Queue a job on the card's thread, or answer the command's error when that
/// thread is not running.
fn send_card_job(stand: &Stand, command: &str, code: &str, job: impl FnOnce(&mut Card) + Send + 'static) {
    let sent = match stand.card_jobs.as_ref() {
        Some(jobs) => jobs.send(job),
        None => false,
    };
    if !sent {
        lines::error(command, code, "the card's thread is not running");
    }
}

/// The boot job, on the card's thread once its mount has ended: the mount's
/// timing as an `event` line, a save that a power cut interrupted finished,
/// then config.json read. `None` without a mounted card.
fn read_config(card: &mut Card) -> Option<config::Loaded> {
    if !card.mounted() {
        return None;
    }
    if let Some(timing) = card.timing() {
        terminal::say!(
            "event time_us={} kind=card text=mounted in {} ms, its free space read in {} ms",
            lines::now_us(),
            timing.mount_ms,
            timing.space_ms
        );
    }
    match config::finish_interrupted_write(&config::path()) {
        Ok(Some(note)) => terminal::say!("event time_us={} kind=card text={note}", lines::now_us()),
        Ok(None) => {}
        Err(problem) => lines::warning("config", &problem),
    }
    Some(config::load())
}

/// The `card` line (protocol.md, "Other lines").
fn card_line(status: &card::Status) {
    terminal::say!("card state={} free_mb={}", status.state.word(), Maybe(status.free_mb()));
}

/// The card's free space for the screen, in MB.
fn card_free_mb(status: &card::Status) -> Option<u32> {
    match status.free_mb() {
        Some(free_mb) => match u32::try_from(free_mb) {
            Ok(free_mb) => Some(free_mb),
            Err(_) => Some(u32::MAX),
        },
        None => None,
    }
}

fn clients(stand: &mut Stand, _rest: &str) {
    let now = lines::now_us();
    if let Some(since) = stand.console_since_us {
        terminal::say!(
            "item client name=usb address=- connected_s={} longest_gap_ms={}",
            (now - since) / 1_000_000,
            stand.console_longest_gap_ms
        );
    }
    lines::ok("clients", "");
}

fn restart(stand: &mut Stand, _rest: &str) {
    if stand.motor.armed() {
        lines::error("restart", "armed", "disarm first");
        return;
    }
    lines::ok("restart", "");
    // Done in Stand::pass once the recorder is idle, as the card's last job:
    // every file closed and the card unmounted first.
    stand.restart_pending = true;
    RESTART_PENDING.store(true, Ordering::Relaxed);
}

/// The inputs as they are now, for a command that acts outside a pass.
fn current_inputs(stand: &Stand) -> Inputs {
    let shared = readings::lock();
    let now = lines::now_us();
    Inputs {
        now_us: now,
        ina226: shared.ina226,
        ina226_count: shared.ina226_count,
        supply_mv: shared.supply_mv(now),
        console_line_us: stand.console_line_us,
    }
}
