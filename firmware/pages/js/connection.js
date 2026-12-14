// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//
// connection.js: the page's one WebSocket to the stand (doc/protocol.md, "Transport"), shared by
// every view. It greets the board; keeps one command in flight and matches its reply by the
// command's first word, as replies carry no id; sends `stop` at once, past the queue; hands every
// other line to whoever subscribed to its name; reconnects with a growing pause; and watches for a
// link that died without closing. Nothing runs before shell.js calls connect(), so tests.html
// imports the pure parts without opening anything.

import { parseLine, lineRefusal, buildCommand, shown, numberOf } from "./lines.js";

export const PAGE_PROTOCOL = 1;
const PARTS_OF_A_REPLY = ["item", "check", "file_data", "file_end"];
const ASK_AFTER_SILENCE_MS = 3000;    // no line for this long while open: `status` is asked
const CLOSE_AFTER_SILENCE_MS = 6000;  // and for this long: closed and opened again
const WATCH_EVERY_MS = 500;
const ASLEEP_AFTER_MS = 2000;         // longer between two ticks: the page itself was asleep
const OPEN_PATIENCE_MS = 6000;        // an attempt not open by then is made again
const QUICK_REFUSAL_MS = 1000;        // closed this soon, never open: a refused handshake

// --- the pure parts, checked by tests.html ------------------------------------------------------

export function commandWord(line) {
  return line.trim().split(" ")[0];
}

/**
 * How a board's line is taken, given the first word of the command in flight or null:
 * "stop_answer" for `ok stop`, as stop never waits in the queue; "answer" for the `ok` or `error`
 * naming the command in flight; "part" for an `item`, `check`, `file_data` or `file_end` line
 * while one is in flight; "other" for broadcasts, status and `card` lines, and a reply to nothing
 * in flight, as the watchdog's `status` gets.
 */
export function routeLine(line, askedWord) {
  const isReply = line.name === "ok" || line.name === "error";
  const replyWord = line.words.length > 0 ? line.words[0] : "";
  if (isReply && replyWord === "stop") {
    return "stop_answer";
  }
  if (isReply && askedWord !== null && replyWord === askedWord) {
    return "answer";
  }
  return askedWord !== null && PARTS_OF_A_REPLY.includes(line.name) ? "part" : "other";
}

/** A reply the page gives itself, for a command not sent or cut off by a close. */
function pageAnswer(command, code, text) {
  return { command, ok: false, line: null, code, text, items: [] };
}

/**
 * **One command in flight at a time.** `send` puts a line on the wire: the socket's in the page,
 * a list in tests.html. add() gives a Promise of the reply, { command, ok, line, code, text,
 * items }: `const reply = await queue.add("get kv")` waits for it without blocking the page.
 */
export class CommandQueue {
  constructor(send) {
    this.send = send;
    this.waiting = [];  // not sent yet, oldest first
    this.asked = null;  // sent, not answered
  }

  add(line) {
    // `new Promise` hands its function the `resolve` that settles it: kept with the command, and
    // called when the reply comes, or when the connection closes first.
    return new Promise((resolve) => {
      this.waiting.push({ line, word: commandWord(line), items: [], resolve, sentAt: 0 });
      this.sendNext();
    });
  }

  sendNext() {
    if (this.asked !== null || this.waiting.length === 0) {
      return;
    }
    this.asked = this.waiting.shift();
    this.asked.sentAt = performance.now();
    try {
      this.send(this.asked.line);
    } catch (error) {
      const unsent = this.asked;
      this.asked = null;
      unsent.resolve(pageAnswer(unsent.line, "not_connected", "the stand is not connected"));
      this.sendNext();
    }
  }

  /** A board's line, kept or answered when it is the command in flight's; gives routeLine's word. */
  take(line) {
    const route = routeLine(line, this.asked === null ? null : this.asked.word);
    if (route === "part") {
      this.asked.items.push(line);
    }
    if (route === "answer") {
      const asked = this.asked;
      this.asked = null;
      const isError = line.name === "error";
      asked.resolve({
        command: asked.line,
        ok: line.name === "ok",
        line,
        code: isError ? shown(line, "code") : null,
        text: isError ? shown(line, "text") : null,
        items: asked.items,
      });
      this.sendNext();
    }
    return route;
  }

