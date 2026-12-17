// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//
// report.js: the board's report drawn from its numbers, results.json, format 2 (doc/protocol.md,
// "The report"): the header; the run's summary, its top-level numbers; the basic charts of every
// dwell against the measured speed; and every dwell in a table, folded until opened. Nothing
// deeper: the deltas to a base, each point's mean and range across the sweeps and the spectra are
// the host analyzer's alone, and the page says so. All of it is pure but drawReport, which appends
// to the element it is handed: nothing here asks the page for an element by its id, opens a
// connection or keeps anything, and it imports charts.js and lines.js alone, so that the results
// page and report.html, one page that opens offline, draw with the same code. Every text goes in as
// text, never as HTML: the description is the operator's words, the notes and the stops' and the
// warnings' codes the board's. A number results.json lacks, `null`, is a dash or words for none in
// the summary and the table, and is left out of a chart, never written as NaN, "undefined" or
// "null".

import { REHEARSAL, groupDigits, durationFromSeconds, sizeFromBytes } from "./lines.js";
import { make, svgOf, chart, isPlaceable, SERIES_SLOTS } from "./charts.js";

/** The format this page reads: a document of another is refused, never guessed at. */
export const RESULTS_FORMAT = "propeller_prober results 2";

/** **The quantities**, each with its member's name, its term in the summary, its unit and the
 *  decimals the summary and the table show it with: the speed whole, thrust, the two powers, the
 *  supply and g/W to 0.01, the current to 0.001 A, a level and the ESC's temperature to 0.1. Those
 *  drawn against the speed have their chart's title and axis too, and whether the axis takes 0 in:
 *  thrust's, the powers' and g/W's do, as magnitudes, a level's does not; `position` names a
 *  microphone, whose chart draws its room's floor. The speed is every chart's other axis; the
 *  current, the supply and the ESC's temperature are in the summary alone. */
const SPEED = { name: "rpm", term: "Speed", unit: "RPM", decimals: 0 };
const THRUST = { name: "thrust_g", term: "Thrust", title: "Thrust", axis: "Thrust, g", unit: "g", decimals: 2, fromZero: true, position: null };
const POWER = { name: "power_w", term: "Power", title: "Power at the ESC", axis: "Power, W", unit: "W", decimals: 2, fromZero: true, position: null };
const LESS_IDLE = { name: "power_less_idle_w", term: "Power less idle", title: "Power less the ESC's idle draw", axis: "Less idle, W", unit: "W", decimals: 2, fromZero: true, position: null };
const PER_WATT = { name: "grams_per_watt", term: "g/W", title: "Thrust per watt, less the idle draw", axis: "g/W", unit: "g/W", decimals: 2, fromZero: true, position: null };
const CURRENT = { name: "current_a", term: "Current", unit: "A", decimals: 3 };
const SUPPLY = { name: "supply_v", term: "Supply", unit: "V", decimals: 2 };
const ESC = { name: "esc_temperature_c", term: "ESC", unit: "\xb0C", decimals: 1 };
const TOP = { name: "sound_top_dba", term: "Top microphone", title: "The top microphone's level", axis: "Level, dB(A)", unit: "dB(A)", decimals: 1, fromZero: false, position: "top" };
const PLANE = { name: "sound_plane_dba", term: "Plane microphone", title: "The plane microphone's level", axis: "Level, dB(A)", unit: "dB(A)", decimals: 1, fromZero: false, position: "plane" };
const BOTTOM = { name: "sound_bottom_dba", term: "Bottom microphone", title: "The bottom microphone's level", axis: "Level, dB(A)", unit: "dB(A)", decimals: 1, fromZero: false, position: "bottom" };
/** **The charts against the speed**, in order: thrust; power, and power less the ESC's idle draw;
 *  thrust per watt; each microphone's level, with its room's floor as a dotted line. */
export const CHARTED = [THRUST, POWER, LESS_IDLE, PER_WATT, TOP, PLANE, BOTTOM];
/** The summary's ranges a line each, in results.json's order; the levels go with each
 *  microphone's room, a line a microphone. */
const RANGED = [SPEED, THRUST, POWER, LESS_IDLE, CURRENT, SUPPLY, ESC];
const MICROPHONES = [TOP, PLANE, BOTTOM];
/** **points.csv's flags, in protocol.md's order** ("The CSV files"), which the summary counts on
 *  the dwell rows; any other word, a dry run's `dry_run` among them, is counted as `other`. */
