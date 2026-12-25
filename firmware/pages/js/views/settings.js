// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//
// views/settings.js: Settings, `/device` (doc/protocol.md, "The pages"): the parameters, set,
// restored and saved; config.json's own members, each set and kept in the file at once; the
// network for the next restart, and Restart; the card; the board; the clients; the sensors, every
// part's readings side by side, asked again every few seconds while their panel is open; the
// parts' self-test; a console for any line. Its markup is index.html's `view-settings`; the parameters'
// and the members' rows are made here. The board holds every rule: the page checks no range and
// shows the board's words when it refuses. No confirm() and no modal dialog: either would keep the
// STOP bar from being pressed, so Restart asks inline.

import * as connection from "../connection.js";
import { parseLine, shown, numberOf, lineRefusal, buildCommand, withDecimalPoint, withPassphraseHidden, sameValue, durationFromSeconds, sizeFromMegabytes, refusalText, wordText } from "../lines.js";

const element = (id) => document.getElementById(id);
const parameters = new Map();    // by name, in the board's order: each row's values and elements
const setSinceSave = new Set();  // kept parameters this page's sets changed since its last save
const members = new Map();       // config.json's own members, by name, in the board's order
let experimentState = "-";       // the last status line's experiment_state
let cardMounted = null;          // true or false as the board last said, null before it has
const networkFilled = new Map(); // each network field as the form was last filled
let networkInUse = null;         // the last `ok wifi status` line
let networkKept = null;          // the last `ok wifi set` line, while a restart is pending
let wired = false;
let visible = false;
let cancels = [];
let waitingTimer = null;
let clientsTimer = null;
let mountTimer = null;
let sensorsTimer = null;         // the Sensors panel's interval while it is open, null otherwise
let sensorsAsking = false;       // a `sensor command=get` sent and not answered yet
let sensorsLast = null;          // the last good answer's items and when it came, null before one

/** How often the Sensors panel asks for every part's readings while it is open. */
const SENSORS_EVERY_MS = 3000;

/** What a set does beyond its own value, where it matters (protocol.md, the Parameters table):
 *  said on the row, as the `item parameter` line has no field for it. */
const SIDE_EFFECTS = {
  cell_rating_g: "a change clears the calibration: counts_per_gram, empty_counts and moving_mass_g",
};

/** An element with a class and a text; textContent, never innerHTML, so that the board's words
 *  show as text whatever they hold. */
function make(tag, className, text) {
  const made = document.createElement(tag);
  made.className = className;
  made.textContent = text;
  return made;
}

function valueOrEmpty(text) {
  return text === "-" ? "" : text;
}

export function enter() {
  visible = true;
  if (!wired) {
    wire();
    wired = true;
  }
  cancels = [
    connection.on("ready", refresh),
    connection.on("status", showHeld),
    connection.on("event", (line) => {
      if (shown(line, "kind") === "client") {
        // A burst of joins and leaves: the list asked once, half a second after the last.
        clearTimeout(clientsTimer);
        clientsTimer = setTimeout(loadClients, 500);
      }
    }),
    connection.on("broadcast", (line) => {
      if (line.name !== "status" || element("console-status").checked) {
        print("broadcast", line.text);
      }
    }),
    connection.on("stop_answer", (line) => print("broadcast", line.text)),
    connection.on("answer", followAnswers),
    // The card's state as it changes: config.json is on the card, so its members wait for one.
    connection.on("card", (line) => {
      cardMounted = shown(line, "state") === "ok";
      showMembersHeld();
    }),
  ];
  waitingTimer = setInterval(showWaiting, 1000);
  showHeld(connection.lastStatus());
  if (connection.isReady()) {
    refresh();
  }
  // An address that ends in the panel's own #jump opens it, as its contents link does.
  if (location.hash === "#settings-sensors") {
    element("settings-sensors").open = true;
  }
  followSensorsPanel();
}

export function leave() {
  visible = false;
  for (const cancel of cancels) {
    cancel();
  }
  clearInterval(waitingTimer);
  clearTimeout(clientsTimer);
  clearTimeout(mountTimer);
  stopSensors();
}

/** The controls, once: the markup stays in the document between visits. */
function wire() {
  element("parameters-filter").addEventListener("input", applyFilter);
  element("parameters-save").addEventListener("click", () => answerInto("parameters-saved", "save", "Saved: the card's config.json holds the kept parameters."));
  for (let channel = 1; channel <= 11; channel += 1) {
    element("network-channel").append(make("option", "", String(channel)));
  }
  element("network-form").addEventListener("submit", keepNetwork);
  element("scan-run").addEventListener("click", scanChannels);
  element("restart-ask").addEventListener("click", () => {
    element("restart-warning").textContent = restartWarning();
    element("restart-confirm").hidden = false;
  });
  element("restart-cancel").addEventListener("click", () => {
    element("restart-confirm").hidden = true;
  });
  element("restart-now").addEventListener("click", () => {
    element("restart-confirm").hidden = true;
    answerInto("restart-message", "restart", "The stand restarts once its card's work is done; this page joins again when it is back.");
  });
  element("card-eject").addEventListener("click", () => cardAction("card eject", "Ejected: the card can come out. Put it back only with the board unplugged."));
  element("card-mount").addEventListener("click", () => cardAction("card mount", "Mounted."));
  element("board-refresh").addEventListener("click", loadBoard);
  // A <details> says "toggle" whenever it opens or shuts, by a click or a script.
  element("settings-sensors").addEventListener("toggle", followSensorsPanel);
  // The contents' link opens the fold it jumps to, which would otherwise show its title alone; the
  // fold's "toggle" then starts the asking. The jump itself is the browser's, after this.
  element("settings-sensors-link").addEventListener("click", () => {
    element("settings-sensors").open = true;
  });
  element("probe-run").addEventListener("click", probe);
  element("console-form").addEventListener("submit", sendFromConsole);
}

/** A command whose answer is a sentence in one element: `done` when ok, the refusal if not. */
async function answerInto(id, command, done) {
  element(id).textContent = "Asking ...";
  const reply = await connection.ask(command);
  element(id).textContent = reply.ok ? done : refusalText(reply);
  return reply;
}

/** Everything read again: on entering, and after every reconnect, with the "ready" event's
 *  details. A restart lost whatever was set and not saved. */
async function refresh(details) {
  if (details !== undefined && details.restarted) {
    setSinceSave.clear();
  }
  element("restart-message").textContent = "";
  await loadParameters();
  // config.json's members once the parameters have answered: each list with its help is a few KB
  // in the board's queue for this page, and one at a time they stay well under its 8 KB.
  await loadMembers();
  await loadNetwork();
  await loadCard();
  await loadBoard();
  await loadClients();
}

/** While an experiment runs or waits after a stop, the forms wait for its end: a disabled
 *  fieldset disables every control inside it at once. */
