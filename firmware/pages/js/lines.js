// propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License
//
// lines.js: the stand's line format (doc/protocol.md, "Transport", the Lines row): a board's line
// parsed, a command built or refused, a value or a refusal as the pages show it. Pure functions, no
// page and no socket, so that tests.html checks them all.

/** The longest line a page may send. A longer one makes the board close the socket, which in a
 *  run is a heartbeat stop: so it is refused here and never sent. */
export const LONGEST_COMMAND_BYTES = 200;
const FREE_TEXT_FIELDS = ["text", "description"];
const PRINTABLE = /^[\x20-\x7e]*$/;

/**
 * A board's line, read as the firmware's lines.rs reads one: the first word is its name; a later
 * word with `=` is a field, split at its first `=` (base64 keeps its padding); a word without one
 * goes to `words`, in order; `text=` or `description=` takes the rest of the line, spaces and all.
 * `-` is no value, kept as null. The fields are a Map, so that a field named like a property every
 * object has ("constructor") is just another key.
 */
export function parseLine(text) {
  let rest = String(text).replace(/[\r\n]+$/, "");
  const line = { name: "", words: [], fields: new Map(), text: rest };
  const firstSpace = rest.indexOf(" ");
  line.name = firstSpace < 0 ? rest : rest.slice(0, firstSpace);
  rest = firstSpace < 0 ? "" : rest.slice(firstSpace + 1);
  while (rest.length > 0) {
    const freeText = FREE_TEXT_FIELDS.find((key) => rest.startsWith(key + "="));
    if (freeText !== undefined) {
      line.fields.set(freeText, noValueForDash(rest.slice(freeText.length + 1)));
      return line;
    }
    const nextSpace = rest.indexOf(" ");
    const word = nextSpace < 0 ? rest : rest.slice(0, nextSpace);
    rest = nextSpace < 0 ? "" : rest.slice(nextSpace + 1);
    const equals = word.indexOf("=");
    if (equals > 0) {
      line.fields.set(word.slice(0, equals), noValueForDash(word.slice(equals + 1)));
    } else if (word !== "") {
      line.words.push(word);
    }
  }
  return line;
}

function noValueForDash(value) {
  return value === "-" ? null : value;
}

/** A field as a page shows it, `-` without a line, without the field (a firmware older than the
 *  page) or without a value: never fails. */
export function shown(line, name) {
  const value = line === null || line === undefined ? null : line.fields.get(name);
  return value === null || value === undefined ? "-" : value;
}

/** **A text the board sent as one word, back to its text**: a space written `%20` and a percent
 *  `%25` (crates/experiment's `line_value`), as a value in the middle of a line must be one word;
 *  `-` stays `-`. */
export function wordText(value) {
  return String(value).replace(/%2[05]/g, (code) => (code === "%20" ? " " : "%"));
}

/** A field as a number, or null. */
export function numberOf(line, name) {
  const text = shown(line, name);
  const number = Number(text);
  return text === "-" || text.trim() === "" || !Number.isFinite(number) ? null : number;
}

/** Why a line must not be sent, or null. An empty one too: the board would not answer it, and
 *  the page's one command in flight would wait for ever. */
export function lineRefusal(line) {
  if (typeof line !== "string" || line.trim() === "") {
    return "an empty line, which the board would not answer";
  }
  if (!PRINTABLE.test(line)) {
    return "printable ASCII only";
  }
  if (line.length > LONGEST_COMMAND_BYTES) {
    return `${line.length} bytes, and a line is at most ${LONGEST_COMMAND_BYTES}`;
  }
  return null;
}

/**
 * A command from its words and [key, value] fields: buildCommand(["set"], [["kp", "0.05"]]) gives
 * { line: "set kp=0.05", refusal: null }. A value is one word, since the board splits fields at
 * spaces, but for a last `text` or `description`. Refused, `line` is null and `refusal` names the
 * field, never its value, which may be a passphrase.
 */
export function buildCommand(words, fields = []) {
  const parts = [];
  for (const word of words) {
    if (!isOneWord(word)) {
      return { line: null, refusal: `"${word}" is not one word` };
    }
    parts.push(word);
  }
  for (let index = 0; index < fields.length; index += 1) {
    const [key, value] = fields[index];
    const text = String(value);
    const isFreeText = FREE_TEXT_FIELDS.includes(key);
    let refusal = null;
    if (!isOneWord(key)) {
      refusal = `"${key}" is not a field's name`;
    } else if (text === "") {
      refusal = `${key} has no value`;
    } else if (isFreeText && index !== fields.length - 1) {
      refusal = `${key} must come last`;
    } else if (!isFreeText && text.includes(" ")) {
      refusal = `${key}: no spaces in a value`;
    }
    if (refusal !== null) {
      return { line: null, refusal };
    }
    parts.push(`${key}=${text}`);
  }
  const line = parts.join(" ");
  const refusal = lineRefusal(line);
  return refusal === null ? { line, refusal } : { line: null, refusal };
}

