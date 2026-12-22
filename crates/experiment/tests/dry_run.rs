//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **A dry run as the firmware wires it** (protocol.md, "The dry run"; firmware/src/sequencer.rs
//! and motor.rs): the step machine driven as the board's sequencer drives it, so that the whole
//! run -- the silence, the arming, the zeros, the ramps, settles and dwells, the turn, the end --
//! and its stops, Retry, End and `trip` are proven on the desktop before the bench.
//!
//! **The bench is the firmware's run in miniature.** The ESC is kept as motor.rs keeps it for a
//! dry run: armed at zero throttle only, its throttle 0 at every pass, a stop counted in any state
//! (an idle one too: the heartbeat in the silence), the mark gone only at its disarming; armed at
//! any voltage from 4 to 21 V, near a setting or not, its limits from the voltage at rest then --
//! `supply_high` above 5 % over it, at least 0.5 V, acting at any throttle, and `supply_low` under
//! the floor at the INA226's current, which only a throttle above zero meets, never a dry run's.
//! Every speed the step machine orders goes to the simulated motor (`Plant`), never to the ESC;
//! the speed the rules read is the plant's at each telemetry record's moment, while frames go to
//! the ESC; telemetry stays real -- the ESC's own zero speed and its idle draw. The orders of
//! Retry, End and `trip` are carried out at the next pass, as sequencer.rs defers them to where
//! the motor is lent; the card stays held from Start to the end, the step machine's release while
//! it waits not taken; a card writing at 6 MB/s, a display drawing a page in 40 ms, a recorder
//! handing a window's recordings back 30 ms after its end.
//!
//! **The supply reads 9 V throughout**, the run's voltage, unless a test turns the switches: a dry
//! run's ESC is never given a throttle, so the guard on the voltage judges it all through.
//!
//! **No cell, no microphone's blocks and no vibration's**, unless a test asks for the stand's
//! noise ([`Board::noisy`]): then a calibrated cell reads a still propeller with the noise of the
//! stand's own dry run, the microphones' 50 ms levels and the vibration's blocks wobble about a
//! quiet room's and a still stand's, so that every rule of the watch judges every dwell.
//!
//! **It prints the run's lines** as the firmware prints them -- `event`, `stop`, `dwell`, `saved`,
//! `warning`, and every 5 s the status line's run of experiment fields -- which `cargo test --test
//! dry_run -- --nocapture` shows.

// **The crate's own style, as src/lib.rs explains it**, allowed again here: a test file is a crate
// of its own.
#![allow(
    clippy::manual_map,
    clippy::manual_unwrap_or,
    clippy::manual_unwrap_or_default,
    clippy::match_like_matches_macro,
    clippy::question_mark
)]

mod fixtures;

use experiment::plan;
use experiment::plant::Plant;
use experiment::sequence::{Begin, Sequence};
use experiment::supply::{self, Second};
use experiment::{
    ExperimentState, Flag, MotorSeen, MotorState, Observed, Order, Phase, Position, RecordingsBack,
    Refusal, RoomNoiseRecord, RunParameters, RunStatus, Save, Setup, SoundBlock, SoundLevel,
    SpeedSample, Stop, StopReason, Telemetry, VibrationBlock, WaitReason, WatchRule, Window,
    WindowKind,
};

/// One second, in µs.
const SECOND_US: i64 = 1_000_000;

/// **One pass of the bench's main loop**: about a millisecond on the board, 2 ms here, a whole
/// number of passes to each telemetry period.
const PASS_US: i64 = 2_000;

/// The telemetry line's period, protocol.md's default 50 ms.
const TELEMETRY_PERIOD_US: i64 = 50_000;

/// The INA226's results, one every 67.7 ms.
const INA226_PERIOD_US: i64 = 67_700;

/// The supply at 9 V: the INA226's bus register at 1.25 mV a step.
const BUS_RAW_AT_9_V: u16 = 7200;

/// **The armed ESC's idle draw**: 133 shunt steps of 2.5 µV over 10 mΩ, 33 mA, 0.3 W at 9 V; the
/// board's own branch draws nothing through the shunt.
const IDLE_SHUNT_RAW: i16 = 133;

/// How long the display takes to draw a page.
const DRAW_US: i64 = 40_000;

/// How long after a window's end its recordings come back.
const RECORDINGS_BACK_US: i64 = 30_000;

/// How long after its save the buffers are home again.
const BUFFERS_BACK_US: i64 = 60_000;

/// The card's other jobs: config.json, a flush of the rows, the marker's removal.
const CONFIG_JOB_US: i64 = 20_000;
const FLUSH_JOB_US: i64 = 30_000;
const MARKER_JOB_US: i64 = 5_000;

/// A card writing 6 MB/s, inside protocol.md's measured 2-6 MB/s.
const CARD_BYTES_PER_SECOND: i64 = 6_000_000;

/// A status line printed this often: the board's are every 0.5 s, too many to read here.
const STATUS_EVERY_US: i64 = 5 * SECOND_US;

/// The id, as Start makes it for a dry run: `<date>_<HHMM>_dry_<name>`.
const ID: &str = "2026-12-14_1510_dry_p08a";

/// **The noisy bench's cell**: 10,000 counts a gram, so that the stand's noise keeps its 0.1 mg,
/// and a still cell with the 3 g propeller on reads 80,000 + 10,000 × (45 + 3) counts.
const NOISY_COUNTS_PER_GRAM: f32 = 10_000.0;
const NOISY_STILL_COUNTS: i32 = 560_000;

/// **The ESC as motor.rs holds it for a dry run**: its state, the dry run's mark, the throttle,
/// the arming's end, its voltage at rest and its `supply_max_mv`, and every stop counted with the
/// latest.
struct Esc {
    state: MotorState,
    zero_only: bool,
    throttle: u16,
    arming_until_us: Option<i64>,
    /// The supply's voltage at rest when it was armed, which the floor is worked from.
    armed_rest_mv: Option<f32>,
    /// The arming's highest supply, as motor.rs's `arm_as` sets it from the voltage at rest then
    /// (the crate's `supply::high_limit_mv`): 5 % above it, at least 0.5 V, rounded up to 100 mV.
    supply_max_mv: Option<f32>,
    stops: u32,
    last_stop: Option<Stop>,
}

impl Esc {
    /// Idle, no frames.
    fn new() -> Esc {
        Esc {
            state: MotorState::Idle,
            zero_only: false,
            throttle: 0,
            arming_until_us: None,
            armed_rest_mv: None,
            supply_max_mv: None,
            stops: 0,
            last_stop: None,
        }
    }

    /// **`RunControl::arm_zero_only`**: arming, at zero throttle only until a disarming, its
    /// limits from the supply's voltage now; refused while armed, without a reading, or with the
    /// supply under 4 V or above 21 V (the crate's `supply::arming_refusal`), or still settling,
    /// the newest reading more than 2 % from the second's mean (`supply::settling_refusal`), as
    /// `arm` is.
    fn arm_zero_only(
        &mut self,
        now_us: i64,
        arm_ms: u32,
        supply_mv: Option<f32>,
        newest_mv: Option<f32>,
    ) -> Result<(), Refusal> {
        match self.state {
            MotorState::Arming | MotorState::Armed | MotorState::Run => {
                return Err(Refusal {
                    code: "armed",
                    text: "already armed".to_string(),
                })
            }
            MotorState::Idle | MotorState::Stopped => {}
        }
        let rest_mv = match supply_mv {
            Some(millivolts) => millivolts,
            None => {
                return Err(Refusal {
                    code: "supply",
                    text: "no INA226 reading: the supply is unknown".to_string(),
                })
            }
        };
        if let Some(why) = supply::arming_refusal(rest_mv) {
            return Err(Refusal {
                code: "supply",
                text: why,
            });
        }
        if let Some(why) = supply::settling_refusal(rest_mv, newest_mv) {
            return Err(Refusal {
                code: "supply",
                text: why,
            });
        }
        self.armed_rest_mv = Some(rest_mv);
        self.supply_max_mv = Some(supply::high_limit_mv(rest_mv) as f32);
        self.zero_only = true;
        self.throttle = 0;
        self.state = MotorState::Arming;
        self.arming_until_us = Some(now_us + arm_ms as i64 * 1000);
        Ok(())
    }