const FLAG_WORDS = ["unsettled", "aborted", "throttle_limited", "in_range", "near_power", "zero_drift", "card_error", "room_changed"];
/** The code of a stop or a warning whose line named none, as results.json writes it. */
const NO_CODE = "-";

const KINDS = { propeller: "with a propeller", baseline: "a baseline, the motor alone" };
const STATES = { done: "done", ended: "ended early", interrupted: "interrupted by a reset", running: "running", waiting: "stopped, waiting for Retry or End" };

// --- the pure parts, checked by tests.html ---------------------------------------------------------

/** A member that is an object, or an empty one for anything else: `null`, a list, a number. A
 *  member read from it is then undefined, which every reader here takes as missing. */
function objectOf(value) {
  return value !== null && typeof value === "object" && !Array.isArray(value) ? value : {};
}

/** A member that is a list, or an empty one. */
function listOf(value) {
  return Array.isArray(value) ? value : [];
}

/** A word from a table of words, or the word itself; a dash for none. */
function wordFor(words, word) {
  if (typeof word !== "string" || word === "") {
    return "-";
  }
  return Object.prototype.hasOwnProperty.call(words, word) ? words[word] : word;
}

/** A text member as it is, or a dash: `null`, missing, empty or not a text. */
export function textOf(value) {
  return typeof value === "string" && value !== "" ? value : "-";
}

/** **A number as the summary or a table shows it**: so many decimals, whole numbers grouped,
 *  "3,000"; a dash for `null`, a missing member or anything else that is not a finite number. */
export function numberText(value, decimals) {
  if (!isPlaceable(value)) {
    return "-";
  }
  const text = value.toFixed(decimals);
  return decimals === 0 ? groupDigits(text) : text;
}

/** A number with its unit, "8.99 V"; the dash alone for none. */
function withUnit(text, unit) {
  return text === "-" ? "-" : `${text} ${unit}`;
}

/** A target speed as points.csv printed it, which results.json copies: grouped when whole. */
function targetText(value) {
  if (!isPlaceable(value)) {
    return "-";
  }
  return Number.isInteger(value) ? groupDigits(String(value)) : String(value);
}

/**
 * **results.json read**: the text parsed and its `format` checked. A text that is not JSON, holds
 * no object or names another format throws, its message the words a page shows: a reader of
 * another format would draw numbers it does not understand, and an earlier firmware's format 1 is
 * one, which `report id=<id>` makes again in this one.
 */
export function readResults(text) {
  let results = null;
  try {
    results = JSON.parse(text);
  } catch (error) {
    throw new Error(`results.json is not JSON (${error.message}): a download cut short reads so; read it again, or make it again.`);
  }
  if (results === null || typeof results !== "object" || Array.isArray(results)) {
    throw new Error("results.json holds no object: make it again.");
  }
  if (results.format !== RESULTS_FORMAT) {
    const named = typeof results.format === "string" ? `the format "${results.format}"` : "no format this page knows";
    throw new Error(`results.json is in ${named}, and this page reads "${RESULTS_FORMAT}": another firmware made it. Make it again to write it with this one.`);
  }
  return results;
}

/**
 * **A table of results.json as rows of named values**: `{ columns, rows }`, as `dwells` is, gives
 * an object a row, each value under its column's name and a value the row lacks `null`; anything
 * else gives no rows. Each object has no prototype (`Object.create(null)`), so that a column's name
 * can never reach an object's own machinery.
 */
export function rowsOf(table) {
  const shaped = objectOf(table);
  const columns = listOf(shaped.columns);
  const named = [];
  for (const row of listOf(shaped.rows)) {
    if (!Array.isArray(row)) {
      continue;
    }
    const values = Object.create(null);
    for (let index = 0; index < columns.length; index += 1) {
      values[String(columns[index])] = index < row.length ? row[index] : null;
    }
    named.push(values);
  }
  return named;
}

/** A row's flags as words: points.csv separates them with `;`, and a comma is taken too; an
 *  empty text or a dash is none. */
export function flagsOf(text) {
  const words = [];
  if (typeof text !== "string") {
    return words;
  }
  for (const word of text.split(/[;,]/)) {
    const trimmed = word.trim();
    if (trimmed !== "" && trimmed !== "-") {
      words.push(trimmed);
    }
  }
  return words;
}

