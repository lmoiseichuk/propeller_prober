// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
// Step 1: today's firmware: no experiment, and no run in it.
var conn = fakeConnection;
var run = module_run;
var PANELS = ["run-message", "run-none", "run-firmware", "run-outcome", "run-heartbeat", "run-head", "run-live", "run-note-panel", "run-points"];
conn.status = parse("status sequence=12 time_us=6000000 clock=- supply_mv=- supply_setting_v=- supply_top_rpm=- state=idle experiment=- experiment_state=idle phase=- sweep=- sweeps=- leg=- point=- points=- remaining_s=- target_rpm=- rpm=- throttle=0 thrust_g=- current_ma=- power_mw=- esc_temperature_c=- sound_top_dba=- sound_plane_dba=- sound_bottom_dba=- watch_rule=- watch_percent=- clients=1 flags=-");
conn.responder = (line) => {
  if (line === "experiment state") {
    return { reply: "ok experiment state id=- state=idle kind=- name=- stop_reason=- stop_value=- text=-" };
  }
  return { reply: `error experiment ${line.split(" ")[1]} code=unknown_command text=not in this firmware yet: it comes with the experiment's run` };
};
run.enter({ section: null, notice() {} });
// ---
runTimers();
expect("today: the state asked, then whether points exist", conn.sent, ["experiment state", "experiment points"]);
expect("today: no experiment, and the firmware's word", shownOnes(PANELS), ["run-none", "run-firmware"]);
expect("today: the sentence", el("run-firmware").textContent, "This firmware does not run experiments yet: experiment start, points, retry, end and note come with the experiment's run.");
run.leave();
// Step 2: a second browser joins mid-run.
conn.reset();
var ID = "2026-12-14_1010_p08a";
var statusLine = (state) => parse(`status sequence=600 time_us=300000000 clock=2026-12-14T10:15:00+01:00 supply_mv=8990 supply_setting_v=9 supply_top_rpm=26059 state=run experiment=${ID} experiment_state=${state} phase=dwell sweep=1 sweeps=2 leg=up point=3 points=12 remaining_s=400 target_rpm=5000 rpm=5003 throttle=400 thrust_g=8.10 current_ma=200 power_mw=1800 esc_temperature_c=25 sound_top_dba=60.1 sound_plane_dba=61.2 sound_bottom_dba=59.9 watch_rule=watch_power watch_percent=62 clients=2 flags=watch_armed,dry_run`);
var dwellText = (sweep, leg, point, rpm, flags) => `dwell sweep=${sweep} leg=${leg} point=${point} rpm=${rpm} thrust_g=${(rpm / 600).toFixed(4)} power_w=${(rpm / 2500).toFixed(4)} sound_top_dba=${(40 + rpm / 400).toFixed(3)} sound_plane_dba=${(41 + rpm / 400).toFixed(3)} sound_bottom_dba=- flags=${flags || "dry_run"}`;
var board = { state: `ok experiment state id=${ID} state=running kind=propeller name=p08a stop_reason=- stop_value=- text=-`, dwells: [dwellText(1, "up", 1, 3000), dwellText(1, "up", 2, 4000)], retry: [] };
conn.responder = (line) => {
  if (line === "experiment state") {
    return { reply: board.state };
  }
  if (line.startsWith("experiment points")) {
    const lines = board.dwells.slice(Number(line.split("from=")[1] || "0"));
    return { lines, reply: `ok experiment points count=${lines.length}` };
  }
  if (line.startsWith("experiment retry")) {
    return board.retry.shift();
  }
  if (line === "experiment end" || line.startsWith("experiment note")) {
    return { reply: `ok experiment ${line.split(" ")[1]}` };
  }
  return { reply: "error x code=unknown_command text=?" };
};
conn.status = statusLine("running");
run.enter({});
// ---
runTimers();
expect("mid-run: the state, then the points from 0 until none is new", conn.sent, ["experiment state", "experiment points from=0", "experiment points from=2"]);
expect("mid-run: a run's panels", shownOnes(PANELS), ["run-heartbeat", "run-head", "run-live", "run-note-panel", "run-points"]);
expect("mid-run: name, kind, state, the rehearsal's mark", [el("run-name").textContent, el("run-kind").textContent, el("run-state").textContent, el("run-rehearsal").hidden], ["p08a", "with a propeller", "running", false]);
expect("mid-run: the heartbeat with two clients", el("run-heartbeat").textContent.startsWith("2 clients are connected"), true);
expect("mid-run: the live numbers", ["run-progress", "run-phase", "run-rpm", "run-target", "run-remaining", "run-throttle", "run-thrust", "run-current", "run-power", "run-esc", "run-top", "run-plane", "run-bottom", "run-watch"].map((id) => el(id).textContent),
  ["Sweep 1 of 2, up leg, point 3 of 12", "a dwell: recording", "5,003", "5,000 RPM", "6 min 40 s", "400 of 1999", "8.10 g", "200 mA", "1.80 W", "25 °C", "60.1 dBA", "61.2 dBA", "59.9 dBA", "power, 62 % of its band"]);
