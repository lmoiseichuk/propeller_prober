// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//
// charts.js: the pages' own charts, drawn as SVG (doc/protocol.md, "The pages" and "The report"):
// the Run view's three small charts of the points so far, and the report's, which report.js draws
// from results.json. No chart library: each chart is a `<figure class="chart">`, its caption the
// title and its second child the `<svg>`, every element made with createElement or
// createElementNS and every text set as text, never as HTML. It imports lines.js alone and asks
// the page for nothing, so that report.html, one page that opens offline, can carry it. The look
// is report.css's, the colours tokens.css's.

import { groupDigits } from "./lines.js";

/** An axis's steps, smallest first: 1, 2 and 5 times a power of ten, written out so that every
 *  browser gets the same doubles. */
export const STEPS = [0.001, 0.002, 0.005, 0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1, 2, 5, 10, 20, 50, 100, 200, 500, 1000, 2000, 5000, 10000, 20000, 50000, 100000];
/** The palette's slots, tokens.css's --series-1 to --series-8: sweep n takes slot n, and the
 *  sweeps past the eighth share one muted colour, as the host analyzer's report draws them. */
export const SERIES_SLOTS = 8;

const SVG = "http://www.w3.org/2000/svg";
/** A chart's box in its own units, and the room its tick labels take on the left and below. */
const WIDTH = 300;
const HEIGHT = 160;
const LEFT = 46;
const RIGHT = 22;
const TOP = 8;
const BOTTOM = 24;
/** The room an axis's own label takes, beside its tick labels: a chart without one keeps the
 *  box above, as the Run view's three have. */
const LABEL_ROOM = 16;
/** The most steps an axis spans. */
const MOST_STEPS = 5;
/** A mark's half-size: a ring's radius, and the half-width of an aborted point's x. */
const MARK = 4;

/** The decimals a step is written with: 0 for 500, 2 for 0.05. */
export function decimalsOf(step) {
  const text = String(step);
  return text.includes(".") ? text.length - text.indexOf(".") - 1 : 0;
}

/** An axis from `low` to `high`: the smallest step of STEPS whose round ends are at most `most`
 *  steps apart, { step, ticks, low, high }; past the largest, the smallest power of ten that is.
 *  A value alone gets room around it. */
export function niceScale(low, high, most) {
  let bottom = Math.min(low, high);
  let top = Math.max(low, high);
  if (top === bottom) {
    const room = top === 0 ? 1 : Math.abs(top) / 20;
    bottom -= room;
    top += room;
  }
  const fits = (step) => Math.ceil(top / step) - Math.floor(bottom / step) <= most;
  let step = null;
  for (const candidate of STEPS) {
    if (fits(candidate)) {
      step = candidate;
      break;
    }
  }
  if (step === null) {
    // Values far past anything the stand measures, as a damaged or hand-edited results.json may
    // hold: the step grows by powers of ten from STEPS' largest, 1e5, until the axis fits, so
    // that it never has more than `most` steps -- a tick a step of 100,000 would be millions of
    // elements, and a hung page. Each power is made from its text, "1e7", which gives the double
    // nearest it exactly, where repeated multiplication by 10 would gather rounding; 1e308 spans
    // every finite double.
    let exponent = 5;
    step = STEPS[STEPS.length - 1];
    while (!fits(step) && exponent < 308) {
      exponent += 1;
      step = Number(`1e${exponent}`);
    }
  }
  // Whole multiples of the step, each rounded to its decimals: no 0.30000000000000004. At most
  // `most` + 1 ticks, all that an axis that fits has, so that no value can make the loop endless.
  const decimals = decimalsOf(step);
  const ticks = [];
  const last = Math.ceil(top / step);
  for (let index = Math.floor(bottom / step); index <= last && ticks.length <= most; index += 1) {
    ticks.push(Number((index * step).toFixed(decimals)));
  }
  return { step, ticks, low: ticks[0], high: ticks[ticks.length - 1] };
}

/** A tick's label: whole numbers grouped, "15,000"; others with the step's decimals. */
export function tickText(value, step) {
  const decimals = decimalsOf(step);
  return decimals === 0 ? groupDigits(String(value)) : value.toFixed(decimals);
}