function showHeld(status) {
  experimentState = shown(status, "experiment_state");
  const held = ["running", "waiting"].includes(experimentState);
  element("settings-held").hidden = !held;
  for (const fieldset of document.querySelectorAll("#view-settings [data-held-in-run]")) {
    fieldset.disabled = held;
  }
  showMembersHeld();
}

// --- the parameters -----------------------------------------------------------------------------

async function loadParameters() {
  if (!visible) {
    return;
  }
  const reply = await connection.ask("parameters");
  const note = element("parameters-note");
  if (!reply.ok) {
    note.textContent = reply.code === "unknown_command"
      ? "This firmware does not list its parameters yet: the console below reads and sets them, get <name> and set <name>=<value>."
      : `The parameters were not read. ${refusalText(reply)}`;
    return;
  }
  parameters.clear();
  for (const item of reply.items) {
    if (item.name === "item" && item.words[0] === "parameter") {
      const row = parameterRow(item);
      parameters.set(row.name, row);
    }
  }
  element("parameters-list").replaceChildren(...[...parameters.values()].map((row) => row.form));
  // The board's count beside the rows that came: a difference is worth seeing.
  const counted = shown(reply.line, "count");
  note.textContent = `${parameters.size} parameters, in the board's order.`;
  if (counted !== String(parameters.size)) {
    note.textContent = `${parameters.size} parameters came, and the board counted ${counted}.`;
  }
  applyFilter();
  showSetSince();
}

/**
 * The values read again, the rows kept: after this page's `ok set`, as a set may change
 * parameters its echo does not name (SIDE_EFFECTS), and after a mount, which applies the card's
 * config.json. A field changes only where the board's value did, so that one being typed in is
 * left alone. `bySet`: this page's own set changed them, so a kept one waits for Save too.
 */
async function readParametersAgain(bySet) {
  if (!visible) {
    return;
  }
  const reply = await connection.ask("parameters");
  if (!reply.ok) {
    return;
  }
  for (const item of reply.items) {
    const row = parameters.get(shown(item, "name"));
    if (item.name !== "item" || item.words[0] !== "parameter" || row === undefined) {
      continue;
    }
    if (shown(item, "value") === row.value) {
      continue;
    }
    showRowValue(row, shown(item, "value"));
    if (bySet && row.kept) {
      setSinceSave.add(row.name);
    }
  }
  showSetSince();
}

/** A row from an `item parameter` line: name, its help behind a "?", value, Set, its default,
 *  notes, and the board's last word on it. */
function parameterRow(item) {
  const row = {
    name: shown(item, "name"),
    value: "-",
    defaultValue: shown(item, "default"),
    kept: shown(item, "kept") === "yes",
    settable: shown(item, "settable") !== "no",
    form: make("form", "parameter", ""),
    input: document.createElement("input"),
    restore: make("button", "restore", ""),
    message: make("p", "parameter-message", ""),
  };
  const label = make("label", "parameter-name", row.name);
  label.htmlFor = `parameter-${row.name}`;
  // What it does, in the board's words, shown by the "?" (shell.js toggles it): asked the first
  // time it opens, `parameters name=<name>`, as the whole list with every help would overfill a
  // client's queue in one go.
  row.about = "";
  const about = make("p", "help-text", "");
  about.id = `about-${row.name}`;
  about.hidden = true;
  const help = make("span", "help", "?");
  help.setAttribute("role", "button");
  help.tabIndex = 0;
  help.setAttribute("aria-label", `What ${row.name} does`);
  help.setAttribute("aria-expanded", "false");
  help.setAttribute("aria-controls", about.id);
  help.addEventListener("click", () => readAbout(row, about));
  help.addEventListener("keydown", (key) => {
    if (key.key === "Enter" || key.key === " ") {
      readAbout(row, about);
    }
  });
  const name = make("span", "parameter-label", "");
  name.append(label, help);
  row.input.id = label.htmlFor;
  row.input.placeholder = "not set";
  row.input.disabled = !row.settable;
  row.input.setAttribute("autocomplete", "off");
  row.input.setAttribute("autocapitalize", "off");
  row.input.setAttribute("spellcheck", "false");
  const setButton = make("button", "", "Set");
  setButton.hidden = !row.settable;
  row.restore.type = "button";
  row.restore.textContent = `Default: ${row.defaultValue}`;
  row.restore.addEventListener("click", () => setParameter(row, row.defaultValue));
  const notes = [`default ${row.defaultValue}`];
  if (shown(item, "range") !== "-") {
    notes.push(`range ${shown(item, "range")}`);
  }
  notes.push(row.kept ? "kept by Save" : "not kept by Save");
  if (shown(item, "disarmed") === "yes") {
    notes.push("changes only while the ESC is disarmed");
  }
  if (!row.settable) {
    notes.push("set by the board itself");
  }
  if (Object.prototype.hasOwnProperty.call(SIDE_EFFECTS, row.name)) {
    notes.push(SIDE_EFFECTS[row.name]);
  }
  row.message.setAttribute("role", "status");
  row.form.noValidate = true;
  row.form.append(name, row.input, setButton, row.restore, about, make("p", "parameter-notes", notes.join(", ")), row.message);
  row.form.addEventListener("submit", (submit) => {
    // A form's own submit would load another page: this one stays and sends a line instead.
    submit.preventDefault();
    setParameter(row, row.input.value);
  });
  showRowValue(row, shown(item, "value"));
  return row;
}

/** A row's value in use, in its field; Default offered only where it would change the value. */
function showRowValue(row, value) {
  row.value = value;
  row.input.value = valueOrEmpty(value);
  row.restore.hidden = !row.settable || row.defaultValue === "-" || sameValue(value, row.defaultValue);
}

async function setParameter(row, typed) {
  const value = withDecimalPoint(String(typed).trim());
  row.message.classList.remove("refused");
  // Sent only to change the value: a set may do more than set (SIDE_EFFECTS), even to the same.
  if (sameValue(value, row.value)) {
    row.message.textContent = "The value in use already: nothing sent.";
    row.input.value = valueOrEmpty(row.value);
    return;
  }
  row.message.textContent = "Setting ...";
  const reply = await connection.askCommand(["set"], [[row.name, value]]);
  if (reply.ok) {
    row.message.textContent = `Set: ${row.name}=${shown(reply.line, row.name)}.`;
    return;
  }
  row.message.textContent = refusalText(reply);
  row.message.classList.add("refused");
  // The field goes back to the value in use, never keeps one refused.
  row.input.value = valueOrEmpty(row.value);
}

