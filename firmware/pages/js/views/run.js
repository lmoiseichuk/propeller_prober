// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//
// views/run.js: Run, `/run`, the wizard's second step (doc/protocol.md, "The pages", "A stop",
// "After a stop or a reset"): what runs, from the status lines; the points so far, from the
// `dwell` lines, with `experiment points from=<n>` for those this page missed; after a stop, the
// board's banner, then Retry or End, each confirmed inline; a note; at the end, which end and why,
// and the way to its files. `experiment state` is read on entering, after a reconnect, and when a
// status line or an event shows that the experiment or its state changed. The board holds every
// rule: whether Retry needs the inspection is its answer, `inspection_needed`, never this page's
// guess, and `inspected=yes` goes only with the operator's tick. No confirm() and no form: a modal
// would keep STOP from being pressed, and a form's submit would reload the page, which in a run
// with no other client is a heartbeat stop. Markup: index.html's `view-run`.

import * as connection from "../connection.js";
import { shown, numberOf, buildCommand, groupDigits, durationFromSeconds, refusalText, LONGEST_COMMAND_BYTES } from "../lines.js";

/** The states with an experiment to show (protocol.md, the `experiment_state` reading). */
const RUN_STATES = ["running", "waiting", "done", "ended", "interrupted"];
/** The events after which the state is read again: the run's own turns. */
const TURNS = ["start", "stopped", "inspected", "retry", "done", "ended", "interrupted"];
/** The longest note: what a line leaves after its command. */
export const NOTE_LONGEST = LONGEST_COMMAND_BYTES - "experiment note text=".length;
/** Catching up asks again while an answer brings a dwell this page lacked: enough rounds for ten
 *  sweeps of 60 points a leg at 40 dwells an answer, and a firmware that ignores `from` ends it
 *  in two. */
const MOST_ROUNDS = 40;
/** The `dwell` line's fields (protocol.md, "Other lines"): together they tell one dwell from
 *  another, however it came. */
const DWELL_FIELDS = ["sweep", "leg", "point", "rpm", "thrust_g", "power_w", "sound_top_dba", "sound_plane_dba", "sound_bottom_dba", "flags"];
const MICROPHONES = ["top", "plane", "bottom"];
const NO_RUN = "This firmware does not run experiments yet: experiment start, points, retry, end and note come with the experiment's run.";

const STATES = {
  idle: "no experiment runs",
  running: "running",
  waiting: "stopped: it waits for Retry or End",
  done: "done",
  ended: "ended early",
  interrupted: "interrupted by a reset",
};
const KINDS = { propeller: "with a propeller", baseline: "a baseline: the motor alone" };
const PHASES = {
  silence: "the silence: the microphones record the room, the motor still; keep quiet",
  arm: "arming the ESC",
  zero: "a zero: the motor still, the cell averaged",
  ramp: "ramping to the point's speed",
  settle: "settling on the point's speed",
  dwell: "a dwell: recording",
  save: "saving the last dwell",
  turn: "the turn: the motor coasts to a stop between the legs",
};
const RULES = { watch_thrust: "thrust", watch_power: "power", watch_sound: "sound", watch_speed: "speed" };
/** The status line's flags; `dry_run` is the rehearsal's mark instead. */
const FLAGS = {
  above_9v: "above 9 V: full throttle nears breaking a printed propeller",
  in_range: "the propeller ran out of the cell's range: a larger cell would be needed",
  near_power: "the soft power limit was reached",
  throttle_limited: "the throttle is held at its ceiling",
  near_speed_cap: "above 95 % of the speed cap",
  watch_armed: "the watch is armed",
  heartbeat_late: "a client's link is late: past half its liveness timeout",
  hx711_late: "no cell sample for 300 ms",
  lost_sample: "a sample was lost",
  vibration_lost: "vibration samples were missed",
  i2c_error: "an I2C error",
  audio_overrun: "audio lost to an overrun",
  card_error: "a card write failed",
  link_drop: "this page missed some status lines",
};
const TITLES = { waiting: "Stopped", interrupted: "Interrupted by a reset", done: "Done", ended: "Ended" };
const OUTCOMES = {
  waiting: "The motor coasts to a stop and the experiment waits, its stopped points kept and flagged aborted: Retry runs the stopped sweep again from its start, End ends the experiment here.",
  interrupted: "A reset cut it short: a watchdog, a brownout, the charger out or tripping, or the USB console attached. Its files end at their last whole line; Retry runs the interrupted sweep again from its start, or, once every sweep was done, records the silence after alone.",
  done: "Every sweep ran to its end.",
  ended: "It ended early: by End, by a card that failed, by the supply moving from its voltage, or after its silence, real runs being off.",
};
/** An axis's steps, smallest first: 1, 2 and 5 times a power of ten, written out so that every
 *  browser gets the same doubles. */
const STEPS = [0.001, 0.002, 0.005, 0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000, 50000, 100000];

