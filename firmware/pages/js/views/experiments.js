// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//
// views/experiments.js: Experiments, `/experiments` (doc/protocol.md, "The pages", "Download"):
// the experiments on the card, newest first, from `experiment list`; each one's Results, a link to
// `/results/<id>`, its words from the list's `report=`; each one's files from `file list`, every
// file a link to `GET /files/<path>?download=1`; a ticked set, each with its base, as one link to
// the board's `GET /pack?id=<id>...`, its size and time estimated from the files'; and Delete, the
// folder with all it holds, confirmed inline with Yes or No. While an experiment runs or waits,
// the card is the run's: nothing is asked of it from here, and downloads, results and deletions
// wait; at its end the list is asked again each second while the board, still closing the run,
// refuses it. Markup: index.html's `view-experiments`; rows made here.

import * as connection from "../connection.js";
import { parseLine, shown, numberOf, sizeFromBytes, sizeFromMegabytes, durationFromSeconds, refusalText, REHEARSAL } from "../lines.js";

/** The stand's download rate, about 900 KB/s (940 measured; protocol.md, "Download"): the estimate's. */
export const DOWNLOAD_BYTES_PER_S = 900000;
/** The most experiments the board puts in one pack. */
export const MOST_IN_A_PACK = 20;
const MOST_FOLDERS = 10;  // listed in one experiment's at most: it has two, audio/ and vibration/
/** A list the board refuses while it closes a run that is over, asked again this often, and so
 *  many times at most: the close writes the last rows and the report, then gives the card back. */
const CLOSING_RETRY_MS = 1000;
const MOST_CLOSING_TRIES = 30;
const STATES = { waiting: "waiting after a stop", ended: "ended early", interrupted: "interrupted by a reset" };
const COLUMNS = ["Pack", "Started", "Name", "Kind", "State", "Propeller", "Base", "Report", "Files"];

const element = (id) => document.getElementById(id);
let experiments = [];         // the `item experiment` lines, newest first
const byId = new Map();       // an id -> its line
const rows = new Map();       // an id -> its row's elements
let ticked = new Set();       // the ids in the pack
const filesById = new Map();  // an id -> { files: [{ path, bytes }], refusal, partial }, once listed
const listing = new Set();    // the ids whose folder is being listed
let wanted = null;            // the id the address names: ticked and opened once listed
let lastCardState = null;
let held = false;             // an experiment runs or waits: the card is its own
let generation = 0;           // each refresh and each leaving: an older refresh's answers are dropped
let visible = false;
let wired = false;
let cancels = [];
let closingTries = 0;         // lists refused since a run ended, while the board closed it
let closingTimer = null;

// --- the pure parts, checked by tests.html -------------------------------------------------------

/** "2026-12-06 15:10" from an id, `<YYYY-MM-DD>_<HHMM>_<name>`; `-` for any other. */
export function whenFromId(id) {
  const match = /^([0-9]{4}-[0-9]{2}-[0-9]{2})_([0-9]{2})([0-9]{2})_/.exec(String(id));
  return match === null ? "-" : `${match[1]} ${match[2]}:${match[3]}`;
}

/** Newest first: an id starts with its date and time. */
export function newestFirst(lines) {
  return [...lines].sort((first, second) => {
    const a = shown(first, "id");
    const b = shown(second, "id");
    if (a === b) {
      return 0;
    }
    return a < b ? 1 : -1;
  });
}

/** The name an experiment goes by: its id without one. */
export function nameOf(line) {
  return shown(line, "name") === "-" ? shown(line, "id") : shown(line, "name");
}

/** The ids of the experiments whose base `id` is. */
export function basedOn(id, lines) {
  return lines.filter((line) => shown(line, "base") === id).map((line) => shown(line, "id"));
}