/** Every reply this page gets, its console's too. `ok set`: the echo is the value now, written as
 *  the board writes it, and the rest are read again. `ok save`: nothing waits for Save, and the
 *  file now holds the defaults Save adds, which the members' rows read again. `ok config set`: the
 *  echo is the member as the file holds it now. `ok card mount`: the board reads the card's
 *  config.json again, which may change kept values and members; `ok card eject`: no card for
 *  config.json until the next mount. */
function followAnswers(line) {
  if (line.name !== "ok") {
    return;
  }
  if (line.words[0] === "config" && line.words[1] === "set") {
    const row = members.get(shown(line, "name"));
    if (row !== undefined) {
      showMemberValue(row, memberValueText(shown(line, "value")));
    }
  }
  if (line.words[0] === "card" && (line.words[1] === "mount" || line.words[1] === "eject")) {
    cardMounted = line.words[1] === "mount";
    showMembersHeld();
  }
  if (line.words[0] === "set") {
    for (const [name, value] of line.fields) {
      const row = parameters.get(name);
      if (row !== undefined) {
        showRowValue(row, value === null ? "-" : value);
        if (row.kept) {
          setSinceSave.add(name);
        }
      }
    }
    readParametersAgain(true);
  }
  if (line.words[0] === "save") {
    setSinceSave.clear();
    readMembersAgain();
  }
  if (line.words[0] === "card" && line.words[1] === "mount") {
    // The card's thread reads config.json after the mount and the main loop applies it a moment
    // later, with no line to say when: read a second after.
    clearTimeout(mountTimer);
    mountTimer = setTimeout(async () => {
      await readParametersAgain(false);
      await readMembersAgain();
    }, 1000);
  }
  showSetSince();
}

function showSetSince() {
  const names = [...setSinceSave].join(", ");
  element("parameters-set-since").textContent = names === "" ? "Nothing set from this page since its last save." : `Set from this page and not saved yet: ${names}.`;
}

/** **A parameter's help**, asked of the board the first time its "?" opens; the board's refusal
 *  or silence said in its place. */
async function readAbout(row, about) {
  if (row.about !== "") {
    return;
  }
  about.textContent = "Reading ...";
  const reply = await connection.askCommand(["parameters"], [["name", row.name]]);
  const line = reply.items.find((item) => item.name === "item" && item.words[0] === "parameter");
  const text = line === undefined ? "-" : shown(line, "text");
  if (!reply.ok || text === "-") {
    about.textContent = reply.ok ? "This firmware has no help for it." : `Not read. ${refusalText(reply)}`;
    return;
  }
  row.about = text;
  about.textContent = text;
}

/** The rows whose name holds the words typed, or whose help, once read, does. */
function applyFilter() {
  const wanted = element("parameters-filter").value.trim().toLowerCase();
  for (const row of parameters.values()) {
    row.form.hidden = !row.name.toLowerCase().includes(wanted) && !row.about.toLowerCase().includes(wanted);
  }
}

// --- config.json's own members -------------------------------------------------------------------

/** **A value as the board's lines carry it, back to its text** (protocol.md, `config`): one word,
 *  a space written `%20` and a percent `%25` (lines.js, `wordText`); `-`, none, an empty field. */
export function memberValueText(value) {
  if (value === null || value === undefined || value === "-") {
    return "";
  }
  return wordText(value);
}

/** **A member from its `item member` line**: its name, its value as text, its kind, its range and
 *  its help, the words behind its "?". */
export function memberOf(item) {
  return {
    name: shown(item, "name"),
    value: memberValueText(shown(item, "value")),
    kind: shown(item, "kind"),
    range: shown(item, "range"),
    help: shown(item, "text") === "-" ? "" : shown(item, "text"),
  };
}

/** **What a member's field sends**: trimmed, `-` for an empty field, which clears the member; a
 *  decimal comma made a point in a number, never in a list, whose commas part its numbers. */
export function memberText(kind, typed) {
  const text = String(typed).trim();
  if (text === "") {
    return "-";
  }
  return kind === "whole" || kind === "number" ? withDecimalPoint(text) : text;
}

/** `config set`'s fields for a member: its name, then everything typed as the last field, `text`,
 *  which holds spaces. */
function memberFields(name, kind, typed) {
  return [["name", name], ["text", memberText(kind, typed)]];
}

/** **The line a member's Set sends**, `config set name=<name> text=<value>`, or why none can go
 *  (buildCommand's { line, refusal }): a line past 200 bytes, or not printable ASCII. */
export function memberCommand(name, kind, typed) {
  return buildCommand(["config", "set"], memberFields(name, kind, typed));
}

/** **What a member's row says once its Set is answered**: the value the file holds now, from the
 *  board's echo, or the board's words for its refusal, with the field put back as it was. */
export function memberAnswer(reply) {
  if (!reply.ok) {
    return { value: null, text: refusalText(reply), refused: true };
  }
  const value = memberValueText(shown(reply.line, "value"));
  return { value, text: value === "" ? "Cleared in config.json." : `Kept in config.json: ${value}.`, refused: false };
}

/** **A member's kind and range in words**, under its field. */
export function memberNotes(kind, range) {
  const words = {
    whole: `a whole number, ${range}`,
    number: range === "-" ? "any number" : `a number, ${range}`,
    date: "a date, YYYY-MM-DD",
    yes_no: "yes or no",
    text: `text, at most ${range} characters`,
    word: `one word, at most ${range} characters`,
    axes: "three axes, such as -x,y,-z",
    list: `numbers separated by commas, each ${range}`,
  };
  const known = Object.prototype.hasOwnProperty.call(words, kind);
  const shape = known ? words[kind] : kind;
  return kind === "yes_no" ? `${shape}; not set clears it` : `${shape}; empty clears it`;
}

/** **The keyboard a member's field asks a phone for**: digits for a whole number, digits and a
 *  point for a number that is never below zero; the full keyboard for the rest, a number that may
 *  be negative among them, as a phone's decimal keypad has no minus. */
export function memberInputMode(kind, range) {
  if (kind === "whole") {
    return "numeric";
  }
  if (kind === "number" && range !== "-" && !range.startsWith("-")) {
    return "decimal";
  }
  return "text";
}

/** **Why the members cannot be set now**, or null: an experiment runs or waits, and config.json is
 *  never written in one; or no card is mounted, and the file is on the card. */
export function membersHeldBecause(state, mounted) {
  if (["running", "waiting"].includes(state)) {
    return "An experiment runs: config.json stays as it is until it ends.";
  }
  if (mounted === false) {
    return "No card mounted: config.json is on the card. Mount one to change it.";
  }
  return null;
}

