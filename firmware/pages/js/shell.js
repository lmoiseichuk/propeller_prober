// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//
// shell.js: what every view shares (doc/protocol.md, "The pages"): the STOP bar and Escape, the
// bands, the notices, the card in the header, the navigation, and the views, switched in place
// with history.pushState so that the WebSocket stays open whatever the address: closing it in a
// run, with no other client, is a heartbeat stop. STOP is wired first, before anything that could
// fail; each view comes through import() on its own, so a broken one cannot take STOP with it;
// and index.html runs a plain STOP of its own if this module never starts.

import * as connection from "./connection.js";
import { shown, numberOf, sizeFromMegabytes, withPassphraseHidden } from "./lines.js";
import { startPictures } from "./pictures.js";

const element = (id) => document.getElementById(id);

// --- STOP ---------------------------------------------------------------------------------------

const stopButton = element("stop-button");
const stopResult = element("stop-result");
let lastPressAt = -Infinity;
let pressWaiting = false;
let answerTimer = null;
let resultTimer = null;

function pressStop() {
  // One press comes as pointerdown and then click: one stop.
  if (performance.now() - lastPressAt < 500) {
    return;
  }
  lastPressAt = performance.now();
  if (!connection.stop()) {
    showStopResult("STOP was not sent: the stand cannot be reached. Unplug the charger.", true);
    return;
  }
  pressWaiting = true;
  showStopResult("STOP sent: waiting for the stand's answer ...", false);
  clearTimeout(answerTimer);
  answerTimer = setTimeout(() => {
    if (pressWaiting) {
      pressWaiting = false;
      showStopResult("No answer: unplug the charger.", true);
    }
  }, 1000);
}

function showStopResult(text, urgent) {
  stopResult.textContent = text;
  stopResult.classList.toggle("urgent", urgent);
  stopResult.hidden = false;
  clearTimeout(resultTimer);
  resultTimer = setTimeout(() => {
    stopResult.hidden = true;
  }, 30000);
}

/** A `stop` line in words; a later firmware's `text`, the run page's banner, after them. */
function stopWords(line) {
  const reason = shown(line, "reason");
  const value = shown(line, "value");
  const banner = shown(line, "text") === "-" ? "" : ` ${shown(line, "text")}`;
  return (reason === "client" ? `Stopped by ${value}.` : `Stopped by the stand: ${reason}, ${value}.`) + banner;
}

function showReachable() {
  const open = connection.isOpen();
  stopButton.textContent = open ? "STOP" : "STOP cannot reach the stand: unplug the charger";
  stopButton.classList.toggle("unreachable", !open);
}

// A finger or a mouse: on the press, not the release. Enter, Space and a screen reader's
// activation come as a click.
stopButton.addEventListener("pointerdown", pressStop);
stopButton.addEventListener("click", pressStop);
// Escape from anywhere: `capture: true` hears the key on its way down to the focused element,
// before a field or any other handler could stop it.
window.addEventListener("keydown", (key) => {
  if (key.key === "Escape" || key.key === "Esc") {
    pressStop();
  }
}, { capture: true });
connection.on("opened", showReachable);
connection.on("closed", showReachable);
connection.on("stop", (line) => {
  pressWaiting = false;
  showStopResult(stopWords(line), shown(line, "reason") !== "client");
  addNotice("stop", stopWords(line));
});
connection.on("stop_answer", (line) => {
  const waited = pressWaiting;
  pressWaiting = false;
  if (line.name !== "ok") {
    showStopResult(`The stand refused STOP (${shown(line, "text")}): unplug the charger.`, true);
  } else if (waited) {
    // The `stop` line normally comes first and is on show; without it, the answer says enough.
    showStopResult("Stopped: the stand answered.", false);
  }
});

// STOP works from here: index.html's plain STOP must not start, or gives way if it did.
window.standShellStarted = true;
if (window.standFallback !== undefined) {
  window.standFallback.disarm();
}
connection.connect();

// --- the bands, the notices, the card -------------------------------------------------------------

let warningTimer = null;
let cardLineState = null;  // the last `card` line's state: ok, none or error
const STALLED_AFTER_MS = 10000;