  /** The connection closed: every command answered now, none sent again. The one in flight was
   *  sent and may have acted: `no_answer`. The ones waiting never left: `not_connected`. */
  failAll() {
    const asked = this.asked;
    const waiting = this.waiting;
    this.asked = null;
    this.waiting = [];
    if (asked !== null) {
      asked.resolve(pageAnswer(asked.line, "no_answer", "the connection closed before the answer came, and the command may have acted"));
    }
    for (const command of waiting) {
      command.resolve(pageAnswer(command.line, "not_connected", "the connection to the stand closed"));
    }
  }
}

/** The pause before the next attempt, after so many failures in a row: 0.5, 1, 2, 4, then 5 s. */
export function reconnectPause(failuresInARow) {
  return Math.min(500 * 2 ** failuresInARow, 5000);
}

export function watchdogVerdict(silentMs) {
  if (silentMs >= CLOSE_AFTER_SILENCE_MS) {
    return "close";
  }
  return silentMs >= ASK_AFTER_SILENCE_MS ? "ask" : "quiet";
}

/** getTimezoneOffset() counts minutes west of UTC, the board east: `0 - x` turns the sign
 *  without the negative zero that `-x` gives for 0. */
export function timeCommand(unixMs, timezoneOffsetMinutes) {
  return `time unix_ms=${Math.round(unixMs)} utc_offset_min=${0 - timezoneOffsetMinutes}`;
}

/** The board's microseconds began again: it restarted. */
export function boardRestarted(lastTimeUs, newTimeUs) {
  return lastTimeUs !== null && newTimeUs !== null && newTimeUs < lastTimeUs;
}

// --- the live connection --------------------------------------------------------------------------

let socket = null;            // open or opening; null between attempts
let attemptStartedAt = 0;
let started = false;
let ready = false;            // greeted on this connection
let failuresInARow = 0;
let quickRefusals = 0;
let reconnectTimer = null;
let lastLineAt = 0;
let lastWatchAt = 0;
let askedStatus = false;
let lastBoardTimeUs = null;
let lastStatusLine = null;
let restartAsked = false;     // `ok restart` came: the close that follows is expected
const listeners = new Map();  // a name -> the functions subscribed to it
const queue = new CommandQueue((line) => {
  if (!isOpen()) {
    throw new Error("not connected");
  }
  socket.send(line);
});

/** Start, once (shell.js). */
export function connect() {
  if (started) {
    return;
  }
  started = true;
  // Back online, or the tab shown again: try at once rather than wait out the pause.
  window.addEventListener("online", reconnectNow);
  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "visible") {
      reconnectNow();
    }
  });
  lastWatchAt = performance.now();
  setInterval(watch, WATCH_EVERY_MS);
  openSocket();
}

export function isOpen() {
  return socket !== null && socket.readyState === WebSocket.OPEN;
}

/** Greeted: the views read their state from then on. */
export function isReady() {
  return ready;
}

export function lastStatus() {
  return lastStatusLine;
}

export function connectionDetails() {
  return { open: isOpen(), restarting: restartAsked, quickRefusals };
}

/** The command in flight, { line, sentAt, behind }, or null. */
export function inFlight() {
  return queue.asked === null ? null : { line: queue.asked.line, sentAt: queue.asked.sentAt, behind: queue.waiting.length };
}

/**
 * **Ask the stand a command**; the Promise always settles, with the reply. A line the board would
 * not take is refused unsent (`not_sent`), and a closed socket answers `not_connected`; a command
 * sent and cut off by a close, `no_answer`. `stop` goes at once, as does `heartbeat`, which the
 * board never answers.
 */
export function ask(line) {
  const command = String(line).trim();
  const refusal = lineRefusal(command);
  const word = commandWord(command);
  if (refusal !== null) {
    return Promise.resolve(pageAnswer(command, "not_sent", refusal));
  }
  if (word === "stop") {
    const sent = stop();
    return Promise.resolve(sent ? { command, ok: true, line: null, code: null, text: "sent at once", items: [] } : pageAnswer(command, "not_connected", "the stand is not connected"));
  }
  if (!isOpen()) {
    return Promise.resolve(pageAnswer(command, "not_connected", "the stand is not connected"));
  }
  if (word === "heartbeat") {
    socket.send(command);
    return Promise.resolve({ command, ok: true, line: null, code: null, text: "sent; it has no answer", items: [] });
  }
  return queue.add(command);
}