async function loadMembers() {
  if (!visible) {
    return;
  }
  const reply = await connection.ask("config");
  const note = element("members-note");
  if (!reply.ok) {
    note.textContent = reply.code === "unknown_command"
      ? "This firmware does not list config.json's members: they are edited in the file, on a computer, the card out."
      : `config.json's members were not read. ${refusalText(reply)}`;
    return;
  }
  members.clear();
  for (const item of reply.items) {
    if (item.name === "item" && item.words[0] === "member") {
      const row = memberRow(memberOf(item));
      members.set(row.name, row);
    }
  }
  element("members-list").replaceChildren(...[...members.values()].map((row) => row.form));
  const counted = shown(reply.line, "count");
  note.textContent = `${members.size} members, in the board's order.`;
  if (counted !== String(members.size)) {
    note.textContent = `${members.size} members came, and the board counted ${counted}.`;
  }
  showMembersHeld();
}

/** The members' values read again, the rows kept: after a save, which adds defaults to the file,
 *  and after a mount, which reads another card's. A field changes only where the file's value did,
 *  so that one being typed in is left alone. */
async function readMembersAgain() {
  if (!visible || members.size === 0) {
    return;
  }
  const reply = await connection.ask("config");
  if (!reply.ok) {
    return;
  }
  for (const item of reply.items) {
    const row = members.get(shown(item, "name"));
    if (item.name !== "item" || item.words[0] !== "member" || row === undefined) {
      continue;
    }
    const value = memberValueText(shown(item, "value"));
    if (value !== row.value) {
      showMemberValue(row, value);
    }
  }
}

/** A member's row: its name with its "?" and the help it opens, its value in a field suited to its
 *  kind -- yes or no chosen, digits typed for a number -- Set, its kind and range in words, and the
 *  board's last word on it. */
function memberRow(member) {
  const row = {
    name: member.name,
    kind: member.kind,
    value: member.value,
    form: make("form", "parameter member", ""),
    input: document.createElement(member.kind === "yes_no" ? "select" : "input"),
    setButton: make("button", "", "Set"),
    message: make("p", "parameter-message", ""),
  };
  const label = make("label", "parameter-name", member.name);
  label.htmlFor = `member-${member.name}`;
  // The help came with the list: the "?" only shows it (shell.js toggles it).
  const about = make("p", "help-text", member.help === "" ? "This firmware has no help for it." : member.help);
  about.id = `about-member-${member.name}`;
  about.hidden = true;
  const help = make("span", "help", "?");
  help.setAttribute("role", "button");
  help.tabIndex = 0;
  help.setAttribute("aria-label", `What ${member.name} holds`);
  help.setAttribute("aria-expanded", "false");
  help.setAttribute("aria-controls", about.id);
  const name = make("span", "parameter-label", "");
  name.append(label, help);
  row.input.id = label.htmlFor;
  if (member.kind === "yes_no") {
    for (const [value, words] of [["", "not set"], ["yes", "yes"], ["no", "no"]]) {
      const option = make("option", "", words);
      option.value = value;
      row.input.append(option);
    }
  } else {
    row.input.placeholder = member.kind === "date" ? "YYYY-MM-DD" : "not set";
    row.input.setAttribute("inputmode", memberInputMode(member.kind, member.range));
    row.input.setAttribute("autocomplete", "off");
    row.input.setAttribute("autocapitalize", "off");
    row.input.setAttribute("spellcheck", "false");
  }
  row.setButton.type = "submit";
  row.message.setAttribute("role", "status");
  row.form.noValidate = true;
  row.form.append(name, row.input, row.setButton, about, make("p", "parameter-notes", memberNotes(member.kind, member.range)), row.message);
  row.form.addEventListener("submit", (submit) => {
    // A form's own submit would load another page: this one stays and sends a line instead.
    submit.preventDefault();
    setMember(row);
  });
  showMemberValue(row, member.value);
  return row;
}

/** A member's value in its field. A select is given the value as an option of its own when the
 *  file holds one that is not yes or no, as a hand may have written, so that it shows as it is. */
function showMemberValue(row, value) {
  row.value = value;
  const listed = [...row.input.children].some((option) => option.value === value);
  if (row.kind === "yes_no" && !listed) {
    const option = make("option", "", value);
    option.value = value;
    row.input.append(option);
  }
  row.input.value = value;
}

/** **A member's Set**: `config set`, unless the field holds the value the file has already; the
 *  answer in the row, the field back to the file's value after a refusal. */
async function setMember(row) {
  const typed = row.input.value;
  row.message.classList.remove("refused");
  if (sameValue(memberText(row.kind, typed), row.value)) {
    row.message.textContent = "config.json holds that already: nothing sent.";
    showMemberValue(row, row.value);
    return;
  }
  row.message.textContent = "Setting ...";
  const reply = await connection.askCommand(["config", "set"], memberFields(row.name, row.kind, typed));
  const answer = memberAnswer(reply);
  row.message.textContent = answer.text;
  row.message.classList.toggle("refused", answer.refused);
  showMemberValue(row, answer.value === null ? row.value : answer.value);
}

/** The members read-only, Set hidden, while an experiment runs or waits or no card is mounted, and
 *  why said above them. */
function showMembersHeld() {
  const why = membersHeldBecause(experimentState, cardMounted);
  element("members-held").hidden = why === null;
  element("members-held").textContent = why === null ? "" : why;
  for (const row of members.values()) {
    row.input.disabled = why !== null;
    row.setButton.hidden = why !== null;
  }
}

// --- the network ----------------------------------------------------------------------------------

const NETWORK_FIELDS = [["name", "network-name"], ["channel", "network-channel"], ["power_dbm", "network-power"], ["address", "network-address"]];

/** A `wifi status` or `wifi set` line's network in words. */
function networkWords(line) {
  return `${shown(line, "name")}, channel ${shown(line, "channel")}, ${shown(line, "power_dbm")} dBm, http://${shown(line, "address")}/`;
}

/** The form filled from a line, each field's value kept: Keep sends the fields changed since. */
function fillNetworkForm(line) {
  for (const [key, id] of NETWORK_FIELDS) {
    const value = valueOrEmpty(shown(line, key));
    element(id).value = value;
    networkFilled.set(key, value);
  }
}

/** The settings kept for the next restart as a line of their own (name, channel, power_dbm,
 *  address), read from a `wifi status` that names them: firmware from 2026-12-14 adds
 *  kept_name, kept_channel, kept_power_dbm and kept_address while a restart is pending. null
 *  when the line does not, as older firmware's does not. */
function keptFromStatus(line) {
  const channel = shown(line, "kept_channel");
  if (channel === "-") {
    return null;
  }
  const text = `kept name=${shown(line, "kept_name")} channel=${channel} power_dbm=${shown(line, "kept_power_dbm")} address=${shown(line, "kept_address")}`;
  return parseLine(text);
}

/** A restart waits for settings this page did not keep itself (kept before a reload, or by
 *  another client), and `wifi status` did not name them. */
function keptSettingsUnknown() {
  return shown(networkInUse, "restart_pending") === "yes" && networkKept === null;
}