/** The ticks once `id` is ticked: its base too, when the card has it, for the analyzer. */
export function tickWithBase(ticks, id, lines) {
  const next = new Set(ticks);
  next.add(id);
  const base = lines.has(id) ? shown(lines.get(id), "base") : "-";
  if (base !== "-" && lines.has(base)) {
    next.add(base);
  }
  return next;
}

/** What the pack says of each ticked experiment's base: in it, left out, or not on the card. */
export function packNotes(ids, ticks, lines) {
  const notes = [];
  for (const id of ids) {
    const base = lines.has(id) ? shown(lines.get(id), "base") : "-";
    if (base === "-" || base === id) {
      continue;
    }
    if (ticks.has(base)) {
      notes.push(`${base} goes in the pack as the base of ${id}.`);
    } else if (lines.has(base)) {
      notes.push(`${base}, the base of ${id}, is not ticked: the analyzer needs it to compare the two.`);
    } else {
      notes.push(`${base}, the base of ${id}, is not on the card: the pack goes without it.`);
    }
  }
  return notes;
}

/** The board's pack of these ids, or null for none or more than it takes. */
export function packAddress(ids) {
  if (ids.length === 0 || ids.length > MOST_IN_A_PACK) {
    return null;
  }
  return `/pack?${ids.map((id) => `id=${encodeURIComponent(id)}`).join("&")}`;
}

/** A card file's address, to be saved rather than shown. */
export function fileAddress(path) {
  return `/files/${path.split("/").map((part) => encodeURIComponent(part)).join("/")}?download=1`;
}

/** A `file list` reply's files, { path, bytes }, and folders, as card paths: the firmware names
 *  each from the card's root, and a bare name is taken as inside `folder`. */
export function entriesOf(items, folder) {
  const files = [];
  const folders = [];
  for (const item of items) {
    const named = shown(item, "path");
    if (item.name !== "item" || item.words[0] !== "file" || named === "-") {
      continue;
    }
    const path = named.startsWith(`${folder}/`) ? named : `${folder}/${named}`;
    if (path.endsWith("/")) {
      folders.push(path.slice(0, -1));
    } else {
      files.push({ path, bytes: numberOf(item, "bytes") });
    }
  }
  return { files, folders };
}

/** A pack's size from its experiments' listings, each undefined while listed: the files' bytes,
 *  the listings still to come, and the sizes missing. */
export function packEstimate(listings) {
  const estimate = { bytes: 0, files: 0, waiting: 0, unsized: 0 };
  for (const listed of listings) {
    if (listed === undefined) {
      estimate.waiting += 1;
      continue;
    }
    if (listed.refusal !== null || listed.partial) {
      estimate.unsized += 1;
    }
    for (const file of listed.files) {
      estimate.files += 1;
      if (file.bytes === null) {
        estimate.unsized += 1;
      } else {
        estimate.bytes += file.bytes;
      }
    }
  }
  return estimate;
}

/** The pack in words: how many, how large, how long at the stand's rate today. */
export function packWords(count, estimate) {
  if (count === 0) {
    return "Tick experiments to download them as one pack.";
  }
  const them = count === 1 ? "One experiment" : `${count} experiments`;
  if (count > MOST_IN_A_PACK) {
    return `${them} ticked, and a pack holds at most ${MOST_IN_A_PACK}.`;
  }
  if (estimate.waiting > 0) {
    return `${them} ticked: listing their files for the size ...`;
  }
  const seconds = estimate.bytes / DOWNLOAD_BYTES_PER_S;
  const time = seconds < 1 ? "under a second" : `about ${durationFromSeconds(seconds)}`;
  const more = estimate.unsized > 0 ? " More than that: some sizes are not known." : "";
  return `${them}, ${estimate.files} files: about ${sizeFromBytes(estimate.bytes)}, ${time} at about ${DOWNLOAD_BYTES_PER_S / 1000} KB/s.${more}`;
}

/** The experiment an address's query names, `?id=<id>`, or null: Run's way to its files. */
export function idAsked(search) {
  return new URLSearchParams(search).get("id");
}

