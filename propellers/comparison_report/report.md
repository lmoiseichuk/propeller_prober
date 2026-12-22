# Propeller analysis

propeller_prober's analyzer 0.19.0, a first cut, made 2026-12-22T17:15:52-05:00: 3 experiment(s) and 0 loose recording(s) from `propellers/toroidal_3fins_100mm_data`, `propellers/standard_3fins_100mm_data`, `propellers/base_data`.

## The runs

Each run as the legends and tables below name it: its propeller and diameter, from config.json, its supply where the runs' differ, and its name; the mass the propeller was declared with and the stand's weighing of it; the supply's voltage kept at Start; its dwells settled of those recorded, and the dwells its sweep planned; the highest speed a dwell reached, with its thrust and power, "not settled" where that dwell did not; what ended each up leg's climb; and the operator's notes, as typed.

| Run | Experiment | Propeller | Diameter (mm) | Mass (g) | Weighed (g) | Blades | Material | Supply (V) | Firmware | Settled | Top reached | What ended the climb | Notes |
|---|---|---|---:|---:|---|---:|---|---:|---|---|---|---|---|
| `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | [`2026-12-22_0948_tor3f110`](#2026-12-22_0948_tor3f110) | `toroidal_3fins_100mm` | 110 | 6 | 12.995, 7.0 g over the declared | 3 | `PLA` | 14.95 | `0.4.2672130` | 3 of 7 (13 planned) | 6,187 RPM, 20.2 g, 29.1 W, not settled | two points in a row unsettled, the last at 8,200 RPM | `15 V from a 100 W charger; started at 3,700 RPM with motor.lowest_steady_rpm 2,700: 136 at 9 V did not start this propeller` |
| `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` | [`2026-12-21_1901_std3f100`](#2026-12-21_1901_std3f100) | `standard_3fins_100mm` | 100 | 1.2 | 1.276 | 3 | `PLA` | 9.13 | `0.1.3671f96` | 12 of 13 (17 planned) | 10,787 RPM, 38.4 g, 22.6 W, not settled | the soft power limit reached at 11,200 RPM | – |
| `the motor alone, 9.0 V (base061)` | [`2026-12-22_1432_base061`](#2026-12-22_1432_base061) | none | – | – | nothing mounted: the cell read -1.692 g | – | – | 8.96 | `0.6.e36223b` | 25 of 25 (25 planned) | 19,997 RPM, 0.4 g, 3.3 W | its planned top, 20,000 RPM | `motor alone, holder off, the cell re-zeroed (empty_counts -166090): firmware 0.6.1's reference for the two-core test` |

## Experiments

| Experiment | Run | Kind | Dry run | State | The board's numbers | Its results.json | Files | The room | Base |
|---|---|---|---|---|---|---|---|---|---|
| [`2026-12-22_0948_tor3f110`](#2026-12-22_0948_tor3f110) | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `propeller` | no | `done` | ✓ trusted | ✓ agrees | ✓ | steady | `the motor alone, 9.0 V (base061)`, `2026-12-22_1432_base061` (here); ✗ its supply 8.96 V, this run's 14.95 V |
| [`2026-12-21_1901_std3f100`](#2026-12-21_1901_std3f100) | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` | `propeller` | no | `done` | ✓ trusted | ✓ agrees | ✓ | changed: top -3.5 dB, plane -3.3 dB, bottom -3.1 dB | `the motor alone, 9.0 V (base061)`, `2026-12-22_1432_base061` (here) |
| [`2026-12-22_1432_base061`](#2026-12-22_1432_base061) | `the motor alone, 9.0 V (base061)` | `baseline` | no | `done` | ✓ trusted | ✓ agrees | ✓ | changed: top -4.8 dB, plane -4.3 dB |  |

## The experiments together

Every experiment with levels that turned, named as the table of the runs names it, its settled points, each the mean of its dwells, joined in the order of their target speeds, in its series colour in the order of the experiments table, its up leg a solid line with filled marks and its down leg dashed with open ones, so that a leg's offset is not read as the speed's; a dwell that did not settle, unsettled or aborted, a × of its colour off both lines; a baseline a thin grey line, its down leg dashed, its points against thrust a column near 0 g, the cell's noise, as a baseline makes no thrust; the levels the microphones' energy mean over the top, plane and bottom microphones, which every one has.

**The A-weighted level against thrust.** 3 experiments, each settled point's A-weighted level the mean in dB of its dwells', each dwell's the energy mean of its levels at the top, plane and bottom microphones, in dB SPL less each position's offset, against its mean thrust from the zero line over the dwells that have both.

![The A-weighted level against thrust](charts/together_01_level_against_thrust.svg)

**The A-weighted level against electrical power.** 3 experiments, each settled point's A-weighted level the mean in dB of its dwells', each dwell's the energy mean of its levels at the top, plane and bottom microphones, in dB SPL less each position's offset, against its mean electrical power, V × I at the ESC, over the dwells that have both.

![The A-weighted level against electrical power](charts/together_02_level_against_power.svg)

**Thrust per watt against thrust.** 3 experiments, each settled point's thrust per watt, the zero line's thrust over its electrical power less the ESC's idle draw, the mean of its dwells', against its mean thrust from the zero line over the dwells that have both.

![Thrust per watt against thrust](charts/together_03_grams_per_watt_against_thrust.svg)

**The level above 18 kHz against thrust.** 3 experiments, each settled point's level above 18 kHz, above most adults' hearing, unweighted, from 18 kHz to the file's Nyquist frequency, the mean in dB of its dwells', each dwell's the energy mean of its levels at the top, plane and bottom microphones, in dB SPL less each position's offset, against its mean thrust from the zero line over the dwells that have both. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response.

![The level above 18 kHz against thrust](charts/together_04_above_18khz_against_thrust.svg)

**The wake.** The wake probe's reading at its mouth, less its zero line and × 966 ÷ p, of every experiment that turned with the probe in place: against speed, against thrust and each propeller's local loading's ratio against thrust. **Their diameters differ**, 100 and 110 mm, each named in the legends: the mouth samples another ring of each, so they are not like for like.

**The wake against speed.** 3 experiments, each settled point's wake, the mean of its dwells', against its measured speed; a baseline's the motor's own, drawn over the propellers' speeds alone.

![The wake against speed](charts/together_05_wake_against_speed.svg)

**The wake against thrust.** 3 experiments, each settled point's wake, the mean of its dwells', against its thrust from the zero line: at equal thrust, a higher wake is a ring more loaded; a baseline's column near 0 g, the cell's noise, as it makes no thrust.

![The wake against thrust](charts/together_06_wake_against_thrust.svg)

**The local loading against thrust.** 2 experiments, each settled point's ratio, its wakes summed over its average loadings T ÷ (π D² ÷ 4) summed, against its thrust from the zero line; the dotted line is the average, 1.

![The local loading against thrust](charts/together_07_local_loading_against_thrust.svg)

**The vibration against thrust.** 2 propellers, each axis's RMS in mg against the thrust from the zero line, a panel each, on a logarithmic scale, so that runs a factor of ten apart both read; the legs apart, a dwell that did not settle a ×, a value whose dwell reached the sensor's rail, ±16 g, its full scale, marked with an open triangle, a lower bound. At equal thrust, the shaking each propeller costs the stand for the same work.

![The vibration against thrust](charts/together_08_vibration_against_thrust.svg)

## Every run against the base

The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), the motor alone with nothing on its shaft, and the 2 runs set against it, each named as the table of the runs names it: `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` and `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)`. No run is set against another: the base alone is the reference, and to set one run against another, make that one the base (`--base`) and analyse the two. Each run's settled points are drawn against the base's at equal speed: the base's value at a point's speed interpolated between its two settled points nearest in speed, or its end point's own where the speed lies within 1 % past it, the same target measured again, never extrapolated, so a point outside the base's range has no delta. Each run in its colour, its up leg a solid line with filled marks and its down leg dashed with open ones, so that a leg's offset is not read as the speed's; a dwell that did not settle, unsettled or aborted, a × of its colour off both lines, its delta taken the same way; the base a thin grey line, its down leg dashed, drawn over the speeds the runs span alone.

**Nothing here is at equal thrust:** the motor alone makes none, so every delta is at equal speed. The tables of each run at equal thrust, last, give each propeller's own power, g/W and level at the thrusts all reach, side by side; for one propeller's power and sound at another's thrusts, as deltas, make that one the base.

**The supplies differ**, by more than 10 %: `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` ran at 14.95 V, the base at 8.96 V. Each such run's deltas set its drive against the base's at another voltage, whose own losses and noise at the run's voltage were not measured.

No speed was measured settled on both legs by `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` and `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)`: there a leg's offset cannot be told from the speed's own effect, and each point is one leg's.

The zero moved by more than 0.1 g between its readings in `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)`, `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` and the base, `the motor alone, 9.0 V (base061)`: the tables give each such thrust, and each value made from it, with the range its zeros allow, a delta with both runs' ranges.

Against the motor alone, a delta of power is the power the propeller adds to the unloaded motor's, and it also carries the load's own losses in the motor's windings and the ESC, which grow with the current: so the propeller's own thrust per watt here, its thrust over that delta, is the propeller's and the drive's together, not the propeller's at its shaft.

**Thrust against speed.** Each run's thrust from the zero line against its speed, the base's beside it, the cell's noise, as the motor alone makes none.

![Thrust against speed](charts/together_09_thrust_against_speed.svg)

**Electrical power against speed.** Each run's electrical power, V × I at the ESC, against its speed, the base's beside it.

![Electrical power against speed](charts/together_10_power_against_speed.svg)

**The A-weighted level against speed.** Each run's A-weighted level, the microphones' energy mean over the top, plane and bottom microphones, against its speed, the base's beside it.

![The A-weighted level against speed](charts/together_11_level_against_speed.svg)

**The vibration against speed.** Each axis's RMS in mg against the speed, a panel each, the base's beside it, on a logarithmic scale, so that runs a factor of ten apart both read; a value whose dwell reached the sensor's rail, ±16 g, its full scale, marked with an open triangle, a lower bound.

![The vibration against speed](charts/together_12_vibration_against_speed.svg)

**Δ thrust against speed.** Each run's thrust less the base's at its speed.

![Δ thrust against speed](charts/together_13_delta_thrust_against_speed.svg)

**Δ electrical power against speed.** Each run's electrical power less the base's at its speed.

![Δ electrical power against speed](charts/together_14_delta_power_against_speed.svg)

**Δ power less idle against speed.** Each run's power less the ESC's idle draw, less the base's at its speed.

![Δ power less idle against speed](charts/together_15_delta_less_idle_against_speed.svg)

**The propeller's own thrust per watt against speed.** Each run's thrust over its power less idle less the base's at its speed: the propeller's share of the power, with the drive's extra losses under its load.

![The propeller's own thrust per watt against speed](charts/together_16_propeller_grams_per_watt.svg)

**Δ A-weighted level against speed.** Each run's A-weighted level less the base's at its speed, a panel per microphone and one for their energy mean.

![Δ A-weighted level against speed](charts/together_17_delta_level_against_speed.svg)

**Δ vibration against speed.** Each axis's RMS less the base's at the run's speed, a panel each; a value whose dwell reached the sensor's rail marked with an open triangle, a lower bound.

![Δ vibration against speed](charts/together_18_delta_vibration_against_speed.svg)

**The common tables.** A row per settled point of the base, its leg and its speed and the base's own value there; then each run's at that speed, between its own two settled points nearest in speed, or its end point's own where that lies within 1 % past it, never extrapolated, so a dash outside its range. After it, the leg it is from: a value within 1 % of one of the run's points is that point measured again, ↑ on its up leg and ↓ on its down leg; else ↑ or ↓ where both points it lies between are on that leg, and ↕ where one is on each, or a point holds both, as a leg's offset may then sit in the value. Settled points alone; the dwells that did not settle are in each run's line. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

**Thrust at the base's speeds (g).** Each run's thrust from the zero line, with the range its zeros allow where the zero moved by more than 0.1 g; the base's own beside it so.

| Base's point (RPM) | Its leg | Speed (RPM) | Base | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` |
|---|---|---:|---:|---:|---:|
| 2200 | up | 2,201 | -0.1 (-0.2 to 0.5) | – | 1.8 (1.2 to 1.9) ↑ |
| 2750 | down | 2,750 | 0.56 | – | 3.6 (2.7 to 3.7) ↕ |
| 3700 | up | 3,700 | -0.1 (-0.2 to 0.5) | 7.4 (6.1 to 7.7) ↑ | 4.0 (3.4 to 4.1) ↑ |
| 4250 | down | 4,250 | 0.55 | 10.1 (9.4 to 10.2) ↕ | 6.7 (5.9 to 6.9) ↕ |
| 5200 | up | 5,200 | 0.0 (-0.1 to 0.5) | 14.5 (13.4 to 14.9) ↑ | 8.4 (7.9 to 8.6) ↑ |
| 5750 | down | 5,750 | 0.55 | – | 10.9 (10.2 to 11.3) ↕ |
| 6700 | up | 6,700 | 0.1 (-0.1 to 0.5) | – | 14.6 (14.2 to 14.9) ↑ |
| 7250 | down | 7,250 | 0.56 | – | 17.1 (16.6 to 17.6) ↕ |
| 8200 | up | 8,200 | 0.1 (-0.1 to 0.6) | – | 21.9 (21.5 to 22.2) ↑ |
| 8750 | down | 8,750 | 0.48 | – | 25.3 (24.9 to 26.0) ↕ |
| 9700 | up | 9,700 | 0.0 (-0.3 to 0.4) | – | 30.7 (30.4 to 31.1) ↑ |
| 10250 | down | 10,250 | 0.48 | – | 34.4 (34.2 to 35.3) ↕ |

**Δ electrical power at the base's speeds (W).** Each run's electrical power less the base's, the base's own beside it.

| Base's point (RPM) | Its leg | Speed (RPM) | Base | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` |
|---|---|---:|---:|---:|---:|
| 2200 | up | 2,201 | 0.58 | – | +0.08 ↑ |
| 2750 | down | 2,750 | 0.55 | – | +0.35 ↕ |
| 3700 | up | 3,700 | 0.82 | +3.32 ↑ | +0.58 ↑ |
| 4250 | down | 4,250 | 0.76 | +5.84 ↕ | +1.15 ↕ |
| 5200 | up | 5,200 | 1.07 | +9.85 ↑ | +1.85 ↑ |
| 5750 | down | 5,750 | 0.98 | – | +3.04 ↕ |
| 6700 | up | 6,700 | 1.35 | – | +4.48 ↑ |
| 7250 | down | 7,250 | 1.22 | – | +5.82 ↕ |
| 8200 | up | 8,200 | 1.58 | – | +8.28 ↑ |
| 8750 | down | 8,750 | 1.44 | – | +10.52 ↕ |
| 9700 | up | 9,700 | 1.82 | – | +14.30 ↑ |
| 10250 | down | 10,250 | 1.68 | – | +17.54 ↕ |

**Δ power less idle at the base's speeds (W).** Each run's power less the ESC's idle draw, less the base's, the base's own beside it.

| Base's point (RPM) | Its leg | Speed (RPM) | Base | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` |
|---|---|---:|---:|---:|---:|
| 2200 | up | 2,201 | 0.37 | – | +0.07 ↑ |
| 2750 | down | 2,750 | 0.35 | – | +0.34 ↕ |
| 3700 | up | 3,700 | 0.61 | +3.18 ↑ | +0.58 ↑ |
| 4250 | down | 4,250 | 0.55 | +5.70 ↕ | +1.14 ↕ |
| 5200 | up | 5,200 | 0.86 | +9.71 ↑ | +1.84 ↑ |
| 5750 | down | 5,750 | 0.77 | – | +3.03 ↕ |
| 6700 | up | 6,700 | 1.14 | – | +4.47 ↑ |
| 7250 | down | 7,250 | 1.01 | – | +5.81 ↕ |
| 8200 | up | 8,200 | 1.37 | – | +8.27 ↑ |
| 8750 | down | 8,750 | 1.23 | – | +10.50 ↕ |
| 9700 | up | 9,700 | 1.61 | – | +14.29 ↑ |
| 10250 | down | 10,250 | 1.47 | – | +17.53 ↕ |

**The propeller's own thrust per watt at the base's speeds (g/W).** Each run's thrust over its power less idle less the base's, with the thrust's range by its zeros: the propeller's share of the power, with the drive's extra losses under its load; the base's column its power less idle, in W.

| Base's point (RPM) | Its leg | Speed (RPM) | Base | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` |
|---|---|---:|---:|---:|---:|
| 2200 | up | 2,201 | 0.37 | – | 24 (16 to 25) ↑ |
| 2750 | down | 2,750 | 0.35 | – | 11 (8 to 11) ↕ |
| 3700 | up | 3,700 | 0.61 | 2.3 (1.9 to 2.4) ↑ | 6.9 (5.9 to 7.1) ↑ |
| 4250 | down | 4,250 | 0.55 | 1.76 (1.65 to 1.78) ↕ | 5.9 (5.2 to 6.1) ↕ |
| 5200 | up | 5,200 | 0.86 | 1.49 (1.38 to 1.54) ↑ | 4.5 (4.3 to 4.7) ↑ |
| 5750 | down | 5,750 | 0.77 | – | 3.6 (3.4 to 3.7) ↕ |
| 6700 | up | 6,700 | 1.14 | – | 3.27 (3.18 to 3.34) ↑ |
| 7250 | down | 7,250 | 1.01 | – | 2.94 (2.85 to 3.03) ↕ |
| 8200 | up | 8,200 | 1.37 | – | 2.64 (2.60 to 2.69) ↑ |
| 8750 | down | 8,750 | 1.23 | – | 2.41 (2.37 to 2.48) ↕ |
| 9700 | up | 9,700 | 1.61 | – | 2.15 (2.13 to 2.18) ↑ |
| 10250 | down | 10,250 | 1.47 | – | 1.96 (1.95 to 2.01) ↕ |

**Δ A-weighted level at the base's speeds (dB).** Each run's A-weighted level, the microphones' energy mean over the top, plane and bottom microphones, less the base's; the base's column its own, in dB.

| Base's point (RPM) | Its leg | Speed (RPM) | Base | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` |
|---|---|---:|---:|---:|---:|
| 2200 | up | 2,201 | 76.16 | – | -2.84 ↑ |
| 2750 | down | 2,750 | 73.93 | – | +4.87 ↕ |
| 3700 | up | 3,700 | 82.73 | +3.41 ↑ | -1.36 ↑ |
| 4250 | down | 4,250 | 80.48 | +4.43 ↕ | +5.87 ↕ |
| 5200 | up | 5,200 | 84.89 | +8.47 ↑ | +4.53 ↑ |
| 5750 | down | 5,750 | 81.81 | – | +9.84 ↕ |
| 6700 | up | 6,700 | 89.20 | – | +5.55 ↑ |
| 7250 | down | 7,250 | 87.51 | – | +9.07 ↕ |
| 8200 | up | 8,200 | 85.17 | – | +14.33 ↑ |
| 8750 | down | 8,750 | 83.93 | – | +17.00 ↕ |
| 9700 | up | 9,700 | 88.30 | – | +15.26 ↑ |
| 10250 | down | 10,250 | 89.77 | – | +15.62 ↕ |

**The largest vibration at the base's speeds (mg).** Each run's largest RMS of its three axes, ≥ where a dwell beside it reached the sensor's rail, a lower bound; the base's beside it so.

| Base's point (RPM) | Its leg | Speed (RPM) | Base | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` |
|---|---|---:|---:|---:|---:|
| 2200 | up | 2,201 | 386 | – | 157 ↑ |
| 2750 | down | 2,750 | 383 | – | 2,297 ↕ |
| 3700 | up | 3,700 | 261 | 739 ↑ | 721 ↑ |
| 4250 | down | 4,250 | 229 | 738 ↕ | 3,585 ↕ |
| 5200 | up | 5,200 | 194 | 900 ↑ | 891 ↑ |
| 5750 | down | 5,750 | 198 | – | ≥ 8,318 ↕ |
| 6700 | up | 6,700 | 207 | – | ≥ 9,828 ↑ |
| 7250 | down | 7,250 | 235 | – | ≥ 4,973 ↕ |
| 8200 | up | 8,200 | 311 | – | 5,955 ↑ |
| 8750 | down | 8,750 | 456 | – | ≥ 7,199 ↕ |
| 9700 | up | 9,700 | 710 | – | ≥ 7,999 ↑ |
| 10250 | down | 10,250 | 885 | – | ≥ 9,442 ↕ |

**Each run at equal thrust.** Against the motor alone nothing is at equal thrust, as it makes none: so each propeller's own values at round thrusts every one reaches, 8 to 14 g, along its own settled points walked in the order of their targets, never extrapolated, its leg's mark after each; g/W less idle is the thrust over the power less idle there. Each run's own, side by side: to set one against another, make that one the base. Where a run's zero moved, each value has in brackets the range its points give when each is moved to either end of what its zeros allow.

**Electrical power at equal thrust (W).**

| Thrust (g) | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` |
|---:|---:|---:|
| 8 | 4.7 (4.5 to 5.5) ↕ | 2.5 (2.1 to 3.0) ↕ |
| 9 | 5.6 (5.4 to 6.3) ↕ | 3.2 (3.1 to 3.4) ↕ |
| 10 | 6.5 (6.4 to 7.0) ↕ | 3.6 (3.5 to 3.9) ↕ |
| 11 | 7.5 (7.4 to 8.0) ↓ | 4.1 (3.9 to 4.4) ↕ |
| 12 | 8.5 (8.3 to 9.2) ↕ | 4.5 (4.3 to 4.8) ↕ |
| 13 | 9.5 (9.2 to 10.4) ↕ | 5.0 (4.8 to 5.3) ↕ |
| 14 | 10.4 (10.1 to 10.4) ↕ | 5.5 (5.3 to 5.7) ↕ |

**Power less idle at equal thrust (W).**

| Thrust (g) | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` |
|---:|---:|---:|
| 8 | 4.3 (4.1 to 5.2) ↕ | 2.3 (1.9 to 2.8) ↕ |
| 9 | 5.3 (5.1 to 5.9) ↕ | 3.0 (2.9 to 3.2) ↕ |
| 10 | 6.2 (6.1 to 6.7) ↕ | 3.4 (3.3 to 3.7) ↕ |
| 11 | 7.1 (7.1 to 7.6) ↓ | 3.8 (3.7 to 4.1) ↕ |
| 12 | 8.1 (8.0 to 8.9) ↕ | 4.3 (4.1 to 4.6) ↕ |
| 13 | 9.1 (8.9 to 10.1) ↕ | 4.8 (4.6 to 5.1) ↕ |
| 14 | 10.1 (9.7 to 10.1) ↕ | 5.3 (5.1 to 5.5) ↕ |

**g/W less idle at equal thrust.**

| Thrust (g) | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` |
|---:|---:|---:|
| 8 | 1.9 (1.5 to 1.9) ↕ | 3.5 (2.9 to 4.2) ↕ |
| 9 | 1.7 (1.5 to 1.8) ↕ | 3.0 (2.8 to 3.1) ↕ |
| 10 | 1.61 (1.49 to 1.64) ↕ | 2.9 (2.7 to 3.1) ↕ |
| 11 | 1.54 (1.44 to 1.56) ↓ | 2.9 (2.7 to 3.0) ↕ |
| 12 | 1.48 (1.35 to 1.51) ↕ | 2.8 (2.6 to 2.9) ↕ |
| 13 | 1.43 (1.29 to 1.47) ↕ | 2.7 (2.6 to 2.8) ↕ |
| 14 | 1.39 (1.39 to 1.44) ↕ | 2.6 (2.5 to 2.7) ↕ |

**A-weighted level at equal thrust (dB).**

| Thrust (g) | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` |
|---:|---:|---:|
| 8 | 85.9 (85.4 to 86.0) ↕ | 88.8 (88.2 to 89.5) ↕ |
| 9 | 85.4 (85.1 to 85.5) ↕ | 90.0 (89.8 to 90.5) ↕ |
| 10 | 84.9 (84.7 to 85.0) ↕ | 90.9 (90.6 to 91.4) ↕ |
| 11 | 84.5 (84.5 to 85.7) ↓ | 91.7 (91.4 to 92.4) ↕ |
| 12 | 87 (87 to 89) ↕ | 92.6 (92.2 to 93.1) ↕ |
| 13 | 90 (89 to 92) ↕ | 93.4 (93.1 to 93.8) ↕ |
| 14 | 92.1 (91.2 to 92.1) ↕ | 94.2 (93.9 to 94.6) ↕ |

## `2026-12-22_0948_tor3f110`

**Run:** `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)`, as the legends and tables name it.

- **Kind:** `propeller`
- **Name:** `tor3f110`
- **Propeller:** `toroidal_3fins_100mm`
- **Diameter:** 110 mm (config.json's `propeller.diameter_mm`; the wake's average loading, ratio and r/R rest on it)
- **State:** `done`
- **Firmware:** `0.4.2672130`
- **Started:** `2026-12-22T09:48:23-05:00`
- **Sweeps:** `1`
- **Dwell:** `10 s`
- **Zero at the top's turn:** yes: each sweep set to stop for a zero between its legs
- **Where:** `propellers/toroidal_3fins_100mm_data`
- **Sensors:** cell: calibrated; wake: `SDP810-500Pa`; vibration: yes; microphones: `top, plane, bottom`
- **Supply:** 14,952 mV, near the 15 V setting; the charger 3,000 mA; the motor's unloaded top 43,361 RPM (kv × V)
- **Limits at the experiment's voltage:** the throttle ceiling 724 of 1999 (while armed, the board works it out again at each INA226 result from the loaded voltage, so under load it was higher by the supply's sag); the soft limit 33.64 W; the range rule at 101.67 g lifting, -65.33 g pushing; the force stop at 121.67 g lifting, -85.33 g pushing; the cell rated 100 g; the propeller weighed 12.995 g, declared 6 g, 7.0 g apart: a lead caught, a stale tare, or a part weighed with it
- **Thrust's floor:** none in config.json: the thrust rule's band its percentage alone, as before the floor
- **Vibration's watch and ceiling:** neither: config.json has no `vibration` member, as an experiment begun on a firmware before the vibration's watch and ceiling
- **Room's temperature:** the SHT45's plus -3 °C (`calibration.room_temperature_offset_c` in config.json): points.csv's room temperature and humidity are the room's, as the board corrected them
- **Room's floor:** top 63.3, plane 64.4, bottom 66.8 dB(A), the energy mean of the two silences
- **Air:** ρ 1.1774 to 1.1862 kg/m³ over the run (CIPM-2007), from 1018.25 to 1018.30 hPa, 23.64 to 25.77 °C and 66.8 to 73.4 % over its 12 windows: from the BMP280's pressure as read -- its offset, `calibration.room_pressure_offset_pa`, is 0 Pa, not yet set against a weather station (bring-up, "The room's air") -- and the room's temperature and humidity, the SHT45's plus -3 °C
- **Base:** `2026-12-22_1432_base061` (from `--base`; drawn in grey)
- **Notes:** `15 V from a 100 W charger; started at 3,700 RPM with motor.lowest_steady_rpm 2,700: 136 at 9 V did not start this propeller`

**The run:** 3 of the 7 dwells recorded settled, of 13 planned; 4 did not, aimed at 6,700, 8,200, 7,450 and 5,950 RPM and reaching 6,187, 6,067, 6,036 and 5,863 RPM; all throttle-limited, the throttle ceiling 724 of 1999 at the run's voltage, the throttle over each 688 to 736 on average and 735 to 737 at most (a mean below the ceiling where the throttle reached it for part of the window; a greatest above it where the ceiling rose as the loaded supply sagged), about 5.1 to 5.4 V to the motor on average; the top reached 6,187 RPM, 20.2 g, 29.1 W, a dwell that did not settle; the climb ended: two points in a row unsettled, the last at 8,200 RPM. No speed was measured settled on both legs, so a leg's offset cannot be told from the speed's own effect: each point is one leg's.

### The board's numbers

✓ **Trusted.** All 222 numbers of points.csv the files can give agree with them: means within 0.01 % or 0.001 of their unit, levels within 0.01 dB; the telemetry means of 12 of 12 windows worked out.

**The zero:** points.csv's thrust, idle draw and wake agree reckoned against the last zero before each window, as the board writes them; against the zero line, 19 of the 32 would disagree.

32 cells are empty in points.csv and in the files alike, a part that was missing: consistent, and not counted as numbers compared. The room's air and the watch's columns are in no other file, so are never checked.

### The board's report

✓ **results.json agrees.** All 173 of its members compared agree with the analyzer's own working of the same points.csv, config.json, events.csv and files: counts, words and copied numbers equal, worked-out numbers within half a unit in the sixth significant digit it printed.

### Files

✓ 44 files; index.csv names every recording present and each one it names is there.

**Notes:**

* `config.json's id is 2026-12-22_0948_tor3f110, its folder toroidal_3fins_100mm_data`

telemetry.csv: 4326 lines over 216.2 s, 0 dropped. Microphone offsets: `none in config.json's calibration: 0 dB assumed`.

### Board health

The main board's own state, once a second, from health.csv: 216 rows over 215 s. The CPU's load is the share of each second its one core spent outside FreeRTOS's idle task; the chip's temperature is its own sensor's, the silicon's, above the board's.

✓ Nothing to flag: internal RAM stayed at 48 KB or more, the CPU under 90 % or there for a second at most, the chip at 70 °C or less.

**The board's health over the run.** Each value as read once a second, a long run's lines thinned to each stretch's least and greatest, the internal RAM's least since boot muted under what was free; the flags' thresholds dotted; the silences and the legs shaded, from points.csv.

![The board's health over the run](charts/2026-12-22_0948_tor3f110_19_board_health.svg)

| Value | Least | Greatest | Mean | Rows |
|---|---:|---:|---:|---:|
| CPU load (%) | 45.7 | 84.3 | 59.9 | 216 |
| Internal RAM free (KB) | 156 | 163 | 160.4 | 216 |
| Internal RAM, least since boot (KB) | 152 | 158 | 152.5 | 216 |
| PSRAM free (KB) | 18358 | 18361 | 18360.7 | 216 |
| Chip temperature (°C) | 33.1 | 36.1 | 34.4 | 216 |

The internal RAM's lowest during the run, 152 KB, comes from the heaps' low-water marks, each internal heap's least since boot summed, which fell below every once-a-second read: a bound, as each heap's least may have come at another moment, so perhaps less than was ever free at once. A mark counts only where it fell during the run: before the boot's first row it may be the boot's own.

### Against speed

**Thrust against speed.** Thrust from the zero line, straight between the zeros either side of each dwell. The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Thrust against speed](charts/2026-12-22_0948_tor3f110_20_thrust_against_speed.svg)

**Electrical power against speed.** The mean of V × I at the ESC, from the INA226's results in each window. The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Electrical power against speed](charts/2026-12-22_0948_tor3f110_21_power_against_speed.svg)

**The top microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The top microphone's A-weighted level against speed](charts/2026-12-22_0948_tor3f110_22_sound_top_against_speed.svg)

**The plane microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The plane microphone's A-weighted level against speed](charts/2026-12-22_0948_tor3f110_23_sound_plane_against_speed.svg)

**The bottom microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The bottom microphone's A-weighted level against speed](charts/2026-12-22_0948_tor3f110_24_sound_bottom_against_speed.svg)

### Against the base

The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), at each settled point's mean speed, interpolated between its own two nearest settled points, or its end point's own where the point's speed lies within 1 % past it, the same target measured again; "no base" outside its range, as nothing is extrapolated. Each point is the mean of its legs and sweeps, its leg the one its dwells were on, "both" where they were on each; "less idle" is the electrical power less the ESC's idle draw, from the zero line. Against a baseline, the thrust in grams alone: a baseline makes no thrust, and a share of its thrust, the cell's noise, would say nothing. Against the motor alone, Δ power is the power the propeller adds to the unloaded motor's, and it also carries the load's own losses in the motor's windings and the ESC, which grow with the current: so the propeller's own thrust per watt, its thrust over Δ less idle, is the propeller's and the drive's together, not the propeller's at its shaft; the run's own g/W less idle, less the base's, would set its thrust against the cell's noise. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

The base ran at 8.96 V and this run at 14.95 V, more than 10 % apart, past what the board's setup check warns of: the ESC's idle draw was 0.211 W at the base's voltage and 0.352 W at this run's, so the base's power and sound are a drive's at 9.0 V, and each delta sets this run against them: the drive's own losses and noise at 15.0 V were not measured.

| Target (RPM) | Speed (RPM) | Leg | Thrust (g) | Base (g) | Δ thrust (g) | Power (W) | Base (W) | Δ power (W) | Δ power (%) | Δ less idle (W) | Δ less idle (%) | Thrust ÷ Δ less idle (g/W) | Δ top (dB) | Δ plane (dB) | Δ bottom (dB) |
|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 3700 | 3700 | up | 7.4 (6.1 to 7.7) | -0.1 (-0.2 to 0.5) | 8 (6 to 8) | 4.14 | 0.82 | 3.32 | 402.9 | 3.18 | 519.9 | 2.3 (1.9 to 2.4) | 0.54 | 1.41 | 6.73 |
| 4450 | 4452 | down | 11.0 (10.6 to 11.1) | 0.43 (0.41 to 0.55) | 10.6 (10.1 to 10.7) | 7.50 | 0.82 | 6.67 | 808.8 | 6.54 | 1062.7 | 1.68 (1.62 to 1.70) | -1.78 | -1.23 | 7.48 |
| 5200 | 5198 | up | 14.5 (13.4 to 14.9) | 0.0 (-0.1 to 0.5) | 14 (13 to 15) | 10.93 | 1.07 | 9.86 | 918.5 | 9.71 | 1128.1 | 1.49 (1.38 to 1.54) | 5.85 | 3.92 | 14.36 |

### Which is louder

Each settled point against the base, `2026-12-22_1432_base061`, at equal thrust, equal electrical power and equal speed: the base's value at the point's speed interpolated between its two settled points nearest in speed, and at its thrust or power between the two of its settled points, next to each other in the order of their speeds, that hold the point's thrust or power between them; none outside its range, as nothing is extrapolated, nor where the base's thrust or power turns back as its speed rises and two stretches of it hold the point's. A verdict is the same when every delta is exactly 0; no difference when every delta lies within the sweeps' scatter at its point, the larger of this experiment's there and the base's at its two neighbours; else louder or quieter when every delta has that sign, else mixed. Each level is the mean in dB of a point's dwells, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the microphones' mean is the energy mean of the levels at the top, plane and bottom microphones, which both have. As the base, `2026-12-22_1432_base061`, is a baseline, the two are compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background. A level within 3 dB of its room's floor, the energy mean of its two silences' levels, is mostly the room's and the microphones' own noise, and only a bound: a delta against a base there is at least what it reads, one of this experiment's there at most, and with both there says nothing; such points are left out of a verdict that has others.

- Over the range of speed the 2 runs against this base share, each end widened by 1 %, so that their headlines read alike. At equal speed (3,700 to 5,198 RPM, 3 points): 5.0 dB(A) louder on the microphones' mean (from +3.0 to +8.5), 10.9 g more thrust (from +7.5 to +14.5 g) and 6.6 W more electrical power (from +3.3 to +9.9 W). With one sweep, there is no scatter to judge by. Above 18 kHz: mixed, from -4.91 to +5.13 dB, +0.7 on average.

**Notes:**

* `the base 2026-12-22_1432_base061 is a baseline, compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background`

Every verdict: each level along each axis, at each microphone and at their mean, over the points the base covers, along this run's own range, not the range the runs against the base share, so a mean here may differ from its headline's.

| Axis | Level | Microphone | Points | Range | Mean Δ (dB) | Least Δ (dB) | Greatest Δ (dB) | Verdict |
|---|---|---|---:|---|---:|---:|---:|---|
| equal speed | A-weighted | top | 3 | 3,700 to 5,198 RPM | 1.54 | -1.78 | 5.85 | mixed, from -1.78 to +5.85 dB; one sweep, no scatter to judge by |
| equal speed | A-weighted | plane | 3 | 3,700 to 5,198 RPM | 1.37 | -1.23 | 3.92 | mixed, from -1.23 to +3.92 dB; one sweep, no scatter to judge by |
| equal speed | A-weighted | bottom | 3 | 3,700 to 5,198 RPM | 9.52 | 6.73 | 14.36 | louder; one sweep, no scatter to judge by |
| equal speed | A-weighted | mean | 3 | 3,700 to 5,198 RPM | 4.98 | 3.04 | 8.48 | louder; one sweep, no scatter to judge by |
| equal speed | unweighted | top | 1 | 5,198 to 5,198 RPM | 6.44 | 6.44 | 6.44 | louder; one sweep, no scatter to judge by; 2 points within 3 dB of a room's floor left out |
| equal speed | unweighted | plane | 3 | 3,700 to 5,198 RPM | 5.52 | 5.08 | 5.88 | louder; one sweep, no scatter to judge by |
| equal speed | unweighted | bottom | 3 | 3,700 to 5,198 RPM | 17.13 | 14.99 | 19.69 | louder, by at least each delta: the base lies within 3 dB of its room's floor; one sweep, no scatter to judge by |
| equal speed | unweighted | mean | 3 | 3,700 to 5,198 RPM | 11.72 | 10.88 | 12.66 | louder; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | top | 3 | 3,700 to 5,198 RPM | -0.97 | -7.30 | 4.64 | mixed, from -7.30 to +4.64 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | plane | 3 | 3,700 to 5,198 RPM | -1.23 | -7.32 | 2.76 | mixed, from -7.32 to +2.76 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | bottom | 3 | 3,700 to 5,198 RPM | 4.26 | -1.05 | 9.61 | mixed, from -1.05 to +9.61 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | mean | 3 | 3,700 to 5,198 RPM | 0.68 | -4.91 | 5.13 | mixed, from -4.91 to +5.13 dB; one sweep, no scatter to judge by |

Every point's comparison: its speed, thrust and power, the microphones' mean dB(A), the base's at each axis and the delta, "no base" outside its range, and the loads' deltas, in their own units, as a share of a baseline's thrust, the cell's noise, would say nothing, and in place of a delta of g/W, which would set the thrust against that noise, the propeller's own thrust per watt, its thrust over its power less idle less the motor alone's, which also carries the drive's extra losses under its load. A thrust, and a value made from it, has in brackets the range its zeros allow where the cell's zero moved by more than 0.1 g, as "Against the base" says.

<details>
<summary>Each point against the base: 3 rows</summary>

| Target (RPM) | Speed (RPM) | Thrust (g) | Power (W) | dB(A), mean | Base at equal speed | Δ (dB) | Δ thrust at equal speed (g) | Δ electrical power at equal speed (W) | Thrust ÷ Δ less idle at equal speed, the propeller's own (g/W) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 3700 | 3700 | 7.4 (6.1 to 7.7) | 4.14 | 86.14 | 82.72 | 3.41 | 8 (6 to 8) | 3.32 | 2.3 (1.9 to 2.4) |
| 4450 | 4452 | 11.0 (10.6 to 11.1) | 7.50 | 84.46 | 81.42 | 3.04 | 10.6 (10.1 to 10.7) | 6.67 | 1.68 (1.62 to 1.70) |
| 5200 | 5198 | 14.5 (13.4 to 14.9) | 10.93 | 93.36 | 84.88 | 8.48 | 14 (13 to 15) | 9.86 | 1.49 (1.38 to 1.54) |

</details>

### Loudness against thrust and power

**The A-weighted level against thrust.** Each settled point's A-weighted level, from its WAV files through the board's A-weighting, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its thrust from the zero line, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against thrust](charts/2026-12-22_0948_tor3f110_25_level_against_thrust.svg)