expect("mid-run: the watch's bar, amber past half", [el("run-watch-bar").style.width, el("run-watch-bar").className], ["62%", "near"]);
expect("mid-run: the flags in words, the dry run as the mark", el("run-flags").children.map((item) => item.textContent), ["the watch is armed"]);
expect("mid-run: the table, a group and two rows", el("run-points-rows").children.map((row) => `${row.className}:${row.children.map((cell) => cell.textContent).join("|")}`),
  ["group:Sweep 1 of 2, up leg", ":1|3,000|5.00|1.20|47.5|48.5|-|", ":2|4,000|6.67|1.60|50.0|51.0|-|"]);
expect("mid-run: three charts of two points", el("run-charts").children.map((figure) => figure.children[1].children.filter((child) => child.tagName === "CIRCLE").length), [2, 2, 2]);
expect("mid-run: the points' words, the table shown", [el("run-points-note").textContent, el("run-points-table").hidden, el("run-chart-legend").hidden], ["2 points so far.", false, false]);
board.dwells.push(dwellText(1, "up", 3, 5000));
conn.tell("dwell", parse(dwellText(1, "up", 3, 5000)));
conn.tell("dwell", parse(dwellText(1, "up", 3, 5000)));
runTimers();
expect("live: a dwell that came twice added once", el("run-points-rows").children.length, 4);
// Step 3: a stop by the watch.
conn.reset();
var BANNER = "Stopped by the watch: thrust fell 48 % in 0.3 s at 6,000 RPM, sweep 1, up leg, point 4. Unplug the charger to inspect the propeller.";
board.dwells.push(dwellText(1, "up", 4, 6000, "aborted,dry_run"));
board.state = `ok experiment state id=${ID} state=waiting kind=propeller name=p08a stop_reason=watch_thrust stop_value=-48.0 text=${BANNER}`;
conn.tell("stop", parse("stop time_us=300100000 reason=watch_thrust value=-48.0"));
conn.tell("dwell", parse(dwellText(1, "up", 4, 6000, "aborted,dry_run")));
conn.tell("event", parse(`event time_us=300100001 kind=stopped text=${BANNER}`));
// ---
runTimers();
expect("stop: the state read again after the event", conn.sent, ["experiment state"]);
expect("stop: the panels after a stop", shownOnes(PANELS), ["run-outcome", "run-head", "run-live", "run-note-panel", "run-points"]);
expect("stop: the banner word for word, Retry and End", [el("run-outcome-title").textContent, el("run-banner").textContent, el("run-banner").hidden, el("run-retry").hidden, el("run-end").hidden, el("run-to-experiment").hidden, el("run-outcome").classList.contains("stopped")],
  ["Stopped", BANNER, false, false, false, true, true]);