function wordFor(words, word) {
  return Object.prototype.hasOwnProperty.call(words, word) ? words[word] : word;
}

// --- the pure parts, checked by tests.html -------------------------------------------------------

/** "Sweep 1 of 2, up leg, point 6 of 12"; `-` outside a sweep, as in the silence. */
export function progressWords(status) {
  const sweep = shown(status, "sweep");
  if (sweep === "-") {
    return "-";
  }
  const parts = [`Sweep ${sweep}${ofTotal(shown(status, "sweeps"))}`];
  if (shown(status, "leg") !== "-") {
    parts.push(`${shown(status, "leg")} leg`);
  }
  if (shown(status, "point") !== "-") {
    parts.push(`point ${shown(status, "point")}${ofTotal(shown(status, "points"))}`);
  }
  return parts.join(", ");
}

function ofTotal(total) {
  return total === "-" ? "" : ` of ${total}`;
}

export function phaseWords(phase) {
  return wordFor(PHASES, phase);
}

/** A `flags` field's words, commas between them as the board writes them (a semicolon taken too,
 *  as points.csv writes them); none for `-`. */
export function flagList(text) {
  return String(text).split(/[,;]/).map((word) => word.trim()).filter((word) => word !== "" && word !== "-");
}

export function flagWords(flags) {
  return flags.filter((flag) => flag !== "dry_run").map((flag) => wordFor(FLAGS, flag));
}

/** The watch's nearest rule and its share of its band: "power, 18 % of its band". */
export function watchWords(rule, percent) {
  if (rule === "-") {
    return "-";
  }
  return percent === "-" ? wordFor(RULES, rule) : `${wordFor(RULES, rule)}, ${percent} % of its band`;
}

export function powerWords(milliwatts) {
  return milliwatts === null ? "-" : `${(milliwatts / 1000).toFixed(2)} W`;
}

/** A number with so many decimals for the table, or `-`. */
export function fixed(value, decimals) {
  return value === null ? "-" : value.toFixed(decimals);
}

/** A `dwell` line, or an `item dwell` one, as the table and the charts take it: numbers or null,
 *  the loudest microphone, and `key`, the same for one dwell whichever way it came. */
export function dwellOf(line) {
  const levels = MICROPHONES.map((position) => numberOf(line, `sound_${position}_dba`));
  let loudest = null;
  let loudestAt = "-";
  for (let index = 0; index < levels.length; index += 1) {
    if (levels[index] !== null && (loudest === null || levels[index] > loudest)) {
      loudest = levels[index];
      loudestAt = MICROPHONES[index];
    }
  }
  return {
    sweep: numberOf(line, "sweep"),
    leg: shown(line, "leg"),
    point: numberOf(line, "point"),
    rpm: numberOf(line, "rpm"),
    thrust: numberOf(line, "thrust_g"),
    power: numberOf(line, "power_w"),
    levels,
    loudest,
    loudestAt,
    flags: flagList(shown(line, "flags")),
    key: DWELL_FIELDS.map((field) => shown(line, field)).join(" "),
    arrival: 0,
  };
}

/** One experiment's points so far, in the order they came: the next catch-up asks from how many
 *  it holds. */
export function newLog(id) {
  return { id, dwells: [], keys: new Set() };
}

/** A dwell into the log, unless it holds it already: one that ends during a catch-up comes both
 *  live and in the answer. True when it was new. */
export function addDwell(log, line) {
  const dwell = dwellOf(line);
  if (log.keys.has(dwell.key)) {
    return false;
  }
  log.keys.add(dwell.key);
  dwell.arrival = log.dwells.length;
  log.dwells.push(dwell);
  return true;
}

function rank(value) {
  return value === null ? Infinity : value;
}

function legRank(leg) {
  return leg === "up" ? 0 : leg === "down" ? 1 : 2;
}

/** Sweep, then up before down, then the point, then the order they came: a point run again after
 *  a stop sits beside its first attempt. */
function compareDwells(first, second) {
  const steps = [rank(first.sweep) - rank(second.sweep), legRank(first.leg) - legRank(second.leg),
    rank(first.point) - rank(second.point), first.arrival - second.arrival];
  for (const step of steps) {
    // Two missing values give Infinity - Infinity, NaN: equal for this step.
    if (step !== 0 && !Number.isNaN(step)) {
      return step;
    }
  }
  return 0;
}

/** The table's groups, one per sweep and leg, each { title, rows }. */
export function dwellGroups(dwells, sweeps) {
  const groups = [];
  for (const dwell of [...dwells].sort(compareDwells)) {
    const title = `Sweep ${dwell.sweep === null ? "-" : dwell.sweep}${ofTotal(sweeps)}, ${dwell.leg} leg`;
    const last = groups.length === 0 ? null : groups[groups.length - 1];
    if (last !== null && last.title === title) {
      last.rows.push(dwell);
    } else {
      groups.push({ title, rows: [dwell] });
    }
  }
  return groups;
}

