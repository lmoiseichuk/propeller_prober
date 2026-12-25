//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **Whole experiments against the simulated motor** (protocol.md, "An experiment"): the steps
//! in order for protocol.md's 100 mm example, two sweeps, a range turn mid-leg, a stop in a dwell,
//! Retry, End, the heartbeat, an arming that fails, a dry run, a silent microphone, a card that
//! fails, a slow card, a page never drawn, `trip`, Retry by id, and resets at many moments of a
//! run, each resumed from what the card held.
//!
//! **The bench** is a pretend board around the [`Sequence`]: the [`Plant`] is the motor, behind a
//! motor state machine that arms in `arm_ms` and counts its stops as motor.rs does; a card that
//! runs one job at a time, a window's files at a card's speed, with a journal that flushes its
//! rows every second unless the sequence is quiet; a display that draws a page in 40 ms; a
//! recorder that hands a window's recordings back 30 ms after its end and its buffers home once
//! their save is written; and telemetry every 50 ms with a cell at 10 Hz, an INA226 every
//! 67.7 ms, the ESC's packets, the microphones' 50 ms levels and the room once a second.
//!
//! **The invariants are held at every pass** (protocol.md, "Audio": no card write and no screen
//! update inside a recording, a zero or an average): no window opens unless the card is idle, and
//! a recording only with its buffers home and every earlier save written -- no dwell before the
//! last save is home; no card order while a window is open; the sequence is quiet through every
//! window, so the journal sends nothing either; no card job runs inside a window; the page shows
//! exactly the window that opens; holds and releases of the card pair; no speed above zero to a
//! motor that is not armed; config.json written before every save, so that it is never behind
//! the card. A slow card stretches a settle and never a window.

// **The crate's own style, as src/lib.rs explains it**: an `Option`'s two outcomes spelled out in
// a `match`, and a `match` that answers `true` or `false` naming both, rather than folded into
// `map`, `?` or `matches!`. A test file is a crate of its own, so it allows the same lints again.
#![allow(
    clippy::manual_map,
    clippy::manual_ok_err,
    clippy::match_like_matches_macro,
    clippy::question_mark
)]

mod fixtures;

use experiment::plan;
use experiment::plant::Plant;
use experiment::sequence::{
    Begin, Sequence, AFTER_COAST_US, AFTER_DISARM_US, PASS_SLACK_US, SCREEN_WAIT_US,
    SPEED_CAP_SHARE, WINDOW_DELAY_US,
};
use experiment::{
    Aht20Read, ConfigState, Direction, EventKind, ExperimentState, Flag, Leg, MotorSeen,
    MotorState, Observed, Order, Page, Phase, PointsRow, Position, Progress, RecordingsBack,
    Refusal, RoomNoiseRecord, RoomRead, RunParameters, Save, Setup, SoundBlock, SoundLevel, Source,
    SpeedSample, Stop, StopReason, StopRecord, Telemetry, VibrationBlock, VibrationSummary,
    WaitReason, WatchRule, Window, WindowKind,
};

/// One second, in µs.
const SECOND_US: i64 = 1_000_000;

/// **One pass of the bench's main loop**: the firmware's is about a millisecond; 2 ms keeps the
/// tests quick and every period below a whole number of passes.
const PASS_US: i64 = 2_000;

/// The telemetry line's period, protocol.md's default 50 ms.
const TELEMETRY_PERIOD_US: i64 = 50_000;

/// The HX711's samples, 10 a second, ready 20 ms into each 100 ms.
const CELL_PERIOD_US: i64 = 100_000;
const CELL_PHASE_US: i64 = 20_000;

/// The INA226's results, one every 67.7 ms.
const INA226_PERIOD_US: i64 = 67_700;

/// How long the display takes to draw a page.
const DRAW_US: i64 = 40_000;

/// How long after a window's end its recordings come back.
const RECORDINGS_BACK_US: i64 = 30_000;

/// **How long after its save the buffers are home**: the save job hands them back on a channel
/// and the main loop gives each to its bus. Longer here than a page takes to draw, so that a
/// recording opened on an idle card alone, its buffers still out, is caught.
const BUFFERS_BACK_US: i64 = 60_000;

/// The card's jobs besides a save: config.json, a flush of the journal, the marker's removal.
const CONFIG_JOB_US: i64 = 20_000;
const FLUSH_JOB_US: i64 = 30_000;
const MARKER_JOB_US: i64 = 5_000;

/// The journal flushes its rows this often while the sequence is not quiet.
const FLUSH_EVERY_US: i64 = SECOND_US;

/// A card writing 6 MB/s, inside protocol.md's measured 2-6 MB/s ("Audio").
const CARD_BYTES_PER_SECOND: f64 = 6_000_000.0;

/// The propeller on the cell, in g: the bench weighs it through the silence.
const PROPELLER_MASS_G: f64 = 3.0;

/// **The example's thrust**: protocol.md's 23.90 g at 8,000 RPM, as the speed squared.
const THRUST_PER_RPM_SQUARED: f64 = 23.9 / (8000.0 * 8000.0);

/// **A thrust that runs out of the cell's range**: 140 g at 11,000 RPM, so the net load
/// |thrust − 45 g| passes 90 g at about 10,800 RPM, on the ramp to point 9.
const STRONG_THRUST_PER_RPM_SQUARED: f64 = 140.0 / (11_000.0 * 11_000.0);

/// The supply at 9 V: the INA226's bus register at 1.25 mV a step.
const BUS_RAW_AT_9_V: u16 = 7200;

/// **The ESC's power**: an idle draw, and protocol.md's 3.02 W at 8,000 RPM as the speed cubed.
const IDLE_POWER_W: f64 = 0.3;
const POWER_PER_RPM_CUBED: f64 = (3.02 - IDLE_POWER_W) / (8000.0 * 8000.0 * 8000.0);

/// The example's id.
const ID: &str = "2026-12-06_1510_p08a";

/// **A card job**: when it started and finished, and what it was.
#[derive(Clone, Copy, Debug)]
struct Job {
    start_us: i64,
    finish_us: i64,
    what: &'static str,
}

/// **config.json as a write left it on the card**: the members Retry by id reads back, as the
/// firmware writes them from the sequence's readers when it carries the order out.
#[derive(Clone, Debug)]
struct CardConfig {
    progress: Progress,
    stops: Vec<StopRecord>,
    microphones: Vec<Position>,
    weighed_mass_g: Option<f64>,
    room_noise: experiment::RoomNoiseRecord,
}

impl CardConfig {
    /// What Start wrote: nothing kept yet, every microphone the parameters list.
    fn at_start(parameters: &RunParameters) -> CardConfig {
        CardConfig {
            progress: Progress::default(),
            stops: Vec::new(),
            microphones: parameters.positions(),
            weighed_mass_g: None,
            room_noise: experiment::RoomNoiseRecord::default(),
        }
    }
}

/// **The pretend board.** Every field is the bench's own; the tests set the knobs in the second
/// group before or during a run.
struct Bench {
    sequence: Sequence,
    parameters: RunParameters,
    dry_run: bool,
    now_us: i64,
    /// How far each pass moves the clock: [`PASS_US`] unless a test says otherwise.
    pass_us: i64,
    plant: Plant,
    // The motor, as motor.rs keeps it.
    state: MotorState,
    arming_until_us: Option<i64>,
    arm_failure_now: Option<Refusal>,
    stops: u32,
    last_stop: Option<Stop>,
    // The card, its holders and the recording buffers.
    jobs: Vec<Job>,
    holds: i32,
    last_flush_us: i64,
    buffers_out: bool,
    buffers_back_us: Option<i64>,
    // The display and the recorder.
    drawn_at_us: Option<i64>,
    page_window: Option<Window>,
    recording: Option<(Window, Vec<Position>, bool)>,
    telemetry_sequence: u32,
    // **The knobs.**
    /// The thrust as the speed squared, and an offset added to it.
    thrust_per_rpm_squared: f64,
    thrust_offset_g: f64,
    /// **A load the cell takes on whatever the motor does**, in g: a mount that settled, the
    /// cell's own drift. It moves every reading from then on, still or turning.
    cell_shift_g: f64,
    /// A microphone that reads only zeros.
    silent: Vec<Position>,
    /// **Each axis's vibration level times this**, x, y, z: 1 as the motor alone shakes the stand,
    /// more for a propeller that loosens or cracks.
    vibration_gain: [f64; 3],
    /// **An AHT20 that never answers**: no measurement reaches the run, as on a board without
    /// one, or one whose part stopped answering.
    aht20_silent: bool,
    /// How much louder each position hears the room in the silence after than in the silence,
    /// in dB, in `Position::ALL`'s order.
    room_change_db: [f32; 3],
    /// The card's speed, and when it fails.
    card_bytes_per_second: f64,
    card_fails_at_us: Option<i64>,
    /// How long a page takes to draw; `None`: the display never says it has.
    draw_us: Option<i64>,
    /// The next arming fails with this code.
    arm_fails: Option<&'static str>,
    // What happened.
    orders: Vec<(i64, Order)>,
    windows: Vec<(i64, Window)>,
    /// Each recording's page asked for, and when.
    pages: Vec<(i64, Window)>,
    phases: Vec<Option<Phase>>,
    /// Each config.json write and each save, with its job: what is on the card at a moment is what
    /// finished by then.
    config_writes: Vec<(Job, CardConfig)>,
    saved: Vec<(Job, Save)>,
}

impl Bench {
    /// **A bench running `setup`** with `parameters` from 0, the vibration sensor answering.
    fn new(setup: Setup, parameters: RunParameters) -> Bench {
        Bench::begin(setup, parameters, None)
    }

    /// **A bench for Retry by id**: the experiment resumed from `progress`.
    fn begin(setup: Setup, parameters: RunParameters, resume: Option<Progress>) -> Bench {
        Bench::begun(Begin {
            id: ID.to_string(),
            supply_voltage_mv: Some(9_000.0),
            setup,
            parameters,
            vibration: true,
            now_us: 0,
            resume,
            stops: Vec::new(),
            weighed_mass_g: None,
            room_noise: RoomNoiseRecord::default(),
        })
    }

    /// **A bench for Retry by id after a reset**, a new boot from 0, resumed from what the card's
    /// config.json held: its progress, its stops, its weighed mass, its `room_noise`, and only the
    /// microphones it lists, as the firmware hands them over.
    fn resumed(setup: Setup, parameters: RunParameters, card: &CardConfig) -> Bench {
        let mut microphones = Vec::new();
        for microphone in &parameters.microphones {
            if card.microphones.contains(&microphone.position) {
                microphones.push(*microphone);
            }
        }
        Bench::begun(Begin {
            id: ID.to_string(),
            supply_voltage_mv: Some(9_000.0),
            setup,
            parameters: RunParameters {
                microphones,
                ..parameters
            },
            vibration: true,
            now_us: 0,
            resume: Some(card.progress),
            stops: card.stops.clone(),
            weighed_mass_g: card.weighed_mass_g,
            room_noise: card.room_noise,
        })
    }

    /// **A bench for what `begin` brings**, as Start or Retry by id hands it over.
    fn begun(begin: Begin) -> Bench {
        let dry_run = begin.setup.dry_run;
        let parameters = begin.parameters.clone();
        let plant = Plant::new(&parameters, 1, 0);
        let sequence = Sequence::new(begin);
        Bench {
            sequence,
            parameters,
            dry_run,
            now_us: 0,
            pass_us: PASS_US,
            plant,
            state: MotorState::Idle,
            arming_until_us: None,
            arm_failure_now: None,
            stops: 0,
            last_stop: None,
            jobs: Vec::new(),
            // Start held the card before it made the folder.
            holds: 1,
            last_flush_us: 0,
            buffers_out: false,
            buffers_back_us: None,
            drawn_at_us: Some(0),
            page_window: None,
            recording: None,
            telemetry_sequence: 0,
            thrust_per_rpm_squared: THRUST_PER_RPM_SQUARED,
            thrust_offset_g: 0.0,
            cell_shift_g: 0.0,
            silent: Vec::new(),
            vibration_gain: [1.0; 3],
            aht20_silent: false,
            room_change_db: [0.0; 3],
            card_bytes_per_second: CARD_BYTES_PER_SECOND,
            card_fails_at_us: None,
            draw_us: Some(DRAW_US),
            arm_fails: None,
            orders: Vec::new(),
            windows: Vec::new(),
            pages: Vec::new(),
            phases: Vec::new(),
            config_writes: Vec::new(),
            saved: Vec::new(),
        }
    }

    // --- running ----------------------------------------------------------------------------

    /// **Passes until `done` answers true**, for at most `limit_us`: whether it did.
    fn run_until(&mut self, limit_us: i64, mut done: impl FnMut(&Bench) -> bool) -> bool {
        let until_us = self.now_us + limit_us;
        while self.now_us < until_us {
            self.pass();
            if done(self) {
                return true;
            }
        }
        false
    }

    /// Passes for `duration_us`.
    fn run_for(&mut self, duration_us: i64) {
        let until_us = self.now_us + duration_us;
        while self.now_us < until_us {
            self.pass();
        }
    }

    /// **Passes until the run is done or ended and the motor disarmed** -- a motor turning when
    /// the run ended coasts to a stop first -- then two seconds more for the last writes.
    fn run_to_the_end(&mut self) {
        let finished = self.run_until(40 * 60 * SECOND_US, |bench| {
            let over = match bench.sequence.state() {
                ExperimentState::Done | ExperimentState::Ended => true,
                _ => false,
            };
            over && bench.state == MotorState::Idle
        });
        assert!(
            finished,
            "not finished: {:?}",
            self.sequence.status(self.now_us)
        );
        self.run_for(2 * SECOND_US);
    }

    /// **Passes until the dwell of `leg`, point `index` has started**, the watch armed.
    fn run_into_dwell(&mut self, leg: Leg, index: u32) -> Window {
        let reached = self.run_until(20 * 60 * SECOND_US, |bench| match bench.open_window() {
            Some(window) => match window.kind {
                WindowKind::Dwell(point) => {
                    point.leg == leg
                        && point.index == index
                        && bench.now_us >= window.start_us
                        && bench.sequence.phase() == Some(Phase::Dwell)
                }
                _ => false,
            },
            None => false,
        });
        assert!(reached, "no dwell {leg:?} {index}");
        match self.open_window() {
            Some(window) => window,
            None => panic!("the dwell closed"),
        }
    }

    /// **One pass**: the world moves on, the sequence sees it, the invariants are checked, and
    /// its orders are carried out.
    fn pass(&mut self) {
        self.now_us += self.pass_us;
        let now_us = self.now_us;
        self.plant.advance(now_us);
        // The motor's arming ends after `arm_ms`, armed, or idle with the ESC's error.
        self.arm_failure_now = None;
        match self.arming_until_us {
            Some(until_us) if now_us >= until_us => {
                self.arming_until_us = None;
                match self.arm_fails.take() {
                    Some(code) => {
                        self.state = MotorState::Idle;
                        self.arm_failure_now = Some(Refusal {
                            code,
                            text: "no reply from the ESC".to_string(),
                        });
                    }
                    None => self.state = MotorState::Armed,
                }
            }
            _ => {}
        }
        // The buffers come home once their save is written.
        match self.buffers_back_us {
            Some(back_us) if now_us >= back_us => {
                self.buffers_out = false;
                self.buffers_back_us = None;
            }
            _ => {}
        }
        let observed = self.observe();
        let orders = self.sequence.pass(&observed);
        self.check(&observed, &orders);
        for order in orders {
            self.carry_out(order);
        }
        // The journal's own flush: never while the sequence is quiet.
        if !self.sequence.quiet()
            && now_us - self.last_flush_us >= FLUSH_EVERY_US
            && self.card_idle()
        {
            self.card_job(FLUSH_JOB_US, "journal flush");
            self.last_flush_us = now_us;
        }
        // Quiet through every window.
        if self.open_window().is_some() {
            assert!(self.sequence.quiet(), "not quiet in a window at {now_us}");
            assert!(self.card_idle(), "a card job runs in a window at {now_us}");
        }
        let phase = self.sequence.phase();
        if self.phases.last() != Some(&phase) {
            self.phases.push(phase);
        }
    }

    /// **Whether this pass is the first at or after a multiple of `period_us`**: the moment a
    /// periodic thing happens, whatever the passes' length. Dividing whole numbers rounds down, so
    /// the multiple a moment has passed changes between two passes exactly when one was crossed.
    fn crossed(&self, period_us: i64) -> bool {
        self.now_us / period_us != (self.now_us - self.pass_us) / period_us
    }