async function loadNetwork() {
  if (!visible) {
    return;
  }
  const reply = await connection.ask("wifi status");
  if (!reply.ok) {
    element("network-now").textContent = `Not read. ${refusalText(reply)}`;
    return;
  }
  networkInUse = reply.line;
  const pending = shown(reply.line, "restart_pending") === "yes";
  if (!pending) {
    // Nothing waits for a restart: what is kept is what is in use.
    networkKept = null;
  } else {
    // The board names what the restart takes: that, rather than what this page last kept,
    // which another client may have changed since.
    const kept = keptFromStatus(reply.line);
    if (kept !== null) {
      networkKept = kept;
    }
  }
  let next = "";
  if (pending && networkKept !== null) {
    next = ` Kept for the next restart: ${networkWords(networkKept)}.`;
    if (shown(reply.line, "passphrase_changes") === "yes") {
      next += " The passphrase changes too.";
    }
  } else if (pending) {
    next = " Other settings wait for the next restart, and this firmware does not say which: Keep sends every field below, so that the restart takes what they show; the passphrase stays as kept unless one is typed.";
  }
  element("network-now").textContent = `In use: ${networkWords(reply.line)}; the access point ${shown(reply.line, "state")}.${next}`;
  // The form shows what the next restart takes, when this page knows it.
  fillNetworkForm(networkKept !== null ? networkKept : reply.line);
}

/** `wifi set` with the fields changed since the form was filled, every field when the kept ones
 *  are unknown, and a passphrase only when one was typed: it is cleared at once, whatever the
 *  answer, and never shown. */
async function keepNetwork(submit) {
  submit.preventDefault();
  const everyField = keptSettingsUnknown();
  const fields = [];
  for (const [key, id] of NETWORK_FIELDS) {
    const value = element(id).value.trim();
    if (value !== "" && (everyField || value !== networkFilled.get(key))) {
      fields.push([key, value]);
    }
  }
  const passphrase = element("network-passphrase").value;
  element("network-passphrase").value = "";
  if (passphrase !== "") {
    fields.push(["passphrase", passphrase]);
  }
  const message = element("network-message");
  if (fields.length === 0) {
    message.textContent = "Nothing changed, so nothing was sent.";
    return;
  }
  message.textContent = "Keeping ...";
  const reply = await connection.askCommand(["wifi", "set"], fields);
  if (!reply.ok) {
    message.textContent = refusalText(reply);
    return;
  }
  // The echo is the kept settings: the form shows them, and an undo is a change from them.
  networkKept = reply.line;
  fillNetworkForm(reply.line);
  message.textContent = `Kept for the next restart: ${networkWords(reply.line)}. Restart to use them.`;
  await loadNetwork();
}

/** `wifi scan`: each channel's networks, its strongest and the load the stand would share there,
 *  as the board sums it (its neighbours' networks weighed in), in a table; the quietest and the one
 *  in use named, and any other channel put in the form by its row's button, for Keep. */
async function scanChannels() {
  const button = element("scan-run");
  const message = element("scan-message");
  button.disabled = true;
  message.textContent = "Scanning every channel, about 15 s; the stand's network pauses between them ...";
  const reply = await connection.ask("wifi scan");
  button.disabled = false;
  if (!reply.ok) {
    message.textContent = refusalText(reply);
    return;
  }
  const quietest = shown(reply.line, "quietest");
  const current = shown(reply.line, "current");
  const rows = element("scan-rows");
  rows.replaceChildren();
  for (const item of reply.items) {
    if (item.name !== "item" || item.words[0] !== "channel") {
      continue;
    }
    const channel = shown(item, "channel");
    const row = make("tr", "", "");
    row.append(make("td", "", channel), make("td", "", shown(item, "networks")),
      make("td", "", shown(item, "strongest_dbm")), make("td", "", shown(item, "load_dbm")));
    const notes = make("td", "", "");
    const names = [];
    if (channel === quietest) {
      names.push("quietest");
    }
    if (channel === current) {
      names.push("in use");
    }
    if (names.length > 0) {
      notes.append(make("span", "", names.join(", ") + " "));
    }
    if (channel !== current) {
      const use = make("button", "", "Use");
      use.type = "button";
      use.addEventListener("click", () => {
        element("network-channel").value = channel;
        element("network-message").textContent = `Channel ${channel} is in the form: Keep for the next restart, then Restart.`;
      });
      notes.append(use);
    }
    row.append(notes);
    rows.append(row);
  }
  element("scan-table").hidden = false;
  const durationMs = numberOf(reply.line, "duration_ms");
  const took = durationMs === null ? "" : ` in ${Math.round(durationMs / 1000)} s`;
  message.textContent = `${shown(reply.line, "networks")} networks heard${took}. The lower the load, the quieter the channel. ` +
    "ESP-NOW and Bluetooth do not show: keep a channel they use free by hand.";
}

/** What Restart does to the network, as far as this page knows. */
function restartWarning() {
  const question = "Restart the stand?";
  if (networkInUse === null) {
    return `${question} This page joins again by itself, unless settings kept for the restart change the network: then join the network the stand's screen names.`;
  }
  if (shown(networkInUse, "restart_pending") !== "yes") {
    return `${question} Its network stays as it is, and this page joins again by itself.`;
  }
  if (networkKept === null) {
    return `${question} It takes settings kept earlier, which this page cannot read: if this page does not join again by itself, join the network the stand's screen names.`;
  }
  return `${question} This page joins again by itself, unless the network's name, passphrase or address changed: then join ${shown(networkKept, "name")} and open http://${shown(networkKept, "address")}/.`;
}

// --- the card, the board, the clients, the probe ------------------------------------------------------

async function loadCard() {
  if (!visible) {
    return;
  }
  const reply = await connection.ask("card status");
  let text = reply.ok ? "No card mounted." : `Not read. ${refusalText(reply)}`;
  if (reply.ok && shown(reply.line, "mounted") === "yes") {
    text = `Mounted: ${sizeFromMegabytes(numberOf(reply.line, "free_mb"))} free of ${sizeFromMegabytes(numberOf(reply.line, "total_mb"))}.`;
  }
  element("card-now").textContent = text;
  if (reply.ok) {
    cardMounted = shown(reply.line, "mounted") === "yes";
    showMembersHeld();
  }
}

async function cardAction(command, done) {
  await answerInto("card-message", command, done);
  await loadCard();
}

async function loadBoard() {
  for (const [name, id] of [["firmware", "board-firmware"], ["uptime_s", "board-uptime"], ["reset_reason", "board-reset-reason"], ["clock", "board-clock"]]) {
    if (!visible) {
      return;
    }
    const reply = await connection.askCommand(["get", name]);
    let text = reply.ok ? shown(reply.line, name) : refusalText(reply);
    if (reply.ok && name === "uptime_s") {
      text = durationFromSeconds(numberOf(reply.line, name));
    }
    element(id).textContent = text;
  }
}