**The A-weighted level against electrical power.** Each settled point's A-weighted level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its electrical power, the mean of V × I at the ESC, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against electrical power](charts/2026-12-22_0948_tor3f110_26_level_against_power.svg)

**Thrust per watt against thrust.** Each settled point's thrust per watt, the zero line's thrust over its electrical power less the ESC's idle draw, against its thrust, the fair way to read it, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![Thrust per watt against thrust](charts/2026-12-22_0948_tor3f110_27_grams_per_watt_against_thrust.svg)

**The level above 18 kHz against speed.** Each settled point's level above 18 kHz, above most adults' hearing: unweighted, from 18 kHz to the file's Nyquist frequency, 24 kHz at 48,000 a second, from its Welch power, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response. Nothing above the Nyquist frequency is recorded. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), as a thin grey line without markers.

![The level above 18 kHz against speed](charts/2026-12-22_0948_tor3f110_28_above_18khz_against_speed.svg)

**The blade-passing tone against speed.** Each settled point's blade-passing tone, 3 × its dwells' measured speed ÷ 60, its level the greatest band within 2 % of it, and at least a band either side, per band of 2.93 Hz, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), as a thin grey line without markers, its tone at the same order of its own speed.

![The blade-passing tone against speed](charts/2026-12-22_0948_tor3f110_29_bpf_against_speed.svg)

### Sound per frequency

Each settled point's one-third-octave bands (IEC 61260-1, base ten), A-weighted, the mean in dB of its dwells: each band's power its bins' density × the bin width, from the same Welch power as the spectra, a bin straddling a band's edge shared in proportion, each bin weighted by the A-weighting its window's dB(A) comes from, so that each window's bands add up, by energy, to its A-weighted level. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The levels are in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. A band with no power is drawn at the scale's floor, one without a value left blank. The unweighted bands are in point_bands.csv.

**The A-weighted one-third-octave bands.** 3 settled points, in speed order; a colour every 5 dB from 10 to 90 dB(A).

![The A-weighted one-third-octave bands](charts/2026-12-22_0948_tor3f110_30_third_octave_map.svg)

**Each band against the base at equal speed.** Each band's delta, its A-weighted level less the base's, `2026-12-22_1432_base061`'s, at the point's speed, interpolated between the base's two settled points nearest in speed: red where this experiment is louder, blue where it is quieter, on a scale symmetric about 0 in steps of 5 dB, each centred on a multiple of it, to ±32.5 dB, which 90 % of the deltas lie within; a delta beyond it takes the end's colour; a cell with no base value, outside its range, hatched. An A-weighted delta equals the unweighted one only where the sound sits at the same frequencies on both sides: where a tone moves within its band, as tones do at equal thrust, the weighting's slope across the band moves the delta too, by up to the 3 to 6 dB it climbs across a band below 100 Hz. comparisons.csv holds both.

![Each band against the base at equal speed](charts/2026-12-22_0948_tor3f110_31_band_deltas_at_equal_speed.svg)

### Spectra per point

Each settled point's spectra, a chart each in speed order: above, each microphone's spectrum, the mean in dB of its dwells', each 1/24-octave band the loudest of its 2.93 Hz bands (Welch's method, Hann windows of 16,384 samples at 48 kHz overlapping by half), as the noise across the run is, from 20 Hz to the Nyquist frequency, 24 kHz at 48,000 a second, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the region above 18 kHz, above most adults' hearing, shaded: the microphones are specified to 15 kHz, so a level there reads low, by an amount the part does not specify. The tones at the point's mean speed as dashed rules. Below, its one-third-octave bands, A-weighted, as steps, each microphone's dB(A), its dwells' mean, in the legend. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. Dotted, in each microphone's colour, the base's, `2026-12-22_1432_base061`'s, settled point nearest in speed within 5 %: a measured spectrum, not a blend of two, as the tones move with the speed.

<details>
<summary>Spectra per point: 3 charts</summary>

**The point of 3700 RPM.** 3,700 RPM measured, 1 dwell; dotted, the base's point of 3700 RPM, 3,700 RPM measured, +0.0 %.

![The point of 3700 RPM](charts/2026-12-22_0948_tor3f110_32_point_spectrum.svg)

**The point of 4450 RPM.** 4,452 RPM measured, 1 dwell; dotted, the base's point of 4250 RPM, 4,250 RPM measured, -4.5 %.

![The point of 4450 RPM](charts/2026-12-22_0948_tor3f110_33_point_spectrum.svg)

**The point of 5200 RPM.** 5,198 RPM measured, 1 dwell; dotted, the base's point of 5200 RPM, 5,200 RPM measured, +0.0 %.

![The point of 5200 RPM](charts/2026-12-22_0948_tor3f110_34_point_spectrum.svg)

</details>

### The loudest point

The settled dwell with the greatest A-weighted level at any microphone, each level as the charts take it: its loads, its levels, its spectra and its tones, set against the base at equal speed.