    /// **What the board saw in this pass.**
    fn observe(&mut self) -> Observed {
        let now_us = self.now_us;
        let line = self.crossed(TELEMETRY_PERIOD_US);
        let record = match line {
            true => Some(self.record()),
            false => None,
        };
        // The speed comes with a record while frames go to the ESC: the plant's, in a real run
        // as in a dry one.
        let speed = match line && self.frames() {
            true => Some(SpeedSample {
                time_us: now_us,
                rpm: self.plant.speed_rpm(),
                weight: 50,
            }),
            false => None,
        };
        let mut sound_blocks = Vec::new();
        if line {
            for position in self.parameters.positions() {
                if self.silent.contains(&position) {
                    continue;
                }
                sound_blocks.push(SoundBlock {
                    position,
                    time_us: now_us,
                    level_db: 60.0 + 10.0 * self.plant.speed_rpm() / 14_000.0,
                });
            }
        }
        // The vibration sensor's 50 ms blocks, one a line, each axis's level rising with the speed
        // as the motor alone's did on the bench: y about 5 g at 20,000 RPM, x a quarter of it, z
        // a fifth, over the still stand's 30 mg.
        let mut vibration_blocks = Vec::new();
        if line {
            let y_mg = 30.0 + 5_000.0 * self.plant.speed_rpm() as f64 / 20_000.0;
            let gain = self.vibration_gain;
            vibration_blocks.push(VibrationBlock {
                time_us: now_us,
                levels_mg: [
                    (gain[0] * y_mg / 4.0) as f32,
                    (gain[1] * y_mg) as f32,
                    (gain[2] * y_mg / 5.0) as f32,
                ],
            });
        }
        let room = match self.crossed(SECOND_US) {
            true => Some(RoomRead {
                time_us: now_us,
                pressure_pa: Some(101_325.0),
                temperature_c: Some(21.5),
                humidity_percent: Some(45.0),
                sht45_temperature_c: Some(24.5),
                sht45_humidity_percent: Some(37.75),
                bmp280_temperature_c: Some(24.75),
                // Each made the room's: the SHT45's the room's own, the BMP280's with -3 °C.
                sht45_room_temperature_c: Some(21.5),
                sht45_room_humidity_percent: Some(45.0),
                bmp280_room_temperature_c: Some(21.75),
            }),
            false => None,
        };
        // The AHT20, measured every 2 s as the firmware does in a run, unless it is silent.
        let aht20 = match (self.crossed(2 * SECOND_US), self.aht20_silent) {
            (true, false) => Some(Aht20Read {
                time_us: now_us,
                temperature_c: 24.25,
                humidity_percent: 39.5,
                // No offset set for the AHT20: its own made the room's is itself.
                room_temperature_c: 24.25,
                room_humidity_percent: 39.5,
            }),
            _ => None,
        };
        let recordings = self.recordings_back();
        let card_failed = match self.card_fails_at_us {
            Some(fails_us) => now_us >= fails_us,
            None => false,
        };
        let screen_drawn = match self.drawn_at_us {
            Some(drawn_us) => now_us >= drawn_us,
            None => false,
        };
        Observed {
            now_us,
            record,
            speed,
            motor: MotorSeen {
                state: self.state,
                target_rpm: self.plant.target_rpm(),
                set_point_rpm: self.plant.set_point_rpm(),
                throttle_limited: false,
                stops: self.stops,
                last_stop: self.last_stop.clone(),
                arm_failed: self.arm_failure_now.clone(),
                speed_failed: None,
            },
            recordings,
            buffers_home: !self.buffers_out,
            card_idle: self.card_idle(),
            card_failed,
            screen_drawn,
            sound_blocks,
            vibration_blocks,
            room,
            aht20,
            // The supply the records read, 9 V, steady: the guard on the run's 9 V stays quiet
            // through every run here, resets and Retry by id among them.
            supply: Some(experiment::supply::Second::steady(
                BUS_RAW_AT_9_V as f32 * 0.00125 * 1000.0,
            )),
        }
    }

    /// **The telemetry record closing now**: the cell's sample and the INA226's result when one
    /// was ready in the period, the ESC's packet, the speed as electrical RPM.
    fn record(&mut self) -> Telemetry {
        let now_us = self.now_us;
        self.telemetry_sequence += 1;
        let rpm = self.plant.speed_rpm() as f64;
        // In a dry run the motor never turns: the cell and the INA226 see it still.
        let turning_rpm = match self.dry_run {
            true => 0.0,
            false => rpm,
        };
        let thrust_g = match turning_rpm > 0.0 {
            true => self.thrust_per_rpm_squared * turning_rpm * turning_rpm + self.thrust_offset_g,
            false => 0.0,
        };
        let cell_ready_us =
            (now_us - CELL_PHASE_US) / CELL_PERIOD_US * CELL_PERIOD_US + CELL_PHASE_US;
        let (cell_time_us, cell_raw) = match cell_ready_us > now_us - TELEMETRY_PERIOD_US {
            true => {
                let load_g = fixtures::MOVING_MASS_G as f64 + PROPELLER_MASS_G - thrust_g
                    + self.cell_shift_g;
                let counts = fixtures::EMPTY_COUNTS as f64
                    + fixtures::COUNTS_PER_GRAM as f64 * load_g
                    + jitter(now_us, 3) as f64;
                (Some(cell_ready_us), Some(counts.round() as i32))
            }
            false => (None, None),
        };
        let ina226_ready_us = now_us / INA226_PERIOD_US * INA226_PERIOD_US;
        let ina226 = match ina226_ready_us > now_us - TELEMETRY_PERIOD_US {
            true => {
                let power_w = match self.frames() {
                    true => IDLE_POWER_W + POWER_PER_RPM_CUBED * turning_rpm.powi(3),
                    false => 0.05,
                };
                let volts = BUS_RAW_AT_9_V as f64 * 0.00125;
                // I = P ÷ V, in shunt steps of 2.5 µV over the default 10 mΩ: 4,000 a ampere.
                let shunt_raw = (power_w / volts * 4000.0).round() as i64 + jitter(now_us, 2);
                Some((ina226_ready_us, shunt_raw as i16))
            }
            false => None,
        };
        let frames = self.frames();
        let electrical_rpm = match (frames, self.dry_run) {
            (false, _) => None,
            (true, true) => Some(0),
            (true, false) => Some((rpm * fixtures::POLE_PAIRS as f64).round() as u32),
        };
        let running = self.state == MotorState::Run;
        Telemetry {
            sequence: self.telemetry_sequence,
            time_us: now_us,
            state: self.state,
            target_rpm: match running {
                true => Some(self.plant.target_rpm()),
                false => None,
            },
            set_point_rpm: match running {
                true => Some(self.plant.set_point_rpm()),
                false => None,
            },
            throttle: 0,
            good_replies: match frames {
                true => 50,
                false => 0,
            },
            bad_replies: 0,
            electrical_rpm,
            cell_time_us,
            cell_raw,
            ina226_time_us: match ina226 {
                Some((ready_us, _)) => Some(ready_us),
                None => None,
            },
            ina226_bus_raw: match ina226 {
                Some(_) => Some(BUS_RAW_AT_9_V),
                None => None,
            },
            ina226_shunt_raw: match ina226 {
                Some((_, shunt_raw)) => Some(shunt_raw),
                None => None,
            },
            esc_time_us: match frames {
                true => Some(now_us - 10_000),
                false => None,
            },
            esc_temperature_c: match frames {
                true => Some(27),
                false => None,
            },
            esc_voltage_mv: None,
            esc_current_ma: None,
            wake_pa: None,
            vibration_mg: None,
            recording: self.sequence.recording(),
            flags: experiment::Flags::none(),
        }
    }

    /// **The recordings of the window ordered**, 30 ms after its end: each microphone at 65 dB,
    /// the room changed by `room_change_db` in the silence after.
    fn recordings_back(&mut self) -> Option<RecordingsBack> {
        let back_us = match &self.recording {
            Some((window, _, _)) => window.end_us + RECORDINGS_BACK_US,
            None => return None,
        };
        if self.now_us < back_us {
            return None;
        }
        let (window, microphones, vibration) = match self.recording.take() {
            Some(recording) => recording,
            None => return None,
        };
        let mut sound = Vec::new();
        for position in microphones {
            let room_change_db = match window.kind {
                WindowKind::SilenceAfter => self.room_change_db[position.index()],
                _ => 0.0,
            };
            let level_db = match self.silent.contains(&position) {
                true => None,
                false => Some(65.0 + room_change_db),
            };
            sound.push(SoundLevel {
                position,
                level_db,
                dropped_frames: 0,
            });
        }
        let vibration = match vibration {
            true => Some(VibrationSummary {
                x_mg: 9.0,
                y_mg: 8.0,
                z_mg: 7.0,
                rate_hz: 1880.0,
                lost: 0,
            }),
            false => None,
        };
        Some(RecordingsBack { sound, vibration })
    }

    /// Whether frames go to the ESC: from the arming on, until it is disarmed.
    fn frames(&self) -> bool {
        match self.state {
            MotorState::Idle => false,
            MotorState::Arming | MotorState::Armed | MotorState::Run | MotorState::Stopped => true,
        }
    }

    /// **An order carried out**, as sequencer.rs would.
    fn carry_out(&mut self, order: Order) {
        let now_us = self.now_us;
        match &order {
            Order::Arm { .. } => {
                self.state = MotorState::Arming;
                self.arming_until_us = Some(now_us + self.parameters.arm_ms as i64 * 1000);
            }
            Order::Speed(target_rpm) => {
                let armed = match self.state {
                    MotorState::Armed | MotorState::Run => true,
                    MotorState::Idle | MotorState::Arming | MotorState::Stopped => false,
                };
                assert!(
                    armed || *target_rpm <= 0.0,
                    "speed {target_rpm} to a motor {:?} at {now_us}",
                    self.state
                );
                if armed {
                    self.plant.speed(*target_rpm);
                    // A dry run's ESC is armed at zero throttle only: its state stays armed.
                    self.state = match (*target_rpm > 0.0, self.dry_run) {
                        (true, false) => MotorState::Run,
                        _ => MotorState::Armed,
                    };
                }
            }
            Order::Disarm => {
                self.plant.stop();
                self.state = MotorState::Idle;
                self.arming_until_us = None;
            }
            Order::Stop { reason, value } => self.motor_stop(*reason, value),
            Order::Show(page) => {
                self.drawn_at_us = match self.draw_us {
                    Some(draw_us) => Some(now_us + draw_us),
                    None => None,
                };
                match page {
                    Page::Recording { window, .. } => {
                        self.page_window = Some(*window);
                        self.pages.push((now_us, *window));
                    }
                    Page::Run | Page::Stopped { .. } => {}
                }
            }
            Order::OpenWindow {
                window,
                microphones,
                vibration,
            } => {
                self.windows.push((now_us, *window));
                if window.kind.records() {
                    self.recording = Some((*window, microphones.clone(), *vibration));
                    self.buffers_out = true;
                }
            }
            Order::Save(save) => {
                let bytes = save_bytes(save);
                let duration_us = (bytes as f64 / self.card_bytes_per_second * 1e6) as i64;
                let job = self.card_job(duration_us, "save");
                self.buffers_back_us = Some(job.finish_us + BUFFERS_BACK_US);
                self.saved.push((job, save.clone()));
            }
            Order::WriteConfig => {
                let job = self.card_job(CONFIG_JOB_US, "config.json");
                // The sequence's state as the pass left it, as the firmware writes it.
                let written = CardConfig {
                    progress: self.sequence.progress(),
                    stops: self.sequence.stops().to_vec(),
                    microphones: self.sequence.microphones().to_vec(),
                    weighed_mass_g: self.sequence.weighed_mass_g(),
                    room_noise: self.sequence.room_noise(),
                };
                self.config_writes.push((job, written));
            }
            Order::Flush => {
                self.card_job(FLUSH_JOB_US, "flush");
                self.last_flush_us = now_us;
            }
            Order::RemoveMarker => {
                self.card_job(MARKER_JOB_US, "marker");
            }
            Order::HoldCard => self.holds += 1,
            Order::ReleaseCard => self.holds -= 1,
            Order::PointsRow(_)
            | Order::DwellLine(_)
            | Order::Event { .. }
            | Order::Warning { .. } => {}
        }
        assert!(
            self.holds == 0 || self.holds == 1,
            "holds {} at {now_us}",
            self.holds
        );
        self.orders.push((now_us, order));
    }

    /// **A stop, as motor.rs makes one**: zero throttle, the coast, the count, the last stop; an
    /// idle motor stays idle, as motor.rs leaves it.
    fn motor_stop(&mut self, reason: StopReason, value: &str) {
        self.plant.stop();
        self.state = match self.state {
            MotorState::Idle => MotorState::Idle,
            MotorState::Arming | MotorState::Armed | MotorState::Run | MotorState::Stopped => {
                MotorState::Stopped
            }
        };
        self.arming_until_us = None;
        self.stops += 1;
        self.last_stop = Some(Stop {
            time_us: self.now_us,
            reason,
            value: value.to_string(),
        });
    }

    /// **A card job queued**: it starts when the one before it ends. A failed card fails fast.
    fn card_job(&mut self, duration_us: i64, what: &'static str) -> Job {
        let failed = match self.card_fails_at_us {
            Some(fails_us) => self.now_us >= fails_us,
            None => false,
        };
        let duration_us = match failed {
            true => 1_000,
            false => duration_us,
        };
        let start_us = match self.jobs.last() {
            Some(last) if last.finish_us > self.now_us => last.finish_us,
            _ => self.now_us,
        };
        let job = Job {
            start_us,
            finish_us: start_us + duration_us,
            what,
        };
        self.jobs.push(job);
        job
    }

    /// Whether no card job is outstanding.
    fn card_idle(&self) -> bool {
        match self.jobs.last() {
            Some(last) => self.now_us >= last.finish_us,
            None => true,
        }
    }

    /// The window ordered and not yet ended, if one is.
    fn open_window(&self) -> Option<Window> {
        match self.windows.last() {
            Some((ordered_us, window))
                if *ordered_us <= self.now_us && self.now_us < window.end_us =>
            {
                Some(*window)
            }
            _ => None,
        }
    }

    // --- the invariants -----------------------------------------------------------------------

    /// **The invariants on one pass's orders.**
    fn check(&self, observed: &Observed, orders: &[Order]) {
        let now_us = observed.now_us;
        let open = self.open_window();
        let mut card_orders = 0;
        let mut config_written = false;
        // **Every stop the run plans comes down to its start first**: the sequence gives zero
        // throttle only once the loop's set point is at the run's start or below it, never from
        // speed, as a braking stop from there would send the motor's energy into the charger.
        // Here the supply never moves, so no end of the supply's gives a zero; a client's stop,
        // a limit and the watch are stops, not speed orders.
        let start_rpm = self.sequence.setup().points.start_rpm;
        for order in orders {
            if *order == Order::Speed(0.0) {
                assert!(
                    observed.motor.set_point_rpm <= start_rpm + 0.5,
                    "zero throttle from a set point of {} RPM, above the start, at {now_us}",
                    observed.motor.set_point_rpm
                );
            }
        }
        for order in orders {
            if is_card_order(order) {
                card_orders += 1;
                assert!(open.is_none(), "{order:?} at {now_us} inside {open:?}");
            }
            // config.json before every save, so that it is never behind the card.
            match order {
                Order::WriteConfig => config_written = true,
                Order::Save(_) => {
                    assert!(config_written, "a save before config.json at {now_us}")
                }
                _ => {}
            }
        }
        for order in orders {
            let (window, records) = match order {
                Order::OpenWindow { window, .. } => (window, window.kind.records()),
                // The card released only once every job of the run is written, and in no pass
                // that gives a card job, which the card's idleness cannot yet count.
                Order::ReleaseCard => {
                    assert!(
                        observed.card_idle,
                        "the card released while busy at {now_us}"
                    );
                    assert_eq!(card_orders, 0, "the card released with a job at {now_us}");
                    continue;
                }
                _ => continue,
            };
            assert!(
                observed.card_idle,
                "a window opened on a busy card at {now_us}"
            );
            assert_eq!(
                card_orders, 0,
                "a window and card orders in one pass at {now_us}"
            );
            assert!(open.is_none(), "two windows at once at {now_us}");
            assert!(window.start_us >= now_us + WINDOW_DELAY_US);
            if records {
                assert!(
                    observed.buffers_home,
                    "a recording before the last save is home"
                );
                for job in &self.jobs {
                    if job.what == "save" {
                        assert!(
                            job.finish_us <= now_us,
                            "a save not yet written at {now_us}"
                        );
                    }
                }
                assert_eq!(
                    Some(*window),
                    self.page_window,
                    "the page shows another window"
                );
            }
        }
    }

    /// **No card job ran inside a window**, from its order to its end.
    fn assert_no_card_job_in_a_window(&self) {
        for job in &self.jobs {
            for (ordered_us, window) in &self.windows {
                let overlaps = job.start_us < window.end_us && *ordered_us < job.finish_us;
                assert!(
                    !overlaps,
                    "{job:?} inside {window:?} ordered at {ordered_us}"
                );
            }
        }
    }

    // --- what happened ------------------------------------------------------------------------

    /// Whether the order `wanted` was given.
    fn has(&self, wanted: &Order) -> bool {
        for (_, order) in &self.orders {
            if order == wanted {
                return true;
            }
        }
        false
    }

    /// How many orders `wanted` picks.
    fn count(&self, wanted: fn(&Order) -> bool) -> usize {
        let mut count = 0;
        for (_, order) in &self.orders {
            if wanted(order) {
                count += 1;
            }
        }
        count
    }

    /// Every points.csv row, in order.
    fn rows(&self) -> Vec<PointsRow> {
        let mut rows = Vec::new();
        for (_, order) in &self.orders {
            if let Order::PointsRow(row) = order {
                rows.push(*row);
            }
        }
        rows
    }

    /// Every save, in order.
    fn saves(&self) -> Vec<Save> {
        let mut saves = Vec::new();
        for (_, order) in &self.orders {
            if let Order::Save(save) = order {
                saves.push(save.clone());
            }
        }
        saves
    }

    /// Every event's kind, in order.
    fn event_kinds(&self) -> Vec<EventKind> {
        let mut kinds = Vec::new();
        for (_, order) in &self.orders {
            if let Order::Event { kind, .. } = order {
                kinds.push(*kind);
            }
        }
        kinds
    }

    /// The words of the first event of `kind`.
    fn event_text(&self, kind: EventKind) -> Option<String> {
        for (_, order) in &self.orders {
            if let Order::Event { kind: seen, text } = order {
                if *seen == kind {
                    return Some(text.clone());
                }
            }
        }
        None
    }

    /// The moment of the first order `wanted` picks after `after_us`.
    fn first_after(&self, after_us: i64, wanted: fn(&Order) -> bool) -> Option<i64> {
        for (time_us, order) in &self.orders {
            if *time_us >= after_us && wanted(order) {
                return Some(*time_us);
            }
        }
        None
    }

    /// **Each window as words**, in order: `silence`, `zero_before 1/1`, `dwell 1/1 up 6 8000`.
    fn window_words(&self) -> Vec<String> {
        let mut words = Vec::new();
        for (_, window) in &self.windows {
            words.push(window_words(&window.kind));
        }
        words
    }

    /// **What a reset at `reset_us` leaves on the card**: the last config.json whose write had
    /// finished, or Start's, and each save that had finished, whole -- a save cut short leaves
    /// only a `.new`, which the boot removes.
    fn after_a_reset(&self, reset_us: i64) -> (CardConfig, Vec<Save>) {
        let mut card = CardConfig::at_start(&self.parameters);
        for (job, written) in &self.config_writes {
            if job.finish_us <= reset_us {
                card = written.clone();
            }
        }
        let mut saves = Vec::new();
        for (job, save) in &self.saved {
            if job.finish_us <= reset_us {
                saves.push(save.clone());
            }
        }
        (card, saves)
    }

    /// The dwells' windows, in order.
    fn dwell_windows(&self) -> Vec<Window> {
        let mut dwells = Vec::new();
        for (_, window) in &self.windows {
            if let WindowKind::Dwell(_) = window.kind {
                dwells.push(*window);
            }
        }
        dwells
    }
}

