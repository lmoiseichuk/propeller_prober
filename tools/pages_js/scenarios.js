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
expect("stop: no Results link while it waits", el("run-to-results").hidden, true);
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
expect("end: the Results link, to the results view", [el("run-to-results").hidden, el("run-to-results").getAttribute("href")], [false, `/results/${ID}`]);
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
expect("interrupted: the Results link, where its report can be made", el("run-to-results").hidden, false);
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
expect("done: the Results link", [el("run-to-results").hidden, el("run-to-results").getAttribute("href")], [false, `/results/${ID}`]);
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
// Step 15: Settings' config.json panel: a row for each member the board lists, a Set that sends
// `config set` and shows the value kept, a refusal shown in its own row, and the panel read-only in
// an experiment, saying why.
run.leave();
conn.reset();
conn.status = null;
var settings = module_settings;
var memberLines = [
  "item member name=charger_current_ma.9 value=3000 kind=whole range=500-10000 text=The charger's current at the 9 V setting, in mA, from its label.",
  "item member name=motor.runs_at_5_v value=- kind=yes_no range=yes|no text=Whether the ESC turns the motor at the 5 V setting, as bring-up's test found.",
  "item member name=esc.firmware value=AM32%202.18 kind=text range=80 text=The ESC's firmware and its version, as its configuration tool reads them.",
  "item member name=stand.vibration_axes value=-x,y,-z kind=axes range=- text=The vibration sensor's axes in the stand's.",
];
var AXES_REFUSED = "stand.vibration_axes takes a right-handed set, and x,y,-z is left-handed, a mirror: turn one axis round, or swap two";
conn.responder = (line) => {
  if (line === "parameters") {
    return { lines: ["item parameter name=kp value=0.05 default=0.05 kept=yes disarmed=no settable=yes range=0-10"], reply: "ok parameters count=1" };
  }
  if (line === "config") {
    return { lines: memberLines, reply: `ok config count=${memberLines.length}` };
  }
  if (line === "config set name=esc.firmware text=AM32 2.19") {
    return { reply: "ok config set name=esc.firmware value=AM32%202.19" };
  }
  if (line === "config set name=stand.vibration_axes text=x,y,-z") {
    return { reply: `error config set code=bad_argument text=${AXES_REFUSED}` };
  }
  if (line === "wifi status") {
    return { reply: "ok wifi status name=stand channel=9 power_dbm=20 address=192.168.71.1 restart_pending=no state=on" };
  }
  if (line === "card status") {
    return { reply: "ok card status mounted=yes total_mb=60000 free_mb=59000" };
  }
  if (line.startsWith("get ")) {
    return { reply: `ok get ${line.slice(4)}=-` };
  }
  if (line === "clients") {
    return { reply: "ok clients" };
  }
  return { reply: `error ${line.split(" ")[0]} code=unknown_command text=?` };
};
settings.enter({});
// ---
var memberRows = el("members-list").children;
// Each row: its name and "?", its field, Set, the help, the notes, the board's last word.
var rowShown = (form) => [form.children[0].children[0].textContent, form.children[1].tagName, form.children[1].value, form.children[2].hidden, form.children[4].textContent];
expect("settings: the parameters asked first, then config.json's members", conn.sent.slice(0, 3), ["parameters", "config", "wifi status"]);
expect("settings: a row for each member, its value in a field of its kind", memberRows.map(rowShown), [
  ["charger_current_ma.9", "INPUT", "3000", false, "a whole number, 500-10000; empty clears it"],
  ["motor.runs_at_5_v", "SELECT", "", false, "yes or no; not set clears it"],
  ["esc.firmware", "INPUT", "AM32 2.18", false, "text, at most 80 characters; empty clears it"],
  ["stand.vibration_axes", "INPUT", "-x,y,-z", false, "three axes, such as -x,y,-z; empty clears it"],
]);
expect("settings: the help behind each '?', shut", [memberRows[2].children[3].textContent, memberRows[2].children[3].hidden, memberRows[2].children[0].children[1].getAttribute("aria-controls")],
  ["The ESC's firmware and its version, as its configuration tool reads them.", true, "about-member-esc.firmware"]);
expect("settings: the members counted, none held with a card mounted", [el("members-note").textContent, el("members-held").hidden], ["4 members, in the board's order.", true]);
conn.reset();
memberRows[2].children[1].value = " AM32 2.19 ";
memberRows[2].fire("submit", { preventDefault() {} });
memberRows[3].children[1].value = "x,y,-z";
memberRows[3].fire("submit", { preventDefault() {} });
memberRows[0].children[1].value = "3000";
memberRows[0].fire("submit", { preventDefault() {} });
// ---
expect("settings: Set sends config set with the text last, and nothing for a value the file holds", conn.sent,
  ["config set name=esc.firmware text=AM32 2.19", "config set name=stand.vibration_axes text=x,y,-z"]);
expect("settings: the value kept, in its row", [memberRows[2].children[1].value, memberRows[2].children[5].textContent, memberRows[2].children[5].classList.contains("refused")],
  ["AM32 2.19", "Kept in config.json: AM32 2.19.", false]);
expect("settings: the refusal in its own row, the field back to the file's value", [memberRows[3].children[5].textContent, memberRows[3].children[5].classList.contains("refused"), memberRows[3].children[1].value],
  [`Refused, bad_argument: ${AXES_REFUSED}`, true, "-x,y,-z"]);
expect("settings: nothing sent for the value the file holds, and said", memberRows[0].children[5].textContent, "config.json holds that already: nothing sent.");
conn.tell("status", parse("status experiment_state=running flags=-"));
expect("settings: read-only in an experiment, Set hidden, and why", [el("members-held").hidden, el("members-held").textContent, memberRows.map((form) => [form.children[1].disabled, form.children[2].hidden])],
  [false, "An experiment runs: config.json stays as it is until it ends.", [[true, true], [true, true], [true, true], [true, true]]]);