/** What the page loses when the board refuses one of its greeting's commands. */
const GREETING_REFUSED = {
  hello: "this page cannot tell whether the board speaks its protocol",
  time: "the stand's clock was not set from this device",
  show: "status lines do not come, and this page's numbers change only every 3 s, when its watchdog asks; reload to try again",
};

/** A notice, newest first, the last 50 kept; `kind`: warning, event, stop or page. The board's
 *  words go in as text, never as HTML. */
function addNotice(kind, text) {
  const now = new Date();
  const time = document.createElement("time");
  time.textContent = [now.getHours(), now.getMinutes(), now.getSeconds()].map((part) => String(part).padStart(2, "0")).join(":");
  const item = document.createElement("li");
  item.className = `notice-${kind}`;
  item.append(time, ` ${kind}: ${text}`);
  const list = element("notices-list");
  list.prepend(item);
  while (list.children.length > 50) {
    list.lastElementChild.remove();
  }
  element("notices-count").textContent = String(list.children.length);
}

/** The header's card: ok, none, error or unmounted, and the free space when known. */
function showCard(state, freeMb) {
  const card = element("card-state");
  card.dataset.state = state;
  card.textContent = `Card: ${state}`;
  if (state === "ok" && freeMb !== null) {
    card.textContent = `Card: ${sizeFromMegabytes(freeMb)} free`;
  } else if (state === "none") {
    card.textContent = "No card";
  } else if (state === "error") {
    card.textContent = "Card error";
  } else if (state === "unmounted") {
    card.textContent = "Card not mounted";
  }
}

/** Any view's `card status`, for the header. Its `mounted=no` is the same for no card, an ejected
 *  one and a failed one: the last `card` line's state, when one came, says which. */
function showCardStatus(line) {
  if (shown(line, "mounted") === "yes") {
    showCard("ok", numberOf(line, "free_mb"));
  } else if (cardLineState === "none" || cardLineState === "error") {
    showCard(cardLineState, null);
  } else {
    showCard("unmounted", null);
  }
}

/** A command the stand has not answered in 10 s holds every other behind it: said, with a way
 *  out, but not in a run, where a closed connection with no other client is a heartbeat stop. */
function showStalled() {
  const flight = connection.inFlight();
  const waitedMs = flight === null ? 0 : performance.now() - flight.sentAt;
  element("band-stalled").hidden = waitedMs < STALLED_AFTER_MS;
  if (waitedMs < STALLED_AFTER_MS) {
    return;
  }
  const running = shown(connection.lastStatus(), "experiment_state") === "running";
  const behind = flight.behind > 0 ? `, and ${flight.behind} more wait behind it` : "";
  const way = running
    ? "Not while an experiment runs: closing the connection could stop it."
    : "Reconnect gives up the commands waiting, and each view reads again.";
  element("band-stalled-text").textContent = `The stand has not answered "${withPassphraseHidden(flight.line)}" for ${Math.round(waitedMs / 1000)} s${behind}. ${way}`;
  element("band-stalled-reconnect").disabled = running;
}

function showConnectionBand() {
  const band = element("band-connection");
  const details = connection.connectionDetails();
  band.hidden = details.open;
  band.textContent = "Reconnecting to the stand ...";
  if (details.restarting) {
    band.textContent = "The stand is restarting; if this does not clear within a minute, join its network again.";
  } else if (details.quickRefusals >= 3) {
    band.textContent = "Reconnecting ... The stand takes four browsers at once: if four pages are open, close one.";
  }
}