- **Dwell:** `sweep 1, up leg, point 2 (5200 RPM)`, 5,198 RPM measured
- **Loads:** thrust 14.5 (13.4 to 14.9) g by the zeros either side; electrical power 10.9 W; 10.6 W less the ESC's idle draw; 1.37 (1.27 to 1.41) g/W less idle
- **Levels:** top 89.3 dB(A), 99.2 dB unweighted; plane 91.3 dB(A), 102.5 dB unweighted; bottom 96.4 dB(A), 110.7 dB unweighted; the loudest at the bottom microphone
- **Louder, not settled:** `sweep 1, up leg, point 3 (6700 RPM)`, 6,187 RPM measured, `unsettled, throttle_limited`: bottom 102.5 dB(A), 6.1 dB above the loudest point's; it did not settle, so it is no point of the comparisons
- **Base:** `2026-12-22_1432_base061`'s `sweep 1, up leg, point 3 (5200 RPM)`, 5,200 RPM measured, +0.0 %

**The loudest point's spectrum.** Welch's method over the whole recording, Hann windows of 16,384 samples at 48 kHz, as long at another rate, overlapping by half: the level in each band of 2.93 Hz, a tone at its own level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The base, `2026-12-22_1432_base061`, at its `sweep 1, up leg, point 3 (5200 RPM)`, as thinner grey lines beneath, each microphone's. The tones from the measured speed, 5,198 RPM, as dashed rules.