/** An HTML element with its class and its text, the text set as text. */
export function make(tag, className, text) {
  const made = document.createElement(tag);
  made.className = className;
  made.textContent = text;
  return made;
}

/** An SVG element: made in SVG's namespace, as an HTML document would otherwise make an unknown
 *  HTML element of it, which draws nothing. Its attributes, then its text, set as text. */
export function svgOf(tag, attributes, text) {
  const made = document.createElementNS(SVG, tag);
  // `Object.entries` gives an object's own [name, value] pairs, in the order they were written.
  for (const [name, value] of Object.entries(attributes)) {
    made.setAttribute(name, String(value));
  }
  made.textContent = text;
  return made;
}

/** **Whether a value can be placed on a chart**: a finite number. results.json's `null`, a
 *  missing member (undefined), NaN or a text never are: a point that lacks either of its numbers
 *  is left out of its chart, never drawn at NaN. */
export function isPlaceable(value) {
  return typeof value === "number" && Number.isFinite(value);
}

/** The largest size a value drawn may have: past it, as only a hand-edited file can hold, the
 *  scale's steps would overflow to Infinity and every coordinate become NaN. */
const LARGEST_ON_CHART = 1e15;

/** Whether a value is placed on a chart: placeable, and no larger than [`LARGEST_ON_CHART`]. */
function onChart(value) {
  return isPlaceable(value) && Math.abs(value) <= LARGEST_ON_CHART;
}

/** A series' style as a class: "series-3" for sweep 3's slot, "series-later" for the sweeps past
 *  the eighth, "base" for the base; none for the Run view's, which keep the link's colour. */
export function styleClass(style) {
  if (style === "base") {
    return "base";
  }
  if (style === "later") {
    return "series-later";
  }
  if (Number.isInteger(style) && style >= 1 && style <= SERIES_SLOTS) {
    return `series-${style}`;
  }
  return "";
}

/** Class names joined with single spaces, the empty ones left out. */
function classes(...names) {
  const kept = [];
  for (const name of names) {
    if (name !== "") {
      kept.push(name);
    }
  }
  return kept.join(" ");
}

/** The low and high ends a set of values asks of an axis, 0 among them when it starts at zero. */
function extent(values, fromZero) {
  let low = fromZero ? 0 : Infinity;
  let high = fromZero ? 0 : -Infinity;
  // A loop rather than Math.min(...values): a report of 1,200 dwells and its base hands over
  // thousands, and spreading that many arguments is slower and has a limit of its own.
  for (const value of values) {
    if (value < low) {
      low = value;
    }
    if (value > high) {
      high = value;
    }
  }
  return { low, high };
}

/**
 * **A chart**: a `<figure class="chart">`, its `<figcaption>` the title, its second child the
 * `<svg>`, every coordinate in the box's own units, so that it follows the page's width. `spec`:
 *
 * - `title`, the caption; `label`, the picture's words for a screen reader (`aria-label`);
 * - `x` and `y`, each axis: its `label`, written beside its ticks, or null for none; `fromZero`,
 *   whether it takes 0 in; and for `x`, `range`, a [low, high] it spans whatever this chart's own
 *   points, so that charts side by side share one axis, or null;
 * - `series`, each { points, style, joined }: `points` [{ x, y, title, mark }], `mark` "up" (a
 *   filled ring), "down" (an open ring), "aborted" (an x) or "point" (a small dot), `title` the
 *   words a pointer resting on it shows; `style` a sweep's colour slot, 1 to 8, "later" for the
 *   sweeps past the eighth, "base", or null for the link's colour; `joined`, whether a line joins
 *   the points in their order: solid, or dashed for a down leg's, an aborted point left out of it,
 *   as its window was cut short; the base's thin and grey, without markers;
 * - `references`, each { value, label, stretches }: a dotted line across the chart at that value,
 *   its words at its right end, above it, or below it where the plot's top leaves no room. The
 *   axis takes it in, so that it is always on show; one with `stretches` false leaves the axis to
 *   the points, as a rule's thrust far above a small propeller's would flatten its curve, and when
 *   it lies beyond them the figure says so under the picture, its words in place of the line;
 * - `empty`, what the figure says in the picture's place when no point has both its numbers.
 *
 * The marks come after the lines, in the series' order, so that a caller draws its up legs first
 * and a down leg's open ring stays visible over a filled one.
 */