/** An experiment's link to its results, in words from the list's `report=`: whether results.json
 *  is in its folder; a firmware that does not say leaves the plain word. */
export function resultsWords(line) {
  return shown(line, "report") === "no" ? "No report yet" : "Results";
}

/** The results view's address for an experiment. */
export function resultsPageAddress(id) {
  return `/results/${encodeURIComponent(id)}`;
}

// --- the view ---------------------------------------------------------------------------------------

function make(tag, className, text) {
  const made = document.createElement(tag);
  made.className = className;
  made.textContent = text;
  return made;
}

function button(text, action) {
  const made = make("button", "", text);
  made.type = "button";
  made.addEventListener("click", action);
  return made;
}

function note(text) {
  element("experiments-note").textContent = text;
}

export function enter() {
  visible = true;
  if (!wired) {
    element("experiments-refresh").addEventListener("click", refresh);
    element("experiments-pack-hint").textContent = `The size and the time are estimates from the files' sizes, at about ${DOWNLOAD_BYTES_PER_S / 1000} KB/s, the stand's rate today, one download at a time: one that fails at once may have met another. For a large pack a card reader is faster still, after Eject on Settings.`;
    wired = true;
  }
  wanted = idAsked(location.search);
  element("experiments-message").textContent = "";
  cancels = [
    connection.on("ready", refresh),
    connection.on("status", (status) => showHeld(status, false)),
    connection.on("card", cardChanged),
  ];
  showHeld(connection.lastStatus(), true);
  if (connection.isReady()) {
    refresh();
  }
}

export function leave() {
  visible = false;
  generation += 1;
  for (const cancel of cancels) {
    cancel();
  }
  clearTimeout(closingTimer);
  closingTimer = null;
}

/** A `card` line: the list read again when the card's state changed. */
function cardChanged(line) {
  const state = shown(line, "state");
  if (state !== lastCardState) {
    lastCardState = state;
    if (connection.isReady()) {
      refresh();
    }
  }
}

/** While an experiment runs or waits, the list stays as it was, greyed, its actions off. */
function showHeld(status, force) {
  const state = shown(status, "experiment_state");
  const nowHeld = state === "running" || state === "waiting";
  if (nowHeld === held && !force) {
    return;
  }
  const ended = held && !nowHeld;
  held = nowHeld;
  element("experiments-held").hidden = !held;
  element("experiments-held").textContent = state === "waiting"
    ? "An experiment stopped and waits for Retry or End on Run: downloads and deletions wait for it."
    : "An experiment runs: the card is its own, so the list, downloads and deletions wait for its end.";
  element("experiments-table").classList.toggle("held-list", held);
  showActions();
  showPack();
  if (ended) {
    // A new close: its own tries at the list.
    closingTries = 0;
  }
  if (ended && visible && connection.isReady()) {
    refresh();
  }
}

/** The card's state, then the list: on entering, after a reconnect, a change of card, a deletion,
 *  a run's end, and each second while the board, closing that run, refuses the list. */