    /// **`Motor::stop`**: zero throttle; stopped unless idle; counted in any state; its line.
    fn stop(&mut self, reason: StopReason, value: &str, now_us: i64) -> String {
        self.throttle = 0;
        match self.state {
            MotorState::Idle | MotorState::Stopped => {}
            MotorState::Arming | MotorState::Armed | MotorState::Run => {
                self.state = MotorState::Stopped;
                self.arming_until_us = None;
            }
        }
        self.stops += 1;
        self.last_stop = Some(Stop {
            time_us: now_us,
            reason,
            value: value.to_string(),
        });
        format!(
            "stop time_us={now_us} reason={} value={value}",
            reason.word()
        )
    }

    /// **motor.rs's `supply_high`**: arming, armed or running, the supply above the arming's
    /// `supply_max_mv` is a stop, whatever the throttle -- the stop's line, in the pass it comes.
    fn supply_high(&mut self, supply_mv: Option<f32>, now_us: i64) -> Option<String> {
        let judged = match self.state {
            MotorState::Arming | MotorState::Armed | MotorState::Run => true,
            MotorState::Idle | MotorState::Stopped => false,
        };
        match (judged, supply_mv, self.supply_max_mv) {
            (true, Some(millivolts), Some(highest_mv)) if millivolts > highest_mv => {
                Some(self.stop(StopReason::SupplyHigh, &format!("{millivolts:.0}"), now_us))
            }
            _ => None,
        }
    }

    /// **motor.rs's `supply_low`**: while the motor is driven, its throttle above zero, the supply
    /// under the floor at the INA226's current -- the voltage at rest when armed, less 0.54 Ω × the
    /// current and 0.5 V -- is a stop. A dry run's throttle is always 0, so here it never acts:
    /// kept to show that the bench judges what motor.rs judges.
    fn supply_low(
        &mut self,
        supply_mv: Option<f32>,
        current_ma: f32,
        now_us: i64,
    ) -> Option<String> {
        let driven = match self.state {
            MotorState::Run => self.throttle > 0,
            MotorState::Idle | MotorState::Arming | MotorState::Armed | MotorState::Stopped => {
                false
            }
        };
        match (driven, supply_mv, self.armed_rest_mv) {
            (true, Some(millivolts), Some(rest_mv))
                if millivolts < supply::floor_mv(rest_mv, current_ma) =>
            {
                Some(self.stop(StopReason::SupplyLow, &format!("{millivolts:.0}"), now_us))
            }
            _ => None,
        }
    }

    /// **`Motor::disarm`**: no more frames, and the dry run's mark gone.
    fn disarm(&mut self) {
        self.throttle = 0;
        self.state = MotorState::Idle;
        self.arming_until_us = None;
        self.zero_only = false;
    }

    /// Arming ends after `arm_ms`, armed: the ESC answers steadily.
    fn pass(&mut self, now_us: i64) {
        match self.arming_until_us {
            Some(until_us) if now_us >= until_us => {
                self.arming_until_us = None;
                self.state = MotorState::Armed;
            }
            _ => {}
        }
    }

    /// Whether frames go to the ESC: from its arming to its disarming.
    fn frames(&self) -> bool {
        match self.state {
            MotorState::Idle => false,
            MotorState::Arming | MotorState::Armed | MotorState::Run | MotorState::Stopped => true,
        }
    }
}

/// **The pretend board**, holding the run as sequencer.rs's `Run` does.
struct Board {
    now_us: i64,
    sequence: Sequence,
    parameters: RunParameters,
    plant: Plant,
    esc: Esc,
    /// Retry's, End's and `trip`'s orders, carried out at the next pass.
    deferred: Vec<Order>,
    /// The ESC's stops as the run last saw them, and an arming refused, for the next pass.
    stops_seen: u32,
    arm_failed: Option<Refusal>,
    /// The card busy until, the buffers out until, the window's recordings, the page drawn at.
    card_busy_until_us: i64,
    buffers_back_us: Option<i64>,
    recording: Option<(Window, Vec<Position>)>,
    drawn_at_us: i64,
    /// The `saved` lines, each printed when its save has ended.
    saves_ending: Vec<(i64, String)>,
    telemetry_sequence: u32,
    next_status_us: i64,
    /// What happened: every line printed, every order, and the arming's zero-only asks.
    lines: Vec<String>,
    orders: Vec<Order>,
    zero_only_asked: Vec<bool>,
    /// Whether to print the lines as they come.
    loud: bool,
    /// **The supply's second-long mean**, in mV: the records' 9 V, unless a test moves it -- and
    /// with it the guard on the experiment's voltage, which the run's own 9 V keeps quiet.
    supply_mv: Option<f32>,
    /// **The newest INA226 reading**, in mV, when a test sets it apart from the second's mean,
    /// a charger just plugged in; `None` reads as the mean itself, a supply settled.
    newest_mv: Option<f32>,
    /// **The stand's noise**: a calibrated cell, the microphones' blocks and the vibration's,
    /// each with its own noise ([`Board::noisy`]).
    noisy: bool,
}

impl Board {
    /// **A dry run of `setup` begun**, its folder made: the board at 0, the ESC idle, the supply
    /// at 9 V.
    fn new(setup: Setup, loud: bool) -> Board {
        Board::at(setup, loud, BUS_RAW_AT_9_V as f32 * 1.25)
    }

    /// **A dry run of `setup` begun with the supply at `supply_mv`**, the experiment's voltage:
    /// Start found it held steadily.
    fn at(setup: Setup, loud: bool, supply_mv: f32) -> Board {
        Board::with(setup, loud, supply_mv, RunParameters::default(), false)
    }

    /// **A dry run of `setup` on the stand's noise**, quiet: the cell calibrated and read as the
    /// stand's own dry run read it, its noise replayed sample by sample from the fixtures', the
    /// microphones about 60 dB and the vibration about a still stand's, each wobbling a little.
    fn noisy(setup: Setup) -> Board {
        let parameters = RunParameters {
            counts_per_gram: Some(NOISY_COUNTS_PER_GRAM),
            ..fixtures::calibrated()
        };
        Board::with(setup, false, BUS_RAW_AT_9_V as f32 * 1.25, parameters, true)
    }

    /// The board, with `parameters` and the stand's noise or none.
    fn with(
        setup: Setup,
        loud: bool,
        supply_mv: f32,
        parameters: RunParameters,
        noisy: bool,
    ) -> Board {
        let sequence = Sequence::new(Begin {
            id: ID.to_string(),
            supply_voltage_mv: Some(supply_mv),
            setup,
            parameters: parameters.clone(),
            vibration: false,
            now_us: 0,
            resume: None,
            stops: Vec::new(),
            weighed_mass_g: None,
            room_noise: RoomNoiseRecord::default(),
        });
        Board {
            now_us: 0,
            sequence,
            plant: Plant::new(&parameters, 1, 0),
            parameters,
            esc: Esc::new(),
            deferred: Vec::new(),
            stops_seen: 0,
            arm_failed: None,
            card_busy_until_us: 0,
            buffers_back_us: None,
            recording: None,
            drawn_at_us: 0,
            saves_ending: Vec::new(),
            telemetry_sequence: 0,
            next_status_us: 0,
            lines: Vec::new(),
            orders: Vec::new(),
            zero_only_asked: Vec::new(),
            loud,
            supply_mv: Some(supply_mv),
            newest_mv: None,
            noisy,
        }
    }

    /// A line, kept and, loud, printed.
    fn say(&mut self, line: String) {
        if self.loud {
            println!("{line}");
        }
        self.lines.push(line);
    }

    /// **Passes until `done` answers true**, for at most `limit_us`: whether it did.
    fn run_until(&mut self, limit_us: i64, done: fn(&Board) -> bool) -> bool {
        let until_us = self.now_us + limit_us;
        while self.now_us < until_us {
            self.pass();
            if done(self) {
                return true;
            }
        }
        false
    }

    /// **Passes until the run is over and the ESC disarmed**, then a second more.
    fn run_to_the_end(&mut self) {
        let over = self.run_until(30 * 60 * SECOND_US, |board| {
            let finished = match board.sequence.state() {
                ExperimentState::Done | ExperimentState::Ended => true,
                _ => false,
            };
            finished && board.esc.state == MotorState::Idle
        });
        assert!(over, "not over: {:?}", self.sequence.status(self.now_us));
        for _ in 0..(SECOND_US / PASS_US) {
            self.pass();
        }
    }