![The loudest point's spectrum](charts/2026-12-22_0948_tor3f110_35_loudest_spectrum.svg)

Each tone's level, the greatest band within 2 % of its frequency, and at least a band either side, at each microphone: the base's at the same order of its own measured speed, and the difference, the experiment less the base.

| Tone | Frequency (Hz) | Base frequency (Hz) | top (dB) | top, base (dB) | top, Δ (dB) | plane (dB) | plane, base (dB) | plane, Δ (dB) | bottom (dB) | bottom, base (dB) | bottom, Δ (dB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| shaft | 86.6 | 86.7 | 59.3 | 47.9 | 11.4 | 69.3 | 51.3 | 17.9 | 87.5 | 55.9 | 31.6 |
| BPF | 259.9 | 260.0 | 61.8 | 48.2 | 13.6 | 86.6 | 47.3 | 39.3 | 80.8 | 48.8 | 32.0 |
| 2×BPF | 519.8 | 520.0 | 64.5 | 48.4 | 16.1 | 66.2 | 49.3 | 16.9 | 73.0 | 50.9 | 22.1 |
| 3×BPF | 779.7 | 780.0 | 61.5 | 38.6 | 23.0 | 61.3 | 45.3 | 16.1 | 68.1 | 45.2 | 23.0 |
| 4×BPF | 1039.6 | 1040.0 | 68.2 | 48.0 | 20.2 | 63.2 | 52.7 | 10.5 | 76.5 | 65.8 | 10.6 |
| 5×BPF | 1299.5 | 1300.0 | 54.8 | 32.3 | 22.5 | 54.0 | 31.3 | 22.6 | 62.4 | 36.1 | 26.3 |
| electrical | 519.8 | 520.0 | 64.5 | 48.4 | 16.1 | 66.2 | 49.3 | 16.9 | 73.0 | 50.9 | 22.1 |

The strongest other peaks of the bottom microphone's spectrum, loudest first: each a band standing 6 dB or more above the floor around it, the median of the bands within a sixth of an octave either side, none within a listed tone's reach, and none within a louder peak's, as a tone spread by a wandering speed is one peak.

| Frequency (Hz) | Level (dB) | Against the shaft |
|---:|---:|---:|
| 6216.8 | 78.0 | 71.76 × shaft |
| 1552.7 | 71.0 | 17.92 × shaft |
| 5698.2 | 69.0 | 65.77 × shaft |
| 12955.1 | 67.0 | 149.54 × shaft |
| 2071.3 | 66.6 | 23.91 × shaft |

### The noise across the run

Every recorded window in the order measured, 9 in all, one column each: the silence, each dwell, an unsettled or aborted one too, marked ×, and the silence after; a zero records nothing. The colour of each 1/24-octave band is the greatest of the bands of the window's spectrum that fall in it, from the same Hann windows as at the loudest point, 2.93 Hz each, so that the colours read on its spectrum's scale and a tone keeps its level at every frequency; broadband noise reads a dB or two above its level per band. One scale serves all the run's microphones, a colour every 5 dB from 10 dB, at or below its quietest band, to 105 dB, above its loudest, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); a band of zeros is drawn at the floor. Rules part the sweeps and, finer, the legs. On each dwell's column, short white marks at its shaft, BPF and 2×BPF from its measured speed, from the bottom up; the shaft's alone without blades.

**The top microphone's noise across the run.** 9 windows.

![The top microphone's noise across the run](charts/2026-12-22_0948_tor3f110_36_noise_map_top.svg)

**The plane microphone's noise across the run.** 9 windows.

![The plane microphone's noise across the run](charts/2026-12-22_0948_tor3f110_37_noise_map_plane.svg)

**The bottom microphone's noise across the run.** 9 windows.

![The bottom microphone's noise across the run](charts/2026-12-22_0948_tor3f110_38_noise_map_bottom.svg)

### The wake's loading

The wake is the SDP810's mean at the mouth -- the P+ barb's open end, facing up into the wake -- less its zero line, straight between the zeros either side of each dwell, × 966 ÷ p for the window's pressure p in hPa: Sensirion calibrates the part at 966 hPa, so in a room at p hPa it reads p ÷ 966 of the true pressure (protocol.md, "Analysis"), here × 0.9486 to 0.9487.

By momentum theory the total-pressure rise at the mouth is the **local loading** of the ring of the disc its air came through.

The mouth, 15 mm from the motor's axis and 102 mm above the base (config.json's `stand.wake_radius_mm` and `stand.wake_height_mm`), lies 48 mm below the propeller's plane, 0.87 R for the 110 mm of config.json's `propeller.diameter_mm`; there the slipstream has narrowed to 0.777 of its radius at the disc (actuator-disc theory, tools/stand.py's contraction), so the air at the mouth came through the disc at r = 19.3 mm, **r/R = 0.35**.

The **average loading** is the thrust from the zero line over the disc's area, T ÷ (π D² ÷ 4); the **ratio**, the wake over it, is that ring's share of the load: above 1 the ring carries more than the average, below 1 less. Both rest on config.json's diameter, 110 mm: the average loading goes as 1 ÷ D², so a diameter 1 % off moves every ratio 2 %, and r/R about 1 %; the print's own diameter is worth measuring. A dwell is given a ratio only where its average loading is at least 4 times each zero's uncertainty under it, so that neither zero alone moves the ratio by more than a quarter: the wake's, ±0.5 Pa, so 2 Pa at least; and the cell's, the largest step from one zero to the next in the dwell's sweep, which the zero line, straight between them, may have put anywhere: sweep 1's 1.557 g, its zero after flagged `zero_drift`, 1.61 Pa at this diameter, so 6.43 Pa (*The zeros*). Across the settled points the ratio runs 0.97 to 0.99; the run's, the wakes summed over the average loadings summed, so that each point counts by its load, is **0.984**; one sweep, so no spread to check: bring-up expects the sweeps to agree within a few percent.

**The wake against speed.** Each dwell's wake, its legs and sweeps as the speed charts draw them, an unsettled dwell too. The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), as a thin grey line without markers, its wake the motor's own. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against speed](charts/2026-12-22_0948_tor3f110_39_wake_against_speed.svg)

**The wake against thrust.** Each dwell's wake against its thrust from the zero line. The base, a baseline, makes no thrust, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against thrust](charts/2026-12-22_0948_tor3f110_40_wake_against_thrust.svg)

**The local loading against thrust.** Each dwell's ratio, its wake over its average loading, T ÷ (π D² ÷ 4), against its thrust; the dotted line is the average, 1. The base, a baseline, makes no thrust and has no ratio, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The local loading against thrust](charts/2026-12-22_0948_tor3f110_41_local_loading_against_thrust.svg)

**Each settled point**, the mean of its settled dwells over its legs and sweeps: the wake less its zero line, the correction at the point's pressure, the wake corrected, and the standard deviation of telemetry's 50 ms lines in each dwell, as read -- the wake's unsteadiness slower than about 10 Hz, the blades' passing averaged out by the lines; the room's pressure and the air's density. Then the average loading and the ratio, the point's wakes summed over its average loadings summed.

| Target (RPM) | Speed (RPM) | Thrust (g) | Less zero (Pa) | × 966 ÷ p | Wake (Pa) | Deviation as read (Pa) | Pressure (hPa) | Density (kg/m³) | Average loading (Pa) | Ratio |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 3700 | 3700 | 7.45 | 7.884 | 0.9487 | 7.480 | 1.736 | 1018.26 | 1.1778 | 7.685 | 0.973 |
| 4450 | 4452 | 11.01 | 11.837 | 0.9486 | 11.229 | 2.250 | 1018.29 | 1.1862 | 11.360 | 0.988 |
| 5200 | 5198 | 14.49 | 15.538 | 0.9487 | 14.740 | 3.189 | 1018.26 | 1.1795 | 14.956 | 0.986 |

**Against the base at equal speed.** `2026-12-22_1432_base061`'s wake at each settled point's measured speed, interpolated; "no base" outside its range. A baseline is set against the speed alone: it makes no thrust, and its wake, the motor's own, is the background the propeller's stands on.

<details>
<summary>The wake against the base: 3 rows</summary>

| Target (RPM) | Speed (RPM) | Wake (Pa) | Base (Pa) | Δ wake (Pa) |
|---:|---:|---:|---:|---:|
| 3700 | 3700 | 7.48 | -0.01 | 7.48 |
| 4450 | 4452 | 11.23 | 0.00 | 11.23 |
| 5200 | 5198 | 14.74 | 0.01 | 14.74 |

</details>

**What the wake cannot tell.** The mouth reads one ring of the disc, at one place round it, not the disc: the ratio says how that ring is loaded against the average, not how the rest of the disc is. Swirl meets the mouth at about 10-30° (an estimate), and its own dynamic pressure adds tan² of that angle to the reading, about 3 % at 10° and 33 % at 30°; the bare barb reads within 1 % only within about ±20° of the flow, a coned sleeve within ±28° (Gracey; stand.md recommends the sleeve); turbulence adds a few percent, which no dwell's mean removes; the motor and its seat bend the wake's core, so the ring is an estimate from actuator-disc theory, not a measurement; and the probe itself sounds in each wake. So the ratio's absolute value carries these errors: propellers are set against each other at equal diameter, where the mouth samples the same ring and meets them alike.

### Vibration

Each dwell's vibration, each axis's RMS less its mean in mg, in the stand's axes as the board wrote them: points.csv's, the analyzer's own from the dwell's file under vibration/ where it read one. It is the stand's safety view: a print that cracks or a seat that loosens shakes here first. A dwell some of whose samples sit at the sensor's rail, ±16 g, its full scale, was clipped there, so its RMS reads low: a lower bound, marked with an open triangle in the charts and ≥ in the table, with the share of its samples at the rail, counted on each axis in its file; where the analyzer read no file for it, the board's `vibration_full_scale` warning inside its window marks all three of its axes so, as the warning names no axis and counts no sample, its share then "warned". The largest: y 1,603 mg at 6,036 RPM, `sweep 1, down leg, point 1 (7450 RPM)`; the base's largest at that speed 201 mg. No dwell reached the rail.

The run's watch and ceiling: neither: config.json has no `vibration` member, as an experiment begun on a firmware before the vibration's watch and ceiling. With no ceiling, the table's column of it is a dash. The watch's column is its largest excursion in the dwell as a share of its band, points.csv's, 1 at the band's edge, where the rule fires once held.

**The vibration against speed.** Each axis's RMS in mg against the speed, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound. The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), as a thin grey line, over the run's speeds alone.

![The vibration against speed](charts/2026-12-22_0948_tor3f110_42_vibration_against_speed.svg)

**The vibration against thrust.** Each axis's RMS in mg against the thrust from the zero line, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound.

![The vibration against thrust](charts/2026-12-22_0948_tor3f110_43_vibration_against_thrust.svg)

Each dwell's vibration, the ones that did not settle too: each axis's RMS in mg, ≥ where it is a lower bound, and each such axis's share of its samples at the rail, in %; the highest axis against the ceiling, and the watch's largest excursion as a share of its band.

<details>
<summary>The vibration of each dwell: 7 rows</summary>

| Point | Speed (RPM) | Thrust (g) | x (mg) | y (mg) | z (mg) | At the rail (%) | Highest, % of the ceiling | Watch (share) | Flags |
|---|---:|---:|---:|---:|---:|---|---|---:|---|
| `sweep 1, up leg, point 1 (3700 RPM)` | 3700 | 7.4 (6.1 to 7.7) | 235 | 739 | 248 | – | – | – |  |
| `sweep 1, up leg, point 2 (5200 RPM)` | 5198 | 14.5 (13.4 to 14.9) | 461 | 900 | 719 | – | – | – |  |
| `sweep 1, up leg, point 3 (6700 RPM)` | 6187 | 20.2 (19.5 to 21.1) | 987 | 1,573 | 896 | – | – | – | `unsettled, throttle_limited` |
| `sweep 1, up leg, point 4 (8200 RPM)` | 6067 | 19.4 (19.1 to 20.7) | 994 | 1,548 | 1,191 | – | – | – | `unsettled, throttle_limited` |
| `sweep 1, down leg, point 1 (7450 RPM)` | 6036 | 18.7 (18.6 to 19.0) | 1,096 | 1,603 | 1,117 | – | – | – | `unsettled, throttle_limited` |
| `sweep 1, down leg, point 2 (5950 RPM)` | 5863 | 17.8 (17.5 to 17.9) | 1,074 | 1,438 | 1,155 | – | – | – | `unsettled, throttle_limited` |
| `sweep 1, down leg, point 3 (4450 RPM)` | 4452 | 11.0 (10.6 to 11.1) | 435 | 738 | 471 | – | – | – |  |

</details>

### The dwells and the silences

The analyzer's values, from telemetry.csv and the WAV files; a dry run's speed is points.csv's, simulated. Thrust and the power less the ESC's idle draw from the zero line, and g/W the one over the other, where that power is above zero; the wake from the zero line × 966 ÷ p, a dwell's alone. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

| Point | Speed (RPM) | Thrust (g) | Power (W) | Less idle (W) | Current (A) | Supply (V) | g/W less idle | top dB(A) | plane dB(A) | bottom dB(A) | Wake (Pa) | ESC (°C) | Flags | Check |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `the silence` | – | – | 0.349 | – | 0.0233 | 14.9517 | – | 63.73 | 64.72 | 67.45 | – | – |  | ✓ |
| `sweep 1, up leg, point 1 (3700 RPM)` | 3699.6 | 7.4 (6.1 to 7.7) | 4.139 | 3.786 | 0.2774 | 14.9189 | 2.0 (1.6 to 2.0) | 81.68 | 85.97 | 88.39 | 7.480 | 38.6 |  | ✓ |
| `sweep 1, up leg, point 2 (5200 RPM)` | 5198.1 | 14.5 (13.4 to 14.9) | 10.928 | 10.576 | 0.7355 | 14.8591 | 1.37 (1.27 to 1.41) | 89.28 | 91.28 | 96.35 | 14.740 | 40.6 |  | ✓ |
| `sweep 1, up leg, point 3 (6700 RPM)` | 6187.0 | 20.2 (19.5 to 21.1) | 29.068 | 28.717 | 1.9778 | 14.6970 | 0.70 (0.68 to 0.73) | 89.11 | 91.63 | 102.46 | 21.301 | 42.7 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, up leg, point 4 (8200 RPM)` | 6067.3 | 19.4 (19.1 to 20.7) | 28.639 | 28.285 | 1.9479 | 14.7021 | 0.68 (0.68 to 0.73) | 87.09 | 89.97 | 100.12 | 20.362 | 44.1 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, down leg, point 1 (7450 RPM)` | 6035.7 | 18.7 (18.6 to 19.0) | 28.269 | 27.919 | 1.9225 | 14.7037 | 0.671 (0.665 to 0.682) | 86.56 | 89.51 | 101.38 | 19.704 | 46.5 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, down leg, point 2 (5950 RPM)` | 5863.3 | 17.8 (17.5 to 17.9) | 24.801 | 24.457 | 1.6832 | 14.7339 | 0.73 (0.71 to 0.73) | 85.61 | 88.63 | 99.98 | 17.936 | 46.7 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, down leg, point 3 (4450 RPM)` | 4451.5 | 11.0 (10.6 to 11.1) | 7.496 | 7.153 | 0.5035 | 14.8884 | 1.54 (1.48 to 1.55) | 78.44 | 81.69 | 87.93 | 11.229 | 46.1 |  | ✓ |
| `the silence after` | – | 0.040 | 0.326 | – | 0.0218 | 14.9502 | – | 62.82 | 63.95 | 66.03 | – | – |  | ✓ |

### The room

Each microphone's A-weighted level in the silence before the sweeps and in the silence after them, from the WAV files, less the position's offset; the floor is their energy mean, or one silence's level alone, and more than 3 dB between them is a change.

| Microphone | The silence dB(A) | The silence after dB(A) | Change (dB) | Floor dB(A) | Changed |
|---|---:|---:|---:|---:|---|
| top | 63.73 | 62.82 | -0.91 | 63.30 | no |
| plane | 64.72 | 63.95 | -0.77 | 64.35 | no |
| bottom | 67.45 | 66.03 | -1.43 | 66.80 | no |

### The room's air

Each room sensor's own reading over the run beside the room's, which the experiments take: the SHT45's plus the offset in use, -3 °C (`calibration.room_temperature_offset_c` in config.json), its humidity moved to that temperature. Each value is the mean, and the range, of its windows' means in points.csv, the parts' before any offset; above the room's, the mean over the windows that have both of the sensor's temperature less the room's; at the room's temperature, the mean over the same windows of the part's humidity moved to the room's temperature, its vapour pressure kept, as the board moves the SHT45's.

| Sensor | Temperature (°C) | Its range (°C) | Above the room's (°C) | Humidity (%) | Its range (%) | At the room's temperature (%) | Windows |
|---|---:|---|---:|---:|---|---:|---:|
| Room (the SHT45's + offset) | 24.42 | 23.64 to 25.77 | – | 70.68 | 66.80 to 73.38 | – | 12 |
| SHT45, its own | 27.42 | 26.64 to 28.77 | 3.00 | 59.18 | 56.03 to 61.38 | 70.68 | 12 |
| BMP280, its own | 27.30 | 26.68 to 28.25 | 2.87 | – | – | – | 12 |
| AHT20 | 27.05 | 26.45 to 28.02 | 2.62 | 68.63 | 66.23 to 70.56 | 80.22 | 12 |

Each reads the air where it stands: the BMP280 and the AHT20 share one module under the display's stand, the SHT45 stands in its slot beside the perfboard, and the electronics warm each differently, so the three differ and none is the room's. Each part's own accuracy adds a little, typically ±0.1 °C and ±1 % for the SHT45, ±0.3 °C and ±2 % for the AHT20, and ±0.5 °C at 25 °C for the BMP280, whose temperature is its die's, kept to compensate its pressure (their datasheets). A relative humidity belongs to its own part's temperature: the same air reads higher where it is cooler, so the SHT45's and the AHT20's agree only once both are moved to one temperature, as the last humidity column has them. A reference thermometer in the room set against the SHT45's own gives the offset again (bring-up, "The room's air").

Each window's air, the means of the BMP280's reads and of the room's temperature and humidity, the SHT45's plus -3 °C, inside it, the pressure with the BMP280's offset from a weather station (`calibration.room_pressure_offset_pa`), and the air's density from them by CIPM-2007 (Picard and others); an input that is missing is replaced alone, standard pressure for the BMP280's, config.json's temperature for the SHT45's, and 50 % humidity, as the last column says.

| Window | Pressure (hPa) | Temperature (°C) | Humidity (%) | Density (kg/m³) | From |
|---|---:|---:|---:|---:|---|
| `the silence` | 1018.25 | 25.72 | 66.98 | 1.1775 | measured |
| `sweep 1, the zero before` | 1018.26 | 25.77 | 66.80 | 1.1774 | measured |
| `sweep 1, up leg, point 1 (3700 RPM)` | 1018.26 | 25.67 | 66.87 | 1.1778 | measured |
| `sweep 1, up leg, point 2 (5200 RPM)` | 1018.26 | 25.27 | 67.86 | 1.1795 | measured |
| `sweep 1, up leg, point 3 (6700 RPM)` | 1018.26 | 24.38 | 70.45 | 1.1832 | measured |
| `sweep 1, up leg, point 4 (8200 RPM)` | 1018.27 | 23.89 | 72.02 | 1.1852 | measured |
| `sweep 1, the zero at the turn` | 1018.28 | 23.82 | 72.29 | 1.1855 | measured |
| `sweep 1, down leg, point 1 (7450 RPM)` | 1018.30 | 23.71 | 72.82 | 1.1859 | measured |
| `sweep 1, down leg, point 2 (5950 RPM)` | 1018.29 | 23.64 | 73.38 | 1.1862 | measured |
| `sweep 1, down leg, point 3 (4450 RPM)` | 1018.29 | 23.65 | 73.20 | 1.1862 | measured |
| `sweep 1, the zero after` | 1018.28 | 23.71 | 72.91 | 1.1859 | measured |
| `the silence after` | 1018.28 | 23.82 | 72.63 | 1.1854 | measured |

### The zeros

Each zero's cell mean, its drift since the zero before, the armed ESC's idle current and the wake's pressure at rest.

| Zero | Cell mean (counts) | Drift (g) | Idle current (A) | Wake (Pa) | Flags | Check |
|---|---:|---:|---:|---:|---|---|
| `sweep 1, the zero before` | -499674.9 | – | 0.0236 | -0.039 |  | ✓ |
| `sweep 1, the zero at the turn` | -470372.4 | 1.5572 | 0.0242 | -0.050 |  | ✓ |
| `sweep 1, the zero after` | -479234.0 | -0.4709 | 0.0229 | -0.043 | `zero_drift` | ✓ |

### Events

| Time | Kind | Client | Text |
|---|---|---|---|
| 09:48:23 | `reply` | `usb` | `check level=warning code=base_supply text=the supply is at 14951 mV today and was 9133 mV at the base, over 10 % apart` |
| 09:48:23 | `reply` | `usb` | `check level=warning code=base_firmware text=the firmware differs from the base's: 0.4.2672130 today, 0.1.3671f96 then` |
| 09:48:24 | `event` |  | `event time_us=26239291 kind=start text=propeller tor3f110: 1 sweep of 7 points up and 6 down, dwell 10 s` |
| 09:48:24 | `note` | `usb` | `experiment note text=15%20V%20from%20a%20100%20W%20charger;%20started%20at%203,700%20RPM%20with%20motor.lowest_steady_rpm%202,700:%20136%20at%209%20V%20did%20not%20start%20this%20propeller` |
| 09:48:24 | `event` |  | `event time_us=26513283 kind=silence text=the silence, 10 s` |
| 09:48:34 | `event` |  | `event time_us=36955331 kind=sweep text=sweep 1 of 1` |
| 09:50:08 | `event` |  | `event time_us=130625378 kind=turn text=sweep 1 of 1: the up leg ends at 8200 RPM` |
| 09:50:09 | `warning` |  | `warning time_us=131401685 code=card_slow text=experiments/2026-12-22_0948_tor3f110/audio/sweep1_up_04_plane.wav took 640 ms to write` |
| 09:50:09 | `warning` |  | `warning time_us=131966445 code=card_slow text=experiments/2026-12-22_0948_tor3f110/audio/sweep1_up_04_top.wav took 557 ms to write` |
| 09:50:10 | `warning` |  | `warning time_us=132614046 code=card_slow text=experiments/2026-12-22_0948_tor3f110/audio/sweep1_up_04_bottom.wav took 638 ms to write` |
| 09:50:53 | `warning` |  | `warning time_us=175836836 code=card_slow text=experiments/2026-12-22_0948_tor3f110/audio/sweep1_down_01_plane.wav took 609 ms to write` |
| 09:50:54 | `warning` |  | `warning time_us=176424213 code=card_slow text=experiments/2026-12-22_0948_tor3f110/audio/sweep1_down_01_top.wav took 580 ms to write` |
| 09:51:46 | `event` |  | `event time_us=228619281 kind=zero_drift text=sweep 1 of 1: the zeros are more than 0.1 g apart` |
| 09:51:49 | `event` |  | `event time_us=231962264 kind=silence text=the silence after the sweeps, 10 s` |
| 09:52:00 | `event` |  | `event time_us=242311324 kind=done text=done: 1 sweep; the room's floor, the energy mean of the two silences: top 63.3, plane 64.4, bottom 66.8 dB(A), the two within 3 dB of each other` |
| 09:52:01 | `event` |  | `event time_us=243458420 kind=report text=2026-12-22_0948_tor3f110: results.json written, 7 dwells, in 126 ms; the card's thread kept 8732 bytes of its stack; begun with 162 KB of internal RAM free, 124 KB of it DMA-capable, 68 KB in one piece` |

## `2026-12-21_1901_std3f100`

**Run:** `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)`, as the legends and tables name it.

> **The room changed:** between the silence and the silence after, top 3.5 dB quieter, plane 3.3 dB quieter, bottom 3.1 dB quieter. Its floor, their energy mean, held at neither end: equipment started or stopped nearby?

- **Kind:** `propeller`
- **Name:** `std3f100`
- **Propeller:** `standard_3fins_100mm`
- **Diameter:** 100 mm (config.json's `propeller.diameter_mm`; the wake's average loading, ratio and r/R rest on it)
- **State:** `done`
- **Firmware:** `0.1.3671f96`
- **Started:** `2026-12-21T19:01:55-05:00`
- **Sweeps:** `1`
- **Dwell:** `10 s`
- **Zero at the top's turn:** yes: each sweep set to stop for a zero between its legs
- **Where:** `propellers/standard_3fins_100mm_data`
- **Sensors:** cell: calibrated; wake: `SDP810-500Pa`; vibration: yes; microphones: `top, plane, bottom`
- **Supply:** 9,132 mV, near the 9 V setting; the charger 3,000 mA; the motor's unloaded top 26,483 RPM (kv × V)
- **Limits at the experiment's voltage:** the throttle ceiling 1325 of 1999 (while armed, the board works it out again at each INA226 result from the loaded voltage, so under load it was higher by the supply's sag); the soft limit 20.55 W; the range rule at 101.67 g lifting, -77.05 g pushing; the force stop at 121.67 g lifting, -97.05 g pushing; the cell rated 100 g; the propeller weighed 1.276 g, declared 1.2 g
- **Thrust's floor:** none in config.json: the thrust rule's band its percentage alone, as before the floor
- **Vibration's watch and ceiling:** neither: config.json has no `vibration` member, as an experiment begun on a firmware before the vibration's watch and ceiling
- **Room's floor:** top 62.9, plane 63.2, bottom 65.5 dB(A), the energy mean of the two silences
- **Air:** ρ 1.1721 to 1.1821 kg/m³ over the run (CIPM-2007), from 1018.45 to 1018.58 hPa, 25.07 to 27.44 °C and 53.7 to 58.0 % over its 18 windows: from the BMP280's pressure as read -- its offset, `calibration.room_pressure_offset_pa`, is 0 Pa, not yet set against a weather station (bring-up, "The room's air") -- and the SHT45's temperature and humidity
- **Base:** `2026-12-22_1432_base061` (from `--base`; drawn in grey)

**The run:** 12 of the 13 dwells recorded settled, of 17 planned; 1 did not, aimed at 11,200 RPM and reaching 10,787 RPM; throttle-limited, the throttle ceiling 1325 of 1999 at the run's voltage, the throttle over it 1,371 on average and 1,372 at most (a greatest above it where the ceiling rose as the loaded supply sagged), about 6.1 V to the motor on average; the top reached 10,787 RPM, 38.4 g, 22.6 W, a dwell that did not settle; the climb ended: the soft power limit reached at 11,200 RPM. No speed was measured settled on both legs, so a leg's offset cannot be told from the speed's own effect: each point is one leg's.

### The board's numbers

✓ **Trusted.** All 348 numbers of points.csv the files can give agree with them: means within 0.01 % or 0.001 of their unit, levels within 0.01 dB; the telemetry means of 18 of 18 windows worked out.

**The zero:** points.csv's thrust, idle draw and wake agree reckoned against the last zero before each window, as the board writes them; against the zero line, 29 of the 50 would disagree.

32 cells are empty in points.csv and in the files alike, a part that was missing: consistent, and not counted as numbers compared. The room's air and the watch's columns are in no other file, so are never checked.

### The board's report

✓ **results.json agrees.** All 242 of its members compared agree with the analyzer's own working of the same points.csv, config.json, events.csv and files: counts, words and copied numbers equal, worked-out numbers within half a unit in the sixth significant digit it printed.

### Files

✓ 67 files; index.csv names every recording present and each one it names is there.

**Notes:**

* `config.json's id is 2026-12-21_1901_std3f100, its folder standard_3fins_100mm_data`

telemetry.csv: 5327 lines over 266.3 s, 0 dropped. Microphone offsets: `none in config.json's calibration: 0 dB assumed`.

### Board health

No health.csv: recorded from firmware 0.2 on.

### Against speed

**Thrust against speed.** Thrust from the zero line, straight between the zeros either side of each dwell. The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Thrust against speed](charts/2026-12-21_1901_std3f100_44_thrust_against_speed.svg)

**Electrical power against speed.** The mean of V × I at the ESC, from the INA226's results in each window. The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Electrical power against speed](charts/2026-12-21_1901_std3f100_45_power_against_speed.svg)

**The top microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The room changed by -3.5 dB between the silences at this microphone: the floor held at neither end. The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The top microphone's A-weighted level against speed](charts/2026-12-21_1901_std3f100_46_sound_top_against_speed.svg)

**The plane microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The room changed by -3.3 dB between the silences at this microphone: the floor held at neither end. The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The plane microphone's A-weighted level against speed](charts/2026-12-21_1901_std3f100_47_sound_plane_against_speed.svg)

**The bottom microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The room changed by -3.1 dB between the silences at this microphone: the floor held at neither end. The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The bottom microphone's A-weighted level against speed](charts/2026-12-21_1901_std3f100_48_sound_bottom_against_speed.svg)

### Against the base

The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), at each settled point's mean speed, interpolated between its own two nearest settled points, or its end point's own where the point's speed lies within 1 % past it, the same target measured again; "no base" outside its range, as nothing is extrapolated. Each point is the mean of its legs and sweeps, its leg the one its dwells were on, "both" where they were on each; "less idle" is the electrical power less the ESC's idle draw, from the zero line. Against a baseline, the thrust in grams alone: a baseline makes no thrust, and a share of its thrust, the cell's noise, would say nothing. Against the motor alone, Δ power is the power the propeller adds to the unloaded motor's, and it also carries the load's own losses in the motor's windings and the ESC, which grow with the current: so the propeller's own thrust per watt, its thrust over Δ less idle, is the propeller's and the drive's together, not the propeller's at its shaft; the run's own g/W less idle, less the base's, would set its thrust against the cell's noise. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

| Target (RPM) | Speed (RPM) | Leg | Thrust (g) | Base (g) | Δ thrust (g) | Power (W) | Base (W) | Δ power (W) | Δ power (%) | Δ less idle (W) | Δ less idle (%) | Thrust ÷ Δ less idle (g/W) | Δ top (dB) | Δ plane (dB) | Δ bottom (dB) |
|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | up | 1.8 (1.2 to 1.9) | -0.1 (-0.2 to 0.5) | 1.9 (0.6 to 2.0) | 0.65 | 0.58 | 0.08 | 13.4 | 0.07 | 20.0 | 25 (16 to 25) | 0.73 | -4.74 | 1.64 |
| 2950 | 2951 | down | 4.3 (3.2 to 4.4) | 0.42 (0.41 to 0.55) | 3.8 (2.7 to 4.0) | 1.00 | 0.61 | 0.39 | 63.2 | 0.38 | 93.6 | 11 (9 to 12) | 4.69 | 4.32 | 5.84 |
| 3700 | 3700 | up | 4.0 (3.4 to 4.1) | -0.1 (-0.2 to 0.5) | 4.0 (2.9 to 4.3) | 1.41 | 0.82 | 0.58 | 71.1 | 0.58 | 94.7 | 6.9 (5.9 to 7.1) | -2.24 | -2.09 | 0.29 |
| 4450 | 4450 | down | 7.7 (6.8 to 8.0) | 0.44 (0.41 to 0.55) | 7.2 (6.2 to 7.6) | 2.09 | 0.82 | 1.26 | 153.0 | 1.25 | 203.2 | 6.1 (5.4 to 6.4) | 5.41 | 4.80 | 9.61 |
| 5200 | 5200 | up | 8.4 (7.9 to 8.6) | 0.0 (-0.1 to 0.5) | 8.4 (7.3 to 8.7) | 2.92 | 1.07 | 1.85 | 172.1 | 1.84 | 213.4 | 4.5 (4.3 to 4.7) | 5.06 | 2.72 | 7.53 |
| 5950 | 5950 | down | 11.8 (11.1 to 12.3) | 0.45 (0.41 to 0.55) | 11.4 (10.6 to 11.9) | 4.42 | 1.06 | 3.36 | 317.4 | 3.35 | 394.0 | 3.5 (3.3 to 3.7) | 8.80 | 7.43 | 10.67 |
| 6700 | 6696 | up | 14.6 (14.2 to 14.9) | 0.1 (-0.1 to 0.5) | 14.6 (13.7 to 15.0) | 5.82 | 1.35 | 4.47 | 332.4 | 4.46 | 393.5 | 3.28 (3.18 to 3.34) | 1.91 | 3.32 | 8.42 |
| 7450 | 7451 | down | 18.0 (17.4 to 18.6) | 0.46 (0.41 to 0.56) | 17.5 (16.9 to 18.2) | 7.48 | 1.29 | 6.18 | 478.6 | 6.17 | 569.8 | 2.9 (2.8 to 3.0) | 6.38 | 4.41 | 13.50 |
| 8200 | 8199 | up | 21.9 (21.5 to 22.2) | 0.1 (-0.1 to 0.6) | 21.8 (21.0 to 22.4) | 9.86 | 1.58 | 8.28 | 524.8 | 8.27 | 605.1 | 2.64 (2.60 to 2.69) | 10.66 | 6.92 | 17.59 |
| 8950 | 8950 | down | 26.5 (26.2 to 27.4) | 0.38 (0.32 to 0.47) | 26.2 (25.7 to 27.0) | 12.72 | 1.52 | 11.20 | 735.8 | 11.18 | 851.9 | 2.37 (2.34 to 2.45) | 14.44 | 7.19 | 21.74 |
| 9700 | 9700 | up | 30.7 (30.4 to 31.1) | 0.0 (-0.3 to 0.4) | 30.7 (30.0 to 31.4) | 16.12 | 1.82 | 14.30 | 783.8 | 14.29 | 885.5 | 2.15 (2.13 to 2.18) | 13.40 | 5.24 | 17.62 |
| 10450 | 10448 | down | 35.8 (35.6 to 36.8) | 0.40 (0.34 to 0.48) | 35.4 (35.1 to 36.4) | 20.33 | 1.76 | 18.57 | 1056.2 | 18.56 | 1197.7 | 1.93 (1.92 to 1.98) | 11.73 | 7.07 | 19.53 |

### Which is louder

Each settled point against the base, `2026-12-22_1432_base061`, at equal thrust, equal electrical power and equal speed: the base's value at the point's speed interpolated between its two settled points nearest in speed, and at its thrust or power between the two of its settled points, next to each other in the order of their speeds, that hold the point's thrust or power between them; none outside its range, as nothing is extrapolated, nor where the base's thrust or power turns back as its speed rises and two stretches of it hold the point's. A verdict is the same when every delta is exactly 0; no difference when every delta lies within the sweeps' scatter at its point, the larger of this experiment's there and the base's at its two neighbours; else louder or quieter when every delta has that sign, else mixed. Each level is the mean in dB of a point's dwells, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the microphones' mean is the energy mean of the levels at the top, plane and bottom microphones, which both have. As the base, `2026-12-22_1432_base061`, is a baseline, the two are compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background. A level within 3 dB of its room's floor, the energy mean of its two silences' levels, is mostly the room's and the microphones' own noise, and only a bound: a delta against a base there is at least what it reads, one of this experiment's there at most, and with both there says nothing; such points are left out of a verdict that has others.

- Over the range of speed the 2 runs against this base share, each end widened by 1 %, so that their headlines read alike. At equal speed (3,700 to 5,200 RPM, 3 points): mixed on the microphones' mean, from -1.36 to +6.76 dB(A), +3.3 on average, 6.5 g more thrust (from +4.0 to +8.4 g) and 1.2 W more electrical power (from +0.6 to +1.8 W). With one sweep, there is no scatter to judge by. Above 18 kHz: mixed, from -2.06 to +3.18 dB, +1.4 on average.

**Notes:**

* `the base 2026-12-22_1432_base061 is a baseline, compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background`

Every verdict: each level along each axis, at each microphone and at their mean, over the points the base covers, along this run's own range, not the range the runs against the base share, so a mean here may differ from its headline's.

| Axis | Level | Microphone | Points | Range | Mean Δ (dB) | Least Δ (dB) | Greatest Δ (dB) | Verdict |
|---|---|---|---:|---|---:|---:|---:|---|
| equal speed | A-weighted | top | 11 | 2,951 to 10,448 RPM | 7.30 | -2.24 | 14.44 | mixed, from -2.24 to +14.44 dB; one sweep, no scatter to judge by; 1 point within 3 dB of a room's floor left out |
| equal speed | A-weighted | plane | 12 | 2,200 to 10,448 RPM | 3.88 | -4.74 | 7.43 | mixed, from -4.74 to +7.43 dB; one sweep, no scatter to judge by |
| equal speed | A-weighted | bottom | 11 | 2,951 to 10,448 RPM | 12.03 | 0.29 | 21.74 | louder; one sweep, no scatter to judge by; 1 point within 3 dB of a room's floor left out |
| equal speed | A-weighted | mean | 12 | 2,200 to 10,448 RPM | 8.32 | -2.85 | 16.68 | mixed, from -2.85 to +16.68 dB; one sweep, no scatter to judge by |
| equal speed | unweighted | top | 6 | 2,951 to 10,448 RPM | 5.95 | 2.04 | 8.74 | louder; one sweep, no scatter to judge by; 6 points within 3 dB of a room's floor left out |
| equal speed | unweighted | plane | 12 | 2,200 to 10,448 RPM | 6.64 | 3.89 | 9.25 | louder; one sweep, no scatter to judge by |
| equal speed | unweighted | bottom | 8 | 2,951 to 10,448 RPM | 15.82 | 8.56 | 20.40 | louder; one sweep, no scatter to judge by; 4 points within 3 dB of a room's floor left out |
| equal speed | unweighted | mean | 11 | 2,951 to 10,448 RPM | 11.85 | 5.77 | 15.78 | louder; one sweep, no scatter to judge by; 1 point within 3 dB of a room's floor left out |
| equal speed | above 18 kHz | top | 12 | 2,200 to 10,448 RPM | 2.62 | -2.72 | 6.71 | mixed, from -2.72 to +6.71 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | plane | 12 | 2,200 to 10,448 RPM | 1.56 | -5.32 | 5.90 | mixed, from -5.32 to +5.90 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | bottom | 12 | 2,200 to 10,448 RPM | 3.99 | -1.41 | 8.74 | mixed, from -1.41 to +8.74 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | mean | 12 | 2,200 to 10,448 RPM | 2.88 | -4.14 | 6.31 | mixed, from -4.14 to +6.31 dB; one sweep, no scatter to judge by |

Every point's comparison: its speed, thrust and power, the microphones' mean dB(A), the base's at each axis and the delta, "no base" outside its range, and the loads' deltas, in their own units, as a share of a baseline's thrust, the cell's noise, would say nothing, and in place of a delta of g/W, which would set the thrust against that noise, the propeller's own thrust per watt, its thrust over its power less idle less the motor alone's, which also carries the drive's extra losses under its load. A thrust, and a value made from it, has in brackets the range its zeros allow where the cell's zero moved by more than 0.1 g, as "Against the base" says.

<details>
<summary>Each point against the base: 12 rows</summary>

| Target (RPM) | Speed (RPM) | Thrust (g) | Power (W) | dB(A), mean | Base at equal speed | Δ (dB) | Δ thrust at equal speed (g) | Δ electrical power at equal speed (W) | Thrust ÷ Δ less idle at equal speed, the propeller's own (g/W) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | 1.8 (1.2 to 1.9) | 0.65 | 73.31 | 76.16 | -2.85 | 1.9 (0.6 to 2.0) | 0.08 | 25 (16 to 25) |
| 2950 | 2951 | 4.3 (3.2 to 4.4) | 1.00 | 80.80 | 75.79 | 5.01 | 3.8 (2.7 to 4.0) | 0.39 | 11 (9 to 12) |
| 3700 | 3700 | 4.0 (3.4 to 4.1) | 1.41 | 81.37 | 82.73 | -1.36 | 4.0 (2.9 to 4.3) | 0.58 | 6.9 (5.9 to 7.1) |
| 4450 | 4450 | 7.7 (6.8 to 8.0) | 2.09 | 88.17 | 81.41 | 6.76 | 7.2 (6.2 to 7.6) | 1.26 | 6.1 (5.4 to 6.4) |
| 5200 | 5200 | 8.4 (7.9 to 8.6) | 2.92 | 89.42 | 84.89 | 4.53 | 8.4 (7.3 to 8.7) | 1.85 | 4.5 (4.3 to 4.7) |
| 5950 | 5950 | 11.8 (11.1 to 12.3) | 4.42 | 92.46 | 83.37 | 9.09 | 11.4 (10.6 to 11.9) | 3.36 | 3.5 (3.3 to 3.7) |
| 6700 | 6696 | 14.6 (14.2 to 14.9) | 5.82 | 94.74 | 89.16 | 5.57 | 14.6 (13.7 to 15.0) | 4.47 | 3.28 (3.18 to 3.34) |
| 7450 | 7451 | 18.0 (17.4 to 18.6) | 7.48 | 97.26 | 87.02 | 10.24 | 17.5 (16.9 to 18.2) | 6.18 | 2.9 (2.8 to 3.0) |
| 8200 | 8199 | 21.9 (21.5 to 22.2) | 9.86 | 99.50 | 85.17 | 14.33 | 21.8 (21.0 to 22.4) | 8.28 | 2.64 (2.60 to 2.69) |
| 8950 | 8950 | 26.5 (26.2 to 27.4) | 12.72 | 101.45 | 84.85 | 16.60 | 26.2 (25.7 to 27.0) | 11.20 | 2.37 (2.34 to 2.45) |
| 9700 | 9700 | 30.7 (30.4 to 31.1) | 16.12 | 103.56 | 88.30 | 15.26 | 30.7 (30.0 to 31.4) | 14.30 | 2.15 (2.13 to 2.18) |
| 10450 | 10448 | 35.8 (35.6 to 36.8) | 20.33 | 106.05 | 89.37 | 16.68 | 35.4 (35.1 to 36.4) | 18.57 | 1.93 (1.92 to 1.98) |

</details>

### Loudness against thrust and power

**The A-weighted level against thrust.** Each settled point's A-weighted level, from its WAV files through the board's A-weighting, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its thrust from the zero line, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against thrust](charts/2026-12-21_1901_std3f100_49_level_against_thrust.svg)

**The A-weighted level against electrical power.** Each settled point's A-weighted level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its electrical power, the mean of V × I at the ESC, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against electrical power](charts/2026-12-21_1901_std3f100_50_level_against_power.svg)

**Thrust per watt against thrust.** Each settled point's thrust per watt, the zero line's thrust over its electrical power less the ESC's idle draw, against its thrust, the fair way to read it, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![Thrust per watt against thrust](charts/2026-12-21_1901_std3f100_51_grams_per_watt_against_thrust.svg)

**The level above 18 kHz against speed.** Each settled point's level above 18 kHz, above most adults' hearing: unweighted, from 18 kHz to the file's Nyquist frequency, 24 kHz at 48,000 a second, from its Welch power, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response. Nothing above the Nyquist frequency is recorded. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), as a thin grey line without markers.

![The level above 18 kHz against speed](charts/2026-12-21_1901_std3f100_52_above_18khz_against_speed.svg)

**The blade-passing tone against speed.** Each settled point's blade-passing tone, 3 × its dwells' measured speed ÷ 60, its level the greatest band within 2 % of it, and at least a band either side, per band of 2.93 Hz, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), as a thin grey line without markers, its tone at the same order of its own speed.

![The blade-passing tone against speed](charts/2026-12-21_1901_std3f100_53_bpf_against_speed.svg)

### Sound per frequency