function startBandsAndNotices() {
  connection.on("opened", showConnectionBand);
  connection.on("closed", showConnectionBand);
  // The amber band, from each status line's flags (protocol.md, "The supply"): the voltage held
  // at rest above 9.9 V, its setting named when it is near one.
  connection.on("status", (line) => {
    const band = element("band-supply");
    band.hidden = !shown(line, "flags").split(",").includes("above_9v");
    const setting = shown(line, "supply_setting_v");
    const where = setting === "-" ? "above 9.9 V at rest, near no setting" : `at the ${setting} V setting`;
    band.textContent = `Above 9 V: the supply is ${where}, and full throttle nears breaking a printed propeller.`;
  });
  connection.on("warning", (line) => {
    const words = `${shown(line, "code")}: ${shown(line, "text")}`;
    addNotice("warning", words);
    element("latest-warning").textContent = `Warning, ${words}`;
    element("latest-warning").hidden = false;
    clearTimeout(warningTimer);
    warningTimer = setTimeout(() => {
      element("latest-warning").hidden = true;
    }, 10000);
    if (shown(line, "code") === "esc_runaway") {
      element("band-runaway").hidden = false;
    }
  });
  connection.on("event", (line) => addNotice("event", `${shown(line, "kind")}: ${shown(line, "text")}`));
  connection.on("card", (line) => {
    cardLineState = shown(line, "state");
    showCard(cardLineState, numberOf(line, "free_mb"));
  });
  connection.on("answer", (line) => {
    if (line.name === "ok" && line.words[0] === "card" && line.words[1] === "status") {
      showCardStatus(line);
    }
  });
  connection.on("ready", (details) => {
    if (details.restarted) {
      addNotice("page", "The stand restarted: its clock began again.");
    }
    if (!details.protocolAgrees) {
      addNotice("page", `This page speaks protocol ${connection.PAGE_PROTOCOL} and the board ${details.protocol}: reload the page.`);
    }
    for (const refused of details.refused) {
      addNotice("page", `The stand refused ${refused.word} (${refused.code}: ${refused.text}), so ${GREETING_REFUSED[refused.word]}.`);
    }
  });
  element("band-runaway-dismiss").addEventListener("click", () => {
    element("band-runaway").hidden = true;
  });
  setInterval(showStalled, 1000);
  element("band-stalled-reconnect").addEventListener("click", () => {
    connection.reconnect();
    showStalled();
  });
  // A reload, a closed tab or a phone's pull past the top ends the connection: in a run with no
  // other client, a heartbeat stop. So the browser asks first.
  window.addEventListener("beforeunload", (unload) => {
    if (shown(connection.lastStatus(), "experiment_state") === "running") {
      unload.preventDefault();
      // Older browsers ask only when this is set, and to a non-empty text, which none shows.
      unload.returnValue = "An experiment runs: leaving stops it.";
    }
  });
}

// --- the views ------------------------------------------------------------------------------------

/** Each view: its title and its module under views/, which exports enter(context) and leave().
 *  Results has no link in the navigation: Run and Experiments lead to an experiment's. */
const VIEWS = {
  home: { title: "Home", module: "./views/home.js" },
  setup: { title: "Set up", module: "./views/setup.js" },
  run: { title: "Run", module: "./views/run.js" },
  experiments: { title: "Experiments", module: "./views/experiments.js" },
  results: { title: "Results", module: "./views/results.js" },
  settings: { title: "Settings", module: "./views/settings.js" },
};

/** The view protocol.md's address names, or null for an address that is not a view's. */
function viewForPath(path) {
  if (path.startsWith("/results/")) {
    return "results";
  }
  const views = { "/": "home", "/setup": "setup", "/run": "run", "/experiments": "experiments", "/device": "settings" };
  return Object.prototype.hasOwnProperty.call(views, path) ? views[path] : null;
}

const modules = new Map();   // a view's name -> the Promise of its module
let current = null;          // on screen: { name, module }
let shownAddress = "";

async function showView() {
  // Home for any other address, though the board serves this document at the views' alone.
  const name = viewForPath(location.pathname) || "home";
  if (current !== null && current.module !== null) {
    try {
      current.module.leave();
    } catch (error) {
      console.error(`leaving ${current.name} failed:`, error);
    }
  }
  shownAddress = location.pathname + location.search;
  for (const section of document.querySelectorAll("main > section.view")) {
    section.hidden = section.dataset.view !== name;
  }
  for (const link of document.querySelectorAll("nav.views-nav a")) {
    if (link.dataset.view === name) {
      link.setAttribute("aria-current", "page");
    } else {
      link.removeAttribute("aria-current");
    }
  }
  document.title = `${VIEWS[name].title}: propeller_prober`;
  const section = element(`view-${name}`);
  const showing = { name, module: null };
  current = showing;
  if (!modules.has(name)) {
    // import() resolves against this file's address, and its Promise fails, not this module,
    // when the view's script is broken.
    modules.set(name, import(VIEWS[name].module));
  }
  try {
    const module = await modules.get(name);
    if (current === showing) {
      showing.module = module;
      showViewWorking(section);
      module.enter({ section, notice: addNotice });
    }
  } catch (error) {
    // Asked again next time, though a browser may keep a module's failure until a reload.
    modules.delete(name);
    showing.module = null;
    console.error("a view failed:", error);
    showViewFailed(section, `This view's script failed (${error}); reload the page to try again. STOP still works.`);
    addNotice("page", `The ${name} view failed: ${error}`);
  }
}

