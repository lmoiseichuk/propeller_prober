//! propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//!
//! **The experiment's setup on the board** (doc/protocol.md, "Commands", the `experiment` rows,
//! and "Points"): `experiment new`, `set`, `draft`, `check`, `list` and `state`, on the rules of
//! the experiment crate (crates/experiment). The crate holds every rule -- the fields and their
//! ranges (its `draft`), the findings, the plan and the setup page's limits (its `check`), the
//! JSON reader (its `json`), the folders' names (its `files`) -- and this module writes none of
//! them again: it keeps the draft, hands the crate the board's facts, prints what the crate
//! answers, and reads from an experiment's config.json only the members it lists.
//!
//! **Why "sequencer"**: a crate and a module of one name hide each other from the crate's root,
//! so with the crate called `experiment`, this module may not be `experiment.rs`. It will run the
//! experiment's steps too, once Start exists.
//!
//! **One draft, the board's**: `experiment new` makes it, `experiment set` changes it, all or
//! none, and every client sees the same one, so that a page reloaded mid-setup, or a second
//! browser, reads it back with `experiment draft`. It is kept in RAM: a restart forgets it.
//!
//! **The card is its own thread's** (drivers/card.rs), and the main loop never waits on it:
//! `experiment list` is a card job that prints its own lines there, to the client that asked, as
//! `file list` does; and `set ... copy_points=yes` asks the card's thread for the base's numbers,
//! which come back on a channel that a later pass reads ([`Sequencer::pass`]), and only then is
//! the set answered.
//!
//! **An error names its sub-command** (the pages' contract), as the `ok` line does: `error
//! experiment check code=no_draft text=...`. Replies carry no request's id, so the word after
//! `experiment` tells a page which of its requests failed.
//!
//! **No run exists yet**: nothing here arms the ESC, turns the motor or records, and a browser
//! may send every one of these commands. The experiment's state is `idle`, with no experiment,
//! and `experiment state`, the readings and the status line all take it from here, so that the
//! run, when it comes, changes one place. `file delete` asks [`Sequencer::delete_refused`] the
//! same way: it refuses nothing until a run can hold a folder.

use std::fs;
use std::io;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use experiment::check::{self, Board, Conditions};
use experiment::json::{self, Json};
use experiment::{draft, files, ConfigState, ExperimentState, Kind, Microphone, PointNumbers, Position, RunParameters, Setup};

use crate::config::{self, Config};
use crate::drivers::card::{self, Card};
use crate::lines::{self, Maybe};
use crate::parameters::Parameters;
use crate::readings;
use crate::recorder;
use crate::tower;
use crate::web::Recipients;

/// **The sub-commands and their arguments**, for `help` and a `syntax` error.
pub const USAGE: &str = "new kind=propeller|baseline | set <field>=<value> ... | draft | check | list | state";

/// What the error says when there is no draft yet.
const NO_DRAFT: &str = "no draft: experiment new kind=propeller|baseline makes one";

/// **The sub-commands protocol.md has that come with the run**: answered `unknown_command`, as a
/// command this firmware does not have is.
const LATER: [&str; 5] = ["start", "points", "retry", "end", "note"];

/// **How long a `set ... copy_points=yes` waits for the card's thread** to read the base: past
/// this, something long runs there (a `card test`, a large `file delete`), and the set is
/// refused `busy`, the draft as it was.
const BASE_PATIENCE_US: i64 = 10_000_000;

/// **What `copy_points=yes` brings into the draft** (the crate's `draft::copy_points`): the base's
/// five numbers and `points_from`, the base they came from. The `set`'s reply names them.
const COPIED: [&str; 6] = ["start_rpm", "top_rpm", "step_up_rpm", "step_down_rpm", "down_offset_rpm", "points_from"];

