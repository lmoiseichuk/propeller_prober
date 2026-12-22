# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""**The room's air and the wake's pressure** (doc/analysis.md, "Thrust and efficiency": the air's
density and the local loading; doc/protocol.md, "Analysis": the wake's pressure and the room's air).

The board keeps every reading as read: the BMP280's pressure, the SHT45's temperature and humidity,
the SDP810's differential pressure. This module turns them into what the analysis reads:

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