conn.tell("status", parse("status experiment_state=done flags=-"));
conn.tell("card", parse("card state=none free_mb=-"));
expect("settings: read-only without a card, and why", [el("members-held").hidden, el("members-held").textContent, memberRows[0].children[1].disabled], [false, "No card mounted: config.json is on the card. Mount one to change it.", true]);
conn.tell("card", parse("card state=ok free_mb=59000"));
expect("settings: free again with the card back", [el("members-held").hidden, memberRows[0].children[1].disabled, memberRows[0].children[2].hidden], [true, false, false]);
settings.leave();
// ---
// Step 15b: the three room sensors' temperature offsets, each a number from -10 to 10 °C with its
// help behind its "?", edited as any member: the BMP280's set to a fraction of a degree typed with a
// decimal comma, -2,75, sent as -2.75 and kept, the AHT20's refused at 12 with the board's words, its
// field put back; then the BMP280's cleared with a typed `-`, and the SHT45's with an empty field,
// which sends `-` too.
conn.reset();
var OFFSET_HELP = {
  sht45: "The SHT45's: a reference thermometer's temperature beside the stand less the SHT45's own, in C. The board adds it to the SHT45's, which makes the room's temperature and humidity while it answers, so -3 for a sensor that reads 3 C warm among the electronics.",
  bmp280: "The BMP280's: a reference thermometer's temperature beside the stand less the BMP280's own, in C. The board adds it to the BMP280's temperature, which is the room's while the SHT45 does not answer; its pressure's compensation keeps the die's own temperature.",
  aht20: "The AHT20's: a reference thermometer's temperature beside the stand less the AHT20's own, in C. The board adds it to the AHT20's temperature and moves its humidity to that, for its columns made the room's in points.csv: never the room's.",
};
var offsetLines = [
  `item member name=calibration.room_temperature_offset_c value=-3 kind=number range=-10-10 text=${OFFSET_HELP.sht45}`,
  `item member name=calibration.bmp280_temperature_offset_c value=0 kind=number range=-10-10 text=${OFFSET_HELP.bmp280}`,
  `item member name=calibration.aht20_temperature_offset_c value=0 kind=number range=-10-10 text=${OFFSET_HELP.aht20}`,
];
var AHT20_REFUSED = "calibration.aht20_temperature_offset_c takes a number from -10 to 10, or - to clear it, not 12";
var offsetsResponder = conn.responder;
conn.responder = (line) => {
  if (line === "config") {
    return { lines: offsetLines, reply: `ok config count=${offsetLines.length}` };
  }
  if (line === "config set name=calibration.bmp280_temperature_offset_c text=-2.75") {
    return { reply: "ok config set name=calibration.bmp280_temperature_offset_c value=-2.75" };
  }
  if (line === "config set name=calibration.bmp280_temperature_offset_c text=-") {
    return { reply: "ok config set name=calibration.bmp280_temperature_offset_c value=-" };
  }
  if (line === "config set name=calibration.aht20_temperature_offset_c text=12") {
    return { reply: `error config set code=bad_argument text=${AHT20_REFUSED}` };
  }
  if (line === "config set name=calibration.room_temperature_offset_c text=-") {
    return { reply: "ok config set name=calibration.room_temperature_offset_c value=-" };
  }
  return offsetsResponder(line);
};
settings.enter({});
// ---
var offsetRows = el("members-list").children;
expect("offsets: the three, each a number from -10 to 10, its value in its field, a full keyboard for the minus", offsetRows.map(rowShown), [
  ["calibration.room_temperature_offset_c", "INPUT", "-3", false, "a number, -10-10; empty clears it"],
  ["calibration.bmp280_temperature_offset_c", "INPUT", "0", false, "a number, -10-10; empty clears it"],
  ["calibration.aht20_temperature_offset_c", "INPUT", "0", false, "a number, -10-10; empty clears it"],
]);
expect("offsets: each one's help behind its '?', naming its part", offsetRows.map((form) => form.children[3].textContent), [OFFSET_HELP.sht45, OFFSET_HELP.bmp280, OFFSET_HELP.aht20]);
conn.reset();
offsetRows[1].children[1].value = " -2,75 ";
offsetRows[1].fire("submit", { preventDefault() {} });
offsetRows[2].children[1].value = "12";
offsetRows[2].fire("submit", { preventDefault() {} });
// ---
expect("offsets: each Set sends config set, a decimal comma sent as a point", conn.sent, [
  "config set name=calibration.bmp280_temperature_offset_c text=-2.75",
  "config set name=calibration.aht20_temperature_offset_c text=12",
]);
expect("offsets: the BMP280's fraction kept, the AHT20's refused with the board's words and put back", [
  [offsetRows[1].children[1].value, offsetRows[1].children[5].textContent],
  [offsetRows[2].children[1].value, offsetRows[2].children[5].textContent, offsetRows[2].children[5].classList.contains("refused")],
], [["-2.75", "Kept in config.json: -2.75."], ["0", `Refused, bad_argument: ${AHT20_REFUSED}`, true]]);
conn.reset();
offsetRows[1].children[1].value = "-";
offsetRows[1].fire("submit", { preventDefault() {} });
offsetRows[0].children[1].value = "";
offsetRows[0].fire("submit", { preventDefault() {} });
// ---
expect("offsets: a typed `-` and an empty field each send `-` to clear", conn.sent, [
  "config set name=calibration.bmp280_temperature_offset_c text=-",
  "config set name=calibration.room_temperature_offset_c text=-",
]);
expect("offsets: the BMP280's and the SHT45's cleared, their fields empty", [
  [offsetRows[1].children[1].value, offsetRows[1].children[5].textContent],
  [offsetRows[0].children[1].value, offsetRows[0].children[5].textContent],
], [["", "Cleared in config.json."], ["", "Cleared in config.json."]]);
settings.leave();
conn.responder = offsetsResponder;
// ---
// Step 16: Settings follows the replies the board sends this page, its console's included, as the
// connection tells each one, "answer": Save's `ok` reads the members again, as a save adds the
// defaults a file lacks; a mount reads the parameters and the members again a second later, once
// the board has applied the new card's config.json; an `ok config set` puts its value in its row;
// and an eject leaves the panel read-only until the next mount.
conn.reset();
var settingsResponder = conn.responder;
var keptKp = "0.05";
conn.responder = (line) => (line === "parameters"
  ? { lines: [`item parameter name=kp value=${keptKp} default=0.05 kept=yes disarmed=no settable=yes range=0-10`], reply: "ok parameters count=1" }
  : settingsResponder(line));
var heightLine = (value) => `item member name=stand.wake_height_mm value=${value} kind=number range=0-300 text=The wake probe's mouth above the base, in mm, as measured.`;
var chargerLine = (value) => `item member name=charger_current_ma.9 value=${value} kind=whole range=500-10000 text=The charger's current at the 9 V setting, in mA, from its label.`;
memberLines = [chargerLine("3000"), heightLine("-")];
settings.enter({});
// ---
var followed = el("members-list").children;
var memberFields = () => followed.map((form) => form.children[1].value);
expect("follow: two rows, the height not set", memberFields(), ["3000", ""]);
conn.reset();
memberLines = [chargerLine("3000"), heightLine("102")];
conn.tell("answer", parse("ok save"));
// ---
expect("follow: Save's ok reads the members again", conn.sent, ["config"]);
expect("follow: the height Save added, in its row", memberFields(), ["3000", "102"]);
conn.reset();
keptKp = "0.07";
memberLines = [chargerLine("2000"), heightLine("95.5")];
conn.tell("answer", parse("ok card mount"));
expect("follow: a mount reads nothing at once, the board applying the card's file first", conn.sent, []);
runTimers();
// ---
expect("follow: a second after a mount, the parameters, then the members read again", conn.sent, ["parameters", "config"]);
expect("follow: the new card's values, a parameter's and the members'", [el("parameters-list").children[0].children[1].value, memberFields()], ["0.07", ["2000", "95.5"]]);
conn.tell("answer", parse("ok config set name=stand.wake_height_mm value=101.5"));
expect("follow: an ok config set, from the console too, puts the value in its row", memberFields(), ["2000", "101.5"]);
conn.tell("answer", parse("ok config set name=stand.wake_height_mm value=-"));
expect("follow: an ok config set that clears a member empties its field", memberFields(), ["2000", ""]);
conn.tell("answer", parse("ok card eject"));
expect("follow: an eject makes the panel read-only, and says why", [el("members-held").hidden, el("members-held").textContent, followed.map((form) => [form.children[1].disabled, form.children[2].hidden])],
  [false, "No card mounted: config.json is on the card. Mount one to change it.", [[true, true], [true, true]]]);
settings.leave();
conn.responder = settingsResponder;
// ---
// Step 17: Set up's check with a base: the base's conditions beside today's, a row each in the
// board's order, the ones the check warns of marked in colour and in words; while the board still
// reads them, no table and the check asked again a second later; with no condition line, no table;
// and a check the board refuses takes the last one's table away.
conn.reset();
conn.status = null;
var location = { search: "" };
var history = { replaceState() {} };
var setup = module_setup;
var BASE_ID = "2026-11-10_0900_motor";
var CHECK_FIELDS = "refusals=0 warnings=2 up_points=12 down_points=11 minutes=7 card_mb=113 weighed_mass_g=3.00 supply_top_rpm=26059 strength_limit_rpm=14853 ceiling_rpm=17304 range_thrust_g=135.00 force_thrust_g=155.00 range_push_g=-42.00 force_push_g=-62.00";
var DATE_WARNING = "check level=warning code=base_date text=the base is 36 days from today, over 30";
var DATE_LINE = "item condition code=base_date today=2026-12-16 base=2026-11-10";
var checkLines = [
  DATE_WARNING,
  "check level=warning code=base_esc_settings text=the ESC's settings differ from the base's: coast on today, brake then",
  DATE_LINE,
  "item condition code=base_room today=21.5 base=20",
  "item condition code=base_supply today=9010 base=8990",
  "item condition code=base_firmware today=0.2.0abc base=0.2.0abc",
  "item condition code=base_esc_settings today=coast%20on base=brake",
];
conn.responder = (line) => {
  if (line === "experiment draft") {
    return { reply: `ok experiment draft kind=propeller direction=normal start_rpm=3000 top_rpm=14000 step_up_rpm=1000 step_down_rpm=1000 down_offset_rpm=- dwell_s=10 sweeps=1 top_turn_zero=yes base=${BASE_ID} name=p08a room_temperature_c=- propeller=p08a diameter_mm=100 blades=2 mass_g=- material=PLA layer_strength_mpa=- density_g_cm3=- watch_vibration_percent=100 watch_vibration_floor_g=1 vibration_limit_g=16 dry_run=no points_from=${BASE_ID} description=-` };
  }
  if (line === "experiment check") {
    return { lines: checkLines, reply: `ok experiment check ${CHECK_FIELDS}` };
  }
  if (line === "experiment list") {
    return { lines: [`item experiment id=${BASE_ID} kind=baseline state=done name=motor propeller=- base=- dry_run=no`], reply: "ok experiment list count=1" };
  }
  if (line.startsWith("get ")) {
    return { reply: `ok get ${line.slice(4)}=-` };
  }
  return { reply: `error ${line.split(" ")[0]} code=unknown_command text=?` };
};
setup.enter();
// ---
var conditionCells = () => el("setup-conditions-rows").children.map((row) => [row.className, ...row.children.map((cell) => cell.textContent)]);
expect("setup: the draft, its check and the saved experiments asked", conn.sent.slice(0, 3), ["experiment draft", "experiment check", "experiment list"]);
expect("setup: the base's conditions beside today's, a row each, the warned ones marked in colour and in words", [el("setup-conditions").hidden, conditionCells()], [false, [
  ["warned", "The date", "2026-12-16", "2026-11-10", "warned"],
  ["", "The room, °C", "21.5", "20", ""],
  ["", "The supply at rest, mV", "9010", "8990", ""],
  ["", "The firmware", "0.2.0abc", "0.2.0abc", ""],
  ["warned", "The ESC's settings", "coast on", "brake", "warned"],
]]);
expect("setup: each row named by a row header", el("setup-conditions-rows").children.map((row) => `${row.children[0].tagName}:${row.children[0].getAttribute("scope")}`), ["TH:row", "TH:row", "TH:row", "TH:row", "TH:row"]);
expect("setup: the warnings listed below the table too", el("setup-findings").children[1].children.map((item) => item.className), ["finding-warning", "finding-warning"]);
// The base named again from a console: its conditions not read yet.
conn.reset();
checkLines = ["check level=note code=base_reading text=the base's conditions are still being read from its config.json: check again in a moment; Start waits for them"];
el("setup-recheck").fire("click");
// ---
expect("reading: the note, and no table", [conn.sent, el("setup-conditions").hidden, el("setup-conditions-rows").children.length], [["experiment check"], true, 0]);
expect("reading: the check asked again a second later", timers.map((timer) => timer.ms), [1000]);
checkLines = [DATE_WARNING, DATE_LINE];
runTimers();
// ---
expect("reading: read by then, the table back and nothing asked again", [conn.sent, el("setup-conditions").hidden, conditionCells(), timers.length],
  [["experiment check", "experiment check"], false, [["warned", "The date", "2026-12-16", "2026-11-10", "warned"]], 0]);