/// An error's code and its words, as `error experiment <sub> code= text=` prints them.
type Refused = (&'static str, String);

/// **What the `experiment` commands read of the Stand**, lent by console.rs for one command. The
/// Stand's fields are console.rs's own; this names the few the setup needs. What else the check
/// needs -- the supply, the room's air, the microphones, the tower's sensors -- their threads
/// publish for any reader (readings.rs, recorder.rs, tower.rs), and [`board`] reads it there.
///
/// `<'a>` is a *lifetime*: the references inside live as long as the borrow of the Stand they
/// were taken from, and the compiler holds every use of a `Context` to that.
pub struct Context<'a> {
    /// The parameters in use: a new draft's dwell, and the check's.
    pub parameters: &'a Parameters,
    /// The device's config.json as read at boot: the motor's lowest steady speed, the stand's
    /// modes.
    pub config: &'a Config,
    /// The card as its thread last published it, and the way to that thread.
    pub card: card::Status,
    pub card_jobs: Option<&'a card::Jobs>,
    /// Why the card may take no new work now, if it may not: a recording, a zero or an average
    /// holds it, the boot's mount has not ended, or a restart waits (console.rs, `card_busy`).
    pub card_busy: Option<&'static str>,
    /// The wall clock, once a `time` line has set it: Unix milliseconds at boot, and the minutes
    /// east of UTC.
    pub wall: Option<(i64, i32)>,
    /// The supply's setting, matched at rest.
    pub supply_setting_v: Option<u32>,
    /// The propeller as the cell weighs it.
    pub weighed_mass_g: Option<f32>,
}

/// **The experiment as the board holds it**: the draft, and a `set` waiting for its base's
/// numbers from the card.
pub struct Sequencer {
    /// The setup being drafted, the board's one copy; `None` before `experiment new`.
    draft: Option<Setup>,
    /// A `set ... copy_points=yes` waiting for the card's thread to read the base.
    base_read: Option<BaseRead>,
}

/// **A `set` with `copy_points=yes`, waiting for the base's numbers.** All or none: the draft the
/// set would leave is held here, and takes the draft's place only once the numbers have come.
/// Meanwhile `new` and `set` answer `busy`, so nothing else can change the draft under it.
struct BaseRead {
    /// The draft as the set's fields leave it, before the base's numbers.
    draft: Setup,
    /// The base's id, from the draft: whose config.json the numbers come from.
    base_id: String,
    /// The fields the set named, each with the text it was given, in order: for the reply.
    named: Vec<(String, String)>,
    /// The card's thread's answer: the base's five numbers, or why not.
    numbers: Receiver<Result<PointNumbers, Refused>>,
    /// Who asked: the reply goes to that client alone, from a pass.
    reply_to: Recipients,
    asked_us: i64,
}

impl Sequencer {
    /// No draft, nothing waiting: the board after a start.
    pub fn new() -> Sequencer {
        Sequencer { draft: None, base_read: None }
    }

    /// **`experiment <sub> [arguments]`**: each sub-command to its handler.
    pub fn command(&mut self, rest: &str, context: &Context) {
        // The sub-command, then its arguments: `split_once` cuts at the first space.
        let (sub, arguments) = match rest.trim().split_once(' ') {
            Some((sub, arguments)) => (sub, arguments.trim()),
            None => (rest.trim(), ""),
        };
        match sub {
            "new" => self.new_draft(arguments, context),
            "set" => self.set(arguments, context),
            "draft" => self.show_draft(),
            "check" => self.check(context),
            "list" => list(context),
            "state" => self.show_state(),
            // A `match` arm with a guard: taken only when the `if` after the pattern holds.
            _ if LATER.contains(&sub) => refuse(sub, "unknown_command", "not in this firmware yet: it comes with the experiment's run"),
            // No sub-command this firmware or protocol.md knows: the word is not repeated, as it
            // may be anything, a `key=value` included.
            _ => lines::error("experiment", "syntax", &format!("experiment {USAGE}")),
        }
    }

    /// **Once a pass**: a waiting `set` answered once the card's thread has read its base's
    /// numbers, or once it has waited too long; the answer goes to the client that sent it.
    pub fn pass(&mut self, now_us: i64) {
        let Some(waiting) = self.base_read.as_ref() else {
            return;
        };
        let read = match waiting.numbers.try_recv() {
            Ok(read) => read,
            Err(TryRecvError::Empty) if now_us - waiting.asked_us < BASE_PATIENCE_US => return,
            Err(TryRecvError::Empty) => Err((
                "busy",
                format!(
                    "the card's thread did not read the base in {} s: something long runs there; nothing changed",
                    BASE_PATIENCE_US / 1_000_000
                ),
            )),
            Err(TryRecvError::Disconnected) => Err(("no_card", "the card's thread went without reading the base; nothing changed".to_string())),
        };
        // `take` moves the waiting set out and leaves `None`: it is answered now, either way.
        let Some(waiting) = self.base_read.take() else {
            return;
        };
        match read {
            Ok(numbers) => {
                // The base's numbers into the draft the set left, which then becomes the draft.
                let mut changed = waiting.draft;
                draft::copy_points(&mut changed, &waiting.base_id, &numbers);
                let fields = set_reply(&changed, &waiting.named, true);
                lines::to(waiting.reply_to, || answer("set", &fields));
                self.draft = Some(changed);
            }
            Err((code, text)) => lines::to(waiting.reply_to, || refuse("set", code, &text)),
        }
    }