/** "sweep 2" or "sweep 2, attempt 3": an attempt named past its first, as a Retry made it. */
function sweepWords(sweep, attempt) {
  const words = isPlaceable(sweep) ? `sweep ${sweep}` : "sweep -";
  return isPlaceable(attempt) && attempt !== 1 ? `${words}, attempt ${attempt}` : words;
}

/** A dwell in words: "sweep 1, up leg, point 5". */
function rowWords(row) {
  const parts = [sweepWords(row.sweep, row.attempt)];
  if (typeof row.leg === "string") {
    parts.push(`${row.leg} leg`);
  }
  parts.push(`point ${isPlaceable(row.index) ? row.index : "-"}`);
  return parts.join(", ");
}

/** The run in words: "3 sweeps planned, 4 min 47 s", the sweeps config.json planned, said as
 *  planned, as a run may end before them, and the time from its start to its finish; a dash when
 *  neither is known. */
function runWords(sweeps, durationS) {
  const parts = [];
  if (isPlaceable(sweeps)) {
    parts.push(sweeps === 1 ? "1 sweep planned" : `${numberText(sweeps, 0)} sweeps planned`);
  }
  if (isPlaceable(durationS)) {
    parts.push(durationFromSeconds(durationS));
  }
  return parts.length === 0 ? "-" : parts.join(", ");
}

/** **The sweep's plan in words**, from config.json's five numbers and its dwell: "3,000 to 7,000
 *  RPM, step 1,000 up and down, the down leg from 500 below the top, each dwell 5 s"; a number it
 *  lacks a dash, and a dash alone when it holds neither end, as when config.json was unreadable. */
function planWords(sweep) {
  const one = objectOf(sweep);
  if (!isPlaceable(one.start_rpm) && !isPlaceable(one.top_rpm)) {
    return "-";
  }
  const parts = [`${numberText(one.start_rpm, 0)} to ${numberText(one.top_rpm, 0)} RPM`];
  if (isPlaceable(one.step_up_rpm) && one.step_up_rpm === one.step_down_rpm) {
    parts.push(`step ${numberText(one.step_up_rpm, 0)} up and down`);
  } else {
    parts.push(`steps of ${numberText(one.step_up_rpm, 0)} up and ${numberText(one.step_down_rpm, 0)} down`);
  }
  if (one.down_offset_rpm === 0) {
    parts.push("the down leg from the top");
  } else if (isPlaceable(one.down_offset_rpm)) {
    parts.push(`the down leg from ${numberText(one.down_offset_rpm, 0)} below the top`);
  }
  if (isPlaceable(one.dwell_s)) {
    parts.push(`each dwell ${numberText(one.dwell_s, 0)} s`);
  }
  return parts.join(", ");
}

/** **The points in words**: "27 planned, 27 recorded: 25 settled, 1 unsettled, 1 aborted"; the
 *  plan left out when the board could not count it, "none recorded" for a run of its silence
 *  alone. */
function pointsWords(points) {
  const parts = [];
  if (isPlaceable(points.planned)) {
    parts.push(`${numberText(points.planned, 0)} planned`);
  }
  if (points.recorded === 0) {
    parts.push("none recorded");
  } else if (isPlaceable(points.recorded)) {
    parts.push(`${numberText(points.recorded, 0)} recorded: ${numberText(points.settled, 0)} settled, ${numberText(points.unsettled, 0)} unsettled, `
      + `${numberText(points.aborted, 0)} aborted`);
  }
  return parts.length === 0 ? "-" : parts.join(", ");
}

/**
 * **A quantity's range in words**: "4.24 to 24.50 g", or the one value when the least is the
 * greatest; "none" when no dwell had one. `among` is the dwells the ranges cover, those recorded
 * that were not aborted: a range over fewer says so, "over 20 of the 26 dwells", as when a
 * microphone fell silent part way.
 */
function rangeWords(range, decimals, unit, among) {
  const one = objectOf(range);
  if (!isPlaceable(one.min) || !isPlaceable(one.max)) {
    return "none";
  }
  const lowest = numberText(one.min, decimals);
  const highest = numberText(one.max, decimals);
  let words = lowest === highest ? `${lowest} ${unit}` : `${lowest} to ${highest} ${unit}`;
  if (isPlaceable(one.dwells) && isPlaceable(among) && one.dwells < among) {
    words += `, over ${numberText(one.dwells, 0)} of the ${numberText(among, 0)} dwells`;
  }
  return words;
}

/** **A microphone's room in words**, from the silences: its floor, the energy mean of the two,
 *  when both have a level and they are within 3 dB; both levels when they changed by more; the
 *  one silence's level alone; null without either. */
