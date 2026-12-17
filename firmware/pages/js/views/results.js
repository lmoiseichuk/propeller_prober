// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//
// views/results.js: Results, `/results/<id>` (doc/protocol.md, "The pages", "The report"): the
// experiment's results.json, the run's summary and every dwell, read from the card with `GET
// /files/experiments/<id>/results.json` and drawn by report.js; with none yet, or one of another
// format, Make the report, `report id=<id>`; with one, the file itself to save, and the base its
// config.json names as a link to that experiment's own results, nothing read from it: comparing
// the two is the host analyzer's. The file comes over HTTP, not over the WebSocket, so the report
// shows with the connection closed; Make the report waits for it. While an experiment, a recording
// or a report holds the card, the board answers 409, and while another download runs or it is
// short of memory, 503: the view reads again every 2 s for 30 s at most, at once when the board
// says this report is written, and when the run that held the card ends. A read with no answer in
// 15 s is given up, and asked again the same way. Leaving the view stops every timer, listener and
// read. Markup: index.html's `view-results`.

import * as connection from "../connection.js";
import { shown, refusalText } from "../lines.js";
import { readResults, drawReport } from "../report.js";

/** A held card or a busy board asked again this often, and for this long at most: past it, the
 *  view waits for the operator's Read again, or for the board's word that the report is written. */
export const RETRY_MS = 2000;
export const RETRY_FOR_MS = 30000;
/** A read with no answer for this long is given up, and asked again as one that failed: a board
 *  that restarted mid-answer, or a phone gone out of range, can leave a browser waiting minutes. */
export const READ_TIMEOUT_MS = 15000;
/** An experiment's id, `<YYYY-MM-DD>_<HHMM>_<name>`, the name of letters, digits, `-` and `_`:
 *  the shape the board's own test allows, so that no id the page fetches can hold a `/` or a `.`
 *  and name a file outside `experiments/<id>/`. The board checks the rest. */
const EXPERIMENT_ID = /^[0-9]{4}-[0-9]{2}-[0-9]{2}_[0-9]{4}_[A-Za-z0-9_-]+$/;

// --- the pure parts, checked by tests.html -------------------------------------------------------

/** **The experiment an address names**: the part after `/results/`, its %-escapes decoded, one
 *  that is broken kept as typed; null for none, or for another address. */
export function resultsId(pathname) {
  const prefix = "/results/";
  const path = String(pathname);
  if (!path.startsWith(prefix) || path.length === prefix.length) {
    return null;
  }
  const typed = path.slice(prefix.length);
  try {
    return decodeURIComponent(typed);
  } catch (error) {
    // A broken %-escape, as "%E0": the id as typed, which the id's test below then refuses.
    return typed;
  }
}

/** Whether a text has the shape of an experiment's id. */
export function isExperimentId(text) {
  return typeof text === "string" && EXPERIMENT_ID.test(text);
}

/** Where the report is read: the card's file, shown in the page, never `?download=1`. */
export function resultsFileAddress(id) {
  return `/files/experiments/${encodeURIComponent(id)}/results.json`;
}

/** **The base the drawn report's config.json names**, results.json's `experiment.base`, a text
 *  copied and never read: its id when it has an experiment's shape and is not the experiment
 *  itself, so that its link opens another results page and no other address; else null. */
export function baseOf(results, id) {
  const experiment = results !== null && typeof results === "object" ? results.experiment : null;
  const base = experiment !== null && typeof experiment === "object" ? experiment.base : null;
  if (!isExperimentId(base) || base === id) {
    return null;
  }
  return base;
}

/**
 * **An answer to the report's GET, in the view's terms**: { state, results, words }.
 * `status` is the HTTP status, or null when the fetch itself failed, `text` the body or the
 * failure. The states: "drawn" (200, read), "unreadable" (200, but not results.json of this
 * format), "missing" (404), "held" (409), "busy" (503), "unreachable" (no answer) and "refused"
 * (any other). "held", "busy" and "unreachable" are asked again.
 */
