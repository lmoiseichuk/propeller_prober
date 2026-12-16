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
    return { reply: `ok experiment draft kind=propeller direction=normal start_rpm=3000 top_rpm=14000 step_up_rpm=1000 step_down_rpm=1000 down_offset_rpm=- dwell_s=10 sweeps=1 base=${BASE_ID} name=p08a room_temperature_c=- propeller=p08a diameter_mm=100 blades=2 mass_g=- material=PLA layer_strength_mpa=- density_g_cm3=- dry_run=no points_from=${BASE_ID} description=-` };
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
setup.leave();