function roomWords(room) {
  const one = objectOf(room);
  const before = isPlaceable(one.before_dba);
  const after = isPlaceable(one.after_dba);
  if (before && after && one.changed === true) {
    return `the room ${numberText(one.before_dba, 1)} dB(A) before the sweeps and ${numberText(one.after_dba, 1)} after: more than 3 dB apart`;
  }
  if (before && after) {
    return `the room's floor ${numberText(one.floor_dba, 1)} dB(A)`;
  }
  if (before) {
    return `the room ${numberText(one.before_dba, 1)} dB(A), in the silence before the sweeps alone`;
  }
  if (after) {
    return `the room ${numberText(one.after_dba, 1)} dB(A), in the silence after the sweeps alone`;
  }
  return null;
}

/** **The best thrust per watt in words**: its value, where it was, and its thrust and power less
 *  the idle draw; none, `null`, without a settled dwell to give one. */
function bestWords(best) {
  if (best === null) {
    return "none: no settled dwell has a thrust and a power less the idle draw above 0";
  }
  const one = objectOf(best);
  if (!isPlaceable(one.grams_per_watt)) {
    return "-";
  }
  return `best ${numberText(one.grams_per_watt, 2)}, at ${numberText(one.rpm, 0)} RPM in ${rowWords(one)}: `
    + `${numberText(one.thrust_g, 2)} g on ${numberText(one.power_less_idle_w, 2)} W less the idle draw`;
}

/** **The flags counted**, each word with the dwell rows that carry it, in protocol.md's order,
 *  then `other`; those of none left out, "none" when every count is 0, a dash for no counts. A
 *  dry run's board marks its every row `dry_run`, which `other` counts: said, so that the count
 *  does not read as something wrong. */
function flagCountsWords(flags, dryRun) {
  if (flags === null || typeof flags !== "object" || Array.isArray(flags)) {
    return "-";
  }
  const parts = [];
  for (const word of FLAG_WORDS) {
    const count = flags[word];
    if (isPlaceable(count) && count > 0) {
      parts.push(`${word} ${numberText(count, 0)}`);
    }
  }
  if (isPlaceable(flags.other) && flags.other > 0) {
    parts.push(dryRun ? `other ${numberText(flags.other, 0)}, as a dry run marks each row dry_run` : `other ${numberText(flags.other, 0)}`);
  }
  return parts.length === 0 ? "none" : parts.join(", ");
}

/** **The stops or the warnings counted**: each code with its count, in the order each first came
 *  in events.csv; a line that named none as "unnamed". `null` is the board's word that events.csv
 *  could not be read, which a note explains. */
function codesWords(codes) {
  if (codes === null) {
    return "not read: the report's notes say why";
  }
  if (typeof codes !== "object" || Array.isArray(codes)) {
    return "-";
  }
  const parts = [];
  // `Object.keys` gives an object's own names in the order they were written, as JSON.parse read
  // them: the order the codes first came.
  for (const code of Object.keys(codes)) {
    const word = code === NO_CODE ? "unnamed" : code;
    parts.push(`${word} ${numberText(codes[code], 0)}`);
  }
  return parts.length === 0 ? "none" : parts.join(", ");
}

/**
 * **The summary in lines**, { term, text } each, in the order the page shows them: the run, the
 * sweep's plan, the points, the card's space, each quantity's least and greatest, the best g/W,
 * each microphone's levels with its room, the flags, the stops and the warnings, and who made the
 * report and when. Every number is results.json's `summary`, but the plan, config.json's, which
 * `experiment` copies. When no dwell has any value, as in a run of its silence alone, the ranges
 * are one line that says so.
 */
