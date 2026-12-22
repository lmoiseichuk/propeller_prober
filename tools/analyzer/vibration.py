# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""**The vibration's watch and ceiling in a run, and the run's stops** (doc/protocol.md, "The watch",
"Limits" and "config.json"; doc/analysis.md, "The analyzer").

The board stops a run on vibration two ways: the watch's rule `watch_vibration`, an axis's 50 ms
level more than its band above its running median in a dwell for 0.5 s, and the ceiling
`vibration_high`, any axis's RMS over 0.5 s above `vibration_limit_g` wherever the motor turns. Each
experiment runs with its own, its config.json's `vibration` member, which the draft took from the
kept parameters of the same names and the operator may have changed; the thrust rule's floor,
`watch_thrust_floor_g`, is a kept parameter among `parameters`. This module reads them and words
them for the report's facts ([`settings`], [`settings_words`], [`thrust_floor_words`]); words each
of config.json's `stops` as the report says it, a reason it does not know given as it is, never an
error ([`stop_words`]); and gives the limits' part of the report's section on vibration, which the
analyzer writes with its charts and the sensor's rail: the words on the watch and the ceiling
([`limits_words`]) and each dwell's highest axis as a share of the ceiling ([`ceiling_cell`]).

**A dwell's level is over 10 s, the ceiling's over 0.5 s**: a dwell under the ceiling may still have
held 0.5 s above it, which the board would have stopped; one near it says the propeller runs close
to it. The section's column of the highest axis against the ceiling, in %, says how near.