/** The `item` lines of a reply, made into list rows, or the refusal, or `none` for no item. */
function listInto(id, reply, word, rowText, none) {
  const rows = reply.items.filter((item) => item.name === "item" && item.words[0] === word).map((item) => make("li", "", rowText(item)));
  if (!reply.ok) {
    rows.push(make("li", "refused", refusalText(reply)));
  } else if (rows.length === 0) {
    rows.push(make("li", "", none));
  }
  element(id).replaceChildren(...rows);
}

async function loadClients() {
  if (!visible) {
    return;
  }
  const reply = await connection.ask("clients");
  listInto("clients-list", reply, "client", (item) => {
    const where = shown(item, "address") === "-" ? "" : ` at ${shown(item, "address")}`;
    return `${shown(item, "name")}${where}: connected for ${durationFromSeconds(numberOf(item, "connected_s"))}, longest silence ${shown(item, "longest_gap_ms")} ms`;
  }, "No client listed.");
}

async function probe() {
  element("probe-list").replaceChildren(make("li", "", "Probing every part ..."));
  const reply = await connection.ask("probe");
  const rows = probeRows(reply.items).map((row) => make("li", row.problem ? "refused" : "", row.text));
  if (!reply.ok) {
    rows.push(make("li", "refused", refusalText(reply)));
  } else if (!rows.some((row) => row.className === "refused")) {
    rows.push(make("li", "", `No problem found (the board counted ${shown(reply.line, "problems")}).`));
  }
  element("probe-list").replaceChildren(...rows);
}

/**
 * **`probe`'s items as rows**: each part's problem, or `well` for a part whose self-test took a
 * reading, with that reading in words. An item without `problem=`, a firmware's from before the
 * readings, is a problem, as every item was then.
 */
export function probeRows(items) {
  const rows = [];
  for (const item of items) {
    if (item.name !== "item" || item.words[0] !== "probe") {
      continue;
    }
    const problem = shown(item, "problem") !== "no";
    const readings = readingWords(item);
    const reading = readings.length === 0 ? "" : ` (${readings.join(", ")})`;
    rows.push({ problem, text: `${shown(item, "part")}: ${problem ? shown(item, "text") : "well"}${reading}` });
  }
  return rows;
}

// --- the sensors ------------------------------------------------------------------------------------

/** Each unit a field's name ends with (protocol.md, `sensor`), and how the page writes it; the
 *  longer endings first, so that `_mg` is not taken for `_g`. */
const UNITS = [["_percent", "%"], ["_counts", "counts"], ["_dba", "dB(A)"], ["_rpm", "RPM"], ["_hz", "Hz"], ["_mv", "mV"], ["_ma", "mA"], ["_mg", "mg"], ["_pa", "Pa"],
  ["_us", "\u00b5s"], ["_ns", "ns"], ["_c", "\u00b0C"], ["_g", "g"], ["_v", "V"]];

/** **The fields whose name alone reads wrongly**, each with its words and its unit: `rpm` has no
 *  `_` before its unit, and "electrical" alone says nothing of a speed. */
const LABELS = new Map([["rpm", ["speed", "RPM"]], ["electrical_rpm", ["electrical speed", "RPM"]]]);

/** A `sensor` or `probe` item's fields that are not readings: who and how it is, not what it reads.
 *  `room`, whether the room's temperature is the part's now, is said in the boxes above the table. */
const NOT_READINGS = ["name", "part", "problem", "state", "age_ms", "text", "bus", "address", "found", "rate_hz", "room"];

/** **What each part is, in a few words**, under its name in the table: the chips' names say
 *  nothing to a reader without the docs. A part a later firmware adds has none, and shows its
 *  name alone. */
const PART_WORDS = new Map([
  ["ina226", "the supply's current"], ["bmp280", "the room's pressure, and its temperature without the SHT45"],
  ["sht45", "the room's temperature and humidity"],
  ["aht20", "the air under the display"], ["hx711", "the load cell"], ["sdp810", "the wake's pressure"],
  ["qmi8658c", "the vibration"], ["microphone_top", "a microphone"], ["microphone_plane", "a microphone"],
  ["microphone_bottom", "a microphone"], ["esc", "the motor's controller"], ["chip", "the P4's own temperature"],
  ["supply", "the supply, from the INA226"],
]);

/** **Each room sensor's temperature offset in config.json**, by the part's name, set in the
 *  config.json panel above: the room's line names the one in use. The SHT45's keeps the name it has
 *  always had, as every config.json and experiment holds it. */
const OFFSET_MEMBERS = new Map([["sht45", "calibration.room_temperature_offset_c"],
  ["bmp280", "calibration.bmp280_temperature_offset_c"], ["aht20", "calibration.aht20_temperature_offset_c"]]);

/** **The two parts that may give the room's temperature**, in words, by their names. */
const ROOM_PARTS = new Map([["sht45", "the SHT45's"], ["bmp280", "the BMP280's"]]);

/** Milliseconds as "430 ms", "2.5 s" or "3 min 5 s"; `-` for none. */
export function ageWords(milliseconds) {
  if (milliseconds === null) {
    return "-";
  }
  if (milliseconds < 1000) {
    return `${milliseconds} ms`;
  }
  return milliseconds < 60000 ? `${(milliseconds / 1000).toFixed(1)} s` : durationFromSeconds(milliseconds / 1000);
}

/** **An age the board gave, `laterMs` on**: what the reading's age is now, when the answer it came
 *  in is that old; null stays null. */
function agedBy(milliseconds, laterMs) {
  return milliseconds === null ? null : milliseconds + laterMs;
}

/**
 * **An item's readings in words**, in its order: `temperature_c=28.06` as "temperature 28.06 degrees C",
 * the unit taken from the field's name, the name's words before it, or the words of
 * [`LABELS`]; a part's own reading that has the room's beside it (`temperature_c` beside
 * `room_temperature_c`) said as its own; a reading with an age of its own (`temperature_age_ms`)
 * with that age, `laterMs` on; one without a value left out, so that a part reads as what it has.
 * A value's `%20` and `%25` read back as a space and a percent sign (lines.js, `wordText`).
 */