export function summaryLines(results) {
  const report = objectOf(results);
  const experiment = objectOf(report.experiment);
  const summary = objectOf(report.summary);
  const points = objectOf(summary.points);
  const ranges = objectOf(summary.ranges);
  const room = objectOf(summary.room);
  // The ranges cover the dwells that were not aborted: a range over fewer says so.
  const among = isPlaceable(points.recorded) && isPlaceable(points.aborted) ? points.recorded - points.aborted : null;
  const lines = [
    { term: "Run", text: runWords(objectOf(experiment.sweep).sweeps, summary.duration_s) },
    { term: "Sweep", text: planWords(experiment.sweep) },
    { term: "Points", text: pointsWords(points) },
    { term: "Card", text: isPlaceable(summary.card_bytes) ? sizeFromBytes(summary.card_bytes) : "not counted" },
  ];
  let anyRange = false;
  for (const quantity of [...RANGED, ...MICROPHONES]) {
    const one = objectOf(ranges[quantity.name]);
    if (isPlaceable(one.min) || isPlaceable(one.max)) {
      anyRange = true;
    }
  }
  if (anyRange) {
    for (const quantity of RANGED) {
      let unit = quantity.unit;
      // The speed simulated or measured on config.json's word alone: a dry run's `true`, a real
      // run's `false`; `null`, not known, says neither, as no mark is ever guessed.
      if (quantity === SPEED) {
        if (experiment.dry_run === true) {
          unit = "RPM, simulated";
        } else if (experiment.dry_run === false) {
          unit = "RPM measured";
        } else {
          unit = "RPM";
        }
      }
      lines.push({ term: quantity.term, text: rangeWords(ranges[quantity.name], quantity.decimals, unit, among) });
    }
  } else {
    // Said as what is absent: no dwell recorded, or each one aborted, is no range of nothing.
    let why = "no dwell has a value";
    if (points.recorded === 0) {
      why = "no dwell was recorded";
    } else if (isPlaceable(points.recorded) && points.recorded === points.aborted) {
      why = "every dwell recorded was aborted";
    }
    lines.push({ term: "Ranges", text: `none: ${why}` });
  }
  lines.push({ term: "g/W", text: bestWords(summary.best_grams_per_watt) });
  let microphones = 0;
  for (const quantity of MICROPHONES) {
    const range = objectOf(ranges[quantity.name]);
    const quiet = roomWords(room[quantity.position]);
    const heard = isPlaceable(range.min) && isPlaceable(range.max);
    // A microphone with neither a level nor a room was not kept: it has no line.
    if (!heard && quiet === null) {
      continue;
    }
    microphones += 1;
    const parts = [];
    if (heard) {
      parts.push(rangeWords(range, quantity.decimals, quantity.unit, among));
    }
    if (quiet !== null) {
      parts.push(quiet);
    }
    lines.push({ term: quantity.term, text: parts.join("; ") });
  }
  if (microphones === 0) {
    lines.push({ term: "Sound", text: "none: no microphone's level" });
  }
  lines.push({ term: "Flags", text: flagCountsWords(summary.flags, experiment.dry_run === true) });
  lines.push({ term: "Stops", text: codesWords(summary.stops) });
  lines.push({ term: "Warnings", text: codesWords(summary.warnings) });
  const made = typeof report.made === "string" && report.made !== "" ? report.made : "the stand's clock not set";
  lines.push({ term: "Made", text: `${made}, by ${textOf(report.made_by)}` });
  return lines;
}

/** A sweep's colour slot, 1 to 8; "later" past the eighth, or for a row with no sweep. */
function slotOf(sweep) {
  return Number.isInteger(sweep) && sweep >= 1 && sweep <= SERIES_SLOTS ? sweep : "later";
}

/**
 * **A chart's series from dwell rows**: one a leg of each sweep's attempt, in the order they
 * first came, the up legs before the down legs, so that a down leg's open ring is drawn over a
 * filled one; each point { x, y, title, mark }, an aborted dwell an x, each series in its sweep's
 * colour slot, the attempts of one sweep sharing it. A dwell whose x or y is null stays in the
 * list, and charts.js leaves it out.
 */
export function seriesOf(rows, xQuantity, yQuantity) {
  const byLeg = new Map();
  const order = [];
  for (const row of rows) {
    const key = `${row.sweep} ${row.attempt} ${row.leg}`;
    if (!byLeg.has(key)) {
      const made = { leg: row.leg, points: [], style: slotOf(row.sweep), joined: true };
      byLeg.set(key, made);
      order.push(made);
    }
    const flags = flagsOf(row.flags);
    let mark = row.leg === "down" ? "down" : "up";
    if (flags.includes("aborted")) {
      mark = "aborted";
    }
    const shownFlags = flags.length === 0 ? "" : ` (${flags.join(", ")})`;
    let title = `${rowWords(row)}: ${withUnit(numberText(row[xQuantity.name], xQuantity.decimals), xQuantity.unit)}, `
      + `${withUnit(numberText(row[yQuantity.name], yQuantity.decimals), yQuantity.unit)}${shownFlags}`;
    title = title.charAt(0).toUpperCase() + title.slice(1);
    byLeg.get(key).points.push({ x: row[xQuantity.name], y: row[yQuantity.name], title, mark });
  }
  const sorted = [];
  for (const down of [false, true]) {
    for (const series of order) {
      if ((series.leg === "down") === down) {
        sorted.push(series);
      }
    }
  }
  return sorted;
}

