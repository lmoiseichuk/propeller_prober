//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The step machine's rules, one at a time** (src/sequence.rs; protocol.md, "Steps", "A stop",
//! "After a stop or a reset"). Each test drives the machine by hand, pass by pass, with exactly
//! what the board saw: whether the card is idle, the buffers home, the page drawn, what the motor
//! answered. Where tests/whole_run.rs runs whole experiments against the simulated motor, these
//! pin each rule down to the pass and the microsecond: a recording waits for an idle card and its
//! buffers, its page is drawn first and shows the window that opens, a page never drawn holds it
//! back half a second and no more, a zero waits 3 s still, a ramp ends on the set point, a settle
//! waits for the last save, an unsettled point is sent its target again, the watch takes each
//! sample by its own time, a stop waits, a refused speed stops the frames, a leg's end comes down
//! to the run's start before its zero throttle and no stop that is not planned does, a card's end
//! coming down is judged and stopped as a running step, a coast ends
//! without speed readings too, Retry, End and `trip` answer as protocol.md says, and the supply
//! held at rest more than 10 % from the experiment's voltage ends the run, in the silence, at the
//! arming, while it waits and in the silence after, near a setting or not, never for its sag while
//! the motor is driven.
//!
//! **The driver's motor reaches a target at once**, set point and speed alike, unless a test
//! holds it; it arms in the pass after the order, or fails as the test says; a window's
//! recordings come back 10 ms after its end, and a save brings the buffers home at once. Its
//! passes come every 10 ms unless a test asks for another period.

// **The crate's own style, as src/lib.rs explains it**: an `Option`'s two outcomes spelled out in
// a `match`, and a `match` that answers `true` or `false` naming both, rather than folded into
// `map`, `?` or `matches!`. A test file is a crate of its own, so it allows the same lints again.
#![allow(
    clippy::manual_map,
    clippy::match_like_matches_macro,
    clippy::question_mark
)]

mod fixtures;

use experiment::sequence::{
    inspection_needed, Begin, Sequence, AFTER_COAST_US, AFTER_DISARM_US, PASS_SLACK_US,
    SCREEN_WAIT_US, SPEED_CAP_SHARE, STILL_US, WINDOW_DELAY_US, ZERO_US,
};
use experiment::supply::{self, Second, HOLD_US, REST_US};
use experiment::{
    ConfigState, Direction, EventKind, ExperimentState, Flag, Leg, Listened, MotorSeen, MotorState,
    Observed, Order, Page, Phase, PointsRow, Position, Progress, RecordingsBack, Refusal,
    RoomNoiseRecord, RunParameters, Setup, SoundLevel, SpeedSample, Stop, StopReason, StopRecord,
    Telemetry, WaitReason, WatchRule, Window, WindowKind,
};

/// One second, in µs.
const SECOND_US: i64 = 1_000_000;

/// The driver's pass: 10 ms, a fifth of a telemetry period.
const PASS_US: i64 = 10_000;

/// The example's id.
const ID: &str = "2026-12-06_1510_p08a";

/// **The supply at 9 V**, as the INA226 reads it: the records' bus register, 7,200 steps of
/// 1.25 mV. Every driver's run begins with it as its voltage.
const AT_9_V: f32 = 9_000.0;

/// **The records' current**: their 400 shunt steps of 2.5 µV over the default 10 mΩ shunt.
const RECORDS_CURRENT_MA: f32 = 400.0 * 2.5 / 10.0;

/// **The cell at rest with the 3 g propeller on**: 80,000 + 1,000 × (45 + 3) counts (the
/// fixtures' calibration).
const CELL_AT_REST: i32 = 128_000;

/// **The driver**: the sequence, the moment, and the board as the next pass will see it.
struct Driver {
    sequence: Sequence,
    now_us: i64,
    /// How far each pass moves the clock: [`PASS_US`] unless a test says otherwise.
    pass_us: i64,
    card_idle: bool,
    buffers_home: bool,
    /// Whether the display draws the pages it is asked for.
    draws: bool,
    screen_drawn: bool,
    card_failed: bool,
    motor: MotorSeen,
    /// The speed each record reports while frames go to the ESC.
    speed_rpm: f32,
    /// Whether the motor follows each target at once.
    follow: bool,
    /// Whether the ESC answers: without its replies, the records carry no speed.
    esc_replies: bool,
    /// How the next arming ends: armed, or this error.
    arm_fails: Option<&'static str>,
    arm_ordered: bool,
    recording: Option<(Window, Vec<Position>, bool)>,
    silent: Vec<Position>,
    lines: u32,
    orders: Vec<(i64, Order)>,
    /// **The supply's second-long mean**, in mV: [`AT_9_V`], the records' 9 V, unless a test
    /// moves it -- and with it the guard on the experiment's voltage, which the 9 V every driver's
    /// run begins with keeps quiet.
    supply_mv: Option<f32>,
    /// **The arming's voltage at rest, when the driver judges motor.rs's two supply limits**:
    /// `None` in most tests, whose motor stops only where the test stops it; set, every pass
    /// judges the supply as motor.rs does, from the voltage the arming kept -- `supply_high` above
    /// [`supply::high_limit_mv`] while armed, `supply_low` under [`supply::floor_mv`] at the
    /// records' current while driven.
    limits_from_mv: Option<f32>,
}

impl Driver {
    /// The example, calibrated, from 0.
    fn new() -> Driver {
        Driver::with(fixtures::the_100_mm_example(), None)
    }

    /// **A driver for `setup`**, resumed from `resume` for Retry by id.
    fn with(setup: Setup, resume: Option<Progress>) -> Driver {
        Driver::begun(Begin {
            id: ID.to_string(),
            supply_voltage_mv: Some(AT_9_V),
            setup,
            parameters: fixtures::calibrated(),
            vibration: true,
            now_us: 0,
            resume,
            stops: Vec::new(),
            weighed_mass_g: None,
            room_noise: RoomNoiseRecord::default(),
        })
    }

    /// **A driver for what `begin` brings**, as Start or Retry by id hands it over.
    fn begun(begin: Begin) -> Driver {
        Driver {
            sequence: Sequence::new(begin),
            now_us: 0,
            pass_us: PASS_US,
            card_idle: true,
            buffers_home: true,
            draws: true,
            screen_drawn: true,
            card_failed: false,
            motor: MotorSeen::default(),
            speed_rpm: 0.0,
            follow: true,
            esc_replies: true,
            arm_fails: None,
            arm_ordered: false,
            recording: None,
            silent: Vec::new(),
            lines: 0,
            orders: Vec::new(),
            supply_mv: Some(AT_9_V),
            limits_from_mv: None,
        }
    }

    /// **One pass**, 10 ms on: its orders, carried out and kept.
    fn pass(&mut self) -> Vec<Order> {
        self.pass_with(|_| {})
    }

    /// **One pass whose observation `change` alters first**: a sample a test times exactly.
    /// `impl FnOnce(&mut Observed)` takes any closure that may be called once with the
    /// observation lent mutably.
    fn pass_with(&mut self, change: impl FnOnce(&mut Observed)) -> Vec<Order> {
        self.now_us += self.pass_us;
        self.judge_limits();
        let mut observed = self.observe();
        change(&mut observed);
        // An arming's or a speed's answer is told in one pass only.
        self.motor.arm_failed = None;
        self.motor.speed_failed = None;
        let orders = self.sequence.pass(&observed);
        for order in &orders {
            self.carry_out(order);
        }
        orders
    }

    /// **Passes until an order `wanted` picks is given**, for at most `limit_us`: that order and
    /// its moment.
    fn until(&mut self, limit_us: i64, wanted: fn(&Order) -> bool) -> (i64, Order) {
        let until_us = self.now_us + limit_us;
        while self.now_us < until_us {
            for order in self.pass() {
                if wanted(&order) {
                    return (self.now_us, order);
                }
            }
        }
        panic!("no such order by {until_us}");
    }

    /// Passes until the phase is `phase`.
    fn until_phase(&mut self, limit_us: i64, phase: Option<Phase>) {
        let until_us = self.now_us + limit_us;
        while self.now_us < until_us {
            self.pass();
            if self.sequence.phase() == phase {
                return;
            }
        }
        panic!("no phase {phase:?} by {until_us}");
    }

    /// Passes for `duration_us`.
    fn run_for(&mut self, duration_us: i64) {
        let until_us = self.now_us + duration_us;
        while self.now_us < until_us {
            self.pass();
        }
    }

    /// **Through the silence**, to the arming's order.
    fn through_silence(&mut self) -> Order {
        let (_, arm) = self.until(20 * SECOND_US, is_arm);
        arm
    }

    /// **Into the dwell of the up leg's point `index`**, its window started.
    fn run_into_dwell(&mut self, index: u32) -> Window {
        let until_us = self.now_us + 10 * 60 * SECOND_US;
        while self.now_us < until_us {
            self.pass();
            if let Some(window) = self.dwell_started(index) {
                return window;
            }
        }
        panic!("no dwell {index}");
    }

    /// The dwell of up point `index`, when its window has started.
    fn dwell_started(&self, index: u32) -> Option<Window> {
        if self.sequence.phase() != Some(Phase::Dwell) {
            return None;
        }
        // `rev` walks the orders from the last: the latest window is the one that counts.
        for (_, order) in self.orders.iter().rev() {
            if let Order::OpenWindow { window, .. } = order {
                return match window.kind {
                    WindowKind::Dwell(point)
                        if point.leg == Leg::Up
                            && point.index == index
                            && self.now_us >= window.start_us =>
                    {
                        Some(*window)
                    }
                    _ => None,
                };
            }
        }
        None
    }

    /// **What the board saw**: a record every 50 ms with the cell, the INA226 and the speed;
    /// a window's recordings 10 ms after its end.
    fn observe(&mut self) -> Observed {
        let now_us = self.now_us;
        let frames = match self.motor.state {
            MotorState::Idle => false,
            MotorState::Arming | MotorState::Armed | MotorState::Run | MotorState::Stopped => true,
        };
        // The arming ordered in the last pass is answered now.
        if self.arm_ordered {
            self.arm_ordered = false;
            match self.arm_fails.take() {
                Some(code) => {
                    self.motor.state = MotorState::Idle;
                    self.motor.arm_failed = Some(Refusal {
                        code,
                        text: "no reply".to_string(),
                    });
                }
                None => self.motor.state = MotorState::Armed,
            }
        }
        let line = now_us % 50_000 == 0;
        let record = match line {
            true => {
                self.lines += 1;
                Some(Telemetry {
                    sequence: self.lines,
                    time_us: now_us,
                    state: self.motor.state,
                    cell_time_us: Some(now_us - 20_000),
                    cell_raw: Some(CELL_AT_REST),
                    ina226_time_us: Some(now_us - 10_000),
                    ina226_bus_raw: Some(7200),
                    ina226_shunt_raw: Some(400),
                    ..Telemetry::default()
                })
            }
            false => None,
        };
        let speed = match line && frames && self.esc_replies {
            true => Some(SpeedSample {
                time_us: now_us,
                rpm: self.speed_rpm,
                weight: 50,
            }),
            false => None,
        };
        let recordings = match &self.recording {
            Some((window, _, _)) if now_us >= window.end_us + 10_000 => {
                match self.recording.take() {
                    Some((_, microphones, vibration)) => Some(self.back(microphones, vibration)),
                    None => None,
                }
            }
            _ => None,
        };
        Observed {
            now_us,
            record,
            speed,
            motor: self.motor.clone(),
            recordings,
            buffers_home: self.buffers_home,
            card_idle: self.card_idle,
            card_failed: self.card_failed,
            screen_drawn: self.screen_drawn,
            sound_blocks: Vec::new(),
            vibration_blocks: Vec::new(),
            room: None,
            aht20: None,
            supply: steady(self.supply_mv),
        }
    }

    /// A window's recordings: 65 dB at each position, none from a silent one.
    fn back(&self, microphones: Vec<Position>, vibration: bool) -> RecordingsBack {
        let mut sound = Vec::new();
        for position in microphones {
            let level_db = match self.silent.contains(&position) {
                true => None,
                false => Some(65.0),
            };
            sound.push(SoundLevel {
                position,
                level_db,
                dropped_frames: 0,
            });
        }
        RecordingsBack {
            sound,
            vibration: match vibration {
                true => Some(experiment::VibrationSummary {
                    x_mg: 1.0,
                    y_mg: 1.0,
                    z_mg: 1.0,
                    rate_hz: 1880.0,
                    lost: 0,
                }),
                false => None,
            },
        }
    }

    /// **An order carried out**, the motor reaching its target at once when it follows.
    fn carry_out(&mut self, order: &Order) {
        match order {
            Order::Arm { .. } => {
                self.motor.state = MotorState::Arming;
                self.arm_ordered = true;
            }
            Order::Speed(target_rpm) => {
                self.motor.target_rpm = *target_rpm;
                if self.follow {
                    self.motor.set_point_rpm = *target_rpm;
                    self.speed_rpm = *target_rpm;
                }
                self.motor.state = match *target_rpm > 0.0 {
                    true => MotorState::Run,
                    false => MotorState::Armed,
                };
            }
            Order::Stop { reason, value } => self.motor_stop(*reason, value),
            Order::Disarm => self.motor.state = MotorState::Idle,
            Order::Show(_) => self.screen_drawn = self.draws,
            Order::OpenWindow {
                window,
                microphones,
                vibration,
            } => {
                if window.kind.records() {
                    self.recording = Some((*window, microphones.clone(), *vibration));
                    self.buffers_home = false;
                }
            }
            Order::Save(_) => self.buffers_home = true,
            _ => {}
        }
        self.orders.push((self.now_us, order.clone()));
    }

    /// **motor.rs's two supply limits**, when a test has the driver judge them
    /// ([`Driver::limits_from_mv`]): in this pass, before the board's observation, so that the
    /// stop is seen in the pass that read the voltage, as motor.rs's are.
    fn judge_limits(&mut self) {
        let rest_mv = match self.limits_from_mv {
            Some(rest_mv) => rest_mv,
            None => return,
        };
        let supply_mv = match self.supply_mv {
            Some(supply_mv) => supply_mv,
            None => return,
        };
        // Judged only while arming, armed or running, as motor.rs's limits are.
        let driven = match self.motor.state {
            MotorState::Run => true,
            MotorState::Arming | MotorState::Armed => false,
            MotorState::Idle | MotorState::Stopped => return,
        };
        if supply_mv > supply::high_limit_mv(rest_mv) as f32 {
            self.motor_stop(StopReason::SupplyHigh, &format!("{supply_mv:.0}"));
            return;
        }
        if driven && supply_mv < supply::floor_mv(rest_mv, RECORDS_CURRENT_MA) {
            self.motor_stop(StopReason::SupplyLow, &format!("{supply_mv:.0}"));
        }
    }