/// A window's kind as words, for comparing whole runs.
fn window_words(kind: &WindowKind) -> String {
    match kind {
        WindowKind::Silence => "silence".to_string(),
        WindowKind::ZeroBefore { sweep, attempt } => format!("zero_before {sweep}/{attempt}"),
        WindowKind::ZeroTurn { sweep, attempt } => format!("zero_turn {sweep}/{attempt}"),
        WindowKind::ZeroAfter { sweep, attempt } => format!("zero_after {sweep}/{attempt}"),
        WindowKind::Dwell(point) => format!(
            "dwell {}/{} {} {} {:.0}",
            point.sweep,
            point.attempt,
            point.leg.word(),
            point.index,
            point.target_rpm
        ),
        WindowKind::SilenceAfter => "silence_after".to_string(),
    }
}

/// **The windows a sweep should open**, as words: its up leg, the zero at the turn, its down leg
/// and the zero after.
fn sweep_words(sweep: u32, attempt: u32, up: &[f32], down: &[f32]) -> Vec<String> {
    let mut words = Vec::new();
    for (place, target) in up.iter().enumerate() {
        words.push(format!(
            "dwell {sweep}/{attempt} up {} {target:.0}",
            place + 1
        ));
    }
    words.push(format!("zero_turn {sweep}/{attempt}"));
    for (place, target) in down.iter().enumerate() {
        words.push(format!(
            "dwell {sweep}/{attempt} down {} {target:.0}",
            place + 1
        ));
    }
    words.push(format!("zero_after {sweep}/{attempt}"));
    words
}

/// The example's up leg, 3,000 to 14,000 RPM.
fn example_up() -> Vec<f32> {
    let mut up = Vec::new();
    for step in 0..12 {
        up.push(3000.0 + 1000.0 * step as f32);
    }
    up
}

/// The example's down leg from `top_rpm`, half a step below the up points.
fn down_from(top_rpm: f32) -> Vec<f32> {
    let mut down = Vec::new();
    let mut target = top_rpm - 500.0;
    while target >= 3000.0 {
        down.push(target);
        target -= 1000.0;
    }
    down
}

/// **Whether an order is a card job.**
fn is_card_order(order: &Order) -> bool {
    match order {
        Order::Save(_) | Order::WriteConfig | Order::Flush | Order::RemoveMarker => true,
        _ => false,
    }
}

/// **A save's bytes**: protocol.md's byte rules, a 512-byte header and 144,000 bytes a second a
/// microphone, 15,040 for the vibration sensor ("Audio", "Vibration").
fn save_bytes(save: &Save) -> u64 {
    let seconds = (save.window.duration_us() / SECOND_US) as u64;
    let mut bytes = 0;
    for file in &save.files {
        bytes += match file.source {
            Source::Microphone(_) => 512 + 144_000 * seconds,
            Source::Vibration => 512 + 15_040 * seconds,
        };
    }
    bytes
}

/// **A small deterministic jitter** of ± `span` from the moment: the sensors' noise.
fn jitter(now_us: i64, span: i64) -> i64 {
    let mixed = (now_us / 1000).wrapping_mul(2_654_435_761) % 1_000_003;
    mixed % (2 * span + 1) - span
}

/// A short setup: 3,000 to 5,000 RPM, so 3 points up and 2 down.
fn short_setup() -> Setup {
    let mut setup = fixtures::the_100_mm_example();
    setup.points.top_rpm = 5000.0;
    setup
}

/// Whether an order is a `Show` of the stopped page.
fn is_stopped_page(order: &Order) -> bool {
    match order {
        Order::Show(Page::Stopped { .. }) => true,
        _ => false,
    }
}

// --- the tests ----------------------------------------------------------------------------------

/// **protocol.md's 100 mm example, step by step**: the silence, the arming, the zero before, 12
/// dwells up from 3,000 to 14,000 RPM, the zero at the turn, 11 down from 13,500 to 3,500, the
/// zero after, the ESC disarmed, the silence after, done -- every window its length, every
/// invariant held, the duration near the plan's, the card released once at the end.
#[test]
fn the_example_runs_its_steps_in_order() {
    let mut bench = Bench::new(fixtures::the_100_mm_example(), fixtures::calibrated());
    bench.run_to_the_end();
    bench.assert_no_card_job_in_a_window();

    let mut expected = vec!["silence".to_string(), "zero_before 1/1".to_string()];
    expected.extend(sweep_words(1, 1, &example_up(), &down_from(14_000.0)));
    expected.push("silence_after".to_string());
    assert_eq!(bench.window_words(), expected);

    // Every window its length: a silence's and a dwell's 10 s, a zero's 5 s; the recordings
    // numbered from 1, the silence after the last.
    let mut recording = 0;
    for (_, window) in &bench.windows {
        match window.kind {
            WindowKind::Silence | WindowKind::Dwell(_) | WindowKind::SilenceAfter => {
                assert_eq!(window.duration_us(), 10 * SECOND_US);
                recording += 1;
                assert_eq!(window.recording, Some(recording));
            }
            _ => {
                assert_eq!(window.duration_us(), 5 * SECOND_US);
                assert_eq!(window.recording, None);
            }
        }
    }
    assert_eq!(recording, 25);

    // The events, in order.
    let mut kinds = vec![EventKind::Start, EventKind::Silence, EventKind::Sweep];
    kinds.extend([EventKind::Point; 12]);
    kinds.push(EventKind::Turn);
    kinds.extend([EventKind::Point; 11]);
    kinds.push(EventKind::Silence);
    kinds.push(EventKind::Done);
    assert_eq!(bench.event_kinds(), kinds);

    // A row per window, none flagged; a dwell line per dwell; a save per recording, each with
    // the three microphones and the vibration sensor, under protocol.md's names.
    let rows = bench.rows();
    assert_eq!(rows.len(), 28);
    for row in &rows {
        assert!(row.flags.is_empty(), "{:?}", row.flags);
    }
    assert_eq!(bench.count(is_dwell_line), 23);
    let saves = bench.saves();
    assert_eq!(saves.len(), 25);
    for save in &saves {
        assert_eq!(save.files.len(), 4);
    }
    assert_eq!(saves[0].files[0].row.file, "audio/silence_top.wav");
    assert_eq!(saves[0].files[3].row.file, "vibration/silence.wav");
    // The silence's, then the up leg's twelve, then the down leg's, then the silence after's.
    assert_eq!(saves[6].files[1].row.file, "audio/sweep1_up_06_plane.wav");
    assert_eq!(
        saves[12 + 7].files[1].row.file,
        "audio/sweep1_down_07_plane.wav"
    );
    assert_eq!(saves[24].files[0].row.file, "audio/silence_after_top.wav");
    assert_eq!(saves[24].files[3].row.file, "vibration/silence_after.wav");

    // The dwells' means: each speed within ±0.5 % of its target, thrust from the zero line.
    for row in &rows {
        if let WindowKind::Dwell(point) = row.window.kind {
            let rpm = row.means.rpm.expect("a dwell's speed");
            assert!((rpm - point.target_rpm as f64).abs() < point.target_rpm as f64 * 0.005);
            let thrust_g = row.means.thrust_g.expect("a dwell's thrust");
            let expected_g = THRUST_PER_RPM_SQUARED * (point.target_rpm as f64).powi(2);
            assert!(
                (thrust_g - expected_g).abs() < 0.05 + expected_g * 0.01,
                "{thrust_g}"
            );
        }
    }
    match bench.sequence.weighed_mass_g() {
        Some(mass_g) => assert!((mass_g - PROPELLER_MASS_G).abs() < 0.01, "{mass_g}"),
        None => panic!("the silence did not weigh the propeller"),
    }

    // The motor: armed once with the cap at the top × 1.03, disarmed once, in the pass of the
    // zero after's row, before the silence after.
    let mut arms = Vec::new();
    for (_, order) in &bench.orders {
        if let Order::Arm {
            speed_cap_rpm,
            zero_only,
            direction: _,
        } = order
        {
            arms.push((*speed_cap_rpm, *zero_only));
        }
    }
    assert_eq!(arms.len(), 1);
    assert!((arms[0].0 - 14_000.0 * SPEED_CAP_SHARE).abs() < 0.01);
    assert!((arms[0].0 - 14_420.0).abs() < 0.01);
    assert!(!arms[0].1);
    assert_eq!(bench.count(|order| *order == Order::Disarm), 1);
    let disarmed_us = bench
        .first_after(0, |order| *order == Order::Disarm)
        .expect("disarmed");
    assert_eq!(bench.first_after(0, is_zero_after_row), Some(disarmed_us));
    assert_eq!(bench.count(|order| *order == Order::RemoveMarker), 1);
    assert_eq!(bench.count(|order| *order == Order::HoldCard), 0);
    assert_eq!(bench.count(|order| *order == Order::ReleaseCard), 1);
    assert_eq!(bench.holds, 0);

    // Its end.
    assert_eq!(bench.sequence.state(), ExperimentState::Done);
    assert_eq!(bench.sequence.config_state(), ConfigState::Done);
    assert_eq!(bench.sequence.phase(), None);
    assert_eq!(
        bench.sequence.progress(),
        Progress {
            silence_kept: true,
            silence_after_kept: true,
            sweeps_done: 1,
            sweep: 1,
            attempt: 1,
            recordings: 25,
        }
    );
    assert!(bench.sequence.stops().is_empty());
    assert_eq!(bench.sequence.banner(), None);

    // The phases as the status line shows them, each in turn.
    for phase in [
        Phase::Silence,
        Phase::Arm,
        Phase::Zero,
        Phase::Ramp,
        Phase::Settle,
        Phase::Dwell,
        Phase::Turn,
    ] {
        assert!(bench.phases.contains(&Some(phase)), "{phase:?}");
    }

    // The duration, to `event kind=done`, near the plan's estimate, which protocol.md puts at
    // about 7 minutes.
    let planned = plan::plan(
        &fixtures::the_100_mm_example(),
        &fixtures::calibrated(),
        true,
    )
    .expect("the example's plan");
    let done_us = bench
        .first_after(0, |order| match order {
            Order::Event {
                kind: EventKind::Done,
                ..
            } => true,
            _ => false,
        })
        .expect("done");
    let minutes = done_us as f32 / 60e6;
    assert!(
        (minutes - planned.minutes()).abs() < planned.minutes() * 0.15,
        "{minutes} minutes run, {} planned",
        planned.minutes()
    );
}

/// Whether an order is a `dwell` line.
fn is_dwell_line(order: &Order) -> bool {
    match order {
        Order::DwellLine(_) => true,
        _ => false,
    }
}

/// Whether an order is a zero after's points.csv row.
fn is_zero_after_row(order: &Order) -> bool {
    match order {
        Order::PointsRow(row) => match row.window.kind {
            WindowKind::ZeroAfter { .. } => true,
            _ => false,
        },
        _ => false,
    }
}

/// Whether an order is the arming's.
fn is_arm(order: &Order) -> bool {
    match order {
        Order::Arm { .. } => true,
        _ => false,
    }
}

/// **The place of the first event of `kind`** among `kinds`, from 0.
fn place_of(kinds: &[EventKind], kind: EventKind) -> Option<usize> {
    // `enumerate` pairs each item with its place, counted from 0.
    for (place, seen) in kinds.iter().enumerate() {
        if *seen == kind {
            return Some(place);
        }
    }
    None
}

/// **Two sweeps share the zero between them**: the first sweep's zero after starts the second,
/// which climbs from its first point again; one arming; config.json written before each save, at
/// the second sweep's start and at the disarming before the silence after.
#[test]
fn two_sweeps_share_the_zero_between_them() {
    let mut setup = fixtures::the_100_mm_example();
    setup.sweeps = 2;
    let mut bench = Bench::new(setup, fixtures::calibrated());
    bench.run_to_the_end();
    bench.assert_no_card_job_in_a_window();

    let mut expected = vec!["silence".to_string(), "zero_before 1/1".to_string()];
    expected.extend(sweep_words(1, 1, &example_up(), &down_from(14_000.0)));
    expected.extend(sweep_words(2, 1, &example_up(), &down_from(14_000.0)));
    expected.push("silence_after".to_string());
    assert_eq!(bench.window_words(), expected);
    let mut sweeps = 0;
    for kind in bench.event_kinds() {
        if kind == EventKind::Sweep {
            sweeps += 1;
        }
    }
    assert_eq!(sweeps, 2);
    assert_eq!(bench.count(is_arm), 1);
    assert_eq!(bench.saves().len(), 48);
    // Before each of the 48 saves, at the second sweep's start, and at the disarming; the end's
    // is the silence after's save's, in the same pass.
    assert_eq!(bench.count(|order| *order == Order::WriteConfig), 48 + 2);
    assert_eq!(bench.sequence.progress().sweeps_done, 2);
    assert_eq!(bench.sequence.state(), ExperimentState::Done);
}

/// **The range rule turns the up leg mid-ramp** (protocol.md, "The range rule"): the thrust passes
/// 135 g, the cell's 90 g of range plus the 45 g moving mass, on the ramp to 11,000 RPM; the ramp
/// stops, the last point dwelled, 10,000 RPM, becomes the top, the leg coasts and zeros, and
/// the down leg runs from 9,500 RPM. The next sweep climbs from its first point again.
#[test]
fn the_range_rule_turns_the_up_leg_mid_ramp() {
    let mut setup = fixtures::the_100_mm_example();
    setup.sweeps = 2;
    let mut bench = Bench::new(setup, fixtures::calibrated());
    bench.thrust_per_rpm_squared = STRONG_THRUST_PER_RPM_SQUARED;
    bench.run_to_the_end();
    bench.assert_no_card_job_in_a_window();

    let up = &example_up()[..8];
    let down = down_from(10_000.0);
    assert_eq!(down.len(), 7);
    let mut expected = vec!["silence".to_string(), "zero_before 1/1".to_string()];
    expected.extend(sweep_words(1, 1, up, &down));
    expected.extend(sweep_words(2, 1, up, &down));
    expected.push("silence_after".to_string());
    assert_eq!(bench.window_words(), expected);

    // The range event, then the turn; the zero at the turn carries in_range, as the point that
    // turned the leg has no row.
    let kinds = bench.event_kinds();
    match (
        place_of(&kinds, EventKind::Range),
        place_of(&kinds, EventKind::Turn),
    ) {
        (Some(range), Some(turn)) => assert!(range < turn, "{kinds:?}"),
        _ => panic!("no range event or no turn: {kinds:?}"),
    }
    for row in bench.rows() {
        let in_range = row.flags.contains(Flag::InRange);
        match row.window.kind {
            WindowKind::ZeroTurn { .. } => assert!(in_range),
            _ => assert!(!in_range, "{:?}", row.window.kind),
        }
    }
    let words = bench.event_text(EventKind::Range).expect("a range event");
    assert!(words.contains("11000 RPM"), "{words}");
}

/// **The range rule before the first dwell turns the leg at once**: the thrust passes the range on
/// the ramp to the first point, so no point was dwelled and the down leg has none; the leg coasts
/// straight to the zero after, which carries `in_range`, as the zero at the turn would have.
#[test]
fn the_range_rule_before_the_first_dwell_flags_the_zero_after() {
    let mut bench = Bench::new(fixtures::the_100_mm_example(), fixtures::calibrated());
    // Over the cell's range as soon as the motor turns, nothing while it is still.
    bench.thrust_offset_g = 200.0;
    bench.run_to_the_end();
    bench.assert_no_card_job_in_a_window();
    assert_eq!(
        bench.window_words(),
        [
            "silence",
            "zero_before 1/1",
            "zero_after 1/1",
            "silence_after"
        ]
    );
    let kinds = bench.event_kinds();
    match (
        place_of(&kinds, EventKind::Range),
        place_of(&kinds, EventKind::Turn),
    ) {
        (Some(range), Some(turn)) => assert!(range < turn, "{kinds:?}"),
        _ => panic!("no range event or no turn: {kinds:?}"),
    }
    let turn = bench.event_text(EventKind::Turn).expect("a turn");
    assert!(turn.contains("before its first dwell"), "{turn}");
    for row in bench.rows() {
        let in_range = row.flags.contains(Flag::InRange);
        match row.window.kind {
            WindowKind::ZeroAfter { .. } => assert!(in_range),
            _ => assert!(!in_range, "{:?}", row.window.kind),
        }
    }
    assert_eq!(bench.sequence.state(), ExperimentState::Done);
}

/// **The range rule in a dwell lets the dwell finish**: the thrust jumps over the range at point
/// 8's dwell; the dwell runs its 10 s, its row carries `in_range`, and the leg turns from it.
#[test]
fn the_range_rule_in_a_dwell_finishes_the_dwell() {
    let mut parameters = fixtures::calibrated();
    // The watch's thrust rule off, so that only the range rule sees the jump.
    parameters.watch_thrust_percent = 0.0;
    let mut bench = Bench::new(fixtures::the_100_mm_example(), parameters);
    let dwell = bench.run_into_dwell(Leg::Up, 8);
    bench.run_for(2 * SECOND_US);
    bench.thrust_offset_g = 100.0;
    let turned = bench.run_until(30 * SECOND_US, |bench| {
        bench.event_kinds().contains(&EventKind::Turn)
    });
    assert!(turned);
    bench.thrust_offset_g = 0.0;
    bench.run_to_the_end();

    let dwells = bench.dwell_windows();
    assert_eq!(dwells[7], dwell);
    assert_eq!(dwell.duration_us(), 10 * SECOND_US);
    for row in bench.rows() {
        match row.window.kind {
            WindowKind::Dwell(point) if point.leg == Leg::Up && point.index == 8 => {
                assert!(row.flags.contains(Flag::InRange));
            }
            _ => assert!(!row.flags.contains(Flag::InRange), "{:?}", row.window.kind),
        }
    }
    let mut expected = vec!["silence".to_string(), "zero_before 1/1".to_string()];
    expected.extend(sweep_words(1, 1, &example_up()[..8], &down_from(10_000.0)));
    expected.push("silence_after".to_string());
    assert_eq!(bench.window_words(), expected);
}

// --- no zero at the turn ------------------------------------------------------------------------

/// **The mount's shift the first baseline's zero at the turn caught**, in g: a load the cell took
/// on in the up leg and kept.
const MOUNT_SHIFT_G: f64 = 1.68;

/// **`setup` with no zero at the turn** (`top_turn_zero=no`). *Struct update syntax*, `..setup`,
/// takes every other field from the setup handed over.
fn without_a_turn_zero(setup: Setup) -> Setup {
    Setup {
        top_turn_zero: false,
        ..setup
    }
}

