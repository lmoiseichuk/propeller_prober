// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//
// views/home.js: Home, `/` (doc/protocol.md, "The pages"): what runs now, the supply, the weighed
// propeller and the card's space, and the ways to a new experiment, a baseline or the experiments.
// The status lines bring most of it; `card status` and `get weighed_mass_g` are asked on entering
// and after every reconnect. Its markup is index.html's `view-home`.

import * as connection from "../connection.js";
import { shown, numberOf, groupDigits, voltsFromMillivolts, sizeFromMegabytes, durationFromSeconds } from "../lines.js";

/** The motor's states and an experiment's phases (protocol.md, "States" and the status row). */
const WORDS = {
  idle: "idle, the ESC disarmed",
  arming: "arming",
  armed: "armed: still, or coasting",
  run: "turning",
  stopped: "stopped: coasting, then still",
  silence: "the silence: recording the room, the motor still",
  arm: "arming the ESC",
  zero: "a zero: the motor still, the cell averaged",
  ramp: "ramping to the next point",
  settle: "settling on the point",
  dwell: "a dwell: recording",
  save: "saving the last dwell",
  turn: "the turn between the legs",
};

const element = (id) => document.getElementById(id);
let cancels = [];
let visible = false;

function inWords(word) {
  return Object.prototype.hasOwnProperty.call(WORDS, word) ? WORDS[word] : word;
}

export function enter() {
  visible = true;
  cancels = [connection.on("status", showStatus), connection.on("ready", refresh), connection.on("card", showCardLine)];
  showStatus(connection.lastStatus());
  if (connection.isReady()) {
    refresh();
  }
}

export function leave() {
  visible = false;
  for (const cancel of cancels) {
    cancel();
  }
}

/** A status line's part of Home; null before the first. */
function showStatus(status) {
  const state = shown(status, "experiment_state");
  const experiment = shown(status, "experiment");
  let summary = "No experiment runs.";
  if (status === null) {
    summary = "Waiting for the stand's first status line ...";
  } else if (state === "running") {
    summary = `An experiment runs: ${experiment}.`;
  } else if (state === "waiting") {
    summary = `An experiment stopped and waits for Retry or End: ${experiment}.`;
  } else if (state === "interrupted") {
    summary = `A reset interrupted an experiment, and Run retries it from its sweep: ${experiment}.`;
  }
  element("home-summary").textContent = summary;
  element("home-run").hidden = state !== "running" && state !== "waiting" && state !== "interrupted";
  element("home-motor").textContent = inWords(shown(status, "state"));
  element("home-experiment").textContent = experiment;
  element("home-experiment-state").textContent = state;
  element("home-phase").textContent = inWords(shown(status, "phase"));
  element("home-progress").textContent = shown(status, "sweep") === "-"
    ? "-"
    : `sweep ${shown(status, "sweep")} of ${shown(status, "sweeps")}, ${shown(status, "leg")} leg, point ${shown(status, "point")} of ${shown(status, "points")}`;
  element("home-remaining").textContent = durationFromSeconds(numberOf(status, "remaining_s"));
  element("home-clock").textContent = shown(status, "clock");
  element("home-supply-voltage").textContent = voltsFromMillivolts(numberOf(status, "supply_mv"));
  const setting = shown(status, "supply_setting_v");
  let settingText = `${setting} V`;
  if (setting === "-") {
    settingText = status === null ? "-" : "- (no setting matches the voltage)";
  }
  element("home-supply-setting").textContent = settingText;
  const top = shown(status, "supply_top_rpm");
  element("home-supply-top").textContent = top === "-" ? "-" : `${groupDigits(top)} RPM`;
}

/** A `card` line, when the card's state changes. */
function showCardLine(line) {
  const state = shown(line, "state");
  const free = numberOf(line, "free_mb");
  let text = `card ${state}`;
  if (state === "ok") {
    text = free === null ? "ok" : `${sizeFromMegabytes(free)} free`;
  } else if (state === "none") {
    text = "no card";
  }
  element("home-card").textContent = text;
}

/** What the status lines do not carry. */
async function refresh() {
  const card = await connection.ask("card status");
  if (!visible) {
    return;
  }
  let cardText = card.ok ? "no card mounted" : `not read: ${card.text}`;
  if (card.ok && shown(card.line, "mounted") === "yes") {
    cardText = `${sizeFromMegabytes(numberOf(card.line, "free_mb"))} free of ${sizeFromMegabytes(numberOf(card.line, "total_mb"))}`;
  }
  element("home-card").textContent = cardText;
  const mass = await connection.ask("get weighed_mass_g");
  if (!visible) {
    return;
  }
  const grams = shown(mass.line, "weighed_mass_g");
  let massText = grams === "-" ? "- (not weighed)" : `${grams} g`;
  if (!mass.ok) {
    massText = `not read: ${mass.text}`;
  }
  element("home-mass").textContent = massText;
}