// No condition line: no base, or a base whose conditions could not be read.
conn.reset();
checkLines = ["check level=warning code=base_unread text=the base's conditions were not read, so none is compared with today's: the card has no experiment 2026-11-10_0900_motor"];
el("setup-recheck").fire("click");
// ---
expect("unread: the warning alone, no table", [el("setup-conditions").hidden, el("setup-conditions-rows").children.length, el("setup-findings").children[1].children.map((item) => item.className)], [true, 0, ["finding-warning"]]);
// A check the board refuses -- it restarted, and its draft went with it -- after one that showed
// the table: the table goes, as it no longer belongs to any check.
conn.reset();
checkLines = [DATE_WARNING, DATE_LINE];
el("setup-recheck").fire("click");
// ---
var hiddenBefore = el("setup-conditions").hidden;
var answering = conn.responder;
conn.responder = (line) => (line === "experiment check" ? { reply: "error experiment check code=no_draft text=no draft: experiment new kind=propeller|baseline makes one" } : answering(line));
el("setup-recheck").fire("click");
// ---
expect("refused: the table the last check showed goes", [hiddenBefore, el("setup-conditions").hidden, el("setup-conditions-rows").children.length], [false, true, 0]);
conn.responder = answering;
// The room's line names the part its temperature came from: the BMP280's while the SHT45 does not
// answer, no humidity then, and no typed field; neither part, the typed field shown.
var roomReadings = { room_temperature_c: "22.65", room_temperature_from: "bmp280", room_pressure_pa: "101325", room_humidity_percent: "-" };
conn.responder = (line) => {
  const name = line.startsWith("get ") ? line.slice(4) : null;
  if (name !== null && Object.prototype.hasOwnProperty.call(roomReadings, name)) {
    return { reply: `ok get ${name}=${roomReadings[name]}` };
  }
  return answering(line);
};
conn.reset();
runIntervalsOf(5000);
// ---
expect("room: each reading asked, the part the temperature came from before the readings and again after them",
  conn.sent, ["get weighed_mass_g", "get room_temperature_from", "get room_temperature_c", "get room_pressure_pa", "get room_humidity_percent", "get room_temperature_from"]);
var BMP280_ROOM = "The room now: 22.65 \u00b0C, the BMP280's with config.json's calibration.bmp280_temperature_offset_c, as the SHT45 does not answer and so gives no humidity, and 1013.3 hPa, the BMP280's; the board records them with every point.";
expect("room: the BMP280's while the SHT45 does not answer, named so, no humidity, and no field to type",
  [el("setup-room-now").textContent, el("setup-room-typed").hidden], [BMP280_ROOM, true]);
// The SHT45 back between the two asks of the part: the readings may be two parts', so the line keeps
// what it said, never the SHT45's temperature named the BMP280's; the next round says it anew.
var fromAsks = 0;
roomReadings = { room_temperature_c: "25.06", room_temperature_from: "bmp280", room_pressure_pa: "101325", room_humidity_percent: "49.2" };
var raceResponder = conn.responder;
conn.responder = (line) => {
  if (line === "get room_temperature_from") {
    fromAsks += 1;
    return { reply: `ok get room_temperature_from=${fromAsks === 1 ? "bmp280" : "sht45"}` };
  }
  return raceResponder(line);
};
runIntervalsOf(5000);
// ---
expect("room: the part changed between its two asks: the line as it was", [fromAsks, el("setup-room-now").textContent], [2, BMP280_ROOM]);
conn.responder = raceResponder;
roomReadings = { room_temperature_c: "25.06", room_temperature_from: "sht45", room_pressure_pa: "101325", room_humidity_percent: "49.2" };
runIntervalsOf(5000);
// ---
expect("room: the next round, the SHT45's again",
  el("setup-room-now").textContent, "The room now: 25.06 \u00b0C and 49.2 % humidity, the SHT45's with config.json's calibration.room_temperature_offset_c, and 1013.3 hPa, the BMP280's; the board records them with every point.");
roomReadings = { room_temperature_c: "-", room_temperature_from: "-", room_pressure_pa: "-", room_humidity_percent: "-" };
runIntervalsOf(5000);
// ---
expect("room: neither the SHT45 nor the BMP280: the field to type shown",
  [el("setup-room-now").textContent, el("setup-room-typed").hidden], ["The room's sensors do not answer: type the room's temperature below.", false]);
conn.responder = answering;
setup.leave();
// ---
// Step 18: Results: an experiment's results.json, format 2, read from the card over HTTP, never to
// be saved, and drawn: the header, the summary, a figure for each chart with a point, a ring for
// each dwell drawn, an aborted one an x, a missing number left out, and every dwell folded; the
// description, which holds a script, as text; the dry run's mark; the file's links, and the base
// its config.json names as a link to that experiment's own results, nothing read from it.
conn.reset();
fakeFetch.reset();
conn.status = parse("status experiment_state=done flags=-");
var results = module_results;
var RESULTS_ID = "2026-12-06_1510_dry_p08a";
var BASE_ID = "2026-12-05_0930_base1";
var MISSING_ID = "2026-12-07_0800_p09";
var REPORT_ADDRESS = `/files/experiments/${RESULTS_ID}/results.json`;
var DWELL_COLUMNS = ["sweep", "attempt", "leg", "index", "target_rpm", "rpm", "thrust_g", "power_w", "power_less_idle_w", "current_a", "sound_top_dba", "sound_plane_dba",
  "sound_bottom_dba", "grams_per_watt", "flags"];