    /// **The experiment's state**, for `experiment state`, the `experiment_state` reading and the
    /// status line: `idle` until Start exists, which nothing in this firmware does yet.
    pub fn state(&self) -> ExperimentState {
        ExperimentState::Idle
    }

    /// **The running or last experiment's id**, the `experiment` reading: none until Start exists.
    pub fn experiment(&self) -> Option<&str> {
        None
    }

    /// **Why `file delete path=<path>` may not run**, if it may not: the path is the folder of
    /// the experiment that runs or waits after a stop, a file inside it, or a folder that holds
    /// it (protocol.md, `file delete`: "never the running experiment"). No run exists before
    /// Start, so this refuses nothing yet: it is the hook the run fills through its state.
    pub fn delete_refused(&self, path: &str) -> Option<String> {
        let id = match (self.state(), self.experiment()) {
            (ExperimentState::Running | ExperimentState::Waiting, Some(id)) => id,
            _ => return None,
        };
        // The card's FAT tells no upper case from lower, so neither does the comparison; a slash
        // at either end is no part of a name.
        let folder = files::folder(id).to_ascii_lowercase();
        let named = path.trim().trim_matches('/').to_ascii_lowercase();
        let in_it = named == folder || named.starts_with(&format!("{folder}/"));
        let holds_it = folder.starts_with(&format!("{named}/"));
        match in_it || holds_it {
            true => Some(format!("{path}: {} is the experiment that runs or waits", files::folder(id))),
            false => None,
        }
    }

    /// **`experiment new kind=propeller|baseline`**: a new draft, every field at its default (the
    /// crate's `draft::new`), the dwell from the parameter `dwell_s`. It replaces any draft there
    /// was.
    fn new_draft(&mut self, arguments: &str, context: &Context) {
        if self.base_read.is_some() {
            refuse("new", "busy", "a set waits for its base's numbers from the card");
            return;
        }
        let fields = match lines::fields(arguments) {
            Some(fields) => fields,
            None => {
                refuse("new", "syntax", "experiment new kind=propeller|baseline");
                return;
            }
        };
        let mut kind = None;
        for (key, value) in fields {
            if key != "kind" {
                refuse("new", "bad_argument", &format!("experiment new takes kind alone, not {key}"));
                return;
            }
            match Kind::from_word(value) {
                Some(found) => kind = Some(found),
                None => {
                    refuse("new", "bad_argument", &format!("kind takes propeller or baseline, not {value}"));
                    return;
                }
            }
        }
        let Some(kind) = kind else {
            refuse("new", "syntax", "experiment new kind=propeller|baseline");
            return;
        };
        // protocol.md takes a new draft from the last setup too, the newest experiment's
        // config.json; the board writes none until Start exists, so there is no last setup to
        // read (`None`), and every field starts at its default.
        self.draft = Some(draft::new(kind, context.parameters.dwell_s, None));
        answer("new", "");
    }