    /// **A stop, as motor.rs makes one**: counted, the last stop kept, the motor still at once; an
    /// idle motor stays idle, as motor.rs leaves it.
    fn motor_stop(&mut self, reason: StopReason, value: &str) {
        self.motor.state = match self.motor.state {
            MotorState::Idle => MotorState::Idle,
            MotorState::Arming | MotorState::Armed | MotorState::Run | MotorState::Stopped => {
                MotorState::Stopped
            }
        };
        self.motor.stops += 1;
        self.motor.last_stop = Some(Stop {
            time_us: self.now_us,
            reason,
            value: value.to_string(),
        });
        self.motor.target_rpm = 0.0;
        self.motor.set_point_rpm = 0.0;
        self.speed_rpm = 0.0;
    }

    /// Every order so far, without its moment.
    fn all_orders(&self) -> Vec<Order> {
        let mut orders = Vec::new();
        for (_, order) in &self.orders {
            orders.push(order.clone());
        }
        orders
    }

    /// Every points.csv row so far.
    fn rows(&self) -> Vec<PointsRow> {
        let mut rows = Vec::new();
        for (_, order) in &self.orders {
            if let Order::PointsRow(row) = order {
                rows.push(*row);
            }
        }
        rows
    }
}

/// **The driver's supply as the board has it**: steady at `millivolts` through the second, its mean
/// and its lowest the same -- the driver's supply steps at once -- or none read.
fn steady(millivolts: Option<f32>) -> Option<Second> {
    match millivolts {
        Some(millivolts) => Some(Second::steady(millivolts)),
        None => None,
    }
}

/// Whether an order is the arming's.
fn is_arm(order: &Order) -> bool {
    match order {
        Order::Arm { .. } => true,
        _ => false,
    }
}

/// Whether an order opens a window.
fn is_open_window(order: &Order) -> bool {
    match order {
        Order::OpenWindow { .. } => true,
        _ => false,
    }
}

/// Whether an order shows a recording's page.
fn is_recording_page(order: &Order) -> bool {
    match order {
        Order::Show(Page::Recording { .. }) => true,
        _ => false,
    }
}

/// The window an `OpenWindow` or a recording's page carries.
fn window_of(order: &Order) -> Window {
    match order {
        Order::OpenWindow { window, .. } | Order::Show(Page::Recording { window, .. }) => *window,
        _ => panic!("no window in {order:?}"),
    }
}

/// Whether `orders` hold an event of `kind`.
fn has_event(orders: &[Order], kind: EventKind) -> bool {
    for order in orders {
        if let Order::Event { kind: seen, .. } = order {
            if *seen == kind {
                return true;
            }
        }
    }
    false
}

/// **The first pass says what starts**, and the motor's earlier stops do not count.
#[test]
fn the_first_pass_says_what_starts_and_counts_only_later_stops() {
    let mut driver = Driver::new();
    // Five stops since boot, all before the experiment.
    driver.motor.stops = 5;
    driver.motor.last_stop = Some(Stop {
        time_us: 0,
        reason: StopReason::Client,
        value: "usb".to_string(),
    });
    driver.card_idle = false;
    let orders = driver.pass();
    assert_eq!(
        orders,
        [Order::Event {
            kind: EventKind::Start,
            text: "propeller p08a: 1 sweep of 12 points up and 11 down, dwell 10 s".to_string(),
        }]
    );
    driver.run_for(SECOND_US);
    assert_eq!(driver.sequence.state(), ExperimentState::Running);
    assert_eq!(driver.sequence.phase(), Some(Phase::Silence));
    assert!(driver.sequence.stops().is_empty());
    assert_eq!(driver.sequence.id(), ID);
    assert_eq!(driver.sequence.setup().name, fixtures::NAME);
}

/// **The silence opens on an idle card, its page drawn first** (protocol.md, "Audio": no card
/// write and no screen update inside a recording): no page while the card is busy; the page
/// shows the window that opens, starting [`SCREEN_WAIT_US`] + [`PASS_SLACK_US`] +
/// [`WINDOW_DELAY_US`] after it was asked; quiet from the ask; the window ordered once the page is
/// drawn; the recording numbered 1 from its start.
#[test]
fn the_silence_opens_on_an_idle_card_with_its_page_drawn() {
    let mut driver = Driver::new();
    driver.card_idle = false;
    driver.run_for(SECOND_US);
    assert!(!driver.sequence.quiet());
    driver.card_idle = true;
    driver.draws = false;
    let orders = driver.pass();
    let asked_us = driver.now_us;
    assert_eq!(orders.len(), 1);
    let page = window_of(&orders[0]);
    assert_eq!(
        orders[0],
        Order::Show(Page::Recording {
            window: page,
            points: 0,
            last: None,
        })
    );
    assert_eq!(page.kind, WindowKind::Silence);
    assert_eq!(
        page.start_us,
        asked_us + SCREEN_WAIT_US + PASS_SLACK_US + WINDOW_DELAY_US
    );
    assert_eq!(page.duration_us(), 10 * SECOND_US);
    assert_eq!(page.recording, Some(1));
    assert!(driver.sequence.quiet());
    // Not drawn: nothing yet.
    assert!(driver.pass().is_empty());
    driver.screen_drawn = true;
    let orders = driver.pass();
    assert_eq!(
        orders[0],
        Order::OpenWindow {
            window: page,
            microphones: Position::ALL.to_vec(),
            vibration: true,
        }
    );
    assert!(has_event(&orders, EventKind::Silence));
    assert_eq!(driver.sequence.recording(), None);
    while driver.now_us < page.start_us {
        driver.pass();
    }
    assert_eq!(driver.sequence.recording(), Some(1));
    assert!(driver.sequence.quiet());
    assert_eq!(driver.sequence.phase(), Some(Phase::Silence));
}

/// **A page never drawn holds its window back [`SCREEN_WAIT_US`], no more**: the window is
/// ordered at the first pass the wait allows, as the page showed it.
#[test]
fn a_page_never_drawn_holds_its_window_back_half_a_second() {
    let mut driver = Driver::new();
    driver.draws = false;
    let (asked_us, page) = driver.until(SECOND_US, is_recording_page);
    let (opened_us, open) = driver.until(SECOND_US, is_open_window);
    assert_eq!(opened_us, asked_us + SCREEN_WAIT_US);
    assert_eq!(window_of(&open), window_of(&page));
    assert_eq!(
        window_of(&open).start_us,
        opened_us + PASS_SLACK_US + WINDOW_DELAY_US
    );
}

/// **Passes off the half second's grid**, as the board's are, about a millisecond apart and never
/// exactly on the wait's end: a display that never draws still holds the window back half a
/// second and no more -- not for ever, its page asked again every half second -- and the window
/// is the one the page showed.
#[test]
fn a_page_never_drawn_opens_at_the_first_pass_after_the_wait() {
    for pass_us in [1_003, 3_000, 7_001] {
        let mut driver = Driver::new();
        driver.pass_us = pass_us;
        driver.draws = false;
        driver.screen_drawn = false;
        let (asked_us, page) = driver.until(SECOND_US, is_recording_page);
        let (opened_us, open) = driver.until(SECOND_US, is_open_window);
        assert!(opened_us >= asked_us + SCREEN_WAIT_US, "{pass_us}");
        assert!(opened_us < asked_us + SCREEN_WAIT_US + pass_us, "{pass_us}");
        assert_eq!(window_of(&open), window_of(&page), "{pass_us}");
        assert!(window_of(&open).start_us >= opened_us + WINDOW_DELAY_US);
        // One page, one window.
        let mut pages = 0;
        for (_, order) in &driver.orders {
            if is_recording_page(order) {
                pages += 1;
            }
        }
        assert_eq!(pages, 1, "{pass_us}");
    }
}

/// **A recording waits for its buffers even on an idle card**: the last save's buffers not yet
/// home, no page is asked; asked, then out again, no window is ordered (no dwell before the last
/// save is home).
#[test]
fn a_recording_waits_for_its_buffers_even_on_an_idle_card() {
    let mut driver = Driver::new();
    driver.buffers_home = false;
    driver.pass();
    driver.run_for(SECOND_US);
    for (_, order) in &driver.orders {
        assert!(!is_recording_page(order), "a page with the buffers out");
    }
    driver.buffers_home = true;
    driver.until(SECOND_US, is_recording_page);
    driver.buffers_home = false;
    driver.run_for(SECOND_US);
    for (_, order) in &driver.orders {
        assert!(!is_open_window(order), "a window with the buffers out");
    }
}

/// **A window whose page came too late is planned again**: the card busy past the page's start,
/// the window is planned anew and its page asked again, so that the screen shows the window that
/// opens.
#[test]
fn a_window_whose_page_came_too_late_is_planned_again() {
    let mut driver = Driver::new();
    let (asked_us, first) = driver.until(SECOND_US, is_recording_page);
    let first = window_of(&first);
    driver.card_idle = false;
    while driver.now_us < first.start_us {
        driver.pass();
    }
    driver.card_idle = true;
    let orders = driver.pass();
    let again_us = driver.now_us;
    assert!(again_us > asked_us);
    assert_eq!(orders.len(), 1);
    let second = window_of(&orders[0]);
    assert_eq!(
        second.start_us,
        again_us + SCREEN_WAIT_US + PASS_SLACK_US + WINDOW_DELAY_US
    );
    assert_eq!(second.recording, Some(1));
    let (_, open) = driver.until(SECOND_US, is_open_window);
    assert_eq!(window_of(&open), second);
}

/// **The silence weighs the propeller and leaves a silent microphone out**: the cell's 128,000
/// counts less the empty cell's 80,000, over 1,000 a gram, less the 45 g moving mass: 3 g;
/// `warning microphone_silent` for the top, its file of zeros not kept, the microphone not
/// recorded for the rest of the run.
#[test]
fn the_silence_weighs_the_propeller_and_leaves_a_silent_microphone_out() {
    let mut driver = Driver::new();
    driver.silent = vec![Position::Top];
    // Every position the parameters list is recorded through the silence; config.json's
    // `microphones` then lists the two left.
    assert_eq!(driver.sequence.microphones(), Position::ALL);
    driver.through_silence();
    assert_eq!(
        driver.sequence.microphones(),
        [Position::Plane, Position::Bottom]
    );
    match driver.sequence.weighed_mass_g() {
        Some(mass_g) => assert!((mass_g - 3.0).abs() < 1e-9, "{mass_g}"),
        None => panic!("not weighed"),
    }
    let mut warning = None;
    let mut save = None;
    for (_, order) in &driver.orders {
        match order {
            Order::Warning { code, text } => warning = Some((*code, text.clone())),
            Order::Save(kept) => save = Some(kept.clone()),
            _ => {}
        }
    }
    match warning {
        Some((code, text)) => {
            assert_eq!(code, "microphone_silent");
            assert!(text.contains("top"), "{text}");
        }
        None => panic!("no warning"),
    }
    let save = save.expect("the silence's save");
    let mut files = Vec::new();
    for file in &save.files {
        files.push(file.row.file.clone());
    }
    assert_eq!(
        files,
        [
            "audio/silence_plane.wav",
            "audio/silence_bottom.wav",
            "vibration/silence.wav",
        ]
    );
    let rows = driver.rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].window.kind, WindowKind::Silence);
    assert_eq!(rows[0].means.sound_top_dba, None);
    assert_eq!(rows[0].means.sound_plane_dba, Some(65.0));
    // Not asked for again.
    driver.until(10 * SECOND_US, is_open_window);
    let (_, dwell) = driver.until(30 * SECOND_US, is_open_window);
    match dwell {
        Order::OpenWindow { microphones, .. } => {
            assert_eq!(microphones, [Position::Plane, Position::Bottom])
        }
        _ => unreachable!(),
    }
}

/// **The arming sets the speed cap to the top × 1.03** (protocol.md, "Steps", step 1): 14,420
/// RPM for the example; a dry run arms at zero throttle only.
#[test]
fn the_arming_sets_the_speed_cap_and_a_dry_run_arms_at_zero_only() {
    let mut driver = Driver::new();
    let arm = driver.through_silence();
    assert_eq!(
        arm,
        Order::Arm {
            speed_cap_rpm: 14_000.0 * SPEED_CAP_SHARE,
            zero_only: false,
            direction: Direction::Normal,
        }
    );
    assert!((14_000.0 * SPEED_CAP_SHARE - 14_420.0).abs() < 0.01);
    assert!(has_event(&driver.all_orders(), EventKind::Sweep));
    assert_eq!(driver.sequence.phase(), Some(Phase::Arm));
    assert_eq!(driver.sequence.progress().sweep, 1);

    let mut setup = fixtures::the_100_mm_example();
    setup.dry_run = true;
    let mut dry = Driver::with(setup, None);
    match dry.through_silence() {
        Order::Arm { zero_only, .. } => assert!(zero_only),
        _ => unreachable!(),
    }
}

/// **The zero before waits 3 s still, then an idle card** (protocol.md, "Steps", step 2): a speed
/// read above 0 starts the 3 s again; quiet a pass before its window is ordered; the window 5 s,
/// recording nothing.
#[test]
fn the_zero_before_waits_three_seconds_still() {
    let mut driver = Driver::new();
    driver.through_silence();
    driver.until_phase(SECOND_US, Some(Phase::Zero));
    let still_us = driver.now_us;
    driver.run_for(SECOND_US);
    // A turn of the shaft: the 3 s start again from the last speed read above 0, which comes
    // with the last record of the 50 ms it lasted.
    driver.speed_rpm = 400.0;
    driver.run_for(50_000);
    let moved_us = driver.now_us / 50_000 * 50_000;
    driver.speed_rpm = 0.0;
    driver.card_idle = false;
    let mut quiet_us = None;
    while quiet_us.is_none() {
        driver.pass();
        if driver.sequence.quiet() {
            quiet_us = Some(driver.now_us);
        }
    }
    let quiet_us = quiet_us.expect("quiet");
    assert!(quiet_us - moved_us >= STILL_US);
    assert!(quiet_us - moved_us < STILL_US + PASS_US);
    assert!(quiet_us - still_us > STILL_US + SECOND_US);
    driver.run_for(SECOND_US);
    driver.card_idle = true;
    let (opened_us, open) = driver.until(SECOND_US, is_open_window);
    assert!(opened_us > quiet_us);
    assert_eq!(
        open,
        Order::OpenWindow {
            window: Window {
                kind: WindowKind::ZeroBefore {
                    sweep: 1,
                    attempt: 1,
                },
                start_us: opened_us + WINDOW_DELAY_US,
                end_us: opened_us + WINDOW_DELAY_US + ZERO_US,
                recording: None,
            },
            microphones: Vec::new(),
            vibration: false,
        }
    );
}

