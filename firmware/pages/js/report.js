// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//
// report.js: the board's report drawn from its numbers, results.json, format 1 (doc/protocol.md,
// "The report"): the header, the head with its warnings, the charts against the speed, the deltas
// to the base, the charts against the thrust, and the tables, every dwell among them. All of it is
// pure but drawReport, which appends to the element it is handed: nothing here asks the page for
// an element by its id, opens a connection or keeps anything, and it imports charts.js and lines.js
// alone, so that the results page and report.html, one page that opens offline, draw with the same
// code. Every text goes in as text, never as HTML: the description is the operator's words and
// the notes the board's. A number results.json lacks, `null`, is a dash in a table or a fact and
// is left out of a chart, never written as NaN, "undefined" or "null".

import { REHEARSAL, groupDigits } from "./lines.js";
import { make, svgOf, chart, isPlaceable, SERIES_SLOTS } from "./charts.js";

/** The format this page reads: a document of another is refused, never guessed at. */
export const RESULTS_FORMAT = "propeller_prober results 1";

/** **The quantities**, each with its title, its axis's words, its unit and the decimals a table
 *  shows it with: thrust and the two powers to 0.01, as the Run view's table has them, a level
 *  to 0.1 dB; the charts of thrust, power and g/W take 0 in, as magnitudes, a level's does not. */
const THRUST = { name: "thrust_g", title: "Thrust", axis: "Thrust, g", unit: "g", decimals: 2, fromZero: true, position: null };
const POWER = { name: "power_w", title: "Power at the ESC", axis: "Power, W", unit: "W", decimals: 2, fromZero: true, position: null };
const LESS_IDLE = { name: "power_less_idle_w", title: "Power less the ESC's idle draw", axis: "Less idle, W", unit: "W", decimals: 2, fromZero: true, position: null };
const PER_WATT = { name: "grams_per_watt", title: "Thrust per watt, less the idle draw", axis: "g/W", unit: "g/W", decimals: 2, fromZero: true, position: null };
const TOP = { name: "sound_top_dba", title: "The top microphone's level", axis: "Level, dB(A)", unit: "dB(A)", decimals: 1, fromZero: false, position: "top" };
const PLANE = { name: "sound_plane_dba", title: "The plane microphone's level", axis: "Level, dB(A)", unit: "dB(A)", decimals: 1, fromZero: false, position: "plane" };
const BOTTOM = { name: "sound_bottom_dba", title: "The bottom microphone's level", axis: "Level, dB(A)", unit: "dB(A)", decimals: 1, fromZero: false, position: "bottom" };
/** The six of `points` and `deltas`, in results.json's order. */
export const QUANTITIES = [THRUST, POWER, LESS_IDLE, TOP, PLANE, BOTTOM];
/** What each part draws: against the speed, every quantity; the deltas, thrust, power less idle
 *  and each microphone; against the thrust, power less idle, g/W and each microphone. */
const AGAINST_SPEED = [THRUST, POWER, LESS_IDLE, TOP, PLANE, BOTTOM];
const DELTAS_DRAWN = [THRUST, LESS_IDLE, TOP, PLANE, BOTTOM];
const AGAINST_THRUST = [LESS_IDLE, PER_WATT, TOP, PLANE, BOTTOM];

const KINDS = { propeller: "with a propeller", baseline: "a baseline, the motor alone" };
const STATES = { done: "done", ended: "ended early", interrupted: "interrupted by a reset", running: "running", waiting: "stopped, waiting for Retry or End" };
const DIRECTIONS = { normal: "counter-clockwise from above, the ESC's own", reversed: "clockwise from above, reversed" };
/** A row's kind in words, for the rows a flag names. */
const ROW_KINDS = { silence: "the silence", zero_before: "the zero before", zero_turn: "the zero at the turn", zero_after: "the zero after", silence_after: "the silence after" };
/** The two flags results.json lists, in the Run view's words (protocol.md, "The range rule"). */
const FLAGGED = {
  in_range: "the propeller ran out of the cell's range: a larger cell would be needed",
  near_power: "the soft power limit was reached",
};
/** **The base's conditions**, in the order the setup's check sets them side by side: each
 *  member of results.json's `conditions`, the code of the warning it gives when the two differ,
 *  its words in the table, and the warning's own sentence. Never the check's own words, which say
 *  "today" and are wrong for an experiment that is over. */
