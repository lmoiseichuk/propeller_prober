# Propeller analysis

propeller_prober's analyzer 0.21.0, a first cut, made 2026-12-31T19:11:18-05:00: 8 experiment(s) and 0 loose recording(s) from `propellers/standard_3fins_100mm_data`, `propellers/standard_3fins_100mm_12V_data`, `propellers/q_tip_3fins_100mm_data`, `propellers/scimitar_3fins_100mm_data`, `propellers/serrated_3fins_100mm_data`, `propellers/toroidal_3fins_100mm_data`, `propellers/toroidal_4fins_110mm_data`, `propellers/base_data`.

## In short

The 7 runs with a propeller at the same thrust, the least power at 10 g first: the electrical power each needs, V × I at the ESC, and its A-weighted level, the microphones' energy mean. A dash: the run has no settled points either side of that thrust, so a short run is compared as far as it went and the others go on. *Legs apart* is the most a run's down leg differs from its own up leg at the same thrust: a smaller difference between two runs says little. The least power of each column is in bold; the levels are not ranked, for that reason.

| Run | Thrust, settled (g) | W at 10 g | W at 20 g | W at 30 g | Legs apart, at most (W) | dB(A) at 10 g | dB(A) at 20 g | dB(A) at 30 g | Legs apart, at most (dB(A)) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `q_tip_3fins_100mm, 100 mm, 14.9 V` | 1.9 to 35.2 | **2.4** | **4.8** | **7.7** | 0.1 | 82.1 | 88.3 | 92.8 | 1.5 |
| `scimitar_3fins_100mm, 100 mm, 14.9 V` | 1.3 to 30.0 | **2.4** | 5.0 | 7.8 | 0.2 | 82.3 | 88.6 | 92.8 | 0.6 |
| `serrated, 100 mm, 14.9 V (serrated_3fins_100mm)` | 1.4 to 34.5 | 2.5 | 5.3 | 8.6 | 0.1 | 82.8 | 88.7 | 92.4 | 1.5 |
| `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` | 1.8 to 35.8 | 3.6 | 8.7 | 15.6 | 0.6 | 84.2 | 88.6 | 92.1 | 1.0 |
| `standard, 100 mm, 11.9 V (usual_propeller)` | 2.3 to 37.0 | 3.6 | 8.5 | 15.6 | 0.5 | 82.2 | 87.6 | 91.8 | 3.1 |
| `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | 7.4 to 14.5 | 6.5 | – | – | 0.1 | 78.0 | – | – | 5.4 |
| `toroidal_4fins_110mm, 110 mm, 8.9 V` | 1.8 to 12.0 | 7.4 | – | – | 1.9 | 78.2 | – | – | 4.7 |

**What stands out:**

- At 10 g the least power is 2.4 W, `q_tip_3fins_100mm` and `scimitar_3fins_100mm`, and the most 7.4 W, `toroidal_4fins_110mm`.
- At 30 g the least power is 7.7 W, `q_tip_3fins_100mm`, and the most 15.6 W, `standard_3fins_100mm` and `standard`.
- The levels: at 10 g from 78.0 to 84.2 dB(A), those runs' own legs up to 5.4 dB apart; at 20 g from 87.6 to 88.7 dB(A), those runs' own legs up to 3.1 dB apart; at 30 g from 91.8 to 92.8 dB(A), those runs' own legs up to 3.1 dB apart. At 20 g and 30 g no propeller is shown to be quieter than another.
- The down leg's level is 3 dB or more from the up leg's at the same thrust: `standard` 3.1 dB quieter at 7.0 g, `toroidal_3fins_100mm` 5.4 dB quieter at 11.0 g and `toroidal_4fins_110mm` 4.7 dB quieter at 10.0 g. Such a run's level at a thrust depends on the leg it is from.
- Compared only as far as they settled: `toroidal_3fins_100mm` 14.5 g and `toroidal_4fins_110mm` 12.0 g.
- The throttle's ceiling held these at their top, with this much of the supply's voltage on the motor: `standard_3fins_100mm` 6.1 V, `standard` 6.2 V, `q_tip_3fins_100mm` 4.3 V, `scimitar_3fins_100mm` 4.3 V, `serrated` 4.3 V, `toroidal_3fins_100mm` 5.4 V and `toroidal_4fins_110mm` 4.3 V. The stand sets it from the sweep's `top_rpm`: a higher one gives the motor more, where its current and the propeller's strength allow it.
- The stand's weighing is far from the declared mass in 6 of 7 runs, by up to 13.6 g: `standard`, `q_tip_3fins_100mm`, `scimitar_3fins_100mm`, `serrated`, `toroidal_3fins_100mm` and `toroidal_4fins_110mm`. The thrust is counted from each run's own zeros, so the shift itself is not in it; a scale that has changed would be: check the cell with a known mass.

## The runs

Each run as the legends and tables below name it: its propeller and diameter, from config.json, its supply where the runs' differ, and its name; the mass the propeller was declared with and the stand's weighing of it; the supply's voltage kept at Start; its dwells settled of those recorded, and the dwells its sweep planned; the highest speed a dwell reached, with its thrust and power, "not settled" where that dwell did not; what ended each up leg's climb; and the operator's notes, as typed.

| Run | Experiment | Propeller | Diameter (mm) | Mass (g) | Weighed (g) | Blades | Material | Supply (V) | Firmware | Settled | Top reached | What ended the climb | Notes |
|---|---|---|---:|---:|---|---:|---|---:|---|---|---|---|---|
| `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` | [`2026-12-21_1901_std3f100`](#2026-12-21_1901_std3f100) | `standard_3fins_100mm` | 100 | 1.2 | 1.276 | 3 | `PLA` | 9.13 | `0.1.3671f96` | 12 of 13 (17 planned) | 10,787 RPM, 38.4 g, 22.6 W, not settled | the soft power limit reached at 11,200 RPM | – |
| `standard, 100 mm, 11.9 V (usual_propeller)` | [`2026-12-23_1506_usual_propeller`](#2026-12-23_1506_usual_propeller) | `standard` | 100 | 1.6 | -0.164, 1.8 g under the declared | 3 | `PLA` | 11.88 | `0.8.32d6d73` | 12 of 15 (18 planned) | 10,898 RPM, 40.5 g, 24.5 W, not settled | two points in a row unsettled, the last at 12,700 RPM | – |
| `q_tip_3fins_100mm, 100 mm, 14.9 V` | [`2026-12-26_1119_q_tip_3fins_100mm`](#2026-12-26_1119_q_tip_3fins_100mm) |  | 100 | 3.4 | -8.613, 12.0 g under the declared | 3 | `PLA` | 14.88 | `0.8.32d6d73` | 9 of 12 (12 planned) | 8,934 RPM, 41.5 g, 11.5 W, not settled | two points in a row unsettled, the last at 10,000 RPM | – |
| `scimitar_3fins_100mm, 100 mm, 14.9 V` | [`2026-12-26_1106_scimitar_3fins_100mm`](#2026-12-26_1106_scimitar_3fins_100mm) |  | 100 | 3 | -10.636, 13.6 g under the declared | 3 | `PLA` | 14.88 | `0.8.32d6d73` | 9 of 12 (12 planned) | 9,265 RPM, 37.8 g, 10.7 W, not settled | two points in a row unsettled, the last at 10,000 RPM | – |
| `serrated, 100 mm, 14.9 V (serrated_3fins_100mm)` | [`2026-12-26_1127_serrated_3fins_100mm`](#2026-12-26_1127_serrated_3fins_100mm) | `serrated` | 100 | 3.3 | -8.782, 12.1 g under the declared | 3 | `PLA` | 14.88 | `0.8.32d6d73` | 10 of 12 (12 planned) | 9,293 RPM, 35.3 g, 10.6 W, not settled | two points in a row unsettled, the last at 10,000 RPM | – |
| `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | [`2026-12-22_0948_tor3f110`](#2026-12-22_0948_tor3f110) | `toroidal_3fins_100mm` | 110 | 6 | 12.995, 7.0 g over the declared | 3 | `PLA` | 14.95 | `0.4.2672130` | 3 of 7 (13 planned) | 6,187 RPM, 20.2 g, 29.1 W, not settled | two points in a row unsettled, the last at 8,200 RPM | `15 V from a 100 W charger; started at 3,700 RPM with motor.lowest_steady_rpm 2,700: 136 at 9 V did not start this propeller` |
| `toroidal_4fins_110mm, 110 mm, 8.9 V` | [`2026-12-26_1030_toroidal_4fins_110mm`](#2026-12-26_1030_toroidal_4fins_110mm) |  | 110 | 6.9 | 4.156, 2.7 g under the declared | 4 | `PLA` | 8.89 | `0.8.32d6d73` | 5 of 9 (12 planned) | 5,520 RPM, 15.8 g, 17.0 W, not settled | two points in a row unsettled, the last at 8,000 RPM | – |
| `the motor alone, 9.0 V (base080)` | [`2026-12-22_2038_base080`](#2026-12-22_2038_base080) | none | – | – | nothing mounted: the cell read -1.312 g | – | – | 8.96 | `0.8.32d6d73` | 25 of 25 (25 planned) | 20,001 RPM, 0.5 g, 3.1 W | its planned top, 20,000 RPM | – |

## Experiments

| Experiment | Run | Kind | Dry run | State | The board's numbers | Its results.json | Files | The room | Base |
|---|---|---|---|---|---|---|---|---|---|
| [`2026-12-21_1901_std3f100`](#2026-12-21_1901_std3f100) | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` | `propeller` | no | `done` | ✓ trusted | ✓ agrees | ✓ | changed: top -3.5 dB, plane -3.3 dB, bottom -3.1 dB | `the motor alone, 9.0 V (base080)`, `2026-12-22_2038_base080` (here) |
| [`2026-12-23_1506_usual_propeller`](#2026-12-23_1506_usual_propeller) | `standard, 100 mm, 11.9 V (usual_propeller)` | `propeller` | no | `done` | ✗ 1 disagree | ✓ agrees | ✓ | changed: bottom +3.1 dB | `the motor alone, 9.0 V (base080)`, `2026-12-22_2038_base080` (here); ✗ its supply 8.96 V, this run's 11.88 V |
| [`2026-12-26_1119_q_tip_3fins_100mm`](#2026-12-26_1119_q_tip_3fins_100mm) | `q_tip_3fins_100mm, 100 mm, 14.9 V` | `propeller` | no | `done` | ✓ trusted | ✓ agrees | ✓ | steady | `the motor alone, 9.0 V (base080)`, `2026-12-22_2038_base080` (here); ✗ its supply 8.96 V, this run's 14.88 V |
| [`2026-12-26_1106_scimitar_3fins_100mm`](#2026-12-26_1106_scimitar_3fins_100mm) | `scimitar_3fins_100mm, 100 mm, 14.9 V` | `propeller` | no | `done` | ✗ 2 disagree | ✓ agrees | ✓ | steady | `the motor alone, 9.0 V (base080)`, `2026-12-22_2038_base080` (here); ✗ its supply 8.96 V, this run's 14.88 V |
| [`2026-12-26_1127_serrated_3fins_100mm`](#2026-12-26_1127_serrated_3fins_100mm) | `serrated, 100 mm, 14.9 V (serrated_3fins_100mm)` | `propeller` | no | `done` | ✗ 1 disagree | ✓ agrees | ✓ | steady | `the motor alone, 9.0 V (base080)`, `2026-12-22_2038_base080` (here); ✗ its supply 8.96 V, this run's 14.88 V |
| [`2026-12-22_0948_tor3f110`](#2026-12-22_0948_tor3f110) | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `propeller` | no | `done` | ✓ trusted | ✓ agrees | ✓ | steady | `the motor alone, 9.0 V (base080)`, `2026-12-22_2038_base080` (here); ✗ its supply 8.96 V, this run's 14.95 V |
| [`2026-12-26_1030_toroidal_4fins_110mm`](#2026-12-26_1030_toroidal_4fins_110mm) | `toroidal_4fins_110mm, 110 mm, 8.9 V` | `propeller` | no | `done` | ✓ trusted | ✓ agrees | ✓ | steady | `the motor alone, 9.0 V (base080)`, `2026-12-22_2038_base080` (here) |
| [`2026-12-22_2038_base080`](#2026-12-22_2038_base080) | `the motor alone, 9.0 V (base080)` | `baseline` | no | `done` | ✓ trusted | ✓ agrees | ✓ | steady |  |

## The experiments together

Every experiment with levels that turned, named as the table of the runs names it, its settled points, each the mean of its dwells, joined in the order of their target speeds, in its series colour in the order of the experiments table, its up leg a solid line with filled marks and its down leg dashed with open ones, so that a leg's offset is not read as the speed's; a dwell that did not settle, unsettled or aborted, a × of its colour off both lines; a baseline a thin grey line, its down leg dashed, its points against thrust a column near 0 g, the cell's noise, as a baseline makes no thrust; the levels the microphones' energy mean over the top, plane and bottom microphones, which every one has.

**The A-weighted level against thrust.** 8 experiments, each settled point's A-weighted level the mean in dB of its dwells', each dwell's the energy mean of its levels at the top, plane and bottom microphones, in dB SPL less each position's offset, against its mean thrust from the zero line over the dwells that have both.

![The A-weighted level against thrust](charts/together_01_level_against_thrust.svg)

**The A-weighted level against electrical power.** 8 experiments, each settled point's A-weighted level the mean in dB of its dwells', each dwell's the energy mean of its levels at the top, plane and bottom microphones, in dB SPL less each position's offset, against its mean electrical power, V × I at the ESC, over the dwells that have both.

![The A-weighted level against electrical power](charts/together_02_level_against_power.svg)

**Thrust per watt against thrust.** 8 experiments, each settled point's thrust per watt, the zero line's thrust over its electrical power less the ESC's idle draw, the mean of its dwells', against its mean thrust from the zero line over the dwells that have both.

![Thrust per watt against thrust](charts/together_03_grams_per_watt_against_thrust.svg)

**The level above 18 kHz against thrust.** 8 experiments, each settled point's level above 18 kHz, above most adults' hearing, unweighted, from 18 kHz to the file's Nyquist frequency, the mean in dB of its dwells', each dwell's the energy mean of its levels at the top, plane and bottom microphones, in dB SPL less each position's offset, against its mean thrust from the zero line over the dwells that have both. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response.

![The level above 18 kHz against thrust](charts/together_04_above_18khz_against_thrust.svg)

**The wake.** The wake probe's reading at its mouth, less its zero line and × 966 ÷ p, of every experiment that turned with the probe in place: against speed, against thrust and each propeller's local loading's ratio against thrust. **Their diameters differ**, 100 and 110 mm, each named in the legends: the mouth samples another ring of each, so they are not like for like.

**The wake against speed.** 8 experiments, each settled point's wake, the mean of its dwells', against its measured speed; a baseline's the motor's own, drawn over the propellers' speeds alone.

![The wake against speed](charts/together_05_wake_against_speed.svg)

**The wake against thrust.** 8 experiments, each settled point's wake, the mean of its dwells', against its thrust from the zero line: at equal thrust, a higher wake is a ring more loaded; a baseline's column near 0 g, the cell's noise, as it makes no thrust.

![The wake against thrust](charts/together_06_wake_against_thrust.svg)

**The local loading against thrust.** 7 experiments, each settled point's ratio, its wakes summed over its average loadings T ÷ (π D² ÷ 4) summed, against its thrust from the zero line; the dotted line is the average, 1.

![The local loading against thrust](charts/together_07_local_loading_against_thrust.svg)

**The vibration against thrust.** 7 propellers, each axis's RMS in mg against the thrust from the zero line, a panel each, on a logarithmic scale, so that runs a factor of ten apart both read; the legs apart, a dwell that did not settle a ×, a value whose dwell reached the sensor's rail, ±16 g, its full scale, marked with an open triangle, a lower bound. At equal thrust, the shaking each propeller costs the stand for the same work.

![The vibration against thrust](charts/together_08_vibration_against_thrust.svg)

## Every run against the base

The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), the motor alone with nothing on its shaft, and the 7 runs set against it, each named as the table of the runs names it: `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)`, `standard, 100 mm, 11.9 V (usual_propeller)`, `q_tip_3fins_100mm, 100 mm, 14.9 V`, `scimitar_3fins_100mm, 100 mm, 14.9 V`, `serrated, 100 mm, 14.9 V (serrated_3fins_100mm)`, `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` and `toroidal_4fins_110mm, 110 mm, 8.9 V`. No run is set against another: the base alone is the reference, and to set one run against another, make that one the base (`--base`) and analyse the two. Each run's settled points are drawn against the base's at equal speed: the base's value at a point's speed interpolated between its two settled points nearest in speed, or its end point's own where the speed lies within 1 % past it, the same target measured again, never extrapolated, so a point outside the base's range has no delta. Each run in its colour, its up leg a solid line with filled marks and its down leg dashed with open ones, so that a leg's offset is not read as the speed's; a dwell that did not settle, unsettled or aborted, a × of its colour off both lines, its delta taken the same way; the base a thin grey line, its down leg dashed, drawn over the speeds the runs span alone.

**Nothing here is at equal thrust:** the motor alone makes none, so every delta is at equal speed. The tables of each run at equal thrust, last, give each propeller's own power, g/W and level at the thrusts all reach, side by side; for one propeller's power and sound at another's thrusts, as deltas, make that one the base.

**The supplies differ**, by more than 10 %: `standard, 100 mm, 11.9 V (usual_propeller)` ran at 11.88 V, the base at 8.96 V; `q_tip_3fins_100mm, 100 mm, 14.9 V` ran at 14.88 V, the base at 8.96 V; `scimitar_3fins_100mm, 100 mm, 14.9 V` ran at 14.88 V, the base at 8.96 V; `serrated, 100 mm, 14.9 V (serrated_3fins_100mm)` ran at 14.88 V, the base at 8.96 V; `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` ran at 14.95 V, the base at 8.96 V. Each such run's deltas set its drive against the base's at another voltage, whose own losses and noise at the run's voltage were not measured.

No speed was measured settled on both legs by `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)`, `standard, 100 mm, 11.9 V (usual_propeller)`, `q_tip_3fins_100mm, 100 mm, 14.9 V`, `scimitar_3fins_100mm, 100 mm, 14.9 V`, `serrated, 100 mm, 14.9 V (serrated_3fins_100mm)`, `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` and `toroidal_4fins_110mm, 110 mm, 8.9 V`: there a leg's offset cannot be told from the speed's own effect, and each point is one leg's.

The zero moved by more than 0.1 g between its readings in `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)`, `standard, 100 mm, 11.9 V (usual_propeller)`, `q_tip_3fins_100mm, 100 mm, 14.9 V`, `scimitar_3fins_100mm, 100 mm, 14.9 V`, `serrated, 100 mm, 14.9 V (serrated_3fins_100mm)`, `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)`, `toroidal_4fins_110mm, 110 mm, 8.9 V` and the base, `the motor alone, 9.0 V (base080)`: the tables give each such thrust, and each value made from it, with the range its zeros allow, a delta with both runs' ranges.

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

| Base's point (RPM) | Its leg | Speed (RPM) | Base | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` | `standard, 100 mm, 11.9 V (usual_propeller)` | `q_tip_3fins_100mm, 100 mm, 14.9 V` | `scimitar_3fins_100mm, 100 mm, 14.9 V` | `serrated, 100 mm, 14.9 V (serrated_3fins_100mm)` | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `toroidal_4fins_110mm, 110 mm, 8.9 V` |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | up | 2,200 | 0.9 (0.5 to 0.9) | 1.8 (1.2 to 1.9) ↑ | 2.3 (2.1 to 2.3) ↑ | 1.9 (0.7 to 2.0) ↑ | 1.3 (0.2 to 1.4) ↑ | 1.4 (0.8 to 1.4) ↑ | – | 2.0 (1.8 to 2.1) ↕ |
| 2750 | down | 2,750 | 0.48 | 3.6 (2.7 to 3.7) ↕ | 3.2 (2.9 to 3.2) ↕ | 3.5 (2.9 to 3.6) ↕ | 2.8 (2.2 to 2.9) ↕ | 2.5 (2.2 to 2.6) ↕ | – | 2.56 (2.54 to 2.69) ↓ |
| 3700 | up | 3,699 | 0.8 (0.5 to 0.9) | 4.0 (3.4 to 4.1) ↑ | 4.7 (4.4 to 4.7) ↑ | 6.6 (5.5 to 6.8) ↑ | 5.6 (4.6 to 5.9) ↑ | 5.0 (4.5 to 5.1) ↑ | 7.4 (6.1 to 7.7) ↑ | 6.0 (5.9 to 6.1) ↕ |
| 4250 | down | 4,250 | 0.48 | 6.7 (5.9 to 6.9) ↕ | 6.4 (6.2 to 6.4) ↕ | 8.8 (8.3 to 9.0) ↕ | 7.9 (7.3 to 8.0) ↕ | 7.1 (6.7 to 7.1) ↕ | 10.1 (9.4 to 10.2) ↕ | 10.00 (9.96 to 10.11) ↓ |
| 5200 | up | 5,199 | 0.8 (0.5 to 0.9) | 8.4 (7.9 to 8.6) ↑ | 8.9 (8.7 to 8.9) ↑ | 13.8 (12.9 to 14.2) ↑ | 11.9 (11.0 to 12.3) ↑ | 11.1 (10.6 to 11.2) ↑ | 14.5 (13.4 to 14.9) ↑ | – |
| 5750 | down | 5,750 | 0.49 | 10.9 (10.2 to 11.3) ↕ | 11.3 (11.1 to 11.4) ↕ | 17.0 (16.6 to 17.2) ↕ | 14.9 (14.4 to 15.1) ↕ | 13.9 (13.6 to 14.0) ↕ | – | – |
| 6700 | up | 6,700 | 0.8 (0.5 to 0.9) | 14.6 (14.2 to 14.9) ↑ | 14.8 (14.7 to 14.9) ↑ | 23.4 (22.6 to 23.9) ↑ | 20.0 (19.3 to 20.5) ↑ | 18.8 (18.5 to 19.1) ↑ | – | – |
| 7250 | down | 7,250 | 0.50 | 17.1 (16.6 to 17.6) ↕ | 17.9 (17.8 to 18.0) ↕ | 27.4 (27.0 to 27.7) ↕ | 23.6 (23.1 to 23.9) ↕ | 22.0 (21.8 to 22.2) ↕ | – | – |
| 8200 | up | 8,199 | 0.8 (0.5 to 0.9) | 21.9 (21.5 to 22.2) ↑ | 22.4 (22.2 to 22.5) ↑ | 35.2 (34.5 to 35.8) ↑ | 30.0 (29.4 to 30.6) ↑ | 28.0 (27.7 to 28.3) ↑ | – | – |
| 8750 | down | 8,749 | 0.43 | 25.3 (24.9 to 26.0) ↕ | 25.8 (25.7 to 26.0) ↕ | – | – | 31.5 (31.4 to 31.8) ↕ | – | – |
| 9700 | up | 9,699 | 0.5 (0.3 to 0.6) | 30.7 (30.4 to 31.1) ↑ | 31.6 (31.5 to 31.7) ↑ | – | – | – | – | – |
| 10250 | down | 10,250 | 0.40 | 34.4 (34.2 to 35.3) ↕ | 35.6 (35.5 to 35.7) ↕ | – | – | – | – | – |

**Δ electrical power at the base's speeds (W).** Each run's electrical power less the base's, the base's own beside it.

| Base's point (RPM) | Its leg | Speed (RPM) | Base | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` | `standard, 100 mm, 11.9 V (usual_propeller)` | `q_tip_3fins_100mm, 100 mm, 14.9 V` | `scimitar_3fins_100mm, 100 mm, 14.9 V` | `serrated, 100 mm, 14.9 V (serrated_3fins_100mm)` | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `toroidal_4fins_110mm, 110 mm, 8.9 V` |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | up | 2,200 | 0.52 | +0.14 ↑ | +0.29 ↑ | +0.41 ↑ | +0.38 ↑ | +0.34 ↑ | – | +0.75 ↕ |
| 2750 | down | 2,750 | 0.55 | +0.35 ↕ | +0.48 ↕ | +0.64 ↕ | +0.59 ↕ | +0.52 ↕ | – | +1.53 ↓ |
| 3700 | up | 3,699 | 0.72 | +0.69 ↑ | +0.92 ↑ | +0.97 ↑ | +0.88 ↑ | +0.87 ↑ | +3.42 ↑ | +3.98 ↕ |
| 4250 | down | 4,250 | 0.75 | +1.15 ↕ | +1.29 ↕ | +1.42 ↕ | +1.27 ↕ | +1.20 ↕ | +5.85 ↕ | +6.67 ↓ |
| 5200 | up | 5,199 | 0.93 | +1.99 ↑ | +2.26 ↑ | +2.16 ↑ | +1.96 ↑ | +1.86 ↑ | +9.99 ↑ | – |
| 5750 | down | 5,750 | 0.98 | +3.04 ↕ | +3.03 ↕ | +2.97 ↕ | +2.59 ↕ | +2.56 ↕ | – | – |
| 6700 | up | 6,700 | 1.19 | +4.63 ↑ | +4.77 ↑ | +4.46 ↑ | +3.84 ↑ | +3.80 ↑ | – | – |
| 7250 | down | 7,250 | 1.20 | +5.83 ↕ | +6.17 ↕ | +5.66 ↕ | +4.78 ↕ | +4.71 ↕ | – | – |
| 8200 | up | 8,199 | 1.45 | +8.41 ↑ | +8.80 ↑ | +7.78 ↑ | +6.36 ↑ | +6.36 ↑ | – | – |
| 8750 | down | 8,749 | 1.41 | +10.55 ↕ | +11.17 ↕ | – | – | +7.81 ↕ | – | – |
| 9700 | up | 9,699 | 1.68 | +14.43 ↑ | +15.10 ↑ | – | – | – | – | – |
| 10250 | down | 10,250 | 1.63 | +17.59 ↕ | +18.66 ↕ | – | – | – | – | – |

**Δ power less idle at the base's speeds (W).** Each run's power less the ESC's idle draw, less the base's, the base's own beside it.

| Base's point (RPM) | Its leg | Speed (RPM) | Base | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` | `standard, 100 mm, 11.9 V (usual_propeller)` | `q_tip_3fins_100mm, 100 mm, 14.9 V` | `scimitar_3fins_100mm, 100 mm, 14.9 V` | `serrated, 100 mm, 14.9 V (serrated_3fins_100mm)` | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `toroidal_4fins_110mm, 110 mm, 8.9 V` |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | up | 2,200 | 0.31 | +0.13 ↑ | +0.20 ↑ | +0.24 ↑ | +0.21 ↑ | +0.17 ↑ | – | +0.74 ↕ |
| 2750 | down | 2,750 | 0.34 | +0.34 ↕ | +0.39 ↕ | +0.47 ↕ | +0.42 ↕ | +0.34 ↕ | – | +1.52 ↓ |
| 3700 | up | 3,699 | 0.51 | +0.68 ↑ | +0.83 ↑ | +0.80 ↑ | +0.72 ↑ | +0.70 ↑ | +3.28 ↑ | +3.97 ↕ |
| 4250 | down | 4,250 | 0.54 | +1.14 ↕ | +1.21 ↕ | +1.24 ↕ | +1.09 ↕ | +1.02 ↕ | +5.71 ↕ | +6.66 ↓ |
| 5200 | up | 5,199 | 0.72 | +1.98 ↑ | +2.18 ↑ | +1.98 ↑ | +1.78 ↑ | +1.69 ↑ | +9.85 ↑ | – |
| 5750 | down | 5,750 | 0.77 | +3.03 ↕ | +2.94 ↕ | +2.79 ↕ | +2.41 ↕ | +2.37 ↕ | – | – |
| 6700 | up | 6,700 | 0.98 | +4.62 ↑ | +4.68 ↑ | +4.29 ↑ | +3.66 ↑ | +3.63 ↑ | – | – |
| 7250 | down | 7,250 | 0.99 | +5.82 ↕ | +6.08 ↕ | +5.48 ↕ | +4.59 ↕ | +4.53 ↕ | – | – |
| 8200 | up | 8,199 | 1.24 | +8.40 ↑ | +8.71 ↑ | +7.60 ↑ | +6.18 ↑ | +6.18 ↑ | – | – |
| 8750 | down | 8,749 | 1.20 | +10.53 ↕ | +11.08 ↕ | – | – | +7.62 ↕ | – | – |
| 9700 | up | 9,699 | 1.47 | +14.42 ↑ | +15.02 ↑ | – | – | – | – | – |
| 10250 | down | 10,250 | 1.42 | +17.58 ↕ | +18.58 ↕ | – | – | – | – | – |

**The propeller's own thrust per watt at the base's speeds (g/W).** Each run's thrust over its power less idle less the base's, with the thrust's range by its zeros: the propeller's share of the power, with the drive's extra losses under its load; the base's column its power less idle, in W.

| Base's point (RPM) | Its leg | Speed (RPM) | Base | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` | `standard, 100 mm, 11.9 V (usual_propeller)` | `q_tip_3fins_100mm, 100 mm, 14.9 V` | `scimitar_3fins_100mm, 100 mm, 14.9 V` | `serrated, 100 mm, 14.9 V (serrated_3fins_100mm)` | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `toroidal_4fins_110mm, 110 mm, 8.9 V` |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | up | 2,200 | 0.31 | 14 (9 to 14) ↑ | 11.5 (10.2 to 11.6) ↑ | 8 (3 to 8) ↑ | 6 (1 to 7) ↑ | 8 (4 to 8) ↑ | – | 2.7 (2.4 to 2.8) ↕ |
| 2750 | down | 2,750 | 0.34 | 10 (8 to 11) ↕ | 8.1 (7.5 to 8.1) ↕ | 7.5 (6.1 to 7.6) ↕ | 6.8 (5.2 to 6.9) ↕ | 7.5 (6.4 to 7.6) ↕ | – | 1.69 (1.68 to 1.78) ↓ |
| 3700 | up | 3,699 | 0.51 | 5.8 (5.0 to 6.0) ↑ | 5.6 (5.4 to 5.7) ↑ | 8.2 (6.9 to 8.5) ↑ | 7.8 (6.4 to 8.2) ↑ | 7.2 (6.5 to 7.4) ↑ | 2.3 (1.9 to 2.3) ↑ | 1.52 (1.48 to 1.54) ↕ |
| 4250 | down | 4,250 | 0.54 | 5.9 (5.2 to 6.1) ↕ | 5.3 (5.1 to 5.3) ↕ | 7.1 (6.7 to 7.2) ↕ | 7.2 (6.7 to 7.4) ↕ | 6.9 (6.6 to 7.0) ↕ | 1.76 (1.65 to 1.78) ↕ | 1.50 (1.50 to 1.52) ↓ |
| 5200 | up | 5,199 | 0.72 | 4.2 (4.0 to 4.3) ↑ | 4.07 (3.98 to 4.10) ↑ | 7.0 (6.5 to 7.2) ↑ | 6.7 (6.2 to 6.9) ↑ | 6.6 (6.3 to 6.7) ↑ | 1.47 (1.36 to 1.52) ↑ | – |
| 5750 | down | 5,750 | 0.77 | 3.6 (3.4 to 3.7) ↕ | 3.83 (3.77 to 3.86) ↕ | 6.1 (5.9 to 6.2) ↕ | 6.2 (6.0 to 6.3) ↕ | 5.84 (5.72 to 5.90) ↕ | – | – |
| 6700 | up | 6,700 | 0.98 | 3.17 (3.08 to 3.23) ↑ | 3.17 (3.13 to 3.19) ↑ | 5.5 (5.3 to 5.6) ↑ | 5.5 (5.3 to 5.6) ↑ | 5.19 (5.09 to 5.26) ↑ | – | – |
| 7250 | down | 7,250 | 0.99 | 2.93 (2.85 to 3.03) ↕ | 2.95 (2.93 to 2.97) ↕ | 5.00 (4.93 to 5.05) ↕ | 5.13 (5.04 to 5.19) ↕ | 4.87 (4.82 to 4.91) ↕ | – | – |
| 8200 | up | 8,199 | 1.24 | 2.60 (2.56 to 2.65) ↑ | 2.57 (2.55 to 2.58) ↑ | 4.63 (4.55 to 4.72) ↑ | 4.9 (4.8 to 5.0) ↑ | 4.53 (4.48 to 4.58) ↑ | – | – |
| 8750 | down | 8,749 | 1.20 | 2.40 (2.37 to 2.47) ↕ | 2.33 (2.32 to 2.35) ↕ | – | – | 4.14 (4.12 to 4.17) ↕ | – | – |
| 9700 | up | 9,699 | 1.47 | 2.13 (2.11 to 2.16) ↑ | 2.10 (2.10 to 2.11) ↑ | – | – | – | – | – |
| 10250 | down | 10,250 | 1.42 | 1.96 (1.95 to 2.01) ↕ | 1.92 (1.91 to 1.92) ↕ | – | – | – | – | – |

**Δ A-weighted level at the base's speeds (dB).** Each run's A-weighted level, the microphones' energy mean over the top, plane and bottom microphones, less the base's; the base's column its own, in dB.

| Base's point (RPM) | Its leg | Speed (RPM) | Base | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` | `standard, 100 mm, 11.9 V (usual_propeller)` | `q_tip_3fins_100mm, 100 mm, 14.9 V` | `scimitar_3fins_100mm, 100 mm, 14.9 V` | `serrated, 100 mm, 14.9 V (serrated_3fins_100mm)` | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `toroidal_4fins_110mm, 110 mm, 8.9 V` |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | up | 2,200 | 71.05 | -3.75 ↑ | -2.54 ↑ | +3.45 ↑ | -2.47 ↑ | +2.13 ↑ | – | +0.52 ↕ |
| 2750 | down | 2,750 | 66.58 | +6.20 ↕ | +2.23 ↕ | +8.55 ↕ | +4.98 ↕ | +7.31 ↕ | – | +2.90 ↓ |
| 3700 | up | 3,699 | 76.42 | -1.07 ↑ | -0.91 ↑ | +2.21 ↑ | -0.19 ↑ | +1.43 ↑ | +3.12 ↑ | +2.03 ↕ |
| 4250 | down | 4,250 | 74.03 | +6.30 ↕ | +1.96 ↕ | +6.91 ↕ | +5.35 ↕ | +5.92 ↕ | +3.96 ↕ | +4.13 ↓ |
| 5200 | up | 5,199 | 79.68 | +3.12 ↑ | +2.55 ↑ | +5.06 ↑ | +4.48 ↑ | +4.03 ↑ | +6.33 ↑ | – |
| 5750 | down | 5,750 | 76.60 | +8.41 ↕ | +5.56 ↕ | +10.01 ↕ | +9.15 ↕ | +8.54 ↕ | – | – |
| 6700 | up | 6,700 | 82.86 | +4.26 ↑ | +3.28 ↑ | +6.90 ↑ | +5.71 ↑ | +5.27 ↑ | – | – |
| 7250 | down | 7,250 | 83.13 | +4.61 ↕ | +3.62 ↕ | +8.49 ↕ | +7.23 ↕ | +6.58 ↕ | – | – |
| 8200 | up | 8,199 | 79.31 | +9.96 ↑ | +9.83 ↑ | +14.75 ↑ | +13.48 ↑ | +12.44 ↑ | – | – |
| 8750 | down | 8,749 | 78.13 | +12.13 ↕ | +12.09 ↕ | – | – | +14.71 ↕ | – | – |
| 9700 | up | 9,699 | 80.78 | +11.58 ↑ | +11.73 ↑ | – | – | – | – | – |
| 10250 | down | 10,250 | 84.07 | +10.21 ↕ | +9.96 ↕ | – | – | – | – | – |

**The largest vibration at the base's speeds (mg).** Each run's largest RMS of its three axes, ≥ where a dwell beside it reached the sensor's rail, a lower bound; the base's beside it so.

| Base's point (RPM) | Its leg | Speed (RPM) | Base | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` | `standard, 100 mm, 11.9 V (usual_propeller)` | `q_tip_3fins_100mm, 100 mm, 14.9 V` | `scimitar_3fins_100mm, 100 mm, 14.9 V` | `serrated, 100 mm, 14.9 V (serrated_3fins_100mm)` | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `toroidal_4fins_110mm, 110 mm, 8.9 V` |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | up | 2,200 | 282 | 157 ↑ | 457 ↑ | 230 ↑ | 216 ↑ | 229 ↑ | – | 750 ↕ |
| 2750 | down | 2,750 | 381 | 2,298 ↕ | 418 ↕ | 519 ↕ | 391 ↕ | 332 ↕ | – | 501 ↓ |
| 3700 | up | 3,699 | 205 | 723 ↑ | 775 ↑ | 967 ↑ | 860 ↑ | 613 ↑ | 739 ↑ | 1,500 ↕ |
| 4250 | down | 4,250 | 238 | 3,586 ↕ | 686 ↕ | 972 ↕ | 1,046 ↕ | 560 ↕ | 738 ↕ | 1,385 ↓ |
| 5200 | up | 5,199 | 212 | 887 ↑ | 1,204 ↑ | 1,102 ↑ | 1,179 ↑ | 558 ↑ | 900 ↑ | – |
| 5750 | down | 5,750 | 211 | ≥ 8,320 ↕ | 1,448 ↕ | 1,379 ↕ | 1,378 ↕ | 708 ↕ | – | – |
| 6700 | up | 6,700 | 214 | ≥ 9,835 ↑ | 1,513 ↑ | 3,078 ↑ | 1,859 ↑ | 1,061 ↑ | – | – |
| 7250 | down | 7,250 | 243 | ≥ 4,974 ↕ | 2,623 ↕ | 2,609 ↕ | 2,862 ↕ | 1,350 ↕ | – | – |
| 8200 | up | 8,199 | 323 | 5,952 ↑ | 2,481 ↑ | 2,422 ↑ | 4,755 ↑ | 1,834 ↑ | – | – |
| 8750 | down | 8,749 | 462 | ≥ 7,197 ↕ | 4,714 ↕ | – | – | 2,350 ↕ | – | – |
| 9700 | up | 9,699 | 588 | ≥ 7,997 ↑ | 3,592 ↑ | – | – | – | – | – |
| 10250 | down | 10,250 | 824 | ≥ 9,444 ↕ | 5,528 ↕ | – | – | – | – | – |

**Each run at equal thrust.** Against the motor alone nothing is at equal thrust, as it makes none: so each propeller's own values at round thrusts two or more reach, 5 to 35 g, a dash where a run does not, along its own settled points walked in the order of their targets, never extrapolated, its leg's mark after each; g/W less idle is the thrust over the power less idle there. Each run's own, side by side: to set one against another, make that one the base. Where a run's zero moved, each value has in brackets the range its points give when each is moved to either end of what its zeros allow.

**Electrical power at equal thrust (W).**

| Thrust (g) | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` | `standard, 100 mm, 11.9 V (usual_propeller)` | `q_tip_3fins_100mm, 100 mm, 14.9 V` | `scimitar_3fins_100mm, 100 mm, 14.9 V` | `serrated, 100 mm, 14.9 V (serrated_3fins_100mm)` | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `toroidal_4fins_110mm, 110 mm, 8.9 V` |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 5 | 1.60 (1.56 to 1.73) ↕ | 1.71 (1.70 to 1.76) ↕ | 1.45 (1.45 to 1.50) ↕ | 1.50 (1.48 to 1.66) ↕ | 1.58 (1.56 to 1.67) ↑ | – | 4.0 (3.9 to 4.1) ↕ |
| 10 | 3.6 (3.5 to 3.9) ↕ | 3.58 (3.56 to 3.64) ↕ | 2.42 (2.40 to 2.47) ↕ | 2.42 (2.40 to 2.50) ↕ | 2.54 (2.51 to 2.62) ↕ | 6.5 (6.4 to 7.0) ↕ | 7.42 (7.34 to 7.49) ↓ |
| 15 | 6.0 (5.9 to 6.2) ↕ | 6.04 (6.00 to 6.12) ↕ | 3.4 (3.3 to 3.6) ↕ | 3.60 (3.55 to 3.69) ↕ | 3.84 (3.80 to 3.88) ↕ | – | – |
| 20 | 8.7 (8.4 to 9.0) ↕ | 8.55 (8.47 to 8.65) ↕ | 4.76 (4.74 to 4.79) ↓ | 5.0 (4.9 to 5.2) ↑ | 5.33 (5.27 to 5.42) ↕ | – | – |
| 25 | 11.8 (11.4 to 12.0) ↕ | 12.01 (11.92 to 12.09) ↕ | 6.1 (6.0 to 6.3) ↕ | 6.37 (6.30 to 6.43) ↕ | 6.77 (6.73 to 6.80) ↓ | – | – |
| 30 | 15.6 (15.1 to 15.8) ↕ | 15.6 (15.5 to 15.7) ↕ | 7.65 (7.61 to 7.69) ↕ | 7.81 (7.65 to 7.81) ↑ | 8.6 (8.5 to 8.7) ↕ | – | – |
| 35 | 19.7 (19.0 to 19.9) ↕ | 19.8 (19.6 to 19.9) ↕ | 9.17 (9.00 to 9.17) ↑ | – | – | – | – |

**Power less idle at equal thrust (W).**

| Thrust (g) | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` | `standard, 100 mm, 11.9 V (usual_propeller)` | `q_tip_3fins_100mm, 100 mm, 14.9 V` | `scimitar_3fins_100mm, 100 mm, 14.9 V` | `serrated, 100 mm, 14.9 V (serrated_3fins_100mm)` | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `toroidal_4fins_110mm, 110 mm, 8.9 V` |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 5 | 1.38 (1.34 to 1.51) ↕ | 1.42 (1.41 to 1.47) ↕ | 1.06 (1.06 to 1.12) ↕ | 1.12 (1.09 to 1.28) ↕ | 1.20 (1.17 to 1.28) ↑ | – | 3.8 (3.7 to 3.9) ↕ |
| 10 | 3.4 (3.3 to 3.7) ↕ | 3.29 (3.26 to 3.35) ↕ | 2.03 (2.01 to 2.08) ↕ | 2.03 (2.01 to 2.11) ↕ | 2.15 (2.13 to 2.24) ↕ | 6.2 (6.1 to 6.7) ↕ | 7.20 (7.12 to 7.27) ↓ |
| 15 | 5.8 (5.6 to 6.0) ↕ | 5.74 (5.70 to 5.82) ↕ | 3.0 (2.9 to 3.2) ↕ | 3.21 (3.16 to 3.30) ↕ | 3.44 (3.41 to 3.49) ↕ | – | – |
| 20 | 8.5 (8.2 to 8.7) ↕ | 8.25 (8.17 to 8.35) ↕ | 4.36 (4.34 to 4.39) ↓ | 4.6 (4.5 to 4.8) ↑ | 4.94 (4.88 to 5.03) ↕ | – | – |
| 25 | 11.6 (11.2 to 11.8) ↕ | 11.71 (11.63 to 11.80) ↕ | 5.8 (5.6 to 5.9) ↕ | 5.97 (5.91 to 6.04) ↕ | 6.37 (6.33 to 6.40) ↓ | – | – |
| 30 | 15.3 (14.9 to 15.6) ↕ | 15.3 (15.2 to 15.4) ↕ | 7.25 (7.21 to 7.29) ↕ | 7.42 (7.26 to 7.42) ↑ | 8.2 (8.1 to 8.3) ↕ | – | – |
| 35 | 19.5 (18.8 to 19.6) ↕ | 19.5 (19.3 to 19.6) ↕ | 8.78 (8.61 to 8.78) ↑ | – | – | – | – |

**g/W less idle at equal thrust.**

| Thrust (g) | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` | `standard, 100 mm, 11.9 V (usual_propeller)` | `q_tip_3fins_100mm, 100 mm, 14.9 V` | `scimitar_3fins_100mm, 100 mm, 14.9 V` | `serrated, 100 mm, 14.9 V (serrated_3fins_100mm)` | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `toroidal_4fins_110mm, 110 mm, 8.9 V` |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 5 | 3.6 (3.3 to 3.7) ↕ | 3.53 (3.40 to 3.56) ↕ | 4.7 (4.5 to 4.7) ↕ | 4.5 (3.9 to 4.6) ↕ | 4.2 (3.9 to 4.3) ↑ | – | 1.33 (1.28 to 1.35) ↕ |
| 10 | 2.9 (2.7 to 3.1) ↕ | 3.04 (2.99 to 3.07) ↕ | 4.93 (4.81 to 4.98) ↕ | 4.9 (4.8 to 5.0) ↕ | 4.6 (4.5 to 4.7) ↕ | 1.61 (1.49 to 1.64) ↕ | 1.39 (1.38 to 1.40) ↓ |
| 15 | 2.59 (2.50 to 2.66) ↕ | 2.61 (2.58 to 2.63) ↕ | 5.0 (4.7 to 5.1) ↕ | 4.7 (4.5 to 4.8) ↕ | 4.36 (4.30 to 4.40) ↕ | – | – |
| 20 | 2.35 (2.29 to 2.45) ↕ | 2.42 (2.39 to 2.45) ↕ | 4.59 (4.55 to 4.60) ↓ | 4.3 (4.1 to 4.5) ↑ | 4.05 (3.98 to 4.10) ↕ | – | – |
| 25 | 2.16 (2.12 to 2.24) ↕ | 2.13 (2.12 to 2.15) ↕ | 4.3 (4.2 to 4.5) ↕ | 4.19 (4.14 to 4.23) ↕ | 3.92 (3.90 to 3.95) ↓ | – | – |
| 30 | 1.96 (1.93 to 2.02) ↕ | 1.96 (1.95 to 1.98) ↕ | 4.14 (4.11 to 4.16) ↕ | 4.04 (4.04 to 4.13) ↑ | 3.65 (3.62 to 3.70) ↕ | – | – |
| 35 | 1.80 (1.78 to 1.86) ↕ | 1.80 (1.79 to 1.81) ↕ | 3.99 (3.99 to 4.06) ↑ | – | – | – | – |

**A-weighted level at equal thrust (dB).**

| Thrust (g) | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` | `standard, 100 mm, 11.9 V (usual_propeller)` | `q_tip_3fins_100mm, 100 mm, 14.9 V` | `scimitar_3fins_100mm, 100 mm, 14.9 V` | `serrated, 100 mm, 14.9 V (serrated_3fins_100mm)` | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `toroidal_4fins_110mm, 110 mm, 8.9 V` |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 5 | 77.2 (76.9 to 78.5) ↕ | 75.61 (75.60 to 75.67) ↕ | 75.8 (75.8 to 76.5) ↕ | 75.4 (75.2 to 76.7) ↕ | 77.8 (77.6 to 78.3) ↑ | – | 78.52 (78.50 to 78.52) ↕ |
| 10 | 84.2 (84.0 to 84.8) ↕ | 82.19 ↕ | 82.1 (82.0 to 82.4) ↕ | 82.3 (82.3 to 82.6) ↕ | 82.8 (82.7 to 83.1) ↕ | 78.0 (77.7 to 78.1) ↕ | 78.16 (78.16 to 78.27) ↓ |
| 15 | 87.21 (87.14 to 87.33) ↕ | 86.18 (86.16 to 86.21) ↕ | 85.4 (85.2 to 85.8) ↕ | 85.8 (85.7 to 86.0) ↕ | 85.72 (85.66 to 85.81) ↕ | – | – |
| 20 | 88.6 (88.5 to 88.8) ↕ | 87.58 (87.51 to 87.68) ↕ | 88.32 (88.30 to 88.37) ↓ | 88.6 (88.3 to 88.9) ↑ | 88.7 (88.6 to 88.9) ↕ | – | – |
| 25 | 90.2 (90.0 to 90.3) ↕ | 89.95 (89.91 to 89.99) ↕ | 90.5 (90.3 to 90.8) ↕ | 91.1 (91.0 to 91.2) ↕ | 91.16 (91.12 to 91.18) ↓ | – | – |
| 30 | 92.1 (91.8 to 92.2) ↕ | 91.84 (91.78 to 91.89) ↕ | 92.84 (92.77 to 92.90) ↕ | 92.79 (92.66 to 92.79) ↑ | 92.37 (92.28 to 92.43) ↕ | – | – |
| 35 | 94.6 (94.1 to 94.7) ↕ | 93.80 (93.75 to 93.84) ↕ | 94.02 (93.93 to 94.02) ↑ | – | – | – | – |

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
- **Microphones' recordings:** all 45 read one bit late by this firmware and put right here, so that each level is 6.02 dB below points.csv's; lower still in the 10 loud enough to pass half of the microphone's full scale, where such a file turns the sign: 163,839 samples turned back
- **Supply:** 9,132 mV, near the 9 V setting; the charger 3,000 mA; the motor's unloaded top 26,483 RPM (kv × V)
- **Limits at the experiment's voltage:** the throttle ceiling 1325 of 1999 (while armed, the board works it out again at each INA226 result from the loaded voltage, so under load it was higher by the supply's sag); the soft limit 20.55 W; the range rule at 101.67 g lifting, -77.05 g pushing; the force stop at 121.67 g lifting, -97.05 g pushing; the cell rated 100 g; the propeller weighed 1.276 g, declared 1.2 g
- **Thrust's floor:** none in config.json: the thrust rule's band its percentage alone, as before the floor
- **Vibration's watch and ceiling:** neither: config.json has no `vibration` member, as an experiment begun on a firmware before the vibration's watch and ceiling
- **Room's floor:** top 56.8, plane 57.2, bottom 59.5 dB(A), the energy mean of the two silences
- **Air:** ρ 1.1721 to 1.1821 kg/m³ over the run (CIPM-2007), from 1018.45 to 1018.58 hPa, 25.07 to 27.44 °C and 53.7 to 58.0 % over its 18 windows: from the BMP280's pressure as read -- its offset, `calibration.room_pressure_offset_pa`, is 0 Pa, not yet set against a weather station (bring-up, "The room's air") -- and the SHT45's temperature and humidity
- **Base:** `2026-12-22_2038_base080` (from `--base`; drawn in grey)

**The run:** 12 of the 13 dwells recorded settled, of 17 planned; 1 did not, aimed at 11,200 RPM and reaching 10,787 RPM; throttle-limited, the throttle ceiling 1325 of 1999 at the run's voltage, the throttle over it 1,371 on average and 1,372 at most (a greatest above it where the ceiling rose as the loaded supply sagged), about 6.1 V to the motor on average; the top reached 10,787 RPM, 38.4 g, 22.6 W, a dwell that did not settle; the climb ended: the soft power limit reached at 11,200 RPM. No speed was measured settled on both legs, so a leg's offset cannot be told from the speed's own effect: each point is one leg's.

### The board's numbers

✓ **Trusted.** All 348 numbers of points.csv the files can give agree with them: means within 0.01 % or 0.001 of their unit, levels within 0.01 dB of the files as it read them, one bit late; the telemetry means of 18 of 18 windows worked out.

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

**Thrust against speed.** Thrust from the zero line, straight between the zeros either side of each dwell. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Thrust against speed](charts/2026-12-21_1901_std3f100_19_thrust_against_speed.svg)

**Electrical power against speed.** The mean of V × I at the ESC, from the INA226's results in each window. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Electrical power against speed](charts/2026-12-21_1901_std3f100_20_power_against_speed.svg)

**The top microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The room changed by -3.5 dB between the silences at this microphone: the floor held at neither end. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The top microphone's A-weighted level against speed](charts/2026-12-21_1901_std3f100_21_sound_top_against_speed.svg)

**The plane microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The room changed by -3.3 dB between the silences at this microphone: the floor held at neither end. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The plane microphone's A-weighted level against speed](charts/2026-12-21_1901_std3f100_22_sound_plane_against_speed.svg)

**The bottom microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The room changed by -3.1 dB between the silences at this microphone: the floor held at neither end. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The bottom microphone's A-weighted level against speed](charts/2026-12-21_1901_std3f100_23_sound_bottom_against_speed.svg)

### Against the base

The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), at each settled point's mean speed, interpolated between its own two nearest settled points, or its end point's own where the point's speed lies within 1 % past it, the same target measured again; "no base" outside its range, as nothing is extrapolated. Each point is the mean of its legs and sweeps, its leg the one its dwells were on, "both" where they were on each; "less idle" is the electrical power less the ESC's idle draw, from the zero line. Against a baseline, the thrust in grams alone: a baseline makes no thrust, and a share of its thrust, the cell's noise, would say nothing. Against the motor alone, Δ power is the power the propeller adds to the unloaded motor's, and it also carries the load's own losses in the motor's windings and the ESC, which grow with the current: so the propeller's own thrust per watt, its thrust over Δ less idle, is the propeller's and the drive's together, not the propeller's at its shaft; the run's own g/W less idle, less the base's, would set its thrust against the cell's noise. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

| Target (RPM) | Speed (RPM) | Leg | Thrust (g) | Base (g) | Δ thrust (g) | Power (W) | Base (W) | Δ power (W) | Δ power (%) | Δ less idle (W) | Δ less idle (%) | Thrust ÷ Δ less idle (g/W) | Δ top (dB) | Δ plane (dB) | Δ bottom (dB) |
|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | up | 1.8 (1.2 to 1.9) | 0.9 (0.5 to 0.9) | 0.9 (0.2 to 1.3) | 0.65 | 0.52 | 0.14 | 26.1 | 0.13 | 42.1 | 14 (9 to 14) | -0.03 | -5.58 | 0.07 |
| 2950 | 2951 | down | 4.3 (3.2 to 4.4) | 0.56 (0.49 to 0.57) | 3.7 (2.6 to 3.9) | 1.00 | 0.59 | 0.41 | 69.9 | 0.40 | 105.7 | 11 (8 to 11) | 6.34 | 4.65 | 7.42 |
| 3700 | 3700 | up | 4.0 (3.4 to 4.1) | 0.8 (0.5 to 0.9) | 3.1 (2.5 to 3.6) | 1.41 | 0.72 | 0.69 | 96.4 | 0.68 | 135.1 | 5.8 (5.0 to 6.0) | -1.26 | -2.09 | 0.64 |
| 4450 | 4450 | down | 7.7 (6.8 to 8.0) | 0.55 (0.49 to 0.57) | 7.1 (6.2 to 7.5) | 2.09 | 0.79 | 1.30 | 164.2 | 1.28 | 221.3 | 6.0 (5.3 to 6.2) | 6.22 | 5.12 | 9.14 |
| 5200 | 5200 | up | 8.4 (7.9 to 8.6) | 0.8 (0.5 to 0.9) | 7.5 (7.0 to 8.1) | 2.92 | 0.93 | 1.99 | 212.4 | 1.98 | 272.9 | 4.2 (4.0 to 4.3) | 4.23 | 1.87 | 4.84 |
| 5950 | 5950 | down | 11.8 (11.1 to 12.3) | 0.55 (0.50 to 0.57) | 11.3 (10.5 to 11.8) | 4.42 | 1.02 | 3.40 | 331.8 | 3.39 | 415.2 | 3.5 (3.3 to 3.6) | 8.04 | 6.77 | 8.97 |
| 6700 | 6696 | up | 14.6 (14.2 to 14.9) | 0.8 (0.5 to 0.9) | 13.8 (13.3 to 14.4) | 5.82 | 1.19 | 4.62 | 387.6 | 4.61 | 469.5 | 3.17 (3.08 to 3.23) | 2.42 | 3.18 | 6.36 |
| 7450 | 7451 | down | 18.0 (17.4 to 18.6) | 0.55 (0.50 to 0.58) | 17.4 (16.8 to 18.1) | 7.48 | 1.25 | 6.22 | 496.6 | 6.21 | 594.6 | 2.9 (2.8 to 3.0) | 4.36 | 3.48 | 7.49 |
| 8200 | 8199 | up | 21.9 (21.5 to 22.2) | 0.8 (0.5 to 0.9) | 21.1 (20.7 to 21.7) | 9.86 | 1.45 | 8.41 | 581.2 | 8.40 | 679.0 | 2.60 (2.56 to 2.65) | 9.53 | 7.08 | 11.86 |
| 8950 | 8950 | down | 26.5 (26.2 to 27.4) | 0.45 (0.40 to 0.48) | 26.1 (25.7 to 27.0) | 12.72 | 1.47 | 11.25 | 766.9 | 11.24 | 892.9 | 2.36 (2.33 to 2.43) | 15.73 | 7.41 | 14.83 |
| 9700 | 9700 | up | 30.7 (30.4 to 31.1) | 0.5 (0.3 to 0.6) | 30.2 (29.8 to 30.9) | 16.12 | 1.68 | 14.44 | 857.0 | 14.43 | 978.1 | 2.13 (2.11 to 2.16) | 14.13 | 6.33 | 13.24 |
| 10450 | 10448 | down | 35.8 (35.6 to 36.8) | 0.42 (0.38 to 0.46) | 35.3 (35.1 to 36.4) | 20.33 | 1.70 | 18.63 | 1095.0 | 18.62 | 1247.0 | 1.92 (1.91 to 1.98) | 12.67 | 7.10 | 13.14 |

### Which is louder

Each settled point against the base, `2026-12-22_2038_base080`, at equal thrust, equal electrical power and equal speed: the base's value at the point's speed interpolated between its two settled points nearest in speed, and at its thrust or power between the two of its settled points, next to each other in the order of their speeds, that hold the point's thrust or power between them; none outside its range, as nothing is extrapolated, nor where the base's thrust or power turns back as its speed rises and two stretches of it hold the point's. A verdict is the same when every delta is exactly 0; no difference when every delta lies within the sweeps' scatter at its point, the larger of this experiment's there and the base's at its two neighbours; else louder or quieter when every delta has that sign, else mixed. Each level is the mean in dB of a point's dwells, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the microphones' mean is the energy mean of the levels at the top, plane and bottom microphones, which both have. As the base, `2026-12-22_2038_base080`, is a baseline, the two are compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background. A level within 3 dB of its room's floor, the energy mean of its two silences' levels, is mostly the room's and the microphones' own noise, and only a bound: a delta against a base there is at least what it reads, one of this experiment's there at most, and with both there says nothing; such points are left out of a verdict that has others.

- Over the range of speed the 7 runs against this base share, each end widened by 1 %, so that their headlines read alike. At equal speed (3,700 to 4,450 RPM, 2 points): mixed on the microphones' mean, from -1.06 to +6.92 dB(A), +2.9 on average, 5.1 g more thrust (from +3.1 to +7.1 g) and 1.0 W more electrical power (from +0.7 to +1.3 W). With one sweep, there is no scatter to judge by. Above 18 kHz: mixed, from -1.83 to +2.30 dB, +0.2 on average.

**Notes:**

* `the base 2026-12-22_2038_base080 is a baseline, compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background`

Every verdict: each level along each axis, at each microphone and at their mean, over the points the base covers, along this run's own range, not the range the runs against the base share, so a mean here may differ from its headline's.

| Axis | Level | Microphone | Points | Range | Mean Δ (dB) | Least Δ (dB) | Greatest Δ (dB) | Verdict |
|---|---|---|---:|---|---:|---:|---:|---|
| equal speed | A-weighted | top | 12 | 2,200 to 10,448 RPM | 6.87 | -1.26 | 15.73 | mixed, from -1.26 to +15.73 dB; one sweep, no scatter to judge by |
| equal speed | A-weighted | plane | 12 | 2,200 to 10,448 RPM | 3.78 | -5.58 | 7.41 | mixed, from -5.58 to +7.41 dB; one sweep, no scatter to judge by |
| equal speed | A-weighted | bottom | 12 | 2,200 to 10,448 RPM | 8.17 | 0.07 | 14.83 | louder; one sweep, no scatter to judge by |
| equal speed | A-weighted | mean | 12 | 2,200 to 10,448 RPM | 6.19 | -3.76 | 11.93 | mixed, from -3.76 to +11.93 dB; one sweep, no scatter to judge by |
| equal speed | unweighted | top | 7 | 2,951 to 10,448 RPM | 4.53 | 0.70 | 9.56 | louder; one sweep, no scatter to judge by; 5 points within 3 dB of a room's floor left out |
| equal speed | unweighted | plane | 12 | 2,200 to 10,448 RPM | 6.42 | 3.23 | 9.56 | louder; one sweep, no scatter to judge by |
| equal speed | unweighted | bottom | 9 | 2,951 to 10,448 RPM | 16.03 | 8.57 | 21.17 | louder; one sweep, no scatter to judge by; 3 points within 3 dB of a room's floor left out |
| equal speed | unweighted | mean | 11 | 2,951 to 10,448 RPM | 12.06 | 6.07 | 17.34 | louder; one sweep, no scatter to judge by; 1 point within 3 dB of a room's floor left out |
| equal speed | above 18 kHz | top | 12 | 2,200 to 10,448 RPM | 2.46 | -1.90 | 7.34 | mixed, from -1.90 to +7.34 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | plane | 12 | 2,200 to 10,448 RPM | 1.33 | -6.19 | 5.27 | mixed, from -6.19 to +5.27 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | bottom | 12 | 2,200 to 10,448 RPM | 1.38 | -3.60 | 4.26 | mixed, from -3.60 to +4.26 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | mean | 12 | 2,200 to 10,448 RPM | 1.50 | -5.13 | 4.60 | mixed, from -5.13 to +4.60 dB; one sweep, no scatter to judge by |

Every point's comparison: its speed, thrust and power, the microphones' mean dB(A), the base's at each axis and the delta, "no base" outside its range, and the loads' deltas, in their own units, as a share of a baseline's thrust, the cell's noise, would say nothing, and in place of a delta of g/W, which would set the thrust against that noise, the propeller's own thrust per watt, its thrust over its power less idle less the motor alone's, which also carries the drive's extra losses under its load. A thrust, and a value made from it, has in brackets the range its zeros allow where the cell's zero moved by more than 0.1 g, as "Against the base" says.

<details>
<summary>Each point against the base: 12 rows</summary>

| Target (RPM) | Speed (RPM) | Thrust (g) | Power (W) | dB(A), mean | Base at equal speed | Δ (dB) | Δ thrust at equal speed (g) | Δ electrical power at equal speed (W) | Thrust ÷ Δ less idle at equal speed, the propeller's own (g/W) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | 1.8 (1.2 to 1.9) | 0.65 | 67.29 | 71.05 | -3.76 | 0.9 (0.2 to 1.3) | 0.14 | 14 (9 to 14) |
| 2950 | 2951 | 4.3 (3.2 to 4.4) | 1.00 | 74.78 | 68.66 | 6.12 | 3.7 (2.6 to 3.9) | 0.41 | 11 (8 to 11) |
| 3700 | 3700 | 4.0 (3.4 to 4.1) | 1.41 | 75.35 | 76.41 | -1.06 | 3.1 (2.5 to 3.6) | 0.69 | 5.8 (5.0 to 6.0) |
| 4450 | 4450 | 7.7 (6.8 to 8.0) | 2.09 | 82.14 | 75.22 | 6.92 | 7.1 (6.2 to 7.5) | 1.30 | 6.0 (5.3 to 6.2) |
| 5200 | 5200 | 8.4 (7.9 to 8.6) | 2.92 | 82.80 | 79.68 | 3.12 | 7.5 (7.0 to 8.1) | 1.99 | 4.2 (4.0 to 4.3) |
| 5950 | 5950 | 11.8 (11.1 to 12.3) | 4.42 | 85.81 | 77.92 | 7.89 | 11.3 (10.5 to 11.8) | 3.40 | 3.5 (3.3 to 3.6) |
| 6700 | 6696 | 14.6 (14.2 to 14.9) | 5.82 | 87.12 | 82.84 | 4.28 | 13.8 (13.3 to 14.4) | 4.62 | 3.17 (3.08 to 3.23) |
| 7450 | 7451 | 18.0 (17.4 to 18.6) | 7.48 | 87.97 | 82.32 | 5.65 | 17.4 (16.8 to 18.1) | 6.22 | 2.9 (2.8 to 3.0) |
| 8200 | 8199 | 21.9 (21.5 to 22.2) | 9.86 | 89.27 | 79.31 | 9.96 | 21.1 (20.7 to 21.7) | 8.41 | 2.60 (2.56 to 2.65) |
| 8950 | 8950 | 26.5 (26.2 to 27.4) | 12.72 | 90.62 | 78.69 | 11.93 | 26.1 (25.7 to 27.0) | 11.25 | 2.36 (2.33 to 2.43) |
| 9700 | 9700 | 30.7 (30.4 to 31.1) | 16.12 | 92.36 | 80.78 | 11.58 | 30.2 (29.8 to 30.9) | 14.44 | 2.13 (2.11 to 2.16) |
| 10450 | 10448 | 35.8 (35.6 to 36.8) | 20.33 | 94.96 | 83.30 | 11.67 | 35.3 (35.1 to 36.4) | 18.63 | 1.92 (1.91 to 1.98) |

</details>

### Loudness against thrust and power

**The A-weighted level against thrust.** Each settled point's A-weighted level, from its WAV files through the board's A-weighting, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its thrust from the zero line, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against thrust](charts/2026-12-21_1901_std3f100_24_level_against_thrust.svg)

**The A-weighted level against electrical power.** Each settled point's A-weighted level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its electrical power, the mean of V × I at the ESC, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against electrical power](charts/2026-12-21_1901_std3f100_25_level_against_power.svg)

**Thrust per watt against thrust.** Each settled point's thrust per watt, the zero line's thrust over its electrical power less the ESC's idle draw, against its thrust, the fair way to read it, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![Thrust per watt against thrust](charts/2026-12-21_1901_std3f100_26_grams_per_watt_against_thrust.svg)

**The level above 18 kHz against speed.** Each settled point's level above 18 kHz, above most adults' hearing: unweighted, from 18 kHz to the file's Nyquist frequency, 24 kHz at 48,000 a second, from its Welch power, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response. Nothing above the Nyquist frequency is recorded. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers.

![The level above 18 kHz against speed](charts/2026-12-21_1901_std3f100_27_above_18khz_against_speed.svg)

**The blade-passing tone against speed.** Each settled point's blade-passing tone, 3 × its dwells' measured speed ÷ 60, its level the greatest band within 2 % of it, and at least a band either side, per band of 2.93 Hz, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers, its tone at the same order of its own speed.

![The blade-passing tone against speed](charts/2026-12-21_1901_std3f100_28_bpf_against_speed.svg)

### Sound per frequency

Each settled point's one-third-octave bands (IEC 61260-1, base ten), A-weighted, the mean in dB of its dwells: each band's power its bins' density × the bin width, from the same Welch power as the spectra, a bin straddling a band's edge shared in proportion, each bin weighted by the A-weighting its window's dB(A) comes from, so that each window's bands add up, by energy, to its A-weighted level. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The levels are in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. A band with no power is drawn at the scale's floor, one without a value left blank. The unweighted bands are in point_bands.csv.

**The A-weighted one-third-octave bands.** 12 settled points, in speed order; a colour every 5 dB from 5 to 95 dB(A).

![The A-weighted one-third-octave bands](charts/2026-12-21_1901_std3f100_29_third_octave_map.svg)

**Each band against the base at equal speed.** Each band's delta, its A-weighted level less the base's, `2026-12-22_2038_base080`'s, at the point's speed, interpolated between the base's two settled points nearest in speed: red where this experiment is louder, blue where it is quieter, on a scale symmetric about 0 in steps of 5 dB, each centred on a multiple of it, to ±32.5 dB, which 90 % of the deltas lie within; a delta beyond it takes the end's colour; a cell with no base value, outside its range, hatched. An A-weighted delta equals the unweighted one only where the sound sits at the same frequencies on both sides: where a tone moves within its band, as tones do at equal thrust, the weighting's slope across the band moves the delta too, by up to the 3 to 6 dB it climbs across a band below 100 Hz. comparisons.csv holds both.

![Each band against the base at equal speed](charts/2026-12-21_1901_std3f100_30_band_deltas_at_equal_speed.svg)

### Spectra per point

Each settled point's spectra, a chart each in speed order: above, each microphone's spectrum, the mean in dB of its dwells', each 1/24-octave band the loudest of its 2.93 Hz bands (Welch's method, Hann windows of 16,384 samples at 48 kHz overlapping by half), as the noise across the run is, from 20 Hz to the Nyquist frequency, 24 kHz at 48,000 a second, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the region above 18 kHz, above most adults' hearing, shaded: the microphones are specified to 15 kHz, so a level there reads low, by an amount the part does not specify. The tones at the point's mean speed as dashed rules. Below, its one-third-octave bands, A-weighted, as steps, each microphone's dB(A), its dwells' mean, in the legend. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. Dotted, in each microphone's colour, the base's, `2026-12-22_2038_base080`'s, settled point nearest in speed within 5 %: a measured spectrum, not a blend of two, as the tones move with the speed.

<details>
<summary>Spectra per point: 12 charts</summary>

**The point of 2200 RPM.** 2,200 RPM measured, 1 dwell; dotted, the base's point of 2200 RPM, 2,200 RPM measured, +0.0 %.

![The point of 2200 RPM](charts/2026-12-21_1901_std3f100_31_point_spectrum.svg)

**The point of 2950 RPM.** 2,951 RPM measured, 1 dwell; the base has no settled point within 5 % of its speed, so it is not drawn.

![The point of 2950 RPM](charts/2026-12-21_1901_std3f100_32_point_spectrum.svg)

**The point of 3700 RPM.** 3,700 RPM measured, 1 dwell; dotted, the base's point of 3700 RPM, 3,699 RPM measured, -0.0 %.

![The point of 3700 RPM](charts/2026-12-21_1901_std3f100_33_point_spectrum.svg)

**The point of 4450 RPM.** 4,450 RPM measured, 1 dwell; dotted, the base's point of 4250 RPM, 4,250 RPM measured, -4.5 %.

![The point of 4450 RPM](charts/2026-12-21_1901_std3f100_34_point_spectrum.svg)

**The point of 5200 RPM.** 5,200 RPM measured, 1 dwell; dotted, the base's point of 5200 RPM, 5,199 RPM measured, -0.0 %.

![The point of 5200 RPM](charts/2026-12-21_1901_std3f100_35_point_spectrum.svg)

**The point of 5950 RPM.** 5,950 RPM measured, 1 dwell; dotted, the base's point of 5750 RPM, 5,750 RPM measured, -3.4 %.

![The point of 5950 RPM](charts/2026-12-21_1901_std3f100_36_point_spectrum.svg)

**The point of 6700 RPM.** 6,696 RPM measured, 1 dwell; dotted, the base's point of 6700 RPM, 6,700 RPM measured, +0.1 %.

![The point of 6700 RPM](charts/2026-12-21_1901_std3f100_37_point_spectrum.svg)

**The point of 7450 RPM.** 7,451 RPM measured, 1 dwell; dotted, the base's point of 7250 RPM, 7,250 RPM measured, -2.7 %.

![The point of 7450 RPM](charts/2026-12-21_1901_std3f100_38_point_spectrum.svg)

**The point of 8200 RPM.** 8,199 RPM measured, 1 dwell; dotted, the base's point of 8200 RPM, 8,199 RPM measured, -0.0 %.

![The point of 8200 RPM](charts/2026-12-21_1901_std3f100_39_point_spectrum.svg)

**The point of 8950 RPM.** 8,950 RPM measured, 1 dwell; dotted, the base's point of 8750 RPM, 8,749 RPM measured, -2.2 %.

![The point of 8950 RPM](charts/2026-12-21_1901_std3f100_40_point_spectrum.svg)

**The point of 9700 RPM.** 9,700 RPM measured, 1 dwell; dotted, the base's point of 9700 RPM, 9,699 RPM measured, -0.0 %.

![The point of 9700 RPM](charts/2026-12-21_1901_std3f100_41_point_spectrum.svg)

**The point of 10450 RPM.** 10,448 RPM measured, 1 dwell; dotted, the base's point of 10250 RPM, 10,250 RPM measured, -1.9 %.

![The point of 10450 RPM](charts/2026-12-21_1901_std3f100_42_point_spectrum.svg)

</details>

### The loudest point

The settled dwell with the greatest A-weighted level at any microphone, each level as the charts take it: its loads, its levels, its spectra and its tones, set against the base at equal speed.

- **Dwell:** `sweep 1, down leg, point 1 (10450 RPM)`, 10,448 RPM measured
- **Loads:** thrust 35.8 (35.6 to 36.8) g by the zeros either side; electrical power 20.3 W; 20.1 W less the ESC's idle draw; 1.78 (1.77 to 1.83) g/W less idle
- **Levels:** top 92.1 dB(A), 98.1 dB unweighted; plane 90.7 dB(A), 100.6 dB unweighted; bottom 98.2 dB(A), 112.9 dB unweighted; the loudest at the bottom microphone
- **Base:** `2026-12-22_2038_base080`'s `sweep 1, down leg, point 7 (10250 RPM)`, 10,250 RPM measured, -1.9 %

**The loudest point's spectrum.** Welch's method over the whole recording, Hann windows of 16,384 samples at 48 kHz, as long at another rate, overlapping by half: the level in each band of 2.93 Hz, a tone at its own level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The base, `2026-12-22_2038_base080`, at its `sweep 1, down leg, point 7 (10250 RPM)`, as thinner grey lines beneath, each microphone's. The tones from the measured speed, 10,448 RPM, as dashed rules.

![The loudest point's spectrum](charts/2026-12-21_1901_std3f100_43_loudest_spectrum.svg)

Each tone's level, the greatest band within 2 % of its frequency, and at least a band either side, at each microphone: the base's at the same order of its own measured speed, and the difference, the experiment less the base.

| Tone | Frequency (Hz) | Base frequency (Hz) | top (dB) | top, base (dB) | top, Δ (dB) | plane (dB) | plane, base (dB) | plane, Δ (dB) | bottom (dB) | bottom, base (dB) | bottom, Δ (dB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| shaft | 174.1 | 170.8 | 67.4 | 47.9 | 19.5 | 75.6 | 57.1 | 18.5 | 86.7 | 65.7 | 20.9 |
| BPF | 522.4 | 512.5 | 65.3 | 43.9 | 21.3 | 81.3 | 52.8 | 28.5 | 75.2 | 53.7 | 21.5 |
| 2×BPF | 1044.8 | 1025.0 | 63.1 | 28.9 | 34.2 | 65.3 | 37.7 | 27.5 | 70.7 | 39.2 | 31.4 |
| 3×BPF | 1567.2 | 1537.6 | 53.9 | 27.9 | 25.9 | 56.6 | 36.0 | 20.5 | 63.8 | 46.6 | 17.2 |
| 4×BPF | 2089.5 | 2050.1 | 61.1 | 45.1 | 16.0 | 57.5 | 42.6 | 14.9 | 65.0 | 51.9 | 13.1 |
| 5×BPF | 2611.9 | 2562.6 | 61.2 | 28.9 | 32.2 | 58.4 | 30.3 | 28.1 | 62.7 | 37.2 | 25.5 |
| electrical | 1044.8 | 1025.0 | 63.1 | 28.9 | 34.2 | 65.3 | 37.7 | 27.5 | 70.7 | 39.2 | 31.4 |

The strongest other peaks of the bottom microphone's spectrum, loudest first: each a band standing 6 dB or more above the floor around it, the median of the bands within a sixth of an octave either side, none within a listed tone's reach, and none within a louder peak's, as a tone spread by a wandering speed is one peak.

| Frequency (Hz) | Level (dB) | Against the shaft |
|---:|---:|---:|
| 6246.1 | 81.4 | 35.87 × shaft |
| 6070.3 | 66.9 | 34.86 × shaft |
| 12486.3 | 66.7 | 71.71 × shaft |
| 6583.0 | 66.4 | 37.81 × shaft |
| 5885.7 | 63.5 | 33.80 × shaft |

### The noise across the run

Every recorded window in the order measured, 15 in all, one column each: the silence, each dwell, an unsettled or aborted one too, marked ×, and the silence after; a zero records nothing. The colour of each 1/24-octave band is the greatest of the bands of the window's spectrum that fall in it, from the same Hann windows as at the loudest point, 2.93 Hz each, so that the colours read on its spectrum's scale and a tone keeps its level at every frequency; broadband noise reads a dB or two above its level per band. One scale serves all the run's microphones, a colour every 5 dB from 5 dB, at or below its quietest band, to 105 dB, above its loudest, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); a band of zeros is drawn at the floor. Rules part the sweeps and, finer, the legs. On each dwell's column, short white marks at its shaft, BPF and 2×BPF from its measured speed, from the bottom up; the shaft's alone without blades.

**The top microphone's noise across the run.** 15 windows.

![The top microphone's noise across the run](charts/2026-12-21_1901_std3f100_44_noise_map_top.svg)

**The plane microphone's noise across the run.** 15 windows.

![The plane microphone's noise across the run](charts/2026-12-21_1901_std3f100_45_noise_map_plane.svg)

**The bottom microphone's noise across the run.** 15 windows.

![The bottom microphone's noise across the run](charts/2026-12-21_1901_std3f100_46_noise_map_bottom.svg)

### The wake's loading

The wake is the SDP810's mean at the mouth -- the P+ barb's open end, facing up into the wake -- less its zero line, straight between the zeros either side of each dwell, × 966 ÷ p for the window's pressure p in hPa: Sensirion calibrates the part at 966 hPa, so in a room at p hPa it reads p ÷ 966 of the true pressure (protocol.md, "Analysis"), here × 0.9484 to 0.9485.

By momentum theory the total-pressure rise at the mouth is the **local loading** of the ring of the disc its air came through.

The mouth, 15 mm from the motor's axis and 102 mm above the base (config.json's `stand.wake_radius_mm` and `stand.wake_height_mm`), lies 48 mm below the propeller's plane, 0.96 R for the 100 mm of config.json's `propeller.diameter_mm`; there the slipstream has narrowed to 0.769 of its radius at the disc (actuator-disc theory, tools/stand.py's contraction), so the air at the mouth came through the disc at r = 19.5 mm, **r/R = 0.39**.

The **average loading** is the thrust from the zero line over the disc's area, T ÷ (π D² ÷ 4); the **ratio**, the wake over it, is that ring's share of the load: above 1 the ring carries more than the average, below 1 less. Both rest on config.json's diameter, 100 mm: the average loading goes as 1 ÷ D², so a diameter 1 % off moves every ratio 2 %, and r/R about 1 %; the print's own diameter is worth measuring. A dwell is given a ratio only where its average loading is at least 4 times each zero's uncertainty under it, so that neither zero alone moves the ratio by more than a quarter: the wake's, ±0.5 Pa, so 2 Pa at least; and the cell's, the largest step from one zero to the next in the dwell's sweep, which the zero line, straight between them, may have put anywhere: sweep 1's 1.190 g, its zero after flagged `zero_drift`, 1.49 Pa at this diameter, so 5.95 Pa (*The zeros*). 3 dwell(s) lie under it and have no ratio. Across the settled points the ratio runs 0.88 to 1.22; the run's, the wakes summed over the average loadings summed, so that each point counts by its load, is **1.157**; one sweep, so no spread to check: bring-up expects the sweeps to agree within a few percent.

**The wake against speed.** Each dwell's wake, its legs and sweeps as the speed charts draw them, an unsettled dwell too. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers, its wake the motor's own. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against speed](charts/2026-12-21_1901_std3f100_47_wake_against_speed.svg)

**The wake against thrust.** Each dwell's wake against its thrust from the zero line. The base, a baseline, makes no thrust, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against thrust](charts/2026-12-21_1901_std3f100_48_wake_against_thrust.svg)

**The local loading against thrust.** Each dwell's ratio, its wake over its average loading, T ÷ (π D² ÷ 4), against its thrust; the dotted line is the average, 1. The base, a baseline, makes no thrust and has no ratio, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The local loading against thrust](charts/2026-12-21_1901_std3f100_49_local_loading_against_thrust.svg)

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

**Against the base at equal speed.** `2026-12-22_2038_base080`'s wake at each settled point's measured speed, interpolated; "no base" outside its range. A baseline is set against the speed alone: it makes no thrust, and its wake, the motor's own, is the background the propeller's stands on.

<details>
<summary>The wake against the base: 12 rows</summary>

| Target (RPM) | Speed (RPM) | Wake (Pa) | Base (Pa) | Δ wake (Pa) |
|---:|---:|---:|---:|---:|
| 2200 | 2200 | 1.68 | 0.00 | 1.68 |
| 2950 | 2951 | 3.60 | 0.00 | 3.60 |
| 3700 | 3700 | 5.13 | 0.00 | 5.14 |
| 4450 | 4450 | 8.41 | 0.00 | 8.42 |
| 5200 | 5200 | 10.92 | 0.00 | 10.91 |
| 5950 | 5950 | 16.36 | 0.02 | 16.34 |
| 6700 | 6696 | 18.52 | 0.02 | 18.50 |
| 7450 | 7451 | 26.73 | 0.03 | 26.70 |
| 8200 | 8199 | 33.01 | 0.03 | 32.98 |
| 8950 | 8950 | 39.36 | 0.03 | 39.33 |
| 9700 | 9700 | 46.94 | 0.02 | 46.92 |
| 10450 | 10448 | 52.87 | 0.02 | 52.85 |

</details>

**What the wake cannot tell.** The mouth reads one ring of the disc, at one place round it, not the disc: the ratio says how that ring is loaded against the average, not how the rest of the disc is. Swirl meets the mouth at about 10-30° (an estimate), and its own dynamic pressure adds tan² of that angle to the reading, about 3 % at 10° and 33 % at 30°; the bare barb reads within 1 % only within about ±20° of the flow, a coned sleeve within ±28° (Gracey; stand.md recommends the sleeve); turbulence adds a few percent, which no dwell's mean removes; the motor and its seat bend the wake's core, so the ring is an estimate from actuator-disc theory, not a measurement; and the probe itself sounds in each wake. So the ratio's absolute value carries these errors: propellers are set against each other at equal diameter, where the mouth samples the same ring and meets them alike.

### Vibration

Each dwell's vibration, each axis's RMS less its mean in mg, in the stand's axes as the board wrote them: points.csv's, the analyzer's own from the dwell's file under vibration/ where it read one. It is the stand's safety view: a print that cracks or a seat that loosens shakes here first. A dwell some of whose samples sit at the sensor's rail, ±16 g, its full scale, was clipped there, so its RMS reads low: a lower bound, marked with an open triangle in the charts and ≥ in the table, with the share of its samples at the rail, counted on each axis in its file; where the analyzer read no file for it, the board's `vibration_full_scale` warning inside its window marks all three of its axes so, as the warning names no axis and counts no sample, its share then "warned". The largest: y 11,026 mg at 5,950 RPM, `sweep 1, down leg, point 4 (5950 RPM)`, 13.8 % of its samples at the rail, so at least that; the base's largest at that speed 212 mg. 6 dwells of 13 reached the rail: `sweep 1, up leg, point 4 (6700 RPM)`, `sweep 1, up leg, point 6 (9700 RPM)`, `sweep 1, up leg, point 7 (11200 RPM)`, `sweep 1, down leg, point 1 (10450 RPM)`, `sweep 1, down leg, point 2 (8950 RPM)`, `sweep 1, down leg, point 4 (5950 RPM)`.

The run's watch and ceiling: neither: config.json has no `vibration` member, as an experiment begun on a firmware before the vibration's watch and ceiling. With no ceiling, the table's column of it is a dash. The watch's column is its largest excursion in the dwell as a share of its band, points.csv's, 1 at the band's edge, where the rule fires once held.

> **The down leg shakes harder:** at 2,951 and 4,450 RPM its largest RMS, 3,080 and 4,626 mg, is 7.0 and 5.8 times the up leg's interpolated at that speed, 438 and 803 mg, past 2 times: the print or its seat may have changed at the top. Inspect it before it runs again. At 5,950 RPM the down leg reads past twice the up leg's too, but a dwell there or beside it reached the rail, so the ratio of two lower bounds is not decided.

**The vibration against speed.** Each axis's RMS in mg against the speed, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line, over the run's speeds alone.

![The vibration against speed](charts/2026-12-21_1901_std3f100_50_vibration_against_speed.svg)

**The vibration against thrust.** Each axis's RMS in mg against the thrust from the zero line, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound.

![The vibration against thrust](charts/2026-12-21_1901_std3f100_51_vibration_against_thrust.svg)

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
| `the silence` | – | – | 0.214 | – | 0.0234 | 9.1314 | – | 58.25 | 58.53 | 60.80 | – | – |  | ✓ |
| `sweep 1, up leg, point 1 (2200 RPM)` | 2199.9 | 1.8 (1.2 to 1.9) | 0.655 | 0.438 | 0.0718 | 9.1259 | 4.1 (2.6 to 4.2) | 65.14 | 69.28 | 66.38 | 1.685 | 33.7 |  | ✓ |
| `sweep 1, up leg, point 2 (3700 RPM)` | 3700.2 | 4.0 (3.4 to 4.1) | 1.408 | 1.189 | 0.1544 | 9.1164 | 3.3 (2.9 to 3.5) | 72.88 | 76.45 | 75.93 | 5.134 | 33.7 |  | ✓ |
| `sweep 1, up leg, point 3 (5200 RPM)` | 5199.6 | 8.4 (7.9 to 8.6) | 2.920 | 2.701 | 0.3210 | 9.0970 | 3.1 (2.9 to 3.2) | 82.48 | 84.07 | 81.46 | 10.916 | 33.9 |  | ✓ |
| `sweep 1, up leg, point 4 (6700 RPM)` | 6695.7 | 14.6 (14.2 to 14.9) | 5.818 | 5.597 | 0.6423 | 9.0576 | 2.61 (2.54 to 2.66) | 83.99 | 87.30 | 88.79 | 18.519 | 33.9 |  | ✓ |
| `sweep 1, up leg, point 5 (8200 RPM)` | 8198.9 | 21.9 (21.5 to 22.2) | 9.858 | 9.636 | 1.0953 | 9.0004 | 2.27 (2.24 to 2.31) | 86.11 | 87.41 | 91.97 | 33.011 | 34.0 |  | ✓ |
| `sweep 1, up leg, point 6 (9700 RPM)` | 9699.7 | 30.7 (30.4 to 31.1) | 16.121 | 15.900 | 1.8088 | 8.9123 | 1.93 (1.91 to 1.96) | 89.68 | 88.19 | 95.54 | 46.940 | 34.2 |  | ✓ |
| `sweep 1, up leg, point 7 (11200 RPM)` | 10787.4 | 38.4 (38.3 to 39.0) | 22.580 | 22.358 | 2.5596 | 8.8219 | 1.72 (1.71 to 1.74) | 93.01 | 91.47 | 98.08 | 56.602 | 35.4 | `unsettled, throttle_limited, near_power` | ✓ |
| `sweep 1, down leg, point 1 (10450 RPM)` | 10447.7 | 35.8 (35.6 to 36.8) | 20.333 | 20.109 | 2.2968 | 8.8526 | 1.78 (1.77 to 1.83) | 92.11 | 90.68 | 98.20 | 52.874 | 35.0 |  | ✓ |
| `sweep 1, down leg, point 2 (8950 RPM)` | 8950.4 | 26.5 (26.2 to 27.4) | 12.721 | 12.496 | 1.4200 | 8.9583 | 2.12 (2.09 to 2.19) | 87.73 | 88.62 | 93.30 | 39.358 | 35.1 |  | ✓ |
| `sweep 1, down leg, point 3 (7450 RPM)` | 7451.0 | 18.0 (17.4 to 18.6) | 7.477 | 7.253 | 0.8281 | 9.0292 | 2.48 (2.40 to 2.56) | 84.07 | 86.79 | 90.59 | 26.727 | 34.4 |  | ✓ |
| `sweep 1, down leg, point 4 (5950 RPM)` | 5950.3 | 11.8 (11.1 to 12.3) | 4.424 | 4.201 | 0.4877 | 9.0724 | 2.8 (2.6 to 2.9) | 84.09 | 85.96 | 86.91 | 16.361 | 34.1 |  | ✓ |
| `sweep 1, down leg, point 5 (4450 RPM)` | 4449.9 | 7.7 (6.8 to 8.0) | 2.086 | 1.864 | 0.2291 | 9.1063 | 4.1 (3.6 to 4.3) | 79.61 | 81.69 | 84.03 | 8.413 | 33.3 |  | ✓ |
| `sweep 1, down leg, point 6 (2950 RPM)` | 2950.6 | 4.3 (3.2 to 4.4) | 0.998 | 0.777 | 0.1094 | 9.1205 | 5.5 (4.1 to 5.7) | 72.51 | 74.56 | 76.42 | 3.603 | 33.1 |  | ✓ |
| `the silence after` | – | 0.089 | 0.213 | – | 0.0233 | 9.1308 | – | 54.74 | 55.27 | 57.69 | – | – | `room_changed` | ✓ |

### The room

Each microphone's A-weighted level in the silence before the sweeps and in the silence after them, from the WAV files, less the position's offset; the floor is their energy mean, or one silence's level alone, and more than 3 dB between them is a change.

| Microphone | The silence dB(A) | The silence after dB(A) | Change (dB) | Floor dB(A) | Changed |
|---|---:|---:|---:|---:|---|
| top | 58.25 | 54.74 | -3.51 | 56.84 | **yes** |
| plane | 58.53 | 55.27 | -3.25 | 57.20 | **yes** |
| bottom | 60.80 | 57.69 | -3.11 | 59.51 | **yes** |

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

## `2026-12-23_1506_usual_propeller`

**Run:** `standard, 100 mm, 11.9 V (usual_propeller)`, as the legends and tables name it.

> **The room changed:** between the silence and the silence after, bottom 3.1 dB louder. Its floor, their energy mean, held at neither end: equipment started or stopped nearby?

- **Kind:** `propeller`
- **Name:** `usual_propeller`
- **Propeller:** `standard`
- **Diameter:** 100 mm (config.json's `propeller.diameter_mm`; the wake's average loading, ratio and r/R rest on it)
- **State:** `done`
- **Firmware:** `0.8.32d6d73`
- **Started:** `2026-12-23T15:06:47-05:00`
- **Sweeps:** `1`
- **Dwell:** `10 s`
- **Zero at the top's turn:** yes: each sweep set to stop for a zero between its legs
- **Description:** `testf or 12V`
- **Where:** `propellers/standard_3fins_100mm_12V_data`
- **Sensors:** cell: calibrated; wake: `SDP810-500Pa`; vibration: yes; microphones: `top, plane, bottom`
- **Microphones' recordings:** all 51 read one bit late by this firmware and put right here, so that each level is 6.02 dB below points.csv's; lower still in the 13 loud enough to pass half of the microphone's full scale, where such a file turns the sign: 318,648 samples turned back
- **Supply:** 11,879 mV, near the 12 V setting; the charger 3,000 mA; the motor's unloaded top 34,449 RPM (kv × V)
- **Limits at the experiment's voltage:** the throttle ceiling 1040 of 1999 (while armed, the board works it out again at each INA226 result from the loaded voltage, so under load it was higher by the supply's sag); the soft limit 26.73 W; the range rule at 101.67 g lifting, -78.33 g pushing; the force stop at 121.67 g lifting, -98.33 g pushing; the cell rated 100 g; the propeller weighed -0.164 g, declared 1.6 g, 1.8 g apart: a lead caught, a stale tare, or a part weighed with it
- **Thrust's floor:** 0.1 g (`watch_thrust_floor_g`): a thrust sample must also be this far from its median
- **Vibration's watch and ceiling:** the watch stops a dwell when an axis's 50 ms level runs over 100 % above its median, and at least 1 g above it, for 0.5 s; the ceiling stops the motor wherever it turns at 11 g RMS over 0.5 s on any axis (the experiment's own, config.json's `vibration`)
- **Room's temperature:** the SHT45's plus -3 °C (`calibration.room_temperature_offset_c` in config.json): points.csv's room temperature and humidity are the room's, as the board corrected them
- **Room's floor:** top 56.2, plane 56.5, bottom 58.5 dB(A), the energy mean of the two silences
- **Air:** ρ 1.1738 to 1.1865 kg/m³ over the run (CIPM-2007), from 1011.72 to 1011.79 hPa, 22.02 to 24.96 °C and 62.7 to 68.5 % over its 20 windows: from the BMP280's pressure as read -- its offset, `calibration.room_pressure_offset_pa`, is 0 Pa, not yet set against a weather station (bring-up, "The room's air") -- and the room's temperature and humidity, the SHT45's plus -3 °C
- **Base:** `2026-12-22_2038_base080` (from `--base`; drawn in grey)

**The run:** 12 of the 15 dwells recorded settled, of 18 planned; 3 did not, aimed at 11,200, 12,700 and 11,950 RPM and reaching 10,898, 10,833 and 10,873 RPM; all throttle-limited, the throttle ceiling 1040 of 1999 at the run's voltage, the throttle over each 1,074 on average and 1,075 to 1,077 at most (a greatest above it where the ceiling rose as the loaded supply sagged), about 6.2 V to the motor on average; the top reached 10,898 RPM, 40.5 g, 24.5 W, a dwell that did not settle; the climb ended: two points in a row unsettled, the last at 12,700 RPM. No speed was measured settled on both legs, so a leg's offset cannot be told from the speed's own effect: each point is one leg's.

### The board's numbers

✗ **1 of 390 numbers disagree** with what the files give:

- `sweep 1, up leg, point 5 (8200 RPM): vibration_lost: points.csv 552 samples, recomputed 539 samples (13 samples; allowed 0)`

**The zero:** points.csv's thrust, idle draw and wake agree reckoned against the last zero before each window, as the board writes them; against the zero line, 30 of the 56 would disagree.

32 cells are empty in points.csv and in the files alike, a part that was missing: consistent, and not counted as numbers compared. The room's air and the watch's columns are in no other file, so are never checked.

### The board's report

✓ **results.json agrees.** All 263 of its members compared agree with the analyzer's own working of the same points.csv, config.json, events.csv and files: counts, words and copied numbers equal, worked-out numbers within half a unit in the sixth significant digit it printed.

### Files

✓ 76 files; index.csv names every recording present and each one it names is there.

**Notes:**

* `config.json's id is 2026-12-23_1506_usual_propeller, its folder standard_3fins_100mm_12V_data`

telemetry.csv: 6421 lines over 321.0 s, 0 dropped. Microphone offsets: `none in config.json's calibration: 0 dB assumed`.

### Board health

The main board's own state, once a second, from health.csv: 320 rows over 320 s. The CPU's load is the share of each second its busier core spent outside its FreeRTOS idle task, each core's own beside it: core 0 runs the system's work, the Wi-Fi, the card, the web server and the display, and core 1 the measurement's, the DShot line, the sensors and the main loop; the chip's temperature is its own sensor's, the silicon's, above the board's.

✓ Nothing to flag: internal RAM stayed at 48 KB or more, the busier core under 90 % or there for a second at most, the chip at 70 °C or less.

**The board's health over the run.** Each value as read once a second, a long run's lines thinned to each stretch's least and greatest, core 0's load muted under core 1's, the internal RAM's least since boot muted under what was free; the flags' thresholds dotted; the silences and the legs shaded, from points.csv.

![The board's health over the run](charts/2026-12-23_1506_usual_propeller_52_board_health.svg)

| Value | Least | Greatest | Mean | Rows |
|---|---:|---:|---:|---:|
| CPU load, the busier core (%) | 40.8 | 60.3 | 52.9 | 320 |
| Core 0 load, the system's (%) | 5.0 | 54.7 | 15.8 | 320 |
| Core 1 load, the measurement's (%) | 40.8 | 60.3 | 52.9 | 320 |
| Internal RAM free (KB) | 138 | 154 | 146.1 | 320 |
| Internal RAM, least since boot (KB) | 132 | 132 | 132.0 | 320 |
| PSRAM free (KB) | 18351 | 18355 | 18353.9 | 320 |
| Chip temperature (°C) | 30.1 | 34.1 | 32.1 | 320 |

The internal RAM's lowest during the run, 138 KB, comes from the once-a-second reads of what was free: the heaps' low-water marks, summed, fell no lower during the run. A mark counts only where it fell during the run: before the boot's first row it may be the boot's own.

### Against speed

**Thrust against speed.** Thrust from the zero line, straight between the zeros either side of each dwell. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Thrust against speed](charts/2026-12-23_1506_usual_propeller_53_thrust_against_speed.svg)

**Electrical power against speed.** The mean of V × I at the ESC, from the INA226's results in each window. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Electrical power against speed](charts/2026-12-23_1506_usual_propeller_54_power_against_speed.svg)

**The top microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The top microphone's A-weighted level against speed](charts/2026-12-23_1506_usual_propeller_55_sound_top_against_speed.svg)

**The plane microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The plane microphone's A-weighted level against speed](charts/2026-12-23_1506_usual_propeller_56_sound_plane_against_speed.svg)

**The bottom microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The room changed by +3.1 dB between the silences at this microphone: the floor held at neither end. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The bottom microphone's A-weighted level against speed](charts/2026-12-23_1506_usual_propeller_57_sound_bottom_against_speed.svg)

### Against the base

The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), at each settled point's mean speed, interpolated between its own two nearest settled points, or its end point's own where the point's speed lies within 1 % past it, the same target measured again; "no base" outside its range, as nothing is extrapolated. Each point is the mean of its legs and sweeps, its leg the one its dwells were on, "both" where they were on each; "less idle" is the electrical power less the ESC's idle draw, from the zero line. Against a baseline, the thrust in grams alone: a baseline makes no thrust, and a share of its thrust, the cell's noise, would say nothing. Against the motor alone, Δ power is the power the propeller adds to the unloaded motor's, and it also carries the load's own losses in the motor's windings and the ESC, which grow with the current: so the propeller's own thrust per watt, its thrust over Δ less idle, is the propeller's and the drive's together, not the propeller's at its shaft; the run's own g/W less idle, less the base's, would set its thrust against the cell's noise. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

The base ran at 8.96 V and this run at 11.88 V, more than 10 % apart, past what the board's setup check warns of: the ESC's idle draw was 0.210 W at the base's voltage and 0.298 W at this run's, so the base's power and sound are a drive's at 9.0 V, and each delta sets this run against them: the drive's own losses and noise at 11.9 V were not measured.

| Target (RPM) | Speed (RPM) | Leg | Thrust (g) | Base (g) | Δ thrust (g) | Power (W) | Base (W) | Δ power (W) | Δ power (%) | Δ less idle (W) | Δ less idle (%) | Thrust ÷ Δ less idle (g/W) | Δ top (dB) | Δ plane (dB) | Δ bottom (dB) |
|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | up | 2.3 (2.1 to 2.3) | 0.9 (0.5 to 0.9) | 1.4 (1.1 to 1.8) | 0.80 | 0.52 | 0.29 | 54.9 | 0.20 | 65.4 | 11.5 (10.3 to 11.6) | -2.99 | -2.58 | -1.92 |
| 2950 | 2950 | down | 3.5 (3.3 to 3.5) | 0.56 (0.49 to 0.57) | 2.9 (2.7 to 3.0) | 1.11 | 0.59 | 0.52 | 89.2 | 0.44 | 116.5 | 7.9 (7.4 to 8.0) | -0.47 | -0.83 | 1.68 |
| 3700 | 3700 | up | 4.7 (4.4 to 4.7) | 0.8 (0.5 to 0.9) | 3.8 (3.6 to 4.2) | 1.63 | 0.72 | 0.92 | 127.8 | 0.83 | 164.3 | 5.6 (5.3 to 5.7) | -1.34 | -1.97 | 0.98 |
| 4450 | 4449 | down | 7.0 (6.8 to 7.1) | 0.55 (0.49 to 0.57) | 6.4 (6.2 to 6.6) | 2.19 | 0.79 | 1.40 | 177.8 | 1.32 | 227.3 | 5.3 (5.2 to 5.4) | 0.98 | -0.56 | 2.67 |
| 5200 | 5200 | up | 8.9 (8.7 to 8.9) | 0.8 (0.5 to 0.9) | 8.0 (7.8 to 8.4) | 3.20 | 0.93 | 2.26 | 242.1 | 2.18 | 300.7 | 4.07 (3.97 to 4.10) | 2.39 | 1.81 | 4.66 |
| 5950 | 5951 | down | 12.2 (12.0 to 12.3) | 0.55 (0.50 to 0.57) | 11.6 (11.4 to 11.8) | 4.31 | 1.02 | 3.28 | 320.4 | 3.20 | 392.0 | 3.81 (3.76 to 3.83) | 3.05 | 1.90 | 6.51 |
| 6700 | 6700 | up | 14.8 (14.7 to 14.9) | 0.8 (0.5 to 0.9) | 14.1 (13.8 to 14.4) | 5.96 | 1.19 | 4.77 | 399.6 | 4.68 | 476.2 | 3.17 (3.13 to 3.19) | 1.73 | 1.92 | 5.43 |
| 7450 | 7452 | down | 19.1 (18.9 to 19.2) | 0.55 (0.50 to 0.58) | 18.5 (18.4 to 18.7) | 7.88 | 1.25 | 6.63 | 528.8 | 6.54 | 626.2 | 2.92 (2.90 to 2.93) | 3.51 | 1.23 | 6.92 |
| 8200 | 8199 | up | 22.4 (22.2 to 22.5) | 0.8 (0.5 to 0.9) | 21.6 (21.3 to 22.0) | 10.25 | 1.45 | 8.80 | 608.0 | 8.71 | 704.2 | 2.57 (2.55 to 2.58) | 8.84 | 7.16 | 11.80 |
| 8950 | 8953 | down | 27.1 (27.0 to 27.3) | 0.45 (0.40 to 0.48) | 26.7 (26.5 to 26.9) | 13.44 | 1.47 | 11.97 | 815.1 | 11.88 | 943.4 | 2.28 (2.28 to 2.30) | 14.92 | 5.45 | 15.49 |
| 9700 | 9699 | up | 31.6 (31.5 to 31.7) | 0.5 (0.3 to 0.6) | 31.1 (30.8 to 31.4) | 16.78 | 1.68 | 15.10 | 896.3 | 15.01 | 1018.0 | 2.10 (2.10 to 2.11) | 13.80 | 6.58 | 13.50 |
| 10450 | 10449 | down | 37.0 (36.9 to 37.2) | 0.42 (0.38 to 0.46) | 36.6 (36.5 to 36.8) | 21.56 | 1.70 | 19.86 | 1166.5 | 19.77 | 1323.8 | 1.87 (1.87 to 1.88) | 12.10 | 6.72 | 12.80 |

### Which is louder

Each settled point against the base, `2026-12-22_2038_base080`, at equal thrust, equal electrical power and equal speed: the base's value at the point's speed interpolated between its two settled points nearest in speed, and at its thrust or power between the two of its settled points, next to each other in the order of their speeds, that hold the point's thrust or power between them; none outside its range, as nothing is extrapolated, nor where the base's thrust or power turns back as its speed rises and two stretches of it hold the point's. A verdict is the same when every delta is exactly 0; no difference when every delta lies within the sweeps' scatter at its point, the larger of this experiment's there and the base's at its two neighbours; else louder or quieter when every delta has that sign, else mixed. Each level is the mean in dB of a point's dwells, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the microphones' mean is the energy mean of the levels at the top, plane and bottom microphones, which both have. As the base, `2026-12-22_2038_base080`, is a baseline, the two are compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background. A level within 3 dB of its room's floor, the energy mean of its two silences' levels, is mostly the room's and the microphones' own noise, and only a bound: a delta against a base there is at least what it reads, one of this experiment's there at most, and with both there says nothing; such points are left out of a verdict that has others.

- Over the range of speed the 7 runs against this base share, each end widened by 1 %, so that their headlines read alike. At equal speed (3,700 to 4,449 RPM, 2 points): mixed on the microphones' mean, from -0.89 to +0.94 dB(A), +0.02 on average, 5.1 g more thrust (from +3.8 to +6.4 g) and 1.2 W more electrical power (from +0.9 to +1.4 W). With one sweep, there is no scatter to judge by. Above 18 kHz: quieter by 1.1 dB (from -0.7 to -1.5).

**Notes:**

* `the base 2026-12-22_2038_base080 is a baseline, compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background`

Every verdict: each level along each axis, at each microphone and at their mean, over the points the base covers, along this run's own range, not the range the runs against the base share, so a mean here may differ from its headline's.

| Axis | Level | Microphone | Points | Range | Mean Δ (dB) | Least Δ (dB) | Greatest Δ (dB) | Verdict |
|---|---|---|---:|---|---:|---:|---:|---|
| equal speed | A-weighted | top | 12 | 2,200 to 10,449 RPM | 4.71 | -2.99 | 14.92 | mixed, from -2.99 to +14.92 dB; one sweep, no scatter to judge by |
| equal speed | A-weighted | plane | 12 | 2,200 to 10,449 RPM | 2.24 | -2.58 | 7.16 | mixed, from -2.58 to +7.16 dB; one sweep, no scatter to judge by |
| equal speed | A-weighted | bottom | 12 | 2,200 to 10,449 RPM | 6.71 | -1.92 | 15.49 | mixed, from -1.92 to +15.49 dB; one sweep, no scatter to judge by |
| equal speed | A-weighted | mean | 12 | 2,200 to 10,449 RPM | 4.77 | -2.54 | 11.92 | mixed, from -2.54 to +11.92 dB; one sweep, no scatter to judge by |
| equal speed | unweighted | top | 7 | 2,950 to 10,449 RPM | 2.48 | -0.55 | 7.42 | mixed, from -0.55 to +7.42 dB; one sweep, no scatter to judge by; 5 points within 3 dB of a room's floor left out |
| equal speed | unweighted | plane | 12 | 2,200 to 10,449 RPM | 6.46 | 3.83 | 9.61 | louder; one sweep, no scatter to judge by |
| equal speed | unweighted | bottom | 9 | 2,950 to 10,449 RPM | 16.59 | 8.11 | 21.93 | louder; one sweep, no scatter to judge by; 3 points within 3 dB of a room's floor left out |
| equal speed | unweighted | mean | 11 | 2,950 to 10,449 RPM | 12.31 | 5.54 | 17.79 | louder; one sweep, no scatter to judge by; 1 point within 3 dB of a room's floor left out |
| equal speed | above 18 kHz | top | 12 | 2,200 to 10,449 RPM | 0.97 | -3.72 | 7.67 | mixed, from -3.72 to +7.67 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | plane | 12 | 2,200 to 10,449 RPM | 0.48 | -2.66 | 5.77 | mixed, from -2.66 to +5.77 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | bottom | 12 | 2,200 to 10,449 RPM | 0.81 | -3.46 | 4.20 | mixed, from -3.46 to +4.20 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | mean | 12 | 2,200 to 10,449 RPM | 0.66 | -2.81 | 4.80 | mixed, from -2.81 to +4.80 dB; one sweep, no scatter to judge by |

Every point's comparison: its speed, thrust and power, the microphones' mean dB(A), the base's at each axis and the delta, "no base" outside its range, and the loads' deltas, in their own units, as a share of a baseline's thrust, the cell's noise, would say nothing, and in place of a delta of g/W, which would set the thrust against that noise, the propeller's own thrust per watt, its thrust over its power less idle less the motor alone's, which also carries the drive's extra losses under its load. A thrust, and a value made from it, has in brackets the range its zeros allow where the cell's zero moved by more than 0.1 g, as "Against the base" says.

<details>
<summary>Each point against the base: 12 rows</summary>

| Target (RPM) | Speed (RPM) | Thrust (g) | Power (W) | dB(A), mean | Base at equal speed | Δ (dB) | Δ thrust at equal speed (g) | Δ electrical power at equal speed (W) | Thrust ÷ Δ less idle at equal speed, the propeller's own (g/W) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | 2.3 (2.1 to 2.3) | 0.80 | 68.51 | 71.05 | -2.54 | 1.4 (1.1 to 1.8) | 0.29 | 11.5 (10.3 to 11.6) |
| 2950 | 2950 | 3.5 (3.3 to 3.5) | 1.11 | 68.93 | 68.65 | 0.27 | 2.9 (2.7 to 3.0) | 0.52 | 7.9 (7.4 to 8.0) |
| 3700 | 3700 | 4.7 (4.4 to 4.7) | 1.63 | 75.52 | 76.41 | -0.89 | 3.8 (3.6 to 4.2) | 0.92 | 5.6 (5.3 to 5.7) |
| 4450 | 4449 | 7.0 (6.8 to 7.1) | 2.19 | 76.16 | 75.22 | 0.94 | 6.4 (6.2 to 6.6) | 1.40 | 5.3 (5.2 to 5.4) |
| 5200 | 5200 | 8.9 (8.7 to 8.9) | 3.20 | 82.23 | 79.68 | 2.56 | 8.0 (7.8 to 8.4) | 2.26 | 4.07 (3.97 to 4.10) |
| 5950 | 5951 | 12.2 (12.0 to 12.3) | 4.31 | 82.12 | 77.92 | 4.20 | 11.6 (11.4 to 11.8) | 3.28 | 3.81 (3.76 to 3.83) |
| 6700 | 6700 | 14.8 (14.7 to 14.9) | 5.96 | 86.14 | 82.86 | 3.28 | 14.1 (13.8 to 14.4) | 4.77 | 3.17 (3.13 to 3.19) |
| 7450 | 7452 | 19.1 (18.9 to 19.2) | 7.88 | 86.98 | 82.31 | 4.66 | 18.5 (18.4 to 18.7) | 6.63 | 2.92 (2.90 to 2.93) |
| 8200 | 8199 | 22.4 (22.2 to 22.5) | 10.25 | 89.14 | 79.31 | 9.83 | 21.6 (21.3 to 22.0) | 8.80 | 2.57 (2.55 to 2.58) |
| 8950 | 8953 | 27.1 (27.0 to 27.3) | 13.44 | 90.61 | 78.69 | 11.92 | 26.7 (26.5 to 26.9) | 11.97 | 2.28 (2.28 to 2.30) |
| 9700 | 9699 | 31.6 (31.5 to 31.7) | 16.78 | 92.51 | 80.78 | 11.73 | 31.1 (30.8 to 31.4) | 15.10 | 2.10 (2.10 to 2.11) |
| 10450 | 10449 | 37.0 (36.9 to 37.2) | 21.56 | 94.57 | 83.29 | 11.28 | 36.6 (36.5 to 36.8) | 19.86 | 1.87 (1.87 to 1.88) |

</details>

### Loudness against thrust and power

**The A-weighted level against thrust.** Each settled point's A-weighted level, from its WAV files through the board's A-weighting, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its thrust from the zero line, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against thrust](charts/2026-12-23_1506_usual_propeller_58_level_against_thrust.svg)

**The A-weighted level against electrical power.** Each settled point's A-weighted level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its electrical power, the mean of V × I at the ESC, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against electrical power](charts/2026-12-23_1506_usual_propeller_59_level_against_power.svg)

**Thrust per watt against thrust.** Each settled point's thrust per watt, the zero line's thrust over its electrical power less the ESC's idle draw, against its thrust, the fair way to read it, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![Thrust per watt against thrust](charts/2026-12-23_1506_usual_propeller_60_grams_per_watt_against_thrust.svg)

**The level above 18 kHz against speed.** Each settled point's level above 18 kHz, above most adults' hearing: unweighted, from 18 kHz to the file's Nyquist frequency, 24 kHz at 48,000 a second, from its Welch power, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response. Nothing above the Nyquist frequency is recorded. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers.

![The level above 18 kHz against speed](charts/2026-12-23_1506_usual_propeller_61_above_18khz_against_speed.svg)

**The blade-passing tone against speed.** Each settled point's blade-passing tone, 3 × its dwells' measured speed ÷ 60, its level the greatest band within 2 % of it, and at least a band either side, per band of 2.93 Hz, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers, its tone at the same order of its own speed.

![The blade-passing tone against speed](charts/2026-12-23_1506_usual_propeller_62_bpf_against_speed.svg)

### Sound per frequency

Each settled point's one-third-octave bands (IEC 61260-1, base ten), A-weighted, the mean in dB of its dwells: each band's power its bins' density × the bin width, from the same Welch power as the spectra, a bin straddling a band's edge shared in proportion, each bin weighted by the A-weighting its window's dB(A) comes from, so that each window's bands add up, by energy, to its A-weighted level. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The levels are in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. A band with no power is drawn at the scale's floor, one without a value left blank. The unweighted bands are in point_bands.csv.

**The A-weighted one-third-octave bands.** 12 settled points, in speed order; a colour every 5 dB from -5 to 90 dB(A).

![The A-weighted one-third-octave bands](charts/2026-12-23_1506_usual_propeller_63_third_octave_map.svg)

**Each band against the base at equal speed.** Each band's delta, its A-weighted level less the base's, `2026-12-22_2038_base080`'s, at the point's speed, interpolated between the base's two settled points nearest in speed: red where this experiment is louder, blue where it is quieter, on a scale symmetric about 0 in steps of 5 dB, each centred on a multiple of it, to ±32.5 dB, which 90 % of the deltas lie within; a delta beyond it takes the end's colour; a cell with no base value, outside its range, hatched. An A-weighted delta equals the unweighted one only where the sound sits at the same frequencies on both sides: where a tone moves within its band, as tones do at equal thrust, the weighting's slope across the band moves the delta too, by up to the 3 to 6 dB it climbs across a band below 100 Hz. comparisons.csv holds both.

![Each band against the base at equal speed](charts/2026-12-23_1506_usual_propeller_64_band_deltas_at_equal_speed.svg)

### Spectra per point

Each settled point's spectra, a chart each in speed order: above, each microphone's spectrum, the mean in dB of its dwells', each 1/24-octave band the loudest of its 2.93 Hz bands (Welch's method, Hann windows of 16,384 samples at 48 kHz overlapping by half), as the noise across the run is, from 20 Hz to the Nyquist frequency, 24 kHz at 48,000 a second, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the region above 18 kHz, above most adults' hearing, shaded: the microphones are specified to 15 kHz, so a level there reads low, by an amount the part does not specify. The tones at the point's mean speed as dashed rules. Below, its one-third-octave bands, A-weighted, as steps, each microphone's dB(A), its dwells' mean, in the legend. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. Dotted, in each microphone's colour, the base's, `2026-12-22_2038_base080`'s, settled point nearest in speed within 5 %: a measured spectrum, not a blend of two, as the tones move with the speed.

<details>
<summary>Spectra per point: 12 charts</summary>

**The point of 2200 RPM.** 2,200 RPM measured, 1 dwell; dotted, the base's point of 2200 RPM, 2,200 RPM measured, +0.0 %.

![The point of 2200 RPM](charts/2026-12-23_1506_usual_propeller_65_point_spectrum.svg)

**The point of 2950 RPM.** 2,950 RPM measured, 1 dwell; the base has no settled point within 5 % of its speed, so it is not drawn.

![The point of 2950 RPM](charts/2026-12-23_1506_usual_propeller_66_point_spectrum.svg)

**The point of 3700 RPM.** 3,700 RPM measured, 1 dwell; dotted, the base's point of 3700 RPM, 3,699 RPM measured, -0.0 %.

![The point of 3700 RPM](charts/2026-12-23_1506_usual_propeller_67_point_spectrum.svg)

**The point of 4450 RPM.** 4,449 RPM measured, 1 dwell; dotted, the base's point of 4250 RPM, 4,250 RPM measured, -4.5 %.

![The point of 4450 RPM](charts/2026-12-23_1506_usual_propeller_68_point_spectrum.svg)

**The point of 5200 RPM.** 5,200 RPM measured, 1 dwell; dotted, the base's point of 5200 RPM, 5,199 RPM measured, -0.0 %.

![The point of 5200 RPM](charts/2026-12-23_1506_usual_propeller_69_point_spectrum.svg)

**The point of 5950 RPM.** 5,951 RPM measured, 1 dwell; dotted, the base's point of 5750 RPM, 5,750 RPM measured, -3.4 %.

![The point of 5950 RPM](charts/2026-12-23_1506_usual_propeller_70_point_spectrum.svg)

**The point of 6700 RPM.** 6,700 RPM measured, 1 dwell; dotted, the base's point of 6700 RPM, 6,700 RPM measured, -0.0 %.

![The point of 6700 RPM](charts/2026-12-23_1506_usual_propeller_71_point_spectrum.svg)

**The point of 7450 RPM.** 7,452 RPM measured, 1 dwell; dotted, the base's point of 7250 RPM, 7,250 RPM measured, -2.7 %.

![The point of 7450 RPM](charts/2026-12-23_1506_usual_propeller_72_point_spectrum.svg)

**The point of 8200 RPM.** 8,199 RPM measured, 1 dwell; dotted, the base's point of 8200 RPM, 8,199 RPM measured, -0.0 %.

![The point of 8200 RPM](charts/2026-12-23_1506_usual_propeller_73_point_spectrum.svg)

**The point of 8950 RPM.** 8,953 RPM measured, 1 dwell; dotted, the base's point of 8750 RPM, 8,749 RPM measured, -2.3 %.

![The point of 8950 RPM](charts/2026-12-23_1506_usual_propeller_74_point_spectrum.svg)

**The point of 9700 RPM.** 9,699 RPM measured, 1 dwell; dotted, the base's point of 9700 RPM, 9,699 RPM measured, +0.0 %.

![The point of 9700 RPM](charts/2026-12-23_1506_usual_propeller_75_point_spectrum.svg)

**The point of 10450 RPM.** 10,449 RPM measured, 1 dwell; dotted, the base's point of 10250 RPM, 10,250 RPM measured, -1.9 %.

![The point of 10450 RPM](charts/2026-12-23_1506_usual_propeller_76_point_spectrum.svg)

</details>

### The loudest point

The settled dwell with the greatest A-weighted level at any microphone, each level as the charts take it: its loads, its levels, its spectra and its tones, set against the base at equal speed.

- **Dwell:** `sweep 1, down leg, point 2 (10450 RPM)`, 10,449 RPM measured
- **Loads:** thrust 37.0 (36.9 to 37.2) g by the zeros either side; electrical power 21.6 W; 21.3 W less the ESC's idle draw; 1.74 (1.74 to 1.75) g/W less idle
- **Levels:** top 91.5 dB(A), 95.9 dB unweighted; plane 90.3 dB(A), 100.4 dB unweighted; bottom 97.9 dB(A), 113.2 dB unweighted; the loudest at the bottom microphone
- **Louder, not settled:** `sweep 1, up leg, point 8 (12700 RPM)`, 10,833 RPM measured, `unsettled, throttle_limited`: bottom 98.7 dB(A), 0.9 dB above the loudest point's; it did not settle, so it is no point of the comparisons
- **Base:** `2026-12-22_2038_base080`'s `sweep 1, down leg, point 7 (10250 RPM)`, 10,250 RPM measured, -1.9 %

**The loudest point's spectrum.** Welch's method over the whole recording, Hann windows of 16,384 samples at 48 kHz, as long at another rate, overlapping by half: the level in each band of 2.93 Hz, a tone at its own level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The base, `2026-12-22_2038_base080`, at its `sweep 1, down leg, point 7 (10250 RPM)`, as thinner grey lines beneath, each microphone's. The tones from the measured speed, 10,449 RPM, as dashed rules.

![The loudest point's spectrum](charts/2026-12-23_1506_usual_propeller_77_loudest_spectrum.svg)

Each tone's level, the greatest band within 2 % of its frequency, and at least a band either side, at each microphone: the base's at the same order of its own measured speed, and the difference, the experiment less the base.

| Tone | Frequency (Hz) | Base frequency (Hz) | top (dB) | top, base (dB) | top, Δ (dB) | plane (dB) | plane, base (dB) | plane, Δ (dB) | bottom (dB) | bottom, base (dB) | bottom, Δ (dB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| shaft | 174.2 | 170.8 | 69.2 | 47.9 | 21.3 | 77.5 | 57.1 | 20.5 | 88.4 | 65.7 | 22.6 |
| BPF | 522.5 | 512.5 | 66.2 | 43.9 | 22.3 | 82.5 | 52.8 | 29.7 | 76.1 | 53.7 | 22.3 |
| 2×BPF | 1044.9 | 1025.0 | 63.7 | 28.9 | 34.8 | 66.8 | 37.7 | 29.1 | 72.1 | 39.2 | 32.9 |
| 3×BPF | 1567.4 | 1537.6 | 52.9 | 27.9 | 24.9 | 55.3 | 36.0 | 19.3 | 64.8 | 46.6 | 18.2 |
| 4×BPF | 2089.9 | 2050.1 | 59.7 | 45.1 | 14.6 | 57.9 | 42.6 | 15.3 | 64.6 | 51.9 | 12.6 |
| 5×BPF | 2612.3 | 2562.6 | 60.9 | 28.9 | 32.0 | 57.8 | 30.3 | 27.5 | 62.5 | 37.2 | 25.3 |
| electrical | 1044.9 | 1025.0 | 63.7 | 28.9 | 34.8 | 66.8 | 37.7 | 29.1 | 72.1 | 39.2 | 32.9 |

The strongest other peaks of the bottom microphone's spectrum, loudest first: each a band standing 6 dB or more above the floor around it, the median of the bands within a sixth of an octave either side, none within a listed tone's reach, and none within a louder peak's, as a tone spread by a wandering speed is one peak.

| Frequency (Hz) | Level (dB) | Against the shaft |
|---:|---:|---:|
| 6410.2 | 63.5 | 36.81 × shaft |

### The noise across the run

Every recorded window in the order measured, 17 in all, one column each: the silence, each dwell, an unsettled or aborted one too, marked ×, and the silence after; a zero records nothing. The colour of each 1/24-octave band is the greatest of the bands of the window's spectrum that fall in it, from the same Hann windows as at the loudest point, 2.93 Hz each, so that the colours read on its spectrum's scale and a tone keeps its level at every frequency; broadband noise reads a dB or two above its level per band. One scale serves all the run's microphones, a colour every 5 dB from 5 dB, at or below its quietest band, to 105 dB, above its loudest, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); a band of zeros is drawn at the floor. Rules part the sweeps and, finer, the legs. On each dwell's column, short white marks at its shaft, BPF and 2×BPF from its measured speed, from the bottom up; the shaft's alone without blades.

**The top microphone's noise across the run.** 17 windows.

![The top microphone's noise across the run](charts/2026-12-23_1506_usual_propeller_78_noise_map_top.svg)

**The plane microphone's noise across the run.** 17 windows.

![The plane microphone's noise across the run](charts/2026-12-23_1506_usual_propeller_79_noise_map_plane.svg)

**The bottom microphone's noise across the run.** 17 windows.

![The bottom microphone's noise across the run](charts/2026-12-23_1506_usual_propeller_80_noise_map_bottom.svg)

### The wake's loading

The wake is the SDP810's mean at the mouth -- the P+ barb's open end, facing up into the wake -- less its zero line, straight between the zeros either side of each dwell, × 966 ÷ p for the window's pressure p in hPa: Sensirion calibrates the part at 966 hPa, so in a room at p hPa it reads p ÷ 966 of the true pressure (protocol.md, "Analysis"), here × 0.9548.

By momentum theory the total-pressure rise at the mouth is the **local loading** of the ring of the disc its air came through.

The mouth, 15 mm from the motor's axis and 102 mm above the base (config.json's `stand.wake_radius_mm` and `stand.wake_height_mm`), lies 48 mm below the propeller's plane, 0.96 R for the 100 mm of config.json's `propeller.diameter_mm`; there the slipstream has narrowed to 0.769 of its radius at the disc (actuator-disc theory, tools/stand.py's contraction), so the air at the mouth came through the disc at r = 19.5 mm, **r/R = 0.39**.

The **average loading** is the thrust from the zero line over the disc's area, T ÷ (π D² ÷ 4); the **ratio**, the wake over it, is that ring's share of the load: above 1 the ring carries more than the average, below 1 less. Both rest on config.json's diameter, 100 mm: the average loading goes as 1 ÷ D², so a diameter 1 % off moves every ratio 2 %, and r/R about 1 %; the print's own diameter is worth measuring. A dwell is given a ratio only where its average loading is at least 4 times each zero's uncertainty under it, so that neither zero alone moves the ratio by more than a quarter: the wake's, ±0.5 Pa, so 2 Pa at least. Across the settled points the ratio runs 0.78 to 1.32; the run's, the wakes summed over the average loadings summed, so that each point counts by its load, is **1.220**; one sweep, so no spread to check: bring-up expects the sweeps to agree within a few percent.

**The wake against speed.** Each dwell's wake, its legs and sweeps as the speed charts draw them, an unsettled dwell too. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers, its wake the motor's own. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against speed](charts/2026-12-23_1506_usual_propeller_81_wake_against_speed.svg)

**The wake against thrust.** Each dwell's wake against its thrust from the zero line. The base, a baseline, makes no thrust, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against thrust](charts/2026-12-23_1506_usual_propeller_82_wake_against_thrust.svg)

**The local loading against thrust.** Each dwell's ratio, its wake over its average loading, T ÷ (π D² ÷ 4), against its thrust; the dotted line is the average, 1. The base, a baseline, makes no thrust and has no ratio, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The local loading against thrust](charts/2026-12-23_1506_usual_propeller_83_local_loading_against_thrust.svg)

**Each settled point**, the mean of its settled dwells over its legs and sweeps: the wake less its zero line, the correction at the point's pressure, the wake corrected, and the standard deviation of telemetry's 50 ms lines in each dwell, as read -- the wake's unsteadiness slower than about 10 Hz, the blades' passing averaged out by the lines; the room's pressure and the air's density. Then the average loading and the ratio, the point's wakes summed over its average loadings summed.

| Target (RPM) | Speed (RPM) | Thrust (g) | Less zero (Pa) | × 966 ÷ p | Wake (Pa) | Deviation as read (Pa) | Pressure (hPa) | Density (kg/m³) | Average loading (Pa) | Ratio |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | 2.31 | 2.370 | 0.9548 | 2.263 | 0.571 | 1011.73 | 1.1739 | 2.885 | 0.784 |
| 2950 | 2950 | 3.48 | 4.720 | 0.9548 | 4.507 | 0.961 | 1011.75 | 1.1864 | 4.350 | 1.036 |
| 3700 | 3700 | 4.67 | 7.280 | 0.9548 | 6.951 | 1.534 | 1011.74 | 1.1743 | 5.828 | 1.193 |
| 4450 | 4449 | 7.00 | 11.046 | 0.9548 | 10.546 | 1.985 | 1011.73 | 1.1865 | 8.741 | 1.207 |
| 5200 | 5200 | 8.85 | 15.241 | 0.9548 | 14.551 | 2.572 | 1011.78 | 1.1752 | 11.053 | 1.316 |
| 5950 | 5951 | 12.18 | 20.137 | 0.9548 | 19.227 | 3.050 | 1011.74 | 1.1864 | 15.205 | 1.265 |
| 6700 | 6700 | 14.83 | 25.338 | 0.9548 | 24.191 | 3.794 | 1011.78 | 1.1766 | 18.519 | 1.306 |
| 7450 | 7452 | 19.08 | 31.554 | 0.9548 | 30.128 | 4.525 | 1011.74 | 1.1863 | 23.823 | 1.265 |
| 8200 | 8199 | 22.35 | 36.280 | 0.9548 | 34.638 | 5.581 | 1011.78 | 1.1786 | 27.912 | 1.241 |
| 8950 | 8953 | 27.14 | 42.978 | 0.9548 | 41.034 | 6.119 | 1011.76 | 1.1862 | 33.889 | 1.211 |
| 9700 | 9699 | 31.58 | 49.256 | 0.9548 | 47.028 | 7.125 | 1011.77 | 1.1803 | 39.436 | 1.193 |
| 10450 | 10449 | 37.03 | 57.765 | 0.9548 | 55.152 | 7.181 | 1011.77 | 1.1858 | 46.242 | 1.193 |

**Against the base at equal speed.** `2026-12-22_2038_base080`'s wake at each settled point's measured speed, interpolated; "no base" outside its range. A baseline is set against the speed alone: it makes no thrust, and its wake, the motor's own, is the background the propeller's stands on.

<details>
<summary>The wake against the base: 12 rows</summary>

| Target (RPM) | Speed (RPM) | Wake (Pa) | Base (Pa) | Δ wake (Pa) |
|---:|---:|---:|---:|---:|
| 2200 | 2200 | 2.26 | 0.00 | 2.26 |
| 2950 | 2950 | 4.51 | 0.00 | 4.51 |
| 3700 | 3700 | 6.95 | 0.00 | 6.95 |
| 4450 | 4449 | 10.55 | 0.00 | 10.55 |
| 5200 | 5200 | 14.55 | 0.00 | 14.55 |
| 5950 | 5951 | 19.23 | 0.02 | 19.21 |
| 6700 | 6700 | 24.19 | 0.02 | 24.17 |
| 7450 | 7452 | 30.13 | 0.03 | 30.10 |
| 8200 | 8199 | 34.64 | 0.03 | 34.60 |
| 8950 | 8953 | 41.03 | 0.03 | 41.00 |
| 9700 | 9699 | 47.03 | 0.02 | 47.01 |
| 10450 | 10449 | 55.15 | 0.02 | 55.13 |

</details>

**What the wake cannot tell:** as under [`2026-12-21_1901_std3f100`](#2026-12-21_1901_std3f100)'s wake.

### Vibration

Each dwell's vibration, each axis's RMS less its mean in mg, in the stand's axes as the board wrote them: points.csv's, the analyzer's own from the dwell's file under vibration/ where it read one. It is the stand's safety view: a print that cracks or a seat that loosens shakes here first. A dwell some of whose samples sit at the sensor's rail, ±16 g, its full scale, was clipped there, so its RMS reads low: a lower bound, marked with an open triangle in the charts and ≥ in the table, with the share of its samples at the rail, counted on each axis in its file; where the analyzer read no file for it, the board's `vibration_full_scale` warning inside its window marks all three of its axes so, as the warning names no axis and counts no sample, its share then "warned". The largest: y 6,707 mg at 10,873 RPM, `sweep 1, down leg, point 1 (11950 RPM)`; the base's largest at that speed 960 mg. No dwell reached the rail.

The run's watch and ceiling: the watch stops a dwell when an axis's 50 ms level runs over 100 % above its median, and at least 1 g above it, for 0.5 s; the ceiling stops the motor wherever it turns at 11 g RMS over 0.5 s on any axis (the experiment's own, config.json's `vibration`). The ceiling acts on 0.5 s and a dwell's level is its whole window's, so a dwell under the ceiling may have held 0.5 s above it, which would have stopped it: the table gives each dwell's highest axis as a whole % of the ceiling, marked near at 90 % or more. The watch's column is its largest excursion in the dwell as a share of its band, points.csv's, 1 at the band's edge, where the rule fires once held.

**The vibration against speed.** Each axis's RMS in mg against the speed, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line, over the run's speeds alone.

![The vibration against speed](charts/2026-12-23_1506_usual_propeller_84_vibration_against_speed.svg)

**The vibration against thrust.** Each axis's RMS in mg against the thrust from the zero line, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound.

![The vibration against thrust](charts/2026-12-23_1506_usual_propeller_85_vibration_against_thrust.svg)

Each dwell's vibration, the ones that did not settle too: each axis's RMS in mg, ≥ where it is a lower bound, and each such axis's share of its samples at the rail, in %; the highest axis against the ceiling, and the watch's largest excursion as a share of its band.

<details>
<summary>The vibration of each dwell: 15 rows</summary>

| Point | Speed (RPM) | Thrust (g) | x (mg) | y (mg) | z (mg) | At the rail (%) | Highest, % of the ceiling | Watch (share) | Flags |
|---|---:|---:|---:|---:|---:|---|---|---:|---|
| `sweep 1, up leg, point 1 (2200 RPM)` | 2200 | 2.3 (2.1 to 2.3) | 257 | 457 | 244 | – | 4 % (y) | 0.069 |  |
| `sweep 1, up leg, point 2 (3700 RPM)` | 3700 | 4.7 (4.4 to 4.7) | 463 | 776 | 393 | – | 7 % (y) | 0.098 |  |
| `sweep 1, up leg, point 3 (5200 RPM)` | 5200 | 8.9 (8.7 to 8.9) | 266 | 1,204 | 589 | – | 11 % (y) | 0.219 |  |
| `sweep 1, up leg, point 4 (6700 RPM)` | 6700 | 14.8 (14.7 to 14.9) | 513 | 1,513 | 656 | – | 14 % (y) | 0.233 |  |
| `sweep 1, up leg, point 5 (8200 RPM)` | 8199 | 22.4 (22.2 to 22.5) | 751 | 2,481 | 876 | – | 23 % (y) | 0.265 |  |
| `sweep 1, up leg, point 6 (9700 RPM)` | 9699 | 31.6 (31.5 to 31.7) | 1,170 | 3,590 | 1,137 | – | 33 % (y) | 0.150 |  |
| `sweep 1, up leg, point 7 (11200 RPM)` | 10898 | 40.5 (40.4 to 40.7) | 1,541 | 4,322 | 1,308 | – | 39 % (y) | 0.149 | `unsettled, throttle_limited` |
| `sweep 1, up leg, point 8 (12700 RPM)` | 10833 | 39.9 (39.9 to 40.1) | 1,660 | 4,728 | 1,595 | – | 43 % (y) | 0.161 | `unsettled, throttle_limited` |
| `sweep 1, down leg, point 1 (11950 RPM)` | 10873 | 40.1 (40.0 to 40.3) | 2,255 | 6,707 | 1,622 | – | 61 % (y) | 0.126 | `unsettled, throttle_limited` |
| `sweep 1, down leg, point 2 (10450 RPM)` | 10449 | 37.0 (36.9 to 37.2) | 2,289 | 6,226 | 1,591 | – | 57 % (y) | 0.108 |  |
| `sweep 1, down leg, point 3 (8950 RPM)` | 8953 | 27.1 (27.0 to 27.3) | 2,168 | 5,540 | 1,334 | – | 50 % (y) | 0.145 |  |
| `sweep 1, down leg, point 4 (7450 RPM)` | 7452 | 19.1 (18.9 to 19.2) | 806 | 3,032 | 820 | – | 28 % (y) | 0.419 |  |
| `sweep 1, down leg, point 5 (5950 RPM)` | 5951 | 12.2 (12.0 to 12.3) | 364 | 1,537 | 624 | – | 14 % (y) | 0.108 |  |
| `sweep 1, down leg, point 6 (4450 RPM)` | 4449 | 7.0 (6.8 to 7.1) | 226 | 653 | 524 | – | 6 % (y) | 0.078 |  |
| `sweep 1, down leg, point 7 (2950 RPM)` | 2950 | 3.5 (3.3 to 3.5) | 404 | 402 | 231 | – | 4 % (x) | 0.102 |  |

</details>

### The dwells and the silences

The analyzer's values, from telemetry.csv and the WAV files; a dry run's speed is points.csv's, simulated. Thrust and the power less the ESC's idle draw from the zero line, and g/W the one over the other, where that power is above zero; the wake from the zero line × 966 ÷ p, a dwell's alone. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

| Point | Speed (RPM) | Thrust (g) | Power (W) | Less idle (W) | Current (A) | Supply (V) | g/W less idle | top dB(A) | plane dB(A) | bottom dB(A) | Wake (Pa) | ESC (°C) | Flags | Check |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `the silence` | – | – | 0.291 | – | 0.0245 | 11.8770 | – | 55.56 | 55.29 | 56.67 | – | – |  | ✓ |
| `sweep 1, up leg, point 1 (2200 RPM)` | 2200.1 | 2.3 (2.1 to 2.3) | 0.804 | 0.510 | 0.0678 | 11.8689 | 4.5 (4.1 to 4.6) | 62.19 | 72.27 | 64.39 | 2.263 | 36.7 |  | ✓ |
| `sweep 1, up leg, point 2 (3700 RPM)` | 3700.1 | 4.7 (4.4 to 4.7) | 1.633 | 1.337 | 0.1377 | 11.8576 | 3.5 (3.3 to 3.5) | 72.80 | 76.57 | 76.27 | 6.951 | 38.3 |  | ✓ |
| `sweep 1, up leg, point 3 (5200 RPM)` | 5200.0 | 8.9 (8.7 to 8.9) | 3.198 | 2.902 | 0.2703 | 11.8336 | 3.05 (2.98 to 3.07) | 80.64 | 84.01 | 81.28 | 14.551 | 36.8 |  | ✓ |
| `sweep 1, up leg, point 4 (6700 RPM)` | 6699.6 | 14.8 (14.7 to 14.9) | 5.965 | 5.668 | 0.5058 | 11.7927 | 2.62 (2.59 to 2.63) | 83.33 | 86.07 | 87.89 | 24.191 | 36.5 |  | ✓ |
| `sweep 1, up leg, point 5 (8200 RPM)` | 8199.3 | 22.4 (22.2 to 22.5) | 10.245 | 9.949 | 0.8737 | 11.7271 | 2.25 (2.23 to 2.26) | 85.42 | 87.48 | 91.91 | 34.638 | 37.9 |  | ✗ `vibration_lost` |
| `sweep 1, up leg, point 6 (9700 RPM)` | 9698.7 | 31.6 (31.5 to 31.7) | 16.782 | 16.487 | 1.4435 | 11.6260 | 1.916 (1.908 to 1.924) | 89.35 | 88.45 | 95.79 | 47.028 | 37.2 |  | ✓ |
| `sweep 1, up leg, point 7 (11200 RPM)` | 10898.1 | 40.5 (40.4 to 40.7) | 24.485 | 24.190 | 2.1286 | 11.5026 | 1.673 (1.670 to 1.680) | 92.81 | 91.85 | 98.42 | 58.757 | 38.8 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, up leg, point 8 (12700 RPM)` | 10833.0 | 39.9 (39.9 to 40.1) | 24.312 | 24.014 | 2.1133 | 11.5040 | 1.661 (1.660 to 1.671) | 92.67 | 91.58 | 98.74 | 58.173 | 38.4 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, down leg, point 1 (11950 RPM)` | 10872.8 | 40.1 (40.0 to 40.3) | 24.334 | 24.039 | 2.1154 | 11.5033 | 1.667 (1.665 to 1.675) | 92.66 | 91.80 | 98.55 | 59.458 | 38.5 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, down leg, point 2 (10450 RPM)` | 10449.4 | 37.0 (36.9 to 37.2) | 21.559 | 21.264 | 1.8670 | 11.5473 | 1.742 (1.738 to 1.750) | 91.54 | 90.30 | 97.85 | 55.152 | 38.6 |  | ✓ |
| `sweep 1, down leg, point 3 (8950 RPM)` | 8952.9 | 27.1 (27.0 to 27.3) | 13.436 | 13.139 | 1.1506 | 11.6769 | 2.07 (2.06 to 2.08) | 86.93 | 86.66 | 93.97 | 41.034 | 37.8 |  | ✓ |
| `sweep 1, down leg, point 4 (7450 RPM)` | 7452.3 | 19.1 (18.9 to 19.2) | 7.882 | 7.585 | 0.6701 | 11.7627 | 2.52 (2.50 to 2.53) | 83.21 | 84.53 | 90.01 | 30.128 | 37.3 |  | ✓ |
| `sweep 1, down leg, point 5 (5950 RPM)` | 5950.6 | 12.2 (12.0 to 12.3) | 4.308 | 4.012 | 0.3645 | 11.8172 | 3.04 (2.99 to 3.06) | 79.10 | 81.09 | 84.46 | 19.227 | 36.6 |  | ✓ |
| `sweep 1, down leg, point 6 (4450 RPM)` | 4449.2 | 7.0 (6.8 to 7.1) | 2.193 | 1.898 | 0.1851 | 11.8486 | 3.69 (3.58 to 3.72) | 74.36 | 76.00 | 77.55 | 10.546 | 35.8 |  | ✓ |
| `sweep 1, down leg, point 7 (2950 RPM)` | 2949.8 | 3.5 (3.3 to 3.5) | 1.111 | 0.818 | 0.0936 | 11.8647 | 4.3 (4.0 to 4.3) | 65.70 | 69.07 | 70.67 | 4.507 | 36.1 |  | ✓ |
| `the silence after` | – | 0.028 | 0.285 | – | 0.0240 | 11.8778 | – | 56.80 | 57.48 | 59.79 | – | – | `room_changed` | ✓ |

### The room

Each microphone's A-weighted level in the silence before the sweeps and in the silence after them, from the WAV files, less the position's offset; the floor is their energy mean, or one silence's level alone, and more than 3 dB between them is a change.

| Microphone | The silence dB(A) | The silence after dB(A) | Change (dB) | Floor dB(A) | Changed |
|---|---:|---:|---:|---:|---|
| top | 55.56 | 56.80 | +1.24 | 56.22 | no |
| plane | 55.29 | 57.48 | +2.19 | 56.52 | no |
| bottom | 56.67 | 59.79 | +3.13 | 58.51 | **yes** |

### The room's air

Each room sensor's reading made the room's by the board over the run, beside the room's, which the experiments take: its own plus the offset config.json says it used -- `calibration.room_temperature_offset_c` the SHT45's, `calibration.bmp280_temperature_offset_c` the BMP280's, `calibration.aht20_temperature_offset_c` the AHT20's -- each the mean, and the range, of its windows' means in points.csv, as the board wrote them: nothing is added here. Above the room's, the part's made the room's less the room's, the mean over the windows that have both and whose room's temperature another part gave, the BMP280 never set against itself: near 0 where its offset agrees with the room's part's, the SHT45's while it answers, and the part's own warmth where its offset is still 0. Of its 20 windows, the room's temperature was the SHT45's in 20.

| Sensor | Its own (°C) | Its offset (°C) | Made the room's (°C) | Its range (°C) | Above the room's (°C) | Humidity made the room's (%) | Above the room's (%) | Windows |
|---|---:|---|---:|---|---:|---:|---:|---:|
| Room, as the experiments take it | – | – | 23.14 | 22.02 to 24.96 | – | 66.33 | – | 20 |
| SHT45 | 26.14 | -3 | 23.14 | 22.02 to 24.96 | 0.00 | 66.33 | 0.00 | 20 |
| BMP280 | 25.74 | -3 | 22.74 | 21.74 to 24.30 | -0.40 | – | – | 20 |
| AHT20 | 25.51 | 0 | 25.51 | 24.53 to 27.07 | 2.37 | 64.83 | -1.50 | 20 |

Each reads the air where it stands: the BMP280 and the AHT20 share one module under the display's stand, the SHT45 stands in its slot beside the perfboard, and the electronics warm each differently, so the three differ and none is the room's. Each part's own accuracy adds a little, typically ±0.1 °C and ±1 % for the SHT45, ±0.3 °C and ±2 % for the AHT20, and ±0.5 °C at 25 °C for the BMP280, whose temperature is its die's, kept to compensate its pressure (their datasheets). A relative humidity belongs to its own part's temperature: the board moves each part's to its own temperature made the room's, so the AHT20's agrees with the room's, the SHT45's, only where its offset brings its temperature to the room's. A reference thermometer in the room set against each part's own gives each offset again, three subtractions from one reading (bring-up, "The room's air").

Each window's air, the means of the BMP280's reads and of the room's temperature and humidity, the SHT45's plus -3 °C, inside it, the pressure with the BMP280's offset from a weather station (`calibration.room_pressure_offset_pa`), and the air's density from them by CIPM-2007 (Picard and others); an input that is missing is replaced alone, standard pressure for the BMP280's, config.json's temperature for the SHT45's and the BMP280's, and 50 % humidity, as the last column says.

| Window | Pressure (hPa) | Temperature (°C) | Humidity (%) | Density (kg/m³) | From |
|---|---:|---:|---:|---:|---|
| `the silence` | 1011.72 | 24.93 | 63.75 | 1.1739 | measured |
| `sweep 1, the zero before` | 1011.75 | 24.96 | 63.59 | 1.1738 | measured |
| `sweep 1, up leg, point 1 (2200 RPM)` | 1011.73 | 24.96 | 63.00 | 1.1739 | measured |
| `sweep 1, up leg, point 2 (3700 RPM)` | 1011.74 | 24.89 | 62.72 | 1.1743 | measured |
| `sweep 1, up leg, point 3 (5200 RPM)` | 1011.78 | 24.68 | 62.89 | 1.1752 | measured |
| `sweep 1, up leg, point 4 (6700 RPM)` | 1011.78 | 24.35 | 63.47 | 1.1766 | measured |
| `sweep 1, up leg, point 5 (8200 RPM)` | 1011.78 | 23.89 | 64.49 | 1.1786 | measured |
| `sweep 1, up leg, point 6 (9700 RPM)` | 1011.77 | 23.47 | 65.48 | 1.1803 | measured |
| `sweep 1, up leg, point 7 (11200 RPM)` | 1011.79 | 22.81 | 67.06 | 1.1831 | measured |
| `sweep 1, up leg, point 8 (12700 RPM)` | 1011.78 | 22.46 | 67.93 | 1.1846 | measured |
| `sweep 1, the zero at the turn` | 1011.78 | 22.39 | 68.21 | 1.1848 | measured |
| `sweep 1, down leg, point 1 (11950 RPM)` | 1011.77 | 22.26 | 68.20 | 1.1854 | measured |
| `sweep 1, down leg, point 2 (10450 RPM)` | 1011.77 | 22.17 | 68.31 | 1.1858 | measured |
| `sweep 1, down leg, point 3 (8950 RPM)` | 1011.76 | 22.09 | 68.41 | 1.1862 | measured |
| `sweep 1, down leg, point 4 (7450 RPM)` | 1011.74 | 22.05 | 68.47 | 1.1863 | measured |
| `sweep 1, down leg, point 5 (5950 RPM)` | 1011.74 | 22.02 | 68.38 | 1.1864 | measured |
| `sweep 1, down leg, point 6 (4450 RPM)` | 1011.73 | 22.02 | 68.27 | 1.1865 | measured |
| `sweep 1, down leg, point 7 (2950 RPM)` | 1011.75 | 22.05 | 68.03 | 1.1864 | measured |
| `sweep 1, the zero after` | 1011.75 | 22.10 | 67.96 | 1.1861 | measured |
| `the silence after` | 1011.75 | 22.18 | 67.94 | 1.1858 | measured |

### The zeros

Each zero's cell mean, its drift since the zero before, the armed ESC's idle current and the wake's pressure at rest.

| Zero | Cell mean (counts) | Drift (g) | Idle current (A) | Wake (Pa) | Flags | Check |
|---|---:|---:|---:|---:|---|---|
| `sweep 1, the zero before` | -382701.1 | – | 0.0247 | -0.042 |  | ✓ |
| `sweep 1, the zero at the turn` | -377720.9 | 0.2647 | 0.0260 | -0.040 |  | ✓ |
| `sweep 1, the zero after` | -382454.1 | -0.2515 | 0.0246 | -0.041 | `zero_drift` | ✓ |

### Events

| Time | Kind | Client | Text |
|---|---|---|---|
| 15:06:47 | `reply` | `browser2` | `check level=warning code=base_supply text=the supply is at 11888 mV today and was 8964 mV at the base, over 10 % apart` |
| 15:06:47 | `reply` | `browser2` | `check level=warning code=weighed_mass text=the weighed mass, -0.18 g, is under 0.3 g with a propeller: is it mounted?` |
| 15:06:48 | `event` |  | `event time_us=136936263 kind=start text=propeller usual_propeller: 1 sweep of 10 points up and 8 down, dwell 10 s` |
| 15:06:48 | `event` |  | `event time_us=137226085 kind=silence text=the silence, 10 s` |
| 15:06:58 | `event` |  | `event time_us=147653047 kind=sweep text=sweep 1 of 1` |
| 15:07:24 | `warning` |  | `warning time_us=173663327 code=card_slow text=experiments/2026-12-23_1506_usual_propeller/audio/sweep1_up_01_top.wav took 557 ms to write` |
| 15:07:25 | `warning` |  | `warning time_us=174325191 code=card_slow text=experiments/2026-12-23_1506_usual_propeller/audio/sweep1_up_01_bottom.wav took 649 ms to write` |
| 15:07:38 | `warning` |  | `warning time_us=187287541 code=card_slow text=experiments/2026-12-23_1506_usual_propeller/audio/sweep1_up_02_plane.wav took 627 ms to write` |
| 15:07:39 | `warning` |  | `warning time_us=187858570 code=card_slow text=experiments/2026-12-23_1506_usual_propeller/audio/sweep1_up_02_top.wav took 561 ms to write` |
| 15:07:39 | `warning` |  | `warning time_us=188509972 code=card_slow text=experiments/2026-12-23_1506_usual_propeller/audio/sweep1_up_02_bottom.wav took 642 ms to write` |
| 15:08:21 | `warning` |  | `warning time_us=230516329 code=bad_replies text=112 of 1000 replies failed in the last second` |
| 15:09:27 | `event` |  | `event time_us=295993135 kind=turn text=sweep 1 of 1: the up leg ends at 12700 RPM` |
| 15:10:17 | `warning` |  | `warning time_us=346801552 code=card_slow text=experiments/2026-12-23_1506_usual_propeller/audio/sweep1_down_01_plane.wav took 651 ms to write` |
| 15:10:18 | `warning` |  | `warning time_us=347383050 code=card_slow text=experiments/2026-12-23_1506_usual_propeller/audio/sweep1_down_01_top.wav took 573 ms to write` |
| 15:10:19 | `warning` |  | `warning time_us=347963665 code=card_slow text=experiments/2026-12-23_1506_usual_propeller/audio/sweep1_down_01_bottom.wav took 570 ms to write` |
| 15:10:19 | `warning` |  | `warning time_us=348702935 code=bad_replies text=103 of 1000 replies failed in the last second` |
| 15:10:32 | `warning` |  | `warning time_us=361489426 code=card_slow text=experiments/2026-12-23_1506_usual_propeller/audio/sweep1_down_02_plane.wav took 520 ms to write` |
| 15:10:48 | `warning` |  | `warning time_us=377780798 code=bad_replies text=105 of 1000 replies failed in the last second` |
| 15:11:48 | `warning` |  | `warning time_us=436916729 code=bad_replies text=115 of 1000 replies failed in the last second` |
| 15:11:55 | `event` |  | `event time_us=443968132 kind=zero_drift text=sweep 1 of 1: the zeros are more than 0.1 g apart` |
| 15:11:58 | `event` |  | `event time_us=447240093 kind=silence text=the silence after the sweeps, 10 s` |
| 15:12:08 | `warning` |  | `warning time_us=457672897 code=room_changed text=the room changed between the silence and the silence after: the bottom microphone 3.1 dB louder, 62.7 to 65.8 dB(A); equipment started or stopped nearby? The room's floor, their energy mean, held at neither end` |
| 15:12:08 | `event` |  | `event time_us=457661087 kind=done text=done: 1 sweep; the room's floor, the energy mean of the two silences: top 62.2, plane 62.5, bottom 64.5 dB(A), the two more than 3 dB apart at the bottom microphone` |
| 15:12:10 | `warning` |  | `warning time_us=459111050 code=card_slow text=experiments/2026-12-23_1506_usual_propeller/audio/silence_after_bottom.wav took 551 ms to write` |
| 15:12:10 | `event` |  | `event time_us=459547726 kind=report text=2026-12-23_1506_usual_propeller: results.json written, 15 dwells, in 167 ms; the card's thread kept 8804 bytes of its stack; begun with 153 KB of internal RAM free, 114 KB of it DMA-capable, 62 KB in one piece` |

## `2026-12-26_1119_q_tip_3fins_100mm`

**Run:** `q_tip_3fins_100mm, 100 mm, 14.9 V`, as the legends and tables name it.

- **Kind:** `propeller`
- **Name:** `q_tip_3fins_100mm`
- **Diameter:** 100 mm (config.json's `propeller.diameter_mm`; the wake's average loading, ratio and r/R rest on it)
- **State:** `done`
- **Firmware:** `0.8.32d6d73`
- **Started:** `2026-12-26T11:19:09-05:00`
- **Sweeps:** `1`
- **Dwell:** `10 s`
- **Zero at the top's turn:** yes: each sweep set to stop for a zero between its legs
- **Description:** `3 bladed q-tip propeller`
- **Where:** `propellers/q_tip_3fins_100mm_data`
- **Sensors:** cell: calibrated; wake: `SDP810-500Pa`; vibration: yes; microphones: `top, plane, bottom`
- **Microphones' recordings:** all 42 read one bit late by this firmware and put right here, so that each level is 6.02 dB below points.csv's; lower still in the 9 loud enough to pass half of the microphone's full scale, where such a file turns the sign: 191,307 samples turned back
- **Supply:** 14,883 mV, near the 15 V setting; the charger 3,000 mA; the motor's unloaded top 43,161 RPM (kv × V)
- **Limits at the experiment's voltage:** the throttle ceiling 572 of 1999 (while armed, the board works it out again at each INA226 result from the loaded voltage, so under load it was higher by the supply's sag); the soft limit 33.49 W; the range rule at 101.67 g lifting, -78.33 g pushing; the force stop at 121.67 g lifting, -98.33 g pushing; the cell rated 100 g; the propeller weighed -8.613 g, declared 3.4 g, 12.0 g apart: a lead caught, a stale tare, or a part weighed with it
- **Thrust's floor:** 0.1 g (`watch_thrust_floor_g`): a thrust sample must also be this far from its median
- **Vibration's watch and ceiling:** the watch stops a dwell when an axis's 50 ms level runs over 100 % above its median, and at least 1 g above it, for 0.5 s; the ceiling stops the motor wherever it turns at 16 g RMS over 0.5 s on any axis (the experiment's own, config.json's `vibration`)
- **Room's temperature:** the SHT45's plus -3 °C (`calibration.room_temperature_offset_c` in config.json): points.csv's room temperature and humidity are the room's, as the board corrected them
- **Room's floor:** top 55.6, plane 56.5, bottom 59.6 dB(A), the energy mean of the two silences
- **Air:** ρ 1.2006 to 1.2112 kg/m³ over the run (CIPM-2007), from 1026.63 to 1026.73 hPa, 20.61 to 23.08 °C and 56.7 to 62.6 % over its 17 windows: from the BMP280's pressure as read -- its offset, `calibration.room_pressure_offset_pa`, is 0 Pa, not yet set against a weather station (bring-up, "The room's air") -- and the room's temperature and humidity, the SHT45's plus -3 °C
- **Base:** `2026-12-22_2038_base080` (from `--base`; drawn in grey)

**The run:** 9 of the 12 dwells recorded settled, of 12 planned; 3 did not, aimed at 9,700, 10,000 and 9,250 RPM and reaching 8,934, 8,918 and 8,920 RPM; all throttle-limited, the throttle ceiling 572 of 1999 at the run's voltage, the throttle over each 578 on average and 578 at most (a greatest above it where the ceiling rose as the loaded supply sagged), about 4.3 V to the motor on average; the top reached 8,934 RPM, 41.5 g, 11.5 W, a dwell that did not settle; the climb ended: two points in a row unsettled, the last at 10,000 RPM. No speed was measured settled on both legs, so a leg's offset cannot be told from the speed's own effect: each point is one leg's.

### The board's numbers

✓ **Trusted.** All 327 numbers of points.csv the files can give agree with them: means within 0.01 % or 0.001 of their unit, levels within 0.01 dB of the files as it read them, one bit late; the telemetry means of 17 of 17 windows worked out.

**The zero:** points.csv's thrust, idle draw and wake agree reckoned against the last zero before each window, as the board writes them; against the zero line, 25 of the 47 would disagree.

32 cells are empty in points.csv and in the files alike, a part that was missing: consistent, and not counted as numbers compared. The room's air and the watch's columns are in no other file, so are never checked.

### The board's report

✓ **results.json agrees.** All 230 of its members compared agree with the analyzer's own working of the same points.csv, config.json, events.csv and files: counts, words and copied numbers equal, worked-out numbers within half a unit in the sixth significant digit it printed.

### Files

✓ 64 files; index.csv names every recording present and each one it names is there.

**Notes:**

* `config.json's id is 2026-12-26_1119_q_tip_3fins_100mm, its folder q_tip_3fins_100mm_data`

telemetry.csv: 5584 lines over 279.2 s, 0 dropped. Microphone offsets: `none in config.json's calibration: 0 dB assumed`.

### Board health

The main board's own state, once a second, from health.csv: 278 rows over 278 s. The CPU's load is the share of each second its busier core spent outside its FreeRTOS idle task, each core's own beside it: core 0 runs the system's work, the Wi-Fi, the card, the web server and the display, and core 1 the measurement's, the DShot line, the sensors and the main loop; the chip's temperature is its own sensor's, the silicon's, above the board's.

✓ Nothing to flag: internal RAM stayed at 48 KB or more, the busier core under 90 % or there for a second at most, the chip at 70 °C or less.

**The board's health over the run.** Each value as read once a second, a long run's lines thinned to each stretch's least and greatest, core 0's load muted under core 1's, the internal RAM's least since boot muted under what was free; the flags' thresholds dotted; the silences and the legs shaded, from points.csv.

![The board's health over the run](charts/2026-12-26_1119_q_tip_3fins_100mm_86_board_health.svg)

| Value | Least | Greatest | Mean | Rows |
|---|---:|---:|---:|---:|
| CPU load, the busier core (%) | 41.3 | 60.7 | 52.8 | 278 |
| Core 0 load, the system's (%) | 4.8 | 55.9 | 15.7 | 278 |
| Core 1 load, the measurement's (%) | 41.3 | 60.7 | 52.8 | 278 |
| Internal RAM free (KB) | 138 | 153 | 145.7 | 278 |
| Internal RAM, least since boot (KB) | 126 | 126 | 126.0 | 278 |
| PSRAM free (KB) | 18344 | 18354 | 18353.9 | 278 |
| Chip temperature (°C) | 28.1 | 34.1 | 30.7 | 278 |

The internal RAM's lowest during the run, 138 KB, comes from the once-a-second reads of what was free: the heaps' low-water marks, summed, fell no lower during the run. A mark counts only where it fell during the run: before the boot's first row it may be the boot's own.

### Against speed

**Thrust against speed.** Thrust from the zero line, straight between the zeros either side of each dwell. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Thrust against speed](charts/2026-12-26_1119_q_tip_3fins_100mm_87_thrust_against_speed.svg)

**Electrical power against speed.** The mean of V × I at the ESC, from the INA226's results in each window. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Electrical power against speed](charts/2026-12-26_1119_q_tip_3fins_100mm_88_power_against_speed.svg)

**The top microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The top microphone's A-weighted level against speed](charts/2026-12-26_1119_q_tip_3fins_100mm_89_sound_top_against_speed.svg)

**The plane microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The plane microphone's A-weighted level against speed](charts/2026-12-26_1119_q_tip_3fins_100mm_90_sound_plane_against_speed.svg)

**The bottom microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The bottom microphone's A-weighted level against speed](charts/2026-12-26_1119_q_tip_3fins_100mm_91_sound_bottom_against_speed.svg)

### Against the base

The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), at each settled point's mean speed, interpolated between its own two nearest settled points, or its end point's own where the point's speed lies within 1 % past it, the same target measured again; "no base" outside its range, as nothing is extrapolated. Each point is the mean of its legs and sweeps, its leg the one its dwells were on, "both" where they were on each; "less idle" is the electrical power less the ESC's idle draw, from the zero line. Against a baseline, the thrust in grams alone: a baseline makes no thrust, and a share of its thrust, the cell's noise, would say nothing. Against the motor alone, Δ power is the power the propeller adds to the unloaded motor's, and it also carries the load's own losses in the motor's windings and the ESC, which grow with the current: so the propeller's own thrust per watt, its thrust over Δ less idle, is the propeller's and the drive's together, not the propeller's at its shaft; the run's own g/W less idle, less the base's, would set its thrust against the cell's noise. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

The base ran at 8.96 V and this run at 14.88 V, more than 10 % apart, past what the board's setup check warns of: the ESC's idle draw was 0.210 W at the base's voltage and 0.391 W at this run's, so the base's power and sound are a drive's at 9.0 V, and each delta sets this run against them: the drive's own losses and noise at 14.9 V were not measured.

| Target (RPM) | Speed (RPM) | Leg | Thrust (g) | Base (g) | Δ thrust (g) | Power (W) | Base (W) | Δ power (W) | Δ power (%) | Δ less idle (W) | Δ less idle (%) | Thrust ÷ Δ less idle (g/W) | Δ top (dB) | Δ plane (dB) | Δ bottom (dB) |
|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | up | 1.9 (0.7 to 2.0) | 0.9 (0.5 to 0.9) | 1.0 (-0.2 to 1.5) | 0.93 | 0.52 | 0.41 | 78.7 | 0.24 | 78.8 | 8 (3 to 8) | 3.76 | 2.44 | 7.29 |
| 3250 | 3250 | down | 4.93 (4.82 to 4.95) | 0.7 (0.5 to 0.7) | 4.3 (4.1 to 4.5) | 1.44 | 0.64 | 0.80 | 125.3 | 0.62 | 144.5 | 8.0 (7.8 to 8.0) | 0.00 | 4.32 | 4.95 |
| 3700 | 3699 | up | 6.6 (5.5 to 6.8) | 0.8 (0.5 to 0.9) | 5.7 (4.6 to 6.3) | 1.69 | 0.72 | 0.97 | 135.6 | 0.80 | 158.5 | 8.2 (6.9 to 8.5) | -1.77 | 2.06 | 4.06 |
| 4750 | 4751 | down | 10.90 (10.80 to 10.94) | 0.7 (0.5 to 0.7) | 10.2 (10.1 to 10.4) | 2.61 | 0.85 | 1.76 | 207.8 | 1.58 | 247.3 | 6.91 (6.85 to 6.93) | 2.61 | 2.82 | 10.41 |
| 5200 | 5201 | up | 13.9 (13.0 to 14.2) | 0.8 (0.5 to 0.9) | 13.0 (12.1 to 13.7) | 3.09 | 0.93 | 2.16 | 230.8 | 1.98 | 273.9 | 7.0 (6.5 to 7.2) | -0.38 | 1.75 | 11.06 |
| 6250 | 6250 | down | 19.92 (19.85 to 19.98) | 0.6 (0.5 to 0.7) | 19.3 (19.2 to 19.5) | 4.74 | 1.09 | 3.64 | 333.6 | 3.46 | 391.7 | 5.76 (5.74 to 5.78) | 3.40 | 4.66 | 12.00 |
| 6700 | 6700 | up | 23.4 (22.6 to 23.9) | 0.8 (0.5 to 0.9) | 22.6 (21.8 to 23.4) | 5.66 | 1.19 | 4.46 | 373.8 | 4.29 | 435.7 | 5.5 (5.3 to 5.6) | 1.66 | 2.27 | 10.96 |
| 7750 | 7748 | down | 31.00 (30.95 to 31.08) | 0.6 (0.5 to 0.7) | 30.4 (30.2 to 30.6) | 7.95 | 1.33 | 6.62 | 497.9 | 6.43 | 574.0 | 4.82 (4.81 to 4.83) | 8.26 | 6.89 | 15.21 |
| 8200 | 8200 | up | 35.2 (34.6 to 35.8) | 0.8 (0.5 to 0.9) | 34.4 (33.7 to 35.3) | 9.23 | 1.45 | 7.78 | 537.7 | 7.60 | 614.5 | 4.63 (4.55 to 4.72) | 9.96 | 8.15 | 18.01 |

### Which is louder

Each settled point against the base, `2026-12-22_2038_base080`, at equal thrust, equal electrical power and equal speed: the base's value at the point's speed interpolated between its two settled points nearest in speed, and at its thrust or power between the two of its settled points, next to each other in the order of their speeds, that hold the point's thrust or power between them; none outside its range, as nothing is extrapolated, nor where the base's thrust or power turns back as its speed rises and two stretches of it hold the point's. A verdict is the same when every delta is exactly 0; no difference when every delta lies within the sweeps' scatter at its point, the larger of this experiment's there and the base's at its two neighbours; else louder or quieter when every delta has that sign, else mixed. Each level is the mean in dB of a point's dwells, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the microphones' mean is the energy mean of the levels at the top, plane and bottom microphones, which both have. As the base, `2026-12-22_2038_base080`, is a baseline, the two are compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background. A level within 3 dB of its room's floor, the energy mean of its two silences' levels, is mostly the room's and the microphones' own noise, and only a bound: a delta against a base there is at least what it reads, one of this experiment's there at most, and with both there says nothing; such points are left out of a verdict that has others.

- Over the range of speed the 7 runs against this base share, each end widened by 1 %, so that their headlines read alike. At equal speed (3,699 to 4,751 RPM, 2 points): 4.1 dB(A) louder on the microphones' mean (from +2.2 to +6.0), 8.0 g more thrust (from +5.7 to +10.2 g) and 1.4 W more electrical power (from +1.0 to +1.8 W). With one sweep, there is no scatter to judge by. Above 18 kHz: louder by 2.5 dB (from +1.4 to +3.6).

**Notes:**

* `the base 2026-12-22_2038_base080 is a baseline, compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background`

Every verdict: each level along each axis, at each microphone and at their mean, over the points the base covers, along this run's own range, not the range the runs against the base share, so a mean here may differ from its headline's.

| Axis | Level | Microphone | Points | Range | Mean Δ (dB) | Least Δ (dB) | Greatest Δ (dB) | Verdict |
|---|---|---|---:|---|---:|---:|---:|---|
| equal speed | A-weighted | top | 9 | 2,200 to 8,200 RPM | 3.05 | -1.77 | 9.96 | mixed, from -1.77 to +9.96 dB; one sweep, no scatter to judge by |
| equal speed | A-weighted | plane | 9 | 2,200 to 8,200 RPM | 3.93 | 1.75 | 8.15 | louder; one sweep, no scatter to judge by |
| equal speed | A-weighted | bottom | 9 | 2,200 to 8,200 RPM | 10.44 | 4.06 | 18.01 | louder; one sweep, no scatter to judge by |
| equal speed | A-weighted | mean | 9 | 2,200 to 8,200 RPM | 6.99 | 2.21 | 14.75 | louder; one sweep, no scatter to judge by |
| equal speed | unweighted | top | 7 | 3,250 to 7,748 RPM | 2.58 | -1.27 | 7.77 | mixed, from -1.27 to +7.77 dB; one sweep, no scatter to judge by; 2 points within 3 dB of a room's floor left out |
| equal speed | unweighted | plane | 9 | 2,200 to 8,200 RPM | 5.49 | 3.14 | 9.89 | louder; one sweep, no scatter to judge by |
| equal speed | unweighted | bottom | 6 | 3,250 to 8,200 RPM | 15.46 | 6.91 | 22.40 | louder; one sweep, no scatter to judge by; 3 points within 3 dB of a room's floor left out |
| equal speed | unweighted | mean | 8 | 3,250 to 8,200 RPM | 11.32 | 4.40 | 18.45 | louder; one sweep, no scatter to judge by; 1 point within 3 dB of a room's floor left out |
| equal speed | above 18 kHz | top | 9 | 2,200 to 8,200 RPM | 1.36 | -2.31 | 6.19 | mixed, from -2.31 to +6.19 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | plane | 9 | 2,200 to 8,200 RPM | 3.52 | 1.55 | 6.63 | louder; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | bottom | 9 | 2,200 to 8,200 RPM | 4.89 | 1.35 | 7.35 | louder; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | mean | 9 | 2,200 to 8,200 RPM | 3.49 | 1.14 | 6.54 | louder; one sweep, no scatter to judge by |

Every point's comparison: its speed, thrust and power, the microphones' mean dB(A), the base's at each axis and the delta, "no base" outside its range, and the loads' deltas, in their own units, as a share of a baseline's thrust, the cell's noise, would say nothing, and in place of a delta of g/W, which would set the thrust against that noise, the propeller's own thrust per watt, its thrust over its power less idle less the motor alone's, which also carries the drive's extra losses under its load. A thrust, and a value made from it, has in brackets the range its zeros allow where the cell's zero moved by more than 0.1 g, as "Against the base" says.

<details>
<summary>Each point against the base: 9 rows</summary>

| Target (RPM) | Speed (RPM) | Thrust (g) | Power (W) | dB(A), mean | Base at equal speed | Δ (dB) | Δ thrust at equal speed (g) | Δ electrical power at equal speed (W) | Thrust ÷ Δ less idle at equal speed, the propeller's own (g/W) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | 1.9 (0.7 to 2.0) | 0.93 | 74.49 | 71.05 | 3.45 | 1.0 (-0.2 to 1.5) | 0.41 | 8 (3 to 8) |
| 3250 | 3250 | 4.93 (4.82 to 4.95) | 1.44 | 75.71 | 71.76 | 3.94 | 4.3 (4.1 to 4.5) | 0.80 | 8.0 (7.8 to 8.0) |
| 3700 | 3699 | 6.6 (5.5 to 6.8) | 1.69 | 78.62 | 76.41 | 2.21 | 5.7 (4.6 to 6.3) | 0.97 | 8.2 (6.9 to 8.5) |
| 4750 | 4751 | 10.90 (10.80 to 10.94) | 2.61 | 83.05 | 77.01 | 6.04 | 10.2 (10.1 to 10.4) | 1.76 | 6.91 (6.85 to 6.93) |
| 5200 | 5201 | 13.9 (13.0 to 14.2) | 3.09 | 84.75 | 79.67 | 5.07 | 13.0 (12.1 to 13.7) | 2.16 | 7.0 (6.5 to 7.2) |
| 6250 | 6250 | 19.92 (19.85 to 19.98) | 4.74 | 88.29 | 79.89 | 8.40 | 19.3 (19.2 to 19.5) | 3.64 | 5.76 (5.74 to 5.78) |
| 6700 | 6700 | 23.4 (22.6 to 23.9) | 5.66 | 89.77 | 82.86 | 6.90 | 22.6 (21.8 to 23.4) | 4.46 | 5.5 (5.3 to 5.6) |
| 7750 | 7748 | 31.00 (30.95 to 31.08) | 7.95 | 93.30 | 81.12 | 12.18 | 30.4 (30.2 to 30.6) | 6.62 | 4.82 (4.81 to 4.83) |
| 8200 | 8200 | 35.2 (34.6 to 35.8) | 9.23 | 94.06 | 79.31 | 14.75 | 34.4 (33.7 to 35.3) | 7.78 | 4.63 (4.55 to 4.72) |

</details>

### Loudness against thrust and power

**The A-weighted level against thrust.** Each settled point's A-weighted level, from its WAV files through the board's A-weighting, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its thrust from the zero line, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against thrust](charts/2026-12-26_1119_q_tip_3fins_100mm_92_level_against_thrust.svg)

**The A-weighted level against electrical power.** Each settled point's A-weighted level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its electrical power, the mean of V × I at the ESC, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against electrical power](charts/2026-12-26_1119_q_tip_3fins_100mm_93_level_against_power.svg)

**Thrust per watt against thrust.** Each settled point's thrust per watt, the zero line's thrust over its electrical power less the ESC's idle draw, against its thrust, the fair way to read it, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![Thrust per watt against thrust](charts/2026-12-26_1119_q_tip_3fins_100mm_94_grams_per_watt_against_thrust.svg)

**The level above 18 kHz against speed.** Each settled point's level above 18 kHz, above most adults' hearing: unweighted, from 18 kHz to the file's Nyquist frequency, 24 kHz at 48,000 a second, from its Welch power, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response. Nothing above the Nyquist frequency is recorded. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers.

![The level above 18 kHz against speed](charts/2026-12-26_1119_q_tip_3fins_100mm_95_above_18khz_against_speed.svg)

**The blade-passing tone against speed.** Each settled point's blade-passing tone, 3 × its dwells' measured speed ÷ 60, its level the greatest band within 2 % of it, and at least a band either side, per band of 2.93 Hz, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers, its tone at the same order of its own speed.

![The blade-passing tone against speed](charts/2026-12-26_1119_q_tip_3fins_100mm_96_bpf_against_speed.svg)

### Sound per frequency

Each settled point's one-third-octave bands (IEC 61260-1, base ten), A-weighted, the mean in dB of its dwells: each band's power its bins' density × the bin width, from the same Welch power as the spectra, a bin straddling a band's edge shared in proportion, each bin weighted by the A-weighting its window's dB(A) comes from, so that each window's bands add up, by energy, to its A-weighted level. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The levels are in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. A band with no power is drawn at the scale's floor, one without a value left blank. The unweighted bands are in point_bands.csv.

**The A-weighted one-third-octave bands.** 9 settled points, in speed order; a colour every 5 dB from -10 to 90 dB(A).

![The A-weighted one-third-octave bands](charts/2026-12-26_1119_q_tip_3fins_100mm_97_third_octave_map.svg)

**Each band against the base at equal speed.** Each band's delta, its A-weighted level less the base's, `2026-12-22_2038_base080`'s, at the point's speed, interpolated between the base's two settled points nearest in speed: red where this experiment is louder, blue where it is quieter, on a scale symmetric about 0 in steps of 5 dB, each centred on a multiple of it, to ±37.5 dB, which 90 % of the deltas lie within; a delta beyond it takes the end's colour; a cell with no base value, outside its range, hatched. An A-weighted delta equals the unweighted one only where the sound sits at the same frequencies on both sides: where a tone moves within its band, as tones do at equal thrust, the weighting's slope across the band moves the delta too, by up to the 3 to 6 dB it climbs across a band below 100 Hz. comparisons.csv holds both.

![Each band against the base at equal speed](charts/2026-12-26_1119_q_tip_3fins_100mm_98_band_deltas_at_equal_speed.svg)

### Spectra per point

Each settled point's spectra, a chart each in speed order: above, each microphone's spectrum, the mean in dB of its dwells', each 1/24-octave band the loudest of its 2.93 Hz bands (Welch's method, Hann windows of 16,384 samples at 48 kHz overlapping by half), as the noise across the run is, from 20 Hz to the Nyquist frequency, 24 kHz at 48,000 a second, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the region above 18 kHz, above most adults' hearing, shaded: the microphones are specified to 15 kHz, so a level there reads low, by an amount the part does not specify. The tones at the point's mean speed as dashed rules. Below, its one-third-octave bands, A-weighted, as steps, each microphone's dB(A), its dwells' mean, in the legend. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. Dotted, in each microphone's colour, the base's, `2026-12-22_2038_base080`'s, settled point nearest in speed within 5 %: a measured spectrum, not a blend of two, as the tones move with the speed.

<details>
<summary>Spectra per point: 9 charts</summary>

**The point of 2200 RPM.** 2,200 RPM measured, 1 dwell; dotted, the base's point of 2200 RPM, 2,200 RPM measured, +0.0 %.

![The point of 2200 RPM](charts/2026-12-26_1119_q_tip_3fins_100mm_99_point_spectrum.svg)

**The point of 3250 RPM.** 3,250 RPM measured, 1 dwell; the base has no settled point within 5 % of its speed, so it is not drawn.

![The point of 3250 RPM](charts/2026-12-26_1119_q_tip_3fins_100mm_100_point_spectrum.svg)

**The point of 3700 RPM.** 3,699 RPM measured, 1 dwell; dotted, the base's point of 3700 RPM, 3,699 RPM measured, -0.0 %.

![The point of 3700 RPM](charts/2026-12-26_1119_q_tip_3fins_100mm_101_point_spectrum.svg)

**The point of 4750 RPM.** 4,751 RPM measured, 1 dwell; the base has no settled point within 5 % of its speed, so it is not drawn.

![The point of 4750 RPM](charts/2026-12-26_1119_q_tip_3fins_100mm_102_point_spectrum.svg)

**The point of 5200 RPM.** 5,201 RPM measured, 1 dwell; dotted, the base's point of 5200 RPM, 5,199 RPM measured, -0.0 %.

![The point of 5200 RPM](charts/2026-12-26_1119_q_tip_3fins_100mm_103_point_spectrum.svg)

**The point of 6250 RPM.** 6,250 RPM measured, 1 dwell; the base has no settled point within 5 % of its speed, so it is not drawn.

![The point of 6250 RPM](charts/2026-12-26_1119_q_tip_3fins_100mm_104_point_spectrum.svg)

**The point of 6700 RPM.** 6,700 RPM measured, 1 dwell; dotted, the base's point of 6700 RPM, 6,700 RPM measured, -0.0 %.

![The point of 6700 RPM](charts/2026-12-26_1119_q_tip_3fins_100mm_105_point_spectrum.svg)

**The point of 7750 RPM.** 7,748 RPM measured, 1 dwell; the base has no settled point within 5 % of its speed, so it is not drawn.

![The point of 7750 RPM](charts/2026-12-26_1119_q_tip_3fins_100mm_106_point_spectrum.svg)

**The point of 8200 RPM.** 8,200 RPM measured, 1 dwell; dotted, the base's point of 8200 RPM, 8,199 RPM measured, -0.0 %.

![The point of 8200 RPM](charts/2026-12-26_1119_q_tip_3fins_100mm_107_point_spectrum.svg)

</details>

### The loudest point

The settled dwell with the greatest A-weighted level at any microphone, each level as the charts take it: its loads, its levels, its spectra and its tones, set against the base at equal speed.

- **Dwell:** `sweep 1, up leg, point 5 (8200 RPM)`, 8,200 RPM measured
- **Loads:** thrust 35.2 (34.6 to 35.8) g by the zeros either side; electrical power 9.2 W; 8.8 W less the ESC's idle draw; 3.98 (3.91 to 4.06) g/W less idle
- **Levels:** top 86.5 dB(A), 95.0 dB unweighted; plane 88.5 dB(A), 99.3 dB unweighted; bottom 98.1 dB(A), 111.2 dB unweighted; the loudest at the bottom microphone
- **Louder, not settled:** `sweep 1, up leg, point 7 (10000 RPM)`, 8,918 RPM measured, `unsettled, throttle_limited`: bottom 100.0 dB(A), 1.9 dB above the loudest point's; it did not settle, so it is no point of the comparisons
- **Base:** `2026-12-22_2038_base080`'s `sweep 1, up leg, point 5 (8200 RPM)`, 8,199 RPM measured, -0.0 %

**The loudest point's spectrum.** Welch's method over the whole recording, Hann windows of 16,384 samples at 48 kHz, as long at another rate, overlapping by half: the level in each band of 2.93 Hz, a tone at its own level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The base, `2026-12-22_2038_base080`, at its `sweep 1, up leg, point 5 (8200 RPM)`, as thinner grey lines beneath, each microphone's. The tones from the measured speed, 8,200 RPM, as dashed rules.

![The loudest point's spectrum](charts/2026-12-26_1119_q_tip_3fins_100mm_108_loudest_spectrum.svg)

Each tone's level, the greatest band within 2 % of its frequency, and at least a band either side, at each microphone: the base's at the same order of its own measured speed, and the difference, the experiment less the base.

| Tone | Frequency (Hz) | Base frequency (Hz) | top (dB) | top, base (dB) | top, Δ (dB) | plane (dB) | plane, base (dB) | plane, Δ (dB) | bottom (dB) | bottom, base (dB) | bottom, Δ (dB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| shaft | 136.7 | 136.6 | 62.3 | 38.1 | 24.3 | 71.0 | 45.4 | 25.6 | 88.9 | 53.7 | 35.2 |
| BPF | 410.0 | 409.9 | 61.9 | 31.4 | 30.4 | 82.7 | 34.7 | 48.0 | 79.5 | 39.2 | 40.2 |
| 2×BPF | 820.0 | 819.9 | 65.7 | 33.0 | 32.7 | 63.3 | 32.9 | 30.4 | 75.0 | 32.4 | 42.6 |
| 3×BPF | 1230.0 | 1229.8 | 56.1 | 26.2 | 29.9 | 58.1 | 30.4 | 27.7 | 69.2 | 37.9 | 31.3 |
| 4×BPF | 1640.0 | 1639.7 | 59.7 | 49.0 | 10.7 | 62.8 | 52.3 | 10.5 | 73.9 | 60.4 | 13.5 |
| 5×BPF | 2050.0 | 2049.6 | 57.4 | 27.3 | 30.0 | 55.6 | 26.4 | 29.1 | 63.0 | 33.7 | 29.2 |
| electrical | 820.0 | 819.9 | 65.7 | 33.0 | 32.7 | 63.3 | 32.9 | 30.4 | 75.0 | 32.4 | 42.6 |

The strongest other peaks of the bottom microphone's spectrum, loudest first: each a band standing 6 dB or more above the floor around it, the median of the bands within a sixth of an octave either side, none within a listed tone's reach, and none within a louder peak's, as a tone spread by a wandering speed is one peak.

| Frequency (Hz) | Level (dB) | Against the shaft |
|---:|---:|---:|
| 7338.9 | 65.1 | 53.70 × shaft |
| 8153.3 | 61.3 | 59.66 × shaft |
| 6527.3 | 55.3 | 47.76 × shaft |

### The noise across the run

Every recorded window in the order measured, 14 in all, one column each: the silence, each dwell, an unsettled or aborted one too, marked ×, and the silence after; a zero records nothing. The colour of each 1/24-octave band is the greatest of the bands of the window's spectrum that fall in it, from the same Hann windows as at the loudest point, 2.93 Hz each, so that the colours read on its spectrum's scale and a tone keeps its level at every frequency; broadband noise reads a dB or two above its level per band. One scale serves all the run's microphones, a colour every 5 dB from 5 dB, at or below its quietest band, to 105 dB, above its loudest, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); a band of zeros is drawn at the floor. Rules part the sweeps and, finer, the legs. On each dwell's column, short white marks at its shaft, BPF and 2×BPF from its measured speed, from the bottom up; the shaft's alone without blades.

**The top microphone's noise across the run.** 14 windows.

![The top microphone's noise across the run](charts/2026-12-26_1119_q_tip_3fins_100mm_109_noise_map_top.svg)

**The plane microphone's noise across the run.** 14 windows.

![The plane microphone's noise across the run](charts/2026-12-26_1119_q_tip_3fins_100mm_110_noise_map_plane.svg)

**The bottom microphone's noise across the run.** 14 windows.

![The bottom microphone's noise across the run](charts/2026-12-26_1119_q_tip_3fins_100mm_111_noise_map_bottom.svg)

### The wake's loading

The wake is the SDP810's mean at the mouth -- the P+ barb's open end, facing up into the wake -- less its zero line, straight between the zeros either side of each dwell, × 966 ÷ p for the window's pressure p in hPa: Sensirion calibrates the part at 966 hPa, so in a room at p hPa it reads p ÷ 966 of the true pressure (protocol.md, "Analysis"), here × 0.9409.

By momentum theory the total-pressure rise at the mouth is the **local loading** of the ring of the disc its air came through.

The mouth, 15 mm from the motor's axis and 102 mm above the base (config.json's `stand.wake_radius_mm` and `stand.wake_height_mm`), lies 48 mm below the propeller's plane, 0.96 R for the 100 mm of config.json's `propeller.diameter_mm`; there the slipstream has narrowed to 0.769 of its radius at the disc (actuator-disc theory, tools/stand.py's contraction), so the air at the mouth came through the disc at r = 19.5 mm, **r/R = 0.39**.

The **average loading** is the thrust from the zero line over the disc's area, T ÷ (π D² ÷ 4); the **ratio**, the wake over it, is that ring's share of the load: above 1 the ring carries more than the average, below 1 less. Both rest on config.json's diameter, 100 mm: the average loading goes as 1 ÷ D², so a diameter 1 % off moves every ratio 2 %, and r/R about 1 %; the print's own diameter is worth measuring. A dwell is given a ratio only where its average loading is at least 4 times each zero's uncertainty under it, so that neither zero alone moves the ratio by more than a quarter: the wake's, ±0.5 Pa, so 2 Pa at least; and the cell's, the largest step from one zero to the next in the dwell's sweep, which the zero line, straight between them, may have put anywhere: sweep 1's 1.288 g, its zero after flagged `zero_drift`, 1.61 Pa at this diameter, so 6.43 Pa (*The zeros*). 2 dwell(s) lie under it and have no ratio. Across the settled points the ratio runs 1.50 to 1.81; the run's, the wakes summed over the average loadings summed, so that each point counts by its load, is **1.671**; one sweep, so no spread to check: bring-up expects the sweeps to agree within a few percent.

**The wake against speed.** Each dwell's wake, its legs and sweeps as the speed charts draw them, an unsettled dwell too. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers, its wake the motor's own. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against speed](charts/2026-12-26_1119_q_tip_3fins_100mm_112_wake_against_speed.svg)

**The wake against thrust.** Each dwell's wake against its thrust from the zero line. The base, a baseline, makes no thrust, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against thrust](charts/2026-12-26_1119_q_tip_3fins_100mm_113_wake_against_thrust.svg)

**The local loading against thrust.** Each dwell's ratio, its wake over its average loading, T ÷ (π D² ÷ 4), against its thrust; the dotted line is the average, 1. The base, a baseline, makes no thrust and has no ratio, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The local loading against thrust](charts/2026-12-26_1119_q_tip_3fins_100mm_114_local_loading_against_thrust.svg)

**Each settled point**, the mean of its settled dwells over its legs and sweeps: the wake less its zero line, the correction at the point's pressure, the wake corrected, and the standard deviation of telemetry's 50 ms lines in each dwell, as read -- the wake's unsteadiness slower than about 10 Hz, the blades' passing averaged out by the lines; the room's pressure and the air's density. Then the average loading and the ratio, the point's wakes summed over its average loadings summed.

| Target (RPM) | Speed (RPM) | Thrust (g) | Less zero (Pa) | × 966 ÷ p | Wake (Pa) | Deviation as read (Pa) | Pressure (hPa) | Density (kg/m³) | Average loading (Pa) | Ratio |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | 1.91 | 4.110 | 0.9409 | 3.868 | 0.487 | 1026.64 | 1.2009 | 2.380 | – |
| 3250 | 3250 | 4.93 | 11.686 | 0.9409 | 10.996 | 0.922 | 1026.69 | 1.2112 | 6.161 | – |
| 3700 | 3699 | 6.56 | 13.052 | 0.9409 | 12.281 | 1.144 | 1026.63 | 1.2015 | 8.186 | 1.500 |
| 4750 | 4751 | 10.90 | 26.200 | 0.9409 | 24.651 | 1.857 | 1026.70 | 1.2110 | 13.611 | 1.811 |
| 5200 | 5201 | 13.86 | 28.003 | 0.9409 | 26.350 | 2.285 | 1026.63 | 1.2027 | 17.300 | 1.523 |
| 6250 | 6250 | 19.92 | 45.798 | 0.9409 | 43.091 | 2.815 | 1026.70 | 1.2107 | 24.875 | 1.732 |
| 6700 | 6700 | 23.40 | 50.568 | 0.9409 | 47.581 | 3.467 | 1026.63 | 1.2039 | 29.221 | 1.628 |
| 7750 | 7748 | 31.00 | 69.842 | 0.9409 | 65.714 | 3.542 | 1026.68 | 1.2104 | 38.713 | 1.697 |
| 8200 | 8200 | 35.20 | 78.761 | 0.9409 | 74.108 | 3.952 | 1026.66 | 1.2053 | 43.952 | 1.686 |

**Against the base at equal speed.** `2026-12-22_2038_base080`'s wake at each settled point's measured speed, interpolated; "no base" outside its range. A baseline is set against the speed alone: it makes no thrust, and its wake, the motor's own, is the background the propeller's stands on.

<details>
<summary>The wake against the base: 9 rows</summary>

| Target (RPM) | Speed (RPM) | Wake (Pa) | Base (Pa) | Δ wake (Pa) |
|---:|---:|---:|---:|---:|
| 2200 | 2200 | 3.87 | 0.00 | 3.87 |
| 3250 | 3250 | 11.00 | 0.00 | 11.00 |
| 3700 | 3699 | 12.28 | 0.00 | 12.28 |
| 4750 | 4751 | 24.65 | 0.00 | 24.65 |
| 5200 | 5201 | 26.35 | 0.00 | 26.34 |
| 6250 | 6250 | 43.09 | 0.02 | 43.07 |
| 6700 | 6700 | 47.58 | 0.02 | 47.56 |
| 7750 | 7748 | 65.71 | 0.03 | 65.68 |
| 8200 | 8200 | 74.11 | 0.03 | 74.07 |

</details>

**What the wake cannot tell:** as under [`2026-12-21_1901_std3f100`](#2026-12-21_1901_std3f100)'s wake.

### Vibration

Each dwell's vibration, each axis's RMS less its mean in mg, in the stand's axes as the board wrote them: points.csv's, the analyzer's own from the dwell's file under vibration/ where it read one. It is the stand's safety view: a print that cracks or a seat that loosens shakes here first. A dwell some of whose samples sit at the sensor's rail, ±16 g, its full scale, was clipped there, so its RMS reads low: a lower bound, marked with an open triangle in the charts and ≥ in the table, with the share of its samples at the rail, counted on each axis in its file; where the analyzer read no file for it, the board's `vibration_full_scale` warning inside its window marks all three of its axes so, as the warning names no axis and counts no sample, its share then "warned". The largest: y 3,562 mg at 8,934 RPM, `sweep 1, up leg, point 6 (9700 RPM)`; the base's largest at that speed 486 mg. No dwell reached the rail.

The run's watch and ceiling: the watch stops a dwell when an axis's 50 ms level runs over 100 % above its median, and at least 1 g above it, for 0.5 s; the ceiling stops the motor wherever it turns at 16 g RMS over 0.5 s on any axis (the experiment's own, config.json's `vibration`). The ceiling acts on 0.5 s and a dwell's level is its whole window's, so a dwell under the ceiling may have held 0.5 s above it, which would have stopped it: the table gives each dwell's highest axis as a whole % of the ceiling, marked near at 90 % or more. The watch's column is its largest excursion in the dwell as a share of its band, points.csv's, 1 at the band's edge, where the rule fires once held.

**The vibration against speed.** Each axis's RMS in mg against the speed, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line, over the run's speeds alone.

![The vibration against speed](charts/2026-12-26_1119_q_tip_3fins_100mm_115_vibration_against_speed.svg)

**The vibration against thrust.** Each axis's RMS in mg against the thrust from the zero line, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound.

![The vibration against thrust](charts/2026-12-26_1119_q_tip_3fins_100mm_116_vibration_against_thrust.svg)

Each dwell's vibration, the ones that did not settle too: each axis's RMS in mg, ≥ where it is a lower bound, and each such axis's share of its samples at the rail, in %; the highest axis against the ceiling, and the watch's largest excursion as a share of its band.

<details>
<summary>The vibration of each dwell: 12 rows</summary>

| Point | Speed (RPM) | Thrust (g) | x (mg) | y (mg) | z (mg) | At the rail (%) | Highest, % of the ceiling | Watch (share) | Flags |
|---|---:|---:|---:|---:|---:|---|---|---:|---|
| `sweep 1, up leg, point 1 (2200 RPM)` | 2200 | 1.9 (0.7 to 2.0) | 143 | 230 | 121 | – | 1 % (y) | 0.048 |  |
| `sweep 1, up leg, point 2 (3700 RPM)` | 3699 | 6.6 (5.5 to 6.8) | 165 | 967 | 257 | – | 6 % (y) | 0.100 |  |
| `sweep 1, up leg, point 3 (5200 RPM)` | 5201 | 13.9 (13.0 to 14.2) | 290 | 1,102 | 696 | – | 7 % (y) | 0.143 |  |
| `sweep 1, up leg, point 4 (6700 RPM)` | 6700 | 23.4 (22.6 to 23.9) | 454 | 3,078 | 1,656 | – | 19 % (y) | 0.153 |  |
| `sweep 1, up leg, point 5 (8200 RPM)` | 8200 | 35.2 (34.6 to 35.8) | 643 | 2,423 | 1,515 | – | 15 % (y) | 0.102 |  |
| `sweep 1, up leg, point 6 (9700 RPM)` | 8934 | 41.5 (41.1 to 42.4) | 775 | 3,562 | 1,284 | – | 22 % (y) | 0.460 | `unsettled, throttle_limited` |
| `sweep 1, up leg, point 7 (10000 RPM)` | 8918 | 41.3 (41.2 to 42.4) | 696 | 3,156 | 1,789 | – | 20 % (y) | 0.268 | `unsettled, throttle_limited` |
| `sweep 1, down leg, point 1 (9250 RPM)` | 8920 | 41.23 (41.19 to 41.32) | 771 | 3,464 | 1,356 | – | 22 % (y) | 0.748 | `unsettled, throttle_limited` |
| `sweep 1, down leg, point 2 (7750 RPM)` | 7748 | 31.00 (30.95 to 31.08) | 564 | 2,183 | 969 | – | 14 % (y) | 0.168 |  |
| `sweep 1, down leg, point 3 (6250 RPM)` | 6250 | 19.92 (19.85 to 19.98) | 358 | 1,588 | 1,631 | – | 10 % (z) | 0.073 |  |
| `sweep 1, down leg, point 4 (4750 RPM)` | 4751 | 10.90 (10.80 to 10.94) | 338 | 976 | 926 | – | 6 % (y) | 0.156 |  |
| `sweep 1, down leg, point 5 (3250 RPM)` | 3250 | 4.93 (4.82 to 4.95) | 116 | 781 | 142 | – | 5 % (y) | 0.076 |  |

</details>

### The dwells and the silences

The analyzer's values, from telemetry.csv and the WAV files; a dry run's speed is points.csv's, simulated. Thrust and the power less the ESC's idle draw from the zero line, and g/W the one over the other, where that power is above zero; the wake from the zero line × 966 ÷ p, a dwell's alone. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

| Point | Speed (RPM) | Thrust (g) | Power (W) | Less idle (W) | Current (A) | Supply (V) | g/W less idle | top dB(A) | plane dB(A) | bottom dB(A) | Wake (Pa) | ESC (°C) | Flags | Check |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `the silence` | – | – | 0.370 | – | 0.0249 | 14.8818 | – | 56.06 | 56.45 | 59.52 | – | – |  | ✓ |
| `sweep 1, up leg, point 1 (2200 RPM)` | 2200.2 | 1.9 (0.7 to 2.0) | 0.928 | 0.551 | 0.0624 | 14.8756 | 3 (1 to 4) | 68.93 | 77.30 | 73.61 | 3.868 | 39.2 |  | ✓ |
| `sweep 1, up leg, point 2 (3700 RPM)` | 3699.3 | 6.6 (5.5 to 6.8) | 1.688 | 1.308 | 0.1136 | 14.8669 | 5.0 (4.2 to 5.2) | 72.37 | 80.60 | 79.36 | 12.281 | 37.6 |  | ✓ |
| `sweep 1, up leg, point 3 (5200 RPM)` | 5200.6 | 13.9 (13.0 to 14.2) | 3.092 | 2.708 | 0.2082 | 14.8517 | 5.1 (4.8 to 5.3) | 77.86 | 83.93 | 87.68 | 26.350 | 38.2 |  | ✓ |
| `sweep 1, up leg, point 4 (6700 RPM)` | 6699.5 | 23.4 (22.6 to 23.9) | 5.657 | 5.270 | 0.3817 | 14.8214 | 4.4 (4.3 to 4.5) | 83.26 | 86.42 | 93.41 | 47.581 | 38.8 |  | ✓ |
| `sweep 1, up leg, point 5 (8200 RPM)` | 8200.1 | 35.2 (34.6 to 35.8) | 9.227 | 8.838 | 0.6244 | 14.7777 | 3.98 (3.91 to 4.06) | 86.53 | 88.48 | 98.12 | 74.108 | 39.0 |  | ✓ |
| `sweep 1, up leg, point 6 (9700 RPM)` | 8934.1 | 41.5 (41.1 to 42.4) | 11.514 | 11.119 | 0.7806 | 14.7497 | 3.73 (3.70 to 3.81) | 87.45 | 89.43 | 100.01 | 87.050 | 38.6 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, up leg, point 7 (10000 RPM)` | 8918.4 | 41.3 (41.2 to 42.4) | 11.508 | 11.106 | 0.7803 | 14.7487 | 3.72 (3.71 to 3.82) | 87.58 | 89.91 | 100.03 | 87.225 | 38.7 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, down leg, point 1 (9250 RPM)` | 8919.9 | 41.23 (41.19 to 41.32) | 11.496 | 11.096 | 0.7795 | 14.7488 | 3.716 (3.712 to 3.724) | 87.59 | 89.99 | 99.93 | 86.463 | 37.4 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, down leg, point 2 (7750 RPM)` | 7748.4 | 31.00 (30.95 to 31.08) | 7.954 | 7.555 | 0.5377 | 14.7920 | 4.104 (4.096 to 4.114) | 86.72 | 89.01 | 97.12 | 65.714 | 37.6 |  | ✓ |
| `sweep 1, down leg, point 3 (6250 RPM)` | 6249.6 | 19.92 (19.85 to 19.98) | 4.736 | 4.340 | 0.3193 | 14.8305 | 4.59 (4.57 to 4.60) | 81.66 | 85.83 | 91.75 | 43.091 | 37.2 |  | ✓ |
| `sweep 1, down leg, point 4 (4750 RPM)` | 4750.6 | 10.90 (10.80 to 10.94) | 2.609 | 2.216 | 0.1756 | 14.8562 | 4.92 (4.88 to 4.94) | 77.94 | 81.64 | 86.00 | 24.651 | 35.7 |  | ✓ |
| `sweep 1, down leg, point 5 (3250 RPM)` | 3249.9 | 4.93 (4.82 to 4.95) | 1.440 | 1.049 | 0.0968 | 14.8705 | 4.70 (4.59 to 4.72) | 69.36 | 77.68 | 76.47 | 10.996 | 35.7 |  | ✓ |
| `the silence after` | – | -0.067 | 0.374 | – | 0.0251 | 14.8821 | – | 55.19 | 56.53 | 59.61 | – | – |  | ✓ |

### The room

Each microphone's A-weighted level in the silence before the sweeps and in the silence after them, from the WAV files, less the position's offset; the floor is their energy mean, or one silence's level alone, and more than 3 dB between them is a change.

| Microphone | The silence dB(A) | The silence after dB(A) | Change (dB) | Floor dB(A) | Changed |
|---|---:|---:|---:|---:|---|
| top | 56.06 | 55.19 | -0.87 | 55.65 | no |
| plane | 56.45 | 56.53 | +0.09 | 56.49 | no |
| bottom | 59.52 | 59.61 | +0.09 | 59.56 | no |

### The room's air

Each room sensor's reading made the room's by the board over the run, beside the room's, which the experiments take: its own plus the offset config.json says it used -- `calibration.room_temperature_offset_c` the SHT45's, `calibration.bmp280_temperature_offset_c` the BMP280's, `calibration.aht20_temperature_offset_c` the AHT20's -- each the mean, and the range, of its windows' means in points.csv, as the board wrote them: nothing is added here. Above the room's, the part's made the room's less the room's, the mean over the windows that have both and whose room's temperature another part gave, the BMP280 never set against itself: near 0 where its offset agrees with the room's part's, the SHT45's while it answers, and the part's own warmth where its offset is still 0. Of its 17 windows, the room's temperature was the SHT45's in 17.

| Sensor | Its own (°C) | Its offset (°C) | Made the room's (°C) | Its range (°C) | Above the room's (°C) | Humidity made the room's (%) | Above the room's (%) | Windows |
|---|---:|---|---:|---|---:|---:|---:|---:|
| Room, as the experiments take it | – | – | 21.62 | 20.61 to 23.08 | – | 60.00 | – | 17 |
| SHT45 | 24.62 | -3 | 21.62 | 20.61 to 23.08 | 0.00 | 60.00 | 0.00 | 17 |
| BMP280 | 23.43 | -3 | 20.43 | 19.65 to 21.84 | -1.19 | – | – | 17 |
| AHT20 | 23.23 | 0 | 23.23 | 22.48 to 24.67 | 1.61 | 60.19 | 0.19 | 17 |

Each reads the air where it stands: the BMP280 and the AHT20 share one module under the display's stand, the SHT45 stands in its slot beside the perfboard, and the electronics warm each differently, so the three differ and none is the room's. Each part's own accuracy adds a little, typically ±0.1 °C and ±1 % for the SHT45, ±0.3 °C and ±2 % for the AHT20, and ±0.5 °C at 25 °C for the BMP280, whose temperature is its die's, kept to compensate its pressure (their datasheets). A relative humidity belongs to its own part's temperature: the board moves each part's to its own temperature made the room's, so the AHT20's agrees with the room's, the SHT45's, only where its offset brings its temperature to the room's. A reference thermometer in the room set against each part's own gives each offset again, three subtractions from one reading (bring-up, "The room's air").

Each window's air, the means of the BMP280's reads and of the room's temperature and humidity, the SHT45's plus -3 °C, inside it, the pressure with the BMP280's offset from a weather station (`calibration.room_pressure_offset_pa`), and the air's density from them by CIPM-2007 (Picard and others); an input that is missing is replaced alone, standard pressure for the BMP280's, config.json's temperature for the SHT45's and the BMP280's, and 50 % humidity, as the last column says.

| Window | Pressure (hPa) | Temperature (°C) | Humidity (%) | Density (kg/m³) | From |
|---|---:|---:|---:|---:|---|
| `the silence` | 1026.64 | 23.04 | 57.24 | 1.2008 | measured |
| `sweep 1, the zero before` | 1026.64 | 23.08 | 57.07 | 1.2006 | measured |
| `sweep 1, up leg, point 1 (2200 RPM)` | 1026.64 | 23.02 | 56.72 | 1.2009 | measured |
| `sweep 1, up leg, point 2 (3700 RPM)` | 1026.63 | 22.88 | 56.90 | 1.2015 | measured |
| `sweep 1, up leg, point 3 (5200 RPM)` | 1026.63 | 22.61 | 57.43 | 1.2027 | measured |
| `sweep 1, up leg, point 4 (6700 RPM)` | 1026.63 | 22.32 | 58.08 | 1.2039 | measured |
| `sweep 1, up leg, point 5 (8200 RPM)` | 1026.66 | 22.00 | 58.74 | 1.2053 | measured |
| `sweep 1, up leg, point 6 (9700 RPM)` | 1026.72 | 21.46 | 60.08 | 1.2077 | measured |
| `sweep 1, up leg, point 7 (10000 RPM)` | 1026.71 | 21.11 | 61.04 | 1.2091 | measured |
| `sweep 1, the zero at the turn` | 1026.73 | 20.98 | 61.38 | 1.2097 | measured |
| `sweep 1, down leg, point 1 (9250 RPM)` | 1026.71 | 20.89 | 61.62 | 1.2101 | measured |
| `sweep 1, down leg, point 2 (7750 RPM)` | 1026.68 | 20.81 | 61.87 | 1.2104 | measured |
| `sweep 1, down leg, point 3 (6250 RPM)` | 1026.70 | 20.74 | 62.10 | 1.2107 | measured |
| `sweep 1, down leg, point 4 (4750 RPM)` | 1026.70 | 20.67 | 62.24 | 1.2110 | measured |
| `sweep 1, down leg, point 5 (3250 RPM)` | 1026.69 | 20.61 | 62.44 | 1.2112 | measured |
| `sweep 1, the zero after` | 1026.68 | 20.62 | 62.56 | 1.2112 | measured |
| `the silence after` | 1026.68 | 20.68 | 62.48 | 1.2109 | measured |

### The zeros

Each zero's cell mean, its drift since the zero before, the armed ESC's idle current and the wake's pressure at rest.

| Zero | Cell mean (counts) | Drift (g) | Idle current (A) | Wake (Pa) | Flags | Check |
|---|---:|---:|---:|---:|---|---|
| `sweep 1, the zero before` | -223817.3 | – | 0.0251 | -0.039 |  | ✓ |
| `sweep 1, the zero at the turn` | -199590.3 | 1.2875 | 0.0276 | -0.037 |  | ✓ |
| `sweep 1, the zero after` | -202071.2 | -0.1318 | 0.0261 | -0.034 | `zero_drift` | ✓ |

### Events

| Time | Kind | Client | Text |
|---|---|---|---|
| 11:19:09 | `reply` | `browser1` | `check level=warning code=base_supply text=the supply is at 14876 mV today and was 8964 mV at the base, over 10 % apart` |
| 11:19:09 | `reply` | `browser1` | `check level=warning code=weighed_mass text=the weighed mass, -9.92 g, is under -0.5 g: a lead caught, or a stale calibration` |
| 11:19:09 | `event` |  | `event time_us=1881902391 kind=start text=propeller q_tip_3fins_100mm: 1 sweep of 7 points up and 5 down, dwell 10 s` |
| 11:19:10 | `event` |  | `event time_us=1882193158 kind=silence text=the silence, 10 s` |
| 11:19:20 | `event` |  | `event time_us=1892620098 kind=sweep text=sweep 1 of 1` |
| 11:19:21 | `warning` |  | `warning time_us=1893621348 code=esc_silent text=no reply 1 s into arming: the line held low 3 s, then try 2 of 5` |
| 11:21:14 | `warning` |  | `warning time_us=2006654606 code=card_slow text=experiments/2026-12-26_1119_q_tip_3fins_100mm/audio/sweep1_up_06_plane.wav took 611 ms to write` |
| 11:21:15 | `warning` |  | `warning time_us=2007235379 code=card_slow text=experiments/2026-12-26_1119_q_tip_3fins_100mm/audio/sweep1_up_06_top.wav took 571 ms to write` |
| 11:21:15 | `warning` |  | `warning time_us=2007890720 code=card_slow text=experiments/2026-12-26_1119_q_tip_3fins_100mm/audio/sweep1_up_06_bottom.wav took 650 ms to write` |
| 11:21:39 | `event` |  | `event time_us=2031748149 kind=turn text=sweep 1 of 1: the up leg ends at 10000 RPM` |
| 11:21:40 | `warning` |  | `warning time_us=2032499374 code=card_slow text=experiments/2026-12-26_1119_q_tip_3fins_100mm/audio/sweep1_up_07_plane.wav took 565 ms to write` |
| 11:21:41 | `warning` |  | `warning time_us=2033059002 code=card_slow text=experiments/2026-12-26_1119_q_tip_3fins_100mm/audio/sweep1_up_07_top.wav took 550 ms to write` |
| 11:22:42 | `warning` |  | `warning time_us=2094697286 code=bad_replies text=114 of 1000 replies failed in the last second` |
| 11:23:35 | `event` |  | `event time_us=2147018132 kind=zero_drift text=sweep 1 of 1: the zeros are more than 0.1 g apart` |
| 11:23:38 | `event` |  | `event time_us=2150268114 kind=silence text=the silence after the sweeps, 10 s` |
| 11:23:48 | `event` |  | `event time_us=2160719868 kind=done text=done: 1 sweep; the room's floor, the energy mean of the two silences: top 61.7, plane 62.5, bottom 65.6 dB(A), the two within 3 dB of each other` |
| 11:23:50 | `warning` |  | `warning time_us=2162050951 code=card_slow text=experiments/2026-12-26_1119_q_tip_3fins_100mm/audio/silence_after_bottom.wav took 572 ms to write` |
| 11:23:50 | `event` |  | `event time_us=2162479608 kind=report text=2026-12-26_1119_q_tip_3fins_100mm: results.json written, 12 dwells, in 171 ms; the card's thread kept 8780 bytes of its stack; begun with 153 KB of internal RAM free, 114 KB of it DMA-capable, 62 KB in one piece` |

## `2026-12-26_1106_scimitar_3fins_100mm`

**Run:** `scimitar_3fins_100mm, 100 mm, 14.9 V`, as the legends and tables name it.

- **Kind:** `propeller`
- **Name:** `scimitar_3fins_100mm`
- **Diameter:** 100 mm (config.json's `propeller.diameter_mm`; the wake's average loading, ratio and r/R rest on it)
- **State:** `done`
- **Firmware:** `0.8.32d6d73`
- **Started:** `2026-12-26T11:06:45-05:00`
- **Sweeps:** `1`
- **Dwell:** `10 s`
- **Zero at the top's turn:** yes: each sweep set to stop for a zero between its legs
- **Description:** `3 bladed scimitar propeller`
- **Where:** `propellers/scimitar_3fins_100mm_data`
- **Sensors:** cell: calibrated; wake: `SDP810-500Pa`; vibration: yes; microphones: `top, plane, bottom`
- **Microphones' recordings:** all 42 read one bit late by this firmware and put right here, so that each level is 6.02 dB below points.csv's; lower still in the 8 loud enough to pass half of the microphone's full scale, where such a file turns the sign: 151,783 samples turned back
- **Supply:** 14,884 mV, near the 15 V setting; the charger 3,000 mA; the motor's unloaded top 43,164 RPM (kv × V)
- **Limits at the experiment's voltage:** the throttle ceiling 572 of 1999 (while armed, the board works it out again at each INA226 result from the loaded voltage, so under load it was higher by the supply's sag); the soft limit 33.49 W; the range rule at 101.67 g lifting, -78.33 g pushing; the force stop at 121.67 g lifting, -98.33 g pushing; the cell rated 100 g; the propeller weighed -10.636 g, declared 3 g, 13.6 g apart: a lead caught, a stale tare, or a part weighed with it
- **Thrust's floor:** 0.1 g (`watch_thrust_floor_g`): a thrust sample must also be this far from its median
- **Vibration's watch and ceiling:** the watch stops a dwell when an axis's 50 ms level runs over 100 % above its median, and at least 1 g above it, for 0.5 s; the ceiling stops the motor wherever it turns at 16 g RMS over 0.5 s on any axis (the experiment's own, config.json's `vibration`)
- **Stops:** an arming that failed, `inspection_needed` (sweep 1)
- **Room's temperature:** the SHT45's plus -3 °C (`calibration.room_temperature_offset_c` in config.json): points.csv's room temperature and humidity are the room's, as the board corrected them
- **Room's floor:** top 57.5, plane 56.7, bottom 61.0 dB(A), the energy mean of the two silences
- **Air:** ρ 1.2014 to 1.2111 kg/m³ over the run (CIPM-2007), from 1026.72 to 1026.83 hPa, 20.67 to 22.91 °C and 56.9 to 62.2 % over its 17 windows: from the BMP280's pressure as read -- its offset, `calibration.room_pressure_offset_pa`, is 0 Pa, not yet set against a weather station (bring-up, "The room's air") -- and the room's temperature and humidity, the SHT45's plus -3 °C
- **Base:** `2026-12-22_2038_base080` (from `--base`; drawn in grey)

**The run:** 9 of the 12 dwells recorded settled, of 12 planned; 3 did not, aimed at 9,700, 10,000 and 9,250 RPM and reaching 9,265, 9,241 and 9,192 RPM; all throttle-limited, the throttle ceiling 572 of 1999 at the run's voltage, the throttle over each 572 to 577 on average and 577 at most (a mean below the ceiling where the throttle reached it for part of the window; a greatest above it where the ceiling rose as the loaded supply sagged), about 4.2 to 4.3 V to the motor on average; the top reached 9,265 RPM, 37.8 g, 10.7 W, a dwell that did not settle; the climb ended: two points in a row unsettled, the last at 10,000 RPM. No speed was measured settled on both legs, so a leg's offset cannot be told from the speed's own effect: each point is one leg's.

### The board's numbers

✗ **2 of 327 numbers disagree** with what the files give:

- `sweep 1, attempt 2, up leg, point 3 (5200 RPM): vibration_lost: points.csv 492 samples, recomputed 481 samples (11 samples; allowed 0)`
- `sweep 1, attempt 2, down leg, point 5 (3250 RPM): vibration_lost: points.csv 571 samples, recomputed 563 samples (8 samples; allowed 0)`

**The zero:** points.csv's thrust, idle draw and wake agree reckoned against the last zero before each window, as the board writes them; against the zero line, 32 of the 47 would disagree.

32 cells are empty in points.csv and in the files alike, a part that was missing: consistent, and not counted as numbers compared. The room's air and the watch's columns are in no other file, so are never checked.

### The board's report

✓ **results.json agrees.** All 229 of its members compared agree with the analyzer's own working of the same points.csv, config.json, events.csv and files: counts, words and copied numbers equal, worked-out numbers within half a unit in the sixth significant digit it printed.

### Files

✓ 64 files; index.csv names every recording present and each one it names is there.

**Notes:**

* `config.json's id is 2026-12-26_1106_scimitar_3fins_100mm, its folder scimitar_3fins_100mm_data`

telemetry.csv: 5744 lines over 287.1 s, 0 dropped. Microphone offsets: `none in config.json's calibration: 0 dB assumed`.

### Board health

The main board's own state, once a second, from health.csv: 287 rows over 287 s. The CPU's load is the share of each second its busier core spent outside its FreeRTOS idle task, each core's own beside it: core 0 runs the system's work, the Wi-Fi, the card, the web server and the display, and core 1 the measurement's, the DShot line, the sensors and the main loop; the chip's temperature is its own sensor's, the silicon's, above the board's.

✓ Nothing to flag: internal RAM stayed at 48 KB or more, the busier core under 90 % or there for a second at most, the chip at 70 °C or less.

**The board's health over the run.** Each value as read once a second, a long run's lines thinned to each stretch's least and greatest, core 0's load muted under core 1's, the internal RAM's least since boot muted under what was free; the flags' thresholds dotted; the silences and the legs shaded, from points.csv.

![The board's health over the run](charts/2026-12-26_1106_scimitar_3fins_100mm_117_board_health.svg)

| Value | Least | Greatest | Mean | Rows |
|---|---:|---:|---:|---:|
| CPU load, the busier core (%) | 37.7 | 60.8 | 52.6 | 287 |
| Core 0 load, the system's (%) | 5.2 | 55.6 | 15.5 | 287 |
| Core 1 load, the measurement's (%) | 37.7 | 60.8 | 52.6 | 287 |
| Internal RAM free (KB) | 138 | 152 | 145.4 | 287 |
| Internal RAM, least since boot (KB) | 126 | 126 | 126.0 | 287 |
| PSRAM free (KB) | 18350 | 18354 | 18353.9 | 287 |
| Chip temperature (°C) | 29.1 | 34.1 | 31.6 | 287 |

The internal RAM's lowest during the run, 138 KB, comes from the once-a-second reads of what was free: the heaps' low-water marks, summed, fell no lower during the run. A mark counts only where it fell during the run: before the boot's first row it may be the boot's own.

### Against speed

**Thrust against speed.** Thrust from the zero line, straight between the zeros either side of each dwell. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Thrust against speed](charts/2026-12-26_1106_scimitar_3fins_100mm_118_thrust_against_speed.svg)

**Electrical power against speed.** The mean of V × I at the ESC, from the INA226's results in each window. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Electrical power against speed](charts/2026-12-26_1106_scimitar_3fins_100mm_119_power_against_speed.svg)

**The top microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The top microphone's A-weighted level against speed](charts/2026-12-26_1106_scimitar_3fins_100mm_120_sound_top_against_speed.svg)

**The plane microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The plane microphone's A-weighted level against speed](charts/2026-12-26_1106_scimitar_3fins_100mm_121_sound_plane_against_speed.svg)

**The bottom microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The bottom microphone's A-weighted level against speed](charts/2026-12-26_1106_scimitar_3fins_100mm_122_sound_bottom_against_speed.svg)

### Against the base

The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), at each settled point's mean speed, interpolated between its own two nearest settled points, or its end point's own where the point's speed lies within 1 % past it, the same target measured again; "no base" outside its range, as nothing is extrapolated. Each point is the mean of its legs and sweeps, its leg the one its dwells were on, "both" where they were on each; "less idle" is the electrical power less the ESC's idle draw, from the zero line. Against a baseline, the thrust in grams alone: a baseline makes no thrust, and a share of its thrust, the cell's noise, would say nothing. Against the motor alone, Δ power is the power the propeller adds to the unloaded motor's, and it also carries the load's own losses in the motor's windings and the ESC, which grow with the current: so the propeller's own thrust per watt, its thrust over Δ less idle, is the propeller's and the drive's together, not the propeller's at its shaft; the run's own g/W less idle, less the base's, would set its thrust against the cell's noise. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

The base ran at 8.96 V and this run at 14.88 V, more than 10 % apart, past what the board's setup check warns of: the ESC's idle draw was 0.210 W at the base's voltage and 0.391 W at this run's, so the base's power and sound are a drive's at 9.0 V, and each delta sets this run against them: the drive's own losses and noise at 14.9 V were not measured.

| Target (RPM) | Speed (RPM) | Leg | Thrust (g) | Base (g) | Δ thrust (g) | Power (W) | Base (W) | Δ power (W) | Δ power (%) | Δ less idle (W) | Δ less idle (%) | Thrust ÷ Δ less idle (g/W) | Δ top (dB) | Δ plane (dB) | Δ bottom (dB) |
|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | up | 1.3 (0.2 to 1.4) | 0.9 (0.5 to 0.9) | 0.4 (-0.7 to 0.9) | 0.90 | 0.52 | 0.38 | 72.5 | 0.21 | 68.7 | 6 (1 to 7) | -1.55 | -3.55 | 1.29 |
| 3250 | 3250 | down | 4.2 (4.0 to 4.2) | 0.7 (0.5 to 0.7) | 3.5 (3.3 to 3.7) | 1.37 | 0.64 | 0.73 | 113.9 | 0.55 | 127.4 | 7.6 (7.3 to 7.7) | 1.60 | 2.73 | 2.84 |
| 3700 | 3700 | up | 5.6 (4.6 to 5.9) | 0.8 (0.5 to 0.9) | 4.8 (3.7 to 5.3) | 1.60 | 0.72 | 0.88 | 123.5 | 0.72 | 141.6 | 7.8 (6.4 to 8.2) | -2.34 | -1.91 | 2.81 |
| 4750 | 4750 | down | 9.9 (9.7 to 10.0) | 0.7 (0.5 to 0.7) | 9.2 (9.0 to 9.5) | 2.39 | 0.85 | 1.55 | 182.4 | 1.36 | 213.5 | 7.27 (7.15 to 7.31) | 1.67 | 3.04 | 9.20 |
| 5200 | 5200 | up | 11.9 (11.0 to 12.3) | 0.8 (0.5 to 0.9) | 11.1 (10.1 to 11.8) | 2.89 | 0.93 | 1.96 | 209.5 | 1.79 | 246.6 | 6.7 (6.2 to 6.9) | 0.38 | 1.73 | 10.04 |
| 6250 | 6251 | down | 17.6 (17.5 to 17.7) | 0.6 (0.5 to 0.7) | 17.0 (16.8 to 17.2) | 4.19 | 1.09 | 3.10 | 283.5 | 2.91 | 329.6 | 6.05 (6.01 to 6.08) | 2.75 | 4.36 | 10.60 |
| 6700 | 6699 | up | 20.0 (19.3 to 20.5) | 0.8 (0.5 to 0.9) | 19.3 (18.4 to 20.0) | 5.03 | 1.19 | 3.84 | 321.5 | 3.66 | 372.4 | 5.5 (5.3 to 5.6) | -0.32 | 1.63 | 9.72 |
| 7750 | 7751 | down | 26.8 (26.7 to 26.9) | 0.6 (0.5 to 0.7) | 26.1 (26.0 to 26.4) | 6.84 | 1.33 | 5.51 | 414.0 | 5.32 | 474.4 | 5.03 (5.01 to 5.06) | 6.36 | 5.91 | 13.89 |
| 8200 | 8201 | up | 30.0 (29.4 to 30.6) | 0.8 (0.5 to 0.9) | 29.2 (28.5 to 30.1) | 7.81 | 1.45 | 6.36 | 439.9 | 6.19 | 500.1 | 4.9 (4.7 to 5.0) | 7.87 | 7.49 | 16.73 |

### Which is louder

Each settled point against the base, `2026-12-22_2038_base080`, at equal thrust, equal electrical power and equal speed: the base's value at the point's speed interpolated between its two settled points nearest in speed, and at its thrust or power between the two of its settled points, next to each other in the order of their speeds, that hold the point's thrust or power between them; none outside its range, as nothing is extrapolated, nor where the base's thrust or power turns back as its speed rises and two stretches of it hold the point's. A verdict is the same when every delta is exactly 0; no difference when every delta lies within the sweeps' scatter at its point, the larger of this experiment's there and the base's at its two neighbours; else louder or quieter when every delta has that sign, else mixed. Each level is the mean in dB of a point's dwells, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the microphones' mean is the energy mean of the levels at the top, plane and bottom microphones, which both have. As the base, `2026-12-22_2038_base080`, is a baseline, the two are compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background. A level within 3 dB of its room's floor, the energy mean of its two silences' levels, is mostly the room's and the microphones' own noise, and only a bound: a delta against a base there is at least what it reads, one of this experiment's there at most, and with both there says nothing; such points are left out of a verdict that has others.

- Over the range of speed the 7 runs against this base share, each end widened by 1 %, so that their headlines read alike. At equal speed (3,700 to 4,750 RPM, 2 points): mixed on the microphones' mean, from -0.19 to +5.25 dB(A), +2.5 on average, 7.0 g more thrust (from +4.8 to +9.2 g) and 1.2 W more electrical power (from +0.9 to +1.5 W). With one sweep, there is no scatter to judge by. Above 18 kHz: mixed, from -1.67 to +3.33 dB, +0.8 on average.

**Notes:**

* `the base 2026-12-22_2038_base080 is a baseline, compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background`

Every verdict: each level along each axis, at each microphone and at their mean, over the points the base covers, along this run's own range, not the range the runs against the base share, so a mean here may differ from its headline's.

| Axis | Level | Microphone | Points | Range | Mean Δ (dB) | Least Δ (dB) | Greatest Δ (dB) | Verdict |
|---|---|---|---:|---|---:|---:|---:|---|
| equal speed | A-weighted | top | 9 | 2,200 to 8,201 RPM | 1.82 | -2.34 | 7.87 | mixed, from -2.34 to +7.87 dB; one sweep, no scatter to judge by |
| equal speed | A-weighted | plane | 9 | 2,200 to 8,201 RPM | 2.38 | -3.55 | 7.49 | mixed, from -3.55 to +7.49 dB; one sweep, no scatter to judge by |
| equal speed | A-weighted | bottom | 9 | 2,200 to 8,201 RPM | 8.57 | 1.29 | 16.73 | louder; one sweep, no scatter to judge by |
| equal speed | A-weighted | mean | 9 | 2,200 to 8,201 RPM | 5.22 | -2.48 | 13.49 | mixed, from -2.48 to +13.49 dB; one sweep, no scatter to judge by |
| equal speed | unweighted | top | 7 | 3,250 to 7,751 RPM | 2.07 | -1.92 | 6.19 | mixed, from -1.92 to +6.19 dB; one sweep, no scatter to judge by; 2 points within 3 dB of a room's floor left out |
| equal speed | unweighted | plane | 9 | 2,200 to 8,201 RPM | 4.67 | 1.33 | 9.44 | louder; one sweep, no scatter to judge by |
| equal speed | unweighted | bottom | 6 | 3,250 to 8,201 RPM | 14.70 | 6.60 | 21.71 | louder; one sweep, no scatter to judge by; 3 points within 3 dB of a room's floor left out |
| equal speed | unweighted | mean | 8 | 3,250 to 8,201 RPM | 10.56 | 3.75 | 17.79 | louder; one sweep, no scatter to judge by; 1 point within 3 dB of a room's floor left out |
| equal speed | above 18 kHz | top | 9 | 2,200 to 8,201 RPM | 0.71 | -3.00 | 5.02 | mixed, from -3.00 to +5.02 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | plane | 9 | 2,200 to 8,201 RPM | 2.12 | -3.64 | 6.80 | mixed, from -3.64 to +6.80 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | bottom | 9 | 2,200 to 8,201 RPM | 2.93 | -0.19 | 6.42 | mixed, from -0.19 to +6.42 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | mean | 9 | 2,200 to 8,201 RPM | 1.98 | -2.87 | 6.37 | mixed, from -2.87 to +6.37 dB; one sweep, no scatter to judge by |

Every point's comparison: its speed, thrust and power, the microphones' mean dB(A), the base's at each axis and the delta, "no base" outside its range, and the loads' deltas, in their own units, as a share of a baseline's thrust, the cell's noise, would say nothing, and in place of a delta of g/W, which would set the thrust against that noise, the propeller's own thrust per watt, its thrust over its power less idle less the motor alone's, which also carries the drive's extra losses under its load. A thrust, and a value made from it, has in brackets the range its zeros allow where the cell's zero moved by more than 0.1 g, as "Against the base" says.

<details>
<summary>Each point against the base: 9 rows</summary>

| Target (RPM) | Speed (RPM) | Thrust (g) | Power (W) | dB(A), mean | Base at equal speed | Δ (dB) | Δ thrust at equal speed (g) | Δ electrical power at equal speed (W) | Thrust ÷ Δ less idle at equal speed, the propeller's own (g/W) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | 1.3 (0.2 to 1.4) | 0.90 | 68.57 | 71.05 | -2.48 | 0.4 (-0.7 to 0.9) | 0.38 | 6 (1 to 7) |
| 3250 | 3250 | 4.2 (4.0 to 4.2) | 1.37 | 74.28 | 71.76 | 2.52 | 3.5 (3.3 to 3.7) | 0.73 | 7.6 (7.3 to 7.7) |
| 3700 | 3700 | 5.6 (4.6 to 5.9) | 1.60 | 76.23 | 76.41 | -0.19 | 4.8 (3.7 to 5.3) | 0.88 | 7.8 (6.4 to 8.2) |
| 4750 | 4750 | 9.9 (9.7 to 10.0) | 2.39 | 82.25 | 77.00 | 5.25 | 9.2 (9.0 to 9.5) | 1.55 | 7.27 (7.15 to 7.31) |
| 5200 | 5200 | 11.9 (11.0 to 12.3) | 2.89 | 84.17 | 79.67 | 4.49 | 11.1 (10.1 to 11.8) | 1.96 | 6.7 (6.2 to 6.9) |
| 6250 | 6251 | 17.6 (17.5 to 17.7) | 4.19 | 87.19 | 79.90 | 7.29 | 17.0 (16.8 to 17.2) | 3.10 | 6.05 (6.01 to 6.08) |
| 6700 | 6699 | 20.0 (19.3 to 20.5) | 5.03 | 88.57 | 82.86 | 5.71 | 19.3 (18.4 to 20.0) | 3.84 | 5.5 (5.3 to 5.6) |
| 7750 | 7751 | 26.8 (26.7 to 26.9) | 6.84 | 91.98 | 81.11 | 10.87 | 26.1 (26.0 to 26.4) | 5.51 | 5.03 (5.01 to 5.06) |
| 8200 | 8201 | 30.0 (29.4 to 30.6) | 7.81 | 92.79 | 79.31 | 13.49 | 29.2 (28.5 to 30.1) | 6.36 | 4.9 (4.7 to 5.0) |

</details>

### Loudness against thrust and power

**The A-weighted level against thrust.** Each settled point's A-weighted level, from its WAV files through the board's A-weighting, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its thrust from the zero line, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against thrust](charts/2026-12-26_1106_scimitar_3fins_100mm_123_level_against_thrust.svg)

**The A-weighted level against electrical power.** Each settled point's A-weighted level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its electrical power, the mean of V × I at the ESC, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against electrical power](charts/2026-12-26_1106_scimitar_3fins_100mm_124_level_against_power.svg)

**Thrust per watt against thrust.** Each settled point's thrust per watt, the zero line's thrust over its electrical power less the ESC's idle draw, against its thrust, the fair way to read it, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![Thrust per watt against thrust](charts/2026-12-26_1106_scimitar_3fins_100mm_125_grams_per_watt_against_thrust.svg)

**The level above 18 kHz against speed.** Each settled point's level above 18 kHz, above most adults' hearing: unweighted, from 18 kHz to the file's Nyquist frequency, 24 kHz at 48,000 a second, from its Welch power, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response. Nothing above the Nyquist frequency is recorded. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers.

![The level above 18 kHz against speed](charts/2026-12-26_1106_scimitar_3fins_100mm_126_above_18khz_against_speed.svg)

**The blade-passing tone against speed.** Each settled point's blade-passing tone, 3 × its dwells' measured speed ÷ 60, its level the greatest band within 2 % of it, and at least a band either side, per band of 2.93 Hz, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers, its tone at the same order of its own speed.

![The blade-passing tone against speed](charts/2026-12-26_1106_scimitar_3fins_100mm_127_bpf_against_speed.svg)

### Sound per frequency

Each settled point's one-third-octave bands (IEC 61260-1, base ten), A-weighted, the mean in dB of its dwells: each band's power its bins' density × the bin width, from the same Welch power as the spectra, a bin straddling a band's edge shared in proportion, each bin weighted by the A-weighting its window's dB(A) comes from, so that each window's bands add up, by energy, to its A-weighted level. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The levels are in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. A band with no power is drawn at the scale's floor, one without a value left blank. The unweighted bands are in point_bands.csv.

**The A-weighted one-third-octave bands.** 9 settled points, in speed order; a colour every 5 dB from -10 to 90 dB(A).

![The A-weighted one-third-octave bands](charts/2026-12-26_1106_scimitar_3fins_100mm_128_third_octave_map.svg)

**Each band against the base at equal speed.** Each band's delta, its A-weighted level less the base's, `2026-12-22_2038_base080`'s, at the point's speed, interpolated between the base's two settled points nearest in speed: red where this experiment is louder, blue where it is quieter, on a scale symmetric about 0 in steps of 5 dB, each centred on a multiple of it, to ±37.5 dB, which 90 % of the deltas lie within; a delta beyond it takes the end's colour; a cell with no base value, outside its range, hatched. An A-weighted delta equals the unweighted one only where the sound sits at the same frequencies on both sides: where a tone moves within its band, as tones do at equal thrust, the weighting's slope across the band moves the delta too, by up to the 3 to 6 dB it climbs across a band below 100 Hz. comparisons.csv holds both.

![Each band against the base at equal speed](charts/2026-12-26_1106_scimitar_3fins_100mm_129_band_deltas_at_equal_speed.svg)

### Spectra per point

Each settled point's spectra, a chart each in speed order: above, each microphone's spectrum, the mean in dB of its dwells', each 1/24-octave band the loudest of its 2.93 Hz bands (Welch's method, Hann windows of 16,384 samples at 48 kHz overlapping by half), as the noise across the run is, from 20 Hz to the Nyquist frequency, 24 kHz at 48,000 a second, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the region above 18 kHz, above most adults' hearing, shaded: the microphones are specified to 15 kHz, so a level there reads low, by an amount the part does not specify. The tones at the point's mean speed as dashed rules. Below, its one-third-octave bands, A-weighted, as steps, each microphone's dB(A), its dwells' mean, in the legend. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. Dotted, in each microphone's colour, the base's, `2026-12-22_2038_base080`'s, settled point nearest in speed within 5 %: a measured spectrum, not a blend of two, as the tones move with the speed.

<details>
<summary>Spectra per point: 9 charts</summary>

**The point of 2200 RPM.** 2,200 RPM measured, 1 dwell; dotted, the base's point of 2200 RPM, 2,200 RPM measured, +0.0 %.

![The point of 2200 RPM](charts/2026-12-26_1106_scimitar_3fins_100mm_130_point_spectrum.svg)

**The point of 3250 RPM.** 3,250 RPM measured, 1 dwell; the base has no settled point within 5 % of its speed, so it is not drawn.

![The point of 3250 RPM](charts/2026-12-26_1106_scimitar_3fins_100mm_131_point_spectrum.svg)

**The point of 3700 RPM.** 3,700 RPM measured, 1 dwell; dotted, the base's point of 3700 RPM, 3,699 RPM measured, -0.0 %.

![The point of 3700 RPM](charts/2026-12-26_1106_scimitar_3fins_100mm_132_point_spectrum.svg)

**The point of 4750 RPM.** 4,750 RPM measured, 1 dwell; the base has no settled point within 5 % of its speed, so it is not drawn.

![The point of 4750 RPM](charts/2026-12-26_1106_scimitar_3fins_100mm_133_point_spectrum.svg)

**The point of 5200 RPM.** 5,200 RPM measured, 1 dwell; dotted, the base's point of 5200 RPM, 5,199 RPM measured, -0.0 %.

![The point of 5200 RPM](charts/2026-12-26_1106_scimitar_3fins_100mm_134_point_spectrum.svg)

**The point of 6250 RPM.** 6,251 RPM measured, 1 dwell; the base has no settled point within 5 % of its speed, so it is not drawn.

![The point of 6250 RPM](charts/2026-12-26_1106_scimitar_3fins_100mm_135_point_spectrum.svg)

**The point of 6700 RPM.** 6,699 RPM measured, 1 dwell; dotted, the base's point of 6700 RPM, 6,700 RPM measured, +0.0 %.

![The point of 6700 RPM](charts/2026-12-26_1106_scimitar_3fins_100mm_136_point_spectrum.svg)

**The point of 7750 RPM.** 7,751 RPM measured, 1 dwell; the base has no settled point within 5 % of its speed, so it is not drawn.

![The point of 7750 RPM](charts/2026-12-26_1106_scimitar_3fins_100mm_137_point_spectrum.svg)

**The point of 8200 RPM.** 8,201 RPM measured, 1 dwell; dotted, the base's point of 8200 RPM, 8,199 RPM measured, -0.0 %.

![The point of 8200 RPM](charts/2026-12-26_1106_scimitar_3fins_100mm_138_point_spectrum.svg)

</details>

### The loudest point

The settled dwell with the greatest A-weighted level at any microphone, each level as the charts take it: its loads, its levels, its spectra and its tones, set against the base at equal speed.

- **Dwell:** `sweep 1, attempt 2, up leg, point 5 (8200 RPM)`, 8,201 RPM measured
- **Loads:** thrust 30.0 (29.4 to 30.6) g by the zeros either side; electrical power 7.8 W; 7.4 W less the ESC's idle draw; 4.04 (3.96 to 4.13) g/W less idle
- **Levels:** top 84.4 dB(A), 94.5 dB unweighted; plane 87.8 dB(A), 98.9 dB unweighted; bottom 96.8 dB(A), 110.5 dB unweighted; the loudest at the bottom microphone
- **Louder, not settled:** `sweep 1, attempt 2, up leg, point 7 (10000 RPM)`, 9,241 RPM measured, `unsettled, throttle_limited`: bottom 99.4 dB(A), 2.6 dB above the loudest point's; it did not settle, so it is no point of the comparisons
- **Base:** `2026-12-22_2038_base080`'s `sweep 1, up leg, point 5 (8200 RPM)`, 8,199 RPM measured, -0.0 %

**The loudest point's spectrum.** Welch's method over the whole recording, Hann windows of 16,384 samples at 48 kHz, as long at another rate, overlapping by half: the level in each band of 2.93 Hz, a tone at its own level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The base, `2026-12-22_2038_base080`, at its `sweep 1, up leg, point 5 (8200 RPM)`, as thinner grey lines beneath, each microphone's. The tones from the measured speed, 8,201 RPM, as dashed rules.

![The loudest point's spectrum](charts/2026-12-26_1106_scimitar_3fins_100mm_139_loudest_spectrum.svg)

Each tone's level, the greatest band within 2 % of its frequency, and at least a band either side, at each microphone: the base's at the same order of its own measured speed, and the difference, the experiment less the base.

| Tone | Frequency (Hz) | Base frequency (Hz) | top (dB) | top, base (dB) | top, Δ (dB) | plane (dB) | plane, base (dB) | plane, Δ (dB) | bottom (dB) | bottom, base (dB) | bottom, Δ (dB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| shaft | 136.7 | 136.6 | 62.5 | 38.1 | 24.4 | 70.3 | 45.4 | 24.9 | 89.6 | 53.7 | 36.0 |
| BPF | 410.1 | 409.9 | 63.6 | 31.4 | 32.2 | 80.1 | 34.7 | 45.4 | 78.8 | 39.2 | 39.6 |
| 2×BPF | 820.1 | 819.9 | 62.0 | 33.0 | 29.0 | 59.1 | 32.9 | 26.2 | 72.6 | 32.4 | 40.2 |
| 3×BPF | 1230.2 | 1229.8 | 53.4 | 26.2 | 27.2 | 55.5 | 30.4 | 25.0 | 67.0 | 37.9 | 29.1 |
| 4×BPF | 1640.2 | 1639.7 | 53.5 | 49.0 | 4.5 | 62.1 | 52.3 | 9.8 | 71.8 | 60.4 | 11.4 |
| 5×BPF | 2050.3 | 2049.6 | 50.8 | 27.3 | 23.4 | 47.7 | 26.4 | 21.2 | 58.5 | 33.7 | 24.8 |
| electrical | 820.1 | 819.9 | 62.0 | 33.0 | 29.0 | 59.1 | 32.9 | 26.2 | 72.6 | 32.4 | 40.2 |

The strongest other peaks of the bottom microphone's spectrum, loudest first: each a band standing 6 dB or more above the floor around it, the median of the bands within a sixth of an octave either side, none within a listed tone's reach, and none within a louder peak's, as a tone spread by a wandering speed is one peak.

| Frequency (Hz) | Level (dB) | Against the shaft |
|---:|---:|---:|
| 7350.6 | 61.9 | 53.78 × shaft |
| 8153.3 | 56.0 | 59.65 × shaft |
| 4892.6 | 53.6 | 35.79 × shaft |
| 5601.6 | 51.5 | 40.98 × shaft |

### The noise across the run

Every recorded window in the order measured, 14 in all, one column each: the silence, each dwell, an unsettled or aborted one too, marked ×, and the silence after; a zero records nothing. The colour of each 1/24-octave band is the greatest of the bands of the window's spectrum that fall in it, from the same Hann windows as at the loudest point, 2.93 Hz each, so that the colours read on its spectrum's scale and a tone keeps its level at every frequency; broadband noise reads a dB or two above its level per band. One scale serves all the run's microphones, a colour every 5 dB from 5 dB, at or below its quietest band, to 105 dB, above its loudest, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); a band of zeros is drawn at the floor. Rules part the sweeps and, finer, the legs. On each dwell's column, short white marks at its shaft, BPF and 2×BPF from its measured speed, from the bottom up; the shaft's alone without blades.

**The top microphone's noise across the run.** 14 windows.

![The top microphone's noise across the run](charts/2026-12-26_1106_scimitar_3fins_100mm_140_noise_map_top.svg)

**The plane microphone's noise across the run.** 14 windows.

![The plane microphone's noise across the run](charts/2026-12-26_1106_scimitar_3fins_100mm_141_noise_map_plane.svg)

**The bottom microphone's noise across the run.** 14 windows.

![The bottom microphone's noise across the run](charts/2026-12-26_1106_scimitar_3fins_100mm_142_noise_map_bottom.svg)

### The wake's loading

The wake is the SDP810's mean at the mouth -- the P+ barb's open end, facing up into the wake -- less its zero line, straight between the zeros either side of each dwell, × 966 ÷ p for the window's pressure p in hPa: Sensirion calibrates the part at 966 hPa, so in a room at p hPa it reads p ÷ 966 of the true pressure (protocol.md, "Analysis"), here × 0.9408 to 0.9409.

By momentum theory the total-pressure rise at the mouth is the **local loading** of the ring of the disc its air came through.

The mouth, 15 mm from the motor's axis and 102 mm above the base (config.json's `stand.wake_radius_mm` and `stand.wake_height_mm`), lies 48 mm below the propeller's plane, 0.96 R for the 100 mm of config.json's `propeller.diameter_mm`; there the slipstream has narrowed to 0.769 of its radius at the disc (actuator-disc theory, tools/stand.py's contraction), so the air at the mouth came through the disc at r = 19.5 mm, **r/R = 0.39**.

The **average loading** is the thrust from the zero line over the disc's area, T ÷ (π D² ÷ 4); the **ratio**, the wake over it, is that ring's share of the load: above 1 the ring carries more than the average, below 1 less. Both rest on config.json's diameter, 100 mm: the average loading goes as 1 ÷ D², so a diameter 1 % off moves every ratio 2 %, and r/R about 1 %; the print's own diameter is worth measuring. A dwell is given a ratio only where its average loading is at least 4 times each zero's uncertainty under it, so that neither zero alone moves the ratio by more than a quarter: the wake's, ±0.5 Pa, so 2 Pa at least; and the cell's, the largest step from one zero to the next in the dwell's sweep, which the zero line, straight between them, may have put anywhere: sweep 1, attempt 2's 1.250 g, its zero after flagged `zero_drift`, 1.56 Pa at this diameter, so 6.24 Pa (*The zeros*). 2 dwell(s) lie under it and have no ratio. Across the settled points the ratio runs 1.27 to 1.45; the run's, the wakes summed over the average loadings summed, so that each point counts by its load, is **1.382**; one sweep, so no spread to check: bring-up expects the sweeps to agree within a few percent.

**The wake against speed.** Each dwell's wake, its legs and sweeps as the speed charts draw them, an unsettled dwell too. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers, its wake the motor's own. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against speed](charts/2026-12-26_1106_scimitar_3fins_100mm_143_wake_against_speed.svg)

**The wake against thrust.** Each dwell's wake against its thrust from the zero line. The base, a baseline, makes no thrust, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against thrust](charts/2026-12-26_1106_scimitar_3fins_100mm_144_wake_against_thrust.svg)

**The local loading against thrust.** Each dwell's ratio, its wake over its average loading, T ÷ (π D² ÷ 4), against its thrust; the dotted line is the average, 1. The base, a baseline, makes no thrust and has no ratio, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The local loading against thrust](charts/2026-12-26_1106_scimitar_3fins_100mm_145_local_loading_against_thrust.svg)

**Each settled point**, the mean of its settled dwells over its legs and sweeps: the wake less its zero line, the correction at the point's pressure, the wake corrected, and the standard deviation of telemetry's 50 ms lines in each dwell, as read -- the wake's unsteadiness slower than about 10 Hz, the blades' passing averaged out by the lines; the room's pressure and the air's density. Then the average loading and the ratio, the point's wakes summed over its average loadings summed.

| Target (RPM) | Speed (RPM) | Thrust (g) | Less zero (Pa) | × 966 ÷ p | Wake (Pa) | Deviation as read (Pa) | Pressure (hPa) | Density (kg/m³) | Average loading (Pa) | Ratio |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | 1.31 | 3.283 | 0.9409 | 3.089 | 0.295 | 1026.72 | 1.2016 | 1.639 | – |
| 3250 | 3250 | 4.18 | 7.173 | 0.9408 | 6.749 | 0.570 | 1026.79 | 1.2111 | 5.213 | – |
| 3700 | 3700 | 5.62 | 10.746 | 0.9409 | 10.110 | 0.775 | 1026.73 | 1.2020 | 7.014 | 1.441 |
| 4750 | 4750 | 9.90 | 16.732 | 0.9408 | 15.741 | 1.393 | 1026.80 | 1.2108 | 12.358 | 1.274 |
| 5200 | 5200 | 11.90 | 22.842 | 0.9409 | 21.491 | 1.816 | 1026.72 | 1.2028 | 14.863 | 1.446 |
| 6250 | 6251 | 17.61 | 30.368 | 0.9408 | 28.570 | 2.253 | 1026.80 | 1.2105 | 21.985 | 1.300 |
| 6700 | 6699 | 20.04 | 36.062 | 0.9408 | 33.929 | 2.901 | 1026.73 | 1.2039 | 25.018 | 1.356 |
| 7750 | 7751 | 26.77 | 50.497 | 0.9408 | 47.508 | 2.868 | 1026.78 | 1.2102 | 33.421 | 1.421 |
| 8200 | 8201 | 30.01 | 56.195 | 0.9408 | 52.870 | 2.790 | 1026.74 | 1.2052 | 37.468 | 1.411 |

**Against the base at equal speed.** `2026-12-22_2038_base080`'s wake at each settled point's measured speed, interpolated; "no base" outside its range. A baseline is set against the speed alone: it makes no thrust, and its wake, the motor's own, is the background the propeller's stands on.

<details>
<summary>The wake against the base: 9 rows</summary>

| Target (RPM) | Speed (RPM) | Wake (Pa) | Base (Pa) | Δ wake (Pa) |
|---:|---:|---:|---:|---:|
| 2200 | 2200 | 3.09 | 0.00 | 3.09 |
| 3250 | 3250 | 6.75 | 0.00 | 6.75 |
| 3700 | 3700 | 10.11 | 0.00 | 10.11 |
| 4750 | 4750 | 15.74 | 0.00 | 15.74 |
| 5200 | 5200 | 21.49 | 0.00 | 21.49 |
| 6250 | 6251 | 28.57 | 0.02 | 28.55 |
| 6700 | 6699 | 33.93 | 0.02 | 33.91 |
| 7750 | 7751 | 47.51 | 0.03 | 47.48 |
| 8200 | 8201 | 52.87 | 0.03 | 52.84 |

</details>

**What the wake cannot tell:** as under [`2026-12-21_1901_std3f100`](#2026-12-21_1901_std3f100)'s wake.

### Vibration

Each dwell's vibration, each axis's RMS less its mean in mg, in the stand's axes as the board wrote them: points.csv's, the analyzer's own from the dwell's file under vibration/ where it read one. It is the stand's safety view: a print that cracks or a seat that loosens shakes here first. A dwell some of whose samples sit at the sensor's rail, ±16 g, its full scale, was clipped there, so its RMS reads low: a lower bound, marked with an open triangle in the charts and ≥ in the table, with the share of its samples at the rail, counted on each axis in its file; where the analyzer read no file for it, the board's `vibration_full_scale` warning inside its window marks all three of its axes so, as the warning names no axis and counts no sample, its share then "warned". The largest: y 8,467 mg at 9,265 RPM, `sweep 1, attempt 2, up leg, point 6 (9700 RPM)`; the base's largest at that speed 530 mg. No dwell reached the rail.

The run's watch and ceiling: the watch stops a dwell when an axis's 50 ms level runs over 100 % above its median, and at least 1 g above it, for 0.5 s; the ceiling stops the motor wherever it turns at 16 g RMS over 0.5 s on any axis (the experiment's own, config.json's `vibration`). The ceiling acts on 0.5 s and a dwell's level is its whole window's, so a dwell under the ceiling may have held 0.5 s above it, which would have stopped it: the table gives each dwell's highest axis as a whole % of the ceiling, marked near at 90 % or more. The watch's column is its largest excursion in the dwell as a share of its band, points.csv's, 1 at the band's edge, where the rule fires once held.

**The vibration against speed.** Each axis's RMS in mg against the speed, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line, over the run's speeds alone.

![The vibration against speed](charts/2026-12-26_1106_scimitar_3fins_100mm_146_vibration_against_speed.svg)

**The vibration against thrust.** Each axis's RMS in mg against the thrust from the zero line, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound.

![The vibration against thrust](charts/2026-12-26_1106_scimitar_3fins_100mm_147_vibration_against_thrust.svg)

Each dwell's vibration, the ones that did not settle too: each axis's RMS in mg, ≥ where it is a lower bound, and each such axis's share of its samples at the rail, in %; the highest axis against the ceiling, and the watch's largest excursion as a share of its band.

<details>
<summary>The vibration of each dwell: 12 rows</summary>

| Point | Speed (RPM) | Thrust (g) | x (mg) | y (mg) | z (mg) | At the rail (%) | Highest, % of the ceiling | Watch (share) | Flags |
|---|---:|---:|---:|---:|---:|---|---|---:|---|
| `sweep 1, attempt 2, up leg, point 1 (2200 RPM)` | 2200 | 1.3 (0.2 to 1.4) | 67 | 216 | 95 | – | 1 % (y) | 0.074 |  |
| `sweep 1, attempt 2, up leg, point 2 (3700 RPM)` | 3700 | 5.6 (4.6 to 5.9) | 89 | 860 | 275 | – | 5 % (y) | 0.107 |  |
| `sweep 1, attempt 2, up leg, point 3 (5200 RPM)` | 5200 | 11.9 (11.0 to 12.3) | 307 | 1,179 | 1,030 | – | 7 % (y) | 0.187 |  |
| `sweep 1, attempt 2, up leg, point 4 (6700 RPM)` | 6699 | 20.0 (19.3 to 20.5) | 274 | 1,859 | 1,271 | – | 12 % (y) | 0.086 |  |
| `sweep 1, attempt 2, up leg, point 5 (8200 RPM)` | 8201 | 30.0 (29.4 to 30.6) | 868 | 4,760 | 1,989 | – | 30 % (y) | 0.162 |  |
| `sweep 1, attempt 2, up leg, point 6 (9700 RPM)` | 9265 | 37.8 (37.4 to 38.6) | 2,617 | 8,467 | 3,035 | – | 53 % (y) | 0.054 | `unsettled, throttle_limited` |
| `sweep 1, attempt 2, up leg, point 7 (10000 RPM)` | 9241 | 37.5 (37.3 to 38.6) | 2,479 | 8,385 | 2,976 | – | 52 % (y) | 0.057 | `unsettled, throttle_limited` |
| `sweep 1, attempt 2, down leg, point 1 (9250 RPM)` | 9192 | 36.9 (36.9 to 37.1) | 2,340 | 8,263 | 2,933 | – | 52 % (y) | 0.063 | `unsettled, throttle_limited` |
| `sweep 1, attempt 2, down leg, point 2 (7750 RPM)` | 7751 | 26.8 (26.7 to 26.9) | 695 | 3,774 | 1,499 | – | 24 % (y) | 0.113 |  |
| `sweep 1, attempt 2, down leg, point 3 (6250 RPM)` | 6251 | 17.6 (17.5 to 17.7) | 210 | 1,559 | 1,193 | – | 10 % (y) | 0.042 |  |
| `sweep 1, attempt 2, down leg, point 4 (4750 RPM)` | 4750 | 9.9 (9.7 to 10.0) | 142 | 1,112 | 1,215 | – | 8 % (z) | 0.039 |  |
| `sweep 1, attempt 2, down leg, point 5 (3250 RPM)` | 3250 | 4.2 (4.0 to 4.2) | 65 | 550 | 141 | – | 3 % (y) | 0.075 |  |

</details>

### The dwells and the silences

The analyzer's values, from telemetry.csv and the WAV files; a dry run's speed is points.csv's, simulated. Thrust and the power less the ESC's idle draw from the zero line, and g/W the one over the other, where that power is above zero; the wake from the zero line × 966 ÷ p, a dwell's alone. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

| Point | Speed (RPM) | Thrust (g) | Power (W) | Less idle (W) | Current (A) | Supply (V) | g/W less idle | top dB(A) | plane dB(A) | bottom dB(A) | Wake (Pa) | ESC (°C) | Flags | Check |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `the silence` | – | – | 0.369 | – | 0.0248 | 14.8824 | – | 57.32 | 55.66 | 59.89 | – | – |  | ✓ |
| `sweep 1, attempt 2, up leg, point 1 (2200 RPM)` | 2199.6 | 1.3 (0.2 to 1.4) | 0.896 | 0.520 | 0.0602 | 14.8755 | 3 (0 to 3) | 63.62 | 71.31 | 67.60 | 3.089 | 38.4 |  | ✓ |
| `sweep 1, attempt 2, up leg, point 2 (3700 RPM)` | 3699.5 | 5.6 (4.6 to 5.9) | 1.601 | 1.222 | 0.1077 | 14.8676 | 4.6 (3.8 to 4.8) | 71.80 | 76.63 | 78.11 | 10.110 | 38.5 |  | ✓ |
| `sweep 1, attempt 2, up leg, point 3 (5200 RPM)` | 5200.5 | 11.9 (11.0 to 12.3) | 2.893 | 2.510 | 0.1948 | 14.8515 | 4.7 (4.4 to 4.9) | 78.63 | 83.92 | 86.66 | 21.491 | 39.8 |  | ✗ `vibration_lost` |
| `sweep 1, attempt 2, up leg, point 4 (6700 RPM)` | 6699.3 | 20.0 (19.3 to 20.5) | 5.033 | 4.647 | 0.3395 | 14.8274 | 4.3 (4.1 to 4.4) | 81.28 | 85.77 | 92.17 | 33.929 | 40.9 |  | ✓ |
| `sweep 1, attempt 2, up leg, point 5 (8200 RPM)` | 8201.0 | 30.0 (29.4 to 30.6) | 7.812 | 7.423 | 0.5281 | 14.7938 | 4.04 (3.96 to 4.13) | 84.43 | 87.82 | 96.83 | 52.870 | 40.4 |  | ✓ |
| `sweep 1, attempt 2, up leg, point 6 (9700 RPM)` | 9265.4 | 37.8 (37.4 to 38.6) | 10.661 | 10.266 | 0.7224 | 14.7590 | 3.68 (3.64 to 3.76) | 86.20 | 87.50 | 99.07 | 66.322 | 38.6 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, attempt 2, up leg, point 7 (10000 RPM)` | 9241.1 | 37.5 (37.3 to 38.6) | 10.683 | 10.280 | 0.7237 | 14.7607 | 3.65 (3.63 to 3.75) | 86.12 | 87.84 | 99.45 | 65.455 | 40.0 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, attempt 2, down leg, point 1 (9250 RPM)` | 9192.3 | 36.9 (36.9 to 37.1) | 10.502 | 10.100 | 0.7114 | 14.7615 | 3.66 (3.65 to 3.67) | 86.04 | 88.08 | 99.03 | 64.954 | 39.0 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, attempt 2, down leg, point 2 (7750 RPM)` | 7750.5 | 26.8 (26.7 to 26.9) | 6.841 | 6.442 | 0.4621 | 14.8052 | 4.16 (4.14 to 4.18) | 84.81 | 88.02 | 95.79 | 47.508 | 39.2 |  | ✓ |
| `sweep 1, attempt 2, down leg, point 3 (6250 RPM)` | 6251.0 | 17.6 (17.5 to 17.7) | 4.190 | 3.793 | 0.2824 | 14.8371 | 4.64 (4.61 to 4.67) | 81.02 | 85.54 | 90.36 | 28.570 | 37.3 |  | ✓ |
| `sweep 1, attempt 2, down leg, point 4 (4750 RPM)` | 4749.5 | 9.9 (9.7 to 10.0) | 2.394 | 1.999 | 0.1611 | 14.8594 | 4.95 (4.87 to 4.98) | 76.99 | 81.85 | 84.78 | 15.741 | 37.5 |  | ✓ |
| `sweep 1, attempt 2, down leg, point 5 (3250 RPM)` | 3249.7 | 4.2 (4.0 to 4.2) | 1.367 | 0.975 | 0.0919 | 14.8704 | 4.3 (4.1 to 4.3) | 70.96 | 76.09 | 74.35 | 6.749 | 35.8 |  | ✗ `vibration_lost` |
| `the silence after` | – | -0.041 | 0.375 | – | 0.0252 | 14.8827 | – | 57.70 | 57.46 | 61.94 | – | – |  | ✓ |

### The room

Each microphone's A-weighted level in the silence before the sweeps and in the silence after them, from the WAV files, less the position's offset; the floor is their energy mean, or one silence's level alone, and more than 3 dB between them is a change.

| Microphone | The silence dB(A) | The silence after dB(A) | Change (dB) | Floor dB(A) | Changed |
|---|---:|---:|---:|---:|---|
| top | 57.32 | 57.70 | +0.38 | 57.51 | no |
| plane | 55.66 | 57.46 | +1.80 | 56.65 | no |
| bottom | 59.89 | 61.94 | +2.05 | 61.03 | no |

### The room's air

Each room sensor's reading made the room's by the board over the run, beside the room's, which the experiments take: its own plus the offset config.json says it used -- `calibration.room_temperature_offset_c` the SHT45's, `calibration.bmp280_temperature_offset_c` the BMP280's, `calibration.aht20_temperature_offset_c` the AHT20's -- each the mean, and the range, of its windows' means in points.csv, as the board wrote them: nothing is added here. Above the room's, the part's made the room's less the room's, the mean over the windows that have both and whose room's temperature another part gave, the BMP280 never set against itself: near 0 where its offset agrees with the room's part's, the SHT45's while it answers, and the part's own warmth where its offset is still 0. Of its 17 windows, the room's temperature was the SHT45's in 17.

| Sensor | Its own (°C) | Its offset (°C) | Made the room's (°C) | Its range (°C) | Above the room's (°C) | Humidity made the room's (%) | Above the room's (%) | Windows |
|---|---:|---|---:|---|---:|---:|---:|---:|
| Room, as the experiments take it | – | – | 21.63 | 20.67 to 22.91 | – | 59.85 | – | 17 |
| SHT45 | 24.63 | -3 | 21.63 | 20.67 to 22.91 | 0.00 | 59.85 | 0.00 | 17 |
| BMP280 | 23.43 | -3 | 20.43 | 19.62 to 21.77 | -1.20 | – | – | 17 |
| AHT20 | 23.24 | 0 | 23.24 | 22.44 to 24.60 | 1.61 | 59.96 | 0.11 | 17 |

Each reads the air where it stands: the BMP280 and the AHT20 share one module under the display's stand, the SHT45 stands in its slot beside the perfboard, and the electronics warm each differently, so the three differ and none is the room's. Each part's own accuracy adds a little, typically ±0.1 °C and ±1 % for the SHT45, ±0.3 °C and ±2 % for the AHT20, and ±0.5 °C at 25 °C for the BMP280, whose temperature is its die's, kept to compensate its pressure (their datasheets). A relative humidity belongs to its own part's temperature: the board moves each part's to its own temperature made the room's, so the AHT20's agrees with the room's, the SHT45's, only where its offset brings its temperature to the room's. A reference thermometer in the room set against each part's own gives each offset again, three subtractions from one reading (bring-up, "The room's air").

Each window's air, the means of the BMP280's reads and of the room's temperature and humidity, the SHT45's plus -3 °C, inside it, the pressure with the BMP280's offset from a weather station (`calibration.room_pressure_offset_pa`), and the air's density from them by CIPM-2007 (Picard and others); an input that is missing is replaced alone, standard pressure for the BMP280's, config.json's temperature for the SHT45's and the BMP280's, and 50 % humidity, as the last column says.

| Window | Pressure (hPa) | Temperature (°C) | Humidity (%) | Density (kg/m³) | From |
|---|---:|---:|---:|---:|---|
| `the silence` | 1026.76 | 22.83 | 58.25 | 1.2017 | measured |
| `sweep 1, attempt 2, the zero before` | 1026.74 | 22.91 | 57.41 | 1.2014 | measured |
| `sweep 1, attempt 2, up leg, point 1 (2200 RPM)` | 1026.72 | 22.89 | 57.03 | 1.2016 | measured |
| `sweep 1, attempt 2, up leg, point 2 (3700 RPM)` | 1026.73 | 22.80 | 56.89 | 1.2020 | measured |
| `sweep 1, attempt 2, up leg, point 3 (5200 RPM)` | 1026.72 | 22.61 | 57.15 | 1.2028 | measured |
| `sweep 1, attempt 2, up leg, point 4 (6700 RPM)` | 1026.73 | 22.35 | 57.67 | 1.2039 | measured |
| `sweep 1, attempt 2, up leg, point 5 (8200 RPM)` | 1026.74 | 22.06 | 58.30 | 1.2052 | measured |
| `sweep 1, attempt 2, up leg, point 6 (9700 RPM)` | 1026.82 | 21.54 | 59.72 | 1.2074 | measured |
| `sweep 1, attempt 2, up leg, point 7 (10000 RPM)` | 1026.83 | 21.19 | 60.64 | 1.2089 | measured |
| `sweep 1, attempt 2, the zero at the turn` | 1026.83 | 21.05 | 61.06 | 1.2095 | measured |
| `sweep 1, attempt 2, down leg, point 1 (9250 RPM)` | 1026.78 | 20.97 | 61.30 | 1.2098 | measured |
| `sweep 1, attempt 2, down leg, point 2 (7750 RPM)` | 1026.78 | 20.88 | 61.57 | 1.2102 | measured |
| `sweep 1, attempt 2, down leg, point 3 (6250 RPM)` | 1026.80 | 20.80 | 61.89 | 1.2105 | measured |
| `sweep 1, attempt 2, down leg, point 4 (4750 RPM)` | 1026.80 | 20.73 | 62.11 | 1.2108 | measured |
| `sweep 1, attempt 2, down leg, point 5 (3250 RPM)` | 1026.79 | 20.67 | 62.19 | 1.2111 | measured |
| `sweep 1, attempt 2, the zero after` | 1026.79 | 20.68 | 62.22 | 1.2110 | measured |
| `the silence after` | 1026.80 | 20.72 | 62.11 | 1.2109 | measured |

### The zeros

Each zero's cell mean, its drift since the zero before, the armed ESC's idle current and the wake's pressure at rest.

| Zero | Cell mean (counts) | Drift (g) | Idle current (A) | Wake (Pa) | Flags | Check |
|---|---:|---:|---:|---:|---|---|
| `sweep 1, attempt 2, the zero before` | -186860.6 | – | 0.0250 | -0.045 |  | ✓ |
| `sweep 1, attempt 2, the zero at the turn` | -163348.4 | 1.2495 | 0.0276 | -0.035 |  | ✓ |
| `sweep 1, attempt 2, the zero after` | -167573.3 | -0.2245 | 0.0261 | -0.039 | `zero_drift` | ✓ |

### Events

| Time | Kind | Client | Text |
|---|---|---|---|
| 11:06:45 | `reply` | `browser1` | `check level=warning code=base_supply text=the supply is at 14876 mV today and was 8964 mV at the base, over 10 % apart` |
| 11:06:45 | `reply` | `browser1` | `check level=warning code=weighed_mass text=the weighed mass, -9.92 g, is under -0.5 g: a lead caught, or a stale calibration` |
| 11:06:45 | `event` |  | `event time_us=1137508122 kind=start text=propeller scimitar_3fins_100mm: 1 sweep of 7 points up and 5 down, dwell 10 s` |
| 11:06:45 | `event` |  | `event time_us=1137885217 kind=silence text=the silence, 10 s` |
| 11:06:56 | `event` |  | `event time_us=1148250203 kind=sweep text=sweep 1 of 1` |
| 11:06:56 | `event` |  | `event time_us=1148272280 kind=stopped text=The ESC did not arm: the propeller's inspection was not confirmed, sweep 1. Unplug the charger to inspect the propeller.` |
| 11:07:09 | `event` |  | `event time_us=1161867408 kind=inspected text=the propeller was inspected` |
| 11:07:09 | `event` |  | `event time_us=1161867408 kind=retry text=sweep 1 of 1, attempt 2` |
| 11:08:31 | `warning` |  | `warning time_us=1243802523 code=card_slow text=experiments/2026-12-26_1106_scimitar_3fins_100mm/audio/sweep1_retry1_up_05_plane.wav took 543 ms to write` |
| 11:08:32 | `warning` |  | `warning time_us=1244457477 code=card_slow text=experiments/2026-12-26_1106_scimitar_3fins_100mm/audio/sweep1_retry1_up_05_top.wav took 647 ms to write` |
| 11:08:33 | `warning` |  | `warning time_us=1245053404 code=card_slow text=experiments/2026-12-26_1106_scimitar_3fins_100mm/audio/sweep1_retry1_up_05_bottom.wav took 592 ms to write` |
| 11:08:58 | `warning` |  | `warning time_us=1270277609 code=card_slow text=experiments/2026-12-26_1106_scimitar_3fins_100mm/audio/sweep1_retry1_up_06_plane.wav took 546 ms to write` |
| 11:09:00 | `warning` |  | `warning time_us=1271970450 code=bad_replies text=107 of 1000 replies failed in the last second` |
| 11:09:23 | `event` |  | `event time_us=1295360242 kind=turn text=sweep 1 of 1, attempt 2: the up leg ends at 10000 RPM` |
| 11:11:10 | `warning` |  | `warning time_us=1402631434 code=card_slow text=experiments/2026-12-26_1106_scimitar_3fins_100mm/audio/sweep1_retry1_down_05_bottom.wav took 670 ms to write` |
| 11:11:18 | `event` |  | `event time_us=1410618240 kind=zero_drift text=sweep 1 of 1, attempt 2: the zeros are more than 0.1 g apart` |
| 11:11:21 | `event` |  | `event time_us=1413877073 kind=silence text=the silence after the sweeps, 10 s` |
| 11:11:32 | `event` |  | `event time_us=1424320122 kind=done text=done: 1 sweep; the room's floor, the energy mean of the two silences: top 63.5, plane 62.7, bottom 67.1 dB(A), the two within 3 dB of each other` |
| 11:11:33 | `warning` |  | `warning time_us=1425079293 code=card_slow text=experiments/2026-12-26_1106_scimitar_3fins_100mm/audio/silence_after_plane.wav took 636 ms to write` |
| 11:11:33 | `warning` |  | `warning time_us=1425661043 code=card_slow text=experiments/2026-12-26_1106_scimitar_3fins_100mm/audio/silence_after_top.wav took 579 ms to write` |
| 11:11:34 | `warning` |  | `warning time_us=1426339269 code=card_slow text=experiments/2026-12-26_1106_scimitar_3fins_100mm/audio/silence_after_bottom.wav took 675 ms to write` |
| 11:11:34 | `event` |  | `event time_us=1426741249 kind=report text=2026-12-26_1106_scimitar_3fins_100mm: results.json written, 12 dwells, in 169 ms; the card's thread kept 8804 bytes of its stack; begun with 153 KB of internal RAM free, 114 KB of it DMA-capable, 62 KB in one piece` |

## `2026-12-26_1127_serrated_3fins_100mm`

**Run:** `serrated, 100 mm, 14.9 V (serrated_3fins_100mm)`, as the legends and tables name it.

- **Kind:** `propeller`
- **Name:** `serrated_3fins_100mm`
- **Propeller:** `serrated`
- **Diameter:** 100 mm (config.json's `propeller.diameter_mm`; the wake's average loading, ratio and r/R rest on it)
- **State:** `done`
- **Firmware:** `0.8.32d6d73`
- **Started:** `2026-12-26T11:27:30-05:00`
- **Sweeps:** `1`
- **Dwell:** `10 s`
- **Zero at the top's turn:** yes: each sweep set to stop for a zero between its legs
- **Description:** `3 bladed propeller with a serrated trailing edge`
- **Where:** `propellers/serrated_3fins_100mm_data`
- **Sensors:** cell: calibrated; wake: `SDP810-500Pa`; vibration: yes; microphones: `top, plane, bottom`
- **Microphones' recordings:** all 42 read one bit late by this firmware and put right here, so that each level is 6.02 dB below points.csv's; lower still in the 8 loud enough to pass half of the microphone's full scale, where such a file turns the sign: 98,663 samples turned back
- **Supply:** 14,883 mV, near the 15 V setting; the charger 3,000 mA; the motor's unloaded top 43,161 RPM (kv × V)
- **Limits at the experiment's voltage:** the throttle ceiling 572 of 1999 (while armed, the board works it out again at each INA226 result from the loaded voltage, so under load it was higher by the supply's sag); the soft limit 33.49 W; the range rule at 101.67 g lifting, -78.33 g pushing; the force stop at 121.67 g lifting, -98.33 g pushing; the cell rated 100 g; the propeller weighed -8.782 g, declared 3.3 g, 12.1 g apart: a lead caught, a stale tare, or a part weighed with it
- **Thrust's floor:** 0.1 g (`watch_thrust_floor_g`): a thrust sample must also be this far from its median
- **Vibration's watch and ceiling:** the watch stops a dwell when an axis's 50 ms level runs over 100 % above its median, and at least 1 g above it, for 0.5 s; the ceiling stops the motor wherever it turns at 16 g RMS over 0.5 s on any axis (the experiment's own, config.json's `vibration`)
- **Room's temperature:** the SHT45's plus -3 °C (`calibration.room_temperature_offset_c` in config.json): points.csv's room temperature and humidity are the room's, as the board corrected them
- **Room's floor:** top 56.3, plane 56.5, bottom 60.3 dB(A), the energy mean of the two silences
- **Air:** ρ 1.2040 to 1.2110 kg/m³ over the run (CIPM-2007), from 1026.50 to 1026.58 hPa, 20.63 to 22.25 °C and 58.6 to 62.5 % over its 17 windows: from the BMP280's pressure as read -- its offset, `calibration.room_pressure_offset_pa`, is 0 Pa, not yet set against a weather station (bring-up, "The room's air") -- and the room's temperature and humidity, the SHT45's plus -3 °C
- **Base:** `2026-12-22_2038_base080` (from `--base`; drawn in grey)

**The run:** 10 of the 12 dwells recorded settled, of 12 planned; 2 did not, aimed at 9,700 and 10,000 RPM and reaching 9,293 and 9,291 RPM; all throttle-limited, the throttle ceiling 572 of 1999 at the run's voltage, the throttle over each 577 on average and 578 at most (a greatest above it where the ceiling rose as the loaded supply sagged), about 4.3 V to the motor on average; the top reached 9,293 RPM, 35.3 g, 10.6 W, a dwell that did not settle; the climb ended: two points in a row unsettled, the last at 10,000 RPM. No speed was measured settled on both legs, so a leg's offset cannot be told from the speed's own effect: each point is one leg's.

### The board's numbers

✗ **1 of 327 numbers disagree** with what the files give:

- `the silence after: vibration_lost: points.csv 246 samples, recomputed 239 samples (7 samples; allowed 0)`

**The zero:** points.csv's thrust, idle draw and wake agree reckoned against the last zero before each window, as the board writes them; against the zero line, 25 of the 47 would disagree.

32 cells are empty in points.csv and in the files alike, a part that was missing: consistent, and not counted as numbers compared. The room's air and the watch's columns are in no other file, so are never checked.

### The board's report

✓ **results.json agrees.** All 229 of its members compared agree with the analyzer's own working of the same points.csv, config.json, events.csv and files: counts, words and copied numbers equal, worked-out numbers within half a unit in the sixth significant digit it printed.

### Files

✓ 64 files; index.csv names every recording present and each one it names is there.

**Notes:**

* `config.json's id is 2026-12-26_1127_serrated_3fins_100mm, its folder serrated_3fins_100mm_data`

telemetry.csv: 5256 lines over 262.7 s, 0 dropped. Microphone offsets: `none in config.json's calibration: 0 dB assumed`.

### Board health

The main board's own state, once a second, from health.csv: 262 rows over 262 s. The CPU's load is the share of each second its busier core spent outside its FreeRTOS idle task, each core's own beside it: core 0 runs the system's work, the Wi-Fi, the card, the web server and the display, and core 1 the measurement's, the DShot line, the sensors and the main loop; the chip's temperature is its own sensor's, the silicon's, above the board's.

✓ Nothing to flag: internal RAM stayed at 48 KB or more, the busier core under 90 % or there for a second at most, the chip at 70 °C or less.

**The board's health over the run.** Each value as read once a second, a long run's lines thinned to each stretch's least and greatest, core 0's load muted under core 1's, the internal RAM's least since boot muted under what was free; the flags' thresholds dotted; the silences and the legs shaded, from points.csv.

![The board's health over the run](charts/2026-12-26_1127_serrated_3fins_100mm_148_board_health.svg)

| Value | Least | Greatest | Mean | Rows |
|---|---:|---:|---:|---:|
| CPU load, the busier core (%) | 41.3 | 61.4 | 52.8 | 262 |
| Core 0 load, the system's (%) | 4.8 | 57.9 | 15.1 | 262 |
| Core 1 load, the measurement's (%) | 41.3 | 61.4 | 52.8 | 262 |
| Internal RAM free (KB) | 137 | 153 | 145.3 | 262 |
| Internal RAM, least since boot (KB) | 120 | 120 | 120.0 | 262 |
| PSRAM free (KB) | 18347 | 18354 | 18353.9 | 262 |
| Chip temperature (°C) | 29.1 | 34.1 | 31.1 | 262 |

The internal RAM's lowest during the run, 137 KB, comes from the once-a-second reads of what was free: the heaps' low-water marks, summed, fell no lower during the run. A mark counts only where it fell during the run: before the boot's first row it may be the boot's own.

### Against speed

**Thrust against speed.** Thrust from the zero line, straight between the zeros either side of each dwell. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Thrust against speed](charts/2026-12-26_1127_serrated_3fins_100mm_149_thrust_against_speed.svg)

**Electrical power against speed.** The mean of V × I at the ESC, from the INA226's results in each window. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Electrical power against speed](charts/2026-12-26_1127_serrated_3fins_100mm_150_power_against_speed.svg)

**The top microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The top microphone's A-weighted level against speed](charts/2026-12-26_1127_serrated_3fins_100mm_151_sound_top_against_speed.svg)

**The plane microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The plane microphone's A-weighted level against speed](charts/2026-12-26_1127_serrated_3fins_100mm_152_sound_plane_against_speed.svg)

**The bottom microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The bottom microphone's A-weighted level against speed](charts/2026-12-26_1127_serrated_3fins_100mm_153_sound_bottom_against_speed.svg)

### Against the base

The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), at each settled point's mean speed, interpolated between its own two nearest settled points, or its end point's own where the point's speed lies within 1 % past it, the same target measured again; "no base" outside its range, as nothing is extrapolated. Each point is the mean of its legs and sweeps, its leg the one its dwells were on, "both" where they were on each; "less idle" is the electrical power less the ESC's idle draw, from the zero line. Against a baseline, the thrust in grams alone: a baseline makes no thrust, and a share of its thrust, the cell's noise, would say nothing. Against the motor alone, Δ power is the power the propeller adds to the unloaded motor's, and it also carries the load's own losses in the motor's windings and the ESC, which grow with the current: so the propeller's own thrust per watt, its thrust over Δ less idle, is the propeller's and the drive's together, not the propeller's at its shaft; the run's own g/W less idle, less the base's, would set its thrust against the cell's noise. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

The base ran at 8.96 V and this run at 14.88 V, more than 10 % apart, past what the board's setup check warns of: the ESC's idle draw was 0.210 W at the base's voltage and 0.390 W at this run's, so the base's power and sound are a drive's at 9.0 V, and each delta sets this run against them: the drive's own losses and noise at 14.9 V were not measured.

| Target (RPM) | Speed (RPM) | Leg | Thrust (g) | Base (g) | Δ thrust (g) | Power (W) | Base (W) | Δ power (W) | Δ power (%) | Δ less idle (W) | Δ less idle (%) | Thrust ÷ Δ less idle (g/W) | Δ top (dB) | Δ plane (dB) | Δ bottom (dB) |
|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | up | 1.4 (0.8 to 1.4) | 0.9 (0.5 to 0.9) | 0.5 (-0.1 to 0.9) | 0.86 | 0.52 | 0.34 | 65.7 | 0.17 | 56.3 | 8 (4 to 8) | 3.78 | 1.42 | 4.49 |
| 3250 | 3250 | down | 3.6 (3.5 to 3.7) | 0.7 (0.5 to 0.7) | 3.0 (2.8 to 3.2) | 1.26 | 0.64 | 0.62 | 96.8 | 0.44 | 102.4 | 8.3 (7.9 to 8.3) | 1.25 | 3.47 | 2.57 |
| 3700 | 3700 | up | 5.0 (4.5 to 5.1) | 0.8 (0.5 to 0.9) | 4.2 (3.6 to 4.6) | 1.58 | 0.72 | 0.87 | 121.1 | 0.70 | 137.8 | 7.2 (6.5 to 7.4) | -1.76 | 1.58 | 2.68 |
| 4750 | 4750 | down | 8.9 (8.8 to 9.0) | 0.7 (0.5 to 0.7) | 8.3 (8.1 to 8.5) | 2.28 | 0.85 | 1.44 | 169.4 | 1.25 | 196.5 | 7.12 (7.00 to 7.17) | 1.02 | 2.43 | 8.97 |
| 5200 | 5200 | up | 11.1 (10.6 to 11.2) | 0.8 (0.5 to 0.9) | 10.3 (9.7 to 10.7) | 2.80 | 0.93 | 1.86 | 199.2 | 1.69 | 233.1 | 6.6 (6.3 to 6.7) | -0.26 | 1.33 | 9.59 |
| 6250 | 6249 | down | 16.4 (16.3 to 16.5) | 0.6 (0.5 to 0.7) | 15.8 (15.6 to 16.0) | 4.21 | 1.09 | 3.11 | 285.1 | 2.93 | 331.7 | 5.60 (5.57 to 5.64) | 2.32 | 4.11 | 9.65 |
| 6700 | 6696 | up | 18.8 (18.4 to 19.1) | 0.8 (0.5 to 0.9) | 18.0 (17.6 to 18.6) | 4.99 | 1.19 | 3.80 | 318.5 | 3.62 | 368.6 | 5.20 (5.09 to 5.26) | 0.27 | 2.44 | 8.85 |
| 7750 | 7751 | down | 24.9 (24.8 to 25.1) | 0.6 (0.5 to 0.7) | 24.3 (24.1 to 24.6) | 6.74 | 1.33 | 5.41 | 406.7 | 5.22 | 465.8 | 4.77 (4.76 to 4.80) | 7.15 | 5.84 | 12.75 |
| 8200 | 8199 | up | 28.0 (27.7 to 28.3) | 0.8 (0.5 to 0.9) | 27.2 (26.8 to 27.8) | 7.81 | 1.45 | 6.36 | 439.4 | 6.18 | 499.5 | 4.53 (4.48 to 4.58) | 8.49 | 7.43 | 15.42 |
| 9250 | 9206 | down | 34.5 (34.5 to 34.7) | 0.47 (0.36 to 0.54) | 34.0 (33.9 to 34.3) | 10.39 | 1.54 | 8.84 | 573.7 | 8.65 | 649.4 | 3.99 (3.98 to 4.01) | 12.24 | 6.88 | 18.06 |

### Which is louder

Each settled point against the base, `2026-12-22_2038_base080`, at equal thrust, equal electrical power and equal speed: the base's value at the point's speed interpolated between its two settled points nearest in speed, and at its thrust or power between the two of its settled points, next to each other in the order of their speeds, that hold the point's thrust or power between them; none outside its range, as nothing is extrapolated, nor where the base's thrust or power turns back as its speed rises and two stretches of it hold the point's. A verdict is the same when every delta is exactly 0; no difference when every delta lies within the sweeps' scatter at its point, the larger of this experiment's there and the base's at its two neighbours; else louder or quieter when every delta has that sign, else mixed. Each level is the mean in dB of a point's dwells, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the microphones' mean is the energy mean of the levels at the top, plane and bottom microphones, which both have. As the base, `2026-12-22_2038_base080`, is a baseline, the two are compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background. A level within 3 dB of its room's floor, the energy mean of its two silences' levels, is mostly the room's and the microphones' own noise, and only a bound: a delta against a base there is at least what it reads, one of this experiment's there at most, and with both there says nothing; such points are left out of a verdict that has others.

- Over the range of speed the 7 runs against this base share, each end widened by 1 %, so that their headlines read alike. At equal speed (3,700 to 4,750 RPM, 2 points): 3.2 dB(A) louder on the microphones' mean (from +1.4 to +4.9), 6.2 g more thrust (from +4.2 to +8.3 g) and 1.2 W more electrical power (from +0.9 to +1.4 W). With one sweep, there is no scatter to judge by. Above 18 kHz: louder by 2.3 dB (from +1.0 to +3.6).

**Notes:**

* `the base 2026-12-22_2038_base080 is a baseline, compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background`

Every verdict: each level along each axis, at each microphone and at their mean, over the points the base covers, along this run's own range, not the range the runs against the base share, so a mean here may differ from its headline's.

| Axis | Level | Microphone | Points | Range | Mean Δ (dB) | Least Δ (dB) | Greatest Δ (dB) | Verdict |
|---|---|---|---:|---|---:|---:|---:|---|
| equal speed | A-weighted | top | 10 | 2,200 to 9,206 RPM | 3.45 | -1.76 | 12.24 | mixed, from -1.76 to +12.24 dB; one sweep, no scatter to judge by |
| equal speed | A-weighted | plane | 10 | 2,200 to 9,206 RPM | 3.70 | 1.33 | 7.43 | louder; one sweep, no scatter to judge by |
| equal speed | A-weighted | bottom | 10 | 2,200 to 9,206 RPM | 9.30 | 2.57 | 18.06 | louder; one sweep, no scatter to judge by |
| equal speed | A-weighted | mean | 10 | 2,200 to 9,206 RPM | 6.39 | 1.44 | 14.34 | louder; one sweep, no scatter to judge by |
| equal speed | unweighted | top | 7 | 3,250 to 7,751 RPM | 2.04 | -1.33 | 6.63 | mixed, from -1.33 to +6.63 dB; one sweep, no scatter to judge by; 3 points within 3 dB of a room's floor left out |
| equal speed | unweighted | plane | 10 | 2,200 to 9,206 RPM | 4.79 | 1.20 | 8.92 | louder; one sweep, no scatter to judge by |
| equal speed | unweighted | bottom | 7 | 3,250 to 9,206 RPM | 15.21 | 6.59 | 21.81 | louder; one sweep, no scatter to judge by; 3 points within 3 dB of a room's floor left out |
| equal speed | unweighted | mean | 9 | 3,250 to 9,206 RPM | 10.79 | 3.76 | 17.64 | louder; one sweep, no scatter to judge by; 1 point within 3 dB of a room's floor left out |
| equal speed | above 18 kHz | top | 10 | 2,200 to 9,206 RPM | 2.00 | -2.19 | 5.95 | mixed, from -2.19 to +5.95 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | plane | 10 | 2,200 to 9,206 RPM | 3.33 | 1.22 | 6.74 | louder; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | bottom | 10 | 2,200 to 9,206 RPM | 4.69 | 1.42 | 7.24 | louder; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | mean | 10 | 2,200 to 9,206 RPM | 3.46 | 1.00 | 6.66 | louder; one sweep, no scatter to judge by |

Every point's comparison: its speed, thrust and power, the microphones' mean dB(A), the base's at each axis and the delta, "no base" outside its range, and the loads' deltas, in their own units, as a share of a baseline's thrust, the cell's noise, would say nothing, and in place of a delta of g/W, which would set the thrust against that noise, the propeller's own thrust per watt, its thrust over its power less idle less the motor alone's, which also carries the drive's extra losses under its load. A thrust, and a value made from it, has in brackets the range its zeros allow where the cell's zero moved by more than 0.1 g, as "Against the base" says.

<details>
<summary>Each point against the base: 10 rows</summary>

| Target (RPM) | Speed (RPM) | Thrust (g) | Power (W) | dB(A), mean | Base at equal speed | Δ (dB) | Δ thrust at equal speed (g) | Δ electrical power at equal speed (W) | Thrust ÷ Δ less idle at equal speed, the propeller's own (g/W) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | 1.4 (0.8 to 1.4) | 0.86 | 73.18 | 71.05 | 2.13 | 0.5 (-0.1 to 0.9) | 0.34 | 8 (4 to 8) |
| 3250 | 3250 | 3.6 (3.5 to 3.7) | 1.26 | 74.55 | 71.76 | 2.78 | 3.0 (2.8 to 3.2) | 0.62 | 8.3 (7.9 to 8.3) |
| 3700 | 3700 | 5.0 (4.5 to 5.1) | 1.58 | 77.85 | 76.41 | 1.44 | 4.2 (3.6 to 4.6) | 0.87 | 7.2 (6.5 to 7.4) |
| 4750 | 4750 | 8.9 (8.8 to 9.0) | 2.28 | 81.87 | 77.01 | 4.87 | 8.3 (8.1 to 8.5) | 1.44 | 7.12 (7.00 to 7.17) |
| 5200 | 5200 | 11.1 (10.6 to 11.2) | 2.80 | 83.71 | 79.67 | 4.04 | 10.3 (9.7 to 10.7) | 1.86 | 6.6 (6.3 to 6.7) |
| 6250 | 6249 | 16.4 (16.3 to 16.5) | 4.21 | 86.43 | 79.89 | 6.55 | 15.8 (15.6 to 16.0) | 3.11 | 5.60 (5.57 to 5.64) |
| 6700 | 6696 | 18.8 (18.4 to 19.1) | 4.99 | 88.13 | 82.84 | 5.28 | 18.0 (17.6 to 18.6) | 3.80 | 5.20 (5.09 to 5.26) |
| 7750 | 7751 | 24.9 (24.8 to 25.1) | 6.74 | 91.15 | 81.11 | 10.03 | 24.3 (24.1 to 24.6) | 5.41 | 4.77 (4.76 to 4.80) |
| 8200 | 8199 | 28.0 (27.7 to 28.3) | 7.81 | 91.75 | 79.31 | 12.44 | 27.2 (26.8 to 27.8) | 6.36 | 4.53 (4.48 to 4.58) |
| 9250 | 9206 | 34.5 (34.5 to 34.7) | 10.39 | 93.74 | 79.40 | 14.34 | 34.0 (33.9 to 34.3) | 8.84 | 3.99 (3.98 to 4.01) |

</details>

### Loudness against thrust and power

**The A-weighted level against thrust.** Each settled point's A-weighted level, from its WAV files through the board's A-weighting, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its thrust from the zero line, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against thrust](charts/2026-12-26_1127_serrated_3fins_100mm_154_level_against_thrust.svg)

**The A-weighted level against electrical power.** Each settled point's A-weighted level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its electrical power, the mean of V × I at the ESC, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against electrical power](charts/2026-12-26_1127_serrated_3fins_100mm_155_level_against_power.svg)

**Thrust per watt against thrust.** Each settled point's thrust per watt, the zero line's thrust over its electrical power less the ESC's idle draw, against its thrust, the fair way to read it, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![Thrust per watt against thrust](charts/2026-12-26_1127_serrated_3fins_100mm_156_grams_per_watt_against_thrust.svg)

**The level above 18 kHz against speed.** Each settled point's level above 18 kHz, above most adults' hearing: unweighted, from 18 kHz to the file's Nyquist frequency, 24 kHz at 48,000 a second, from its Welch power, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response. Nothing above the Nyquist frequency is recorded. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers.

![The level above 18 kHz against speed](charts/2026-12-26_1127_serrated_3fins_100mm_157_above_18khz_against_speed.svg)

**The blade-passing tone against speed.** Each settled point's blade-passing tone, 3 × its dwells' measured speed ÷ 60, its level the greatest band within 2 % of it, and at least a band either side, per band of 2.93 Hz, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers, its tone at the same order of its own speed.

![The blade-passing tone against speed](charts/2026-12-26_1127_serrated_3fins_100mm_158_bpf_against_speed.svg)

### Sound per frequency

Each settled point's one-third-octave bands (IEC 61260-1, base ten), A-weighted, the mean in dB of its dwells: each band's power its bins' density × the bin width, from the same Welch power as the spectra, a bin straddling a band's edge shared in proportion, each bin weighted by the A-weighting its window's dB(A) comes from, so that each window's bands add up, by energy, to its A-weighted level. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The levels are in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. A band with no power is drawn at the scale's floor, one without a value left blank. The unweighted bands are in point_bands.csv.

**The A-weighted one-third-octave bands.** 10 settled points, in speed order; a colour every 5 dB from -10 to 90 dB(A).

![The A-weighted one-third-octave bands](charts/2026-12-26_1127_serrated_3fins_100mm_159_third_octave_map.svg)

**Each band against the base at equal speed.** Each band's delta, its A-weighted level less the base's, `2026-12-22_2038_base080`'s, at the point's speed, interpolated between the base's two settled points nearest in speed: red where this experiment is louder, blue where it is quieter, on a scale symmetric about 0 in steps of 5 dB, each centred on a multiple of it, to ±37.5 dB, which 90 % of the deltas lie within; a delta beyond it takes the end's colour; a cell with no base value, outside its range, hatched. An A-weighted delta equals the unweighted one only where the sound sits at the same frequencies on both sides: where a tone moves within its band, as tones do at equal thrust, the weighting's slope across the band moves the delta too, by up to the 3 to 6 dB it climbs across a band below 100 Hz. comparisons.csv holds both.

![Each band against the base at equal speed](charts/2026-12-26_1127_serrated_3fins_100mm_160_band_deltas_at_equal_speed.svg)

### Spectra per point

Each settled point's spectra, a chart each in speed order: above, each microphone's spectrum, the mean in dB of its dwells', each 1/24-octave band the loudest of its 2.93 Hz bands (Welch's method, Hann windows of 16,384 samples at 48 kHz overlapping by half), as the noise across the run is, from 20 Hz to the Nyquist frequency, 24 kHz at 48,000 a second, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the region above 18 kHz, above most adults' hearing, shaded: the microphones are specified to 15 kHz, so a level there reads low, by an amount the part does not specify. The tones at the point's mean speed as dashed rules. Below, its one-third-octave bands, A-weighted, as steps, each microphone's dB(A), its dwells' mean, in the legend. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. Dotted, in each microphone's colour, the base's, `2026-12-22_2038_base080`'s, settled point nearest in speed within 5 %: a measured spectrum, not a blend of two, as the tones move with the speed.

<details>
<summary>Spectra per point: 10 charts</summary>

**The point of 2200 RPM.** 2,200 RPM measured, 1 dwell; dotted, the base's point of 2200 RPM, 2,200 RPM measured, +0.0 %.

![The point of 2200 RPM](charts/2026-12-26_1127_serrated_3fins_100mm_161_point_spectrum.svg)

**The point of 3250 RPM.** 3,250 RPM measured, 1 dwell; the base has no settled point within 5 % of its speed, so it is not drawn.

![The point of 3250 RPM](charts/2026-12-26_1127_serrated_3fins_100mm_162_point_spectrum.svg)

**The point of 3700 RPM.** 3,700 RPM measured, 1 dwell; dotted, the base's point of 3700 RPM, 3,699 RPM measured, -0.0 %.

![The point of 3700 RPM](charts/2026-12-26_1127_serrated_3fins_100mm_163_point_spectrum.svg)

**The point of 4750 RPM.** 4,750 RPM measured, 1 dwell; the base has no settled point within 5 % of its speed, so it is not drawn.

![The point of 4750 RPM](charts/2026-12-26_1127_serrated_3fins_100mm_164_point_spectrum.svg)

**The point of 5200 RPM.** 5,200 RPM measured, 1 dwell; dotted, the base's point of 5200 RPM, 5,199 RPM measured, -0.0 %.

![The point of 5200 RPM](charts/2026-12-26_1127_serrated_3fins_100mm_165_point_spectrum.svg)

**The point of 6250 RPM.** 6,249 RPM measured, 1 dwell; the base has no settled point within 5 % of its speed, so it is not drawn.

![The point of 6250 RPM](charts/2026-12-26_1127_serrated_3fins_100mm_166_point_spectrum.svg)

**The point of 6700 RPM.** 6,696 RPM measured, 1 dwell; dotted, the base's point of 6700 RPM, 6,700 RPM measured, +0.0 %.

![The point of 6700 RPM](charts/2026-12-26_1127_serrated_3fins_100mm_167_point_spectrum.svg)

**The point of 7750 RPM.** 7,751 RPM measured, 1 dwell; the base has no settled point within 5 % of its speed, so it is not drawn.

![The point of 7750 RPM](charts/2026-12-26_1127_serrated_3fins_100mm_168_point_spectrum.svg)

**The point of 8200 RPM.** 8,199 RPM measured, 1 dwell; dotted, the base's point of 8200 RPM, 8,199 RPM measured, -0.0 %.

![The point of 8200 RPM](charts/2026-12-26_1127_serrated_3fins_100mm_169_point_spectrum.svg)

**The point of 9250 RPM.** 9,206 RPM measured, 1 dwell; dotted, the base's point of 8750 RPM, 8,749 RPM measured, -5.0 %.

![The point of 9250 RPM](charts/2026-12-26_1127_serrated_3fins_100mm_170_point_spectrum.svg)

</details>

### The loudest point

The settled dwell with the greatest A-weighted level at any microphone, each level as the charts take it: its loads, its levels, its spectra and its tones, set against the base at equal speed.

- **Dwell:** `sweep 1, down leg, point 1 (9250 RPM)`, 9,206 RPM measured
- **Loads:** thrust 34.5 (34.5 to 34.7) g by the zeros either side; electrical power 10.4 W; 10.0 W less the ESC's idle draw; 3.46 (3.45 to 3.47) g/W less idle
- **Levels:** top 85.4 dB(A), 93.1 dB unweighted; plane 88.3 dB(A), 99.0 dB unweighted; bottom 97.8 dB(A), 111.2 dB unweighted; the loudest at the bottom microphone
- **Louder, not settled:** `sweep 1, up leg, point 6 (9700 RPM)`, 9,293 RPM measured, `unsettled, throttle_limited`: bottom 98.0 dB(A), 0.2 dB above the loudest point's; it did not settle, so it is no point of the comparisons
- **Base:** `2026-12-22_2038_base080`'s `sweep 1, down leg, point 8 (8750 RPM)`, 8,749 RPM measured, -5.0 %

**The loudest point's spectrum.** Welch's method over the whole recording, Hann windows of 16,384 samples at 48 kHz, as long at another rate, overlapping by half: the level in each band of 2.93 Hz, a tone at its own level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The base, `2026-12-22_2038_base080`, at its `sweep 1, down leg, point 8 (8750 RPM)`, as thinner grey lines beneath, each microphone's. The tones from the measured speed, 9,206 RPM, as dashed rules.

![The loudest point's spectrum](charts/2026-12-26_1127_serrated_3fins_100mm_171_loudest_spectrum.svg)

Each tone's level, the greatest band within 2 % of its frequency, and at least a band either side, at each microphone: the base's at the same order of its own measured speed, and the difference, the experiment less the base.

| Tone | Frequency (Hz) | Base frequency (Hz) | top (dB) | top, base (dB) | top, Δ (dB) | plane (dB) | plane, base (dB) | plane, Δ (dB) | bottom (dB) | bottom, base (dB) | bottom, Δ (dB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| shaft | 153.4 | 145.8 | 63.5 | 51.9 | 11.6 | 70.9 | 55.9 | 15.1 | 89.7 | 62.8 | 26.9 |
| BPF | 460.3 | 437.5 | 66.2 | 36.8 | 29.4 | 82.3 | 41.0 | 41.3 | 78.1 | 44.7 | 33.4 |
| 2×BPF | 920.6 | 874.9 | 62.1 | 30.6 | 31.5 | 63.5 | 28.2 | 35.3 | 72.2 | 33.8 | 38.4 |
| 3×BPF | 1380.9 | 1312.4 | 54.2 | 34.0 | 20.2 | 53.7 | 34.0 | 19.7 | 66.7 | 44.0 | 22.7 |
| 4×BPF | 1841.3 | 1749.9 | 55.6 | 42.8 | 12.8 | 59.2 | 46.1 | 13.1 | 67.4 | 47.3 | 20.1 |
| 5×BPF | 2301.6 | 2187.4 | 55.4 | 36.7 | 18.7 | 50.7 | 36.0 | 14.7 | 61.0 | 43.4 | 17.6 |
| electrical | 920.6 | 874.9 | 62.1 | 30.6 | 31.5 | 63.5 | 28.2 | 35.3 | 72.2 | 33.8 | 38.4 |

The strongest other peaks of the bottom microphone's spectrum, loudest first: each a band standing 6 dB or more above the floor around it, the median of the bands within a sixth of an octave either side, none within a listed tone's reach, and none within a louder peak's, as a tone spread by a wandering speed is one peak.

| Frequency (Hz) | Level (dB) | Against the shaft |
|---:|---:|---:|
| 5496.1 | 64.9 | 35.82 × shaft |
| 8232.4 | 61.6 | 53.65 × shaft |
| 7330.1 | 61.2 | 47.77 × shaft |
| 7895.5 | 59.8 | 51.46 × shaft |
| 5639.6 | 57.6 | 36.76 × shaft |

### The noise across the run

Every recorded window in the order measured, 14 in all, one column each: the silence, each dwell, an unsettled or aborted one too, marked ×, and the silence after; a zero records nothing. The colour of each 1/24-octave band is the greatest of the bands of the window's spectrum that fall in it, from the same Hann windows as at the loudest point, 2.93 Hz each, so that the colours read on its spectrum's scale and a tone keeps its level at every frequency; broadband noise reads a dB or two above its level per band. One scale serves all the run's microphones, a colour every 5 dB from 5 dB, at or below its quietest band, to 100 dB, above its loudest, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); a band of zeros is drawn at the floor. Rules part the sweeps and, finer, the legs. On each dwell's column, short white marks at its shaft, BPF and 2×BPF from its measured speed, from the bottom up; the shaft's alone without blades.

**The top microphone's noise across the run.** 14 windows.

![The top microphone's noise across the run](charts/2026-12-26_1127_serrated_3fins_100mm_172_noise_map_top.svg)

**The plane microphone's noise across the run.** 14 windows.

![The plane microphone's noise across the run](charts/2026-12-26_1127_serrated_3fins_100mm_173_noise_map_plane.svg)

**The bottom microphone's noise across the run.** 14 windows.

![The bottom microphone's noise across the run](charts/2026-12-26_1127_serrated_3fins_100mm_174_noise_map_bottom.svg)

### The wake's loading

The wake is the SDP810's mean at the mouth -- the P+ barb's open end, facing up into the wake -- less its zero line, straight between the zeros either side of each dwell, × 966 ÷ p for the window's pressure p in hPa: Sensirion calibrates the part at 966 hPa, so in a room at p hPa it reads p ÷ 966 of the true pressure (protocol.md, "Analysis"), here × 0.9410 to 0.9411.

By momentum theory the total-pressure rise at the mouth is the **local loading** of the ring of the disc its air came through.

The mouth, 15 mm from the motor's axis and 102 mm above the base (config.json's `stand.wake_radius_mm` and `stand.wake_height_mm`), lies 48 mm below the propeller's plane, 0.96 R for the 100 mm of config.json's `propeller.diameter_mm`; there the slipstream has narrowed to 0.769 of its radius at the disc (actuator-disc theory, tools/stand.py's contraction), so the air at the mouth came through the disc at r = 19.5 mm, **r/R = 0.39**.

The **average loading** is the thrust from the zero line over the disc's area, T ÷ (π D² ÷ 4); the **ratio**, the wake over it, is that ring's share of the load: above 1 the ring carries more than the average, below 1 less. Both rest on config.json's diameter, 100 mm: the average loading goes as 1 ÷ D², so a diameter 1 % off moves every ratio 2 %, and r/R about 1 %; the print's own diameter is worth measuring. A dwell is given a ratio only where its average loading is at least 4 times each zero's uncertainty under it, so that neither zero alone moves the ratio by more than a quarter: the wake's, ±0.5 Pa, so 2 Pa at least; and the cell's, the largest step from one zero to the next in the dwell's sweep, which the zero line, straight between them, may have put anywhere: sweep 1's 0.627 g, its zero after flagged `zero_drift`, 0.78 Pa at this diameter, so 3.13 Pa (*The zeros*). 1 dwell(s) lie under it and have no ratio. Across the settled points the ratio runs 1.44 to 1.61; the run's, the wakes summed over the average loadings summed, so that each point counts by its load, is **1.459**; one sweep, so no spread to check: bring-up expects the sweeps to agree within a few percent.

**The wake against speed.** Each dwell's wake, its legs and sweeps as the speed charts draw them, an unsettled dwell too. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers, its wake the motor's own. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against speed](charts/2026-12-26_1127_serrated_3fins_100mm_175_wake_against_speed.svg)

**The wake against thrust.** Each dwell's wake against its thrust from the zero line. The base, a baseline, makes no thrust, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against thrust](charts/2026-12-26_1127_serrated_3fins_100mm_176_wake_against_thrust.svg)

**The local loading against thrust.** Each dwell's ratio, its wake over its average loading, T ÷ (π D² ÷ 4), against its thrust; the dotted line is the average, 1. The base, a baseline, makes no thrust and has no ratio, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The local loading against thrust](charts/2026-12-26_1127_serrated_3fins_100mm_177_local_loading_against_thrust.svg)

**Each settled point**, the mean of its settled dwells over its legs and sweeps: the wake less its zero line, the correction at the point's pressure, the wake corrected, and the standard deviation of telemetry's 50 ms lines in each dwell, as read -- the wake's unsteadiness slower than about 10 Hz, the blades' passing averaged out by the lines; the room's pressure and the air's density. Then the average loading and the ratio, the point's wakes summed over its average loadings summed.

| Target (RPM) | Speed (RPM) | Thrust (g) | Less zero (Pa) | × 966 ÷ p | Wake (Pa) | Deviation as read (Pa) | Pressure (hPa) | Density (kg/m³) | Average loading (Pa) | Ratio |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | 1.35 | 3.222 | 0.9410 | 3.032 | 0.259 | 1026.51 | 1.2040 | 1.686 | – |
| 3250 | 3250 | 3.63 | 7.749 | 0.9410 | 7.292 | 0.555 | 1026.56 | 1.2110 | 4.536 | 1.608 |
| 3700 | 3700 | 5.01 | 10.120 | 0.9410 | 9.523 | 0.848 | 1026.52 | 1.2043 | 6.251 | 1.523 |
| 4750 | 4750 | 8.92 | 17.750 | 0.9410 | 16.703 | 1.355 | 1026.56 | 1.2108 | 11.137 | 1.500 |
| 5200 | 5200 | 11.07 | 21.585 | 0.9411 | 20.313 | 1.486 | 1026.50 | 1.2049 | 13.817 | 1.470 |
| 6250 | 6249 | 16.40 | 31.827 | 0.9410 | 29.950 | 1.828 | 1026.57 | 1.2106 | 20.481 | 1.462 |
| 6700 | 6696 | 18.83 | 36.377 | 0.9411 | 34.233 | 1.886 | 1026.50 | 1.2057 | 23.506 | 1.456 |
| 7750 | 7751 | 24.92 | 47.872 | 0.9410 | 45.048 | 2.723 | 1026.57 | 1.2103 | 31.122 | 1.447 |
| 8200 | 8199 | 27.99 | 53.666 | 0.9411 | 50.503 | 3.196 | 1026.51 | 1.2067 | 34.947 | 1.445 |
| 9250 | 9206 | 34.50 | 65.929 | 0.9410 | 62.039 | 2.979 | 1026.56 | 1.2100 | 43.077 | 1.440 |

**Against the base at equal speed.** `2026-12-22_2038_base080`'s wake at each settled point's measured speed, interpolated; "no base" outside its range. A baseline is set against the speed alone: it makes no thrust, and its wake, the motor's own, is the background the propeller's stands on.

<details>
<summary>The wake against the base: 10 rows</summary>

| Target (RPM) | Speed (RPM) | Wake (Pa) | Base (Pa) | Δ wake (Pa) |
|---:|---:|---:|---:|---:|
| 2200 | 2200 | 3.03 | 0.00 | 3.03 |
| 3250 | 3250 | 7.29 | 0.00 | 7.29 |
| 3700 | 3700 | 9.52 | 0.00 | 9.53 |
| 4750 | 4750 | 16.70 | 0.00 | 16.70 |
| 5200 | 5200 | 20.31 | 0.00 | 20.31 |
| 6250 | 6249 | 29.95 | 0.02 | 29.93 |
| 6700 | 6696 | 34.23 | 0.02 | 34.21 |
| 7750 | 7751 | 45.05 | 0.03 | 45.02 |
| 8200 | 8199 | 50.50 | 0.03 | 50.47 |
| 9250 | 9206 | 62.04 | 0.03 | 62.01 |

</details>

**What the wake cannot tell:** as under [`2026-12-21_1901_std3f100`](#2026-12-21_1901_std3f100)'s wake.

### Vibration

Each dwell's vibration, each axis's RMS less its mean in mg, in the stand's axes as the board wrote them: points.csv's, the analyzer's own from the dwell's file under vibration/ where it read one. It is the stand's safety view: a print that cracks or a seat that loosens shakes here first. A dwell some of whose samples sit at the sensor's rail, ±16 g, its full scale, was clipped there, so its RMS reads low: a lower bound, marked with an open triangle in the charts and ≥ in the table, with the share of its samples at the rail, counted on each axis in its file; where the analyzer read no file for it, the board's `vibration_full_scale` warning inside its window marks all three of its axes so, as the warning names no axis and counts no sample, its share then "warned". The largest: y 2,884 mg at 9,291 RPM, `sweep 1, up leg, point 7 (10000 RPM)`; the base's largest at that speed 534 mg. No dwell reached the rail.

The run's watch and ceiling: the watch stops a dwell when an axis's 50 ms level runs over 100 % above its median, and at least 1 g above it, for 0.5 s; the ceiling stops the motor wherever it turns at 16 g RMS over 0.5 s on any axis (the experiment's own, config.json's `vibration`). The ceiling acts on 0.5 s and a dwell's level is its whole window's, so a dwell under the ceiling may have held 0.5 s above it, which would have stopped it: the table gives each dwell's highest axis as a whole % of the ceiling, marked near at 90 % or more. The watch's column is its largest excursion in the dwell as a share of its band, points.csv's, 1 at the band's edge, where the rule fires once held.

**The vibration against speed.** Each axis's RMS in mg against the speed, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line, over the run's speeds alone.

![The vibration against speed](charts/2026-12-26_1127_serrated_3fins_100mm_178_vibration_against_speed.svg)

**The vibration against thrust.** Each axis's RMS in mg against the thrust from the zero line, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound.

![The vibration against thrust](charts/2026-12-26_1127_serrated_3fins_100mm_179_vibration_against_thrust.svg)

Each dwell's vibration, the ones that did not settle too: each axis's RMS in mg, ≥ where it is a lower bound, and each such axis's share of its samples at the rail, in %; the highest axis against the ceiling, and the watch's largest excursion as a share of its band.

<details>
<summary>The vibration of each dwell: 12 rows</summary>

| Point | Speed (RPM) | Thrust (g) | x (mg) | y (mg) | z (mg) | At the rail (%) | Highest, % of the ceiling | Watch (share) | Flags |
|---|---:|---:|---:|---:|---:|---|---|---:|---|
| `sweep 1, up leg, point 1 (2200 RPM)` | 2200 | 1.4 (0.8 to 1.4) | 138 | 229 | 171 | – | 1 % (y) | 0.130 |  |
| `sweep 1, up leg, point 2 (3700 RPM)` | 3700 | 5.0 (4.5 to 5.1) | 123 | 613 | 215 | – | 4 % (y) | 0.142 |  |
| `sweep 1, up leg, point 3 (5200 RPM)` | 5200 | 11.1 (10.6 to 11.2) | 171 | 558 | 428 | – | 3 % (y) | 0.430 |  |
| `sweep 1, up leg, point 4 (6700 RPM)` | 6696 | 18.8 (18.4 to 19.1) | 230 | 1,059 | 266 | – | 7 % (y) | 0.188 |  |
| `sweep 1, up leg, point 5 (8200 RPM)` | 8199 | 28.0 (27.7 to 28.3) | 440 | 1,834 | 782 | – | 11 % (y) | 0.363 |  |
| `sweep 1, up leg, point 6 (9700 RPM)` | 9293 | 35.3 (35.1 to 35.7) | 559 | 2,834 | 860 | – | 18 % (y) | 0.089 | `unsettled, throttle_limited` |
| `sweep 1, up leg, point 7 (10000 RPM)` | 9291 | 35.3 (35.2 to 35.8) | 577 | 2,884 | 875 | – | 18 % (y) | 0.103 | `unsettled, throttle_limited` |
| `sweep 1, down leg, point 1 (9250 RPM)` | 9206 | 34.5 (34.5 to 34.7) | 592 | 2,779 | 848 | – | 17 % (y) | 0.101 | `throttle_limited` |
| `sweep 1, down leg, point 2 (7750 RPM)` | 7751 | 24.9 (24.8 to 25.1) | 337 | 1,614 | 553 | – | 10 % (y) | 0.175 |  |
| `sweep 1, down leg, point 3 (6250 RPM)` | 6249 | 16.4 (16.3 to 16.5) | 194 | 844 | 309 | – | 5 % (y) | 0.137 |  |
| `sweep 1, down leg, point 4 (4750 RPM)` | 4750 | 8.9 (8.8 to 9.0) | 296 | 512 | 406 | – | 3 % (y) | 0.151 |  |
| `sweep 1, down leg, point 5 (3250 RPM)` | 3250 | 3.6 (3.5 to 3.7) | 91 | 425 | 123 | – | 3 % (y) | 0.065 |  |

</details>

### The dwells and the silences

The analyzer's values, from telemetry.csv and the WAV files; a dry run's speed is points.csv's, simulated. Thrust and the power less the ESC's idle draw from the zero line, and g/W the one over the other, where that power is above zero; the wake from the zero line × 966 ÷ p, a dwell's alone. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

| Point | Speed (RPM) | Thrust (g) | Power (W) | Less idle (W) | Current (A) | Supply (V) | g/W less idle | top dB(A) | plane dB(A) | bottom dB(A) | Wake (Pa) | ESC (°C) | Flags | Check |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `the silence` | – | – | 0.373 | – | 0.0251 | 14.8803 | – | 57.22 | 57.43 | 61.01 | – | – |  | ✓ |
| `sweep 1, up leg, point 1 (2200 RPM)` | 2199.8 | 1.4 (0.8 to 1.4) | 0.860 | 0.482 | 0.0578 | 14.8751 | 2.8 (1.6 to 2.9) | 68.95 | 76.28 | 70.80 | 3.032 | 36.5 |  | ✓ |
| `sweep 1, up leg, point 2 (3700 RPM)` | 3700.2 | 5.0 (4.5 to 5.1) | 1.585 | 1.203 | 0.1066 | 14.8664 | 4.2 (3.7 to 4.3) | 72.38 | 80.12 | 77.97 | 9.523 | 38.2 |  | ✓ |
| `sweep 1, up leg, point 3 (5200 RPM)` | 5200.4 | 11.1 (10.6 to 11.2) | 2.797 | 2.413 | 0.1883 | 14.8527 | 4.6 (4.4 to 4.7) | 77.99 | 83.52 | 86.21 | 20.313 | 38.2 |  | ✓ |
| `sweep 1, up leg, point 4 (6700 RPM)` | 6696.5 | 18.8 (18.4 to 19.1) | 4.994 | 4.606 | 0.3368 | 14.8259 | 4.09 (4.00 to 4.14) | 81.84 | 86.56 | 91.28 | 34.233 | 37.7 |  | ✓ |
| `sweep 1, up leg, point 5 (8200 RPM)` | 8199.2 | 28.0 (27.7 to 28.3) | 7.806 | 7.416 | 0.5277 | 14.7916 | 3.77 (3.73 to 3.82) | 85.07 | 87.76 | 95.53 | 50.503 | 39.5 |  | ✓ |
| `sweep 1, up leg, point 6 (9700 RPM)` | 9292.7 | 35.3 (35.1 to 35.7) | 10.632 | 10.238 | 0.7205 | 14.7567 | 3.45 (3.43 to 3.49) | 85.57 | 87.75 | 98.03 | 63.165 | 39.0 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, up leg, point 7 (10000 RPM)` | 9290.8 | 35.3 (35.2 to 35.8) | 10.585 | 10.184 | 0.7172 | 14.7578 | 3.46 (3.45 to 3.52) | 85.63 | 88.33 | 97.97 | 63.271 | 38.4 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, down leg, point 1 (9250 RPM)` | 9206.3 | 34.5 (34.5 to 34.7) | 10.386 | 9.985 | 0.7036 | 14.7603 | 3.46 (3.45 to 3.47) | 85.45 | 88.31 | 97.83 | 62.039 | 36.7 | `throttle_limited` | ✓ |
| `sweep 1, down leg, point 2 (7750 RPM)` | 7751.4 | 24.9 (24.8 to 25.1) | 6.745 | 6.346 | 0.4556 | 14.8047 | 3.93 (3.92 to 3.95) | 85.60 | 87.95 | 94.65 | 45.048 | 37.0 |  | ✓ |
| `sweep 1, down leg, point 3 (6250 RPM)` | 6248.6 | 16.4 (16.3 to 16.5) | 4.205 | 3.810 | 0.2835 | 14.8341 | 4.31 (4.28 to 4.33) | 80.57 | 85.28 | 89.39 | 29.950 | 38.8 |  | ✓ |
| `sweep 1, down leg, point 4 (4750 RPM)` | 4750.0 | 8.9 (8.8 to 9.0) | 2.284 | 1.891 | 0.1537 | 14.8562 | 4.72 (4.64 to 4.75) | 76.35 | 81.25 | 84.55 | 16.703 | 37.6 |  | ✓ |
| `sweep 1, down leg, point 5 (3250 RPM)` | 3250.1 | 3.6 (3.5 to 3.7) | 1.258 | 0.868 | 0.0846 | 14.8686 | 4.2 (4.0 to 4.2) | 70.62 | 76.84 | 74.08 | 7.292 | 36.6 |  | ✓ |
| `the silence after` | – | -0.030 | 0.374 | – | 0.0252 | 14.8802 | – | 55.13 | 55.33 | 59.43 | – | – |  | ✗ `vibration_lost` |

### The room

Each microphone's A-weighted level in the silence before the sweeps and in the silence after them, from the WAV files, less the position's offset; the floor is their energy mean, or one silence's level alone, and more than 3 dB between them is a change.

| Microphone | The silence dB(A) | The silence after dB(A) | Change (dB) | Floor dB(A) | Changed |
|---|---:|---:|---:|---:|---|
| top | 57.22 | 55.13 | -2.09 | 56.30 | no |
| plane | 57.43 | 55.33 | -2.10 | 56.50 | no |
| bottom | 61.01 | 59.43 | -1.58 | 60.29 | no |

### The room's air

Each room sensor's reading made the room's by the board over the run, beside the room's, which the experiments take: its own plus the offset config.json says it used -- `calibration.room_temperature_offset_c` the SHT45's, `calibration.bmp280_temperature_offset_c` the BMP280's, `calibration.aht20_temperature_offset_c` the AHT20's -- each the mean, and the range, of its windows' means in points.csv, as the board wrote them: nothing is added here. Above the room's, the part's made the room's less the room's, the mean over the windows that have both and whose room's temperature another part gave, the BMP280 never set against itself: near 0 where its offset agrees with the room's part's, the SHT45's while it answers, and the part's own warmth where its offset is still 0. Of its 17 windows, the room's temperature was the SHT45's in 17.

| Sensor | Its own (°C) | Its offset (°C) | Made the room's (°C) | Its range (°C) | Above the room's (°C) | Humidity made the room's (%) | Above the room's (%) | Windows |
|---|---:|---|---:|---|---:|---:|---:|---:|
| Room, as the experiments take it | – | – | 21.32 | 20.63 to 22.25 | – | 60.75 | – | 17 |
| SHT45 | 24.32 | -3 | 21.32 | 20.63 to 22.25 | 0.00 | 60.75 | 0.00 | 17 |
| BMP280 | 23.25 | -3 | 20.25 | 19.69 to 21.21 | -1.08 | – | – | 17 |
| AHT20 | 23.07 | 0 | 23.07 | 22.52 to 24.05 | 1.75 | 60.76 | 0.01 | 17 |

Each reads the air where it stands: the BMP280 and the AHT20 share one module under the display's stand, the SHT45 stands in its slot beside the perfboard, and the electronics warm each differently, so the three differ and none is the room's. Each part's own accuracy adds a little, typically ±0.1 °C and ±1 % for the SHT45, ±0.3 °C and ±2 % for the AHT20, and ±0.5 °C at 25 °C for the BMP280, whose temperature is its die's, kept to compensate its pressure (their datasheets). A relative humidity belongs to its own part's temperature: the board moves each part's to its own temperature made the room's, so the AHT20's agrees with the room's, the SHT45's, only where its offset brings its temperature to the room's. A reference thermometer in the room set against each part's own gives each offset again, three subtractions from one reading (bring-up, "The room's air").

Each window's air, the means of the BMP280's reads and of the room's temperature and humidity, the SHT45's plus -3 °C, inside it, the pressure with the BMP280's offset from a weather station (`calibration.room_pressure_offset_pa`), and the air's density from them by CIPM-2007 (Picard and others); an input that is missing is replaced alone, standard pressure for the BMP280's, config.json's temperature for the SHT45's and the BMP280's, and 50 % humidity, as the last column says.

| Window | Pressure (hPa) | Temperature (°C) | Humidity (%) | Density (kg/m³) | From |
|---|---:|---:|---:|---:|---|
| `the silence` | 1026.53 | 22.19 | 59.19 | 1.2042 | measured |
| `sweep 1, the zero before` | 1026.52 | 22.25 | 59.05 | 1.2040 | measured |
| `sweep 1, up leg, point 1 (2200 RPM)` | 1026.51 | 22.24 | 58.65 | 1.2040 | measured |
| `sweep 1, up leg, point 2 (3700 RPM)` | 1026.52 | 22.19 | 58.56 | 1.2043 | measured |
| `sweep 1, up leg, point 3 (5200 RPM)` | 1026.50 | 22.04 | 58.83 | 1.2049 | measured |
| `sweep 1, up leg, point 4 (6700 RPM)` | 1026.50 | 21.85 | 59.22 | 1.2057 | measured |
| `sweep 1, up leg, point 5 (8200 RPM)` | 1026.51 | 21.62 | 59.72 | 1.2067 | measured |
| `sweep 1, up leg, point 6 (9700 RPM)` | 1026.55 | 21.23 | 60.75 | 1.2084 | measured |
| `sweep 1, up leg, point 7 (10000 RPM)` | 1026.58 | 20.97 | 61.45 | 1.2096 | measured |
| `sweep 1, the zero at the turn` | 1026.57 | 20.88 | 61.83 | 1.2099 | measured |
| `sweep 1, down leg, point 1 (9250 RPM)` | 1026.56 | 20.86 | 61.84 | 1.2100 | measured |
| `sweep 1, down leg, point 2 (7750 RPM)` | 1026.57 | 20.78 | 62.01 | 1.2103 | measured |
| `sweep 1, down leg, point 3 (6250 RPM)` | 1026.57 | 20.71 | 62.21 | 1.2106 | measured |
| `sweep 1, down leg, point 4 (4750 RPM)` | 1026.56 | 20.66 | 62.40 | 1.2108 | measured |
| `sweep 1, down leg, point 5 (3250 RPM)` | 1026.56 | 20.63 | 62.48 | 1.2110 | measured |
| `sweep 1, the zero after` | 1026.55 | 20.67 | 62.39 | 1.2108 | measured |
| `the silence after` | 1026.53 | 20.74 | 62.19 | 1.2105 | measured |

### The zeros

Each zero's cell mean, its drift since the zero before, the armed ESC's idle current and the wake's pressure at rest.

| Zero | Cell mean (counts) | Drift (g) | Idle current (A) | Wake (Pa) | Flags | Check |
|---|---:|---:|---:|---:|---|---|
| `sweep 1, the zero before` | -220475.3 | – | 0.0253 | -0.041 |  | ✓ |
| `sweep 1, the zero at the turn` | -208676.3 | 0.6270 | 0.0274 | -0.039 |  | ✓ |
| `sweep 1, the zero after` | -212625.8 | -0.2099 | 0.0260 | -0.042 | `zero_drift` | ✓ |

### Events

| Time | Kind | Client | Text |
|---|---|---|---|
| 11:27:30 | `reply` | `browser1` | `check level=warning code=base_supply text=the supply is at 14880 mV today and was 8964 mV at the base, over 10 % apart` |
| 11:27:30 | `reply` | `browser1` | `check level=warning code=weighed_mass text=the weighed mass, -9.92 g, is under -0.5 g: a lead caught, or a stale calibration` |
| 11:27:30 | `event` |  | `event time_us=2382755869 kind=start text=propeller serrated_3fins_100mm: 1 sweep of 7 points up and 5 down, dwell 10 s` |
| 11:27:31 | `event` |  | `event time_us=2383035606 kind=silence text=the silence, 10 s` |
| 11:27:41 | `event` |  | `event time_us=2393475926 kind=sweep text=sweep 1 of 1` |
| 11:27:42 | `warning` |  | `warning time_us=2394184222 code=card_slow text=experiments/2026-12-26_1127_serrated_3fins_100mm/audio/silence_plane.wav took 616 ms to write` |
| 11:27:42 | `warning` |  | `warning time_us=2394743354 code=card_slow text=experiments/2026-12-26_1127_serrated_3fins_100mm/audio/silence_top.wav took 556 ms to write` |
| 11:27:43 | `warning` |  | `warning time_us=2395374873 code=card_slow text=experiments/2026-12-26_1127_serrated_3fins_100mm/audio/silence_bottom.wav took 628 ms to write` |
| 11:29:54 | `event` |  | `event time_us=2526558603 kind=turn text=sweep 1 of 1: the up leg ends at 10000 RPM` |
| 11:29:55 | `warning` |  | `warning time_us=2527744219 code=card_slow text=experiments/2026-12-26_1127_serrated_3fins_100mm/audio/sweep1_up_07_top.wav took 666 ms to write` |
| 11:29:56 | `warning` |  | `warning time_us=2528327632 code=card_slow text=experiments/2026-12-26_1127_serrated_3fins_100mm/audio/sweep1_up_07_bottom.wav took 579 ms to write` |
| 11:30:31 | `warning` |  | `warning time_us=2563309387 code=card_slow text=experiments/2026-12-26_1127_serrated_3fins_100mm/audio/sweep1_down_01_plane.wav took 585 ms to write` |
| 11:30:32 | `warning` |  | `warning time_us=2563970448 code=card_slow text=experiments/2026-12-26_1127_serrated_3fins_100mm/audio/sweep1_down_01_top.wav took 654 ms to write` |
| 11:31:16 | `warning` |  | `warning time_us=2608450292 code=bad_replies text=108 of 1000 replies failed in the last second` |
| 11:31:39 | `event` |  | `event time_us=2631418764 kind=zero_drift text=sweep 1 of 1: the zeros are more than 0.1 g apart` |
| 11:31:42 | `event` |  | `event time_us=2634668058 kind=silence text=the silence after the sweeps, 10 s` |
| 11:31:53 | `event` |  | `event time_us=2645126064 kind=done text=done: 1 sweep; the room's floor, the energy mean of the two silences: top 62.3, plane 62.5, bottom 66.3 dB(A), the two within 3 dB of each other` |
| 11:31:54 | `event` |  | `event time_us=2646472067 kind=report text=2026-12-26_1127_serrated_3fins_100mm: results.json written, 12 dwells, in 182 ms; the card's thread kept 8780 bytes of its stack; begun with 152 KB of internal RAM free, 114 KB of it DMA-capable, 62 KB in one piece` |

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
- **Microphones' recordings:** all 27 read one bit late by this firmware and put right here, so that each level is 6.02 dB below points.csv's; lower still in the 7 loud enough to pass half of the microphone's full scale, where such a file turns the sign: 23,113 samples turned back
- **Supply:** 14,952 mV, near the 15 V setting; the charger 3,000 mA; the motor's unloaded top 43,361 RPM (kv × V)
- **Limits at the experiment's voltage:** the throttle ceiling 724 of 1999 (while armed, the board works it out again at each INA226 result from the loaded voltage, so under load it was higher by the supply's sag); the soft limit 33.64 W; the range rule at 101.67 g lifting, -65.33 g pushing; the force stop at 121.67 g lifting, -85.33 g pushing; the cell rated 100 g; the propeller weighed 12.995 g, declared 6 g, 7.0 g apart: a lead caught, a stale tare, or a part weighed with it
- **Thrust's floor:** none in config.json: the thrust rule's band its percentage alone, as before the floor
- **Vibration's watch and ceiling:** neither: config.json has no `vibration` member, as an experiment begun on a firmware before the vibration's watch and ceiling
- **Room's temperature:** the SHT45's plus -3 °C (`calibration.room_temperature_offset_c` in config.json): points.csv's room temperature and humidity are the room's, as the board corrected them
- **Room's floor:** top 57.3, plane 58.3, bottom 60.8 dB(A), the energy mean of the two silences
- **Air:** ρ 1.1774 to 1.1862 kg/m³ over the run (CIPM-2007), from 1018.25 to 1018.30 hPa, 23.64 to 25.77 °C and 66.8 to 73.4 % over its 12 windows: from the BMP280's pressure as read -- its offset, `calibration.room_pressure_offset_pa`, is 0 Pa, not yet set against a weather station (bring-up, "The room's air") -- and the room's temperature and humidity, the SHT45's plus -3 °C
- **Base:** `2026-12-22_2038_base080` (from `--base`; drawn in grey)
- **Notes:** `15 V from a 100 W charger; started at 3,700 RPM with motor.lowest_steady_rpm 2,700: 136 at 9 V did not start this propeller`

**The run:** 3 of the 7 dwells recorded settled, of 13 planned; 4 did not, aimed at 6,700, 8,200, 7,450 and 5,950 RPM and reaching 6,187, 6,067, 6,036 and 5,863 RPM; all throttle-limited, the throttle ceiling 724 of 1999 at the run's voltage, the throttle over each 688 to 736 on average and 735 to 737 at most (a mean below the ceiling where the throttle reached it for part of the window; a greatest above it where the ceiling rose as the loaded supply sagged), about 5.1 to 5.4 V to the motor on average; the top reached 6,187 RPM, 20.2 g, 29.1 W, a dwell that did not settle; the climb ended: two points in a row unsettled, the last at 8,200 RPM. No speed was measured settled on both legs, so a leg's offset cannot be told from the speed's own effect: each point is one leg's.

### The board's numbers

✓ **Trusted.** All 222 numbers of points.csv the files can give agree with them: means within 0.01 % or 0.001 of their unit, levels within 0.01 dB of the files as it read them, one bit late; the telemetry means of 12 of 12 windows worked out.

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

![The board's health over the run](charts/2026-12-22_0948_tor3f110_180_board_health.svg)

| Value | Least | Greatest | Mean | Rows |
|---|---:|---:|---:|---:|
| CPU load (%) | 45.7 | 84.3 | 59.9 | 216 |
| Internal RAM free (KB) | 156 | 163 | 160.4 | 216 |
| Internal RAM, least since boot (KB) | 152 | 158 | 152.5 | 216 |
| PSRAM free (KB) | 18358 | 18361 | 18360.7 | 216 |
| Chip temperature (°C) | 33.1 | 36.1 | 34.4 | 216 |

The internal RAM's lowest during the run, 152 KB, comes from the heaps' low-water marks, each internal heap's least since boot summed, which fell below every once-a-second read: a bound, as each heap's least may have come at another moment, so perhaps less than was ever free at once. A mark counts only where it fell during the run: before the boot's first row it may be the boot's own.

### Against speed

**Thrust against speed.** Thrust from the zero line, straight between the zeros either side of each dwell. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Thrust against speed](charts/2026-12-22_0948_tor3f110_181_thrust_against_speed.svg)

**Electrical power against speed.** The mean of V × I at the ESC, from the INA226's results in each window. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Electrical power against speed](charts/2026-12-22_0948_tor3f110_182_power_against_speed.svg)

**The top microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The top microphone's A-weighted level against speed](charts/2026-12-22_0948_tor3f110_183_sound_top_against_speed.svg)

**The plane microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The plane microphone's A-weighted level against speed](charts/2026-12-22_0948_tor3f110_184_sound_plane_against_speed.svg)

**The bottom microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The bottom microphone's A-weighted level against speed](charts/2026-12-22_0948_tor3f110_185_sound_bottom_against_speed.svg)

### Against the base

The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), at each settled point's mean speed, interpolated between its own two nearest settled points, or its end point's own where the point's speed lies within 1 % past it, the same target measured again; "no base" outside its range, as nothing is extrapolated. Each point is the mean of its legs and sweeps, its leg the one its dwells were on, "both" where they were on each; "less idle" is the electrical power less the ESC's idle draw, from the zero line. Against a baseline, the thrust in grams alone: a baseline makes no thrust, and a share of its thrust, the cell's noise, would say nothing. Against the motor alone, Δ power is the power the propeller adds to the unloaded motor's, and it also carries the load's own losses in the motor's windings and the ESC, which grow with the current: so the propeller's own thrust per watt, its thrust over Δ less idle, is the propeller's and the drive's together, not the propeller's at its shaft; the run's own g/W less idle, less the base's, would set its thrust against the cell's noise. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

The base ran at 8.96 V and this run at 14.95 V, more than 10 % apart, past what the board's setup check warns of: the ESC's idle draw was 0.210 W at the base's voltage and 0.352 W at this run's, so the base's power and sound are a drive's at 9.0 V, and each delta sets this run against them: the drive's own losses and noise at 15.0 V were not measured.

| Target (RPM) | Speed (RPM) | Leg | Thrust (g) | Base (g) | Δ thrust (g) | Power (W) | Base (W) | Δ power (W) | Δ power (%) | Δ less idle (W) | Δ less idle (%) | Thrust ÷ Δ less idle (g/W) | Δ top (dB) | Δ plane (dB) | Δ bottom (dB) |
|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 3700 | 3700 | up | 7.4 (6.1 to 7.7) | 0.8 (0.5 to 0.9) | 7 (5 to 7) | 4.14 | 0.72 | 3.42 | 477.6 | 3.28 | 648.5 | 2.3 (1.9 to 2.3) | 1.51 | 1.40 | 5.97 |
| 4450 | 4452 | down | 11.0 (10.6 to 11.1) | 0.55 (0.49 to 0.57) | 10.5 (10.0 to 10.6) | 7.50 | 0.79 | 6.71 | 849.2 | 6.57 | 1132.3 | 1.68 (1.61 to 1.69) | -0.97 | -0.91 | 5.59 |
| 5200 | 5198 | up | 14.5 (13.4 to 14.9) | 0.8 (0.5 to 0.9) | 14 (13 to 14) | 10.93 | 0.93 | 9.99 | 1069.5 | 9.85 | 1360.9 | 1.47 (1.36 to 1.52) | 5.01 | 3.07 | 11.50 |

### Which is louder

Each settled point against the base, `2026-12-22_2038_base080`, at equal thrust, equal electrical power and equal speed: the base's value at the point's speed interpolated between its two settled points nearest in speed, and at its thrust or power between the two of its settled points, next to each other in the order of their speeds, that hold the point's thrust or power between them; none outside its range, as nothing is extrapolated, nor where the base's thrust or power turns back as its speed rises and two stretches of it hold the point's. A verdict is the same when every delta is exactly 0; no difference when every delta lies within the sweeps' scatter at its point, the larger of this experiment's there and the base's at its two neighbours; else louder or quieter when every delta has that sign, else mixed. Each level is the mean in dB of a point's dwells, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the microphones' mean is the energy mean of the levels at the top, plane and bottom microphones, which both have. As the base, `2026-12-22_2038_base080`, is a baseline, the two are compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background. A level within 3 dB of its room's floor, the energy mean of its two silences' levels, is mostly the room's and the microphones' own noise, and only a bound: a delta against a base there is at least what it reads, one of this experiment's there at most, and with both there says nothing; such points are left out of a verdict that has others.

- Over the range of speed the 7 runs against this base share, each end widened by 1 %, so that their headlines read alike. At equal speed (3,700 to 4,452 RPM, 2 points): 2.7 dB(A) louder on the microphones' mean (from +2.2 to +3.1), 8.5 g more thrust (from +6.6 to +10.5 g) and 5.1 W more electrical power (from +3.4 to +6.7 W). With one sweep, there is no scatter to judge by. Above 18 kHz: mixed, from -5.77 to +2.00 dB, -1.9 on average.

**Notes:**

* `the base 2026-12-22_2038_base080 is a baseline, compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background`

Every verdict: each level along each axis, at each microphone and at their mean, over the points the base covers, along this run's own range, not the range the runs against the base share, so a mean here may differ from its headline's.

| Axis | Level | Microphone | Points | Range | Mean Δ (dB) | Least Δ (dB) | Greatest Δ (dB) | Verdict |
|---|---|---|---:|---|---:|---:|---:|---|
| equal speed | A-weighted | top | 3 | 3,700 to 5,198 RPM | 1.85 | -0.97 | 5.01 | mixed, from -0.97 to +5.01 dB; one sweep, no scatter to judge by |
| equal speed | A-weighted | plane | 3 | 3,700 to 5,198 RPM | 1.19 | -0.91 | 3.07 | mixed, from -0.91 to +3.07 dB; one sweep, no scatter to judge by |
| equal speed | A-weighted | bottom | 3 | 3,700 to 5,198 RPM | 7.69 | 5.59 | 11.50 | louder; one sweep, no scatter to judge by |
| equal speed | A-weighted | mean | 3 | 3,700 to 5,198 RPM | 3.89 | 2.20 | 6.33 | louder; one sweep, no scatter to judge by |
| equal speed | unweighted | top | 3 | 3,700 to 5,198 RPM | 2.54 | 0.29 | 5.60 | louder; one sweep, no scatter to judge by |
| equal speed | unweighted | plane | 3 | 3,700 to 5,198 RPM | 4.55 | 3.45 | 5.21 | louder; one sweep, no scatter to judge by |
| equal speed | unweighted | bottom | 1 | 3,700 to 3,700 RPM | 12.44 | 12.44 | 12.44 | louder; one sweep, no scatter to judge by; 2 points within 3 dB of a room's floor left out |
| equal speed | unweighted | mean | 3 | 3,700 to 5,198 RPM | 10.42 | 8.30 | 11.88 | louder; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | top | 3 | 3,700 to 5,198 RPM | -1.13 | -7.74 | 3.79 | mixed, from -7.74 to +3.79 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | plane | 3 | 3,700 to 5,198 RPM | -1.61 | -7.58 | 1.92 | mixed, from -7.58 to +1.92 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | bottom | 3 | 3,700 to 5,198 RPM | 3.23 | -2.97 | 8.22 | mixed, from -2.97 to +8.22 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | mean | 3 | 3,700 to 5,198 RPM | 0.08 | -5.77 | 4.01 | mixed, from -5.77 to +4.01 dB; one sweep, no scatter to judge by |

Every point's comparison: its speed, thrust and power, the microphones' mean dB(A), the base's at each axis and the delta, "no base" outside its range, and the loads' deltas, in their own units, as a share of a baseline's thrust, the cell's noise, would say nothing, and in place of a delta of g/W, which would set the thrust against that noise, the propeller's own thrust per watt, its thrust over its power less idle less the motor alone's, which also carries the drive's extra losses under its load. A thrust, and a value made from it, has in brackets the range its zeros allow where the cell's zero moved by more than 0.1 g, as "Against the base" says.

<details>
<summary>Each point against the base: 3 rows</summary>

| Target (RPM) | Speed (RPM) | Thrust (g) | Power (W) | dB(A), mean | Base at equal speed | Δ (dB) | Δ thrust at equal speed (g) | Δ electrical power at equal speed (W) | Thrust ÷ Δ less idle at equal speed, the propeller's own (g/W) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 3700 | 3700 | 7.4 (6.1 to 7.7) | 4.14 | 79.54 | 76.41 | 3.12 | 7 (5 to 7) | 3.42 | 2.3 (1.9 to 2.3) |
| 4450 | 4452 | 11.0 (10.6 to 11.1) | 7.50 | 77.43 | 75.23 | 2.20 | 10.5 (10.0 to 10.6) | 6.71 | 1.68 (1.61 to 1.69) |
| 5200 | 5198 | 14.5 (13.4 to 14.9) | 10.93 | 86.00 | 79.67 | 6.33 | 14 (13 to 14) | 9.99 | 1.47 (1.36 to 1.52) |

</details>

### Loudness against thrust and power

**The A-weighted level against thrust.** Each settled point's A-weighted level, from its WAV files through the board's A-weighting, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its thrust from the zero line, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against thrust](charts/2026-12-22_0948_tor3f110_186_level_against_thrust.svg)

**The A-weighted level against electrical power.** Each settled point's A-weighted level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its electrical power, the mean of V × I at the ESC, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against electrical power](charts/2026-12-22_0948_tor3f110_187_level_against_power.svg)

**Thrust per watt against thrust.** Each settled point's thrust per watt, the zero line's thrust over its electrical power less the ESC's idle draw, against its thrust, the fair way to read it, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![Thrust per watt against thrust](charts/2026-12-22_0948_tor3f110_188_grams_per_watt_against_thrust.svg)

**The level above 18 kHz against speed.** Each settled point's level above 18 kHz, above most adults' hearing: unweighted, from 18 kHz to the file's Nyquist frequency, 24 kHz at 48,000 a second, from its Welch power, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response. Nothing above the Nyquist frequency is recorded. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers.

![The level above 18 kHz against speed](charts/2026-12-22_0948_tor3f110_189_above_18khz_against_speed.svg)

**The blade-passing tone against speed.** Each settled point's blade-passing tone, 3 × its dwells' measured speed ÷ 60, its level the greatest band within 2 % of it, and at least a band either side, per band of 2.93 Hz, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers, its tone at the same order of its own speed.

![The blade-passing tone against speed](charts/2026-12-22_0948_tor3f110_190_bpf_against_speed.svg)

### Sound per frequency

Each settled point's one-third-octave bands (IEC 61260-1, base ten), A-weighted, the mean in dB of its dwells: each band's power its bins' density × the bin width, from the same Welch power as the spectra, a bin straddling a band's edge shared in proportion, each bin weighted by the A-weighting its window's dB(A) comes from, so that each window's bands add up, by energy, to its A-weighted level. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The levels are in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. A band with no power is drawn at the scale's floor, one without a value left blank. The unweighted bands are in point_bands.csv.

**The A-weighted one-third-octave bands.** 3 settled points, in speed order; a colour every 5 dB from 0 to 80 dB(A).

![The A-weighted one-third-octave bands](charts/2026-12-22_0948_tor3f110_191_third_octave_map.svg)

**Each band against the base at equal speed.** Each band's delta, its A-weighted level less the base's, `2026-12-22_2038_base080`'s, at the point's speed, interpolated between the base's two settled points nearest in speed: red where this experiment is louder, blue where it is quieter, on a scale symmetric about 0 in steps of 5 dB, each centred on a multiple of it, to ±32.5 dB, which 90 % of the deltas lie within; a delta beyond it takes the end's colour; a cell with no base value, outside its range, hatched. An A-weighted delta equals the unweighted one only where the sound sits at the same frequencies on both sides: where a tone moves within its band, as tones do at equal thrust, the weighting's slope across the band moves the delta too, by up to the 3 to 6 dB it climbs across a band below 100 Hz. comparisons.csv holds both.

![Each band against the base at equal speed](charts/2026-12-22_0948_tor3f110_192_band_deltas_at_equal_speed.svg)

### Spectra per point

Each settled point's spectra, a chart each in speed order: above, each microphone's spectrum, the mean in dB of its dwells', each 1/24-octave band the loudest of its 2.93 Hz bands (Welch's method, Hann windows of 16,384 samples at 48 kHz overlapping by half), as the noise across the run is, from 20 Hz to the Nyquist frequency, 24 kHz at 48,000 a second, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the region above 18 kHz, above most adults' hearing, shaded: the microphones are specified to 15 kHz, so a level there reads low, by an amount the part does not specify. The tones at the point's mean speed as dashed rules. Below, its one-third-octave bands, A-weighted, as steps, each microphone's dB(A), its dwells' mean, in the legend. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. Dotted, in each microphone's colour, the base's, `2026-12-22_2038_base080`'s, settled point nearest in speed within 5 %: a measured spectrum, not a blend of two, as the tones move with the speed.

<details>
<summary>Spectra per point: 3 charts</summary>

**The point of 3700 RPM.** 3,700 RPM measured, 1 dwell; dotted, the base's point of 3700 RPM, 3,699 RPM measured, -0.0 %.

![The point of 3700 RPM](charts/2026-12-22_0948_tor3f110_193_point_spectrum.svg)

**The point of 4450 RPM.** 4,452 RPM measured, 1 dwell; dotted, the base's point of 4250 RPM, 4,250 RPM measured, -4.5 %.

![The point of 4450 RPM](charts/2026-12-22_0948_tor3f110_194_point_spectrum.svg)

**The point of 5200 RPM.** 5,198 RPM measured, 1 dwell; dotted, the base's point of 5200 RPM, 5,199 RPM measured, +0.0 %.

![The point of 5200 RPM](charts/2026-12-22_0948_tor3f110_195_point_spectrum.svg)

</details>

### The loudest point

The settled dwell with the greatest A-weighted level at any microphone, each level as the charts take it: its loads, its levels, its spectra and its tones, set against the base at equal speed.

- **Dwell:** `sweep 1, up leg, point 2 (5200 RPM)`, 5,198 RPM measured
- **Loads:** thrust 14.5 (13.4 to 14.9) g by the zeros either side; electrical power 10.9 W; 10.6 W less the ESC's idle draw; 1.37 (1.27 to 1.41) g/W less idle
- **Levels:** top 83.3 dB(A), 93.2 dB unweighted; plane 85.3 dB(A), 96.5 dB unweighted; bottom 88.1 dB(A), 104.8 dB unweighted; the loudest at the bottom microphone
- **Louder, not settled:** `sweep 1, up leg, point 3 (6700 RPM)`, 6,187 RPM measured, `unsettled, throttle_limited`: bottom 90.8 dB(A), 2.7 dB above the loudest point's; it did not settle, so it is no point of the comparisons
- **Base:** `2026-12-22_2038_base080`'s `sweep 1, up leg, point 3 (5200 RPM)`, 5,199 RPM measured, +0.0 %

**The loudest point's spectrum.** Welch's method over the whole recording, Hann windows of 16,384 samples at 48 kHz, as long at another rate, overlapping by half: the level in each band of 2.93 Hz, a tone at its own level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The base, `2026-12-22_2038_base080`, at its `sweep 1, up leg, point 3 (5200 RPM)`, as thinner grey lines beneath, each microphone's. The tones from the measured speed, 5,198 RPM, as dashed rules.

![The loudest point's spectrum](charts/2026-12-22_0948_tor3f110_196_loudest_spectrum.svg)

Each tone's level, the greatest band within 2 % of its frequency, and at least a band either side, at each microphone: the base's at the same order of its own measured speed, and the difference, the experiment less the base.

| Tone | Frequency (Hz) | Base frequency (Hz) | top (dB) | top, base (dB) | top, Δ (dB) | plane (dB) | plane, base (dB) | plane, Δ (dB) | bottom (dB) | bottom, base (dB) | bottom, Δ (dB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| shaft | 86.6 | 86.7 | 53.3 | 44.6 | 8.7 | 63.3 | 46.5 | 16.7 | 81.7 | 47.0 | 34.6 |
| BPF | 259.9 | 260.0 | 55.7 | 43.1 | 12.6 | 80.6 | 42.0 | 38.6 | 72.8 | 41.2 | 31.7 |
| 2×BPF | 519.8 | 519.9 | 58.5 | 43.8 | 14.6 | 60.1 | 42.5 | 17.6 | 65.0 | 44.3 | 20.6 |
| 3×BPF | 779.7 | 779.9 | 55.5 | 30.9 | 24.7 | 55.3 | 35.9 | 19.4 | 60.6 | 38.2 | 22.4 |
| 4×BPF | 1039.6 | 1039.9 | 62.2 | 40.0 | 22.2 | 57.1 | 47.3 | 9.9 | 70.4 | 59.1 | 11.3 |
| 5×BPF | 1299.5 | 1299.8 | 48.8 | 27.1 | 21.7 | 47.9 | 27.0 | 20.9 | 51.6 | 32.5 | 19.1 |
| electrical | 519.8 | 519.9 | 58.5 | 43.8 | 14.6 | 60.1 | 42.5 | 17.6 | 65.0 | 44.3 | 20.6 |

The strongest other peaks of the bottom microphone's spectrum, loudest first: each a band standing 6 dB or more above the floor around it, the median of the bands within a sixth of an octave either side, none within a listed tone's reach, and none within a louder peak's, as a tone spread by a wandering speed is one peak.

| Frequency (Hz) | Level (dB) | Against the shaft |
|---:|---:|---:|
| 6216.8 | 72.1 | 71.76 × shaft |
| 1552.7 | 64.7 | 17.92 × shaft |
| 5698.2 | 62.9 | 65.77 × shaft |
| 12955.1 | 61.2 | 149.54 × shaft |
| 2071.3 | 60.2 | 23.91 × shaft |

### The noise across the run

Every recorded window in the order measured, 9 in all, one column each: the silence, each dwell, an unsettled or aborted one too, marked ×, and the silence after; a zero records nothing. The colour of each 1/24-octave band is the greatest of the bands of the window's spectrum that fall in it, from the same Hann windows as at the loudest point, 2.93 Hz each, so that the colours read on its spectrum's scale and a tone keeps its level at every frequency; broadband noise reads a dB or two above its level per band. One scale serves all the run's microphones, a colour every 5 dB from 5 dB, at or below its quietest band, to 100 dB, above its loudest, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); a band of zeros is drawn at the floor. Rules part the sweeps and, finer, the legs. On each dwell's column, short white marks at its shaft, BPF and 2×BPF from its measured speed, from the bottom up; the shaft's alone without blades.

**The top microphone's noise across the run.** 9 windows.

![The top microphone's noise across the run](charts/2026-12-22_0948_tor3f110_197_noise_map_top.svg)

**The plane microphone's noise across the run.** 9 windows.

![The plane microphone's noise across the run](charts/2026-12-22_0948_tor3f110_198_noise_map_plane.svg)

**The bottom microphone's noise across the run.** 9 windows.

![The bottom microphone's noise across the run](charts/2026-12-22_0948_tor3f110_199_noise_map_bottom.svg)

### The wake's loading

The wake is the SDP810's mean at the mouth -- the P+ barb's open end, facing up into the wake -- less its zero line, straight between the zeros either side of each dwell, × 966 ÷ p for the window's pressure p in hPa: Sensirion calibrates the part at 966 hPa, so in a room at p hPa it reads p ÷ 966 of the true pressure (protocol.md, "Analysis"), here × 0.9486 to 0.9487.

By momentum theory the total-pressure rise at the mouth is the **local loading** of the ring of the disc its air came through.

The mouth, 15 mm from the motor's axis and 102 mm above the base (config.json's `stand.wake_radius_mm` and `stand.wake_height_mm`), lies 48 mm below the propeller's plane, 0.87 R for the 110 mm of config.json's `propeller.diameter_mm`; there the slipstream has narrowed to 0.777 of its radius at the disc (actuator-disc theory, tools/stand.py's contraction), so the air at the mouth came through the disc at r = 19.3 mm, **r/R = 0.35**.

The **average loading** is the thrust from the zero line over the disc's area, T ÷ (π D² ÷ 4); the **ratio**, the wake over it, is that ring's share of the load: above 1 the ring carries more than the average, below 1 less. Both rest on config.json's diameter, 110 mm: the average loading goes as 1 ÷ D², so a diameter 1 % off moves every ratio 2 %, and r/R about 1 %; the print's own diameter is worth measuring. A dwell is given a ratio only where its average loading is at least 4 times each zero's uncertainty under it, so that neither zero alone moves the ratio by more than a quarter: the wake's, ±0.5 Pa, so 2 Pa at least; and the cell's, the largest step from one zero to the next in the dwell's sweep, which the zero line, straight between them, may have put anywhere: sweep 1's 1.557 g, its zero after flagged `zero_drift`, 1.61 Pa at this diameter, so 6.43 Pa (*The zeros*). Across the settled points the ratio runs 0.97 to 0.99; the run's, the wakes summed over the average loadings summed, so that each point counts by its load, is **0.984**; one sweep, so no spread to check: bring-up expects the sweeps to agree within a few percent.

**The wake against speed.** Each dwell's wake, its legs and sweeps as the speed charts draw them, an unsettled dwell too. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers, its wake the motor's own. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against speed](charts/2026-12-22_0948_tor3f110_200_wake_against_speed.svg)

**The wake against thrust.** Each dwell's wake against its thrust from the zero line. The base, a baseline, makes no thrust, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against thrust](charts/2026-12-22_0948_tor3f110_201_wake_against_thrust.svg)

**The local loading against thrust.** Each dwell's ratio, its wake over its average loading, T ÷ (π D² ÷ 4), against its thrust; the dotted line is the average, 1. The base, a baseline, makes no thrust and has no ratio, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The local loading against thrust](charts/2026-12-22_0948_tor3f110_202_local_loading_against_thrust.svg)

**Each settled point**, the mean of its settled dwells over its legs and sweeps: the wake less its zero line, the correction at the point's pressure, the wake corrected, and the standard deviation of telemetry's 50 ms lines in each dwell, as read -- the wake's unsteadiness slower than about 10 Hz, the blades' passing averaged out by the lines; the room's pressure and the air's density. Then the average loading and the ratio, the point's wakes summed over its average loadings summed.

| Target (RPM) | Speed (RPM) | Thrust (g) | Less zero (Pa) | × 966 ÷ p | Wake (Pa) | Deviation as read (Pa) | Pressure (hPa) | Density (kg/m³) | Average loading (Pa) | Ratio |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 3700 | 3700 | 7.45 | 7.884 | 0.9487 | 7.480 | 1.736 | 1018.26 | 1.1778 | 7.685 | 0.973 |
| 4450 | 4452 | 11.01 | 11.837 | 0.9486 | 11.229 | 2.250 | 1018.29 | 1.1862 | 11.360 | 0.988 |
| 5200 | 5198 | 14.49 | 15.538 | 0.9487 | 14.740 | 3.189 | 1018.26 | 1.1795 | 14.956 | 0.986 |

**Against the base at equal speed.** `2026-12-22_2038_base080`'s wake at each settled point's measured speed, interpolated; "no base" outside its range. A baseline is set against the speed alone: it makes no thrust, and its wake, the motor's own, is the background the propeller's stands on.

<details>
<summary>The wake against the base: 3 rows</summary>

| Target (RPM) | Speed (RPM) | Wake (Pa) | Base (Pa) | Δ wake (Pa) |
|---:|---:|---:|---:|---:|
| 3700 | 3700 | 7.48 | 0.00 | 7.48 |
| 4450 | 4452 | 11.23 | 0.00 | 11.23 |
| 5200 | 5198 | 14.74 | 0.00 | 14.74 |

</details>

**What the wake cannot tell:** as under [`2026-12-21_1901_std3f100`](#2026-12-21_1901_std3f100)'s wake.

### Vibration

Each dwell's vibration, each axis's RMS less its mean in mg, in the stand's axes as the board wrote them: points.csv's, the analyzer's own from the dwell's file under vibration/ where it read one. It is the stand's safety view: a print that cracks or a seat that loosens shakes here first. A dwell some of whose samples sit at the sensor's rail, ±16 g, its full scale, was clipped there, so its RMS reads low: a lower bound, marked with an open triangle in the charts and ≥ in the table, with the share of its samples at the rail, counted on each axis in its file; where the analyzer read no file for it, the board's `vibration_full_scale` warning inside its window marks all three of its axes so, as the warning names no axis and counts no sample, its share then "warned". The largest: y 1,603 mg at 6,036 RPM, `sweep 1, down leg, point 1 (7450 RPM)`; the base's largest at that speed 212 mg. No dwell reached the rail.

The run's watch and ceiling: neither: config.json has no `vibration` member, as an experiment begun on a firmware before the vibration's watch and ceiling. With no ceiling, the table's column of it is a dash. The watch's column is its largest excursion in the dwell as a share of its band, points.csv's, 1 at the band's edge, where the rule fires once held.

**The vibration against speed.** Each axis's RMS in mg against the speed, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line, over the run's speeds alone.

![The vibration against speed](charts/2026-12-22_0948_tor3f110_203_vibration_against_speed.svg)

**The vibration against thrust.** Each axis's RMS in mg against the thrust from the zero line, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound.

![The vibration against thrust](charts/2026-12-22_0948_tor3f110_204_vibration_against_thrust.svg)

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
| `the silence` | – | – | 0.349 | – | 0.0233 | 14.9517 | – | 57.71 | 58.70 | 61.43 | – | – |  | ✓ |
| `sweep 1, up leg, point 1 (3700 RPM)` | 3699.6 | 7.4 (6.1 to 7.7) | 4.139 | 3.786 | 0.2774 | 14.9189 | 2.0 (1.6 to 2.0) | 75.66 | 79.95 | 81.27 | 7.480 | 38.6 |  | ✓ |
| `sweep 1, up leg, point 2 (5200 RPM)` | 5198.1 | 14.5 (13.4 to 14.9) | 10.928 | 10.576 | 0.7355 | 14.8591 | 1.37 (1.27 to 1.41) | 83.26 | 85.26 | 88.12 | 14.740 | 40.6 |  | ✓ |
| `sweep 1, up leg, point 3 (6700 RPM)` | 6187.0 | 20.2 (19.5 to 21.1) | 29.068 | 28.717 | 1.9778 | 14.6970 | 0.70 (0.68 to 0.73) | 83.08 | 85.61 | 90.85 | 21.301 | 42.7 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, up leg, point 4 (8200 RPM)` | 6067.3 | 19.4 (19.1 to 20.7) | 28.639 | 28.285 | 1.9479 | 14.7021 | 0.68 (0.68 to 0.73) | 81.07 | 83.95 | 89.60 | 20.362 | 44.1 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, down leg, point 1 (7450 RPM)` | 6035.7 | 18.7 (18.6 to 19.0) | 28.269 | 27.919 | 1.9225 | 14.7037 | 0.671 (0.665 to 0.682) | 80.54 | 83.49 | 89.38 | 19.704 | 46.5 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, down leg, point 2 (5950 RPM)` | 5863.3 | 17.8 (17.5 to 17.9) | 24.801 | 24.457 | 1.6832 | 14.7339 | 0.73 (0.71 to 0.73) | 79.58 | 82.61 | 88.40 | 17.936 | 46.7 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, down leg, point 3 (4450 RPM)` | 4451.5 | 11.0 (10.6 to 11.1) | 7.496 | 7.153 | 0.5035 | 14.8884 | 1.54 (1.48 to 1.55) | 72.42 | 75.67 | 80.48 | 11.229 | 46.1 |  | ✓ |
| `the silence after` | – | 0.040 | 0.326 | – | 0.0218 | 14.9502 | – | 56.80 | 57.93 | 60.00 | – | – |  | ✓ |

### The room

Each microphone's A-weighted level in the silence before the sweeps and in the silence after them, from the WAV files, less the position's offset; the floor is their energy mean, or one silence's level alone, and more than 3 dB between them is a change.

| Microphone | The silence dB(A) | The silence after dB(A) | Change (dB) | Floor dB(A) | Changed |
|---|---:|---:|---:|---:|---|
| top | 57.71 | 56.80 | -0.91 | 57.28 | no |
| plane | 58.70 | 57.93 | -0.77 | 58.33 | no |
| bottom | 61.43 | 60.00 | -1.43 | 60.78 | no |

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

## `2026-12-26_1030_toroidal_4fins_110mm`

**Run:** `toroidal_4fins_110mm, 110 mm, 8.9 V`, as the legends and tables name it.

- **Kind:** `propeller`
- **Name:** `toroidal_4fins_110mm`
- **Diameter:** 110 mm (config.json's `propeller.diameter_mm`; the wake's average loading, ratio and r/R rest on it)
- **State:** `done`
- **Firmware:** `0.8.32d6d73`
- **Started:** `2026-12-26T10:30:15-05:00`
- **Sweeps:** `1`
- **Dwell:** `10 s`
- **Zero at the top's turn:** yes: each sweep set to stop for a zero between its legs
- **Description:** `4 bladed toroidal propeller`
- **Where:** `propellers/toroidal_4fins_110mm_data`
- **Sensors:** cell: calibrated; wake: `SDP810-500Pa`; vibration: yes; microphones: `top, plane, bottom`
- **Microphones' recordings:** all 33 read one bit late by this firmware and put right here, so that each level is 6.02 dB below points.csv's; lower still in the 6 loud enough to pass half of the microphone's full scale, where such a file turns the sign: 12,907 samples turned back
- **Supply:** 8,887 mV, near the 9 V setting; the charger 3,000 mA; the motor's unloaded top 25,772 RPM (kv × V)
- **Limits at the experiment's voltage:** the throttle ceiling 959 of 1999 (while armed, the board works it out again at each INA226 result from the loaded voltage, so under load it was higher by the supply's sag); the soft limit 20.00 W; the range rule at 101.67 g lifting, -74.17 g pushing; the force stop at 121.67 g lifting, -94.17 g pushing; the cell rated 100 g; the propeller weighed 4.156 g, declared 6.9 g, 2.7 g apart: a lead caught, a stale tare, or a part weighed with it
- **Thrust's floor:** 0.1 g (`watch_thrust_floor_g`): a thrust sample must also be this far from its median
- **Vibration's watch and ceiling:** the watch stops a dwell when an axis's 50 ms level runs over 100 % above its median, and at least 1 g above it, for 0.5 s; the ceiling stops the motor wherever it turns at 11 g RMS over 0.5 s on any axis (the experiment's own, config.json's `vibration`)
- **Room's temperature:** the SHT45's plus -3 °C (`calibration.room_temperature_offset_c` in config.json): points.csv's room temperature and humidity are the room's, as the board corrected them
- **Room's floor:** top 50.6, plane 51.7, bottom 54.5 dB(A), the energy mean of the two silences
- **Air:** ρ 1.2131 to 1.2154 kg/m³ over the run (CIPM-2007), from 1027.08 to 1027.13 hPa, 19.78 to 20.31 °C and 62.2 to 63.6 % over its 14 windows: from the BMP280's pressure as read -- its offset, `calibration.room_pressure_offset_pa`, is 0 Pa, not yet set against a weather station (bring-up, "The room's air") -- and the room's temperature and humidity, the SHT45's plus -3 °C
- **Base:** `2026-12-22_2038_base080` (from `--base`; drawn in grey)

**The run:** 5 of the 9 dwells recorded settled, of 12 planned; 4 did not, aimed at 6,500, 8,000, 7,250 and 5,750 RPM and reaching 5,520, 5,417, 5,429 and 5,415 RPM; all throttle-limited, the throttle ceiling 959 of 1999 at the run's voltage, the throttle over each 997 to 999 on average and 999 to 1,000 at most (a greatest above it where the ceiling rose as the loaded supply sagged), about 4.3 V to the motor on average; the top reached 5,520 RPM, 15.8 g, 17.0 W, a dwell that did not settle; the climb ended: two points in a row unsettled, the last at 8,000 RPM. No speed was measured settled on both legs, so a leg's offset cannot be told from the speed's own effect: each point is one leg's.

### The board's numbers

✓ **Trusted.** All 264 numbers of points.csv the files can give agree with them: means within 0.01 % or 0.001 of their unit, levels within 0.01 dB of the files as it read them, one bit late; the telemetry means of 14 of 14 windows worked out.

**The zero:** points.csv's thrust, idle draw and wake agree reckoned against the last zero before each window, as the board writes them; against the zero line, 17 of the 38 would disagree.

32 cells are empty in points.csv and in the files alike, a part that was missing: consistent, and not counted as numbers compared. The room's air and the watch's columns are in no other file, so are never checked.

### The board's report

✓ **results.json agrees.** All 198 of its members compared agree with the analyzer's own working of the same points.csv, config.json, events.csv and files: counts, words and copied numbers equal, worked-out numbers within half a unit in the sixth significant digit it printed.

### Files

✓ 52 files; index.csv names every recording present and each one it names is there.

**Notes:**

* `config.json's id is 2026-12-26_1030_toroidal_4fins_110mm, its folder toroidal_4fins_110mm_data`

telemetry.csv: 5047 lines over 252.3 s, 0 dropped. Microphone offsets: `none in config.json's calibration: 0 dB assumed`.

### Board health

The main board's own state, once a second, from health.csv: 252 rows over 251 s. The CPU's load is the share of each second its busier core spent outside its FreeRTOS idle task, each core's own beside it: core 0 runs the system's work, the Wi-Fi, the card, the web server and the display, and core 1 the measurement's, the DShot line, the sensors and the main loop; the chip's temperature is its own sensor's, the silicon's, above the board's.

✓ Nothing to flag: internal RAM stayed at 48 KB or more, the busier core under 90 % or there for a second at most, the chip at 70 °C or less.

**The board's health over the run.** Each value as read once a second, a long run's lines thinned to each stretch's least and greatest, core 0's load muted under core 1's, the internal RAM's least since boot muted under what was free; the flags' thresholds dotted; the silences and the legs shaded, from points.csv.

![The board's health over the run](charts/2026-12-26_1030_toroidal_4fins_110mm_205_board_health.svg)

| Value | Least | Greatest | Mean | Rows |
|---|---:|---:|---:|---:|
| CPU load, the busier core (%) | 39.8 | 59.8 | 51.1 | 252 |
| Core 0 load, the system's (%) | 4.5 | 55.6 | 15.3 | 252 |
| Core 1 load, the measurement's (%) | 39.8 | 59.8 | 51.1 | 252 |
| Internal RAM free (KB) | 137 | 154 | 146.8 | 252 |
| Internal RAM, least since boot (KB) | 129 | 129 | 129.0 | 252 |
| PSRAM free (KB) | 18350 | 18354 | 18353.9 | 252 |
| Chip temperature (°C) | 28.1 | 30.1 | 28.8 | 252 |

The internal RAM's lowest during the run, 137 KB, comes from the once-a-second reads of what was free: the heaps' low-water marks, summed, fell no lower during the run. A mark counts only where it fell during the run: before the boot's first row it may be the boot's own.

### Against speed

**Thrust against speed.** Thrust from the zero line, straight between the zeros either side of each dwell. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Thrust against speed](charts/2026-12-26_1030_toroidal_4fins_110mm_206_thrust_against_speed.svg)

**Electrical power against speed.** The mean of V × I at the ESC, from the INA226's results in each window. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Electrical power against speed](charts/2026-12-26_1030_toroidal_4fins_110mm_207_power_against_speed.svg)

**The top microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The top microphone's A-weighted level against speed](charts/2026-12-26_1030_toroidal_4fins_110mm_208_sound_top_against_speed.svg)

**The plane microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The plane microphone's A-weighted level against speed](charts/2026-12-26_1030_toroidal_4fins_110mm_209_sound_plane_against_speed.svg)

**The bottom microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The bottom microphone's A-weighted level against speed](charts/2026-12-26_1030_toroidal_4fins_110mm_210_sound_bottom_against_speed.svg)

### Against the base

The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), at each settled point's mean speed, interpolated between its own two nearest settled points, or its end point's own where the point's speed lies within 1 % past it, the same target measured again; "no base" outside its range, as nothing is extrapolated. Each point is the mean of its legs and sweeps, its leg the one its dwells were on, "both" where they were on each; "less idle" is the electrical power less the ESC's idle draw, from the zero line. Against a baseline, the thrust in grams alone: a baseline makes no thrust, and a share of its thrust, the cell's noise, would say nothing. Against the motor alone, Δ power is the power the propeller adds to the unloaded motor's, and it also carries the load's own losses in the motor's windings and the ESC, which grow with the current: so the propeller's own thrust per watt, its thrust over Δ less idle, is the propeller's and the drive's together, not the propeller's at its shaft; the run's own g/W less idle, less the base's, would set its thrust against the cell's noise. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

| Target (RPM) | Speed (RPM) | Leg | Thrust (g) | Base (g) | Δ thrust (g) | Power (W) | Base (W) | Δ power (W) | Δ power (%) | Δ less idle (W) | Δ less idle (%) | Thrust ÷ Δ less idle (g/W) | Δ top (dB) | Δ plane (dB) | Δ bottom (dB) |
|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2000 | 2000 | up | 1.8 (1.5 to 1.8) | no base |  | 0.97 | no base |  |  | no base |  | no base | no base | no base | no base |
| 2750 | 2751 | down | 2.56 (2.54 to 2.69) | 0.48 | 2.08 (2.06 to 2.21) | 2.08 | 0.55 | 1.53 | 276.6 | 1.52 | 441.7 | 1.69 (1.68 to 1.77) | 2.21 | 1.48 | 4.23 |
| 3500 | 3499 | up | 4.6 (4.4 to 4.7) | 0.8 (0.5 to 0.8) | 3.8 (3.6 to 4.2) | 3.71 | 0.68 | 3.03 | 443.7 | 3.02 | 639.3 | 1.53 (1.46 to 1.55) | 3.51 | 3.68 | 5.45 |
| 4250 | 4251 | down | 10.01 (9.97 to 10.12) | 0.48 | 9.53 (9.49 to 9.64) | 7.42 | 0.75 | 6.67 | 888.5 | 6.66 | 1229.4 | 1.50 (1.50 to 1.52) | 1.74 | 0.81 | 6.83 |
| 5000 | 4997 | up | 12.0 (11.8 to 12.1) | 0.7 (0.5 to 0.8) | 11.2 (11.0 to 11.6) | 11.36 | 0.90 | 10.46 | 1168.5 | 10.46 | 1525.7 | 1.14 (1.13 to 1.16) | 3.14 | 3.58 | 10.48 |

### Which is louder

Each settled point against the base, `2026-12-22_2038_base080`, at equal thrust, equal electrical power and equal speed: the base's value at the point's speed interpolated between its two settled points nearest in speed, and at its thrust or power between the two of its settled points, next to each other in the order of their speeds, that hold the point's thrust or power between them; none outside its range, as nothing is extrapolated, nor where the base's thrust or power turns back as its speed rises and two stretches of it hold the point's. A verdict is the same when every delta is exactly 0; no difference when every delta lies within the sweeps' scatter at its point, the larger of this experiment's there and the base's at its two neighbours; else louder or quieter when every delta has that sign, else mixed. Each level is the mean in dB of a point's dwells, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the microphones' mean is the energy mean of the levels at the top, plane and bottom microphones, which both have. As the base, `2026-12-22_2038_base080`, is a baseline, the two are compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background. A level within 3 dB of its room's floor, the energy mean of its two silences' levels, is mostly the room's and the microphones' own noise, and only a bound: a delta against a base there is at least what it reads, one of this experiment's there at most, and with both there says nothing; such points are left out of a verdict that has others.

- Over the range of speed the 7 runs against this base share, each end widened by 1 %, so that their headlines read alike. At equal speed (4,251 to 4,997 RPM, 2 points): 5.0 dB(A) louder on the microphones' mean (from +4.1 to +5.9), 10.4 g more thrust (from +9.5 to +11.2 g) and 8.6 W more electrical power (from +6.7 to +10.5 W). With one sweep, there is no scatter to judge by. Above 18 kHz: mixed, from -1.36 to +3.51 dB, +1.1 on average.

**Notes:**

* `the base 2026-12-22_2038_base080 is a baseline, compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background`

Every verdict: each level along each axis, at each microphone and at their mean, over the points the base covers, along this run's own range, not the range the runs against the base share, so a mean here may differ from its headline's.

| Axis | Level | Microphone | Points | Range | Mean Δ (dB) | Least Δ (dB) | Greatest Δ (dB) | Verdict |
|---|---|---|---:|---|---:|---:|---:|---|
| equal speed | A-weighted | top | 4 | 2,751 to 4,997 RPM | 2.65 | 1.74 | 3.51 | louder; one sweep, no scatter to judge by |
| equal speed | A-weighted | plane | 4 | 2,751 to 4,997 RPM | 2.39 | 0.81 | 3.68 | louder; one sweep, no scatter to judge by |
| equal speed | A-weighted | bottom | 4 | 2,751 to 4,997 RPM | 6.75 | 4.23 | 10.48 | louder; one sweep, no scatter to judge by |
| equal speed | A-weighted | mean | 4 | 2,751 to 4,997 RPM | 4.29 | 2.88 | 5.94 | louder; one sweep, no scatter to judge by |
| equal speed | unweighted | top | 3 | 3,499 to 4,997 RPM | 0.62 | -0.63 | 1.96 | mixed, from -0.63 to +1.96 dB; one sweep, no scatter to judge by; 1 point within 3 dB of a room's floor left out |
| equal speed | unweighted | plane | 4 | 2,751 to 4,997 RPM | 8.37 | 7.07 | 9.63 | louder; one sweep, no scatter to judge by |
| equal speed | unweighted | bottom | 1 | 3,499 to 3,499 RPM | 11.43 | 11.43 | 11.43 | louder; one sweep, no scatter to judge by; 3 points within 3 dB of a room's floor left out |
| equal speed | unweighted | mean | 3 | 3,499 to 4,997 RPM | 10.97 | 8.21 | 12.38 | louder; one sweep, no scatter to judge by; 1 point within 3 dB of a room's floor left out |
| equal speed | above 18 kHz | top | 4 | 2,751 to 4,997 RPM | 0.20 | -1.76 | 3.17 | mixed, from -1.76 to +3.17 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | plane | 4 | 2,751 to 4,997 RPM | 0.41 | -3.70 | 3.47 | mixed, from -3.70 to +3.47 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | bottom | 4 | 2,751 to 4,997 RPM | 3.88 | 0.67 | 7.81 | louder; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | mean | 4 | 2,751 to 4,997 RPM | 1.64 | -1.36 | 3.82 | mixed, from -1.36 to +3.82 dB; one sweep, no scatter to judge by |

Every point's comparison: its speed, thrust and power, the microphones' mean dB(A), the base's at each axis and the delta, "no base" outside its range, and the loads' deltas, in their own units, as a share of a baseline's thrust, the cell's noise, would say nothing, and in place of a delta of g/W, which would set the thrust against that noise, the propeller's own thrust per watt, its thrust over its power less idle less the motor alone's, which also carries the drive's extra losses under its load. A thrust, and a value made from it, has in brackets the range its zeros allow where the cell's zero moved by more than 0.1 g, as "Against the base" says.

<details>
<summary>Each point against the base: 5 rows</summary>

| Target (RPM) | Speed (RPM) | Thrust (g) | Power (W) | dB(A), mean | Base at equal speed | Δ (dB) | Δ thrust at equal speed (g) | Δ electrical power at equal speed (W) | Thrust ÷ Δ less idle at equal speed, the propeller's own (g/W) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2000 | 2000 | 1.8 (1.5 to 1.8) | 0.97 | 72.33 | no base | – | – | – | – |
| 2750 | 2751 | 2.56 (2.54 to 2.69) | 2.08 | 69.48 | 66.59 | 2.88 | 2.08 (2.06 to 2.21) | 1.53 | 1.69 (1.68 to 1.77) |
| 3500 | 3499 | 4.6 (4.4 to 4.7) | 3.71 | 78.54 | 74.35 | 4.20 | 3.8 (3.6 to 4.2) | 3.03 | 1.53 (1.46 to 1.55) |
| 4250 | 4251 | 10.01 (9.97 to 10.12) | 7.42 | 78.16 | 74.04 | 4.12 | 9.53 (9.49 to 9.64) | 6.67 | 1.50 (1.50 to 1.52) |
| 5000 | 4997 | 12.0 (11.8 to 12.1) | 11.36 | 84.41 | 78.48 | 5.94 | 11.2 (11.0 to 11.6) | 10.46 | 1.14 (1.13 to 1.16) |

</details>

### Loudness against thrust and power

**The A-weighted level against thrust.** Each settled point's A-weighted level, from its WAV files through the board's A-weighting, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its thrust from the zero line, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against thrust](charts/2026-12-26_1030_toroidal_4fins_110mm_211_level_against_thrust.svg)

**The A-weighted level against electrical power.** Each settled point's A-weighted level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its electrical power, the mean of V × I at the ESC, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against electrical power](charts/2026-12-26_1030_toroidal_4fins_110mm_212_level_against_power.svg)

**Thrust per watt against thrust.** Each settled point's thrust per watt, the zero line's thrust over its electrical power less the ESC's idle draw, against its thrust, the fair way to read it, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![Thrust per watt against thrust](charts/2026-12-26_1030_toroidal_4fins_110mm_213_grams_per_watt_against_thrust.svg)

**The level above 18 kHz against speed.** Each settled point's level above 18 kHz, above most adults' hearing: unweighted, from 18 kHz to the file's Nyquist frequency, 24 kHz at 48,000 a second, from its Welch power, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response. Nothing above the Nyquist frequency is recorded. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers.

![The level above 18 kHz against speed](charts/2026-12-26_1030_toroidal_4fins_110mm_214_above_18khz_against_speed.svg)

**The blade-passing tone against speed.** Each settled point's blade-passing tone, 4 × its dwells' measured speed ÷ 60, its level the greatest band within 2 % of it, and at least a band either side, per band of 2.93 Hz, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers, its tone at the same order of its own speed.

![The blade-passing tone against speed](charts/2026-12-26_1030_toroidal_4fins_110mm_215_bpf_against_speed.svg)

### Sound per frequency

Each settled point's one-third-octave bands (IEC 61260-1, base ten), A-weighted, the mean in dB of its dwells: each band's power its bins' density × the bin width, from the same Welch power as the spectra, a bin straddling a band's edge shared in proportion, each bin weighted by the A-weighting its window's dB(A) comes from, so that each window's bands add up, by energy, to its A-weighted level. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The levels are in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. A band with no power is drawn at the scale's floor, one without a value left blank. The unweighted bands are in point_bands.csv.

**The A-weighted one-third-octave bands.** 5 settled points, in speed order; a colour every 5 dB from -10 to 75 dB(A).

![The A-weighted one-third-octave bands](charts/2026-12-26_1030_toroidal_4fins_110mm_216_third_octave_map.svg)

**Each band against the base at equal speed.** Each band's delta, its A-weighted level less the base's, `2026-12-22_2038_base080`'s, at the point's speed, interpolated between the base's two settled points nearest in speed: red where this experiment is louder, blue where it is quieter, on a scale symmetric about 0 in steps of 5 dB, each centred on a multiple of it, to ±27.5 dB, which 90 % of the deltas lie within; a delta beyond it takes the end's colour; a cell with no base value, outside its range, hatched. An A-weighted delta equals the unweighted one only where the sound sits at the same frequencies on both sides: where a tone moves within its band, as tones do at equal thrust, the weighting's slope across the band moves the delta too, by up to the 3 to 6 dB it climbs across a band below 100 Hz. comparisons.csv holds both.

![Each band against the base at equal speed](charts/2026-12-26_1030_toroidal_4fins_110mm_217_band_deltas_at_equal_speed.svg)

### Spectra per point

Each settled point's spectra, a chart each in speed order: above, each microphone's spectrum, the mean in dB of its dwells', each 1/24-octave band the loudest of its 2.93 Hz bands (Welch's method, Hann windows of 16,384 samples at 48 kHz overlapping by half), as the noise across the run is, from 20 Hz to the Nyquist frequency, 24 kHz at 48,000 a second, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the region above 18 kHz, above most adults' hearing, shaded: the microphones are specified to 15 kHz, so a level there reads low, by an amount the part does not specify. The tones at the point's mean speed as dashed rules. Below, its one-third-octave bands, A-weighted, as steps, each microphone's dB(A), its dwells' mean, in the legend. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. Dotted, in each microphone's colour, the base's, `2026-12-22_2038_base080`'s, settled point nearest in speed within 5 %: a measured spectrum, not a blend of two, as the tones move with the speed.

<details>
<summary>Spectra per point: 5 charts</summary>

**The point of 2000 RPM.** 2,000 RPM measured, 1 dwell; the base has no settled point within 5 % of its speed, so it is not drawn.

![The point of 2000 RPM](charts/2026-12-26_1030_toroidal_4fins_110mm_218_point_spectrum.svg)

**The point of 2750 RPM.** 2,751 RPM measured, 1 dwell; dotted, the base's point of 2750 RPM, 2,750 RPM measured, -0.0 %.

![The point of 2750 RPM](charts/2026-12-26_1030_toroidal_4fins_110mm_219_point_spectrum.svg)

**The point of 3500 RPM.** 3,499 RPM measured, 1 dwell; the base has no settled point within 5 % of its speed, so it is not drawn.

![The point of 3500 RPM](charts/2026-12-26_1030_toroidal_4fins_110mm_220_point_spectrum.svg)

**The point of 4250 RPM.** 4,251 RPM measured, 1 dwell; dotted, the base's point of 4250 RPM, 4,250 RPM measured, -0.0 %.

![The point of 4250 RPM](charts/2026-12-26_1030_toroidal_4fins_110mm_221_point_spectrum.svg)

**The point of 5000 RPM.** 4,997 RPM measured, 1 dwell; dotted, the base's point of 5200 RPM, 5,199 RPM measured, +4.1 %.

![The point of 5000 RPM](charts/2026-12-26_1030_toroidal_4fins_110mm_222_point_spectrum.svg)

</details>

### The loudest point

The settled dwell with the greatest A-weighted level at any microphone, each level as the charts take it: its loads, its levels, its spectra and its tones, set against the base at equal speed.

- **Dwell:** `sweep 1, up leg, point 3 (5000 RPM)`, 4,997 RPM measured
- **Loads:** thrust 12.0 (11.8 to 12.1) g by the zeros either side; electrical power 11.4 W; 11.1 W less the ESC's idle draw; 1.07 (1.06 to 1.08) g/W less idle
- **Levels:** top 80.1 dB(A), 89.4 dB unweighted; plane 84.3 dB(A), 97.4 dB unweighted; bottom 86.6 dB(A), 104.4 dB unweighted; the loudest at the bottom microphone
- **Louder, not settled:** `sweep 1, up leg, point 4 (6500 RPM)`, 5,520 RPM measured, `unsettled, throttle_limited`: bottom 87.7 dB(A), 1.1 dB above the loudest point's; it did not settle, so it is no point of the comparisons
- **Base:** `2026-12-22_2038_base080`'s `sweep 1, up leg, point 3 (5200 RPM)`, 5,199 RPM measured, +4.1 %

**The loudest point's spectrum.** Welch's method over the whole recording, Hann windows of 16,384 samples at 48 kHz, as long at another rate, overlapping by half: the level in each band of 2.93 Hz, a tone at its own level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The base, `2026-12-22_2038_base080`, at its `sweep 1, up leg, point 3 (5200 RPM)`, as thinner grey lines beneath, each microphone's. The tones from the measured speed, 4,997 RPM, as dashed rules.

![The loudest point's spectrum](charts/2026-12-26_1030_toroidal_4fins_110mm_223_loudest_spectrum.svg)

Each tone's level, the greatest band within 2 % of its frequency, and at least a band either side, at each microphone: the base's at the same order of its own measured speed, and the difference, the experiment less the base.

| Tone | Frequency (Hz) | Base frequency (Hz) | top (dB) | top, base (dB) | top, Δ (dB) | plane (dB) | plane, base (dB) | plane, Δ (dB) | bottom (dB) | bottom, base (dB) | bottom, Δ (dB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| shaft | 83.3 | 86.7 | 60.5 | 44.6 | 15.9 | 72.0 | 46.5 | 25.4 | 78.7 | 47.0 | 31.7 |
| BPF | 333.1 | 346.6 | 54.3 | 34.4 | 20.0 | 71.2 | 37.0 | 34.2 | 67.8 | 39.5 | 28.3 |
| 2×BPF | 666.3 | 693.3 | 50.9 | 31.1 | 19.8 | 54.5 | 30.0 | 24.5 | 61.1 | 33.6 | 27.5 |
| 3×BPF | 999.4 | 1039.9 | 47.4 | 40.0 | 7.4 | 51.7 | 47.3 | 4.4 | 58.3 | 59.1 | -0.8 |
| 4×BPF | 1332.5 | 1386.5 | 48.5 | 27.3 | 21.2 | 50.6 | 28.1 | 22.6 | 52.3 | 31.7 | 20.6 |
| 5×BPF | 1665.7 | 1733.1 | 43.4 | 23.2 | 20.2 | 45.3 | 24.0 | 21.3 | 54.1 | 28.2 | 25.9 |
| electrical | 499.7 | 519.9 | 52.7 | 43.8 | 8.9 | 55.0 | 42.5 | 12.5 | 63.5 | 44.3 | 19.1 |

The strongest other peaks of the bottom microphone's spectrum, loudest first: each a band standing 6 dB or more above the floor around it, the median of the bands within a sixth of an octave either side, none within a listed tone's reach, and none within a louder peak's, as a tone spread by a wandering speed is one peak.

| Frequency (Hz) | Level (dB) | Against the shaft |
|---:|---:|---:|
| 747.1 | 62.0 | 8.97 × shaft |
| 1078.1 | 60.2 | 12.95 × shaft |
| 3067.4 | 59.8 | 36.83 × shaft |
| 1245.1 | 58.7 | 14.95 × shaft |
| 2071.3 | 57.4 | 24.87 × shaft |

### The noise across the run

Every recorded window in the order measured, 11 in all, one column each: the silence, each dwell, an unsettled or aborted one too, marked ×, and the silence after; a zero records nothing. The colour of each 1/24-octave band is the greatest of the bands of the window's spectrum that fall in it, from the same Hann windows as at the loudest point, 2.93 Hz each, so that the colours read on its spectrum's scale and a tone keeps its level at every frequency; broadband noise reads a dB or two above its level per band. One scale serves all the run's microphones, a colour every 5 dB from 0 dB, at or below its quietest band, to 100 dB, above its loudest, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); a band of zeros is drawn at the floor. Rules part the sweeps and, finer, the legs. On each dwell's column, short white marks at its shaft, BPF and 2×BPF from its measured speed, from the bottom up; the shaft's alone without blades.

**The top microphone's noise across the run.** 11 windows.

![The top microphone's noise across the run](charts/2026-12-26_1030_toroidal_4fins_110mm_224_noise_map_top.svg)

**The plane microphone's noise across the run.** 11 windows.

![The plane microphone's noise across the run](charts/2026-12-26_1030_toroidal_4fins_110mm_225_noise_map_plane.svg)

**The bottom microphone's noise across the run.** 11 windows.

![The bottom microphone's noise across the run](charts/2026-12-26_1030_toroidal_4fins_110mm_226_noise_map_bottom.svg)

### The wake's loading

The wake is the SDP810's mean at the mouth -- the P+ barb's open end, facing up into the wake -- less its zero line, straight between the zeros either side of each dwell, × 966 ÷ p for the window's pressure p in hPa: Sensirion calibrates the part at 966 hPa, so in a room at p hPa it reads p ÷ 966 of the true pressure (protocol.md, "Analysis"), here × 0.9405.

By momentum theory the total-pressure rise at the mouth is the **local loading** of the ring of the disc its air came through.

The mouth, 15 mm from the motor's axis and 102 mm above the base (config.json's `stand.wake_radius_mm` and `stand.wake_height_mm`), lies 48 mm below the propeller's plane, 0.87 R for the 110 mm of config.json's `propeller.diameter_mm`; there the slipstream has narrowed to 0.777 of its radius at the disc (actuator-disc theory, tools/stand.py's contraction), so the air at the mouth came through the disc at r = 19.3 mm, **r/R = 0.35**.

The **average loading** is the thrust from the zero line over the disc's area, T ÷ (π D² ÷ 4); the **ratio**, the wake over it, is that ring's share of the load: above 1 the ring carries more than the average, below 1 less. Both rest on config.json's diameter, 110 mm: the average loading goes as 1 ÷ D², so a diameter 1 % off moves every ratio 2 %, and r/R about 1 %; the print's own diameter is worth measuring. A dwell is given a ratio only where its average loading is at least 4 times each zero's uncertainty under it, so that neither zero alone moves the ratio by more than a quarter: the wake's, ±0.5 Pa, so 2 Pa at least. 1 dwell(s) lie under it and have no ratio. Across the settled points the ratio runs 1.40 to 2.32; the run's, the wakes summed over the average loadings summed, so that each point counts by its load, is **1.648**; one sweep, so no spread to check: bring-up expects the sweeps to agree within a few percent.

**The wake against speed.** Each dwell's wake, its legs and sweeps as the speed charts draw them, an unsettled dwell too. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers, its wake the motor's own. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against speed](charts/2026-12-26_1030_toroidal_4fins_110mm_227_wake_against_speed.svg)

**The wake against thrust.** Each dwell's wake against its thrust from the zero line. The base, a baseline, makes no thrust, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against thrust](charts/2026-12-26_1030_toroidal_4fins_110mm_228_wake_against_thrust.svg)

**The local loading against thrust.** Each dwell's ratio, its wake over its average loading, T ÷ (π D² ÷ 4), against its thrust; the dotted line is the average, 1. The base, a baseline, makes no thrust and has no ratio, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The local loading against thrust](charts/2026-12-26_1030_toroidal_4fins_110mm_229_local_loading_against_thrust.svg)

**Each settled point**, the mean of its settled dwells over its legs and sweeps: the wake less its zero line, the correction at the point's pressure, the wake corrected, and the standard deviation of telemetry's 50 ms lines in each dwell, as read -- the wake's unsteadiness slower than about 10 Hz, the blades' passing averaged out by the lines; the room's pressure and the air's density. Then the average loading and the ratio, the point's wakes summed over its average loadings summed.

| Target (RPM) | Speed (RPM) | Thrust (g) | Less zero (Pa) | × 966 ÷ p | Wake (Pa) | Deviation as read (Pa) | Pressure (hPa) | Density (kg/m³) | Average loading (Pa) | Ratio |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 2000 | 2000 | 1.78 | 3.048 | 0.9405 | 2.867 | 0.727 | 1027.12 | 1.2131 | 1.842 | – |
| 2750 | 2751 | 2.56 | 6.532 | 0.9405 | 6.143 | 1.215 | 1027.08 | 1.2152 | 2.646 | 2.322 |
| 3500 | 3499 | 4.61 | 9.896 | 0.9405 | 9.307 | 1.721 | 1027.11 | 1.2134 | 4.759 | 1.955 |
| 4250 | 4251 | 10.01 | 15.380 | 0.9405 | 14.466 | 2.427 | 1027.09 | 1.2152 | 10.332 | 1.400 |
| 5000 | 4997 | 11.97 | 20.914 | 0.9405 | 19.670 | 3.211 | 1027.10 | 1.2140 | 12.353 | 1.592 |

**Against the base at equal speed.** `2026-12-22_2038_base080`'s wake at each settled point's measured speed, interpolated; "no base" outside its range. A baseline is set against the speed alone: it makes no thrust, and its wake, the motor's own, is the background the propeller's stands on.

<details>
<summary>The wake against the base: 5 rows</summary>

| Target (RPM) | Speed (RPM) | Wake (Pa) | Base (Pa) | Δ wake (Pa) |
|---:|---:|---:|---:|---:|
| 2000 | 2000 | 2.87 | no base |  |
| 2750 | 2751 | 6.14 | 0.00 | 6.14 |
| 3500 | 3499 | 9.31 | 0.00 | 9.31 |
| 4250 | 4251 | 14.47 | -0.01 | 14.47 |
| 5000 | 4997 | 19.67 | 0.00 | 19.67 |

</details>

**What the wake cannot tell:** as under [`2026-12-21_1901_std3f100`](#2026-12-21_1901_std3f100)'s wake.

### Vibration

Each dwell's vibration, each axis's RMS less its mean in mg, in the stand's axes as the board wrote them: points.csv's, the analyzer's own from the dwell's file under vibration/ where it read one. It is the stand's safety view: a print that cracks or a seat that loosens shakes here first. A dwell some of whose samples sit at the sensor's rail, ±16 g, its full scale, was clipped there, so its RMS reads low: a lower bound, marked with an open triangle in the charts and ≥ in the table, with the share of its samples at the rail, counted on each axis in its file; where the analyzer read no file for it, the board's `vibration_full_scale` warning inside its window marks all three of its axes so, as the warning names no axis and counts no sample, its share then "warned". The largest: y 5,968 mg at 5,520 RPM, `sweep 1, up leg, point 4 (6500 RPM)`, < 0.01 % of its samples at the rail, so at least that; the base's largest at that speed 211 mg. 1 dwell of 9 reached the rail: `sweep 1, up leg, point 4 (6500 RPM)`.

The run's watch and ceiling: the watch stops a dwell when an axis's 50 ms level runs over 100 % above its median, and at least 1 g above it, for 0.5 s; the ceiling stops the motor wherever it turns at 11 g RMS over 0.5 s on any axis (the experiment's own, config.json's `vibration`). The ceiling acts on 0.5 s and a dwell's level is its whole window's, so a dwell under the ceiling may have held 0.5 s above it, which would have stopped it: the table gives each dwell's highest axis as a whole % of the ceiling, marked near at 90 % or more. The watch's column is its largest excursion in the dwell as a share of its band, points.csv's, 1 at the band's edge, where the rule fires once held.

**The vibration against speed.** Each axis's RMS in mg against the speed, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line, over the run's speeds alone.

![The vibration against speed](charts/2026-12-26_1030_toroidal_4fins_110mm_230_vibration_against_speed.svg)

**The vibration against thrust.** Each axis's RMS in mg against the thrust from the zero line, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound.

![The vibration against thrust](charts/2026-12-26_1030_toroidal_4fins_110mm_231_vibration_against_thrust.svg)

Each dwell's vibration, the ones that did not settle too: each axis's RMS in mg, ≥ where it is a lower bound, and each such axis's share of its samples at the rail, in %; the highest axis against the ceiling, and the watch's largest excursion as a share of its band.

<details>
<summary>The vibration of each dwell: 9 rows</summary>

| Point | Speed (RPM) | Thrust (g) | x (mg) | y (mg) | z (mg) | At the rail (%) | Highest, % of the ceiling | Watch (share) | Flags |
|---|---:|---:|---:|---:|---:|---|---|---:|---|
| `sweep 1, up leg, point 1 (2000 RPM)` | 2000 | 1.8 (1.5 to 1.8) | 614 | 841 | 488 | – | 8 % (y) | 0.257 |  |
| `sweep 1, up leg, point 2 (3500 RPM)` | 3499 | 4.6 (4.4 to 4.7) | 765 | 1,472 | 1,542 | – | 14 % (z) | 0.105 |  |
| `sweep 1, up leg, point 3 (5000 RPM)` | 4997 | 12.0 (11.8 to 12.1) | 2,022 | 3,885 | 3,116 | – | 35 % (y) | 0.110 |  |
| `sweep 1, up leg, point 4 (6500 RPM)` | 5520 | 15.8 (15.7 to 16.0) | 2,364 | ≥ 5,968 | 3,058 | y < 0.01 | ≥ 54 % (y) | 1.315 | `unsettled, throttle_limited` |
| `sweep 1, up leg, point 5 (8000 RPM)` | 5417 | 17.5 (17.5 to 17.8) | 1,978 | 5,403 | 3,440 | – | 49 % (y) | 0.079 | `unsettled, throttle_limited` |
| `sweep 1, down leg, point 1 (7250 RPM)` | 5429 | 17.54 (17.43 to 17.58) | 1,115 | 3,017 | 2,024 | – | 27 % (y) | 0.133 | `unsettled, throttle_limited` |
| `sweep 1, down leg, point 2 (5750 RPM)` | 5415 | 17.15 (17.09 to 17.24) | 975 | 2,672 | 1,871 | – | 24 % (y) | 0.092 | `unsettled, throttle_limited` |
| `sweep 1, down leg, point 3 (4250 RPM)` | 4251 | 10.01 (9.97 to 10.12) | 623 | 999 | 1,385 | – | 13 % (z) | 0.220 |  |
| `sweep 1, down leg, point 4 (2750 RPM)` | 2751 | 2.56 (2.54 to 2.69) | 418 | 501 | 299 | – | 5 % (y) | 0.094 |  |

</details>

### The dwells and the silences

The analyzer's values, from telemetry.csv and the WAV files; a dry run's speed is points.csv's, simulated. Thrust and the power less the ESC's idle draw from the zero line, and g/W the one over the other, where that power is above zero; the wake from the zero line × 966 ÷ p, a dwell's alone. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

| Point | Speed (RPM) | Thrust (g) | Power (W) | Less idle (W) | Current (A) | Supply (V) | g/W less idle | top dB(A) | plane dB(A) | bottom dB(A) | Wake (Pa) | ESC (°C) | Flags | Check |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `the silence` | – | – | 0.219 | – | 0.0246 | 8.8841 | – | 50.29 | 51.46 | 53.90 | – | – |  | ✓ |
| `sweep 1, up leg, point 1 (2000 RPM)` | 1999.7 | 1.8 (1.5 to 1.8) | 0.969 | 0.747 | 0.1092 | 8.8694 | 2.4 (2.0 to 2.4) | 70.31 | 74.47 | 71.00 | 2.867 | 29.0 |  | ✓ |
| `sweep 1, up leg, point 2 (3500 RPM)` | 3499.3 | 4.6 (4.4 to 4.7) | 3.708 | 3.487 | 0.4208 | 8.8124 | 1.32 (1.26 to 1.34) | 75.52 | 79.92 | 79.06 | 9.307 | 29.1 |  | ✓ |
| `sweep 1, up leg, point 3 (5000 RPM)` | 4997.0 | 12.0 (11.8 to 12.1) | 11.359 | 11.141 | 1.3129 | 8.6517 | 1.07 (1.06 to 1.08) | 80.08 | 84.26 | 86.63 | 19.670 | 29.3 |  | ✓ |
| `sweep 1, up leg, point 4 (6500 RPM)` | 5519.7 | 15.8 (15.7 to 16.0) | 16.951 | 16.734 | 1.9870 | 8.5307 | 0.946 (0.939 to 0.956) | 81.80 | 83.83 | 87.69 | 23.097 | 30.8 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, up leg, point 5 (8000 RPM)` | 5416.6 | 17.5 (17.5 to 17.8) | 16.609 | 16.390 | 1.9455 | 8.5373 | 1.070 (1.067 to 1.085) | 79.60 | 81.37 | 87.58 | 23.488 | 31.3 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, down leg, point 1 (7250 RPM)` | 5429.5 | 17.54 (17.43 to 17.58) | 16.554 | 16.336 | 1.9386 | 8.5392 | 1.074 (1.067 to 1.076) | 78.60 | 81.06 | 87.00 | 24.312 | 32.0 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, down leg, point 2 (5750 RPM)` | 5414.6 | 17.15 (17.09 to 17.24) | 16.394 | 16.179 | 1.9192 | 8.5419 | 1.060 (1.056 to 1.065) | 78.53 | 80.76 | 86.62 | 23.983 | 32.4 | `unsettled, throttle_limited` | ✓ |
| `sweep 1, down leg, point 3 (4250 RPM)` | 4251.4 | 10.01 (9.97 to 10.12) | 7.424 | 7.205 | 0.8498 | 8.7358 | 1.39 (1.38 to 1.40) | 73.84 | 75.88 | 81.26 | 14.466 | 32.2 |  | ✓ |
| `sweep 1, down leg, point 4 (2750 RPM)` | 2750.7 | 2.56 (2.54 to 2.69) | 2.082 | 1.862 | 0.2354 | 8.8458 | 1.38 (1.37 to 1.45) | 66.25 | 69.08 | 71.54 | 6.143 | 31.7 |  | ✓ |
| `the silence after` | – | -0.143 | 0.213 | – | 0.0240 | 8.8832 | – | 50.82 | 51.86 | 55.10 | – | – |  | ✓ |

### The room

Each microphone's A-weighted level in the silence before the sweeps and in the silence after them, from the WAV files, less the position's offset; the floor is their energy mean, or one silence's level alone, and more than 3 dB between them is a change.

| Microphone | The silence dB(A) | The silence after dB(A) | Change (dB) | Floor dB(A) | Changed |
|---|---:|---:|---:|---:|---|
| top | 50.29 | 50.82 | +0.53 | 50.57 | no |
| plane | 51.46 | 51.86 | +0.41 | 51.66 | no |
| bottom | 53.90 | 55.10 | +1.21 | 54.54 | no |

### The room's air

Each room sensor's reading made the room's by the board over the run, beside the room's, which the experiments take: its own plus the offset config.json says it used -- `calibration.room_temperature_offset_c` the SHT45's, `calibration.bmp280_temperature_offset_c` the BMP280's, `calibration.aht20_temperature_offset_c` the AHT20's -- each the mean, and the range, of its windows' means in points.csv, as the board wrote them: nothing is added here. Above the room's, the part's made the room's less the room's, the mean over the windows that have both and whose room's temperature another part gave, the BMP280 never set against itself: near 0 where its offset agrees with the room's part's, the SHT45's while it answers, and the part's own warmth where its offset is still 0. Of its 14 windows, the room's temperature was the SHT45's in 14.

| Sensor | Its own (°C) | Its offset (°C) | Made the room's (°C) | Its range (°C) | Above the room's (°C) | Humidity made the room's (%) | Above the room's (%) | Windows |
|---|---:|---|---:|---|---:|---:|---:|---:|
| Room, as the experiments take it | – | – | 19.98 | 19.78 to 20.31 | – | 63.05 | – | 14 |
| SHT45 | 22.98 | -3 | 19.98 | 19.78 to 20.31 | 0.00 | 63.05 | 0.00 | 14 |
| BMP280 | 22.60 | -3 | 19.60 | 19.39 to 19.91 | -0.38 | – | – | 14 |
| AHT20 | 22.43 | 0 | 22.43 | 22.22 to 22.75 | 2.45 | 61.17 | -1.88 | 14 |

Each reads the air where it stands: the BMP280 and the AHT20 share one module under the display's stand, the SHT45 stands in its slot beside the perfboard, and the electronics warm each differently, so the three differ and none is the room's. Each part's own accuracy adds a little, typically ±0.1 °C and ±1 % for the SHT45, ±0.3 °C and ±2 % for the AHT20, and ±0.5 °C at 25 °C for the BMP280, whose temperature is its die's, kept to compensate its pressure (their datasheets). A relative humidity belongs to its own part's temperature: the board moves each part's to its own temperature made the room's, so the AHT20's agrees with the room's, the SHT45's, only where its offset brings its temperature to the room's. A reference thermometer in the room set against each part's own gives each offset again, three subtractions from one reading (bring-up, "The room's air").

Each window's air, the means of the BMP280's reads and of the room's temperature and humidity, the SHT45's plus -3 °C, inside it, the pressure with the BMP280's offset from a weather station (`calibration.room_pressure_offset_pa`), and the air's density from them by CIPM-2007 (Picard and others); an input that is missing is replaced alone, standard pressure for the BMP280's, config.json's temperature for the SHT45's and the BMP280's, and 50 % humidity, as the last column says.

| Window | Pressure (hPa) | Temperature (°C) | Humidity (%) | Density (kg/m³) | From |
|---|---:|---:|---:|---:|---|
| `the silence` | 1027.13 | 20.22 | 62.70 | 1.2135 | measured |
| `sweep 1, the zero before` | 1027.12 | 20.29 | 62.68 | 1.2132 | measured |
| `sweep 1, up leg, point 1 (2000 RPM)` | 1027.12 | 20.31 | 62.17 | 1.2131 | measured |
| `sweep 1, up leg, point 2 (3500 RPM)` | 1027.11 | 20.24 | 62.43 | 1.2134 | measured |
| `sweep 1, up leg, point 3 (5000 RPM)` | 1027.10 | 20.10 | 62.94 | 1.2140 | measured |
| `sweep 1, up leg, point 4 (6500 RPM)` | 1027.11 | 19.86 | 63.49 | 1.2150 | measured |
| `sweep 1, up leg, point 5 (8000 RPM)` | 1027.10 | 19.78 | 63.60 | 1.2154 | measured |
| `sweep 1, the zero at the turn` | 1027.12 | 19.82 | 63.50 | 1.2152 | measured |
| `sweep 1, down leg, point 1 (7250 RPM)` | 1027.11 | 19.84 | 63.05 | 1.2152 | measured |
| `sweep 1, down leg, point 2 (5750 RPM)` | 1027.09 | 19.81 | 63.20 | 1.2153 | measured |
| `sweep 1, down leg, point 3 (4250 RPM)` | 1027.09 | 19.81 | 63.28 | 1.2152 | measured |
| `sweep 1, down leg, point 4 (2750 RPM)` | 1027.08 | 19.81 | 63.22 | 1.2152 | measured |
| `sweep 1, the zero after` | 1027.10 | 19.87 | 63.20 | 1.2150 | measured |
| `the silence after` | 1027.10 | 19.92 | 63.22 | 1.2148 | measured |

### The zeros

Each zero's cell mean, its drift since the zero before, the armed ESC's idle current and the wake's pressure at rest.

| Zero | Cell mean (counts) | Drift (g) | Idle current (A) | Wake (Pa) | Flags | Check |
|---|---:|---:|---:|---:|---|---|
| `sweep 1, the zero before` | -464201.4 | – | 0.0249 | -0.039 |  | ✓ |
| `sweep 1, the zero at the turn` | -458639.9 | 0.2956 | 0.0258 | -0.038 |  | ✓ |
| `sweep 1, the zero after` | -455820.6 | 0.1498 | 0.0247 | -0.038 | `zero_drift` | ✓ |

### Events

| Time | Kind | Client | Text |
|---|---|---|---|
| 10:30:15 | `reply` | `browser2` | `check level=warning code=below_steady text=the start, 2000 RPM, is below 1.2 times the motor's lowest steady speed, 2160 RPM` |
| 10:30:15 | `reply` | `browser2` | `check level=warning code=base_room text=the room is 20.2 C today and was 25.42 C at the base, over 5 C apart` |
| 10:30:15 | `reply` | `browser2` | `check level=warning code=weighed_mass text=the weighed mass, -1.42 g, is under -0.5 g: a lead caught, or a stale calibration` |
| 10:30:15 | `event` |  | `event time_us=496529134 kind=start text=propeller toroidal_4fins_110mm: 1 sweep of 7 points up and 5 down, dwell 10 s` |
| 10:30:16 | `event` |  | `event time_us=497094215 kind=silence text=the silence, 10 s` |
| 10:30:26 | `event` |  | `event time_us=507265941 kind=sweep text=sweep 1 of 1` |
| 10:30:27 | `warning` |  | `warning time_us=507926801 code=card_slow text=experiments/2026-12-26_1030_toroidal_4fins_110mm/audio/silence_plane.wav took 530 ms to write` |
| 10:30:27 | `warning` |  | `warning time_us=508267439 code=esc_silent text=no reply 1 s into arming: the line held low 3 s, then try 2 of 5` |
| 10:30:27 | `warning` |  | `warning time_us=508561139 code=card_slow text=experiments/2026-12-26_1030_toroidal_4fins_110mm/audio/silence_top.wav took 627 ms to write` |
| 10:30:28 | `warning` |  | `warning time_us=509135400 code=card_slow text=experiments/2026-12-26_1030_toroidal_4fins_110mm/audio/silence_bottom.wav took 571 ms to write` |
| 10:31:51 | `warning` |  | `warning time_us=592626224 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 10:31:59 | `warning` |  | `warning time_us=600753242 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 10:32:01 | `warning` |  | `warning time_us=602571290 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 10:32:03 | `warning` |  | `warning time_us=604158367 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 10:32:04 | `warning` |  | `warning time_us=605607259 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 10:32:05 | `warning` |  | `warning time_us=606916319 code=vibration_full_scale text=a sample at ±16 g: this window's vibration RMS is a bound` |
| 10:32:18 | `event` |  | `event time_us=619906316 kind=turn text=sweep 1 of 1: the up leg ends at 8000 RPM` |
| 10:33:07 | `warning` |  | `warning time_us=667961269 code=bad_replies text=102 of 1000 replies failed in the last second` |
| 10:33:32 | `warning` |  | `warning time_us=693788724 code=card_slow text=experiments/2026-12-26_1030_toroidal_4fins_110mm/audio/sweep1_down_02_plane.wav took 573 ms to write` |
| 10:33:33 | `warning` |  | `warning time_us=694430309 code=card_slow text=experiments/2026-12-26_1030_toroidal_4fins_110mm/audio/sweep1_down_02_top.wav took 634 ms to write` |
| 10:33:34 | `warning` |  | `warning time_us=695028131 code=card_slow text=experiments/2026-12-26_1030_toroidal_4fins_110mm/audio/sweep1_down_02_bottom.wav took 592 ms to write` |
| 10:33:35 | `warning` |  | `warning time_us=696000142 code=bad_replies text=105 of 1000 replies failed in the last second` |
| 10:33:48 | `warning` |  | `warning time_us=709154201 code=card_slow text=experiments/2026-12-26_1030_toroidal_4fins_110mm/audio/sweep1_down_03_plane.wav took 572 ms to write` |
| 10:33:48 | `warning` |  | `warning time_us=709727901 code=card_slow text=experiments/2026-12-26_1030_toroidal_4fins_110mm/audio/sweep1_down_03_top.wav took 564 ms to write` |
| 10:34:13 | `event` |  | `event time_us=734817194 kind=zero_drift text=sweep 1 of 1: the zeros are more than 0.1 g apart` |
| 10:34:17 | `event` |  | `event time_us=738085875 kind=silence text=the silence after the sweeps, 10 s` |
| 10:34:27 | `event` |  | `event time_us=748516078 kind=done text=done: 1 sweep; the room's floor, the energy mean of the two silences: top 56.6, plane 57.7, bottom 60.6 dB(A), the two within 3 dB of each other` |
| 10:34:28 | `event` |  | `event time_us=749852194 kind=report text=2026-12-26_1030_toroidal_4fins_110mm: results.json written, 9 dwells, in 172 ms; the card's thread kept 8804 bytes of its stack; begun with 153 KB of internal RAM free, 114 KB of it DMA-capable, 62 KB in one piece` |

## `2026-12-22_2038_base080`

**Run:** `the motor alone, 9.0 V (base080)`, as the legends and tables name it.

- **Kind:** `baseline`
- **Name:** `base080`
- **State:** `done`
- **Firmware:** `0.8.32d6d73`
- **Started:** `2026-12-22T20:38:10-05:00`
- **Sweeps:** `1`
- **Dwell:** `10 s`
- **Zero at the top's turn:** yes: each sweep set to stop for a zero between its legs
- **Where:** `propellers/base_data`
- **Sensors:** cell: calibrated; wake: `SDP810-500Pa`; vibration: yes; microphones: `top, plane, bottom`
- **Microphones' recordings:** all 81 read one bit late by this firmware and put right here, so that each level is 6.02 dB below points.csv's
- **Supply:** 8,964 mV, near the 9 V setting; the charger 3,000 mA; the motor's unloaded top 25,996 RPM (kv × V)
- **Limits at the experiment's voltage:** the throttle ceiling 1901 of 1999 (while armed, the board works it out again at each INA226 result from the loaded voltage, so under load it was higher by the supply's sag); the soft limit 20.17 W; the range rule at 101.67 g lifting, -78.33 g pushing; the force stop at 121.67 g lifting, -98.33 g pushing; the cell rated 100 g; nothing mounted: the cell read -1.312 g
- **Thrust's floor:** none: the thrust rule is off in a baseline
- **Vibration's watch and ceiling:** the watch stops a dwell when an axis's 50 ms level runs over 100 % above its median, and at least 1 g above it, for 0.5 s; the ceiling stops the motor wherever it turns at 11 g RMS over 0.5 s on any axis (the experiment's own, config.json's `vibration`)
- **Room's temperature:** the SHT45's plus -3 °C (`calibration.room_temperature_offset_c` in config.json): points.csv's room temperature and humidity are the room's, as the board corrected them
- **Room's floor:** top 56.0, plane 55.8, bottom 58.3 dB(A), the energy mean of the two silences
- **Air:** ρ 1.1744 to 1.1770 kg/m³ over the run (CIPM-2007), from 1015.36 to 1015.40 hPa, 25.40 to 26.00 °C and 55.9 to 58.2 % over its 30 windows: from the BMP280's pressure as read -- its offset, `calibration.room_pressure_offset_pa`, is 0 Pa, not yet set against a weather station (bring-up, "The room's air") -- and the room's temperature and humidity, the SHT45's plus -3 °C
- **kv measured:** `3,209 RPM/V, over the upper 13 of its 25 settled points; it ran with 2,900 (nominal), +10.7 %`

**The run:** 25 of the 25 dwells recorded settled, of 25 planned; the top reached 20,001 RPM, 0.5 g, 3.1 W; the climb ended: its planned top, 20,000 RPM. No speed was measured settled on both legs, so a leg's offset cannot be told from the speed's own effect: each point is one leg's.

### The board's numbers

✓ **Trusted.** All 600 numbers of points.csv the files can give agree with them: means within 0.01 % or 0.001 of their unit, levels within 0.01 dB of the files as it read them, one bit late; the telemetry means of 30 of 30 windows worked out.

**The zero:** points.csv's thrust, idle draw and wake agree reckoned against the last zero before each window, as the board writes them; against the zero line, 32 of the 86 would disagree.

32 cells are empty in points.csv and in the files alike, a part that was missing: consistent, and not counted as numbers compared. The room's air and the watch's columns are in no other file, so are never checked.

### The board's report

✓ **results.json agrees.** All 371 of its members compared agree with the analyzer's own working of the same points.csv, config.json, events.csv and files: counts, words and copied numbers equal, worked-out numbers within half a unit in the sixth significant digit it printed.

### Files

✓ 116 files; index.csv names every recording present and each one it names is there.

**Notes:**

* `config.json's id is 2026-12-22_2038_base080, its folder base_data`

telemetry.csv: 8721 lines over 436.0 s, 0 dropped. Microphone offsets: `none in config.json's calibration: 0 dB assumed`.

### Board health

The main board's own state, once a second, from health.csv: 436 rows over 436 s. The CPU's load is the share of each second its busier core spent outside its FreeRTOS idle task, each core's own beside it: core 0 runs the system's work, the Wi-Fi, the card, the web server and the display, and core 1 the measurement's, the DShot line, the sensors and the main loop; the chip's temperature is its own sensor's, the silicon's, above the board's.

✓ Nothing to flag: internal RAM stayed at 48 KB or more, the busier core under 90 % or there for a second at most, the chip at 70 °C or less.

**The board's health over the run.** Each value as read once a second, a long run's lines thinned to each stretch's least and greatest, core 0's load muted under core 1's, the internal RAM's least since boot muted under what was free; the flags' thresholds dotted; the silences and the legs shaded, from points.csv.

![The board's health over the run](charts/2026-12-22_2038_base080_232_board_health.svg)

| Value | Least | Greatest | Mean | Rows |
|---|---:|---:|---:|---:|
| CPU load, the busier core (%) | 32.2 | 56.2 | 50.5 | 436 |
| Core 0 load, the system's (%) | 2.0 | 48.6 | 9.8 | 436 |
| Core 1 load, the measurement's (%) | 32.2 | 56.2 | 50.5 | 436 |
| Internal RAM free (KB) | 143 | 155 | 148.5 | 436 |
| Internal RAM, least since boot (KB) | 141 | 151 | 141.5 | 436 |
| PSRAM free (KB) | 18340 | 18355 | 18354.8 | 436 |
| Chip temperature (°C) | 36.1 | 37.1 | 37.1 | 436 |

The internal RAM's lowest during the run, 141 KB, comes from the heaps' low-water marks, each internal heap's least since boot summed, which fell below every once-a-second read: a bound, as each heap's least may have come at another moment, so perhaps less than was ever free at once. A mark counts only where it fell during the run: before the boot's first row it may be the boot's own.

### Against speed

**Thrust against speed.** Thrust from the zero line, straight between the zeros either side of each dwell.

![Thrust against speed](charts/2026-12-22_2038_base080_233_thrust_against_speed.svg)

**Electrical power against speed.** The mean of V × I at the ESC, from the INA226's results in each window.

![Electrical power against speed](charts/2026-12-22_2038_base080_234_power_against_speed.svg)

**The top microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps.

![The top microphone's A-weighted level against speed](charts/2026-12-22_2038_base080_235_sound_top_against_speed.svg)

**The plane microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps.

![The plane microphone's A-weighted level against speed](charts/2026-12-22_2038_base080_236_sound_plane_against_speed.svg)

**The bottom microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps.

![The bottom microphone's A-weighted level against speed](charts/2026-12-22_2038_base080_237_sound_bottom_against_speed.svg)

### Loudness against thrust and power

Not drawn against thrust: a baseline makes no thrust, so its cell reads only its own noise.

**The A-weighted level against electrical power.** Each settled point's A-weighted level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its electrical power, the mean of V × I at the ESC, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis.

![The A-weighted level against electrical power](charts/2026-12-22_2038_base080_238_level_against_power.svg)

**The level above 18 kHz against speed.** Each settled point's level above 18 kHz, above most adults' hearing: unweighted, from 18 kHz to the file's Nyquist frequency, 24 kHz at 48,000 a second, from its Welch power, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response. Nothing above the Nyquist frequency is recorded.

![The level above 18 kHz against speed](charts/2026-12-22_2038_base080_239_above_18khz_against_speed.svg)

### Sound per frequency

Each settled point's one-third-octave bands (IEC 61260-1, base ten), A-weighted, the mean in dB of its dwells: each band's power its bins' density × the bin width, from the same Welch power as the spectra, a bin straddling a band's edge shared in proportion, each bin weighted by the A-weighting its window's dB(A) comes from, so that each window's bands add up, by energy, to its A-weighted level. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The levels are in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. A band with no power is drawn at the scale's floor, one without a value left blank. The unweighted bands are in point_bands.csv.

**The A-weighted one-third-octave bands.** 25 settled points, in speed order; a colour every 5 dB from 0 to 90 dB(A).

![The A-weighted one-third-octave bands](charts/2026-12-22_2038_base080_240_third_octave_map.svg)

### Spectra per point

Each settled point's spectra, a chart each in speed order: above, each microphone's spectrum, the mean in dB of its dwells', each 1/24-octave band the loudest of its 2.93 Hz bands (Welch's method, Hann windows of 16,384 samples at 48 kHz overlapping by half), as the noise across the run is, from 20 Hz to the Nyquist frequency, 24 kHz at 48,000 a second, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the region above 18 kHz, above most adults' hearing, shaded: the microphones are specified to 15 kHz, so a level there reads low, by an amount the part does not specify. The tones at the point's mean speed as dashed rules. Below, its one-third-octave bands, A-weighted, as steps, each microphone's dB(A), its dwells' mean, in the legend. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly.

<details>
<summary>Spectra per point: 25 charts</summary>

**The point of 2200 RPM.** 2,200 RPM measured, 1 dwell.

![The point of 2200 RPM](charts/2026-12-22_2038_base080_241_point_spectrum.svg)

**The point of 2750 RPM.** 2,750 RPM measured, 1 dwell.

![The point of 2750 RPM](charts/2026-12-22_2038_base080_242_point_spectrum.svg)

**The point of 3700 RPM.** 3,699 RPM measured, 1 dwell.

![The point of 3700 RPM](charts/2026-12-22_2038_base080_243_point_spectrum.svg)

**The point of 4250 RPM.** 4,250 RPM measured, 1 dwell.

![The point of 4250 RPM](charts/2026-12-22_2038_base080_244_point_spectrum.svg)

**The point of 5200 RPM.** 5,199 RPM measured, 1 dwell.

![The point of 5200 RPM](charts/2026-12-22_2038_base080_245_point_spectrum.svg)

**The point of 5750 RPM.** 5,750 RPM measured, 1 dwell.

![The point of 5750 RPM](charts/2026-12-22_2038_base080_246_point_spectrum.svg)

**The point of 6700 RPM.** 6,700 RPM measured, 1 dwell.

![The point of 6700 RPM](charts/2026-12-22_2038_base080_247_point_spectrum.svg)

**The point of 7250 RPM.** 7,250 RPM measured, 1 dwell.

![The point of 7250 RPM](charts/2026-12-22_2038_base080_248_point_spectrum.svg)

**The point of 8200 RPM.** 8,199 RPM measured, 1 dwell.

![The point of 8200 RPM](charts/2026-12-22_2038_base080_249_point_spectrum.svg)

**The point of 8750 RPM.** 8,749 RPM measured, 1 dwell.

![The point of 8750 RPM](charts/2026-12-22_2038_base080_250_point_spectrum.svg)

**The point of 9700 RPM.** 9,699 RPM measured, 1 dwell.

![The point of 9700 RPM](charts/2026-12-22_2038_base080_251_point_spectrum.svg)

**The point of 10250 RPM.** 10,250 RPM measured, 1 dwell.

![The point of 10250 RPM](charts/2026-12-22_2038_base080_252_point_spectrum.svg)

**The point of 11200 RPM.** 11,199 RPM measured, 1 dwell.

![The point of 11200 RPM](charts/2026-12-22_2038_base080_253_point_spectrum.svg)

**The point of 11750 RPM.** 11,750 RPM measured, 1 dwell.

![The point of 11750 RPM](charts/2026-12-22_2038_base080_254_point_spectrum.svg)

**The point of 12700 RPM.** 12,699 RPM measured, 1 dwell.

![The point of 12700 RPM](charts/2026-12-22_2038_base080_255_point_spectrum.svg)

**The point of 13250 RPM.** 13,250 RPM measured, 1 dwell.

![The point of 13250 RPM](charts/2026-12-22_2038_base080_256_point_spectrum.svg)

**The point of 14200 RPM.** 14,201 RPM measured, 1 dwell.

![The point of 14200 RPM](charts/2026-12-22_2038_base080_257_point_spectrum.svg)

**The point of 14750 RPM.** 14,749 RPM measured, 1 dwell.

![The point of 14750 RPM](charts/2026-12-22_2038_base080_258_point_spectrum.svg)

**The point of 15700 RPM.** 15,701 RPM measured, 1 dwell.

![The point of 15700 RPM](charts/2026-12-22_2038_base080_259_point_spectrum.svg)

**The point of 16250 RPM.** 16,250 RPM measured, 1 dwell.

![The point of 16250 RPM](charts/2026-12-22_2038_base080_260_point_spectrum.svg)

**The point of 17200 RPM.** 17,199 RPM measured, 1 dwell.

![The point of 17200 RPM](charts/2026-12-22_2038_base080_261_point_spectrum.svg)

**The point of 17750 RPM.** 17,750 RPM measured, 1 dwell.

![The point of 17750 RPM](charts/2026-12-22_2038_base080_262_point_spectrum.svg)

**The point of 18700 RPM.** 18,701 RPM measured, 1 dwell.

![The point of 18700 RPM](charts/2026-12-22_2038_base080_263_point_spectrum.svg)

**The point of 19250 RPM.** 19,249 RPM measured, 1 dwell.

![The point of 19250 RPM](charts/2026-12-22_2038_base080_264_point_spectrum.svg)

**The point of 20000 RPM.** 20,001 RPM measured, 1 dwell.

![The point of 20000 RPM](charts/2026-12-22_2038_base080_265_point_spectrum.svg)

</details>

### The loudest point

The settled dwell with the greatest A-weighted level at any microphone, each level as the charts take it: its loads, its levels, its spectra and its tones.

- **Dwell:** `sweep 1, down leg, point 7 (10250 RPM)`, 10,250 RPM measured
- **Loads:** thrust 0.4 g; electrical power 1.6 W; 1.4 W less the ESC's idle draw; 0.28 g/W less idle
- **Levels:** top 79.6 dB(A), 88.8 dB unweighted; plane 84.5 dB(A), 93.7 dB unweighted; bottom 85.9 dB(A), 95.0 dB unweighted; the loudest at the bottom microphone

**Notes:**

* `a baseline has no propeller: the shaft's orders alone, no blade-passing tone`

**The loudest point's spectrum.** Welch's method over the whole recording, Hann windows of 16,384 samples at 48 kHz, as long at another rate, overlapping by half: the level in each band of 2.93 Hz, a tone at its own level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The tones from the measured speed, 10,250 RPM, as dashed rules.

![The loudest point's spectrum](charts/2026-12-22_2038_base080_266_loudest_spectrum.svg)

Each tone's level, the greatest band within 2 % of its frequency, and at least a band either side, at each microphone.

| Tone | Frequency (Hz) | top (dB) | plane (dB) | bottom (dB) |
|---|---:|---:|---:|---:|
| shaft | 170.8 | 47.9 | 57.1 | 65.7 |
| 2×shaft | 341.7 | 39.9 | 42.0 | 46.6 |
| 3×shaft | 512.5 | 43.9 | 52.8 | 53.7 |
| 4×shaft | 683.4 | 38.1 | 46.3 | 44.2 |
| 5×shaft | 854.2 | 31.1 | 35.7 | 35.1 |
| electrical | 1025.0 | 28.9 | 37.7 | 39.2 |

The strongest other peaks of the bottom microphone's spectrum, loudest first: each a band standing 6 dB or more above the floor around it, the median of the bands within a sixth of an octave either side, none within a listed tone's reach, and none within a louder peak's, as a tone spread by a wandering speed is one peak.

| Frequency (Hz) | Level (dB) | Against the shaft |
|---:|---:|---:|
| 120.1 | 66.9 | 0.70 × shaft |
| 6087.9 | 63.0 | 35.63 × shaft |
| 6257.8 | 59.3 | 36.63 × shaft |
| 5953.1 | 53.9 | 34.85 × shaft |
| 2042.0 | 51.9 | 11.95 × shaft |

### The noise across the run

Every recorded window in the order measured, 27 in all, one column each: the silence, each dwell, an unsettled or aborted one too, marked ×, and the silence after; a zero records nothing. The colour of each 1/24-octave band is the greatest of the bands of the window's spectrum that fall in it, from the same Hann windows as at the loudest point, 2.93 Hz each, so that the colours read on its spectrum's scale and a tone keeps its level at every frequency; broadband noise reads a dB or two above its level per band. One scale serves all the run's microphones, a colour every 5 dB from 5 dB, at or below its quietest band, to 80 dB, above its loudest, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); a band of zeros is drawn at the floor. Rules part the sweeps and, finer, the legs. On each dwell's column, short white marks at its shaft, BPF and 2×BPF from its measured speed, from the bottom up; the shaft's alone without blades.

**The top microphone's noise across the run.** 27 windows.

![The top microphone's noise across the run](charts/2026-12-22_2038_base080_267_noise_map_top.svg)

**The plane microphone's noise across the run.** 27 windows.

![The plane microphone's noise across the run](charts/2026-12-22_2038_base080_268_noise_map_plane.svg)

**The bottom microphone's noise across the run.** 27 windows.

![The bottom microphone's noise across the run](charts/2026-12-22_2038_base080_269_noise_map_bottom.svg)

### The wake

The wake is the SDP810's mean at the mouth -- the P+ barb's open end, facing up into the wake -- less its zero line, straight between the zeros either side of each dwell, × 966 ÷ p for the window's pressure p in hPa: Sensirion calibrates the part at 966 hPa, so in a room at p hPa it reads p ÷ 966 of the true pressure (protocol.md, "Analysis"), here × 0.9514.

A baseline's wake is the motor's own, no propeller turning: it reads zero throughout, within ±0.5 Pa of its zero line at every dwell, as it should -- the probe in place and the probe lifted out read alike.

**The wake against speed.** Each dwell's wake, its legs and sweeps as the speed charts draw them, an unsettled dwell too.

![The wake against speed](charts/2026-12-22_2038_base080_270_wake_against_speed.svg)

**Each settled point**, the mean of its settled dwells over its legs and sweeps: the wake less its zero line, the correction at the point's pressure, the wake corrected, and the standard deviation of telemetry's 50 ms lines in each dwell, as read -- the wake's unsteadiness slower than about 10 Hz, the blades' passing averaged out by the lines; the room's pressure and the air's density.

<details>
<summary>The wake at each settled point: 25 rows</summary>

| Target (RPM) | Speed (RPM) | Less zero (Pa) | × 966 ÷ p | Wake (Pa) | Deviation as read (Pa) | Pressure (hPa) | Density (kg/m³) |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | 0.000 | 0.9514 | 0.000 | 0.005 | 1015.39 | 1.1768 |
| 2750 | 2750 | 0.001 | 0.9514 | 0.001 | 0.006 | 1015.38 | 1.1746 |
| 3700 | 3699 | -0.004 | 0.9514 | -0.004 | 0.006 | 1015.39 | 1.1766 |
| 4250 | 4250 | -0.006 | 0.9514 | -0.005 | 0.011 | 1015.37 | 1.1744 |
| 5200 | 5199 | 0.005 | 0.9514 | 0.005 | 0.017 | 1015.39 | 1.1764 |
| 5750 | 5750 | 0.016 | 0.9514 | 0.015 | 0.017 | 1015.36 | 1.1744 |
| 6700 | 6700 | 0.024 | 0.9514 | 0.023 | 0.017 | 1015.40 | 1.1761 |
| 7250 | 7250 | 0.027 | 0.9514 | 0.026 | 0.018 | 1015.38 | 1.1744 |
| 8200 | 8199 | 0.035 | 0.9514 | 0.033 | 0.022 | 1015.38 | 1.1760 |
| 8750 | 8749 | 0.033 | 0.9514 | 0.031 | 0.025 | 1015.37 | 1.1744 |
| 9700 | 9699 | 0.024 | 0.9514 | 0.023 | 0.029 | 1015.39 | 1.1760 |
| 10250 | 10250 | 0.022 | 0.9514 | 0.021 | 0.032 | 1015.38 | 1.1745 |
| 11200 | 11199 | 0.012 | 0.9514 | 0.012 | 0.036 | 1015.38 | 1.1759 |
| 11750 | 11750 | 0.006 | 0.9514 | 0.006 | 0.038 | 1015.38 | 1.1746 |
| 12700 | 12699 | -0.001 | 0.9514 | -0.001 | 0.039 | 1015.38 | 1.1759 |
| 13250 | 13250 | -0.010 | 0.9514 | -0.009 | 0.041 | 1015.38 | 1.1746 |
| 14200 | 14201 | -0.010 | 0.9514 | -0.010 | 0.042 | 1015.39 | 1.1759 |
| 14750 | 14749 | -0.008 | 0.9514 | -0.008 | 0.045 | 1015.38 | 1.1749 |
| 15700 | 15701 | -0.003 | 0.9514 | -0.003 | 0.050 | 1015.39 | 1.1758 |
| 16250 | 16250 | -0.011 | 0.9514 | -0.010 | 0.054 | 1015.38 | 1.1750 |
| 17200 | 17199 | 0.071 | 0.9514 | 0.068 | 0.054 | 1015.39 | 1.1757 |
| 17750 | 17750 | 0.076 | 0.9514 | 0.072 | 0.057 | 1015.39 | 1.1751 |
| 18700 | 18701 | 0.076 | 0.9514 | 0.072 | 0.063 | 1015.38 | 1.1755 |
| 19250 | 19249 | 0.097 | 0.9514 | 0.092 | 0.069 | 1015.38 | 1.1751 |
| 20000 | 20001 | 0.111 | 0.9514 | 0.106 | 0.064 | 1015.39 | 1.1755 |

</details>

### Vibration

Each dwell's vibration, each axis's RMS less its mean in mg, in the stand's axes as the board wrote them: points.csv's, the analyzer's own from the dwell's file under vibration/ where it read one. It is the stand's safety view: a print that cracks or a seat that loosens shakes here first. A dwell some of whose samples sit at the sensor's rail, ±16 g, its full scale, was clipped there, so its RMS reads low: a lower bound, marked with an open triangle in the charts and ≥ in the table, with the share of its samples at the rail, counted on each axis in its file; where the analyzer read no file for it, the board's `vibration_full_scale` warning inside its window marks all three of its axes so, as the warning names no axis and counts no sample, its share then "warned". The largest: y 2,425 mg at 14,201 RPM, `sweep 1, up leg, point 9 (14200 RPM)`. No dwell reached the rail.

The run's watch and ceiling: the watch stops a dwell when an axis's 50 ms level runs over 100 % above its median, and at least 1 g above it, for 0.5 s; the ceiling stops the motor wherever it turns at 11 g RMS over 0.5 s on any axis (the experiment's own, config.json's `vibration`). The ceiling acts on 0.5 s and a dwell's level is its whole window's, so a dwell under the ceiling may have held 0.5 s above it, which would have stopped it: the table gives each dwell's highest axis as a whole % of the ceiling, marked near at 90 % or more. The watch's column is its largest excursion in the dwell as a share of its band, points.csv's, 1 at the band's edge, where the rule fires once held.

**The vibration against speed.** Each axis's RMS in mg against the speed, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound.

![The vibration against speed](charts/2026-12-22_2038_base080_271_vibration_against_speed.svg)

Each dwell's vibration, the ones that did not settle too: each axis's RMS in mg, ≥ where it is a lower bound, and each such axis's share of its samples at the rail, in %; the highest axis against the ceiling, and the watch's largest excursion as a share of its band.

<details>
<summary>The vibration of each dwell: 25 rows</summary>

| Point | Speed (RPM) | Thrust (g) | x (mg) | y (mg) | z (mg) | At the rail (%) | Highest, % of the ceiling | Watch (share) | Flags |
|---|---:|---:|---:|---:|---:|---|---|---:|---|
| `sweep 1, up leg, point 1 (2200 RPM)` | 2200 | 0.9 (0.5 to 0.9) | 282 | 169 | 45 | – | 3 % (x) | 0.031 |  |
| `sweep 1, up leg, point 2 (3700 RPM)` | 3699 | 0.8 (0.5 to 0.9) | 205 | 120 | 54 | – | 2 % (x) | 0.034 |  |
| `sweep 1, up leg, point 3 (5200 RPM)` | 5199 | 0.8 (0.5 to 0.9) | 94 | 212 | 148 | – | 2 % (y) | 0.080 |  |
| `sweep 1, up leg, point 4 (6700 RPM)` | 6700 | 0.8 (0.5 to 0.9) | 94 | 214 | 128 | – | 2 % (y) | 0.032 |  |
| `sweep 1, up leg, point 5 (8200 RPM)` | 8199 | 0.8 (0.5 to 0.9) | 124 | 323 | 178 | – | 3 % (y) | 0.037 |  |
| `sweep 1, up leg, point 6 (9700 RPM)` | 9699 | 0.5 (0.3 to 0.6) | 376 | 588 | 350 | – | 5 % (y) | 0.034 |  |
| `sweep 1, up leg, point 7 (11200 RPM)` | 11199 | 0.5 (0.3 to 0.7) | 573 | 1,032 | 425 | – | 9 % (y) | 0.085 |  |
| `sweep 1, up leg, point 8 (12700 RPM)` | 12699 | 0.5 (0.4 to 0.7) | 612 | 1,458 | 439 | – | 13 % (y) | 0.070 |  |
| `sweep 1, up leg, point 9 (14200 RPM)` | 14201 | 0.7 (0.5 to 0.9) | 514 | 2,425 | 541 | – | 22 % (y) | 0.074 |  |
| `sweep 1, up leg, point 10 (15700 RPM)` | 15701 | 0.6 (0.5 to 0.8) | 544 | 1,885 | 504 | – | 17 % (y) | 0.081 |  |
| `sweep 1, up leg, point 11 (17200 RPM)` | 17199 | 0.6 (0.5 to 0.8) | 692 | 1,351 | 464 | – | 12 % (y) | 0.086 |  |
| `sweep 1, up leg, point 12 (18700 RPM)` | 18701 | 0.5 (0.4 to 0.8) | 667 | 1,091 | 459 | – | 10 % (y) | 0.101 |  |
| `sweep 1, up leg, point 13 (20000 RPM)` | 20001 | 0.5 (0.5 to 0.8) | 553 | 970 | 464 | – | 9 % (y) | 0.082 |  |
| `sweep 1, down leg, point 1 (19250 RPM)` | 19249 | 0.49 | 527 | 964 | 450 | – | 9 % (y) | 0.084 |  |
| `sweep 1, down leg, point 2 (17750 RPM)` | 17750 | 0.49 | 548 | 1,182 | 452 | – | 11 % (y) | 0.099 |  |
| `sweep 1, down leg, point 3 (16250 RPM)` | 16250 | 0.52 | 502 | 1,580 | 484 | – | 14 % (y) | 0.062 |  |
| `sweep 1, down leg, point 4 (14750 RPM)` | 14749 | 0.53 | 467 | 2,178 | 531 | – | 20 % (y) | 0.091 |  |
| `sweep 1, down leg, point 5 (13250 RPM)` | 13250 | 0.53 | 534 | 1,772 | 478 | – | 16 % (y) | 0.060 |  |
| `sweep 1, down leg, point 6 (11750 RPM)` | 11750 | 0.46 | 549 | 1,171 | 424 | – | 11 % (y) | 0.073 |  |
| `sweep 1, down leg, point 7 (10250 RPM)` | 10250 | 0.40 | 539 | 824 | 429 | – | 7 % (y) | 0.072 |  |
| `sweep 1, down leg, point 8 (8750 RPM)` | 8749 | 0.43 | 212 | 462 | 279 | – | 4 % (y) | 0.092 |  |
| `sweep 1, down leg, point 9 (7250 RPM)` | 7250 | 0.50 | 102 | 243 | 155 | – | 2 % (y) | 0.043 |  |
| `sweep 1, down leg, point 10 (5750 RPM)` | 5750 | 0.49 | 96 | 211 | 184 | – | 2 % (y) | 0.074 |  |
| `sweep 1, down leg, point 11 (4250 RPM)` | 4250 | 0.48 | 139 | 238 | 74 | – | 2 % (y) | 0.034 |  |
| `sweep 1, down leg, point 12 (2750 RPM)` | 2750 | 0.48 | 381 | 116 | 45 | – | 3 % (x) | 0.016 |  |

</details>

### The dwells and the silences

The analyzer's values, from telemetry.csv and the WAV files; a dry run's speed is points.csv's, simulated. Thrust and the power less the ESC's idle draw from the zero line, and g/W the one over the other, where that power is above zero; the wake from the zero line × 966 ÷ p, a dwell's alone. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

| Point | Speed (RPM) | Thrust (g) | Power (W) | Less idle (W) | Current (A) | Supply (V) | g/W less idle | top dB(A) | plane dB(A) | bottom dB(A) | Wake (Pa) | ESC (°C) | Flags | Check |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `the silence` | – | – | 0.209 | – | 0.0233 | 8.9639 | – | 55.12 | 55.23 | 57.84 | – | – |  | ✓ |
| `sweep 1, up leg, point 1 (2200 RPM)` | 2200.4 | 0.9 (0.5 to 0.9) | 0.519 | 0.308 | 0.0580 | 8.9569 | 2.913 | 65.17 | 74.86 | 66.31 | 0.000 | 34.1 |  | ✓ |
| `sweep 1, up leg, point 2 (3700 RPM)` | 3699.1 | 0.8 (0.5 to 0.9) | 0.717 | 0.506 | 0.0800 | 8.9527 | 1.665 | 74.15 | 78.55 | 75.30 | -0.004 | 34.1 |  | ✓ |
| `sweep 1, up leg, point 3 (5200 RPM)` | 5199.4 | 0.8 (0.5 to 0.9) | 0.935 | 0.724 | 0.1045 | 8.9486 | 1.117 | 78.25 | 82.20 | 76.62 | 0.005 | 34.3 |  | ✓ |
| `sweep 1, up leg, point 4 (6700 RPM)` | 6699.5 | 0.8 (0.5 to 0.9) | 1.194 | 0.984 | 0.1335 | 8.9437 | 0.792 | 81.60 | 84.15 | 82.45 | 0.023 | 34.4 |  | ✓ |
| `sweep 1, up leg, point 5 (8200 RPM)` | 8198.5 | 0.8 (0.5 to 0.9) | 1.447 | 1.237 | 0.1619 | 8.9392 | 0.619 | 76.58 | 80.33 | 80.11 | 0.033 | 34.8 |  | ✓ |
| `sweep 1, up leg, point 6 (9700 RPM)` | 9699.2 | 0.5 (0.3 to 0.6) | 1.685 | 1.475 | 0.1886 | 8.9332 | 0.341 | 75.55 | 81.86 | 82.29 | 0.023 | 35.0 |  | ✓ |
| `sweep 1, up leg, point 7 (11200 RPM)` | 11199.1 | 0.5 (0.3 to 0.7) | 1.975 | 1.766 | 0.2212 | 8.9282 | 0.279 | 78.61 | 79.91 | 81.88 | 0.012 | 35.3 |  | ✓ |
| `sweep 1, up leg, point 8 (12700 RPM)` | 12699.3 | 0.5 (0.4 to 0.7) | 2.215 | 2.006 | 0.2483 | 8.9227 | 0.269 | 80.91 | 82.71 | 81.39 | -0.001 | 35.4 |  | ✓ |
| `sweep 1, up leg, point 9 (14200 RPM)` | 14201.1 | 0.7 (0.5 to 0.9) | 2.438 | 2.229 | 0.2733 | 8.9196 | 0.301 | 77.55 | 78.70 | 78.13 | -0.010 | 35.7 |  | ✓ |
| `sweep 1, up leg, point 10 (15700 RPM)` | 15701.2 | 0.6 (0.5 to 0.8) | 2.639 | 2.431 | 0.2960 | 8.9154 | 0.246 | 71.83 | 77.85 | 75.82 | -0.003 | 36.1 |  | ✓ |
| `sweep 1, up leg, point 11 (17200 RPM)` | 17199.4 | 0.6 (0.5 to 0.8) | 2.813 | 2.605 | 0.3157 | 8.9117 | 0.212 | 82.36 | 84.51 | 82.90 | 0.068 | 36.1 |  | ✓ |
| `sweep 1, up leg, point 12 (18700 RPM)` | 18700.6 | 0.5 (0.4 to 0.8) | 2.978 | 2.769 | 0.3342 | 8.9098 | 0.189 | 73.63 | 74.77 | 76.24 | 0.072 | 36.4 |  | ✓ |
| `sweep 1, up leg, point 13 (20000 RPM)` | 20000.9 | 0.5 (0.5 to 0.8) | 3.094 | 2.886 | 0.3474 | 8.9073 | 0.181 | 69.71 | 70.42 | 72.74 | 0.106 | 36.4 |  | ✓ |
| `sweep 1, down leg, point 1 (19250 RPM)` | 19248.9 | 0.487 | 2.932 | 2.724 | 0.3291 | 8.9085 | 0.179 | 68.74 | 71.93 | 73.14 | 0.092 | 36.5 |  | ✓ |
| `sweep 1, down leg, point 2 (17750 RPM)` | 17749.7 | 0.492 | 2.719 | 2.511 | 0.3050 | 8.9131 | 0.196 | 75.47 | 83.12 | 81.40 | 0.072 | 36.6 |  | ✓ |
| `sweep 1, down leg, point 3 (16250 RPM)` | 16250.4 | 0.518 | 2.519 | 2.311 | 0.2825 | 8.9175 | 0.224 | 68.91 | 80.87 | 76.20 | -0.010 | 36.5 |  | ✓ |
| `sweep 1, down leg, point 4 (14750 RPM)` | 14748.8 | 0.535 | 2.299 | 2.091 | 0.2577 | 8.9214 | 0.256 | 78.44 | 80.08 | 77.69 | -0.008 | 36.5 |  | ✓ |
| `sweep 1, down leg, point 5 (13250 RPM)` | 13249.5 | 0.532 | 2.075 | 1.866 | 0.2324 | 8.9265 | 0.285 | 80.58 | 82.17 | 84.78 | -0.009 | 36.7 |  | ✓ |
| `sweep 1, down leg, point 6 (11750 RPM)` | 11749.9 | 0.460 | 1.862 | 1.654 | 0.2085 | 8.9299 | 0.278 | 84.27 | 85.47 | 84.51 | 0.006 | 36.6 |  | ✓ |
| `sweep 1, down leg, point 7 (10250 RPM)` | 10250.5 | 0.402 | 1.630 | 1.421 | 0.1824 | 8.9348 | 0.283 | 79.65 | 84.55 | 85.90 | 0.021 | 36.8 |  | ✓ |
| `sweep 1, down leg, point 8 (8750 RPM)` | 8749.5 | 0.435 | 1.409 | 1.200 | 0.1576 | 8.9393 | 0.362 | 71.04 | 81.03 | 77.44 | 0.031 | 36.7 |  | ✓ |
| `sweep 1, down leg, point 9 (7250 RPM)` | 7249.8 | 0.498 | 1.201 | 0.992 | 0.1343 | 8.9431 | 0.502 | 80.55 | 84.11 | 83.90 | 0.026 | 36.4 |  | ✓ |
| `sweep 1, down leg, point 10 (5750 RPM)` | 5750.0 | 0.494 | 0.979 | 0.770 | 0.1094 | 8.9479 | 0.641 | 74.56 | 77.87 | 76.74 | 0.015 | 36.4 |  | ✓ |
| `sweep 1, down leg, point 11 (4250 RPM)` | 4250.3 | 0.483 | 0.751 | 0.542 | 0.0839 | 8.9531 | 0.891 | 72.08 | 75.06 | 74.43 | -0.005 | 36.2 |  | ✓ |
| `sweep 1, down leg, point 12 (2750 RPM)` | 2749.8 | 0.484 | 0.553 | 0.344 | 0.0617 | 8.9559 | 1.408 | 64.03 | 67.60 | 67.30 | 0.001 | 36.1 |  | ✓ |
| `the silence after` | – | 0.028 | 0.205 | – | 0.0229 | 8.9631 | – | 56.66 | 56.30 | 58.69 | – | – |  | ✓ |

### The room

Each microphone's A-weighted level in the silence before the sweeps and in the silence after them, from the WAV files, less the position's offset; the floor is their energy mean, or one silence's level alone, and more than 3 dB between them is a change.

| Microphone | The silence dB(A) | The silence after dB(A) | Change (dB) | Floor dB(A) | Changed |
|---|---:|---:|---:|---:|---|
| top | 55.12 | 56.66 | +1.54 | 55.96 | no |
| plane | 55.23 | 56.30 | +1.07 | 55.80 | no |
| bottom | 57.84 | 58.69 | +0.86 | 58.29 | no |

### The room's air

Each room sensor's reading made the room's by the board over the run, beside the room's, which the experiments take: its own plus the offset config.json says it used -- `calibration.room_temperature_offset_c` the SHT45's, `calibration.bmp280_temperature_offset_c` the BMP280's, `calibration.aht20_temperature_offset_c` the AHT20's -- each the mean, and the range, of its windows' means in points.csv, as the board wrote them: nothing is added here. Above the room's, the part's made the room's less the room's, the mean over the windows that have both and whose room's temperature another part gave, the BMP280 never set against itself: near 0 where its offset agrees with the room's part's, the SHT45's while it answers, and the part's own warmth where its offset is still 0. Of its 30 windows, the room's temperature was the SHT45's in 30.

| Sensor | Its own (°C) | Its offset (°C) | Made the room's (°C) | Its range (°C) | Above the room's (°C) | Humidity made the room's (%) | Above the room's (%) | Windows |
|---|---:|---|---:|---|---:|---:|---:|---:|
| Room, as the experiments take it | – | – | 25.75 | 25.40 to 26.00 | – | 57.38 | – | 30 |
| SHT45 | 28.75 | -3 | 25.75 | 25.40 to 26.00 | 0.00 | 57.38 | 0.00 | 30 |
| BMP280 | 28.55 | -3 | 25.55 | 25.46 to 25.71 | -0.20 | – | – | 30 |
| AHT20 | 28.29 | 0 | 28.29 | 28.19 to 28.45 | 2.54 | 56.35 | -1.03 | 30 |

Each reads the air where it stands: the BMP280 and the AHT20 share one module under the display's stand, the SHT45 stands in its slot beside the perfboard, and the electronics warm each differently, so the three differ and none is the room's. Each part's own accuracy adds a little, typically ±0.1 °C and ±1 % for the SHT45, ±0.3 °C and ±2 % for the AHT20, and ±0.5 °C at 25 °C for the BMP280, whose temperature is its die's, kept to compensate its pressure (their datasheets). A relative humidity belongs to its own part's temperature: the board moves each part's to its own temperature made the room's, so the AHT20's agrees with the room's, the SHT45's, only where its offset brings its temperature to the room's. A reference thermometer in the room set against each part's own gives each offset again, three subtractions from one reading (bring-up, "The room's air").

Each window's air, the means of the BMP280's reads and of the room's temperature and humidity, the SHT45's plus -3 °C, inside it, the pressure with the BMP280's offset from a weather station (`calibration.room_pressure_offset_pa`), and the air's density from them by CIPM-2007 (Picard and others); an input that is missing is replaced alone, standard pressure for the BMP280's, config.json's temperature for the SHT45's and the BMP280's, and 50 % humidity, as the last column says.

| Window | Pressure (hPa) | Temperature (°C) | Humidity (%) | Density (kg/m³) | From |
|---|---:|---:|---:|---:|---|
| `the silence` | 1015.40 | 25.41 | 57.62 | 1.1769 | measured |
| `sweep 1, the zero before` | 1015.39 | 25.40 | 57.66 | 1.1770 | measured |
| `sweep 1, up leg, point 1 (2200 RPM)` | 1015.39 | 25.44 | 57.68 | 1.1768 | measured |
| `sweep 1, up leg, point 2 (3700 RPM)` | 1015.39 | 25.49 | 57.57 | 1.1766 | measured |
| `sweep 1, up leg, point 3 (5200 RPM)` | 1015.39 | 25.53 | 57.60 | 1.1764 | measured |
| `sweep 1, up leg, point 4 (6700 RPM)` | 1015.40 | 25.59 | 58.01 | 1.1761 | measured |
| `sweep 1, up leg, point 5 (8200 RPM)` | 1015.38 | 25.61 | 57.68 | 1.1760 | measured |
| `sweep 1, up leg, point 6 (9700 RPM)` | 1015.39 | 25.63 | 57.66 | 1.1760 | measured |
| `sweep 1, up leg, point 7 (11200 RPM)` | 1015.38 | 25.64 | 57.54 | 1.1759 | measured |
| `sweep 1, up leg, point 8 (12700 RPM)` | 1015.38 | 25.63 | 57.61 | 1.1759 | measured |
| `sweep 1, up leg, point 9 (14200 RPM)` | 1015.39 | 25.65 | 57.66 | 1.1759 | measured |
| `sweep 1, up leg, point 10 (15700 RPM)` | 1015.39 | 25.67 | 57.70 | 1.1758 | measured |
| `sweep 1, up leg, point 11 (17200 RPM)` | 1015.39 | 25.69 | 57.63 | 1.1757 | measured |
| `sweep 1, up leg, point 12 (18700 RPM)` | 1015.38 | 25.72 | 57.63 | 1.1755 | measured |
| `sweep 1, up leg, point 13 (20000 RPM)` | 1015.39 | 25.73 | 57.59 | 1.1755 | measured |
| `sweep 1, the zero at the turn` | 1015.39 | 25.74 | 57.60 | 1.1755 | measured |
| `sweep 1, down leg, point 1 (19250 RPM)` | 1015.38 | 25.82 | 57.44 | 1.1751 | measured |
| `sweep 1, down leg, point 2 (17750 RPM)` | 1015.39 | 25.83 | 57.32 | 1.1751 | measured |
| `sweep 1, down leg, point 3 (16250 RPM)` | 1015.38 | 25.85 | 57.37 | 1.1750 | measured |
| `sweep 1, down leg, point 4 (14750 RPM)` | 1015.38 | 25.87 | 57.37 | 1.1749 | measured |
| `sweep 1, down leg, point 5 (13250 RPM)` | 1015.38 | 25.91 | 58.17 | 1.1746 | measured |
| `sweep 1, down leg, point 6 (11750 RPM)` | 1015.38 | 25.93 | 57.67 | 1.1746 | measured |
| `sweep 1, down leg, point 7 (10250 RPM)` | 1015.38 | 25.96 | 57.39 | 1.1745 | measured |
| `sweep 1, down leg, point 8 (8750 RPM)` | 1015.37 | 25.98 | 57.24 | 1.1744 | measured |
| `sweep 1, down leg, point 9 (7250 RPM)` | 1015.38 | 25.99 | 57.04 | 1.1744 | measured |
| `sweep 1, down leg, point 10 (5750 RPM)` | 1015.36 | 26.00 | 57.07 | 1.1744 | measured |
| `sweep 1, down leg, point 11 (4250 RPM)` | 1015.37 | 26.00 | 56.67 | 1.1744 | measured |
| `sweep 1, down leg, point 12 (2750 RPM)` | 1015.38 | 25.99 | 56.07 | 1.1746 | measured |
| `sweep 1, the zero after` | 1015.39 | 25.94 | 55.89 | 1.1748 | measured |
| `the silence after` | 1015.38 | 25.92 | 56.15 | 1.1749 | measured |

### The zeros

Each zero's cell mean, its drift since the zero before, the armed ESC's idle current and the wake's pressure at rest.

| Zero | Cell mean (counts) | Drift (g) | Idle current (A) | Wake (Pa) | Flags | Check |
|---|---:|---:|---:|---:|---|---|
| `sweep 1, the zero before` | -361059.4 | – | 0.0236 | -0.043 |  | ✓ |
| `sweep 1, the zero at the turn` | -354027.3 | 0.3737 | 0.0233 | -0.044 |  | ✓ |
| `sweep 1, the zero after` | -355109.1 | -0.0575 | 0.0234 | -0.044 | `zero_drift` | ✓ |

### Events

| Time | Kind | Client | Text |
|---|---|---|---|
| 20:38:10 | `reply` | `usb` | `check level=warning code=weighed_mass text=the weighed mass, -1.31 g, is under -0.5 g: a lead caught, or a stale calibration` |
| 20:38:11 | `event` |  | `event time_us=26226694 kind=start text=baseline base080: 1 sweep of 13 points up and 12 down, dwell 10 s` |
| 20:38:11 | `event` |  | `event time_us=26450440 kind=silence text=the silence, 10 s` |
| 20:38:21 | `event` |  | `event time_us=36926476 kind=sweep text=sweep 1 of 1` |
| 20:38:47 | `warning` |  | `warning time_us=62402773 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_up_01_top.wav took 553 ms to write` |
| 20:38:47 | `warning` |  | `warning time_us=63014690 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_up_01_bottom.wav took 607 ms to write` |
| 20:39:01 | `warning` |  | `warning time_us=76210424 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_up_02_plane.wav took 622 ms to write` |
| 20:39:01 | `warning` |  | `warning time_us=76775377 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_up_02_top.wav took 560 ms to write` |
| 20:39:02 | `warning` |  | `warning time_us=77398149 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_up_02_bottom.wav took 618 ms to write` |
| 20:40:38 | `warning` |  | `warning time_us=173958363 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_up_09_plane.wav took 542 ms to write` |
| 20:40:39 | `warning` |  | `warning time_us=174591204 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_up_09_top.wav took 628 ms to write` |
| 20:40:40 | `warning` |  | `warning time_us=175164655 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_up_09_bottom.wav took 569 ms to write` |
| 20:40:52 | `warning` |  | `warning time_us=187956335 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_up_10_plane.wav took 563 ms to write` |
| 20:40:53 | `warning` |  | `warning time_us=188466995 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_up_10_top.wav took 506 ms to write` |
| 20:41:33 | `event` |  | `event time_us=229057524 kind=turn text=sweep 1 of 1: the up leg ends at 20000 RPM` |
| 20:42:52 | `warning` |  | `warning time_us=308054759 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_down_03_bottom.wav took 529 ms to write` |
| 20:43:07 | `warning` |  | `warning time_us=322286165 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_down_04_plane.wav took 645 ms to write` |
| 20:43:07 | `warning` |  | `warning time_us=322859358 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_down_04_top.wav took 569 ms to write` |
| 20:43:08 | `warning` |  | `warning time_us=323510770 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_down_04_bottom.wav took 647 ms to write` |
| 20:43:21 | `warning` |  | `warning time_us=336899555 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_down_05_plane.wav took 549 ms to write` |
| 20:44:50 | `warning` |  | `warning time_us=426015931 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_down_11_bottom.wav took 633 ms to write` |
| 20:45:05 | `warning` |  | `warning time_us=440189241 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_down_12_plane.wav took 650 ms to write` |
| 20:45:05 | `warning` |  | `warning time_us=440780159 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_down_12_top.wav took 586 ms to write` |
| 20:45:06 | `warning` |  | `warning time_us=441437988 code=card_slow text=experiments/2026-12-22_2038_base080/audio/sweep1_down_12_bottom.wav took 653 ms to write` |
| 20:45:13 | `event` |  | `event time_us=448229639 kind=zero_drift text=sweep 1 of 1: the zeros are more than 0.1 g apart` |
| 20:45:16 | `event` |  | `event time_us=451466532 kind=silence text=the silence after the sweeps, 10 s` |
| 20:45:26 | `event` |  | `event time_us=461926464 kind=done text=done: 1 sweep; the room's floor, the energy mean of the two silences: top 62.0, plane 61.8, bottom 64.3 dB(A), the two within 3 dB of each other` |
| 20:45:28 | `event` |  | `event time_us=463244358 kind=report text=2026-12-22_2038_base080: results.json written, 25 dwells, in 171 ms; the card's thread kept 8804 bytes of its stack; begun with 155 KB of internal RAM free, 116 KB of it DMA-capable, 62 KB in one piece` |

---

The check: a mean agrees within 0.01 % or 0.001 of its unit near zero, widened by half the last digit points.csv printed; a level within 0.01 dB (`doc/analysis.md`, "The analyzer"). points.csv's thrust, idle draw and wake are held against the zero they agree with, as each experiment's section says: the last zero before each window (the engine's decision D2), as the board writes them, where both rules or neither agree, or the zero line, straight between the zeros either side; the charts draw the zero line. Levels through the board's A-weighting, its filter given the file's first half second, turned about a quadratic fitted to its first millisecond, as the history no file holds. A window is worked out only from its own boot's lines, all of them there; one that cannot be is named as not checked, and leaves the check partly done, never trusted. The board's results.json, where a folder holds one, is held to the analyzer's own functions fed the numbers points.csv printed: a number within half a unit in the sixth significant digit it printed. g/W is thrust over the power less the ESC's idle draw, both from the zero line. This first cut sets each settled point against its base at equal speed, thrust and electrical power, its levels, one-third-octave bands, level above 18 kHz and tones, with verdicts that join loudness and efficiency; it gives each settled point's spectra, the loudest point's spectra and tones against the base's dwell at equal speed and the noise across the run in 1/24-octave bands; it leaves out the 95 % intervals, the orders and the synchronous average, the cepstrum, the targets (`--thrust`, `--power`), the Pareto view, the backgrounds' corrections and the psychoacoustics of `doc/analysis.md`.