var SCRIPTED = "Two blades <script>alert(1)</script>";
var EMPTY_RANGE = { min: null, max: null, dwells: 0 };
var NO_ROOM = { before_dba: null, after_dba: null, floor_dba: null, changed: null };
var smallReport = {
  format: "propeller_prober results 2", made: null, made_by: "host",
  experiment: { id: RESULTS_ID, kind: "propeller", name: "p08a", description: SCRIPTED, dry_run: true, state: "done", direction: "normal", firmware: "0.9.0",
    started: "2026-12-06T15:10:00+01:00", finished: "2026-12-06T15:14:47+01:00", propeller: { id: "p08a", diameter_mm: 100, blades: 2, material: "PLA", weighed_mass_g: 3.021, strength_limit_rpm: 14853.07 },
    sweep: { start_rpm: 3000, top_rpm: 4000, step_up_rpm: 1000, step_down_rpm: 1000, down_offset_rpm: 500, dwell_s: 5, sweeps: 2, speed_cap_rpm: 4120 }, base: BASE_ID },
  summary: { duration_s: 287, points: { planned: 6, recorded: 4, settled: 3, unsettled: 0, aborted: 1 },
    flags: { unsettled: 0, aborted: 1, throttle_limited: 0, in_range: 0, near_power: 0, zero_drift: 0, card_error: 0, room_changed: 0, other: 4 }, card_bytes: 412000000,
    ranges: { rpm: { min: 3000, max: 4000, dwells: 3 }, thrust_g: { min: 4.5, max: 8, dwells: 2 }, power_w: { min: 1.42, max: 2.74, dwells: 3 },
      power_less_idle_w: { min: 0.97, max: 2.3, dwells: 3 }, current_a: { min: 0.158, max: 0.306, dwells: 3 }, supply_v: { min: 8.9, max: 8.98, dwells: 3 },
      sound_top_dba: { min: 56.7, max: 61.1, dwells: 3 }, sound_plane_dba: { min: 58.5, max: 63.5, dwells: 2 }, sound_bottom_dba: { min: 61.1, max: 66.1, dwells: 3 },
      esc_temperature_c: EMPTY_RANGE },
    best_grams_per_watt: { grams_per_watt: 4.63918, sweep: 1, attempt: 1, leg: "up", index: 1, rpm: 3000, thrust_g: 4.5, power_less_idle_w: 0.97 },
    room: { top: { before_dba: 36.2, after_dba: null, floor_dba: 36.2, changed: null }, plane: NO_ROOM, bottom: NO_ROOM },
    stops: {}, warnings: { card_slow: 1 } },
  dwells: { columns: DWELL_COLUMNS, rows: [
    [1, 1, "up", 1, 3000, 3000, 4.5, 1.42, 0.97, 0.158, 56.7, 58.5, 61.1, 4.63918, "dry_run"],
    [1, 1, "up", 2, 4000, 4000, 8, 2.74, 2.3, 0.306, 61.1, 63.5, 66.1, 3.47826, "dry_run"],
    [1, 1, "down", 1, 3500, 3500, null, 1.99, 1.54, 0.2215, 58.4, null, 63.1, null, "dry_run"],
    [2, 1, "up", 1, 3000, 3000, 4.4, 1.45, 1, 0.16, 56.8, 58.4, 60.4, 4.4, "aborted;dry_run"],
  ] },
  notes: [],
};
// The card's experiments, for the Experiments view's step at a run's end: the results view asks
// for no list.
var listed = [
  `item experiment id=${BASE_ID} kind=baseline state=done name=base1 propeller=- base=- dry_run=no report=yes`,
  `item experiment id=${RESULTS_ID} kind=propeller state=done name=p08a propeller=p08a base=${BASE_ID} dry_run=yes report=yes`,
  `item experiment id=${MISSING_ID} kind=propeller state=done name=p09 propeller=p09 base=- dry_run=no report=no`,
];
// The board says `event kind=report` to every client as it answers `ok report`; this fake hands a
// command's `lines` to the listeners before its reply.
var reportEvent = (reported) => `event time_us=4 kind=report text=${reported}: results.json written, 4 dwells, in 412 ms; the card's thread kept 7000 bytes of its stack`;
conn.responder = (line) => {
  if (line === "experiment list") {
    return { lines: listed, reply: `ok experiment list count=${listed.length}` };
  }
  if (line.startsWith("report id=")) {
    const reported = line.split(" ")[1].slice(3);
    return { lines: [reportEvent(reported)], reply: `ok report id=${reported} duration_ms=412` };
  }
  return { reply: `error ${line.split(" ")[0]} code=unknown_command text=?` };
};
fakeFetch.responder = () => ({ status: 200, text: JSON.stringify(smallReport) });
location = { pathname: `/results/${RESULTS_ID}`, search: "" };
results.enter({});
// ---
var descendants = (root) => {
  const found = [];
  for (const child of root.children) {
    if (typeof child !== "string") {
      found.push(child, ...descendants(child));
    }
  }
  return found;
};
var reportFigures = () => descendants(el("results-report")).filter((made) => made.tagName === "FIGURE");
expect("results: results.json asked where the card has it, to be shown, not saved", fakeFetch.asked, [REPORT_ADDRESS]);
expect("results: nothing asked of the board to draw it", conn.sent, []);
var madeHere = descendants(el("results-report"));
expect("results: the parts, and the summary's lines", [madeHere.filter((made) => made.tagName === "H2").map((heading) => heading.textContent),
  madeHere.filter((made) => made.tagName === "DT").map((term) => term.textContent)],
  [["p08a", "Summary", "Against the speed", "The dwells"], ["Run", "Sweep", "Points", "Card", "Speed", "Thrust", "Power", "Power less idle", "Current", "Supply", "ESC", "g/W",
    "Top microphone", "Plane microphone", "Bottom microphone", "Flags", "Stops", "Warnings", "Made"]]);
expect("results: a figure for each chart with a point", reportFigures().length, 7);
expect("results: each chart's rings, a missing number left out", reportFigures().map((figure) => figure.children[1].children.filter((child) => child.tagName === "CIRCLE").length),
  [2, 3, 3, 2, 3, 2, 3]);
expect("results: the aborted dwell's x on each chart it has both numbers on", reportFigures().map((figure) => figure.children[1].children.filter((child) => child.tagName === "PATH").length),
  [1, 1, 1, 1, 1, 1, 1]);
expect("results: the description as text, no script made of it", [madeHere.filter((made) => made.className === "report-description").map((made) => made.textContent), madeHere.filter((made) => made.tagName === "SCRIPT").length],
  [[SCRIPTED], 0]);
expect("results: the dry run's mark", madeHere.filter((made) => made.className === "report-mark").map((made) => made.textContent), ["A simulated run: the motor never turns"]);
expect("results: no NaN, undefined or null shown", ["NaN", "undefined", "null"].map((word) => el("results-report").textContent.includes(word)), [false, false, false]);
var folded = madeHere.filter((made) => made.tagName === "DETAILS");
expect("results: every dwell folded, its table not made yet", folded.map((details) => [details.children[0].textContent, details.children.length]), [["Every dwell: 4", 1]]);
folded[0].open = true;
folded[0].fire("toggle");
folded[0].fire("toggle");
expect("results: opened, a row for every dwell, made once, the aborted one greyed, a column each of results.json's",
  [folded[0].children.length, folded[0].children[1].children[0].children[1].children.map((row) => row.className), folded[0].children[1].children[0].children[0].children[0].children.length],
  [2, ["", "", "", "aborted"], 15]);
expect("results: a row's cells under their columns, a missing number a dash", [folded[0].children[1].children[0].children[1].children[0].children.map((cell) => cell.textContent),
  folded[0].children[1].children[0].children[1].children[2].children.map((cell) => cell.textContent)],
  [["1", "1", "up", "1", "3,000", "3,000", "4.50", "1.42", "0.97", "0.158", "56.7", "58.5", "61.1", "4.64", "dry_run"],
    ["1", "1", "down", "1", "3,500", "3,500", "-", "1.99", "1.54", "0.222", "58.4", "-", "63.1", "-", "dry_run"]]);
expect("results: the title, the note gone, nothing to make or read again, the file's links, the base's results linked",
  [el("results-title").textContent, el("results-note").hidden, el("results-controls").hidden, el("results-make").hidden, el("results-read").hidden, el("results-links").hidden,
    el("results-json").getAttribute("href"), el("results-files").getAttribute("href"), el("results-base").hidden, el("results-base-link").textContent, el("results-base-link").getAttribute("href")],
  [`Results: ${RESULTS_ID}`, true, false, true, true, false, `${REPORT_ADDRESS}?download=1`, `/experiments?id=${RESULTS_ID}`, false, BASE_ID, `/results/${BASE_ID}`]);
expect("results: nothing waits", timers.length, 0);
// Step 19: the base's link opens its results page, read as any experiment's, and nothing of it was
// read before; a report whose config.json names no base, itself, or no experiment's id links none.
expect("base: nothing of the base read while the report was drawn", fakeFetch.asked.filter((address) => address.includes(BASE_ID)), []);
results.leave();
conn.reset();
fakeFetch.reset();
location = { pathname: el("results-base-link").getAttribute("href"), search: "" };
results.enter({});
// ---
expect("base: its own results, from its own folder; a report naming itself links none", [el("results-title").textContent, fakeFetch.asked, conn.sent, reportFigures().length, el("results-base").hidden],
  [`Results: ${BASE_ID}`, [`/files/experiments/${BASE_ID}/results.json`], [], 7, true]);
results.leave();
fakeFetch.reset();
location = { pathname: `/results/${RESULTS_ID}`, search: "" };
fakeFetch.responder = () => ({ status: 200, text: JSON.stringify({ ...smallReport, experiment: { ...smallReport.experiment, base: null } }) });
results.enter({});
// ---
var noBaseHidden = el("results-base").hidden;
results.leave();
fakeFetch.responder = () => ({ status: 200, text: JSON.stringify({ ...smallReport, experiment: { ...smallReport.experiment, base: "../config.json" } }) });
results.enter({});
// ---
expect("base: none named, or no experiment's id, links none, the file's links still there", [noBaseHidden, el("results-base").hidden, el("results-links").hidden, el("results-controls").hidden],
  [true, true, false, false]);