/** Retry's line: with the id, an interrupted experiment's Retry by id; `inspected=yes` only once
 *  the operator ticked the inspection. */
export function retryCommand(state, id, inspected) {
  const fields = [];
  if (state === "interrupted" && id !== "-") {
    fields.push(["id", id]);
  }
  if (inspected) {
    fields.push(["inspected", "yes"]);
  }
  return buildCommand(["experiment", "retry"], fields);
}

/** `experiment note text=<text>`, or why not, a note too long said in characters. */
export function noteCommand(typed) {
  const text = String(typed).trim();
  if (text === "") {
    return { line: null, refusal: "the note is empty" };
  }
  if (text.length > NOTE_LONGEST) {
    return { line: null, refusal: `the note has ${text.length} characters, and at most ${NOTE_LONGEST} fit in a line` };
  }
  return buildCommand(["experiment", "note"], [["text", text]]);
}

export function noteRoom(typed) {
  const length = String(typed).trim().length;
  if (length > NOTE_LONGEST) {
    return `${length} characters: ${length - NOTE_LONGEST} more than fit in a line.`;
  }
  return `${length} of ${NOTE_LONGEST} characters.`;
}

/** The heartbeat rule in words (protocol.md, "Limits"): the last live client lost stops the run. */
export function heartbeatWords(clients) {
  if (clients === 1) {
    return "This page is the only client: closing or reloading it, locking the phone or carrying it out of range stops the run. Keep this screen on and this page in front.";
  }
  if (clients !== null && clients > 1) {
    return `${clients} clients are connected: the run stops when the last of them leaves. Keep this screen on and this page in front all the same.`;
  }
  return "The run stops when its last page or console leaves: keep this screen on and this page in front.";
}

/** The stop's banner as the board wrote it; without one, the stop's reason and value. */
export function bannerWords(text, reason, value) {
  if (text !== "-") {
    return text;
  }
  if (reason === "client") {
    return `Stopped by ${value}.`;
  }
  return reason === "-" ? "Stopped: the stand gave no reason; the notices may say more." : `Stopped by the stand: ${reason}, ${value}.`;
}

function sentence(text) {
  return text.endsWith(".") ? text : `${text}.`;
}

/** What the wait or the end says under its title: why, and the stand's own words after an end. */
export function outcomeWords(state, text, eventText) {
  if (!Object.prototype.hasOwnProperty.call(OUTCOMES, state)) {
    return "";
  }
  const parts = [OUTCOMES[state]];
  if (state !== "waiting" && eventText !== "-") {
    parts.push(`The stand said: ${sentence(eventText)}`);
  }
  if (state !== "waiting" && text !== "-") {
    parts.push(`Its last stop: ${sentence(text)}`);
  }
  return parts.join(" ");
}

/** An inline confirmation's words: what the press does and what must hold first. */
export function confirmWords(what, state, inspection, rehearsal) {
  if (what === "end") {
    return "End the experiment here? It stays on the card as it stands, its stopped points flagged aborted, and nothing more of it runs.";
  }
  // The stand asks for an inspection only when the motor may have been turning at the reset or
  // the stop, so a sweep is what runs again.
  if (inspection) {
    const asked = state === "interrupted" ? "Retry the interrupted sweep from its start?" : "Retry the stopped sweep from its start?";
    return `${asked} The stand asks for the propeller's inspection first:`;
  }
  // An interrupted experiment's state does not say how far it went: a reset after the last sweep
  // leaves only the silence after to record, and the motor then stays still.
  if (state === "interrupted") {
    const question = "Retry the interrupted experiment? Its sweep runs again from its start, or only the silence after is recorded once every sweep was done.";
    return rehearsal ? `${question} A simulated run: the motor never turns.` : `${question} The motor may turn: the cage closed, eye protection on, nobody in the rotor's plane.`;
  }
  const question = "Retry the stopped sweep from its start?";
  return rehearsal ? `${question} A simulated run: the motor never turns.` : `${question} The motor turns: the cage closed, eye protection on, nobody in the rotor's plane.`;
}

/** Whether the experiment is a rehearsal, on the board's word alone: its state's `dry_run=yes`,
 *  the `dry_run` flag of the status line while it runs, or a dwell's. Never guessed from an id: a
 *  mark on a run that turns the motor would tell the operator that it does not. */
export function rehearsalOf(stateLine, status, id, dwells) {
  if (shown(stateLine, "dry_run") === "yes") {
    return true;
  }
  if (id !== "-" && shown(status, "experiment") === id && flagList(shown(status, "flags")).includes("dry_run")) {
    return true;
  }
  return dwells.some((dwell) => dwell.flags.includes("dry_run"));
}

function decimalsOf(step) {
  const text = String(step);
  return text.includes(".") ? text.length - text.indexOf(".") - 1 : 0;
}

/** An axis from `low` to `high`: the smallest step of STEPS whose round ends are at most `most`
 *  steps apart, { step, ticks, low, high }. A value alone gets room around it. */