/// **The windows a sweep with no zero at the turn should open**: [`sweep_words`]' but that zero.
fn sweep_words_running_on(sweep: u32, attempt: u32, up: &[f32], down: &[f32]) -> Vec<String> {
    let turn = format!("zero_turn {sweep}/{attempt}");
    let mut words = Vec::new();
    for word in sweep_words(sweep, attempt, up, down) {
        if word != turn {
            words.push(word);
        }
    }
    words
}

/// **Every speed ordered through the run**, in order.
fn speeds_ordered(bench: &Bench) -> Vec<f32> {
    let mut speeds = Vec::new();
    for (_, order) in &bench.orders {
        if let Order::Speed(target_rpm) = order {
            speeds.push(*target_rpm);
        }
    }
    speeds
}

/// **How many times the run entered `phase`**, as the status line would show it change.
fn times_in(bench: &Bench, phase: Phase) -> usize {
    let mut times = 0;
    for seen in &bench.phases {
        if *seen == Some(phase) {
            times += 1;
        }
    }
    times
}

/// **protocol.md's example with no zero at the turn**: the silence, the arming, the zero before,
/// the 12 dwells up, then straight on into the 11 down, the zero after, the silence after -- 27
/// rows, the zero at the turn's alone missing; the same events, `event kind=turn` saying the motor
/// runs on; the speeds the points' and the zero after's slow-down to the start, so the motor is
/// cut once; the phase `turn` once and `zero` twice; the duration near the plan's, which is shorter
/// than with a zero at the turn by the turn's slow-down, coast and zero and the down leg's climb
/// from rest.
#[test]
fn without_a_zero_at_the_turn_the_example_runs_on_into_its_down_leg() {
    let setup = without_a_turn_zero(fixtures::the_100_mm_example());
    let mut bench = Bench::new(setup.clone(), fixtures::calibrated());
    bench.run_to_the_end();
    bench.assert_no_card_job_in_a_window();

    let mut expected = vec!["silence".to_string(), "zero_before 1/1".to_string()];
    expected.extend(sweep_words_running_on(
        1,
        1,
        &example_up(),
        &down_from(14_000.0),
    ));
    expected.push("silence_after".to_string());
    assert_eq!(bench.window_words(), expected);

    let mut kinds = vec![EventKind::Start, EventKind::Silence, EventKind::Sweep];
    kinds.extend([EventKind::Point; 12]);
    kinds.push(EventKind::Turn);
    kinds.extend([EventKind::Point; 11]);
    kinds.push(EventKind::Silence);
    kinds.push(EventKind::Done);
    assert_eq!(bench.event_kinds(), kinds);
    assert_eq!(
        bench.event_text(EventKind::Turn),
        Some(
            "sweep 1 of 1: the up leg ends at 14000 RPM; no zero at the turn: the motor runs on \
             into the down leg without stopping"
                .to_string()
        )
    );

    let rows = bench.rows();
    assert_eq!(rows.len(), 27);
    for row in &rows {
        assert!(row.flags.is_empty(), "{:?}", row.flags);
        match row.window.kind {
            WindowKind::ZeroTurn { .. } => panic!("a zero at the turn's row"),
            WindowKind::Dwell(point) => {
                let thrust_g = row.means.thrust_g.expect("a dwell's thrust");
                let expected_g = THRUST_PER_RPM_SQUARED * (point.target_rpm as f64).powi(2);
                assert!(
                    (thrust_g - expected_g).abs() < 0.05 + expected_g * 0.01,
                    "{thrust_g}"
                );
            }
            _ => {}
        }
    }

    let mut speeds = example_up();
    speeds.extend(down_from(14_000.0));
    speeds.extend([3000.0, 0.0]);
    assert_eq!(speeds_ordered(&bench), speeds);
    assert_eq!(times_in(&bench, Phase::Turn), 1);
    assert_eq!(times_in(&bench, Phase::Zero), 2);
    assert_eq!(bench.count(is_arm), 1);
    assert_eq!(bench.count(|order| *order == Order::Disarm), 1);
    assert_eq!(bench.sequence.state(), ExperimentState::Done);

    let planned = plan::plan(&setup, &fixtures::calibrated(), true).expect("the plan");
    let with_the_zero = plan::plan(
        &fixtures::the_100_mm_example(),
        &fixtures::calibrated(),
        true,
    )
    .expect("the example's plan");
    assert!(planned.duration_s < with_the_zero.duration_s);
    let done_us = bench
        .first_after(0, |order| match order {
            Order::Event {
                kind: EventKind::Done,
                ..
            } => true,
            _ => false,
        })
        .expect("done");
    let minutes = done_us as f32 / 60e6;
    assert!(
        (minutes - planned.minutes()).abs() < planned.minutes() * 0.15,
        "{minutes} minutes run, {} planned",
        planned.minutes()
    );
}

/// **Without a zero at the turn the down leg is held against the zero before** (protocol.md,
/// points.csv: each row against the last zero before its window): a mount that takes on 1.68 g as
/// the up leg ends shows in every down point's thrust, 1.68 g low, where the zero at the turn
/// takes it out; the zero after, 1.68 g from the zero before, flags `zero_drift` either way.
#[test]
fn without_a_zero_at_the_turn_the_down_leg_is_held_against_the_zero_before() {
    for top_turn_zero in [true, false] {
        let setup = Setup {
            top_turn_zero,
            ..short_setup()
        };
        let mut bench = Bench::new(setup, fixtures::calibrated());
        let turned = bench.run_until(10 * 60 * SECOND_US, |bench| {
            bench.event_kinds().contains(&EventKind::Turn)
        });
        assert!(turned);
        bench.cell_shift_g = MOUNT_SHIFT_G;
        bench.run_to_the_end();
        let mut zero_afters = 0;
        for row in bench.rows() {
            match row.window.kind {
                WindowKind::Dwell(point) => {
                    let thrust_g = row.means.thrust_g.expect("a dwell's thrust");
                    let lifted_g = THRUST_PER_RPM_SQUARED * (point.target_rpm as f64).powi(2);
                    let expected_g = match (point.leg, top_turn_zero) {
                        (Leg::Down, false) => lifted_g - MOUNT_SHIFT_G,
                        (Leg::Down, true) | (Leg::Up, _) => lifted_g,
                    };
                    assert!(
                        (thrust_g - expected_g).abs() < 0.05 + lifted_g * 0.01,
                        "{top_turn_zero}: {:?} {thrust_g} g, {expected_g} g expected",
                        point
                    );
                }
                WindowKind::ZeroAfter { .. } => {
                    zero_afters += 1;
                    assert!(row.flags.contains(Flag::ZeroDrift), "{top_turn_zero}");
                }
                _ => {}
            }
        }
        assert_eq!(zero_afters, 1);
    }
}

/// **Each rule that turns the up leg turns it straight into the down leg** with no zero at the
/// turn (protocol.md, "The range rule"): the range rule on the ramp to 11,000 RPM and in point 8's
/// dwell each make the last point dwelled, 10,000 RPM, the top, and the down leg runs on from
/// 9,500 with no zero between -- the first zero after the turn, which carries `in_range` for a
/// turn outside a dwell, being the zero after; and a range turn before the first dwell, with no
/// down leg, still comes down to the zero after, its turn saying nothing of running on.
#[test]
fn without_a_zero_at_the_turn_each_rule_turns_the_leg_straight_into_the_down_leg() {
    // On the ramp to 11,000 RPM.
    let mut bench = Bench::new(
        without_a_turn_zero(fixtures::the_100_mm_example()),
        fixtures::calibrated(),
    );
    bench.thrust_per_rpm_squared = STRONG_THRUST_PER_RPM_SQUARED;
    bench.run_to_the_end();
    bench.assert_no_card_job_in_a_window();
    let up = &example_up()[..8];
    let down = down_from(10_000.0);
    let mut expected = vec!["silence".to_string(), "zero_before 1/1".to_string()];
    expected.extend(sweep_words_running_on(1, 1, up, &down));
    expected.push("silence_after".to_string());
    assert_eq!(bench.window_words(), expected);
    let kinds = bench.event_kinds();
    match (
        place_of(&kinds, EventKind::Range),
        place_of(&kinds, EventKind::Turn),
    ) {
        (Some(range), Some(turn)) => assert!(range < turn, "{kinds:?}"),
        _ => panic!("no range event or no turn: {kinds:?}"),
    }
    let turn = bench.event_text(EventKind::Turn).expect("a turn");
    assert!(
        turn.contains("ends at 10000 RPM; no zero at the turn"),
        "{turn}"
    );
    for row in bench.rows() {
        let in_range = row.flags.contains(Flag::InRange);
        match row.window.kind {
            WindowKind::ZeroAfter { .. } => assert!(in_range),
            _ => assert!(!in_range, "{:?}", row.window.kind),
        }
    }
    // The ramp to point 9 was ordered, then the down leg's first point, nothing between.
    let mut speeds = example_up()[..9].to_vec();
    speeds.extend(down.iter().copied());
    speeds.extend([3000.0, 0.0]);
    assert_eq!(speeds_ordered(&bench), speeds);

    // In point 8's dwell: the dwell finishes, its row `in_range`, and the leg runs on from it.
    let mut parameters = fixtures::calibrated();
    parameters.watch_thrust_percent = 0.0;
    let mut bench = Bench::new(
        without_a_turn_zero(fixtures::the_100_mm_example()),
        parameters,
    );
    bench.run_into_dwell(Leg::Up, 8);
    bench.run_for(2 * SECOND_US);
    bench.thrust_offset_g = 100.0;
    let turned = bench.run_until(30 * SECOND_US, |bench| {
        bench.event_kinds().contains(&EventKind::Turn)
    });
    assert!(turned);
    bench.thrust_offset_g = 0.0;
    bench.run_to_the_end();
    let mut expected = vec!["silence".to_string(), "zero_before 1/1".to_string()];
    expected.extend(sweep_words_running_on(1, 1, up, &down));
    expected.push("silence_after".to_string());
    assert_eq!(bench.window_words(), expected);
    for row in bench.rows() {
        match row.window.kind {
            WindowKind::Dwell(point) if point.leg == Leg::Up && point.index == 8 => {
                assert!(row.flags.contains(Flag::InRange));
            }
            _ => assert!(!row.flags.contains(Flag::InRange), "{:?}", row.window.kind),
        }
    }
    let mut speeds = up.to_vec();
    speeds.extend(down.iter().copied());
    speeds.extend([3000.0, 0.0]);
    assert_eq!(speeds_ordered(&bench), speeds);

    // Before the first dwell: no down leg, so down to the zero after, which carries `in_range`.
    let mut bench = Bench::new(
        without_a_turn_zero(fixtures::the_100_mm_example()),
        fixtures::calibrated(),
    );
    bench.thrust_offset_g = 200.0;
    bench.run_to_the_end();
    assert_eq!(
        bench.window_words(),
        [
            "silence",
            "zero_before 1/1",
            "zero_after 1/1",
            "silence_after"
        ]
    );
    let turn = bench.event_text(EventKind::Turn).expect("a turn");
    assert_eq!(turn, "sweep 1 of 1: the up leg ends before its first dwell");
    for row in bench.rows() {
        let in_range = row.flags.contains(Flag::InRange);
        match row.window.kind {
            WindowKind::ZeroAfter { .. } => assert!(in_range),
            _ => assert!(!in_range, "{:?}", row.window.kind),
        }
    }
    assert_eq!(bench.sequence.state(), ExperimentState::Done);
}

/// **A stop in the down leg, then Retry**, with no zero at the turn: the watch stops the run in
/// the down leg's first dwell, whose recording is kept, flagged `aborted`, the stop kept in the
/// down leg; Retry runs the sweep again as attempt 2 from its arming and its zero before, as after
/// any stop, and that attempt runs on from its top with no zero at the turn.
#[test]
fn without_a_zero_at_the_turn_a_stop_in_the_down_leg_retries_the_sweep_from_its_zero_before() {
    let mut bench = Bench::new(without_a_turn_zero(short_setup()), fixtures::calibrated());
    bench.run_into_dwell(Leg::Down, 1);
    bench.run_for(3 * SECOND_US);
    bench.thrust_offset_g = -0.48 * THRUST_PER_RPM_SQUARED * 4500.0 * 4500.0;
    let stopped = bench.run_until(2 * SECOND_US, |bench| {
        bench.sequence.state() == ExperimentState::Waiting
    });
    assert!(stopped, "the watch did not fire");
    let stops = bench.sequence.stops();
    assert_eq!(
        (
            stops[0].sweep,
            stops[0].attempt,
            stops[0].leg,
            stops[0].point
        ),
        (Some(1), Some(1), Some(Leg::Down), Some(1))
    );
    bench.thrust_offset_g = 0.0;
    bench.run_for(12 * SECOND_US);
    let orders = match bench.sequence.retry(true, bench.now_us) {
        Ok(orders) => orders,
        Err(refusal) => panic!("{refusal:?}"),
    };
    for order in orders {
        bench.carry_out(order);
    }
    bench.run_to_the_end();
    bench.assert_no_card_job_in_a_window();

    let up = [3000.0, 4000.0, 5000.0];
    let down = [4500.0, 3500.0];
    let mut expected = vec!["silence".to_string(), "zero_before 1/1".to_string()];
    for (place, target) in up.iter().enumerate() {
        expected.push(format!("dwell 1/1 up {} {target:.0}", place + 1));
    }
    expected.push("dwell 1/1 down 1 4500".to_string());
    expected.push("zero_before 1/2".to_string());
    expected.extend(sweep_words_running_on(1, 2, &up, &down));
    expected.push("silence_after".to_string());
    assert_eq!(bench.window_words(), expected);
    let mut aborted = Vec::new();
    for row in bench.rows() {
        if row.flags.contains(Flag::Aborted) {
            aborted.push(row.window.kind);
        }
    }
    assert_eq!(aborted.len(), 1);
    match aborted[0] {
        WindowKind::Dwell(point) => assert_eq!((point.leg, point.index), (Leg::Down, 1)),
        kind => panic!("{kind:?}"),
    }
    assert_eq!(bench.sequence.state(), ExperimentState::Done);
    assert_eq!(bench.sequence.progress().attempt, 2);
}

/// **A bench stopped by the watch in point 6's dwell**: the thrust falls 48 % three seconds into
/// it, as a lost blade's would (protocol.md, "The watch").
fn stopped_in_a_dwell() -> (Bench, Window) {
    let mut bench = Bench::new(fixtures::the_100_mm_example(), fixtures::calibrated());
    let dwell = bench.run_into_dwell(Leg::Up, 6);
    bench.run_for(3 * SECOND_US);
    bench.thrust_offset_g = -0.48 * THRUST_PER_RPM_SQUARED * 8000.0 * 8000.0;
    let stopped = bench.run_until(2 * SECOND_US, |bench| {
        bench.sequence.state() == ExperimentState::Waiting
    });
    assert!(stopped, "the watch did not fire");
    (bench, dwell)
}

/// **A stop in a dwell keeps its recording** (protocol.md, "A stop"): the watch's stop, the
/// banner at once in `event kind=stopped`, the recording run to its end and saved, its row flagged
/// `aborted`, the stopped page once it has ended, config.json and the flush, the card released.
#[test]
fn a_stop_in_a_dwell_keeps_its_recording() {
    let (mut bench, dwell) = stopped_in_a_dwell();
    let stop_us = bench.now_us;
    let watch_stops = bench.count(|order| match order {
        Order::Stop {
            reason: StopReason::Watch(WatchRule::Thrust),
            ..
        } => true,
        _ => false,
    });
    assert_eq!(watch_stops, 1);
    let banner = bench.sequence.banner().expect("a banner while waiting");
    assert!(banner.contains("thrust"), "{banner}");
    assert!(banner.contains("sweep 1, up leg, point 6"), "{banner}");
    assert_eq!(bench.event_text(EventKind::Stopped), Some(banner.clone()));
    assert_eq!(bench.sequence.config_state(), ConfigState::Running);
    assert_eq!(bench.sequence.phase(), None);
    // The recording is kept: no retry until its files are written.
    match bench.sequence.retry(true, bench.now_us) {
        Err(refusal) => assert_eq!(refusal.code, "busy"),
        Ok(_) => panic!("a retry while the stopped recording runs"),
    }

    bench.run_for(12 * SECOND_US);
    bench.assert_no_card_job_in_a_window();
    // The window ran its 10 s; the stopped page came after its end.
    assert_eq!(bench.dwell_windows().last(), Some(&dwell));
    let shown_us = bench
        .first_after(stop_us, is_stopped_page)
        .expect("the stopped page");
    assert!(shown_us >= dwell.end_us);
    let mut aborted = Vec::new();
    for row in bench.rows() {
        if row.flags.contains(Flag::Aborted) {
            aborted.push(row);
        }
    }
    assert_eq!(aborted.len(), 1);
    assert_eq!(aborted[0].window, dwell);
    match aborted[0].watch.thrust {
        Some(share) => assert!(share <= -1.0, "{share}"),
        None => panic!("the thrust rule's excursion"),
    }
    let last_save = bench.saves().pop().expect("the stopped dwell's save");
    assert_eq!(last_save.window, dwell);
    assert_eq!(last_save.files[0].row.file, "audio/sweep1_up_06_top.wav");
    assert_eq!(bench.count(|order| *order == Order::ReleaseCard), 1);
    assert_eq!(bench.holds, 0);

    let stops = bench.sequence.stops();
    assert_eq!(stops.len(), 1);
    assert_eq!(stops[0].sweep, Some(1));
    assert_eq!(stops[0].attempt, Some(1));
    assert_eq!(stops[0].leg, Some(Leg::Up));
    assert_eq!(stops[0].point, Some(6));
    match &stops[0].why {
        WaitReason::Stopped(stop) => {
            assert_eq!(stop.reason, StopReason::Watch(WatchRule::Thrust))
        }
        other => panic!("not a stop: {other:?}"),
    }
}