export function answerOf(status, text, id) {
  const said = String(text).trim();
  if (status === 200) {
    try {
      return { state: "drawn", results: readResults(text), words: "" };
    } catch (error) {
      return { state: "unreadable", results: null, words: error.message };
    }
  }
  if (status === 404) {
    return { state: "missing", results: null, words: `No report yet for ${id}: the board writes one at each experiment's end, and Make the report writes it now. (The board said: ${said})` };
  }
  if (status === 409) {
    return { state: "held", results: null, words: `The card is held: an experiment runs, or a recording or a report is being written (the board said: ${said}).` };
  }
  if (status === 503) {
    return { state: "busy", results: null, words: `The board is busy: another download from the card runs, or it is short of memory (it said: ${said}).` };
  }
  if (status === null) {
    return { state: "unreachable", results: null, words: `The board did not answer (${said}).` };
  }
  return { state: "refused", results: null, words: `The board answered ${status}: ${said}` };
}

/** Whether a state is asked again by itself. */
export function waits(state) {
  return state === "held" || state === "busy" || state === "unreachable";
}

// --- the view ---------------------------------------------------------------------------------------

const element = (id) => document.getElementById(id);
let id = null;              // the experiment the address names, or null
let visible = false;
let wired = false;
let cancels = [];
let generation = 0;         // each leaving: an answer to a read begun before it is dropped
let reading = false;
let readAgain = false;
let readAbort = null;       // the AbortController of the GET out, or null
let retryTimer = null;
let waitingSince = null;    // performance.now() at the first answer that asked to wait, or null
let state = "reading";
let drawnId = null;         // the experiment whose report results-report holds
let drawnBase = null;       // the base that report's config.json names, an experiment's id, or null
let making = false;         // a `report` command in flight
let eventWhileMaking = false;  // the board said this report is written while that command was out
let readAfterJoin = false;  // a `report` cut off by a close, which may have written the file
let wasHeld = false;        // whether the last status line said an experiment holds the card

export function enter() {
  visible = true;
  if (!wired) {
    element("results-make").addEventListener("click", makeReport);
    element("results-read").addEventListener("click", readNow);
    wired = true;
  }
  id = resultsId(location.pathname);
  cancels = [
    connection.on("event", takeEvent),
    connection.on("ready", takeReady),
    connection.on("opened", showControls),
    connection.on("closed", showControls),
    connection.on("status", takeStatus),
  ];
  element("results-title").textContent = id === null ? "Results" : `Results: ${id}`;
  element("results-message").textContent = "";
  readAfterJoin = false;
  wasHeld = held();
  if (drawnId !== id) {
    // Another experiment's report never stays on show under this one's title, nor its base.
    clearReport();
  }
  if (!isExperimentId(id)) {
    state = "none";
    const words = id === null
      ? "This address names no experiment: open one's results from Experiments, or from Run once it ends."
      : `${id} is not an experiment's id, which is its date, its time and its name, as 2026-12-06_1510_p08a: open one's results from Experiments.`;
    note(words);
    showControls();
    return;
  }
  const files = `experiments/${encodeURIComponent(id)}/results.json`;
  element("results-json").setAttribute("href", `/files/${files}?download=1`);
  element("results-files").setAttribute("href", `/experiments?id=${encodeURIComponent(id)}`);
  state = "reading";
  note(`Reading experiments/${id}/results.json ...`);
  showControls();
  read();
}

export function leave() {
  visible = false;
  generation += 1;
  for (const cancel of cancels) {
    cancel();
  }
  cancels = [];
  stopWaiting();
  // The GET out is ended, its answer dropped: one that never settles would hold every later read
  // behind it, the next visit's included.
  if (readAbort !== null) {
    readAbort.abort();
  }
}

/** A text changed only when it differs: the controls are shown again at each status line, twice
 *  a second, and a screen reader may read a replaced text again. */
function put(target, text) {
  if (target.textContent !== text) {
    target.textContent = text;
  }
}

function note(text) {
  const out = element("results-note");
  put(out, text);
  out.hidden = text === "";
}

function stopWaiting() {
  clearTimeout(retryTimer);
  retryTimer = null;
  waitingSince = null;
}

/** No report on show, and so no base of one. */
function clearReport() {
  element("results-report").replaceChildren();
  drawnId = null;
  drawnBase = null;
}

/** The link to the drawn report's base: its id as the link's words, its results page the place. */
function showBase() {
  if (drawnBase === null) {
    return;
  }
  const link = element("results-base-link");
  put(link, drawnBase);
  link.setAttribute("href", `/results/${encodeURIComponent(drawnBase)}`);
}

/** Read again now, by hand: a new 30 s if it must wait again. */
function readNow() {
  stopWaiting();
  read();
}

/** **The report read**, one read at a time: one asked while another runs is read once more after
 *  it, so that the newest answer is the one shown. */