export function niceScale(low, high, most) {
  let bottom = Math.min(low, high);
  let top = Math.max(low, high);
  if (top === bottom) {
    const room = top === 0 ? 1 : Math.abs(top) / 20;
    bottom -= room;
    top += room;
  }
  let step = STEPS[STEPS.length - 1];
  for (const candidate of STEPS) {
    if (Math.ceil(top / candidate) - Math.floor(bottom / candidate) <= most) {
      step = candidate;
      break;
    }
  }
  // Whole multiples of the step, each rounded to its decimals: no 0.30000000000000004.
  const decimals = decimalsOf(step);
  const ticks = [];
  for (let index = Math.floor(bottom / step); index <= Math.ceil(top / step); index += 1) {
    ticks.push(Number((index * step).toFixed(decimals)));
  }
  return { step, ticks, low: ticks[0], high: ticks[ticks.length - 1] };
}

/** A tick's label: whole numbers grouped, "15,000"; others with the step's decimals. */
export function tickText(value, step) {
  const decimals = decimalsOf(step);
  return decimals === 0 ? groupDigits(String(value)) : value.toFixed(decimals);
}

// --- the view ---------------------------------------------------------------------------------------

const element = (id) => document.getElementById(id);
const SVG = "http://www.w3.org/2000/svg";
/** A chart's box in its own units, and the room its tick labels take on the left and below. */
const WIDTH = 300;
const HEIGHT = 160;
const LEFT = 46;
const RIGHT = 22;
const TOP = 8;
const BOTTOM = 24;

let model = noExperiment();   // from `experiment state`, moved on by the events
let stateLine = null;         // the last `ok experiment state` line
let answered = false;         // a state came: until then nothing is said about one
let latest = null;            // the last status line
let lastPair = null;          // its experiment and state, to notice a change
let log = newLog(null);       // the points so far
let caughtUp = false;         // asked for every dwell missed since entering or connecting
let pointsRefusal = null;     // the reply that refused the points so far, or null
let restartSeen = false;      // the stand restarted since the table was read: its list began again
let probed = false;           // `experiment points` asked, with no experiment, on this connection
let runsExperiments = true;   // false once this firmware answered `unknown_command`
let reading = false;
let readAgain = false;
let catching = false;
let confirming = null;        // "retry" or "end", while its confirmation is open
let inspectionAsked = false;  // the stand answered this stop's Retry `inspection_needed`
let noting = false;
let pointsTimer = null;
let visible = false;
let wired = false;
let cancels = [];

function noExperiment() {
  return { id: "-", state: "-", kind: "-", name: "-", stopReason: "-", stopValue: "-", text: "-", eventText: "-" };
}

function make(tag, className, text) {
  const made = document.createElement(tag);
  made.className = className;
  made.textContent = text;
  return made;
}

function svgOf(tag, attributes, text) {
  const made = document.createElementNS(SVG, tag);
  for (const [name, value] of Object.entries(attributes)) {
    made.setAttribute(name, String(value));
  }
  made.textContent = text;
  return made;
}

/** A text changed only when it differs: status lines come twice a second, and a screen reader
 *  may read a replaced text again. */
function put(target, text) {
  if (target.textContent !== text) {
    target.textContent = text;
  }
}

function say(target, text, refused) {
  put(target, text);
  target.classList.toggle("refused", refused);
}

/** The view's own line under its title, hidden while it has nothing to say. */
function message(text, refused) {
  const out = element("run-message");
  say(out, text, refused);
  out.hidden = text === "";
}

function notYet(sub) {
  return `Not in this firmware yet: experiment ${sub} comes with the experiment's run.`;
}

function withUnit(text, unit) {
  return text === "-" ? "-" : `${text} ${unit}`;
}

export function enter() {
  visible = true;
  if (!wired) {
    wire();
    wired = true;
  }
  cancels = [
    connection.on("ready", refresh),
    connection.on("status", takeStatus),
    connection.on("event", takeEvent),
    connection.on("dwell", takeDwell),
    // A stop from anywhere, Escape's among them: no Retry stays one press away.
    connection.on("stop", closeConfirm),
    connection.on("opened", showControls),
    connection.on("closed", showControls),
  ];
  // Dwells that ended while this view was hidden are asked for.
  caughtUp = false;
  lastPair = null;
  takeStatus(connection.lastStatus());
  renderPoints();
  showNoteRoom();
  if (connection.isReady()) {
    refresh();
  } else {
    message("Waiting for the stand ...", false);
  }
}

export function leave() {
  visible = false;
  for (const cancel of cancels) {
    cancel();
  }
  cancels = [];
  closeConfirm();
  clearTimeout(pointsTimer);
  pointsTimer = null;
}