/** A view's failure, said in its place under its title. Its markup is hidden, so that nothing on
 *  screen pretends to work, and kept, as Home's and Settings' live only in index.html: a later
 *  visit whose script loads finds it whole. */
function showViewFailed(section, text) {
  let note = section.querySelector(".view-failed");
  if (note === null) {
    note = document.createElement("p");
    note.className = "view-failed";
    const heading = section.querySelector("h1");
    if (heading !== null) {
      heading.after(note);
    } else {
      section.prepend(note);
    }
  }
  note.textContent = text;
  section.classList.add("failed");
}

/** The markup shown again, once a view's script has loaded. */
function showViewWorking(section) {
  section.classList.remove("failed");
  const note = section.querySelector(".view-failed");
  if (note !== null) {
    note.remove();
  }
}

function startViews() {
  // A plain click on a link to a view switches in place, with a history entry and no request to
  // the board. Left to the browser: a new tab or window (a modifier key, another button), a
  // target, a download, a file from the card, a #jump.
  document.addEventListener("click", async (click) => {
    if (click.defaultPrevented || click.button !== 0 || click.metaKey || click.ctrlKey || click.shiftKey || click.altKey) {
      return;
    }
    const link = click.target.closest("a[href]");
    if (link === null || link.target !== "" || link.hasAttribute("download")) {
      return;
    }
    const url = new URL(link.href);
    if (url.origin !== location.origin || url.hash !== "" || viewForPath(url.pathname) === null) {
      return;
    }
    click.preventDefault();
    if (url.pathname + url.search !== location.pathname + location.search) {
      history.pushState(null, "", url.pathname + url.search);
    }
    window.scrollTo(0, 0);
    await showView();
    // Keyboards and screen readers start from the new view's title.
    const heading = document.querySelector("main > section.view:not([hidden]) h1");
    if (heading !== null) {
      heading.focus({ preventScroll: true });
    }
  });
  // Back and Forward; a #jump within a view fires it too, the address otherwise unchanged.
  window.addEventListener("popstate", () => {
    if (location.pathname + location.search !== shownAddress) {
      showView();
    }
  });
  showView();
}

/** **A "?" beside a field or a parameter** shows or hides its help, the element its
 *  `aria-controls` names, in place: one listener for the whole page, so that rows made later, as
 *  the device page's parameters are, need none of their own. The "?" is a span with the button
 *  role, not a form control, so that a fieldset disabled while a run holds the stand leaves it
 *  working: Enter and Space work it from the keyboard, as they would a button. */
function startHelp() {
  const toggle = (opener) => {
    const help = document.getElementById(opener.getAttribute("aria-controls"));
    if (help === null) {
      return;
    }
    help.hidden = !help.hidden;
    opener.setAttribute("aria-expanded", help.hidden ? "false" : "true");
  };
  document.addEventListener("click", (click) => {
    const opener = click.target.closest(".help[aria-controls]");
    if (opener !== null) {
      toggle(opener);
    }
  });
  document.addEventListener("keydown", (key) => {
    const opener = key.target.closest !== undefined ? key.target.closest(".help[aria-controls]") : null;
    if (opener === null || (key.key !== "Enter" && key.key !== " ")) {
      return;
    }
    // Space would scroll the page, Enter submit a form: the help's alone.
    key.preventDefault();
    toggle(opener);
  });
}

try {
  startBandsAndNotices();
  startHelp();
  startViews();
} catch (error) {
  // STOP stays wired; the rest is said here, and the console has the details.
  console.error("the shell failed:", error);
  showStopResult(`The page failed to start (${error}): STOP still works.`, true);
}

// The pictures drawn for a dark screen (pictures.js): last, and on their own, so that nothing of
// theirs can keep a view from starting. A picture that fails is shown as it is.
try {
  startPictures(document);
} catch (error) {
  console.error("the pictures could not follow the colour scheme:", error);
}