/// **A ramp ends when the set point reaches the target**: the target and `event kind=point`
/// first; the settle only once the motor's set point is there.
#[test]
fn a_ramp_ends_when_the_set_point_reaches_the_target() {
    let mut driver = Driver::new();
    driver.follow = false;
    let (_, speed) = driver.until(30 * SECOND_US, |order| match order {
        Order::Speed(_) => true,
        _ => false,
    });
    assert_eq!(speed, Order::Speed(3000.0));
    let mut point_words = None;
    for (_, order) in &driver.orders {
        if let Order::Event {
            kind: EventKind::Point,
            text,
        } = order
        {
            point_words = Some(text.clone());
        }
    }
    assert_eq!(
        point_words,
        Some("sweep 1 of 1, up leg, point 1 of 12: 3000 RPM".to_string())
    );
    driver.motor.set_point_rpm = 2000.0;
    driver.run_for(SECOND_US);
    assert_eq!(driver.sequence.phase(), Some(Phase::Ramp));
    let status = driver.sequence.status(driver.now_us);
    assert_eq!(status.target_rpm, Some(3000.0));
    assert_eq!(status.point, Some(1));
    assert_eq!(status.points, Some(12));
    assert_eq!(status.leg, Some(Leg::Up));
    driver.motor.set_point_rpm = 3000.0;
    driver.pass();
    assert_eq!(driver.sequence.phase(), Some(Phase::Settle));
}

/// **A settled point waits for the last save in `phase=save`**, so that a slow card lengthens a
/// settle and costs no sample (protocol.md, "Steps", step 3): its page asked only once the
/// buffers are home, its window ordered once drawn.
#[test]
fn a_settled_point_waits_for_the_last_save_in_phase_save() {
    let mut driver = Driver::new();
    driver.run_into_dwell(1);
    // The first dwell's buffers stay out: its save not yet written.
    let mut saved = false;
    while !saved {
        for order in driver.pass() {
            if let Order::Save(_) = order {
                saved = true;
            }
        }
    }
    driver.buffers_home = false;
    driver.until_phase(10 * SECOND_US, Some(Phase::Save));
    driver.run_for(5 * SECOND_US);
    assert_eq!(driver.sequence.phase(), Some(Phase::Save));
    assert!(!driver.sequence.quiet());
    driver.buffers_home = true;
    let (_, page) = driver.until(SECOND_US, is_recording_page);
    assert_eq!(driver.sequence.phase(), Some(Phase::Settle));
    let (_, open) = driver.until(SECOND_US, is_open_window);
    assert_eq!(window_of(&open), window_of(&page));
    assert_eq!(driver.sequence.phase(), Some(Phase::Dwell));
}

/// **An unsettled point is sent its target again and dwelled, flagged** (protocol.md, "Steps",
/// step 3): 15 s after the ramp's end with the speed 2 % off, the target again; then the dwell,
/// its row `unsettled`.
#[test]
fn an_unsettled_point_is_sent_its_target_again_and_dwelled_flagged() {
    let mut driver = Driver::new();
    driver.until(30 * SECOND_US, |order| *order == Order::Speed(3000.0));
    driver.pass();
    let ramp_end_us = driver.now_us;
    assert_eq!(driver.sequence.phase(), Some(Phase::Settle));
    driver.speed_rpm = 3060.0;
    let (again_us, _) = driver.until(20 * SECOND_US, |order| *order == Order::Speed(3000.0));
    assert!(again_us - ramp_end_us >= 15 * SECOND_US);
    assert!(again_us - ramp_end_us < 15 * SECOND_US + PASS_US);
    driver.speed_rpm = 3060.0;
    let (_, open) = driver.until(SECOND_US, is_open_window);
    let dwell = window_of(&open);
    driver.run_for(11 * SECOND_US);
    let mut found = false;
    for row in driver.rows() {
        if row.window == dwell {
            assert!(row.flags.contains(Flag::Unsettled));
            found = true;
        }
    }
    assert!(found);
}

/// **A limit's stop in a ramp makes the run wait at once** (protocol.md, "A stop"): no window open,
/// so the banner, the stopped page, config.json and the flush in that pass; the card released
/// once idle; the stop kept where the run was.
#[test]
fn a_limit_stops_the_run_in_a_ramp_and_it_waits() {
    let mut driver = Driver::new();
    driver.follow = false;
    driver.until(30 * SECOND_US, |order| *order == Order::Speed(3000.0));
    driver.run_for(100_000);
    driver.motor_stop(StopReason::SupplyLow, "6800");
    let orders = driver.pass();
    assert_eq!(driver.sequence.state(), ExperimentState::Waiting);
    assert_eq!(driver.sequence.phase(), None);
    assert_eq!(driver.sequence.config_state(), ConfigState::Running);
    let banner = driver.sequence.banner().expect("a banner");
    assert_eq!(
        orders,
        [
            Order::Event {
                kind: EventKind::Stopped,
                text: banner.clone(),
            },
            Order::Show(Page::Stopped {
                banner: banner.clone(),
            }),
            Order::WriteConfig,
            Order::Flush,
        ]
    );
    // Released in the next pass that sees the card idle.
    assert_eq!(driver.pass(), [Order::ReleaseCard]);
    assert!(driver.pass().is_empty());
    // The status names where it stopped, and no target: nothing is driven while it waits.
    let status = driver.sequence.status(driver.now_us);
    assert_eq!(status.experiment_state, ExperimentState::Waiting);
    assert_eq!(status.phase, None);
    assert_eq!(status.point, Some(1));
    assert_eq!(status.target_rpm, None);
    assert_eq!(status.remaining_s, None);
    let stops = driver.sequence.stops();
    assert_eq!(stops.len(), 1);
    assert_eq!(
        stops[0].why,
        WaitReason::Stopped(Stop {
            time_us: driver.now_us - 3 * PASS_US,
            reason: StopReason::SupplyLow,
            value: "6800".to_string(),
        })
    );
    assert_eq!(stops[0].sweep, Some(1));
    assert_eq!(stops[0].attempt, Some(1));
    assert_eq!(stops[0].leg, Some(Leg::Up));
    assert_eq!(stops[0].point, Some(1));
    assert_eq!(stops[0].inspected_us, None);
}

/// **Retry answers as protocol.md says**: `experiment_running` while running; `inspection_needed`
/// after a limit until `inspected=yes`; then the inspection noted, held, armed, the attempt 2.
#[test]
fn retry_is_refused_running_and_needs_the_inspection_after_a_limit() {
    let mut driver = Driver::new();
    driver.run_for(SECOND_US);
    match driver.sequence.retry(true, driver.now_us) {
        Err(refusal) => assert_eq!(refusal.code, "experiment_running"),
        Ok(_) => panic!("a retry while running"),
    }
    driver.follow = false;
    driver.until(30 * SECOND_US, |order| *order == Order::Speed(3000.0));
    driver.motor_stop(StopReason::Overspeed, "15200");
    driver.run_for(100_000);
    match driver.sequence.retry(false, driver.now_us) {
        Err(refusal) => assert_eq!(refusal.code, "inspection_needed"),
        Ok(_) => panic!("a retry without the inspection"),
    }
    let orders = match driver.sequence.retry(true, driver.now_us) {
        Ok(orders) => orders,
        Err(refusal) => panic!("{refusal:?}"),
    };
    assert_eq!(
        orders,
        [
            Order::Event {
                kind: EventKind::Inspected,
                text: "the propeller was inspected".to_string(),
            },
            Order::Event {
                kind: EventKind::Retry,
                text: "sweep 1 of 1, attempt 2".to_string(),
            },
            Order::HoldCard,
            Order::WriteConfig,
            Order::Show(Page::Run),
            Order::Arm {
                speed_cap_rpm: 14_000.0 * SPEED_CAP_SHARE,
                zero_only: false,
                direction: Direction::Normal,
            },
        ]
    );
    assert_eq!(driver.sequence.stops()[0].inspected_us, Some(driver.now_us));
    assert_eq!(driver.sequence.progress().attempt, 2);
    assert_eq!(driver.sequence.state(), ExperimentState::Running);
}

/// **A client's own stop needs no inspection**: Retry without `inspected=yes` is taken.
#[test]
fn a_clients_stop_needs_no_inspection() {
    let mut driver = Driver::new();
    driver.follow = false;
    driver.until(30 * SECOND_US, |order| *order == Order::Speed(3000.0));
    driver.motor_stop(StopReason::Client, "browser1");
    driver.run_for(100_000);
    let orders = match driver.sequence.retry(false, driver.now_us) {
        Ok(orders) => orders,
        Err(refusal) => panic!("{refusal:?}"),
    };
    assert!(!has_event(&orders, EventKind::Inspected));
    assert!(has_event(&orders, EventKind::Retry));
}

/// **A stop after a dwell's window has ended keeps its row whole**: the recording was complete,
/// so its row is not `aborted`; one stopped inside its window is.
#[test]
fn a_stop_after_a_dwells_window_keeps_its_row_whole() {
    let mut driver = Driver::new();
    let first = driver.run_into_dwell(1);
    while driver.now_us < first.end_us {
        driver.pass();
    }
    // The window is over; its recordings come back 10 ms later.
    driver.motor_stop(StopReason::Heartbeat, "0");
    driver.run_for(SECOND_US);
    assert_eq!(driver.sequence.state(), ExperimentState::Waiting);
    let rows = driver.rows();
    let last = rows.last().expect("the dwell's row");
    assert_eq!(last.window, first);
    assert!(!last.flags.contains(Flag::Aborted));

    // Retried, and stopped inside the next dwell's window: that one is aborted.
    match driver.sequence.retry(false, driver.now_us) {
        Ok(orders) => {
            for order in &orders {
                driver.carry_out(order);
            }
        }
        Err(refusal) => panic!("{refusal:?}"),
    }
    let second = driver.run_into_dwell(1);
    driver.run_for(SECOND_US);
    driver.motor_stop(StopReason::Heartbeat, "0");
    driver.run_for(11 * SECOND_US);
    let rows = driver.rows();
    let last = rows.last().expect("the second dwell's row");
    assert_eq!(last.window, second);
    assert!(last.flags.contains(Flag::Aborted));
}

/// **`trip` outside a dwell is `not_armed`**, and in a dwell the sequence's own stop is recorded
/// once, though the motor counts it a pass later.
#[test]
fn trip_acts_in_a_dwell_only_and_its_stop_counts_once() {
    let mut driver = Driver::new();
    driver.run_for(SECOND_US);
    match driver.sequence.trip(WatchRule::Speed, driver.now_us) {
        Err(refusal) => assert_eq!(refusal.code, "not_armed"),
        Ok(_) => panic!("trip in the silence"),
    }
    driver.run_into_dwell(2);
    let orders = match driver.sequence.trip(WatchRule::Speed, driver.now_us) {
        Ok(orders) => orders,
        Err(refusal) => panic!("{refusal:?}"),
    };
    assert_eq!(
        orders[0],
        Order::Stop {
            reason: StopReason::Trip,
            value: "watch_speed".to_string(),
        }
    );
    assert!(has_event(&orders, EventKind::Stopped));
    for order in &orders {
        driver.carry_out(order);
    }
    driver.run_for(SECOND_US);
    assert_eq!(driver.sequence.stops().len(), 1);
    match driver.sequence.trip(WatchRule::Speed, driver.now_us) {
        Err(refusal) => assert_eq!(refusal.code, "not_armed"),
        Ok(_) => panic!("trip while waiting"),
    }
}

/// Whether the watch is armed, as the status line's `watch_armed` flag says.
fn watch_armed(driver: &Driver) -> bool {
    driver
        .sequence
        .status(driver.now_us)
        .flags
        .contains(Flag::WatchArmed)
}

/// **A `trip` refused `not_armed`**, in the crate's words, which the firmware's `trip` passes on:
/// the run's state, phase and stops as they were.
fn assert_trip_refused(driver: &mut Driver) {
    let state = driver.sequence.state();
    let phase = driver.sequence.phase();
    let stops = driver.sequence.stops().len();
    match driver.sequence.trip(WatchRule::Power, driver.now_us) {
        Err(refusal) => {
            assert_eq!(refusal.code, "not_armed");
            assert_eq!(
                refusal.text,
                "trip acts in a dwell, while the watch is armed"
            );
        }
        Ok(orders) => panic!("tripped at {}: {orders:?}", driver.now_us),
    }
    assert_eq!(driver.sequence.state(), state);
    assert_eq!(driver.sequence.phase(), phase);
    assert_eq!(driver.sequence.stops().len(), stops);
}

/// **`trip` in a dwell is refused while its watch is not armed, and once the run has ended**: the
/// dwell's window ordered but not yet started, the watch only seeding; the window past its end,
/// the watch disarmed and its row still to come; and after End. Refused, a trip changes nothing:
/// the dwell starts and arms its watch all the same, and is kept whole, not `aborted`.
#[test]
fn trip_is_refused_in_a_dwell_without_its_watch_and_once_ended() {
    let mut driver = Driver::new();
    // The first dwell's step: its window ordered, not yet started.
    driver.until_phase(10 * 60 * SECOND_US, Some(Phase::Dwell));
    assert!(!watch_armed(&driver));
    assert_trip_refused(&mut driver);
    let window = driver.run_into_dwell(1);
    assert!(watch_armed(&driver));
    // Past the window's end, in the pass that reaches it: disarmed, the row not yet written.
    while driver.now_us < window.end_us {
        driver.pass();
    }
    assert_eq!(driver.sequence.phase(), Some(Phase::Dwell));
    assert!(!watch_armed(&driver));
    assert_trip_refused(&mut driver);
    // The dwell's row, once its recordings are back: whole.
    let until_us = driver.now_us + SECOND_US;
    let mut kept = None;
    while kept.is_none() && driver.now_us < until_us {
        driver.pass();
        for row in driver.rows() {
            if row.window == window {
                kept = Some(row);
            }
        }
    }
    match kept {
        Some(row) => assert!(!row.flags.contains(Flag::Aborted), "{:?}", row.flags),
        None => panic!("the dwell's row was not kept"),
    }
    // Ended by End on the way to the next point.
    for order in driver.sequence.end("usb", driver.now_us) {
        driver.carry_out(&order);
    }
    assert_eq!(driver.sequence.state(), ExperimentState::Ended);
    assert_trip_refused(&mut driver);
}

/// **End in the silence**: the client's stop, disarmed, ended at once; the silence's recording
/// runs to its end, kept `aborted`; then config.json, the flush and the marker; the card
/// released.
#[test]
fn end_in_the_silence_keeps_its_recording() {
    let mut driver = Driver::new();
    let (_, open) = driver.until(SECOND_US, is_open_window);
    let silence = window_of(&open);
    driver.run_for(2 * SECOND_US);
    let orders = driver.sequence.end("usb", driver.now_us);
    assert_eq!(
        orders,
        [
            Order::Stop {
                reason: StopReason::Client,
                value: "usb".to_string(),
            },
            Order::Disarm,
            Order::Event {
                kind: EventKind::Ended,
                text: "ended by usb".to_string(),
            },
        ]
    );
    for order in &orders {
        driver.carry_out(order);
    }
    assert_eq!(driver.sequence.state(), ExperimentState::Ended);
    assert_eq!(driver.sequence.config_state(), ConfigState::Ended);
    assert!(driver.sequence.quiet());
    driver.run_for(10 * SECOND_US);
    let rows = driver.rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].window, silence);
    assert!(rows[0].flags.contains(Flag::Aborted));
    let mut tail = Vec::new();
    for (time_us, order) in &driver.orders {
        if *time_us > silence.end_us {
            match order {
                Order::WriteConfig | Order::Flush | Order::RemoveMarker | Order::ReleaseCard => {
                    tail.push(order.clone())
                }
                _ => {}
            }
        }
    }
    assert_eq!(
        tail,
        [
            Order::WriteConfig,
            Order::Flush,
            Order::RemoveMarker,
            Order::ReleaseCard,
        ]
    );
    // The stop was the sequence's own: once.
    assert_eq!(driver.sequence.stops().len(), 1);
    assert_eq!(driver.sequence.stops()[0].sweep, None);
}