async function read() {
  if (reading) {
    readAgain = true;
    return;
  }
  reading = true;
  readAgain = true;
  // `finally` runs however the block ends: a read left marked as running would keep every later
  // one from being asked.
  try {
    while (readAgain && visible && isExperimentId(id)) {
      readAgain = false;
      clearTimeout(retryTimer);
      retryTimer = null;
      const mine = generation;
      const asked = id;
      const answer = await fetchReport(asked);
      if (mine === generation && visible && asked === id) {
        take(answer);
      }
    }
  } finally {
    reading = false;
  }
}

/** The GET, its status and body; a fetch that fails, no answer at all, as status null. */
async function fetchReport(asked) {
  // An AbortController ends a fetch from outside: its `signal` goes with the request, and its
  // abort() makes the fetch, or the reading of the body, fail at once. Aborted after
  // READ_TIMEOUT_MS, so that a GET with no answer is asked again as one that failed, and by
  // leave(), so that the next visit reads at once.
  const abort = new AbortController();
  readAbort = abort;
  let timedOut = false;
  const timer = setTimeout(() => {
    timedOut = true;
    abort.abort();
  }, READ_TIMEOUT_MS);
  try {
    // `fetch` needs no WebSocket: the report shows with the connection to the stand closed.
    const response = await fetch(resultsFileAddress(asked), { cache: "no-store", signal: abort.signal });
    const text = await response.text();
    return { status: response.status, text };
  } catch (error) {
    // Said inside "The board did not answer (...)" by answerOf.
    const words = timedOut ? `none came in ${READ_TIMEOUT_MS / 1000} s` : String(error.message || error);
    return { status: null, text: words };
  } finally {
    // `finally` runs however the block ends, a `return` above included, before the caller resumes.
    clearTimeout(timer);
    if (readAbort === abort) {
      readAbort = null;
    }
  }
}

function take(answer) {
  const outcome = answerOf(answer.status, answer.text, id);
  state = outcome.state;
  if (outcome.state === "drawn") {
    stopWaiting();
    clearReport();
    try {
      drawReport(element("results-report"), outcome.results);
      drawnId = id;
      drawnBase = baseOf(outcome.results, id);
      showBase();
      note("");
    } catch (error) {
      // A document this page cannot draw is said, never left as "Reading ..." for ever.
      clearReport();
      state = "unreadable";
      note(`This report could not be drawn: ${error.message}`);
    }
    showControls();
    return;
  }
  if (!waits(outcome.state)) {
    stopWaiting();
    // No report, or none this page can read, on the card now, as after the experiment was
    // deleted or the card ejected: a drawing kept from an earlier visit would stand under words
    // that say there is none. A wait keeps it, as the file is then only held.
    clearReport();
    note(outcome.words);
    showControls();
    return;
  }
  // **The wait**: asked again every 2 s while it lasts, for 30 s from its first answer at most,
  // then left to Read again, or to the board's word that the report is written.
  const now = performance.now();
  if (waitingSince === null) {
    waitingSince = now;
  }
  if (now - waitingSince + RETRY_MS > RETRY_FOR_MS) {
    state = "gave_up";
    clearTimeout(retryTimer);
    retryTimer = null;
    waitingSince = null;
    note(`${outcome.words} Still so after 30 s: Read again later; this page reads again by itself when the board says this report is written.`);
    showControls();
    return;
  }
  note(`${outcome.words} Reading again every 2 s, for 30 s at most, and as soon as the board says this report is written.`);
  showControls();
  clearTimeout(retryTimer);
  retryTimer = setTimeout(() => {
    retryTimer = null;
    read();
  }, RETRY_MS);
}

/** The board's word that this experiment's results.json is written, at a run's end or on any
 *  client's `report`: read again at once, the wait's 30 s left as they were. While this page's
 *  own `report` is out, its answer does the reading, once. */
function takeEvent(line) {
  if (shown(line, "kind") !== "report" || id === null) {
    return;
  }
  if (!shown(line, "text").startsWith(`${id}: results.json written`)) {
    return;
  }
  if (making) {
    eventWhileMaking = true;
    return;
  }
  clearTimeout(retryTimer);
  retryTimer = null;
  read();
}

/** Joined again: the report read once more when a `report` of this page's was cut off by the
 *  close, as it may have written the file. */
function takeReady() {
  if (readAfterJoin) {
    readAfterJoin = false;
    readNow();
  }
}