    /// **`experiment set <field>=<value> ...`**: the crate's `draft::set`, all or none, and a
    /// reply naming each field as the draft now holds it. With `copy_points=yes` the base's five
    /// numbers are read from its config.json first, on the card's thread, and the set is
    /// answered once they have come ([`Sequencer::pass`]).
    fn set(&mut self, arguments: &str, context: &Context) {
        if self.base_read.is_some() {
            refuse("set", "busy", "a set waits for its base's numbers from the card");
            return;
        }
        let Some(current) = self.draft.as_ref() else {
            refuse("set", "no_draft", NO_DRAFT);
            return;
        };
        let fields = match lines::fields(arguments) {
            Some(fields) if !fields.is_empty() => fields,
            _ => {
                refuse("set", "syntax", "experiment set <field>=<value> ...");
                return;
            }
        };
        // All or none: the crate sets every field on a copy and answers the first refusal, the
        // copy then dropped and the draft as it was. `&fields` lends the list as the slice of
        // pairs `draft::set` takes.
        let mut changed = current.clone();
        let outcome = match draft::set(&mut changed, &fields) {
            Ok(outcome) => outcome,
            Err(refusal) => {
                refuse("set", refusal.code, &refusal.text);
                return;
            }
        };
        // Owned copies of what was named: a reply that waits for the card outlives this line.
        let mut named = Vec::new();
        for (field, text) in &fields {
            named.push((field.to_string(), text.to_string()));
        }
        if !outcome.copy_points {
            answer("set", &set_reply(&changed, &named, false));
            self.draft = Some(changed);
            return;
        }
        // `copy_points=yes`: the crate has checked that a base is named, in this set or before.
        let base_id = match &changed.base {
            Some(base_id) => base_id.clone(),
            None => {
                refuse("set", "bad_argument", "copy_points=yes needs a base");
                return;
            }
        };
        let Some(jobs) = card_ready(context, "set") else {
            return;
        };
        let (reply, numbers) = mpsc::channel();
        let wanted = base_id.clone();
        // `move` gives the closure its own `reply` and `wanted`: it runs later, on the card's
        // thread, long after this function has returned.
        let sent = jobs.send(move |card: &mut Card| {
            // The main loop may have stopped waiting: nothing to do then.
            let _ = reply.send(base_points(card, &wanted));
        });
        if !sent {
            refuse("set", "no_card", "the card's thread is not running");
            return;
        }
        self.base_read = Some(BaseRead {
            draft: changed,
            base_id,
            named,
            numbers,
            reply_to: lines::reply_to(),
            asked_us: lines::now_us(),
        });
    }

    /// **`experiment draft`**: the draft as one `ok` line, `description` last.
    fn show_draft(&self) {
        let Some(setup) = self.draft.as_ref() else {
            refuse("draft", "no_draft", NO_DRAFT);
            return;
        };
        answer("draft", &draft_fields(setup));
    }

    /// **`experiment check`**: the crate's findings on the draft as `check` lines, refusals
    /// first, then the reply with their counts, the plan's figures and the setup page's limits.
    /// The crate decides everything; this hands it the parameters and the board as they are.
    fn check(&self, context: &Context) {
        let Some(setup) = self.draft.as_ref() else {
            refuse("check", "no_draft", NO_DRAFT);
            return;
        };
        let parameters = run_parameters(context.parameters);
        let board = board(context);
        let checked = check::check(setup, &parameters, &board);
        let limits = check::limits(setup, &parameters, &board);
        for line in checked.lines() {
            lines::say!("{line}");
        }
        answer("check", &format!("{} {}", checked.reply_fields(), limits.reply_fields()));
    }

    /// **`experiment state`**: the running or last experiment, for a page that joins late -- its
    /// id, its state, its kind and name, the last stop's reason and value, and the stop's banner,
    /// `-` for each it does not have. Before Start exists there is none: `id=- state=idle`.
    fn show_state(&self) {
        let fields = format!(
            "id={} state={} kind=- name=- stop_reason=- stop_value=- text=-",
            Maybe(self.experiment()),
            self.state().word()
        );
        answer("state", &fields);
    }
}

// --- the replies ----------------------------------------------------------------------------

/// `ok experiment <sub> [fields]`.
fn answer(sub: &str, fields: &str) {
    lines::ok(&format!("experiment {sub}"), fields);
}

/// `error experiment <sub> code=<code> text=<words>`: the sub-command named (the module's
/// comment says why).
fn refuse(sub: &str, code: &str, text: &str) {
    lines::error(&format!("experiment {sub}"), code, text);
}