async function refresh() {
  generation += 1;
  const mine = generation;
  if (!visible || held) {
    if (held && experiments.length === 0) {
      note("The list waits for the experiment's end.");
    }
    return;
  }
  note("Reading the card ...");
  const card = await connection.ask("card status");
  if (mine !== generation) {
    return;
  }
  if (card.ok && shown(card.line, "mounted") !== "yes") {
    element("experiments-card").textContent = "No card is mounted, and the experiments are on the card: put one in with the board unplugged, then Mount it on Settings.";
    showList([]);
    note("");
    return;
  }
  element("experiments-card").textContent = card.ok
    ? `The card: ${sizeFromMegabytes(numberOf(card.line, "free_mb"))} free of ${sizeFromMegabytes(numberOf(card.line, "total_mb"))}.`
    : `The card's state was not read. ${refusalText(card)}`;
  note("Reading the list ...");
  const reply = await connection.ask("experiment list");
  if (mine !== generation) {
    return;
  }
  if (reply.code === "unknown_command") {
    await listFolders(mine);
    return;
  }
  if (reply.code === "experiment_running" && !held && closingTries < MOST_CLOSING_TRIES) {
    // The status says done or ended as soon as a run's end is decided, while the board still
    // closes it -- the last rows, the report, the card given back -- and refuses the list
    // meanwhile: asked again in a second, the list shown, if any, kept until then.
    closingTries += 1;
    note("An experiment holds the card, or the board is still closing one that ended: the list is read again in a second.");
    clearTimeout(closingTimer);
    closingTimer = setTimeout(() => {
      closingTimer = null;
      if (mine === generation && visible) {
        refresh();
      }
    }, CLOSING_RETRY_MS);
    return;
  }
  if (!reply.ok) {
    // The list shown, if any, stays: it was right a moment ago.
    note(`The experiments were not read. ${refusalText(reply)}`);
    return;
  }
  closingTries = 0;
  const lines = reply.items.filter((item) => item.name === "item" && item.words[0] === "experiment");
  showList(lines);
  let text = lines.length === 0 ? "No experiment on the card yet: Set up makes the first." : `${lines.length} on the card, newest first.`;
  const counted = shown(reply.line, "count");
  if (counted !== "-" && counted !== String(lines.length)) {
    text += ` The board counted ${counted}.`;
  }
  note(text);
}

/** A firmware without `experiment list`: the folders under experiments/ stand in, ids alone, so
 *  that their files, the pack and Delete work all the same. */
async function listFolders(mine) {
  const reply = await connection.askCommand(["file", "list"], [["folder", "experiments"]]);
  if (mine !== generation) {
    return;
  }
  if (!reply.ok) {
    showList([]);
    note(reply.code === "not_found"
      ? "This firmware does not list experiments yet, and the card has no experiments folder: none was saved on it."
      : `This firmware does not list experiments yet, and the card's experiments folder was not read. ${refusalText(reply)}`);
    return;
  }
  const folders = entriesOf(reply.items, "experiments").folders;
  showList(folders.map((folder) => parseLine(`item experiment id=${folder.slice("experiments/".length)}`)));
  note(`This firmware does not list experiments yet: these are the ${folders.length} folders under experiments/ on the card, without their kind, state, name, propeller or base.`);
}

function showList(lines) {
  experiments = newestFirst(lines);
  byId.clear();
  rows.clear();
  filesById.clear();
  for (const line of experiments) {
    byId.set(shown(line, "id"), line);
  }
  // The ticks stay on the experiments still listed.
  ticked = new Set([...ticked].filter((id) => byId.has(id)));
  const made = [];
  for (const line of experiments) {
    made.push(...makeRow(line));
  }
  element("experiments-rows").replaceChildren(...made);
  element("experiments-table").hidden = experiments.length === 0;
  if (wanted !== null && byId.has(wanted)) {
    // Once: unticked later, it stays unticked through a refresh.
    ticked = tickWithBase(ticked, wanted, byId);
    toggleFiles(rows.get(wanted));
    wanted = null;
  }
  showActions();
  for (const id of ticked) {
    listFiles(id);
  }
  showPack();
}

