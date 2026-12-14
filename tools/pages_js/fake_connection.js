// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
// A scripted stand in place of connection.js: `responder(line)` gives { lines, reply } for each
// command; `lines` reach the listeners (or the reply's items) before the reply, as on the wire.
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
const checks = [];
function expect(name, actual, expected) {
  const same = JSON.stringify(actual) === JSON.stringify(expected);
  checks.push(same ? `pass ${name}` : `FAIL ${name}: expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`);
}
const el = (id) => document.getElementById(id);
const parse = (text) => module_lines.parseLine(text);
const shownOnes = (ids) => ids.filter((id) => !el(id).hidden);