/// **A propeller that shakes the stand twice as hard is stopped by the watch's vibration rule**,
/// as any rule stops it (protocol.md, "The watch"): the motor alone's levels through point 6's
/// settle, then y three times its level from 3 s into its dwell -- 2.03 g to 6.09 g at 8,000
/// RPM, +200 % -- and 0.5 s later the stop `watch_vibration`, the banner naming the axis, the dwell
/// kept and flagged `aborted` with its excursion past its band, and Retry asking for the
/// inspection.
#[test]
fn the_vibration_rule_stops_a_run_as_the_watch_does() {
    let mut bench = Bench::new(fixtures::the_100_mm_example(), fixtures::calibrated());
    let dwell = bench.run_into_dwell(Leg::Up, 6);
    bench.run_for(3 * SECOND_US);
    let rose_us = bench.now_us;
    bench.vibration_gain = [1.0, 3.0, 1.0];
    let stopped = bench.run_until(2 * SECOND_US, |bench| {
        bench.sequence.state() == ExperimentState::Waiting
    });
    assert!(stopped, "the vibration rule did not fire");
    // Ten blocks of 50 ms, the first in the pass after the rise.
    assert!(
        bench.now_us - rose_us >= 450_000,
        "{}",
        bench.now_us - rose_us
    );
    assert!(
        bench.now_us - rose_us <= 560_000,
        "{}",
        bench.now_us - rose_us
    );
    let stops = bench.count(|order| match order {
        Order::Stop {
            reason: StopReason::Watch(WatchRule::Vibration),
            value,
        } => match value.parse::<f32>() {
            Ok(excursion) => (excursion - 200.0).abs() < 2.0,
            Err(_) => false,
        },
        _ => false,
    });
    assert_eq!(stops, 1);
    let banner = bench.sequence.banner().expect("a banner while waiting");
    assert!(
        banner.starts_with("Stopped by the watch: vibration y rose 200 % in 0.5 s at 8,000 RPM"),
        "{banner}"
    );
    assert!(banner.contains("sweep 1, up leg, point 6"), "{banner}");
    assert!(banner.ends_with("Unplug the charger to inspect the propeller."));
    bench.vibration_gain = [1.0; 3];
    bench.run_for(12 * SECOND_US);
    let mut aborted = Vec::new();
    for row in bench.rows() {
        if row.flags.contains(Flag::Aborted) {
            aborted.push(row);
        }
    }
    assert_eq!(aborted.len(), 1);
    assert_eq!(aborted[0].window, dwell);
    match aborted[0].watch.vibration {
        Some(share) => assert!(share >= 1.0, "{share}"),
        None => panic!("the vibration rule's excursion"),
    }
    match bench.sequence.retry(false, bench.now_us) {
        Err(refusal) => assert_eq!(refusal.code, "inspection_needed"),
        Ok(_) => panic!("a retry without the inspection"),
    }
}

/// **The vibration's thresholds are the experiment's own**, its setup's, not the parameters the
/// firmware copied: the same rise in a run whose setup turned the rule off (0 %) stops nothing,
/// though the parameters handed over keep 100 %; and every row has no vibration excursion.
#[test]
fn the_vibration_rule_runs_with_the_setup_s_values() {
    let mut setup = short_setup();
    setup.vibration.watch_percent = 0.0;
    let parameters = fixtures::calibrated();
    assert_eq!(parameters.watch_vibration_percent, 100.0);
    let mut bench = Bench::new(setup, parameters);
    bench.run_into_dwell(Leg::Up, 2);
    bench.vibration_gain = [3.0; 3];
    bench.run_to_the_end();
    assert_eq!(bench.sequence.state(), ExperimentState::Done);
    assert!(bench.sequence.stops().is_empty());
    for row in bench.rows() {
        assert_eq!(row.watch.vibration, None, "{:?}", row.window);
    }
}

/// **The vibration rule's floor is the experiment's own too**: the setup's 5 g, not the 1 g of the
/// parameters the firmware copied. The rise that stops a run at the defaults -- y three times its
/// level from 3 s into point 6's dwell, 2.03 g to 6.09 g at 8,000 RPM, 4.06 g above its median --
/// stays under the setup's floor: no stop, and the dwell's excursion 4.06 g of a 5 g band, where
/// the parameters' floor would have made its band the median's 2.03 g and fired.
#[test]
fn the_vibration_rule_takes_the_setup_s_floor() {
    let mut setup = fixtures::the_100_mm_example();
    setup.vibration.watch_floor_g = 5.0;
    let parameters = fixtures::calibrated();
    assert_eq!(parameters.watch_vibration_floor_g, 1.0);
    let mut bench = Bench::new(setup, parameters);
    let dwell = bench.run_into_dwell(Leg::Up, 6);
    bench.run_for(3 * SECOND_US);
    bench.vibration_gain = [1.0, 3.0, 1.0];
    let stopped = bench.run_until(2 * SECOND_US, |bench| {
        bench.sequence.state() == ExperimentState::Waiting
    });
    assert!(!stopped, "the vibration rule fired under the setup's floor");
    bench.vibration_gain = [1.0; 3];
    bench.run_for(12 * SECOND_US);
    assert!(bench.sequence.stops().is_empty());
    let mut found = None;
    for row in bench.rows() {
        if row.window == dwell {
            found = Some(row);
        }
    }
    let row = found.expect("point 6's row");
    match row.watch.vibration {
        // 4.06 g of 5 g, about 0.81: inside the band, where of the median's 2.03 g it is 2.
        Some(share) => assert!(share > 0.7 && share < 0.9, "{share}"),
        None => panic!("the vibration rule's excursion"),
    }
}

/// **The vibration ceiling stops the run where the motor turns, a ramp too** (protocol.md,
/// "Limits"): motor.rs's stop `vibration_high` on the way up to point 3 -- no dwell, the watch not
/// armed -- reaches the run through the stops the motor counts, as the power limit's does: the
/// run waits, its banner from the stop's value, the motor's speed in it and not the point's
/// target, the stop kept in config.json's stops where it came, and Retry asks for the
/// inspection.
#[test]
fn the_vibration_ceiling_stops_a_ramp_through_the_motor_s_stops() {
    let mut bench = Bench::new(short_setup(), fixtures::calibrated());
    let ramping = bench.run_until(20 * 60 * SECOND_US, |bench| {
        bench.sequence.phase() == Some(Phase::Ramp)
            && bench.sequence.status(bench.now_us).point == Some(3)
    });
    assert!(ramping);
    bench.motor_stop(StopReason::VibrationHigh, "y:11.42:11:4610");
    bench.pass();
    assert_eq!(bench.sequence.state(), ExperimentState::Waiting);
    let banner = bench.sequence.banner().expect("a banner");
    assert_eq!(
        banner,
        "Stopped by the vibration ceiling: the y axis at 11.42 g RMS over 0.5 s, above its 11 g, \
         at 4,610 RPM, sweep 1, up leg, point 3. Unplug the charger to inspect the propeller."
    );
    let stops = bench.sequence.stops();
    assert_eq!(stops.len(), 1);
    assert_eq!((stops[0].leg, stops[0].point), (Some(Leg::Up), Some(3)));
    match &stops[0].why {
        WaitReason::Stopped(stop) => {
            assert_eq!(stop.reason, StopReason::VibrationHigh);
            assert_eq!(stop.value, "y:11.42:11:4610");
        }
        other => panic!("not a stop: {other:?}"),
    }
    bench.run_for(2 * SECOND_US);
    match bench.sequence.retry(false, bench.now_us) {
        Err(refusal) => assert_eq!(refusal.code, "inspection_needed"),
        Ok(_) => panic!("a retry without the inspection"),
    }
}

/// **Retry runs the stopped sweep again as its next attempt** (protocol.md, "After a stop"):
/// refused without the inspection, then the inspection confirmed, the card held, the motor
/// armed, still, a zero, and the sweep from its first point as attempt 2, its files named for
/// the first retry.
#[test]
fn retry_runs_the_sweep_again_as_its_next_attempt() {
    let (mut bench, _) = stopped_in_a_dwell();
    bench.thrust_offset_g = 0.0;
    bench.run_for(12 * SECOND_US);
    match bench.sequence.retry(false, bench.now_us) {
        Err(refusal) => assert_eq!(refusal.code, "inspection_needed"),
        Ok(_) => panic!("a retry without the inspection"),
    }
    let retry_us = bench.now_us;
    let orders = match bench.sequence.retry(true, retry_us) {
        Ok(orders) => orders,
        Err(refusal) => panic!("{refusal:?}"),
    };
    let mut kinds = Vec::new();
    for order in &orders {
        if let Order::Event { kind, .. } = order {
            kinds.push(*kind);
        }
    }
    assert_eq!(kinds, [EventKind::Inspected, EventKind::Retry]);
    assert!(orders.contains(&Order::HoldCard));
    assert!(orders.contains(&Order::WriteConfig));
    assert!(orders.contains(&Order::Arm {
        speed_cap_rpm: 14_000.0 * SPEED_CAP_SHARE,
        zero_only: false,
        direction: Direction::Normal,
    }));
    for order in orders {
        bench.carry_out(order);
    }
    assert_eq!(bench.sequence.stops()[0].inspected_us, Some(retry_us));
    assert_eq!(bench.sequence.state(), ExperimentState::Running);
    bench.run_to_the_end();
    bench.assert_no_card_job_in_a_window();

    let mut expected = vec!["silence".to_string(), "zero_before 1/1".to_string()];
    for (place, target) in example_up()[..6].iter().enumerate() {
        expected.push(format!("dwell 1/1 up {} {target:.0}", place + 1));
    }
    expected.push("zero_before 1/2".to_string());
    expected.extend(sweep_words(1, 2, &example_up(), &down_from(14_000.0)));
    expected.push("silence_after".to_string());
    assert_eq!(bench.window_words(), expected);
    let saves = bench.saves();
    let retried = &saves[7];
    assert_eq!(
        retried.files[0].row.file,
        "audio/sweep1_retry1_up_01_top.wav"
    );
    assert_eq!(bench.sequence.state(), ExperimentState::Done);
    assert_eq!(bench.sequence.progress().attempt, 2);
    // Held again at the retry, released at the stop and at the end.
    assert_eq!(bench.count(|order| *order == Order::HoldCard), 1);
    assert_eq!(bench.count(|order| *order == Order::ReleaseCard), 2);
    assert_eq!(bench.holds, 0);
}

/// **End after a stop** ends it: the card, released while the run waited, held again before the
/// writes; disarmed, `event kind=ended`, config.json, the flush, the marker removed; no second
/// stop; the card released once the writes are done.
#[test]
fn end_after_a_stop_ends_without_a_second_stop() {
    let (mut bench, _) = stopped_in_a_dwell();
    bench.run_for(12 * SECOND_US);
    assert_eq!(bench.holds, 0);
    let orders = bench.sequence.end("browser1", bench.now_us);
    assert_eq!(
        orders,
        [
            Order::HoldCard,
            Order::Disarm,
            Order::Event {
                kind: EventKind::Ended,
                text: "ended by browser1".to_string(),
            },
            Order::WriteConfig,
            Order::Flush,
            Order::RemoveMarker,
        ]
    );
    for order in orders {
        bench.carry_out(order);
    }
    assert_eq!(bench.sequence.state(), ExperimentState::Ended);
    assert_eq!(bench.sequence.config_state(), ConfigState::Ended);
    assert_eq!(bench.sequence.banner(), None);
    bench.run_for(2 * SECOND_US);
    assert_eq!(bench.holds, 0);
    // Ended, it ends no more.
    assert!(bench.sequence.end("browser1", bench.now_us).is_empty());
}

/// **End while running stops for the client first**: the client's stop, ended at once; the dwell
/// in progress runs to its end and is kept, `aborted`; then the last writes and the card released;
/// and the motor, which was turning, disarmed only once it has read 0 for 3 s, its frames going
/// through the coast so that the ESC has had its zero throttle.
#[test]
fn end_while_running_stops_for_the_client_first() {
    let mut bench = Bench::new(fixtures::the_100_mm_example(), fixtures::calibrated());
    let dwell = bench.run_into_dwell(Leg::Up, 3);
    bench.run_for(SECOND_US);
    let orders = bench.sequence.end("usb", bench.now_us);
    assert_eq!(
        orders,
        [
            Order::Stop {
                reason: StopReason::Client,
                value: "usb".to_string(),
            },
            Order::Event {
                kind: EventKind::Ended,
                text: "ended by usb".to_string(),
            },
        ]
    );
    let end_us = bench.now_us;
    for order in orders {
        bench.carry_out(order);
    }
    assert_eq!(bench.sequence.state(), ExperimentState::Ended);
    bench.run_for(12 * SECOND_US);
    let disarmed_us = bench
        .first_after(end_us, |order| *order == Order::Disarm)
        .expect("disarmed");
    assert!(disarmed_us - end_us > AFTER_COAST_US, "{disarmed_us}");
    assert_eq!(bench.count(|order| *order == Order::Disarm), 1);
    bench.assert_no_card_job_in_a_window();
    let rows = bench.rows();
    let last = rows.last().expect("the dwell's row");
    assert_eq!(last.window, dwell);
    assert!(last.flags.contains(Flag::Aborted));
    let last_save = bench.saves().pop().expect("the dwell's save");
    assert_eq!(last_save.window, dwell);
    assert_eq!(bench.count(|order| *order == Order::RemoveMarker), 1);
    assert_eq!(bench.count(|order| *order == Order::ReleaseCard), 1);
    assert_eq!(bench.holds, 0);
    assert_eq!(bench.sequence.stops()[0].point, Some(3));
}

/// **The heartbeat stops the run and asks for no inspection** (protocol.md, "Limits", "After a
/// stop"): the last live client lost in a settle; the run waits at once, the stopped page and
/// the files with no window to wait for; Retry needs no `inspected=yes`.
#[test]
fn the_heartbeat_stops_the_run_and_asks_no_inspection() {
    let mut bench = Bench::new(fixtures::the_100_mm_example(), fixtures::calibrated());
    let settling = bench.run_until(20 * 60 * SECOND_US, |bench| {
        bench.sequence.phase() == Some(Phase::Settle)
            && bench.sequence.status(bench.now_us).point == Some(3)
    });
    assert!(settling);
    bench.motor_stop(StopReason::Heartbeat, "0");
    let stop_us = bench.now_us;
    bench.pass();
    assert_eq!(bench.sequence.state(), ExperimentState::Waiting);
    assert!(bench.first_after(stop_us, is_stopped_page).is_some());
    let banner = bench.sequence.banner().expect("a banner");
    assert!(banner.contains("sweep 1, up leg, point 3"), "{banner}");
    bench.run_for(SECOND_US);
    assert_eq!(bench.count(|order| *order == Order::ReleaseCard), 1);
    let orders = match bench.sequence.retry(false, bench.now_us) {
        Ok(orders) => orders,
        Err(refusal) => panic!("{refusal:?}"),
    };
    assert!(!orders.contains(&Order::Event {
        kind: EventKind::Inspected,
        text: "the propeller was inspected".to_string(),
    }));
    for order in orders {
        bench.carry_out(order);
    }
    bench.run_to_the_end();
    assert_eq!(bench.sequence.state(), ExperimentState::Done);
    assert_eq!(bench.holds, 0);
}

/// **An arming that fails waits, with no inspection**, as nothing turned: the ESC silent at the
/// arming after the silence; the banner says so; Retry arms again and the run goes on.
#[test]
fn an_arming_that_fails_waits_without_an_inspection() {
    let mut bench = Bench::new(short_setup(), fixtures::calibrated());
    bench.arm_fails = Some("esc_silent");
    let waiting = bench.run_until(60 * SECOND_US, |bench| {
        bench.sequence.state() == ExperimentState::Waiting
    });
    assert!(waiting);
    match &bench.sequence.stops()[0].why {
        WaitReason::NotArmed { code, .. } => assert_eq!(code, "esc_silent"),
        other => panic!("{other:?}"),
    }
    assert!(!bench.sequence.stops()[0].why.needs_inspection());
    let banner = bench.sequence.banner().expect("a banner");
    assert!(banner.contains("did not arm"), "{banner}");
    bench.run_for(SECOND_US);
    let orders = match bench.sequence.retry(false, bench.now_us) {
        Ok(orders) => orders,
        Err(refusal) => panic!("{refusal:?}"),
    };
    for order in orders {
        bench.carry_out(order);
    }
    bench.run_to_the_end();
    assert_eq!(bench.sequence.state(), ExperimentState::Done);
    let mut expected = vec!["silence".to_string(), "zero_before 1/2".to_string()];
    expected.extend(sweep_words(
        1,
        2,
        &[3000.0, 4000.0, 5000.0],
        &[4500.0, 3500.0],
    ));
    expected.push("silence_after".to_string());
    assert_eq!(bench.window_words(), expected);
}

/// **A slow card stretches the settle, never a window**: a card writing 0.4 MB/s needs 11 s for a
/// dwell's 4.5 MB, longer than the next settle; the settle waits in `phase=save`, every window
/// keeps its length, and no card job runs inside one.
#[test]
fn a_slow_card_stretches_the_settle_never_a_window() {
    let mut bench = Bench::new(short_setup(), fixtures::calibrated());
    bench.card_bytes_per_second = 400_000.0;
    bench.run_to_the_end();
    bench.assert_no_card_job_in_a_window();
    assert!(bench.phases.contains(&Some(Phase::Save)));
    for (_, window) in &bench.windows {
        let expected_us = match window.kind {
            WindowKind::Silence | WindowKind::Dwell(_) | WindowKind::SilenceAfter => 10 * SECOND_US,
            _ => 5 * SECOND_US,
        };
        assert_eq!(window.duration_us(), expected_us);
    }
    // Each dwell starts only once the save before it is written: 4,472,448 bytes at 0.4 MB/s.
    let dwells = bench.dwell_windows();
    for pair in dwells.windows(2) {
        assert!(pair[1].start_us - pair[0].end_us > 11 * SECOND_US);
    }
    assert_eq!(bench.sequence.state(), ExperimentState::Done);
}

/// **A dry run marks every row, line and status**: the ESC armed at zero throttle only, the
/// speed the plant's, no calibration and no `pole_pairs` needed, `dry_run` on every points.csv
/// row and `dwell` line and in the status line's flags.
#[test]
fn a_dry_run_marks_every_row_and_line() {
    let mut setup = short_setup();
    setup.dry_run = true;
    let mut bench = Bench::new(setup, RunParameters::default());
    // The closure counts the passes whose status lacks the flag: `mut` and captured by the
    // closure, which may change it because `run_until` takes an `FnMut`.
    let mut unmarked = 0;
    let finished = bench.run_until(20 * 60 * SECOND_US, |bench| {
        let status = bench.sequence.status(bench.now_us);
        if !status.flags.contains(Flag::DryRun) {
            unmarked += 1;
        }
        bench.sequence.state() == ExperimentState::Done
    });
    assert!(finished);
    assert_eq!(unmarked, 0, "a status without dry_run");
    bench.run_for(2 * SECOND_US);
    assert!(bench.has(&Order::Arm {
        speed_cap_rpm: 5000.0 * SPEED_CAP_SHARE,
        zero_only: true,
        direction: Direction::Normal,
    }));
    for row in bench.rows() {
        assert!(row.flags.contains(Flag::DryRun));
        assert_eq!(row.means.thrust_g, None);
        if let WindowKind::Dwell(point) = row.window.kind {
            let rpm = row.means.rpm.expect("the plant's speed");
            assert!((rpm - point.target_rpm as f64).abs() < point.target_rpm as f64 * 0.005);
        }
    }
    for (_, order) in &bench.orders {
        if let Order::DwellLine(line) = order {
            assert!(line.flags.contains(Flag::DryRun));
        }
    }
    assert_eq!(bench.sequence.weighed_mass_g(), None);
}