/** The controls, once: the markup stays between visits. */
function wire() {
  element("run-retry").addEventListener("click", () => openConfirm("retry"));
  element("run-end").addEventListener("click", () => openConfirm("end"));
  element("run-confirm-now").addEventListener("click", confirmNow);
  element("run-confirm-cancel").addEventListener("click", closeConfirm);
  element("run-inspected").addEventListener("change", showConfirm);
  element("run-note-send").addEventListener("click", sendNote);
  element("run-note-text").addEventListener("input", showNoteRoom);
  element("run-note-text").addEventListener("keydown", (key) => {
    if (key.key === "Enter") {
      key.preventDefault();
      sendNote();
    }
  });
  // Kept while the view is hidden too: after a reconnect every dwell missed is asked for, and
  // after a restart the board's list of points began again, so the table is read from its start.
  connection.on("ready", (details) => {
    caughtUp = false;
    probed = false;
    if (details.restarted) {
      restartSeen = true;
    }
  });
}

function refresh() {
  if (visible) {
    readState();
  }
}

// --- the state ------------------------------------------------------------------------------------

/** `experiment state`, one at a time: a change while one is asked asks once more after it. */
async function readState() {
  if (reading) {
    readAgain = true;
    return;
  }
  reading = true;
  readAgain = true;
  // `finally` runs however the block ends, a mistake included: a read left marked as asked would
  // keep every later one from being asked.
  try {
    while (readAgain && visible) {
      readAgain = false;
      const reply = await connection.ask("experiment state");
      if (visible) {
        takeState(reply);
      }
    }
  } finally {
    reading = false;
  }
}

function takeState(reply) {
  if (!reply.ok && reply.code !== "unknown_command") {
    message(`The experiment's state was not read. ${refusalText(reply)}`, true);
    return;
  }
  answered = true;
  message("", false);
  if (!reply.ok) {
    // Said once, in the panel that has no experiment to show.
    runsExperiments = false;
    stateLine = null;
    model = noExperiment();
    render();
    return;
  }
  stateLine = reply.line;
  const id = shown(reply.line, "id");
  if (id !== "-") {
    // A stand that names an experiment runs them, whatever an older firmware answered before.
    runsExperiments = true;
  }
  model = {
    id,
    state: shown(reply.line, "state"),
    kind: shown(reply.line, "kind"),
    name: shown(reply.line, "name"),
    stopReason: shown(reply.line, "stop_reason"),
    stopValue: shown(reply.line, "stop_value"),
    text: shown(reply.line, "text"),
    // An end's words come with its event alone: kept while it is the same experiment.
    eventText: id === model.id ? model.eventText : "-",
  };
  if (id !== log.id || restartSeen) {
    log = newLog(id);
    restartSeen = false;
    caughtUp = false;
    pointsRefusal = null;
    schedulePoints();
  }
  if (model.state !== "waiting" && model.state !== "interrupted") {
    inspectionAsked = false;
  }
  render();
  if (id !== "-" && !caughtUp) {
    catchUp();
  } else if (id === "-" && !probed) {
    probe();
  }
}

/** A status line: the live numbers, and the state read again when its experiment or its state
 *  changed. */
function takeStatus(status) {
  latest = status;
  const pair = `${shown(status, "experiment")} ${shown(status, "experiment_state")}`;
  if (lastPair !== null && pair !== lastPair && connection.isReady()) {
    readState();
  }
  lastPair = pair;
  render();
}

/** The run's own events: a stop's banner at once, an end's words, and the state read again. */
function takeEvent(line) {
  const kind = shown(line, "kind");
  if (!TURNS.includes(kind)) {
    return;
  }
  if (kind === "stopped") {
    model.state = "waiting";
    model.text = shown(line, "text");
    inspectionAsked = false;
    say(element("run-choice-message"), "", false);
  } else if (kind === "done" || kind === "ended" || kind === "interrupted") {
    model.state = kind;
    model.eventText = shown(line, "text");
  }
  render();
  readState();
}

/** With no experiment, `experiment points` once a connection says whether this firmware runs
 *  experiments at all: today's answers `unknown_command`. */
async function probe() {
  probed = true;
  const reply = await connection.ask("experiment points");
  if (reply.line !== null) {
    runsExperiments = reply.code !== "unknown_command";
  }
  if (visible) {
    render();
  }
}

// --- the points so far -------------------------------------------------------------------------------

function takeDwell(line) {
  if (addDwell(log, line)) {
    schedulePoints();
  }
}

/**
 * **The dwells this page missed**, `experiment points from=<n>`, n the count it holds, counted
 * from 0 in the board's order, asked again while an answer brings one it lacked. The answer's
 * `dwell` lines reach takeDwell as they come, like the live ones, and a dwell that came both ways
 * is kept once. A refusal of the first round is said; a later one ends the catching up quietly,
 * the table holding what came.
 */