export function readingWords(item, laterMs = 0) {
  const words = [];
  for (const [field, value] of item.fields) {
    if (NOT_READINGS.includes(field) || field.endsWith("_age_ms") || value === null) {
      continue;
    }
    const unit = UNITS.find(([ending]) => field.endsWith(ending));
    const stem = unit === undefined ? field : field.slice(0, field.length - unit[0].length);
    let label = stem.replace(/_/g, " ");
    let unitWords = unit === undefined ? "" : unit[1];
    if (LABELS.has(field)) {
      [label, unitWords] = LABELS.get(field);
    } else if (item.fields.has(`room_${field}`)) {
      // A Map's `has` is true for a field present without a value too: the SHT45's own is its
      // own whether or not the room's could be worked out.
      label = `own ${label}`;
    }
    let text = unitWords === "" ? `${label} ${wordText(value)}` : `${label} ${wordText(value)} ${unitWords}`;
    const ownAge = numberOf(item, `${stem}_age_ms`);
    if (ownAge !== null) {
      text += ` (${ageWords(agedBy(ownAge, laterMs))} old)`;
    }
    words.push(text);
  }
  return words;
}

/** **A `sensor command=get` item as a row of the table**: the part, what it is, its readings in
 *  words, the age of its reading, `laterMs` on, its state, and the board's words on it, if any. */
export function sensorRow(item, laterMs = 0) {
  const readings = readingWords(item, laterMs);
  const part = shown(item, "name");
  return {
    part,
    what: PART_WORDS.has(part) ? PART_WORDS.get(part) : "",
    readings: readings.length === 0 ? "-" : readings.join(", "),
    age: ageWords(agedBy(numberOf(item, "age_ms"), laterMs)),
    state: shown(item, "state"),
    note: shown(item, "text") === "-" ? "" : shown(item, "text"),
  };
}

/**
 * **The room's temperature and the three sensors' own, side by side**: the room's, which the
 * experiments take -- the SHT45's plus its offset while it answers, else the BMP280's plus its own,
 * the part whose item says `room=yes` -- with `from`, that part's name, and `offset`, its offset in
 * use; then the SHT45's own, the BMP280's and the AHT20's, each as its part's item gives it, with
 * its age, `laterMs` on. Null for a part not in the answer or without a reading. **A firmware
 * before the BMP280 could stand in** sends no `room`: its room's is the SHT45's alone, as then.
 */
export function roomTemperatures(items, laterMs = 0) {
  const byName = new Map();
  for (const item of items) {
    if (item.name === "item" && item.words[0] === "sensor") {
      byName.set(shown(item, "name"), item);
    }
  }
  const reading = (name, field) => {
    const item = byName.get(name);
    if (item === undefined || shown(item, field) === "-") {
      return null;
    }
    return { value: shown(item, field), age: ageWords(agedBy(numberOf(item, "age_ms"), laterMs)) };
  };
  // The part whose item says it is the room's now; with no `room` anywhere, an older firmware's
  // answer, the SHT45, whose made the room's was the room's then. A guard clause per part.
  let from = null;
  let anyRoomField = false;
  for (const name of ROOM_PARTS.keys()) {
    const item = byName.get(name);
    if (item === undefined || !item.fields.has("room")) {
      continue;
    }
    anyRoomField = true;
    if (shown(item, "room") === "yes") {
      from = name;
    }
  }
  if (!anyRoomField) {
    from = "sht45";
  }
  const room = from === null ? null : reading(from, "room_temperature_c");
  return {
    room,
    from: room === null ? null : from,
    sht45: reading("sht45", "temperature_c"),
    bmp280: reading("bmp280", "temperature_c"),
    aht20: reading("aht20", "temperature_c"),
    // The offset of the part the room's comes from; the SHT45's while there is none, the one
    // that would be added first.
    offset: reading(room === null ? "sht45" : from, "offset_c"),
  };
}

/** **Why the three differ, and which the experiments take**, in words, under the boxes: each
 *  sensor reads the air where it stands, and the room's is the SHT45's plus its offset, or while
 *  the SHT45 is silent the BMP280's plus its own, with no humidity then, each found against a
 *  reference thermometer; with no offset, where to set one; without either part, what the setup
 *  asks for instead. */
export function roomNote(temperatures) {
  const spots = "Each reads the air where it stands: the BMP280 and the AHT20 share one module under the display's stand, "
    + "the SHT45 stands in its slot beside the perfboard, and the electronics warm each differently, so the three differ and none is the room's.";
  const sht45 = OFFSET_MEMBERS.get("sht45");
  const bmp280 = OFFSET_MEMBERS.get("bmp280");
  if (temperatures.room === null) {
    return `${spots} The experiments take the SHT45's plus ${sht45}, or while the SHT45 does not answer the BMP280's plus ${bmp280}: `
      + "with neither reading now, the setup asks for the room's temperature typed.";
  }
  const member = OFFSET_MEMBERS.get(temperatures.from);
  const takes = temperatures.from === "bmp280"
    ? `The SHT45 does not answer now, so the experiments have no humidity and take the BMP280's plus ${member}`
    : `The experiments take the SHT45's plus ${member}`;
  const offset = temperatures.offset === null ? 0 : Number(temperatures.offset.value);
  if (offset === 0) {
    return `${spots} ${takes}, none set now: if a reference thermometer beside the stand reads otherwise, set the difference as ${member} in config.json above.`;
  }
  return `${spots} ${takes} (now ${temperatures.offset.value} \u00b0C), found against a reference thermometer.`;
}

/** **A text with each offset's member name breakable at its dots and underscores**: a `<code>`
 *  with a `<wbr>` after each, so that a phone breaks each long name there rather than anywhere,
 *  and a copy of the name is still the name. The rest stays text. */
function withMemberBreaks(text) {
  const nodes = [];
  // `split` with a regular expression that has a capturing group keeps each match among the
  // pieces: text, a member's name, text, and so on. The names hold only letters, digits, `_` and
  // `.`, and each `.` is escaped so that it matches a dot alone.
  const names = [...OFFSET_MEMBERS.values()].map((name) => name.replace(/\./g, "\\."));
  const pieces = text.split(new RegExp(`(${names.join("|")})`));
  pieces.forEach((piece, index) => {
    // The odd places hold the names matched.
    if (index % 2 === 1) {
      const code = make("code", "", "");
      // Each dot and underscore kept at the end of its piece: "calibration.", "room_", ... "c".
      for (const part of piece.replace(/([._])/g, "$1\n").split("\n")) {
        code.append(part, document.createElement("wbr"));
      }
      nodes.push(code);
    } else if (piece !== "") {
      nodes.push(piece);
    }
  });
  return nodes;
}

/** The panel open and the view shown: ask now and every few seconds; otherwise stop asking. */
function followSensorsPanel() {
  if (visible && element("settings-sensors").open) {
    startSensors();
  } else {
    stopSensors();
  }
}

function startSensors() {
  if (sensorsTimer !== null) {
    return;
  }
  sensorsTimer = setInterval(readSensors, SENSORS_EVERY_MS);
  readSensors();
}

function stopSensors() {
  clearInterval(sensorsTimer);
  sensorsTimer = null;
}