    /// **One pass**, in sequencer.rs's order: a command's orders first, then what the board saw to
    /// the step machine and its orders carried out.
    fn pass(&mut self) {
        self.now_us += PASS_US;
        self.esc.pass(self.now_us);
        if let Some(line) = self.esc.supply_high(self.supply_mv, self.now_us) {
            self.say(line);
        }
        let current_ma = self.current_ma();
        if let Some(line) = self.esc.supply_low(self.supply_mv, current_ma, self.now_us) {
            self.say(line);
        }
        let deferred = std::mem::take(&mut self.deferred);
        self.carry_out(deferred);
        let observed = self.observe();
        let orders = self.sequence.pass(&observed);
        self.carry_out(orders);
        // **The dry run's guarantee, at every pass**: the ESC is never armed but at zero
        // throttle only, and its throttle is 0.
        assert_eq!(self.esc.throttle, 0, "a throttle at {}", self.now_us);
        if self.esc.frames() {
            assert!(
                self.esc.zero_only,
                "armed other than zero-only at {}",
                self.now_us
            );
        }
        // The saves that ended, and the status line's fields every few seconds.
        let mut ended = Vec::new();
        self.saves_ending.retain(|(at_us, line)| {
            let due = *at_us <= self.now_us;
            if due {
                ended.push(line.clone());
            }
            !due
        });
        for line in ended {
            self.say(line);
        }
        if self.now_us >= self.next_status_us && self.sequence.state() != ExperimentState::Done {
            self.next_status_us = self.now_us + STATUS_EVERY_US;
            let line = self.status_line();
            self.say(line);
        }
    }

    /// **The INA226's current now**, in mA: the armed ESC's idle draw while frames go, else none --
    /// the records' shunt steps of 2.5 µV over the shunt.
    fn current_ma(&self) -> f32 {
        match self.esc.frames() {
            true => IDLE_SHUNT_RAW as f32 * 2.5 / self.parameters.shunt_milliohm,
            false => 0.0,
        }
    }

    /// **What the board saw in this pass**, as sequencer.rs's `observe` gathers it.
    fn observe(&mut self) -> Observed {
        let now_us = self.now_us;
        let record = match now_us % TELEMETRY_PERIOD_US {
            0 => Some(self.record()),
            _ => None,
        };
        // Every stop the ESC counted: the simulated motor coasts, as the real one would.
        if self.esc.stops != self.stops_seen {
            self.stops_seen = self.esc.stops;
            self.plant.stop();
        }
        // The plant's speed at the record's moment, while frames go to the ESC.
        let sample = self.plant.advance(now_us);
        let speed = match (&record, self.esc.frames()) {
            (Some(record), true) => Some(SpeedSample {
                time_us: record.time_us,
                rpm: sample.rpm,
                weight: sample.weight,
            }),
            _ => None,
        };
        let recordings = self.recordings_back();
        let buffers_home = match self.buffers_back_us {
            Some(back_us) => now_us >= back_us,
            None => self.recording.is_none(),
        };
        // The noisy bench's blocks, one a line: each microphone about 60 dB and each axis about
        // a still stand's few mg, each wobbling by a pattern of its own.
        let mut sound_blocks = Vec::new();
        let mut vibration_blocks = Vec::new();
        if self.noisy && record.is_some() {
            let line = now_us / TELEMETRY_PERIOD_US;
            for position in Position::ALL {
                let wobble = ((line * 31 + position.index() as i64 * 7) % 11 - 5) as f32;
                sound_blocks.push(SoundBlock {
                    position,
                    time_us: now_us,
                    level_db: 60.0 + wobble * 0.1,
                });
            }
            let wobble = ((line * 17) % 9 - 4) as f32;
            vibration_blocks.push(VibrationBlock {
                time_us: now_us,
                levels_mg: [8.0 + wobble, 11.0 - wobble, 25.0 + wobble * 0.5],
            });
        }
        Observed {
            now_us,
            record,
            speed,
            motor: MotorSeen {
                state: self.esc.state,
                target_rpm: self.plant.target_rpm(),
                set_point_rpm: self.plant.set_point_rpm(),
                throttle_limited: false,
                stops: self.esc.stops,
                last_stop: self.esc.last_stop.clone(),
                arm_failed: self.arm_failed.take(),
                speed_failed: None,
            },
            recordings,
            buffers_home,
            card_idle: now_us >= self.card_busy_until_us,
            card_failed: false,
            screen_drawn: now_us >= self.drawn_at_us,
            sound_blocks,
            vibration_blocks,
            room: None,
            aht20: None,
            // Steady through the second: the bench's supply steps at once.
            supply: match self.supply_mv {
                Some(millivolts) => Some(Second::steady(millivolts)),
                None => None,
            },
        }
    }

    /// **The telemetry record closing now**, wholly real: the ESC's own zero speed while frames go,
    /// its idle draw at every INA226 result; no cell, but on the noisy bench, whose cell's sample
    /// ready in the period reads the still propeller with the stand's noise, the fixtures' samples
    /// one after another, round and round.
    fn record(&mut self) -> Telemetry {
        let now_us = self.now_us;
        self.telemetry_sequence += 1;
        let cell_sample = now_us / fixtures::DRY_PERIOD_US;
        let cell_ready_us = cell_sample * fixtures::DRY_PERIOD_US;
        let cell_fresh = self.noisy && cell_ready_us > now_us - TELEMETRY_PERIOD_US;
        let noise = [
            fixtures::DRY_SEED.as_slice(),
            fixtures::DRY_DWELL.as_slice(),
        ]
        .concat();
        let cell_raw = NOISY_STILL_COUNTS + noise[cell_sample as usize % noise.len()];
        let frames = self.esc.frames();
        let ina226_ready_us = now_us / INA226_PERIOD_US * INA226_PERIOD_US;
        let fresh = ina226_ready_us > now_us - TELEMETRY_PERIOD_US;
        let shunt_raw = match frames {
            true => IDLE_SHUNT_RAW,
            false => 0,
        };
        Telemetry {
            sequence: self.telemetry_sequence,
            time_us: now_us,
            state: self.esc.state,
            target_rpm: None,
            set_point_rpm: None,
            throttle: self.esc.throttle,
            good_replies: match frames {
                true => 50,
                false => 0,
            },
            bad_replies: 0,
            electrical_rpm: match frames {
                true => Some(0),
                false => None,
            },
            cell_time_us: match cell_fresh {
                true => Some(cell_ready_us),
                false => None,
            },
            cell_raw: match cell_fresh {
                true => Some(cell_raw),
                false => None,
            },
            ina226_time_us: match fresh {
                true => Some(ina226_ready_us),
                false => None,
            },
            ina226_bus_raw: match fresh {
                true => Some(BUS_RAW_AT_9_V),
                false => None,
            },
            ina226_shunt_raw: match fresh {
                true => Some(shunt_raw),
                false => None,
            },
            esc_time_us: None,
            esc_temperature_c: None,
            esc_voltage_mv: None,
            esc_current_ma: None,
            wake_pa: None,
            vibration_mg: None,
            recording: self.sequence.recording(),
            flags: experiment::Flags::none(),
        }
    }

    /// The window's recordings, 30 ms after its end: each microphone at 60 dB.
    fn recordings_back(&mut self) -> Option<RecordingsBack> {
        let back_us = match &self.recording {
            Some((window, _)) => window.end_us + RECORDINGS_BACK_US,
            None => return None,
        };
        if self.now_us < back_us {
            return None;
        }
        let (_, microphones) = match self.recording.take() {
            Some(recording) => recording,
            None => return None,
        };
        let mut sound = Vec::new();
        for position in microphones {
            sound.push(SoundLevel {
                position,
                level_db: Some(60.0),
                dropped_frames: 0,
            });
        }
        Some(RecordingsBack {
            sound,
            vibration: None,
        })
    }