export function chart(spec) {
  const figure = make("figure", "chart", "");
  figure.append(make("figcaption", "", spec.title));
  // Each series with its placeable points alone: a point whose x or y is null, missing or not a
  // number is left out, never drawn at NaN.
  const drawn = [];
  const xs = [];
  const ys = [];
  for (const series of spec.series || []) {
    const points = [];
    for (const point of series.points || []) {
      if (onChart(point.x) && onChart(point.y)) {
        points.push(point);
        xs.push(point.x);
        ys.push(point.y);
      }
    }
    drawn.push({ points, style: series.style === undefined ? null : series.style, joined: series.joined === true });
  }
  if (xs.length === 0) {
    if (typeof spec.empty === "string" && spec.empty !== "") {
      figure.append(make("p", "hint", spec.empty));
    }
    return figure;
  }
  const references = [];
  for (const reference of spec.references || []) {
    if (onChart(reference.value)) {
      references.push(reference);
      if (reference.stretches !== false) {
        ys.push(reference.value);
      }
    }
  }
  const xAxis = spec.x || {};
  const yAxis = spec.y || {};
  const xLabel = typeof xAxis.label === "string" && xAxis.label !== "" ? xAxis.label : null;
  const yLabel = typeof yAxis.label === "string" && yAxis.label !== "" ? yAxis.label : null;
  // The x axis spans its range when one is given, so that the charts beside it share it.
  const range = Array.isArray(xAxis.range) && onChart(xAxis.range[0]) && onChart(xAxis.range[1]) ? xAxis.range : xs;
  const xEnds = extent(range, xAxis.fromZero === true);
  const yEnds = extent(ys, yAxis.fromZero === true);
  const across = niceScale(xEnds.low, xEnds.high, MOST_STEPS);
  const up = niceScale(yEnds.low, yEnds.high, MOST_STEPS);
  // The box, grown by an axis label's room where one is written.
  const left = LEFT + (yLabel === null ? 0 : LABEL_ROOM);
  const height = HEIGHT + (xLabel === null ? 0 : LABEL_ROOM);
  const bottom = BOTTOM + (xLabel === null ? 0 : LABEL_ROOM);
  const x = (value) => (left + ((value - across.low) / (across.high - across.low)) * (WIDTH - left - RIGHT)).toFixed(1);
  const y = (value) => (height - bottom - ((value - up.low) / (up.high - up.low)) * (height - TOP - bottom)).toFixed(1);
  const words = typeof spec.label === "string" ? spec.label : spec.title;
  const plot = svgOf("svg", { viewBox: `0 0 ${WIDTH} ${height}`, role: "img", "aria-label": words }, "");
  for (const tick of up.ticks) {
    plot.append(svgOf("line", { class: "chart-grid", x1: left, x2: WIDTH - RIGHT, y1: y(tick), y2: y(tick) }, ""));
    plot.append(svgOf("text", { class: "chart-tick", x: left - 6, y: y(tick), "text-anchor": "end", "dominant-baseline": "middle" }, tickText(tick, up.step)));
  }
  for (const tick of across.ticks) {
    plot.append(svgOf("line", { class: "chart-grid", x1: x(tick), x2: x(tick), y1: TOP, y2: height - bottom }, ""));
    plot.append(svgOf("text", { class: "chart-tick", x: x(tick), y: height - bottom + 18, "text-anchor": "middle" }, tickText(tick, across.step)));
  }
  const beyond = [];
  let referencesDrawn = 0;
  for (const reference of references) {
    const named = typeof reference.label === "string" ? reference.label : "";
    if (reference.value > up.high || reference.value < up.low) {
      // Beyond the axis, as only one that does not stretch it can be: no line, and its words
      // under the picture, so that it is still on show.
      if (named !== "") {
        beyond.push(`${reference.value > up.high ? "Above" : "Below"} the chart, so not drawn: ${named}.`);
      }
      continue;
    }
    const at = Number(y(reference.value));
    plot.append(svgOf("line", { class: "chart-reference", x1: left, x2: WIDTH - RIGHT, y1: at.toFixed(1), y2: at.toFixed(1) }, ""));
    referencesDrawn += 1;
    if (named !== "") {
      // Its words 3 units above the line; 11 below it where the line is too near the plot's top
      // for the 10-unit text above it, which the svg's box would cut through, as an inline svg
      // shows nothing outside its box.
      const namedAt = at - 3 < 10 ? at + 11 : at - 3;
      plot.append(svgOf("text", { class: "chart-reference-label", x: WIDTH - RIGHT - 2, y: namedAt.toFixed(1), "text-anchor": "end" }, named));
    }
  }
  // The lines, the base's first, beneath the experiment's.
  for (const base of [true, false]) {
    for (const series of drawn) {
      if (series.joined && (series.style === "base") === base) {
        drawLine(plot, series, x, y);
      }
    }
  }
  for (const series of drawn) {
    drawMarks(plot, series, x, y);
  }
  if (xLabel !== null) {
    plot.append(svgOf("text", { class: "chart-axis", x: ((left + WIDTH - RIGHT) / 2).toFixed(1), y: height - 4, "text-anchor": "middle" }, xLabel));
  }
  if (yLabel !== null) {
    const middle = ((TOP + height - bottom) / 2).toFixed(1);
    // Turned a quarter round about its own anchor, so that it reads upwards beside the ticks.
    plot.append(svgOf("text", { class: "chart-axis", x: 12, y: middle, "text-anchor": "middle", transform: `rotate(-90 12 ${middle})` }, yLabel));
  }
  figure.append(plot);
  if (beyond.length > 0) {
    figure.append(make("p", "hint", beyond.join(" ")));
  }
  // How many dotted lines the picture holds, for a legend that names them only when one is drawn
  // (`data-references`); set only when there is one, so that a chart without, as the Run view's,
  // is the same element as before.
  if (referencesDrawn > 0) {
    figure.dataset.references = String(referencesDrawn);
  }
  return figure;
}