/**
 * **Every part's readings, asked once** (`sensor command=get`): never a second while the first is
 * unanswered, as the board answers one command at a time and a slow answer would pile them up; and
 * none while an experiment runs or waits after a stop, as each command would become a row of its
 * events.csv -- the Run view shows the run's readings, and the console still sends one by hand.
 * Paused, the last readings stay, their ages counted on.
 */
async function readSensors() {
  if (!visible || sensorsAsking) {
    return;
  }
  if (["running", "waiting"].includes(experimentState)) {
    showSensorsStale("Paused while an experiment runs: each ask would be a row of its events.csv. The Run view shows the run's readings.");
    return;
  }
  sensorsAsking = true;
  const reply = await connection.ask("sensor command=get");
  sensorsAsking = false;
  if (visible) {
    showSensors(reply);
  }
}

/** **The status line under the hint, set only when its words change**: it is a `role="status"`
 *  region, which a screen reader reads out at each change, and the same words every 3 s would be
 *  read out every 3 s. */
function sensorsStatus(text) {
  if (element("sensors-status").textContent !== text) {
    element("sensors-status").textContent = text;
  }
}

/** The answer into the panel: the four temperatures, the line under them, and a row a part; a
 *  refusal said, the last readings kept with their ages counted on. */
function showSensors(reply) {
  if (!reply.ok) {
    showSensorsStale(reply.code === "unknown_command"
      ? "This firmware has no sensor command: get room_temperature_c in the console below gives the room's temperature."
      : `Not read. ${asSentence(refusalText(reply))}`);
    return;
  }
  const items = reply.items.filter((item) => item.name === "item" && item.words[0] === "sensor");
  // `performance.now()`: milliseconds on a clock that only goes forward, whatever the wall
  // clock does, for the ages counted on from this answer.
  sensorsLast = { items, at: performance.now() };
  drawSensors(items, 0, false);
  sensorsStatus(`${items.length} parts, as the board last read them.`);
}

/** Words ended with a full stop, unless they end a sentence already: the board's own words end
 *  with none, and more follow them in the status. */
function asSentence(words) {
  return /[.!?]$/.test(words) ? words : `${words}.`;
}

/** **No new answer**, paused or refused: the words why, and the last answer's readings, if there
 *  was one, greyed, each age the board gave plus the time since. */
function showSensorsStale(why) {
  if (sensorsLast === null) {
    sensorsStatus(why);
    return;
  }
  drawSensors(sensorsLast.items, Math.round(performance.now() - sensorsLast.at), true);
  sensorsStatus(`${why} Below, in grey, the last readings the board gave, their ages counted on from then.`);
}

/** The boxes, the line under them and the table, from an answer's items, `laterMs` after it came;
 *  `stale` greys them. */
function drawSensors(items, laterMs, stale) {
  const temperatures = roomTemperatures(items, laterMs);
  for (const [name, id] of [["room", "sensors-room"], ["sht45", "sensors-sht45"], ["bmp280", "sensors-bmp280"], ["aht20", "sensors-aht20"]]) {
    const reading = temperatures[name];
    element(id).textContent = reading === null ? "-" : `${reading.value} \u00b0C`;
    element(`${id}-age`).textContent = reading === null ? "" : `${reading.age} old`;
  }
  // The room's says which part it came from.
  if (temperatures.room !== null) {
    element("sensors-room-age").textContent = `${ROOM_PARTS.get(temperatures.from)}, ${temperatures.room.age} old`;
  }
  element("sensors-room-note").replaceChildren(...withMemberBreaks(roomNote(temperatures)));
  const rows = items.map((item) => {
    const row = sensorRow(item, laterMs);
    const tr = make("tr", row.state === "failed" || row.state === "absent" ? "refused" : "", "");
    const part = make("th", "", row.part);
    if (row.what !== "") {
      part.append(make("span", "sensor-what", row.what));
    }
    const readings = make("td", "", row.readings);
    if (row.note !== "") {
      readings.append(make("span", "sensor-note", row.note));
    }
    // `data-label` is the cell's heading when a phone stacks a row's cells (stand.css).
    const age = make("td", "sensor-age", row.age);
    age.dataset.label = "Age";
    const state = make("td", "sensor-state", row.state);
    state.dataset.label = "State";
    tr.append(part, readings, age, state);
    return tr;
  });
  element("sensors-rows").replaceChildren(...rows);
  element("sensors-table").hidden = rows.length === 0;
  element("sensors-table").classList.toggle("stale", stale);
  element("sensors-trio").classList.toggle("stale", stale);
}

// --- the console ------------------------------------------------------------------------------------

async function sendFromConsole(submit) {
  submit.preventDefault();
  const field = element("console-line");
  const typed = field.value.trim();
  if (typed === "") {
    return;
  }
  print("sent", `> ${withPassphraseHidden(typed)}`);
  const words = typed.split(" ").filter((word) => word !== "");
  if (words[0] === "show") {
    field.value = "";
    print("note", "Not sent: the pages keep status lines on and telemetry off; show is the USB console's command.");
    return;
  }
  if (words[0] === "file" && words[1] === "get") {
    field.value = "";
    print("note", "Not sent: file get is the Python tool's, and here it would hold every command until the whole file had come. A browser takes a file from /files/<path>.");
    return;
  }
  // Too long or not printable ASCII: said and left in the field to be put right, as nothing went.
  // No maxlength on the field: a browser cuts a pasted line there without a word, and the rest
  // would go.
  const refusal = lineRefusal(typed);
  if (refusal !== null) {
    print("refused", `Not sent: ${refusal}.`);
    return;
  }
  field.value = "";
  // ask() sends stop at once, past the queue.
  const reply = await connection.ask(typed);
  for (const item of reply.items) {
    print("reply", item.text);
  }
  if (reply.line !== null) {
    print(reply.ok ? "reply" : "refused", reply.line.text);
  } else {
    print(reply.ok ? "note" : "refused", reply.ok ? reply.text : refusalText(reply));
  }
}

function print(kind, text) {
  const log = element("console-log");
  // Follow the newest line, unless the reader scrolled up to older ones; keep the last 300.
  const following = log.scrollHeight - log.scrollTop - log.clientHeight < 32;
  log.append(make("div", `console-${kind}`, text));
  while (log.children.length > 300) {
    log.firstElementChild.remove();
  }
  if (following) {
    log.scrollTop = log.scrollHeight;
  }
}

/** A slow answer, said: a stalled card job holds every command behind it. */
function showWaiting() {
  const flight = connection.inFlight();
  const out = element("console-waiting");
  out.hidden = flight === null || performance.now() - flight.sentAt < 3000;
  if (!out.hidden) {
    const seconds = Math.round((performance.now() - flight.sentAt) / 1000);
    out.textContent = `Waiting ${seconds} s for the answer to: ${withPassphraseHidden(flight.line)}${flight.behind > 0 ? `, and ${flight.behind} more behind it` : ""}.`;
  }
}
