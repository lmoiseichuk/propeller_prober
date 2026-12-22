# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""**The room's air and the wake's pressure** (doc/analysis.md, "Thrust and efficiency": the air's
density and the local loading; doc/protocol.md, "Analysis": the wake's pressure and the room's air).

The board keeps every reading as read: the BMP280's pressure, the SHT45's temperature and humidity,
the SDP810's differential pressure. This module turns them into what the analysis reads:

- **each room sensor's own reading over a run**, side by side with the room's the experiments take:
  the SHT45's, the BMP280's and the AHT20's temperatures and the SHT45's and the AHT20's humidities,
  each the mean and the range of its windows' means, how far each temperature stands above the
  room's, and each humidity moved to the room's temperature, where the two compare, so that
  `calibration.room_temperature_offset_c` can be judged again from any run ([`room_sensors`]);
- **each room sensor's reading made the room's by the board**, from firmware 0.5 on, read from
  points.csv's own columns for it beside the offset config.json says was used, and set against the
  room's, so that the three calibrations can be seen to agree or not; and which part gave the room's
  temperature, window by window ([`corrected_sensors`]). Nothing here adds an offset: the board did,
  and config.json alone says with which;
- **the air's density** by CIPM-2007 (Picard and others, 2008), from the room's pressure, less the
  BMP280's offset from a weather station, its temperature and its humidity, each input that is
  missing replaced alone and said so ([`room_air`], [`density`]);
- **the SDP810's reading corrected**: Sensirion calibrates the part at 966 hPa, so in a room at p hPa
  it reads p ÷ 966 of the true pressure, and the analysis multiplies it by 966 ÷ p ([`wake_factor`]);
- **the average loading**, thrust over the disc's area, T ÷ (π D² ÷ 4) ([`average_loading`]);
- **the ring of the disc the mouth samples**, r and r/R, from the mouth's place through the
  slipstream's contraction ([`sampled_ring`]), which tools/stand.py's own `contraction` gives: the
  stand's script is imported, never copied, so that the formula and the stand's sizes live in one
  place.

