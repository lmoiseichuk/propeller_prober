// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
// A scripted stand in place of connection.js: `responder(line)` gives { lines, reply } for each
// command; `lines` reach the listeners (or the reply's items) before the reply, as on the wire; or
// { cut: true } for a command sent and cut off by a close, which connection.js answers no_answer.
const fakeConnection = {
  listeners: new Map(), sent: [], responder: null, status: null, open: true, ready: true,
  reset() { this.sent.length = 0; },
  on(name, action) { if (!this.listeners.has(name)) { this.listeners.set(name, new Set()); } this.listeners.get(name).add(action); return () => this.listeners.get(name).delete(action); },
  tell(name, value) { if (name === "status") { this.status = value; } for (const action of [...(this.listeners.get(name) || [])]) { action(value); } },
  isOpen() { return this.open; },
  isReady() { return this.ready; },
  lastStatus() { return this.status; },
  ask(line) {
    this.sent.push(line);
    if (!this.open) { return Promise.resolve({ command: line, ok: false, line: null, code: "not_connected", text: "the stand is not connected", items: [] }); }
    const answer = this.responder(line);
    if (answer.cut === true) { return Promise.resolve({ command: line, ok: false, line: null, code: "no_answer", text: "the connection closed before the answer came, and the command may have acted", items: [] }); }
    const items = [];
    for (const text of answer.lines || []) {
      const parsed = module_lines.parseLine(text);
      if (["item", "check", "file_data", "file_end"].includes(parsed.name)) { items.push(parsed); } else { this.tell(parsed.name, parsed); }
    }
    const reply = module_lines.parseLine(answer.reply);
    const ok = reply.name === "ok";
    return Promise.resolve({ command: line, ok, line: reply, code: ok ? null : module_lines.shown(reply, "code"), text: ok ? null : module_lines.shown(reply, "text"), items });
  },
  askCommand(words, fields = []) {
    const built = module_lines.buildCommand(words, fields);
    return built.line === null ? Promise.resolve({ command: words.join(" "), ok: false, line: null, code: "not_sent", text: built.refusal, items: [] }) : this.ask(built.line);
  },
};
// A scripted `fetch` in place of the browser's: `fakeFetch.responder(address)` gives { status, text }
// for the board's answer, or { fails: "words" } for a fetch that reaches nothing, as the browser's
// then fails; each address asked is kept in `fakeFetch.asked`, in order. With `fakeFetch.hold`
// set, each GET stays out, in `fakeFetch.held`, until a step calls `fakeFetch.release(index)`,
// which answers it as the responder does then: a read still out across a leaving, an event or a
// second read. A GET whose request is aborted fails at once, as the browser's does; `reset` ends
// the holding.
function fetchAnswer(answer) {
  if (answer.fails !== undefined) {
    return Promise.reject(new TypeError(answer.fails));
  }
  return Promise.resolve({ status: answer.status, ok: answer.status >= 200 && answer.status < 300, text: () => Promise.resolve(answer.text) });
}
function fakeFetch(address, options) {
  fakeFetch.asked.push(address);
  const signal = options === undefined ? undefined : options.signal;
  if (signal !== undefined && signal.aborted) {
    return Promise.reject(new Error("The operation was aborted."));
  }
  if (!fakeFetch.hold) {
    return fetchAnswer(fakeFetch.responder(address, options));
  }
  return new Promise((resolve, reject) => {
    const out = { address, options, settled: false, resolve, reject };
    fakeFetch.held.push(out);
    if (signal !== undefined) {
      signal.addEventListener("abort", () => { if (!out.settled) { out.settled = true; reject(new Error("The operation was aborted.")); } });
    }
  });
}
fakeFetch.asked = [];
fakeFetch.held = [];
fakeFetch.hold = false;
fakeFetch.responder = () => ({ fails: "no responder" });
fakeFetch.release = (index) => {
  const out = fakeFetch.held[index];
  if (!out.settled) {
    out.settled = true;
    fetchAnswer(fakeFetch.responder(out.address, out.options)).then(out.resolve, out.reject);
  }
};
fakeFetch.waiting = () => fakeFetch.held.filter((out) => !out.settled).length;
fakeFetch.reset = () => { fakeFetch.asked.length = 0; fakeFetch.held.length = 0; fakeFetch.hold = false; };
var fetch = fakeFetch;
const checks = [];
function expect(name, actual, expected) {
  const same = JSON.stringify(actual) === JSON.stringify(expected);
  checks.push(same ? `pass ${name}` : `FAIL ${name}: expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`);
}
const el = (id) => document.getElementById(id);
const parse = (text) => module_lines.parseLine(text);
const shownOnes = (ids) => ids.filter((id) => !el(id).hidden);