async function catchUp() {
  if (catching) {
    return;
  }
  catching = true;
  const mine = log;
  let refusal = null;
  try {
    for (let round = 0; round < MOST_ROUNDS; round += 1) {
      const before = mine.dwells.length;
      const reply = await connection.askCommand(["experiment", "points"], [["from", String(before)]]);
      if (!visible || log !== mine) {
        break;
      }
      // Should a firmware send them as `item dwell` lines, parts of the answer.
      for (const item of reply.items) {
        if (item.name === "item" && item.words[0] === "dwell") {
          addDwell(mine, item);
        }
      }
      if (!reply.ok) {
        refusal = round === 0 ? reply : null;
        break;
      }
      if (mine.dwells.length === before) {
        break;
      }
    }
  } finally {
    catching = false;
  }
  if (!visible) {
    return;
  }
  if (log !== mine) {
    // A new experiment, or a restart, began another table meanwhile.
    if (!caughtUp && log.id !== "-") {
      catchUp();
    }
    return;
  }
  // Asked again after a reconnect, not before: a refusal now is a refusal then.
  caughtUp = refusal === null || refusal.line !== null;
  pointsRefusal = refusal;
  schedulePoints();
}

/** One drawing for a burst of dwells, as a catch-up's answer brings forty at once. */
function schedulePoints() {
  if (pointsTimer === null && visible) {
    pointsTimer = setTimeout(() => {
      pointsTimer = null;
      renderPoints();
    }, 150);
  }
}

function renderPoints() {
  const dwells = log.dwells;
  let words = dwells.length === 1 ? "One point so far." : `${dwells.length} points so far.`;
  if (dwells.length === 0) {
    words = "No dwell has ended yet: each point shows here as its dwell ends.";
  }
  if (pointsRefusal !== null) {
    const why = pointsRefusal.code === "unknown_command" ? notYet("points") : `The points before this page joined were not read. ${refusalText(pointsRefusal)}`;
    words = `${why} ${words}`;
  }
  say(element("run-points-note"), words, false);
  element("run-chart-legend").hidden = dwells.length === 0;
  element("run-charts").replaceChildren(...charts(dwells));
  element("run-points-table").hidden = dwells.length === 0;
  element("run-points-rows").replaceChildren(...tableRows(dwellGroups(dwells, shown(latest, "sweeps"))));
}

function tableRows(groups) {
  const rows = [];
  for (const group of groups) {
    const head = make("tr", "group", "");
    const title = make("th", "", group.title);
    title.colSpan = 8;
    head.append(title);
    rows.push(head);
    for (const dwell of group.rows) {
      const row = make("tr", dwell.flags.includes("aborted") ? "aborted" : "", "");
      const texts = [dwell.point === null ? "-" : String(dwell.point), dwell.rpm === null ? "-" : groupDigits(String(dwell.rpm)),
        fixed(dwell.thrust, 2), fixed(dwell.power, 2), ...dwell.levels.map((level) => fixed(level, 1)),
        dwell.flags.filter((flag) => flag !== "dry_run").join(", ")];
      for (const text of texts) {
        row.append(make("td", "", text));
      }
      rows.push(row);
    }
  }
  return rows;
}

/** Thrust, power and the loudest level against the measured speed: three small charts, one unit
 *  each, never two scales on one. An aborted point is left out: its window was cut short. */
function charts(dwells) {
  const drawn = dwells.filter((dwell) => dwell.rpm !== null && !dwell.flags.includes("aborted"));
  if (drawn.length === 0) {
    return [];
  }
  const speeds = drawn.map((dwell) => dwell.rpm);
  const across = niceScale(Math.min(...speeds), Math.max(...speeds), 5);
  return [chart("Thrust, g", drawn, "thrust", true, across), chart("Power at the ESC, W", drawn, "power", true, across),
    chart("The loudest microphone, dBA", drawn, "loudest", false, across)];
}