/** A joined series' line through its points in their order, an aborted point left out; a down
 *  leg's dashed. A base's lone point, which no line can show, is a small grey dot. */
function drawLine(plot, series, x, y) {
  const corners = [];
  let down = false;
  for (const point of series.points) {
    if (point.mark === "aborted") {
      continue;
    }
    if (point.mark === "down") {
      down = true;
    }
    corners.push(`${x(point.x)},${y(point.y)}`);
  }
  const isBase = series.style === "base";
  if (corners.length >= 2) {
    plot.append(svgOf("polyline", { class: classes("chart-line", styleClass(series.style), down ? "dashed" : ""), points: corners.join(" ") }, ""));
  } else if (corners.length === 1 && isBase) {
    const [cx, cy] = corners[0].split(",");
    plot.append(svgOf("circle", { class: "dot-base", cx, cy, r: 2 }, ""));
  }
}

/** A series' marks, each with its title: none for the base, a thin line alone. */
function drawMarks(plot, series, x, y) {
  if (series.style === "base") {
    return;
  }
  const style = styleClass(series.style);
  for (const point of series.points) {
    let mark = null;
    if (point.mark === "aborted") {
      const cx = Number(x(point.x));
      const cy = Number(y(point.y));
      // Two strokes crossing at the point: an x, which no ring of a sweep can be taken for.
      const strokes = `M${(cx - MARK).toFixed(1)},${(cy - MARK).toFixed(1)} L${(cx + MARK).toFixed(1)},${(cy + MARK).toFixed(1)} `
        + `M${(cx - MARK).toFixed(1)},${(cy + MARK).toFixed(1)} L${(cx + MARK).toFixed(1)},${(cy - MARK).toFixed(1)}`;
      mark = svgOf("path", { class: classes("chart-cross", style), d: strokes }, "");
    } else if (point.mark === "point") {
      mark = svgOf("circle", { class: classes("dot-point", style), cx: x(point.x), cy: y(point.y), r: 3 }, "");
    } else {
      mark = svgOf("circle", { class: classes(point.mark === "down" ? "dot-down" : "dot-up", style), cx: x(point.x), cy: y(point.y), r: MARK }, "");
    }
    if (typeof point.title === "string" && point.title !== "") {
      // An SVG element's <title> child: the words a pointer resting on it shows.
      mark.append(svgOf("title", {}, point.title));
    }
    plot.append(mark);
  }
}
