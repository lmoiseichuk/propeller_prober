//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! The USB console's commands and lines (doc/protocol.md, "Console and
//! scripting"): the command table, read and dispatched by garden's
//! `terminal`, and the `telemetry` and `status` lines.
//!
//! **One reply per command**: `ok <command> ...` or `error <command> code=...
//! text=...`, after any `item` lines. `arm`, `probe`, `listen`, `zero` and
//! `average` answer a little later, from [`Stand::pass`]: arming takes
//! `arm_ms`, a probe of the bus's parts runs on the bus's own thread, a listen
//! runs the microphones' buses for 2.5 s, as a probe of theirs does, and a
//! zero or an average answers when its window ends; so does a `sensor
//! command=get` that reads the AHT20, 80 ms on the bus's thread.
//!
//! **`sensor`** (sensor_lines.rs has its words and lines): every part's
//! readings side by side, from what the threads published, never asking a
//! bus but for one AHT20 measurement, which is never taken while an
//! experiment runs or a recording, a zero, an average or a listen does.
//!
//! **The clients** (protocol.md, "Transport"): the USB console, and up to 4
//! browsers on the WebSocket (web.rs). Every command runs here, on the main
//! loop, whoever sent it: a browser's lines come queued from the web server.
//! While a command runs, the Stand's `asker` says who sent it, and every line
//! it prints goes to that client alone (lines.rs), the `stop`, `warning`,
//! `event` and `dwell` lines aside, which go to all; an answer that comes
//! later, from a pass or a card job, carries its asker with it. Each client
//! has its own `show`; manual motor control, `record` and `trip` are the USB
//! console's alone (`usb_only`).
//!
//! **The telemetry record, every period**: built whether a client shows the
//! line or not, its `sequence` counted every time (the experiment crate's
//! `Telemetry`), then printed to the clients that asked, and handed to the
//! sequencer, whose experiment writes every one into telemetry.csv.
//!
//! **The board's health, every second** (health.rs): read at the pass's
//! second, whatever runs, printed at the status line's end, and handed to the
//! sequencer, whose experiment writes it into health.csv.
//!
//! **In an experiment** (sequencer.rs) the run owns the card, the flash, the
//! internal bus and the screen: every command that would touch them answers
//! `experiment_running` ([`refused_in_an_experiment`]), and every command a
//! client sends, with every line the board sends, goes into the experiment's
//! events.csv too (lines.rs, the tap).
//!
//! **The BOOT button** (pinmap.md: GPIO35, pinmap.rs's `BOOT_BUTTON`, read
//! with its own pull-up on; [`Stand::start_boot_button`]) is looked at on
//! every pass: held for 5 s it is `wifi defaults`, run as the USB console's
//! own would run, refused where that is and answered in its words on the USB
//! console ([`Stand::boot_defaults`]; boot_button.rs has the hold's rule).
//! The screen counts the hold's seconds down and then shows what came of it,
//! over every page but the recording page, and never while a recording, a
//! zero, an average or a listen keeps it quiet.

use core::sync::atomic::Ordering;
use std::time::Instant;

// The part the room's temperature comes from, as the `sensor` lines and `get` name it
// (crates/experiment's air.rs).
use experiment::air::RoomSensor;
// stand.md's axes, which the vibration files are written in while config.json's cannot be taken
// (crates/experiment's axes.rs), named by the `config` warning that says so.
use experiment::axes::FIXED_AXES;
use experiment::members;
use experiment::supply::{self, matching_setting, SwitchWatch};
use experiment::{Clock, Direction, Flag, StopReason, Telemetry, WatchRule};
use esp_idf_svc::hal::gpio::{Input, PinDriver, Pull};
use screen::{BootHeld, Refusal};
use terminal::Command;

use crate::boot_button::{Hold, Showing};
use crate::cell::{self, Cell};
use crate::channels::{self, Receiver, Sender, TryRecvError};
use crate::config::{self, Config};
use crate::display::{self, BootHeldShown, CodesShown, IdleShown, Shown, SwitchesShown};
use crate::files;
use crate::health::Health;
use crate::journal;
use crate::drivers::card::{self, Card};
use crate::drivers::Devices;
use crate::drivers::dshot::{self, LINE};
use crate::drivers::esc_telemetry;
use crate::drivers::microphone::{self, Verdict};
use crate::drivers::{aht20, hx711, ina226, qmi8658};
use crate::lines::{self, Fixed, Maybe};
use crate::memory;
use crate::motor::{self, Control, Heartbeat, Inputs, Motor, RunControl, State};
use crate::parameters::{self, Parameters};
use crate::pinmap;
use crate::readings::{self, Aht20Reading, BusParts, CellSample, EscPacket, Ina226Result, PartHealth, Room, TemperatureOffsets};
use crate::recorder::{self, Recorder};
use crate::report;
use crate::sensor_lines::{self, ProbeAnswer, Snapshot, State as PartState};
use crate::sensors::{self as bus_owner, Request, BUS_PARTS};
use crate::sequencer::{self, Sequencer};
use crate::tower::{self, LineSums, LineValues};
use crate::web::{self, ClientId, Recipients};
use crate::wifi::{self, Wifi};

/// The console's protocol version, in `boot` and `hello`.
pub const PROTOCOL: u32 = 1;

/// Every part `probe` knows besides the bus's, the card, the microphones, the
/// tower's two and the cell: the ESC's two and the display.
const ESC_PARTS: [&str; 3] = ["esc", "esc_telemetry", "display"];

/// A `restart` is waiting for the card's work to end: a running card test
/// stops for it, and no new card work starts.
static RESTART_PENDING: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// **A `report` is being written** ([`report_command`]): set when its job
/// is sent, cleared when that job ends, after its last line, or with the job
/// if the card's thread drops it unrun ([`Reporting`]). While it is set,
/// [`card_busy`] answers `busy` -- Start and Retry by id, the file and card
/// commands, a second `report` -- so that no experiment opens its events.csv
/// while the report still has lines to say: they would become its rows. A
/// zero's or an average's window ([`window_refused`]), the boot's own zero
/// among them, a `listen` and a `record` answer `busy` too, as no card write
/// may fall inside them (protocol.md, "Audio").
static REPORTING: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// The card's name for `probe`, beside the bus's parts and the ESC's.
const CARD_PART: &str = "card";

/// The commands only the USB console may give (protocol.md, "Commands", the
/// ones marked USB): manual motor control, `record`, the cell's `zero` and
/// `average`, and `trip`, which stops an experiment's dwell as a rule of the
/// watch would. A browser's, or a telnet console's, is answered `usb_only`.
/// `wifi defaults`, `on` and `off` are checked by the `wifi` command itself.
const USB_ONLY: [&str; 8] = ["arm", "disarm", "speed", "throttle", "record", "zero", "average", "trip"];

/// **`trip`'s argument**, for `help` and its `syntax` error: one of the
/// watch's four rules, as the experiment crate's `WatchRule` words them.
const TRIP_USAGE: &str = "rule=<watch_thrust|watch_power|watch_sound|watch_speed>";

/// **`report`'s argument**, for `help` and its `syntax` error: the
/// experiment, and nothing else -- no base, as the report reads none.
const REPORT_USAGE: &str = "id=<id>";

/// The words of `experiment_running`, the refusal of a command an
/// experiment's run does not let through: a client's, or BOOT's hold.
const EXPERIMENT_RUNNING: &str = "an experiment runs, and owns the card, the flash and the screen until its end";

/// **The command BOOT's 5 s hold is**, and who sent it as an experiment's
/// events.csv names it, beside `usb` and `browser3`.
const BOOT_COMMAND: &str = "wifi defaults";
const BOOT_BUTTON: &str = "boot_button";

/// How often the browsers' sessions are looked at: their `client` events,
/// the liveness rule and `link_full`.
const BROWSERS_EVERY_US: i64 = 100_000;

/// **How often an experiment's clients are judged for its heartbeat**
/// (protocol.md, "Limits": the last live client lost): every 20 ms, a small
/// share of the shortest liveness timeout, `heartbeat_usb_ms`' 100 ms, and
/// "at once" for a connection that closes.
const CLIENTS_EVERY_US: i64 = 20_000;

/// **Who sent the line being run**: the USB console, or a browser on the
/// WebSocket, by its session (web.rs).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Asker {
    Usb,
    Browser(ClientId),
}

impl Asker {
    /// Its name in the lines, as `stop`'s value and `clients` print it:
    /// `usb`, `browser3`.
    fn name(&self) -> String {
        match self {
            Asker::Usb => "usb".to_string(),
            Asker::Browser(client) => client.name(),
        }
    }

    /// Its replies' recipients: this client alone.
    fn recipients(&self) -> Recipients {
        match self {
            Asker::Usb => Recipients::USB,
            Asker::Browser(client) => Recipients::browser(*client),
        }
    }
}

/// Which periodic lines a client asked for with `show`; none at first.
#[derive(Clone, Copy, Default, PartialEq)]
struct Show {
    telemetry: bool,
    status: bool,
}

/// A browser the console knows: its session, and its `show`.
struct Browser {
    client: ClientId,
    show: Show,
}

/// **A client an experiment's heartbeat counts** (protocol.md, the Liveness
/// row): the USB console, or a network client's session, a browser's or a
/// telnet console's.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Client {
    Usb,
    Session(ClientId),
}

/// **An experiment's clients as last judged**, for its heartbeat: whether a
/// judgement has begun for the run that goes now, the clients live then, when
/// the next is due, and whether every live one is past half its timeout.
struct Clients {
    judging: bool,
    live: Vec<Client>,
    next_us: i64,
    late: bool,
}

/// The flags a line gathers over its interval (protocol.md, the flags row).
#[derive(Default, Clone, Copy)]
struct Flags {
    /// The running experiment's up leg turned by the range rule, or by the
    /// power rule; its watch armed, in a dwell (the experiment crate's
    /// `RunStatus` flags, sequencer.rs).
    in_range: bool,
    near_power: bool,
    watch_armed: bool,
    throttle_limited: bool,
    above_9v: bool,
    near_speed_cap: bool,
    heartbeat_late: bool,
    /// No cell sample for 300 ms, from a cell seen since boot.
    hx711_late: bool,
    /// A cell sample replaced before it was read.
    lost_sample: bool,
    /// Vibration samples missed.
    vibration_lost: bool,
    i2c_error: bool,
    /// Frames lost on a microphone's bus (protocol.md, the flags row).
    audio_overrun: bool,
    /// The running experiment is a dry run: the status line's alone, as
    /// telemetry stays wholly real (the experiment crate's `dry_run`).
    dry_run: bool,
}

impl Flags {
    fn merge(&mut self, other: Flags) {
        self.in_range |= other.in_range;
        self.near_power |= other.near_power;
        self.watch_armed |= other.watch_armed;
        self.throttle_limited |= other.throttle_limited;
        self.above_9v |= other.above_9v;
        self.near_speed_cap |= other.near_speed_cap;
        self.heartbeat_late |= other.heartbeat_late;
        self.hx711_late |= other.hx711_late;
        self.lost_sample |= other.lost_sample;
        self.vibration_lost |= other.vibration_lost;
        self.i2c_error |= other.i2c_error;
        self.audio_overrun |= other.audio_overrun;
        self.dry_run |= other.dry_run;
    }

    /// Each flag with the experiment crate's word for it, in its order.
    fn named(&self) -> [(bool, Flag); 13] {
        [
            (self.in_range, Flag::InRange),
            (self.near_power, Flag::NearPower),
            (self.watch_armed, Flag::WatchArmed),
            (self.throttle_limited, Flag::ThrottleLimited),
            (self.above_9v, Flag::Above9v),
            (self.near_speed_cap, Flag::NearSpeedCap),
            (self.heartbeat_late, Flag::HeartbeatLate),
            (self.hx711_late, Flag::Hx711Late),
            (self.lost_sample, Flag::LostSample),
            (self.vibration_lost, Flag::VibrationLost),
            (self.i2c_error, Flag::I2cError),
            (self.audio_overrun, Flag::AudioOverrun),
            (self.dry_run, Flag::DryRun),
        ]
    }

    /// **The flags as the experiment crate keeps them**, for the telemetry
    /// record, which prints them in the same words and order.
    fn crate_flags(&self) -> experiment::Flags {
        let mut flags = experiment::Flags::none();
        for (set, flag) in self.named() {
            if set {
                flags.insert(flag);
            }
        }
        flags
    }

    /// The words, separated by commas, or `-` for none.
    fn words(&self) -> String {
        self.crate_flags().line_words()
    }
}

/// **What the card's boot job found**: the device's config.json, `None`
/// without a card, and the experiment a reset interrupted, if one was
/// (journal.rs, `recover`). A later `card mount` reads config.json alone.
struct BootRead {
    loaded: Option<config::Loaded>,
    recovered: Option<journal::Recovered>,
}

/// **config.json as a card job wrote it**, a `config set`'s or a `save`'s,
/// for the main loop to make its copy ([`Stand::take_written`]); and the reply
/// a `config set` gives once that copy holds the member. A job whose write
/// failed sends none: it has given its error already.
struct Written {
    config: Config,
    set: Option<SetReply>,
}

/// **`ok config set`**, given by the main loop once its copy holds the member:
/// to the client that asked, with the member's name and its value as the file
/// now holds it, one word for a line.
struct SetReply {
    asker: Recipients,
    name: String,
    value: String,
}

/// **Whose fallbacks a change of the board's copy says**, as `config` warnings:
/// every reader's when the file is read; the one reader a member set belongs to;
/// none after a `save`, which adds only defaults and changes no member there.
enum Said {
    All,
    Member(String),
    Nothing,
}

impl Said {
    /// Whether the microphones' buses say why they fall back.
    fn buses(&self) -> bool {
        match self {
            Said::All => true,
            Said::Member(name) => name.starts_with("microphone_buses."),
            Said::Nothing => false,
        }
    }

    /// Whether the microphones' offsets say which they cannot take.
    fn offsets(&self) -> bool {
        match self {
            Said::All => true,
            Said::Member(name) => name.starts_with("calibration.microphone_offsets_db."),
            Said::Nothing => false,
        }
    }

    /// Whether the vibration sensor's axes say why they fall back.
    fn axes(&self) -> bool {
        match self {
            Said::All => true,
            Said::Member(name) => name == "stand.vibration_axes",
            Said::Nothing => false,
        }
    }

    /// Whether the room sensor's temperature offset `name`, one of config.rs's
    /// three, says why it falls back to 0 °C.
    fn temperature_offset(&self, name: &str) -> bool {
        match self {
            Said::All => true,
            Said::Member(member) => member == name,
            Said::Nothing => false,
        }
    }
}

/// One status interval's means and flags, as its line prints them.
#[derive(Clone, Copy, Default)]
struct StatusValues {
    current_ma: Option<i64>,
    power_mw: Option<i64>,
    rpm: Option<i64>,
    /// The mean thrust of the interval's cell samples, in g.
    thrust_g: Option<f32>,
    flags: Flags,
}

/// **Which command a probe answers**: `probe [part]`, or `sensor
/// command=probe [name=<part>]`, whose lines are the same but for the reply's
/// first words, `ok sensor command=probe`, which a page matches its command by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ProbeAsked {
    Probe,
    Sensor,
}

impl ProbeAsked {
    /// The command word its `ok` and its errors name.
    fn word(self) -> &'static str {
        match self {
            ProbeAsked::Probe => "probe",
            ProbeAsked::Sensor => "sensor",
        }
    }

    /// Its `ok` line, with the count of problems.
    fn ok(self, problems: u32) {
        match self {
            ProbeAsked::Probe => lines::ok("probe", &format!("problems={problems}")),
            ProbeAsked::Sensor => lines::ok("sensor", &format!("command=probe problems={problems}")),
        }
    }
}

/// A `probe` waiting for the bus's thread, and for the card's when the card
/// was asked.
struct ProbeWaiting {
    /// Who asked: the answer goes to that client, as the command it sent.
    asker: Asker,
    asked: ProbeAsked,
    answers: Receiver<Vec<ProbeAnswer>>,
    /// The bus's answers, kept once they are in.
    bus_answers: Option<Vec<ProbeAnswer>>,
    /// The ESC's parts, answered here when the probe was asked.
    esc_answers: Vec<ProbeAnswer>,
    /// The channel the card's answer comes on, when the card was asked, and
    /// the answer once it is in.
    card: Option<Receiver<Option<String>>>,
    card_answer: Option<Option<String>>,
    /// The microphones' parts asked while their buses were not judged: they
    /// are answered once the buses have run long enough, at this moment.
    microphones: Vec<&'static str>,
    microphones_due_us: i64,
    asked_us: i64,
}

/// **A `listen` waiting for its 2.5 s** ([`LISTEN_US`]): the microphones' buses
/// run meanwhile, the screen still and the card held against downloads.
struct ListenWaiting {
    /// Who asked: the answer goes to that client.
    asker: Asker,
    /// When it is answered, µs since boot.
    due_us: i64,
}

/// **`sensor command=get`s waiting for one AHT20 read** (sensors.rs,
/// `Request::ReadAht20`): every client that asked while it measures, with the
/// part it named, answered together once the read is published, or once 2 s
/// have passed without it.
struct SensorWaiting {
    askers: Vec<(Asker, Option<String>)>,
    answer: Receiver<Option<String>>,
    asked_us: i64,
}

/// A `scan` waiting for the bus's thread.
struct ScanWaiting {
    /// Who asked: the answer goes to that client.
    asker: Asker,
    addresses: Receiver<Vec<u8>>,
    asked_us: i64,
}

/// Everything the console and the main loop share: the commands' context.
pub struct Stand {
    pub parameters: Parameters,
    pub motor: Motor,
    probes: Sender<Request>,
    probe_waiting: Option<ProbeWaiting>,
    /// Until when a probe keeps the microphones' buses running, µs since
    /// boot: they run only while something needs them (microphone.rs).
    probe_listen_until_us: i64,
    /// A `listen` running, its buses wanted until it is answered.
    listen_waiting: Option<ListenWaiting>,
    /// **The last `listen` answered**: when, µs since boot, and each
    /// position's level in [`recorder::POSITIONS`]' order, `None` for its `-`.
    /// An experiment started within 15 minutes keeps it in its config.json
    /// (sequencer.rs, Start).
    last_listen: Option<(i64, [Option<f32>; 3])>,
    scan_waiting: Option<ScanWaiting>,
    /// `sensor command=get`s waiting for the AHT20's read.
    sensor_waiting: Option<SensorWaiting>,
    /// **The last telemetry line's tower values, and when it was built**:
    /// `sensor`'s wake pressure, each axis's acceleration and the vibration,
    /// kept as the line computed them, a copy of a few numbers a line.
    last_line: Option<(i64, LineValues)>,
    /// The microphones' handles, `record`'s recordings and their files.
    recorder: Recorder,
    /// Whether a recording holds the card against downloads (web.rs, "the
    /// card"): one hold per recording, given back once the recorder is idle.
    recording_holds_card: bool,
    /// The load cell: its zero, `zero` and `average`, thrust ([`cell`]).
    cell: Cell,
    /// Whether a zero's or an average's window holds the card against
    /// downloads, as a recording does: given back when the window ends.
    window_holds_card: bool,
    /// The wake's and the vibration's sums at the last telemetry line.
    tower_line: LineSums,
    /// The vibration samples lost, as the last pass saw them.
    vibration_lost_seen: u64,
    /// Who sent the line being run; the USB console between lines.
    asker: Asker,
    /// The USB console's `show`, and each browser's, with the browsers on
    /// the WebSocket as last looked at.
    usb_show: Show,
    browsers: Vec<Browser>,
    next_browsers_us: i64,
    /// Whether a client has made contact since boot: a line on the USB
    /// console, or a page's `hello`. Until then the screen shows the codes.
    contacted: bool,
    /// The Wi-Fi's thread (wifi.rs), once [`Stand::new`] has started it.
    wifi: Option<Wifi>,
    /// An experiment's clients, judged for its heartbeat ([`Stand::heartbeat`]).
    clients: Clients,
    /// When the console last sent a line; its longest silence; when it first spoke.
    console_line_us: i64,
    console_longest_gap_ms: i64,
    console_since_us: Option<i64>,
    /// The wall clock: Unix milliseconds at boot, and the minutes east of UTC.
    wall: Option<(i64, i32)>,
    /// **The `time` line in force**, as an experiment's config.json dates it:
    /// when it arrived, its wall time and offset, and who sent it.
    clock: Option<Clock>,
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
    /// The DShot line's count of frames its lapsed lease turned to zero throttle, as the last
    /// second found it, for `lease_lapsed`.
    lapsed_seen: u32,
    restart_at_us: Option<i64>,
    /// When the next picture is due, and until when the test bars stay.
    next_screen_us: i64,
    screen_test_until_us: Option<i64>,
    /// **The BOOT button**, pinmap.rs's `BOOT_BUTTON` as an input with its
    /// own pull-up on, once [`Stand::start_boot_button`] has made it; `None`
    /// when it could not be had.
    boot_button: Option<PinDriver<'static, Input>>,
    /// Its hold, as the looks at it have found it (boot_button.rs); what the
    /// screen last showed of it, which draws again at once when that
    /// changes; and what came of the last hold that reached its 5 s.
    boot_hold: Hold,
    boot_showing: Option<Showing>,
    boot_outcome: Option<BootHeld>,
    /// **The watch on the PD trigger's switches**: a change of the supply
    /// between two levels at rest puts their map on the screen, until 30 s
    /// after the last (crates/experiment's supply.rs).
    switch_watch: SwitchWatch,
    /// The card's thread, where every card job runs; `None` if it did not start.
    card_jobs: Option<card::Jobs>,
    /// The card as its thread last published it, and the publication's count.
    card: card::Status,
    card_changes_seen: u32,
    /// The state the last `card` line gave: another line when it changes.
    card_state_said: Option<card::State>,
    /// Whether `card_low` has been said for this stretch under 1 GB free.
    card_low_warned: bool,
    /// **The board's copy of the device's config.json**: as read at boot or at
    /// a mount, and as each `config set` and `save` wrote it since, for
    /// `kv_source`, the charger's currents, the members the board reads itself
    /// ([`Stand::use_config`]), the `config` list and every experiment's
    /// config.json; empty without one.
    config: Config,
    /// Whether config.json was read at boot, for the screen's check.
    config_read: bool,
    /// The boot job's reading of config.json, until it comes; `None` in it
    /// means no card.
    config_waiting: Option<Receiver<BootRead>>,
    /// Whether the mounted card's config.json has been read since its mount,
    /// whatever it held: `save` waits for it, so it can never write the
    /// built-in defaults over a file it has not read.
    config_settled: bool,
    /// The kept parameters a client has `set` since boot: config.json read
    /// late does not undo them.
    set_since_boot: Vec<String>,
    /// **The writes of config.json under way** on the card's thread, a `config
    /// set`'s or a `save`'s, oldest first: each answers on its own channel
    /// ([`Stand::take_written`]). Start waits for none to be left, so that an
    /// experiment's config.json copies the file as the card holds it.
    config_writes: Vec<Receiver<Written>>,
    /// `restart` answered, waiting for the recorder and the card's jobs.
    restart_pending: bool,
    /// **The board's health** (health.rs): read once a second in [`Stand::pass`],
    /// its last record the status line's end.
    health: Health,
    /// **When the heap's low-water marks were last reset**, µs since boot: 0
    /// until a `memory command=reset` (memory.rs), which the health's least free and
    /// `memory`'s count from.
    memory_least_since_us: i64,
    /// The experiment: its draft and the `experiment` commands (sequencer.rs).
    /// The experiment's setup and run, on the heap: about 7.4 KB, which built on the main
    /// task's stack with the rest of the Stand overflowed its 16 KB at boot. `Box` puts the value
    /// on the heap; calls reach it through the box as they would the value itself.
    sequencer: Box<Sequencer>,
}