function chart(title, dwells, field, fromZero, across) {
  const figure = make("figure", "chart", "");
  figure.append(make("figcaption", "", title));
  const points = dwells.filter((dwell) => dwell[field] !== null);
  if (points.length === 0) {
    figure.append(make("p", "hint", "None yet."));
    return figure;
  }
  const values = points.map((dwell) => dwell[field]);
  // Thrust and power from zero, as magnitudes; a level in dB has no zero worth showing.
  const low = fromZero ? Math.min(0, ...values) : Math.min(...values);
  const high = fromZero ? Math.max(0, ...values) : Math.max(...values);
  const up = niceScale(low, high, 5);
  const x = (rpm) => (LEFT + ((rpm - across.low) / (across.high - across.low)) * (WIDTH - LEFT - RIGHT)).toFixed(1);
  const y = (value) => (HEIGHT - BOTTOM - ((value - up.low) / (up.high - up.low)) * (HEIGHT - TOP - BOTTOM)).toFixed(1);
  const plot = svgOf("svg", { viewBox: `0 0 ${WIDTH} ${HEIGHT}`, role: "img", "aria-label": `${title}, against the speed: ${points.length} points, each in the table below` }, "");
  for (const tick of up.ticks) {
    plot.append(svgOf("line", { class: "chart-grid", x1: LEFT, x2: WIDTH - RIGHT, y1: y(tick), y2: y(tick) }, ""));
    plot.append(svgOf("text", { class: "chart-tick", x: LEFT - 6, y: y(tick), "text-anchor": "end", "dominant-baseline": "middle" }, tickText(tick, up.step)));
  }
  for (const tick of across.ticks) {
    plot.append(svgOf("line", { class: "chart-grid", x1: x(tick), x2: x(tick), y1: TOP, y2: HEIGHT - BOTTOM }, ""));
    plot.append(svgOf("text", { class: "chart-tick", x: x(tick), y: HEIGHT - 6, "text-anchor": "middle" }, tickText(tick, across.step)));
  }
  // The up legs first, so that a down leg's open ring stays visible over a filled point.
  for (const down of [false, true]) {
    for (const dwell of points.filter((point) => (point.leg === "down") === down)) {
      const dot = svgOf("circle", { class: down ? "dot-down" : "dot-up", cx: x(dwell.rpm), cy: y(dwell[field]), r: 4 }, "");
      const where = field === "loudest" ? `, at the ${dwell.loudestAt} microphone` : "";
      dot.append(svgOf("title", {}, `Sweep ${dwell.sweep}, ${dwell.leg} leg, point ${dwell.point}: ${groupDigits(String(dwell.rpm))} RPM, ${dwell[field]}${where}`));
      plot.append(dot);
    }
  }
  figure.append(plot);
  return figure;
}

// --- what is shown ----------------------------------------------------------------------------------

function render() {
  const state = model.state;
  const known = RUN_STATES.includes(state);
  element("run-none").hidden = !answered || known;
  element("run-firmware").hidden = runsExperiments;
  put(element("run-firmware"), NO_RUN);
  element("run-head").hidden = !known;
  put(element("run-name"), model.name === "-" ? model.id : model.name);
  element("run-rehearsal").hidden = !rehearsalOf(stateLine, latest, model.id, log.dwells);
  put(element("run-kind"), wordFor(KINDS, model.kind));
  put(element("run-id"), model.id);
  put(element("run-state"), wordFor(STATES, state));
  renderOutcome(state);
  const running = state === "running";
  const moving = running || state === "waiting";
  element("run-heartbeat").hidden = !running;
  put(element("run-heartbeat"), heartbeatWords(numberOf(latest, "clients")));
  element("run-live").hidden = !moving;
  element("run-note-panel").hidden = !moving;
  element("run-points").hidden = !known;
  if (moving) {
    renderLive();
  }
  showControls();
}

/** After a stop, the banner and the choices; at an end, which end and why, and the way on. */
function renderOutcome(state) {
  const shownHere = Object.prototype.hasOwnProperty.call(TITLES, state);
  element("run-outcome").hidden = !shownHere;
  const stopped = state === "waiting";
  const retried = stopped || state === "interrupted";
  if (!retried) {
    closeConfirm();
  }
  if (!shownHere) {
    return;
  }
  element("run-outcome").classList.toggle("stopped", retried);
  put(element("run-outcome-title"), TITLES[state]);
  element("run-banner").hidden = !stopped;
  put(element("run-banner"), bannerWords(model.text, model.stopReason, model.stopValue));
  put(element("run-outcome-why"), outcomeWords(state, model.text, model.eventText));
  element("run-retry").hidden = !retried;
  put(element("run-retry"), state === "interrupted" ? "Retry the interrupted experiment ..." : "Retry ...");
  element("run-end").hidden = !stopped;
  // The experiments view opens the one its address names, ticked for the pack, its files listed.
  const link = element("run-to-experiment");
  const address = `/experiments?id=${encodeURIComponent(model.id)}`;
  link.hidden = stopped || model.id === "-";
  if (link.getAttribute("href") !== address) {
    link.setAttribute("href", address);
  }
  element("run-to-setup").hidden = state !== "done" && state !== "ended";
}

function renderLive() {
  const status = latest;
  put(element("run-progress"), progressWords(status));
  put(element("run-phase"), phaseWords(shown(status, "phase")));
  put(element("run-rpm"), groupDigits(shown(status, "rpm")));
  put(element("run-target"), withUnit(groupDigits(shown(status, "target_rpm")), "RPM"));
  put(element("run-remaining"), durationFromSeconds(numberOf(status, "remaining_s")));
  put(element("run-throttle"), withUnit(shown(status, "throttle"), "of 1999"));
  put(element("run-thrust"), withUnit(shown(status, "thrust_g"), "g"));
  put(element("run-current"), withUnit(shown(status, "current_ma"), "mA"));
  put(element("run-power"), powerWords(numberOf(status, "power_mw")));
  put(element("run-esc"), withUnit(shown(status, "esc_temperature_c"), "\u00b0C"));
  put(element("run-top"), withUnit(shown(status, "sound_top_dba"), "dBA"));
  put(element("run-plane"), withUnit(shown(status, "sound_plane_dba"), "dBA"));
  put(element("run-bottom"), withUnit(shown(status, "sound_bottom_dba"), "dBA"));
  const rule = shown(status, "watch_rule");
  put(element("run-watch"), watchWords(rule, shown(status, "watch_percent")));
  const percent = numberOf(status, "watch_percent");
  const share = rule === "-" || percent === null ? 0 : Math.min(100, Math.max(0, percent));
  const bar = element("run-watch-bar");
  bar.style.width = `${share}%`;
  // Half its band is the headroom bring-up looks for; past four fifths the rule is near firing.
  bar.classList.toggle("near", share >= 50 && share < 80);
  bar.classList.toggle("close", share >= 80);
  const words = flagWords(flagList(shown(status, "flags")));
  const list = element("run-flags");
  if (list.textContent !== words.join("")) {
    list.replaceChildren(...words.map((text) => make("li", "", text)));
  }
}