/// **An arming that fails makes the run wait, asking no inspection**, as nothing turned.
#[test]
fn an_arming_that_fails_waits_without_an_inspection() {
    let mut driver = Driver::new();
    driver.arm_fails = Some("supply");
    driver.through_silence();
    driver.pass();
    assert_eq!(driver.sequence.state(), ExperimentState::Waiting);
    match &driver.sequence.stops()[0].why {
        WaitReason::NotArmed { code, .. } => assert_eq!(code, "supply"),
        other => panic!("{other:?}"),
    }
    driver.run_for(100_000);
    match driver.sequence.retry(false, driver.now_us) {
        Ok(orders) => assert!(orders.contains(&Order::HoldCard)),
        Err(refusal) => panic!("{refusal:?}"),
    }
}

/// **The status line's fields in a dwell**: the id, running, `dwell`, where the run is, the
/// time left, the target and the speed, the live thrust from the last zero, `watch_armed`.
#[test]
fn the_status_line_in_a_dwell() {
    let mut driver = Driver::new();
    driver.run_into_dwell(3);
    let status = driver.sequence.status(driver.now_us);
    assert_eq!(status.experiment, Some(ID.to_string()));
    assert_eq!(status.experiment_state, ExperimentState::Running);
    assert_eq!(status.phase, Some(Phase::Dwell));
    assert_eq!(status.sweep, Some(1));
    assert_eq!(status.sweeps, Some(1));
    assert_eq!(status.leg, Some(Leg::Up));
    assert_eq!(status.point, Some(3));
    assert_eq!(status.points, Some(12));
    assert_eq!(status.target_rpm, Some(5000.0));
    assert_eq!(status.rpm, Some(5000.0));
    // The cell still at the zero's count: no thrust.
    assert_eq!(status.thrust_g, Some(0.0));
    assert!(status.flags.contains(Flag::WatchArmed));
    assert!(!status.flags.contains(Flag::DryRun));
    match status.remaining_s {
        Some(seconds) => assert!(seconds > 60, "{seconds}"),
        None => panic!("no time left"),
    }
    // The recording: the silence the first, then each dwell.
    assert_eq!(driver.sequence.recording(), Some(4));
    assert_eq!(
        driver.sequence.progress(),
        Progress {
            silence_kept: true,
            silence_after_kept: false,
            sweeps_done: 0,
            sweep: 1,
            attempt: 1,
            recordings: 4,
        }
    );
    // A dwell judges the heartbeat.
    assert!(driver.sequence.heartbeat_judged());
}

/// **A coast waits for the speed to read 0, then 3 s** (protocol.md, "Steps", step 4), at the end
/// of the up leg: zero throttle, `event kind=turn`, then the zero at the turn.
#[test]
fn a_coast_waits_for_zero_then_three_seconds() {
    let mut setup = fixtures::the_100_mm_example();
    setup.points.top_rpm = 3000.0;
    let mut driver = Driver::with(setup, None);
    driver.run_into_dwell(1);
    driver.follow = false;
    let (coast_us, _) = driver.until(20 * SECOND_US, |order| *order == Order::Speed(0.0));
    assert!(has_event(&driver.all_orders(), EventKind::Turn));
    assert_eq!(driver.sequence.phase(), Some(Phase::Turn));
    // Still turning for 2 s, then 0.
    driver.speed_rpm = 1500.0;
    driver.run_for(2 * SECOND_US);
    driver.speed_rpm = 0.0;
    let zero_us = driver.now_us;
    let (opened_us, open) = driver.until(10 * SECOND_US, is_open_window);
    assert!(opened_us - zero_us >= AFTER_COAST_US);
    assert!(opened_us - coast_us >= 2 * SECOND_US + AFTER_COAST_US);
    // The down leg of a top at the start has no point: straight to the zero after.
    match window_of(&open).kind {
        WindowKind::ZeroAfter { sweep, attempt } => assert_eq!((sweep, attempt), (1, 1)),
        kind => panic!("{kind:?}"),
    }
}

// --- a planned stop comes down to the start first; a stop that is not planned does not -----------

/// **A short run**: the example from 3,000 to 5,000 RPM, so 3,000, 4,000 and 5,000 up, and
/// 4,500 and 3,500 down -- both legs end above the start.
fn short_run() -> Driver {
    let mut setup = fixtures::the_100_mm_example();
    setup.points.top_rpm = 5000.0;
    Driver::with(setup, None)
}

/// The speeds ordered after `after_us`, in order.
fn speeds_after(driver: &Driver, after_us: i64) -> Vec<f32> {
    let mut speeds = Vec::new();
    for (time_us, order) in &driver.orders {
        if let Order::Speed(target_rpm) = order {
            if *time_us > after_us {
                speeds.push(*target_rpm);
            }
        }
    }
    speeds
}

/// **The turn comes down to the start before its zero throttle** (protocol.md, "Steps", 4): at
/// the up leg's end the run's start, 3,000 RPM, is sent, not 0; while the loop's set point is above
/// it nothing more is ordered -- no zero throttle, no window, no row, no recording, the card and
/// the screen free -- the phase `turn` and no target on the status line; the pass that sees the
/// set point at the start gives zero throttle, and the coast and the zero follow as ever.
#[test]
fn the_turn_comes_down_to_the_start_before_its_zero_throttle() {
    let mut driver = short_run();
    let top = driver.run_into_dwell(3);
    driver.follow = false;
    let (slowing_us, _) = driver.until(20 * SECOND_US, |order| match order {
        Order::Speed(_) => true,
        _ => false,
    });
    assert_eq!(speeds_after(&driver, top.end_us), [3000.0]);
    assert!(has_event(&driver.all_orders(), EventKind::Turn));
    assert_eq!(driver.sequence.phase(), Some(Phase::Turn));
    // The set point on its way down: 2 s of passes order nothing.
    let orders_before = driver.orders.len();
    driver.motor.set_point_rpm = 4200.0;
    driver.run_for(2 * SECOND_US);
    assert_eq!(
        driver.orders.len(),
        orders_before,
        "{:?}",
        &driver.orders[orders_before..]
    );
    assert_eq!(driver.sequence.phase(), Some(Phase::Turn));
    assert!(!driver.sequence.quiet());
    assert_eq!(driver.sequence.recording(), None);
    let status = driver.sequence.status(driver.now_us);
    assert_eq!(status.target_rpm, None);
    assert_eq!(status.experiment_state, ExperimentState::Running);
    assert!(driver.sequence.heartbeat_judged());
    // The slow-down ends as a ramp does, on the target and the set point both: a set point at the
    // start with the motor's target elsewhere is a ramp passing through it, not its end.
    driver.motor.target_rpm = 4000.0;
    driver.motor.set_point_rpm = 3000.0;
    assert_eq!(driver.pass(), []);
    driver.motor.target_rpm = 3000.0;
    // Half an RPM above the start is the start, as a ramp's end is.
    driver.motor.set_point_rpm = 3000.4;
    assert_eq!(driver.pass(), [Order::Speed(0.0)]);
    let cut_us = driver.now_us;
    assert!(cut_us - slowing_us >= 2 * SECOND_US);
    // The coast and the zero at the turn, as ever.
    driver.speed_rpm = 0.0;
    let (opened_us, open) = driver.until(10 * SECOND_US, is_open_window);
    assert!(opened_us - cut_us >= AFTER_COAST_US);
    match window_of(&open).kind {
        WindowKind::ZeroTurn { sweep, attempt } => assert_eq!((sweep, attempt), (1, 1)),
        kind => panic!("{kind:?}"),
    }
}

/// **Both legs' ends come down to the start, and only from above it**: through a whole run, the
/// turn from 5,000 RPM and the zero after from the down leg's last point, 3,500, each send 3,000
/// first and zero throttle in a later pass; every other speed is a point's target.
#[test]
fn both_legs_ends_come_down_to_the_start_first() {
    let mut driver = short_run();
    driver.until(10 * 60 * SECOND_US, |order| *order == Order::Disarm);
    assert_eq!(
        speeds_after(&driver, 0),
        [3000.0, 4000.0, 5000.0, 3000.0, 0.0, 4500.0, 3500.0, 3000.0, 0.0]
    );
    // Each zero throttle in a pass after its slow-down's order.
    let mut last_start_us = None;
    for (time_us, order) in &driver.orders {
        match order {
            Order::Speed(target_rpm) if *target_rpm == 3000.0 => last_start_us = Some(*time_us),
            Order::Speed(target_rpm) if *target_rpm == 0.0 => match last_start_us {
                Some(start_us) => assert!(*time_us > start_us),
                None => panic!("zero throttle with no slow-down before it"),
            },
            _ => {}
        }
    }
}

/// **A leg that ends at the start cuts at once**: a top at the start makes a one-point leg, and
/// its turn gives zero throttle in the pass the dwell is analysed, nothing to come down from.
#[test]
fn a_leg_ending_at_the_start_gives_zero_throttle_at_once() {
    let mut setup = fixtures::the_100_mm_example();
    setup.points.top_rpm = 3000.0;
    let mut driver = Driver::with(setup, None);
    let dwell = driver.run_into_dwell(1);
    driver.follow = false;
    driver.until(20 * SECOND_US, |order| *order == Order::Speed(0.0));
    assert_eq!(speeds_after(&driver, dwell.end_us), [0.0]);
}

/// **A stop that is not planned never comes down first**: a limit and the heartbeat in a dwell
/// above the start, the watch's power rule firing there, a client's End there and in a leg's
/// slow-down, and a limit in that slow-down are each zero throttle at once -- motor.rs's stop,
/// or the sequence's own `stop` order -- and no speed is ordered after them, the start least of
/// all: the run waits, or ends with the motor coasting.
#[test]
fn a_stop_that_is_not_planned_never_comes_down_first() {
    // A limit, and the heartbeat, in the top's dwell: the run waits, nothing more ordered.
    for reason in [StopReason::CurrentHigh, StopReason::Heartbeat] {
        let mut driver = short_run();
        driver.run_into_dwell(3);
        let stopped_us = driver.now_us;
        driver.motor_stop(reason, "1");
        driver.run_for(5 * SECOND_US);
        assert_eq!(
            driver.sequence.state(),
            ExperimentState::Waiting,
            "{reason:?}"
        );
        assert_eq!(
            speeds_after(&driver, stopped_us),
            [] as [f32; 0],
            "{reason:?}"
        );
    }

    // The watch's power rule: the INA226's current five times the dwell's for two results.
    let mut driver = short_run();
    driver.run_into_dwell(3);
    let watched_us = driver.now_us;
    let mut fired = None;
    for _ in 0..100 {
        let orders = driver.pass_with(|observed| {
            if let Some(record) = &mut observed.record {
                record.ina226_shunt_raw = Some(2000);
            }
        });
        for order in orders {
            if let Order::Stop { reason, .. } = order {
                fired = Some(reason);
            }
        }
        if fired.is_some() {
            break;
        }
    }
    assert_eq!(fired, Some(StopReason::Watch(WatchRule::Power)));
    driver.run_for(5 * SECOND_US);
    assert_eq!(driver.sequence.state(), ExperimentState::Waiting);
    assert_eq!(speeds_after(&driver, watched_us), [] as [f32; 0]);

    // A client's End in the top's dwell: its stop at once, then ended, the motor coasting.
    let mut driver = short_run();
    driver.run_into_dwell(3);
    let ended_us = driver.now_us;
    let orders = driver.sequence.end("usb", ended_us);
    assert_eq!(
        orders[0],
        Order::Stop {
            reason: StopReason::Client,
            value: "usb".to_string(),
        }
    );
    for order in &orders {
        driver.carry_out(order);
    }
    let (disarmed_us, _) = driver.until(10 * SECOND_US, |order| *order == Order::Disarm);
    assert!(disarmed_us - ended_us >= AFTER_COAST_US);
    assert_eq!(speeds_after(&driver, ended_us - 1), [] as [f32; 0]);

    // In the turn's slow-down: a client's End, and a limit, each at once.
    for client_ends in [true, false] {
        let mut driver = short_run();
        driver.run_into_dwell(3);
        driver.follow = false;
        driver.until(20 * SECOND_US, |order| *order == Order::Speed(3000.0));
        driver.run_for(SECOND_US);
        let stopped_us = driver.now_us;
        match client_ends {
            true => {
                let orders = driver.sequence.end("usb", stopped_us);
                for order in &orders {
                    driver.carry_out(order);
                }
                driver.until(10 * SECOND_US, |order| *order == Order::Disarm);
                assert_eq!(driver.sequence.state(), ExperimentState::Ended);
            }
            false => {
                driver.motor_stop(StopReason::SupplyLow, "6800");
                driver.run_for(5 * SECOND_US);
                assert_eq!(driver.sequence.state(), ExperimentState::Waiting);
            }
        }
        assert_eq!(speeds_after(&driver, stopped_us - 1), [] as [f32; 0]);
    }
}

// --- no zero at the turn -----------------------------------------------------------------------

/// **The short run without a zero at the turn** (`top_turn_zero=no`): 3,000, 4,000 and 5,000 RPM
/// up, then straight on to 4,500 and 3,500 down.
fn short_run_without_a_turn_zero() -> Driver {
    let mut setup = fixtures::the_100_mm_example();
    setup.points.top_rpm = 5000.0;
    setup.top_turn_zero = false;
    Driver::with(setup, None)
}

/// **The text of the last event of `kind`** among the driver's orders.
fn last_event_text(driver: &Driver, kind: EventKind) -> Option<String> {
    // `rev` walks the orders from the last: the newest event of the kind is the one returned.
    for (_, order) in driver.orders.iter().rev() {
        if let Order::Event { kind: seen, text } = order {
            if *seen == kind {
                return Some(text.clone());
            }
        }
    }
    None
}

/// **The zeros' windows ordered after `after_us`**, by kind, in order.
fn zeros_after(driver: &Driver, after_us: i64) -> Vec<WindowKind> {
    let mut zeros = Vec::new();
    for (time_us, order) in &driver.orders {
        if *time_us <= after_us {
            continue;
        }
        if let Order::OpenWindow { window, .. } = order {
            match window.kind {
                WindowKind::ZeroBefore { .. }
                | WindowKind::ZeroTurn { .. }
                | WindowKind::ZeroAfter { .. } => zeros.push(window.kind),
                WindowKind::Silence | WindowKind::Dwell(_) | WindowKind::SilenceAfter => {}
            }
        }
    }
    zeros
}