/** How many dwells give a chart a point: both numbers there. */
function placed(rows, xName, yName) {
  let count = 0;
  for (const row of rows) {
    if (isPlaceable(row[xName]) && isPlaceable(row[yName])) {
      count += 1;
    }
  }
  return count;
}

/** The lowest and highest of a column over the rows, as [low, high], or null for none: the axis
 *  the charts share. */
function spanOf(rows, name) {
  let low = Infinity;
  let high = -Infinity;
  for (const row of rows) {
    const value = row[name];
    if (isPlaceable(value)) {
      low = Math.min(low, value);
      high = Math.max(high, value);
    }
  }
  return low <= high ? [low, high] : null;
}

/** A microphone's dotted line: the room's floor, the energy mean of the silences before and after
 *  the sweeps; the one silence's level when only one has one; none without a level. */
function floorOf(results, position) {
  const room = objectOf(objectOf(objectOf(results).summary).room);
  const levels = Object.prototype.hasOwnProperty.call(room, position) ? objectOf(room[position]) : {};
  const before = isPlaceable(levels.before_dba);
  const after = isPlaceable(levels.after_dba);
  if (before && after && isPlaceable(levels.floor_dba)) {
    return { value: levels.floor_dba, label: "the room's floor" };
  }
  if (before) {
    return { value: levels.before_dba, label: "the silence" };
  }
  if (after) {
    return { value: levels.after_dba, label: "the silence after" };
  }
  return null;
}

// --- the drawing -----------------------------------------------------------------------------------

/** A part of the report: a section on a panel of its own, with its title. */
function part(title) {
  const section = make("section", "report-part", "");
  section.append(make("h2", "", title));
  return section;
}

/** A cell of a table: a number's on the right, words' (`words`) on the left. */
function cell(tag, text, words) {
  return make(tag, words ? "words" : "", text);
}

/** A table that scrolls sideways within itself at phone width: its head's columns, those whose
 *  indexes `wordColumns` lists holding words, and its rows, made by the caller. */
function table(columns, wordColumns, rows) {
  const scroll = make("div", "report-scroll", "");
  const made = make("table", "report-table", "");
  const head = make("thead", "", "");
  const line = make("tr", "", "");
  for (let index = 0; index < columns.length; index += 1) {
    const header = cell("th", columns[index], wordColumns.includes(index));
    header.setAttribute("scope", "col");
    line.append(header);
  }
  head.append(line);
  const body = make("tbody", "", "");
  body.append(...rows);
  made.append(head, body);
  scroll.append(made);
  return scroll;
}

/** A table's row of cells, the `wordColumns` among them words. */
function tableRow(className, texts, wordColumns) {
  const row = make("tr", className, "");
  for (let index = 0; index < texts.length; index += 1) {
    row.append(cell("td", texts[index], wordColumns.includes(index)));
  }
  return row;
}

/** A list of texts, each an item. */
function textList(texts) {
  const list = make("ul", "report-list", "");
  for (const text of texts) {
    list.append(make("li", "", text));
  }
  return list;
}

/** A key of the legend: a small picture, hidden from a screen reader, which reads the words. */
function key(wide, ...marks) {
  const picture = svgOf("svg", { class: wide ? "key key-line" : "key", viewBox: wide ? "0 0 24 12" : "0 0 12 12", "aria-hidden": "true" }, "");
  picture.append(...marks);
  return picture;
}

function keyItem(picture, words) {
  const item = make("li", "", "");
  item.append(picture, ` ${words}`);
  return item;
}

/** **The charts' legend**: each sweep's colour, the legs' marks, an aborted dwell's x and the
 *  dotted line, each only when a chart draws one. */