Nothing here reads a file, draws or prints, so that each rule is tested on its own numbers; the
analyzer reads points.csv and config.json and hands the numbers in.
"""
import functools
import math

# tools/stand.py, beside the analyzer's folder: a program's own folder is first on Python's path,
# so the analyzer, run as tools/analyze.py, and its tests, run from tools/, both find it. Imported
# for its actuator-disc contraction and the stand's sizes, which stand.md quotes: the propeller's
# plane above the base, the mouth's place, the motor's and the hub's diameters, and the share of R
# past which a mouth reads the tip vortices.
import stand

# --- each room sensor's own reading (doc/protocol.md, "The CSV files") ---------------------------------

#: **points.csv's columns of each room sensor's own reading**, before any offset, appended by
#: firmware 0.4 after the watch's columns, each the mean of the part's reads inside the window:
#: the SHT45's temperature and humidity, the BMP280's own temperature, its die's, and the AHT20's
#: temperature and humidity. A folder from a firmware before them has none of them.
ROOM_SENSOR_COLUMNS = ("sht45_temperature_c", "sht45_humidity_percent", "bmp280_temperature_c",
                       "aht20_temperature_c", "aht20_humidity_percent")
#: **points.csv's columns of each room sensor's reading made the room's**, appended by firmware 0.5
#: after the parts' own, each the mean of the part's own reading plus its offset from config.json
#: inside the window, its humidity moved to that temperature by the board: the SHT45's temperature
#: and humidity, the BMP280's temperature, the AHT20's temperature and humidity. A folder from a
#: firmware before them has none of them, and is read as before ([`room_sensors`] alone).
ROOM_CORRECTED_COLUMNS = ("sht45_room_temperature_c", "sht45_room_humidity_percent", "bmp280_room_temperature_c",
                          "aht20_room_temperature_c", "aht20_room_humidity_percent")
#: **points.csv's columns of the room's air the experiments take**: the temperature the SHT45's made
#: the room's with config.json's offset, or from firmware 0.5 on, while the SHT45 gave nothing, the
#: BMP280's made the room's with its own; the humidity the SHT45's alone.
ROOM_COLUMNS = ("room_temperature_c", "room_humidity_percent")
#: **Each sensor set side by side, in the order shown**: its name, what it reads, and its
#: temperature's and humidity's columns in points.csv, None for a quantity it does not give. The
#: room's first, the SHT45's made the room's, which the experiments take; then the three parts', all
#: among the electronics.
ROOM_SENSORS = (("room", "the room's, the SHT45's plus the offset, which the experiments take", "room_temperature_c",
                 "room_humidity_percent"),
                ("SHT45", "the SHT45's own, in its slot beside the electronics", "sht45_temperature_c",
                 "sht45_humidity_percent"),
                ("BMP280", "the BMP280's own, its die's, under the display's stand", "bmp280_temperature_c", None),
                ("AHT20", "the AHT20's, under the display's stand", "aht20_temperature_c", "aht20_humidity_percent"))


#: **The Magnus formula's two constants over water** (WMO-No. 8, Annex 4.B), the board's
#: (crates/experiment's air.rs): e_s(t) = 6.112 hPa × exp(17.62 t ÷ (243.12 °C + t)), t in °C. A ratio
#: of two saturation pressures needs only the exponents, 6.112 hPa cancelling.
MAGNUS_BETA = 17.62
MAGNUS_LAMBDA_C = 243.12


def humidity_moved_percent(percent, from_c, to_c):
    """**A relative humidity moved to another temperature**, the vapour pressure kept, as the board
    moves the SHT45's to the room's (crates/experiment's air.rs, `room_humidity_percent`): `percent`
    measured at `from_c`, times e_s(from_c) ÷ e_s(to_c) by the Magnus formula over water, held to 0
    to 100 %. The same air reads a higher relative humidity where it is cooler, so two parts'
    humidities compare only once both are at one temperature."""
    exponent_from = MAGNUS_BETA * from_c / (MAGNUS_LAMBDA_C + from_c)
    exponent_to = MAGNUS_BETA * to_c / (MAGNUS_LAMBDA_C + to_c)
    moved = percent * math.exp(exponent_from - exponent_to)
    return min(max(moved, 0.0), 100.0)


def spread(values):
    """**The mean, the least and the greatest of some numbers**, and how many: a dict with `mean`,
    `low`, `high` and `windows`; None for no number at all."""
    if not values:
        return None
    return {"mean": sum(values) / len(values), "low": min(values), "high": max(values), "windows": len(values)}


def room_sensors(windows, offset_c, recorded):
    """**Each room sensor's own reading over a run, beside the room's** (doc/analysis.md, "The room's
    sensors"): `windows` is one dict a window, each of [`ROOM_COLUMNS`]' and [`ROOM_SENSOR_COLUMNS`]'
    names to the window's mean as points.csv printed it, None where its cell is empty or the file has
    no such column; `offset_c` is config.json's `calibration.room_temperature_offset_c`, the room's
    temperature less the SHT45's, as the board applied it; `recorded`, whether points.csv has the
    parts' own columns at all, which a folder from a firmware before 0.4 does not.

    Returns a dict: `recorded`, `windows`, `offset_c`, and `sensors`, one dict a sensor in
    [`ROOM_SENSORS`]' order: `sensor`, `what`, `temperature` and `humidity`, each [`spread`]'s over
    the windows that have it, None for none; `above_room_c`, the mean over the windows that have
    both of the sensor's temperature less the room's -- for the SHT45 the offset turned round, as the
    board made the room's from it; and `humidity_at_room_percent`, the mean over the windows that
    have all three of the sensor's humidity moved to the room's temperature
    ([`humidity_moved_percent`]) -- for the SHT45 the room's own, as the board moved it so. Both None
    for the room itself, the second for the BMP280, which measures no humidity, and either for a
    sensor no window has beside the room's. A sensor whose columns the file lacks has every value
    None."""
    sensors = []
    for name, what, temperature_column, humidity_column in ROOM_SENSORS:
        temperatures = [window[temperature_column] for window in windows
                        if window.get(temperature_column) is not None]
        humidities = []
        if humidity_column is not None:
            humidities = [window[humidity_column] for window in windows if window.get(humidity_column) is not None]
        # Window by window, against the room's where both are there: means over the same windows, so
        # that a sensor that missed some windows is not set against others. The sensor's temperature
        # less the room's; its humidity moved from its own temperature to the room's.
        above = []
        at_room = []
        for window in windows:
            if name == "room":
                break
            own_c = window.get(temperature_column)
            room_c = window.get("room_temperature_c")
            if own_c is None or room_c is None:
                continue
            above.append(own_c - room_c)
            if humidity_column is None or window.get(humidity_column) is None:
                continue
            at_room.append(humidity_moved_percent(window[humidity_column], own_c, room_c))
        sensors.append({"sensor": name, "what": what, "temperature": spread(temperatures),
                        "humidity": spread(humidities) if humidity_column is not None else None,
                        "above_room_c": sum(above) / len(above) if above else None,
                        "humidity_at_room_percent": sum(at_room) / len(at_room) if at_room else None})
    return {"recorded": recorded, "windows": len(windows), "offset_c": offset_c, "sensors": sensors}


#: **experiments.csv's columns for the room's sensors**, appended after the board's health's: for
#: the room's temperature and humidity and each part's own, the mean, the least and the greatest of
#: its windows' means; then each part's numbers against the room's ([`SENSOR_PAIRED`]); then the
#: offset in use. A name says its unit last, as the other columns do.
SENSOR_SUMMARY_QUANTITIES = (("room", "temperature", "c"), ("room", "humidity", "percent"),
                             ("sht45", "temperature", "c"), ("sht45", "humidity", "percent"),
                             ("bmp280", "temperature", "c"), ("aht20", "temperature", "c"),
                             ("aht20", "humidity", "percent"))
#: The three parts of each quantity's columns, in order.
SENSOR_SUMMARY_PARTS = ("mean", "low", "high")
#: **Each part's numbers against the room's**, the ones to follow run by run in judging the offset:
#: (the part, its member in [`room_sensors`]' dict, which is the column's name after the part's) --
#: how far each temperature stands above the room's, then each humidity at the room's temperature,
#: each a mean over the windows that have both, which a difference of two means is not once a part
#: missed some windows.
SENSOR_PAIRED = (("sht45", "above_room_c"), ("bmp280", "above_room_c"), ("aht20", "above_room_c"),
                 ("sht45", "humidity_at_room_percent"), ("aht20", "humidity_at_room_percent"))


def sensor_summary_names():
    """**experiments.csv's room sensors' column names**, in order: `room_temperature_mean_c`,
    `room_temperature_low_c`, `room_temperature_high_c`, and so on for each of
    [`SENSOR_SUMMARY_QUANTITIES`]; `sht45_above_room_c` and the rest of [`SENSOR_PAIRED`]; then
    `room_temperature_offset_c`."""
    names = []
    for sensor, quantity, unit in SENSOR_SUMMARY_QUANTITIES:
        for part in SENSOR_SUMMARY_PARTS:
            names.append(f"{sensor}_{quantity}_{part}_{unit}")
    for sensor, member in SENSOR_PAIRED:
        names.append(f"{sensor}_{member}")
    names.append("room_temperature_offset_c")
    return tuple(names)


SENSOR_SUMMARY_COLUMNS = sensor_summary_names()


def sensor_summary_columns(found):
    """**The experiment's row's room sensors' columns in experiments.csv**, in
    [`SENSOR_SUMMARY_COLUMNS`]' order, each None, an empty cell, where nothing was read: the room's
    from any folder, as points.csv has had its room columns from the start, and each part's own only
    from one whose points.csv has them."""
    columns = dict.fromkeys(SENSOR_SUMMARY_COLUMNS)
    if not found:
        return columns
    columns["room_temperature_offset_c"] = found["offset_c"]
    by_name = {sensor["sensor"].lower(): sensor for sensor in found["sensors"]}
    for sensor, quantity, unit in SENSOR_SUMMARY_QUANTITIES:
        values = by_name[sensor][quantity]
        if values is None:
            continue
        for part in SENSOR_SUMMARY_PARTS:
            columns[f"{sensor}_{quantity}_{part}_{unit}"] = values[part]
    for sensor, member in SENSOR_PAIRED:
        columns[f"{sensor}_{member}"] = by_name[sensor][member]
    return columns


# --- each room sensor's reading made the room's (firmware 0.5 on) -------------------------------------

#: **Each part made the room's, in the order shown**: its name; its offset's member in config.json's
#: `calibration`; its own temperature's column and its made the room's; its own humidity's and its
#: made the room's, None for the BMP280, which measures none. The SHT45's offset keeps the name it
#: has always had, `room_temperature_offset_c`.
CORRECTED_SENSORS = (("SHT45", "room_temperature_offset_c", "sht45_temperature_c", "sht45_room_temperature_c",
                      "sht45_humidity_percent", "sht45_room_humidity_percent"),
                     ("BMP280", "bmp280_temperature_offset_c", "bmp280_temperature_c", "bmp280_room_temperature_c",
                      None, None),
                     ("AHT20", "aht20_temperature_offset_c", "aht20_temperature_c", "aht20_room_temperature_c",
                      "aht20_humidity_percent", "aht20_room_humidity_percent"))


def mean_of(values):
    """The mean of some numbers; None for none."""
    return sum(values) / len(values) if values else None


def room_temperature_from(window):
    """**The part a window's room temperature came from**, read from its own columns as the board
    chose it (crates/experiment's air.rs, `room_temperature`): "SHT45" wherever the SHT45 gave a
    reading in the window -- a window in which it was lost or came back mixes the two, and counts as
    the SHT45's -- "BMP280" where the room's temperature is there and the SHT45's own is empty, and
    None where the window has no room's temperature."""
    if window.get("room_temperature_c") is None:
        return None
    if window.get("sht45_temperature_c") is not None:
        return "SHT45"
    return "BMP280"


def set_against_the_rooms(name, window):
    """**Whether a part's temperature made the room's is set against the room's in a window**: not
    where the part gave the room's temperature itself, as the BMP280 does while the SHT45 is silent,
    since it would then be set against its own reading and pull its difference toward 0 -- to
    exactly 0 with the SHT45 silent throughout, which would look like a calibration that agrees.
    The SHT45 is the exception, kept in every window: it is the room's part, its difference 0 by
    construction where it gave the room's, and not 0 only in a window it was lost or came back in,
    whose room's mean mixes the two parts' reads -- which its row then shows."""
    if name == "SHT45":
        return True
    return room_temperature_from(window) != name


def corrected_sensors(windows, offsets):
    """**Each room sensor's reading made the room's by the board, beside the room's** (doc/analysis.md,
    "The room's sensors"): `windows` is one dict a window of points.csv's room columns, the parts' own
    ([`ROOM_SENSOR_COLUMNS`]) and their made the room's ([`ROOM_CORRECTED_COLUMNS`]), each the
    window's mean as printed, None where its cell is empty; `offsets` is each part's offset as
    config.json's `calibration` says the board used it, by the part's name, None for one none set.

    Returns a dict: `windows`; `room_from`, how many windows had the room's temperature from each
    part ([`room_temperature_from`]), "SHT45" and "BMP280", and `room_none`, how many had none;
    `room`, the room's own `temperature` and `humidity`, each [`spread`]'s; and `sensors`, one dict
    a part in [`CORRECTED_SENSORS`]' order: `sensor`, `offset_member`, `offset_c`; `own_c`, the
    mean of its own temperature over the windows that have it; `room_temperature` and
    `room_humidity`, [`spread`]'s of its made the room's, None for none or for the BMP280's humidity;
    `above_room_c`, the mean of its temperature made the room's less the room's over the windows
    that have both and whose room's temperature it did not give itself ([`set_against_the_rooms`]),
    and `humidity_above_room_percent`, the same for its humidity -- near 0 where its calibration
    agrees with the room's part's. Every number is the board's or a mean of the board's: nothing
    here adds an offset."""
    room_from = {"SHT45": 0, "BMP280": 0}
    room_none = 0
    for window in windows:
        part = room_temperature_from(window)
        if part is None:
            room_none += 1
        else:
            room_from[part] += 1
    sensors = []
    for name, offset_member, own_column, room_column, own_humidity_column, room_humidity_column in CORRECTED_SENSORS:
        own = [window[own_column] for window in windows if window.get(own_column) is not None]
        made = [window[room_column] for window in windows if window.get(room_column) is not None]
        above = [window[room_column] - window["room_temperature_c"] for window in windows
                 if window.get(room_column) is not None and window.get("room_temperature_c") is not None
                 and set_against_the_rooms(name, window)]
        humidity = None
        humidity_above = None
        if room_humidity_column is not None:
            humidities = [window[room_humidity_column] for window in windows
                          if window.get(room_humidity_column) is not None]
            humidity = spread(humidities)
            humidity_above = mean_of([window[room_humidity_column] - window["room_humidity_percent"] for window in windows
                                      if window.get(room_humidity_column) is not None
                                      and window.get("room_humidity_percent") is not None])
        sensors.append({"sensor": name, "offset_member": offset_member, "offset_c": offsets.get(name),
                        "own_c": mean_of(own), "room_temperature": spread(made), "room_humidity": humidity,
                        "above_room_c": mean_of(above), "humidity_above_room_percent": humidity_above})
    room = {"temperature": spread([window["room_temperature_c"] for window in windows
                                   if window.get("room_temperature_c") is not None]),
            "humidity": spread([window["room_humidity_percent"] for window in windows
                                if window.get("room_humidity_percent") is not None])}
    return {"windows": len(windows), "room_from": room_from, "room_none": room_none, "room": room,
            "sensors": sensors}


#: **experiments.csv's columns for each part made the room's**, appended after the room sensors' own
#: ([`SENSOR_SUMMARY_COLUMNS`]): the BMP280's and the AHT20's offsets as the board used them, 0 where
#: config.json names none, as `room_temperature_offset_c` has always been written; each part's made
#: the room's, the mean of its windows' means; each set against the room's over the windows that
#: have both and whose room's temperature it did not give ([`set_against_the_rooms`]); and how many
#: windows had the room's temperature from the BMP280. Empty for a folder from a firmware before
#: them, which is read as before.
CORRECTED_SUMMARY_COLUMNS = ("bmp280_temperature_offset_c", "aht20_temperature_offset_c",
                             "sht45_room_temperature_mean_c", "bmp280_room_temperature_mean_c",
                             "aht20_room_temperature_mean_c", "sht45_room_humidity_mean_percent",
                             "aht20_room_humidity_mean_percent", "sht45_room_above_room_c", "bmp280_room_above_room_c",
                             "aht20_room_above_room_c", "aht20_room_humidity_above_room_percent",
                             "room_temperature_bmp280_windows")


def corrected_summary_columns(found):
    """**The experiment's row's columns for each part made the room's** in experiments.csv, in
    [`CORRECTED_SUMMARY_COLUMNS`]' order, each None, an empty cell, where nothing was read, and
    every one None for a folder without the columns (`found` None). An offset none set is 0, the
    board's own fallback, as experiments.csv's `room_temperature_offset_c` writes the SHT45's: the
    report's table and analysis.json keep "none set" apart."""
    columns = dict.fromkeys(CORRECTED_SUMMARY_COLUMNS)
    if not found:
        return columns
    by_name = {sensor["sensor"].lower(): sensor for sensor in found["sensors"]}
    for part in ("bmp280", "aht20"):
        offset_c = by_name[part]["offset_c"]
        columns[f"{part}_temperature_offset_c"] = 0.0 if offset_c is None else offset_c
    for part in ("sht45", "bmp280", "aht20"):
        temperature = by_name[part]["room_temperature"]
        columns[f"{part}_room_temperature_mean_c"] = temperature["mean"] if temperature else None
        columns[f"{part}_room_above_room_c"] = by_name[part]["above_room_c"]
    for part in ("sht45", "aht20"):
        humidity = by_name[part]["room_humidity"]
        columns[f"{part}_room_humidity_mean_percent"] = humidity["mean"] if humidity else None
    columns["aht20_room_humidity_above_room_percent"] = by_name["aht20"]["humidity_above_room_percent"]
    columns["room_temperature_bmp280_windows"] = found["room_from"]["BMP280"]
    return columns


# --- the air's density (CIPM-2007) -------------------------------------------------------------------

#: **Standard pressure**, in Pa: the density's and the correction's pressure when the BMP280 gave
#: none (protocol.md, `room_silent`: "a typed temperature or standard pressure in place of the one
#: missing").
STANDARD_PRESSURE_PA = 101_325.0
#: **The temperature assumed** when neither the SHT45 nor config.json gives one, in °C.
ASSUMED_TEMPERATURE_C = 20.0
#: **The humidity assumed** without the SHT45, in %: from 0 to 100 % moves the density by about 1 % at
#: 25 °C, so the middle errs by half that at most (computed with [`density`]).
ASSUMED_HUMIDITY_PERCENT = 50.0
#: **The words for each input replaced**, in the order the inputs are named: points.csv's pressure,
#: temperature and humidity.
STANDARD_PRESSURE_WORDS = "standard pressure"
TYPED_TEMPERATURE_WORDS = "config.json's temperature"
ASSUMED_TEMPERATURE_WORDS = "assumed temperature"
ASSUMED_HUMIDITY_WORDS = "assumed humidity"
#: **The density's source when every input was read**.
MEASURED = "measured"

#: CIPM-2007's constants (Picard and others, 2008, Metrologia 45, 149-155), each in SI units:
#: the molar gas constant in J/(mol K); the molar masses of dry air, at the carbon dioxide's mole
#: fraction assumed here, 0.0004, and of water, in kg/mol.
GAS_CONSTANT = 8.314_472
CARBON_DIOXIDE_FRACTION = 0.0004
DRY_AIR_MOLAR_MASS = (28.965_46 + 12.011 * (CARBON_DIOXIDE_FRACTION - 0.0004)) * 1e-3
WATER_MOLAR_MASS = 18.015_28e-3
#: The saturation vapour pressure's constants: p_sv = exp(A T² + B T + C + D ÷ T) Pa, T in K.
SATURATION = (1.237_884_7e-5, -1.912_131_6e-2, 33.937_110_47, -6.343_164_5e3)
#: The enhancement factor's constants: f = α + β p + γ t², p in Pa, t in °C.
ENHANCEMENT = (1.000_62, 3.14e-8, 5.6e-7)
#: The compressibility factor's constants, a0 to e, as the paper names them.
COMPRESSIBILITY = {"a0": 1.581_23e-6, "a1": -2.9331e-8, "a2": 1.1043e-10, "b0": 5.707e-6, "b1": -2.051e-8,
                   "c0": 1.9898e-4, "c1": -2.376e-6, "d": 1.83e-11, "e": -0.765e-8}
#: Kelvin at 0 °C.
ZERO_CELSIUS_K = 273.15


def density(pressure_pa, temperature_c, humidity_percent):
    """**The air's density in kg/m³** by CIPM-2007, from the pressure in Pa, the temperature in °C
    and the relative humidity in %:

        ρ = p M_a ÷ (Z R T) × [1 − x_v (1 − M_v ÷ M_a)]

    with x_v = h f p_sv ÷ p the water vapour's mole fraction, f the enhancement factor, p_sv the
    saturation vapour pressure and Z the compressibility factor. Its uncertainty is some 22 parts
    per million; the sensors' own (the BMP280's ±1 hPa, the SHT45's ±0.1 °C and ±1 %) give about
    0.15 % (doc/analysis.md, computed)."""
    kelvin = temperature_c + ZERO_CELSIUS_K
    a, b, c, d = SATURATION
    saturation_pa = math.exp(a * kelvin ** 2 + b * kelvin + c + d / kelvin)
    alpha, beta, gamma = ENHANCEMENT
    enhancement = alpha + beta * pressure_pa + gamma * temperature_c ** 2
    vapour_fraction = humidity_percent / 100.0 * enhancement * saturation_pa / pressure_pa
    k = COMPRESSIBILITY
    compressibility = (1.0 - pressure_pa / kelvin * (k["a0"] + k["a1"] * temperature_c + k["a2"] * temperature_c ** 2
                                                     + (k["b0"] + k["b1"] * temperature_c) * vapour_fraction
                                                     + (k["c0"] + k["c1"] * temperature_c) * vapour_fraction ** 2)
                       + (pressure_pa / kelvin) ** 2 * (k["d"] + k["e"] * vapour_fraction ** 2))
    dry = pressure_pa * DRY_AIR_MOLAR_MASS / (compressibility * GAS_CONSTANT * kelvin)
    return dry * (1.0 - vapour_fraction * (1.0 - WATER_MOLAR_MASS / DRY_AIR_MOLAR_MASS))


def room_air(pressure_pa, temperature_c, humidity_percent, offset_pa=0.0, typed_temperature_c=None):
    """**A window's air** (doc/analysis.md, "Thrust and efficiency"): the pressure, the BMP280's as
    read plus `offset_pa`, its offset from a weather station (config.json's
    `calibration.room_pressure_offset_pa`); the SHT45's temperature and humidity; and the density
    from them ([`density`]). Each input that is None is replaced alone, as protocol.md's
    `room_silent` says: the pressure by standard pressure; the temperature by config.json's,
    `typed_temperature_c`, typed at setup or read at Start, else 20 °C; the humidity by 50 %.

    Returns a dict: `pressure_pa`, `temperature_c`, `humidity_percent` (each as used), `density_kg_m3`
    and `from`, "measured" when every input was read, else the replacements' words joined by "; "."""
    replaced = []
    # A guard clause per input: each missing one is replaced and named, the others kept as read.
    if pressure_pa is None:
        pressure_pa = STANDARD_PRESSURE_PA
        replaced.append(STANDARD_PRESSURE_WORDS)
    else:
        pressure_pa = pressure_pa + offset_pa
    if temperature_c is None and typed_temperature_c is not None:
        temperature_c = typed_temperature_c
        replaced.append(TYPED_TEMPERATURE_WORDS)
    elif temperature_c is None:
        temperature_c = ASSUMED_TEMPERATURE_C
        replaced.append(ASSUMED_TEMPERATURE_WORDS)
    if humidity_percent is None:
        humidity_percent = ASSUMED_HUMIDITY_PERCENT
        replaced.append(ASSUMED_HUMIDITY_WORDS)
    return {"pressure_pa": pressure_pa, "temperature_c": temperature_c, "humidity_percent": humidity_percent,
            "density_kg_m3": density(pressure_pa, temperature_c, humidity_percent),
            "from": "; ".join(replaced) if replaced else MEASURED}


# --- the wake's pressure ---------------------------------------------------------------------------------

#: **The pressure Sensirion calibrates the SDP810 at**, in hPa (protocol.md, "Analysis": Sensirion's
#: application note on the SDP8xx's signal, 3.1): in a room at p hPa the part reads p ÷ 966 times the
#: true value, about 5 % high at sea level.
SDP810_CALIBRATION_HPA = 966.0
#: **The SDP810-500Pa's rated range**, in Pa: a read beyond it is the board's `wake_full_scale`
#: warning (the firmware's sdp810.rs), its output railing at about ±546 Pa, so that a window holding
#: one has a mean that is only a bound.
WAKE_FULL_SCALE_PA = 500.0
#: **A wake that reads zero**, within this many Pa of its zero line: bring-up's tolerance for the
#: wake at the zeros (bringup.md, "The cage's effect": "within about ±0.5 Pa at the zeros").
WAKE_ZERO_PA = 0.5
#: **How many times a zero's uncertainty the average loading must be** for a ratio to be given:
#: four, so that that zero alone could move the ratio by a quarter at most ([`ratio_least_pa`]).
RATIO_ZERO_TIMES = 4.0
#: **The least average loading a ratio is given at**, in Pa, for the wake's zero alone:
#: [`RATIO_ZERO_TIMES`] × [`WAKE_ZERO_PA`], 2 Pa, 1.6 g on a 100 mm disc. A propeller's wake reading
#: zero throughout tells as much only where its greatest average loading reaches it, so that even a
#: ring loaded at a quarter of the average would read past the zero's tolerance.
RATIO_LOADING_LEAST_PA = RATIO_ZERO_TIMES * WAKE_ZERO_PA


def wake_factor(pressure_pa):
    """**The SDP810's correction**, 966 ÷ p for the room's pressure p in hPa: its reading times this
    is the true pressure ([`SDP810_CALIBRATION_HPA`])."""
    return SDP810_CALIBRATION_HPA / (pressure_pa / 100.0)


# --- the disc's loading and the ring the mouth samples -----------------------------------------------

#: **The standard gravity**, in m/s²: a gram of thrust is 9.80665 mN.
STANDARD_GRAVITY = 9.806_65


def disc_area_m2(diameter_mm):
    """**The disc's area**, π D² ÷ 4, in m², for a diameter in mm."""
    radius_m = diameter_mm / 2000.0
    return math.pi * radius_m ** 2


def average_loading(thrust_g, diameter_mm):
    """**The average loading** in Pa: the thrust, in N, over the disc's area, T ÷ (π D² ÷ 4) -- the
    pressure rise momentum theory spreads evenly over the disc; the local loading is a ring's own,
    and its ratio to this one is that ring's share (doc/analysis.md, "Thrust and efficiency")."""
    return thrust_g * STANDARD_GRAVITY / 1000.0 / disc_area_m2(diameter_mm)


def ratio_least_pa(zero_step_g, diameter_mm):
    """**The least average loading a dwell's ratio is given at**, in Pa: [`RATIO_ZERO_TIMES`] × the
    larger of the two zeros' uncertainties under it -- the wake's, [`WAKE_ZERO_PA`], and the
    thrust's, the largest step between one zero of the cell and the next in the dwell's sweep,
    `zero_step_g` in g, as an average loading on this disc. The zero line runs straight between the
    zeros, so a drift that came as a step anywhere between two of them puts the thrust under a
    dwell off by up to that step: at four times it, the thrust's zero alone moves the ratio by a
    quarter at most, as the wake's does at 2 Pa ([`RATIO_LOADING_LEAST_PA`])."""
    thrust_zero_pa = average_loading(abs(zero_step_g), diameter_mm)
    return RATIO_ZERO_TIMES * max(WAKE_ZERO_PA, thrust_zero_pa)


@functools.lru_cache(maxsize=None)
def stand_mouth():
    """**The mouth's place as tools/stand.py draws the stand**, (its distance from the motor's axis,
    its height above the base), in mm: the place protocol.md says the board takes when config.json
    has none (`stand.wake_radius_mm` and `stand.wake_height_mm`, "as stand.md places it"). Worked out
    by stand.py's own layout, once: `functools.lru_cache` keeps the first call's answer, as the
    layout is the same every time."""
    return stand.WAKE_RADIUS, stand.layout()["wake_mouth"]


def sampled_ring(radius_mm, height_mm, diameter_mm):
    """**The ring of the disc the mouth samples** (doc/stand.md, "The holder, the cell and the
    support"): a mouth `radius_mm` from the motor's axis and `height_mm` above the base lies
    stand.PROPELLER_PLANE − `height_mm` below the propeller's plane; there the slipstream has
    contracted to stand.contraction's share of the radius it left the disc at (actuator-disc theory:
    the air speeds up from v at the disc to v (1 + z ÷ √(z² + R²)) on the axis, and a stream tube
    narrows as its air speeds up), so the air at the mouth came through the disc at r = `radius_mm`
    ÷ that share. None when the mouth is not below the plane, where no slipstream has formed.

    Returns a dict: `depth_mm`, below the plane; `depth_share`, of R; `contraction`; `ring_mm`, r;
    `share`, r ÷ R; `edge_mm`, the slipstream's radius at the mouth's height; and the cautions as
    booleans: `outside`, the mouth beyond the slipstream's edge; `tip`, its ring past stand.WAKE_TIP
    of R, where the tip vortices pass; `core`, its ring within the motor's or the hub's radius,
    where the motor and its seat shade the wake."""
    radius = diameter_mm / 2.0
    depth = stand.PROPELLER_PLANE - height_mm
    if depth <= 0 or radius <= 0:
        return None
    share = stand.contraction(depth, radius)
    ring = radius_mm / share
    return {"depth_mm": depth, "depth_share": depth / radius, "contraction": share, "ring_mm": ring,
            "share": ring / radius, "edge_mm": radius * share, "outside": radius_mm >= radius * share,
            "tip": ring > stand.WAKE_TIP * radius, "core": ring < max(stand.HUB[1], stand.MOTOR[1]) / 2.0}
