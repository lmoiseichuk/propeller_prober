// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//
// views/setup.js: Set up, `/setup`, the wizard's first step (doc/protocol.md, "The pages",
// "Points", "Commands"): a new draft (`?kind=` from Home's link), its fields read back with
// `experiment draft` and each change sent alone with `experiment set`, the board's `experiment
// check` in words, and Start. The base comes first, picked from the saved experiments, its points
// copied in; then what is on the shaft, `kind`, a propeller or nothing; every field has a "?" with
// its help; and what the load cell weighs and the room's sensors read are asked every few
// seconds, and Listen asks the board for the room's noise now (`listen`), each microphone's level
// over 2 s. The check sets the base's conditions beside today's, marking those it warns of. The
// board keeps the one draft and every rule: the page checks no range and shows the board's
// words. Nothing here moves the motor but Start, confirmed inline (a confirm() would block the
// STOP bar), and a run counts as begun only on `ok experiment start id=<id>`. While an
// experiment runs or waits, the form is read-only. Markup: index.html's `view-setup`.

import * as connection from "../connection.js";
import { shown, numberOf, buildCommand, withDecimalPoint, sameValue, groupDigits, sizeFromMegabytes, refusalText, wordText, LONGEST_COMMAND_BYTES, REHEARSAL } from "../lines.js";

/** The fields that take a number: a decimal comma goes as a point, for the board's C locale. */
const NUMBERS = ["diameter_mm", "blades", "mass_g", "layer_strength_mpa", "density_g_cm3", "start_rpm", "top_rpm",
  "step_up_rpm", "step_down_rpm", "down_offset_rpm", "dwell_s", "sweeps", "room_temperature_c",
  "watch_vibration_percent", "watch_vibration_floor_g", "vibration_limit_g"];
/** The longest description: what a line leaves after its command. */
export const DESCRIPTION_LONGEST = LONGEST_COMMAND_BYTES - "experiment set description=".length;
const CHECK_AFTER_MS = 300;  // one check for a burst of changes, this long after the last
const BASE_READING_AGAIN_MS = 1000;  // the check again while the board reads the base's conditions
const READINGS_EVERY_MS = 5000;  // the load cell's and the room's readings, asked again
/** Each field's help, behind its "?": what it does, and whether it may stay empty. */
const FIELD_HELP = {
  name: "A short name, in letters, digits, - and _: the experiment's id is the date, the time and this name, as 2026-12-14_1530_p08a.",
  description: "A line of notes kept with the experiment: what changed since the last one, anything unusual. Optional.",
  dry_run: "For testing the stand: every step runs with the motor still and its speed simulated, the sensors and recordings real. Its folder's name begins with dry_, so it is never taken for data.",
  propeller: "The propeller's own name, the same in each of its experiments, as p08a or a maker's model: the experiments page lists it under Propeller. Optional.",
  diameter_mm: "Tip to tip, in mm. Needed for a propeller: with the material it sets the strength limit, the highest speed a printed propeller may turn, and the board refuses a top above it.",
  blades: "How many blades. With it, the check also warns of a point whose blade-passing tone lands on a resonance of the stand. Optional.",
  material: "PLA unless typed. Another material counts only with its layer strength and density both typed; until then its limit is PLA's. Optional.",
  layer_strength_mpa: "For a material other than PLA: its strength across the printed layers, in MPa, from its data sheet. Optional.",
  density_g_cm3: "For a material other than PLA: its density in g/cm3. Optional.",
  mass_g: "The propeller's mass from a kitchen scale, if weighed, kept beside what the stand weighs. Optional: the stand weighs it on the shaft anyway, as shown above.",
  start_rpm: "The first point's speed, the bottom of the up leg.",
  top_rpm: "The highest point's speed. A propeller's stays under its strength limit, and a top above the supply's top speed is warned; a baseline's is refused above 23,000 RPM or 90 % of the supply's top speed.",
  step_up_rpm: "The step between points going up: the start, the start plus a step, and so on while below the top, then the top.",
  step_down_rpm: "The step between points coming down from the top.",
  down_offset_rpm: "Where the down leg begins below the top: empty for one down step, 0 to measure the top again; half a step puts the down points between the up ones. Optional.",
  dwell_s: "How long each point records once the speed has settled, in seconds: 5 to 30.",
  sweeps: "How many times the whole sweep, up and down, runs: more sweeps show how repeatable each point is.",
  top_turn_zero: "Ticked, the default: at the top the motor comes down to the start, stops, and the load cell is zeroed before the down leg, so a mount that moved in the up leg is caught. Cleared: the motor runs straight on from the top into the down leg, quicker and with no stop from speed, but the down leg's thrust then rests on the zero before the up leg, and the check warns of it, or notes it in a baseline.",
  watch_vibration_percent: "The watch on vibration, for this experiment: in a dwell, an axis's level over 50 ms this far above its running median, in percent of it, for 0.5 s, stops the run and asks for the propeller's inspection; 100, the default, is twice the median: a loosening or a crack shakes the stand harder. A resonance that builds within a dwell fires it too, as the standard propeller's at 6,700 RPM does. 0 turns it off. A new experiment starts from the device's default, on Settings.",
  watch_vibration_floor_g: "And the rise must be at least this many g, 1 by default, so that the motor alone's low speeds, 0.03 to 0.4 g RMS, do not stop on a doubling of nothing. A new experiment starts from the device's default, on Settings.",
  vibration_limit_g: "The vibration ceiling, for this experiment: any axis above it, in g RMS over 0.5 s, stops the motor wherever it turns, the ramps between points included. 11 g by default: the motor alone reached 5.6 g at 19,000 RPM in the base of 2026-12-21. The standard three-blade 100 mm propeller reached 12 g over 0.5 s at its resonance going up, at 6,700 RPM, and 14.5 g over a whole dwell at 9,700 RPM with its samples clipped, so 11 g stops it: for such a propeller turn the ceiling off, 0, and the watch with it. The sensor clips at 16 g, where a pure vibration reads 11.3 g RMS, so 16 g is never reached: the same as 0. A first guess, to be refined.",
  room_temperature_c: "Typed only while neither the SHT45 nor the BMP280 answers: otherwise the board takes the SHT45's reading plus config.json's calibration.room_temperature_offset_c at Start, or while the SHT45 does not answer the BMP280's plus calibration.bmp280_temperature_offset_c.",
};
const KINDS = {
  propeller: "An experiment with a propeller.",
  baseline: "A baseline: the motor alone, with no propeller, to compare propellers with.",
};
/** The check's numbers: the element, the reply's field, the unit. */
const CHECK_NUMBERS = [["setup-weighed", "weighed_mass_g", "g"], ["setup-strength", "strength_limit_rpm", "RPM"],
  ["setup-supply-top", "supply_top_rpm", "RPM"], ["setup-ceiling", "ceiling_rpm", "RPM"]];