    /// **The orders, carried out as sequencer.rs's `carry_out` does in a dry run.**
    fn carry_out(&mut self, orders: Vec<Order>) {
        let now_us = self.now_us;
        for order in orders {
            self.orders.push(order.clone());
            match order {
                Order::Arm { zero_only, .. } => {
                    self.zero_only_asked.push(zero_only);
                    // The newest reading: a test's own, else the mean's, a settled supply.
                    let newest_mv = match self.newest_mv {
                        Some(millivolts) => Some(millivolts),
                        None => self.supply_mv,
                    };
                    if let Err(refusal) = self.esc.arm_zero_only(
                        now_us,
                        self.parameters.arm_ms,
                        self.supply_mv,
                        newest_mv,
                    ) {
                        self.arm_failed = Some(refusal);
                    }
                }
                // A dry run's speeds go to the simulated motor, never to the ESC.
                Order::Speed(target_rpm) => self.plant.speed(target_rpm),
                Order::Disarm => {
                    self.esc.disarm();
                    self.plant.stop();
                }
                Order::Stop { reason, value } => {
                    let line = self.esc.stop(reason, &value, now_us);
                    self.say(line);
                    self.plant.stop();
                }
                // Held from Start to the end: the release while waiting is not taken.
                Order::HoldCard | Order::ReleaseCard => {}
                Order::Event { kind, text } => {
                    self.say(format!(
                        "event time_us={now_us} kind={} text={text}",
                        kind.word()
                    ));
                }
                Order::Warning { code, text } => {
                    self.say(format!("warning time_us={now_us} code={code} text={text}"));
                }
                Order::Show(_) => self.drawn_at_us = now_us + DRAW_US,
                Order::OpenWindow {
                    window,
                    microphones,
                    ..
                } => {
                    if window.kind.records() {
                        self.recording = Some((window, microphones));
                        self.buffers_back_us = None;
                    }
                }
                Order::PointsRow(_) => {}
                Order::DwellLine(line) => self.say(line.line()),
                Order::Save(save) => self.save(&save),
                // `let _`: the job's end is not needed here.
                Order::WriteConfig => {
                    let _ = self.card_job(CONFIG_JOB_US);
                }
                Order::Flush => {
                    let _ = self.card_job(FLUSH_JOB_US);
                }
                Order::RemoveMarker => {
                    let _ = self.card_job(MARKER_JOB_US);
                }
            }
        }
    }

    /// **A save on the card**: its files at the card's speed, its `saved` line at its end, the
    /// buffers home after.
    fn save(&mut self, save: &Save) {
        let mut bytes = 0;
        for file in &save.files {
            bytes += plan::WAV_HEADER_BYTES as i64
                + plan::AUDIO_BYTES_PER_SECOND as i64 * file.row.window.duration_us() / SECOND_US;
        }
        let finish_us = self.card_job(bytes * SECOND_US / CARD_BYTES_PER_SECOND);
        self.buffers_back_us = Some(finish_us + BUFFERS_BACK_US);
        let recording = match save.window.recording {
            Some(recording) => recording,
            None => 0,
        };
        let line = format!(
            "saved id={recording} files={} bytes={bytes}",
            save.files.len()
        );
        self.saves_ending.push((finish_us, line));
    }

    /// A card job queued after the last: when it ends.
    fn card_job(&mut self, duration_us: i64) -> i64 {
        let start_us = self.card_busy_until_us.max(self.now_us);
        self.card_busy_until_us = start_us + duration_us;
        self.card_busy_until_us
    }

    /// **The status line's run of experiment fields**, then the speed's and the flags, as the
    /// firmware's status line prints them from the step machine's status.
    fn status_line(&self) -> String {
        let status: RunStatus = self.sequence.status(self.now_us);
        let target = match status.target_rpm {
            Some(rpm) => format!("{rpm:.0}"),
            None => "-".to_string(),
        };
        let rpm = match status.rpm {
            Some(rpm) => format!("{rpm:.0}"),
            None => "-".to_string(),
        };
        format!(
            "status time_us={} state={} {} target_rpm={target} rpm={rpm} throttle={} flags={}",
            self.now_us,
            self.esc.state.word(),
            status.experiment_fields(),
            self.esc.throttle,
            status.flags.line_words()
        )
    }

    /// **`experiment retry [inspected=yes]`**, its orders deferred to the next pass.
    fn retry(&mut self, inspected: bool) -> Result<(), Refusal> {
        let orders = self.sequence.retry(inspected, self.now_us)?;
        self.deferred = orders;
        Ok(())
    }

    /// **Retry once the stopped window is kept**: asked again each pass while it answers `busy`,
    /// which it does, changing nothing, while the stopped recording runs to its end and is saved;
    /// at most 20 s.
    fn retry_when_kept(&mut self, inspected: bool) -> Result<(), Refusal> {
        let until_us = self.now_us + 20 * SECOND_US;
        loop {
            match self.retry(inspected) {
                Err(refusal) if refusal.code == "busy" && self.now_us < until_us => self.pass(),
                answer => return answer,
            }
        }
    }

    /// **`experiment end`**, its orders deferred to the next pass.
    fn end(&mut self, client: &str) {
        self.deferred = self.sequence.end(client, self.now_us);
    }

    /// **`trip rule=<rule>`**, its orders deferred to the next pass, as sequencer.rs defers them:
    /// the board answers `ok trip` at once, and its `stop` line comes a pass later.
    fn trip(&mut self, rule: WatchRule) -> Result<(), Refusal> {
        let orders = self.sequence.trip(rule, self.now_us)?;
        self.deferred = orders;
        Ok(())
    }

    /// Every line printed that holds `words`.
    fn lines_with(&self, words: &str) -> Vec<String> {
        let mut found = Vec::new();
        for line in &self.lines {
            if line.contains(words) {
                found.push(line.clone());
            }
        }
        found
    }

    /// Every dwell line printed.
    fn dwell_lines(&self) -> Vec<&String> {
        let mut found = Vec::new();
        for line in &self.lines {
            if line.starts_with("dwell ") {
                found.push(line);
            }
        }
        found
    }

    /// Whether an order `wanted` picks was given.
    fn ordered(&self, wanted: fn(&Order) -> bool) -> usize {
        let mut count = 0;
        for order in &self.orders {
            if wanted(order) {
                count += 1;
            }
        }
        count
    }

    /// The window under way, its kind as the status line's phase tells it.
    fn phase(&self) -> Option<Phase> {
        self.sequence.phase()
    }
}

/// **The setup the bench runs**: protocol.md's example cut short, 3,000 to 5,000 RPM in steps of
/// 1,000 with the down offset 500 -- three points up, two down -- the shortest dwell, 5 s, as a
/// dry run.
fn short_dry_run() -> Setup {
    let mut setup = fixtures::the_100_mm_example();
    setup.points.top_rpm = 5000.0;
    setup.dwell_s = 5;
    setup.dry_run = true;
    setup
}

/// Whether an order is `Disarm`.
fn is_disarm(order: &Order) -> bool {
    match order {
        Order::Disarm => true,
        _ => false,
    }
}

/// Whether an order is the marker's removal.
fn is_marker_removal(order: &Order) -> bool {
    match order {
        Order::RemoveMarker => true,
        _ => false,
    }
}

/// Whether an order is a speed above zero.
fn is_speed_above_zero(order: &Order) -> bool {
    match order {
        Order::Speed(target_rpm) => *target_rpm > 0.0,
        _ => false,
    }
}

// --- the tests -------------------------------------------------------------------------------