const CONDITIONS = [
  { member: "date_unix_ms", code: "base_date", words: "The date", warning: "The two dates are more than 30 days apart" },
  { member: "room_temperature_c", code: "base_room", words: "The room, \xb0C", warning: "The two rooms' temperatures are more than 5 \xb0C apart" },
  { member: "supply_rest_mv", code: "base_supply", words: "The supply at rest, mV", warning: "The two supplies' voltages at rest are more than 10 % apart" },
  { member: "firmware", code: "base_firmware", words: "The firmware", warning: "The firmware differs" },
  { member: "pole_pairs", code: "base_pole_pairs", words: "pole_pairs", warning: "pole_pairs differs" },
  { member: "kv", code: "base_kv", words: "kv, RPM per volt", warning: "kv differs" },
  { member: "esc_settings", code: "base_esc_settings", words: "The ESC's settings", warning: "The ESC's settings differ" },
  { member: "esc_rpm_range", code: "base_esc_rpm_range", words: "The ESC's RPM range", warning: "The ESC's RPM range differs" },
];
/** The latest date a JavaScript Date holds, in ms either side of 1970: past it, no date. */
const LATEST_MS = 8.64e15;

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

/** A member as a number, or null: `null`, a missing member, a text, NaN. */
function numberOrNull(value) {
  return isPlaceable(value) ? value : null;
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

/** **A number as a table or a fact shows it**: so many decimals, whole numbers grouped, "3,000";
 *  a dash for `null`, a missing member or anything else that is not a finite number. */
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

/** A difference with its sign, "+4.0"; a dash for none. */
function signed(value, decimals) {
  if (!isPlaceable(value)) {
    return "-";
  }
  return value > 0 ? `+${value.toFixed(decimals)}` : value.toFixed(decimals);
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
 * another format would draw numbers it does not understand.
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
 * **A table of results.json as rows of named values**: `{ columns, rows }`, as `dwells` and
 * `deltas` are, gives an object a row, each value under its column's name and a value the row
 * lacks `null`; anything else gives no rows. Each object has no prototype (`Object.create(null)`),
 * so that a column's name can never reach an object's own machinery.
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

/** One quantity's settled points, as rows: `points` holds its columns once and a list of rows
 *  for each quantity. */
export function pointRows(results, quantity) {
  const points = objectOf(objectOf(results).points);
  return rowsOf({ columns: points.columns, rows: Object.prototype.hasOwnProperty.call(points, quantity) ? points[quantity] : [] });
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

/** "2026-12-06" for a moment in ms since 1970, at an offset from UTC in minutes; a dash for none. */
export function dayOf(unixMs, offsetMinutes) {
  if (!isPlaceable(unixMs) || Math.abs(unixMs) > LATEST_MS) {
    return "-";
  }
  // toISOString writes the moment in UTC: moved by the offset first, its date is the local one.
  // Moved past the last moment a Date holds, as only a hand-edited file can be, it would throw.
  const moved = unixMs + offsetMinutes * 60000;
  if (!isPlaceable(moved) || Math.abs(moved) > LATEST_MS) {
    return "-";
  }
  // A year past 9999, or before 0, is written with a sign and six digits, "+275760-09-12T...",
  // longer than the 24 characters of "2026-12-06T14:52:10.000Z": no date this page can show.
  const written = new Date(moved).toISOString();
  if (written.length !== 24) {
    return "-";
  }
  return written.slice(0, 10);
}

/** The minutes east of UTC an ISO 8601 time ends with, "+01:00" giving 60, "Z" 0; 0 when it
 *  names none, the dates then UTC's. */
function offsetOf(time) {
  const found = /([+-])([0-9]{2}):([0-9]{2})$/.exec(typeof time === "string" ? time : "");
  if (found === null) {
    return 0;
  }
  const minutes = Number(found[2]) * 60 + Number(found[3]);
  return found[1] === "-" ? 0 - minutes : minutes;
}

/** A condition's value as text: the date at the experiment's offset, a number as printed, a text
 *  as it is; a dash for one not known. */
function conditionText(member, value, offsetMinutes) {
  if (member === "date_unix_ms") {
    return dayOf(value, offsetMinutes);
  }
  if (isPlaceable(value)) {
    return String(value);
  }
  return textOf(value);
}

/**
 * **The base's conditions beside the experiment's**, results.json's `base.conditions`: a row for
 * each condition either side knows, { words, experiment, base, warned }, `warned` when
 * `base.warnings` holds its code. None when the base's were not read.
 */
export function baseConditionRows(results) {
  const base = objectOf(objectOf(results).base);
  const conditions = objectOf(base.conditions);
  if (conditions.base === null || typeof conditions.base !== "object") {
    return [];
  }
  const own = objectOf(conditions.experiment);
  const theirs = objectOf(conditions.base);
  const warned = listOf(base.warnings);
  const offset = offsetOf(objectOf(objectOf(results).experiment).started);
  const rows = [];
  for (const condition of CONDITIONS) {
    const experiment = conditionText(condition.member, own[condition.member], offset);
    const other = conditionText(condition.member, theirs[condition.member], offset);
    if (experiment === "-" && other === "-") {
      continue;
    }
    rows.push({ words: condition.words, experiment, base: other, warned: warned.includes(condition.code) });
  }
  return rows;
}

/** "sweep 2" or "sweep 2, attempt 3": an attempt named past its first, as a Retry made it. */
function sweepWords(sweep, attempt) {
  const words = isPlaceable(sweep) ? `sweep ${sweep}` : "sweep -";
  return isPlaceable(attempt) && attempt !== 1 ? `${words}, attempt ${attempt}` : words;
}

/** A row in words: "sweep 1, up leg, point 5", or "sweep 1, the zero at the turn". */
function rowWords(row) {
  const parts = [sweepWords(row.sweep, row.attempt)];
  if (row.kind !== undefined && row.kind !== "dwell") {
    parts.push(wordFor(ROW_KINDS, row.kind));
    return parts.join(", ");
  }
  if (typeof row.leg === "string") {
    parts.push(`${row.leg} leg`);
  }
  parts.push(`point ${isPlaceable(row.index) ? row.index : "-"}`);
  return parts.join(", ");
}

/** A stop of config.json's `stops`, which results.json copies whole: its reason and value, where
 *  it came, and whether the inspection it asked for was confirmed. */
function stopWords(stop) {
  const one = objectOf(stop);
  let words = `A stop: ${textOf(one.reason)}`;
  if (typeof one.value === "string" && one.value !== "") {
    words += `, ${one.value}`;
  } else if (isPlaceable(one.value)) {
    words += `, ${one.value}`;
  }
  if (isPlaceable(one.sweep)) {
    words += `, in ${sweepWords(one.sweep, one.attempt)}`;
    if (typeof one.leg === "string") {
      words += `, ${one.leg} leg`;
    }
    if (isPlaceable(one.point)) {
      words += `, point ${one.point}`;
    }
  }
  if (isPlaceable(one.inspected_us)) {
    words += "; the propeller's inspection was confirmed before Retry";
  }
  return `${words}.`;
}

/**
 * **The warnings, in words**, in the head's order: each zero's drift past 0.1 g, the room's
 * change past 3 dB between the silences, the stops, the rows flagged `in_range` or `near_power`,
 * and each condition in which the base differs, with the two values.
 */
export function warningsOf(results) {
  const report = objectOf(results);
  const warnings = [];
  for (const zero of listOf(report.zeros)) {
    const one = objectOf(zero);
    if (one.drift === true) {
      warnings.push(`The zero drifted in ${sweepWords(one.sweep, one.attempt)}: its zeros spread ${withUnit(numberText(one.spread_g, 3), "g")}, more than 0.1 g, and its thrusts are the less sure.`);
    }
  }
  const room = objectOf(report.room);
  const positions = objectOf(room.positions);
  for (const position of listOf(room.changed)) {
    const name = textOf(position);
    const levels = Object.prototype.hasOwnProperty.call(positions, name) ? objectOf(positions[name]) : {};
    warnings.push(`The room changed by ${signed(levels.change_db, 1)} dB at the ${name} microphone between the silences, ${withUnit(numberText(levels.before_dba, 1), "dB(A)")} before the sweeps and ${withUnit(numberText(levels.after_dba, 1), "dB(A)")} after: its floor held at neither end.`);
  }
  for (const stop of listOf(objectOf(report.experiment).stops)) {
    warnings.push(stopWords(stop));
  }
  for (const entry of listOf(report.flagged)) {
    const one = objectOf(entry);
    const where = rowWords(one);
    const speed = isPlaceable(one.target_rpm) ? `, at ${targetText(one.target_rpm)} RPM` : "";
    const what = Object.prototype.hasOwnProperty.call(FLAGGED, one.flag) ? FLAGGED[one.flag] : `the flag ${textOf(one.flag)}`;
    warnings.push(`In ${where}${speed}, ${what}.`);
  }
  const base = objectOf(report.base);
  const conditions = objectOf(base.conditions);
  const offset = offsetOf(objectOf(report.experiment).started);
  for (const code of listOf(base.warnings)) {
    let condition = null;
    for (const known of CONDITIONS) {
      if (known.code === code) {
        condition = known;
      }
    }
    if (condition === null) {
      warnings.push(`The base's conditions differ: ${textOf(code)}.`);
      continue;
    }
    const own = conditionText(condition.member, objectOf(conditions.experiment)[condition.member], offset);
    const theirs = conditionText(condition.member, objectOf(conditions.base)[condition.member], offset);
    warnings.push(`${condition.warning}: ${own} in this experiment, ${theirs} in the base.`);
  }
  return warnings;
}

/**
 * **The base in words when there are no deltas**, or null when there are: none named, by
 * config.json or for this report; or named and not read, not on the card -- the board's note
 * says so -- or its points.csv unreadable, the notes saying why.
 */
export function baseWords(results) {
  const report = objectOf(results);
  const base = objectOf(report.base);
  const id = typeof base.id === "string" && base.id !== "" ? base.id : null;
  if (id === null) {
    return base.source === "command" ? "No base: this report was made against none." : "No base: the experiment's config.json names none.";
  }
  if (base.found === true) {
    return null;
  }
  let notOnTheCard = false;
  for (const note of listOf(report.notes)) {
    if (typeof note === "string" && note.startsWith(`the base ${id} is not on the card`)) {
      notOnTheCard = true;
    }
  }
  return notOnTheCard ? `The base, ${id}, is not on the card: no deltas.` : `The base, ${id}, was not read: no deltas. The notes above say why.`;
}

/** A sweep's colour slot, 1 to 8; "later" past the eighth, or for a row with no sweep. */
function slotOf(sweep) {
  return Number.isInteger(sweep) && sweep >= 1 && sweep <= SERIES_SLOTS ? sweep : "later";
}

/**
 * **A chart's series from dwell rows**: one a leg of each sweep's attempt, in the order they
 * first came, the up legs before the down legs, so that a down leg's open ring is drawn over a
 * filled one; each point { x, y, title, mark }, an aborted dwell an x. The experiment's series
 * take their sweep's colour slot, the attempts of one sweep sharing it; the base's are "base",
 * without titles, as they have no marks. A dwell whose x or y is null stays in the list, and
 * charts.js leaves it out.
 */
export function seriesOf(rows, xQuantity, yQuantity, isBase) {
  const byLeg = new Map();
  const order = [];
  for (const row of rows) {
    const key = `${row.sweep} ${row.attempt} ${row.leg}`;
    if (!byLeg.has(key)) {
      const made = { leg: row.leg, points: [], style: isBase ? "base" : slotOf(row.sweep), joined: true };
      byLeg.set(key, made);
      order.push(made);
    }
    const flags = flagsOf(row.flags);
    let mark = row.leg === "down" ? "down" : "up";
    if (flags.includes("aborted")) {
      mark = "aborted";
    }
    let title = "";
    if (!isBase) {
      const shownFlags = flags.length === 0 ? "" : ` (${flags.join(", ")})`;
      title = `${rowWords(row)}: ${withUnit(numberText(row[xQuantity.name], xQuantity.decimals), xQuantity.unit)}, `
        + `${withUnit(numberText(row[yQuantity.name], yQuantity.decimals), yQuantity.unit)}${shownFlags}`;
      title = title.charAt(0).toUpperCase() + title.slice(1);
    }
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

/** The lowest and highest of a column over two sets of rows, as [low, high], or null for none:
 *  the axis the charts of one part share. */
function spanOf(first, second, name) {
  let low = Infinity;
  let high = -Infinity;
  for (const rows of [first, second]) {
    for (const row of rows) {
      const value = row[name];
      if (isPlaceable(value)) {
        low = Math.min(low, value);
        high = Math.max(high, value);
      }
    }
  }
  return low <= high ? [low, high] : null;
}

/** A microphone's dotted line: the room's floor, the energy mean of the silences before and after
 *  the sweeps; the one silence's level when only one has one; none without a level. */
function floorOf(results, position) {
  const positions = objectOf(objectOf(objectOf(results).room).positions);
  const levels = Object.prototype.hasOwnProperty.call(positions, position) ? objectOf(positions[position]) : {};
  const before = numberOrNull(levels.before_dba);
  const after = numberOrNull(levels.after_dba);
  if (before !== null && after !== null && isPlaceable(levels.floor_dba)) {
    return { value: levels.floor_dba, label: "the room's floor" };
  }
  if (before !== null) {
    return { value: before, label: "the silence" };
  }
  if (after !== null) {
    return { value: after, label: "the silence after" };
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

/** A group's heading row across a table. */
function groupRow(text, span) {
  const row = make("tr", "group", "");
  const header = make("th", "", text);
  header.colSpan = span;
  header.setAttribute("scope", "colgroup");
  row.append(header);
  return row;
}

/** A list of texts, each an item; none, the words for none. */
function textList(className, texts, none) {
  if (texts.length === 0) {
    return make("p", "report-hint", none);
  }
  const list = make("ul", "report-list", "");
  for (const text of texts) {
    list.append(make("li", className, text));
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

/** **A part's legend**: each sweep's colour, the legs' marks, an aborted dwell's x, the base's
 *  grey line and the dotted reference, each only when the part draws one. */
function legend(sweeps, aborted, baseWordsShown, referenceWords) {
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
  if (baseWordsShown !== null) {
    list.append(keyItem(key(true, svgOf("line", { class: "chart-line base", x1: 1, y1: 6, x2: 23, y2: 6 }, "")), baseWordsShown));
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

/** The propeller in words, its parts that are known: "p08a, 100 mm, 2 blades, PLA"; a dash for none. */
function propellerWords(propeller) {
  const one = objectOf(propeller);
  const parts = [];
  if (typeof one.id === "string" && one.id !== "") {
    parts.push(one.id);
  }
  if (isPlaceable(one.diameter_mm)) {
    parts.push(`${one.diameter_mm} mm`);
  }
  if (isPlaceable(one.blades)) {
    parts.push(one.blades === 1 ? "1 blade" : `${one.blades} blades`);
  }
  if (typeof one.material === "string" && one.material !== "") {
    parts.push(one.material);
  }
  return parts.length === 0 ? "-" : parts.join(", ");
}

/** The sweep's points in words: "3,000 to 7,000 RPM, 1,000 up and 1,000 down, the down leg from
 *  500 below the top", each number a dash where it is missing. */
function pointsWords(sweep) {
  const one = objectOf(sweep);
  return `${numberText(one.start_rpm, 0)} to ${numberText(one.top_rpm, 0)} RPM, steps of ${numberText(one.step_up_rpm, 0)} up and ${numberText(one.step_down_rpm, 0)} down, `
    + `the down leg from ${numberText(one.down_offset_rpm, 0)} below the top`;
}

/** A rule's two thrusts: "115.00 g of lift, or 61.98 g of push"; a dash for each not known. */
function bothWays(lift, push) {
  const pushed = isPlaceable(push) ? withUnit(numberText(Math.abs(push), 2), "g of push") : "-";
  return `${withUnit(numberText(lift, 2), "g of lift")}, or ${pushed}`;
}

/** The base as the facts name it: its id, kind, name and a dry run; or why there is none. */
function baseFact(results) {
  const base = objectOf(results.base);
  const none = baseWords(results);
  if (none !== null) {
    return none;
  }
  const parts = [textOf(base.id), wordFor(KINDS, base.kind), textOf(base.name)];
  if (base.dry_run === true) {
    parts.push(REHEARSAL);
  }
  if (base.source === "command") {
    parts.push("named for this report");
  }
  return parts.join(", ");
}

/** **The head**: a table of facts, the warnings, the base's conditions beside the experiment's,
 *  and the report's notes. */
function headPart(results) {
  const experiment = objectOf(results.experiment);
  const propeller = objectOf(experiment.propeller);
  const sweep = objectOf(experiment.sweep);
  const head = objectOf(results.head);
  const section = part("Facts and warnings");
  const facts = make("dl", "report-facts", "");
  const add = (term, value) => {
    facts.append(make("dt", "", term), make("dd", "", value));
  };
  add("Started", textOf(experiment.started));
  add("Finished", textOf(experiment.finished));
  add("The firmware", textOf(experiment.firmware));
  add("The motor turned", wordFor(DIRECTIONS, experiment.direction));
  add("The propeller", propellerWords(propeller));
  add("Weighed on the stand", withUnit(numberText(head.weighed_mass_g, 3), "g"));
  add("Its strength limit", withUnit(numberText(propeller.strength_limit_rpm, 0), "RPM"));
  add("The points", pointsWords(sweep));
  add("Each dwell", withUnit(numberText(sweep.dwell_s, 0), "s"));
  add("Sweeps", numberText(sweep.sweeps, 0));
  add("The speed cap", withUnit(numberText(sweep.speed_cap_rpm, 0), "RPM"));
  add("The supply kept", `${withUnit(numberText(head.supply_voltage_mv, 0), "mV")}, the ${withUnit(numberText(head.supply_setting_v, 0), "V")} setting`);
  add("Its top speed, unloaded", withUnit(numberText(head.supply_top_rpm, 0), "RPM"));
  // The ceiling at the experiment's voltage, as no file records an arming's own: while armed,
  // motor.rs works it out again at each INA226 reading from the loaded voltage.
  add("The throttle ceiling", `${withUnit(numberText(head.throttle_max, 0), "of 1999")} at the experiment's voltage; while armed, the stand works the ceiling out again at each INA226 reading from the loaded voltage, so under load it was higher by the supply's sag`);
  add("The soft power limit", `${withUnit(numberText(head.soft_limit_w, 2), "W")} at the experiment's voltage`);
  add("The charger's current", withUnit(numberText(head.charger_current_ma, 0), "mA"));
  add("The cell's rating", withUnit(numberText(head.cell_rating_g, 0), "g"));
  add("The range rule turns the up leg at", bothWays(head.range_thrust_g, head.range_push_g));
  add("The force stop acts at", bothWays(head.force_thrust_g, head.force_push_g));
  add("The base", baseFact(results));
  const made = typeof results.made === "string" && results.made !== "" ? results.made : "the stand's clock not set";
  add("The report made", `${made}, by ${textOf(results.made_by)}`);
  section.append(facts);
  section.append(make("h3", "", "Warnings"));
  // Said as what is absent, never as what held: a run with one silence, or no zero, has no
  // change of the room or drift to show, which is not a room that held or a zero that did not.
  section.append(textList("report-warning", warningsOf(results), "None of these: a zero's drift, a change of the room between the two silences, a stop, a flagged row, a condition in which the base differs."));
  const conditions = baseConditionRows(results);
  if (conditions.length > 0) {
    section.append(make("h3", "", "The base's conditions beside this experiment's"));
    const rows = [];
    for (const row of conditions) {
      const line = make("tr", row.warned ? "warned" : "", "");
      const header = make("th", "words", row.words);
      header.setAttribute("scope", "row");
      // The warned row is marked in its last cell's words too, never by its tint alone.
      line.append(header, cell("td", row.experiment, true), cell("td", row.base, true), cell("td", row.warned ? "warned" : "", true));
      rows.push(line);
    }
    section.append(table(["Condition", "This experiment", "The base", "Check"], [0, 1, 2, 3], rows));
  }
  const notes = [];
  for (const note of listOf(results.notes)) {
    if (typeof note === "string" && note !== "") {
      notes.push(note);
    }
  }
  if (notes.length > 0) {
    section.append(make("h3", "", "The report's notes"));
    section.append(textList("", notes, ""));
  }
  return section;
}

/** The words a chart gives a screen reader: what it draws, and where its numbers are. */
function chartLabel(title, count, baseCount) {
  const base = baseCount > 0 ? `, and the base's ${baseCount} as a grey line` : "";
  return `${title}: ${count} ${count === 1 ? "dwell" : "dwells"} of this experiment${base}; every number is in the tables below.`;
}

/** The words a part says for the charts it leaves out, each with nothing to draw: `why`, in the
 *  part's own terms, then their titles. */
function leftOut(why, titles) {
  if (titles.length === 0) {
    return null;
  }
  const lowered = [];
  for (const title of titles) {
    lowered.push(title.charAt(0).toLowerCase() + title.slice(1));
  }
  return make("p", "report-hint", `Not drawn, as ${why}: ${lowered.join("; ")}.`);
}

/** A chart's title: the quantity, then what it is drawn against, set off by commas when the
 *  quantity's own words hold one, so that "less" never runs into "against". */
function titleOf(words, against) {
  return words.includes(",") ? `${words}, against the ${against}` : `${words} against the ${against}`;
}

/** **Dwells against one quantity**, the speed or the thrust: a chart for each of `quantities`
 *  the experiment has, the base's dwells in grey beneath; a level's with the room's floor, the
 *  thrust's with the range rule's lines, lifting always and pushing when one of the experiment's
 *  own thrusts is below 0. Neither line stretches the thrust axis, which a rule's thrust far above
 *  a small propeller's would flatten: one beyond the thrusts drawn is named under the chart. */
function againstPart(title, results, dwells, baseDwells, xQuantity, xLabel, quantities) {
  const section = part(title);
  const head = objectOf(results.head);
  const base = objectOf(results.base);
  const across = spanOf(dwells, baseDwells, xQuantity.name);
  const charts = make("div", "charts", "");
  const missing = [];
  let referenced = false;
  for (const quantity of quantities) {
    const count = placed(dwells, xQuantity.name, quantity.name);
    if (count === 0) {
      missing.push(quantity.title);
      continue;
    }
    const baseCount = placed(baseDwells, xQuantity.name, quantity.name);
    const references = [];
    if (quantity === THRUST) {
      if (isPlaceable(head.range_thrust_g)) {
        references.push({ value: head.range_thrust_g, label: `the range rule, lifting, at ${numberText(head.range_thrust_g, 2)} g`, stretches: false });
      }
      // Pushing on the experiment's own thrusts alone: a baseline's, the motor alone, sit about 0
      // with noise either side, and a base's thrust below 0 says nothing of this propeller.
      let pushes = false;
      for (const row of dwells) {
        if (isPlaceable(row.thrust_g) && row.thrust_g < 0) {
          pushes = true;
        }
      }
      if (pushes && isPlaceable(head.range_push_g)) {
        references.push({ value: head.range_push_g, label: `the range rule, pushing, at ${numberText(head.range_push_g, 2)} g`, stretches: false });
      }
    }
    if (quantity.position !== null) {
      const floor = floorOf(results, quantity.position);
      if (floor !== null) {
        references.push(floor);
      }
    }
    const chartTitle = titleOf(quantity.title, xQuantity === THRUST ? "thrust" : "speed");
    // The base's legs first, as charts.js draws every base line beneath the experiment's.
    const series = [...seriesOf(baseDwells, xQuantity, quantity, true), ...seriesOf(dwells, xQuantity, quantity, false)];
    const figure = chart({
      title: chartTitle,
      label: chartLabel(chartTitle, count, baseCount),
      x: { label: xLabel, fromZero: xQuantity === THRUST, range: across },
      y: { label: quantity.axis, fromZero: quantity.fromZero },
      series,
      references,
      empty: "",
    });
    // The legend names the dotted line only when a chart of the part draws one: a rule's thrust
    // beyond the axis is said under its chart instead, with no line.
    if (figure.dataset.references !== undefined) {
      referenced = true;
    }
    charts.append(figure);
  }
  if (charts.children.length === 0) {
    section.append(make("p", "", xQuantity === THRUST
      ? "No dwell has a thrust, as when the cell is missing or not calibrated: nothing is drawn against it."
      : "No dwell has a speed and a value to draw."));
    return section;
  }
  const found = sweepsOf(dwells);
  const baseShown = baseDwells.length === 0 ? null
    : `the base, ${textOf(base.id)}, its legs as a thin grey line without markers${base.dry_run === true ? ": a simulated run, its speeds simulated" : ""}`;
  const referenceShown = referenced ? "a dotted line: the range rule's thrust, the room's floor, or the one silence's level" : null;
  section.append(legend(found.sweeps, found.aborted, baseShown, referenceShown), charts);
  // The base's dwells may have the value: a chart is left out for want of this experiment's.
  const missed = leftOut("no dwell of this experiment has the value", missing);
  if (missed !== null) {
    section.append(missed);
  }
  return section;
}

/** **The deltas to the base**: each settled point's difference from the base's value at its
 *  speed, against the speed, with the zero line, the base's own value; the points outside the
 *  base's speeds, `no_base`, in the table alone, as nothing is extrapolated. Without a base, why. */
function deltasPart(results, speedLabel) {
  const section = part("Deltas to the base");
  const none = baseWords(results);
  if (none !== null) {
    section.append(make("p", "", none));
    return section;
  }
  const rows = rowsOf(objectOf(results).deltas);
  const across = spanOf(rows, [], "rpm");
  const charts = make("div", "charts", "");
  const missing = [];
  let outside = 0;
  for (const row of rows) {
    if (row.note === "no_base") {
      outside += 1;
    }
  }
  for (const quantity of DELTAS_DRAWN) {
    const points = [];
    for (const row of rows) {
      if (row.quantity !== quantity.name || row.note !== "") {
        continue;
      }
      const percent = isPlaceable(row.delta_percent) ? `, ${signed(row.delta_percent, 1)} %` : "";
      points.push({
        x: row.rpm,
        y: row.delta,
        mark: "point",
        title: `${numberText(row.rpm, 0)} RPM: ${signed(row.delta, quantity.decimals)} ${quantity.unit === "dB(A)" ? "dB" : quantity.unit}${percent}`,
      });
    }
    const count = placed(points, "x", "y");
    if (count === 0) {
      missing.push(`${quantity.title}, less the base's`);
      continue;
    }
    const chartTitle = titleOf(`${quantity.title}, less the base's`, "speed");
    charts.append(chart({
      title: chartTitle,
      label: `${chartTitle}: ${count} settled ${count === 1 ? "point" : "points"}; every number is in the deltas' table below.`,
      x: { label: speedLabel, fromZero: false, range: across },
      y: { label: `Delta, ${quantity.unit === "dB(A)" ? "dB" : quantity.unit}`, fromZero: false },
      series: [{ points, style: 1, joined: true }],
      references: [{ value: 0, label: "the base's value" }],
      empty: "",
    }));
  }
  if (charts.children.length === 0) {
    section.append(make("p", "", "No settled point lies within the base's speeds: no delta to draw."));
  } else {
    section.append(make("p", "report-hint", "Each settled point, its legs, sweeps and attempts pooled, less the base's value at its speed, read between the two of the base's settled points about it; the dotted line is the base's own value."));
    section.append(charts);
  }
  if (outside > 0) {
    section.append(make("p", "report-hint", `${outside} of the deltas lie outside the base's speeds, "no base": in the table alone, as nothing is extrapolated.`));
  }
  const missed = leftOut("no settled point has a delta", missing);
  if (missed !== null) {
    section.append(missed);
  }
  return section;
}

/** The settled points' table, a group of rows for each quantity that has some. */
function pointsTable(results) {
  const rows = [];
  for (const quantity of QUANTITIES) {
    const points = pointRows(results, quantity.name);
    if (points.length === 0) {
      continue;
    }
    rows.push(groupRow(`${quantity.title}, ${quantity.unit}`, 7));
    for (const point of points) {
      rows.push(tableRow("", [targetText(point.target_rpm), numberText(point.rpm, 0), numberText(point.value, quantity.decimals),
        numberText(point.low, quantity.decimals), numberText(point.high, quantity.decimals), numberText(point.sweeps, 0), numberText(point.dwells, 0)], []));
    }
  }
  if (rows.length === 0) {
    return make("p", "report-hint", "No settled point.");
  }
  return table(["Target, RPM", "Speed, RPM", "Mean", "Lowest sweep's", "Highest sweep's", "Sweeps", "Dwells"], [], rows);
}

/** The deltas' table, a group of rows for each quantity, in results.json's order within it. */
function deltasTable(results) {
  const all = rowsOf(objectOf(results).deltas);
  const rows = [];
  for (const quantity of QUANTITIES) {
    let first = true;
    const unit = quantity.unit === "dB(A)" ? "dB" : quantity.unit;
    for (const delta of all) {
      if (delta.quantity !== quantity.name) {
        continue;
      }
      if (first) {
        rows.push(groupRow(`${quantity.title}, ${unit}`, 7));
        first = false;
      }
      const note = delta.note === "no_base" ? "outside the base's speeds" : textOf(delta.note);
      rows.push(tableRow("", [targetText(delta.target_rpm), numberText(delta.rpm, 0), numberText(delta.value, quantity.decimals),
        numberText(delta.base_value, quantity.decimals), signed(delta.delta, quantity.decimals), signed(delta.delta_percent, 1), note === "-" ? "" : note], [6]));
    }
  }
  if (rows.length === 0) {
    return make("p", "report-hint", "No delta.");
  }
  return table(["Target, RPM", "Speed, RPM", "Value", "The base's", "Delta", "Delta, %", "Note"], [6], rows);
}

/** **Every dwell's row**, in a `<details>` folded until asked for: the flags in words, an aborted
 *  dwell greyed. The table is made at the first opening, the `toggle` event a `<details>` fires
 *  when it opens or closes, not before: the largest experiment's 1,200 dwells and its base's are
 *  some 34,000 cells, most of a report's elements, and a folded table needs none of them. */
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
      lines.push(tableRow(flags.includes("aborted") ? "aborted" : "", [numberText(row.sweep, 0), numberText(row.attempt, 0), textOf(row.leg), numberText(row.index, 0),
        targetText(row.target_rpm), numberText(row.rpm, 0), numberText(row.thrust_g, 2), numberText(row.power_w, 2), numberText(row.power_less_idle_w, 2),
        numberText(row.sound_top_dba, 1), numberText(row.sound_plane_dba, 1), numberText(row.sound_bottom_dba, 1), numberText(row.grams_per_watt, 2), flags.join(", ")], [2, 13]));
    }
    details.append(table(["Sweep", "Attempt", "Leg", "Point", "Target, RPM", "Speed, RPM", "Thrust, g", "Power, W", "Less idle, W", "Top, dB(A)", "Plane, dB(A)",
      "Bottom, dB(A)", "g/W", "Flags"], [2, 13], lines));
  });
  return details;
}

/** **The tables**: the settled points with their ranges, the deltas, and every dwell, the base's
 *  too, each folded. */
function tablesPart(results, dwells, baseDwells) {
  const section = part("The numbers");
  section.append(make("h3", "", "The settled points"));
  section.append(make("p", "report-hint", "Each target's settled dwells, unsettled and aborted ones left out, their legs, sweeps and attempts pooled: the mean speed and value, and with two sweeps or more the lowest and highest of the sweeps' own means."));
  section.append(pointsTable(results));
  if (baseWords(results) === null) {
    section.append(make("h3", "", "The deltas to the base"));
    section.append(deltasTable(results));
  }
  section.append(dwellsTable(`Every dwell: ${dwells.length}`, dwells));
  if (baseDwells.length > 0) {
    section.append(dwellsTable(`The base's dwells: ${baseDwells.length}`, baseDwells));
  }
  return section;
}

/**
 * **The report drawn into `container`**, appended in order: the header; the head, its facts and
 * warnings; the charts against the speed; the deltas to the base; the charts against the thrust;
 * the tables. `results` is readResults's object; a member it lacks or holds as `null` is a dash or
 * is left out, as each part says, never a failure.
 */
export function drawReport(container, results) {
  const report = objectOf(results);
  const dwells = rowsOf(report.dwells);
  const baseDwells = rowsOf(objectOf(report.base).dwells);
  const speedLabel = objectOf(report.experiment).dry_run === true ? "Speed, simulated, RPM" : "Speed, RPM";
  const speed = { name: "rpm", unit: "RPM", decimals: 0 };
  container.append(
    headerPart(report),
    headPart(report),
    againstPart("Against the speed", report, dwells, baseDwells, speed, speedLabel, AGAINST_SPEED),
    deltasPart(report, speedLabel),
    againstPart("Against the thrust", report, dwells, baseDwells, THRUST, "Thrust, g", AGAINST_THRUST),
    tablesPart(report, dwells, baseDwells),
  );
}