/** The two rules' thrusts, lifting and pushing: the element, and the reply's two fields. */
const CHECK_BOTH_WAYS = [["setup-range-thrust", "range_thrust_g", "range_push_g"], ["setup-force-thrust", "force_thrust_g", "force_push_g"]];
const LEVELS = [["refusal", "Refused: Start waits until each is put right"], ["warning", "Warnings: Start may go, once each is read"], ["note", "Notes"]];
/** **The base's conditions, by the code of the warning each gives when it differs**: their words in
 *  the table that sets them beside today's. */
const CONDITIONS = {
  base_date: "The date",
  base_room: "The room, \u00b0C",
  base_supply: "The supply at rest, mV",
  base_firmware: "The firmware",
  base_pole_pairs: "pole_pairs",
  base_kv: "kv, RPM per volt",
  base_esc_settings: "The ESC's settings",
  base_esc_rpm_range: "The ESC's RPM range",
};
const NO_ENGINE = "This firmware does not set up experiments yet: experiment new, draft, set, check and start come with the experiment engine.";
const NO_LISTEN = "This firmware has no listen yet: the silence at Start measures the room.";

const element = (id) => document.getElementById(id);
const rows = new Map();  // a field's name -> { field, input, message, value }: `value` as the board last showed it
let draft = null;        // the last `ok experiment draft` line
let lastCheck = null;    // the newest check's reply; null while one is due or asked
let checkSequence = 0;   // counts changes and checks: only the newest check's answer is shown
let checkTimer = null;
let bases = [];          // `item experiment` lines, oldest first: the base's list and its words
let basesRead = false;   // `experiment list` answered since the last refresh: a base missing from it is missing
let held = false;        // an experiment runs or waits
let generation = 0;      // each refresh and each leaving: an older refresh's answers are dropped
let visible = false;
let wired = false;
let cancels = [];
let readingsTimer = null;
let reading = false;     // a round of readings is out: the timer's next waits for it
let listening = false;   // a `listen` is out: Listen waits for its answer

// --- the pure parts, checked by tests.html -------------------------------------------------------

/** The kind `?kind=` asks a new draft of, or null. */
export function kindAsked(search) {
  const kind = new URLSearchParams(search).get("kind");
  return kind === "propeller" || kind === "baseline" ? kind : null;
}

/** A saved experiment as the base's list shows it: its id, which begins with its date and time,
 *  and its kind, a simulated run said. */
export function baseOptionText(line) {
  const simulated = shown(line, "dry_run") === "yes" ? ", a simulated run" : "";
  return `${shown(line, "id")}, ${shown(line, "kind")}${simulated}`;
}

/** What the load cell last weighed above the motor's own mass, `moving_mass_g`: the propeller,
 *  with any nut of its own. The board weighs at boot and at each zero or average, and the
 *  experiment's silence weighs again at Start: a propeller changed since shows only then. `-`
 *  while the cell has not weighed. */
export function weighedWords(grams) {
  if (grams === "-") {
    return "The stand has not weighed yet: the load cell is not calibrated, or does not answer.";
  }
  return `Last weighed on the stand: ${grams} g above the motor's own mass; the silence weighs it again at Start.`;
}

/** A rule's thrusts both ways: lifting, then pushing, which the reply gives below zero; `-` for
 *  one not known, and `-` alone when neither is. */
export function bothWays(lifting, pushing) {
  if (lifting === "-" && pushing === "-") {
    return "-";
  }
  const lift = lifting === "-" ? "-" : `${groupDigits(lifting)} g of lift`;
  const push = pushing === "-" ? "-" : `${groupDigits(pushing.replace(/^-/, ""))} g of push`;
  return `${lift}, or ${push}`;
}

/** **A field's help**, as its "?" opens it: FIELD_HELP's words, "" for a field without any.
 *  `hasOwnProperty` rather than `FIELD_HELP[field]` alone, so that a name an object has from its
 *  prototype, `toString` say, is never taken for a field's. */
export function fieldHelp(field) {
  if (!Object.prototype.hasOwnProperty.call(FIELD_HELP, field)) {
    return "";
  }
  return FIELD_HELP[field];
}