/// **The draft's fields as `experiment draft` gives them**: `kind`; every field `set` takes, in
/// the crate's order (`draft::SETTABLE`), but `copy_points`, an action with no value, and the
/// description; then `points_from`, which `copy_points=yes` sets; and the description last, as
/// the one field whose value holds spaces must be (protocol.md, "Transport", Lines). Each value
/// is the crate's `draft::value`, which `set` takes back unchanged; `-` for none.
fn draft_fields(setup: &Setup) -> String {
    let mut names = vec!["kind"];
    for field in draft::SETTABLE {
        if field != "copy_points" && field != "description" {
            names.push(field);
        }
    }
    names.push("points_from");
    names.push("description");
    let mut fields = Vec::new();
    for name in names {
        let shown = match draft::value(setup, name) {
            Some(shown) => shown,
            None => "-".to_string(),
        };
        fields.push(format!("{name}={shown}"));
    }
    fields.join(" ")
}

/// **The `ok experiment set` fields**: each field the set named, once, in the order given, as
/// the draft now holds it; after `copy_points=yes` the base's numbers and `points_from` it
/// brought; the description last, the one field whose value holds spaces.
fn set_reply(setup: &Setup, named: &[(String, String)], copied: bool) -> String {
    let mut order: Vec<&str> = Vec::new();
    let mut described = false;
    for (field, _) in named {
        if field == "description" {
            described = true;
            continue;
        }
        if !order.contains(&field.as_str()) {
            order.push(field);
        }
    }
    if copied {
        for field in COPIED {
            if !order.contains(&field) {
                order.push(field);
            }
        }
    }
    if described {
        order.push("description");
    }
    let mut fields = Vec::new();
    for field in order {
        let shown = match draft::value(setup, field) {
            Some(shown) => shown,
            // `copy_points` is an action, not a field: shown as it was given, `yes` or `no`.
            None => given(named, field),
        };
        fields.push(format!("{field}={shown}"));
    }
    fields.join(" ")
}

/// The text the set gave a field, the last when it was given twice; `-` when it was not given.
fn given(named: &[(String, String)], field: &str) -> String {
    let mut text = "-".to_string();
    for (name, value) in named {
        if name == field {
            text = value.clone();
        }
    }
    text
}

// --- the board's facts, for the check ------------------------------------------------------------

/// **The parameters in use, as the crate takes them** (its `RunParameters`): the same names,
/// filled one for one, every field written out -- no `..Default::default()` -- so that a field
/// the crate adds stops the build here rather than arriving as a default. The microphones are the
/// kept positions, each with its swap-test offset (recorder.rs).
fn run_parameters(parameters: &Parameters) -> RunParameters {
    let mut microphones = Vec::new();
    for word in parameters.microphones.split(',') {
        // `set` takes only the three positions, so every word is one.
        if let Some(position) = Position::from_word(word) {
            microphones.push(Microphone { position, offset_db: recorder::offset_db(word) });
        }
    }
    RunParameters {
        pole_pairs: parameters.pole_pairs,
        shunt_milliohm: parameters.shunt_milliohm,
        throttle_margin: parameters.throttle_margin,
        ramp_up_rpm_per_s: parameters.ramp_up_rpm_per_s,
        ramp_down_rpm_per_s: parameters.ramp_down_rpm_per_s,
        arm_ms: parameters.arm_ms,
        cell_rating_g: parameters.cell_rating_g,
        counts_per_gram: parameters.counts_per_gram,
        empty_counts: parameters.empty_counts,
        moving_mass_g: parameters.moving_mass_g,
        range_percent: parameters.range_percent,
        force_limit_percent: parameters.force_limit_percent,
        power_soft_percent: parameters.power_soft_percent,
        power_hard_limit_w: parameters.power_hard_limit_w,
        charger_current_ma: parameters.charger_current_ma,
        telemetry_period_ms: parameters.telemetry_period_ms,
        kv: parameters.kv,
        microphones,
        watch_thrust_percent: parameters.watch_thrust_percent,
        watch_power_percent: parameters.watch_power_percent,
        watch_sound_db: parameters.watch_sound_db,
        watch_sound_ms: parameters.watch_sound_ms,
        watch_speed_percent: parameters.watch_speed_percent,
        watch_speed_ms: parameters.watch_speed_ms,
    }
}