/// **A propeller that pushes is said once**: its thrust below zero by more than 1 % of the cell's
/// rating, `warning pushing` with the thrust and the way it turned, the ESC's own here; the run
/// goes on to its end, the force stop guarding the cell both ways.
#[test]
fn a_pushing_propeller_is_warned_of_once_and_the_run_goes_on() {
    let mut bench = Bench::new(short_setup(), fixtures::calibrated());
    bench.thrust_per_rpm_squared = -THRUST_PER_RPM_SQUARED;
    bench.run_to_the_end();
    let mut pushing = Vec::new();
    for (_, order) in &bench.orders {
        if let Order::Warning {
            code: "pushing",
            text,
        } = order
        {
            pushing.push(text.clone());
        }
    }
    assert_eq!(pushing.len(), 1, "{pushing:?}");
    assert!(
        pushing[0].starts_with("the propeller pushes: -"),
        "{}",
        pushing[0]
    );
    assert!(pushing[0].contains("counter-clockwise"), "{}", pushing[0]);
    assert!(bench.event_kinds().contains(&EventKind::Done));

    // Lifting, nothing is said.
    let mut lifting = Bench::new(short_setup(), fixtures::calibrated());
    lifting.run_to_the_end();
    for (_, order) in &lifting.orders {
        assert!(
            !matches!(
                order,
                Order::Warning {
                    code: "pushing",
                    ..
                }
            ),
            "{order:?}"
        );
    }
}

/// **A microphone silent through the silence is left out for the run**: its warning, no
/// file of zeros, and not asked for again.
#[test]
fn a_silent_microphone_is_left_out_for_the_run() {
    let mut bench = Bench::new(short_setup(), fixtures::calibrated());
    bench.silent = vec![Position::Top];
    bench.run_to_the_end();
    let mut warnings = Vec::new();
    for (_, order) in &bench.orders {
        if let Order::Warning { code, text } = order {
            warnings.push((*code, text.clone()));
        }
    }
    assert_eq!(warnings.len(), 1);
    assert_eq!(warnings[0].0, "microphone_silent");
    assert!(warnings[0].1.contains("top"), "{}", warnings[0].1);
    for (_, order) in &bench.orders {
        if let Order::OpenWindow {
            window,
            microphones,
            ..
        } = order
        {
            match window.kind {
                WindowKind::Silence => assert_eq!(microphones, &Position::ALL.to_vec()),
                WindowKind::Dwell(_) | WindowKind::SilenceAfter => {
                    assert_eq!(microphones, &vec![Position::Plane, Position::Bottom])
                }
                _ => assert!(microphones.is_empty()),
            }
        }
    }
    for save in bench.saves() {
        assert_eq!(save.files.len(), 3);
        for file in &save.files {
            assert!(!file.row.file.contains("top"), "{}", file.row.file);
        }
    }
    for row in bench.rows() {
        assert_eq!(row.means.sound_top_dba, None);
    }
}

/// **A card that fails ends the run after the dwell in progress** (protocol.md, `warning card`):
/// the dwell runs its 10 s, its row flagged `card_error`; then ended, the motor brought down from
/// the point's 6,000 RPM to the start's 3,000 at 1,000 RPM/s, a stop the run plans, then zero
/// throttle, and the motor disarmed once it has coasted to 0 and read it for 3 s, never in the
/// zero's pass.
#[test]
fn a_card_failure_ends_the_run_after_the_dwell_in_progress() {
    let mut bench = Bench::new(fixtures::the_100_mm_example(), fixtures::calibrated());
    let dwell = bench.run_into_dwell(Leg::Up, 4);
    bench.card_fails_at_us = Some(bench.now_us + SECOND_US);
    bench.run_to_the_end();
    assert_eq!(bench.sequence.state(), ExperimentState::Ended);
    assert_eq!(bench.dwell_windows().last(), Some(&dwell));
    assert_eq!(dwell.duration_us(), 10 * SECOND_US);
    let last = bench.rows().pop().expect("the dwell's row");
    assert_eq!(last.window, dwell);
    assert!(last.flags.contains(Flag::CardError));
    // Down to the start, then zero throttle, then the coast, then the disarming.
    let slowing_us = bench
        .first_after(dwell.end_us, |order| *order == Order::Speed(3000.0))
        .expect("the start as the target");
    let disarmed_us = bench
        .first_after(dwell.end_us, |order| *order == Order::Disarm)
        .expect("disarmed");
    let coasted_us = bench
        .first_after(dwell.end_us, |order| *order == Order::Speed(0.0))
        .expect("zero throttle");
    // 3,000 RPM at 1,000 RPM/s: 3 s, give or take a pass.
    let came_down_us = coasted_us - slowing_us;
    assert!(
        (came_down_us - 3 * SECOND_US).abs() <= 2 * PASS_US,
        "{came_down_us}"
    );
    assert!(disarmed_us - coasted_us > AFTER_COAST_US, "{disarmed_us}");
    let words = bench.event_text(EventKind::Ended).expect("ended");
    assert!(words.contains("card"), "{words}");
    assert_eq!(bench.holds, 0);
}

/// **A page never drawn holds a window back half a second, no more** -- a display that has
/// failed delays each recording and stalls none: every recording is ordered at the first pass
/// [`SCREEN_WAIT_US`] after its page was last asked for, and starts where that page said, with the
/// passes on the half second's grid, and off it every 3 ms, as the board's never land on it.
#[test]
fn a_page_never_drawn_holds_a_window_back_half_a_second() {
    for pass_us in [PASS_US, 3_000] {
        let mut bench = Bench::new(short_setup(), fixtures::calibrated());
        bench.pass_us = pass_us;
        bench.draw_us = None;
        bench.run_to_the_end();
        assert_eq!(bench.sequence.state(), ExperimentState::Done, "{pass_us}");
        let mut recordings = 0;
        for (ordered_us, window) in &bench.windows {
            if !window.kind.records() {
                continue;
            }
            recordings += 1;
            let mut asked_us = None;
            for (page_us, page) in &bench.pages {
                if page == window && page_us <= ordered_us {
                    asked_us = Some(*page_us);
                }
            }
            let asked_us = asked_us.expect("its page");
            assert!(*ordered_us - asked_us >= SCREEN_WAIT_US, "{pass_us}");
            assert!(
                *ordered_us - asked_us < SCREEN_WAIT_US + pass_us,
                "{pass_us}"
            );
            assert_eq!(
                window.start_us,
                asked_us + SCREEN_WAIT_US + PASS_SLACK_US + WINDOW_DELAY_US
            );
        }
        // The two silences and the five dwells, each asked for once.
        assert_eq!(recordings, 7, "{pass_us}");
        assert_eq!(bench.pages.len(), 7, "{pass_us}");
    }
}

/// **`trip` fires a rule with every consequence, in a dwell only** (protocol.md, `trip`):
/// refused in a settle; in a dwell the stop `trip` naming the rule, the run waiting, the
/// recording kept and `aborted`, an inspection asked.
#[test]
fn trip_fires_a_rule_with_every_consequence() {
    let mut bench = Bench::new(short_setup(), fixtures::calibrated());
    let settling = bench.run_until(5 * 60 * SECOND_US, |bench| {
        bench.sequence.phase() == Some(Phase::Settle)
    });
    assert!(settling);
    match bench.sequence.trip(WatchRule::Power, bench.now_us) {
        Err(refusal) => assert_eq!(refusal.code, "not_armed"),
        Ok(_) => panic!("trip outside a dwell"),
    }
    let dwell = bench.run_into_dwell(Leg::Up, 2);
    let orders = match bench.sequence.trip(WatchRule::Power, bench.now_us) {
        Ok(orders) => orders,
        Err(refusal) => panic!("{refusal:?}"),
    };
    assert_eq!(
        orders[0],
        Order::Stop {
            reason: StopReason::Trip,
            value: "watch_power".to_string(),
        }
    );
    for order in orders {
        bench.carry_out(order);
    }
    assert_eq!(bench.sequence.state(), ExperimentState::Waiting);
    bench.run_for(12 * SECOND_US);
    let last = bench.rows().pop().expect("the dwell's row");
    assert_eq!(last.window, dwell);
    assert!(last.flags.contains(Flag::Aborted));
    // The trip was the sequence's own stop: counted by the motor, recorded once.
    assert_eq!(bench.sequence.stops().len(), 1);
    match bench.sequence.retry(false, bench.now_us) {
        Err(refusal) => assert_eq!(refusal.code, "inspection_needed"),
        Ok(_) => panic!("a trip needs an inspection"),
    }
}

/// **Retry by id resumes the interrupted sweep without a silence** (protocol.md, "After a reset"):
/// the page, `event kind=retry` and config.json first; armed; the sweep from its first point as
/// its next attempt, the recordings numbered on from the interrupted run's.
#[test]
fn retry_by_id_resumes_the_interrupted_sweep_without_a_silence() {
    let progress = Progress {
        silence_kept: true,
        silence_after_kept: false,
        sweeps_done: 0,
        sweep: 1,
        attempt: 1,
        recordings: 7,
    };
    let mut bench = Bench::begin(short_setup(), fixtures::calibrated(), Some(progress));
    bench.pass();
    let mut first = Vec::new();
    for (_, order) in &bench.orders {
        first.push(order.clone());
    }
    assert_eq!(first[0], Order::Show(Page::Run));
    assert_eq!(
        first[1],
        Order::Event {
            kind: EventKind::Retry,
            text: "sweep 1 of 1, attempt 2, after a reset".to_string(),
        }
    );
    assert_eq!(first[2], Order::WriteConfig);
    assert!(is_arm(&first[3]));
    bench.run_to_the_end();
    let mut expected = vec!["zero_before 1/2".to_string()];
    expected.extend(sweep_words(
        1,
        2,
        &[3000.0, 4000.0, 5000.0],
        &[4500.0, 3500.0],
    ));
    expected.push("silence_after".to_string());
    assert_eq!(bench.window_words(), expected);
    assert_eq!(bench.dwell_windows()[0].recording, Some(8));
    assert_eq!(bench.sequence.progress().recordings, 13);
    assert_eq!(
        bench.sequence.progress(),
        Progress {
            silence_kept: true,
            silence_after_kept: true,
            sweeps_done: 1,
            sweep: 1,
            attempt: 2,
            recordings: 13,
        }
    );
    assert_eq!(bench.sequence.state(), ExperimentState::Done);
}

/// **A run whose AHT20 never answers**: its two columns empty in every row, while the SHT45's own
/// and the BMP280's own, read once a second with the room's, are filled in every row as ever --
/// each part's own reading stands alone, and a silent part takes nothing with it.
#[test]
fn a_silent_aht20_leaves_its_two_cells_empty_and_the_others_filled() {
    let mut bench = Bench::new(fixtures::the_100_mm_example(), fixtures::calibrated());
    bench.aht20_silent = true;
    bench.run_to_the_end();
    let place = |column: &str| match PointsRow::COLUMNS.iter().position(|name| *name == column) {
        Some(place) => place,
        None => panic!("no column {column}"),
    };
    let mut rows = 0;
    for (_, order) in &bench.orders {
        let Order::PointsRow(row) = order else {
            continue;
        };
        let cells = csv_cells(&row.csv_row());
        for (column, value) in [
            ("sht45_temperature_c", "24.50"),
            ("sht45_humidity_percent", "37.75"),
            ("bmp280_temperature_c", "24.75"),
            ("aht20_temperature_c", ""),
            ("aht20_humidity_percent", ""),
        ] {
            assert_eq!(cells[place(column)], value, "{column} in {}", row.csv_row());
        }
        rows += 1;
    }
    // The silence, the zeros, the 23 dwells and the silence after: every window has its row.
    assert_eq!(rows, bench.windows.len());
    assert!(rows > 20, "{rows}");
}

/// **One CSV row's cells** (RFC 4180): a comma outside quotes ends a cell, and a doubled quote
/// inside them is one quote.
fn csv_cells(row: &str) -> Vec<String> {
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    // `peekable` lets the loop look at the next character without taking it: a quote followed by
    // a quote is one quote in the cell, a quote followed by anything else ends the quoting.
    let mut characters = row.chars().peekable();
    while let Some(character) = characters.next() {
        match (character, quoted) {
            ('"', true) => match characters.peek() {
                Some('"') => {
                    cell.push('"');
                    characters.next();
                }
                _ => quoted = false,
            },
            ('"', false) => quoted = true,
            // `std::mem::take` hands the cell over and leaves an empty one for the next.
            (',', false) => cells.push(std::mem::take(&mut cell)),
            (other, _) => cell.push(other),
        }
    }
    cells.push(cell);
    cells
}

/// **The run's rows and lines, printed as the files will hold them** (protocol.md, "The CSV
/// files", "Other lines", "config.json"): a run stopped by the watch and retried, every order
/// carried through the printers the journal uses. Each points.csv row has points.csv's 36 cells,
/// its flags separated by `;`; each `dwell` line has protocol.md's keys in its order and a whole
/// speed; each index.csv row names its file as files.rs does; each `event` line is one
/// events.csv row of kind `event`, at the line's own time, that reads back to the line; and
/// config.json made from the sequence's readers reads back the same.
#[test]
fn the_runs_rows_and_lines_print_as_the_files_hold_them() {
    use experiment::json::{self, ExperimentMembers, Json, Sensors, Supply};
    use experiment::{files, strength, Clock, EventsRow, EventsRowKind, IndexRow};

    let (mut bench, _) = stopped_in_a_dwell();
    bench.thrust_offset_g = 0.0;
    bench.run_for(12 * SECOND_US);
    let orders = match bench.sequence.retry(true, bench.now_us) {
        Ok(orders) => orders,
        Err(refusal) => panic!("{refusal:?}"),
    };
    for order in orders {
        bench.carry_out(order);
    }
    bench.run_to_the_end();

    let dwell_keys = [
        "sweep",
        "leg",
        "point",
        "rpm",
        "thrust_g",
        "power_w",
        "sound_top_dba",
        "sound_plane_dba",
        "sound_bottom_dba",
        "flags",
    ];
    let (mut rows, mut lines, mut saved, mut events) = (0, 0, 0, 0);
    for (time_us, order) in &bench.orders {
        match order {
            Order::PointsRow(row) => {
                let cells = csv_cells(&row.csv_row());
                assert_eq!(cells.len(), PointsRow::COLUMNS.len());
                assert_eq!(cells[4], row.window.kind.word());
                assert_eq!(cells[9], row.flags.words(";"));
                // Each room sensor's own reading reaches every row, the AHT20's from its
                // measurements every 2 s, as every window here is longer than that.
                for (column, value) in [
                    ("sht45_temperature_c", "24.50"),
                    ("sht45_humidity_percent", "37.75"),
                    ("bmp280_temperature_c", "24.75"),
                    ("aht20_temperature_c", "24.25"),
                    ("aht20_humidity_percent", "39.50"),
                ] {
                    let place = match PointsRow::COLUMNS.iter().position(|name| *name == column) {
                        Some(place) => place,
                        None => panic!("no column {column}"),
                    };
                    assert_eq!(cells[place], value, "{column} in {}", row.csv_row());
                }
                rows += 1;
            }
            Order::DwellLine(line) => {
                let text = line.line();
                let mut keys = Vec::new();
                for word in text.split(' ').skip(1) {
                    let (key, value) = match word.split_once('=') {
                        Some(pair) => pair,
                        None => panic!("{text}"),
                    };
                    if key == "rpm" {
                        assert!(value.parse::<u32>().is_ok(), "{text}");
                    }
                    keys.push(key);
                }
                assert_eq!(keys, dwell_keys, "{text}");
                lines += 1;
            }
            Order::Save(save) => {
                for file in &save.files {
                    let cells = csv_cells(&file.row.csv_row());
                    assert_eq!(cells.len(), IndexRow::COLUMNS.len());
                    let named = match file.source {
                        Source::Microphone(position) => {
                            files::audio_path(&save.window.kind, position)
                        }
                        Source::Vibration => files::vibration_path(&save.window.kind),
                    };
                    assert_eq!(Some(cells[0].clone()), named);
                    assert_eq!(cells[5], file.source.word());
                    saved += 1;
                }
            }
            Order::Event { kind, text } => {
                // The firmware's `event` line, which reaches events.csv through the tap a moment
                // after it was made.
                let line = format!("event time_us={time_us} kind={} text={text}", kind.word());
                let row = match EventsRow::from_board_line(time_us + 1, None, &line) {
                    Some(row) => row,
                    None => panic!("left out: {line}"),
                };
                assert_eq!(row.kind, EventsRowKind::Event);
                assert_eq!(row.client, None);
                let cells = csv_cells(&row.csv_row());
                assert_eq!(
                    cells,
                    [
                        time_us.to_string(),
                        String::new(),
                        "event".to_string(),
                        line
                    ]
                );
                events += 1;
            }
            _ => {}
        }
    }
    // The silence; the zero before, five dwells and the stopped one; the retry's zero before, 12
    // dwells up, the zero at the turn, 11 down and the zero after; the silence after.
    assert_eq!(rows, 1 + 1 + 6 + 1 + 12 + 1 + 11 + 1 + 1);
    assert_eq!(lines, 6 + 23);
    assert_eq!(saved, (1 + 6 + 23 + 1) * 4);
    // start, silence, sweep, six points, stopped, inspected, retry, 12 points, turn, 11 points,
    // the silence after, done.
    assert_eq!(events, 3 + 6 + 3 + 12 + 1 + 11 + 1 + 1);

    // config.json's experiment members, from the sequence's readers and the board's own facts.
    let clock = Clock {
        set_time_us: 0,
        unix_ms: 1_796_566_200_000,
        utc_offset_min: 60,
        by: "browser1".to_string(),
    };
    let setup = bench.sequence.setup().clone();
    let members = ExperimentMembers {
        id: bench.sequence.id().to_string(),
        setup: setup.clone(),
        state: bench.sequence.config_state(),
        firmware: "0.1.0".to_string(),
        room_temperature_c: None,
        started: files::iso_8601(&clock, 0),
        finished: Some(files::iso_8601(&clock, bench.now_us)),
        clock: Some(clock),
        resumptions: Vec::new(),
        supply: Supply {
            voltage_mv: Some(8986),
            setting_v: Some(9),
            start_mv: Some(8986),
            end_mv: Some(8990),
        },
        weighed_mass_g: bench.sequence.weighed_mass_g(),
        strength_limit_rpm: Some(strength::speed_limit_rpm(100.0, strength::PLA)),
        speed_cap_rpm: setup.points.top_rpm * SPEED_CAP_SHARE,
        stops: bench.sequence.stops().to_vec(),
        progress: bench.sequence.progress(),
        sensors: Sensors::default(),
        microphones: bench.sequence.microphones().to_vec(),
        room_noise: bench.sequence.room_noise(),
    };
    let text = json::render(&json::experiment_members(&members));
    let top = match json::parse(&text) {
        Ok(Json::Object(top)) => top,
        other => panic!("{other:?}\n{text}"),
    };
    // The board's report keeps 32 of its values, the stops' records read through: ten texts, the
    // propeller's nine members and the sweep's ten each with their objects, and the base. The
    // bound it keeps them under is four times that, so that only a hand can reach it.
    let kept = |most: usize| json::parse_members(&text, &experiment::results::FACT_MEMBERS, most);
    assert!(kept(32).is_ok(), "{:?}", kept(32));
    assert!(kept(31).is_err());
    // Checked as the test is compiled: a `const` item is worked out then, and a failed `assert!`
    // in it stops the build.
    const _: () = assert!(4 * 32 <= experiment::results::FACTS_MOST_VALUES);
    let read = match json::read_experiment(&top) {
        Ok(read) => read,
        Err(why) => panic!("{why}\n{text}"),
    };
    assert_eq!(read.id, ID);
    assert_eq!(read.setup, setup);
    assert_eq!(read.state, ConfigState::Done);
    assert_eq!(read.stops, bench.sequence.stops());
    assert_eq!(
        read.stops[0].inspected_us,
        Some(read.stops[0].why.time_us() + 12 * SECOND_US)
    );
    assert_eq!(read.progress, bench.sequence.progress());
    assert_eq!(read.microphones, Position::ALL);
    assert_eq!(read.speed_cap_rpm, 14_420.0);
    // The weighed mass to 0.001 g, as config.json keeps it.
    match (read.weighed_mass_g, bench.sequence.weighed_mass_g()) {
        (Some(read_g), Some(weighed_g)) => assert!((read_g - weighed_g).abs() <= 0.0005),
        other => panic!("{other:?}"),
    }
    // The room's levels to 0.001 dB, as config.json keeps them: each silence's and their floor,
    // at every microphone; no listen, as none was handed over at Start.
    let kept = bench.sequence.room_noise();
    assert_eq!(read.room_noise.listen, None);
    let pairs = [
        (read.room_noise.silence_dba, kept.silence_dba),
        (read.room_noise.silence_after_dba, kept.silence_after_dba),
        (read.room_noise.floor_dba, kept.floor_dba),
    ];
    for (read_levels, kept_levels) in pairs {
        for (read_dba, kept_dba) in read_levels.iter().zip(kept_levels.iter()) {
            match (read_dba, kept_dba) {
                (Some(read_dba), Some(kept_dba)) => {
                    assert!(
                        (read_dba - kept_dba).abs() <= 0.0005,
                        "{read_dba} {kept_dba}"
                    )
                }
                other => panic!("{other:?}"),
            }
        }
    }
}