/** The room's air in words, from `get`'s readings, `-` for a sensor that does not answer, each
 *  group said with the sensor it comes from: the temperature and humidity the room's, the SHT45's
 *  with config.json's calibration.room_temperature_offset_c -- or, `from` `bmp280`, the temperature
 *  the BMP280's with its calibration.bmp280_temperature_offset_c, as the SHT45 does not answer and
 *  so gives no humidity; the pressure the BMP280's, in hPa. `from` is `get room_temperature_from`'s
 *  answer, `-` from a firmware before it, whose room's temperature was the SHT45's alone, and from
 *  one with it while neither part gives a temperature. With no temperature, the words ask for one
 *  typed, naming both parts, as neither gives the room's: true of a firmware before the BMP280
 *  stood in too, whose BMP280 never gave it. */
export function roomWords(temperature, pressurePa, humidity, from = "-") {
  const groups = [];
  if (from === "bmp280" && temperature !== "-") {
    const humidityWords = humidity === "-" ? " and so gives no humidity" : "";
    groups.push(`${temperature} \u00b0C, the BMP280's with config.json's calibration.bmp280_temperature_offset_c, as the SHT45 does not answer${humidityWords}`);
  }
  const fromSht45 = [];
  if (temperature !== "-" && from !== "bmp280") {
    fromSht45.push(`${temperature} \u00b0C`);
  }
  if (humidity !== "-") {
    fromSht45.push(`${humidity} % humidity`);
  }
  if (fromSht45.length > 0) {
    groups.push(`${fromSht45.join(" and ")}, the SHT45's with config.json's calibration.room_temperature_offset_c`);
  }
  const hectopascals = Number(pressurePa) / 100;
  if (pressurePa !== "-" && Number.isFinite(hectopascals)) {
    groups.push(`${hectopascals.toFixed(1)} hPa, the BMP280's`);
  }
  if (groups.length === 0) {
    return "The room's sensors do not answer: type the room's temperature below.";
  }
  const typed = temperature === "-" ? " Neither the SHT45 nor the BMP280 gives the room's temperature: type it below." : "";
  return `The room now: ${groups.join(", and ")}; the board records them with every point.${typed}`;
}

/** A `listen`'s answer in words: each position's level in dB(A), as the reply gives it, `-` for
 *  one not heard; with none heard, why that may be. */
export function listenWords(top, plane, bottom) {
  if (top === "-" && plane === "-" && bottom === "-") {
    return "No microphone was heard: none is kept, plugged in or hearing; probe says why.";
  }
  const level = (value) => (value === "-" ? "-" : `${value} dB(A)`);
  return `The room's noise now, over 2 s: top ${level(top)}, plane ${level(plane)}, bottom ${level(bottom)}.`;
}

/** What a field's text sends: trimmed; `-` when empty, which clears a field that may be empty
 *  (the board refuses it for one that may not); a decimal comma as a point. */
export function draftValue(field, typed) {
  const text = String(typed).trim();
  if (text === "") {
    return "-";
  }
  return NUMBERS.includes(field) ? withDecimalPoint(text) : text;
}

/** `experiment set <field>=<value>`, or why not: a description too long for a line, said in
 *  characters; a space in any other value; a line past 200 bytes or not printable ASCII. */
export function setCommand(field, value) {
  if (field === "description" && value.length > DESCRIPTION_LONGEST) {
    return { line: null, refusal: `the description has ${value.length} characters, and at most ${DESCRIPTION_LONGEST} fit in a line` };
  }
  return buildCommand(["experiment", "set"], [[field, value]]);
}

export function descriptionRoom(text) {
  if (text.length > DESCRIPTION_LONGEST) {
    return `${text.length} characters: ${text.length - DESCRIPTION_LONGEST} more than fit in a line.`;
  }
  return `${text.length} of ${DESCRIPTION_LONGEST} characters.`;
}

/** A reply's `check` lines by level, each { level, code, text }; an unknown level with the notes. */
export function findingsByLevel(items) {
  const groups = { refusal: [], warning: [], note: [] };
  for (const item of items) {
    if (item.name !== "check") {
      continue;
    }
    const level = shown(item, "level");
    const group = level === "refusal" || level === "warning" ? groups[level] : groups.note;
    group.push({ level, code: shown(item, "code"), text: shown(item, "text") });
  }
  return groups;
}

/** **The base's conditions beside today's**, from the check's `item condition` lines, in the
 *  board's order: each one's words, today's value and the base's as text, `-` for one not known,
 *  and whether the check warned of it, the line's code being its warning's. */
export function conditionRows(items, warnings) {
  const warned = new Set(warnings.map((finding) => finding.code));
  const rows = [];
  for (const item of items) {
    if (item.name !== "item" || item.words[0] !== "condition") {
      continue;
    }
    const code = shown(item, "code");
    rows.push({
      words: Object.prototype.hasOwnProperty.call(CONDITIONS, code) ? CONDITIONS[code] : code,
      today: wordText(shown(item, "today")),
      base: wordText(shown(item, "base")),
      warned: warned.has(code),
    });
  }
  return rows;
}

/** The refusals the board counted, or the refusal lines when it counted none. */
export function refusalsOf(line, groups) {
  const counted = numberOf(line, "refusals");
  return counted === null ? groups.refusal.length : counted;
}