expect("stop: the aborted point greyed in the table, left out of the charts", [el("run-points-rows").children.filter((row) => row.className === "aborted").length, el("run-charts").children[0].children[1].children.filter((child) => child.tagName === "CIRCLE").length], [1, 3]);
conn.reset();
conn.tell("status", statusLine("waiting"));
// ---
expect("stop: a status line's new state read again", conn.sent, ["experiment state"]);
// Step 4: Retry, the stand asks for the inspection, the tick, Retry again.
conn.reset();
el("run-retry").fire("click");
expect("retry: the confirmation, inline", [el("run-confirm").hidden, el("run-inspection").hidden, el("run-confirm-text").textContent, el("run-confirm-now").textContent, el("run-confirm-now").disabled],
  [false, true, "Retry the stopped sweep from its start? A simulated run: the motor never turns.", "Retry now", false]);
board.retry.push({ reply: "error experiment retry code=inspection_needed text=unplug the charger, inspect the propeller, then retry with inspected=yes" });
el("run-confirm-now").fire("click");
// ---
expect("retry: sent plainly first", conn.sent, ["experiment retry"]);
expect("retry: the inspection asked: the list, the box unticked, Retry off", [el("run-confirm").hidden, el("run-inspection").hidden, el("run-inspected").checked, el("run-confirm-now").textContent, el("run-confirm-now").disabled, el("run-confirm-text").textContent],
  [false, false, false, "Retry after the inspection", true, "Retry the stopped sweep from its start? The stand asks for the propeller's inspection first:"]);
expect("retry: the stand's word said", el("run-choice-message").textContent, "The stand asks for the propeller's inspection before Retry: the list below, then the tick.");
el("run-confirm-now").fire("click");
// ---
expect("retry: without the tick, nothing sent", conn.sent, ["experiment retry"]);
el("run-inspected").checked = true;
el("run-inspected").fire("change");
expect("retry: the tick turns Retry on", el("run-confirm-now").disabled, false);
board.retry.push({ reply: "ok experiment retry" });
board.state = `ok experiment state id=${ID} state=running kind=propeller name=p08a stop_reason=- stop_value=- text=-`;
el("run-confirm-now").fire("click");
// ---
expect("retry: inspected=yes, then the state", conn.sent, ["experiment retry", "experiment retry inspected=yes", "experiment state"]);
expect("retry: running again", [el("run-state").textContent, el("run-outcome").hidden, el("run-confirm").hidden, el("run-choice-message").textContent], ["running", true, true, "Retried: the sweep runs again from its start."]);
// Step 5: a client's stop, a STOP that closes a confirmation, then End.
conn.reset();
board.state = `ok experiment state id=${ID} state=waiting kind=propeller name=p08a stop_reason=client stop_value=browser1 text=Stopped by browser1, sweep 1, up leg, point 5.`;
conn.tell("event", parse("event time_us=6 kind=stopped text=Stopped by browser1, sweep 1, up leg, point 5."));
// ---
expect("stop again: the old message cleared", el("run-choice-message").textContent, "");
el("run-end").fire("click");
expect("end: the confirmation", [el("run-confirm").hidden, el("run-confirm-now").textContent, el("run-inspection").hidden, el("run-confirm-now").disabled], [false, "End now", true, false]);
conn.tell("stop", parse("stop time_us=7 reason=client value=browser2"));
expect("a stop from anywhere closes a confirmation", el("run-confirm").hidden, true);
el("run-end").fire("click");
board.state = `ok experiment state id=${ID} state=ended kind=propeller name=p08a stop_reason=client stop_value=browser1 text=Stopped by browser1, sweep 1, up leg, point 5.`;
el("run-confirm-now").fire("click");
// ---
expect("end: sent, then the state", conn.sent.slice(-2), ["experiment end", "experiment state"]);
expect("end: the end's panel", [shownOnes(PANELS), el("run-outcome-title").textContent, el("run-outcome-why").textContent, el("run-to-experiment").hidden, el("run-to-experiment").getAttribute("href"), el("run-to-setup").hidden, el("run-retry").hidden, el("run-end").hidden],
  [["run-outcome", "run-head", "run-points"], "Ended", "It ended early: by End, by a card that failed, by the supply moving from its voltage, or after its silence, real runs being off. Its last stop: Stopped by browser1, sweep 1, up leg, point 5.", false, `/experiments?id=${ID}`, false, true, true]);