fakeFetch.responder = () => ({ status: 200, text: JSON.stringify(smallReport) });
// Step 20: no report yet (404): said, with Make the report, which sends `report id=<id>` and reads
// the report again; nothing waits.
results.leave();
conn.reset();
fakeFetch.reset();
location = { pathname: `/results/${MISSING_ID}`, search: "" };
fakeFetch.responder = () => ({ status: 404, text: "no such file on the card (No such file or directory); is it mounted? `card status` says" });
results.enter({});
// ---
expect("404: no report yet, Make the report, the last report gone, and its links and base", [el("results-note").textContent.startsWith(`No report yet for ${MISSING_ID}: the board writes one at each experiment's end`),
  el("results-make").hidden, el("results-make").textContent, el("results-links").hidden, el("results-base").hidden, el("results-report").children.length, timers.length],
  [true, false, "Make the report", true, true, 0, 0]);
conn.reset();
fakeFetch.reset();
fakeFetch.responder = () => ({ status: 200, text: JSON.stringify(smallReport) });
el("results-make").fire("click");
// ---
expect("404: Make the report sends report id=<id> alone, then reads the report again", [conn.sent, fakeFetch.asked], [[`report id=${MISSING_ID}`], [`/files/experiments/${MISSING_ID}/results.json`]]);
expect("404: the report made, drawn, the time it took said", [reportFigures().length, el("results-make").hidden, el("results-links").hidden, el("results-message").textContent],
  [7, true, false, "Made in 412 ms."]);
// Step 21: the card held (409): said, and read again every 2 s; at once when the board says the
// report is written; given up after 30 s, Read again offered.
results.leave();
fakeFetch.reset();
fakeFetch.responder = () => ({ status: 409, text: "not while a recording or an experiment runs" });
results.enter({});
// ---
expect("409: the words", el("results-note").textContent,
  "The card is held: an experiment runs, or a recording or a report is being written (the board said: not while a recording or an experiment runs). Reading again every 2 s, for 30 s at most, and as soon as the board says this report is written.");
expect("409: a timer of 2 s, and nothing to press meanwhile, no empty panel", [timers.map((timer) => timer.ms), el("results-controls").hidden, el("results-make").hidden, el("results-read").hidden], [[2000], true, true, true]);
runTimers();
// ---
expect("409: read again when it fires", [fakeFetch.asked.length, timers.length], [2, 1]);
conn.tell("event", parse(`event time_us=5 kind=report text=${MISSING_ID}: results.json written, 4 dwells, in 312 ms; the card's thread kept 7000 bytes of its stack`));
conn.tell("event", parse(`event time_us=6 kind=report text=${RESULTS_ID}: results.json written, 4 dwells, in 312 ms; the card's thread kept 7000 bytes of its stack`));
// ---
expect("409: read at once when the board says this report is written, another's ignored, the timer replaced", [fakeFetch.asked.length, timers.map((timer) => timer.ms)], [3, [2000]]);
var clock = performance.now;
performance.now = () => Date.now() + 31000;
runTimers();
// ---
performance.now = clock;
expect("409: given up after 30 s, no timer left, Read again offered", [fakeFetch.asked.length, timers.length, el("results-read").hidden, el("results-note").textContent.includes("Still so after 30 s: Read again later")],
  [4, 0, false, true]);
fakeFetch.responder = () => ({ status: 200, text: JSON.stringify(smallReport) });
el("results-read").fire("click");
// ---
expect("409: Read again reads it, and draws it", [fakeFetch.asked.length, reportFigures().length, el("results-read").hidden], [5, 7, true]);
// Step 22: a download in the way (503): said, a timer; leaving stops it, and nothing is asked after.
results.leave();
fakeFetch.reset();
fakeFetch.responder = () => ({ status: 503, text: "one download at a time: try again when it ends" });
results.enter({});
// ---
expect("503: the words, a timer", [el("results-note").textContent.startsWith("The board is busy: another download from the card runs"), timers.length], [true, 1]);
results.leave();
expect("left: the timer stopped", timers.length, 0);
conn.tell("event", parse(`event time_us=7 kind=report text=${MISSING_ID}: results.json written, 4 dwells, in 312 ms; the card's thread kept 7000 bytes of its stack`));
runTimers();
// ---
expect("left: nothing asked after leaving", fakeFetch.asked.length, 1);
// Step 23: an earlier firmware's format 1: said, with Make it again, which writes it in this one's;
// then the WebSocket closed: the report drawn all the same, nothing sent; with no report, Make the
// report off and why; an experiment running, the same, and over a report drawn, its file's link
// gone and its base's kept.
conn.reset();
fakeFetch.reset();
fakeFetch.responder = () => ({ status: 200, text: JSON.stringify({ format: "propeller_prober results 1", head: {}, points: {} }) });
results.enter({});
// ---
expect("format 1: said, Make it again offered, nothing drawn",
  [el("results-note").textContent.includes("is in the format \"propeller_prober results 1\", and this page reads \"propeller_prober results 2\": another firmware made it"),
    el("results-make").hidden, el("results-make").textContent, el("results-read").hidden, el("results-report").children.length], [true, false, "Make it again", false, 0]);
fakeFetch.responder = () => ({ status: 200, text: JSON.stringify(smallReport) });
el("results-make").fire("click");
// ---
expect("format 1: Make it again sends report id=<id>, then the report read and drawn", [conn.sent, reportFigures().length, el("results-make").hidden], [[`report id=${MISSING_ID}`], 7, true]);
results.leave();
conn.reset();
conn.open = false;
conn.ready = false;
results.enter({});
// ---
expect("closed: the report drawn all the same, nothing sent, nothing said of a command, its links and its base",
  [reportFigures().length, conn.sent, el("results-held").hidden, el("results-links").hidden, el("results-base").hidden], [7, [], true, false, false]);
results.leave();
fakeFetch.reset();
fakeFetch.responder = () => ({ status: 404, text: "no such file on the card (No such file or directory); is it mounted? `card status` says" });
results.enter({});
// ---
expect("closed: no report: Make the report off, and why", [el("results-make").hidden, el("results-make").disabled, el("results-held").hidden, el("results-held").textContent],
  [false, true, false, "The stand's connection is closed: Make the report waits for it."]);
conn.open = true;
conn.ready = true;
conn.tell("status", parse("status experiment_state=running flags=-"));
expect("an experiment runs: Make the report off, and why", [el("results-make").disabled, el("results-held").textContent], [true, "An experiment runs or waits after a stop: Make the report waits for its end."]);
results.leave();
fakeFetch.reset();
fakeFetch.responder = () => ({ status: 200, text: JSON.stringify(smallReport) });
results.enter({});
// ---
expect("an experiment runs: the report drawn, the file's link gone, its base's kept", [reportFigures().length, el("results-links").hidden, el("results-base").hidden, el("results-controls").hidden],
  [7, true, false, false]);
results.leave();
conn.status = parse("status experiment_state=done flags=-");
// Step 24: an address that names no experiment, or not an id: said, nothing fetched.
fakeFetch.reset();
location = { pathname: "/results/..%2Fconfig.json", search: "" };
results.enter({});
// ---
expect("not an id: said, nothing fetched, no controls", [el("results-note").textContent.startsWith("../config.json is not an experiment's id"), fakeFetch.asked, el("results-controls").hidden], [true, [], true]);
results.leave();
// Step 25: a read still out (fakeFetch.hold): leaving ends it, and its failure is dropped, neither
// said nor waited on; a visit begun at once after reads its own, once; an event during a read reads
// once more after it, not twice.
var resultsBoard = conn.responder;
conn.reset();
fakeFetch.reset();
fakeFetch.responder = () => ({ status: 200, text: JSON.stringify(smallReport) });
fakeFetch.hold = true;
location = { pathname: `/results/${RESULTS_ID}`, search: "" };
results.enter({});
// ---
expect("held: the GET out, said, its 15 s timeout set", [fakeFetch.asked, fakeFetch.waiting(), el("results-note").textContent, timers.map((timer) => timer.ms)],
  [[REPORT_ADDRESS], 1, `Reading experiments/${RESULTS_ID}/results.json ...`, [15000]]);
results.leave();
// ---
expect("held: leaving ends the GET, its failure dropped: no words, no wait, nothing drawn",
  [fakeFetch.waiting(), el("results-note").textContent, timers.length, el("results-report").children.length], [0, `Reading experiments/${RESULTS_ID}/results.json ...`, 0, 0]);
conn.reset();
fakeFetch.reset();
fakeFetch.hold = true;
results.enter({});
results.leave();
location = { pathname: `/results/${MISSING_ID}`, search: "" };
results.enter({});
// ---
expect("held: a visit begun while the last one's GET ends reads its own, once, and asks the board nothing", [fakeFetch.asked, fakeFetch.waiting(), conn.sent],
  [[REPORT_ADDRESS, `/files/experiments/${MISSING_ID}/results.json`], 1, []]);