/** The check's plan in words; a value the reply lacks is left out. */
export function planWords(line, sweeps, rehearsal) {
  const parts = rehearsal ? [`A${REHEARSAL.slice(1)}.`] : [];
  const up = shown(line, "up_points");
  const down = shown(line, "down_points");
  if (up === "-" || down === "-") {
    parts.push("No points: the findings say why.");
    return parts.join(" ");
  }
  let points = `${up} points up and ${down} down`;
  if (sweeps === "1") {
    points += " in one sweep";
  } else if (sweeps !== "-") {
    points += ` in each of ${sweeps} sweeps`;
  }
  const about = [];
  if (shown(line, "minutes") !== "-") {
    about.push(`about ${shown(line, "minutes")} minutes`);
  }
  if (numberOf(line, "card_mb") !== null) {
    about.push(`${sizeFromMegabytes(numberOf(line, "card_mb"))} of the card`);
  }
  parts.push(about.length === 0 ? `${points}.` : `${points}: ${about.join(" and ")}.`);
  return parts.join(" ");
}

/** Why Start is off, or null: { open, held, checking, checkOk, refusals }. */
export function startHeldBecause(state) {
  if (!state.open) {
    return "the stand is not connected";
  }
  if (state.held) {
    return "an experiment runs or waits";
  }
  if (state.checking) {
    return "the board is checking the draft";
  }
  if (!state.checkOk) {
    return "the board did not check the draft";
  }
  if (state.refusals > 0) {
    return state.refusals === 1 ? "a refusal stands" : `${state.refusals} refusals stand`;
  }
  return null;
}

/** What the sweep does at its top, in words, when it has no zero there (`top_turn_zero=no`);
 *  nothing with one, the default, from a board whose draft has no such field, or when the check
 *  counts no down point: with no down leg to run on into, the up leg comes down to the zero
 *  after as it would with the zero. */
export function turnWords(draftLine, checkLine) {
  if (shown(draftLine, "top_turn_zero") !== "no" || shown(checkLine, "down_points") === "0") {
    return "";
  }
  return "At the top the motor runs straight on into the down leg: no zero at the turn.";
}

/** The confirmation's words: what starts, its plan, and what to do first. */
export function startSummary(draftLine, checkLine, warnings) {
  const rehearsal = shown(draftLine, "dry_run") === "yes";
  const kind = shown(draftLine, "kind") === "baseline" ? "a baseline" : "an experiment";
  const parts = [`Start ${kind}, ${shown(draftLine, "name")}?`, planWords(checkLine, shown(draftLine, "sweeps"), rehearsal)];
  const turn = turnWords(draftLine, checkLine);
  if (turn !== "") {
    parts.push(turn);
  }
  if (!rehearsal) {
    parts.push(`The motor turns up to ${groupDigits(shown(draftLine, "top_rpm"))} RPM: the cage closed, eye protection on, nobody in the rotor's plane.`);
  }
  if (warnings > 0) {
    parts.push(warnings === 1 ? "A warning stands: read it first." : `${warnings} warnings stand: read them first.`);
  }
  return parts.join(" ");
}

// --- the view ---------------------------------------------------------------------------------------

function make(tag, className, text) {
  const made = document.createElement(tag);
  made.className = className;
  made.textContent = text;
  return made;
}

function note(text) {
  element("setup-note").textContent = text;
  element("setup-note").hidden = text === "";
}

function startMessage(text) {
  element("setup-start-message").textContent = text;
}

export function enter() {
  visible = true;
  if (!wired) {
    wire();
    wired = true;
  }
  cancels = [
    connection.on("ready", refresh),
    connection.on("status", showStatus),
    connection.on("opened", showStart),
    connection.on("closed", showStart),
    // A stop from anywhere, Escape's among them: no Start stays one press away.
    connection.on("stop", closeConfirm),
  ];
  showStatus(connection.lastStatus(), true);
  if (connection.isReady()) {
    refresh();
  }
  clearInterval(readingsTimer);
  readingsTimer = setInterval(readReadings, READINGS_EVERY_MS);
}

export function leave() {
  visible = false;
  generation += 1;
  for (const cancel of cancels) {
    cancel();
  }
  clearTimeout(checkTimer);
  clearInterval(readingsTimer);
  readingsTimer = null;
  closeConfirm();
}

/** The controls, once: the markup stays between visits. */
function wire() {
  for (const input of document.querySelectorAll("#view-setup [data-field]")) {
    const row = { field: input.dataset.field, input, message: make("p", "field-message", ""), value: "-" };
    row.message.setAttribute("role", "status");
    // Each field in a box of its own: its label, its "?" at the input's right (shell.js shows
    // the help), and under both the help and the board's word.
    const label = input.closest("label") || input;
    const box = make("div", "field", "");
    label.before(box);
    box.append(label);
    const helpText = fieldHelp(row.field);
    if (helpText !== "") {
      const help = make("p", "help-text", helpText);
      help.id = `help-${row.field}`;
      help.hidden = true;
      // A span with the button role, not a form control: a fieldset disabled while a run holds
      // the stand leaves it working (shell.js, startHelp).
      const opener = make("span", "help", "?");
      opener.setAttribute("role", "button");
      opener.tabIndex = 0;
      opener.setAttribute("aria-controls", help.id);
      opener.setAttribute("aria-expanded", "false");
      opener.setAttribute("aria-label", `About ${label.textContent.trim()}`);
      box.append(opener, help);
    }
    box.append(row.message);
    rows.set(row.field, row);
    // `change`: the field left, Enter, or the tick box clicked; not each key.
    input.addEventListener("change", () => sendField(row));
  }
  const description = rows.get("description");
  if (description !== undefined) {
    description.input.addEventListener("input", showDescriptionRoom);
  }
  element("setup-base-pick").addEventListener("change", pickBase);
  for (const choice of document.querySelectorAll('#setup-shaft input[name="setup-kind"]')) {
    choice.addEventListener("change", () => sendChoice("kind", choice.value));
  }
  for (const choice of document.querySelectorAll('#setup-direction input[name="setup-direction"]')) {
    choice.addEventListener("change", () => sendChoice("direction", choice.value));
  }
  element("setup-new-propeller").addEventListener("click", () => makeNew("propeller"));
  element("setup-recheck").addEventListener("click", runCheck);
  element("setup-start").addEventListener("click", prepareStart);
  element("setup-start-now").addEventListener("click", start);
  element("setup-start-cancel").addEventListener("click", closeConfirm);
  element("setup-listen").addEventListener("click", listen);
}