/// **The board's report from the run's own rows** (protocol.md, "The report"; src/results.rs):
/// two sweeps, the range rule turning each up leg on the ramp to 11,000 RPM, the watch stopping
/// sweep 1 in point 6's dwell and Retry running it again as attempt 2. The rows are printed as
/// points.csv holds them and read back by the report's own code, as the board reads its card at
/// the run's end, with the stop's line in events.csv. Every dwell is in results.json, in file
/// order, its numbers points.csv's own; the aborted one is counted aborted and out of the ranges;
/// the dwells planned are the sweep's two legs twice; the stop is counted by its reason; and the
/// best g/W is the greatest of the settled dwells' thrust over their power less idle.
#[test]
fn the_report_from_the_runs_rows() {
    use std::io::Cursor;

    use experiment::json::{self, Json};
    use experiment::results::{self, Inputs};
    use experiment::{EventsRow, EventsRowKind};

    let mut setup = fixtures::the_100_mm_example();
    setup.sweeps = 2;
    let mut bench = Bench::new(setup, fixtures::calibrated());
    bench.thrust_per_rpm_squared = STRONG_THRUST_PER_RPM_SQUARED;
    bench.run_into_dwell(Leg::Up, 6);
    bench.run_for(3 * SECOND_US);
    // The thrust falls 48 % three seconds into point 6's dwell, at 8,000 RPM, as a lost blade's.
    bench.thrust_offset_g = -0.48 * STRONG_THRUST_PER_RPM_SQUARED * 8000.0 * 8000.0;
    let stopped = bench.run_until(2 * SECOND_US, |bench| {
        bench.sequence.state() == ExperimentState::Waiting
    });
    assert!(stopped, "the watch did not fire");
    let stop = match &bench.last_stop {
        Some(stop) => stop.clone(),
        None => panic!("no stop"),
    };
    bench.thrust_offset_g = 0.0;
    bench.run_for(12 * SECOND_US);
    let orders = match bench.sequence.retry(true, bench.now_us) {
        Ok(orders) => orders,
        Err(refusal) => panic!("{refusal:?}"),
    };
    for order in orders {
        bench.carry_out(order);
    }
    bench.run_to_the_end();

    // The rows as the journal writes points.csv; the stop's line as events.csv's row; the sweep
    // as config.json holds it.
    let rows = bench.rows();
    let mut points = PointsRow::csv_header();
    points.push('\n');
    for row in &rows {
        points.push_str(&row.csv_row());
        points.push('\n');
    }
    let stop_row = EventsRow {
        time_us: stop.time_us,
        client: None,
        kind: EventsRowKind::Stop,
        text: format!(
            "stop time_us={} reason={} value={}",
            stop.time_us,
            stop.reason.word(),
            stop.value
        ),
    };
    let events = format!("{}\n{}\n", EventsRow::csv_header(), stop_row.csv_row());
    let config = format!(
        r#"{{"kind": "propeller", "id": "{ID}", "started": "2026-12-06T15:10:00+01:00",
            "finished": "2026-12-06T15:58:30+01:00",
            "sweep": {{"start_rpm": 3000, "top_rpm": 14000, "step_up_rpm": 1000, "step_down_rpm": 1000,
                      "down_offset_rpm": 500, "sweeps": 2}}}}"#
    );
    let facts = match json::parse(&config) {
        Ok(Json::Object(top)) => results::facts(&top),
        other => panic!("{other:?}"),
    };
    let inputs = Inputs {
        facts: Ok(facts),
        points: Cursor::new(points.as_bytes()),
        events: Ok(Cursor::new(events.as_bytes())),
        card_bytes: Ok(123_456),
    };
    let mut out: Vec<u8> = Vec::new();
    let written = match results::write(&mut out, inputs, None, "test") {
        Ok(written) => written,
        Err(problem) => panic!("{}", problem.words()),
    };
    let text = String::from_utf8(out).expect("results.json is ASCII");
    let document = match json::parse(&text) {
        Ok(Json::Object(members)) => members,
        other => panic!("{other:?}"),
    };
    let at = |path: &[&str]| -> Json {
        let mut here = Json::Object(document.clone());
        for name in path {
            here = match &here {
                Json::Object(members) => match json::member(members, name) {
                    Some(found) => found.clone(),
                    None => panic!("no {name} in {path:?}"),
                },
                other => panic!("{name}: {other:?}"),
            };
        }
        here
    };
    let number = |cell: &Json| -> Option<f64> {
        match cell {
            Json::Number(text) => match text.parse::<f64>() {
                Ok(number) => Some(number),
                Err(_) => None,
            },
            _ => None,
        }
    };
    let cells = |row: &Json| -> Vec<Json> {
        match row {
            Json::Array(cells) => cells.clone(),
            other => panic!("{other:?}"),
        }
    };

    // Every dwell, in file order: sweep 1's six of attempt 1, the last aborted; attempt 2's eight
    // up and seven down; sweep 2's the same.
    let mut dwell_rows = Vec::new();
    for row in &rows {
        if let WindowKind::Dwell(point) = row.window.kind {
            dwell_rows.push((point, row));
        }
    }
    assert_eq!(dwell_rows.len(), 6 + 15 + 15);
    let dwells = cells(&at(&["dwells", "rows"]));
    assert_eq!(dwells.len(), dwell_rows.len());
    assert_eq!(written.dwells as usize, dwells.len());
    let mut best: Option<f64> = None;
    let mut aborted = 0;
    let mut unsettled = 0;
    for (dwell, (point, row)) in dwells.iter().zip(&dwell_rows) {
        let dwell = cells(dwell);
        assert_eq!(
            (
                number(&dwell[0]),
                number(&dwell[1]),
                &dwell[2],
                number(&dwell[3]),
                number(&dwell[4])
            ),
            (
                Some(point.sweep as f64),
                Some(point.attempt as f64),
                &Json::Text(point.leg.word().to_string()),
                Some(point.index as f64),
                Some(point.target_rpm as f64)
            )
        );
        // The thrust and the power less idle as points.csv printed them: six significant digits
        // of the bench's means, read back.
        let printed = |value: Option<f64>| -> Option<f64> {
            match value {
                Some(value) => match experiment::window::six_significant_digits(value).parse() {
                    Ok(read) => Some(read),
                    Err(_) => None,
                },
                None => None,
            }
        };
        let thrust_g = printed(row.means.thrust_g);
        let less_idle_w = printed(row.means.power_less_idle_w);
        assert_eq!(
            (number(&dwell[6]), number(&dwell[8])),
            (thrust_g, less_idle_w)
        );
        let ratio = results::grams_per_watt(thrust_g, less_idle_w);
        match ratio {
            Some(ratio) => {
                let shown = number(&dwell[13]).expect("g/W");
                assert!(
                    (shown - ratio).abs() <= 1e-5 * ratio.abs(),
                    "{shown} {ratio}"
                );
            }
            None => assert_eq!(dwell[13], Json::Null),
        }
        let flags = row.flags;
        if flags.contains(Flag::Aborted) {
            aborted += 1;
        }
        if flags.contains(Flag::Unsettled) {
            unsettled += 1;
        }
        if !flags.contains(Flag::Aborted) && !flags.contains(Flag::Unsettled) {
            if let Some(ratio) = ratio {
                best = match best {
                    Some(best) if best >= ratio => Some(best),
                    _ => Some(ratio),
                };
            }
        }
    }
    assert_eq!(aborted, 1);
    assert_eq!(cells(&dwells[5])[14], Json::Text("aborted".to_string()));

    // The counts: 23 dwells a sweep planned, twice; 36 recorded, the aborted one apart.
    let counts = at(&["summary", "points"]);
    let count = |name: &str| number(&at(&["summary", "points", name]));
    assert_eq!(count("planned"), Some(46.0), "{counts:?}");
    assert_eq!(count("recorded"), Some(36.0));
    assert_eq!(count("aborted"), Some(1.0));
    assert_eq!(count("unsettled"), Some(unsettled as f64));
    assert_eq!(count("settled"), Some((36 - 1 - unsettled) as f64));
    // 48 min 30 s.
    assert_eq!(number(&at(&["summary", "duration_s"])), Some(2910.0));
    assert_eq!(number(&at(&["summary", "card_bytes"])), Some(123_456.0));
    // The stop, by its reason.
    match at(&["summary", "stops"]) {
        Json::Object(members) => {
            assert_eq!(members.len(), 1);
            assert_eq!(members[0].0, stop.reason.word());
            assert_eq!(number(&members[0].1), Some(1.0));
        }
        other => panic!("{other:?}"),
    }
    // The best g/W of the settled dwells, to its six digits.
    let shown = number(&at(&["summary", "best_grams_per_watt", "grams_per_watt"]));
    let best = best.expect("a settled dwell with a g/W");
    assert!((shown.expect("the best") - best).abs() <= 1e-5 * best.abs());
    // The aborted dwell's thrust is no range's: the thrust's range holds 35 dwells.
    assert_eq!(
        number(&at(&["summary", "ranges", "thrust_g", "dwells"])),
        Some(35.0)
    );
}

/// **A wait after a stop is not time a point took** (protocol.md, "Telemetry and status lines":
/// `remaining_s` counts the points to come at the mean time a point has taken): ten minutes of
/// waiting, then Retry; one point into the retried sweep, the time left is the points to come at
/// about the 14 s a point takes, not at a mean that holds the wait.
#[test]
fn a_wait_after_a_stop_does_not_count_in_the_time_left() {
    let (mut bench, _) = stopped_in_a_dwell();
    bench.thrust_offset_g = 0.0;
    bench.run_for(10 * 60 * SECOND_US);
    let orders = match bench.sequence.retry(true, bench.now_us) {
        Ok(orders) => orders,
        Err(refusal) => panic!("{refusal:?}"),
    };
    for order in orders {
        bench.carry_out(order);
    }
    bench.run_into_dwell(Leg::Up, 2);
    let status = bench.sequence.status(bench.now_us);
    // The retried sweep's 23 points, the first done: 22 to come.
    let remaining_s = status.remaining_s.expect("the time left");
    assert!(
        (22 * 10..=22 * 20).contains(&remaining_s),
        "{remaining_s} s left"
    );
}

/// **Where a window sits in a run**, for dating it by its resumption: the silence first, as sweep
/// 0, attempt 0, then each sweep's attempts in turn, then the silence after, as the sweep after
/// the last, attempt 0. Tuples compare item by item, so `(1, 2) < (2, 1)`.
fn run_place(kind: &WindowKind, sweeps: u32) -> (u32, u32) {
    match kind {
        WindowKind::SilenceAfter => (sweeps + 1, 0),
        _ => match (kind.sweep(), kind.attempt()) {
            (Some(sweep), Some(attempt)) => (sweep, attempt),
            _ => (0, 0),
        },
    }
}

/// **Retry by id after a reset at `reset_us` in `first`**: a new boot resumed from what the card
/// held, run to its end. No file name is written twice, no recording numbered twice, and every row
/// the resumed run writes is dated by its resumption -- at or after the place it began at -- while
/// every file the first boot left on the card lies before it. Answers how many silences and how
/// many silences after are on the card.
fn resumed_without_a_file_twice(
    setup: &Setup,
    first: &Bench,
    reset_us: i64,
    what: &str,
) -> (usize, usize) {
    let (card, saved) = first.after_a_reset(reset_us);
    let mut resumed = Bench::resumed(setup.clone(), fixtures::calibrated(), &card);
    // Where the resumed run begins, as config.json's `resumptions` records it.
    let begins_at = resumed.sequence.resumes_at();
    resumed.run_to_the_end();
    resumed.assert_no_card_job_in_a_window();
    assert_eq!(resumed.sequence.state(), ExperimentState::Done, "{what}");
    let mut names = Vec::new();
    let mut recordings = Vec::new();
    let mut silences = 0;
    let mut silences_after = 0;
    for save in saved.iter().chain(resumed.saves().iter()) {
        match save.window.kind {
            WindowKind::Silence => silences += 1,
            WindowKind::SilenceAfter => silences_after += 1,
            _ => {}
        }
        assert!(
            !recordings.contains(&save.window.recording),
            "{what}: recording {:?} numbered twice",
            save.window.recording
        );
        recordings.push(save.window.recording);
        for file in &save.files {
            assert!(
                !names.contains(&file.row.file),
                "{what}: {} written twice",
                file.row.file
            );
            names.push(file.row.file.clone());
        }
    }
    for save in &saved {
        assert!(
            run_place(&save.window.kind, setup.sweeps) < begins_at,
            "{what}: {:?} on the card, the run resumed at {begins_at:?}",
            save.window.kind
        );
    }
    for row in resumed.rows() {
        assert!(
            run_place(&row.window.kind, setup.sweeps) >= begins_at,
            "{what}: {:?} written after resuming at {begins_at:?}",
            row.window.kind
        );
    }
    // The stops the card held come first, each with its own time and reason, so that the
    // resumption's count of them dates every stop by the boot that recorded it.
    let stops = resumed.sequence.stops();
    assert!(stops.len() >= card.stops.len(), "{what}");
    for (kept, read_back) in stops.iter().zip(card.stops.iter()) {
        assert_eq!(kept.why, read_back.why, "{what}");
    }
    // config.json's `room_noise` loses nothing the card held: the listen; the silence's levels
    // once kept; and once the silence after was kept too, its levels and the floor, which the
    // resumed run works again from the two. The bench keeps the levels unrounded, so the floor
    // comes out the same to the last bit.
    let room_noise = resumed.sequence.room_noise();
    assert_eq!(room_noise.listen, card.room_noise.listen, "{what}");
    if card.progress.silence_kept {
        assert_eq!(
            room_noise.silence_dba, card.room_noise.silence_dba,
            "{what}"
        );
    }
    if card.progress.silence_after_kept {
        assert_eq!(
            room_noise.silence_after_dba, card.room_noise.silence_after_dba,
            "{what}"
        );
        assert_eq!(room_noise.floor_dba, card.room_noise.floor_dba, "{what}");
        assert!(room_noise.floor_dba.iter().any(Option::is_some), "{what}");
    }
    (silences, silences_after)
}

/// **A moment to reset a first boot at**: its name, how many silences and silences after the card
/// ends with, and a function that answers true where the reset comes.
struct ResetMoment {
    what: &'static str,
    silences: usize,
    silences_after: usize,
    reset_here: fn(&Bench) -> bool,
}