fakeFetch.release(1);
// ---
expect("held: its answer drawn under its own title", [el("results-title").textContent, reportFigures().length, fakeFetch.asked.length], [`Results: ${MISSING_ID}`, 7, 2]);
fakeFetch.reset();
fakeFetch.hold = true;
conn.tell("event", parse(reportEvent(MISSING_ID)));
conn.tell("event", parse(reportEvent(MISSING_ID)));
// ---
expect("held: two events: one read now, one more after it", [fakeFetch.asked.length, fakeFetch.waiting()], [1, 1]);
fakeFetch.release(0);
// ---
expect("held: the one more once the first is in", [fakeFetch.asked.length, fakeFetch.waiting()], [2, 1]);
fakeFetch.release(1);
// ---
expect("held: then nothing more", [fakeFetch.asked.length, fakeFetch.waiting(), timers.length], [2, 0, 0]);
// Make the report in the board's own order: `ok report` to the client that asked, then the event to
// every client a frame later. One read, on the event; a 2 s timer reads should no event come.
results.leave();
conn.reset();
fakeFetch.reset();
fakeFetch.responder = () => ({ status: 404, text: "no such file on the card (No such file or directory); is it mounted? `card status` says" });
results.enter({});
// ---
conn.reset();
fakeFetch.reset();
fakeFetch.hold = true;
fakeFetch.responder = () => ({ status: 200, text: JSON.stringify(smallReport) });
conn.responder = (line) => (line.startsWith("report id=") ? { reply: `ok report id=${MISSING_ID} duration_ms=300` } : resultsBoard(line));
el("results-make").fire("click");
// ---
expect("made, the board's order: answered, nothing read yet, a 2 s timer in case no event comes", [conn.sent, fakeFetch.asked.length, timers.map((timer) => timer.ms), el("results-message").textContent],
  [[`report id=${MISSING_ID}`], 0, [2000], "Made in 300 ms."]);
conn.tell("event", parse(reportEvent(MISSING_ID)));
// ---
expect("made, the board's order: the event reads it, the timer gone", [fakeFetch.asked.length, fakeFetch.waiting(), timers.map((timer) => timer.ms)], [1, 1, [15000]]);
fakeFetch.release(0);
// ---
expect("made, the board's order: read once, drawn", [fakeFetch.asked.length, fakeFetch.waiting(), timers.length, reportFigures().length], [1, 0, 0, 7]);
results.leave();
conn.reset();
fakeFetch.reset();
fakeFetch.responder = () => ({ status: 404, text: "no such file on the card (No such file or directory); is it mounted? `card status` says" });
results.enter({});
// ---
conn.reset();
fakeFetch.reset();
fakeFetch.responder = () => ({ status: 200, text: JSON.stringify(smallReport) });
el("results-make").fire("click");
// ---
expect("made, no event: nothing read until the timer", [conn.sent, fakeFetch.asked.length, timers.map((timer) => timer.ms)], [[`report id=${MISSING_ID}`], 0, [2000]]);
runTimersOf(2000);
// ---
expect("made, no event: the timer reads it", [fakeFetch.asked.length, reportFigures().length], [1, 7]);
conn.responder = resultsBoard;
results.leave();
// Step 26: a GET with no answer: given up after 15 s, said, and asked again as one that failed.
conn.reset();
fakeFetch.reset();
fakeFetch.hold = true;
location = { pathname: `/results/${RESULTS_ID}`, search: "" };
results.enter({});
// ---
runTimersOf(15000);
// ---
expect("hung: given up after 15 s, said, asked again in 2 s", [fakeFetch.waiting(), el("results-note").textContent.startsWith("The board did not answer (none came in 15 s)."), timers.map((timer) => timer.ms)],
  [0, true, [2000]]);
fakeFetch.hold = false;
runTimersOf(2000);
// ---
expect("hung: the next read draws it", [fakeFetch.asked.length, reportFigures().length, el("results-note").hidden], [2, 7, true]);
results.leave();
// Step 27: the report drawn, then gone from the card, its experiment deleted or the card ejected:
// kept while it is read again, then gone with the file and its base's link, never left under "No
// report yet".
fakeFetch.reset();
fakeFetch.hold = true;
fakeFetch.responder = () => ({ status: 404, text: "no such file on the card (No such file or directory); is it mounted? `card status` says" });
results.enter({});
// ---
var keptWhileReading = el("results-report").children.length;
fakeFetch.release(0);
// ---
expect("gone: the drawing kept while read again, then gone with the file, Make the report offered",
  [keptWhileReading, el("results-report").children.length, el("results-note").textContent.startsWith(`No report yet for ${RESULTS_ID}`), el("results-make").hidden, el("results-links").hidden,
    el("results-base").hidden], [4, 0, true, false, true, true]);
results.leave();
// Step 28: Results opened as a run ends, while the board still closes it: the card held (409); once
// the card is given back, the report drawn; nothing asked of the board throughout.
var closing = true;
var CLOSED_ID = "2026-12-08_0900_p10";
fakeFetch.responder = () => (closing ? { status: 409, text: "not while a recording or an experiment runs" } : { status: 200, text: JSON.stringify(smallReport) });
conn.reset();
fakeFetch.reset();
results.enter({});
// ---
expect("closing: the card held, a wait", [conn.sent, fakeFetch.asked.length, el("results-note").textContent.startsWith("The card is held"), timers.map((timer) => timer.ms)],
  [[], 1, true, [2000]]);
closing = false;
runTimersOf(2000);
// ---
expect("closing: the card given back, the report drawn", [fakeFetch.asked.length, reportFigures().length, conn.sent], [2, 7, []]);
results.leave();
// Then this report while another experiment runs: given up after 30 s; the run's end reads it, as no
// event comes for another experiment's report than the run's.
closing = true;
conn.reset();
fakeFetch.reset();
conn.status = parse(`status experiment_state=running experiment=${CLOSED_ID} flags=-`);
results.enter({});
// ---
performance.now = () => Date.now() + 31000;
runTimersOf(2000);
// ---
performance.now = clock;
expect("another runs: given up after 30 s, Read again offered", [fakeFetch.asked.length, timers.length, el("results-read").hidden], [2, 0, false]);
closing = false;
conn.reset();
fakeFetch.reset();
conn.tell("status", parse(`status experiment_state=done experiment=${CLOSED_ID} flags=-`));
// ---
expect("another runs: its end reads the report, drawn with its links", [conn.sent, fakeFetch.asked.length, el("results-read").hidden, el("results-links").hidden, reportFigures().length],
  [[], 1, true, false, 7]);
conn.reset();
fakeFetch.reset();
conn.tell("status", parse(`status experiment_state=done experiment=${CLOSED_ID} flags=-`));
conn.tell("status", parse("status experiment_state=idle flags=-"));
// ---
expect("another runs: the status lines after its end ask nothing more", [conn.sent, fakeFetch.asked.length], [[], 0]);
// A run's end under a report drawn reads nothing again: only a read that waited on the card is.
conn.tell("status", parse(`status experiment_state=running experiment=${CLOSED_ID} flags=-`));
conn.tell("status", parse(`status experiment_state=done experiment=${CLOSED_ID} flags=-`));
// ---
expect("a run ends under a drawn report: nothing asked, nothing read, nothing waits", [conn.sent, fakeFetch.asked.length, timers.length], [[], 0, 0]);
results.leave();
fakeFetch.responder = () => ({ status: 200, text: JSON.stringify(smallReport) });
// Step 29: Make the report cut off by a close: said so; the report read once the page has joined
// again, as the board may have written it.
conn.reset();
fakeFetch.reset();
location = { pathname: `/results/${MISSING_ID}`, search: "" };
fakeFetch.responder = () => ({ status: 404, text: "no such file on the card (No such file or directory); is it mounted? `card status` says" });
conn.responder = (line) => (line.startsWith("report id=") ? { cut: true } : resultsBoard(line));
results.enter({});
// ---
el("results-make").fire("click");
// ---
expect("cut off: said, nothing read meanwhile", [conn.sent, el("results-message").textContent, el("results-read").hidden, fakeFetch.asked.length],
  [[`report id=${MISSING_ID}`], "No answer: the connection closed first, and the report may have been made: it is read again once the page has joined again.", true, 1]);