/** A status line: the clock the id will carry, and whether an experiment holds the stand; the
 *  form changes only when that does, or when `force`d on entering. */
function showStatus(status, force) {
  const state = shown(status, "experiment_state");
  const nowHeld = state === "running" || state === "waiting";
  const clock = shown(status, "clock");
  element("setup-clock").textContent = clock === "-" ? "The stand's clock is not set yet." : `The stand's clock reads ${clock}: the id takes the date and time of the Start.`;
  if (nowHeld === held && force !== true) {
    return;
  }
  const ended = held && !nowHeld;
  held = nowHeld;
  element("setup-held").hidden = !held;
  element("setup-held-text").textContent = state === "waiting"
    ? "An experiment stopped and waits for Retry or End: this setup is read-only until then."
    : "An experiment runs: this setup is read-only until it ends.";
  for (const fieldset of document.querySelectorAll("#view-setup [data-held-in-run]")) {
    fieldset.disabled = held;
  }
  showStart();
  if (ended && visible && connection.isReady()) {
    refresh();
  }
}

/** Everything read again: on entering and after every reconnect. With `?kind=`, a new draft
 *  first, then the address without it, so that a reload continues that draft. */
async function refresh() {
  generation += 1;
  const mine = generation;
  if (!visible) {
    return;
  }
  startMessage("");
  element("setup-run").hidden = true;
  element("setup-shaft-message").textContent = "";
  // An old listen's words go, unless one is out: after a reconnect the board may have restarted
  // and kept none, and on a later visit its 15 minutes may be over.
  if (!listening) {
    element("setup-listen-heard").textContent = "";
    element("setup-listen-kept").hidden = true;
  }
  basesRead = false;
  const kind = kindAsked(location.search);
  let afterward = "";
  if (kind !== null && held) {
    history.replaceState(null, "", "/setup");
    afterward = "No new draft was made: an experiment holds the stand. Once it ends, New makes one.";
  } else if (kind !== null) {
    note(kind === "baseline" ? "Making a new baseline's draft ..." : "Making a new experiment's draft ...");
    const made = await connection.askCommand(["experiment", "new"], [["kind", kind]]);
    if (mine !== generation) {
      return;
    }
    // Asked again after a reconnect only if the board never answered: one it refused is never
    // made later by itself.
    if (made.ok || made.line !== null) {
      history.replaceState(null, "", "/setup");
    }
    if (!made.ok) {
      note(made.code === "unknown_command" ? NO_ENGINE : `No new draft was made. ${refusalText(made)}`);
      return;
    }
  }
  if (!(await readDraft(mine, true))) {
    return;
  }
  note(afterward);
  if (held) {
    element("setup-plan").textContent = "The check waits for the experiment's end.";
    return;
  }
  await runCheck();
  await loadBases(mine);
  await readReadings();
}

/** The board's draft into the form: every field when `force`d, else those the board changed, so
 *  that one being typed in is left alone. False when there is none to show. */
async function readDraft(mine, force) {
  const reply = await connection.ask("experiment draft");
  if (mine !== generation) {
    return false;
  }
  if (!reply.ok) {
    let text = `The draft was not read. ${refusalText(reply)}`;
    if (reply.code === "no_draft") {
      text = "No experiment is set up yet: New experiment below makes a draft.";
    } else if (reply.code === "unknown_command") {
      text = NO_ENGINE;
    }
    note(text);
    if (reply.code === "no_draft" || reply.code === "unknown_command") {
      showForm(false);
    }
    return false;
  }
  draft = reply.line;
  for (const row of rows.values()) {
    const value = shown(draft, row.field);
    if (force || value !== row.value) {
      showRowValue(row, value);
    }
  }
  showKind(shown(draft, "kind"));
  showDirection(shown(draft, "direction"));
  const from = shown(draft, "points_from");
  element("setup-points-from").textContent = from === "-" ? "" : `The sweep's points were copied from ${from}.`;
  showBasePick();
  showDescriptionRoom();
  showForm(true);
  note("");
  return true;
}

function showForm(on) {
  for (const id of ["setup-form", "setup-check", "setup-start-panel"]) {
    element(id).hidden = !on;
  }
}

function showRowValue(row, value) {
  row.value = value;
  if (row.input.type === "checkbox") {
    row.input.checked = value === "yes";
  } else {
    row.input.value = value === "-" ? "" : value;
  }
  if (row.field === "dry_run") {
    element("setup-rehearsal").hidden = !isRehearsal();
    element("setup-start").textContent = isRehearsal() ? "Start the simulated run ..." : "Start ...";
  }
}

function isRehearsal() {
  const row = rows.get("dry_run");
  return row !== undefined && row.value === "yes";
}

function typedValue(row) {
  if (row.input.type !== "checkbox") {
    return row.input.value;
  }
  return row.input.checked ? "yes" : "no";
}