/// **What the check needs from the board**, as it is now: the clock, the card's free space, the
/// supply, the motor's lowest steady speed and the stand's modes from config.json, the weighed
/// mass, and which sensors answer.
fn board(context: &Context) -> Board {
    let now_us = lines::now_us();
    // The readings' lock, held only to copy two values out: the supply over the last second, and
    // the room's air. The braces end the guard's life, which unlocks it.
    let (supply_mv, room) = {
        let shared = readings::lock();
        (shared.supply_mv(now_us), shared.room)
    };
    // kv × the supply's voltage, the unloaded top speed, as `get supply_top_rpm` gives it, here
    // unrounded: the check compares the top with it, and its reply rounds it.
    let supply_top_rpm = match supply_mv {
        Some(millivolts) => Some(context.parameters.kv * millivolts / 1000.0),
        None => None,
    };
    // The kept microphones reading only zeros now.
    let mut silent_microphones = Vec::new();
    for word in context.parameters.microphones.split(',') {
        if let Some(position) = Position::from_word(word) {
            if recorder::silent(word) {
                silent_microphones.push(position);
            }
        }
    }
    let (wake_sensor, vibration_sensor) = tower::running();
    let mut room_sensors_missing = Vec::new();
    if room.pressure_pa.is_none() {
        room_sensors_missing.push("BMP280".to_string());
    }
    if room.temperature_c.is_none() {
        room_sensors_missing.push("SHT45".to_string());
    }
    // The wall clock now, in Unix milliseconds, once a `time` line has set it.
    let date_unix_ms = match context.wall {
        Some((unix_ms_at_boot, _)) => Some(unix_ms_at_boot + now_us / 1000),
        None => None,
    };
    Board {
        clock_set: context.wall.is_some(),
        card_free_bytes: free_bytes(&context.card),
        supply_top_rpm,
        lowest_steady_rpm: context.config.lowest_steady_rpm(),
        modes_hz: context.config.modes_hz(),
        weighed_mass_g: context.weighed_mass_g,
        silent_microphones,
        wake_sensor,
        vibration_sensor,
        room_sensors_missing,
        // Today's conditions, compared with a base's. The ESC's settings and RPM range are
        // config.json's `esc` members, which bring-up has not written yet.
        today: Conditions {
            date_unix_ms,
            room_temperature_c: room.temperature_c,
            supply_setting_v: context.supply_setting_v,
            firmware: Some(env!("FIRMWARE_VERSION").to_string()),
            pole_pairs: context.parameters.pole_pairs,
            kv: Some(context.parameters.kv),
            esc_settings: None,
            esc_rpm_range: None,
        },
        // The base's conditions would come from its config.json, which this milestone does not
        // read for the check: without them the check gives no base's warning, and the base's id
        // stays in the draft all the same.
        base: None,
    }
}

/// The card's free space in bytes, while it is mounted and well: the check's `card_full` holds
/// it against the experiment's size and 64 MB more.
fn free_bytes(status: &card::Status) -> Option<u64> {
    match (status.state, status.space) {
        (card::State::Mounted, Some(space)) => Some(space.free_bytes),
        _ => None,
    }
}

// --- the card's part ---------------------------------------------------------------------------

/// **The card's thread, when the card may take a job now**; else the sub-command's error, and
/// `None`.
fn card_ready<'a>(context: &Context<'a>, sub: &str) -> Option<&'a card::Jobs> {
    if let Some(why) = context.card_busy {
        refuse(sub, "busy", why);
        return None;
    }
    if !context.card.mounted {
        refuse(sub, "no_card", "no card mounted");
        return None;
    }
    match context.card_jobs {
        Some(jobs) => Some(jobs),
        None => {
            refuse(sub, "no_card", "the card's thread is not running");
            None
        }
    }
}

/// **`experiment list`**: a card job, as every card access is. The job prints its own lines, to
/// the client that asked: who that is goes with it.
fn list(context: &Context) {
    let Some(jobs) = card_ready(context, "list") else {
        return;
    };
    let reply_to = lines::reply_to();
    let sent = jobs.send(move |card: &mut Card| {
        // `to_waiting`: a card job may wait for a slow browser to take its lines (lines.rs).
        lines::to_waiting(reply_to, || list_on_card(card));
    });
    if !sent {
        refuse("list", "no_card", "the card's thread is not running");
    }
}