impl Stand {
    /// **The Stand, with every device** as drivers::setup started it -- the
    /// internal bus's owner, the card's thread, the microphones, the vibration
    /// sensor's handle, `None` for one that did not start, and the modem --
    /// and the boot line, with the moment it was printed, for an interrupted
    /// experiment's events.csv.
    ///
    /// **Then the two devices that come after it**, in this order: the BOOT
    /// button, which the Stand reads on every pass, and the Wi-Fi, after the
    /// card's boot job below, so that the C6's start is the card thread's next
    /// job and cannot fall inside a card transfer (wifi.rs). main.rs hands
    /// `devices` over whole and names none of its fields, so a device added or
    /// dropped changes drivers/mod.rs and this function, never main.rs.
    pub fn new(devices: Devices, boot_line: (i64, String)) -> Stand {
        // `let Devices { ... } = devices;` takes the struct apart, each field
        // moved into a variable of its own name.
        let Devices { probes, card_jobs, microphones, vibration, modem } = devices;
        // A second way into the card's thread, for the Wi-Fi: `Jobs` is a
        // channel's sender, and a clone is a second sender to the same thread.
        let wifi_card_jobs = card_jobs.clone();
        // The boot job: the card's thread runs it as soon as its mount has
        // ended, and the answer is taken in a pass (Stand::take_config). It
        // reads config.json, then recovers the one experiment a reset
        // interrupted, if any (journal.rs): before the Wi-Fi's start, which
        // is that thread's next job, and in one folder alone.
        let config_waiting = match card_jobs.as_ref() {
            Some(jobs) => {
                let (reply, waiting) = channels::channel();
                let sent = jobs.send(move |card| {
                    let loaded = read_config(card);
                    let recovered = match loaded.is_some() {
                        true => journal::recover(card, &boot_line),
                        false => None,
                    };
                    // The main loop may have stopped listening: nothing to do then.
                    let _ = reply.send(BootRead { loaded, recovered });
                });
                match sent {
                    true => Some(waiting),
                    false => None,
                }
            }
            None => None,
        };
        let mut stand = Stand {
            parameters: Parameters::new(),
            recorder: Recorder::new(microphones, vibration),
            recording_holds_card: false,
            cell: Cell::new(),
            window_holds_card: false,
            tower_line: LineSums::new(),
            vibration_lost_seen: 0,
            motor: Motor::new(),
            probes,
            probe_waiting: None,
            probe_listen_until_us: 0,
            listen_waiting: None,
            last_listen: None,
            scan_waiting: None,
            sensor_waiting: None,
            last_line: None,
            asker: Asker::Usb,
            usb_show: Show::default(),
            browsers: Vec::new(),
            next_browsers_us: 0,
            contacted: false,
            wifi: None,
            clients: Clients { judging: false, live: Vec::new(), next_us: 0, late: false },
            console_line_us: 0,
            console_longest_gap_ms: 0,
            console_since_us: None,
            wall: None,
            clock: None,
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
            lapsed_seen: 0,
            restart_at_us: None,
            next_screen_us: 0,
            screen_test_until_us: None,
            boot_button: None,
            boot_hold: Hold::new(),
            boot_showing: None,
            boot_outcome: None,
            switch_watch: SwitchWatch::new(),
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
            config_writes: Vec::new(),
            restart_pending: false,
            // The chip's temperature sensor installed now, at boot, and read once, so that its
            // settling never falls in a run (health.rs).
            health: Health::start(),
            memory_least_since_us: 0,
            sequencer: Box::new(Sequencer::new()),
        };
        stand.start_boot_button();
        // The Wi-Fi's thread: `wifi on` and `wifi off` go to it; `None` when
        // it did not start, which wifi.rs has said: USB only then.
        stand.wifi = wifi::spawn(modem, wifi_card_jobs);
        stand
    }

    /// **The BOOT button** (pinmap.md): pinmap.rs's `BOOT_BUTTON`, looked at
    /// from the next pass on for its 5 s hold, which is `wifi defaults`. An
    /// input with its own pull-up on and nothing else, as the board's R24 is
    /// not fitted: no output and no pull-down, which could set its strapping,
    /// read at a reset, to the download mode. With no pin, or a pin refused,
    /// a `boot` warning says so, and `wifi defaults` over USB alone brings the
    /// defaults back.
    fn start_boot_button(&mut self) {
        // SAFETY: BOOT_BUTTON is the console's alone, made once, here, which
        // only Stand::new calls (pinmap.rs, "Pins made from their numbers").
        let pin = match unsafe { pinmap::take(pinmap::BOOT_BUTTON, "BOOT_BUTTON") } {
            Ok(pin) => pin,
            Err(unwired) => {
                lines::warning("boot", &format!("{unwired}: wifi defaults over USB alone brings the defaults back"));
                return;
            }
        };
        match PinDriver::input(pin, Pull::Up) {
            Ok(button) => self.boot_button = Some(button),
            Err(error) => {
                let button = pinmap::gpio_words(pinmap::BOOT_BUTTON);
                lines::warning("boot", &format!("{button}, the BOOT button, not read ({error}): wifi defaults over USB alone brings the defaults back"));
            }
        }
    }

    /// A line from the USB console.
    pub fn line(&mut self, line: &str) {
        self.line_from(Asker::Usb, line);
    }

    /// A line from a browser, taken from the web server's queue (web.rs).
    pub fn browser_line(&mut self, client: ClientId, line: &str) {
        self.line_from(Asker::Browser(client), line);
    }

    /// **A line from a client**: run with every line it prints going to that
    /// client (lines.rs), the broadcast words aside.
    fn line_from(&mut self, asker: Asker, line: &str) {
        let now = lines::now_us();
        // The USB console's liveness is its lines; a browser's is what
        // web.rs hears from it, its pongs above all.
        if asker == Asker::Usb {
            if let Some(since) = self.console_since_us {
                self.console_longest_gap_ms = self.console_longest_gap_ms.max((now - self.console_line_us) / 1000);
                let _ = since;
            } else {
                self.console_since_us = Some(now);
            }
            self.console_line_us = now;
        }
        let word = line.split_whitespace().next().unwrap_or("");
        if word.is_empty() {
            return;
        }
        // A browser whose session opened since the last look: its `client`
        // event first, and its `show` known from now on.
        if let Asker::Browser(client) = asker {
            if !self.browsers.iter().any(|browser| browser.client == client) {
                self.next_browsers_us = 0;
                self.watch_browsers(now);
            }
        }
        // Contact (protocol.md, "The screen"): any line on the USB console,
        // a page's `hello` on the WebSocket.
        match asker {
            Asker::Usb => self.contacted = true,
            Asker::Browser(_) if word == "hello" => self.contacted = true,
            Asker::Browser(_) => {}
        }
        // In an experiment, the command is a row of its events.csv, before
        // any line it answers with (lines.rs, the tap).
        if lines::tapping() {
            lines::tap_command(&asker.name(), line);
        }
        self.asker = asker;
        lines::to(asker.recipients(), || self.run_line(word, line));
        self.asker = Asker::Usb;
        // A window or a Start this command began holds the AHT20 from now, and a Start has the
        // bus's owner measure it for the run.
        publish_aht20_hold(self);
    }