/// **A whole dry run, Start to its end, as the board prints it**: the silence, the arming at zero
/// throttle only, the zero before, three dwells up, the turn, two dwells down, the zero after,
/// disarmed, the silence after, done. Every speed went to the simulated motor, the ESC's throttle
/// stayed 0, every dwell line and the status line say `dry_run`, and the dwells' speeds are the
/// plant's, within ±0.5 % of their targets, while telemetry kept the ESC's own zero.
#[test]
fn a_whole_dry_run_prints_its_lines() {
    let mut board = Board::new(short_dry_run(), true);
    board.run_to_the_end();

    assert_eq!(board.sequence.state(), ExperimentState::Done);
    assert_eq!(board.esc.state, MotorState::Idle);
    assert!(!board.zero_only_asked.is_empty());
    for zero_only in &board.zero_only_asked {
        assert!(*zero_only, "an arming asked without zero_only");
    }
    assert_eq!(board.ordered(is_disarm), 1);
    assert_eq!(board.ordered(is_marker_removal), 1);
    // The speeds were ordered, and went to the plant: the ESC's throttle stayed 0 at every pass.
    assert!(board.ordered(is_speed_above_zero) >= 5);

    let dwells = board.dwell_lines();
    assert_eq!(dwells.len(), 5);
    let targets = ["3000", "4000", "5000", "4500", "3500"];
    for (line, target) in dwells.iter().zip(targets) {
        assert!(line.contains("dry_run"), "{line}");
        // The plant's speed, whole: within ±0.5 % of the target.
        let rpm: f64 = match line.split(' ').find(|word| word.starts_with("rpm=")) {
            Some(word) => word["rpm=".len()..].parse().expect("a number"),
            None => panic!("no rpm in {line}"),
        };
        let target: f64 = target.parse().expect("a number");
        assert!((rpm - target).abs() <= target * 0.005, "{line}");
        // No cell, so no thrust; the ESC's real idle draw, 33 mA at 9 V.
        assert!(line.contains("thrust_g=-"), "{line}");
        assert!(line.contains("power_w=0.29925"), "{line}");
    }
    let mut kinds = Vec::new();
    for line in &board.lines {
        if let Some(rest) = line.strip_prefix("event ") {
            if let Some(kind) = rest.split(' ').find(|word| word.starts_with("kind=")) {
                kinds.push(kind["kind=".len()..].to_string());
            }
        }
    }
    let expected = [
        "start", "silence", "sweep", "point", "point", "point", "turn", "point", "point",
        "silence", "done",
    ];
    assert_eq!(kinds, expected);
    for line in &board.lines {
        if line.starts_with("status ") {
            assert!(line.contains("dry_run"), "{line}");
            assert!(line.contains("throttle=0"), "{line}");
        }
    }
}

/// **A propeller's dry run runs to its end on the stand's noise, every rule of the watch judging**:
/// the cell read as the stand's own dry run read it, about 0 g from its zero with the noise and
/// the drift of its noisiest dwell, the microphones' and the vibration's blocks wobbling, the ESC's
/// idle draw and the simulated speed. No rule fires -- not thrust, whose median near 0 g once made
/// a dry run of a propeller stop at "thrust fell 8,757 %" -- and every dwell's row has each of the
/// five rules' excursions, under its band's edge, thrust's under a tenth of its 0.1 g floor.
#[test]
fn a_propeller_s_dry_run_runs_to_its_end_on_the_stand_s_noise() {
    let mut board = Board::noisy(short_dry_run());
    board.run_to_the_end();
    assert_eq!(board.sequence.state(), ExperimentState::Done);
    assert!(
        board.sequence.stops().is_empty(),
        "{:?}",
        board.sequence.stops()
    );
    let mut dwells = 0;
    for order in &board.orders {
        let row = match order {
            Order::PointsRow(row) => row,
            _ => continue,
        };
        if let WindowKind::Dwell(_) = row.window.kind {
            dwells += 1;
            let watch = row.watch;
            let shares = [
                ("thrust", watch.thrust),
                ("power", watch.power),
                ("sound", watch.sound),
                ("speed", watch.speed),
                ("vibration", watch.vibration),
            ];
            for (rule, share) in shares {
                match share {
                    Some(share) => assert!(share.abs() < 1.0, "{rule}: {share}"),
                    None => panic!("{rule} judged nothing in {:?}", row.window),
                }
            }
            match watch.thrust {
                Some(share) => assert!(share.abs() < 0.1, "thrust: {share}"),
                None => panic!("no thrust"),
            }
        }
    }
    assert_eq!(dwells, 5);
}

/// **A dry run with no zero at the turn** (`top_turn_zero=no`): the simulated motor runs from the
/// top straight into the down leg, the ESC still at zero throttle at every pass. The same events,
/// `event kind=turn` saying the motor runs on; the speeds the points' and the zero after's
/// slow-down to the start, the only zero throttle the zero after's; the zero before and the zero
/// after the only zeros; and each down dwell's speed the plant's, within ±0.5 % of its target,
/// the plant having followed the loop down from the top.
#[test]
fn a_dry_run_with_no_zero_at_the_turn_runs_on_into_the_down_leg() {
    let mut setup = short_dry_run();
    setup.top_turn_zero = false;
    let mut board = Board::new(setup, false);
    board.run_to_the_end();
    assert_eq!(board.sequence.state(), ExperimentState::Done);
    assert_eq!(board.ordered(is_disarm), 1);

    let mut speeds = Vec::new();
    let mut zeros = Vec::new();
    for order in &board.orders {
        match order {
            Order::Speed(target_rpm) => speeds.push(*target_rpm),
            Order::OpenWindow { window, .. } => match window.kind {
                WindowKind::ZeroBefore { .. } => zeros.push("before"),
                WindowKind::ZeroTurn { .. } => zeros.push("turn"),
                WindowKind::ZeroAfter { .. } => zeros.push("after"),
                WindowKind::Silence | WindowKind::Dwell(_) | WindowKind::SilenceAfter => {}
            },
            _ => {}
        }
    }
    assert_eq!(
        speeds,
        [3000.0, 4000.0, 5000.0, 4500.0, 3500.0, 3000.0, 0.0]
    );
    assert_eq!(zeros, ["before", "after"]);

    let turns = board.lines_with("kind=turn");
    assert_eq!(turns.len(), 1);
    assert!(
        turns[0].ends_with(
            "text=sweep 1 of 1: the up leg ends at 5000 RPM; no zero at the turn: the motor runs \
             on into the down leg without stopping"
        ),
        "{}",
        turns[0]
    );
    let dwells = board.dwell_lines();
    assert_eq!(dwells.len(), 5);
    for (line, target) in dwells.iter().zip([3000.0, 4000.0, 5000.0, 4500.0, 3500.0]) {
        let rpm: f64 = match line.split(' ').find(|word| word.starts_with("rpm=")) {
            Some(word) => word["rpm=".len()..].parse().expect("a number"),
            None => panic!("no rpm in {line}"),
        };
        assert!((rpm - target).abs() <= target * 0.005, "{line}");
    }
}

/// **The heartbeat in the silence**: the last live client lost while the ESC is still idle is a
/// stop all the same, counted by motor.rs; the run waits, the silence runs to its end and is
/// kept, no inspection is asked, and Retry, carried out a pass later, arms at zero throttle only
/// and runs to the end.
#[test]
fn the_heartbeat_in_the_silence_waits_and_retry_runs_on() {
    let mut board = Board::new(short_dry_run(), false);
    let in_silence = board.run_until(30 * SECOND_US, |board| {
        board.phase() == Some(Phase::Silence) && board.sequence.recording() == Some(1)
    });
    assert!(in_silence);
    assert_eq!(board.esc.state, MotorState::Idle);
    let now_us = board.now_us;
    let line = board.esc.stop(StopReason::Heartbeat, "0", now_us);
    assert!(line.contains("reason=heartbeat value=0"));
    board.pass();
    assert_eq!(board.sequence.state(), ExperimentState::Waiting);
    let banner = match board.sequence.banner() {
        Some(banner) => banner,
        None => panic!("no banner"),
    };
    assert_eq!(banner, "Stopped: the last client's connection closed.");
    // Retry refused while the silence still records, then taken without an inspection.
    match board.retry(false) {
        Err(refusal) => assert_eq!(refusal.code, "busy"),
        Ok(()) => panic!("retried while the stopped silence records"),
    }
    if let Err(refusal) = board.retry_when_kept(false) {
        panic!("{refusal:?}");
    }
    board.run_to_the_end();
    assert_eq!(board.sequence.state(), ExperimentState::Done);
    for zero_only in &board.zero_only_asked {
        assert!(*zero_only);
    }
    // The silence kept once, aborted, and never recorded again.
    let mut silences = 0;
    for order in &board.orders {
        if let Order::PointsRow(row) = order {
            if row.window.kind == WindowKind::Silence {
                silences += 1;
                assert!(row.flags.contains(Flag::Aborted));
            }
        }
    }
    assert_eq!(silences, 1);
    assert_eq!(board.dwell_lines().len(), 5);
}