/// **The experiments on the card**, on the card's thread: an `item experiment` line for each
/// folder in `experiments/`, oldest first, then the count. A card without `experiments/` has no
/// experiment yet, which is no error.
fn list_on_card(card: &mut Card) {
    if !card.mounted() {
        refuse("list", "no_card", "no card mounted");
        return;
    }
    let ids = match experiment_folders() {
        Ok(ids) => ids,
        Err(problem) => {
            refuse("list", "card_error", &problem);
            return;
        }
    };
    for id in &ids {
        lines::say!("item experiment id={id} {}", listed_fields(id));
    }
    answer("list", &format!("count={}", ids.len()));
}

/// **The folders in `experiments/`**, sorted: an id begins with its date and time, so the order
/// is the order they were started in. A folder whose name a line cannot carry -- a space in it,
/// or a character outside ASCII, which only a computer could have put there -- is passed over:
/// the board makes every id of letters, digits, `-` and `_`.
fn experiment_folders() -> Result<Vec<String>, String> {
    let folder = card::path(files::FOLDER);
    let entries = match fs::read_dir(&folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("{}: {error}", files::FOLDER)),
    };
    let mut ids = Vec::new();
    for entry in entries {
        // An entry that could not be read is passed over, as files.rs's `list` does.
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };
        let is_folder = match entry.metadata() {
            Ok(metadata) => metadata.is_dir(),
            Err(_) => false,
        };
        // experiments/running.txt, and any other file, is no experiment.
        if !is_folder {
            continue;
        }
        // `into_string` answers the name as text, or an `Err` for one that is not UTF-8.
        let name = match entry.file_name().into_string() {
            Ok(name) => name,
            Err(_) => continue,
        };
        if is_word(&name) {
            ids.push(name);
        }
    }
    ids.sort();
    Ok(ids)
}

/// **One experiment's fields in its `item experiment` line**, from its config.json.
///
/// **Member by member**, not with the crate's `read_experiment`, which refuses a whole file for
/// one member missing: a list shows what the card holds, and a folder written in an older format,
/// or edited by a person, should still show its kind, state and name. Each value is checked as
/// the crate words it (`Kind`, `ConfigState`, `yes` or `no`), and a text is printed only when it
/// is one word, as anything else would break the line; `-` otherwise. A folder without a
/// config.json that reads as a JSON object is listed all the same, every field but its id `-`.
fn listed_fields(id: &str) -> String {
    let top = match config_members(id) {
        Ok(top) => top,
        Err(_) => return "kind=- state=- name=- propeller=- base=- dry_run=-".to_string(),
    };
    let kind = match text_member(&top, "kind") {
        Some(text) => match Kind::from_word(text) {
            Some(kind) => kind.word(),
            None => "-",
        },
        None => "-",
    };
    let state = match text_member(&top, "state") {
        Some(text) => match ConfigState::from_word(text) {
            Some(state) => state.word(),
            None => "-",
        },
        None => "-",
    };
    let name = match text_member(&top, "name") {
        Some(text) => word(text),
        None => None,
    };
    // The propeller's id is inside its object; a baseline's is empty, or the object `null`.
    let propeller = match json::member(&top, "propeller") {
        Some(Json::Object(propeller)) => match text_member(propeller, "id") {
            Some(text) => word(text),
            None => None,
        },
        _ => None,
    };
    let base = match text_member(&top, "base") {
        Some(text) => word(text),
        None => None,
    };
    let dry_run = match text_member(&top, "dry_run") {
        Some("yes") => "yes",
        Some("no") => "no",
        _ => "-",
    };
    format!(
        "kind={kind} state={state} name={} propeller={} base={} dry_run={dry_run}",
        Maybe(name),
        Maybe(propeller),
        Maybe(base)
    )
}

/// A member's text, when the member is a JSON string; `None` for any other value, or none.
fn text_member<'a>(members: &'a [(String, Json)], key: &str) -> Option<&'a str> {
    match json::member(members, key) {
        Some(Json::Text(text)) => Some(text.as_str()),
        _ => None,
    }
}

