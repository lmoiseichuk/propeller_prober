// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
// What a browser has and a bare JavaScriptCore does not, as little as the pages' scripts need.
const timers = [];
let timerCount = 0;
function setTimeout(action, ms) { timerCount += 1; timers.push({ id: timerCount, action, ms }); return timerCount; }
function clearTimeout(id) { const index = timers.findIndex((timer) => timer.id === id); if (index >= 0) { timers.splice(index, 1); } }
// Intervals kept apart from the timeouts, each with its period: none ever runs by itself, nor in
// runTimers, so that a view's periodic work happens only where a step asks for it
// (runIntervalsOf), and a step can see which a view has set and cleared.
const intervals = [];
function setInterval(action, ms) { timerCount += 1; intervals.push({ id: timerCount, action, ms }); return timerCount; }
function clearInterval(id) { const index = intervals.findIndex((interval) => interval.id === id); if (index >= 0) { intervals.splice(index, 1); } }
// One tick of every interval of one period, in the order they were set; each stays set.
function runIntervalsOf(ms) { for (const interval of intervals.filter((one) => one.ms === ms)) { interval.action(); } }
function runTimers() { while (timers.length > 0) { const timer = timers.shift(); timer.action(); } }
const performance = { now: () => Date.now() };
// The timers of one delay alone, in the order they were set, others left: a step that keeps a
// fetch out (fakeFetch.hold) fires a view's 2 s retry without its 15 s read timeout.
function runTimersOf(ms) {
  for (const timer of timers.filter((one) => one.ms === ms)) {
    clearTimeout(timer.id);
    timer.action();
  }
}
// An AbortController as a browser's: abort() marks its signal aborted and tells the signal's
// "abort" listeners, once.
class AbortController {
  constructor() {
    const listeners = [];
    this.signal = { aborted: false, addEventListener(type, action) { if (type === "abort") { listeners.push(action); } } };
    this.listeners = listeners;
  }
  abort() {
    if (this.signal.aborted) { return; }
    this.signal.aborted = true;
    for (const action of this.listeners) { action(); }
  }
}
class URLSearchParams {
  constructor(search) {
    this.values = new Map();
    for (const part of String(search).replace(/^\?/, "").split("&")) {
      if (part === "") { continue; }
      const equals = part.indexOf("=");
      const key = decodeURIComponent(equals < 0 ? part : part.slice(0, equals));
      const value = equals < 0 ? "" : decodeURIComponent(part.slice(equals + 1).replace(/\+/g, " "));
      if (!this.values.has(key)) { this.values.set(key, value); }
    }
  }
  get(key) { return this.values.has(key) ? this.values.get(key) : null; }
}
class FakeClassList {
  constructor() { this.names = new Set(); }
  add(...names) { for (const name of names) { this.names.add(name); } }
  remove(...names) { for (const name of names) { this.names.delete(name); } }
  toggle(name, force) { const on = force === undefined ? !this.names.has(name) : Boolean(force); if (on) { this.names.add(name); } else { this.names.delete(name); } return on; }
  contains(name) { return this.names.has(name); }
}
class FakeElement {
  constructor(tag, id) {
    this.tagName = String(tag).toUpperCase(); this.id = id || ""; this.children = []; this.ownText = "";
    this.hidden = false; this.disabled = false; this.checked = false; this.value = ""; this.attributes = new Map();
    this.classList = new FakeClassList(); this.style = {}; this.listeners = new Map(); this.dataset = {}; this.colSpan = 1;
  }
  get className() { return [...this.classList.names].join(" "); }
  set className(text) { this.classList = new FakeClassList(); for (const name of String(text).split(" ")) { if (name !== "") { this.classList.add(name); } } }
  get textContent() { return this.ownText + this.children.map((child) => (typeof child === "string" ? child : child.textContent)).join(""); }
  set textContent(text) { this.children = []; this.ownText = String(text); }
  append(...items) { for (const item of items) { this.children.push(item); } }
  prepend(...items) { this.children.unshift(...items); }
  replaceChildren(...items) { this.ownText = ""; this.children = [...items]; }
  setAttribute(name, value) { this.attributes.set(name, String(value)); if (name === "class") { this.className = value; } }
  getAttribute(name) { return this.attributes.has(name) ? this.attributes.get(name) : null; }
  hasAttribute(name) { return this.attributes.has(name); }
  removeAttribute(name) { this.attributes.delete(name); }
  addEventListener(type, action) { if (!this.listeners.has(type)) { this.listeners.set(type, []); } this.listeners.get(type).push(action); }
  fire(type, event) { for (const action of this.listeners.get(type) || []) { action(event || { key: "", preventDefault() {} }); } }
  get href() { return this.getAttribute("href") || ""; }
  set href(value) { this.setAttribute("href", value); }
  focus() {}
}
const elementsById = new Map();
const document = {
  getElementById: (id) => (elementsById.has(id) ? elementsById.get(id) : null),
  createElement: (tag) => new FakeElement(tag),
  createElementNS: (space, tag) => new FakeElement(tag),
  querySelectorAll: () => [],
};
const window = { addEventListener() {} };
// The page's address, which a step sets to the one a view reads: a `var`, so that a step may also
// give it anew with a `var` of its own.
var location = { pathname: "/", search: "" };
function makeElements(list) {
  for (const [tag, id, hidden] of list) { const made = new FakeElement(tag, id); made.hidden = hidden; elementsById.set(id, made); }
}