/** ask() for words and [key, value] fields: askCommand(["set"], [["kp", "0.05"]]). */
export function askCommand(words, fields = []) {
  const built = buildCommand(words, fields);
  // Refused, the words only are shown: a field's value may be a passphrase.
  return built.line === null ? Promise.resolve(pageAnswer(words.join(" "), "not_sent", built.refusal)) : ask(built.line);
}

/**
 * **Give the connection up and open a new one**: the way out of a command the stand never
 * answers, which holds every other behind it. Replies are addressed to a session, so a late answer
 * to the old one never reaches the new. The shell offers it only outside a run, where a closed
 * connection with no other client is a heartbeat stop.
 */
export function reconnect() {
  if (socket !== null) {
    abandon();
  }
}

/** **STOP**, at once, ahead of any command waiting; false when the stand cannot be reached. */
export function stop() {
  if (!isOpen()) {
    return false;
  }
  try {
    socket.send("stop");
    return true;
  } catch (error) {
    return false;
  }
}

/**
 * **Subscribe** to the lines that answer no command, by name ("status", "stop", "warning",
 * "event", "card" ...) or all as "broadcast"; or to the connection's own events: "opened",
 * "closed", "ready", "answer" (each reply matched to a command) and "stop_answer". Gives the
 * function that cancels the subscription.
 */
export function on(name, listener) {
  if (!listeners.has(name)) {
    listeners.set(name, new Set());
  }
  listeners.get(name).add(listener);
  return () => listeners.get(name).delete(listener);
}

function tell(name, value) {
  // A copy, as a listener may cancel itself; each in its own try, so that one view's mistake
  // stops no other listener, the STOP bar's among them.
  for (const listener of [...(listeners.get(name) || [])]) {
    try {
      listener(value);
    } catch (error) {
      console.error(`a listener of "${name}" failed:`, error);
    }
  }
}

function openSocket() {
  reconnectTimer = null;
  attemptStartedAt = performance.now();
  // The page's own host: the stand, or tools/pages.py relaying to it.
  const scheme = location.protocol === "https:" ? "wss://" : "ws://";
  let opened = null;
  try {
    opened = new WebSocket(`${scheme}${location.host}/ws`);
  } catch (error) {
    failuresInARow += 1;
    scheduleReconnect();
    return;
  }
  socket = opened;
  let wasOpen = false;
  // Each handler checks that its socket is still the one: a socket the watchdog gave up may still
  // close or deliver a line, and must not touch its successor's state.
  opened.addEventListener("open", () => {
    if (opened === socket) {
      wasOpen = true;
      failuresInARow = 0;
      quickRefusals = 0;
      lastLineAt = performance.now();
      askedStatus = false;
      tell("opened");
      greet(opened);
    }
  });
  opened.addEventListener("message", (message) => {
    if (opened === socket) {
      hear(message.data);
    }
  });
  opened.addEventListener("close", () => {
    if (opened === socket) {
      lose(wasOpen, !wasOpen && performance.now() - attemptStartedAt < QUICK_REFUSAL_MS);
    }
  });
}

/** Gone: every command answered, the views told, the next attempt set. */
function lose(wasOpen, quick) {
  socket = null;
  ready = false;
  queue.failAll();
  if (!wasOpen) {
    failuresInARow += 1;
    quickRefusals += quick ? 1 : 0;
  }
  tell("closed");
  scheduleReconnect();
}

/** Give the socket up now, open or opening; its later events are ignored. */
function abandon() {
  const old = socket;
  // Read before close(), which turns an open socket and an opening one alike to CLOSING.
  const wasOpen = old.readyState === WebSocket.OPEN;
  socket = null;
  try {
    old.close();
  } catch (error) {
    // Closing already.
  }
  lose(wasOpen, false);
}

function scheduleReconnect() {
  if (reconnectTimer === null) {
    reconnectTimer = setTimeout(openSocket, reconnectPause(failuresInARow));
  }
}

function reconnectNow() {
  if (started && socket === null) {
    clearTimeout(reconnectTimer);
    openSocket();
  }
}