/// **With no zero at the turn the top ramps straight into the down leg**: in the pass that
/// analyses the top's dwell, `event kind=turn` says the up leg ended and the motor runs on, and
/// the down leg's first target, 4,500 RPM, goes to the loop -- not the start, not zero; the phase
/// is `ramp`, the status line's leg `down`, its point 1 and its target 4,500. While the loop's set
/// point comes down from 5,000 nothing more is ordered and no window opens; there, the settle, as
/// at any point. The whole run's speeds are the points' and the zero after's slow-down to the
/// start, and its only zeros are the zero before and the zero after, as are its rows.
#[test]
fn with_no_zero_at_the_turn_the_top_ramps_straight_into_the_down_leg() {
    let mut driver = short_run_without_a_turn_zero();
    let top = driver.run_into_dwell(3);
    driver.follow = false;
    let (turned_us, _) = driver.until(20 * SECOND_US, |order| match order {
        Order::Speed(_) => true,
        _ => false,
    });
    assert_eq!(speeds_after(&driver, top.end_us), [4500.0]);
    match last_event_text(&driver, EventKind::Turn) {
        Some(text) => assert_eq!(
            text,
            "sweep 1 of 1: the up leg ends at 5000 RPM; no zero at the turn: the motor runs on \
             into the down leg without stopping"
        ),
        None => panic!("no turn event"),
    }
    assert_eq!(driver.sequence.phase(), Some(Phase::Ramp));
    let status = driver.sequence.status(driver.now_us);
    assert_eq!(status.leg, Some(Leg::Down));
    assert_eq!(status.point, Some(1));
    assert_eq!(status.target_rpm, Some(4500.0));
    // The set point on its way down from the top: 2 s of passes order nothing.
    let orders_before = driver.orders.len();
    driver.motor.set_point_rpm = 4800.0;
    driver.speed_rpm = 4800.0;
    driver.run_for(2 * SECOND_US);
    assert_eq!(
        driver.orders.len(),
        orders_before,
        "{:?}",
        &driver.orders[orders_before..]
    );
    assert_eq!(driver.sequence.phase(), Some(Phase::Ramp));
    // At the down leg's first target, the settle, as at any point.
    driver.motor.set_point_rpm = 4500.0;
    driver.speed_rpm = 4500.0;
    driver.pass();
    assert_eq!(driver.sequence.phase(), Some(Phase::Settle));
    // The rest of the run as ever.
    driver.follow = true;
    driver.until(10 * 60 * SECOND_US, |order| *order == Order::Disarm);
    assert!(turned_us > top.end_us);
    assert_eq!(
        speeds_after(&driver, 0),
        [3000.0, 4000.0, 5000.0, 4500.0, 3500.0, 3000.0, 0.0]
    );
    let zeros = zeros_after(&driver, 0);
    assert_eq!(
        zeros,
        [
            WindowKind::ZeroBefore {
                sweep: 1,
                attempt: 1
            },
            WindowKind::ZeroAfter {
                sweep: 1,
                attempt: 1
            },
        ]
    );
    let mut zero_rows = Vec::new();
    for row in driver.rows() {
        if row.window.kind.row_kind().is_zero() {
            zero_rows.push(row.window.kind);
        }
    }
    assert_eq!(zero_rows, zeros);
}

/// **A stop in the down leg's ramp from the top, then Retry**, with no zero at the turn: a limit
/// there makes the run wait, nothing more ordered, the stop kept in the down leg's point 1; Retry
/// runs the sweep again from its arming and its zero before as attempt 2, as after any stop, and
/// that attempt too runs on from its top with no zero at the turn.
#[test]
fn with_no_zero_at_the_turn_a_stop_in_the_down_leg_retries_the_sweep_from_its_zero_before() {
    let mut driver = short_run_without_a_turn_zero();
    driver.run_into_dwell(3);
    driver.follow = false;
    driver.until(20 * SECOND_US, |order| *order == Order::Speed(4500.0));
    driver.motor.set_point_rpm = 4700.0;
    driver.run_for(SECOND_US);
    let stopped_us = driver.now_us;
    driver.motor_stop(StopReason::CurrentHigh, "2900");
    driver.run_for(2 * SECOND_US);
    assert_eq!(driver.sequence.state(), ExperimentState::Waiting);
    assert_eq!(speeds_after(&driver, stopped_us), [] as [f32; 0]);
    let stops = driver.sequence.stops();
    assert_eq!(stops.len(), 1);
    assert_eq!(
        (
            stops[0].sweep,
            stops[0].attempt,
            stops[0].leg,
            stops[0].point
        ),
        (Some(1), Some(1), Some(Leg::Down), Some(1))
    );
    let retry_us = driver.now_us;
    let orders = match driver.sequence.retry(true, retry_us) {
        Ok(orders) => orders,
        Err(refusal) => panic!("{refusal:?}"),
    };
    for order in &orders {
        driver.carry_out(order);
    }
    driver.follow = true;
    driver.until(10 * 60 * SECOND_US, |order| *order == Order::Disarm);
    assert_eq!(
        zeros_after(&driver, retry_us),
        [
            WindowKind::ZeroBefore {
                sweep: 1,
                attempt: 2
            },
            WindowKind::ZeroAfter {
                sweep: 1,
                attempt: 2
            },
        ]
    );
    assert_eq!(
        speeds_after(&driver, retry_us),
        [3000.0, 4000.0, 5000.0, 4500.0, 3500.0, 3000.0, 0.0]
    );
    assert_eq!(driver.sequence.progress().attempt, 2);
}

/// **A card that fails at speed ends the run coming down to the start**, a stop the run plans:
/// after the dwell in progress, `event kind=ended` and the start as the target, not zero; no zero
/// throttle and no disarming while the set point is above the start; then zero throttle, and the
/// disarming once the motor has read 0 for 3 s. A limit's stop in that slow-down gives the zero
/// throttle itself: none is ordered, and the disarming follows 3 s at 0. A card that fails in the
/// coast gives zero throttle again, nothing to come down from.
#[test]
fn a_card_failure_at_speed_comes_down_to_the_start_before_its_disarming() {
    for stopped_on_the_way in [false, true] {
        let mut driver = short_run();
        let dwell = driver.run_into_dwell(3);
        driver.card_failed = true;
        driver.follow = false;
        let (ended_us, orders) = until_ended(&mut driver, 20 * SECOND_US);
        assert!(ended_us >= dwell.end_us);
        assert!(orders.contains(&ended_by("the card failed")));
        assert_eq!(speeds_after(&driver, dwell.end_us), [3000.0]);
        driver.run_for(2 * SECOND_US);
        assert!(!driver.all_orders().contains(&Order::Disarm));
        assert_eq!(speeds_after(&driver, dwell.end_us), [3000.0]);
        match stopped_on_the_way {
            false => {
                driver.motor.set_point_rpm = 3000.0;
                assert_eq!(driver.pass(), [Order::Speed(0.0)]);
            }
            true => driver.motor_stop(StopReason::CurrentHigh, "2900"),
        }
        let coast_us = driver.now_us;
        driver.speed_rpm = 0.0;
        let (disarmed_us, _) = driver.until(10 * SECOND_US, |order| *order == Order::Disarm);
        assert!(
            disarmed_us - coast_us >= AFTER_COAST_US,
            "{stopped_on_the_way}"
        );
        let expected: &[f32] = match stopped_on_the_way {
            false => &[3000.0, 0.0],
            true => &[3000.0],
        };
        assert_eq!(speeds_after(&driver, dwell.end_us), expected);
        assert_eq!(driver.sequence.state(), ExperimentState::Ended);
    }

    // In the coast after the turn: zero throttle again, no slow-down.
    let mut driver = short_run();
    driver.run_into_dwell(3);
    driver.until(20 * SECOND_US, |order| *order == Order::Speed(0.0));
    let coasting_us = driver.now_us;
    driver.card_failed = true;
    until_ended(&mut driver, SECOND_US);
    assert_eq!(speeds_after(&driver, coasting_us), [0.0]);
}

/// **A speed refused while an ended run comes down** has its disarming brought forward, as a
/// refused zero throttle's is: motor.rs keeps the target it had, so the slow-down would wait for
/// ever; the frames stop, and AM32's signal-loss failsafe stops the motor.
#[test]
fn a_speed_refused_while_an_ended_run_comes_down_disarms_at_once() {
    let mut driver = short_run();
    driver.run_into_dwell(3);
    driver.card_failed = true;
    driver.follow = false;
    until_ended(&mut driver, 20 * SECOND_US);
    driver.run_for(SECOND_US);
    assert!(!driver.all_orders().contains(&Order::Disarm));
    driver.motor.speed_failed = Some(Refusal {
        code: "stopped",
        text: "stopped: arm again first".to_string(),
    });
    assert_eq!(driver.pass(), [Order::Disarm]);
    driver.run_for(5 * SECOND_US);
    let mut disarms = 0;
    for order in driver.all_orders() {
        if order == Order::Disarm {
            disarms += 1;
        }
    }
    assert_eq!(disarms, 1);
}

/// **A speed refused in a leg's slow-down stops the frames and the run waits**, as a refused
/// speed does in any running step: motor.rs keeps the target it had, so the set point would never
/// come down to the start, and the motor would turn on at the leg's last point, unwatched. No speed
/// is ordered after it, zero throttle least of all: without frames, AM32's signal-loss failsafe
/// stops the motor.
#[test]
fn a_speed_refused_in_a_legs_slow_down_disarms_and_waits() {
    let mut driver = short_run();
    driver.run_into_dwell(3);
    driver.follow = false;
    driver.until(20 * SECOND_US, |order| *order == Order::Speed(3000.0));
    driver.motor.set_point_rpm = 4200.0;
    driver.run_for(SECOND_US);
    assert_eq!(driver.sequence.phase(), Some(Phase::Turn));
    let refused_us = driver.now_us;
    let orders = driver.pass_with(|observed| {
        observed.motor.speed_failed = Some(Refusal {
            code: "stopped",
            text: "stopped: arm again first".to_string(),
        });
    });
    assert!(orders.contains(&Order::Disarm), "{orders:?}");
    assert_eq!(driver.sequence.state(), ExperimentState::Waiting);
    driver.run_for(5 * SECOND_US);
    assert_eq!(driver.sequence.state(), ExperimentState::Waiting);
    assert_eq!(speeds_after(&driver, refused_us), [] as [f32; 0]);
}

/// **A card that fails in a leg's slow-down keeps the motor coming down**: ended at once, as no
/// window is under way, the start sent again rather than zero throttle, nothing disarmed while the
/// set point is above the start; then zero throttle once it is there, and the disarming after 3 s
/// at 0.
#[test]
fn a_card_failure_in_a_legs_slow_down_keeps_coming_down() {
    let mut driver = short_run();
    driver.run_into_dwell(3);
    driver.follow = false;
    let (slowing_us, _) = driver.until(20 * SECOND_US, |order| *order == Order::Speed(3000.0));
    driver.motor.set_point_rpm = 4200.0;
    driver.run_for(SECOND_US);
    driver.card_failed = true;
    let (_, orders) = until_ended(&mut driver, SECOND_US);
    assert!(orders.contains(&ended_by("the card failed")), "{orders:?}");
    assert!(!orders.contains(&Order::Disarm), "{orders:?}");
    driver.run_for(2 * SECOND_US);
    assert!(!driver.all_orders().contains(&Order::Disarm));
    assert!(!speeds_after(&driver, slowing_us).contains(&0.0));
    driver.motor.set_point_rpm = 3000.0;
    assert_eq!(driver.pass(), [Order::Speed(0.0)]);
    let coast_us = driver.now_us;
    driver.speed_rpm = 0.0;
    let (disarmed_us, _) = driver.until(10 * SECOND_US, |order| *order == Order::Disarm);
    assert!(disarmed_us - coast_us >= AFTER_COAST_US);
}

/// **Into a card's end coming down**: the card failed in the top's dwell, 5,000 RPM, the run ended
/// after it and the start sent, the set point held above the start.
fn into_a_cards_end_coming_down() -> Driver {
    let mut driver = short_run();
    driver.run_into_dwell(3);
    driver.card_failed = true;
    driver.follow = false;
    until_ended(&mut driver, 20 * SECOND_US);
    driver.run_for(SECOND_US);
    assert_eq!(driver.motor.state, MotorState::Run);
    assert_eq!(driver.motor.target_rpm, 3000.0);
    assert!(driver.motor.set_point_rpm > 3000.0);
    driver
}

/// **A card's end coming down is still driven, and kept as a running step is**: ended, but its
/// phase `turn` and its heartbeat judged, so that a lost client stops the motor at once; End
/// there is a client's stop at once -- zero throttle, no start sent again -- kept in the run's
/// stops, and the disarming follows 3 s at 0. Once the zero throttle is given, the heartbeat is
/// not judged, as after End's own coast.
#[test]
fn a_cards_end_coming_down_is_judged_and_ended_as_a_running_step() {
    let mut driver = into_a_cards_end_coming_down();
    assert_eq!(driver.sequence.state(), ExperimentState::Ended);
    assert_eq!(driver.sequence.phase(), Some(Phase::Turn));
    assert!(driver.sequence.heartbeat_judged());
    assert_eq!(driver.sequence.status(driver.now_us).target_rpm, None);
    let stops_before = driver.sequence.stops().len();

    let ended_us = driver.now_us;
    let orders = driver.sequence.end("usb", ended_us);
    assert_eq!(
        orders,
        [Order::Stop {
            reason: StopReason::Client,
            value: "usb".to_string(),
        }]
    );
    for order in &orders {
        driver.carry_out(order);
    }
    assert!(!driver.sequence.heartbeat_judged());
    assert_eq!(driver.sequence.phase(), None);
    let stops = driver.sequence.stops();
    assert_eq!(stops.len(), stops_before + 1);
    match &stops[stops.len() - 1].why {
        WaitReason::Stopped(stop) => assert_eq!(stop.reason, StopReason::Client),
        other => panic!("{other:?}"),
    }
    let (disarmed_us, _) = driver.until(10 * SECOND_US, |order| *order == Order::Disarm);
    assert!(disarmed_us - ended_us >= AFTER_COAST_US);
    assert_eq!(speeds_after(&driver, ended_us - 1), [] as [f32; 0]);
    // The stop counted once: motor.rs's count is the run's own.
    assert_eq!(driver.sequence.stops().len(), stops_before + 1);
    // Over now: End has nothing more to do.
    assert_eq!(driver.sequence.end("usb", driver.now_us), []);
}

/// **A limit in a card's end coming down is kept** in the run's stops, as while waiting: it gave
/// the zero throttle, no speed is ordered after it, and the disarming follows 3 s at 0.
#[test]
fn a_limit_in_a_cards_end_coming_down_is_kept() {
    let mut driver = into_a_cards_end_coming_down();
    let stops_before = driver.sequence.stops().len();
    let stopped_us = driver.now_us;
    driver.motor_stop(StopReason::ForceLimit, "900");
    let (disarmed_us, _) = driver.until(10 * SECOND_US, |order| *order == Order::Disarm);
    assert!(disarmed_us - stopped_us >= AFTER_COAST_US);
    assert_eq!(speeds_after(&driver, stopped_us - 1), [] as [f32; 0]);
    let stops = driver.sequence.stops();
    assert_eq!(stops.len(), stops_before + 1);
    match &stops[stops.len() - 1].why {
        WaitReason::Stopped(stop) => assert_eq!(stop.reason, StopReason::ForceLimit),
        other => panic!("{other:?}"),
    }
    assert!(inspection_needed(stops));
    assert_eq!(driver.sequence.state(), ExperimentState::Ended);
}