/** One field's change, sent alone; refused, said under it, the field back to the board's value. */
async function sendField(row) {
  const value = draftValue(row.field, typedValue(row));
  row.message.textContent = "";
  row.message.classList.remove("refused");
  if (sameValue(value, row.value)) {
    // Nothing to send; the field shows the value as the board writes it.
    showRowValue(row, row.value);
    return;
  }
  closeConfirm();
  const built = setCommand(row.field, value);
  if (built.line === null) {
    refuseAt(row, `Not sent: ${built.refusal}.`);
    return;
  }
  row.message.textContent = "Setting ...";
  const reply = await connection.ask(built.line);
  if (!reply.ok) {
    refuseAt(row, reply.code === "unknown_command" ? NO_ENGINE : refusalText(reply));
    return;
  }
  row.message.textContent = "";
  // The echo is the value now, as the board wrote it. Without it, the draft is read again, the
  // field's value unknown till then, rather than the typed text taken for the board's.
  if (reply.line.fields.has(row.field)) {
    for (const [field, echoed] of reply.line.fields) {
      if (rows.has(field)) {
        showRowValue(rows.get(field), echoed === null ? "-" : echoed);
      }
    }
    showBaseAbout();
    showDescriptionRoom();
  } else {
    row.value = null;
    await readDraft(generation, false);
  }
  scheduleCheck();
}

function refuseAt(row, text) {
  row.message.textContent = text;
  row.message.classList.add("refused");
  showRowValue(row, row.value);
}

function showDescriptionRoom() {
  const row = rows.get("description");
  if (row === undefined) {
    return;
  }
  const typed = row.input.value.trim();
  element("setup-description-room").textContent = descriptionRoom(typed);
  element("setup-description-room").classList.toggle("refused", typed.length > DESCRIPTION_LONGEST);
}

/** **The base picked**: `base=<id> copy_points=yes`, its five numbers into the sweep in the same
 *  set, all or none; or no base. Then the draft read to show them. */
async function pickBase() {
  const id = element("setup-base-pick").value;
  const out = element("setup-copy-message");
  out.classList.remove("refused");
  closeConfirm();
  const fields = id === "" ? [["base", "-"]] : [["base", id], ["copy_points", "yes"]];
  out.textContent = id === "" ? "Setting no base ..." : "Copying its points ...";
  const reply = await connection.askCommand(["experiment", "set"], fields);
  if (!reply.ok) {
    out.textContent = reply.code === "unknown_command" ? NO_ENGINE : refusalText(reply);
    out.classList.add("refused");
    showBasePick();
    return;
  }
  out.textContent = id === "" ? "No base: the sweep's points stay as they were." : "Its start, top, steps and down offset are in the sweep below, still editable.";
  await readDraft(generation, false);
  scheduleCheck();
}

/** What is on the shaft and its words; a baseline's propeller fields hidden, as the board refuses
 *  them. */
function showKind(kind) {
  element("setup-kind").textContent = Object.prototype.hasOwnProperty.call(KINDS, kind) ? KINDS[kind] : `The draft's kind: ${kind}.`;
  for (const choice of document.querySelectorAll('#setup-shaft input[name="setup-kind"]')) {
    choice.checked = choice.value === kind;
  }
  element("setup-propeller").hidden = kind === "baseline";
}

/** The way the motor turns, as the draft has it. */
function showDirection(direction) {
  for (const choice of document.querySelectorAll('#setup-direction input[name="setup-direction"]')) {
    choice.checked = choice.value === direction;
  }
}

/** The two choices' radios, held while one of their sets is on its way, so that a second click
 *  cannot be lost against a draft not yet read back. */
function holdChoices(on) {
  for (const choice of document.querySelectorAll('#setup-shaft input, #setup-direction input')) {
    choice.disabled = on;
  }
}

/** **`kind=` or `direction=`**, a choice of what is on the shaft or of its spin: a kind's change
 *  clears the propeller's fields, and a name still the old kind's word takes the new one's, so the
 *  whole draft is read again either way. */
async function sendChoice(field, value) {
  closeConfirm();
  const out = element("setup-shaft-message");
  out.classList.remove("refused");
  if (draft !== null && value === shown(draft, field)) {
    return;
  }
  out.textContent = "Setting ...";
  holdChoices(true);
  const reply = await connection.askCommand(["experiment", "set"], [[field, value]]);
  holdChoices(false);
  if (!reply.ok) {
    out.textContent = reply.code === "unknown_command" ? NO_ENGINE : refusalText(reply);
    out.classList.add("refused");
    showKind(draft === null ? "-" : shown(draft, "kind"));
    showDirection(draft === null ? "-" : shown(draft, "direction"));
    return;
  }
  out.textContent = field === "kind" && value === "baseline" ? "The motor alone: the propeller's fields are cleared." : "";
  await readDraft(generation, true);
  scheduleCheck();
}

/** New experiment: the address asks it, as Home's link does, and all is read again; the kind is
 *  then chosen in the form. */
function makeNew(kind) {
  closeConfirm();
  for (const row of rows.values()) {
    row.message.textContent = "";
  }
  element("setup-copy-message").textContent = "";
  element("setup-shaft-message").textContent = "";
  history.replaceState(null, "", `/setup?kind=${kind}`);
  refresh();
}

/** The saved experiments, for the base's list; refused, the list holds the draft's base alone. */
async function loadBases(mine) {
  const reply = await connection.ask("experiment list");
  if (mine !== generation) {
    return;
  }
  bases = reply.items.filter((item) => item.name === "item" && item.words[0] === "experiment");
  basesRead = reply.ok;
  showBasePick();
}

/** The base's list, newest first, None at its head, the draft's base chosen in it, and one the
 *  card does not hold said so. */