Each settled point's one-third-octave bands (IEC 61260-1, base ten), A-weighted, the mean in dB of its dwells: each band's power its bins' density × the bin width, from the same Welch power as the spectra, a bin straddling a band's edge shared in proportion, each bin weighted by the A-weighting its window's dB(A) comes from, so that each window's bands add up, by energy, to its A-weighted level. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The levels are in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. A band with no power is drawn at the scale's floor, one without a value left blank. The unweighted bands are in point_bands.csv.

**The A-weighted one-third-octave bands.** 12 settled points, in speed order; a colour every 5 dB from 10 to 105 dB(A).

![The A-weighted one-third-octave bands](charts/2026-12-21_1901_std3f100_54_third_octave_map.svg)

**Each band against the base at equal speed.** Each band's delta, its A-weighted level less the base's, `2026-12-22_1432_base061`'s, at the point's speed, interpolated between the base's two settled points nearest in speed: red where this experiment is louder, blue where it is quieter, on a scale symmetric about 0 in steps of 5 dB, each centred on a multiple of it, to ±37.5 dB, which 90 % of the deltas lie within; a delta beyond it takes the end's colour; a cell with no base value, outside its range, hatched. An A-weighted delta equals the unweighted one only where the sound sits at the same frequencies on both sides: where a tone moves within its band, as tones do at equal thrust, the weighting's slope across the band moves the delta too, by up to the 3 to 6 dB it climbs across a band below 100 Hz. comparisons.csv holds both.

![Each band against the base at equal speed](charts/2026-12-21_1901_std3f100_55_band_deltas_at_equal_speed.svg)

### Spectra per point

Each settled point's spectra, a chart each in speed order: above, each microphone's spectrum, the mean in dB of its dwells', each 1/24-octave band the loudest of its 2.93 Hz bands (Welch's method, Hann windows of 16,384 samples at 48 kHz overlapping by half), as the noise across the run is, from 20 Hz to the Nyquist frequency, 24 kHz at 48,000 a second, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the region above 18 kHz, above most adults' hearing, shaded: the microphones are specified to 15 kHz, so a level there reads low, by an amount the part does not specify. The tones at the point's mean speed as dashed rules. Below, its one-third-octave bands, A-weighted, as steps, each microphone's dB(A), its dwells' mean, in the legend. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. Dotted, in each microphone's colour, the base's, `2026-12-22_1432_base061`'s, settled point nearest in speed within 5 %: a measured spectrum, not a blend of two, as the tones move with the speed.

<details>
<summary>Spectra per point: 12 charts</summary>

**The point of 2200 RPM.** 2,200 RPM measured, 1 dwell; dotted, the base's point of 2200 RPM, 2,201 RPM measured, +0.0 %.

![The point of 2200 RPM](charts/2026-12-21_1901_std3f100_56_point_spectrum.svg)

**The point of 2950 RPM.** 2,951 RPM measured, 1 dwell; the base has no settled point within 5 % of its speed, so it is not drawn.

![The point of 2950 RPM](charts/2026-12-21_1901_std3f100_57_point_spectrum.svg)

**The point of 3700 RPM.** 3,700 RPM measured, 1 dwell; dotted, the base's point of 3700 RPM, 3,700 RPM measured, -0.0 %.

![The point of 3700 RPM](charts/2026-12-21_1901_std3f100_58_point_spectrum.svg)

**The point of 4450 RPM.** 4,450 RPM measured, 1 dwell; dotted, the base's point of 4250 RPM, 4,250 RPM measured, -4.5 %.

![The point of 4450 RPM](charts/2026-12-21_1901_std3f100_59_point_spectrum.svg)

**The point of 5200 RPM.** 5,200 RPM measured, 1 dwell; dotted, the base's point of 5200 RPM, 5,200 RPM measured, +0.0 %.

![The point of 5200 RPM](charts/2026-12-21_1901_std3f100_60_point_spectrum.svg)

**The point of 5950 RPM.** 5,950 RPM measured, 1 dwell; dotted, the base's point of 5750 RPM, 5,750 RPM measured, -3.4 %.

![The point of 5950 RPM](charts/2026-12-21_1901_std3f100_61_point_spectrum.svg)

**The point of 6700 RPM.** 6,696 RPM measured, 1 dwell; dotted, the base's point of 6700 RPM, 6,700 RPM measured, +0.1 %.

![The point of 6700 RPM](charts/2026-12-21_1901_std3f100_62_point_spectrum.svg)

**The point of 7450 RPM.** 7,451 RPM measured, 1 dwell; dotted, the base's point of 7250 RPM, 7,250 RPM measured, -2.7 %.

![The point of 7450 RPM](charts/2026-12-21_1901_std3f100_63_point_spectrum.svg)

**The point of 8200 RPM.** 8,199 RPM measured, 1 dwell; dotted, the base's point of 8200 RPM, 8,200 RPM measured, +0.0 %.

![The point of 8200 RPM](charts/2026-12-21_1901_std3f100_64_point_spectrum.svg)

**The point of 8950 RPM.** 8,950 RPM measured, 1 dwell; dotted, the base's point of 8750 RPM, 8,750 RPM measured, -2.2 %.

![The point of 8950 RPM](charts/2026-12-21_1901_std3f100_65_point_spectrum.svg)

**The point of 9700 RPM.** 9,700 RPM measured, 1 dwell; dotted, the base's point of 9700 RPM, 9,700 RPM measured, +0.0 %.

![The point of 9700 RPM](charts/2026-12-21_1901_std3f100_66_point_spectrum.svg)

**The point of 10450 RPM.** 10,448 RPM measured, 1 dwell; dotted, the base's point of 10250 RPM, 10,250 RPM measured, -1.9 %.

![The point of 10450 RPM](charts/2026-12-21_1901_std3f100_67_point_spectrum.svg)

</details>

### The loudest point

The settled dwell with the greatest A-weighted level at any microphone, each level as the charts take it: its loads, its levels, its spectra and its tones, set against the base at equal speed.

- **Dwell:** `sweep 1, down leg, point 1 (10450 RPM)`, 10,448 RPM measured
- **Loads:** thrust 35.8 (35.6 to 36.8) g by the zeros either side; electrical power 20.3 W; 20.1 W less the ESC's idle draw; 1.78 (1.77 to 1.83) g/W less idle
- **Levels:** top 98.1 dB(A), 104.1 dB unweighted; plane 96.7 dB(A), 106.7 dB unweighted; bottom 110.4 dB(A), 116.8 dB unweighted; the loudest at the bottom microphone
- **Base:** `2026-12-22_1432_base061`'s `sweep 1, down leg, point 7 (10250 RPM)`, 10,250 RPM measured, -1.9 %

**The loudest point's spectrum.** Welch's method over the whole recording, Hann windows of 16,384 samples at 48 kHz, as long at another rate, overlapping by half: the level in each band of 2.93 Hz, a tone at its own level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The base, `2026-12-22_1432_base061`, at its `sweep 1, down leg, point 7 (10250 RPM)`, as thinner grey lines beneath, each microphone's. The tones from the measured speed, 10,448 RPM, as dashed rules.

