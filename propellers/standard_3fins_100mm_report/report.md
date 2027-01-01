# Propeller analysis

propeller_prober's analyzer 0.21.0, a first cut, made 2026-12-31T19:11:18-05:00: 2 experiment(s) and 0 loose recording(s) from `propellers/standard_3fins_100mm_data`, `propellers/base_data`.

## The runs

Each run as the legends and tables below name it: its propeller and diameter, from config.json, its supply where the runs' differ, and its name; the mass the propeller was declared with and the stand's weighing of it; the supply's voltage kept at Start; its dwells settled of those recorded, and the dwells its sweep planned; the highest speed a dwell reached, with its thrust and power, "not settled" where that dwell did not; what ended each up leg's climb; and the operator's notes, as typed.

| Run | Experiment | Propeller | Diameter (mm) | Mass (g) | Weighed (g) | Blades | Material | Supply (V) | Firmware | Settled | Top reached | What ended the climb | Notes |
|---|---|---|---:|---:|---|---:|---|---:|---|---|---|---|---|
| `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` | [`2026-12-21_1901_std3f100`](#2026-12-21_1901_std3f100) | `standard_3fins_100mm` | 100 | 1.2 | 1.276 | 3 | `PLA` | 9.13 | `0.1.3671f96` | 12 of 13 (17 planned) | 10,787 RPM, 38.4 g, 22.6 W, not settled | the soft power limit reached at 11,200 RPM | – |
| `the motor alone, 9.0 V (base080)` | [`2026-12-22_2038_base080`](#2026-12-22_2038_base080) | none | – | – | nothing mounted: the cell read -1.312 g | – | – | 8.96 | `0.8.32d6d73` | 25 of 25 (25 planned) | 20,001 RPM, 0.5 g, 3.1 W | its planned top, 20,000 RPM | – |

## Experiments

| Experiment | Run | Kind | Dry run | State | The board's numbers | Its results.json | Files | The room | Base |
|---|---|---|---|---|---|---|---|---|---|
| [`2026-12-21_1901_std3f100`](#2026-12-21_1901_std3f100) | `standard_3fins_100mm, 100 mm, 9.1 V (std3f100)` | `propeller` | no | `done` | ✓ trusted | ✓ agrees | ✓ | changed: top -3.5 dB, plane -3.3 dB, bottom -3.1 dB | `the motor alone, 9.0 V (base080)`, `2026-12-22_2038_base080` (here) |
| [`2026-12-22_2038_base080`](#2026-12-22_2038_base080) | `the motor alone, 9.0 V (base080)` | `baseline` | no | `done` | ✓ trusted | ✓ agrees | ✓ | steady |  |

## The experiments together

Every experiment with levels that turned, named as the table of the runs names it, its settled points, each the mean of its dwells, joined in the order of their target speeds, in its series colour in the order of the experiments table, its up leg a solid line with filled marks and its down leg dashed with open ones, so that a leg's offset is not read as the speed's; a dwell that did not settle, unsettled or aborted, a × of its colour off both lines; a baseline a thin grey line, its down leg dashed, its points against thrust a column near 0 g, the cell's noise, as a baseline makes no thrust; the levels the microphones' energy mean over the top, plane and bottom microphones, which every one has.

**The A-weighted level against thrust.** 2 experiments, each settled point's A-weighted level the mean in dB of its dwells', each dwell's the energy mean of its levels at the top, plane and bottom microphones, in dB SPL less each position's offset, against its mean thrust from the zero line over the dwells that have both.

![The A-weighted level against thrust](charts/together_01_level_against_thrust.svg)

**The A-weighted level against electrical power.** 2 experiments, each settled point's A-weighted level the mean in dB of its dwells', each dwell's the energy mean of its levels at the top, plane and bottom microphones, in dB SPL less each position's offset, against its mean electrical power, V × I at the ESC, over the dwells that have both.

![The A-weighted level against electrical power](charts/together_02_level_against_power.svg)

**Thrust per watt against thrust.** 2 experiments, each settled point's thrust per watt, the zero line's thrust over its electrical power less the ESC's idle draw, the mean of its dwells', against its mean thrust from the zero line over the dwells that have both.

![Thrust per watt against thrust](charts/together_03_grams_per_watt_against_thrust.svg)

**The level above 18 kHz against thrust.** 2 experiments, each settled point's level above 18 kHz, above most adults' hearing, unweighted, from 18 kHz to the file's Nyquist frequency, the mean in dB of its dwells', each dwell's the energy mean of its levels at the top, plane and bottom microphones, in dB SPL less each position's offset, against its mean thrust from the zero line over the dwells that have both. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response.

![The level above 18 kHz against thrust](charts/together_04_above_18khz_against_thrust.svg)

**The wake.** The wake probe's reading at its mouth, less its zero line and × 966 ÷ p, of every experiment that turned with the probe in place: against speed and against thrust.

**The wake against speed.** 2 experiments, each settled point's wake, the mean of its dwells', against its measured speed; a baseline's the motor's own, drawn over the propellers' speeds alone.

![The wake against speed](charts/together_05_wake_against_speed.svg)

**The wake against thrust.** 2 experiments, each settled point's wake, the mean of its dwells', against its thrust from the zero line: at equal thrust, a higher wake is a ring more loaded; a baseline's column near 0 g, the cell's noise, as it makes no thrust.

![The wake against thrust](charts/together_06_wake_against_thrust.svg)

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

![Thrust against speed](charts/2026-12-21_1901_std3f100_07_thrust_against_speed.svg)

**Electrical power against speed.** The mean of V × I at the ESC, from the INA226's results in each window. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Electrical power against speed](charts/2026-12-21_1901_std3f100_08_power_against_speed.svg)

**The top microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The room changed by -3.5 dB between the silences at this microphone: the floor held at neither end. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The top microphone's A-weighted level against speed](charts/2026-12-21_1901_std3f100_09_sound_top_against_speed.svg)

**The plane microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The room changed by -3.3 dB between the silences at this microphone: the floor held at neither end. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The plane microphone's A-weighted level against speed](charts/2026-12-21_1901_std3f100_10_sound_plane_against_speed.svg)

**The bottom microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The room changed by -3.1 dB between the silences at this microphone: the floor held at neither end. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The bottom microphone's A-weighted level against speed](charts/2026-12-21_1901_std3f100_11_sound_bottom_against_speed.svg)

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

- At equal speed (2,200 to 10,448 RPM, 12 points): mixed on the microphones' mean, from -3.76 to +11.93 dB(A), +6.2 on average, 14.8 g more thrust (from +0.9 to +35.3 g) and 6.0 W more electrical power (from +0.1 to +18.6 W). With one sweep, there is no scatter to judge by. Above 18 kHz: mixed, from -5.13 to +4.60 dB, +1.5 on average.

**Notes:**

* `the base 2026-12-22_2038_base080 is a baseline, compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background`

Every verdict: each level along each axis, at each microphone and at their mean, over the points the base covers.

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

![The A-weighted level against thrust](charts/2026-12-21_1901_std3f100_12_level_against_thrust.svg)

**The A-weighted level against electrical power.** Each settled point's A-weighted level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its electrical power, the mean of V × I at the ESC, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against electrical power](charts/2026-12-21_1901_std3f100_13_level_against_power.svg)

**Thrust per watt against thrust.** Each settled point's thrust per watt, the zero line's thrust over its electrical power less the ESC's idle draw, against its thrust, the fair way to read it, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![Thrust per watt against thrust](charts/2026-12-21_1901_std3f100_14_grams_per_watt_against_thrust.svg)

**The level above 18 kHz against speed.** Each settled point's level above 18 kHz, above most adults' hearing: unweighted, from 18 kHz to the file's Nyquist frequency, 24 kHz at 48,000 a second, from its Welch power, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response. Nothing above the Nyquist frequency is recorded. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers.

![The level above 18 kHz against speed](charts/2026-12-21_1901_std3f100_15_above_18khz_against_speed.svg)

**The blade-passing tone against speed.** Each settled point's blade-passing tone, 3 × its dwells' measured speed ÷ 60, its level the greatest band within 2 % of it, and at least a band either side, per band of 2.93 Hz, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers, its tone at the same order of its own speed.

![The blade-passing tone against speed](charts/2026-12-21_1901_std3f100_16_bpf_against_speed.svg)

### Sound per frequency

Each settled point's one-third-octave bands (IEC 61260-1, base ten), A-weighted, the mean in dB of its dwells: each band's power its bins' density × the bin width, from the same Welch power as the spectra, a bin straddling a band's edge shared in proportion, each bin weighted by the A-weighting its window's dB(A) comes from, so that each window's bands add up, by energy, to its A-weighted level. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The levels are in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. A band with no power is drawn at the scale's floor, one without a value left blank. The unweighted bands are in point_bands.csv.

**The A-weighted one-third-octave bands.** 12 settled points, in speed order; a colour every 5 dB from 5 to 95 dB(A).

![The A-weighted one-third-octave bands](charts/2026-12-21_1901_std3f100_17_third_octave_map.svg)

**Each band against the base at equal speed.** Each band's delta, its A-weighted level less the base's, `2026-12-22_2038_base080`'s, at the point's speed, interpolated between the base's two settled points nearest in speed: red where this experiment is louder, blue where it is quieter, on a scale symmetric about 0 in steps of 5 dB, each centred on a multiple of it, to ±32.5 dB, which 90 % of the deltas lie within; a delta beyond it takes the end's colour; a cell with no base value, outside its range, hatched. An A-weighted delta equals the unweighted one only where the sound sits at the same frequencies on both sides: where a tone moves within its band, as tones do at equal thrust, the weighting's slope across the band moves the delta too, by up to the 3 to 6 dB it climbs across a band below 100 Hz. comparisons.csv holds both.

![Each band against the base at equal speed](charts/2026-12-21_1901_std3f100_18_band_deltas_at_equal_speed.svg)

### Spectra per point

Each settled point's spectra, a chart each in speed order: above, each microphone's spectrum, the mean in dB of its dwells', each 1/24-octave band the loudest of its 2.93 Hz bands (Welch's method, Hann windows of 16,384 samples at 48 kHz overlapping by half), as the noise across the run is, from 20 Hz to the Nyquist frequency, 24 kHz at 48,000 a second, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the region above 18 kHz, above most adults' hearing, shaded: the microphones are specified to 15 kHz, so a level there reads low, by an amount the part does not specify. The tones at the point's mean speed as dashed rules. Below, its one-third-octave bands, A-weighted, as steps, each microphone's dB(A), its dwells' mean, in the legend. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. Dotted, in each microphone's colour, the base's, `2026-12-22_2038_base080`'s, settled point nearest in speed within 5 %: a measured spectrum, not a blend of two, as the tones move with the speed.

<details>
<summary>Spectra per point: 12 charts</summary>

**The point of 2200 RPM.** 2,200 RPM measured, 1 dwell; dotted, the base's point of 2200 RPM, 2,200 RPM measured, +0.0 %.

![The point of 2200 RPM](charts/2026-12-21_1901_std3f100_19_point_spectrum.svg)

**The point of 2950 RPM.** 2,951 RPM measured, 1 dwell; the base has no settled point within 5 % of its speed, so it is not drawn.

![The point of 2950 RPM](charts/2026-12-21_1901_std3f100_20_point_spectrum.svg)

**The point of 3700 RPM.** 3,700 RPM measured, 1 dwell; dotted, the base's point of 3700 RPM, 3,699 RPM measured, -0.0 %.

![The point of 3700 RPM](charts/2026-12-21_1901_std3f100_21_point_spectrum.svg)

**The point of 4450 RPM.** 4,450 RPM measured, 1 dwell; dotted, the base's point of 4250 RPM, 4,250 RPM measured, -4.5 %.

![The point of 4450 RPM](charts/2026-12-21_1901_std3f100_22_point_spectrum.svg)

**The point of 5200 RPM.** 5,200 RPM measured, 1 dwell; dotted, the base's point of 5200 RPM, 5,199 RPM measured, -0.0 %.

![The point of 5200 RPM](charts/2026-12-21_1901_std3f100_23_point_spectrum.svg)

**The point of 5950 RPM.** 5,950 RPM measured, 1 dwell; dotted, the base's point of 5750 RPM, 5,750 RPM measured, -3.4 %.

![The point of 5950 RPM](charts/2026-12-21_1901_std3f100_24_point_spectrum.svg)

**The point of 6700 RPM.** 6,696 RPM measured, 1 dwell; dotted, the base's point of 6700 RPM, 6,700 RPM measured, +0.1 %.

![The point of 6700 RPM](charts/2026-12-21_1901_std3f100_25_point_spectrum.svg)

**The point of 7450 RPM.** 7,451 RPM measured, 1 dwell; dotted, the base's point of 7250 RPM, 7,250 RPM measured, -2.7 %.

![The point of 7450 RPM](charts/2026-12-21_1901_std3f100_26_point_spectrum.svg)

**The point of 8200 RPM.** 8,199 RPM measured, 1 dwell; dotted, the base's point of 8200 RPM, 8,199 RPM measured, -0.0 %.

![The point of 8200 RPM](charts/2026-12-21_1901_std3f100_27_point_spectrum.svg)

**The point of 8950 RPM.** 8,950 RPM measured, 1 dwell; dotted, the base's point of 8750 RPM, 8,749 RPM measured, -2.2 %.

![The point of 8950 RPM](charts/2026-12-21_1901_std3f100_28_point_spectrum.svg)

**The point of 9700 RPM.** 9,700 RPM measured, 1 dwell; dotted, the base's point of 9700 RPM, 9,699 RPM measured, -0.0 %.

![The point of 9700 RPM](charts/2026-12-21_1901_std3f100_29_point_spectrum.svg)

**The point of 10450 RPM.** 10,448 RPM measured, 1 dwell; dotted, the base's point of 10250 RPM, 10,250 RPM measured, -1.9 %.

![The point of 10450 RPM](charts/2026-12-21_1901_std3f100_30_point_spectrum.svg)

</details>

### The loudest point

The settled dwell with the greatest A-weighted level at any microphone, each level as the charts take it: its loads, its levels, its spectra and its tones, set against the base at equal speed.

- **Dwell:** `sweep 1, down leg, point 1 (10450 RPM)`, 10,448 RPM measured
- **Loads:** thrust 35.8 (35.6 to 36.8) g by the zeros either side; electrical power 20.3 W; 20.1 W less the ESC's idle draw; 1.78 (1.77 to 1.83) g/W less idle
- **Levels:** top 92.1 dB(A), 98.1 dB unweighted; plane 90.7 dB(A), 100.6 dB unweighted; bottom 98.2 dB(A), 112.9 dB unweighted; the loudest at the bottom microphone
- **Base:** `2026-12-22_2038_base080`'s `sweep 1, down leg, point 7 (10250 RPM)`, 10,250 RPM measured, -1.9 %

**The loudest point's spectrum.** Welch's method over the whole recording, Hann windows of 16,384 samples at 48 kHz, as long at another rate, overlapping by half: the level in each band of 2.93 Hz, a tone at its own level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The base, `2026-12-22_2038_base080`, at its `sweep 1, down leg, point 7 (10250 RPM)`, as thinner grey lines beneath, each microphone's. The tones from the measured speed, 10,448 RPM, as dashed rules.

![The loudest point's spectrum](charts/2026-12-21_1901_std3f100_31_loudest_spectrum.svg)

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

![The top microphone's noise across the run](charts/2026-12-21_1901_std3f100_32_noise_map_top.svg)

**The plane microphone's noise across the run.** 15 windows.

![The plane microphone's noise across the run](charts/2026-12-21_1901_std3f100_33_noise_map_plane.svg)

**The bottom microphone's noise across the run.** 15 windows.

![The bottom microphone's noise across the run](charts/2026-12-21_1901_std3f100_34_noise_map_bottom.svg)

### The wake's loading

The wake is the SDP810's mean at the mouth -- the P+ barb's open end, facing up into the wake -- less its zero line, straight between the zeros either side of each dwell, × 966 ÷ p for the window's pressure p in hPa: Sensirion calibrates the part at 966 hPa, so in a room at p hPa it reads p ÷ 966 of the true pressure (protocol.md, "Analysis"), here × 0.9484 to 0.9485.

By momentum theory the total-pressure rise at the mouth is the **local loading** of the ring of the disc its air came through.

The mouth, 15 mm from the motor's axis and 102 mm above the base (config.json's `stand.wake_radius_mm` and `stand.wake_height_mm`), lies 48 mm below the propeller's plane, 0.96 R for the 100 mm of config.json's `propeller.diameter_mm`; there the slipstream has narrowed to 0.769 of its radius at the disc (actuator-disc theory, tools/stand.py's contraction), so the air at the mouth came through the disc at r = 19.5 mm, **r/R = 0.39**.

The **average loading** is the thrust from the zero line over the disc's area, T ÷ (π D² ÷ 4); the **ratio**, the wake over it, is that ring's share of the load: above 1 the ring carries more than the average, below 1 less. Both rest on config.json's diameter, 100 mm: the average loading goes as 1 ÷ D², so a diameter 1 % off moves every ratio 2 %, and r/R about 1 %; the print's own diameter is worth measuring. A dwell is given a ratio only where its average loading is at least 4 times each zero's uncertainty under it, so that neither zero alone moves the ratio by more than a quarter: the wake's, ±0.5 Pa, so 2 Pa at least; and the cell's, the largest step from one zero to the next in the dwell's sweep, which the zero line, straight between them, may have put anywhere: sweep 1's 1.190 g, its zero after flagged `zero_drift`, 1.49 Pa at this diameter, so 5.95 Pa (*The zeros*). 3 dwell(s) lie under it and have no ratio. Across the settled points the ratio runs 0.88 to 1.22; the run's, the wakes summed over the average loadings summed, so that each point counts by its load, is **1.157**; one sweep, so no spread to check: bring-up expects the sweeps to agree within a few percent.

**The wake against speed.** Each dwell's wake, its legs and sweeps as the speed charts draw them, an unsettled dwell too. The base, `the motor alone, 9.0 V (base080)` (`2026-12-22_2038_base080`), as a thin grey line without markers, its wake the motor's own. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against speed](charts/2026-12-21_1901_std3f100_35_wake_against_speed.svg)

**The wake against thrust.** Each dwell's wake against its thrust from the zero line. The base, a baseline, makes no thrust, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against thrust](charts/2026-12-21_1901_std3f100_36_wake_against_thrust.svg)

**The local loading against thrust.** Each dwell's ratio, its wake over its average loading, T ÷ (π D² ÷ 4), against its thrust; the dotted line is the average, 1. The base, a baseline, makes no thrust and has no ratio, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The local loading against thrust](charts/2026-12-21_1901_std3f100_37_local_loading_against_thrust.svg)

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

![The vibration against speed](charts/2026-12-21_1901_std3f100_38_vibration_against_speed.svg)

**The vibration against thrust.** Each axis's RMS in mg against the thrust from the zero line, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound.

![The vibration against thrust](charts/2026-12-21_1901_std3f100_39_vibration_against_thrust.svg)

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

![The board's health over the run](charts/2026-12-22_2038_base080_40_board_health.svg)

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

![Thrust against speed](charts/2026-12-22_2038_base080_41_thrust_against_speed.svg)

**Electrical power against speed.** The mean of V × I at the ESC, from the INA226's results in each window.

![Electrical power against speed](charts/2026-12-22_2038_base080_42_power_against_speed.svg)

**The top microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps.

![The top microphone's A-weighted level against speed](charts/2026-12-22_2038_base080_43_sound_top_against_speed.svg)

**The plane microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps.

![The plane microphone's A-weighted level against speed](charts/2026-12-22_2038_base080_44_sound_plane_against_speed.svg)

**The bottom microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps.

![The bottom microphone's A-weighted level against speed](charts/2026-12-22_2038_base080_45_sound_bottom_against_speed.svg)

### Loudness against thrust and power

Not drawn against thrust: a baseline makes no thrust, so its cell reads only its own noise.

**The A-weighted level against electrical power.** Each settled point's A-weighted level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its electrical power, the mean of V × I at the ESC, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis.

![The A-weighted level against electrical power](charts/2026-12-22_2038_base080_46_level_against_power.svg)

**The level above 18 kHz against speed.** Each settled point's level above 18 kHz, above most adults' hearing: unweighted, from 18 kHz to the file's Nyquist frequency, 24 kHz at 48,000 a second, from its Welch power, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response. Nothing above the Nyquist frequency is recorded.

![The level above 18 kHz against speed](charts/2026-12-22_2038_base080_47_above_18khz_against_speed.svg)

### Sound per frequency

Each settled point's one-third-octave bands (IEC 61260-1, base ten), A-weighted, the mean in dB of its dwells: each band's power its bins' density × the bin width, from the same Welch power as the spectra, a bin straddling a band's edge shared in proportion, each bin weighted by the A-weighting its window's dB(A) comes from, so that each window's bands add up, by energy, to its A-weighted level. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The levels are in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. A band with no power is drawn at the scale's floor, one without a value left blank. The unweighted bands are in point_bands.csv.

**The A-weighted one-third-octave bands.** 25 settled points, in speed order; a colour every 5 dB from 0 to 90 dB(A).

![The A-weighted one-third-octave bands](charts/2026-12-22_2038_base080_48_third_octave_map.svg)

### Spectra per point

Each settled point's spectra, a chart each in speed order: above, each microphone's spectrum, the mean in dB of its dwells', each 1/24-octave band the loudest of its 2.93 Hz bands (Welch's method, Hann windows of 16,384 samples at 48 kHz overlapping by half), as the noise across the run is, from 20 Hz to the Nyquist frequency, 24 kHz at 48,000 a second, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the region above 18 kHz, above most adults' hearing, shaded: the microphones are specified to 15 kHz, so a level there reads low, by an amount the part does not specify. The tones at the point's mean speed as dashed rules. Below, its one-third-octave bands, A-weighted, as steps, each microphone's dB(A), its dwells' mean, in the legend. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly.

<details>
<summary>Spectra per point: 25 charts</summary>

**The point of 2200 RPM.** 2,200 RPM measured, 1 dwell.

![The point of 2200 RPM](charts/2026-12-22_2038_base080_49_point_spectrum.svg)

**The point of 2750 RPM.** 2,750 RPM measured, 1 dwell.

![The point of 2750 RPM](charts/2026-12-22_2038_base080_50_point_spectrum.svg)

**The point of 3700 RPM.** 3,699 RPM measured, 1 dwell.

![The point of 3700 RPM](charts/2026-12-22_2038_base080_51_point_spectrum.svg)

**The point of 4250 RPM.** 4,250 RPM measured, 1 dwell.

![The point of 4250 RPM](charts/2026-12-22_2038_base080_52_point_spectrum.svg)

**The point of 5200 RPM.** 5,199 RPM measured, 1 dwell.

![The point of 5200 RPM](charts/2026-12-22_2038_base080_53_point_spectrum.svg)

**The point of 5750 RPM.** 5,750 RPM measured, 1 dwell.

![The point of 5750 RPM](charts/2026-12-22_2038_base080_54_point_spectrum.svg)

**The point of 6700 RPM.** 6,700 RPM measured, 1 dwell.

![The point of 6700 RPM](charts/2026-12-22_2038_base080_55_point_spectrum.svg)

**The point of 7250 RPM.** 7,250 RPM measured, 1 dwell.

![The point of 7250 RPM](charts/2026-12-22_2038_base080_56_point_spectrum.svg)

**The point of 8200 RPM.** 8,199 RPM measured, 1 dwell.

![The point of 8200 RPM](charts/2026-12-22_2038_base080_57_point_spectrum.svg)

**The point of 8750 RPM.** 8,749 RPM measured, 1 dwell.

![The point of 8750 RPM](charts/2026-12-22_2038_base080_58_point_spectrum.svg)

**The point of 9700 RPM.** 9,699 RPM measured, 1 dwell.

![The point of 9700 RPM](charts/2026-12-22_2038_base080_59_point_spectrum.svg)

**The point of 10250 RPM.** 10,250 RPM measured, 1 dwell.

![The point of 10250 RPM](charts/2026-12-22_2038_base080_60_point_spectrum.svg)

**The point of 11200 RPM.** 11,199 RPM measured, 1 dwell.

![The point of 11200 RPM](charts/2026-12-22_2038_base080_61_point_spectrum.svg)

**The point of 11750 RPM.** 11,750 RPM measured, 1 dwell.

![The point of 11750 RPM](charts/2026-12-22_2038_base080_62_point_spectrum.svg)

**The point of 12700 RPM.** 12,699 RPM measured, 1 dwell.

![The point of 12700 RPM](charts/2026-12-22_2038_base080_63_point_spectrum.svg)

**The point of 13250 RPM.** 13,250 RPM measured, 1 dwell.

![The point of 13250 RPM](charts/2026-12-22_2038_base080_64_point_spectrum.svg)

**The point of 14200 RPM.** 14,201 RPM measured, 1 dwell.

![The point of 14200 RPM](charts/2026-12-22_2038_base080_65_point_spectrum.svg)

**The point of 14750 RPM.** 14,749 RPM measured, 1 dwell.

![The point of 14750 RPM](charts/2026-12-22_2038_base080_66_point_spectrum.svg)

**The point of 15700 RPM.** 15,701 RPM measured, 1 dwell.

![The point of 15700 RPM](charts/2026-12-22_2038_base080_67_point_spectrum.svg)

**The point of 16250 RPM.** 16,250 RPM measured, 1 dwell.

![The point of 16250 RPM](charts/2026-12-22_2038_base080_68_point_spectrum.svg)

**The point of 17200 RPM.** 17,199 RPM measured, 1 dwell.

![The point of 17200 RPM](charts/2026-12-22_2038_base080_69_point_spectrum.svg)

**The point of 17750 RPM.** 17,750 RPM measured, 1 dwell.

![The point of 17750 RPM](charts/2026-12-22_2038_base080_70_point_spectrum.svg)

**The point of 18700 RPM.** 18,701 RPM measured, 1 dwell.

![The point of 18700 RPM](charts/2026-12-22_2038_base080_71_point_spectrum.svg)

**The point of 19250 RPM.** 19,249 RPM measured, 1 dwell.

![The point of 19250 RPM](charts/2026-12-22_2038_base080_72_point_spectrum.svg)

**The point of 20000 RPM.** 20,001 RPM measured, 1 dwell.

![The point of 20000 RPM](charts/2026-12-22_2038_base080_73_point_spectrum.svg)

</details>

### The loudest point

The settled dwell with the greatest A-weighted level at any microphone, each level as the charts take it: its loads, its levels, its spectra and its tones.

- **Dwell:** `sweep 1, down leg, point 7 (10250 RPM)`, 10,250 RPM measured
- **Loads:** thrust 0.4 g; electrical power 1.6 W; 1.4 W less the ESC's idle draw; 0.28 g/W less idle
- **Levels:** top 79.6 dB(A), 88.8 dB unweighted; plane 84.5 dB(A), 93.7 dB unweighted; bottom 85.9 dB(A), 95.0 dB unweighted; the loudest at the bottom microphone

**Notes:**

* `a baseline has no propeller: the shaft's orders alone, no blade-passing tone`

**The loudest point's spectrum.** Welch's method over the whole recording, Hann windows of 16,384 samples at 48 kHz, as long at another rate, overlapping by half: the level in each band of 2.93 Hz, a tone at its own level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The tones from the measured speed, 10,250 RPM, as dashed rules.

![The loudest point's spectrum](charts/2026-12-22_2038_base080_74_loudest_spectrum.svg)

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

![The top microphone's noise across the run](charts/2026-12-22_2038_base080_75_noise_map_top.svg)

**The plane microphone's noise across the run.** 27 windows.

![The plane microphone's noise across the run](charts/2026-12-22_2038_base080_76_noise_map_plane.svg)

**The bottom microphone's noise across the run.** 27 windows.

![The bottom microphone's noise across the run](charts/2026-12-22_2038_base080_77_noise_map_bottom.svg)

### The wake

The wake is the SDP810's mean at the mouth -- the P+ barb's open end, facing up into the wake -- less its zero line, straight between the zeros either side of each dwell, × 966 ÷ p for the window's pressure p in hPa: Sensirion calibrates the part at 966 hPa, so in a room at p hPa it reads p ÷ 966 of the true pressure (protocol.md, "Analysis"), here × 0.9514.

A baseline's wake is the motor's own, no propeller turning: it reads zero throughout, within ±0.5 Pa of its zero line at every dwell, as it should -- the probe in place and the probe lifted out read alike.

**The wake against speed.** Each dwell's wake, its legs and sweeps as the speed charts draw them, an unsettled dwell too.

![The wake against speed](charts/2026-12-22_2038_base080_78_wake_against_speed.svg)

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

![The vibration against speed](charts/2026-12-22_2038_base080_79_vibration_against_speed.svg)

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