function showBasePick() {
  const base = draft === null ? "-" : shown(draft, "base");
  const none = make("option", "", "None");
  none.value = "";
  const options = [none];
  const listed = new Set();
  // `experiment list` is oldest first: a copy reversed, newest first, leaves `bases` as it came.
  for (const line of [...bases].reverse()) {
    const id = shown(line, "id");
    if (id === "-") {
      continue;
    }
    listed.add(id);
    const option = make("option", "", baseOptionText(line));
    option.value = id;
    options.push(option);
  }
  if (base !== "-" && !listed.has(base)) {
    // Said missing only once the card's list has come: before it, or refused, the id alone.
    const option = make("option", "", basesRead ? `${base}, not on the card` : base);
    option.value = base;
    options.push(option);
  }
  const select = element("setup-base-pick");
  select.replaceChildren(...options);
  select.value = base === "-" ? "" : base;
  showBaseAbout();
}

/** The base in the list's words, or that the card does not have it. */
function showBaseAbout() {
  const base = draft === null ? "-" : shown(draft, "base");
  const line = bases.find((item) => shown(item, "id") === base);
  let text = "";
  if (line !== undefined) {
    const rehearsal = shown(line, "dry_run") === "yes" ? `, ${REHEARSAL}` : "";
    text = `${shown(line, "name")}: ${shown(line, "kind")}, ${shown(line, "state")}${rehearsal}.`;
  } else if (base !== "-" && bases.length > 0) {
    text = `${base} is not among the experiments on the card.`;
  }
  element("setup-base-about").textContent = text;
}

// --- what the stand measures now ---------------------------------------------------------------------

/** **The load cell's and the room's readings**, asked with `get` on entering and every few seconds
 *  while the page is shown and no experiment holds the stand: the weighed propeller under what is
 *  on the shaft, the room's air in its panel with the part its temperature comes from, and the typed
 *  temperature only while neither the SHT45 nor the BMP280 answers. A firmware before
 *  `room_temperature_from` refuses it, read as `-`.
 *
 *  **The part is asked before the room's readings and again after them**, as each `get` is its own
 *  question and the part may change between two -- the SHT45 lost or back: where the two answers
 *  differ, the room's line keeps what it said last, rather than name one part beside another's
 *  reading, and the next round, 5 s on, says it anew. The typed field rests on the temperature
 *  alone, and follows it every round. */
async function readReadings() {
  // A guard clause: one round at a time, as a slow link could make a round outlast the timer's 5 s.
  if (reading || !visible || held || !connection.isReady()) {
    return;
  }
  reading = true;
  const values = {};
  let fromAfter = "-";
  try {
    for (const name of ["weighed_mass_g", "room_temperature_from", "room_temperature_c", "room_pressure_pa", "room_humidity_percent"]) {
      const reply = await connection.askCommand(["get", name]);
      values[name] = reply.ok ? shown(reply.line, name) : "-";
    }
    const reply = await connection.askCommand(["get", "room_temperature_from"]);
    fromAfter = reply.ok ? shown(reply.line, "room_temperature_from") : "-";
  } finally {
    reading = false;
  }
  if (!visible) {
    return;
  }
  element("setup-weighed-now").textContent = weighedWords(values.weighed_mass_g);
  // A guard on the line alone: the part changed between the two asks, so this round's readings may
  // be two parts'.
  if (values.room_temperature_from === fromAfter) {
    element("setup-room-now").textContent = roomWords(values.room_temperature_c, values.room_pressure_pa, values.room_humidity_percent,
      values.room_temperature_from);
  }
  element("setup-room-typed").hidden = values.room_temperature_c !== "-";
}

/** **Listen**: `listen`, each kept microphone's A-weighted level over 2 s, the room's noise now,
 *  which the board answers 2.5 s later and keeps for the next experiment started within 15
 *  minutes, as the note under it says. One at a time, and not while an experiment holds the
 *  stand, whose form disables the button anyway. */
async function listen() {
  // A guard clause: one listen at a time, on a page shown, free and connected.
  if (listening || !visible || held || !connection.isReady()) {
    return;
  }
  listening = true;
  const out = element("setup-listen-heard");
  element("setup-listen").disabled = true;
  element("setup-listen-kept").hidden = true;
  out.textContent = "Listening for 2.5 s: keep quiet ...";
  let reply = null;
  try {
    reply = await connection.ask("listen");
  } finally {
    listening = false;
    element("setup-listen").disabled = false;
  }
  if (!visible) {
    // Left meanwhile: no "Listening" stays behind for the next visit.
    out.textContent = "";
    return;
  }
  if (reply.ok) {
    out.textContent = listenWords(shown(reply.line, "sound_top_dba"), shown(reply.line, "sound_plane_dba"), shown(reply.line, "sound_bottom_dba"));
    element("setup-listen-kept").hidden = false;
  } else if (reply.code === "unknown_command") {
    out.textContent = NO_LISTEN;
  } else {
    out.textContent = `Not heard. ${refusalText(reply)}`;
  }
}

// --- the check and Start ------------------------------------------------------------------------------

function scheduleCheck() {
  // A check in flight is out of date now: its answer is dropped.
  checkSequence += 1;
  lastCheck = null;
  clearTimeout(checkTimer);
  checkTimer = setTimeout(runCheck, CHECK_AFTER_MS);
  showStart();
}

async function runCheck() {
  clearTimeout(checkTimer);
  checkSequence += 1;
  const asked = checkSequence;
  lastCheck = null;
  showStart();
  element("setup-plan").textContent = "Checking ...";
  const reply = await connection.ask("experiment check");
  if (!visible || asked !== checkSequence) {
    return;
  }
  lastCheck = reply;
  showCheck(reply);
  showStart();
}