Nothing here imports the analyzer, which is the program: the analyzer hands in the values, and
writes the section's tables and charts itself, so that the section reads and looks as the rest of
the report.
"""
import math

#: **The report's section's heading**, an experiment's `###` part (the analyzer's `REPORT_HEADINGS`).
HEADING = "Vibration"
#: **config.json's member of the experiment's own**, and its three members, the draft's fields.
MEMBER = "vibration"
SETTINGS = ("watch_vibration_percent", "watch_vibration_floor_g", "vibration_limit_g")
#: **points.csv's column of the watch's vibration rule**, appended last by firmware 0.6, after each room
#: sensor's reading made the room's; a folder from before it has none.
WATCH_COLUMN = "watch_vibration"
#: How long the watch's rule must hold, and the ceiling's window: 0.5 s each.
HOLD_S = 0.5
#: **The axes**, in points.csv's order, and their columns.
AXES = ("x", "y", "z")
LEVEL_COLUMNS = tuple(f"vibration_{axis}_mg" for axis in AXES)
#: **A dwell this near the ceiling is marked**, its highest axis's 10 s level at 90 % of it or more:
#: its 0.5 s windows reach higher than its mean.
NEAR_SHARE = 0.9

#: **The stop reasons the board writes** (protocol.md, "Limits"), each in the report's words, the
#: value's unit after it; the vibration ceiling's own value is read apart ([`ceiling_words`]).
REASONS = {
    "overspeed": ("overspeed", "RPM"),
    "force_limit": ("the force limit", "g"),
    "esc_silent": ("the ESC silent", "ms"),
    "ina226_silent": ("the INA226 silent", "ms"),
    "no_rotation": ("no rotation", "ms"),
    "supply_high": ("the supply too high", "mV"),
    "supply_low": ("the supply too low", "mV"),
    "current_high": ("the current too high", "mA"),
    "power_high": ("the hard power limit", "W"),
    "vibration_high": ("the vibration ceiling", ""),
    "heartbeat": ("the last client lost", "ms"),
    "watch_thrust": ("the watch's thrust rule", "%"),
    "watch_power": ("the watch's power rule", "%"),
    "watch_sound": ("the watch's sound rule", "dB"),
    "watch_speed": ("the watch's speed rule", "%"),
    "watch_vibration": ("the watch's vibration rule", "%"),
    "trip": ("trip", ""),
    "client": ("a client's stop", ""),
    "not_armed": ("an arming that failed", ""),
    "speed_refused": ("a speed the motor refused", ""),
}


# --- config.json ---------------------------------------------------------------------------------


def number(value):
    """A JSON number as a float, None for anything else: `null`, a text, a boolean, or one that is
    not finite."""
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        return None
    value = float(value)
    return value if math.isfinite(value) else None


def settings(config):
    """**The vibration's three as the experiment ran with them**: config.json's `vibration`
    member, `{"watch_vibration_percent", "watch_vibration_floor_g", "vibration_limit_g"}` each a
    float or None; None when the file has no such member, as one from a firmware before them,
    whose run had neither rule."""
    found = config.get(MEMBER) if isinstance(config, dict) else None
    if not isinstance(found, dict):
        return None
    return {name: number(found.get(name)) for name in SETTINGS}


def settings_words(found):
    """**The report's fact for the vibration's watch and ceiling**: each as the run had it, a rule
    at 0 off; for a file without them, that the run ran with neither."""
    if found is None:
        return ("neither: config.json has no `vibration` member, as an experiment begun on a firmware before the "
                "vibration's watch and ceiling")
    percent, floor_g, limit_g = (found[name] for name in SETTINGS)
    parts = []
    if percent is None or floor_g is None:
        parts.append("the watch's rule not known: config.json's vibration member is incomplete")
    elif percent == 0:
        parts.append("the watch's rule off (`watch_vibration_percent` 0)")
    else:
        parts.append(f"the watch stops a dwell when an axis's 50 ms level runs over {percent:g} % above its median, "
                     f"and at least {floor_g:g} g above it, for {HOLD_S:g} s")
    if limit_g is None:
        parts.append("the ceiling not known")
    elif limit_g == 0:
        parts.append("the ceiling off (`vibration_limit_g` 0)")
    else:
        parts.append(f"the ceiling stops the motor wherever it turns at {limit_g:g} g RMS over {HOLD_S:g} s on "
                     "any axis")
    return "; ".join(parts) + " (the experiment's own, config.json's `vibration`)"


def thrust_floor_words(parameters, kind=None):
    """**The report's words for the thrust rule's floor**, `parameters.watch_thrust_floor_g`: a
    file from before it has none, its band 15 % alone. In a baseline, `kind` "baseline", the thrust
    rule is off, nothing lifting, and the floor with it, whatever the file says."""
    if kind == "baseline":
        return "none: the thrust rule is off in a baseline"
    floor_g = number(parameters.get("watch_thrust_floor_g")) if isinstance(parameters, dict) else None
    if floor_g is None:
        return "none in config.json: the thrust rule's band its percentage alone, as before the floor"
    if floor_g == 0:
        return "0 g: the thrust rule's band its percentage alone"
    return f"{floor_g:g} g (`watch_thrust_floor_g`): a thrust sample must also be this far from its median"


# --- the stops ------------------------------------------------------------------------------------


def ceiling_value(value):
    """**A `vibration_high` stop's value read**, `axis:level:ceiling:speed` (the crate's
    vibration.rs, `stop_value`): (axis, level in g, ceiling in g, speed in RPM or None), or None
    for a value not of that form."""
    parts = str(value).split(":")
    if len(parts) != 4 or parts[0] not in AXES:
        return None
    try:
        level_g = float(parts[1])
        limit_g = float(parts[2])
        rpm = None if parts[3] == "-" else float(parts[3])
    except ValueError:
        return None
    if not all(math.isfinite(item) for item in (level_g, limit_g) + ((rpm,) if rpm is not None else ())):
        return None
    return parts[0], level_g, limit_g, rpm


def ceiling_words(value, literal):
    """**The vibration ceiling's stop in words**: "the y axis at 11.42 g RMS over 0.5 s, above its
    11 g, at 5,950 RPM"; the value as it is, literal, when it is not of the form."""
    read = ceiling_value(value)
    if read is None:
        return f"value {literal(str(value))}"
    axis, level_g, limit_g, rpm = read
    words = f"the {axis} axis at {level_g:.2f} g RMS over {HOLD_S:g} s, above its {limit_g:g} g"
    if rpm is not None:
        words += f", at {rpm:,.0f} RPM"
    return words


def where_words(stop):
    """Where a stop came: "sweep 1, attempt 2, down leg, point 4", each part only when known; the
    silence's, which has none, says so."""
    parts = []
    if isinstance(stop.get("sweep"), int):
        parts.append(f"sweep {stop['sweep']}")
    if isinstance(stop.get("attempt"), int) and stop["attempt"] > 1:
        parts.append(f"attempt {stop['attempt']}")
    if stop.get("leg") in ("up", "down"):
        parts.append(f"{stop['leg']} leg")
    if isinstance(stop.get("point"), int):
        parts.append(f"point {stop['point']}")
    return ", ".join(parts) if parts else "outside a sweep"