// Step 6: a restart: interrupted, the board's list begun again, Retry by id with the inspection.
conn.reset();
board.state = `ok experiment state id=${ID} state=interrupted kind=propeller name=p08a stop_reason=watch_thrust stop_value=-48.0 text=${BANNER}`;
board.dwells = [dwellText(1, "up", 1, 3000)];
conn.tell("ready", { restarted: true, protocolAgrees: true, refused: [] });
// ---
runTimers();
expect("restart: the state, then the points from 0", conn.sent, ["experiment state", "experiment points from=0", "experiment points from=1"]);
expect("restart: the table read again from its start", el("run-points-rows").children.length, 2);
expect("interrupted: Retry by id, the link, no End and no banner", [el("run-outcome-title").textContent, el("run-retry").textContent, el("run-retry").hidden, el("run-end").hidden, el("run-to-experiment").hidden, el("run-banner").hidden, el("run-to-setup").hidden],
  ["Interrupted by a reset", "Retry the interrupted experiment ...", false, true, false, true, true]);
board.retry.push({ reply: "error experiment retry code=inspection_needed text=unplug the charger, inspect the propeller, then retry with inspected=yes" });
el("run-retry").fire("click");
expect("interrupted: the confirmation's words", el("run-confirm-text").textContent, "Retry the interrupted experiment? Its sweep runs again from its start, or only the silence after is recorded once every sweep was done. A simulated run: the motor never turns.");
el("run-confirm-now").fire("click");
// ---
el("run-inspected").checked = true;
el("run-inspected").fire("change");
board.retry.push({ reply: "ok experiment retry" });
board.state = `ok experiment state id=${ID} state=running kind=propeller name=p08a stop_reason=- stop_value=- text=-`;
el("run-confirm-now").fire("click");
// ---
expect("interrupted: Retry by id, then with the inspection", conn.sent.filter((line) => line.startsWith("experiment retry")), [`experiment retry id=${ID}`, `experiment retry id=${ID} inspected=yes`]);
expect("interrupted: retried, in words that hold after the last sweep too", el("run-choice-message").textContent, "Retried: the run goes on, its sweep from its start or the silence after alone.");
// Step 7: the note.
conn.reset();
el("run-note-text").value = "x".repeat(180);
el("run-note-text").fire("input");
expect("note: the room said, too long", [el("run-note-room").textContent, el("run-note-room").classList.contains("refused")], ["180 characters: 1 more than fit in a line.", true]);
el("run-note-send").fire("click");
expect("note: too long, refused unsent", [conn.sent, el("run-note-message").textContent], [[], "Not sent: the note has 180 characters, and at most 179 fit in a line."]);
el("run-note-text").value = "  a gust from the door  ";
el("run-note-text").fire("keydown", { key: "Enter", preventDefault() {} });
// ---
expect("note: sent on Enter, trimmed", conn.sent, ["experiment note text=a gust from the door"]);
expect("note: the field emptied, the note said", [el("run-note-text").value, el("run-note-message").textContent], ["", "Noted: a gust from the door"]);
// Step 8: done; then the view left.
conn.reset();
board.state = `ok experiment state id=${ID} state=done kind=propeller name=p08a stop_reason=- stop_value=- text=-`;
conn.tell("event", parse("event time_us=9 kind=done text=done: 2 sweeps"));
// ---
expect("done: the panel", [shownOnes(PANELS), el("run-outcome-title").textContent, el("run-outcome-why").textContent, el("run-to-setup").hidden], [["run-outcome", "run-head", "run-points"], "Done", "Every sweep ran to its end. The stand said: done: 2 sweeps.", false]);
run.leave();
conn.tell("status", statusLine("running"));
conn.tell("dwell", parse(dwellText(2, "up", 1, 3000)));
expect("left: nothing asked, nothing scheduled", [conn.sent, timers.length], [["experiment state"], 0]);
// Step 9: entering while the link is closed.
conn.reset();
conn.open = false;
run.enter({});
conn.tell("closed");
// ---
expect("closed: the choices and the note off, the state not read", [el("run-retry").disabled, el("run-end").disabled, el("run-note-send").disabled, el("run-message").textContent, el("run-message").classList.contains("refused")],
  [true, true, true, "The experiment's state was not read. Not sent: the stand is not connected.", true]);