/** An experiment's row, and the row under it for its files, its deletion and the board's words. */
function makeRow(line) {
  const id = shown(line, "id");
  const row = { id, line, tr: document.createElement("tr"), details: make("tr", "details", "") };
  row.tick = document.createElement("input");
  row.tick.type = "checkbox";
  row.tick.setAttribute("aria-label", `In the pack: ${id}`);
  row.tick.addEventListener("change", () => tick(row));
  // A link to the results view, which draws the report or offers to make it; while an experiment
  // holds the card it loses its address (showActions), as the board would answer 409 meanwhile.
  row.resultsLink = make("a", "", resultsWords(line));
  row.resultsLink.setAttribute("href", resultsPageAddress(id));
  row.filesButton = button("Files", () => toggleFiles(row));
  row.deleteButton = button("Delete ...", () => openDelete(row));
  row.deleteButton.className = "danger";
  const kind = [shown(line, "kind")];
  if (shown(line, "dry_run") === "yes") {
    kind.push(" ", make("span", "rehearsal", REHEARSAL));
  }
  const state = shown(line, "state");
  const cells = [[row.tick], [whenFromId(id)], [nameOf(line)], kind,
    [Object.prototype.hasOwnProperty.call(STATES, state) ? STATES[state] : state],
    [shown(line, "propeller")], [shown(line, "base")], [row.resultsLink], [row.filesButton, " ", row.deleteButton]];
  for (let index = 0; index < cells.length; index += 1) {
    const cell = document.createElement("td");
    // Shown before the value where a narrow screen stacks the cells.
    cell.dataset.label = COLUMNS[index];
    cell.append(...cells[index]);
    row.tr.append(cell);
  }
  row.files = make("div", "", "");
  row.confirm = make("div", "confirm", "");
  row.message = make("p", "", "");
  row.message.setAttribute("role", "status");
  const cell = document.createElement("td");
  cell.colSpan = COLUMNS.length;
  cell.append(row.files, row.confirm, row.message);
  row.details.append(cell);
  openDetails(row, null);
  rows.set(id, row);
  return [row.tr, row.details];
}

/** The details row: "files", "delete", "message" (the board's words alone), or null: closed. */
function openDetails(row, part) {
  row.details.hidden = part === null;
  row.files.hidden = part !== "files";
  row.confirm.hidden = part !== "delete";
  row.message.textContent = "";
}

/** Each row's controls as the moment allows: no card work while an experiment holds the card, no
 *  deletion of the running one. */
function showActions() {
  for (const row of rows.values()) {
    row.tick.checked = ticked.has(row.id);
    row.tick.disabled = held || row.id === "-";
    row.filesButton.disabled = held && !filesById.has(row.id);
    row.deleteButton.disabled = held || row.id === "-" || shown(row.line, "state") === "running";
    // A link without an address is no link: neither followed nor in the tab order.
    if (held || row.id === "-") {
      row.resultsLink.removeAttribute("href");
    } else {
      row.resultsLink.setAttribute("href", resultsPageAddress(row.id));
    }
    if (held && !row.confirm.hidden) {
      openDetails(row, null);
    }
    if (!row.files.hidden) {
      showFiles(row.id);
    }
  }
}

function tick(row) {
  if (row.tick.checked) {
    ticked = tickWithBase(ticked, row.id, byId);
  } else {
    ticked.delete(row.id);
  }
  showActions();
  for (const id of ticked) {
    listFiles(id);
  }
  showPack();
}

function showPack() {
  element("experiments-pack-panel").hidden = experiments.length === 0;
  const ids = experiments.map((line) => shown(line, "id")).filter((id) => ticked.has(id));
  element("experiments-pack-summary").textContent = packWords(ids.length, packEstimate(ids.map((id) => filesById.get(id))));
  element("experiments-pack-notes").replaceChildren(...packNotes(ids, ticked, byId).map((text) => make("li", "", text)));
  // No link while an experiment holds the card: the board would refuse it (409).
  const address = held ? null : packAddress(ids);
  element("experiments-pack-line").hidden = address === null;
  if (address !== null) {
    element("experiments-pack").href = address;
  }
}

function toggleFiles(row) {
  const open = !row.details.hidden && !row.files.hidden;
  openDetails(row, open ? null : "files");
  if (!open) {
    showFiles(row.id);
    listFiles(row.id);
  }
}