def stop_words(stop, literal):
    """**One of config.json's `stops` in words**, as the report lists it: what stopped the run, its
    value in its unit, and where; a reason this analyzer does not know given as the board wrote it,
    so that a firmware's new reason is shown, never an error. `stop` is the item as config.json
    holds it, one that is not an object said to be so; `literal` is the analyzer's, for the texts
    the file gives."""
    if not isinstance(stop, dict):
        return "an item that is not a stop"
    reason = stop.get("reason")
    value = stop.get("value")
    shown_value = literal(str(value))
    known = REASONS.get(reason) if isinstance(reason, str) else None
    if known is None:
        cause = f"{literal(str(reason))}, a reason this analyzer does not know, value {shown_value}"
    elif reason == "vibration_high":
        cause = f"{known[0]}: {ceiling_words(value, literal)}"
    elif known[1]:
        cause = f"{known[0]}, {shown_value} {known[1]}"
    elif value not in (None, ""):
        cause = f"{known[0]}, {shown_value}"
    else:
        cause = known[0]
    return f"{cause} ({where_words(stop)})"


def stops_words(config, literal):
    """**The report's fact for the run's stops**: each of config.json's `stops` in words, `;` between
    them; None for a run with none, or a file whose `stops` is not a list."""
    stops = config.get("stops") if isinstance(config, dict) else None
    if not isinstance(stops, list) or not stops:
        return None
    return "; ".join(stop_words(stop, literal) for stop in stops)


# --- the section ------------------------------------------------------------------------------------

#: **The section's one sentence for a run whose dwells have no level**: no table, no chart, no limits.
NO_LEVEL_WORDS = "No dwell has a vibration level: the sensor was not there, or recorded nothing."


def limits_words(found):
    """**The section's words on the run's limits**: the watch and the ceiling as the run had them
    ([`settings_words`]); with a ceiling, why a dwell under it may still have held 0.5 s above it
    and when one is marked near, without one that its column is a dash; and what the watch's column
    holds."""
    limit_g = found["vibration_limit_g"] if found is not None else None
    words = f"The run's watch and ceiling: {settings_words(found)}."
    if limit_g:
        words += (f" The ceiling acts on {HOLD_S:g} s and a dwell's level is its whole window's, so a dwell under the "
                  f"ceiling may have held {HOLD_S:g} s above it, which would have stopped it: the table gives each "
                  f"dwell's highest axis as a whole % of the ceiling, marked near at {NEAR_SHARE * 100:.0f} % or more.")
    else:
        words += " With no ceiling, the table's column of it is a dash."
    return words + (" The watch's column is its largest excursion in the dwell as a share of its band, points.csv's, "
                    "1 at the band's edge, where the rule fires once held.")


def highest(levels_mg):
    """**The highest axis's level**, in mg, and its axis, of a dwell's three levels in x, y and z's
    order, each in mg or None; (None, None) without a level."""
    best = (None, None)
    for axis, level in zip(AXES, levels_mg):
        if level is not None and (best[0] is None or level > best[0]):
            best = (level, axis)
    return best


def ceiling_cell(levels_mg, limit_g, bound=False):
    """**A dwell's highest axis against the ceiling, as the table prints it**: "91 % (y) near", the
    share whole and near judged on that same number, so that a dwell shown at 90 % is always marked
    and one shown at 89 % never; "≥ " before it where `bound`, one of its levels a lower bound, as
    the true highest may then be higher. None without a level, or without a ceiling, one off at 0
    among them, never a division by zero."""
    level_mg, axis = highest(levels_mg)
    # `not limit_g` is True for None and for 0 alike: no ceiling to divide by.
    if level_mg is None or not limit_g:
        return None
    # The share as the table prints it, whole, a text; near is judged on its integer below.
    percent = f"{level_mg / (limit_g * 1000.0) * 100.0:.0f}"
    near = " near" if int(percent) >= round(NEAR_SHARE * 100.0) else ""
    return f"{'≥ ' if bound else ''}{percent} % ({axis}){near}"