    /// Run one line through garden's table, with `help` and an unknown word
    /// answered in this protocol's words.
    fn run_line(&mut self, word: &str, line: &str) {
        if word == "help" {
            for entry in COMMANDS.iter() {
                let text = match entry.usage.is_empty() {
                    true => entry.word.to_string(),
                    false => format!("{} {}", entry.word, entry.usage),
                };
                lines::say!("item command text={text}");
            }
            lines::ok("help", "");
            return;
        }
        // Manual motor control, recording and `trip`: the USB console's alone
        // (protocol.md, "Clients"). Asked before the experiment's own gate
        // below, so that a browser's manual control or recording is answered
        // `usb_only` in an experiment too, never `experiment_running`; `trip`,
        // which that gate lets through, is `usb_only` from a browser in either
        // order.
        if matches!(self.asker, Asker::Browser(_)) && USB_ONLY.contains(&word) {
            lines::error(word, "usb_only", "the USB console's alone");
            return;
        }
        if self.sequencer.running() && refused_in_an_experiment(word, line) {
            lines::error(word, "experiment_running", EXPERIMENT_RUNNING);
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
        // Whose silence stops the motor: the USB console's under manual
        // control, the last live client's in an experiment.
        let heartbeat = self.heartbeat(now);
        // The load cell's newest result and the vibration's lost samples.
        let (cell_sample, cell_count, vibration_lost) = {
            let shared = readings::lock();
            (shared.cell, shared.cell_count, shared.vibration.lost)
        };
        // The ceiling's newest 0.5 s, for the motor's vibration ceiling. Reading it takes over
        // every vibration block the tower's thread has closed since the last pass and works out
        // their levels here, so it comes before the shared readings are locked: the tower's
        // thread takes that lock for every sample, and must never wait for this arithmetic
        // (tower::ceiling_window).
        let vibration = tower::ceiling_window();
        let (inputs, supply_second, room_i2c_error, esc, esc_count, esc_bad) = {
            let mut shared = readings::lock();
            let inputs = Inputs {
                now_us: now,
                ina226: shared.ina226,
                ina226_count: shared.ina226_count,
                supply_mv: shared.supply_mv(now),
                heartbeat,
                thrust: cell_thrust(&self.cell, cell_sample, cell_count, &self.parameters),
                propeller_g: propeller_g(&self.cell, &self.parameters),
                vibration,
            };
            let i2c_error = core::mem::take(&mut shared.i2c_error);
            // The supply's last second, its mean and its lowest: the switches' watch and an
            // experiment's guard read it, a reading under 4 V the supply's going.
            let supply_second = shared.supply_second(now);
            (inputs, supply_second, i2c_error, shared.esc, shared.esc_count, shared.esc_bad)
        };
        self.motor.pass(&mut self.parameters, &inputs);
        // The trigger's switches: the supply's last second, judged only at
        // rest, the motor disarmed (crates/experiment's supply.rs). What it
        // decides is drawn by `screen` below.
        self.switch_watch.observe(now, supply_second, self.motor.armed());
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
            // The board's health over the second: counters and a register read, a few
            // microseconds, kept for the status line and given to the experiment's health.csv,
            // which writes it with its other rows, never inside a window (journal.rs). Timed by
            // its own read of the clock, not `now`: the load's second runs from one read of the
            // idle task's counter to the next (health.rs).
            let health = self.health.read();
            self.sequencer.health(&health);
        }

        // The flags of this pass, into both lines' intervals.
        let rpm = Motor::rpm(&self.parameters);
        let mut flags = Flags {
            in_range: false,
            near_power: false,
            watch_armed: false,
            throttle_limited: self.motor.throttle_limited,
            // From the voltage held at rest above 9.9 V, near a setting or not
            // (the crate's `supply::above_9v`).
            above_9v: supply::above_9v(self.motor.rest_mv),
            near_speed_cap: self.parameters.speed_cap_rpm > 0
                && rpm.is_some_and(|rpm| rpm > 0.95 * self.parameters.speed_cap_rpm as f32),
            heartbeat_late: false,
            hx711_late: false,
            lost_sample: false,
            vibration_lost: false,
            i2c_error: room_i2c_error,
            audio_overrun: false,
            dry_run: false,
        };
        // Past half the liveness timeout (protocol.md, the flags row): the
        // USB console's while it controls an armed motor; in an experiment,
        // every live client's, as judged for its heartbeat.
        match heartbeat {
            Heartbeat::Console { last_line_us } if self.motor.armed() => {
                let silent_ms = (now - last_line_us) / 1000;
                flags.heartbeat_late = silent_ms > self.parameters.heartbeat_usb_ms as i64 / 2;
            }
            Heartbeat::Console { .. } => {}
            Heartbeat::Experiment { .. } => flags.heartbeat_late = self.clients.late,
        }
        // The boot's zero is for a stand left at rest since boot: the motor
        // armed first, it is given up, as a disarmed propeller may still be
        // coasting when its window would open (Cell::skip_boot_zero).
        if self.motor.armed() {
            self.cell.skip_boot_zero();
        }
        // The load cell: a new result into a zero's or an average's window,
        // a window that has ended with its line and reply, `hx711_late`, and
        // whether the boot's zero is due.
        let cell_flags = self.cell.pass(now, cell_sample, cell_count, &self.parameters);
        flags.hx711_late = cell_flags.late;
        flags.lost_sample = cell_flags.lost;
        // The card back to downloads once the window has ended, as a
        // recording gives it back below.
        if self.window_holds_card && !self.cell.averaging() {
            web::release_card();
            self.window_holds_card = false;
        }
        // The boot's zero, as soon as nothing would disturb it: the card's
        // boot job done, no recording, no download, the ESC disarmed. A
        // refusal needs no answer, as nobody asked: the next pass asks
        // again, so `let _` lets the `Result` go.
        if cell_flags.boot_zero_due {
            let _ = begin_window(self, cell::Kind::BootZero, cell::BOOT_ZERO_MS, now);
        }
        // Vibration samples lost since the last pass.
        flags.vibration_lost = vibration_lost != self.vibration_lost_seen;
        self.vibration_lost_seen = vibration_lost;
        // The run's own flags: the leg turned by the range or the power rule,
        // the watch armed (sequencer.rs).
        let run_flags = self.sequencer.flags();
        flags.in_range = run_flags.contains(Flag::InRange);
        flags.near_power = run_flags.contains(Flag::NearPower);
        flags.watch_armed = run_flags.contains(Flag::WatchArmed);
        self.telemetry_flags.merge(flags);
        self.status_flags.merge(flags);
        // The status line's alone: telemetry stays wholly real in a dry run.
        self.status_flags.dry_run |= run_flags.contains(Flag::DryRun);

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

        // Once a telemetry period, on a fixed grid: ask the ESC for a packet,
        // and the line. The tower's thread lays the wake's reads on the same
        // grid, a whole number to a line (tower.rs, "The wake probe"); a pass
        // a whole period late starts the grid again from now.
        if now >= self.next_telemetry_us {
            let period = self.parameters.telemetry_period_ms as i64 * 1000;
            self.next_telemetry_us = match now - self.next_telemetry_us >= period {
                true => now + period,
                false => self.next_telemetry_us + period,
            };
            tower::telemetry_grid(self.next_telemetry_us, period);
            LINE.telemetry_request.store(true, Ordering::Release);
            self.telemetry_record(now, &inputs, esc, esc_count);
        }
        // The status interval closes every period, shown or not, so that
        // `status` reports a whole period, never everything since boot.
        if self.parameters.status_period_ms > 0 && now >= self.next_status_us {
            self.next_status_us = now + self.parameters.status_period_ms as i64 * 1000;
            let values = self.close_status_interval();
            self.last_status = Some(values);
            // To each client whose `show` asked for it.
            let showing = self.showing(|show| show.status);
            if !showing.nobody() {
                lines::to(showing, || self.status_line(now, &inputs, esc, values));
            }
        }

        self.watch_card();
        // A write's copy before a mount's read: the card's thread ran the write
        // first, and a later write waits for the read (`config set`, `save`).
        self.take_written();
        self.take_config();
        // The experiment (sequencer.rs): a `set ... copy_points=yes` or a
        // Start answered once the card's thread has done its part, a base's
        // conditions taken once read there, the run's step, its rows to the
        // card. It is lent what it drives and reads, each a field of its own,
        // so that the borrows do not overlap.
        // The room's air and the AHT20's last reading under one lock, let go at the block's end.
        let (room, aht20, aht20_reads) = {
            let shared = readings::lock();
            (shared.room, shared.aht20, shared.aht20_reads)
        };
        let rest_mv = self.motor.rest_mv;
        let mut live = sequencer::Live {
            recorder: &mut self.recorder,
            card_jobs: self.card_jobs.as_ref(),
            // The motor, through the one handle an experiment is lent: the
            // sequencer never holds the Motor itself (motor.rs, "Who may turn
            // the motor").
            motor: RunControl::new(&mut self.motor, &mut self.parameters, &inputs),
            config: &self.config,
            supply_mv: inputs.supply_mv,
            supply_second,
            room,
            aht20,
            aht20_reads,
            rest_mv,
        };
        self.sequencer.pass(now, &mut live);
        // A page of the run's changed: drawn at once, not at the next period.
        if self.sequencer.take_redraw() {
            self.next_screen_us = now;
        }
        self.recorder.pass(now, self.card_jobs.as_ref());
        // The microphones' buses run while an experiment runs, `record` or a
        // recording buffer needs them, a probe listens, or a `listen` waits
        // for its answer (microphone.rs). A probe still waiting for its
        // microphones keeps them running past its listen, until answer_probe
        // below has read them: stopped first, they would answer "not
        // running"; a `listen` likewise until answer_listen has read its
        // levels. `is_some_and` asks a question of the value inside an Option,
        // false when there is none.
        let probe_waiting_for_microphones =
            self.probe_waiting.as_ref().is_some_and(|waiting| !waiting.microphones.is_empty());
        let microphones_needed = self.sequencer.running()
            || self.recorder.needs_microphones()
            || now < self.probe_listen_until_us
            || probe_waiting_for_microphones
            || self.listen_waiting.is_some();
        microphone::want(microphones_needed);
        // The card back to downloads once the recorder has done with it
        // (`record` holds it: web.rs, "the card"). Given back once: each hold
        // is one count in web.rs's claim.
        if self.recording_holds_card && self.recorder.idle() {
            web::release_card();
            self.recording_holds_card = false;
        }
        self.answer_probe(now);
        self.answer_listen(now);
        self.answer_scan(now);
        self.answer_sensor(now);
        // The windows this pass began or ended, the boot's zero among them, and a run's start or
        // end: the AHT20's hold as they leave it.
        publish_aht20_hold(self);
        self.watch_browsers(now);
        // What the tower's thread had to say, which it never prints itself.
        tower::take_warnings();
        // BOOT before the screen, so that a press, a second of its count or
        // what came of it is drawn in this pass.
        self.watch_boot_button(now);
        self.screen(now, &inputs);

        // A restart waiting: once the recorder is idle and no listen runs,
        // sent as the card's last job, so every job queued before it has
        // closed its files. A listen asked before the restart, at most 2.5 s
        // before, is answered first: `listen` refuses one after it.
        if self.restart_pending && self.restart_at_us.is_none() && self.recorder.idle() && self.listen_waiting.is_none() {
            let now = lines::now_us();
            match self.card_jobs.as_ref() {
                Some(jobs) => {
                    let sent = jobs.send(|card| {
                        // The volume is torn down under nobody: a download
                        // still reading is waited for, at most 10 s, and the
                        // restart goes ahead after that whatever it reads.
                        let mut waited_ms = 0;
                        while !web::hold_card() && waited_ms < 10_000 {
                            std::thread::sleep(std::time::Duration::from_millis(100));
                            waited_ms += 100;
                        }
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
    /// (the display's thread sends only the bands that changed); BOOT's hold
    /// over them all while it shows.
    fn screen(&mut self, now: i64, inputs: &Inputs) {
        if now < self.next_screen_us {
            return;
        }
        let period = self.parameters.status_period_ms.max(100) as i64 * 1000;
        self.next_screen_us = now + period;
        // Nothing drawn while a recording, a zero, an average or a listen
        // runs (protocol.md, "The screen"), BOOT's hold included: it counts
        // on, and what came of it is said and shown once they are over, if
        // it still shows.
        if self.recorder.recording() || self.cell.averaging() || self.listen_waiting.is_some() {
            display::show(Shown::Quiet);
            return;
        }
        // The experiment's own page while it has one (sequencer.rs): quiet
        // through a zero, the recording page before a window, the run page,
        // the stopped page. The run page's measured part is this interval's.
        if let Some(mut shown) = self.sequencer.shown(now) {
            // **BOOT's hold covers the run page and the stopped page, never
            // the recording page or a quiet stretch.** The recording page is
            // drawn before its window and left on the glass through it, the
            // window opening once it is there, and nothing is drawn inside a
            // window or a zero (display.rs): a hold then counts on unseen.
            if matches!(shown, Shown::Run(_) | Shown::Stopped(_)) {
                if let Some(boot) = self.boot_page() {
                    display::show(boot);
                    return;
                }
            }
            if let Shown::Run(run) = &mut shown {
                let values = self.last_status.unwrap_or_default();
                run.power_w = match values.power_mw {
                    Some(milliwatts) => Some(milliwatts as f32 / 1000.0),
                    None => None,
                };
                run.current_ma = match values.current_ma {
                    Some(milliamperes) => Some(milliamperes as f32),
                    None => None,
                };
                // The ESC's temperature from a packet of the last second only.
                let esc = readings::lock().esc;
                run.esc_temperature_c = match esc {
                    Some(packet) if now - packet.time_us <= 1_000_000 => Some(packet.temperature_c as f32),
                    _ => None,
                };
                run.rest_mv = self.motor.rest_mv;
            }
            if let Shown::Stopped(stopped) = &mut shown {
                stopped.rest_mv = self.motor.rest_mv;
            }
            display::show(shown);
            return;
        }
        // BOOT's hold over every other page: the logo, the test bars, the
        // switches, the codes and the idle screen.
        if let Some(boot) = self.boot_page() {
            display::show(boot);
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
        // The trigger's switches being set: their map in place of the codes
        // and the idle screen, until 30 s after the supply's last change
        // (protocol.md, "The screen"). The row marked is the voltage's match
        // now, and the band above 9 V the voltage now, so a switch turned
        // shows at once -- which is why the map is drawn only with the motor
        // disarmed: armed, the voltage sags under load and would mark a lower
        // setting and drop the band, so the idle screen comes back, with the
        // voltage held at rest.
        if self.switch_watch.showing(now) && !self.motor.armed() {
            let setting_v = match inputs.supply_mv {
                Some(millivolts) => matching_setting(millivolts),
                None => None,
            };
            display::show(Shown::Switches(SwitchesShown {
                supply_mv: inputs.supply_mv.map(|millivolts| millivolts.round() as u32),
                setting_v,
            }));
            return;
        }
        // The Wi-Fi as its thread last published it (wifi.rs).
        let wifi_status = wifi::status();
        let wifi_running = match &wifi_status {
            Some(status) => status.state == wifi::State::Running,
            None => false,
        };
        // The tower's two and the cell from what their threads have seen,
        // each taking its own lock, before the readings' is taken.
        let (sdp810_running, qmi8658c_running) = tower::running();
        let hx711_running = cell::running(now);
        let shared = readings::lock();
        // The boot checks, in protocol.md's order.
        let checks = vec![
            ("card", self.card.state == card::State::Mounted),
            ("config.json", self.config_read),
            ("HX711", hx711_running),
            ("INA226", shared.ina226_answering),
            ("SDP810", sdp810_running),
            ("BMP280", shared.room.pressure_pa.is_some()),
            // The SHT45 by its own reading: the room's temperature may be the BMP280's.
            ("SHT45", shared.room.sht45_temperature_c.is_some()),
            ("QMI8658C", qmi8658c_running),
            ("Wi-Fi", wifi_running),
        ];
        drop(shared);
        // The codes, from the Wi-Fi's start until a client makes contact;
        // none with the Wi-Fi off or failed (protocol.md, "The screen").
        let codes = match &wifi_status {
            Some(status) if status.state == wifi::State::Running && !self.contacted => status.codes.clone(),
            _ => None,
        };
        if let Some(codes) = codes {
            display::show(Shown::Codes(CodesShown { codes, rest_mv: self.motor.rest_mv, checks }));
            return;
        }
        let (network, address) = match &wifi_status {
            Some(status) if wifi_running => (status.name.clone(), Some(status.page_address())),
            _ => (None, None),
        };
        let clients = self.live_clients(now);
        let card_free_mb = card_free_mb(&self.card);
        // The running or last experiment, by its id.
        let last_experiment = match self.sequencer.experiment() {
            Some(id) => Some(id.to_string()),
            None => None,
        };
        display::show(Shown::Idle(IdleShown {
            supply_mv: inputs.supply_mv.map(|millivolts| millivolts.round() as u32),
            setting_v: self.motor.supply_setting_v,
            rest_mv: self.motor.rest_mv,
            weighed_mass_g: self.cell.weighed_mass_g(&self.parameters),
            card_free_mb,
            last_experiment,
            network,
            clients,
            address,
            checks,
        }));
    }

    /// **The BOOT button, at every pass** (boot_button.rs): its pin read, low
    /// while BOOT is pressed; its hold's 5 s are `wifi defaults`
    /// ([`Stand::boot_defaults`]); and the screen drawn at once whenever what
    /// it shows of the hold changes: the press, each second, the outcome, the
    /// end.
    fn watch_boot_button(&mut self, now: i64) {
        let pressed = match self.boot_button.as_ref() {
            Some(button) => button.is_low(),
            None => return,
        };
        if self.boot_hold.observe(now, pressed) {
            self.boot_outcome = Some(self.boot_defaults());
        }
        let showing = self.boot_hold.showing(now);
        if showing != self.boot_showing {
            self.boot_showing = showing;
            self.next_screen_us = now;
        }
    }

    /// **BOOT's hold as the screen shows it**, while it shows: the seconds
    /// left, then what came of them; `None` the rest of the time.
    fn boot_page(&self) -> Option<Shown> {
        // `BootHeld` and `Showing` are `Copy`: the tuple holds copies, and
        // the match looks at both at once.
        let held = match (self.boot_showing, self.boot_outcome) {
            (None, _) => return None,
            (Some(Showing::Counting(seconds_left)), _) => BootHeld::Counting { seconds_left },
            (Some(Showing::Outcome), Some(outcome)) => outcome,
            // An outcome to show before one was had: not reached, as the
            // hold's 5 s and their outcome come in the same pass.
            (Some(Showing::Outcome), None) => return None,
        };
        Some(Shown::BootHeld(BootHeldShown { held, rest_mv: self.motor.rest_mv }))
    }

    /// **BOOT's 5 s hold: `wifi defaults`**, run as the USB console's own
    /// would run (protocol.md, "Transport": the Wi-Fi settings row): refused
    /// where it would be -- in an experiment, which owns the flash, as
    /// [`Stand::run_line`] refuses it; with the motor armed, a recording or
    /// its files' writing, a zero or an average, as `wifi_switch` does -- and
    /// answered in its words to the USB console, where its reply would go. In
    /// an experiment's events.csv the command is `boot_button`'s, before its
    /// reply. Answers what the screen shows of it.
    fn boot_defaults(&mut self) -> BootHeld {
        lines::tap_command(BOOT_BUTTON, BOOT_COMMAND);
        // The closure borrows the Stand for as long as `to` runs it, and
        // answers through `to`.
        lines::to(Recipients::USB, || {
            if self.sequencer.running() && refused_in_an_experiment("wifi", BOOT_COMMAND) {
                lines::error("wifi", "experiment_running", EXPERIMENT_RUNNING);
                return BootHeld::Refused(Refusal::Experiment);
            }
            match wifi_switch(self, "defaults") {
                Ok(()) => BootHeld::Done,
                Err(code) => BootHeld::Refused(refusal_of(code)),
            }
        })
    }

    /// The live clients, for the status line and the screen: the USB console
    /// while it has spoken within `heartbeat_usb_ms`, and each browser on the
    /// WebSocket.
    fn live_clients(&self, now: i64) -> u32 {
        let usb_live = self.console_since_us.is_some()
            && (now - self.console_line_us) / 1000 <= self.parameters.heartbeat_usb_ms as i64;
        usb_live as u32 + self.browsers.len() as u32
    }

    /// **Whose silence stops the motor now** (protocol.md, "Limits", the
    /// `heartbeat` row): under manual control the USB console's, armed, after
    /// `heartbeat_usb_ms` without a line; in an experiment the last live
    /// client's, judged here every [`CLIENTS_EVERY_US`] while its run goes on
    /// -- not while it waits after a stop, nor once it is over, when nothing
    /// turns that a stop could stop; but still after a card that failed has
    /// ended a run, while its motor comes down to the start (the sequencer's
    /// `heartbeat_judged`).
    ///
    /// **A client is live** while it shows a sign of life within its
    /// liveness timeout (the Liveness row): the USB console a line within
    /// `heartbeat_usb_ms`; a browser anything heard, a pong above all, within
    /// `heartbeat_wifi_ms`; a telnet console, never pinged, until its
    /// connection closes. **The last live one lost is a stop**, once, in the
    /// judgement that finds none live after one that found some, or in the
    /// first of a run that finds none at all; its value is the ms since that
    /// client's last sign of life, 0 when its connection closed.
    fn heartbeat(&mut self, now: i64) -> Heartbeat {
        if !self.sequencer.running() {
            self.clients.judging = false;
            self.clients.late = false;
            return Heartbeat::Console { last_line_us: self.console_line_us };
        }
        if !self.sequencer.heartbeat_judged() {
            self.clients.judging = false;
            self.clients.late = false;
            return Heartbeat::Experiment { lost: None };
        }
        if self.clients.judging && now < self.clients.next_us {
            return Heartbeat::Experiment { lost: None };
        }
        self.clients.next_us = now + CLIENTS_EVERY_US;
        let sessions = web::sessions();
        let usb_limit_ms = self.parameters.heartbeat_usb_ms as i64;
        let wifi_limit_ms = self.parameters.heartbeat_wifi_ms as i64;
        let mut live = Vec::new();
        let mut late = true;
        // The USB console, once it has spoken since boot.
        if self.console_since_us.is_some() {
            let silent_ms = (now - self.console_line_us) / 1000;
            if silent_ms <= usb_limit_ms {
                live.push(Client::Usb);
                late &= silent_ms > usb_limit_ms / 2;
            }
        }
        for session in &sessions {
            if session.closing {
                continue;
            }
            let silent_ms = (now - session.last_heard_us) / 1000;
            // A telnet console is never pinged, and no browser is lost for a
            // scan's pause (watch_browsers says why).
            let telnet = session.client.kind == web::Kind::Telnet;
            if telnet || wifi::scanning() || silent_ms <= wifi_limit_ms {
                live.push(Client::Session(session.client));
                late &= !telnet && silent_ms > wifi_limit_ms / 2;
            }
        }
        self.clients.late = !live.is_empty() && late;
        let was_judging = self.clients.judging;
        self.clients.judging = true;
        // The stop's value: the ms since the last sign of life of whoever was
        // live before -- or, at a run's first judgement, of every client there
        // is -- the most recent of them; 0 for a connection that closed.
        let lost = match (live.is_empty(), was_judging, self.clients.live.is_empty()) {
            (false, _, _) => None,
            (true, false, _) => Some(self.silence_of_all(now, &sessions)),
            (true, true, false) => Some(self.silence_of(now, &self.clients.live, &sessions)),
            // None live at the last judgement either: lost then already.
            (true, true, true) => None,
        };
        self.clients.live = live;
        Heartbeat::Experiment { lost }
    }

    /// **The most recent sign of life among `clients`**, in ms ago: the USB
    /// console's last line, a session's last pong or line, 0 for a session
    /// whose connection has closed.
    fn silence_of(&self, now: i64, clients: &[Client], sessions: &[web::Session]) -> i64 {
        let mut most_recent: Option<i64> = None;
        for client in clients {
            let silent_ms = match client {
                Client::Usb => (now - self.console_line_us) / 1000,
                Client::Session(id) => match sessions.iter().find(|session| session.client == *id) {
                    Some(session) if !session.closing => (now - session.last_heard_us) / 1000,
                    // Closed, or closing: the connection is gone.
                    _ => 0,
                },
            };
            most_recent = match most_recent {
                Some(kept) if kept <= silent_ms => Some(kept),
                _ => Some(silent_ms),
            };
        }
        match most_recent {
            Some(silent_ms) => silent_ms.max(0),
            None => 0,
        }
    }

    /// **The most recent sign of life of every client there is**, for a run
    /// whose first judgement finds none live: the USB console's, if it ever
    /// spoke, and each session's.
    fn silence_of_all(&self, now: i64, sessions: &[web::Session]) -> i64 {
        let mut clients = Vec::new();
        if self.console_since_us.is_some() {
            clients.push(Client::Usb);
        }
        for session in sessions {
            clients.push(Client::Session(session.client));
        }
        self.silence_of(now, &clients, sessions)
    }

    /// The clients whose `show` asks for a periodic line: `wants` picks
    /// which, as `|show| show.telemetry`.
    fn showing(&self, wants: fn(&Show) -> bool) -> Recipients {
        let mut showing = match wants(&self.usb_show) {
            true => Recipients::USB,
            false => Recipients::NOBODY,
        };
        for browser in &self.browsers {
            if wants(&browser.show) {
                showing = showing.and_browser(browser.client);
            }
        }
        showing
    }

    /// A client's `show`; a browser not known yet has the default, none.
    fn show_of(&self, asker: Asker) -> Show {
        match asker {
            Asker::Usb => self.usb_show,
            Asker::Browser(client) => match self.browsers.iter().find(|browser| browser.client == client) {
                Some(browser) => browser.show,
                None => Show::default(),
            },
        }
    }

    /// Keep a client's `show`.
    fn set_show(&mut self, asker: Asker, show: Show) {
        match asker {
            Asker::Usb => self.usb_show = show,
            Asker::Browser(client) => {
                // Not found: its session closed while its line waited, and
                // there is nothing to keep.
                if let Some(browser) = self.browsers.iter_mut().find(|browser| browser.client == client) {
                    browser.show = show;
                }
            }
        }
    }

    /// **The browsers on the WebSocket**, looked at every 100 ms: a `client`
    /// event for each that came or went, the liveness rule, and `link_full`
    /// once for each whose lines were dropped (web.rs).
    fn watch_browsers(&mut self, now: i64) {
        if now < self.next_browsers_us {
            return;
        }
        self.next_browsers_us = now + BROWSERS_EVERY_US;
        let sessions = web::sessions();
        // New: an event, and the default `show`.
        for session in &sessions {
            if self.browsers.iter().any(|browser| browser.client == session.client) {
                continue;
            }
            self.browsers.push(Browser { client: session.client, show: Show::default() });
            client_event(&format!("{} connected from {}", session.client.name(), session.address_text()));
        }
        // Gone: an event, and their `show` forgotten. `retain` keeps the
        // entries for which the closure answers true, in order.
        let mut gone: Vec<ClientId> = Vec::new();
        self.browsers.retain(|browser| {
            let open = sessions.iter().any(|session| session.client == browser.client);
            if !open {
                gone.push(browser.client);
            }
            open
        });
        for client in gone {
            client_event(&format!("{} left", client.name()));
        }
        // Lost (protocol.md, the Liveness row): nothing heard, not even a
        // pong, for heartbeat_wifi_ms. The session is closed, and its `left`
        // event follows when it has gone. In an experiment the last live
        // client lost is a stop besides, judged by its own clock
        // (Stand::heartbeat).
        let limit_ms = self.parameters.heartbeat_wifi_ms as i64;
        for session in &sessions {
            // A telnet console has no pongs: it is lost when its connection
            // closes, and TCP's keepalive finds one that vanished. And no
            // browser is lost for the silence of a scan, which pauses the
            // network (`wifi scan`).
            if session.closing || session.client.kind == web::Kind::Telnet || wifi::scanning() {
                continue;
            }
            let silent_ms = (now - session.last_heard_us) / 1000;
            if silent_ms > limit_ms {
                client_event(&format!("{} lost: nothing heard for {silent_ms} ms", session.client.name()));
                web::close(session.client);
            }
        }
        for client in web::take_link_full() {
            lines::warning(
                "link_full",
                &format!("{}: its lines come faster than it takes them; its telemetry and status lines are dropped", client.name()),
            );
        }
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
        // Never for a pad with no pin in pinmap.rs, which the boot's warning said is not read.
        if silent && !self.telemetry_silent_warned && pinmap::ESC_TELEMETRY.is_some() {
            self.telemetry_silent_warned = true;
            let row = pinmap::row_words(pinmap::ESC_TELEMETRY);
            lines::warning("esc_telemetry_silent", &format!("no telemetry packet for 1 s: the lead on {row}, or its return"));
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
        // Frames the DShot line sent at zero throttle since the last second because its lease
        // lapsed (drivers/dshot.rs): this loop renews it by 250 ms on every pass, so a lapse
        // means two of its passes came more than 250 ms apart, the loop held between them. Said
        // here, at the second after, once the loop runs again. `wrapping_sub`: the count is a u32
        // since boot, which may wrap.
        let lapsed = LINE.lapsed.load(Ordering::Relaxed);
        let lapsed_since = lapsed.wrapping_sub(self.lapsed_seen);
        self.lapsed_seen = lapsed;
        if lapsed_since > 0 {
            lines::warning(
                "lease_lapsed",
                &format!("{lapsed_since} DShot frames at zero throttle since the last second: the main loop was held for over 250 ms"),
            );
        }
        // Frames lost on a microphone's bus since the last second.
        if self.recorder.overruns() {
            self.telemetry_flags.audio_overrun = true;
            self.status_flags.audio_overrun = true;
        }
    }

    /// **The telemetry record, every period, shown or not** (protocol.md,
    /// "Telemetry and status lines"): the experiment crate's `Telemetry`, its
    /// `sequence` counted every time, so that a gap in it is a dropped line
    /// wherever the line went. Printed with the crate's `line` to the clients
    /// whose `show` asks for it; handed to the sequencer, whose experiment
    /// writes it into telemetry.csv with the crate's `csv_row`: one record,
    /// two prints, which cannot disagree.
    fn telemetry_record(&mut self, now: i64, inputs: &Inputs, esc: Option<EscPacket>, esc_count: u32) {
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
        // The cell's newest result, once; the wake's and the vibration's
        // values over this line's period.
        let (cell_sample, cell_count, wake, vibration) = {
            let shared = readings::lock();
            (shared.cell, shared.cell_count, shared.wake, shared.vibration)
        };
        let printed_cell: Option<CellSample> = self.cell.telemetry(cell_sample, cell_count);
        let tower_values = self.tower_line.take(wake, vibration);
        // Kept for `sensor`: a copy of a few numbers, the line's own values.
        self.last_line = Some((now, tower_values));
        let speed = self.motor.control == Control::Speed && self.motor.state == State::Run;
        let electrical_rpm = match count {
            0 => None,
            count => Some(sum / count),
        };
        let (target_rpm, set_point_rpm) = match speed {
            true => (Some(self.motor.target_rpm), Some(self.motor.set_point_rpm())),
            false => (None, None),
        };
        // Each sample's fields together, or none of them.
        let (cell_time_us, cell_raw) = match printed_cell {
            Some(sample) => (Some(sample.time_us), Some(sample.raw)),
            None => (None, None),
        };
        let (ina226_time_us, ina226_bus_raw, ina226_shunt_raw) = match ina226 {
            Some(result) => (Some(result.time_us), Some(result.bus_raw), Some(result.shunt_raw)),
            None => (None, None, None),
        };
        let (esc_time_us, esc_temperature_c) = match packet {
            Some(packet) => (Some(packet.time_us), Some(packet.temperature_c)),
            None => (None, None),
        };
        self.telemetry_sequence = self.telemetry_sequence.wrapping_add(1);
        let record = Telemetry {
            sequence: self.telemetry_sequence,
            time_us: now,
            state: self.motor.state.experiment_state(),
            target_rpm,
            set_point_rpm,
            throttle: self.motor.throttle(),
            good_replies,
            bad_replies,
            electrical_rpm,
            cell_time_us,
            cell_raw,
            ina226_time_us,
            ina226_bus_raw,
            ina226_shunt_raw,
            esc_time_us,
            esc_temperature_c,
            // **Always `-`**: the ESC's own voltage and current are not
            // measurements on this stand (drivers/esc_telemetry_packet.rs),
            // and the INA226 measures both. The keys stay, so that the line's
            // format and telemetry.csv's columns do not change; `get` shows
            // what the ESC sent.
            esc_voltage_mv: None,
            esc_current_ma: None,
            wake_pa: tower_values.wake_pa,
            vibration_mg: tower_values.vibration_mg,
            // The experiment's recording in progress, the silence the first.
            recording: self.sequencer.recording(),
            flags: flags.crate_flags(),
        };
        // To each client whose `show` asked for it.
        let showing = self.showing(|show| show.telemetry);
        if !showing.nobody() {
            lines::to(showing, || lines::say!("{}", record.line()));
        }
        self.sequencer.telemetry(record);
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
        let thrust_g = self.cell.close_status_interval();
        self.current_sum_ma = 0.0;
        self.power_sum_mw = 0.0;
        self.electrical_sum = 0.0;
        self.samples = 0;
        self.rpm_passes = 0;
        StatusValues { current_ma, power_mw, rpm, thrust_g, flags }
    }

    /// The `status` line, for a closed interval's values.
    fn status_line(&mut self, now: i64, inputs: &Inputs, esc: Option<EscPacket>, values: StatusValues) {
        let StatusValues { current_ma, power_mw, rpm, thrust_g, flags } = values;
        // The ESC's temperature from a packet of the last second only.
        let esc = esc.filter(|packet| now - packet.time_us <= 1_000_000);
        let supply_top_rpm = inputs
            .supply_mv
            .map(|millivolts| (self.parameters.kv * millivolts / 1000.0).round() as i64);
        let speed = self.motor.control == Control::Speed && self.motor.state == State::Run;
        let clients = self.live_clients(now);
        self.status_sequence = self.status_sequence.wrapping_add(1);
        // **The experiment's fields** (protocol.md, "Telemetry and status
        // lines"): while a run goes, the experiment crate's own status, so
        // that the line, the run page and the step machine agree -- the
        // point's target, the speed the rules read (a dry run's simulated
        // motor's), thrust from the run's zero line, the watch's nearest rule;
        // otherwise the running or last experiment and its state, and the
        // motor's own target and speed.
        let (experiment_fields, target_rpm, rpm, thrust_g, watch_rule, watch_percent) = match self.sequencer.run_status(now) {
            Some(run) => {
                let watch_rule = match run.watch_rule {
                    Some(rule) => Some(rule.word()),
                    None => None,
                };
                let thrust_g = match run.thrust_g {
                    Some(thrust_g) => Some(thrust_g as f32),
                    None => None,
                };
                (
                    run.experiment_fields(),
                    whole(run.target_rpm),
                    whole(run.rpm),
                    thrust_g,
                    watch_rule,
                    whole(run.watch_percent),
                )
            }
            None => (
                format!(
                    "experiment={} experiment_state={} phase=- sweep=- sweeps=- leg=- point=- points=- remaining_s=-",
                    Maybe(self.sequencer.experiment()),
                    self.sequencer.state_word()
                ),
                speed.then_some(self.motor.target_rpm.round() as i64),
                rpm,
                thrust_g,
                None,
                None,
            ),
        };
        // **The board's health last**, after `flags` (protocol.md, "The board's
        // health"): the last second's record, the experiment crate's print of it,
        // the same values health.csv holds. A reader of the line before them takes
        // fields by name, and reads it as before.
        let health_fields = self.health.last().status_fields();
        lines::say!(
            "status sequence={} time_us={now} clock={} supply_mv={} supply_setting_v={} supply_top_rpm={} \
             state={} {experiment_fields} target_rpm={} rpm={} throttle={} thrust_g={} current_ma={} power_mw={} \
             esc_temperature_c={} sound_top_dba={} sound_plane_dba={} sound_bottom_dba={} watch_rule={} \
             watch_percent={} clients={} flags={} {health_fields}",
            self.status_sequence,
            self.clock_text(now),
            Maybe(inputs.supply_mv.map(|millivolts| millivolts.round() as i64)),
            Maybe(self.motor.supply_setting_v),
            Maybe(supply_top_rpm),
            self.motor.state.name(),
            Maybe(target_rpm),
            Maybe(rpm),
            self.motor.throttle(),
            Fixed(thrust_g, 2),
            Maybe(current_ma),
            Maybe(power_mw),
            Maybe(esc.map(|packet| packet.temperature_c)),
            Fixed(self.recorder.level_db("top", &self.parameters.microphones), 1),
            Fixed(self.recorder.level_db("plane", &self.parameters.microphones), 1),
            Fixed(self.recorder.level_db("bottom", &self.parameters.microphones), 1),
            Maybe(watch_rule),
            Maybe(watch_percent),
            clients,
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

    /// Print a scan's answer once the bus's thread has given it, to the
    /// client that asked.
    fn answer_scan(&mut self, now: i64) {
        let Some(waiting) = self.scan_waiting.as_ref() else {
            return;
        };
        let to = waiting.asker.recipients();
        let addresses = match waiting.addresses.try_recv() {
            Ok(addresses) => addresses,
            Err(TryRecvError::Empty) if now - waiting.asked_us < 3_000_000 => return,
            Err(_) => {
                self.scan_waiting = None;
                lines::to(to, || lines::error("scan", "busy", "the bus's thread did not answer"));
                return;
            }
        };
        self.scan_waiting = None;
        lines::to(to, || {
            for &address in &addresses {
                lines::say!("item device address=0x{address:02X} part={}", bus_owner::part_at(address));
            }
            lines::ok("scan", &format!("devices={}", addresses.len()));
        });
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
            // No one asked: every client hears of the change.
            lines::to(Recipients::EVERYONE, || card_line(&self.card));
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
    /// parameters set from it, and a `config` warning for what was not taken;
    /// and the experiment its recovery found interrupted, to the sequencer.
    fn take_config(&mut self) {
        let Some(waiting) = self.config_waiting.as_ref() else {
            return;
        };
        let read = match waiting.try_recv() {
            Ok(read) => read,
            Err(TryRecvError::Empty) => return,
            // The card's thread went without answering: as without a card.
            Err(TryRecvError::Disconnected) => BootRead { loaded: None, recovered: None },
        };
        self.config_waiting = None;
        if let Some(recovered) = read.recovered {
            self.sequencer.recovered(recovered);
        }
        let loaded = read.loaded;
        // A card answered, whatever its file held: `save` may now write.
        self.config_settled = loaded.is_some();
        match loaded {
            // No card: the `card` line says so, and the defaults stay.
            None => {}
            // No file, or none that reads: the board's copy is empty, as the
            // card's is, so that `config` lists nothing a card swapped out
            // held, and the members the board reads fall back, quietly, as
            // the warning says the defaults are in use.
            Some(config::Loaded::Missing) => {
                lines::warning("config", "no config.json on the card: the built-in defaults in use until save writes one");
                self.config = Config::empty();
                self.config_read = false;
                self.use_config(Said::Nothing);
            }
            Some(config::Loaded::Unreadable(why)) => {
                lines::warning("config", &format!("config.json unreadable, {why}: the built-in defaults in use"));
                self.config = Config::empty();
                self.config_read = false;
                self.use_config(Said::Nothing);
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
                self.use_config(Said::All);
            }
        }
    }

    /// **The writes of config.json that have ended**, oldest first: the file as
    /// each wrote it becomes the board's copy, so that every reader sees the
    /// change at once -- the members the board reads among them -- and then a
    /// `config set` gets its `ok`. A write still under way holds back those
    /// after it, so that the copies come in the order the card took them. A
    /// write that failed has said so, and leaves no copy.
    fn take_written(&mut self) {
        while let Some(waiting) = self.config_writes.first() {
            let written = match waiting.try_recv() {
                Ok(written) => Some(written),
                Err(TryRecvError::Empty) => return,
                // The job ended without a word, its error given, or was
                // dropped unrun: nothing to take.
                Err(TryRecvError::Disconnected) => None,
            };
            self.config_writes.remove(0);
            let Some(written) = written else {
                continue;
            };
            self.config = written.config;
            self.config_read = true;
            match written.set {
                Some(reply) => {
                    self.use_config(Said::Member(reply.name.clone()));
                    lines::to(reply.asker, || {
                        lines::ok("config", &format!("set name={} value={}", reply.name, reply.value));
                    });
                }
                None => self.use_config(Said::Nothing),
            }
        }
    }

    /// **The members of config.json the board reads itself**, taken from its
    /// copy: each position's I2S bus, `microphone_buses`, and its offset,
    /// `calibration.microphone_offsets_db`, for the recordings and the levels
    /// (recorder.rs); the vibration sensor's axes, `stand.vibration_axes`, for
    /// its files (tower.rs); the room's temperature less each room sensor's
    /// own, `calibration.room_temperature_offset_c` the SHT45's,
    /// `calibration.bmp280_temperature_offset_c` and
    /// `calibration.aht20_temperature_offset_c`, for the room's air and each
    /// part's reading made the room's (readings.rs). One the board cannot take falls back -- the fixed
    /// buses, 0 dB, the axes as stand.md mounts the sensor, 0 °C ([`Config::taken`],
    /// the rule an experiment's config.json records them by too) -- with a
    /// `config` warning naming why when `said` asks for it. They change only
    /// between recordings and experiments: config.json is never written in an
    /// experiment, `config set` waits for a recording or a listen to end, and
    /// `record` for a read or a write of config.json to end. **A listen kept
    /// for Start is dropped when the buses or the offsets change**: it was
    /// taken from other sockets, or with other offsets taken off, than the
    /// experiment's config.json would record beside it.
    fn use_config(&mut self, said: Said) {
        let taken = self.config.taken();
        let microphones_before = recorder::microphones_in_use();
        if said.buses() {
            if let Some(why) = &taken.buses_refusal {
                let fixed = members::FIXED_BUSES;
                lines::warning(
                    "config",
                    &format!("{why}: the fixed buses in use, top on bus {}, plane on {}, bottom on {}", fixed[0], fixed[1], fixed[2]),
                );
            }
        }
        if said.offsets() {
            // `&taken.offsets_refusals` lends the array, so the loop borrows
            // each position's `Option` rather than moving it out.
            for refusal in &taken.offsets_refusals {
                if let Some(why) = refusal {
                    lines::warning("config", &format!("{why}: 0 dB in use for that microphone"));
                }
            }
        }
        recorder::use_microphones(taken.buses, taken.offsets_db);
        if recorder::microphones_in_use() != microphones_before {
            self.last_listen = None;
        }
        if said.axes() {
            if let Some(why) = &taken.axes_refusal {
                let fixed = FIXED_AXES.text();
                lines::warning("config", &format!("{why}: the vibration files written in {fixed}, as stand.md mounts the sensor"));
            }
        }
        tower::use_axes(taken.axes);
        // The room sensors' temperature offsets: the room's air and each part's reading made the
        // room's worked again at once from the parts' last readings (readings.rs), so that `get
        // room_temperature_c` or `sensor` right after `config set` already has them. They change
        // only between experiments, as the others do. A refused one is said with its part's.
        for (name, refusal) in taken.temperature_offset_refusals() {
            let Some(why) = refusal else {
                continue;
            };
            if said.temperature_offset(name) {
                // A `match` on a `&str` against the constants' texts: a `const` may stand as a
                // pattern, compared by value as a literal is.
                let in_use = match name {
                    config::BMP280_TEMPERATURE_OFFSET => {
                        "the BMP280's own temperature for its column made the room's, and the room's while the SHT45 is silent"
                    }
                    config::AHT20_TEMPERATURE_OFFSET => "the AHT20's own temperature for its columns made the room's",
                    _ => "the SHT45's own temperature for the room's",
                };
                lines::warning("config", &format!("{why}: 0 C in use, {in_use}"));
            }
        }
        readings::lock().use_temperature_offsets(TemperatureOffsets {
            sht45_c: taken.room_temperature_offset_c,
            bmp280_c: taken.bmp280_temperature_offset_c,
            aht20_c: taken.aht20_temperature_offset_c,
        });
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
                    let mut silent = Vec::new();
                    for name in BUS_PARTS {
                        silent.push(ProbeAnswer::plain(name, Some("the bus's thread did not answer".to_string())));
                    }
                    waiting.bus_answers = Some(silent);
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
        let microphones_done = waiting.microphones.is_empty() || now >= waiting.microphones_due_us;
        if waiting.bus_answers.is_none() || !card_done || !microphones_done {
            return;
        }
        let Some(waiting) = self.probe_waiting.take() else {
            return;
        };
        let mut answers = waiting.bus_answers.unwrap_or_default();
        answers.extend(waiting.esc_answers);
        if let Some(answer) = waiting.card_answer {
            answers.push(ProbeAnswer::plain(CARD_PART, answer));
        }
        for part in waiting.microphones {
            answers.push(ProbeAnswer::plain(part, recorder::probe(part)));
        }
        // To the client that asked, as the command it sent: an `item probe`
        // line for each part with a problem, and for each well part whose
        // self-test took a reading (sensor_lines.rs, `probe_item`).
        let asked = waiting.asked;
        lines::to(waiting.asker.recipients(), || {
            let mut problems = 0;
            for answer in &answers {
                if answer.problem.is_some() {
                    problems += 1;
                }
                if let Some(line) = sensor_lines::probe_item(answer) {
                    lines::say!("{line}");
                }
            }
            asked.ok(problems);
        });
    }

    /// **A listen answered once its 2.5 s are over** ([`listen`]): each kept
    /// microphone's A-weighted level over its bus's newest 2 s, `-` for one
    /// not heard; the card given back to downloads, the screen drawn again at
    /// once, and the answer kept as `last_listen` for the next experiment's
    /// config.json.
    fn answer_listen(&mut self, now: i64) {
        // Guard clauses: no listen waits, or its moment has not come.
        let due_us = match &self.listen_waiting {
            Some(waiting) => waiting.due_us,
            None => return,
        };
        if now < due_us {
            return;
        }
        // `take` moves the waiting listen out and leaves `None` behind: it is
        // answered once.
        let asker = match self.listen_waiting.take() {
            Some(waiting) => waiting.asker,
            None => return,
        };
        // Read in this pass, before the next one stops the buses that only
        // the listen wanted.
        let mut levels: [Option<f32>; 3] = [None; 3];
        for (index, position) in recorder::POSITIONS.iter().enumerate() {
            levels[index] = self.recorder.listen_level_db(position, &self.parameters.microphones);
        }
        web::release_card();
        self.next_screen_us = now;
        self.last_listen = Some((now, levels));
        // To the client that asked, in the status line's keys, to 0.1 dB.
        lines::to(asker.recipients(), || {
            lines::ok(
                "listen",
                &format!(
                    "sound_top_dba={} sound_plane_dba={} sound_bottom_dba={}",
                    Fixed(levels[0], 1),
                    Fixed(levels[1], 1),
                    Fixed(levels[2], 1)
                ),
            )
        });
    }

    /// **`sensor command=get`s answered once the AHT20's read is in** ([`get_sensors`]), or once
    /// [`SENSOR_LATE_US`] has passed without it: each client that asked gets every part it asked
    /// for, the AHT20's from the reading just published, or its last with why none came.
    fn answer_sensor(&mut self, now: i64) {
        let Some(waiting) = self.sensor_waiting.as_ref() else {
            return;
        };
        let note = match waiting.answer.try_recv() {
            Ok(None) => None,
            Ok(Some(problem)) => Some(format!("not read: {problem}; its last reading shown")),
            Err(TryRecvError::Empty) if now - waiting.asked_us < SENSOR_LATE_US => return,
            // Nothing in 2 s, or the thread has gone.
            Err(_) => Some("not read: the bus's thread did not answer in 2 s; its last reading shown".to_string()),
        };
        // `take` moves the waiting gets out, leaving `None`: each is answered once.
        let Some(waiting) = self.sensor_waiting.take() else {
            return;
        };
        for (asker, only) in waiting.askers {
            // The closure borrows the Stand to read it; nothing here changes it.
            lines::to(asker.recipients(), || answer_get(self, only.as_deref(), note.as_deref()));
        }
    }
}

// --- the commands -------------------------------------------------------------

/// **How long a probe runs the microphones' buses** before it judges them:
/// long enough for the rate, which needs 2 s from the bus's first buffer
/// (microphone.rs, `measure_rate`), and so for the verdict too (the start-up's
/// 100 ms and a second of samples), with the bus's start (its 10 ms look and
/// its first 10 ms buffer) and a margin. Shorter, a clock running fast would
/// pass: early buffers are never counted as lost.
const PROBE_LISTEN_US: i64 = 2_300_000;

/// **How long a `listen` runs the microphones' buses** before it answers: a
/// stopped bus's start (its 10 ms look and its first 10 ms buffer), its first
/// 150 ms, never listened to (microphone.rs, `START_BLOCKS`), the 2 s measured
/// (`LISTEN_BLOCKS`), and about 330 ms to spare. A bus later than that
/// answers `-`.
const LISTEN_US: i64 = 2_500_000;

/// The table garden's `terminal::dispatch` runs; `help` lists it. The count
/// in its type is the compiler's check that a row added is a row counted.
static COMMANDS: [Command<Stand>; 32] = [
    command("arm", "[direction=normal|reversed]", "zero throttle for arm_ms, then the spin direction, armed if the ESC answers (USB)", arm),
    command("disarm", "", "no more frames: the ESC disarms (USB)", disarm),
    command("speed", "rpm=<target>", "the speed loop's target, through the ramps, from rest after a spin-up (USB)", speed),
    command("throttle", "value=<n>", "open-loop throttle, 0 to throttle_manual_max (USB)", throttle),
    command(
        "record",
        "id=<n> duration_ms=<ms>",
        "the kept microphones and the vibration sensor for 100-30000 ms into manual/<id>_<position>.wav and manual/<id>_vibration.wav (USB)",
        record,
    ),
    command("zero", "duration_ms=<ms>", "the cell's mean over 100-60000 ms, the motor still, kept as its zero (USB)", zero),
    command("average", "duration_ms=<ms>", "the cell's mean over 100-60000 ms, the motor still (USB)", average),
    command(
        "trip",
        TRIP_USAGE,
        "in an experiment's dwell, for bring-up: fires a rule of the watch with every consequence, its stop at the next pass (USB)",
        trip,
    ),
    command("stop", "", "stop the motor: zero throttle, it coasts", stop),
    command("probe", "[part]", "each part's self-test: the problems, and the readings it took", probe),
    command(
        "sensor",
        sensor_lines::USAGE,
        "the parts: list each with its bus, state, age and rate; get their readings, with units and age; probe their self-test",
        sensor,
    ),
    command(
        "listen",
        "",
        "each kept microphone's A-weighted level over 2 s, the room's noise now; its bus run for 2.5 s first",
        listen,
    ),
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
    command("parameters", "[name=<name>]", "every parameter: its value, default, range, kept and disarmed-only; with a name, that one and its help", parameters_command),
    command(
        "config",
        "[set name=<name> text=<value>]",
        "config.json's own members: each with its value, kind, range and help; or one set, kept in the file at once (- clears it)",
        config_command,
    ),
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
    command(
        "experiment",
        sequencer::USAGE,
        "the experiment: a new draft; its fields, all or none; the draft; its findings and plan; the experiments on the card; start it; its state",
        experiment,
    ),
    command(
        "report",
        REPORT_USAGE,
        "an experiment's results.json written again, the run's summary and every dwell, from its points.csv, config.json and events.csv",
        report_command,
    ),
    command("clients", "", "the live clients", clients),
    command(
        "memory",
        "[command=get|reset|tasks]",
        "the heap: internal, DMA and PSRAM, then each region, its free, largest block and least; or every region's least reset to its free now; or every task, its core, priority and least stack free (not while armed)",
        memory_command,
    ),
    command(
        "wifi",
        "set name=<name> passphrase=<text> channel=<n> power_dbm=<n> address=<address> | status | defaults | on | off",
        "the Wi-Fi: its settings for the next restart; those in use; the defaults (USB); on or off now, and kept (USB)",
        wifi_command,
    ),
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

fn arm(stand: &mut Stand, rest: &str) {
    // `direction=normal|reversed`, the ESC's own spin unless reversed.
    let direction = match rest.trim() {
        "" => Direction::Normal,
        text => match text.strip_prefix("direction=").and_then(Direction::from_word) {
            Some(direction) => direction,
            None => {
                lines::error("arm", "syntax", "arm [direction=normal|reversed]");
                return;
            }
        },
    };
    if stand.restart_pending {
        lines::error("arm", "busy", "a restart is waiting");
        return;
    }
    if stand.cell.averaging() {
        lines::error("arm", "busy", "a zero or an average runs: the motor stays still until it ends");
        return;
    }
    // The charger's current at the voltage held at rest, from config.json's
    // `charger_current_ma` (protocol.md, "The supply"): its setting's entry,
    // else the table's smallest; the parameter keeps its value when the file
    // has none, or while no voltage is held.
    if let Some(rest_mv) = stand.motor.rest_mv {
        if let Some(current_ma) = stand.config.charger_current_ma_at_rest(rest_mv) {
            if let Err((_, why)) = stand.parameters.set("charger_current_ma", &current_ma.to_string(), false) {
                lines::warning("config", &format!("charger_current_ma at {rest_mv:.0} mV: {why}"));
            }
        }
    }
    let inputs = current_inputs(stand);
    match stand.motor.arm(&mut stand.parameters, &inputs, direction) {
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
    // The spin-up from rest takes its throttle from config.json's lowest steady speed.
    match stand.motor.speed(target, &stand.parameters, stand.config.lowest_steady_rpm()) {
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
    if stand.listen_waiting.is_some() {
        lines::error("record", "busy", "a listen is running");
        return;
    }
    if stand.restart_pending {
        lines::error("record", "busy", "a restart is waiting");
        return;
    }
    if stand.cell.averaging() {
        lines::error("record", "busy", "a zero or an average runs");
        return;
    }
    // A `report` keeps the card's thread for up to seconds: the recording's
    // look for its files would wait behind it, and could give up after 2 s
    // with words that blame a card test. Said now, in its own words.
    if REPORTING.load(Ordering::Acquire) {
        lines::error("record", "busy", "a report is being written");
        return;
    }
    // **One recording at a time, refused before anything is held.** The
    // recorder would refuse a second one itself, but only after the card's
    // hold below was taken, and that refusal gives back a hold and clears the
    // flag that belong to the recording still running: the card would then
    // stay held against downloads until a restart.
    if !stand.recorder.idle() {
        lines::error("record", "busy", "a recording runs, or its files are being written");
        return;
    }
    // **No recording while config.json is being read or written**: a write
    // that has ended since the last pass is taken first, as Start takes it;
    // one still under way, or a read at boot or after a mount, would change
    // the buses and the axes in use while this recording waits for its file
    // check (recorder.rs fixes each position's bus as it starts; tower.rs
    // takes the axes when the request reaches it), mixing the old buses with
    // the new axes. Refused before anything is held.
    stand.take_written();
    if !stand.config_writes.is_empty() || stand.config_waiting.is_some() {
        lines::error("record", "busy", "config.json is being read or written: record once it has ended");
        return;
    }
    // The card held against downloads until the recorder is idle again
    // (Stand::pass lets it go): no card traffic inside a recording.
    if !web::hold_card() {
        lines::error("record", "busy", "a download from the card runs");
        return;
    }
    stand.recording_holds_card = true;
    // `Ok`: the card's thread looks for the files first; `ok record`, or
    // `exists`, comes with its answer (recorder::Recorder::pass).
    let jobs = stand.card_jobs.as_ref();
    let started = stand.recorder.start(id, duration_ms, &stand.parameters.microphones, lines::now_us(), jobs, &stand.card);
    if let Err((code, text)) = started {
        web::release_card();
        stand.recording_holds_card = false;
        lines::error("record", code, &text);
    }
}

/// `parameters [name=<name>]`: an `item parameter` line for each, its value
/// now, its default, whether config.json keeps it, whether it waits for the
/// ESC to be disarmed, whether `set` takes it and the range `set` takes, all
/// from parameters.rs's RULES (protocol.md, "Parameters"). For the settings
/// page. **With a name, that one alone, and what it does as its `text`**:
/// the page asks it when its "?" is opened, as the whole list with every help
/// would pass the 8 KB a client's queue holds (web.rs) in one pass.
fn parameters_command(stand: &mut Stand, rest: &str) {
    let wanted = match rest.trim() {
        "" => None,
        text => match text.strip_prefix("name=").and_then(parameters::rule) {
            Some(rule) => Some(rule.name),
            None => {
                lines::error("parameters", "bad_argument", "parameters [name=<name>]: no such parameter");
                return;
            }
        },
    };
    let defaults = parameters::Parameters::new();
    let mut count = 0;
    for rule in parameters::RULES {
        if wanted.is_some_and(|name| name != rule.name) {
            continue;
        }
        let value = match stand.parameters.get(rule.name) {
            Some(value) => value,
            None => "-".to_string(),
        };
        let default = match defaults.get(rule.name) {
            Some(value) => value,
            None => "-".to_string(),
        };
        let kept = config::KEPT.contains(&rule.name);
        let settable = !matches!(rule.takes, parameters::Takes::Board);
        // The help only for the one asked by name: `text` goes last, as a
        // line's free text must.
        let help = match wanted {
            Some(_) => format!(" text={}", rule.about),
            None => String::new(),
        };
        lines::say!(
            "item parameter name={} value={value} default={default} kept={} disarmed={} settable={} range={}{help}",
            rule.name,
            yes_no(kept),
            yes_no(rule.disarmed),
            yes_no(settable),
            rule.takes.text()
        );
        count += 1;
    }
    lines::ok("parameters", &format!("count={count}"));
}

/// `yes` or `no`, as the lines say a boolean.
fn yes_no(value: bool) -> &'static str {
    match value {
        true => "yes",
        false => "no",
    }
}

fn zero(stand: &mut Stand, rest: &str) {
    cell_window(stand, rest, cell::Kind::Zero, "zero");
}

fn average(stand: &mut Stand, rest: &str) {
    cell_window(stand, rest, cell::Kind::Average, "average");
}

/// **`zero` and `average duration_ms=<ms>`**: the cell over a window, the
/// motor still and the ESC disarmed, the display still and the card idle;
/// the `average` line and the reply come when it ends ([`Cell::pass`]).
fn cell_window(stand: &mut Stand, rest: &str, kind: cell::Kind, word: &str) {
    let duration_ms = match field(rest, "duration_ms") {
        Some(text) => text.parse::<u32>().ok(),
        None => None,
    };
    let Some(duration_ms) = duration_ms else {
        lines::error(word, "syntax", &format!("{word} duration_ms=<ms>"));
        return;
    };
    match begin_window(stand, kind, duration_ms, lines::now_us()) {
        // The answer comes when the window ends.
        Ok(()) => {}
        Err((code, text)) => lines::error(word, code, &text),
    }
}

/// **Why a zero's or an average's window may not start now**, if it may
/// not: protocol.md wants the motor still and the ESC disarmed, and no card
/// write and no screen update inside the window ("Audio"), whose current
/// pulses would disturb the cell. A restart waits, a report is being
/// written, a recording runs or writes its files, the card still mounts or
/// its config.json is being read: all of them `busy`. (A window already open
/// is the cell's own refusal, [`Cell::refusal`].)
fn window_refused(stand: &Stand) -> Option<(&'static str, &'static str)> {
    if stand.motor.armed() {
        return Some(("armed", "the motor must be still and the ESC disarmed: disarm first"));
    }
    // The boot's own zero waits for an experiment's end, which owns the card
    // and the screen until then.
    if stand.sequencer.running() {
        return Some(("busy", "an experiment runs"));
    }
    if stand.restart_pending {
        return Some(("busy", "a restart is waiting"));
    }
    // A `report` writes the card for up to seconds, results.json.new synced
    // and renamed: no window opens beside it. The boot's own zero, asked
    // again every pass, waits for it.
    if REPORTING.load(Ordering::Acquire) {
        return Some(("busy", "a report is being written"));
    }
    if !stand.recorder.idle() {
        return Some(("busy", "a recording runs, or its files are being written"));
    }
    // The boot's mount reads the card for seconds (its free space), when
    // there is a card's thread to mount it at all.
    if stand.card_jobs.is_some() && stand.card.attempts == 0 {
        return Some(("busy", "the card is still mounting"));
    }
    if stand.config_waiting.is_some() {
        return Some(("busy", "config.json is being read from the card"));
    }
    None
}

/// **Open a window on the cell**, for `zero`, `average` or the boot's own
/// zero: the card held against downloads, as for a recording (web.rs, "the
/// card"), and the display stilled at once; the window itself opens 50 ms
/// later ([`Cell::start`]). The hold is given back in [`Stand::pass`] once
/// the window has ended. An `Err` is the refusal, with nothing held.
fn begin_window(stand: &mut Stand, kind: cell::Kind, duration_ms: u32, now: i64) -> Result<(), (&'static str, String)> {
    if let Some(refused) = stand.cell.refusal(duration_ms) {
        return Err(refused);
    }
    if let Some((code, why)) = window_refused(stand) {
        return Err((code, why.to_string()));
    }
    if !web::hold_card() {
        return Err(("busy", "a download from the card runs".to_string()));
    }
    match stand.cell.start(kind, duration_ms, now) {
        Ok(()) => {
            stand.window_holds_card = true;
            display::show(Shown::Quiet);
            Ok(())
        }
        Err(refused) => {
            web::release_card();
            Err(refused)
        }
    }
}

fn stop(stand: &mut Stand, _rest: &str) {
    // The value names the client: `usb`, `browser3`.
    let client = stand.asker.name();
    stand.motor.stop(StopReason::Client, &client, lines::now_us());
    lines::ok("stop", "");
}

fn probe(stand: &mut Stand, rest: &str) {
    let only = rest.split_whitespace().next().filter(|word| *word != "all").map(str::to_string);
    start_probe(stand, only, ProbeAsked::Probe);
}

/// **A probe begun**, of every part or the one named, for `probe [part]` or
/// `sensor command=probe [name=<part>]`: the parts answered here at once, the
/// bus's and the card's asked of their threads, the microphones' buses run
/// first when they must be; [`Stand::answer_probe`] prints it all. Its errors
/// name the command that asked.
fn start_probe(stand: &mut Stand, only: Option<String>, asked: ProbeAsked) {
    let word = asked.word();
    if let Some(name) = only.as_deref() {
        // The parts answered here, from what their threads have seen.
        let known_here = name == CARD_PART || name == cell::PART || tower::PARTS.contains(&name);
        if !BUS_PARTS.contains(&name) && !ESC_PARTS.contains(&name) && !known_here && !recorder::PARTS.contains(&name) {
            let known = [
                BUS_PARTS.as_slice(),
                ESC_PARTS.as_slice(),
                &[CARD_PART],
                recorder::PARTS.as_slice(),
                tower::PARTS.as_slice(),
                &[cell::PART],
            ]
            .concat()
            .join(", ");
            lines::error(word, "bad_argument", &format!("no part {name}: {known}"));
            return;
        }
    }
    if stand.probe_waiting.is_some() {
        lines::error(word, "busy", "a probe is running");
        return;
    }
    if stand.listen_waiting.is_some() {
        lines::error(word, "busy", "a listen is running");
        return;
    }
    // The ESC's two, from what the line and the pad have seen.
    let mut esc_answers = Vec::new();
    if only.as_deref().is_none_or(|name| name == "esc") {
        esc_answers.push(ProbeAnswer::plain("esc", dshot::probe()));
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
        esc_answers.push(ProbeAnswer::plain("esc_telemetry", esc_telemetry::probe(asking, age_ms, stand.esc_bad_last_second)));
    }
    if only.as_deref().is_none_or(|name| name == "display") {
        esc_answers.push(ProbeAnswer::plain("display", display::probe()));
    }
    // The microphones' three: at once when their buses are running and
    // judged; else the buses run first, for a judged second of samples.
    let now = lines::now_us();
    let mut microphones = Vec::new();
    for part in recorder::PARTS {
        if only.as_deref().is_none_or(|name| name == part) {
            match recorder::judged(part) {
                true => esc_answers.push(ProbeAnswer::plain(part, recorder::probe(part))),
                false => microphones.push(part),
            }
        }
    }
    if !microphones.is_empty() {
        stand.probe_listen_until_us = now + PROBE_LISTEN_US;
    }
    // The tower's two and the cell, from what their threads have seen: the
    // tower's bus is never touched for a probe, as a register read there
    // would cost the vibration's stream its margin, and the SDP810 answers
    // nothing but reads while it streams.
    for part in tower::PARTS {
        if only.as_deref().is_none_or(|name| name == part) {
            esc_answers.push(ProbeAnswer::plain(part, tower::probe(part)));
        }
    }
    if only.as_deref().is_none_or(|name| name == cell::PART) {
        esc_answers.push(ProbeAnswer::plain(cell::PART, cell::probe()));
    }
    // The bus's, on its own thread.
    let (reply, answers) = channels::channel();
    let bus_wanted = only.as_deref().is_none_or(|name| BUS_PARTS.contains(&name));
    match bus_wanted {
        true => {
            let request = Request::Probe { only: only.clone(), reply };
            if stand.probes.send(request).is_err() {
                lines::error(word, "busy", "the bus's thread has gone");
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
    // While a recording, a zero or an average holds the card, or its boot's
    // mount (with its long free-space scan) is not over, the card's thread is
    // not asked: its probe writes a file.
    let card_held = stand.recorder.holds_card() || stand.cell.averaging() || stand.card.attempts == 0;
    if card_held && only.as_deref().is_none_or(|name| name == CARD_PART) {
        let why = match (stand.card.attempts, stand.cell.averaging()) {
            (0, _) => "not checked yet: the card is still mounting",
            (_, true) => "not checked while a zero or an average runs",
            (_, false) => "not checked while a recording runs",
        };
        esc_answers.push(ProbeAnswer::plain(CARD_PART, Some(why.to_string())));
    }
    if !card_held && only.as_deref().is_none_or(|name| name == CARD_PART) {
        let (reply, answer) = channels::channel();
        let sent = match stand.card_jobs.as_ref() {
            Some(jobs) => jobs.send(move |card| {
                let _ = reply.send(card.probe());
            }),
            None => false,
        };
        match sent {
            true => card_answers = Some(answer),
            false => esc_answers.push(ProbeAnswer::plain(CARD_PART, Some("the card's thread is not running".to_string()))),
        }
    }
    stand.probe_waiting = Some(ProbeWaiting {
        asker: stand.asker,
        asked,
        answers,
        bus_answers: None,
        esc_answers,
        card: card_answers,
        card_answer: None,
        microphones,
        microphones_due_us: now + PROBE_LISTEN_US,
        asked_us: now,
    });
}

/// **`listen`**: the room's noise now, as the silences measure it
/// (protocol.md, "Commands"): each kept microphone's bus runs, a stopped one
/// started, for [`LISTEN_US`], with the screen still and the card held
/// against downloads, and [`Stand::answer_listen`] then gives each one's
/// A-weighted level over the newest 2 s. Refused, in this order: an argument
/// given; no microphone kept; a listen or a probe running; the ESC armed, as
/// the silences hear the room with the motor still and the ESC disarmed; a
/// recording, a restart, a report being written or a download. Any client
/// may ask.
fn listen(stand: &mut Stand, rest: &str) {
    if !rest.trim().is_empty() {
        lines::error("listen", "syntax", "listen takes no argument");
        return;
    }
    if !recorder::keeps_any(&stand.parameters.microphones) {
        lines::error("listen", "bad_argument", "no microphone kept: set microphones");
        return;
    }
    if stand.listen_waiting.is_some() {
        lines::error("listen", "busy", "a listen is running");
        return;
    }
    if stand.probe_waiting.is_some() {
        lines::error("listen", "busy", "a probe is running");
        return;
    }
    if stand.motor.armed() {
        lines::error(
            "listen",
            "armed",
            "the ESC is armed: listen hears the room with the motor still and the ESC disarmed, as the silences do",
        );
        return;
    }
    if !stand.recorder.idle() {
        lines::error("listen", "busy", "a recording runs, or its files are being written");
        return;
    }
    if stand.restart_pending {
        lines::error("listen", "busy", "a restart is waiting");
        return;
    }
    // A `report` writes the card on its thread, which no hold below would
    // wait for: no card work beside a listen.
    if REPORTING.load(Ordering::Acquire) {
        lines::error("listen", "busy", "a report is being written");
        return;
    }
    // The last check takes the card's hold, given back with the answer: no
    // download reads the card while the microphones listen (web.rs, "the
    // card"). Refused, nothing is held.
    if !web::hold_card() {
        lines::error("listen", "busy", "a download from the card runs");
        return;
    }
    // The display stilled at once, as for a zero's window: no band of a
    // picture is sent while the buses listen.
    display::show(Shown::Quiet);
    stand.listen_waiting = Some(ListenWaiting { asker: stand.asker, due_us: lines::now_us() + LISTEN_US });
}

fn scan(stand: &mut Stand, _rest: &str) {
    if stand.scan_waiting.is_some() {
        lines::error("scan", "busy", "a scan is running");
        return;
    }
    let (reply, addresses) = channels::channel();
    if stand.probes.send(Request::Scan { reply }).is_err() {
        lines::error("scan", "busy", "the bus's thread has gone");
        return;
    }
    stand.scan_waiting = Some(ScanWaiting { asker: stand.asker, addresses, asked_us: lines::now_us() });
}

// --- sensor ---------------------------------------------------------------------------------------

/// **How long a `sensor command=get` waits for the AHT20's read**: its 80 ms measurement, behind a
/// probe's at most, with room to spare. Past it the rest is answered and the AHT20 said not read.
const SENSOR_LATE_US: i64 = 2_000_000;

/// **An AHT20 reading this recent is the one `get` gives**, rather than a new measurement: no more
/// than one every 2 s, as its datasheet advises against its own warming, whatever the pages ask
/// (drivers/aht20_frame.rs, `LEAST_INTERVAL_US`).
const AHT20_FRESH_US: i64 = aht20::LEAST_INTERVAL_US;

/// **`sensor command=list|get|probe [name=<part>]`** (protocol.md, "Commands"; sensor_lines.rs):
/// the parts with their bus, state, age and rate; their readings side by side; or `probe`'s
/// self-test, answered as `sensor`.
fn sensor(stand: &mut Stand, rest: &str) {
    let asked = match sensor_lines::parse(rest) {
        Ok(asked) => asked,
        Err((code, why)) => {
            lines::error("sensor", code, &why);
            return;
        }
    };
    // `sensor_lines::Command` named in full: this file's `Command` is garden's table entry.
    match asked.command {
        sensor_lines::Command::Probe => start_probe(stand, asked.name, ProbeAsked::Sensor),
        sensor_lines::Command::Get => get_sensors(stand, asked.name),
        sensor_lines::Command::List => {
            let snapshots = sensor_snapshots(stand, asked.name.as_deref(), None);
            for snapshot in &snapshots {
                let what = match sensor_lines::part(snapshot.name) {
                    Some(part) => part.what,
                    None => "",
                };
                lines::say!("{}", sensor_lines::list_line(snapshot, what));
            }
            lines::ok("sensor", &format!("command={} count={}", asked.command.word(), snapshots.len()));
        }
    }
}

/// **`sensor command=get [name=<part>]`**: answered at once from what the threads published, but
/// for the AHT20, which nothing reads continuously outside an experiment. For it, one measurement
/// on the bus's thread ([`Request::ReadAht20`]), answered from a pass 80 ms on
/// ([`Stand::answer_sensor`]), unless one was read in the last 2 s, or an experiment runs, which
/// measures it every 2 s itself: then its last reading is the answer; or the rule that keeps
/// windows clean forbids it now ([`aht20_refused`]): then `name=aht20` is refused `busy` with the
/// words, and a `get` of every part answers with the AHT20's last reading and why it was not read
/// again. A get asked while a read is under way joins it.
fn get_sensors(stand: &mut Stand, only: Option<String>) {
    let aht20_wanted = match only.as_deref() {
        None => true,
        Some(name) => name == "aht20",
    };
    if !aht20_wanted {
        answer_get(stand, only.as_deref(), None);
        return;
    }
    let now = lines::now_us();
    let fresh = match readings::lock().aht20 {
        Some(reading) => now - reading.time_us < AHT20_FRESH_US,
        None => false,
    };
    // In an experiment the run's own measurement, at most 2 s old, is the answer.
    if fresh || stand.sequencer.running() {
        answer_get(stand, only.as_deref(), None);
        return;
    }
    if let Some(why) = aht20_refused(stand) {
        match only.as_deref() {
            Some(_) => lines::error("sensor", "busy", &format!("the AHT20 is not read now: {why}")),
            None => answer_get(stand, None, Some(&format!("not read now: {why}; its last reading shown"))),
        }
        return;
    }
    // A read under way: this client's get waits for it too.
    if let Some(waiting) = stand.sensor_waiting.as_mut() {
        waiting.askers.push((stand.asker, only));
        return;
    }
    let (reply, answer) = channels::channel();
    if stand.probes.send(Request::ReadAht20 { reply }).is_err() {
        answer_get(stand, only.as_deref(), Some("not read: the bus's thread has gone"));
        return;
    }
    stand.sensor_waiting = Some(SensorWaiting { askers: vec![(stand.asker, only)], answer, asked_us: now });
}

/// **The AHT20's hold, told to the bus's owner** ([`bus_owner::hold_aht20`]): a read asked
/// before a window or an experiment began is then left unbegun, or its result unread, so that
/// no transfer of `sensor`'s to the AHT20 lands inside one. **And whether a run measures it**
/// ([`bus_owner::aht20_for_run`]): every 2 s from Start to the run's last file, windows
/// included, for points.csv's own columns. Set after every command and every pass, the moments
/// at which a window or a run begins or ends.
fn publish_aht20_hold(stand: &Stand) {
    bus_owner::hold_aht20(aht20_refused(stand).is_some());
    bus_owner::aht20_for_run(stand.sequencer.running());
}

/// **Why the AHT20 may not be measured now, if it may not**: the rule that keeps a window clean --
/// nothing that could disturb a recording, a zero, an average or a listen happens beside one
/// (protocol.md, "Audio") -- and, in an experiment, the run's ownership of the internal bus, which
/// `probe` and `scan` are refused for ([`refused_in_an_experiment`]). So no read ever adds a
/// transfer an experiment's timing could feel.
fn aht20_refused(stand: &Stand) -> Option<&'static str> {
    if stand.sequencer.running() {
        return Some("an experiment runs, and owns the internal bus until its end");
    }
    if stand.recorder.holds_card() {
        return Some("a recording runs");
    }
    if stand.cell.averaging() {
        return Some("a zero or an average runs");
    }
    if stand.listen_waiting.is_some() {
        return Some("a listen runs");
    }
    None
}

/// **`get`'s answer**: an `item sensor` line for each part asked, its readings with units and
/// age, then `ok sensor command=get count=<n>`. `aht20_note` is why the AHT20 was not read for
/// it, if it was not.
fn answer_get(stand: &Stand, only: Option<&str>, aht20_note: Option<&str>) {
    let snapshots = sensor_snapshots(stand, only, aht20_note);
    for snapshot in &snapshots {
        lines::say!("{}", sensor_lines::get_line(snapshot));
    }
    lines::ok("sensor", &format!("command={} count={}", sensor_lines::Command::Get.word(), snapshots.len()));
}

/// **What the shared readings held at one look**, copied out under one lock, which is let go
/// before any line is built.
struct Looked {
    now: i64,
    room: Room,
    aht20: Option<Aht20Reading>,
    bus_parts: BusParts,
    ina226: Option<Ina226Result>,
    ina226_answering: bool,
    supply_second: Option<supply::Second>,
    esc: Option<EscPacket>,
    esc_count: u32,
    cell: Option<CellSample>,
}

/// **Every part's snapshot, or the one named** (sensor_lines.rs's [`PARTS`]), from what the
/// threads published: the shared readings, the tower's and the cell's status, the microphones'
/// buses, the DShot line, the board's health -- each a lock held for a copy, never a bus asked.
///
/// [`PARTS`]: sensor_lines::PARTS
fn sensor_snapshots(stand: &Stand, only: Option<&str>, aht20_note: Option<&str>) -> Vec<Snapshot> {
    let now = lines::now_us();
    let looked = {
        let shared = readings::lock();
        Looked {
            now,
            room: shared.room,
            aht20: shared.aht20,
            bus_parts: shared.bus_parts.clone(),
            ina226: shared.ina226,
            ina226_answering: shared.ina226_answering,
            supply_second: shared.supply_second(now),
            esc: shared.esc,
            esc_count: shared.esc_count,
            cell: shared.cell,
        }
    };
    let mut snapshots = Vec::new();
    for part in sensor_lines::PARTS.iter() {
        if let Some(wanted) = only {
            if wanted != part.name {
                continue;
            }
        }
        let snapshot = match part.name {
            "ina226" => ina226_snapshot(stand, &looked),
            "bmp280" => bmp280_snapshot(&looked),
            "sht45" => sht45_snapshot(&looked),
            "aht20" => aht20_snapshot(&looked, aht20_note, stand.sequencer.running()),
            "hx711" => hx711_snapshot(stand, &looked),
            "sdp810" => sdp810_snapshot(stand, &looked),
            "qmi8658c" => qmi8658c_snapshot(stand, &looked),
            "esc" => esc_snapshot(stand, &looked),
            "chip" => chip_snapshot(stand, &looked),
            "supply" => supply_snapshot(stand, &looked),
            // The three microphones, by their position.
            _ => microphone_snapshot(part.name, &looked),
        };
        snapshots.push(snapshot);
    }
    snapshots
}

/// A snapshot with nothing read yet, for each part's own function to fill.
fn blank(name: &'static str, bus: &str, address: &str) -> Snapshot {
    Snapshot {
        name,
        bus: bus.to_string(),
        address: address.to_string(),
        found: None,
        state: PartState::Absent,
        age_ms: None,
        rate_hz: None,
        fields: Vec::new(),
        note: None,
    }
}

/// **An internal bus part's state**: running while it gives readings; else failed when it was
/// found once, absent when never.
fn bus_state(health: &PartHealth, running: bool) -> PartState {
    match (running, health.found) {
        (true, _) => PartState::Running,
        (false, true) => PartState::Failed,
        (false, false) => PartState::Absent,
    }
}

/// A number to `decimals` places, or `-`.
fn shown(value: Option<f32>, decimals: usize) -> String {
    sensor_lines::fixed(value, decimals)
}

/// The INA226's newest result: the bus voltage and the shunt's current as the result gives them.
fn ina226_snapshot(stand: &Stand, looked: &Looked) -> Snapshot {
    let health = &looked.bus_parts.ina226;
    let mut snapshot = blank("ina226", "internal", "0x40");
    snapshot.found = Some(health.found);
    snapshot.state = bus_state(health, looked.ina226_answering);
    snapshot.rate_hz = Some(1_000_000.0 / ina226::RESULT_PERIOD_US);
    let (bus_mv, current_ma, time_us) = match looked.ina226 {
        Some(result) => (Some(result.bus_mv()), Some(result.current_ma(stand.parameters.shunt_milliohm)), Some(result.time_us)),
        None => (None, None, None),
    };
    snapshot.age_ms = sensor_lines::age_ms(looked.now, time_us);
    snapshot.fields = vec![("bus_mv", shown(bus_mv, 2)), ("current_ma", shown(current_ma, 2))];
    snapshot.note = health.problem.clone();
    snapshot
}

/// **The BMP280's pressure as read, its offset the analyzer's, and its own temperature beside it
/// made the room's**: its die's temperature, the offset in use, and the two summed, with `room`
/// saying whether that is the room's temperature now, as it is while the SHT45 does not answer.
fn bmp280_snapshot(looked: &Looked) -> Snapshot {
    let health = &looked.bus_parts.bmp280;
    let address = match looked.bus_parts.bmp280_address {
        Some(address) => format!("0x{address:02X}"),
        None => "-".to_string(),
    };
    let mut snapshot = blank("bmp280", "internal", &address);
    snapshot.found = Some(health.found);
    snapshot.state = bus_state(health, looked.room.pressure_pa.is_some());
    snapshot.rate_hz = Some(1.0);
    snapshot.age_ms = sensor_lines::age_ms(looked.now, looked.room.bmp280_us);
    let room = &looked.room;
    snapshot.fields = vec![
        ("pressure_pa", shown(room.pressure_pa, 1)),
        ("temperature_c", shown(room.bmp280_temperature_c, 2)),
        ("offset_c", shown(Some(room.offsets.bmp280_c), 2)),
        ("room_temperature_c", shown(room.bmp280_room_temperature_c, 2)),
        ("room", the_rooms(room, RoomSensor::Bmp280)),
    ];
    snapshot.note = health.problem.clone();
    snapshot
}

/// **The SHT45's own reading beside it made the room's**: what it measured among the electronics,
/// the offset in use, and the two made the room's, which are the room's temperature and humidity the
/// experiments take while it answers, as `room` says, so that a recalibration can be checked against
/// a reference.
fn sht45_snapshot(looked: &Looked) -> Snapshot {
    let health = &looked.bus_parts.sht45;
    let room = &looked.room;
    let mut snapshot = blank("sht45", "internal", "0x44");
    snapshot.found = Some(health.found);
    snapshot.state = bus_state(health, room.sht45_temperature_c.is_some());
    snapshot.rate_hz = Some(1.0);
    snapshot.age_ms = sensor_lines::age_ms(looked.now, room.sht45_us);
    snapshot.fields = vec![
        ("temperature_c", shown(room.sht45_temperature_c, 2)),
        ("humidity_percent", shown(room.sht45_humidity_percent, 2)),
        ("offset_c", shown(Some(room.offsets.sht45_c), 2)),
        ("room_temperature_c", shown(room.sht45_room_temperature_c, 2)),
        ("room_humidity_percent", shown(room.sht45_room_humidity_percent, 2)),
        ("room", the_rooms(room, RoomSensor::Sht45)),
    ];
    snapshot.note = health.problem.clone();
    snapshot
}

/// **`room`, whether the room's temperature is `part`'s now**: `yes` or `no`, for the SHT45's line
/// and the BMP280's, the two that may give it (readings.rs).
fn the_rooms(room: &Room, part: RoomSensor) -> String {
    match room.temperature_from == Some(part) {
        true => "yes".to_string(),
        false => "no".to_string(),
    }
}

/// The AHT20's last reading, its probe's, a `get`'s or a run's: idle between reads outside an
/// experiment, as nothing reads it continuously then, and running in one, `run` true, which
/// measures it every 2 s. Its own temperature and humidity, the offset in use, and the two made
/// the room's with it, which are never the room's.
fn aht20_snapshot(looked: &Looked, note: Option<&str>, run: bool) -> Snapshot {
    let health = &looked.bus_parts.aht20;
    let mut snapshot = blank("aht20", "internal", "0x38");
    snapshot.found = Some(health.found);
    snapshot.state = match (health.found, &health.problem) {
        (_, None) if health.found && run => PartState::Running,
        (_, None) if health.found => PartState::Idle,
        (true, Some(_)) => PartState::Failed,
        _ => PartState::Absent,
    };
    if snapshot.state == PartState::Running {
        snapshot.rate_hz = Some(1_000_000.0 / aht20::LEAST_INTERVAL_US as f32);
    }
    let (temperature_c, humidity_percent, room_temperature_c, room_humidity_percent, time_us) = match looked.aht20 {
        Some(reading) => (
            Some(reading.temperature_c),
            Some(reading.humidity_percent),
            Some(reading.room_temperature_c),
            Some(reading.room_humidity_percent),
            Some(reading.time_us),
        ),
        None => (None, None, None, None, None),
    };
    snapshot.age_ms = sensor_lines::age_ms(looked.now, time_us);
    snapshot.fields = vec![
        ("temperature_c", shown(temperature_c, 2)),
        ("humidity_percent", shown(humidity_percent, 2)),
        ("offset_c", shown(Some(looked.room.offsets.aht20_c), 2)),
        ("room_temperature_c", shown(room_temperature_c, 2)),
        ("room_humidity_percent", shown(room_humidity_percent, 2)),
    ];
    // Why it was not read now, before its own problem, when there are both; the problem once,
    // when the note already gives its words (a read that failed for that very problem).
    snapshot.note = match (note, &health.problem) {
        (Some(note), Some(problem)) if note.contains(problem.as_str()) => Some(note.to_string()),
        (Some(note), Some(problem)) => Some(format!("{note}; {problem}")),
        (Some(note), None) => Some(note.to_string()),
        (None, Some(problem)) => Some(problem.clone()),
        (None, None) => None,
    };
    snapshot
}

/// **The cell's newest count**, and in grams once calibrated: its load from its empty reading,
/// `(raw - empty_counts) / counts_per_gram`, and the thrust from the zero, as telemetry's.
fn hx711_snapshot(stand: &Stand, looked: &Looked) -> Snapshot {
    let health = cell::health_now();
    let mut snapshot = blank(cell::PART, "gpio", "-");
    snapshot.found = Some(health.last_ready_us.is_some());
    let problem = hx711::probe(&health, looked.now);
    snapshot.state = match (&problem, health.last_ready_us.is_some()) {
        (None, _) => PartState::Running,
        (Some(_), true) => PartState::Failed,
        (Some(_), false) => PartState::Absent,
    };
    snapshot.rate_hz = match health.interval_us {
        Some(interval) if interval > 0 => Some(1.0e6 / interval as f32),
        _ => None,
    };
    snapshot.age_ms = sensor_lines::age_ms(looked.now, health.last_ready_us);
    let raw = match looked.cell {
        Some(sample) => Some(sample.raw),
        None => None,
    };
    let load_g = match (raw, stand.parameters.empty_counts, stand.parameters.counts_per_gram) {
        (Some(raw), Some(empty), Some(per_gram)) if per_gram != 0.0 => Some((raw as f32 - empty) / per_gram),
        _ => None,
    };
    let thrust_g = match raw {
        Some(raw) => stand.cell.thrust_of(raw, &stand.parameters),
        None => None,
    };
    let raw_text = match raw {
        Some(raw) => raw.to_string(),
        None => "-".to_string(),
    };
    snapshot.fields = vec![("raw_counts", raw_text), ("load_g", shown(load_g, 2)), ("thrust_g", shown(thrust_g, 2))];
    snapshot.note = problem;
    snapshot
}

/// **The tower's part as its probe sees it**, from its thread's status: running while its probe
/// finds nothing, failed once found, absent before.
fn tower_state(part: &str, found: bool) -> (PartState, Option<String>) {
    let problem = tower::probe(part);
    let state = match (&problem, found) {
        (None, _) => PartState::Running,
        (Some(_), true) => PartState::Failed,
        (Some(_), false) => PartState::Absent,
    };
    (state, problem)
}

/// **The wake's pressure**, the last telemetry line's mean of the SDP810's reads, before its zero
/// line, and its own temperature, read at its stream's start, with that reading's own age.
fn sdp810_snapshot(stand: &Stand, looked: &Looked) -> Snapshot {
    let health = tower::status().sdp;
    let mut snapshot = blank("sdp810", "tower", "0x25");
    let found = health.product.is_some() || health.streaming;
    snapshot.found = Some(found);
    let (state, problem) = tower_state("sdp810", found);
    snapshot.state = state;
    let period_us = stand.parameters.telemetry_period_ms as i64 * 1000;
    if period_us > 0 {
        snapshot.rate_hz = Some(tower::reads_per_line(period_us) as f32 * 1.0e6 / period_us as f32);
    }
    let (pressure_pa, line_us) = match stand.last_line {
        Some((time_us, values)) if values.wake_pa.is_some() => (values.wake_pa, Some(time_us)),
        _ => (None, None),
    };
    snapshot.age_ms = sensor_lines::age_ms(looked.now, line_us);
    let temperature_age = sensor_lines::whole_or_dash(sensor_lines::age_ms(looked.now, health.temperature_us));
    snapshot.fields = vec![
        ("pressure_pa", shown(pressure_pa, 3)),
        ("temperature_c", shown(health.temperature_c, 1)),
        ("temperature_age_ms", temperature_age),
    ];
    snapshot.note = problem;
    snapshot
}

/// **Each axis's acceleration in the stand's axes**, x along the cell, z up, in g: the last
/// telemetry line's mean of each of the sensor's axes, put in the stand's by
/// `stand.vibration_axes` as its files are; and the vibration's RMS less the mean, as telemetry's.
/// Then its bus's times over the last 10 s, as the tower's thread published them: a poll's and a
/// burst's mean, call to return, and the mean gap between a transfer's return and the next one's
/// call; and what a critical section cost on the thread's core, and the interrupt mask alone, as
/// it measured them when it started (drivers/tower_bus.rs, "How to read it on the board").
fn qmi8658c_snapshot(stand: &Stand, looked: &Looked) -> Snapshot {
    let status = tower::status();
    let health = status.qmi;
    // Each cost as a whole number of ns, or `-` before the thread has measured it.
    let (critical_section_ns, interrupt_mask_ns) = match status.critical_sections {
        Some(costs) => (Some(i64::from(costs.critical_section_ns)), Some(i64::from(costs.interrupt_mask_ns))),
        None => (None, None),
    };
    let address = match health.address {
        Some(address) => format!("0x{address:02X}"),
        None => "-".to_string(),
    };
    let mut snapshot = blank("qmi8658c", "tower", &address);
    let found = health.address.is_some();
    snapshot.found = Some(found);
    let (state, problem) = tower_state("qmi8658c", found);
    snapshot.state = state;
    snapshot.rate_hz = health.rate_hz;
    let (means, vibration_mg, line_us) = match stand.last_line {
        Some((time_us, values)) if values.axes_mean_counts.is_some() => (values.axes_mean_counts, values.vibration_mg, Some(time_us)),
        _ => (None, None, None),
    };
    snapshot.age_ms = sensor_lines::age_ms(looked.now, line_us);
    // Each mean rounded to a whole count, half a milli-g, and turned into the stand's axes by the
    // same rule as every sample of the files ([`experiment::axes::Axes::stand`]).
    let stand_g: [Option<f32>; 3] = match means {
        Some(means) => {
            let mut counts = [0i16; 3];
            for (axis, mean) in means.iter().enumerate() {
                counts[axis] = mean.round().clamp(i16::MIN as f64, i16::MAX as f64) as i16;
            }
            let turned = tower::vibration_axes().stand(counts);
            [
                Some(turned[0] as f32 / qmi8658::COUNTS_PER_G),
                Some(turned[1] as f32 / qmi8658::COUNTS_PER_G),
                Some(turned[2] as f32 / qmi8658::COUNTS_PER_G),
            ]
        }
        None => [None; 3],
    };
    snapshot.fields = vec![
        ("x_g", shown(stand_g[0], 3)),
        ("y_g", shown(stand_g[1], 3)),
        ("z_g", shown(stand_g[2], 3)),
        ("vibration_mg", shown(vibration_mg, 1)),
        ("poll_us", sensor_lines::whole_or_dash(health.mean_poll_us)),
        ("burst_us", sensor_lines::whole_or_dash(health.mean_burst_us)),
        ("gap_us", sensor_lines::whole_or_dash(health.mean_gap_us)),
        ("critical_section_ns", sensor_lines::whole_or_dash(critical_section_ns)),
        ("interrupt_mask_ns", sensor_lines::whole_or_dash(interrupt_mask_ns)),
    ];
    snapshot.note = problem;
    snapshot
}

/// **A microphone's level while its bus runs**: the A-weighted level over the last 0.5 s less its
/// offset, as the status line's, while its samples say it hears; never a bus started for it.
fn microphone_snapshot(name: &'static str, looked: &Looked) -> Snapshot {
    let position = match name.strip_prefix("microphone_") {
        Some(position) => position,
        None => name,
    };
    let Some(bus) = recorder::bus_of(position) else {
        let mut snapshot = blank(name, "i2s", "-");
        snapshot.note = Some(format!("no bus for {position}"));
        return snapshot;
    };
    let status = microphone::status(bus as u8);
    let mut snapshot = blank(name, &format!("i2s{bus}"), "-");
    snapshot.found = match status.verdict {
        Some(Verdict::Live) => Some(true),
        Some(_) => Some(false),
        None => None,
    };
    let problem = microphone::probe(bus as u8);
    snapshot.state = match (status.start_error, status.started_us, &problem, status.verdict) {
        (Some(_), _, _, _) => PartState::Failed,
        (None, None, _, _) => PartState::Idle,
        (None, Some(_), None, _) => PartState::Running,
        // Judged and found wanting: failed; not judged yet, just started: running.
        (None, Some(_), Some(_), Some(_)) => PartState::Failed,
        (None, Some(_), Some(_), None) => PartState::Running,
    };
    snapshot.note = match snapshot.state {
        PartState::Idle => Some(
            "its bus is stopped: the buses run while an experiment, record, a probe or a listen needs them, never for sensor".to_string(),
        ),
        _ => problem,
    };
    // Live, its level less its offset; otherwise none, as the status line gives none.
    let level = match (status.verdict, status.level_db, status.started_us) {
        (Some(Verdict::Live), Some(level), Some(_)) => Some(level - recorder::offset_db(position)),
        _ => None,
    };
    snapshot.rate_hz = match status.started_us {
        Some(_) => status.rate_hz,
        None => None,
    };
    let last = match status.started_us {
        Some(_) => status.last_buffer_us,
        None => None,
    };
    snapshot.age_ms = sensor_lines::age_ms(looked.now, last);
    snapshot.fields = vec![("level_dba", shown(level, 1))];
    snapshot
}

/// **The ESC**: the electrical speed of its latest good reply, the motor's speed from it with the
/// pole pairs known, and the temperature of its latest telemetry packet with that packet's age.
/// Its packets' voltage and current are left out: meaningless on this ESC (protocol.md, "The
/// ESC's speed and packet").
fn esc_snapshot(stand: &Stand, looked: &Looked) -> Snapshot {
    let mut snapshot = blank("esc", "dshot", "-");
    let good_replies = LINE.good_replies.load(Ordering::Relaxed);
    snapshot.found = Some(good_replies > 0 || looked.esc_count > 0);
    let sending = LINE.sending.load(Ordering::Relaxed);
    let problem = dshot::probe();
    snapshot.state = match (sending, &problem) {
        (false, _) => PartState::Idle,
        (true, None) => PartState::Running,
        (true, Some(_)) => PartState::Failed,
    };
    snapshot.rate_hz = match sending {
        true => Some(LINE.frames_per_s.load(Ordering::Relaxed) as f32),
        false => None,
    };
    // **Both speeds from one look at the line, by the motor's own rule** (motor.rs, `Motor::rpm`):
    // while good replies keep coming, the latest's electrical speed and, with the pole pairs
    // known, the motor's; past `FRESH_REPLY_MS` neither, so that a disarmed ESC's last spin is
    // never shown as its speed now. The reply's age either way. Its stamp is in milliseconds since
    // boot, as the line keeps it, read before the clock, so that `motor::age_ms` is never negative
    // across their wrap after 49 days.
    let (electrical_rpm, rpm, reply_age_ms) = match good_replies {
        0 => (None, None, None),
        _ => {
            let last_good = LINE.last_good_ms.load(Ordering::Acquire);
            let age = motor::age_ms(machine::uptime_ms(), last_good);
            let electrical = LINE.electrical_rpm.load(Ordering::Relaxed);
            match age <= motor::FRESH_REPLY_MS {
                true => {
                    let rpm = match stand.parameters.pole_pairs {
                        Some(pairs) if pairs > 0 => Some((electrical as f32 / pairs as f32).round() as i64),
                        _ => None,
                    };
                    (Some(electrical as i64), rpm, Some(age as i64))
                }
                false => (None, None, Some(age as i64)),
            }
        }
    };
    snapshot.age_ms = reply_age_ms;
    // The packet's temperature is a whole number of degrees, as the ESC sends it.
    let (temperature_c, packet_us) = match looked.esc {
        Some(packet) => (Some(packet.temperature_c as i64), Some(packet.time_us)),
        None => (None, None),
    };
    snapshot.fields = vec![
        ("electrical_rpm", sensor_lines::whole_or_dash(electrical_rpm)),
        ("rpm", sensor_lines::whole_or_dash(rpm)),
        ("temperature_c", sensor_lines::whole_or_dash(temperature_c)),
        ("temperature_age_ms", sensor_lines::whole_or_dash(sensor_lines::age_ms(looked.now, packet_us))),
    ];
    let left_out = "its telemetry's voltage and current are meaningless on this ESC, not shown";
    snapshot.note = match (sending, problem) {
        (false, _) => Some(format!("no frames go to it, so it does not answer: it answers while armed; {left_out}")),
        (true, Some(problem)) => Some(format!("{problem}; {left_out}")),
        (true, None) => Some(left_out.to_string()),
    };
    snapshot
}

/// **The chip's own temperature**, the board's health's last second (health.rs).
fn chip_snapshot(stand: &Stand, looked: &Looked) -> Snapshot {
    let row = stand.health.last();
    let mut snapshot = blank("chip", "-", "-");
    let started = stand.health.has_sensor();
    snapshot.found = Some(started);
    // A sensor whose driver never started was never found: absent, as protocol.md words it.
    snapshot.state = match started {
        true => PartState::Running,
        false => PartState::Absent,
    };
    snapshot.rate_hz = Some(1.0);
    let time_us = match row.chip_c {
        Some(_) => Some(row.time_us),
        None => None,
    };
    snapshot.age_ms = sensor_lines::age_ms(looked.now, time_us);
    snapshot.fields = vec![("temperature_c", shown(row.chip_c, 1))];
    if !started {
        snapshot.note = Some("its sensor did not start at boot, as warning chip_temperature said".to_string());
    }
    snapshot
}

/// **The supply as the board judges it**: the mean of the INA226's results of the last second and
/// the lowest of them, the PD setting it matches at rest, and the voltage held at rest.
fn supply_snapshot(stand: &Stand, looked: &Looked) -> Snapshot {
    let health = &looked.bus_parts.ina226;
    let mut snapshot = blank("supply", "-", "-");
    snapshot.found = Some(health.found);
    snapshot.state = bus_state(health, looked.supply_second.is_some());
    snapshot.rate_hz = Some(1_000_000.0 / ina226::RESULT_PERIOD_US);
    let time_us = match looked.ina226 {
        Some(result) => Some(result.time_us),
        None => None,
    };
    snapshot.age_ms = sensor_lines::age_ms(looked.now, time_us);
    let (mean_mv, lowest_mv) = match looked.supply_second {
        Some(second) => (Some(second.mean_mv), Some(second.lowest_mv)),
        None => (None, None),
    };
    let setting_v = match stand.motor.supply_setting_v {
        Some(volts) => volts.to_string(),
        None => "-".to_string(),
    };
    snapshot.fields = vec![
        ("supply_mv", shown(mean_mv, 0)),
        ("lowest_mv", shown(lowest_mv, 0)),
        ("setting_v", setting_v),
        ("rest_mv", shown(stand.motor.rest_mv, 0)),
    ];
    if looked.supply_second.is_none() {
        snapshot.note = Some("no INA226 result in the last second".to_string());
    }
    snapshot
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
    let firmware = crate::FIRMWARE_VERSION;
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
    // The first after boot sets the clock; later ones move it only between
    // experiments (protocol.md, `time`): an experiment's files are dated by
    // the clock in force at its Start, which its config.json keeps.
    if stand.sequencer.running() && stand.wall.is_some() {
        lines::ok("time", &format!("time_us={now}"));
        return;
    }
    stand.wall = Some((unix_ms - now / 1000, offset_min));
    stand.clock = Some(Clock { set_time_us: now, unix_ms, utc_offset_min: offset_min, by: stand.asker.name() });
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
    // This client's own (protocol.md: "sets which lines this client
    // receives").
    let current = stand.show_of(stand.asker);
    let mut telemetry = current.telemetry;
    let mut status = current.status;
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
    stand.set_show(stand.asker, Show { telemetry, status });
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
    // The ESC's latest packet's voltage and current as it sent them, which
    // the telemetry line leaves out (drivers/esc_telemetry_packet.rs).
    let (esc_voltage_mv, esc_current_ma) = match shared.esc {
        Some(packet) => (Some(packet.voltage_mv), Some(packet.current_ma)),
        None => (None, None),
    };
    drop(shared);
    let text = match name {
        "supply_mv" => Maybe(supply_mv.map(|millivolts| millivolts.round() as i64)).to_string(),
        "supply_setting_v" => Maybe(stand.motor.supply_setting_v).to_string(),
        "supply_top_rpm" => {
            Maybe(supply_mv.map(|millivolts| (stand.parameters.kv * millivolts / 1000.0).round() as i64)).to_string()
        }
        "kv_source" => stand.config.kv_source(),
        "weighed_mass_g" => Fixed(stand.cell.weighed_mass_g(&stand.parameters), 2).to_string(),
        "room_pressure_pa" => Fixed(room.pressure_pa, 0).to_string(),
        "room_temperature_c" => Fixed(room.temperature_c, 2).to_string(),
        // The part the room's temperature is from now, as `sensor` names it, `-` for none.
        "room_temperature_from" => match room.temperature_from {
            Some(part) => part.word().to_string(),
            None => "-".to_string(),
        },
        "room_humidity_percent" => Fixed(room.humidity_percent, 1).to_string(),
        "esc_voltage_mv" => Maybe(esc_voltage_mv).to_string(),
        "esc_current_ma" => Maybe(esc_current_ma).to_string(),
        "firmware" => crate::FIRMWARE_VERSION.to_string(),
        "uptime_s" => (lines::now_us() / 1_000_000).to_string(),
        "reset_reason" => restart::reset_reason_name().to_string(),
        "clock" => stand.clock_text(lines::now_us()),
        "card_free_mb" => Maybe(stand.card.free_mb()).to_string(),
        // As `experiment state` and the status line give them (sequencer.rs).
        "experiment" => Maybe(stand.sequencer.experiment()).to_string(),
        "experiment_state" => stand.sequencer.state_word().to_string(),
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
    // `replace` puts the trial in and answers the parameters as they were.
    let before = std::mem::replace(&mut stand.parameters, trial);
    for (name, _) in &fields {
        if !stand.set_since_boot.iter().any(|known| known == name) {
            stand.set_since_boot.push(name.to_string());
        }
    }
    let mut shown: Vec<String> = fields
        .iter()
        .map(|(name, _)| format!("{name}={}", stand.parameters.get(name).unwrap_or_default()))
        .collect();
    // A change of `cell_rating_g` clears the calibration (parameters.rs): the reply names each
    // value it cleared, after the ones set, so that a page or a script sees what was lost.
    let calibration = [
        ("counts_per_gram", before.counts_per_gram.is_some(), stand.parameters.counts_per_gram.is_some()),
        ("empty_counts", before.empty_counts.is_some(), stand.parameters.empty_counts.is_some()),
        ("moving_mass_g", before.moving_mass_g.is_some(), stand.parameters.moving_mass_g.is_some()),
    ];
    for (name, was_set, is_set) in calibration {
        // `*field`: the field is a `&str` in a borrowed tuple, compared as the text it is.
        let named = fields.iter().any(|(field, _)| *field == name);
        if was_set && !is_set && !named {
            shown.push(format!("{name}={}", stand.parameters.get(name).unwrap_or_default()));
        }
    }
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
    // The file as written comes back on its own channel, for the board's copy.
    let (written, waiting) = channels::channel();
    let sent = send_card_job(stand, "save", "no_card", move |card| {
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
                // The main loop may have stopped listening: nothing to do then.
                let _ = written.send(Written { config: saved.config, set: None });
                lines::ok("save", "");
            }
            Err(problem) => lines::error("save", "card_error", &problem),
        }
    });
    if sent {
        stand.config_writes.push(waiting);
    }
}

/// **`config`, and `config set name=<name> text=<value>`** (protocol.md,
/// "Commands"): config.json's own members, crates/experiment's members.rs, for
/// the device page's config.json panel.
fn config_command(stand: &mut Stand, rest: &str) {
    let rest = rest.trim();
    if rest.is_empty() {
        list_members(stand);
        return;
    }
    // `set`, then its fields after a space: `settings` is no sub-command.
    match rest.strip_prefix("set") {
        Some(arguments) if arguments.is_empty() || arguments.starts_with(' ') => set_member(stand, arguments),
        _ => lines::error("config", "syntax", "config | config set name=<name> text=<value>"),
    }
}

/// **`config`**: an `item member` line for each member, in the table's order,
/// with its value as the board's copy holds it (`-` for none, a space in a
/// text as `%20`), its kind, its range and its help, then the count. From the
/// board's copy, so it answers with no card, and in an experiment too. **The
/// help goes in the list**, unlike `parameters`': its thirty lines come to
/// about 4.7 KB with no value set and 5.4 KB with every value at its longest,
/// under the 8 KB a client's queue holds (web.rs); the device page asks for it
/// once `parameters` has answered, never beside it.
fn list_members(stand: &mut Stand) {
    // A write that has ended since the last pass: the list shows it.
    stand.take_written();
    for member in members::MEMBERS.iter() {
        lines::say!(
            "item member name={} value={} kind={} range={} text={}",
            member.name,
            stand.config.member_text(member.name),
            member.takes.kind(),
            member.takes.range(),
            member.help
        );
    }
    lines::ok("config", &format!("count={}", members::MEMBERS.len()));
}

/// **`config set name=<name> text=<value>`**: the value is everything after
/// `text=`, spaces and all, checked by the members' table (`bad_argument` with
/// its words); then the refusals `save` gives, for the same reasons -- `busy`
/// while a recording, a zero, an average or a listen holds the card, a restart
/// waits, the card still mounts or its config.json has not been read since,
/// `no_card` without one; `experiment_running` came before dispatch
/// ([`refused_in_an_experiment`]). The write runs on the card's thread
/// ([`config::write_member`]): the file read again, the member set at its
/// dotted path, the file written whole; its copy then becomes the board's,
/// and the main loop answers `ok config set` ([`Stand::take_written`]).
fn set_member(stand: &mut Stand, arguments: &str) {
    let usage = "config set name=<name> text=<value>";
    let Some(fields) = lines::fields(arguments) else {
        lines::error("config set", "syntax", usage);
        return;
    };
    let mut name = None;
    let mut text = None;
    for (key, value) in fields {
        match key {
            "name" => name = Some(value),
            "text" => text = Some(value),
            _ => {
                lines::error("config set", "syntax", usage);
                return;
            }
        }
    }
    let (Some(name), Some(text)) = (name, text) else {
        lines::error("config set", "syntax", usage);
        return;
    };
    let value = match members::check(name, text) {
        Ok(value) => value,
        Err(why) => {
            lines::error("config set", "bad_argument", &why);
            return;
        }
    };
    if let Some(why) = card_busy(stand) {
        lines::error("config set", "busy", why);
        return;
    }
    if stand.card.mounted && (stand.config_waiting.is_some() || !stand.config_settled) {
        lines::error("config set", "busy", "config.json not read yet: a set now would write over what it holds");
        return;
    }
    if !stand.card.mounted {
        lines::error("config set", "no_card", "no card mounted: config.json is on the card");
        return;
    }
    let asker = lines::reply_to();
    let name = name.to_string();
    let (written, waiting) = channels::channel();
    let sent = send_card_job(stand, "config set", "no_card", move |card| {
        if !card.mounted() {
            lines::error("config set", "no_card", "no card mounted: config.json is on the card");
            return;
        }
        let started = Instant::now();
        let outcome = config::write_member(&name, &value);
        let took = started.elapsed();
        if took > card::SLOW_WRITE {
            lines::warning("card_slow", &format!("config.json took {} ms to write", took.as_millis()));
        }
        match outcome {
            Ok(config) => {
                let set = SetReply { asker, name, value: value.line() };
                // The main loop may have stopped listening: nothing to do then.
                let _ = written.send(Written { config, set: Some(set) });
            }
            Err((code, why)) => lines::error("config set", code, &why),
        }
    });
    if sent {
        stand.config_writes.push(waiting);
    }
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
        // A download reads the card on its own thread (web.rs).
        if web::downloading() {
            lines::error("card", "busy", "not while a download from the card runs");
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

/// `card test size_mb=<n>`: n MB written and read back in 32 KB pieces, or
/// the longest the heap gives down to 4 KB, which the reply names; not while
/// armed, and stopped if the ESC is armed while it runs; `busy` when the RAM
/// the DMA reaches has no 4 KB in one piece for its buffer (drivers/card.rs,
/// `Card::test`).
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
                    "test size_mb={size_mb} piece_kb={} write_mb_per_s={:.2} longest_write_ms={} read_mb_per_s={:.2}",
                    result.piece_bytes / 1024,
                    result.write_mb_per_s,
                    result.longest_write_ms,
                    result.read_mb_per_s
                );
                lines::ok("card", &fields);
            }
            // No buffer for the test: what the heap holds now, in the words of
            // the report's event and the Wi-Fi's start event, so that the
            // refusal says what was short. A pattern can match a tuple's
            // first member by its value, `"busy"`, and bind the second.
            Err(("busy", why)) => {
                let memory = report::memory_words(journal::memory_now());
                lines::error("card", "busy", &format!("{why}: {memory}; try again later"));
            }
            Err((code, problem)) => lines::error("card", code, &problem),
        }
    });
}

/// `card eject`: unmount, so that the card can come out. Every job closes its
/// files before it ends, so none is open when this one runs.
fn card_eject(stand: &mut Stand) {
    stand.config_settled = false;
    send_card_job(stand, "card", "card_error", |card| {
        // Claimed here, as the job runs: checked only when the command
        // arrived, a download begun since would read the volume this
        // unmount tears down.
        if !web::hold_card() {
            lines::error("card", "busy", "a download from the card runs: eject once it has ended");
            return;
        }
        match card.unmount() {
            Ok(()) => lines::ok("card", "eject"),
            Err(problem) => lines::error("card", "card_error", &problem),
        }
        web::release_card();
    });
}

/// `card mount`: mount it again, after an eject or a card put in.
fn card_mount(stand: &mut Stand) {
    // Starting the card's slot rewrites the SD host's clock, which the C6's
    // slot shares: a C6 transfer it breaks, esp_hosted answers by restarting
    // the board (drivers/card.rs, "The shared host"). Not with the motor in
    // play, then.
    stand.config_settled = false;
    send_card_job(stand, "card", "card_error", |card| {
        // Judged here, as the job runs, not when the command arrived: the
        // ESC may have been armed meanwhile. And by the C6's link having
        // started at all this boot, not by the access point running: the
        // link carries traffic in every state after its start.
        if LINE.sending.load(Ordering::Relaxed) && wifi::link_started() {
            lines::error("card", "card_error", "not while frames go to the ESC with the Wi-Fi's link up: a mount can restart the board; disarm first");
            return;
        }
        match card.mount() {
            card::State::Mounted => lines::ok("card", "mount"),
            _ => {
                let problem = match card.problem() {
                    Some(problem) => problem.to_string(),
                    None => "not mounted".to_string(),
                };
                lines::error("card", "card_error", &problem);
            }
        }
    });
    // A newly mounted card's config.json is read, as at boot, before any
    // `save` may write it (take_config applies it).
    if let Some(jobs) = stand.card_jobs.as_ref() {
        let (reply, waiting) = channels::channel();
        let sent = jobs.send(move |card| {
            let _ = reply.send(BootRead { loaded: read_config(card), recovered: None });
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
    // Never the experiment that runs or waits, nor a folder holding it
    // (protocol.md): the sequencer knows which that is, and before Start
    // exists there is none.
    if action == "delete" {
        if let Some(why) = stand.sequencer.delete_refused(&path) {
            lines::error("file", "experiment_running", &why);
            return;
        }
    }
    if let Some(why) = card_busy(stand) {
        lines::error("file", "busy", why);
        return;
    }
    // A file being downloaded may be the one deleted (web.rs).
    if action == "delete" && web::downloading() {
        lines::error("file", "busy", "not while a download from the card runs");
        return;
    }
    if !stand.card.mounted {
        lines::error("file", "no_card", "no card mounted");
        return;
    }
    send_card_job(stand, "file", "no_card", move |_card| {
        // A delete claims the card as it runs (the file may be the one a
        // download begun since is reading); a list or a get only reads.
        let deleting = action == "delete";
        if deleting && !web::hold_card() {
            lines::error("file", "busy", "a download from the card runs: delete once it has ended");
            return;
        }
        let done = match action.as_str() {
            "list" => files::list(&path).map(|count| format!("list folder={path} files={count}")),
            "get" => files::get(&path).map(|(bytes, crc)| format!("get path={path} bytes={bytes} crc32={crc:08x}")),
            _ => files::delete(&path).map(|()| format!("delete path={path}")),
        };
        match done {
            Ok(fields) => lines::ok("file", &fields),
            Err((code, text)) => lines::error("file", code, &text),
        }
        if deleting {
            web::release_card();
        }
    });
}

/// **`experiment new|set|draft|check|list|start|state`** (protocol.md,
/// "Commands"): the sequencer's (sequencer.rs). The Stand's fields are this
/// module's, so this lends it the few it reads, for this one command; each is
/// a separate field, so the borrows of them and of `stand.sequencer` do not
/// overlap.
fn experiment(stand: &mut Stand, rest: &str) {
    // A write of config.json that has ended since the last pass: Start copies
    // the board's copy, so it takes that write first.
    stand.take_written();
    // The line as the client sent it, for events.csv's first row at Start.
    let line = format!("experiment {}", rest.trim());
    let context = sequencer::Context {
        parameters: &stand.parameters,
        config: &stand.config,
        card: stand.card,
        card_jobs: stand.card_jobs.as_ref(),
        card_busy: card_busy(stand),
        // Read since its mount, and no write of it under way: Start copies it.
        config_settled: stand.config_settled && stand.config_waiting.is_none() && stand.config_writes.is_empty(),
        wall: stand.wall,
        clock: stand.clock.clone(),
        supply_rest_mv: stand.motor.rest_mv,
        weighed_mass_g: stand.cell.weighed_mass_g(&stand.parameters),
        armed: stand.motor.armed(),
        motor_inspection_needed: stand.motor.inspection_needed(),
        recorder_idle: stand.recorder.idle() && stand.recorder.buffers_home(),
        last_listen: stand.last_listen,
        asker: stand.asker.name(),
        line: &line,
    };
    stand.sequencer.command(rest, &context);
}

/// **`trip rule=<rule>`** (protocol.md, "Commands"; bringup.md, "The watch"):
/// for bring-up, a rule of the watch fired by hand in an experiment's dwell,
/// with every consequence of its own firing (sequencer.rs, `trip`), answered
/// `ok trip` at once and its `stop` line a pass later. The USB console's alone
/// ([`USB_ONLY`]), and the one such command an experiment lets through
/// ([`refused_in_an_experiment`]), as it acts only in one.
fn trip(stand: &mut Stand, rest: &str) {
    // Exactly one field, `rule=`, naming one of the four rules. `as_slice`
    // lends the fields as a slice, which a *slice pattern* can match:
    // `[("rule", word)]` is a list of exactly one pair whose key is `rule`,
    // `word` bound to its value; any other list falls to `_`.
    let rule = match lines::fields(rest) {
        Some(fields) => match fields.as_slice() {
            [("rule", word)] => WatchRule::from_word(word),
            _ => None,
        },
        None => None,
    };
    let Some(rule) = rule else {
        lines::error("trip", "syntax", &format!("trip {TRIP_USAGE}"));
        return;
    };
    stand.sequencer.trip(rule);
}

/// **`report id=<id>`** (protocol.md, "Commands", "The report"): an
/// experiment's results.json written again, on the card's thread, from its
/// points.csv, config.json and events.csv and the size of its folder
/// (crate::report): the run's summary and every dwell, and no base, which the
/// report reads none of. Outside an experiment only
/// ([`refused_in_an_experiment`]). Refused in this order: anything but `id=`,
/// `base=` among it, `syntax`; an id that is not an experiment's,
/// `bad_argument`; the card busy, a download from it, or less internal RAM
/// free than a report may take, or too little of it that the DMA reaches for
/// the report's buffers, `busy`; no card mounted, `no_card`. Then the job is
/// sent, and answers when it has written the file, or why not.
fn report_command(stand: &mut Stand, rest: &str) {
    // Exactly `id=`: a slice pattern names the one list it takes, `[("id",
    // id)]`, one pair whose key is `id`; any other field, `base=` an earlier
    // firmware took among them, is a syntax error like a word it never knew.
    let asked = match lines::fields(rest) {
        Some(fields) => match fields.as_slice() {
            [("id", id)] => Some(*id),
            _ => None,
        },
        None => None,
    };
    let Some(id) = asked else {
        lines::error("report", "syntax", &format!("report {REPORT_USAGE}"));
        return;
    };
    // An id names one folder of experiments/, never a path that leads
    // elsewhere: the crate's rule (files.rs, `is_experiment_id`).
    if !experiment::files::is_experiment_id(id) {
        lines::error("report", "bad_argument", &format!("{id} is not an experiment's id: <YYYY-MM-DD>_<HHMM>_<name>"));
        return;
    }
    if let Some(why) = card_busy(stand) {
        lines::error("report", "busy", why);
        return;
    }
    // A download reads the card on its own thread (web.rs); the job takes
    // the card against one begun since, too.
    if web::downloading() {
        lines::error("report", "busy", "not while a download from the card runs");
        return;
    }
    // The report's buffers are internal RAM that the DMA reaches, which the
    // Wi-Fi shares (report.rs, `LEAST_FREE_HEAP_BYTES`).
    if let Some(short) = report::short_of_memory(journal::memory_now()) {
        lines::error("report", "busy", &report::busy_text(short));
        return;
    }
    if !stand.card.mounted {
        lines::error("report", "no_card", "no card mounted");
        return;
    }
    // When it is made, by the `time` line in force; `null` in results.json
    // without one.
    let made = match &stand.clock {
        Some(clock) => Some(experiment::files::iso_8601(clock, lines::now_us())),
        None => None,
    };
    let id = id.to_string();
    REPORTING.store(true, Ordering::Release);
    // The guard goes into the job: dropped at its end, or with the job when
    // the card's thread never runs it, so that the flag cannot stay up.
    let reporting = Reporting;
    send_card_job(stand, "report", "no_card", move |card| {
        report_on_card(card, &id, made);
        // Down only now, after the job's last line: an experiment started
        // from here on opens a tap that no line of this report reaches.
        drop(reporting);
    });
}

/// **What lowers [`REPORTING`]**: a value with no fields, whose `Drop` --
/// the code Rust runs when a value goes, at the end of its scope or when
/// whatever owns it is dropped -- clears the flag.
struct Reporting;

impl Drop for Reporting {
    fn drop(&mut self) {
        REPORTING.store(false, Ordering::Release);
    }
}

/// **`report`'s job, on the card's thread**: the card held against downloads
/// while results.json is written, and given back on every path; then the
/// reply, `ok report id=<id> duration_ms=<n>` or the refusal's code and words,
/// and the same `event kind=report` the run's end says, the card thread's
/// stack kept and the heap the report began with in its words, to every
/// client. The
/// event reaches no events.csv: `report` runs outside an experiment, so no
/// folder is open, and a rebuilt report's times belong to no run of the
/// experiment's.
fn report_on_card(card: &mut Card, id: &str, made: Option<String>) {
    // An eject queued before this job may have unmounted the card since the
    // command was answered.
    if !card.mounted() {
        lines::error("report", "no_card", "no card mounted");
        return;
    }
    // A download begun since the command arrived would read the file being
    // written: refused then, nothing held.
    if !web::hold_card() {
        lines::error("report", "busy", "a download from the card runs: report once it has ended");
        return;
    }
    // The heap the report begins with, for its event, as the run's end says
    // it.
    let memory = journal::memory_now();
    let started = Instant::now();
    let outcome = report::write(id, made, crate::FIRMWARE_VERSION);
    let duration_ms = started.elapsed().as_millis();
    web::release_card();
    // The least the card's thread has had free of its stack, the report's
    // deepest path now among what it has run (bringup.md, "The first
    // baseline"): said in the event, as the run's end says it.
    let stack_kept = journal::stack_kept_bytes();
    let words = match outcome {
        Ok(written) => {
            lines::ok("report", &format!("id={id} duration_ms={duration_ms}"));
            report::written_text(id, &written, duration_ms)
        }
        Err(refused) => {
            lines::error("report", refused.code, &refused.text);
            report::not_written_text(id, &refused)
        }
    };
    let text = report::with_memory(&report::with_stack_kept(&words, stack_kept), memory);
    lines::say!("event time_us={} kind=report text={text}", lines::now_us());
}

/// **Whether a command waits for the experiment's end** (protocol.md,
/// "Commands"): the USB console's manual control and recordings, all but
/// `trip`; and every command that would write the card or the flash, read the
/// card, talk on the internal bus, listen with the microphones, change the
/// screen or pause the stand's network, which the run owns -- `set` and
/// `config set` too, as an experiment runs with the values it started with.
/// `card status`, `wifi status` and `config` alone only read what is
/// published or held, and answer. The experiment's own sub-commands are the
/// sequencer's to refuse.
fn refused_in_an_experiment(word: &str, line: &str) -> bool {
    // The word after the command's: `card status`, `wifi status`, `config set`.
    let second = match line.split_whitespace().nth(1) {
        Some(second) => second,
        None => "",
    };
    match word {
        "arm" | "disarm" | "speed" | "throttle" | "record" | "zero" | "average" => true,
        // The one USB console's command an experiment lets through: it acts
        // only in an experiment's dwell, and the sequencer refuses it elsewhere.
        "trip" => false,
        "set" | "save" | "restart" | "probe" | "listen" | "scan" | "screen" | "file" => true,
        // An experiment's own report is its last file, written as it closes.
        "report" => true,
        "card" | "wifi" => second != "status",
        "config" => second == "set",
        // The heap's low-water marks are health.csv's `internal_min_kb`: a reset
        // in a run would move them under the run's own rows. The tasks' list
        // holds both cores' scheduling for a millisecond or so (memory.rs).
        "memory" => second == "command=reset" || second == "command=tasks",
        // `sensor command=probe` is `probe`, which talks on the internal bus;
        // `list` and `get` read what the threads published, and in an
        // experiment never read the AHT20.
        "sensor" => line.split_whitespace().any(|word| word == "command=probe"),
        _ => false,
    }
}

/// Why the card must not take new work now, if it must not: a recording, a
/// zero, an average or a listen holds it, a report is being written, or a
/// restart waits. Start, Retry by id, the file and card commands, `save` and
/// `report` answer `busy` with it.
fn card_busy(stand: &Stand) -> Option<&'static str> {
    if stand.restart_pending {
        return Some("a restart is waiting for the card's work to end");
    }
    if stand.recorder.holds_card() {
        return Some("not while a recording runs");
    }
    if stand.cell.averaging() {
        return Some("not while a zero or an average runs");
    }
    if stand.listen_waiting.is_some() {
        return Some("not while a listen runs");
    }
    if REPORTING.load(Ordering::Acquire) {
        return Some("a report is being written");
    }
    if stand.card.attempts == 0 {
        return Some("the card is still mounting");
    }
    None
}

/// Queue a job on the card's thread, or answer the command's error when that
/// thread is not running. The job's lines go to the client whose command
/// sent it: its recipients go with it, and are set around it there. Answers
/// whether it was queued.
fn send_card_job(stand: &Stand, command: &str, code: &str, job: impl FnOnce(&mut Card) + Send + 'static) -> bool {
    let to = lines::reply_to();
    let sent = match stand.card_jobs.as_ref() {
        Some(jobs) => jobs.send(move |card: &mut Card| lines::to_waiting(to, || job(card))),
        None => false,
    };
    if !sent {
        lines::error(command, code, "the card's thread is not running");
    }
    sent
}

/// The boot job, on the card's thread once its mount has ended: the mount's
/// timing as an `event` line, a save that a power cut interrupted finished,
/// then config.json read. `None` without a mounted card.
fn read_config(card: &mut Card) -> Option<config::Loaded> {
    if !card.mounted() {
        return None;
    }
    if let Some(timing) = card.timing() {
        lines::say!(
            "event time_us={} kind=card text=mounted in {} ms, its free space read in {} ms",
            lines::now_us(),
            timing.mount_ms,
            timing.space_ms
        );
    }
    match config::finish_interrupted_write(&config::path()) {
        Ok(Some(note)) => lines::say!("event time_us={} kind=card text={note}", lines::now_us()),
        Ok(None) => {}
        Err(problem) => lines::warning("config", &problem),
    }
    Some(config::load())
}

/// A number rounded to a whole, for a line; `None` stays `None`.
fn whole(value: Option<f32>) -> Option<i64> {
    match value {
        Some(value) if value.is_finite() => Some(value.round() as i64),
        _ => None,
    }
}

/// The `card` line (protocol.md, "Other lines").
fn card_line(status: &card::Status) {
    lines::say!("card state={} free_mb={}", status.state.word(), Maybe(status.free_mb()));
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
        lines::say!(
            "item client name=usb address=- connected_s={} longest_gap_ms={}",
            (now - since) / 1_000_000,
            stand.console_longest_gap_ms
        );
    }
    // Each browser on the WebSocket, its longest silence between pongs.
    for session in web::sessions() {
        if session.closing {
            continue;
        }
        lines::say!(
            "item client name={} address={} connected_s={} longest_gap_ms={}",
            session.client.name(),
            session.address_text(),
            (now - session.opened_us) / 1_000_000,
            session.longest_gap_ms
        );
    }
    lines::ok("clients", "");
}

/// **`memory [command=get]`; `memory command=reset`** (protocol.md, "Commands"; memory.rs): the
/// heap by capability and region by region, every number read before the
/// first line goes out; or every region's low-water mark set to its free
/// bytes now, the moment kept for `memory`'s `least_since_us`; `tasks`, every
/// FreeRTOS task with its core (memory.rs, "The tasks"). The command is
/// a field, `command=`, as `sensor`'s is; a bare `memory` is `command=get`.
/// `reset` and `tasks` are refused in an experiment
/// ([`refused_in_an_experiment`]), and `tasks` while the ESC is armed. The
/// words are matched as one trimmed `&str`, which allocates nothing before the
/// reading.
fn memory_command(stand: &mut Stand, rest: &str) {
    match rest.trim() {
        "" | "command=get" => {
            let reading = memory::read();
            memory::say(&reading, stand.memory_least_since_us);
        }
        "command=reset" => match memory::reset() {
            Ok(()) => {
                stand.memory_least_since_us = lines::now_us();
                lines::ok("memory", &format!("command=reset least_since_us={}", stand.memory_least_since_us));
            }
            Err(why) => lines::error("memory", "failed", &format!("ESP-IDF did not reset the low-water marks: {why}")),
        },
        "command=tasks" => {
            // Guard clauses: the list holds both cores' scheduling, this core's
            // interrupts off, for a millisecond or so, which the DShot line and
            // the tower's stream on this core would lose: never while armed, nor
            // while a recording runs, whose stream that moment would be.
            if stand.motor.armed() {
                lines::error("memory", "armed", "disarm first: listing the tasks holds both cores' scheduling for a millisecond or so");
                return;
            }
            if !stand.recorder.idle() {
                lines::error(
                    "memory",
                    "busy",
                    "not while a recording runs or its files are written: listing the tasks holds both cores' scheduling for a millisecond or so",
                );
                return;
            }
            memory::say_tasks(memory::tasks());
        }
        _ => lines::error("memory", "syntax", "memory [command=get] | memory command=reset | memory command=tasks"),
    }
}

/// An `event` line of kind `client`: a browser came, went or was lost.
fn client_event(text: &str) {
    lines::say!("event time_us={} kind=client text={text}", lines::now_us());
}

/// **`wifi scan [from=<n>] [to=<n>] [duration_s=<n>]`**: listen on channels
/// `from` to `to` (1 to 11) for `duration_s` in all (2 to 60, 11 by
/// default), then an `item channel` line each and the quietest. The stand's
/// network pauses meanwhile, so never while the ESC is armed; the browsers'
/// pong rule waits for it. Answered from the Wi-Fi's thread.
fn wifi_scan(stand: &mut Stand, arguments: &str) {
    if stand.motor.armed() {
        lines::error("wifi", "armed", "a scan pauses the stand's network: disarm first");
        return;
    }
    let Some(fields) = lines::fields(arguments) else {
        lines::error("wifi", "syntax", "wifi scan [from=<n>] [to=<n>] [duration_s=<n>]");
        return;
    };
    let (mut from, mut to, mut duration_s) = (1u8, 11u8, 11u32);
    for (key, value) in fields {
        let parsed = match (key, value.parse::<u32>()) {
            ("from", Ok(channel)) if channel <= 255 => {
                from = channel as u8;
                true
            }
            ("to", Ok(channel)) if channel <= 255 => {
                to = channel as u8;
                true
            }
            ("duration_s", Ok(seconds)) => {
                duration_s = seconds;
                true
            }
            _ => false,
        };
        if !parsed {
            lines::error("wifi", "bad_argument", &format!("{key}={value}: from and to are channels 1 to 11, duration_s 2 to 60"));
            return;
        }
    }
    if !(1..=11).contains(&from) || !(from..=11).contains(&to) || !(2..=60).contains(&duration_s) {
        lines::error("wifi", "bad_argument", "from and to are channels 1 to 11, from first; duration_s 2 to 60");
        return;
    }
    let request = wifi::ScanRequest { from, to, duration_ms: duration_s * 1000, recipients: lines::reply_to() };
    let asked = match stand.wifi.as_ref() {
        Some(wifi) => wifi.scan(request),
        None => false,
    };
    if !asked {
        lines::error("wifi", "refused", "the Wi-Fi's thread is not running");
    }
}

/// `wifi set ...`, `wifi status`, `wifi defaults`, `wifi on`, `wifi off`
/// (protocol.md, "Commands"; wifi.rs).
fn wifi_command(stand: &mut Stand, rest: &str) {
    let (action, arguments) = match rest.trim().split_once(' ') {
        Some((action, arguments)) => (action, arguments.trim()),
        None => (rest.trim(), ""),
    };
    match action {
        "status" => wifi_status(),
        "set" => wifi_set(stand, arguments),
        "defaults" | "on" | "off" => {
            // Its reply has said how it went: `let _` lets the `Result` go.
            let _ = wifi_switch(stand, action);
        }
        "scan" => wifi_scan(stand, arguments),
        _ => lines::error(
            "wifi",
            "syntax",
            "wifi set name=<name> passphrase=<text> channel=<n> power_dbm=<n> address=<address> | wifi status | \
             wifi scan [from=<n>] [to=<n>] [duration_s=<n>] | wifi defaults | wifi on | wifi off",
        ),
    }
}

/// `wifi status`: the settings in use, never the passphrase, whether a
/// restart is pending, and the access point's state.
fn wifi_status() {
    let Some(status) = wifi::status() else {
        lines::error("wifi", "busy", "the Wi-Fi's thread did not start");
        return;
    };
    let pending = wifi::restart_pending();
    let pending_word = match pending {
        true => "yes",
        false => "no",
    };
    let mut fields = format!(
        "status name={} channel={} power_dbm={} address={} restart_pending={pending_word} state={}",
        Maybe(status.name),
        status.channel,
        status.power_dbm,
        status.address,
        status.state.word()
    );
    // While a restart is pending, the settings kept for it too, so that a page reloaded
    // meanwhile shows what the restart will take, and can undo it: the passphrase never, only
    // whether it changes.
    if pending {
        let kept = wifi::Settings::load();
        let kept_name = match kept.network_name() {
            Some(name) => name,
            None => "-".to_string(),
        };
        let passphrase_changes = match wifi::passphrase_changes() {
            true => "yes",
            false => "no",
        };
        fields.push_str(&format!(
            " kept_name={kept_name} kept_channel={} kept_power_dbm={} kept_address={} passphrase_changes={passphrase_changes}",
            kept.channel, kept.power_dbm, kept.address
        ));
    }
    lines::ok("wifi", &fields);
}

/// `wifi set name=<name> passphrase=<text> channel=<n> power_dbm=<n>
/// address=<address>`, any of them: all checked, then all kept in NVS, for
/// the next restart. The answer never shows the passphrase.
fn wifi_set(stand: &mut Stand, arguments: &str) {
    let fields = match lines::fields(arguments) {
        Some(fields) if !fields.is_empty() => fields,
        _ => {
            lines::error("wifi", "syntax", "wifi set name=<name> passphrase=<text> channel=<n> power_dbm=<n> address=<address>");
            return;
        }
    };
    if let Some((code, why)) = flash_write_refused(stand) {
        lines::error("wifi", code, why);
        return;
    }
    // All or none: changed on the settings kept now, stored only if every
    // field was taken.
    let mut settings = wifi::Settings::load();
    for (key, value) in &fields {
        if let Err(why) = settings.change(key, value) {
            lines::error("wifi", "bad_argument", &why);
            return;
        }
    }
    if let Err(why) = settings.store() {
        lines::error("wifi", "nvs", &why);
        return;
    }
    let name = match settings.network_name() {
        Some(name) => name,
        None => "-".to_string(),
    };
    let fields = format!(
        "set name={name} channel={} power_dbm={} address={}",
        settings.channel, settings.power_dbm, settings.address
    );
    lines::ok("wifi", &fields);
}

/// **Why a setting may not be written to NVS now**, if it may not: a flash
/// write stalls both cores, their caches off, for milliseconds, which the
/// DShot line must never see, and a recording's microphones and a zero's or
/// an average's cell should not.
fn flash_write_refused(stand: &Stand) -> Option<(&'static str, &'static str)> {
    if stand.motor.armed() {
        return Some(("armed", "disarm first: keeping a setting writes the flash, which stalls both cores"));
    }
    if !stand.recorder.idle() {
        return Some(("busy", "not while a recording runs or its files are written: a flash write stalls both cores"));
    }
    if stand.cell.averaging() {
        return Some(("busy", "not while a zero or an average runs: a flash write stalls both cores"));
    }
    None
}

/// `wifi defaults`, `wifi on`, `wifi off`: the USB console's alone. The
/// defaults wait for the next restart; on and off act now, and are kept.
/// Answers the code of the refusal it said, if it said one: BOOT's hold,
/// which is `wifi defaults` too, shows it on the screen.
fn wifi_switch(stand: &mut Stand, action: &str) -> Result<(), &'static str> {
    if let Asker::Browser(_) = stand.asker {
        lines::error("wifi", "usb_only", "wifi defaults, on and off are the USB console's alone");
        return Err("usb_only");
    }
    if let Some((code, why)) = flash_write_refused(stand) {
        lines::error("wifi", code, why);
        return Err(code);
    }
    let kept = match action {
        "defaults" => wifi::store_defaults(),
        "on" => wifi::store_off(false),
        _ => wifi::store_off(true),
    };
    if let Err(why) = kept {
        lines::error("wifi", "nvs", &why);
        return Err("nvs");
    }
    // The Wi-Fi's thread does the rest, and says how it went in an `event`
    // or a `wifi` warning: the C6 can take seconds to answer.
    let asked = match (action, stand.wifi.as_ref()) {
        ("defaults", _) => true,
        ("on", Some(wifi)) => wifi.turn_on(),
        (_, Some(wifi)) => wifi.turn_off(),
        (_, None) => false,
    };
    if !asked {
        lines::warning("wifi", "the Wi-Fi's thread is not running: the setting is kept for the next restart");
    }
    lines::ok("wifi", action);
    Ok(())
}

/// **What the BOOT held screen says of a refusal of `wifi defaults`**, by
/// its reply's code.
fn refusal_of(code: &str) -> Refusal {
    match code {
        "experiment_running" => Refusal::Experiment,
        "armed" => Refusal::Armed,
        "busy" => Refusal::Busy,
        // `nvs`, the flash refusing the write. `usb_only` never comes: the
        // hold runs as the USB console's own.
        _ => Refusal::Flash,
    }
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
    // No download may start from now on; one already running is waited for
    // by the restart's job, before it unmounts.
    web::refuse_downloads();
}

/// The inputs as they are now, for a command that acts outside a pass.
fn current_inputs(stand: &Stand) -> Inputs {
    // The vibration ceiling's newest window first, before the shared readings are locked: it
    // may work out the levels of blocks the tower's thread has handed over, which that thread
    // must never wait for (tower::ceiling_window).
    let vibration = tower::ceiling_window();
    let shared = readings::lock();
    let now = lines::now_us();
    // A command's arming reads no heartbeat; the pass's rules take theirs
    // from Stand::heartbeat.
    Inputs {
        now_us: now,
        ina226: shared.ina226,
        ina226_count: shared.ina226_count,
        supply_mv: shared.supply_mv(now),
        heartbeat: Heartbeat::Console { last_line_us: stand.console_line_us },
        thrust: cell_thrust(&stand.cell, shared.cell, shared.cell_count, &stand.parameters),
        propeller_g: propeller_g(&stand.cell, &stand.parameters),
        vibration,
    }
}

/// **The propeller's weight for the force stop**, in g: the cell's last
/// weighing, 0 before there is one or when it read below zero, so that it
/// never lightens the load the stop judges.
fn propeller_g(cell: &Cell, parameters: &Parameters) -> f32 {
    match cell.weighed_mass_g(parameters) {
        Some(mass_g) if mass_g > 0.0 => mass_g,
        _ => 0.0,
    }
}

/// **The newest cell result's thrust**, with its count, for the motor's
/// force stop: `None` without a result, a zero or a calibration. `?` on an
/// `Option` returns `None` from the function at the first one missing.
fn cell_thrust(cell: &Cell, sample: Option<CellSample>, count: u32, parameters: &Parameters) -> Option<(u32, f32)> {
    let sample = sample?;
    let thrust = cell.thrust_of(sample.raw, parameters)?;
    Some((count, thrust))
}