/// **A client's stop in a dwell, Retry, then End while running**: the stop at once, the dwell
/// kept and flagged `aborted`, no inspection asked; Retry runs the sweep again as its attempt 2;
/// End while it runs stops for the client first, ends, and disarms once the simulated motor has
/// coasted to 0.
#[test]
fn a_client_stop_then_retry_then_end_while_running() {
    let mut board = Board::new(short_dry_run(), false);
    let in_dwell = board.run_until(5 * 60 * SECOND_US, |board| {
        let status = board.sequence.status(board.now_us);
        board.phase() == Some(Phase::Dwell) && status.point == Some(2)
    });
    assert!(in_dwell);
    let now_us = board.now_us;
    let line = board.esc.stop(StopReason::Client, "browser1", now_us);
    board.say(line);
    board.pass();
    assert_eq!(board.sequence.state(), ExperimentState::Waiting);
    assert_eq!(board.esc.state, MotorState::Stopped);
    let stops = board.sequence.stops();
    assert!(!stops[0].why.needs_inspection());
    if let Err(refusal) = board.retry_when_kept(false) {
        panic!("{refusal:?}");
    }
    // Into the second attempt's first dwell, then End.
    let again = board.run_until(5 * 60 * SECOND_US, |board| {
        board.phase() == Some(Phase::Dwell)
            && board.sequence.progress().attempt == 2
            && board.sequence.status(board.now_us).point == Some(1)
    });
    assert!(again);
    board.end("browser1");
    board.run_to_the_end();
    assert_eq!(board.sequence.state(), ExperimentState::Ended);
    assert_eq!(board.esc.state, MotorState::Idle);
    assert_eq!(board.ordered(is_disarm), 1);
    // Two stops, both the client's, and the aborted dwells kept.
    let stops = board.sequence.stops();
    assert_eq!(stops.len(), 2);
    for record in stops {
        match &record.why {
            WaitReason::Stopped(stop) => assert_eq!(stop.reason, StopReason::Client),
            other => panic!("{other:?}"),
        }
    }
    let mut aborted = 0;
    for line in board.dwell_lines() {
        if line.contains("aborted") {
            aborted += 1;
        }
    }
    assert_eq!(aborted, 2);
}

/// **A limit's stop asks for the inspection**: `ina226_silent` in a settle; Retry without
/// `inspected=yes` is refused `inspection_needed`; with it, the inspection is said and the run
/// goes on at zero throttle only.
#[test]
fn a_limit_stop_asks_for_the_inspection() {
    let mut board = Board::new(short_dry_run(), false);
    let settling = board.run_until(5 * 60 * SECOND_US, |board| {
        board.phase() == Some(Phase::Settle)
    });
    assert!(settling);
    let now_us = board.now_us;
    let line = board.esc.stop(StopReason::Ina226Silent, "301", now_us);
    board.say(line);
    board.pass();
    assert_eq!(board.sequence.state(), ExperimentState::Waiting);
    match board.retry_when_kept(false) {
        Err(refusal) => assert_eq!(refusal.code, "inspection_needed"),
        Ok(()) => panic!("retried without the inspection"),
    }
    if let Err(refusal) = board.retry(true) {
        panic!("{refusal:?}");
    }
    board.pass();
    let inspected = board
        .lines
        .iter()
        .any(|line| line.contains("kind=inspected"));
    assert!(inspected);
    board.run_to_the_end();
    assert_eq!(board.sequence.state(), ExperimentState::Done);
    for zero_only in &board.zero_only_asked {
        assert!(*zero_only);
    }
}

/// **The banner of the trip below**: the rule fired, the point's target and where the run was,
/// then the inspection asked.
const TRIP_BANNER: &str = "Stopped by trip: watch_power fired at 4,000 RPM, sweep 1, up leg, \
                           point 2. Unplug the charger to inspect the propeller.";

/// **A `trip` refused `not_armed`**, in the crate's words, which the firmware passes on: nothing
/// deferred, the run as it was.
fn assert_trip_refused(board: &mut Board) {
    let state = board.sequence.state();
    let phase = board.phase();
    match board.trip(WatchRule::Power) {
        Err(refusal) => {
            assert_eq!(refusal.code, "not_armed");
            assert_eq!(
                refusal.text,
                "trip acts in a dwell, while the watch is armed"
            );
        }
        Ok(()) => panic!("tripped at {}", board.now_us),
    }
    assert!(board.deferred.is_empty());
    assert_eq!(board.sequence.state(), state);
    assert_eq!(board.phase(), phase);
}

/// The points.csv row of the window recorded as `recording`, once kept.
fn row_of(board: &Board, recording: u32) -> Option<experiment::PointsRow> {
    for order in &board.orders {
        if let Order::PointsRow(row) = order {
            if row.window.recording == Some(recording) {
                return Some(*row);
            }
        }
    }
    None
}

/// **`trip rule=watch_power` in a dry run's dwell, as the firmware carries it out** (protocol.md,
/// `trip`; bringup.md, "The watch"): `not_armed` in the silence, the ESC still unarmed, and in a
/// settle; in point 2's dwell, its watch armed, answered at once and carried out at the next pass
/// -- the `stop` line `reason=trip value=watch_power`, the ESC stopped and the simulated motor
/// coasting, `event kind=stopped` with the banner asking for the inspection, the run waiting, a
/// second trip `not_armed`. The dwell runs to its end and is kept, its row and its `dwell` line
/// `aborted`, its files saved; the stop is recorded once, though the ESC counts it a pass after
/// the step machine. Retry is refused `inspection_needed`, then taken with `inspected=yes`, and
/// the run goes on to its end, every arming at zero throttle only.
#[test]
fn a_trip_in_a_dry_runs_dwell_stops_it_with_every_consequence() {
    let mut board = Board::new(short_dry_run(), false);
    let in_silence = board.run_until(30 * SECOND_US, |board| {
        board.phase() == Some(Phase::Silence) && board.sequence.recording() == Some(1)
    });
    assert!(in_silence);
    assert_eq!(board.esc.state, MotorState::Idle);
    assert_trip_refused(&mut board);
    let settling = board.run_until(5 * 60 * SECOND_US, |board| {
        board.phase() == Some(Phase::Settle)
    });
    assert!(settling);
    assert_trip_refused(&mut board);
    // Point 2's dwell, its window started and its watch armed.
    let armed = board.run_until(5 * 60 * SECOND_US, |board| {
        let status = board.sequence.status(board.now_us);
        board.phase() == Some(Phase::Dwell)
            && status.point == Some(2)
            && status.flags.contains(Flag::WatchArmed)
    });
    assert!(armed);
    let dwell = match board.sequence.recording() {
        Some(recording) => recording,
        None => panic!("no recording in the dwell"),
    };
    if let Err(refusal) = board.trip(WatchRule::Power) {
        panic!("{refusal:?}");
    }
    // Answered, nothing carried out yet: the `stop` line follows `ok trip`, a pass later.
    assert!(board.lines_with("stop time_us=").is_empty());
    assert_eq!(board.esc.state, MotorState::Armed);
    board.pass();
    let stop_lines = board.lines_with("stop time_us=");
    assert_eq!(stop_lines.len(), 1, "{stop_lines:?}");
    assert!(
        stop_lines[0].ends_with("reason=trip value=watch_power"),
        "{}",
        stop_lines[0]
    );
    assert_eq!(board.esc.state, MotorState::Stopped);
    assert_eq!(board.plant.target_rpm(), 0.0);
    let stopped = board.lines_with("kind=stopped");
    assert_eq!(stopped.len(), 1, "{stopped:?}");
    assert!(
        stopped[0].ends_with(&format!("kind=stopped text={TRIP_BANNER}")),
        "{}",
        stopped[0]
    );
    assert_eq!(board.sequence.state(), ExperimentState::Waiting);
    match board.sequence.banner() {
        Some(banner) => assert_eq!(banner, TRIP_BANNER),
        None => panic!("no banner"),
    }
    assert_trip_refused(&mut board);
    // The dwell runs to its end and is kept, `aborted`, the run waiting all the while.
    let until_us = board.now_us + 30 * SECOND_US;
    let mut kept = None;
    while kept.is_none() && board.now_us < until_us {
        board.pass();
        kept = row_of(&board, dwell);
    }
    match kept {
        Some(row) => assert!(row.flags.contains(Flag::Aborted), "{:?}", row.flags),
        None => panic!("the dwell's row was not kept"),
    }
    let mut saved = false;
    for order in &board.orders {
        if let Order::Save(save) = order {
            if save.window.recording == Some(dwell) {
                saved = true;
            }
        }
    }
    assert!(saved);
    assert_eq!(board.sequence.state(), ExperimentState::Waiting);
    assert!(
        board.plant.speed_rpm() < 100.0,
        "{}",
        board.plant.speed_rpm()
    );
    // One stop, the trip's, asking for the inspection.
    let stops = board.sequence.stops();
    assert_eq!(stops.len(), 1);
    match &stops[0].why {
        WaitReason::Stopped(stop) => {
            assert_eq!(stop.reason, StopReason::Trip);
            assert_eq!(stop.value, "watch_power");
        }
        other => panic!("{other:?}"),
    }
    assert!(experiment::sequence::inspection_needed(stops));
    match board.retry_when_kept(false) {
        Err(refusal) => assert_eq!(refusal.code, "inspection_needed"),
        Ok(()) => panic!("retried without the inspection"),
    }
    if let Err(refusal) = board.retry(true) {
        panic!("{refusal:?}");
    }
    board.pass();
    assert_eq!(board.lines_with("kind=inspected").len(), 1);
    board.run_to_the_end();
    assert_eq!(board.sequence.state(), ExperimentState::Done);
    for zero_only in &board.zero_only_asked {
        assert!(*zero_only);
    }
    // Two dwells before the trip, point 2's aborted; the sweep's five again after Retry.
    let dwells = board.dwell_lines();
    assert_eq!(dwells.len(), 7);
    let mut aborted = 0;
    for line in &dwells {
        if line.contains("aborted") {
            aborted += 1;
        }
    }
    assert_eq!(aborted, 1);
    assert_trip_refused(&mut board);
}