/// **Retry by id with every sweep done records the silence after**, none having been kept: the
/// page, `event kind=retry` and config.json in the first pass, where the run resumes the sweep
/// after the last, attempt 0; nothing armed or disarmed, the ESC idle since the boot; the silence
/// after's page no earlier than [`AFTER_DISARM_US`] after that first pass, its window the next
/// recording, 25; then its row, done, and the marker removed.
#[test]
fn retry_by_id_after_the_last_sweep_records_the_silence_after() {
    let progress = Progress {
        silence_kept: true,
        silence_after_kept: false,
        sweeps_done: 1,
        sweep: 1,
        attempt: 1,
        recordings: 24,
    };
    let mut driver = Driver::with(fixtures::the_100_mm_example(), Some(progress));
    assert_eq!(driver.sequence.resumes_at(), (2, 0));
    let orders = driver.pass();
    let first_us = driver.now_us;
    assert_eq!(
        orders,
        [
            Order::Show(Page::Run),
            Order::Event {
                kind: EventKind::Retry,
                text: "the silence after, as none was kept, after a reset".to_string(),
            },
            Order::WriteConfig,
        ]
    );
    assert_eq!(driver.sequence.phase(), Some(Phase::Silence));
    assert!(!driver.sequence.heartbeat_judged());
    let (asked_us, page) = driver.until(5 * SECOND_US, is_recording_page);
    assert!(asked_us - first_us >= AFTER_DISARM_US, "{asked_us}");
    assert!(
        asked_us - first_us < AFTER_DISARM_US + PASS_US,
        "{asked_us}"
    );
    let (_, open) = driver.until(SECOND_US, is_open_window);
    let window = window_of(&open);
    assert_eq!(window, window_of(&page));
    assert_eq!(window.kind, WindowKind::SilenceAfter);
    assert_eq!(window.recording, Some(25));
    assert!(driver.all_orders().contains(&Order::Event {
        kind: EventKind::Silence,
        text: "the silence after the sweeps, 10 s".to_string(),
    }));
    driver.until(15 * SECOND_US, |order| *order == Order::RemoveMarker);
    let all = driver.all_orders();
    assert!(has_event(&all, EventKind::Done));
    for order in &all {
        assert!(!is_arm(order), "{order:?}");
        assert_ne!(*order, Order::Disarm);
    }
    assert_eq!(driver.sequence.state(), ExperimentState::Done);
    let rows = driver.rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].window, window);
    assert!(driver.sequence.progress().silence_after_kept);
    assert_eq!(driver.sequence.progress().recordings, 25);
}

/// **Retry by id with the silence after kept too is done at once**: nothing left to run, said so;
/// `event kind=done`, config.json, the flush and the marker in the first pass, nothing armed or
/// disarmed; the card released in the next.
#[test]
fn retry_by_id_with_the_silence_after_kept_is_done_at_once() {
    let progress = Progress {
        silence_kept: true,
        silence_after_kept: true,
        sweeps_done: 1,
        sweep: 1,
        attempt: 1,
        recordings: 25,
    };
    let mut driver = Driver::with(fixtures::the_100_mm_example(), Some(progress));
    assert_eq!(driver.sequence.resumes_at(), (2, 1));
    let orders = driver.pass();
    assert!(orders.contains(&Order::Event {
        kind: EventKind::Retry,
        text: "nothing left to run, the silence after kept, after a reset".to_string(),
    }));
    assert!(orders.contains(&Order::Event {
        kind: EventKind::Done,
        text: "done: 1 sweep".to_string(),
    }));
    assert!(orders.contains(&Order::RemoveMarker));
    for order in &orders {
        assert!(!is_arm(order), "{order:?}");
        assert_ne!(*order, Order::Disarm);
    }
    assert_eq!(driver.sequence.state(), ExperimentState::Done);
    assert_eq!(driver.sequence.config_state(), ConfigState::Done);
    assert_eq!(driver.pass(), [Order::ReleaseCard]);
}

/// **A run found done but for its last writes keeps both silences and their floor**: Retry by id
/// brings config.json's `room_noise` back whole, so the config.json it writes again and its `event
/// kind=done` keep the silence after's levels and the room's floor, worked from the two as the
/// first boot worked them -- here 4 dB louder at the bottom, which the words name. The floor read
/// back is not used. A run that has its silence after still to record takes none of that
/// silence's levels back: it measures them again.
#[test]
fn retry_by_id_done_at_once_keeps_the_room_noise_it_read_back() {
    let listened = Listened {
        levels_dba: [None, None, Some(38.2)],
        age_s: 41,
    };
    let read_back = RoomNoiseRecord {
        listen: Some(listened),
        silence_dba: [Some(40.0), Some(40.0), Some(40.0)],
        silence_after_dba: [Some(40.0), Some(40.0), Some(44.0)],
        floor_dba: [Some(1.0), Some(1.0), Some(1.0)],
    };
    let begin = |silence_after_kept: bool| Begin {
        id: ID.to_string(),
        supply_voltage_mv: Some(AT_9_V),
        setup: fixtures::the_100_mm_example(),
        parameters: fixtures::calibrated(),
        vibration: true,
        now_us: 0,
        resume: Some(Progress {
            silence_kept: true,
            silence_after_kept,
            sweeps_done: 1,
            sweep: 1,
            attempt: 1,
            recordings: 25,
        }),
        stops: Vec::new(),
        weighed_mass_g: None,
        room_noise: read_back,
    };
    let mut driver = Driver::begun(begin(true));
    let orders = driver.pass();
    assert!(orders.contains(&Order::WriteConfig));
    let done = "done: 1 sweep; the room's floor, the energy mean of the two silences: top 40.0, \
                plane 40.0, bottom 42.4 dB(A), the two more than 3 dB apart at the bottom microphone";
    assert!(orders.contains(&Order::Event {
        kind: EventKind::Done,
        text: done.to_string(),
    }));
    let kept = driver.sequence.room_noise();
    assert_eq!(kept.listen, Some(listened));
    assert_eq!(kept.silence_dba, read_back.silence_dba);
    assert_eq!(kept.silence_after_dba, read_back.silence_after_dba);
    // 10 lg((10^4 + 10^4.4) / 2) = 42.4451 dB.
    let floor = kept.floor_dba;
    assert!((floor[0].unwrap() - 40.0).abs() < 1e-9, "{floor:?}");
    assert!((floor[1].unwrap() - 40.0).abs() < 1e-9, "{floor:?}");
    assert!((floor[2].unwrap() - 42.4451).abs() < 1e-4, "{floor:?}");
    assert_eq!(driver.sequence.room().len(), 3);

    let still_to_record = Driver::begun(begin(false));
    let before_it = still_to_record.sequence.room_noise();
    assert_eq!(before_it.silence_dba, read_back.silence_dba);
    assert_eq!(before_it.silence_after_dba, [None; 3]);
    assert_eq!(before_it.floor_dba, [None; 3]);
    assert!(still_to_record.sequence.room().is_empty());
}

/// **Whether the motor may have been turning when the board reset**: past the silence and before
/// the last sweep's zero after, in a run that drives the motor; never before the first sweep, once
/// every sweep is done -- the ESC then disarmed for the silence after -- or in a dry run.
#[test]
fn may_have_turned_until_the_last_sweep_is_done() {
    use experiment::sequence::may_have_turned;
    let setup = Setup {
        sweeps: 2,
        ..fixtures::the_100_mm_example()
    };
    // `at` is a closure: a function written in place, here making a progress at a sweep.
    let at = |sweep: u32, sweeps_done: u32| Progress {
        silence_kept: true,
        sweep,
        attempt: 1,
        sweeps_done,
        ..Progress::default()
    };
    assert!(!may_have_turned(&setup, &Progress::default()));
    assert!(!may_have_turned(&setup, &at(0, 0)));
    assert!(may_have_turned(&setup, &at(1, 0)));
    assert!(may_have_turned(&setup, &at(2, 1)));
    assert!(!may_have_turned(&setup, &at(2, 2)));
    let dry = Setup {
        dry_run: true,
        ..setup.clone()
    };
    assert!(!may_have_turned(&dry, &at(1, 0)));
}

/// **A stop as config.json keeps it**, in sweep 1's up leg at `point`, for the tests of Retry by
/// id: no inspection confirmed yet.
fn earlier_stop(time_us: i64, reason: StopReason, value: &str, point: u32) -> StopRecord {
    StopRecord {
        why: WaitReason::Stopped(Stop {
            time_us,
            reason,
            value: value.to_string(),
        }),
        sweep: Some(1),
        attempt: Some(1),
        leg: Some(Leg::Up),
        point: Some(point),
        inspected_us: None,
    }
}

/// **What Retry by id hands over**: the example, interrupted in sweep 1 after seven recordings,
/// with the stops and the weighed mass its config.json held, at `now_us`.
fn resumed(stops: Vec<StopRecord>, weighed_mass_g: Option<f64>, now_us: i64) -> Begin {
    Begin {
        id: ID.to_string(),
        supply_voltage_mv: Some(AT_9_V),
        setup: fixtures::the_100_mm_example(),
        parameters: fixtures::calibrated(),
        vibration: true,
        now_us,
        resume: Some(Progress {
            silence_kept: true,
            silence_after_kept: false,
            sweeps_done: 0,
            sweep: 1,
            attempt: 1,
            recordings: 7,
        }),
        stops,
        weighed_mass_g,
        room_noise: RoomNoiseRecord {
            silence_dba: [Some(41.0), Some(40.5), None],
            ..RoomNoiseRecord::default()
        },
    }
}

/// **Retry by id carries what config.json held** (protocol.md, "After a stop or a reset": the
/// inspection asked for "even after a restart"): the firmware asks [`inspection_needed`] of the
/// stops read back before it begins; the first pass confirms the inspection at the retry's moment,
/// `event kind=inspected` before `event kind=retry`, and leaves a client's stop as it was. The
/// earlier stops come first in `stops`, a later one is added after them, and the weighed mass read
/// back stays, as no silence is run again.
#[test]
fn retry_by_id_carries_the_earlier_stops_and_confirms_their_inspection() {
    let client = earlier_stop(100_000_000, StopReason::Client, "browser1", 2);
    let watch = earlier_stop(
        300_000_000,
        StopReason::Watch(WatchRule::Thrust),
        "-48.0",
        6,
    );
    // A client's own stop asks for nothing; the watch's asks for the inspection.
    // `std::slice::from_ref` lends one value as a list of one, with no copy made.
    assert!(!inspection_needed(std::slice::from_ref(&client)));
    assert!(inspection_needed(&[client.clone(), watch.clone()]));

    let begun_us = 5_000;
    let mut driver = Driver::begun(resumed(
        vec![client.clone(), watch.clone()],
        Some(3.021),
        begun_us,
    ));
    driver.follow = false;
    let orders = driver.pass();
    assert_eq!(
        orders[..4],
        [
            Order::Show(Page::Run),
            Order::Event {
                kind: EventKind::Inspected,
                text: "the propeller was inspected".to_string(),
            },
            Order::Event {
                kind: EventKind::Retry,
                text: "sweep 1 of 1, attempt 2, after a reset".to_string(),
            },
            Order::WriteConfig,
        ]
    );
    assert!(is_arm(&orders[4]));
    let stops = driver.sequence.stops();
    assert_eq!(stops.len(), 2);
    assert_eq!(stops[0], client);
    assert_eq!(stops[1].why, watch.why);
    assert_eq!(stops[1].inspected_us, Some(begun_us));
    assert!(!inspection_needed(driver.sequence.stops()));
    assert_eq!(driver.sequence.weighed_mass_g(), Some(3.021));
    // The silence's levels read back stay, for the silence after to be compared with.
    assert_eq!(
        driver.sequence.silence_dba(),
        [Some(41.0), Some(40.5), None]
    );

    // A limit on the first ramp: the new stop follows the earlier ones, and Retry asks for the
    // inspection again, for it alone.
    driver.until(30 * SECOND_US, |order| *order == Order::Speed(3000.0));
    driver.motor_stop(StopReason::Overspeed, "15200");
    driver.run_for(100_000);
    assert_eq!(driver.sequence.state(), ExperimentState::Waiting);
    let stops = driver.sequence.stops();
    assert_eq!(stops.len(), 3);
    assert_eq!(stops[0], client);
    assert_eq!(stops[1].inspected_us, Some(begun_us));
    assert_eq!(stops[2].attempt, Some(2));
    assert_eq!(stops[2].inspected_us, None);
    match driver.sequence.retry(false, driver.now_us) {
        Err(refusal) => assert_eq!(refusal.code, "inspection_needed"),
        Ok(_) => panic!("a retry without the inspection"),
    }
}

/// **Retry by id after stops that asked for nothing confirms nothing**: no `event kind=inspected`,
/// the stops as they were.
#[test]
fn retry_by_id_after_a_clients_stop_confirms_nothing() {
    let client = earlier_stop(100_000_000, StopReason::Client, "usb", 4);
    let mut driver = Driver::begun(resumed(vec![client.clone()], None, 5_000));
    let orders = driver.pass();
    assert!(!has_event(&orders, EventKind::Inspected));
    assert!(has_event(&orders, EventKind::Retry));
    assert_eq!(driver.sequence.stops(), [client]);
    assert_eq!(driver.sequence.weighed_mass_g(), None);
}

/// **What Start hands over for `parameters`**, the setup's weighing at 2.9 g.
fn started(parameters: RunParameters) -> Begin {
    Begin {
        id: ID.to_string(),
        supply_voltage_mv: Some(AT_9_V),
        setup: fixtures::the_100_mm_example(),
        parameters,
        vibration: true,
        now_us: 0,
        resume: None,
        stops: Vec::new(),
        weighed_mass_g: Some(2.9),
        room_noise: RoomNoiseRecord::default(),
    }
}

/// **The silence weighs the propeller again**: the mass Start brought from the setup's weighing
/// stands until the silence's own replaces it; without the calibration the silence weighs
/// nothing, and the mass Start brought stays.
#[test]
fn the_silence_weighs_again_the_mass_start_brought() {
    let mut driver = Driver::begun(started(fixtures::calibrated()));
    driver.run_for(SECOND_US);
    assert_eq!(driver.sequence.phase(), Some(Phase::Silence));
    assert_eq!(driver.sequence.weighed_mass_g(), Some(2.9));
    driver.through_silence();
    match driver.sequence.weighed_mass_g() {
        Some(mass_g) => assert!((mass_g - 3.0).abs() < 1e-9, "{mass_g}"),
        None => panic!("not weighed"),
    }

    let mut uncalibrated = Driver::begun(started(RunParameters::default()));
    uncalibrated.through_silence();
    assert_eq!(uncalibrated.sequence.weighed_mass_g(), Some(2.9));
}