// ---
// Step 10: a reconnect, no restart: only the dwells missed are asked for.
conn.reset();
conn.open = true;
board.state = `ok experiment state id=${ID} state=running kind=propeller name=p08a stop_reason=- stop_value=- text=-`;
board.dwells = [dwellText(1, "up", 1, 3000), dwellText(1, "up", 2, 4000), dwellText(1, "up", 3, 5000)];
conn.tell("opened");
conn.tell("ready", { restarted: false, protocolAgrees: true, refused: [] });
// ---
runTimers();
expect("reconnect: the state, then only the points missed", conn.sent, ["experiment state", "experiment points from=1", "experiment points from=3"]);
expect("reconnect: the table whole, the message gone", [el("run-points-rows").children.length, el("run-message").hidden], [4, true]);
// Step 11: a dwell that comes live just before the answer that holds it too.
conn.reset();
var raced = dwellText(1, "up", 4, 6000);
board.dwells.push(raced);
var plain = conn.responder;
conn.responder = (line) => {
  if (line.startsWith("experiment points")) {
    conn.tell("dwell", parse(raced));
  }
  return plain(line);
};
conn.tell("ready", { restarted: false, protocolAgrees: true, refused: [] });
// ---
runTimers();
conn.responder = plain;
expect("race: kept once, asked from 3 then 4", [el("run-points-rows").children.length, conn.sent], [5, ["experiment state", "experiment points from=3", "experiment points from=4"]]);
// Step 12: another browser starts a new experiment while this view is open.
conn.reset();
var ID2 = "2026-12-14_1100_b1";
board.state = `ok experiment state id=${ID2} state=running kind=baseline name=b1 stop_reason=- stop_value=- text=-`;
board.dwells = [];
conn.tell("event", parse("event time_us=20 kind=start text=started"));
// ---
runTimers();
expect("new experiment: its state, a new table from 0", [conn.sent, el("run-name").textContent, el("run-kind").textContent, el("run-points-rows").children.length, el("run-points-note").textContent, el("run-rehearsal").hidden],
  [["experiment state", "experiment points from=0"], "b1", "a baseline: the motor alone", 0, "No dwell has ended yet: each point shows here as its dwell ends.", true]);
// Step 13: a firmware with `experiment state` but no `experiment points`.
conn.reset();
conn.responder = (line) => (line.startsWith("experiment points") ? { reply: "error experiment points code=unknown_command text=not in this firmware yet" } : plain(line));
conn.tell("ready", { restarted: true, protocolAgrees: true, refused: [] });
// ---
runTimers();
expect("no points command: said plainly", el("run-points-note").textContent, "Not in this firmware yet: experiment points comes with the experiment's run. No dwell has ended yet: each point shows here as its dwell ends.");
conn.tell("dwell", parse(dwellText(1, "up", 1, 3000, "-")));
runTimers();
expect("no points command: a live dwell still shown", [el("run-points-rows").children.length, el("run-points-note").textContent.endsWith("One point so far.")], [2, true]);
conn.responder = plain;
// Step 14: an older firmware's status line, without the experiment's fields.
conn.reset();
conn.tell("status", parse("status sequence=1 time_us=5 state=run flags=-"));
expect("an older status line: '-' everywhere, no failure", [el("run-progress").textContent, el("run-rpm").textContent, el("run-watch").textContent, el("run-watch-bar").style.width, el("run-flags").children.length, el("run-heartbeat").textContent],
  ["-", "-", "-", "0%", 0, "The run stops when its last page or console leaves: keep this screen on and this page in front."]);