/** **The greeting**: `hello`, `time`, `show status=on`, each answered before the next, then
 *  "ready", with the ones the board refused for the shell to say. When `opened` is no longer the
 *  socket, a newer greeting has taken over. */
async function greet(opened) {
  const hello = await askInGreeting(opened, () => "hello");
  if (hello === null) {
    return;
  }
  const helloTimeUs = hello.ok ? numberOf(hello.line, "time_us") : null;
  const restarted = boardRestarted(lastBoardTimeUs, helloTimeUs);
  lastBoardTimeUs = helloTimeUs === null ? lastBoardTimeUs : helloTimeUs;
  // Made at each attempt, so that a second one sends the time of its own sending.
  const time = await askInGreeting(opened, () => timeCommand(Date.now(), new Date().getTimezoneOffset()));
  if (time === null) {
    return;
  }
  const show = await askInGreeting(opened, () => "show status=on");
  if (show === null) {
    return;
  }
  ready = true;
  restartAsked = false;
  const refused = [];
  for (const [word, reply] of [["hello", hello], ["time", time], ["show", show]]) {
    if (!reply.ok) {
      refused.push({ word, code: reply.code, text: reply.text });
    }
  }
  // A refused `hello` (`busy`) names no protocol: no disagreement is claimed then.
  const protocol = shown(hello.line, "protocol");
  tell("ready", { protocol, restarted, protocolAgrees: protocol === "-" || protocol === String(PAGE_PROTOCOL), refused });
}

/** One of the greeting's commands, asked again up to twice, a second apart, while the board
 *  answers `busy` (its queue of lines full for a moment); null once `opened` is not the socket. */
async function askInGreeting(opened, makeLine) {
  let reply = await queue.add(makeLine());
  let attempts = 1;
  while (opened === socket && reply.code === "busy" && attempts < 3) {
    // A Promise that setTimeout settles: `await` on it pauses this function alone, not the page.
    await new Promise((resolve) => setTimeout(resolve, 1000));
    if (opened !== socket) {
      return null;
    }
    reply = await queue.add(makeLine());
    attempts += 1;
  }
  return opened === socket ? reply : null;
}

/** A text frame: one line; split all the same, should one ever carry more. */
function hear(data) {
  lastLineAt = performance.now();
  askedStatus = false;
  for (const text of String(data).split("\n")) {
    if (text.trim() !== "") {
      take(parseLine(text));
    }
  }
}

function take(line) {
  const timeUs = numberOf(line, "time_us");
  if (line.name === "status") {
    lastStatusLine = line;
    lastBoardTimeUs = timeUs === null ? lastBoardTimeUs : timeUs;
  }
  const route = queue.take(line);
  if (route === "stop_answer") {
    tell("stop_answer", line);
  } else if (route === "answer") {
    if (line.name === "ok" && line.words[0] === "restart") {
      restartAsked = true;
    }
    tell("answer", line);
  } else if (route === "other") {
    tell(line.name, line);
    tell("broadcast", line);
  }
}

/**
 * **The watchdog**: a link can die without a close, which a browser may take minutes to notice. No
 * line for 3 s: `status` past the queue, so that a slow card job waiting there cannot hold it back,
 * and `ok status` comes whatever `status_period_ms` is. No line for 6 s: the socket is given up and
 * opened again; the board has counted the page lost by then (`heartbeat_wifi_ms` is at most 3 s).
 */
function watch() {
  const now = performance.now();
  const asleep = now - lastWatchAt > ASLEEP_AFTER_MS;
  lastWatchAt = now;
  if (socket !== null && socket.readyState === WebSocket.CONNECTING && now - attemptStartedAt > OPEN_PATIENCE_MS) {
    abandon();
  }
  if (!isOpen()) {
    return;
  }
  if (asleep) {
    // The page's own timers did not run (a frozen tab, a phone's screen off) and lines that came
    // meanwhile may be unread: measured afresh, not judged, since closing a healthy socket in a
    // run would stop it.
    lastLineAt = now;
    askedStatus = false;
  }
  const verdict = watchdogVerdict(now - lastLineAt);
  if (verdict === "close") {
    abandon();
  } else if (verdict === "ask" && !askedStatus) {
    askedStatus = true;
    socket.send("status");
  }
}