function legend(sweeps, aborted, referenceWords) {
  const list = make("ul", "chart-legend", "");
  let later = false;
  for (const sweep of sweeps) {
    const slot = slotOf(sweep);
    if (slot === "later") {
      later = true;
      continue;
    }
    list.append(keyItem(key(false, svgOf("circle", { class: `dot-up series-${slot}`, cx: 6, cy: 6, r: 4 }, "")), `sweep ${sweep}`));
  }
  if (later) {
    list.append(keyItem(key(false, svgOf("circle", { class: "dot-up series-later", cx: 6, cy: 6, r: 4 }, "")), "later sweeps"));
  }
  list.append(keyItem(key(true, svgOf("line", { class: "chart-line series-later", x1: 1, y1: 6, x2: 23, y2: 6 }, ""),
    svgOf("circle", { class: "dot-up series-later", cx: 12, cy: 6, r: 4 }, "")), "an up leg, filled, its line solid"));
  list.append(keyItem(key(true, svgOf("line", { class: "chart-line dashed series-later", x1: 1, y1: 6, x2: 23, y2: 6 }, ""),
    svgOf("circle", { class: "dot-down series-later", cx: 12, cy: 6, r: 4 }, "")), "a down leg, open, its line dashed"));
  if (aborted) {
    list.append(keyItem(key(false, svgOf("path", { class: "chart-cross", d: "M2,2 L10,10 M2,10 L10,2" }, "")), "an aborted dwell, its window cut short: left out of its line"));
  }
  if (referenceWords !== null) {
    list.append(keyItem(key(true, svgOf("line", { class: "chart-reference", x1: 1, y1: 6, x2: 23, y2: 6 }, "")), referenceWords));
  }
  return list;
}

/** The sweeps the dwells hold, in order, and whether any dwell was aborted. */
function sweepsOf(rows) {
  const sweeps = [];
  let aborted = false;
  for (const row of rows) {
    if (isPlaceable(row.sweep) && !sweeps.includes(row.sweep)) {
      sweeps.push(row.sweep);
    }
    if (flagsOf(row.flags).includes("aborted")) {
      aborted = true;
    }
  }
  sweeps.sort((first, second) => first - second);
  return { sweeps, aborted };
}

/** **The header**: the name, the id, the kind and the state, a dry run's mark, the description. */
function headerPart(results) {
  const experiment = objectOf(results.experiment);
  let name = textOf(experiment.name);
  if (name === "-") {
    name = textOf(experiment.id);
  }
  const section = part(name === "-" ? "An experiment without a name or an id" : name);
  section.append(make("p", "", `${textOf(experiment.id)}: ${wordFor(KINDS, experiment.kind)}, ${wordFor(STATES, experiment.state)}.`));
  // The mark on config.json's word alone, `dry_run` true; `null`, not known, gives none, as no
  // mark is ever guessed from an id.
  if (experiment.dry_run === true) {
    section.append(make("p", "report-mark", REHEARSAL.charAt(0).toUpperCase() + REHEARSAL.slice(1)));
  }
  if (typeof experiment.description === "string" && experiment.description !== "") {
    section.append(make("p", "report-description", experiment.description));
  }
  return section;
}

/** **The summary**: its lines as a list of terms and values, then the report's notes. */
function summaryPart(results) {
  const section = part("Summary");
  const facts = make("dl", "report-facts", "");
  for (const line of summaryLines(results)) {
    facts.append(make("dt", "", line.term), make("dd", "", line.text));
  }
  section.append(facts);
  const notes = [];
  for (const note of listOf(results.notes)) {
    if (typeof note === "string" && note !== "") {
      notes.push(note);
    }
  }
  if (notes.length > 0) {
    section.append(make("h3", "", "The report's notes"));
    section.append(textList(notes));
  }
  return section;
}

/** The words a chart gives a screen reader: what it draws, and where its numbers are. */
function chartLabel(title, count) {
  return `${title}: ${count} ${count === 1 ? "dwell" : "dwells"}; every number is in the table of every dwell below.`;
}

/** The words for the charts left out, each with nothing to draw: their titles. */
function leftOut(titles) {
  if (titles.length === 0) {
    return null;
  }
  const lowered = [];
  for (const title of titles) {
    lowered.push(title.charAt(0).toLowerCase() + title.slice(1));
  }
  return make("p", "report-hint", `Not drawn, as no dwell has the value: ${lowered.join("; ")}.`);
}

/** A chart's title: the quantity, then what it is drawn against, set off by a comma when the
 *  quantity's own words hold one, so that "less" never runs into "against". */
function titleOf(words) {
  return words.includes(",") ? `${words}, against the speed` : `${words} against the speed`;
}

/** **The charts against the speed**: one for each quantity of CHARTED a dwell has, sharing one
 *  speed axis, each microphone's with its room's floor as a dotted line; then what the board
 *  leaves to the analyzer. */