conn.reset();
fakeFetch.responder = () => ({ status: 200, text: JSON.stringify(smallReport) });
conn.tell("closed");
conn.tell("opened");
conn.tell("ready", { protocol: "-", restarted: false, protocolAgrees: true, refused: [] });
// ---
expect("cut off: joined again, the report read, and drawn", [conn.sent, fakeFetch.asked.length, reportFigures().length, el("results-make").hidden], [[], 2, 7, true]);
conn.responder = resultsBoard;
results.leave();
// Step 30: Experiments at a run's end: the status says done at once, while the board still closes
// the run and refuses the list; asked again each second until it answers, the run's row then done
// with its Results.
var experimentsView = module_experiments;
var runListing = (state, report) => [...listed, `item experiment id=${CLOSED_ID} kind=propeller state=${state} name=p10 propeller=p10 base=- dry_run=no report=${report}`];
var listing = runListing("running", "no");
closing = false;
conn.reset();
conn.status = parse("status experiment_state=idle flags=-");
conn.responder = (line) => {
  if (line === "card status") {
    return { reply: "ok card status mounted=yes free_mb=100 total_mb=1000" };
  }
  if (line === "experiment list") {
    return closing ? { reply: "error experiment code=experiment_running text=an experiment runs or waits: this waits for its end" } : { lines: listing, reply: `ok experiment list count=${listing.length}` };
  }
  return { reply: `error ${line.split(" ")[0]} code=unknown_command text=?` };
};
location = { pathname: "/experiments", search: "" };
experimentsView.enter({});
// ---
var experimentRows = () => el("experiments-rows").children.filter((row) => row.className !== "details");
conn.tell("status", parse(`status experiment_state=running experiment=${CLOSED_ID} flags=-`));
closing = true;
conn.reset();
conn.tell("status", parse(`status experiment_state=done experiment=${CLOSED_ID} flags=-`));
// ---
expect("experiments closing: the list refused, said, asked again in a second",
  [conn.sent, el("experiments-note").textContent, timers.map((timer) => timer.ms), experimentRows()[0].children[4].textContent],
  [["card status", "experiment list"], "An experiment holds the card, or the board is still closing one that ended: the list is read again in a second.", [1000], "running"]);
closing = false;
listing = runListing("done", "yes");
runTimersOf(1000);
// ---
expect("experiments closing: closed, the list read, the run's row done, with its Results",
  [conn.sent.slice(2), experimentRows()[0].children[4].textContent, experimentRows()[0].children[7].children[0].textContent, timers.length], [["card status", "experiment list"], "done", "Results", 0]);
experimentsView.leave();
// ---
// Step 31: Settings' Sensors panel: nothing asked while it is shut; opened, `sensor command=get`
// at once and then every 3 s, never a second while the first is unanswered; the room's temperature
// and the three sensors' own side by side, the line saying why they differ and which the
// experiments take, and a row a part with what it is, its readings in words, their age and the
// part's state, a failed part's words under its readings; shut, or the view left, nothing asked;
// back with the panel open, asked again; in an experiment, running or waiting, nothing asked, the
// last readings kept, greyed, their ages counted on; a refusal said the same way; a firmware
// without the command said so; the contents' link opens the panel.
conn.reset();
conn.status = parse("status experiment_state=idle flags=-");
var sensorLines = [
  "item sensor name=ina226 state=running age_ms=12 bus_mv=9013.75 current_ma=12.50",
  "item sensor name=bmp280 state=running age_ms=611 pressure_pa=101234.5 temperature_c=27.41",
  "item sensor name=sht45 state=running age_ms=431 temperature_c=28.06 humidity_percent=41.20 offset_c=-3.00 room_temperature_c=25.06 room_humidity_percent=49.16",
  "item sensor name=aht20 state=idle age_ms=95 temperature_c=29.10 humidity_percent=38.20",
  "item sensor name=hx711 state=absent age_ms=- raw_counts=- load_g=- thrust_g=- text=no count since boot",
  "item sensor name=qmi8658c state=failed age_ms=- x_g=- y_g=- z_g=- vibration_mg=- text=not answering at 0x6B or 0x6A",
];
var sensorAnswer = { lines: sensorLines, reply: `ok sensor command=get count=${sensorLines.length}` };
conn.responder = (line) => (line === "sensor command=get" ? sensorAnswer : settingsResponder(line));
var sensorsPanel = el("settings-sensors");
var sensorAsks = () => conn.sent.filter((line) => line.startsWith("sensor"));
var sensorIntervals = () => intervals.filter((interval) => interval.ms === 3000).length;
var setPanel = (open) => {
  sensorsPanel.open = open;
  sensorsPanel.fire("toggle");
};
var boxTexts = () => ["sensors-room", "sensors-room-age", "sensors-sht45", "sensors-sht45-age", "sensors-bmp280", "sensors-bmp280-age", "sensors-aht20", "sensors-aht20-age"].map((id) => el(id).textContent);
var rowCells = () => el("sensors-rows").children.map((row) => [row.className, row.children.map((cell) => cell.textContent)]);
var ageCells = () => el("sensors-rows").children.map((row) => row.children[2].textContent);
// The status's writes counted: a `role="status"` region is read out at each write.
var statusWrites = 0;
var textProperty = Object.getOwnPropertyDescriptor(FakeElement.prototype, "textContent");
Object.defineProperty(el("sensors-status"), "textContent", { configurable: true,
  get() { return textProperty.get.call(this); },
  set(text) { statusWrites += 1; textProperty.set.call(this, text); } });
// A clock of the step's own for `performance.now()`, put back at the step's end.
var realNow = performance.now;
var clockMs = 1000000;
performance.now = () => clockMs;
settings.enter({});
// ---
expect("sensors: nothing asked, and no interval set, while the panel is shut", [sensorAsks(), sensorIntervals(), el("sensors-table").hidden], [[], 0, true]);
setPanel(true);
// ---
expect("sensors: opened, every part asked at once, and one 3 s interval set", [sensorAsks(), sensorIntervals()], [["sensor command=get"], 1]);
expect("sensors: the answer counted", el("sensors-status").textContent, "6 parts, as the board last read them.");
expect("sensors: the room's temperature, the part it came from, then the three sensors' own side by side, each with its age", boxTexts(),
  ["25.06 °C", "the SHT45's, 431 ms old", "28.06 °C", "431 ms old", "27.41 °C", "611 ms old", "29.10 °C", "95 ms old"]);
expect("sensors: the line saying why the three differ and which the experiments take, its member name breakable",
  [el("sensors-room-note").textContent, el("sensors-room-note").children[1].tagName, el("sensors-room-note").children[1].children.filter((child) => typeof child !== "string").length],
  ["Each reads the air where it stands: the BMP280 and the AHT20 share one module under the display's stand, the SHT45 stands in its slot beside the perfboard, and the electronics warm each differently, so the three differ and none is the room's. The experiments take the SHT45's plus calibration.room_temperature_offset_c (now -3.00 °C), found against a reference thermometer.",
    "CODE", 5]);
expect("sensors: a row a part, its name and what it is, its readings in words, their age and its state; an absent or failed one marked, its words under its readings",
  [el("sensors-table").hidden, rowCells()],
  [false, [
    ["", ["ina226the supply's current", "bus 9013.75 mV, current 12.50 mA", "12 ms", "running"]],
    ["", ["bmp280the room's pressure, and its temperature without the SHT45", "pressure 101234.5 Pa, temperature 27.41 °C", "611 ms", "running"]],
    ["", ["sht45the room's temperature and humidity", "own temperature 28.06 °C, own humidity 41.20 %, offset -3.00 °C, room temperature 25.06 °C, room humidity 49.16 %", "431 ms", "running"]],
    ["", ["aht20the air under the display", "temperature 29.10 °C, humidity 38.20 %", "95 ms", "idle"]],
    ["refused", ["hx711the load cell", "-no count since boot", "-", "absent"]],
    ["refused", ["qmi8658cthe vibration", "-not answering at 0x6B or 0x6A", "-", "failed"]],
  ]]);
expect("sensors: the age and the state cells labelled for a phone's stacked rows, the readings not greyed",
  [el("sensors-rows").children[0].children.map((cell) => [cell.className, cell.dataset.label === undefined ? null : cell.dataset.label]), el("sensors-table").classList.contains("stale")],
  [[["", null], ["", null], ["sensor-age", "Age"], ["sensor-state", "State"]], false]);
conn.reset();
clockMs += 3000;
statusWrites = 0;
runIntervalsOf(3000);
runIntervalsOf(3000);
// ---
expect("sensors: a tick asks again; a second tick while that answer is still out asks nothing", sensorAsks(), ["sensor command=get"]);
expect("sensors: the same words not written again, so a screen reader is not told them anew", [el("sensors-status").textContent, statusWrites], ["6 parts, as the board last read them.", 0]);
conn.reset();
setPanel(false);
runIntervalsOf(3000);
// ---
expect("sensors: shut: the interval cleared, nothing asked", [sensorIntervals(), sensorAsks()], [0, []]);
// Opened again, its answer of two parts held until after the view is left: dropped then.
sensorAnswer = { lines: sensorLines.slice(0, 2), reply: "ok sensor command=get count=2" };
setPanel(true);
conn.reset();
settings.leave();
runIntervalsOf(3000);
// ---
expect("sensors: the view left with the panel open: the interval cleared, nothing asked, an answer that came after leaving dropped",
  [sensorIntervals(), sensorAsks(), el("sensors-status").textContent, el("sensors-rows").children.length], [0, [], "6 parts, as the board last read them.", 6]);