/** An experiment's folder listed once, then each folder in it: its files and their sizes. Given up,
 *  nothing kept, when the view is left or an experiment takes the card meanwhile. */
async function listFiles(id) {
  if (filesById.has(id) || listing.has(id) || held || id === "-") {
    return;
  }
  listing.add(id);
  showFiles(id);
  const listed = { files: [], refusal: null, partial: false };
  const folders = [`experiments/${id}`];
  for (let count = 0; folders.length > 0 && count < MOST_FOLDERS; count += 1) {
    const folder = folders.shift();
    const reply = await connection.askCommand(["file", "list"], [["folder", folder]]);
    if (!visible || held) {
      listing.delete(id);
      return;
    }
    if (!reply.ok) {
      listed.refusal = reply;
      break;
    }
    const entries = entriesOf(reply.items, folder);
    listed.files.push(...entries.files);
    folders.push(...entries.folders);
  }
  listed.partial = folders.length > 0;
  listing.delete(id);
  if (!byId.has(id)) {
    return;
  }
  filesById.set(id, listed);
  showActions();
  showPack();
}

/** An experiment's files, each a link that saves it; names alone while the card is held. */
function showFiles(id) {
  const row = rows.get(id);
  const listed = filesById.get(id);
  if (row === undefined) {
    return;
  }
  if (listed === undefined) {
    row.files.replaceChildren(make("p", "", listing.has(id) ? "Listing the files ..." : "The files are listed once no experiment holds the card."));
    return;
  }
  const estimate = packEstimate([listed]);
  const parts = [make("p", "", `experiments/${id}: ${estimate.files} files, ${sizeFromBytes(estimate.bytes)}.`)];
  if (listed.refusal !== null) {
    parts.push(make("p", "refused", `Not every folder was listed. ${refusalText(listed.refusal)}`));
  } else if (listed.partial) {
    parts.push(make("p", "refused", `Only ${MOST_FOLDERS} of its folders were listed.`));
  }
  const list = make("ul", "files", "");
  for (const file of listed.files) {
    const name = file.path.slice(`experiments/${id}/`.length);
    const item = document.createElement("li");
    if (held) {
      item.append(name);
    } else {
      // `download`: an error the board answers is saved, never shown in this page's place, which
      // would close its connection.
      const link = make("a", "", name);
      link.href = fileAddress(file.path);
      link.setAttribute("download", "");
      item.append(link);
    }
    item.append(` ${sizeFromBytes(file.bytes)}`);
    list.append(item);
  }
  parts.push(list);
  row.files.replaceChildren(...parts);
}

/** Delete, asked inline: what goes and which experiments lose their base, then Yes or No. No
 *  has the focus, so that Enter or a second tap on the same spot never deletes; a stand that an
 *  experiment takes meanwhile closes the question (`showActions`). */
function openDelete(row) {
  openDetails(row, "delete");
  const users = basedOn(row.id, experiments);
  const based = users.length === 0 ? "" : ` It is the base of ${users.join(", ")}, which would then have none on the card.`;
  const yes = button("Yes, delete it", () => deleteExperiment(row));
  yes.className = "danger";
  const no = button("No", () => openDetails(row, null));
  const actions = make("p", "actions", "");
  actions.append(yes, no);
  row.confirm.replaceChildren(make("p", "", `Delete ${nameOf(row.line)}, ${row.id}, from the card: its folder and every file in it? Nothing brings it back.${based}`), actions);
  no.focus();
}

async function deleteExperiment(row) {
  openDetails(row, "message");
  row.message.textContent = "Deleting ...";
  const reply = await connection.askCommand(["file", "delete"], [["path", `experiments/${row.id}`]]);
  if (!reply.ok) {
    row.message.textContent = `${row.id} was not deleted. ${refusalText(reply)}`;
    return;
  }
  ticked.delete(row.id);
  element("experiments-message").textContent = `Deleted ${row.id}, with every file in its folder.`;
  await refresh();
}