function speedPart(results, dwells) {
  const section = part("Against the speed");
  const xLabel = objectOf(results.experiment).dry_run === true ? "Speed, simulated, RPM" : "Speed, RPM";
  const across = spanOf(dwells, SPEED.name);
  const charts = make("div", "charts", "");
  const missing = [];
  let referenced = false;
  for (const quantity of CHARTED) {
    const count = placed(dwells, SPEED.name, quantity.name);
    if (count === 0) {
      missing.push(quantity.title);
      continue;
    }
    const references = [];
    if (quantity.position !== null) {
      const floor = floorOf(results, quantity.position);
      if (floor !== null) {
        references.push(floor);
      }
    }
    const chartTitle = titleOf(quantity.title);
    const figure = chart({
      title: chartTitle,
      label: chartLabel(chartTitle, count),
      x: { label: xLabel, fromZero: false, range: across },
      y: { label: quantity.axis, fromZero: quantity.fromZero },
      series: seriesOf(dwells, SPEED, quantity),
      references,
      empty: "",
    });
    // The legend names the dotted line only when a chart draws one.
    if (figure.dataset.references !== undefined) {
      referenced = true;
    }
    charts.append(figure);
  }
  if (dwells.length === 0) {
    section.append(make("p", "", "No dwell was recorded: nothing to draw."));
  } else if (charts.children.length === 0) {
    section.append(make("p", "", "No dwell has a speed and a value to draw."));
  } else {
    const found = sweepsOf(dwells);
    const referenceWords = referenced ? "a dotted line: the room's floor, the energy mean of the silences before and after the sweeps, or the one silence's level" : null;
    section.append(legend(found.sweeps, found.aborted, referenceWords), charts);
    const missed = leftOut(missing);
    if (missed !== null) {
      section.append(missed);
    }
  }
  section.append(make("p", "report-hint", "No deltas to the base, no point's range across the sweeps and no spectra here: the host's analyzer does those, from the experiment's pack."));
  return section;
}

/** **Every dwell's row**, in a `<details>` folded until asked for: the flags in words, an aborted
 *  dwell greyed. The table is made at the first opening, the `toggle` event a `<details>` fires
 *  when it opens or closes, not before: the largest experiment's 1,200 dwells are some 18,000
 *  cells, most of a report's elements, and a folded table needs none of them. */
function dwellsTable(summary, rows) {
  const details = make("details", "report-details", "");
  details.append(make("summary", "", summary));
  let made = false;
  details.addEventListener("toggle", () => {
    if (!details.open || made) {
      return;
    }
    made = true;
    const lines = [];
    for (const row of rows) {
      const flags = flagsOf(row.flags);
      const texts = [numberText(row.sweep, 0), numberText(row.attempt, 0), textOf(row.leg), numberText(row.index, 0), targetText(row.target_rpm)];
      // Each quantity with the decimals the summary shows it with.
      for (const quantity of [SPEED, THRUST, POWER, LESS_IDLE, CURRENT, TOP, PLANE, BOTTOM, PER_WATT]) {
        texts.push(numberText(row[quantity.name], quantity.decimals));
      }
      texts.push(flags.join(", "));
      lines.push(tableRow(flags.includes("aborted") ? "aborted" : "", texts, [2, 14]));
    }
    details.append(table(["Sweep", "Attempt", "Leg", "Point", "Target, RPM", "Speed, RPM", "Thrust, g", "Power, W", "Less idle, W", "Current, A", "Top, dB(A)",
      "Plane, dB(A)", "Bottom, dB(A)", "g/W", "Flags"], [2, 14], lines));
  });
  return details;
}

/** **The dwells**: every one, as points.csv printed it, in a table folded until opened. */
function dwellsPart(dwells) {
  const section = part("The dwells");
  if (dwells.length === 0) {
    section.append(make("p", "", "No dwell was recorded."));
    return section;
  }
  section.append(dwellsTable(`Every dwell: ${dwells.length}`, dwells));
  return section;
}

/**
 * **The report drawn into `container`**, appended in order: the header; the summary; the charts
 * against the speed; every dwell. `results` is readResults's object; a member it lacks or holds as
 * `null` is a dash, words for none, or left out, as each part says, never a failure.
 */
export function drawReport(container, results) {
  const report = objectOf(results);
  const dwells = rowsOf(report.dwells);
  container.append(headerPart(report), summaryPart(report), speedPart(report, dwells), dwellsPart(dwells));
}