/// Whether the silence after records: every sweep done and a recording under way.
fn in_the_silence_after(board: &Board) -> bool {
    board.sequence.progress().sweeps_done == 1 && board.sequence.recording().is_some()
}

/// The silence after's points.csv row, once kept.
fn silence_after_row(board: &Board) -> Option<experiment::PointsRow> {
    for order in &board.orders {
        if let Order::PointsRow(row) = order {
            if row.window.kind == WindowKind::SilenceAfter {
                return Some(*row);
            }
        }
    }
    None
}

/// **A stop in the silence after makes no wait** (protocol.md, "A stop"): a client's stop while
/// its window records, the ESC idle and every sweep run. The run never waits: the stop is kept
/// where the run was -- the last sweep, no leg and no point -- the window runs to its end, its
/// row flagged `aborted`, and the run is done. motor.rs's `stop` line alone tells of it: no
/// `event kind=stopped`, no banner.
#[test]
fn a_stop_in_the_silence_after_does_not_make_the_run_wait() {
    let mut board = Board::new(short_dry_run(), false);
    assert!(board.run_until(10 * 60 * SECOND_US, in_the_silence_after));
    assert_eq!(board.esc.state, MotorState::Idle);
    let now_us = board.now_us;
    let line = board.esc.stop(StopReason::Client, "browser1", now_us);
    board.say(line);
    let mut waited = false;
    let until_us = board.now_us + 60 * SECOND_US;
    while board.now_us < until_us && board.sequence.state() != ExperimentState::Done {
        board.pass();
        if board.sequence.state() == ExperimentState::Waiting {
            waited = true;
        }
    }
    assert!(!waited);
    assert_eq!(board.sequence.state(), ExperimentState::Done);
    assert_eq!(board.sequence.banner(), None);
    let stops = board.sequence.stops();
    assert_eq!(stops.len(), 1);
    match &stops[0].why {
        WaitReason::Stopped(stop) => assert_eq!(stop.reason, StopReason::Client),
        other => panic!("{other:?}"),
    }
    assert_eq!(stops[0].sweep, Some(1));
    assert_eq!(stops[0].leg, None);
    assert_eq!(stops[0].point, None);
    match silence_after_row(&board) {
        Some(row) => assert!(row.flags.contains(Flag::Aborted), "{:?}", row.flags),
        None => panic!("no row of the silence after"),
    }
    for line in &board.lines {
        assert!(!line.contains("kind=stopped"), "{line}");
    }
    assert_eq!(board.ordered(is_marker_removal), 1);
    board.run_to_the_end();
}

/// **End in the silence after** ends a run whose every sweep ran: ended, its words saying so; the
/// window runs to its end and is kept, its row `aborted` and its files saved; then config.json,
/// the flush and the marker.
#[test]
fn end_in_the_silence_after_ends_with_every_sweep_run() {
    let mut board = Board::new(short_dry_run(), false);
    assert!(board.run_until(10 * 60 * SECOND_US, in_the_silence_after));
    board.end("browser1");
    // Ended at once; the window records to its end before the last writes.
    let written = board.run_until(30 * SECOND_US, |board| {
        board.ordered(is_marker_removal) == 1
    });
    assert!(written);
    assert_eq!(board.sequence.state(), ExperimentState::Ended);
    let mut ended = Vec::new();
    for line in &board.lines {
        if line.contains("kind=ended") {
            ended.push(line.clone());
        }
    }
    assert_eq!(ended.len(), 1);
    assert!(
        ended[0].ends_with("text=ended by browser1 in the silence after, every sweep run"),
        "{}",
        ended[0]
    );
    match silence_after_row(&board) {
        Some(row) => assert!(row.flags.contains(Flag::Aborted), "{:?}", row.flags),
        None => panic!("no row of the silence after"),
    }
    let mut saved = false;
    for order in &board.orders {
        if let Order::Save(save) = order {
            if save.window.kind == WindowKind::SilenceAfter {
                assert_eq!(save.files.len(), 3);
                saved = true;
            }
        }
    }
    assert!(saved);
    assert_eq!(board.ordered(is_marker_removal), 1);
}

/// **A dry run arms only on a settled supply**: its arming comes while the second's mean still
/// holds 9 V and the newest reading already 12 V, as after a charger plugged back in at another
/// voltage, and is refused `supply`, the run waiting with no inspection asked; once the newest
/// reading agrees with the mean, Retry arms it, its upper stop from the settled voltage, and the
/// run goes on to its end.
#[test]
fn a_dry_run_arms_only_on_a_settled_supply() {
    let mut board = Board::new(short_dry_run(), false);
    board.newest_mv = Some(12_000.0);
    let waiting = |board: &Board| board.sequence.state() == ExperimentState::Waiting;
    assert!(board.run_until(10 * 60 * SECOND_US, waiting));
    match board.sequence.stops().last() {
        Some(record) => match &record.why {
            WaitReason::NotArmed { code, .. } => assert_eq!(code, "supply"),
            other => panic!("{other:?}"),
        },
        None => panic!("no wait recorded"),
    }
    assert_eq!(board.esc.state, MotorState::Idle);
    board.newest_mv = None;
    assert!(board.retry_when_kept(false).is_ok());
    let armed = |board: &Board| board.esc.state == MotorState::Armed;
    assert!(board.run_until(30 * SECOND_US, armed));
    assert_eq!(board.esc.supply_max_mv, Some(9_500.0));
    board.run_to_the_end();
    assert_eq!(board.sequence.state(), ExperimentState::Done);
}