/** **A status line**, twice a second: the controls as it allows. At a run's end, the first line
 *  that no longer says an experiment runs or waits, the report is read again while its read waits
 *  on the held card or gave up on it: the board refused it while the run held the card, and no
 *  event comes for another experiment's report than the run's. */
function takeStatus() {
  const nowHeld = held();
  if (wasHeld && !nowHeld && (state === "held" || state === "gave_up")) {
    readNow();
  }
  wasHeld = nowHeld;
  showControls();
}

/** Whether an experiment runs or waits after a stop: the board refuses `report` until it ends. */
function held() {
  const running = shown(connection.lastStatus(), "experiment_state");
  return running === "running" || running === "waiting";
}

/** **The controls as the state allows**: Make the report with none yet, or one this page cannot
 *  read, only with the connection open, free of an experiment and with no other report of this
 *  page's in flight; Read again once a wait is given up or an answer refused; with a report drawn,
 *  the file's links, while no experiment holds the card, and its base's results. The panel itself
 *  only with something in it. */
function showControls() {
  const shownHere = isExperimentId(id) && state !== "reading";
  const makeButton = element("results-make");
  makeButton.hidden = state !== "missing" && state !== "unreadable";
  put(makeButton, state === "unreadable" ? "Make it again" : "Make the report");
  const readButton = element("results-read");
  readButton.hidden = state !== "gave_up" && state !== "refused" && state !== "unreadable";
  const drawn = state === "drawn";
  const open = connection.isOpen();
  const busy = held();
  // No link to the file while an experiment holds the card: the board would answer 409, and the
  // browser would save its words as the file. The base's results page waits for the card itself.
  element("results-links").hidden = !drawn || busy;
  const baseShown = drawn && drawnBase !== null;
  element("results-base").hidden = !baseShown;
  makeButton.disabled = !open || busy || making;
  const why = element("results-held");
  let words = "";
  if (!makeButton.hidden) {
    if (busy) {
      // Any experiment's run, this one's or another's: the board refuses `report` until it ends,
      // and then writes the run's own report alone, never this page's.
      words = "An experiment runs or waits after a stop: Make the report waits for its end.";
    } else if (!open) {
      words = "The stand's connection is closed: Make the report waits for it.";
    }
  }
  put(why, words);
  why.hidden = words === "";
  // In a wait every control is hidden: an empty panel's border and margins would stand under the
  // note, so the panel goes too, unless a message of a command's is in it.
  const message = element("results-message").textContent !== "";
  const anything = !makeButton.hidden || !readButton.hidden || (drawn && !busy) || baseShown || words !== "" || message;
  element("results-controls").hidden = !shownHere || !anything;
}

/** **Make the report**, or make it again over one of another format: `report id=<id>`, then the
 *  report read again, once. */
async function makeReport() {
  if (making || !isExperimentId(id)) {
    return;
  }
  const asked = id;
  making = true;
  eventWhileMaking = false;
  showControls();
  const out = element("results-message");
  out.textContent = "Making the report ...";
  const reply = await connection.askCommand(["report"], [["id", asked]]);
  making = false;
  if (!visible || asked !== id) {
    return;
  }
  showControls();
  if (reply.ok) {
    out.textContent = `Made in ${shown(reply.line, "duration_ms")} ms.`;
    // The board answers the client that asked, then says `event kind=report` to every client, a
    // frame later, and that event reads the report (takeEvent): a read on the answer as well
    // would fetch and draw the file twice. Read now only when the event came first; else a
    // timer reads in RETRY_MS, should the event never come, and the event clears it.
    if (eventWhileMaking) {
      readNow();
    } else {
      stopWaiting();
      retryTimer = setTimeout(() => {
        retryTimer = null;
        read();
      }, RETRY_MS);
    }
    return;
  }
  if (reply.code === "no_answer") {
    // Cut off by a close after it was sent: the board may have written the file, so the report is
    // read once the page has joined again (takeReady).
    readAfterJoin = true;
    out.textContent = "No answer: the connection closed first, and the report may have been made: it is read again once the page has joined again.";
    return;
  }
  out.textContent = reply.code === "unknown_command"
    ? "This firmware does not make reports: the host's analyzer does, from the experiment's files."
    : `Not made. ${refusalText(reply)}`;
  // Refused, as `busy` while another client's report of it was written: that one is read.
  if (eventWhileMaking) {
    readNow();
  }
}