![The loudest point's spectrum](charts/2026-12-21_1901_std3f100_68_loudest_spectrum.svg)

Each tone's level, the greatest band within 2 % of its frequency, and at least a band either side, at each microphone: the base's at the same order of its own measured speed, and the difference, the experiment less the base.

| Tone | Frequency (Hz) | Base frequency (Hz) | top (dB) | top, base (dB) | top, Δ (dB) | plane (dB) | plane, base (dB) | plane, Δ (dB) | bottom (dB) | bottom, base (dB) | bottom, Δ (dB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| shaft | 174.1 | 170.8 | 73.4 | 56.0 | 17.5 | 81.6 | 63.2 | 18.4 | 92.5 | 71.8 | 20.7 |
| BPF | 522.4 | 512.5 | 71.3 | 48.9 | 22.3 | 87.3 | 54.5 | 32.8 | 86.3 | 56.5 | 29.9 |
| 2×BPF | 1044.8 | 1025.0 | 69.1 | 44.2 | 25.0 | 71.3 | 42.0 | 29.3 | 80.9 | 47.3 | 33.6 |
| 3×BPF | 1567.2 | 1537.4 | 59.9 | 39.6 | 20.3 | 62.6 | 42.4 | 20.2 | 77.8 | 49.0 | 28.8 |
| 4×BPF | 2089.5 | 2049.9 | 67.2 | 47.1 | 20.0 | 63.5 | 44.7 | 18.8 | 77.2 | 52.8 | 24.3 |
| 5×BPF | 2611.9 | 2562.4 | 67.2 | 39.1 | 28.1 | 64.4 | 41.3 | 23.1 | 76.1 | 41.7 | 34.4 |
| electrical | 1044.8 | 1025.0 | 69.1 | 44.2 | 25.0 | 71.3 | 42.0 | 29.3 | 80.9 | 47.3 | 33.6 |

The strongest other peaks of the bottom microphone's spectrum, loudest first: each a band standing 6 dB or more above the floor around it, the median of the bands within a sixth of an octave either side, none within a listed tone's reach, and none within a louder peak's, as a tone spread by a wandering speed is one peak.

| Frequency (Hz) | Level (dB) | Against the shaft |
|---:|---:|---:|
| 6246.1 | 86.0 | 35.87 × shaft |

### The noise across the run

Every recorded window in the order measured, 15 in all, one column each: the silence, each dwell, an unsettled or aborted one too, marked ×, and the silence after; a zero records nothing. The colour of each 1/24-octave band is the greatest of the bands of the window's spectrum that fall in it, from the same Hann windows as at the loudest point, 2.93 Hz each, so that the colours read on its spectrum's scale and a tone keeps its level at every frequency; broadband noise reads a dB or two above its level per band. One scale serves all the run's microphones, a colour every 5 dB from 10 dB, at or below its quietest band, to 105 dB, above its loudest, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); a band of zeros is drawn at the floor. Rules part the sweeps and, finer, the legs. On each dwell's column, short white marks at its shaft, BPF and 2×BPF from its measured speed, from the bottom up; the shaft's alone without blades.

**The top microphone's noise across the run.** 15 windows.

![The top microphone's noise across the run](charts/2026-12-21_1901_std3f100_69_noise_map_top.svg)

**The plane microphone's noise across the run.** 15 windows.

![The plane microphone's noise across the run](charts/2026-12-21_1901_std3f100_70_noise_map_plane.svg)

**The bottom microphone's noise across the run.** 15 windows.

![The bottom microphone's noise across the run](charts/2026-12-21_1901_std3f100_71_noise_map_bottom.svg)

### The wake's loading

The wake is the SDP810's mean at the mouth -- the P+ barb's open end, facing up into the wake -- less its zero line, straight between the zeros either side of each dwell, × 966 ÷ p for the window's pressure p in hPa: Sensirion calibrates the part at 966 hPa, so in a room at p hPa it reads p ÷ 966 of the true pressure (protocol.md, "Analysis"), here × 0.9484 to 0.9485.

By momentum theory the total-pressure rise at the mouth is the **local loading** of the ring of the disc its air came through.

The mouth, 15 mm from the motor's axis and 102 mm above the base (config.json's `stand.wake_radius_mm` and `stand.wake_height_mm`), lies 48 mm below the propeller's plane, 0.96 R for the 100 mm of config.json's `propeller.diameter_mm`; there the slipstream has narrowed to 0.769 of its radius at the disc (actuator-disc theory, tools/stand.py's contraction), so the air at the mouth came through the disc at r = 19.5 mm, **r/R = 0.39**.

The **average loading** is the thrust from the zero line over the disc's area, T ÷ (π D² ÷ 4); the **ratio**, the wake over it, is that ring's share of the load: above 1 the ring carries more than the average, below 1 less. Both rest on config.json's diameter, 100 mm: the average loading goes as 1 ÷ D², so a diameter 1 % off moves every ratio 2 %, and r/R about 1 %; the print's own diameter is worth measuring. A dwell is given a ratio only where its average loading is at least 4 times each zero's uncertainty under it, so that neither zero alone moves the ratio by more than a quarter: the wake's, ±0.5 Pa, so 2 Pa at least; and the cell's, the largest step from one zero to the next in the dwell's sweep, which the zero line, straight between them, may have put anywhere: sweep 1's 1.190 g, its zero after flagged `zero_drift`, 1.49 Pa at this diameter, so 5.95 Pa (*The zeros*). 3 dwell(s) lie under it and have no ratio. Across the settled points the ratio runs 0.88 to 1.22; the run's, the wakes summed over the average loadings summed, so that each point counts by its load, is **1.157**; one sweep, so no spread to check: bring-up expects the sweeps to agree within a few percent.

**The wake against speed.** Each dwell's wake, its legs and sweeps as the speed charts draw them, an unsettled dwell too. The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), as a thin grey line without markers, its wake the motor's own. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against speed](charts/2026-12-21_1901_std3f100_72_wake_against_speed.svg)

**The wake against thrust.** Each dwell's wake against its thrust from the zero line. The base, a baseline, makes no thrust, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against thrust](charts/2026-12-21_1901_std3f100_73_wake_against_thrust.svg)

**The local loading against thrust.** Each dwell's ratio, its wake over its average loading, T ÷ (π D² ÷ 4), against its thrust; the dotted line is the average, 1. The base, a baseline, makes no thrust and has no ratio, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The local loading against thrust](charts/2026-12-21_1901_std3f100_74_local_loading_against_thrust.svg)

**Each settled point**, the mean of its settled dwells over its legs and sweeps: the wake less its zero line, the correction at the point's pressure, the wake corrected, and the standard deviation of telemetry's 50 ms lines in each dwell, as read -- the wake's unsteadiness slower than about 10 Hz, the blades' passing averaged out by the lines; the room's pressure and the air's density. Then the average loading and the ratio, the point's wakes summed over its average loadings summed.

| Target (RPM) | Speed (RPM) | Thrust (g) | Less zero (Pa) | × 966 ÷ p | Wake (Pa) | Deviation as read (Pa) | Pressure (hPa) | Density (kg/m³) | Average loading (Pa) | Ratio |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | 1.79 | 1.776 | 0.9485 | 1.685 | 0.469 | 1018.45 | 1.1721 | 2.236 | – |
| 2950 | 2951 | 4.26 | 3.799 | 0.9484 | 3.603 | 0.903 | 1018.58 | 1.1821 | 5.316 | – |
| 3700 | 3700 | 3.98 | 5.412 | 0.9485 | 5.134 | 1.188 | 1018.45 | 1.1722 | 4.964 | – |
| 4450 | 4450 | 7.67 | 8.871 | 0.9484 | 8.413 | 1.913 | 1018.57 | 1.1821 | 9.574 | 0.879 |
| 5200 | 5200 | 8.36 | 11.509 | 0.9485 | 10.916 | 2.579 | 1018.47 | 1.1729 | 10.435 | 1.046 |
| 5950 | 5950 | 11.83 | 17.252 | 0.9484 | 16.361 | 3.497 | 1018.57 | 1.1821 | 14.767 | 1.108 |
| 6700 | 6696 | 14.62 | 19.525 | 0.9485 | 18.519 | 4.110 | 1018.50 | 1.1740 | 18.250 | 1.015 |
| 7450 | 7451 | 17.95 | 28.182 | 0.9484 | 26.727 | 5.509 | 1018.58 | 1.1819 | 22.413 | 1.192 |
| 8200 | 8199 | 21.87 | 34.806 | 0.9484 | 33.011 | 6.495 | 1018.52 | 1.1753 | 27.309 | 1.209 |
| 8950 | 8950 | 26.54 | 41.499 | 0.9484 | 39.358 | 6.468 | 1018.56 | 1.1815 | 33.135 | 1.188 |
| 9700 | 9700 | 30.69 | 49.493 | 0.9484 | 46.940 | 8.585 | 1018.54 | 1.1769 | 38.320 | 1.225 |
| 10450 | 10448 | 35.77 | 55.750 | 0.9484 | 52.874 | 8.399 | 1018.54 | 1.1808 | 44.663 | 1.184 |

**Against the base at equal speed.** `2026-12-22_1432_base061`'s wake at each settled point's measured speed, interpolated; "no base" outside its range. A baseline is set against the speed alone: it makes no thrust, and its wake, the motor's own, is the background the propeller's stands on.

<details>
<summary>The wake against the base: 12 rows</summary>

| Target (RPM) | Speed (RPM) | Wake (Pa) | Base (Pa) | Δ wake (Pa) |
|---:|---:|---:|---:|---:|
| 2200 | 2200 | 1.68 | 0.00 | 1.69 |
| 2950 | 2951 | 3.60 | 0.00 | 3.60 |
| 3700 | 3700 | 5.13 | -0.01 | 5.14 |
| 4450 | 4450 | 8.41 | 0.00 | 8.41 |
| 5200 | 5200 | 10.92 | 0.01 | 10.91 |
| 5950 | 5950 | 16.36 | 0.02 | 16.35 |
| 6700 | 6696 | 18.52 | 0.02 | 18.50 |
| 7450 | 7451 | 26.73 | 0.02 | 26.70 |
| 8200 | 8199 | 33.01 | 0.03 | 32.98 |
| 8950 | 8950 | 39.36 | 0.03 | 39.33 |
| 9700 | 9700 | 46.94 | 0.02 | 46.92 |
| 10450 | 10448 | 52.87 | 0.02 | 52.86 |

</details>

**What the wake cannot tell:** as under [`2026-12-22_0948_tor3f110`](#2026-12-22_0948_tor3f110)'s wake.

### Vibration

Each dwell's vibration, each axis's RMS less its mean in mg, in the stand's axes as the board wrote them: points.csv's, the analyzer's own from the dwell's file under vibration/ where it read one. It is the stand's safety view: a print that cracks or a seat that loosens shakes here first. A dwell some of whose samples sit at the sensor's rail, ±16 g, its full scale, was clipped there, so its RMS reads low: a lower bound, marked with an open triangle in the charts and ≥ in the table, with the share of its samples at the rail, counted on each axis in its file; where the analyzer read no file for it, the board's `vibration_full_scale` warning inside its window marks all three of its axes so, as the warning names no axis and counts no sample, its share then "warned". The largest: y 11,026 mg at 5,950 RPM, `sweep 1, down leg, point 4 (5950 RPM)`, 13.8 % of its samples at the rail, so at least that; the base's largest at that speed 200 mg. 6 dwells of 13 reached the rail: `sweep 1, up leg, point 4 (6700 RPM)`, `sweep 1, up leg, point 6 (9700 RPM)`, `sweep 1, up leg, point 7 (11200 RPM)`, `sweep 1, down leg, point 1 (10450 RPM)`, `sweep 1, down leg, point 2 (8950 RPM)`, `sweep 1, down leg, point 4 (5950 RPM)`.

The run's watch and ceiling: neither: config.json has no `vibration` member, as an experiment begun on a firmware before the vibration's watch and ceiling. With no ceiling, the table's column of it is a dash. The watch's column is its largest excursion in the dwell as a share of its band, points.csv's, 1 at the band's edge, where the rule fires once held.

> **The down leg shakes harder:** at 2,951 and 4,450 RPM its largest RMS, 3,080 and 4,626 mg, is 7.0 and 5.8 times the up leg's interpolated at that speed, 438 and 803 mg, past 2 times: the print or its seat may have changed at the top. Inspect it before it runs again. At 5,950 RPM the down leg reads past twice the up leg's too, but a dwell there or beside it reached the rail, so the ratio of two lower bounds is not decided.

**The vibration against speed.** Each axis's RMS in mg against the speed, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound. The base, `the motor alone, 9.0 V (base061)` (`2026-12-22_1432_base061`), as a thin grey line, over the run's speeds alone.

![The vibration against speed](charts/2026-12-21_1901_std3f100_75_vibration_against_speed.svg)

**The vibration against thrust.** Each axis's RMS in mg against the thrust from the zero line, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound.

![The vibration against thrust](charts/2026-12-21_1901_std3f100_76_vibration_against_thrust.svg)

Each dwell's vibration, the ones that did not settle too: each axis's RMS in mg, ≥ where it is a lower bound, and each such axis's share of its samples at the rail, in %; the highest axis against the ceiling, and the watch's largest excursion as a share of its band.

<details>
<summary>The vibration of each dwell: 13 rows</summary>

| Point | Speed (RPM) | Thrust (g) | x (mg) | y (mg) | z (mg) | At the rail (%) | Highest, % of the ceiling | Watch (share) | Flags |
|---|---:|---:|---:|---:|---:|---|---|---:|---|
| `sweep 1, up leg, point 1 (2200 RPM)` | 2200 | 1.8 (1.2 to 1.9) | 112 | 155 | 87 | – | – | – |  |
| `sweep 1, up leg, point 2 (3700 RPM)` | 3700 | 4.0 (3.4 to 4.1) | 501 | 720 | 358 | – | – | – |  |
| `sweep 1, up leg, point 3 (5200 RPM)` | 5200 | 8.4 (7.9 to 8.6) | 243 | 886 | 825 | – | – | – |  |
| `sweep 1, up leg, point 4 (6700 RPM)` | 6696 | 14.6 (14.2 to 14.9) | ≥ 4,120 | ≥ 9,868 | 6,641 | x 0.3, y 18.7 | – | – |  |
| `sweep 1, up leg, point 5 (8200 RPM)` | 8199 | 21.9 (21.5 to 22.2) | 2,115 | 5,954 | 2,339 | – | – | – |  |
| `sweep 1, up leg, point 6 (9700 RPM)` | 9700 | 30.7 (30.4 to 31.1) | 1,619 | ≥ 7,997 | 1,829 | y 1.2 | – | – |  |
| `sweep 1, up leg, point 7 (11200 RPM)` | 10787 | 38.4 (38.3 to 39.0) | 1,398 | ≥ 9,762 | 2,074 | y 0.02 | – | – | `unsettled, throttle_limited, near_power` |
| `sweep 1, down leg, point 1 (10450 RPM)` | 10448 | 35.8 (35.6 to 36.8) | 1,450 | ≥ 9,962 | 2,056 | y 0.6 | – | – |  |
| `sweep 1, down leg, point 2 (8950 RPM)` | 8950 | 26.5 (26.2 to 27.4) | 1,499 | ≥ 7,651 | 2,237 | y 0.7 | – | – |  |
| `sweep 1, down leg, point 3 (7450 RPM)` | 7451 | 18.0 (17.4 to 18.6) | 1,054 | 3,196 | 1,879 | – | – | – |  |
| `sweep 1, down leg, point 4 (5950 RPM)` | 5950 | 11.8 (11.1 to 12.3) | 3,105 | ≥ 11,026 | 7,852 | y 13.8 | – | – |  |
| `sweep 1, down leg, point 5 (4450 RPM)` | 4450 | 7.7 (6.8 to 8.0) | 1,949 | 4,626 | 3,409 | – | – | – |  |
| `sweep 1, down leg, point 6 (2950 RPM)` | 2951 | 4.3 (3.2 to 4.4) | 1,530 | 3,080 | 1,770 | – | – | – |  |

</details>

### The dwells and the silences

The analyzer's values, from telemetry.csv and the WAV files; a dry run's speed is points.csv's, simulated. Thrust and the power less the ESC's idle draw from the zero line, and g/W the one over the other, where that power is above zero; the wake from the zero line × 966 ÷ p, a dwell's alone. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

| Point | Speed (RPM) | Thrust (g) | Power (W) | Less idle (W) | Current (A) | Supply (V) | g/W less idle | top dB(A) | plane dB(A) | bottom dB(A) | Wake (Pa) | ESC (°C) | Flags | Check |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `the silence` | – | – | 0.214 | – | 0.0234 | 9.1314 | – | 64.27 | 64.55 | 66.82 | – | – |  | ✓ |
| `sweep 1, up leg, point 1 (2200 RPM)` | 2199.9 | 1.8 (1.2 to 1.9) | 0.655 | 0.438 | 0.0718 | 9.1259 | 4.1 (2.6 to 4.2) | 71.16 | 75.30 | 72.40 | 1.685 | 33.7 |  | ✓ |
| `sweep 1, up leg, point 2 (3700 RPM)` | 3700.2 | 4.0 (3.4 to 4.1) | 1.408 | 1.189 | 0.1544 | 9.1164 | 3.3 (2.9 to 3.5) | 78.90 | 82.47 | 81.95 | 5.134 | 33.7 |  | ✓ |
| `sweep 1, up leg, point 3 (5200 RPM)` | 5199.6 | 8.4 (7.9 to 8.6) | 2.920 | 2.701 | 0.3210 | 9.0970 | 3.1 (2.9 to 3.2) | 88.50 | 90.09 | 89.52 | 10.916 | 33.9 |  | ✓ |
| `sweep 1, up leg, point 4 (6700 RPM)` | 6695.7 | 14.6 (14.2 to 14.9) | 5.818 | 5.597 | 0.6423 | 9.0576 | 2.61 (2.54 to 2.66) | 90.01 | 93.32 | 97.62 | 18.519 | 33.9 |  | ✓ |
| `sweep 1, up leg, point 5 (8200 RPM)` | 8198.9 | 21.9 (21.5 to 22.2) | 9.858 | 9.636 | 1.0953 | 9.0004 | 2.27 (2.24 to 2.31) | 92.14 | 93.43 | 103.60 | 33.011 | 34.0 |  | ✓ |
| `sweep 1, up leg, point 6 (9700 RPM)` | 9699.7 | 30.7 (30.4 to 31.1) | 16.121 | 15.900 | 1.8088 | 8.9123 | 1.93 (1.91 to 1.96) | 95.70 | 94.21 | 107.91 | 46.940 | 34.2 |  | ✓ |
| `sweep 1, up leg, point 7 (11200 RPM)` | 10787.4 | 38.4 (38.3 to 39.0) | 22.580 | 22.358 | 2.5596 | 8.8219 | 1.72 (1.71 to 1.74) | 99.03 | 97.51 | 110.19 | 56.602 | 35.4 | `unsettled, throttle_limited, near_power` | ✓ |
| `sweep 1, down leg, point 1 (10450 RPM)` | 10447.7 | 35.8 (35.6 to 36.8) | 20.333 | 20.109 | 2.2968 | 8.8526 | 1.78 (1.77 to 1.83) | 98.13 | 96.70 | 110.40 | 52.874 | 35.0 |  | ✓ |
| `sweep 1, down leg, point 2 (8950 RPM)` | 8950.4 | 26.5 (26.2 to 27.4) | 12.721 | 12.496 | 1.4200 | 8.9583 | 2.12 (2.09 to 2.19) | 93.75 | 94.64 | 105.64 | 39.358 | 35.1 |  | ✓ |
| `sweep 1, down leg, point 3 (7450 RPM)` | 7451.0 | 18.0 (17.4 to 18.6) | 7.477 | 7.253 | 0.8281 | 9.0292 | 2.48 (2.40 to 2.56) | 90.09 | 92.81 | 101.15 | 26.727 | 34.4 |  | ✓ |
| `sweep 1, down leg, point 4 (5950 RPM)` | 5950.3 | 11.8 (11.1 to 12.3) | 4.424 | 4.201 | 0.4877 | 9.0724 | 2.8 (2.6 to 2.9) | 90.11 | 91.98 | 94.28 | 16.361 | 34.1 |  | ✓ |
| `sweep 1, down leg, point 5 (4450 RPM)` | 4449.9 | 7.7 (6.8 to 8.0) | 2.086 | 1.864 | 0.2291 | 9.1063 | 4.1 (3.6 to 4.3) | 85.63 | 87.71 | 90.05 | 8.413 | 33.3 |  | ✓ |
| `sweep 1, down leg, point 6 (2950 RPM)` | 2950.6 | 4.3 (3.2 to 4.4) | 0.998 | 0.777 | 0.1094 | 9.1205 | 5.5 (4.1 to 5.7) | 78.53 | 80.58 | 82.44 | 3.603 | 33.1 |  | ✓ |
| `the silence after` | – | 0.089 | 0.213 | – | 0.0233 | 9.1308 | – | 60.76 | 61.29 | 63.71 | – | – | `room_changed` | ✓ |

### The room

Each microphone's A-weighted level in the silence before the sweeps and in the silence after them, from the WAV files, less the position's offset; the floor is their energy mean, or one silence's level alone, and more than 3 dB between them is a change.

| Microphone | The silence dB(A) | The silence after dB(A) | Change (dB) | Floor dB(A) | Changed |
|---|---:|---:|---:|---:|---|
| top | 64.27 | 60.76 | -3.51 | 62.86 | **yes** |
| plane | 64.55 | 61.29 | -3.25 | 63.22 | **yes** |
| bottom | 66.82 | 63.71 | -3.11 | 65.53 | **yes** |

### The room's air

Each window's air, the means of the BMP280's and the SHT45's reads inside it, the pressure with the BMP280's offset from a weather station (`calibration.room_pressure_offset_pa`), and the air's density from them by CIPM-2007 (Picard and others); an input that is missing is replaced alone, standard pressure for the BMP280's, config.json's temperature for the SHT45's, and 50 % humidity, as the last column says.

| Window | Pressure (hPa) | Temperature (°C) | Humidity (%) | Density (kg/m³) | From |
|---|---:|---:|---:|---:|---|
| `the silence` | 1018.49 | 27.39 | 54.68 | 1.1722 | measured |
| `sweep 1, the zero before` | 1018.48 | 27.43 | 54.27 | 1.1721 | measured |
| `sweep 1, up leg, point 1 (2200 RPM)` | 1018.45 | 27.44 | 53.92 | 1.1721 | measured |
| `sweep 1, up leg, point 2 (3700 RPM)` | 1018.45 | 27.41 | 53.71 | 1.1722 | measured |
| `sweep 1, up leg, point 3 (5200 RPM)` | 1018.47 | 27.26 | 54.04 | 1.1729 | measured |
| `sweep 1, up leg, point 4 (6700 RPM)` | 1018.50 | 27.01 | 54.34 | 1.1740 | measured |
| `sweep 1, up leg, point 5 (8200 RPM)` | 1018.52 | 26.68 | 54.95 | 1.1753 | measured |
| `sweep 1, up leg, point 6 (9700 RPM)` | 1018.54 | 26.30 | 55.75 | 1.1769 | measured |
| `sweep 1, up leg, point 7 (11200 RPM)` | 1018.55 | 25.62 | 57.04 | 1.1798 | measured |
| `sweep 1, the zero at the turn` | 1018.55 | 25.45 | 57.31 | 1.1805 | measured |
| `sweep 1, down leg, point 1 (10450 RPM)` | 1018.54 | 25.37 | 57.30 | 1.1808 | measured |
| `sweep 1, down leg, point 2 (8950 RPM)` | 1018.56 | 25.21 | 57.45 | 1.1815 | measured |
| `sweep 1, down leg, point 3 (7450 RPM)` | 1018.58 | 25.12 | 57.99 | 1.1819 | measured |
| `sweep 1, down leg, point 4 (5950 RPM)` | 1018.57 | 25.08 | 57.94 | 1.1821 | measured |
| `sweep 1, down leg, point 5 (4450 RPM)` | 1018.57 | 25.07 | 57.83 | 1.1821 | measured |
| `sweep 1, down leg, point 6 (2950 RPM)` | 1018.58 | 25.08 | 57.76 | 1.1821 | measured |
| `sweep 1, the zero after` | 1018.58 | 25.13 | 57.57 | 1.1819 | measured |
| `the silence after` | 1018.58 | 25.20 | 57.45 | 1.1816 | measured |

### The zeros

Each zero's cell mean, its drift since the zero before, the armed ESC's idle current and the wake's pressure at rest.

| Zero | Cell mean (counts) | Drift (g) | Idle current (A) | Wake (Pa) | Flags | Check |
|---|---:|---:|---:|---:|---|---|
| `sweep 1, the zero before` | -279506.1 | – | 0.0236 | -0.046 |  | ✓ |
| `sweep 1, the zero at the turn` | -266314.4 | 0.7010 | 0.0255 | -0.044 |  | ✓ |
| `sweep 1, the zero after` | -288715.6 | -1.1905 | 0.0240 | -0.037 | `zero_drift` | ✓ |

### Events

<details>
<summary>Events: 79 rows</summary>

| Time | Kind | Client | Text |
|---|---|---|---|
| 19:01:55 | `event` |  | `event time_us=16141266 kind=start text=propeller std3f100: 1 sweep of 9 points up and 8 down, dwell 10 s` |
| 19:01:55 | `event` |  | `event time_us=16395333 kind=silence text=the silence, 10 s` |
| 19:02:06 | `event` |  | `event time_us=26842301 kind=sweep text=sweep 1 of 1` |
| 19:02:06 | `warning` |  | `warning time_us=27342360 code=esc_silent text=no reply half a second into arming: the line held low 0.1 s, then try 2 of 3` |
| 19:03:06 | `warning` |  | `warning time_us=86918819 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:07 | `warning` |  | `warning time_us=87921970 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:08 | `warning` |  | `warning time_us=88922730 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:09 | `warning` |  | `warning time_us=89926436 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:10 | `warning` |  | `warning time_us=90928392 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:11 | `warning` |  | `warning time_us=91931199 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:12 | `warning` |  | `warning time_us=92934489 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:13 | `warning` |  | `warning time_us=93936448 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:14 | `warning` |  | `warning time_us=94940803 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:27 | `warning` |  | `warning time_us=108312603 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:29 | `warning` |  | `warning time_us=109874454 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:30 | `warning` |  | `warning time_us=110961937 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:31 | `warning` |  | `warning time_us=111988427 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:32 | `warning` |  | `warning time_us=112990833 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:33 | `warning` |  | `warning time_us=114482492 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:35 | `warning` |  | `warning time_us=116410939 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:36 | `warning` |  | `warning time_us=117528498 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:37 | `warning` |  | `warning time_us=118582708 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:39 | `warning` |  | `warning time_us=120272176 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:42 | `warning` |  | `warning time_us=123008096 code=card_slow text=experiments/2026-12-21_1901_std3f100/audio/sweep1_up_06_plane.wav took 565 ms to write` |
| 19:03:42 | `warning` |  | `warning time_us=123388626 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:43 | `warning` |  | `warning time_us=123650919 code=card_slow text=experiments/2026-12-21_1901_std3f100/audio/sweep1_up_06_top.wav took 636 ms to write` |
| 19:03:43 | `warning` |  | `warning time_us=124203096 code=card_slow text=experiments/2026-12-21_1901_std3f100/audio/sweep1_up_06_bottom.wav took 546 ms to write` |
| 19:03:43 | `warning` |  | `warning time_us=124401827 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:44 | `warning` |  | `warning time_us=125438446 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:45 | `warning` |  | `warning time_us=126500632 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:03:56 | `warning` |  | `warning time_us=137233476 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:01 | `warning` |  | `warning time_us=141771941 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:04 | `warning` |  | `warning time_us=145270904 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:08 | `event` |  | `event time_us=148723383 kind=power text=sweep 1 of 1: the soft power limit reached at 11200 RPM: the up leg turns` |
| 19:04:08 | `event` |  | `event time_us=148723383 kind=turn text=sweep 1 of 1: the up leg ends at 11200 RPM` |
| 19:04:08 | `warning` |  | `warning time_us=149453689 code=card_slow text=experiments/2026-12-21_1901_std3f100/audio/sweep1_up_07_plane.wav took 627 ms to write` |
| 19:04:09 | `warning` |  | `warning time_us=149646541 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:09 | `warning` |  | `warning time_us=150026819 code=card_slow text=experiments/2026-12-21_1901_std3f100/audio/sweep1_up_07_top.wav took 568 ms to write` |
| 19:04:10 | `warning` |  | `warning time_us=150648483 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:36 | `warning` |  | `warning time_us=177600642 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:38 | `warning` |  | `warning time_us=179427403 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:40 | `warning` |  | `warning time_us=180698384 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:41 | `warning` |  | `warning time_us=181771298 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:42 | `warning` |  | `warning time_us=182921894 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:43 | `warning` |  | `warning time_us=183974770 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:44 | `warning` |  | `warning time_us=184974524 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:45 | `warning` |  | `warning time_us=186170559 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:48 | `warning` |  | `warning time_us=188935574 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:49 | `warning` |  | `warning time_us=190470945 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:50 | `warning` |  | `warning time_us=191571068 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:52 | `warning` |  | `warning time_us=193124527 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:53 | `warning` |  | `warning time_us=194444448 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:54 | `warning` |  | `warning time_us=195490900 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:56 | `warning` |  | `warning time_us=196810919 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:04:58 | `warning` |  | `warning time_us=198772406 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:05:15 | `warning` |  | `warning time_us=215632479 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:05:16 | `warning` |  | `warning time_us=216636518 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:05:17 | `warning` |  | `warning time_us=217638442 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:05:18 | `warning` |  | `warning time_us=218640431 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:05:19 | `warning` |  | `warning time_us=219641976 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:05:20 | `warning` |  | `warning time_us=220644398 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:05:21 | `warning` |  | `warning time_us=221646490 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:05:22 | `warning` |  | `warning time_us=222649480 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:05:23 | `warning` |  | `warning time_us=223650903 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:05:24 | `warning` |  | `warning time_us=224654499 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:05:25 | `warning` |  | `warning time_us=225655424 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:05:26 | `warning` |  | `warning time_us=226658449 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:05:27 | `warning` |  | `warning time_us=227660759 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:05:28 | `warning` |  | `warning time_us=228662442 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:05:29 | `warning` |  | `warning time_us=229662490 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 19:06:00 | `warning` |  | `warning time_us=260828740 code=card_slow text=experiments/2026-12-21_1901_std3f100/audio/sweep1_down_06_bottom.wav took 565 ms to write` |
| 19:06:07 | `event` |  | `event time_us=268516337 kind=zero_drift text=sweep 1 of 1: the zeros are more than 0.1 g apart` |
| 19:06:11 | `event` |  | `event time_us=271804320 kind=silence text=the silence after the sweeps, 10 s` |
| 19:06:21 | `warning` |  | `warning time_us=282220473 code=room_changed text=the room changed between the silence and the silence after: the top microphone 3.5 dB quieter, 64.3 to 60.8 dB(A), the plane microphone 3.3 dB quieter, 64.5 to 61.3 dB(A), the bottom microphone 3.1 dB quieter, 66.8 to 63.7 dB(A); equipment started or stopped nearby? The room's floor, their energy mean, held at neither end` |
| 19:06:21 | `event` |  | `event time_us=282210433 kind=done text=done: 1 sweep; the room's floor, the energy mean of the two silences: top 62.9, plane 63.2, bottom 65.5 dB(A), the two more than 3 dB apart at the top, plane and bottom microphones` |
| 19:06:22 | `warning` |  | `warning time_us=282833027 code=card_slow text=experiments/2026-12-21_1901_std3f100/audio/silence_after_bottom.wav took 526 ms to write` |
| 19:06:22 | `warning` |  | `warning time_us=283452905 code=card_slow text=experiments/2026-12-21_1901_std3f100/audio/silence_after_plane.wav took 616 ms to write` |
| 19:06:23 | `warning` |  | `warning time_us=284014790 code=card_slow text=experiments/2026-12-21_1901_std3f100/audio/silence_after_top.wav took 559 ms to write` |
| 19:06:23 | `event` |  | `event time_us=284208293 kind=report text=2026-12-21_1901_std3f100: results.json not written, 55 KB free: report id=2026-12-21_1901_std3f100 writes it later` |

</details>

## `2026-12-22_1432_base061`

**Run:** `the motor alone, 9.0 V (base061)`, as the legends and tables name it.

> **The room changed:** between the silence and the silence after, top 4.8 dB quieter, plane 4.3 dB quieter. Its floor, their energy mean, held at neither end: equipment started or stopped nearby?

- **Kind:** `baseline`
- **Name:** `base061`
- **State:** `done`
- **Firmware:** `0.6.e36223b`
- **Started:** `2026-12-22T14:32:40-05:00`
- **Sweeps:** `1`
- **Dwell:** `10 s`
- **Zero at the top's turn:** yes: each sweep set to stop for a zero between its legs
- **Where:** `propellers/base_data`
- **Sensors:** cell: calibrated; wake: `SDP810-500Pa`; vibration: yes; microphones: `top, plane, bottom`
- **Supply:** 8,962 mV, near the 9 V setting; the charger 3,000 mA; the motor's unloaded top 25,990 RPM (kv × V)
- **Limits at the experiment's voltage:** the throttle ceiling 1901 of 1999 (while armed, the board works it out again at each INA226 result from the loaded voltage, so under load it was higher by the supply's sag); the soft limit 20.16 W; the range rule at 101.67 g lifting, -78.33 g pushing; the force stop at 121.67 g lifting, -98.33 g pushing; the cell rated 100 g; nothing mounted: the cell read -1.692 g
- **Thrust's floor:** none: the thrust rule is off in a baseline
- **Vibration's watch and ceiling:** the watch stops a dwell when an axis's 50 ms level runs over 100 % above its median, and at least 1 g above it, for 0.5 s; the ceiling stops the motor wherever it turns at 11 g RMS over 0.5 s on any axis (the experiment's own, config.json's `vibration`)
- **Room's temperature:** the SHT45's plus -3 °C (`calibration.room_temperature_offset_c` in config.json): points.csv's room temperature and humidity are the room's, as the board corrected them
- **Room's floor:** top 67.6, plane 66.7, bottom 67.8 dB(A), the energy mean of the two silences
- **Air:** ρ 1.1697 to 1.1715 kg/m³ over the run (CIPM-2007), from 1015.52 to 1015.73 hPa, 26.68 to 27.02 °C and 57.8 to 60.0 % over its 30 windows: from the BMP280's pressure as read -- its offset, `calibration.room_pressure_offset_pa`, is 0 Pa, not yet set against a weather station (bring-up, "The room's air") -- and the room's temperature and humidity, the SHT45's plus -3 °C
- **kv measured:** `3,203 RPM/V, over the upper 13 of its 25 settled points; it ran with 2,900 (nominal), +10.5 %`
- **Notes:** `motor alone, holder off, the cell re-zeroed (empty_counts -166090): firmware 0.6.1's reference for the two-core test`

**The run:** 25 of the 25 dwells recorded settled, of 25 planned; the top reached 19,997 RPM, 0.4 g, 3.3 W; the climb ended: its planned top, 20,000 RPM. No speed was measured settled on both legs, so a leg's offset cannot be told from the speed's own effect: each point is one leg's.

### The board's numbers

✓ **Trusted.** All 600 numbers of points.csv the files can give agree with them: means within 0.01 % or 0.001 of their unit, levels within 0.01 dB; the telemetry means of 30 of 30 windows worked out.

**The zero:** points.csv's thrust, idle draw and wake agree reckoned against the last zero before each window, as the board writes them; against the zero line, 40 of the 86 would disagree.

32 cells are empty in points.csv and in the files alike, a part that was missing: consistent, and not counted as numbers compared. The room's air and the watch's columns are in no other file, so are never checked.

### The board's report

✓ **results.json agrees.** All 372 of its members compared agree with the analyzer's own working of the same points.csv, config.json, events.csv and files: counts, words and copied numbers equal, worked-out numbers within half a unit in the sixth significant digit it printed.

### Files

✓ 116 files; index.csv names every recording present and each one it names is there.

**Notes:**

* `config.json's id is 2026-12-22_1432_base061, its folder base_data`

telemetry.csv: 8754 lines over 437.6 s, 0 dropped. Microphone offsets: `none in config.json's calibration: 0 dB assumed`.

### Board health

The main board's own state, once a second, from health.csv: 437 rows over 437 s. The CPU's load is the share of each second its one core spent outside FreeRTOS's idle task; the chip's temperature is its own sensor's, the silicon's, above the board's.

✓ Nothing to flag: internal RAM stayed at 48 KB or more, the CPU under 90 % or there for a second at most, the chip at 70 °C or less.

**The board's health over the run.** Each value as read once a second, a long run's lines thinned to each stretch's least and greatest, the internal RAM's least since boot muted under what was free; the flags' thresholds dotted; the silences and the legs shaded, from points.csv.

![The board's health over the run](charts/2026-12-22_1432_base061_77_board_health.svg)

| Value | Least | Greatest | Mean | Rows |
|---|---:|---:|---:|---:|
| CPU load (%) | 45.3 | 89.8 | 61.3 | 437 |
| Internal RAM free (KB) | 156 | 168 | 161.5 | 437 |
| Internal RAM, least since boot (KB) | 154 | 165 | 154.5 | 437 |
| PSRAM free (KB) | 18350 | 18353 | 18352.9 | 437 |
| Chip temperature (°C) | 36.1 | 37.1 | 37.0 | 437 |

The internal RAM's lowest during the run, 154 KB, comes from the heaps' low-water marks, each internal heap's least since boot summed, which fell below every once-a-second read: a bound, as each heap's least may have come at another moment, so perhaps less than was ever free at once. A mark counts only where it fell during the run: before the boot's first row it may be the boot's own.

### Against speed

**Thrust against speed.** Thrust from the zero line, straight between the zeros either side of each dwell.

![Thrust against speed](charts/2026-12-22_1432_base061_78_thrust_against_speed.svg)

**Electrical power against speed.** The mean of V × I at the ESC, from the INA226's results in each window.

![Electrical power against speed](charts/2026-12-22_1432_base061_79_power_against_speed.svg)

**The top microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The room changed by -4.8 dB between the silences at this microphone: the floor held at neither end.

![The top microphone's A-weighted level against speed](charts/2026-12-22_1432_base061_80_sound_top_against_speed.svg)

**The plane microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The room changed by -4.3 dB between the silences at this microphone: the floor held at neither end.

![The plane microphone's A-weighted level against speed](charts/2026-12-22_1432_base061_81_sound_plane_against_speed.svg)

**The bottom microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps.

![The bottom microphone's A-weighted level against speed](charts/2026-12-22_1432_base061_82_sound_bottom_against_speed.svg)

### Loudness against thrust and power

Not drawn against thrust: a baseline makes no thrust, so its cell reads only its own noise.

**The A-weighted level against electrical power.** Each settled point's A-weighted level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its electrical power, the mean of V × I at the ESC, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis.

![The A-weighted level against electrical power](charts/2026-12-22_1432_base061_83_level_against_power.svg)

**The level above 18 kHz against speed.** Each settled point's level above 18 kHz, above most adults' hearing: unweighted, from 18 kHz to the file's Nyquist frequency, 24 kHz at 48,000 a second, from its Welch power, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response. Nothing above the Nyquist frequency is recorded.

![The level above 18 kHz against speed](charts/2026-12-22_1432_base061_84_above_18khz_against_speed.svg)

### Sound per frequency

Each settled point's one-third-octave bands (IEC 61260-1, base ten), A-weighted, the mean in dB of its dwells: each band's power its bins' density × the bin width, from the same Welch power as the spectra, a bin straddling a band's edge shared in proportion, each bin weighted by the A-weighting its window's dB(A) comes from, so that each window's bands add up, by energy, to its A-weighted level. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The levels are in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. A band with no power is drawn at the scale's floor, one without a value left blank. The unweighted bands are in point_bands.csv.

**The A-weighted one-third-octave bands.** 25 settled points, in speed order; a colour every 5 dB from 5 to 95 dB(A).

![The A-weighted one-third-octave bands](charts/2026-12-22_1432_base061_85_third_octave_map.svg)

### Spectra per point

Each settled point's spectra, a chart each in speed order: above, each microphone's spectrum, the mean in dB of its dwells', each 1/24-octave band the loudest of its 2.93 Hz bands (Welch's method, Hann windows of 16,384 samples at 48 kHz overlapping by half), as the noise across the run is, from 20 Hz to the Nyquist frequency, 24 kHz at 48,000 a second, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the region above 18 kHz, above most adults' hearing, shaded: the microphones are specified to 15 kHz, so a level there reads low, by an amount the part does not specify. The tones at the point's mean speed as dashed rules. Below, its one-third-octave bands, A-weighted, as steps, each microphone's dB(A), its dwells' mean, in the legend. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly.

<details>
<summary>Spectra per point: 25 charts</summary>

**The point of 2200 RPM.** 2,201 RPM measured, 1 dwell.

![The point of 2200 RPM](charts/2026-12-22_1432_base061_86_point_spectrum.svg)

**The point of 2750 RPM.** 2,750 RPM measured, 1 dwell.

![The point of 2750 RPM](charts/2026-12-22_1432_base061_87_point_spectrum.svg)

**The point of 3700 RPM.** 3,700 RPM measured, 1 dwell.

![The point of 3700 RPM](charts/2026-12-22_1432_base061_88_point_spectrum.svg)

**The point of 4250 RPM.** 4,250 RPM measured, 1 dwell.

![The point of 4250 RPM](charts/2026-12-22_1432_base061_89_point_spectrum.svg)

**The point of 5200 RPM.** 5,200 RPM measured, 1 dwell.

![The point of 5200 RPM](charts/2026-12-22_1432_base061_90_point_spectrum.svg)

**The point of 5750 RPM.** 5,750 RPM measured, 1 dwell.

![The point of 5750 RPM](charts/2026-12-22_1432_base061_91_point_spectrum.svg)

**The point of 6700 RPM.** 6,700 RPM measured, 1 dwell.

![The point of 6700 RPM](charts/2026-12-22_1432_base061_92_point_spectrum.svg)

**The point of 7250 RPM.** 7,250 RPM measured, 1 dwell.

![The point of 7250 RPM](charts/2026-12-22_1432_base061_93_point_spectrum.svg)

**The point of 8200 RPM.** 8,200 RPM measured, 1 dwell.

![The point of 8200 RPM](charts/2026-12-22_1432_base061_94_point_spectrum.svg)

**The point of 8750 RPM.** 8,750 RPM measured, 1 dwell.

![The point of 8750 RPM](charts/2026-12-22_1432_base061_95_point_spectrum.svg)

**The point of 9700 RPM.** 9,700 RPM measured, 1 dwell.

![The point of 9700 RPM](charts/2026-12-22_1432_base061_96_point_spectrum.svg)

**The point of 10250 RPM.** 10,250 RPM measured, 1 dwell.

![The point of 10250 RPM](charts/2026-12-22_1432_base061_97_point_spectrum.svg)

**The point of 11200 RPM.** 11,199 RPM measured, 1 dwell.

![The point of 11200 RPM](charts/2026-12-22_1432_base061_98_point_spectrum.svg)

**The point of 11750 RPM.** 11,750 RPM measured, 1 dwell.

![The point of 11750 RPM](charts/2026-12-22_1432_base061_99_point_spectrum.svg)

**The point of 12700 RPM.** 12,699 RPM measured, 1 dwell.

![The point of 12700 RPM](charts/2026-12-22_1432_base061_100_point_spectrum.svg)

**The point of 13250 RPM.** 13,250 RPM measured, 1 dwell.

![The point of 13250 RPM](charts/2026-12-22_1432_base061_101_point_spectrum.svg)

**The point of 14200 RPM.** 14,199 RPM measured, 1 dwell.

![The point of 14200 RPM](charts/2026-12-22_1432_base061_102_point_spectrum.svg)

**The point of 14750 RPM.** 14,751 RPM measured, 1 dwell.

![The point of 14750 RPM](charts/2026-12-22_1432_base061_103_point_spectrum.svg)

**The point of 15700 RPM.** 15,701 RPM measured, 1 dwell.

![The point of 15700 RPM](charts/2026-12-22_1432_base061_104_point_spectrum.svg)

**The point of 16250 RPM.** 16,250 RPM measured, 1 dwell.

![The point of 16250 RPM](charts/2026-12-22_1432_base061_105_point_spectrum.svg)

**The point of 17200 RPM.** 17,199 RPM measured, 1 dwell.

![The point of 17200 RPM](charts/2026-12-22_1432_base061_106_point_spectrum.svg)

**The point of 17750 RPM.** 17,752 RPM measured, 1 dwell.

![The point of 17750 RPM](charts/2026-12-22_1432_base061_107_point_spectrum.svg)

**The point of 18700 RPM.** 18,701 RPM measured, 1 dwell.

![The point of 18700 RPM](charts/2026-12-22_1432_base061_108_point_spectrum.svg)

**The point of 19250 RPM.** 19,247 RPM measured, 1 dwell.

![The point of 19250 RPM](charts/2026-12-22_1432_base061_109_point_spectrum.svg)

**The point of 20000 RPM.** 19,997 RPM measured, 1 dwell.

![The point of 20000 RPM](charts/2026-12-22_1432_base061_110_point_spectrum.svg)

</details>

### The loudest point

The settled dwell with the greatest A-weighted level at any microphone, each level as the charts take it: its loads, its levels, its spectra and its tones.

- **Dwell:** `sweep 1, down leg, point 6 (11750 RPM)`, 11,750 RPM measured
- **Loads:** thrust 0.5 g; electrical power 1.9 W; 1.7 W less the ESC's idle draw; 0.31 g/W less idle
- **Levels:** top 90.8 dB(A), 99.8 dB unweighted; plane 91.9 dB(A), 101.0 dB unweighted; bottom 89.9 dB(A), 98.9 dB unweighted; the loudest at the plane microphone

**Notes:**

* `a baseline has no propeller: the shaft's orders alone, no blade-passing tone`

**The loudest point's spectrum.** Welch's method over the whole recording, Hann windows of 16,384 samples at 48 kHz, as long at another rate, overlapping by half: the level in each band of 2.93 Hz, a tone at its own level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The tones from the measured speed, 11,750 RPM, as dashed rules.

![The loudest point's spectrum](charts/2026-12-22_1432_base061_111_loudest_spectrum.svg)

Each tone's level, the greatest band within 2 % of its frequency, and at least a band either side, at each microphone.

| Tone | Frequency (Hz) | top (dB) | plane (dB) | bottom (dB) |
|---|---:|---:|---:|---:|
| shaft | 195.8 | 61.8 | 66.0 | 73.1 |
| 2×shaft | 391.7 | 37.9 | 39.8 | 44.8 |
| 3×shaft | 587.5 | 53.4 | 57.1 | 61.7 |
| 4×shaft | 783.4 | 46.6 | 52.7 | 52.2 |
| 5×shaft | 979.2 | 40.3 | 41.7 | 48.6 |
| electrical | 1175.0 | 41.1 | 43.9 | 47.2 |

The strongest other peaks of the plane microphone's spectrum, loudest first: each a band standing 6 dB or more above the floor around it, the median of the bands within a sixth of an octave either side, none within a listed tone's reach, and none within a louder peak's, as a tone spread by a wandering speed is one peak.

| Frequency (Hz) | Level (dB) | Against the shaft |
|---:|---:|---:|
| 7013.7 | 68.4 | 35.81 × shaft |
| 19678.7 | 67.0 | 100.48 × shaft |
| 7210.0 | 65.9 | 36.82 × shaft |
| 7403.3 | 58.4 | 37.80 × shaft |
| 120.1 | 58.3 | 0.61 × shaft |

### The noise across the run

Every recorded window in the order measured, 27 in all, one column each: the silence, each dwell, an unsettled or aborted one too, marked ×, and the silence after; a zero records nothing. The colour of each 1/24-octave band is the greatest of the bands of the window's spectrum that fall in it, from the same Hann windows as at the loudest point, 2.93 Hz each, so that the colours read on its spectrum's scale and a tone keeps its level at every frequency; broadband noise reads a dB or two above its level per band. One scale serves all the run's microphones, a colour every 5 dB from 10 dB, at or below its quietest band, to 85 dB, above its loudest, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); a band of zeros is drawn at the floor. Rules part the sweeps and, finer, the legs. On each dwell's column, short white marks at its shaft, BPF and 2×BPF from its measured speed, from the bottom up; the shaft's alone without blades.

**The top microphone's noise across the run.** 27 windows.

![The top microphone's noise across the run](charts/2026-12-22_1432_base061_112_noise_map_top.svg)

**The plane microphone's noise across the run.** 27 windows.

![The plane microphone's noise across the run](charts/2026-12-22_1432_base061_113_noise_map_plane.svg)

**The bottom microphone's noise across the run.** 27 windows.

![The bottom microphone's noise across the run](charts/2026-12-22_1432_base061_114_noise_map_bottom.svg)

### The wake

The wake is the SDP810's mean at the mouth -- the P+ barb's open end, facing up into the wake -- less its zero line, straight between the zeros either side of each dwell, × 966 ÷ p for the window's pressure p in hPa: Sensirion calibrates the part at 966 hPa, so in a room at p hPa it reads p ÷ 966 of the true pressure (protocol.md, "Analysis"), here × 0.9511 to 0.9512.

A baseline's wake is the motor's own, no propeller turning: it reads zero throughout, within ±0.5 Pa of its zero line at every dwell, as it should -- the probe in place and the probe lifted out read alike.

**The wake against speed.** Each dwell's wake, its legs and sweeps as the speed charts draw them, an unsettled dwell too.

![The wake against speed](charts/2026-12-22_1432_base061_115_wake_against_speed.svg)

**Each settled point**, the mean of its settled dwells over its legs and sweeps: the wake less its zero line, the correction at the point's pressure, the wake corrected, and the standard deviation of telemetry's 50 ms lines in each dwell, as read -- the wake's unsteadiness slower than about 10 Hz, the blades' passing averaged out by the lines; the room's pressure and the air's density.

<details>
<summary>The wake at each settled point: 25 rows</summary>

| Target (RPM) | Speed (RPM) | Less zero (Pa) | × 966 ÷ p | Wake (Pa) | Deviation as read (Pa) | Pressure (hPa) | Density (kg/m³) |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2201 | -0.003 | 0.9511 | -0.003 | 0.005 | 1015.70 | 1.1713 |
| 2750 | 2750 | -0.001 | 0.9512 | -0.001 | 0.006 | 1015.52 | 1.1700 |
| 3700 | 3700 | -0.005 | 0.9511 | -0.005 | 0.007 | 1015.68 | 1.1714 |
| 4250 | 4250 | -0.004 | 0.9512 | -0.004 | 0.007 | 1015.53 | 1.1698 |
| 5200 | 5200 | 0.005 | 0.9511 | 0.005 | 0.016 | 1015.68 | 1.1713 |
| 5750 | 5750 | 0.015 | 0.9512 | 0.014 | 0.014 | 1015.52 | 1.1698 |
| 6700 | 6700 | 0.021 | 0.9511 | 0.020 | 0.015 | 1015.68 | 1.1713 |
| 7250 | 7250 | 0.021 | 0.9512 | 0.020 | 0.019 | 1015.52 | 1.1698 |
| 8200 | 8200 | 0.034 | 0.9511 | 0.032 | 0.020 | 1015.67 | 1.1712 |
| 8750 | 8750 | 0.035 | 0.9512 | 0.033 | 0.023 | 1015.53 | 1.1697 |
| 9700 | 9700 | 0.026 | 0.9511 | 0.025 | 0.030 | 1015.66 | 1.1711 |
| 10250 | 10250 | 0.019 | 0.9512 | 0.018 | 0.030 | 1015.54 | 1.1697 |
| 11200 | 11199 | 0.009 | 0.9511 | 0.008 | 0.032 | 1015.66 | 1.1711 |
| 11750 | 11750 | 0.011 | 0.9512 | 0.010 | 0.036 | 1015.54 | 1.1697 |
| 12700 | 12699 | 0.000 | 0.9511 | 0.000 | 0.038 | 1015.65 | 1.1711 |
| 13250 | 13250 | -0.006 | 0.9512 | -0.006 | 0.037 | 1015.54 | 1.1697 |
| 14200 | 14199 | -0.011 | 0.9511 | -0.010 | 0.043 | 1015.65 | 1.1710 |
| 14750 | 14751 | -0.007 | 0.9512 | -0.006 | 0.044 | 1015.54 | 1.1700 |
| 15700 | 15701 | -0.019 | 0.9511 | -0.018 | 0.047 | 1015.63 | 1.1709 |
| 16250 | 16250 | 0.052 | 0.9512 | 0.049 | 0.053 | 1015.54 | 1.1701 |
| 17200 | 17199 | 0.066 | 0.9511 | 0.063 | 0.055 | 1015.64 | 1.1708 |
| 17750 | 17752 | 0.072 | 0.9512 | 0.068 | 0.059 | 1015.55 | 1.1702 |
| 18700 | 18701 | 0.084 | 0.9511 | 0.080 | 0.064 | 1015.63 | 1.1707 |
| 19250 | 19247 | 0.097 | 0.9512 | 0.092 | 0.068 | 1015.54 | 1.1703 |
| 20000 | 19997 | 0.095 | 0.9512 | 0.091 | 0.070 | 1015.60 | 1.1706 |

</details>

### Vibration

Each dwell's vibration, each axis's RMS less its mean in mg, in the stand's axes as the board wrote them: points.csv's, the analyzer's own from the dwell's file under vibration/ where it read one. It is the stand's safety view: a print that cracks or a seat that loosens shakes here first. A dwell some of whose samples sit at the sensor's rail, ±16 g, its full scale, was clipped there, so its RMS reads low: a lower bound, marked with an open triangle in the charts and ≥ in the table, with the share of its samples at the rail, counted on each axis in its file; where the analyzer read no file for it, the board's `vibration_full_scale` warning inside its window marks all three of its axes so, as the warning names no axis and counts no sample, its share then "warned". The largest: y 1,832 mg at 13,250 RPM, `sweep 1, down leg, point 5 (13250 RPM)`. No dwell reached the rail.

The run's watch and ceiling: the watch stops a dwell when an axis's 50 ms level runs over 100 % above its median, and at least 1 g above it, for 0.5 s; the ceiling stops the motor wherever it turns at 11 g RMS over 0.5 s on any axis (the experiment's own, config.json's `vibration`). The ceiling acts on 0.5 s and a dwell's level is its whole window's, so a dwell under the ceiling may have held 0.5 s above it, which would have stopped it: the table gives each dwell's highest axis as a whole % of the ceiling, marked near at 90 % or more. The watch's column is its largest excursion in the dwell as a share of its band, points.csv's, 1 at the band's edge, where the rule fires once held.

**The vibration against speed.** Each axis's RMS in mg against the speed, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound.

![The vibration against speed](charts/2026-12-22_1432_base061_116_vibration_against_speed.svg)

Each dwell's vibration, the ones that did not settle too: each axis's RMS in mg, ≥ where it is a lower bound, and each such axis's share of its samples at the rail, in %; the highest axis against the ceiling, and the watch's largest excursion as a share of its band.

<details>
<summary>The vibration of each dwell: 25 rows</summary>

| Point | Speed (RPM) | Thrust (g) | x (mg) | y (mg) | z (mg) | At the rail (%) | Highest, % of the ceiling | Watch (share) | Flags |
|---|---:|---:|---:|---:|---:|---|---|---:|---|
| `sweep 1, up leg, point 1 (2200 RPM)` | 2201 | -0.1 (-0.2 to 0.5) | 386 | 164 | 45 | – | 4 % (x) | 0.015 |  |
| `sweep 1, up leg, point 2 (3700 RPM)` | 3700 | -0.1 (-0.2 to 0.5) | 261 | 115 | 55 | – | 2 % (x) | 0.021 |  |
| `sweep 1, up leg, point 3 (5200 RPM)` | 5200 | 0.0 (-0.1 to 0.5) | 96 | 194 | 163 | – | 2 % (y) | 0.057 |  |
| `sweep 1, up leg, point 4 (6700 RPM)` | 6700 | 0.1 (-0.1 to 0.5) | 99 | 207 | 127 | – | 2 % (y) | 0.071 |  |
| `sweep 1, up leg, point 5 (8200 RPM)` | 8200 | 0.1 (-0.1 to 0.6) | 104 | 311 | 180 | – | 3 % (y) | 0.078 |  |
| `sweep 1, up leg, point 6 (9700 RPM)` | 9700 | 0.0 (-0.3 to 0.4) | 403 | 710 | 372 | – | 6 % (y) | 0.034 |  |
| `sweep 1, up leg, point 7 (11200 RPM)` | 11199 | 0.1 (-0.2 to 0.5) | 471 | 1,076 | 379 | – | 10 % (y) | 0.058 |  |
| `sweep 1, up leg, point 8 (12700 RPM)` | 12699 | 0.2 (-0.1 to 0.5) | 445 | 1,543 | 426 | – | 14 % (y) | 0.080 |  |
| `sweep 1, up leg, point 9 (14200 RPM)` | 14199 | 0.2 (-0.2 to 0.5) | 428 | 1,790 | 450 | – | 16 % (y) | 0.085 |  |
| `sweep 1, up leg, point 10 (15700 RPM)` | 15701 | 0.2 (-0.2 to 0.5) | 510 | 1,301 | 397 | – | 12 % (y) | 0.105 |  |
| `sweep 1, up leg, point 11 (17200 RPM)` | 17199 | 0.3 (-0.2 to 0.5) | 526 | 988 | 384 | – | 9 % (y) | 0.135 |  |
| `sweep 1, up leg, point 12 (18700 RPM)` | 18701 | 0.3 (-0.2 to 0.5) | 526 | 834 | 398 | – | 8 % (y) | 0.093 |  |
| `sweep 1, up leg, point 13 (20000 RPM)` | 19997 | 0.4 (-0.2 to 0.5) | 623 | 842 | 418 | – | 8 % (y) | 0.083 |  |
| `sweep 1, down leg, point 1 (19250 RPM)` | 19247 | 0.47 | 557 | 910 | 447 | – | 8 % (y) | 0.115 |  |
| `sweep 1, down leg, point 2 (17750 RPM)` | 17752 | 0.48 | 495 | 979 | 425 | – | 9 % (y) | 0.096 |  |
| `sweep 1, down leg, point 3 (16250 RPM)` | 16250 | 0.47 | 525 | 1,254 | 442 | – | 11 % (y) | 0.057 |  |
| `sweep 1, down leg, point 4 (14750 RPM)` | 14751 | 0.49 | 429 | 1,670 | 469 | – | 15 % (y) | 0.049 |  |
| `sweep 1, down leg, point 5 (13250 RPM)` | 13250 | 0.52 | 452 | 1,832 | 467 | – | 17 % (y) | 0.089 |  |
| `sweep 1, down leg, point 6 (11750 RPM)` | 11750 | 0.53 | 506 | 1,207 | 428 | – | 11 % (y) | 0.068 |  |
| `sweep 1, down leg, point 7 (10250 RPM)` | 10250 | 0.48 | 520 | 885 | 432 | – | 8 % (y) | 0.092 |  |
| `sweep 1, down leg, point 8 (8750 RPM)` | 8750 | 0.48 | 195 | 456 | 279 | – | 4 % (y) | 0.035 |  |
| `sweep 1, down leg, point 9 (7250 RPM)` | 7250 | 0.56 | 91 | 235 | 134 | – | 2 % (y) | 0.021 |  |
| `sweep 1, down leg, point 10 (5750 RPM)` | 5750 | 0.55 | 93 | 198 | 164 | – | 2 % (y) | 0.041 |  |
| `sweep 1, down leg, point 11 (4250 RPM)` | 4250 | 0.55 | 153 | 229 | 64 | – | 2 % (y) | 0.021 |  |
| `sweep 1, down leg, point 12 (2750 RPM)` | 2750 | 0.56 | 383 | 135 | 48 | – | 3 % (x) | 0.015 |  |

</details>

### The dwells and the silences

The analyzer's values, from telemetry.csv and the WAV files; a dry run's speed is points.csv's, simulated. Thrust and the power less the ESC's idle draw from the zero line, and g/W the one over the other, where that power is above zero; the wake from the zero line × 966 ÷ p, a dwell's alone. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

| Point | Speed (RPM) | Thrust (g) | Power (W) | Less idle (W) | Current (A) | Supply (V) | g/W less idle | top dB(A) | plane dB(A) | bottom dB(A) | Wake (Pa) | ESC (°C) | Flags | Check |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `the silence` | – | – | 0.209 | – | 0.0234 | 8.9625 | – | 69.40 | 68.37 | 68.92 | – | – |  | ✓ |
| `sweep 1, up leg, point 1 (2200 RPM)` | 2200.5 | -0.1 (-0.2 to 0.5) | 0.578 | 0.365 | 0.0645 | 8.9552 | -0.310 | 70.43 | 80.04 | 70.77 | -0.003 | 35.1 |  | ✓ |
| `sweep 1, up leg, point 2 (3700 RPM)` | 3699.9 | -0.1 (-0.2 to 0.5) | 0.823 | 0.611 | 0.0920 | 8.9500 | -0.104 | 81.14 | 84.56 | 81.66 | -0.005 | 35.0 |  | ✓ |
| `sweep 1, up leg, point 3 (5200 RPM)` | 5200.0 | 0.0 (-0.1 to 0.5) | 1.074 | 0.862 | 0.1200 | 8.9442 | -0.004 | 83.44 | 87.37 | 82.00 | 0.005 | 35.3 |  | ✓ |
| `sweep 1, up leg, point 4 (6700 RPM)` | 6700.3 | 0.1 (-0.1 to 0.5) | 1.347 | 1.136 | 0.1507 | 8.9389 | 0.048 | 88.14 | 90.03 | 89.23 | 0.020 | 35.5 |  | ✓ |
| `sweep 1, up leg, point 5 (8200 RPM)` | 8199.7 | 0.1 (-0.1 to 0.6) | 1.578 | 1.367 | 0.1766 | 8.9344 | 0.076 | 81.47 | 86.51 | 86.01 | 0.032 | 36.0 |  | ✓ |
| `sweep 1, up leg, point 6 (9700 RPM)` | 9700.4 | 0.0 (-0.3 to 0.4) | 1.824 | 1.614 | 0.2043 | 8.9302 | -0.002 | 82.31 | 88.98 | 90.29 | 0.025 | 36.2 |  | ✓ |
| `sweep 1, up leg, point 7 (11200 RPM)` | 11199.1 | 0.1 (-0.2 to 0.5) | 2.072 | 1.862 | 0.2322 | 8.9257 | 0.068 | 86.72 | 88.16 | 88.52 | 0.008 | 36.6 |  | ✓ |
| `sweep 1, up leg, point 8 (12700 RPM)` | 12699.2 | 0.2 (-0.1 to 0.5) | 2.289 | 2.079 | 0.2566 | 8.9206 | 0.102 | 85.25 | 88.47 | 88.97 | 0.000 | 36.7 |  | ✓ |
| `sweep 1, up leg, point 9 (14200 RPM)` | 14199.4 | 0.2 (-0.2 to 0.5) | 2.526 | 2.316 | 0.2833 | 8.9163 | 0.090 | 84.68 | 86.03 | 83.51 | -0.010 | 36.9 |  | ✓ |
| `sweep 1, up leg, point 10 (15700 RPM)` | 15701.0 | 0.2 (-0.2 to 0.5) | 2.733 | 2.524 | 0.3066 | 8.9131 | 0.090 | 79.27 | 86.02 | 83.25 | -0.018 | 37.2 |  | ✓ |
| `sweep 1, up leg, point 11 (17200 RPM)` | 17199.4 | 0.3 (-0.2 to 0.5) | 2.943 | 2.734 | 0.3303 | 8.9095 | 0.099 | 87.62 | 90.41 | 89.54 | 0.063 | 37.2 |  | ✓ |
| `sweep 1, up leg, point 12 (18700 RPM)` | 18700.6 | 0.3 (-0.2 to 0.5) | 3.123 | 2.914 | 0.3507 | 8.9056 | 0.116 | 77.81 | 79.39 | 80.55 | 0.080 | 37.2 |  | ✓ |
| `sweep 1, up leg, point 13 (20000 RPM)` | 19997.3 | 0.4 (-0.2 to 0.5) | 3.281 | 3.073 | 0.3686 | 8.9013 | 0.122 | 72.33 | 74.33 | 77.28 | 0.091 | 37.7 |  | ✓ |
| `sweep 1, down leg, point 1 (19250 RPM)` | 19246.6 | 0.469 | 2.909 | 2.701 | 0.3265 | 8.9097 | 0.174 | 74.98 | 77.66 | 79.06 | 0.092 | 37.5 |  | ✓ |
| `sweep 1, down leg, point 2 (17750 RPM)` | 17752.0 | 0.477 | 2.748 | 2.540 | 0.3083 | 8.9117 | 0.188 | 81.48 | 88.65 | 88.14 | 0.068 | 37.6 |  | ✓ |
| `sweep 1, down leg, point 3 (16250 RPM)` | 16250.3 | 0.465 | 2.556 | 2.348 | 0.2867 | 8.9155 | 0.198 | 77.15 | 88.07 | 83.31 | 0.049 | 38.0 |  | ✓ |
| `sweep 1, down leg, point 4 (14750 RPM)` | 14751.0 | 0.485 | 2.348 | 2.139 | 0.2632 | 8.9198 | 0.227 | 83.76 | 85.47 | 84.08 | -0.006 | 38.0 |  | ✓ |
| `sweep 1, down leg, point 5 (13250 RPM)` | 13250.5 | 0.523 | 2.146 | 1.938 | 0.2405 | 8.9245 | 0.270 | 88.07 | 88.94 | 91.41 | -0.006 | 38.1 |  | ✓ |
| `sweep 1, down leg, point 6 (11750 RPM)` | 11750.5 | 0.525 | 1.916 | 1.708 | 0.2146 | 8.9280 | 0.308 | 90.80 | 91.91 | 89.91 | 0.010 | 38.1 |  | ✓ |
| `sweep 1, down leg, point 7 (10250 RPM)` | 10249.5 | 0.477 | 1.676 | 1.467 | 0.1876 | 8.9330 | 0.325 | 86.31 | 90.02 | 91.50 | 0.018 | 38.2 |  | ✓ |
| `sweep 1, down leg, point 8 (8750 RPM)` | 8750.3 | 0.483 | 1.441 | 1.232 | 0.1613 | 8.9376 | 0.392 | 78.50 | 87.03 | 82.20 | 0.033 | 37.9 |  | ✓ |
| `sweep 1, down leg, point 9 (7250 RPM)` | 7249.9 | 0.558 | 1.215 | 1.007 | 0.1359 | 8.9433 | 0.554 | 84.30 | 88.91 | 88.09 | 0.020 | 37.9 |  | ✓ |
| `sweep 1, down leg, point 10 (5750 RPM)` | 5749.8 | 0.554 | 0.983 | 0.774 | 0.1099 | 8.9481 | 0.715 | 79.48 | 83.09 | 82.11 | 0.014 | 38.1 |  | ✓ |
| `sweep 1, down leg, point 11 (4250 RPM)` | 4250.1 | 0.552 | 0.758 | 0.549 | 0.0847 | 8.9520 | 1.007 | 79.36 | 81.71 | 80.03 | -0.004 | 37.9 |  | ✓ |
| `sweep 1, down leg, point 12 (2750 RPM)` | 2749.5 | 0.555 | 0.554 | 0.345 | 0.0619 | 8.9570 | 1.608 | 71.88 | 74.04 | 75.23 | -0.001 | 37.5 |  | ✓ |
| `the silence after` | – | 0.052 | 0.206 | – | 0.0230 | 8.9632 | – | 64.63 | 64.11 | 66.30 | – | – | `room_changed` | ✓ |

### The room

Each microphone's A-weighted level in the silence before the sweeps and in the silence after them, from the WAV files, less the position's offset; the floor is their energy mean, or one silence's level alone, and more than 3 dB between them is a change.

| Microphone | The silence dB(A) | The silence after dB(A) | Change (dB) | Floor dB(A) | Changed |
|---|---:|---:|---:|---:|---|
| top | 69.40 | 64.63 | -4.78 | 67.64 | **yes** |
| plane | 68.37 | 64.11 | -4.26 | 66.74 | **yes** |
| bottom | 68.92 | 66.30 | -2.62 | 67.81 | no |

### The room's air

Each room sensor's reading made the room's by the board over the run, beside the room's, which the experiments take: its own plus the offset config.json says it used -- `calibration.room_temperature_offset_c` the SHT45's, `calibration.bmp280_temperature_offset_c` the BMP280's, `calibration.aht20_temperature_offset_c` the AHT20's -- each the mean, and the range, of its windows' means in points.csv, as the board wrote them: nothing is added here. Above the room's, the part's made the room's less the room's, the mean over the windows that have both and whose room's temperature another part gave, the BMP280 never set against itself: near 0 where its offset agrees with the room's part's, the SHT45's while it answers, and the part's own warmth where its offset is still 0. Of its 30 windows, the room's temperature was the SHT45's in 30.

| Sensor | Its own (°C) | Its offset (°C) | Made the room's (°C) | Its range (°C) | Above the room's (°C) | Humidity made the room's (%) | Above the room's (%) | Windows |
|---|---:|---|---:|---|---:|---:|---:|---:|
| Room, as the experiments take it | – | – | 26.85 | 26.68 to 27.02 | – | 59.02 | – | 30 |
| SHT45 | 29.85 | -3 | 26.85 | 26.68 to 27.02 | 0.00 | 59.02 | 0.00 | 30 |
| BMP280 | 29.17 | -3 | 26.17 | 25.98 to 26.35 | -0.68 | – | – | 30 |
| AHT20 | 28.92 | 0 | 28.92 | 28.73 to 29.09 | 2.06 | 59.13 | 0.11 | 30 |

Each reads the air where it stands: the BMP280 and the AHT20 share one module under the display's stand, the SHT45 stands in its slot beside the perfboard, and the electronics warm each differently, so the three differ and none is the room's. Each part's own accuracy adds a little, typically ±0.1 °C and ±1 % for the SHT45, ±0.3 °C and ±2 % for the AHT20, and ±0.5 °C at 25 °C for the BMP280, whose temperature is its die's, kept to compensate its pressure (their datasheets). A relative humidity belongs to its own part's temperature: the board moves each part's to its own temperature made the room's, so the AHT20's agrees with the room's, the SHT45's, only where its offset brings its temperature to the room's. A reference thermometer in the room set against each part's own gives each offset again, three subtractions from one reading (bring-up, "The room's air").

Each window's air, the means of the BMP280's reads and of the room's temperature and humidity, the SHT45's plus -3 °C, inside it, the pressure with the BMP280's offset from a weather station (`calibration.room_pressure_offset_pa`), and the air's density from them by CIPM-2007 (Picard and others); an input that is missing is replaced alone, standard pressure for the BMP280's, config.json's temperature for the SHT45's and the BMP280's, and 50 % humidity, as the last column says.

| Window | Pressure (hPa) | Temperature (°C) | Humidity (%) | Density (kg/m³) | From |
|---|---:|---:|---:|---:|---|
| `the silence` | 1015.73 | 26.68 | 59.12 | 1.1715 | measured |
| `sweep 1, the zero before` | 1015.71 | 26.70 | 59.08 | 1.1714 | measured |
| `sweep 1, up leg, point 1 (2200 RPM)` | 1015.70 | 26.70 | 59.04 | 1.1713 | measured |
| `sweep 1, up leg, point 2 (3700 RPM)` | 1015.68 | 26.69 | 59.05 | 1.1714 | measured |
| `sweep 1, up leg, point 3 (5200 RPM)` | 1015.68 | 26.70 | 59.05 | 1.1713 | measured |
| `sweep 1, up leg, point 4 (6700 RPM)` | 1015.68 | 26.71 | 59.07 | 1.1713 | measured |
| `sweep 1, up leg, point 5 (8200 RPM)` | 1015.67 | 26.73 | 59.06 | 1.1712 | measured |
| `sweep 1, up leg, point 6 (9700 RPM)` | 1015.66 | 26.75 | 59.03 | 1.1711 | measured |
| `sweep 1, up leg, point 7 (11200 RPM)` | 1015.66 | 26.75 | 59.02 | 1.1711 | measured |
| `sweep 1, up leg, point 8 (12700 RPM)` | 1015.65 | 26.75 | 59.10 | 1.1711 | measured |
| `sweep 1, up leg, point 9 (14200 RPM)` | 1015.65 | 26.77 | 59.20 | 1.1710 | measured |
| `sweep 1, up leg, point 10 (15700 RPM)` | 1015.63 | 26.78 | 59.14 | 1.1709 | measured |
| `sweep 1, up leg, point 11 (17200 RPM)` | 1015.64 | 26.80 | 59.17 | 1.1708 | measured |
| `sweep 1, up leg, point 12 (18700 RPM)` | 1015.63 | 26.81 | 59.49 | 1.1707 | measured |
| `sweep 1, up leg, point 13 (20000 RPM)` | 1015.60 | 26.81 | 59.69 | 1.1706 | measured |
| `sweep 1, the zero at the turn` | 1015.57 | 26.86 | 59.13 | 1.1705 | measured |
| `sweep 1, down leg, point 1 (19250 RPM)` | 1015.54 | 26.89 | 59.00 | 1.1703 | measured |
| `sweep 1, down leg, point 2 (17750 RPM)` | 1015.55 | 26.92 | 59.05 | 1.1702 | measured |
| `sweep 1, down leg, point 3 (16250 RPM)` | 1015.54 | 26.94 | 58.99 | 1.1701 | measured |
| `sweep 1, down leg, point 4 (14750 RPM)` | 1015.54 | 26.97 | 58.91 | 1.1700 | measured |
| `sweep 1, down leg, point 5 (13250 RPM)` | 1015.54 | 26.99 | 60.03 | 1.1697 | measured |
| `sweep 1, down leg, point 6 (11750 RPM)` | 1015.54 | 27.00 | 59.95 | 1.1697 | measured |
| `sweep 1, down leg, point 7 (10250 RPM)` | 1015.54 | 27.02 | 59.19 | 1.1697 | measured |
| `sweep 1, down leg, point 8 (8750 RPM)` | 1015.53 | 27.02 | 58.96 | 1.1697 | measured |
| `sweep 1, down leg, point 9 (7250 RPM)` | 1015.52 | 27.02 | 58.76 | 1.1698 | measured |
| `sweep 1, down leg, point 10 (5750 RPM)` | 1015.52 | 27.02 | 58.76 | 1.1698 | measured |
| `sweep 1, down leg, point 11 (4250 RPM)` | 1015.53 | 27.02 | 58.54 | 1.1698 | measured |
| `sweep 1, down leg, point 12 (2750 RPM)` | 1015.52 | 26.99 | 58.25 | 1.1700 | measured |
| `sweep 1, the zero after` | 1015.52 | 26.95 | 58.00 | 1.1702 | measured |
| `the silence after` | 1015.52 | 26.88 | 57.83 | 1.1705 | measured |

### The zeros

Each zero's cell mean, its drift since the zero before, the armed ESC's idle current and the wake's pressure at rest.

| Zero | Cell mean (counts) | Drift (g) | Idle current (A) | Wake (Pa) | Flags | Check |
|---|---:|---:|---:|---:|---|---|
| `sweep 1, the zero before` | -353914.1 | – | 0.0238 | -0.039 |  | ✓ |
| `sweep 1, the zero at the turn` | -366578.2 | -0.6730 | 0.0234 | -0.041 |  | ✓ |
| `sweep 1, the zero after` | -366965.8 | -0.0206 | 0.0234 | -0.044 | `zero_drift` | ✓ |

### Events

| Time | Kind | Client | Text |
|---|---|---|---|
| 14:32:40 | `reply` | `usb` | `check level=warning code=weighed_mass text=the weighed mass, -1.68 g, is under -0.5 g: a lead caught, or a stale calibration` |
| 14:32:40 | `event` |  | `event time_us=26225275 kind=start text=baseline base061: 1 sweep of 13 points up and 12 down, dwell 10 s` |
| 14:32:40 | `note` | `usb` | `experiment note text=motor%20alone,%20holder%20off,%20the%20cell%20re-zeroed%20(empty_counts%20-166090):%20firmware%200.6.1's%20reference%20for%20the%20two-core%20test` |
| 14:32:40 | `event` |  | `event time_us=26519283 kind=silence text=the silence, 10 s` |
| 14:32:51 | `event` |  | `event time_us=36938068 kind=sweep text=sweep 1 of 1` |
| 14:33:46 | `warning` |  | `warning time_us=91843213 code=card_slow text=experiments/2026-12-22_1432_base061/audio/sweep1_up_03_plane.wav took 580 ms to write` |
| 14:33:46 | `warning` |  | `warning time_us=92508583 code=card_slow text=experiments/2026-12-22_1432_base061/audio/sweep1_up_03_top.wav took 656 ms to write` |
| 14:33:47 | `warning` |  | `warning time_us=93093237 code=card_slow text=experiments/2026-12-22_1432_base061/audio/sweep1_up_03_bottom.wav took 576 ms to write` |
| 14:34:00 | `warning` |  | `warning time_us=105904746 code=card_slow text=experiments/2026-12-22_1432_base061/audio/sweep1_up_04_plane.wav took 640 ms to write` |
| 14:34:00 | `warning` |  | `warning time_us=106512906 code=card_slow text=experiments/2026-12-22_1432_base061/audio/sweep1_up_04_top.wav took 599 ms to write` |
| 14:34:01 | `warning` |  | `warning time_us=107170662 code=card_slow text=experiments/2026-12-22_1432_base061/audio/sweep1_up_04_bottom.wav took 646 ms to write` |
| 14:34:14 | `warning` |  | `warning time_us=119843323 code=card_slow text=experiments/2026-12-22_1432_base061/audio/sweep1_up_05_plane.wav took 629 ms to write` |
| 14:35:37 | `warning` |  | `warning time_us=203598610 code=card_slow text=experiments/2026-12-22_1432_base061/audio/sweep1_up_11_plane.wav took 659 ms to write` |
| 14:35:38 | `warning` |  | `warning time_us=204193026 code=card_slow text=experiments/2026-12-22_1432_base061/audio/sweep1_up_11_top.wav took 588 ms to write` |
| 14:35:39 | `warning` |  | `warning time_us=204880919 code=card_slow text=experiments/2026-12-22_1432_base061/audio/sweep1_up_11_bottom.wav took 678 ms to write` |
| 14:35:51 | `warning` |  | `warning time_us=217552298 code=card_slow text=experiments/2026-12-22_1432_base061/audio/sweep1_up_12_plane.wav took 573 ms to write` |
| 14:36:04 | `event` |  | `event time_us=230698251 kind=turn text=sweep 1 of 1: the up leg ends at 20000 RPM` |
| 14:37:53 | `warning` |  | `warning time_us=339474528 code=card_slow text=experiments/2026-12-22_1432_base061/audio/sweep1_down_05_bottom.wav took 675 ms to write` |
| 14:38:07 | `warning` |  | `warning time_us=353415855 code=card_slow text=experiments/2026-12-22_1432_base061/audio/sweep1_down_06_plane.wav took 611 ms to write` |
| 14:38:08 | `warning` |  | `warning time_us=354092826 code=card_slow text=experiments/2026-12-22_1432_base061/audio/sweep1_down_06_top.wav took 664 ms to write` |
| 14:38:08 | `warning` |  | `warning time_us=354728858 code=card_slow text=experiments/2026-12-22_1432_base061/audio/sweep1_down_06_bottom.wav took 628 ms to write` |
| 14:39:44 | `event` |  | `event time_us=449971283 kind=zero_drift text=sweep 1 of 1: the zeros are more than 0.1 g apart` |
| 14:39:47 | `event` |  | `event time_us=453311275 kind=silence text=the silence after the sweeps, 10 s` |
| 14:39:57 | `warning` |  | `warning time_us=463669197 code=room_changed text=the room changed between the silence and the silence after: the top microphone 4.8 dB quieter, 69.4 to 64.6 dB(A), the plane microphone 4.3 dB quieter, 68.4 to 64.1 dB(A); equipment started or stopped nearby? The room's floor, their energy mean, held at neither end` |
| 14:39:57 | `event` |  | `event time_us=463658239 kind=done text=done: 1 sweep; the room's floor, the energy mean of the two silences: top 67.6, plane 66.7, bottom 67.8 dB(A), the two more than 3 dB apart at the top and plane microphones` |
| 14:39:58 | `warning` |  | `warning time_us=464784756 code=card_slow text=experiments/2026-12-22_1432_base061/audio/silence_after_top.wav took 672 ms to write` |
| 14:39:59 | `warning` |  | `warning time_us=465384690 code=card_slow text=experiments/2026-12-22_1432_base061/audio/silence_after_bottom.wav took 595 ms to write` |
| 14:39:59 | `event` |  | `event time_us=465769043 kind=report text=2026-12-22_1432_base061: results.json written, 25 dwells, in 159 ms; the card's thread kept 8780 bytes of its stack; begun with 168 KB of internal RAM free, 129 KB of it DMA-capable, 72 KB in one piece` |

---

The check: a mean agrees within 0.01 % or 0.001 of its unit near zero, widened by half the last digit points.csv printed; a level within 0.01 dB (`doc/analysis.md`, "The analyzer"). points.csv's thrust, idle draw and wake are held against the zero they agree with, as each experiment's section says: the last zero before each window (the engine's decision D2), as the board writes them, where both rules or neither agree, or the zero line, straight between the zeros either side; the charts draw the zero line. Levels through the board's A-weighting, its filter given the file's first half second, turned about a quadratic fitted to its first millisecond, as the history no file holds. A window is worked out only from its own boot's lines, all of them there; one that cannot be is named as not checked, and leaves the check partly done, never trusted. The board's results.json, where a folder holds one, is held to the analyzer's own functions fed the numbers points.csv printed: a number within half a unit in the sixth significant digit it printed. g/W is thrust over the power less the ESC's idle draw, both from the zero line. This first cut sets each settled point against its base at equal speed, thrust and electrical power, its levels, one-third-octave bands, level above 18 kHz and tones, with verdicts that join loudness and efficiency; it gives each settled point's spectra, the loudest point's spectra and tones against the base's dwell at equal speed and the noise across the run in 1/24-octave bands; it leaves out the 95 % intervals, the orders and the synchronous average, the cepstrum, the targets (`--thrust`, `--power`), the Pareto view, the backgrounds' corrections and the psychoacoustics of `doc/analysis.md`.