/// **sequence.rs's interface, held still** (tests/types.rs says how): the step machine, the
/// firmware's one handle on a run.
#[test]
fn sequence_keeps_its_signatures() {
    use experiment::sequence;
    use experiment::RoomNoise;
    let _: [i64; 7] = [
        sequence::STILL_US,
        sequence::ZERO_US,
        sequence::AFTER_COAST_US,
        sequence::AFTER_DISARM_US,
        sequence::WINDOW_DELAY_US,
        sequence::SCREEN_WAIT_US,
        sequence::PASS_SLACK_US,
    ];
    let _: f32 = sequence::SPEED_CAP_SHARE;
    let _: fn(Begin) -> Sequence = Sequence::new;
    let _: fn(&mut Sequence, &Observed) -> Vec<Order> = Sequence::pass;
    let _: fn(&mut Sequence, bool, i64) -> Result<Vec<Order>, Refusal> = Sequence::retry;
    let _: fn(&mut Sequence, &str, i64) -> Vec<Order> = Sequence::end;
    let _: fn(&mut Sequence, WatchRule, i64) -> Result<Vec<Order>, Refusal> = Sequence::trip;
    let _: fn(&Sequence) -> ExperimentState = Sequence::state;
    let _: fn(&Sequence) -> ConfigState = Sequence::config_state;
    let _: fn(&Sequence) -> Option<Phase> = Sequence::phase;
    let _: fn(&Sequence, i64) -> experiment::RunStatus = Sequence::status;
    let _: fn(&Sequence) -> Option<u32> = Sequence::recording;
    let _: fn(&Sequence) -> bool = Sequence::quiet;
    let _: fn(&Sequence) -> Progress = Sequence::progress;
    let _: fn(&Sequence) -> &[StopRecord] = Sequence::stops;
    let _: fn(&Sequence) -> &[Position] = Sequence::microphones;
    let _: fn(&Sequence) -> Option<String> = Sequence::banner;
    let _: fn(&Sequence) -> Option<f64> = Sequence::weighed_mass_g;
    let _: fn(&Sequence) -> Option<f32> = Sequence::supply_voltage_mv;
    let _: fn(&Sequence) -> &Setup = Sequence::setup;
    let _: fn(&Sequence) -> &str = Sequence::id;
    let _: fn(&Sequence) -> (u32, u32) = Sequence::resumes_at;
    let _: fn(&Sequence) -> bool = Sequence::heartbeat_judged;
    let _: fn(&Sequence) -> [Option<f64>; 3] = Sequence::silence_dba;
    let _: fn(&Sequence) -> &[RoomNoise] = Sequence::room;
    let _: fn(&Sequence) -> RoomNoiseRecord = Sequence::room_noise;
    let _: fn(&[StopRecord]) -> bool = sequence::inspection_needed;
    let _: fn(&Setup, &Progress) -> bool = sequence::may_have_turned;
    let _ = Begin {
        id: ID.to_string(),
        supply_voltage_mv: Some(AT_9_V),
        setup: fixtures::the_100_mm_example(),
        parameters: RunParameters::default(),
        vibration: false,
        now_us: 0i64,
        resume: Some(Progress::default()),
        stops: Vec::<StopRecord>::new(),
        weighed_mass_g: Some(3.0f64),
        room_noise: RoomNoiseRecord {
            listen: Some(Listened {
                levels_dba: [None, None, Some(38.2f64)],
                age_s: 41u32,
            }),
            silence_dba: [Some(38.212f64), None, None],
            silence_after_dba: [Some(38.5f64), None, None],
            floor_dba: [None; 3],
        },
    };
}

/// Whether an order opens a dwell's window.
fn is_dwell_window(order: &Order) -> bool {
    match order {
        Order::OpenWindow { window, .. } => match window.kind {
            WindowKind::Dwell(_) => true,
            _ => false,
        },
        _ => false,
    }
}

/// Whether an order is a save of a dwell's files.
fn is_dwell_save(order: &Order) -> bool {
    match order {
        Order::Save(save) => match save.window.kind {
            WindowKind::Dwell(_) => true,
            _ => false,
        },
        _ => false,
    }
}

/// Whether `orders` hold the watch's speed rule's stop.
fn has_speed_stop(orders: &[Order]) -> bool {
    for order in orders {
        if let Order::Stop {
            reason: StopReason::Watch(WatchRule::Speed),
            ..
        } = order
        {
            return true;
        }
    }
    false
}

/// **A stop before the silence's window was ordered leaves no silence, and Retry records it**
/// (protocol.md, "Steps": the silence comes "once, first"): the card still busy with Start's
/// folder, a client's stop; Retry then records the silence, the ESC still unarmed, and arms only
/// after it, for sweep 1's first attempt.
#[test]
fn retry_records_the_silence_when_none_was_kept() {
    let mut driver = Driver::new();
    driver.card_idle = false;
    driver.run_for(100_000);
    driver.motor_stop(StopReason::Client, "browser1");
    driver.run_for(100_000);
    assert_eq!(driver.sequence.state(), ExperimentState::Waiting);
    assert!(!driver.sequence.progress().silence_kept);
    driver.card_idle = true;
    driver.run_for(100_000);
    let orders = match driver.sequence.retry(false, driver.now_us) {
        Ok(orders) => orders,
        Err(refusal) => panic!("{refusal:?}"),
    };
    for order in &orders {
        assert!(!is_arm(order), "armed before the silence: {orders:?}");
        driver.carry_out(order);
    }
    assert!(orders.contains(&Order::Event {
        kind: EventKind::Retry,
        text: "the silence first, as none was kept".to_string(),
    }));
    assert_eq!(driver.sequence.phase(), Some(Phase::Silence));
    let (_, open) = driver.until(2 * SECOND_US, is_open_window);
    assert_eq!(window_of(&open).kind, WindowKind::Silence);
    assert_eq!(window_of(&open).recording, Some(1));
    driver.through_silence();
    let progress = driver.sequence.progress();
    assert!(progress.silence_kept);
    assert_eq!((progress.sweep, progress.attempt), (1, 1));
}

/// **Retry by id records the silence first when none was kept** before the reset -- config.json
/// as Start wrote it -- and starts the first sweep when one was kept but the sweep had not begun.
#[test]
fn retry_by_id_records_the_silence_first_when_none_was_kept() {
    let mut driver = Driver::with(fixtures::the_100_mm_example(), Some(Progress::default()));
    let orders = driver.pass();
    assert_eq!(
        orders[..3],
        [
            Order::Show(Page::Run),
            Order::Event {
                kind: EventKind::Retry,
                text: "the silence first, as none was kept, after a reset".to_string(),
            },
            Order::WriteConfig,
        ]
    );
    for order in &orders {
        assert!(!is_arm(order));
    }
    let (_, open) = driver.until(2 * SECOND_US, is_open_window);
    assert_eq!(window_of(&open).kind, WindowKind::Silence);
    driver.through_silence();
    assert_eq!(driver.sequence.progress().attempt, 1);

    let kept = Progress {
        silence_kept: true,
        ..Progress::default()
    };
    let mut driver = Driver::with(fixtures::the_100_mm_example(), Some(kept));
    let orders = driver.pass();
    assert!(orders.contains(&Order::Event {
        kind: EventKind::Retry,
        text: "sweep 1 of 1, after a reset".to_string(),
    }));
    assert!(is_arm(&orders[orders.len() - 1]));
}

/// **End after the card was released holds it again** before its writes, as Retry does: a
/// download may be reading the folder while the run waits.
#[test]
fn end_after_the_cards_release_holds_it_again() {
    let mut driver = Driver::new();
    driver.follow = false;
    driver.until(30 * SECOND_US, |order| *order == Order::Speed(3000.0));
    driver.motor_stop(StopReason::Client, "browser1");
    driver.run_for(100_000);
    assert!(driver.all_orders().contains(&Order::ReleaseCard));
    let orders = driver.sequence.end("browser1", driver.now_us);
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
    for order in &orders {
        driver.carry_out(order);
    }
    // Released once the writes are done.
    assert_eq!(driver.pass(), [Order::ReleaseCard]);
}

/// **A speed motor.rs refuses stops the frames and makes the run wait**, asking no inspection:
/// the motor keeps the target it had, so a ramp would otherwise wait for ever with the motor
/// turning unwatched. Retry then arms the idle motor again.
#[test]
fn a_refused_speed_stops_the_frames_and_the_run_waits() {
    let mut driver = Driver::new();
    driver.follow = false;
    driver.until(30 * SECOND_US, |order| *order == Order::Speed(3000.0));
    driver.motor.speed_failed = Some(Refusal {
        code: "above_speed_cap",
        text: "3000 is above speed_cap_rpm".to_string(),
    });
    let orders = driver.pass();
    assert_eq!(orders[0], Order::Disarm);
    assert_eq!(driver.sequence.state(), ExperimentState::Waiting);
    let banner = driver.sequence.banner().expect("a banner");
    assert_eq!(
        banner,
        "The motor refused the speed: the target is above the speed cap at 3,000 RPM, sweep 1, \
         up leg, point 1. The frames to the ESC were stopped; nothing failed on the stand, so no \
         inspection is needed."
    );
    match &driver.sequence.stops()[0].why {
        WaitReason::SpeedRefused { code, .. } => assert_eq!(code, "above_speed_cap"),
        other => panic!("{other:?}"),
    }
    assert!(!inspection_needed(driver.sequence.stops()));
    driver.run_for(100_000);
    match driver.sequence.retry(false, driver.now_us) {
        Ok(orders) => assert!(orders.iter().any(is_arm)),
        Err(refusal) => panic!("{refusal:?}"),
    }
}

/// **A coast ends when the ESC's replies stop** (protocol.md, "Steps", step 4: "once the speed
/// reads 0, 3 s more"): a pass without a speed counts as still, as the zero before's 3 s do, so a
/// motor read turning and then never read again is taken as still 3 s after the record that
/// would have read it, and the run does not wait in `phase=turn` for ever.
#[test]
fn a_coast_ends_when_the_escs_replies_stop() {
    let mut setup = fixtures::the_100_mm_example();
    setup.points.top_rpm = 3000.0;
    let mut driver = Driver::with(setup, None);
    driver.run_into_dwell(1);
    driver.follow = false;
    driver.until(20 * SECOND_US, |order| *order == Order::Speed(0.0));
    // Two records read it still turning, then nothing more comes.
    driver.speed_rpm = 1500.0;
    driver.run_for(100_000);
    let last_read_us = driver.now_us / 50_000 * 50_000;
    driver.esc_replies = false;
    let (opened_us, open) = driver.until(10 * SECOND_US, is_open_window);
    assert!(opened_us >= last_read_us + 50_000 + AFTER_COAST_US);
    assert!(opened_us < last_read_us + 50_000 + AFTER_COAST_US + 2 * PASS_US);
    match window_of(&open).kind {
        WindowKind::ZeroAfter { .. } => {}
        kind => panic!("{kind:?}"),
    }
}

/// **The watch takes each sample by its own time** (protocol.md, "The watch": "in a dwell
/// only"): a speed read at the very start of a dwell's window is judged, though the pass that
/// brings it is the one that reaches the start; one read at its end is no part of the dwell, and
/// neither stops the run nor flags the row `aborted`.
#[test]
fn the_watch_judges_a_dwells_first_sample_and_not_one_at_its_end() {
    // 20 % over point 2's 4,000 RPM: past the 5 % band at once, and its 50 ms is one record.
    let fast = 4800.0;

    let mut driver = Driver::new();
    driver.until(10 * 60 * SECOND_US, is_dwell_window);
    let (_, open) = driver.until(10 * 60 * SECOND_US, is_dwell_window);
    let window = window_of(&open);
    while driver.now_us + driver.pass_us < window.start_us {
        driver.pass();
    }
    let orders = driver.pass_with(|observed| {
        observed.speed = Some(SpeedSample {
            time_us: window.start_us,
            rpm: fast,
            weight: 50,
        })
    });
    assert_eq!(driver.now_us, window.start_us);
    assert!(has_speed_stop(&orders), "{orders:?}");
    assert_eq!(driver.sequence.state(), ExperimentState::Waiting);

    let mut driver = Driver::new();
    driver.until(10 * 60 * SECOND_US, is_dwell_window);
    let (_, open) = driver.until(10 * 60 * SECOND_US, is_dwell_window);
    let window = window_of(&open);
    while driver.now_us + driver.pass_us < window.end_us {
        driver.pass();
    }
    let orders = driver.pass_with(|observed| {
        observed.speed = Some(SpeedSample {
            time_us: window.end_us,
            rpm: fast,
            weight: 50,
        })
    });
    assert!(!has_speed_stop(&orders), "{orders:?}");
    driver.run_for(SECOND_US);
    assert_eq!(driver.sequence.state(), ExperimentState::Running);
    let mut found = false;
    for row in driver.rows() {
        if row.window == window {
            assert!(!row.flags.contains(Flag::Aborted));
            found = true;
        }
    }
    assert!(found);
}

/// **A dwell's microphone that reads only zeros**: its file of zeros kept as the evidence
/// (protocol.md, "Data files": one WAV file per dwell and microphone), its level empty in
/// points.csv, `warning microphone_silent` once, and the microphone still recorded, as a loose
/// contact may come back.
#[test]
fn a_dwells_recording_of_zeros_is_kept_and_warned_of_once() {
    let mut driver = Driver::new();
    driver.through_silence();
    driver.silent = vec![Position::Top];
    driver.until(5 * 60 * SECOND_US, is_dwell_save);
    driver.until(5 * 60 * SECOND_US, is_dwell_save);
    let mut warnings = Vec::new();
    let mut files = Vec::new();
    for (_, order) in &driver.orders {
        match order {
            Order::Warning { code, text } => warnings.push((*code, text.clone())),
            Order::Save(save) => {
                for file in &save.files {
                    files.push(file.row.file.clone());
                }
            }
            _ => {}
        }
    }
    assert_eq!(
        warnings,
        [(
            "microphone_silent",
            "the top microphone read only zeros through sweep 1, up leg, point 1: its file is \
             kept, check its plug and lead"
                .to_string()
        )]
    );
    assert!(files.contains(&"audio/sweep1_up_01_top.wav".to_string()));
    assert!(files.contains(&"audio/sweep1_up_02_top.wav".to_string()));
    for row in driver.rows() {
        if let WindowKind::Dwell(_) = row.window.kind {
            assert_eq!(row.means.sound_top_dba, None);
            assert_eq!(row.means.sound_plane_dba, Some(65.0));
        }
    }
    assert_eq!(driver.sequence.microphones(), Position::ALL);
}

// --- the supply moved from the experiment's voltage ----------------------------------------------

/// **Passes until the run has ended**, for at most `limit_us`: the moment and the orders of the
/// pass that ended it.
fn until_ended(driver: &mut Driver, limit_us: i64) -> (i64, Vec<Order>) {
    let until_us = driver.now_us + limit_us;
    while driver.now_us < until_us {
        let orders = driver.pass();
        if driver.sequence.state() == ExperimentState::Ended {
            return (driver.now_us, orders);
        }
    }
    panic!("not ended by {until_us}");
}