function showCheck(reply) {
  for (const [id, field, unit] of CHECK_NUMBERS) {
    const value = reply.ok ? shown(reply.line, field) : "-";
    element(id).textContent = value === "-" ? "-" : `${groupDigits(value)} ${unit}`;
  }
  for (const [id, lifting, pushing] of CHECK_BOTH_WAYS) {
    element(id).textContent = reply.ok ? bothWays(shown(reply.line, lifting), shown(reply.line, pushing)) : "-";
  }
  if (!reply.ok) {
    element("setup-plan").textContent = reply.code === "unknown_command" ? NO_ENGINE : `The draft was not checked. ${refusalText(reply)}`;
    element("setup-findings").replaceChildren();
    showConditions([]);
    return;
  }
  const groups = findingsByLevel(reply.items);
  element("setup-plan").textContent = planWords(reply.line, shown(draft, "sweeps"), isRehearsal());
  showConditions(conditionRows(reply.items, groups.warning));
  // The base's conditions still being read: the check again in a moment, as the read ends on the
  // board by itself and nothing on this page would ask.
  if (groups.note.some((finding) => finding.code === "base_reading")) {
    clearTimeout(checkTimer);
    checkTimer = setTimeout(runCheck, BASE_READING_AGAIN_MS);
  }
  const parts = findingLists(groups);
  // The board's counts beside the lines that came: a difference is worth seeing.
  for (const [level, field] of [["refusal", "refusals"], ["warning", "warnings"]]) {
    const counted = numberOf(reply.line, field);
    if (counted !== null && counted !== groups[level].length) {
      parts.push(make("p", "hint", `The board counted ${counted} ${field}, and ${groups[level].length} came as lines.`));
    }
  }
  element("setup-findings").replaceChildren(...parts);
}

/** **The base's conditions beside today's**, a row each, the ones the check warned of marked in
 *  colour and in words; the table hidden without them: no base, or its conditions not read. */
function showConditions(rows) {
  element("setup-conditions").hidden = rows.length === 0;
  const lines = [];
  for (const row of rows) {
    const line = make("tr", row.warned ? "warned" : "", "");
    const name = make("th", "", row.words);
    name.setAttribute("scope", "row");
    line.append(name, make("td", "", row.today), make("td", "", row.base), make("td", "", row.warned ? "warned" : ""));
    lines.push(line);
  }
  element("setup-conditions-rows").replaceChildren(...lines);
}

/** The findings, refusals first, each with its code. */
function findingLists(groups) {
  const parts = [];
  for (const [level, title] of LEVELS) {
    if (groups[level].length === 0) {
      continue;
    }
    parts.push(make("h3", "", `${title} (${groups[level].length})`));
    const list = make("ul", "findings", "");
    for (const finding of groups[level]) {
      const item = make("li", `finding-${level}`, `${finding.text} `);
      item.append(make("code", "", finding.code));
      list.append(item);
    }
    parts.push(list);
  }
  if (parts.length === 0) {
    parts.push(make("p", "", "No finding: nothing refused, warned or noted."));
  }
  return parts;
}

function startWhy() {
  const checked = lastCheck !== null && lastCheck.ok;
  return startHeldBecause({
    open: connection.isOpen(),
    held,
    checking: lastCheck === null,
    checkOk: checked,
    refusals: checked ? refusalsOf(lastCheck.line, findingsByLevel(lastCheck.items)) : 0,
  });
}

function showStart() {
  const why = startWhy();
  element("setup-start").disabled = why !== null;
  element("setup-start-why").textContent = why === null ? "The check found nothing that stops a start." : `Start waits: ${why}.`;
  if (why !== null) {
    closeConfirm();
  }
}

function closeConfirm() {
  element("setup-confirm").hidden = true;
}

/** Start, first press: the draft read and checked once more, then the confirmation, so that what
 *  is confirmed is what the board holds now. */
async function prepareStart() {
  closeConfirm();
  element("setup-start").disabled = true;
  startMessage("Reading the draft and checking it once more ...");
  const mine = generation;
  const read = await readDraft(mine, false);
  if (read) {
    await runCheck();
  }
  if (!visible || mine !== generation) {
    return;
  }
  showStart();
  const why = read ? startWhy() : "the draft was not read";
  if (why !== null) {
    startMessage(`Not started: ${why}.`);
    return;
  }
  element("setup-confirm-text").textContent = startSummary(draft, lastCheck.line, findingsByLevel(lastCheck.items).warning.length);
  element("setup-confirm").hidden = false;
  startMessage("");
}

/** Start, confirmed: Run only on `ok experiment start id=<id>`, the board's word that one began. */
async function start() {
  closeConfirm();
  startMessage("Starting ...");
  const reply = await connection.ask("experiment start");
  const id = reply.ok ? shown(reply.line, "id") : "-";
  if (id !== "-") {
    startMessage(`Started: ${id}.`);
    element("setup-run").hidden = false;
    if (visible) {
      // A click on a link to a view is how the shell switches views in place.
      element("setup-to-run").click();
    }
    return;
  }
  if (reply.ok) {
    startMessage("The stand answered without an experiment's id, so this page does not take it for a start: Run or Home shows what runs.");
    element("setup-run").hidden = false;
  } else if (reply.code === "unknown_command") {
    startMessage("Not started: this firmware cannot start an experiment yet; experiment start comes with the experiment engine.");
  } else {
    startMessage(`Not started. ${refusalText(reply)}`);
  }
  // A start refused by its own check sends that check's lines first: they say why.
  if (reply.items.some((item) => item.name === "check")) {
    element("setup-findings").replaceChildren(...findingLists(findingsByLevel(reply.items)));
  }
}