/// **The base's five numbers**, for `copy_points=yes`, on the card's thread: its config.json's
/// `sweep` object (protocol.md, "config.json"), the four numbers and the down offset, a number or
/// `null` for the down step.
///
/// **Those five members alone**, not the whole file through the crate's `read_experiment`, which
/// refuses a file for any member missing: protocol.md lets any saved experiment be a base and
/// refuses none ("The base"), so an experiment written before a member was added still lends its
/// points. Their ranges are not judged here: `experiment check` holds every field of the draft
/// to draft.rs's, a copied number among them.
fn base_points(card: &mut Card, id: &str) -> Result<PointNumbers, Refused> {
    if !card.mounted() {
        return Err(("no_card", "no card mounted".to_string()));
    }
    let top = match config_members(id) {
        Ok(top) => top,
        Err((code, text)) => return Err((code, format!("the base's points not read: {text}"))),
    };
    let sweep = match json::member(&top, "sweep") {
        Some(Json::Object(sweep)) => sweep,
        _ => return Err(("bad_argument", format!("the base's points not read: {id}'s config.json has no sweep"))),
    };
    // The four that must be numbers, in `PointNumbers`' order.
    let mut numbers = [0.0f32; 4];
    for (index, key) in ["start_rpm", "top_rpm", "step_up_rpm", "step_down_rpm"].into_iter().enumerate() {
        match number_member(sweep, key) {
            Some(rpm) => numbers[index] = rpm,
            None => {
                return Err(("bad_argument", format!("the base's points not read: {id}'s sweep has no number {key}")));
            }
        }
    }
    let down_offset_rpm = match json::member(sweep, "down_offset_rpm") {
        // `null`, or no member at all: the down step, as in a draft.
        Some(Json::Null) | None => None,
        Some(_) => match number_member(sweep, "down_offset_rpm") {
            Some(rpm) => Some(rpm),
            None => {
                return Err((
                    "bad_argument",
                    format!("the base's points not read: {id}'s sweep has a down_offset_rpm that is no number"),
                ));
            }
        },
    };
    Ok(PointNumbers {
        start_rpm: numbers[0],
        top_rpm: numbers[1],
        step_up_rpm: numbers[2],
        step_down_rpm: numbers[3],
        down_offset_rpm,
    })
}

/// **A member's number**, when the member is a JSON number that an `f32` holds: `parse` reads
/// `1e999` as infinity, which no speed is.
fn number_member(members: &[(String, Json)], key: &str) -> Option<f32> {
    let text = match json::member(members, key) {
        Some(Json::Number(text)) => text,
        _ => return None,
    };
    match text.parse::<f32>() {
        Ok(value) if value.is_finite() => Some(value),
        _ => None,
    }
}

/// **An experiment's config.json as its top-level members**, read from its folder and parsed with
/// the crate's JSON reader: why not, as an error's code and words. Runs on the card's thread.
fn config_members(id: &str) -> Result<Vec<(String, Json)>, Refused> {
    let name = files::CONFIG_JSON;
    let path = card::path(&format!("{}/{name}", files::folder(id)));
    // At most one byte more than config.rs allows a config.json, the device's or an
    // experiment's: a file that large is refused, and never fills the memory.
    let bytes = match config::read_limited(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(("bad_argument", format!("{id} has no {name} on the card")));
        }
        Err(error) => return Err(("card_error", format!("{id}'s {name} not read: {error}"))),
    };
    if bytes.len() > config::LARGEST_FILE {
        return Err(("bad_argument", format!("{id}'s {name} is larger than the {} bytes one may have", config::LARGEST_FILE)));
    }
    let text = match std::str::from_utf8(&bytes) {
        Ok(text) => text,
        Err(_) => return Err(("bad_argument", format!("{id}'s {name} is not text"))),
    };
    // A byte order mark, which some editors put first, is not JSON.
    let text = match text.strip_prefix('\u{feff}') {
        Some(rest) => rest,
        None => text,
    };
    match json::parse(text) {
        Ok(Json::Object(top)) => Ok(top),
        Ok(_) => Err(("bad_argument", format!("{id}'s {name} is not a JSON object"))),
        Err(why) => Err(("bad_argument", format!("{id}'s {name}: {why}"))),
    }
}

/// **Whether a text can be one value of a line**: printable ASCII with no space, not empty
/// (protocol.md, "Transport", Lines). A name read from a file the board did not write may be
/// anything.
fn is_word(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    for character in text.chars() {
        // `'!'..='~'` is printable ASCII less the space.
        if !('!'..='~').contains(&character) {
            return false;
        }
    }
    true
}

/// A text as one value of a line, or `None`, printed `-`, when it is empty or cannot be one.
fn word(text: &str) -> Option<String> {
    match is_word(text) {
        true => Some(text.to_string()),
        false => None,
    }
}