/// **The switches turned down in a dry run's dwell end it there**: the ESC is never given a
/// throttle, so the supply is judged through the whole run, and no limit acts on a fall at zero
/// throttle -- the floor is judged only while driven; the new voltage held a second ends the run,
/// at most two seconds after the switch --
/// speed 0 to the simulated motor, the dwell kept to its end and flagged `aborted`, its files
/// saved, the ESC disarmed once the motor has read 0 for 3 s, no stop, and the end's words saying
/// what the supply did.
#[test]
fn a_dry_run_ends_in_a_dwell_when_the_switches_turn_down() {
    let mut board = Board::new(short_dry_run(), false);
    // A dwell whose window is ordered: its recording numbered.
    let in_a_dwell =
        |board: &Board| board.phase() == Some(Phase::Dwell) && board.sequence.recording().is_some();
    assert!(board.run_until(10 * 60 * SECOND_US, in_a_dwell));
    let switched_us = board.now_us;
    let dwell = match board.sequence.recording() {
        Some(recording) => recording,
        None => panic!("no recording in the dwell"),
    };
    board.supply_mv = Some(5_020.0);
    let ended = |board: &Board| board.sequence.state() == ExperimentState::Ended;
    assert!(board.run_until(3 * SECOND_US, ended));
    assert!(
        board.now_us - switched_us <= 2 * SECOND_US + PASS_US,
        "{}",
        board.now_us
    );
    assert_eq!(board.ordered(is_speed_zero), 1);
    assert_eq!(board.esc.state, MotorState::Armed);
    board.run_to_the_end();
    assert_eq!(board.sequence.state(), ExperimentState::Ended);
    assert_eq!(board.esc.state, MotorState::Idle);
    assert_eq!(board.ordered(is_disarm), 1);
    assert_eq!(board.ordered(is_marker_removal), 1);
    let mut ended_lines = Vec::new();
    for line in &board.lines {
        if line.contains("kind=ended") {
            ended_lines.push(line.clone());
        }
    }
    assert_eq!(ended_lines.len(), 1);
    assert!(
        ended_lines[0].ends_with(
            "text=ended by the supply: it moved from 9000 mV to 5020 mV at rest, the 5 V setting"
        ),
        "{}",
        ended_lines[0]
    );
    let mut kept = None;
    for order in &board.orders {
        if let Order::PointsRow(row) = order {
            if row.window.recording == Some(dwell) {
                kept = Some(*row);
            }
        }
    }
    match kept {
        Some(row) => assert!(row.flags.contains(Flag::Aborted), "{:?}", row.flags),
        None => panic!("the dwell's row was not kept"),
    }
    let mut saved = false;
    for order in &board.orders {
        if let Order::Save(save) = order {
            if save.window.recording == Some(dwell) {
                saved = true;
            }
        }
    }
    assert!(saved);
    assert!(board.sequence.stops().is_empty());
}

/// **The switches turned down in a dry run's turn, while it comes down, end it with speed 0 at
/// once**: the end the supply makes is no stop the run plans, so the simulated motor is not
/// brought down to the start first. Up from 3,000 to 9,000 RPM, the turn's slow-down takes 6 s at
/// the default 1,000 RPM/s; the supply moved early in it ends the run within two seconds, the set
/// point still well above the start, with the one speed 0 of the run in the pass that ends it;
/// the ESC disarmed once the motor has read 0 for 3 s, no stop.
#[test]
fn a_dry_run_ended_by_the_supply_in_a_turns_slow_down_gives_speed_0_at_once() {
    let mut setup = short_dry_run();
    setup.points.top_rpm = 9000.0;
    setup.points.step_up_rpm = 6000.0;
    let mut board = Board::new(setup, false);
    // In the turn's slow-down: the phase `turn` with the set point still above the start.
    let coming_down =
        |board: &Board| board.phase() == Some(Phase::Turn) && board.plant.set_point_rpm() > 8000.0;
    assert!(board.run_until(10 * 60 * SECOND_US, coming_down));
    assert_eq!(board.ordered(is_speed_zero), 0);
    let switched_us = board.now_us;
    board.supply_mv = Some(5_020.0);
    let ended = |board: &Board| board.sequence.state() == ExperimentState::Ended;
    assert!(board.run_until(3 * SECOND_US, ended));
    assert!(
        board.now_us - switched_us <= 2 * SECOND_US + PASS_US,
        "{}",
        board.now_us
    );
    // Speed 0 in the pass the run ended, the simulated motor cut from well above the start.
    assert_eq!(board.ordered(is_speed_zero), 1);
    assert!(
        board.plant.speed_rpm() > 5000.0,
        "{}",
        board.plant.speed_rpm()
    );
    board.run_to_the_end();
    assert_eq!(board.ordered(is_speed_zero), 1);
    assert_eq!(board.ordered(is_disarm), 1);
    assert!(board.sequence.stops().is_empty());
}

/// Whether an order is speed 0.
fn is_speed_zero(order: &Order) -> bool {
    match order {
        Order::Speed(target_rpm) => *target_rpm == 0.0,
        _ => false,
    }
}

/// **The switches turned up in a dry run's dwell are a `supply_high` stop first**: the supply
/// passes the arming's `supply_max_mv`, 9,500 mV armed at 9 V, at once, whatever the throttle --
/// the stop's line, the run waiting with its banner asking for the inspection, the dwell kept --
/// and the guard ends the waiting run when the new voltage has held a second: disarmed at once, no
/// speed 0, the stop kept, still asking for its inspection.
#[test]
fn a_switch_turned_up_in_a_dry_run_is_a_supply_high_stop_then_the_end() {
    let mut board = Board::new(short_dry_run(), false);
    // A dwell whose window is ordered: its recording numbered.
    let in_a_dwell =
        |board: &Board| board.phase() == Some(Phase::Dwell) && board.sequence.recording().is_some();
    assert!(board.run_until(10 * 60 * SECOND_US, in_a_dwell));
    // Armed at 9 V: 5 % above it is under the 500 mV least, so the stop is at 9,500 mV.
    assert_eq!(board.esc.supply_max_mv, Some(9_500.0));
    let switched_us = board.now_us;
    board.supply_mv = Some(15_040.0);
    board.pass();
    assert_eq!(board.sequence.state(), ExperimentState::Waiting);
    assert_eq!(board.esc.state, MotorState::Stopped);
    let stopped = board
        .lines
        .iter()
        .any(|line| line.contains("reason=supply_high value=15040"));
    assert!(stopped, "no supply_high stop");
    let ended = |board: &Board| board.sequence.state() == ExperimentState::Ended;
    assert!(board.run_until(3 * SECOND_US, ended));
    let after_us = board.now_us - switched_us;
    assert!(
        (SECOND_US..=2 * SECOND_US + PASS_US).contains(&after_us),
        "{after_us}"
    );
    // The dwell kept runs to its end before the last writes.
    let written = |board: &Board| board.ordered(is_marker_removal) == 1;
    assert!(board.run_until(30 * SECOND_US, written));
    assert_eq!(board.esc.state, MotorState::Idle);
    assert_eq!(board.ordered(is_speed_zero), 0);
    assert_eq!(board.ordered(is_disarm), 1);
    let mut words = Vec::new();
    for line in &board.lines {
        if line.contains("kind=stopped") || line.contains("kind=ended") {
            words.push(line.clone());
        }
    }
    assert_eq!(words.len(), 2, "{words:?}");
    assert!(
        words[0].contains("text=Stopped: the supply rose to 15,040 mV"),
        "{}",
        words[0]
    );
    assert!(
        words[1].ends_with(
            "text=ended by the supply: it moved from 9000 mV to 15040 mV at rest, the 15 V \
             setting"
        ),
        "{}",
        words[1]
    );
    let stops = board.sequence.stops();
    assert_eq!(stops.len(), 1);
    match &stops[0].why {
        WaitReason::Stopped(stop) => assert_eq!(stop.reason, StopReason::SupplyHigh),
        other => panic!("{other:?}"),
    }
    assert!(experiment::sequence::inspection_needed(stops));
}

/// **A dry run at 10.5 V, near no setting, arms and runs to its end**: a charger that gives no
/// listed voltage is no refusal -- the arming takes any voltage from 4 to 21 V -- and its limits
/// come from the voltage itself, the upper stop at 11,100 mV; the guard, judging the whole run at
/// rest, keeps quiet at the experiment's own voltage.
#[test]
fn a_dry_run_near_no_setting_arms_and_runs_to_its_end() {
    let mut board = Board::at(short_dry_run(), false, 10_500.0);
    board.run_to_the_end();
    assert_eq!(board.sequence.state(), ExperimentState::Done);
    assert!(!board.zero_only_asked.is_empty());
    assert_eq!(board.esc.supply_max_mv, Some(11_100.0));
    assert!(board.sequence.stops().is_empty());
    assert_eq!(board.ordered(is_disarm), 1);
    for line in &board.lines {
        assert!(!line.starts_with("stop "), "{line}");
        assert!(!line.contains("kind=ended"), "{line}");
    }
}