sensorAnswer = { lines: sensorLines, reply: `ok sensor command=get count=${sensorLines.length}` };
settings.enter({});
// ---
expect("sensors: back with the panel still open: asked at once, the interval set again", [sensorAsks(), sensorIntervals()], [["sensor command=get"], 1]);
conn.reset();
conn.tell("status", parse("status experiment_state=running flags=-"));
clockMs += 125000;
runIntervalsOf(3000);
// ---
expect("sensors: an experiment runs: a tick asks nothing, and says why", [sensorAsks(), el("sensors-status").textContent],
  [[], "Paused while an experiment runs: each ask would be a row of its events.csv. The Run view shows the run's readings. Below, in grey, the last readings the board gave, their ages counted on from then."]);
expect("sensors: paused, the last readings kept, greyed, each age counted on from its answer, none in milliseconds",
  [boxTexts(), ageCells(), el("sensors-table").classList.contains("stale"), el("sensors-trio").classList.contains("stale")],
  [["25.06 °C", "the SHT45's, 2 min 5 s old", "28.06 °C", "2 min 5 s old", "27.41 °C", "2 min 6 s old", "29.10 °C", "2 min 5 s old"], ["2 min 5 s", "2 min 6 s", "2 min 5 s", "2 min 5 s", "-", "-"], true, true]);
conn.tell("status", parse("status experiment_state=waiting flags=-"));
runIntervalsOf(3000);
// ---
expect("sensors: waiting after a stop: still nothing asked", sensorAsks(), []);
conn.tell("status", parse("status experiment_state=done flags=-"));
runIntervalsOf(3000);
// ---
expect("sensors: the run over: asked again, the readings fresh, no longer greyed",
  [sensorAsks(), el("sensors-sht45-age").textContent, el("sensors-table").classList.contains("stale"), el("sensors-status").textContent],
  [["sensor command=get"], "431 ms old", false, "6 parts, as the board last read them."]);
conn.reset();
sensorAnswer = { reply: "error sensor code=busy text=the AHT20 is not read now: a zero or an average runs" };
clockMs += 6000;
runIntervalsOf(3000);
// ---
expect("sensors: a refusal's words, the last readings kept, greyed and aged",
  [sensorAsks(), el("sensors-status").textContent, el("sensors-sht45-age").textContent, el("sensors-table").classList.contains("stale")],
  [["sensor command=get"], "Not read. Refused, busy: the AHT20 is not read now: a zero or an average runs. Below, in grey, the last readings the board gave, their ages counted on from then.", "6.4 s old", true]);
sensorAnswer = { reply: "error sensor code=unknown_command text=no such command in this firmware" };
runIntervalsOf(3000);
// ---
expect("sensors: a firmware without the command, said so",
  el("sensors-status").textContent.startsWith("This firmware has no sensor command: get room_temperature_c in the console below gives the room's temperature."), true);
// Firmware 0.5's answer with the SHT45 silent: the BMP280's made the room's is the room's, said so in
// its box and in the line, its own and its offset in its row as the SHT45's are; the AHT20's too,
// never the room's.
var silentLines = [
  "item sensor name=bmp280 state=running age_ms=611 pressure_pa=101234.5 temperature_c=28.23 offset_c=-3.00 room_temperature_c=25.23 room=yes",
  "item sensor name=sht45 state=failed age_ms=- temperature_c=- humidity_percent=- offset_c=-3.00 room_temperature_c=- room_humidity_percent=- room=no text=SHT45 at 0x44 not answering: ESP_ERR_TIMEOUT",
  "item sensor name=aht20 state=idle age_ms=95 temperature_c=29.10 humidity_percent=38.20 offset_c=0.00 room_temperature_c=29.10 room_humidity_percent=38.20",
];
sensorAnswer = { lines: silentLines, reply: `ok sensor command=get count=${silentLines.length}` };
runIntervalsOf(3000);
// ---
expect("sensors: the SHT45 silent: the room's the BMP280's, named in its box; the SHT45's own none", boxTexts(),
  ["25.23 °C", "the BMP280's, 611 ms old", "-", "", "28.23 °C", "611 ms old", "29.10 °C", "95 ms old"]);
expect("sensors: the line names the BMP280's offset as the one in use, and no humidity", el("sensors-room-note").textContent,
  "Each reads the air where it stands: the BMP280 and the AHT20 share one module under the display's stand, the SHT45 stands in its slot beside the perfboard, and the electronics warm each differently, so the three differ and none is the room's. The SHT45 does not answer now, so the experiments have no humidity and take the BMP280's plus calibration.bmp280_temperature_offset_c (now -3.00 °C), found against a reference thermometer.");
// The BMP280's member breakable as the SHT45's is: a <code> holding the name, a <wbr> after each
// dot and underscore, so that a phone breaks the 39 letters there.
// The note's first <code>, or null where the name was left as text: an expectation that fails
// then, rather than a step that throws.
var bmp280Code = el("sensors-room-note").children.find((child) => typeof child !== "string" && child.tagName === "CODE") || null;
expect("sensors: the BMP280's member name breakable at its dots and underscores",
  bmp280Code === null ? null : [bmp280Code.textContent, bmp280Code.children.filter((child) => typeof child !== "string").map((child) => child.tagName)],
  ["calibration.bmp280_temperature_offset_c", ["WBR", "WBR", "WBR", "WBR", "WBR"]]);
expect("sensors: the BMP280's and the AHT20's rows read as the SHT45's: own, offset, room", rowCells().map((row) => row[1].slice(0, 2)), [
  ["bmp280the room's pressure, and its temperature without the SHT45", "pressure 101234.5 Pa, own temperature 28.23 °C, offset -3.00 °C, room temperature 25.23 °C"],
  ["sht45the room's temperature and humidity", "offset -3.00 °CSHT45 at 0x44 not answering: ESP_ERR_TIMEOUT"],
  ["aht20the air under the display", "own temperature 29.10 °C, own humidity 38.20 %, offset 0.00 °C, room temperature 29.10 °C, room humidity 38.20 %"],
]);
setPanel(false);
conn.reset();
el("settings-sensors-link").fire("click");
sensorsPanel.fire("toggle");
// ---
expect("sensors: the contents' link opens the panel, which then asks", [sensorsPanel.open, sensorAsks()], [true, ["sensor command=get"]]);
setPanel(false);
settings.leave();
performance.now = realNow;
conn.responder = settingsResponder;
// ---
// Step 32: Settings' self-test: a problem's row marked and its words; a well part's reading, not
// marked; no "No problem found" beside a problem; with none, the board's count.
conn.reset();
var probeAnswer = { lines: [
  "item probe part=aht20 problem=yes temperature_c=61.20 humidity_percent=12.00 text=temperature 61.2 C, outside -10 to 60 C",
  "item probe part=sht45 problem=no temperature_c=28.06 humidity_percent=41.20 text=well",
], reply: "ok probe problems=1" };
conn.responder = (line) => (line === "probe" ? probeAnswer : settingsResponder(line));
settings.enter({});
el("probe-run").fire("click");
// ---
var probeRowsShown = () => el("probe-list").children.map((row) => [row.className, row.textContent]);
expect("probe: the problem marked, the well part's reading not, and no 'No problem found' beside a problem", probeRowsShown(), [
  ["refused", "aht20: temperature 61.2 C, outside -10 to 60 C (temperature 61.20 °C, humidity 12.00 %)"],
  ["", "sht45: well (temperature 28.06 °C, humidity 41.20 %)"],
]);
probeAnswer = { lines: ["item probe part=sht45 problem=no temperature_c=28.06 humidity_percent=41.20 text=well"], reply: "ok probe problems=0" };
el("probe-run").fire("click");
// ---
expect("probe: none a problem: the well part's reading, then the board's count", probeRowsShown(), [
  ["", "sht45: well (temperature 28.06 °C, humidity 41.20 %)"],
  ["", "No problem found (the board counted 0)."],
]);
probeAnswer = { reply: "error probe code=busy text=a probe is running" };
el("probe-run").fire("click");
// ---
expect("probe: a refusal, its words, marked", probeRowsShown(), [["refused", "Refused, busy: a probe is running"]]);
settings.leave();
conn.responder = settingsResponder;