function showControls() {
  const open = connection.isOpen();
  element("run-retry").disabled = !open;
  element("run-end").disabled = !open;
  element("run-note-send").disabled = !open || noting;
  showConfirm();
}

// --- Retry and End ------------------------------------------------------------------------------------

function openConfirm(what) {
  confirming = what;
  // Never ticked beforehand: each Retry's inspection is confirmed afresh.
  element("run-inspected").checked = false;
  showConfirm();
}

function closeConfirm() {
  confirming = null;
  element("run-confirm").hidden = true;
}

function showConfirm() {
  element("run-confirm").hidden = confirming === null;
  if (confirming === null) {
    return;
  }
  const inspection = confirming === "retry" && inspectionAsked;
  element("run-inspection").hidden = !inspection;
  put(element("run-confirm-text"), confirmWords(confirming, model.state, inspection, !element("run-rehearsal").hidden));
  let label = inspection ? "Retry after the inspection" : "Retry now";
  if (confirming === "end") {
    label = "End now";
  }
  put(element("run-confirm-now"), label);
  element("run-confirm-now").disabled = !connection.isOpen() || (inspection && !element("run-inspected").checked);
}

async function confirmNow() {
  const what = confirming;
  const inspected = what === "retry" && inspectionAsked;
  if (what === null || (inspected && !element("run-inspected").checked)) {
    return;
  }
  closeConfirm();
  if (what === "end") {
    await endNow();
  } else {
    await retryNow(inspected);
  }
}

/** Retry; the stand's `inspection_needed` turns the confirmation into the inspection's. */
async function retryNow(inspected) {
  const out = element("run-choice-message");
  const built = retryCommand(model.state, model.id, inspected);
  if (built.line === null) {
    say(out, `Not sent: ${built.refusal}.`, true);
    return;
  }
  say(out, inspected ? "Retrying, the inspection confirmed ..." : "Retrying ...", false);
  // Asked before the reply: the state read after it is the resumed run's.
  const interrupted = model.state === "interrupted";
  const reply = await connection.ask(built.line);
  if (reply.ok) {
    inspectionAsked = false;
    say(out, interrupted ? "Retried: the run goes on, its sweep from its start or the silence after alone." : "Retried: the sweep runs again from its start.", false);
    readState();
  } else if (reply.code === "inspection_needed") {
    inspectionAsked = true;
    say(out, "The stand asks for the propeller's inspection before Retry: the list below, then the tick.", true);
    if (visible) {
      openConfirm("retry");
    }
  } else {
    say(out, reply.code === "unknown_command" ? notYet("retry") : `Not retried. ${refusalText(reply)}`, true);
  }
}

async function endNow() {
  const out = element("run-choice-message");
  say(out, "Ending ...", false);
  const reply = await connection.ask("experiment end");
  if (reply.ok) {
    say(out, "Ended: the experiment stays on the card as it stood.", false);
    readState();
    return;
  }
  say(out, reply.code === "unknown_command" ? notYet("end") : `Not ended. ${refusalText(reply)}`, true);
}

// --- the note -------------------------------------------------------------------------------------------

function showNoteRoom() {
  const typed = element("run-note-text").value;
  say(element("run-note-room"), noteRoom(typed), typed.trim().length > NOTE_LONGEST);
}

async function sendNote() {
  const out = element("run-note-message");
  const field = element("run-note-text");
  const text = field.value.trim();
  const built = noteCommand(text);
  if (noting) {
    return;
  }
  if (built.line === null) {
    say(out, `Not sent: ${built.refusal}.`, true);
    return;
  }
  noting = true;
  showControls();
  say(out, "Adding the note ...", false);
  const reply = await connection.ask(built.line);
  noting = false;
  showControls();
  if (!reply.ok) {
    // The text stays in the field, to be sent again.
    say(out, reply.code === "unknown_command" ? notYet("note") : `Not noted. ${refusalText(reply)}`, true);
    return;
  }
  if (field.value.trim() === text) {
    field.value = "";
  }
  say(out, `Noted: ${text}`, false);
  showNoteRoom();
}