/// The `event kind=ended` the supply gives, with these words.
fn ended_by(words: &str) -> Order {
    Order::Event {
        kind: EventKind::Ended,
        text: words.to_string(),
    }
}

/// **The supply held at another voltage in the silence ends the run**, a second after the
/// switches turned -- the driver's supply is the second's mean itself, steady at once, so its step
/// is the mean's -- with no stop of its own: disarmed at once, `event kind=ended` saying what the
/// supply did; the silence's recording kept to its end and flagged `aborted`, then the last
/// writes. Nothing is armed, and Retry is refused: an experiment runs at one voltage.
#[test]
fn the_supply_moved_in_the_silence_ends_the_run_and_keeps_its_recording() {
    let mut driver = Driver::new();
    let (_, open) = driver.until(SECOND_US, is_open_window);
    let silence = window_of(&open);
    driver.run_for(2 * SECOND_US);
    assert_eq!(driver.sequence.state(), ExperimentState::Running);
    driver.supply_mv = Some(12_030.0);
    let switched_us = driver.now_us;
    let (ended_us, orders) = until_ended(&mut driver, 5 * SECOND_US);
    assert_eq!(ended_us - switched_us, HOLD_US + PASS_US);
    assert_eq!(
        orders,
        [
            Order::Disarm,
            ended_by(
                "ended by the supply: it moved from 9000 mV to 12030 mV at rest, the 12 V setting"
            ),
        ]
    );
    assert_eq!(driver.sequence.config_state(), ConfigState::Ended);
    driver.run_for(10 * SECOND_US);
    let rows = driver.rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].window, silence);
    assert!(rows[0].flags.contains(Flag::Aborted));
    let mut tail = Vec::new();
    for (time_us, order) in &driver.orders {
        if *time_us > silence.end_us {
            match order {
                Order::WriteConfig | Order::Flush | Order::RemoveMarker | Order::ReleaseCard => {
                    tail.push(order.clone())
                }
                _ => {}
            }
        }
    }
    assert_eq!(
        tail,
        [
            Order::WriteConfig,
            Order::Flush,
            Order::RemoveMarker,
            Order::ReleaseCard,
        ]
    );
    assert!(driver.sequence.stops().is_empty());
    for order in driver.all_orders() {
        assert!(!is_arm(&order), "{order:?}");
    }
    match driver.sequence.retry(true, driver.now_us) {
        Err(refusal) => assert_eq!(refusal.code, "refused"),
        Ok(orders) => panic!("{orders:?}"),
    }
}

/// **Turned down as the ESC arms, the switches end the run before any throttle**: no limit acts on
/// a fall at zero throttle -- turned up, motor.rs would stop the motor at once with `supply_high`,
/// as tests/dry_run.rs shows -- and the motor is not driven while it arms and stands still, so the
/// new level holds a second and the run ends there, disarmed, before any speed and before the
/// zero before is begun.
#[test]
fn the_supply_moved_at_the_arming_ends_the_run_before_any_throttle() {
    let mut driver = Driver::new();
    driver.through_silence();
    driver.supply_mv = Some(5_020.0);
    let (_, orders) = until_ended(&mut driver, 3 * SECOND_US);
    assert!(orders.contains(&Order::Disarm), "{orders:?}");
    // On to where the zero before would have been: none was opened, and no speed was asked.
    driver.run_for(STILL_US + ZERO_US);
    for order in driver.all_orders() {
        match order {
            Order::Speed(target_rpm) => panic!("a speed, {target_rpm} RPM"),
            Order::OpenWindow { window, .. } => match window.kind {
                WindowKind::Silence => {}
                other => panic!("a window after the silence: {other:?}"),
            },
            _ => {}
        }
    }
}

/// **A short outage at rest ends nothing**: the supply gone for a third of a second leaves its
/// dip in the second's mean, 30 % low for a second, but a second with a reading under 4 V is the
/// supply's going, never a voltage held, and the run goes on to its arming.
#[test]
fn a_short_outage_at_rest_ends_nothing() {
    let mut driver = Driver::new();
    driver.run_for(2 * SECOND_US);
    // The second after a 0.3 s outage from 9 V: the mean at 6.3 V, the lowest reading 0 V.
    let dipped = Second {
        mean_mv: 6_300.0,
        lowest_mv: 0.0,
    };
    for _ in 0..(1_300_000 / PASS_US) {
        driver.pass_with(|observed| observed.supply = Some(dipped));
        assert_eq!(driver.sequence.state(), ExperimentState::Running);
    }
    driver.through_silence();
    assert_eq!(driver.sequence.state(), ExperimentState::Running);
}

/// **Waiting after a stop, the supply held at another voltage ends the run**: the switches turned
/// down to 5 V with the motor driven took the supply under the arming's floor, `supply_low`; the
/// run waits, and two seconds' rest after the last pass that saw the motor driven, then the
/// level's second, it ends -- the card held again for the last writes, then released -- and Retry
/// is refused. The limit's stop is kept, and the end is no stop of its own.
#[test]
fn the_supply_moved_while_the_run_waits_ends_it() {
    let mut driver = Driver::new();
    driver.follow = false;
    driver.until(30 * SECOND_US, |order| *order == Order::Speed(3000.0));
    driver.run_for(100_000);
    let driven_us = driver.now_us;
    driver.supply_mv = Some(5_020.0);
    driver.motor_stop(StopReason::SupplyLow, "5020");
    driver.pass();
    assert_eq!(driver.sequence.state(), ExperimentState::Waiting);
    assert_eq!(driver.pass(), [Order::ReleaseCard]);
    let (ended_us, orders) = until_ended(&mut driver, 10 * SECOND_US);
    assert_eq!(ended_us - driven_us, REST_US + HOLD_US);
    assert_eq!(
        orders,
        [
            Order::HoldCard,
            Order::Disarm,
            ended_by(
                "ended by the supply: it moved from 9000 mV to 5020 mV at rest, the 5 V setting"
            ),
            Order::WriteConfig,
            Order::Flush,
            Order::RemoveMarker,
        ]
    );
    assert_eq!(driver.pass(), [Order::ReleaseCard]);
    match driver.sequence.retry(true, driver.now_us) {
        Err(refusal) => assert_eq!(refusal.code, "refused"),
        Ok(orders) => panic!("{orders:?}"),
    }
    let stops = driver.sequence.stops();
    assert_eq!(stops.len(), 1);
    match &stops[0].why {
        WaitReason::Stopped(stop) => assert_eq!(stop.reason, StopReason::SupplyLow),
        other => panic!("{other:?}"),
    }
}

/// **A voltage near no setting, held at rest, ends the run too** when it is more than 10 % from
/// the experiment's: a switch on a pattern the guide does not list, or a charger that does not
/// give what was asked.
#[test]
fn near_no_setting_held_at_rest_ends_the_run() {
    let mut driver = Driver::new();
    driver.run_for(2 * SECOND_US);
    driver.supply_mv = Some(10_400.0);
    let (_, orders) = until_ended(&mut driver, 3 * SECOND_US);
    assert!(orders.contains(&ended_by(
        "ended by the supply: it moved from 9000 mV to 10400 mV at rest, near no setting"
    )));
}

/// **An experiment at 10.5 V, near no setting, runs**: a charger that gives no listed voltage is
/// the experiment's voltage all the same -- it is never ended for it, through its silence, its
/// arming and every point of its sweeps -- and the switches turned to 12 V in its silence after,
/// the ESC disarmed, end it there.
#[test]
fn an_experiment_near_no_setting_runs_and_a_move_to_12_v_ends_it() {
    let mut begin = started(fixtures::calibrated());
    begin.supply_voltage_mv = Some(10_500.0);
    let mut driver = Driver::begun(begin);
    driver.supply_mv = Some(10_500.0);
    let mut in_silence_after = false;
    let until_us = 30 * 60 * SECOND_US;
    while driver.now_us < until_us && !in_silence_after {
        for order in driver.pass() {
            if let Order::OpenWindow { window, .. } = order {
                in_silence_after = window.kind == WindowKind::SilenceAfter;
            }
        }
        assert_eq!(driver.sequence.state(), ExperimentState::Running);
    }
    assert!(in_silence_after, "no silence after");
    assert_eq!(driver.sequence.progress().sweeps_done, 1);
    assert_eq!(driver.sequence.supply_voltage_mv(), Some(10_500.0));
    driver.supply_mv = Some(12_000.0);
    let (_, orders) = until_ended(&mut driver, 3 * SECOND_US);
    assert!(
        orders.contains(&ended_by(
            "ended by the supply in the silence after, every sweep run: it moved from 10500 mV \
             to 12000 mV at rest, the 12 V setting"
        )),
        "{orders:?}"
    );
}

/// **15 V turned to 12 V while the motor is driven is a `supply_low` stop at once, then the
/// end**: armed at 15 V, the floor is 14.5 V less 0.54 Ω × the current -- above anything a 12 V
/// charger gives, 12.6 V at most less its leads' drop, at any load -- so motor.rs's lower stop,
/// which the driver judges here as motor.rs does, stops the motor in the pass that first reads
/// 12 V, and the run waits; two seconds' rest after the last driven pass and the new voltage's
/// second, the guard ends it, the stop kept.
#[test]
fn fifteen_volts_turned_to_twelve_while_driven_stops_at_once_then_ends() {
    let mut begin = started(fixtures::calibrated());
    begin.supply_voltage_mv = Some(15_000.0);
    let mut driver = Driver::begun(begin);
    driver.supply_mv = Some(15_000.0);
    driver.limits_from_mv = Some(15_000.0);
    driver.run_into_dwell(2);
    assert_eq!(driver.motor.state, MotorState::Run);
    let twelve_volt_charger_mv = 12_600.0 - RECORDS_CURRENT_MA * supply::LEADS_OHM;
    assert!(twelve_volt_charger_mv < supply::floor_mv(15_000.0, RECORDS_CURRENT_MA));
    let driven_us = driver.now_us;
    driver.supply_mv = Some(12_000.0);
    driver.pass();
    assert_eq!(driver.sequence.state(), ExperimentState::Waiting);
    match &driver.motor.last_stop {
        Some(stop) => {
            assert_eq!(stop.reason, StopReason::SupplyLow);
            assert_eq!(stop.value, "12000");
            assert_eq!(stop.time_us, driven_us + PASS_US);
        }
        None => panic!("no stop"),
    }
    let (ended_us, orders) = until_ended(&mut driver, 10 * SECOND_US);
    assert_eq!(ended_us - driven_us, REST_US + HOLD_US);
    assert!(
        orders.contains(&ended_by(
            "ended by the supply: it moved from 15000 mV to 12000 mV at rest, the 12 V setting"
        )),
        "{orders:?}"
    );
    let stops = driver.sequence.stops();
    assert_eq!(stops.len(), 1);
    match &stops[0].why {
        WaitReason::Stopped(stop) => assert_eq!(stop.reason, StopReason::SupplyLow),
        other => panic!("{other:?}"),
    }
}

/// **A sag while the motor is driven ends nothing**, nor the second's mean still holding it for
/// 1.5 s at rest: a whole run, every point of the example driven with the supply 16 % under the
/// experiment's voltage, reaches its end, done.
#[test]
fn a_sag_while_the_motor_is_driven_ends_nothing() {
    let mut driver = Driver::new();
    let mut driven_us = -10 * SECOND_US;
    let until_us = 30 * 60 * SECOND_US;
    while driver.now_us < until_us && driver.sequence.state() != ExperimentState::Done {
        // The motor driven in this pass, as the next pass will see it: the supply sags.
        let driven = match driver.motor.state {
            MotorState::Run => true,
            _ => false,
        };
        if driven {
            driven_us = driver.now_us;
        }
        driver.supply_mv = match driver.now_us - driven_us < 1_500_000 {
            true => Some(7_600.0),
            false => Some(AT_9_V),
        };
        driver.pass();
        assert_ne!(driver.sequence.state(), ExperimentState::Ended);
    }
    assert_eq!(driver.sequence.state(), ExperimentState::Done);
    assert!(driven_us > 0);
}

/// **In the silence after, the end says that every sweep ran**: a run resumed there by Retry by
/// id, the switches turned while it records; the window kept to its end, `aborted`.
#[test]
fn the_supply_moved_in_the_silence_after_ends_it_every_sweep_run() {
    let progress = Progress {
        silence_kept: true,
        silence_after_kept: false,
        sweeps_done: 1,
        sweep: 1,
        attempt: 1,
        recordings: 24,
    };
    let mut driver = Driver::with(fixtures::the_100_mm_example(), Some(progress));
    let (_, open) = driver.until(5 * SECOND_US, is_open_window);
    assert_eq!(window_of(&open).kind, WindowKind::SilenceAfter);
    driver.supply_mv = Some(5_020.0);
    let (_, orders) = until_ended(&mut driver, 3 * SECOND_US);
    assert_eq!(
        orders,
        [
            Order::Disarm,
            ended_by(
                "ended by the supply in the silence after, every sweep run: it moved from 9000 mV \
                 to 5020 mV at rest, the 5 V setting"
            ),
        ]
    );
    driver.run_for(12 * SECOND_US);
    let rows = driver.rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].window.kind, WindowKind::SilenceAfter);
    assert!(rows[0].flags.contains(Flag::Aborted));
    assert!(driver.all_orders().contains(&Order::RemoveMarker));
}

/// **With no voltage at Start, the supply gives the experiment its voltage**: the supply gone
/// first, which gives none, then the first voltage held at rest -- 10.4 V, near no setting, the
/// experiment's all the same -- which config.json then keeps; a move from it ends the run.
#[test]
fn with_no_voltage_at_start_the_first_held_is_the_experiments() {
    let mut begin = started(fixtures::calibrated());
    begin.supply_voltage_mv = None;
    let mut driver = Driver::begun(begin);
    driver.supply_mv = Some(0.0);
    assert_eq!(driver.sequence.supply_voltage_mv(), None);
    driver.run_for(3 * SECOND_US);
    assert_eq!(driver.sequence.supply_voltage_mv(), None);
    assert_eq!(driver.sequence.state(), ExperimentState::Running);
    driver.supply_mv = Some(10_400.0);
    driver.run_for(2 * SECOND_US);
    assert_eq!(driver.sequence.supply_voltage_mv(), Some(10_400.0));
    driver.supply_mv = Some(12_030.0);
    let (_, orders) = until_ended(&mut driver, 3 * SECOND_US);
    assert!(orders.contains(&ended_by(
        "ended by the supply: it moved from 10400 mV to 12030 mV at rest, the 12 V setting"
    )));
    assert_eq!(driver.sequence.supply_voltage_mv(), Some(10_400.0));
}

/// **The supply gone ends nothing, and back at its voltage neither**: the charger out and in
/// again at 9 V in the silence, the run going on to its arming.
#[test]
fn the_supply_gone_and_back_at_its_voltage_ends_nothing() {
    let mut driver = Driver::new();
    driver.run_for(2 * SECOND_US);
    driver.supply_mv = Some(0.0);
    driver.run_for(3 * SECOND_US);
    driver.supply_mv = Some(AT_9_V);
    driver.through_silence();
    assert_eq!(driver.sequence.state(), ExperimentState::Running);
}