/// **A reset anywhere in a run, then Retry by id from what the card held** (protocol.md, "After a
/// stop or a reset": "only an unwritten recording is lost"). The first boot of a two-sweep run is
/// reset in the silence, between the silence's config.json and its files, at the zero before, in
/// the third dwell, in the second sweep, a second after the last zero after's disarming, in the
/// silence after, between the silence after's config.json and its files, while waiting after a
/// stop, and after a stop that came before the silence's window; config.json being
/// written before every save, the resumed run never names a file or numbers a recording that the
/// card already holds, records each silence when none was kept, and keeps one of each at most --
/// none only when the reset fell between its config.json and its files, the one recording then
/// lost.
#[test]
fn a_reset_anywhere_is_resumed_without_writing_a_file_twice() {
    let mut setup = short_setup();
    setup.sweeps = 2;
    let moments = [
        ResetMoment {
            what: "in the silence",
            silences: 1,
            silences_after: 1,
            reset_here: |bench| match bench.open_window() {
                Some(window) => {
                    window.kind == WindowKind::Silence
                        && bench.now_us > window.start_us + 2 * SECOND_US
                }
                None => false,
            },
        },
        ResetMoment {
            what: "between the silence's config.json and its files",
            silences: 0,
            silences_after: 1,
            reset_here: |bench| {
                for (job, save) in &bench.saved {
                    if save.window.kind == WindowKind::Silence
                        && job.start_us < bench.now_us
                        && bench.now_us < job.finish_us
                    {
                        return true;
                    }
                }
                false
            },
        },
        ResetMoment {
            what: "at the zero before",
            silences: 1,
            silences_after: 1,
            reset_here: |bench| {
                bench.sequence.phase() == Some(Phase::Zero) && bench.open_window().is_some()
            },
        },
        ResetMoment {
            what: "in the third dwell",
            silences: 1,
            silences_after: 1,
            reset_here: |bench| bench.dwell_windows().len() == 3 && bench.open_window().is_some(),
        },
        ResetMoment {
            what: "in the second sweep",
            silences: 1,
            silences_after: 1,
            reset_here: |bench| match bench.open_window() {
                Some(window) => match window.kind {
                    WindowKind::Dwell(point) => point.sweep == 2,
                    _ => false,
                },
                None => false,
            },
        },
        // The config.json written in the disarming's pass says every sweep is done: Retry by id
        // records the silence after alone, repeating no sweep.
        ResetMoment {
            what: "a second after the last zero after's disarming, before the page",
            silences: 1,
            silences_after: 1,
            reset_here: |bench| match bench.first_after(0, |order| *order == Order::Disarm) {
                Some(disarmed_us) => bench.now_us >= disarmed_us + SECOND_US,
                None => false,
            },
        },
        ResetMoment {
            what: "in the silence after",
            silences: 1,
            silences_after: 1,
            reset_here: |bench| match bench.open_window() {
                Some(window) => {
                    window.kind == WindowKind::SilenceAfter
                        && bench.now_us > window.start_us + 2 * SECOND_US
                }
                None => false,
            },
        },
        // config.json says the silence after was kept, its files never made it: done at once,
        // that one recording lost.
        ResetMoment {
            what: "between the silence after's config.json and its files",
            silences: 1,
            silences_after: 0,
            reset_here: |bench| {
                for (job, save) in &bench.saved {
                    if save.window.kind == WindowKind::SilenceAfter
                        && job.start_us < bench.now_us
                        && bench.now_us < job.finish_us
                    {
                        return true;
                    }
                }
                false
            },
        },
    ];
    for moment in moments {
        let mut first = Bench::new(setup.clone(), fixtures::calibrated());
        let what = moment.what;
        assert!(
            first.run_until(20 * 60 * SECOND_US, moment.reset_here),
            "{what}"
        );
        let reset_us = first.now_us;
        let kept = resumed_without_a_file_twice(&setup, &first, reset_us, what);
        assert_eq!(kept, (moment.silences, moment.silences_after), "{what}");
    }

    // Waiting after a stop by the watch in sweep 1's second dwell, its writes done: the stop is
    // read back, its inspection confirmed at the resumption, and the run resumes as attempt 2.
    let mut first = Bench::new(setup.clone(), fixtures::calibrated());
    first.run_into_dwell(Leg::Up, 2);
    first.run_for(3 * SECOND_US);
    first.thrust_offset_g = -0.48 * THRUST_PER_RPM_SQUARED * 4000.0 * 4000.0;
    let stopped = first.run_until(2 * SECOND_US, |bench| {
        bench.sequence.state() == ExperimentState::Waiting
    });
    assert!(stopped);
    first.run_for(12 * SECOND_US);
    let (card, _) = first.after_a_reset(first.now_us);
    assert_eq!(card.stops.len(), 1);
    assert_eq!((card.progress.sweep, card.progress.attempt), (1, 1));
    let kept = resumed_without_a_file_twice(&setup, &first, first.now_us, "waiting after a stop");
    assert_eq!(kept, (1, 1));

    // A client's stop before the silence's window was ordered, then a reset: no silence was
    // kept, so the resumed run begins with it, at sweep 0 -- and the stop, which has no sweep,
    // is dated by its place before the resumption's count, not by the silence's place.
    let mut first = Bench::new(setup.clone(), fixtures::calibrated());
    first.pass();
    first.motor_stop(StopReason::Client, "browser1");
    first.run_for(2 * SECOND_US);
    let (card, saved) = first.after_a_reset(first.now_us);
    assert!(saved.is_empty());
    assert!(!card.progress.silence_kept);
    assert_eq!(card.stops.len(), 1);
    assert_eq!(card.stops[0].sweep, None);
    let kept = resumed_without_a_file_twice(&setup, &first, first.now_us, "stopped before");
    assert_eq!(kept, (1, 1));
}

// --- the silence after ----------------------------------------------------------------------------

/// The silence after's points.csv row.
fn silence_after_row(bench: &Bench) -> PointsRow {
    for row in bench.rows() {
        if row.window.kind == WindowKind::SilenceAfter {
            return row;
        }
    }
    panic!("no row of the silence after");
}

/// The words of every `warning` of `code`, in order.
fn warnings_of(bench: &Bench, code: &str) -> Vec<String> {
    let mut texts = Vec::new();
    for (_, order) in &bench.orders {
        if let Order::Warning { code: given, text } = order {
            if *given == code {
                texts.push(text.clone());
            }
        }
    }
    texts
}

/// Whether an order is `warning room_changed`.
fn is_room_warning(order: &Order) -> bool {
    match order {
        Order::Warning {
            code: "room_changed",
            ..
        } => true,
        _ => false,
    }
}

/// **The silence after waits 3 s disarmed** (protocol.md, "Steps", the silence after): the last
/// zero after's row, the disarming and config.json in one pass, config.json saying every sweep is
/// done and the silence after not yet kept; meanwhile `phase=silence` at the last sweep, with no
/// leg, point or points and no time left, the heartbeat not judged; then its page no earlier than
/// [`AFTER_DISARM_US`] after the motor first reads idle, and its window a dwell long, the last
/// recording.
#[test]
fn the_silence_after_waits_three_seconds_disarmed() {
    let mut bench = Bench::new(short_setup(), fixtures::calibrated());
    let swept = bench.run_until(20 * 60 * SECOND_US, |bench| {
        bench.sequence.progress().sweeps_done == 1
    });
    assert!(swept);
    let zero_after_us = bench.now_us;
    let mut in_that_pass = Vec::new();
    for (time_us, order) in &bench.orders {
        if *time_us == zero_after_us {
            in_that_pass.push(order.clone());
        }
    }
    assert_eq!(bench.first_after(0, is_zero_after_row), Some(zero_after_us));
    assert!(in_that_pass.contains(&Order::Disarm), "{in_that_pass:?}");
    assert!(
        in_that_pass.contains(&Order::WriteConfig),
        "{in_that_pass:?}"
    );
    // That pass's config.json, the first written from it on: the card queues its jobs in order.
    let mut written = None;
    for (job, card) in &bench.config_writes {
        if job.start_us >= zero_after_us {
            written = Some(card.clone());
            break;
        }
    }
    let written = written.expect("config.json in the disarming's pass");
    assert!(written.progress.silence_kept);
    assert_eq!(written.progress.sweeps_done, 1);
    assert!(!written.progress.silence_after_kept);

    bench.run_for(SECOND_US);
    assert_eq!(bench.state, MotorState::Idle);
    let status = bench.sequence.status(bench.now_us);
    assert_eq!(status.experiment_state, ExperimentState::Running);
    assert_eq!(status.phase, Some(Phase::Silence));
    assert_eq!(status.sweep, Some(1));
    assert_eq!(
        (status.leg, status.point, status.points),
        (None, None, None)
    );
    assert_eq!(status.remaining_s, Some(0));
    assert_eq!(status.target_rpm, None);
    assert!(!bench.sequence.heartbeat_judged());

    bench.run_to_the_end();
    bench.assert_no_card_job_in_a_window();
    let mut page = None;
    for (asked_us, window) in &bench.pages {
        if window.kind == WindowKind::SilenceAfter {
            page = Some((*asked_us, *window));
        }
    }
    let (asked_us, window) = page.expect("the silence after's page");
    // The motor reads idle from the pass after the disarming's.
    let idle_us = zero_after_us + PASS_US;
    assert!(
        asked_us >= idle_us + AFTER_DISARM_US,
        "{}",
        asked_us - idle_us
    );
    assert!(
        asked_us < idle_us + AFTER_DISARM_US + 100_000,
        "{}",
        asked_us - idle_us
    );
    assert_eq!(window.duration_us(), 10 * SECOND_US);
    // The silence, five dwells, then the silence after.
    assert_eq!(window.recording, Some(7));
    assert_eq!(
        bench.event_text(EventKind::Silence),
        Some("the silence, 10 s".to_string())
    );
    let mut silence_words = Vec::new();
    for (_, order) in &bench.orders {
        if let Order::Event {
            kind: EventKind::Silence,
            text,
        } = order
        {
            silence_words.push(text.clone());
        }
    }
    assert_eq!(
        silence_words,
        ["the silence, 10 s", "the silence after the sweeps, 10 s"]
    );
}

/// **A steady room gives its floor and no flag**: the silence after's row unflagged, no warning,
/// `event kind=done` with the room's floor at each microphone, the energy mean of the two
/// silences, and config.json's `room_noise` with each silence's levels and the floor.
#[test]
fn a_steady_room_gives_its_floor_and_no_flag() {
    let mut bench = Bench::new(short_setup(), fixtures::calibrated());
    bench.run_to_the_end();
    assert_eq!(bench.sequence.state(), ExperimentState::Done);
    let row = silence_after_row(&bench);
    assert!(row.flags.is_empty(), "{:?}", row.flags);
    assert_eq!(bench.count(is_room_warning), 0);
    assert_eq!(
        bench.event_text(EventKind::Done),
        Some(
            "done: 1 sweep; the room's floor, the energy mean of the two silences: top 65.0, \
             plane 65.0, bottom 65.0 dB(A), the two within 3 dB of each other"
                .to_string()
        )
    );
    let room = bench.sequence.room();
    assert_eq!(room.len(), 3);
    for (noise, position) in room.iter().zip(Position::ALL) {
        assert_eq!(noise.position, position);
        assert!((noise.floor_dba - 65.0).abs() < 1e-9, "{}", noise.floor_dba);
        assert!(noise.change_db.abs() < 1e-9, "{}", noise.change_db);
        assert!(!noise.changed);
    }
    let record = bench.sequence.room_noise();
    assert_eq!(record.listen, None);
    assert_eq!(record.silence_dba, [Some(65.0); 3]);
    assert_eq!(record.silence_after_dba, [Some(65.0); 3]);
    for floor_dba in record.floor_dba {
        match floor_dba {
            Some(floor_dba) => assert!((floor_dba - 65.0).abs() < 1e-9, "{floor_dba}"),
            None => panic!("no floor"),
        }
    }
}

/// **A louder room is flagged and warned**: the bottom microphone 4 dB louder in the silence
/// after; its row `room_changed`, one `warning room_changed` naming it, its floor 67.445 dB(A),
/// and the done event saying where the two silences part. Two microphones changed, one each way,
/// are named in one warning, in `Position::ALL`'s order.
#[test]
fn a_louder_room_is_flagged_and_warned() {
    let mut bench = Bench::new(short_setup(), fixtures::calibrated());
    bench.room_change_db = [0.0, 0.0, 4.0];
    bench.run_to_the_end();
    assert_eq!(bench.sequence.state(), ExperimentState::Done);
    let row = silence_after_row(&bench);
    assert_eq!(row.flags.words(";"), "room_changed");
    assert_eq!(row.means.sound_bottom_dba, Some(69.0));
    assert_eq!(
        warnings_of(&bench, "room_changed"),
        [
            "the room changed between the silence and the silence after: the bottom microphone \
             4.0 dB louder, 65.0 to 69.0 dB(A); equipment started or stopped nearby? The room's \
             floor, their energy mean, held at neither end"
        ]
    );
    let room = bench.sequence.room();
    assert_eq!(room.len(), 3);
    assert_eq!(room[2].position, Position::Bottom);
    assert!(
        (room[2].floor_dba - 67.445).abs() < 0.001,
        "{}",
        room[2].floor_dba
    );
    assert!(room[2].changed);
    assert!(!room[0].changed && !room[1].changed);
    match bench.sequence.room_noise().floor_dba[2] {
        Some(floor_dba) => assert!((floor_dba - 67.445).abs() < 0.001, "{floor_dba}"),
        None => panic!("no floor at the bottom"),
    }
    match bench.event_text(EventKind::Done) {
        Some(text) => assert!(
            text.ends_with(
                "bottom 67.4 dB(A), the two more than 3 dB apart at the bottom microphone"
            ),
            "{text}"
        ),
        None => panic!("not done"),
    }

    let mut both = Bench::new(short_setup(), fixtures::calibrated());
    both.room_change_db = [-6.0, 0.0, 4.0];
    both.run_to_the_end();
    let warnings = warnings_of(&both, "room_changed");
    assert_eq!(warnings.len(), 1);
    assert!(
        warnings[0].contains(
            "after: the top microphone 6.0 dB quieter, 65.0 to 59.0 dB(A), the bottom microphone \
             4.0 dB louder, 65.0 to 69.0 dB(A); equipment"
        ),
        "{}",
        warnings[0]
    );
    match both.event_text(EventKind::Done) {
        Some(text) => assert!(
            text.ends_with("more than 3 dB apart at the top and bottom microphones"),
            "{text}"
        ),
        None => panic!("not done"),
    }
}

/// **3 dB exactly is not flagged**: louder or quieter by 3.0 dB, the row unflagged and nothing
/// warned; by 3.01 dB, flagged and warned.
#[test]
fn three_db_exactly_is_not_flagged() {
    for (change_db, flagged) in [(3.0, false), (-3.0, false), (3.01, true)] {
        let mut bench = Bench::new(short_setup(), fixtures::calibrated());
        bench.room_change_db = [change_db, 0.0, 0.0];
        bench.run_to_the_end();
        let row = silence_after_row(&bench);
        assert_eq!(
            row.flags.contains(Flag::RoomChanged),
            flagged,
            "{change_db}"
        );
        let warned = match flagged {
            true => 1,
            false => 0,
        };
        assert_eq!(bench.count(is_room_warning), warned, "{change_db}");
    }
}

/// **The heartbeat is not judged in the silence after** (protocol.md, "Limits"): judged in a
/// dwell; from the disarming's pass on, with nothing left to arm, never, to the end and after it.
#[test]
fn the_heartbeat_is_not_judged_in_the_silence_after() {
    let mut bench = Bench::new(short_setup(), fixtures::calibrated());
    bench.run_into_dwell(Leg::Up, 1);
    assert!(bench.sequence.heartbeat_judged());
    let disarmed = bench.run_until(10 * 60 * SECOND_US, |bench| bench.has(&Order::Disarm));
    assert!(disarmed);
    // The closure counts the passes that judge it: `judged` is captured mutably, which an
    // `FnMut` may do.
    let mut judged = 0;
    let done = bench.run_until(60 * SECOND_US, |bench| {
        if bench.sequence.heartbeat_judged() {
            judged += 1;
        }
        bench.sequence.state() == ExperimentState::Done
    });
    assert!(done);
    assert_eq!(judged, 0);
    assert!(!bench.sequence.heartbeat_judged());
}

/// **A resumed silence after is compared with the silence read back**: a reset in the silence
/// after, with the bottom 4 dB louder; config.json held the silence's levels and the listen
/// handed over at Start, and Retry by id, recording the silence after alone, warns
/// `room_changed` against them and carries the listen unchanged.
#[test]
fn a_resumed_silence_after_is_compared_with_the_silence_read_back() {
    let listened = experiment::Listened {
        levels_dba: [Some(38.2), None, None],
        age_s: 41,
    };
    let mut first = Bench::begun(Begin {
        id: ID.to_string(),
        supply_voltage_mv: Some(9_000.0),
        setup: short_setup(),
        parameters: fixtures::calibrated(),
        vibration: true,
        now_us: 0,
        resume: None,
        stops: Vec::new(),
        weighed_mass_g: None,
        room_noise: RoomNoiseRecord {
            listen: Some(listened),
            ..RoomNoiseRecord::default()
        },
    });
    first.room_change_db = [0.0, 0.0, 4.0];
    let in_it = first.run_until(20 * 60 * SECOND_US, |bench| match bench.open_window() {
        Some(window) => {
            window.kind == WindowKind::SilenceAfter
                && bench.now_us > window.start_us + 2 * SECOND_US
        }
        None => false,
    });
    assert!(in_it);
    let (card, _) = first.after_a_reset(first.now_us);
    assert!(!card.progress.silence_after_kept);
    assert_eq!(card.room_noise.silence_dba, [Some(65.0); 3]);
    assert_eq!(card.room_noise.listen, Some(listened));

    let mut resumed = Bench::resumed(short_setup(), fixtures::calibrated(), &card);
    resumed.room_change_db = [0.0, 0.0, 4.0];
    resumed.run_to_the_end();
    assert_eq!(resumed.sequence.state(), ExperimentState::Done);
    assert_eq!(resumed.window_words(), ["silence_after"]);
    assert_eq!(
        resumed.event_text(EventKind::Retry),
        Some("the silence after, as none was kept, after a reset".to_string())
    );
    let warnings = warnings_of(&resumed, "room_changed");
    assert_eq!(warnings.len(), 1);
    assert!(
        warnings[0].contains("the bottom microphone 4.0 dB louder, 65.0 to 69.0 dB(A)"),
        "{}",
        warnings[0]
    );
    assert!(silence_after_row(&resumed)
        .flags
        .contains(Flag::RoomChanged));
    assert_eq!(resumed.sequence.room_noise().listen, Some(listened));
}