function isOneWord(text) {
  return typeof text === "string" && text !== "" && !text.includes(" ") && !text.includes("=");
}

/** "0,05", as some phones' keyboards type it, as "0.05" for the board's C locale. Not "1,000" or
 *  "-26,000": one to three digits, the first not 0, then a comma and exactly three digits, may
 *  group thousands, so the text goes as typed and the board refuses it as not a number. Any other
 *  text, `top,plane` among them, as typed. */
export function withDecimalPoint(text) {
  if (/^-?[1-9][0-9]{0,2},[0-9]{3}$/.test(text)) {
    return text;
  }
  return /^-?[0-9]+,[0-9]+$/.test(text) ? text.replace(",", ".") : text;
}

/** A line with any passphrase hidden: it is never on a page (protocol.md, Security). It runs to
 *  the next field `wifi set` takes, or to the end of the line, so that one typed with a space in it
 *  is hidden whole. */
export function withPassphraseHidden(line) {
  return line.replace(/passphrase=.*?(?= (?:name|passphrase|channel|power_dbm|address)=|$)/g, "passphrase=(not shown)");
}

const DECIMAL = /^-?(?:[0-9]+\.?[0-9]*|\.[0-9]+)$/;

/** Whether a value typed is the value in use: as numbers when both are written as decimals
 *  ("100.0" and "100"), else as text; `-`, no value, as an empty field. */
export function sameValue(typed, inUse) {
  const left = typed === "-" ? "" : String(typed).trim();
  const right = inUse === "-" ? "" : String(inUse).trim();
  if (DECIMAL.test(left) && DECIMAL.test(right)) {
    return Number(left) === Number(right);
  }
  return left === right;
}

/** "26059" as "26,059"; anything but a whole number as it is. */
export function groupDigits(text) {
  const value = String(text);
  if (!/^-?[0-9]+$/.test(value)) {
    return value;
  }
  let digits = value.replace("-", "");
  const groups = [];
  while (digits.length > 3) {
    groups.unshift(digits.slice(-3));
    digits = digits.slice(0, -3);
  }
  groups.unshift(digits);
  return (value.startsWith("-") ? "-" : "") + groups.join(",");
}

export function voltsFromMillivolts(millivolts) {
  return millivolts === null ? "-" : `${(millivolts / 1000).toFixed(2)} V`;
}

/** The card's megabytes, of 10^6 bytes as the firmware counts them. */
export function sizeFromMegabytes(megabytes) {
  if (megabytes === null) {
    return "-";
  }
  return megabytes < 1000 ? `${megabytes} MB` : `${(megabytes / 1000).toFixed(1)} GB`;
}

/** A file's bytes as "999 bytes", "12.3 KB", "4.5 MB" or "1.20 GB", in powers of 1,000 as the
 *  card's megabytes are counted; `-` for none. Each unit up to what would round to 1,000 of it. */
export function sizeFromBytes(bytes) {
  if (bytes === null || !Number.isFinite(bytes)) {
    return "-";
  }
  if (bytes < 1000) {
    return `${bytes} bytes`;
  }
  if (bytes < 999950) {
    return `${(bytes / 1e3).toFixed(1)} KB`;
  }
  return bytes < 999950000 ? `${(bytes / 1e6).toFixed(1)} MB` : `${(bytes / 1e9).toFixed(2)} GB`;
}

/** A dry run, in the same words wherever a view shows one, beside stand.css's `.rehearsal` mark:
 *  a simulated run's files must never be taken for a measurement. */
export const REHEARSAL = "a simulated run: the motor never turns";

/** A reply that was not `ok`, in words, as every view says it. The page's own answers have no
 *  line: a command cut off by a close may have acted, one never sent did not. */
export function refusalText(reply) {
  if (reply.code === "no_answer") {
    return "No answer: the connection closed first, and the command may have acted. Read again once the page has joined again.";
  }
  if (reply.line === null) {
    return `Not sent: ${reply.text}.`;
  }
  return `Refused, ${reply.code}: ${reply.text}`;
}

/** Seconds as "45 s", "12 min 5 s", "3 h 12 min" or "2 d 5 h". */
export function durationFromSeconds(seconds) {
  if (seconds === null) {
    return "-";
  }
  const whole = Math.max(0, Math.round(seconds));
  const days = Math.floor(whole / 86400);
  const hours = Math.floor(whole / 3600) % 24;
  const minutes = Math.floor(whole / 60) % 60;
  if (days > 0) {
    return `${days} d ${hours} h`;
  }
  if (hours > 0) {
    return `${hours} h ${minutes} min`;
  }
  return minutes > 0 ? `${minutes} min ${whole % 60} s` : `${whole} s`;
}
