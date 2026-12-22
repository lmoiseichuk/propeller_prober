# Propeller analysis

propeller_prober's analyzer 0.18.0, a first cut, made 2026-12-22T13:51:29-05:00: 2 experiment(s) and 0 loose recording(s) from `propellers/toroidal_3fins_100mm_data`, `propellers/base_data`.

## The runs

Each run as the legends and tables below name it: its propeller and diameter, from config.json, its supply where the runs' differ, and its name; the mass the propeller was declared with and the stand's weighing of it; the supply's voltage kept at Start; its dwells settled of those recorded, and the dwells its sweep planned; the highest speed a dwell reached, with its thrust and power, "not settled" where that dwell did not; what ended each up leg's climb; and the operator's notes, as typed.

| Run | Experiment | Propeller | Diameter (mm) | Mass (g) | Weighed (g) | Blades | Material | Supply (V) | Firmware | Settled | Top reached | What ended the climb | Notes |
|---|---|---|---:|---:|---|---:|---|---:|---|---|---|---|---|
| `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | [`2026-12-22_0948_tor3f110`](#2026-12-22_0948_tor3f110) | `toroidal_3fins_100mm` | 110 | 6 | 12.995, 7.0 g over the declared | 3 | `PLA` | 14.95 | `0.4.2672130` | 3 of 7 (13 planned) | 6,187 RPM, 20.2 g, 29.1 W, not settled | two points in a row unsettled, the last at 8,200 RPM | `15 V from a 100 W charger; started at 3,700 RPM with motor.lowest_steady_rpm 2,700: 136 at 9 V did not start this propeller` |
| `the motor alone, 9.1 V (base05)` | [`2026-12-21_1809_base05`](#2026-12-21_1809_base05) | none | – | – | nothing mounted: the cell read -1.652 g | – | – | 9.13 | `0.1.3671f96` | 25 of 25 (25 planned) | 19,999 RPM, 0.0 g, 3.1 W | its planned top, 20,000 RPM | – |

## Experiments

| Experiment | Run | Kind | Dry run | State | The board's numbers | Its results.json | Files | The room | Base |
|---|---|---|---|---|---|---|---|---|---|
| [`2026-12-22_0948_tor3f110`](#2026-12-22_0948_tor3f110) | `toroidal_3fins_100mm, 110 mm, 15.0 V (tor3f110)` | `propeller` | no | `done` | ✓ trusted | ✓ agrees | ✓ | steady | `the motor alone, 9.1 V (base05)`, `2026-12-21_1809_base05` (here); ✗ its supply 9.13 V, this run's 14.95 V |
| [`2026-12-21_1809_base05`](#2026-12-21_1809_base05) | `the motor alone, 9.1 V (base05)` | `baseline` | no | `done` | ✓ trusted | ✓ agrees | ✓ | steady |  |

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
- **Base:** `2026-12-21_1809_base05` (from config.json; drawn in grey)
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

![The board's health over the run](charts/2026-12-22_0948_tor3f110_07_board_health.svg)

| Value | Least | Greatest | Mean | Rows |
|---|---:|---:|---:|---:|
| CPU load (%) | 45.7 | 84.3 | 59.9 | 216 |
| Internal RAM free (KB) | 156 | 163 | 160.4 | 216 |
| Internal RAM, least since boot (KB) | 152 | 158 | 152.5 | 216 |
| PSRAM free (KB) | 18358 | 18361 | 18360.7 | 216 |
| Chip temperature (°C) | 33.1 | 36.1 | 34.4 | 216 |

The internal RAM's lowest during the run, 152 KB, comes from the heaps' low-water marks, each internal heap's least since boot summed, which fell below every once-a-second read: a bound, as each heap's least may have come at another moment, so perhaps less than was ever free at once. A mark counts only where it fell during the run: before the boot's first row it may be the boot's own.

### Against speed

**Thrust against speed.** Thrust from the zero line, straight between the zeros either side of each dwell. The base, `the motor alone, 9.1 V (base05)` (`2026-12-21_1809_base05`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Thrust against speed](charts/2026-12-22_0948_tor3f110_08_thrust_against_speed.svg)

**Electrical power against speed.** The mean of V × I at the ESC, from the INA226's results in each window. The base, `the motor alone, 9.1 V (base05)` (`2026-12-21_1809_base05`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![Electrical power against speed](charts/2026-12-22_0948_tor3f110_09_power_against_speed.svg)

**The top microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.1 V (base05)` (`2026-12-21_1809_base05`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The top microphone's A-weighted level against speed](charts/2026-12-22_0948_tor3f110_10_sound_top_against_speed.svg)

**The plane microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.1 V (base05)` (`2026-12-21_1809_base05`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The plane microphone's A-weighted level against speed](charts/2026-12-22_0948_tor3f110_11_sound_plane_against_speed.svg)

**The bottom microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The base, `the motor alone, 9.1 V (base05)` (`2026-12-21_1809_base05`), as a thin grey line without markers. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The bottom microphone's A-weighted level against speed](charts/2026-12-22_0948_tor3f110_12_sound_bottom_against_speed.svg)

### Against the base

The base, `the motor alone, 9.1 V (base05)` (`2026-12-21_1809_base05`), at each settled point's mean speed, interpolated between its own two nearest settled points, or its end point's own where the point's speed lies within 1 % past it, the same target measured again; "no base" outside its range, as nothing is extrapolated. Each point is the mean of its legs and sweeps, its leg the one its dwells were on, "both" where they were on each; "less idle" is the electrical power less the ESC's idle draw, from the zero line. Against a baseline, the thrust in grams alone: a baseline makes no thrust, and a share of its thrust, the cell's noise, would say nothing. Against the motor alone, Δ power is the power the propeller adds to the unloaded motor's, and it also carries the load's own losses in the motor's windings and the ESC, which grow with the current: so the propeller's own thrust per watt, its thrust over Δ less idle, is the propeller's and the drive's together, not the propeller's at its shaft; the run's own g/W less idle, less the base's, would set its thrust against the cell's noise. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

The base ran at 9.13 V and this run at 14.95 V, more than 10 % apart, past what the board's setup check warns of: the ESC's idle draw was 0.214 W at the base's voltage and 0.352 W at this run's, so the base's power and sound are a drive's at 9.1 V, and each delta sets this run against them: the drive's own losses and noise at 15.0 V were not measured.

| Target (RPM) | Speed (RPM) | Leg | Thrust (g) | Base (g) | Δ thrust (g) | Power (W) | Base (W) | Δ power (W) | Δ power (%) | Δ less idle (W) | Δ less idle (%) | Thrust ÷ Δ less idle (g/W) | Δ top (dB) | Δ plane (dB) | Δ bottom (dB) |
|---:|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 3700 | 3700 | up | 7.4 (6.1 to 7.7) | 0.0 (-0.4 to 0.0) | 7 (6 to 8) | 4.14 | 0.79 | 3.35 | 425.9 | 3.21 | 562.6 | 2.3 (1.9 to 2.4) | 2.21 | 2.12 | 5.73 |
| 4450 | 4452 | down | 11.0 (10.6 to 11.1) | 0.02 (-0.05 to 0.04) | 11.0 (10.6 to 11.1) | 7.50 | 0.89 | 6.61 | 745.1 | 6.48 | 960.7 | 1.70 (1.64 to 1.71) | 1.82 | -0.14 | 7.30 |
| 5200 | 5198 | up | 14.5 (13.4 to 14.9) | -0.1 (-0.4 to 0.0) | 15 (13 to 15) | 10.93 | 1.03 | 9.90 | 964.3 | 9.76 | 1203.2 | 1.48 (1.37 to 1.53) | 5.01 | 4.07 | 13.09 |

### Which is louder

Each settled point against the base, `2026-12-21_1809_base05`, at equal thrust, equal electrical power and equal speed: the base's value at the point's speed interpolated between its two settled points nearest in speed, and at its thrust or power between the two of its settled points, next to each other in the order of their speeds, that hold the point's thrust or power between them; none outside its range, as nothing is extrapolated, nor where the base's thrust or power turns back as its speed rises and two stretches of it hold the point's. A verdict is the same when every delta is exactly 0; no difference when every delta lies within the sweeps' scatter at its point, the larger of this experiment's there and the base's at its two neighbours; else louder or quieter when every delta has that sign, else mixed. Each level is the mean in dB of a point's dwells, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the microphones' mean is the energy mean of the levels at the top, plane and bottom microphones, which both have. As the base, `2026-12-21_1809_base05`, is a baseline, the two are compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background. A level within 3 dB of its room's floor, the energy mean of its two silences' levels, is mostly the room's and the microphones' own noise, and only a bound: a delta against a base there is at least what it reads, one of this experiment's there at most, and with both there says nothing; such points are left out of a verdict that has others.

- At equal speed (3,700 to 5,198 RPM, 3 points): 5.4 dB(A) louder on the microphones' mean (from +3.8 to +8.1), 11.0 g more thrust (from +7.5 to +14.5 g) and 6.6 W more electrical power (from +3.4 to +9.9 W). With one sweep, there is no scatter to judge by. Above 18 kHz: mixed, from -4.23 to +4.95 dB, +1.1 on average.

**Notes:**

* `the base 2026-12-21_1809_base05 is a baseline, compared at equal speed only: a baseline makes no thrust, and its sound at a speed is the drive's, a background`

Every verdict: each level along each axis, at each microphone and at their mean, over the points the base covers.

| Axis | Level | Microphone | Points | Range | Mean Δ (dB) | Least Δ (dB) | Greatest Δ (dB) | Verdict |
|---|---|---|---:|---|---:|---:|---:|---|
| equal speed | A-weighted | top | 3 | 3,700 to 5,198 RPM | 3.01 | 1.82 | 5.01 | louder; one sweep, no scatter to judge by |
| equal speed | A-weighted | plane | 3 | 3,700 to 5,198 RPM | 2.02 | -0.14 | 4.07 | mixed, from -0.14 to +4.07 dB; one sweep, no scatter to judge by |
| equal speed | A-weighted | bottom | 3 | 3,700 to 5,198 RPM | 8.71 | 5.73 | 13.09 | louder; one sweep, no scatter to judge by |
| equal speed | A-weighted | mean | 3 | 3,700 to 5,198 RPM | 5.35 | 3.78 | 8.11 | louder; one sweep, no scatter to judge by |
| equal speed | unweighted | top | 2 | 4,452 to 5,198 RPM | 4.00 | 2.23 | 5.77 | louder; one sweep, no scatter to judge by; 1 point within 3 dB of a room's floor left out |
| equal speed | unweighted | plane | 3 | 3,700 to 5,198 RPM | 6.28 | 6.10 | 6.39 | louder; one sweep, no scatter to judge by |
| equal speed | unweighted | bottom | 1 | 4,452 to 4,452 RPM | 15.00 | 15.00 | 15.00 | louder; one sweep, no scatter to judge by; 2 points within 3 dB of a room's floor left out |
| equal speed | unweighted | mean | 3 | 3,700 to 5,198 RPM | 11.80 | 11.09 | 12.46 | louder; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | top | 3 | 3,700 to 5,198 RPM | 0.52 | -4.01 | 3.96 | mixed, from -4.01 to +3.96 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | plane | 3 | 3,700 to 5,198 RPM | -0.69 | -6.68 | 2.98 | mixed, from -6.68 to +2.98 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | bottom | 3 | 3,700 to 5,198 RPM | 3.72 | -1.75 | 8.80 | mixed, from -1.75 to +8.80 dB; one sweep, no scatter to judge by |
| equal speed | above 18 kHz | mean | 3 | 3,700 to 5,198 RPM | 1.09 | -4.23 | 4.95 | mixed, from -4.23 to +4.95 dB; one sweep, no scatter to judge by |

Every point's comparison: its speed, thrust and power, the microphones' mean dB(A), the base's at each axis and the delta, "no base" outside its range, and the loads' deltas, in their own units, as a share of a baseline's thrust, the cell's noise, would say nothing, and in place of a delta of g/W, which would set the thrust against that noise, the propeller's own thrust per watt, its thrust over its power less idle less the motor alone's, which also carries the drive's extra losses under its load. A thrust, and a value made from it, has in brackets the range its zeros allow where the cell's zero moved by more than 0.1 g, as "Against the base" says.

<details>
<summary>Each point against the base: 3 rows</summary>

| Target (RPM) | Speed (RPM) | Thrust (g) | Power (W) | dB(A), mean | Base at equal speed | Δ (dB) | Δ thrust at equal speed (g) | Δ electrical power at equal speed (W) | Thrust ÷ Δ less idle at equal speed, the propeller's own (g/W) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 3700 | 3700 | 7.4 (6.1 to 7.7) | 4.14 | 86.14 | 82.35 | 3.78 | 7 (6 to 8) | 3.35 | 2.3 (1.9 to 2.4) |
| 4450 | 4452 | 11.0 (10.6 to 11.1) | 7.50 | 84.46 | 80.29 | 4.17 | 11.0 (10.6 to 11.1) | 6.61 | 1.70 (1.64 to 1.71) |
| 5200 | 5198 | 14.5 (13.4 to 14.9) | 10.93 | 93.36 | 85.25 | 8.11 | 15 (13 to 15) | 9.90 | 1.48 (1.37 to 1.53) |

</details>

### Loudness against thrust and power

**The A-weighted level against thrust.** Each settled point's A-weighted level, from its WAV files through the board's A-weighting, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its thrust from the zero line, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against thrust](charts/2026-12-22_0948_tor3f110_13_level_against_thrust.svg)

**The A-weighted level against electrical power.** Each settled point's A-weighted level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its electrical power, the mean of V × I at the ESC, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![The A-weighted level against electrical power](charts/2026-12-22_0948_tor3f110_14_level_against_power.svg)

**Thrust per watt against thrust.** Each settled point's thrust per watt, the zero line's thrust over its electrical power less the ESC's idle draw, against its thrust, the fair way to read it, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base is not set against this axis, so it is not drawn.

![Thrust per watt against thrust](charts/2026-12-22_0948_tor3f110_15_grams_per_watt_against_thrust.svg)

**The level above 18 kHz against speed.** Each settled point's level above 18 kHz, above most adults' hearing: unweighted, from 18 kHz to the file's Nyquist frequency, 24 kHz at 48,000 a second, from its Welch power, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response. Nothing above the Nyquist frequency is recorded. A dwell that did not settle, unsettled or aborted, is a × of its own, never a point of the line. The base, `the motor alone, 9.1 V (base05)` (`2026-12-21_1809_base05`), as a thin grey line without markers.

![The level above 18 kHz against speed](charts/2026-12-22_0948_tor3f110_16_above_18khz_against_speed.svg)

**The blade-passing tone against speed.** Each settled point's blade-passing tone, 3 × its dwells' measured speed ÷ 60, its level the greatest band within 2 % of it, and at least a band either side, per band of 2.93 Hz, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The base, `the motor alone, 9.1 V (base05)` (`2026-12-21_1809_base05`), as a thin grey line without markers, its tone at the same order of its own speed.

![The blade-passing tone against speed](charts/2026-12-22_0948_tor3f110_17_bpf_against_speed.svg)

### Sound per frequency

Each settled point's one-third-octave bands (IEC 61260-1, base ten), A-weighted, the mean in dB of its dwells: each band's power its bins' density × the bin width, from the same Welch power as the spectra, a bin straddling a band's edge shared in proportion, each bin weighted by the A-weighting its window's dB(A) comes from, so that each window's bands add up, by energy, to its A-weighted level. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The levels are in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. A band with no power is drawn at the scale's floor, one without a value left blank. The unweighted bands are in point_bands.csv.

**The A-weighted one-third-octave bands.** 3 settled points, in speed order; a colour every 5 dB from 10 to 90 dB(A).

![The A-weighted one-third-octave bands](charts/2026-12-22_0948_tor3f110_18_third_octave_map.svg)

**Each band against the base at equal speed.** Each band's delta, its A-weighted level less the base's, `2026-12-21_1809_base05`'s, at the point's speed, interpolated between the base's two settled points nearest in speed: red where this experiment is louder, blue where it is quieter, on a scale symmetric about 0 in steps of 5 dB, each centred on a multiple of it, to ±37.5 dB, which 90 % of the deltas lie within; a delta beyond it takes the end's colour; a cell with no base value, outside its range, hatched. An A-weighted delta equals the unweighted one only where the sound sits at the same frequencies on both sides: where a tone moves within its band, as tones do at equal thrust, the weighting's slope across the band moves the delta too, by up to the 3 to 6 dB it climbs across a band below 100 Hz. comparisons.csv holds both.

![Each band against the base at equal speed](charts/2026-12-22_0948_tor3f110_19_band_deltas_at_equal_speed.svg)

### Spectra per point

Each settled point's spectra, a chart each in speed order: above, each microphone's spectrum, the mean in dB of its dwells', each 1/24-octave band the loudest of its 2.93 Hz bands (Welch's method, Hann windows of 16,384 samples at 48 kHz overlapping by half), as the noise across the run is, from 20 Hz to the Nyquist frequency, 24 kHz at 48,000 a second, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the region above 18 kHz, above most adults' hearing, shaded: the microphones are specified to 15 kHz, so a level there reads low, by an amount the part does not specify. The tones at the point's mean speed as dashed rules. Below, its one-third-octave bands, A-weighted, as steps, each microphone's dB(A), its dwells' mean, in the legend. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. Dotted, in each microphone's colour, the base's, `2026-12-21_1809_base05`'s, settled point nearest in speed within 5 %: a measured spectrum, not a blend of two, as the tones move with the speed.

<details>
<summary>Spectra per point: 3 charts</summary>

**The point of 3700 RPM.** 3,700 RPM measured, 1 dwell; dotted, the base's point of 3700 RPM, 3,700 RPM measured, +0.0 %.

![The point of 3700 RPM](charts/2026-12-22_0948_tor3f110_20_point_spectrum.svg)

**The point of 4450 RPM.** 4,452 RPM measured, 1 dwell; dotted, the base's point of 4250 RPM, 4,250 RPM measured, -4.5 %.

![The point of 4450 RPM](charts/2026-12-22_0948_tor3f110_21_point_spectrum.svg)

**The point of 5200 RPM.** 5,198 RPM measured, 1 dwell; dotted, the base's point of 5200 RPM, 5,201 RPM measured, +0.1 %.

![The point of 5200 RPM](charts/2026-12-22_0948_tor3f110_22_point_spectrum.svg)

</details>

### The loudest point

The settled dwell with the greatest A-weighted level at any microphone, each level as the charts take it: its loads, its levels, its spectra and its tones, set against the base at equal speed.

- **Dwell:** `sweep 1, up leg, point 2 (5200 RPM)`, 5,198 RPM measured
- **Loads:** thrust 14.5 (13.4 to 14.9) g by the zeros either side; electrical power 10.9 W; 10.6 W less the ESC's idle draw; 1.37 (1.27 to 1.41) g/W less idle
- **Levels:** top 89.3 dB(A), 99.2 dB unweighted; plane 91.3 dB(A), 102.5 dB unweighted; bottom 96.4 dB(A), 110.7 dB unweighted; the loudest at the bottom microphone
- **Louder, not settled:** `sweep 1, up leg, point 3 (6700 RPM)`, 6,187 RPM measured, `unsettled, throttle_limited`: bottom 102.5 dB(A), 6.1 dB above the loudest point's; it did not settle, so it is no point of the comparisons
- **Base:** `2026-12-21_1809_base05`'s `sweep 1, up leg, point 3 (5200 RPM)`, 5,201 RPM measured, +0.1 %

**The loudest point's spectrum.** Welch's method over the whole recording, Hann windows of 16,384 samples at 48 kHz, as long at another rate, overlapping by half: the level in each band of 2.93 Hz, a tone at its own level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The base, `2026-12-21_1809_base05`, at its `sweep 1, up leg, point 3 (5200 RPM)`, as thinner grey lines beneath, each microphone's. The tones from the measured speed, 5,198 RPM, as dashed rules.

![The loudest point's spectrum](charts/2026-12-22_0948_tor3f110_23_loudest_spectrum.svg)

Each tone's level, the greatest band within 2 % of its frequency, and at least a band either side, at each microphone: the base's at the same order of its own measured speed, and the difference, the experiment less the base.

| Tone | Frequency (Hz) | Base frequency (Hz) | top (dB) | top, base (dB) | top, Δ (dB) | plane (dB) | plane, base (dB) | plane, Δ (dB) | bottom (dB) | bottom, base (dB) | bottom, Δ (dB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| shaft | 86.6 | 86.7 | 59.3 | 48.9 | 10.4 | 69.3 | 53.4 | 15.9 | 87.5 | 56.1 | 31.5 |
| BPF | 259.9 | 260.1 | 61.8 | 49.0 | 12.7 | 86.6 | 47.3 | 39.3 | 80.8 | 48.7 | 32.0 |
| 2×BPF | 519.8 | 520.1 | 64.5 | 48.3 | 16.2 | 66.2 | 48.1 | 18.1 | 73.0 | 47.7 | 25.2 |
| 3×BPF | 779.7 | 780.2 | 61.5 | 35.1 | 26.4 | 61.3 | 38.5 | 22.9 | 68.1 | 44.4 | 23.8 |
| 4×BPF | 1039.6 | 1040.2 | 68.2 | 62.3 | 5.9 | 63.2 | 48.3 | 14.8 | 76.5 | 65.4 | 11.1 |
| 5×BPF | 1299.5 | 1300.3 | 54.8 | 33.0 | 21.8 | 54.0 | 32.8 | 21.2 | 62.4 | 39.9 | 22.5 |
| electrical | 519.8 | 520.1 | 64.5 | 48.3 | 16.2 | 66.2 | 48.1 | 18.1 | 73.0 | 47.7 | 25.2 |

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

![The top microphone's noise across the run](charts/2026-12-22_0948_tor3f110_24_noise_map_top.svg)

**The plane microphone's noise across the run.** 9 windows.

![The plane microphone's noise across the run](charts/2026-12-22_0948_tor3f110_25_noise_map_plane.svg)

**The bottom microphone's noise across the run.** 9 windows.

![The bottom microphone's noise across the run](charts/2026-12-22_0948_tor3f110_26_noise_map_bottom.svg)

### The wake's loading

The wake is the SDP810's mean at the mouth -- the P+ barb's open end, facing up into the wake -- less its zero line, straight between the zeros either side of each dwell, × 966 ÷ p for the window's pressure p in hPa: Sensirion calibrates the part at 966 hPa, so in a room at p hPa it reads p ÷ 966 of the true pressure (protocol.md, "Analysis"), here × 0.9486 to 0.9487.

By momentum theory the total-pressure rise at the mouth is the **local loading** of the ring of the disc its air came through.

The mouth, 15 mm from the motor's axis and 102 mm above the base (config.json's `stand.wake_radius_mm` and `stand.wake_height_mm`), lies 48 mm below the propeller's plane, 0.87 R for the 110 mm of config.json's `propeller.diameter_mm`; there the slipstream has narrowed to 0.777 of its radius at the disc (actuator-disc theory, tools/stand.py's contraction), so the air at the mouth came through the disc at r = 19.3 mm, **r/R = 0.35**.

The **average loading** is the thrust from the zero line over the disc's area, T ÷ (π D² ÷ 4); the **ratio**, the wake over it, is that ring's share of the load: above 1 the ring carries more than the average, below 1 less. Both rest on config.json's diameter, 110 mm: the average loading goes as 1 ÷ D², so a diameter 1 % off moves every ratio 2 %, and r/R about 1 %; the print's own diameter is worth measuring. A dwell is given a ratio only where its average loading is at least 4 times each zero's uncertainty under it, so that neither zero alone moves the ratio by more than a quarter: the wake's, ±0.5 Pa, so 2 Pa at least; and the cell's, the largest step from one zero to the next in the dwell's sweep, which the zero line, straight between them, may have put anywhere: sweep 1's 1.557 g, its zero after flagged `zero_drift`, 1.61 Pa at this diameter, so 6.43 Pa (*The zeros*). Across the settled points the ratio runs 0.97 to 0.99; the run's, the wakes summed over the average loadings summed, so that each point counts by its load, is **0.984**; one sweep, so no spread to check: bring-up expects the sweeps to agree within a few percent.

**The wake against speed.** Each dwell's wake, its legs and sweeps as the speed charts draw them, an unsettled dwell too. The base, `the motor alone, 9.1 V (base05)` (`2026-12-21_1809_base05`), as a thin grey line without markers, its wake the motor's own. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against speed](charts/2026-12-22_0948_tor3f110_27_wake_against_speed.svg)

**The wake against thrust.** Each dwell's wake against its thrust from the zero line. The base, a baseline, makes no thrust, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The wake against thrust](charts/2026-12-22_0948_tor3f110_28_wake_against_thrust.svg)

**The local loading against thrust.** Each dwell's ratio, its wake over its average loading, T ÷ (π D² ÷ 4), against its thrust; the dotted line is the average, 1. The base, a baseline, makes no thrust and has no ratio, so it is not drawn here; it is in the chart against speed. A dwell that did not settle, unsettled or aborted, is a × of its own, off its leg's line.

![The local loading against thrust](charts/2026-12-22_0948_tor3f110_29_local_loading_against_thrust.svg)

**Each settled point**, the mean of its settled dwells over its legs and sweeps: the wake less its zero line, the correction at the point's pressure, the wake corrected, and the standard deviation of telemetry's 50 ms lines in each dwell, as read -- the wake's unsteadiness slower than about 10 Hz, the blades' passing averaged out by the lines; the room's pressure and the air's density. Then the average loading and the ratio, the point's wakes summed over its average loadings summed.

| Target (RPM) | Speed (RPM) | Thrust (g) | Less zero (Pa) | × 966 ÷ p | Wake (Pa) | Deviation as read (Pa) | Pressure (hPa) | Density (kg/m³) | Average loading (Pa) | Ratio |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 3700 | 3700 | 7.45 | 7.884 | 0.9487 | 7.480 | 1.736 | 1018.26 | 1.1778 | 7.685 | 0.973 |
| 4450 | 4452 | 11.01 | 11.837 | 0.9486 | 11.229 | 2.250 | 1018.29 | 1.1862 | 11.360 | 0.988 |
| 5200 | 5198 | 14.49 | 15.538 | 0.9487 | 14.740 | 3.189 | 1018.26 | 1.1795 | 14.956 | 0.986 |

**Against the base at equal speed.** `2026-12-21_1809_base05`'s wake at each settled point's measured speed, interpolated; "no base" outside its range. A baseline is set against the speed alone: it makes no thrust, and its wake, the motor's own, is the background the propeller's stands on.

<details>
<summary>The wake against the base: 3 rows</summary>

| Target (RPM) | Speed (RPM) | Wake (Pa) | Base (Pa) | Δ wake (Pa) |
|---:|---:|---:|---:|---:|
| 3700 | 3700 | 7.48 | 0.00 | 7.48 |
| 4450 | 4452 | 11.23 | 0.00 | 11.23 |
| 5200 | 5198 | 14.74 | 0.00 | 14.74 |

</details>

**What the wake cannot tell.** The mouth reads one ring of the disc, at one place round it, not the disc: the ratio says how that ring is loaded against the average, not how the rest of the disc is. Swirl meets the mouth at about 10-30° (an estimate), and its own dynamic pressure adds tan² of that angle to the reading, about 3 % at 10° and 33 % at 30°; the bare barb reads within 1 % only within about ±20° of the flow, a coned sleeve within ±28° (Gracey; stand.md recommends the sleeve); turbulence adds a few percent, which no dwell's mean removes; the motor and its seat bend the wake's core, so the ring is an estimate from actuator-disc theory, not a measurement; and the probe itself sounds in each wake. So the ratio's absolute value carries these errors: propellers are set against each other at equal diameter, where the mouth samples the same ring and meets them alike.

### Vibration

Each dwell's vibration, each axis's RMS less its mean in mg, in the stand's axes as the board wrote them: points.csv's, the analyzer's own from the dwell's file under vibration/ where it read one. It is the stand's safety view: a print that cracks or a seat that loosens shakes here first. A dwell some of whose samples sit at the sensor's rail, ±16 g, its full scale, was clipped there, so its RMS reads low: a lower bound, marked with an open triangle in the charts and ≥ in the table, with the share of its samples at the rail, counted on each axis in its file; where the analyzer read no file for it, the board's `vibration_full_scale` warning inside its window marks all three of its axes so, as the warning names no axis and counts no sample, its share then "warned". The largest: y 1,603 mg at 6,036 RPM, `sweep 1, down leg, point 1 (7450 RPM)`; the base's largest at that speed 224 mg. No dwell reached the rail.

The run's watch and ceiling: neither: config.json has no `vibration` member, as an experiment begun on a firmware before the vibration's watch and ceiling. With no ceiling, the table's column of it is a dash. The watch's column is its largest excursion in the dwell as a share of its band, points.csv's, 1 at the band's edge, where the rule fires once held.

**The vibration against speed.** Each axis's RMS in mg against the speed, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound. The base, `the motor alone, 9.1 V (base05)` (`2026-12-21_1809_base05`), as a thin grey line, over the run's speeds alone.

![The vibration against speed](charts/2026-12-22_0948_tor3f110_30_vibration_against_speed.svg)

**The vibration against thrust.** Each axis's RMS in mg against the thrust from the zero line, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound.

![The vibration against thrust](charts/2026-12-22_0948_tor3f110_31_vibration_against_thrust.svg)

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

## `2026-12-21_1809_base05`

**Run:** `the motor alone, 9.1 V (base05)`, as the legends and tables name it.

- **Kind:** `baseline`
- **Name:** `base05`
- **State:** `done`
- **Firmware:** `0.1.3671f96`
- **Started:** `2026-12-21T18:09:38-05:00`
- **Sweeps:** `1`
- **Dwell:** `10 s`
- **Zero at the top's turn:** yes: each sweep set to stop for a zero between its legs
- **Where:** `propellers/base_data`
- **Sensors:** cell: calibrated; wake: `SDP810-500Pa`; vibration: yes; microphones: `top, plane, bottom`
- **Supply:** 9,133 mV, near the 9 V setting; the charger 3,000 mA; the motor's unloaded top 26,486 RPM (kv × V)
- **Limits at the experiment's voltage:** the throttle ceiling 1866 of 1999 (while armed, the board works it out again at each INA226 result from the loaded voltage, so under load it was higher by the supply's sag); the soft limit 20.55 W; the range rule at 101.67 g lifting, -78.33 g pushing; the force stop at 121.67 g lifting, -98.33 g pushing; the cell rated 100 g; nothing mounted: the cell read -1.652 g
- **Thrust's floor:** none: the thrust rule is off in a baseline
- **Vibration's watch and ceiling:** neither: config.json has no `vibration` member, as an experiment begun on a firmware before the vibration's watch and ceiling
- **Room's floor:** top 61.3, plane 62.0, bottom 64.9 dB(A), the energy mean of the two silences
- **Air:** ρ 1.1612 to 1.1636 kg/m³ over the run (CIPM-2007), from 1016.57 to 1016.68 hPa, 29.04 to 29.62 °C and 49.6 to 50.1 % over its 30 windows: from the BMP280's pressure as read -- its offset, `calibration.room_pressure_offset_pa`, is 0 Pa, not yet set against a weather station (bring-up, "The room's air") -- and the SHT45's temperature and humidity
- **kv measured:** `3,213 RPM/V, over the upper 13 of its 25 settled points; it ran with 2,900 (nominal), +10.8 %`

**The run:** 25 of the 25 dwells recorded settled, of 25 planned; the top reached 19,999 RPM, 0.0 g, 3.1 W; the climb ended: its planned top, 20,000 RPM. No speed was measured settled on both legs, so a leg's offset cannot be told from the speed's own effect: each point is one leg's.

### The board's numbers

✓ **Trusted.** All 600 numbers of points.csv the files can give agree with them: means within 0.01 % or 0.001 of their unit, levels within 0.01 dB; the telemetry means of 30 of 30 windows worked out.

**The zero:** points.csv's thrust, idle draw and wake agree reckoned against the last zero before each window, as the board writes them; against the zero line, 30 of the 86 would disagree.

32 cells are empty in points.csv and in the files alike, a part that was missing: consistent, and not counted as numbers compared. The room's air and the watch's columns are in no other file, so are never checked.

### The board's report

✓ **results.json agrees.** All 371 of its members compared agree with the analyzer's own working of the same points.csv, config.json, events.csv and files: counts, words and copied numbers equal, worked-out numbers within half a unit in the sixth significant digit it printed.

### Files

✓ 115 files; index.csv names every recording present and each one it names is there.

**Notes:**

* `config.json's id is 2026-12-21_1809_base05, its folder base_data`

telemetry.csv: 8774 lines over 438.7 s, 0 dropped. Microphone offsets: `none in config.json's calibration: 0 dB assumed`.

### Board health

No health.csv: recorded from firmware 0.2 on.

### Against speed

**Thrust against speed.** Thrust from the zero line, straight between the zeros either side of each dwell.

![Thrust against speed](charts/2026-12-21_1809_base05_32_thrust_against_speed.svg)

**Electrical power against speed.** The mean of V × I at the ESC, from the INA226's results in each window.

![Electrical power against speed](charts/2026-12-21_1809_base05_33_power_against_speed.svg)

**The top microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps.

![The top microphone's A-weighted level against speed](charts/2026-12-21_1809_base05_34_sound_top_against_speed.svg)

**The plane microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps.

![The plane microphone's A-weighted level against speed](charts/2026-12-21_1809_base05_35_sound_plane_against_speed.svg)

**The bottom microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps.

![The bottom microphone's A-weighted level against speed](charts/2026-12-21_1809_base05_36_sound_bottom_against_speed.svg)

### Loudness against thrust and power

Not drawn against thrust: a baseline makes no thrust, so its cell reads only its own noise.

**The A-weighted level against electrical power.** Each settled point's A-weighted level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its electrical power, the mean of V × I at the ESC, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis.

![The A-weighted level against electrical power](charts/2026-12-21_1809_base05_37_level_against_power.svg)

**The level above 18 kHz against speed.** Each settled point's level above 18 kHz, above most adults' hearing: unweighted, from 18 kHz to the file's Nyquist frequency, 24 kHz at 48,000 a second, from its Welch power, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response. Nothing above the Nyquist frequency is recorded.

![The level above 18 kHz against speed](charts/2026-12-21_1809_base05_38_above_18khz_against_speed.svg)

### Sound per frequency

Each settled point's one-third-octave bands (IEC 61260-1, base ten), A-weighted, the mean in dB of its dwells: each band's power its bins' density × the bin width, from the same Welch power as the spectra, a bin straddling a band's edge shared in proportion, each bin weighted by the A-weighting its window's dB(A) comes from, so that each window's bands add up, by energy, to its A-weighted level. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The levels are in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. A band with no power is drawn at the scale's floor, one without a value left blank. The unweighted bands are in point_bands.csv.

**The A-weighted one-third-octave bands.** 25 settled points, in speed order; a colour every 5 dB from 5 to 95 dB(A).

![The A-weighted one-third-octave bands](charts/2026-12-21_1809_base05_39_third_octave_map.svg)

### Spectra per point

Each settled point's spectra, a chart each in speed order: above, each microphone's spectrum, the mean in dB of its dwells', each 1/24-octave band the loudest of its 2.93 Hz bands (Welch's method, Hann windows of 16,384 samples at 48 kHz overlapping by half), as the noise across the run is, from 20 Hz to the Nyquist frequency, 24 kHz at 48,000 a second, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the region above 18 kHz, above most adults' hearing, shaded: the microphones are specified to 15 kHz, so a level there reads low, by an amount the part does not specify. The tones at the point's mean speed as dashed rules. Below, its one-third-octave bands, A-weighted, as steps, each microphone's dB(A), its dwells' mean, in the legend. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly.

<details>
<summary>Spectra per point: 25 charts</summary>

**The point of 2200 RPM.** 2,200 RPM measured, 1 dwell.

![The point of 2200 RPM](charts/2026-12-21_1809_base05_40_point_spectrum.svg)

**The point of 2750 RPM.** 2,750 RPM measured, 1 dwell.

![The point of 2750 RPM](charts/2026-12-21_1809_base05_41_point_spectrum.svg)

**The point of 3700 RPM.** 3,700 RPM measured, 1 dwell.

![The point of 3700 RPM](charts/2026-12-21_1809_base05_42_point_spectrum.svg)

**The point of 4250 RPM.** 4,250 RPM measured, 1 dwell.

![The point of 4250 RPM](charts/2026-12-21_1809_base05_43_point_spectrum.svg)

**The point of 5200 RPM.** 5,201 RPM measured, 1 dwell.

![The point of 5200 RPM](charts/2026-12-21_1809_base05_44_point_spectrum.svg)

**The point of 5750 RPM.** 5,750 RPM measured, 1 dwell.

![The point of 5750 RPM](charts/2026-12-21_1809_base05_45_point_spectrum.svg)

**The point of 6700 RPM.** 6,700 RPM measured, 1 dwell.

![The point of 6700 RPM](charts/2026-12-21_1809_base05_46_point_spectrum.svg)

**The point of 7250 RPM.** 7,250 RPM measured, 1 dwell.

![The point of 7250 RPM](charts/2026-12-21_1809_base05_47_point_spectrum.svg)

**The point of 8200 RPM.** 8,200 RPM measured, 1 dwell.

![The point of 8200 RPM](charts/2026-12-21_1809_base05_48_point_spectrum.svg)

**The point of 8750 RPM.** 8,750 RPM measured, 1 dwell.

![The point of 8750 RPM](charts/2026-12-21_1809_base05_49_point_spectrum.svg)

**The point of 9700 RPM.** 9,699 RPM measured, 1 dwell.

![The point of 9700 RPM](charts/2026-12-21_1809_base05_50_point_spectrum.svg)

**The point of 10250 RPM.** 10,251 RPM measured, 1 dwell.

![The point of 10250 RPM](charts/2026-12-21_1809_base05_51_point_spectrum.svg)

**The point of 11200 RPM.** 11,199 RPM measured, 1 dwell.

![The point of 11200 RPM](charts/2026-12-21_1809_base05_52_point_spectrum.svg)

**The point of 11750 RPM.** 11,750 RPM measured, 1 dwell.

![The point of 11750 RPM](charts/2026-12-21_1809_base05_53_point_spectrum.svg)

**The point of 12700 RPM.** 12,700 RPM measured, 1 dwell.

![The point of 12700 RPM](charts/2026-12-21_1809_base05_54_point_spectrum.svg)

**The point of 13250 RPM.** 13,251 RPM measured, 1 dwell.

![The point of 13250 RPM](charts/2026-12-21_1809_base05_55_point_spectrum.svg)

**The point of 14200 RPM.** 14,200 RPM measured, 1 dwell.

![The point of 14200 RPM](charts/2026-12-21_1809_base05_56_point_spectrum.svg)

**The point of 14750 RPM.** 14,750 RPM measured, 1 dwell.

![The point of 14750 RPM](charts/2026-12-21_1809_base05_57_point_spectrum.svg)

**The point of 15700 RPM.** 15,702 RPM measured, 1 dwell.

![The point of 15700 RPM](charts/2026-12-21_1809_base05_58_point_spectrum.svg)

**The point of 16250 RPM.** 16,249 RPM measured, 1 dwell.

![The point of 16250 RPM](charts/2026-12-21_1809_base05_59_point_spectrum.svg)

**The point of 17200 RPM.** 17,200 RPM measured, 1 dwell.

![The point of 17200 RPM](charts/2026-12-21_1809_base05_60_point_spectrum.svg)

**The point of 17750 RPM.** 17,748 RPM measured, 1 dwell.

![The point of 17750 RPM](charts/2026-12-21_1809_base05_61_point_spectrum.svg)

**The point of 18700 RPM.** 18,701 RPM measured, 1 dwell.

![The point of 18700 RPM](charts/2026-12-21_1809_base05_62_point_spectrum.svg)

**The point of 19250 RPM.** 19,250 RPM measured, 1 dwell.

![The point of 19250 RPM](charts/2026-12-21_1809_base05_63_point_spectrum.svg)

**The point of 20000 RPM.** 19,999 RPM measured, 1 dwell.

![The point of 20000 RPM](charts/2026-12-21_1809_base05_64_point_spectrum.svg)

</details>

### The loudest point

The settled dwell with the greatest A-weighted level at any microphone, each level as the charts take it: its loads, its levels, its spectra and its tones.

- **Dwell:** `sweep 1, down leg, point 7 (10250 RPM)`, 10,251 RPM measured
- **Loads:** thrust 0.1 g; electrical power 1.8 W; 1.5 W less the ESC's idle draw; 0.06 g/W less idle
- **Levels:** top 86.2 dB(A), 94.9 dB unweighted; plane 89.7 dB(A), 98.9 dB unweighted; bottom 94.1 dB(A), 102.7 dB unweighted; the loudest at the bottom microphone

**Notes:**

* `a baseline has no propeller: the shaft's orders alone, no blade-passing tone`

**The loudest point's spectrum.** Welch's method over the whole recording, Hann windows of 16,384 samples at 48 kHz, as long at another rate, overlapping by half: the level in each band of 2.93 Hz, a tone at its own level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The tones from the measured speed, 10,251 RPM, as dashed rules.

![The loudest point's spectrum](charts/2026-12-21_1809_base05_65_loudest_spectrum.svg)

Each tone's level, the greatest band within 2 % of its frequency, and at least a band either side, at each microphone.

| Tone | Frequency (Hz) | top (dB) | plane (dB) | bottom (dB) |
|---|---:|---:|---:|---:|
| shaft | 170.8 | 60.3 | 68.8 | 77.4 |
| 2×shaft | 341.7 | 43.3 | 41.1 | 49.3 |
| 3×shaft | 512.5 | 48.2 | 48.3 | 47.7 |
| 4×shaft | 683.4 | 34.3 | 39.4 | 44.9 |
| 5×shaft | 854.2 | 34.7 | 35.2 | 40.0 |
| electrical | 1025.1 | 34.9 | 41.2 | 48.6 |

The strongest other peaks of the bottom microphone's spectrum, loudest first: each a band standing 6 dB or more above the floor around it, the median of the bands within a sixth of an octave either side, none within a listed tone's reach, and none within a louder peak's, as a tone spread by a wandering speed is one peak.

| Frequency (Hz) | Level (dB) | Against the shaft |
|---:|---:|---:|
| 6123.0 | 77.8 | 35.84 × shaft |
| 2042.0 | 62.9 | 11.95 × shaft |
| 120.1 | 62.8 | 0.70 × shaft |
| 4763.7 | 62.7 | 27.88 × shaft |
| 9134.8 | 58.4 | 53.47 × shaft |

### The noise across the run

Every recorded window in the order measured, 27 in all, one column each: the silence, each dwell, an unsettled or aborted one too, marked ×, and the silence after; a zero records nothing. The colour of each 1/24-octave band is the greatest of the bands of the window's spectrum that fall in it, from the same Hann windows as at the loudest point, 2.93 Hz each, so that the colours read on its spectrum's scale and a tone keeps its level at every frequency; broadband noise reads a dB or two above its level per band. One scale serves all the run's microphones, a colour every 5 dB from 10 dB, at or below its quietest band, to 90 dB, above its loudest, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); a band of zeros is drawn at the floor. Rules part the sweeps and, finer, the legs. On each dwell's column, short white marks at its shaft, BPF and 2×BPF from its measured speed, from the bottom up; the shaft's alone without blades.

**The top microphone's noise across the run.** 27 windows.

![The top microphone's noise across the run](charts/2026-12-21_1809_base05_66_noise_map_top.svg)

**The plane microphone's noise across the run.** 27 windows.

![The plane microphone's noise across the run](charts/2026-12-21_1809_base05_67_noise_map_plane.svg)

**The bottom microphone's noise across the run.** 27 windows.

![The bottom microphone's noise across the run](charts/2026-12-21_1809_base05_68_noise_map_bottom.svg)

### The wake

The wake is the SDP810's mean at the mouth -- the P+ barb's open end, facing up into the wake -- less its zero line, straight between the zeros either side of each dwell, × 966 ÷ p for the window's pressure p in hPa: Sensirion calibrates the part at 966 hPa, so in a room at p hPa it reads p ÷ 966 of the true pressure (protocol.md, "Analysis"), here × 0.9502 to 0.9503.

A baseline's wake is the motor's own, no propeller turning: it reads zero throughout, within ±0.5 Pa of its zero line at every dwell, as it should -- the probe in place and the probe lifted out read alike.

**The wake against speed.** Each dwell's wake, its legs and sweeps as the speed charts draw them, an unsettled dwell too.

![The wake against speed](charts/2026-12-21_1809_base05_69_wake_against_speed.svg)

**Each settled point**, the mean of its settled dwells over its legs and sweeps: the wake less its zero line, the correction at the point's pressure, the wake corrected, and the standard deviation of telemetry's 50 ms lines in each dwell, as read -- the wake's unsteadiness slower than about 10 Hz, the blades' passing averaged out by the lines; the room's pressure and the air's density.

<details>
<summary>The wake at each settled point: 25 rows</summary>

| Target (RPM) | Speed (RPM) | Less zero (Pa) | × 966 ÷ p | Wake (Pa) | Deviation as read (Pa) | Pressure (hPa) | Density (kg/m³) |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 2200 | 2200 | -0.001 | 0.9502 | -0.001 | 0.005 | 1016.67 | 1.1634 |
| 2750 | 2750 | 0.000 | 0.9502 | 0.000 | 0.006 | 1016.65 | 1.1613 |
| 3700 | 3700 | -0.001 | 0.9502 | -0.001 | 0.005 | 1016.65 | 1.1634 |
| 4250 | 4250 | -0.002 | 0.9502 | -0.002 | 0.006 | 1016.63 | 1.1614 |
| 5200 | 5201 | 0.004 | 0.9502 | 0.004 | 0.011 | 1016.64 | 1.1634 |
| 5750 | 5750 | 0.011 | 0.9502 | 0.010 | 0.011 | 1016.62 | 1.1615 |
| 6700 | 6700 | 0.012 | 0.9502 | 0.012 | 0.011 | 1016.62 | 1.1632 |
| 7250 | 7250 | 0.015 | 0.9502 | 0.014 | 0.013 | 1016.60 | 1.1614 |
| 8200 | 8200 | 0.019 | 0.9502 | 0.018 | 0.014 | 1016.61 | 1.1631 |
| 8750 | 8750 | 0.022 | 0.9502 | 0.021 | 0.017 | 1016.59 | 1.1614 |
| 9700 | 9699 | 0.008 | 0.9502 | 0.007 | 0.018 | 1016.61 | 1.1630 |
| 10250 | 10251 | 0.014 | 0.9502 | 0.013 | 0.023 | 1016.59 | 1.1615 |
| 11200 | 11199 | 0.005 | 0.9502 | 0.005 | 0.022 | 1016.60 | 1.1631 |
| 11750 | 11750 | 0.004 | 0.9502 | 0.004 | 0.024 | 1016.58 | 1.1616 |
| 12700 | 12700 | -0.001 | 0.9502 | -0.001 | 0.027 | 1016.59 | 1.1631 |
| 13250 | 13251 | -0.005 | 0.9503 | -0.005 | 0.026 | 1016.57 | 1.1617 |
| 14200 | 14200 | -0.006 | 0.9502 | -0.006 | 0.030 | 1016.58 | 1.1630 |
| 14750 | 14750 | -0.006 | 0.9503 | -0.006 | 0.031 | 1016.57 | 1.1619 |
| 15700 | 15702 | -0.012 | 0.9502 | -0.011 | 0.033 | 1016.59 | 1.1629 |
| 16250 | 16249 | 0.027 | 0.9502 | 0.025 | 0.040 | 1016.58 | 1.1620 |
| 17200 | 17200 | 0.037 | 0.9502 | 0.035 | 0.039 | 1016.59 | 1.1627 |
| 17750 | 17748 | 0.041 | 0.9503 | 0.039 | 0.040 | 1016.57 | 1.1621 |
| 18700 | 18701 | 0.047 | 0.9502 | 0.045 | 0.047 | 1016.59 | 1.1627 |
| 19250 | 19250 | 0.059 | 0.9502 | 0.056 | 0.046 | 1016.58 | 1.1621 |
| 20000 | 19999 | 0.052 | 0.9503 | 0.050 | 0.050 | 1016.57 | 1.1625 |

</details>

### Vibration

Each dwell's vibration, each axis's RMS less its mean in mg, in the stand's axes as the board wrote them: points.csv's, the analyzer's own from the dwell's file under vibration/ where it read one. It is the stand's safety view: a print that cracks or a seat that loosens shakes here first. A dwell some of whose samples sit at the sensor's rail, ±16 g, its full scale, was clipped there, so its RMS reads low: a lower bound, marked with an open triangle in the charts and ≥ in the table, with the share of its samples at the rail, counted on each axis in its file; where the analyzer read no file for it, the board's `vibration_full_scale` warning inside its window marks all three of its axes so, as the warning names no axis and counts no sample, its share then "warned". The largest: y 5,568 mg at 19,250 RPM, `sweep 1, down leg, point 1 (19250 RPM)`. No dwell reached the rail.

The run's watch and ceiling: neither: config.json has no `vibration` member, as an experiment begun on a firmware before the vibration's watch and ceiling. With no ceiling, the table's column of it is a dash. The watch's column is its largest excursion in the dwell as a share of its band, points.csv's, 1 at the band's edge, where the rule fires once held.

**The vibration against speed.** Each axis's RMS in mg against the speed, a panel each, on a logarithmic scale, the legs apart, a dwell that did not settle a ×; a value whose dwell reached the rail marked with an open triangle, a lower bound.

![The vibration against speed](charts/2026-12-21_1809_base05_70_vibration_against_speed.svg)

Each dwell's vibration, the ones that did not settle too: each axis's RMS in mg, ≥ where it is a lower bound, and each such axis's share of its samples at the rail, in %; the highest axis against the ceiling, and the watch's largest excursion as a share of its band.

<details>
<summary>The vibration of each dwell: 25 rows</summary>

| Point | Speed (RPM) | Thrust (g) | x (mg) | y (mg) | z (mg) | At the rail (%) | Highest, % of the ceiling | Watch (share) | Flags |
|---|---:|---:|---:|---:|---:|---|---|---:|---|
| `sweep 1, up leg, point 1 (2200 RPM)` | 2200 | 0.0 (-0.4 to 0.0) | 60 | 181 | 32 | – | – | – |  |
| `sweep 1, up leg, point 2 (3700 RPM)` | 3700 | 0.0 (-0.4 to 0.0) | 75 | 105 | 31 | – | – | – |  |
| `sweep 1, up leg, point 3 (5200 RPM)` | 5201 | -0.1 (-0.4 to 0.0) | 92 | 281 | 127 | – | – | – |  |
| `sweep 1, up leg, point 4 (6700 RPM)` | 6700 | -0.1 (-0.4 to 0.0) | 61 | 224 | 96 | – | – | – |  |
| `sweep 1, up leg, point 5 (8200 RPM)` | 8200 | -0.1 (-0.4 to 0.1) | 76 | 266 | 106 | – | – | – |  |
| `sweep 1, up leg, point 6 (9700 RPM)` | 9699 | -0.1 (-0.3 to 0.1) | 113 | 385 | 167 | – | – | – |  |
| `sweep 1, up leg, point 7 (11200 RPM)` | 11199 | 0.0 (-0.3 to 0.2) | 156 | 632 | 188 | – | – | – |  |
| `sweep 1, up leg, point 8 (12700 RPM)` | 12700 | 0.0 (-0.2 to 0.2) | 168 | 752 | 246 | – | – | – |  |
| `sweep 1, up leg, point 9 (14200 RPM)` | 14200 | 0.0 (-0.2 to 0.2) | 372 | 1,153 | 526 | – | – | – |  |
| `sweep 1, up leg, point 10 (15700 RPM)` | 15702 | 0.0 (-0.2 to 0.2) | 352 | 2,669 | 936 | – | – | – |  |
| `sweep 1, up leg, point 11 (17200 RPM)` | 17200 | 0.0 (-0.1 to 0.3) | 704 | 4,357 | 1,053 | – | – | – |  |
| `sweep 1, up leg, point 12 (18700 RPM)` | 18701 | 0.0 (-0.1 to 0.3) | 1,404 | 5,307 | 992 | – | – | – |  |
| `sweep 1, up leg, point 13 (20000 RPM)` | 19999 | 0.0 (0.0 to 0.4) | 1,412 | 4,616 | 975 | – | – | – |  |
| `sweep 1, down leg, point 1 (19250 RPM)` | 19250 | 0.03 | 1,438 | 5,568 | 1,073 | – | – | – |  |
| `sweep 1, down leg, point 2 (17750 RPM)` | 17748 | 0.07 | 981 | 4,829 | 982 | – | – | – |  |
| `sweep 1, down leg, point 3 (16250 RPM)` | 16249 | 0.05 | 409 | 3,267 | 979 | – | – | – |  |
| `sweep 1, down leg, point 4 (14750 RPM)` | 14750 | 0.06 | 369 | 1,843 | 773 | – | – | – |  |
| `sweep 1, down leg, point 5 (13250 RPM)` | 13251 | 0.09 | 231 | 914 | 394 | – | – | – |  |
| `sweep 1, down leg, point 6 (11750 RPM)` | 11750 | 0.10 | 152 | 671 | 224 | – | – | – |  |
| `sweep 1, down leg, point 7 (10250 RPM)` | 10251 | 0.09 | 135 | 564 | 201 | – | – | – |  |
| `sweep 1, down leg, point 8 (8750 RPM)` | 8750 | 0.08 | 89 | 323 | 135 | – | – | – |  |
| `sweep 1, down leg, point 9 (7250 RPM)` | 7250 | 0.07 | 74 | 222 | 89 | – | – | – |  |
| `sweep 1, down leg, point 10 (5750 RPM)` | 5750 | 0.06 | 105 | 224 | 196 | – | – | – |  |
| `sweep 1, down leg, point 11 (4250 RPM)` | 4250 | 0.04 | 131 | 147 | 32 | – | – | – |  |
| `sweep 1, down leg, point 12 (2750 RPM)` | 2750 | 0.03 | 68 | 134 | 26 | – | – | – |  |

</details>

### The dwells and the silences

The analyzer's values, from telemetry.csv and the WAV files; a dry run's speed is points.csv's, simulated. Thrust and the power less the ESC's idle draw from the zero line, and g/W the one over the other, where that power is above zero; the wake from the zero line × 966 ÷ p, a dwell's alone. Where the cell's zero moved by more than 0.1 g between the two zeros either side of a dwell, a thrust is given with, in brackets, the least and the greatest its zeros allow: its thrust against the zero before alone and against the zero after alone, between which the true one lies, as the zero may have moved at any moment between its readings; the zero line's thrust lies between them, but in their middle only for a dwell midway between the zeros. A point's range is the mean of its dwells', a value made from the thrust -- g/W, a delta, a percentage -- has its range moved with it, a delta taking both runs' ranges, and each is given to the decimals half the range's width is worth.

| Point | Speed (RPM) | Thrust (g) | Power (W) | Less idle (W) | Current (A) | Supply (V) | g/W less idle | top dB(A) | plane dB(A) | bottom dB(A) | Wake (Pa) | ESC (°C) | Flags | Check |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `the silence` | – | – | 0.213 | – | 0.0234 | 9.1318 | – | 61.25 | 61.71 | 64.82 | – | – |  | ✓ |
| `sweep 1, up leg, point 1 (2200 RPM)` | 2199.9 | 0.0 (-0.4 to 0.0) | 0.540 | 0.325 | 0.0592 | 9.1291 | -0.050 | 72.51 | 78.95 | 73.23 | -0.001 | 34.7 |  | ✓ |
| `sweep 1, up leg, point 2 (3700 RPM)` | 3700.0 | 0.0 (-0.4 to 0.0) | 0.787 | 0.571 | 0.0862 | 9.1254 | -0.063 | 79.47 | 83.85 | 82.66 | -0.001 | 35.1 |  | ✓ |
| `sweep 1, up leg, point 3 (5200 RPM)` | 5201.0 | -0.1 (-0.4 to 0.0) | 1.027 | 0.812 | 0.1126 | 9.1228 | -0.069 | 84.30 | 87.23 | 83.27 | 0.004 | 35.1 |  | ✓ |
| `sweep 1, up leg, point 4 (6700 RPM)` | 6700.0 | -0.1 (-0.4 to 0.0) | 1.253 | 1.038 | 0.1374 | 9.1187 | -0.063 | 87.11 | 90.20 | 86.84 | 0.012 | 35.2 |  | ✓ |
| `sweep 1, up leg, point 5 (8200 RPM)` | 8199.8 | -0.1 (-0.4 to 0.1) | 1.496 | 1.282 | 0.1642 | 9.1144 | -0.057 | 85.29 | 87.86 | 88.67 | 0.018 | 35.3 |  | ✓ |
| `sweep 1, up leg, point 6 (9700 RPM)` | 9698.9 | -0.1 (-0.3 to 0.1) | 1.734 | 1.519 | 0.1902 | 9.1121 | -0.044 | 81.95 | 87.83 | 90.78 | 0.007 | 36.0 |  | ✓ |
| `sweep 1, up leg, point 7 (11200 RPM)` | 11199.5 | 0.0 (-0.3 to 0.2) | 2.080 | 1.866 | 0.2284 | 9.1074 | -0.023 | 87.60 | 88.93 | 90.70 | 0.005 | 36.0 |  | ✓ |
| `sweep 1, up leg, point 8 (12700 RPM)` | 12700.3 | 0.0 (-0.2 to 0.2) | 2.309 | 2.095 | 0.2536 | 9.1049 | -0.018 | 87.12 | 88.94 | 88.27 | -0.001 | 36.3 |  | ✓ |
| `sweep 1, up leg, point 9 (14200 RPM)` | 14200.0 | 0.0 (-0.2 to 0.2) | 2.476 | 2.262 | 0.2720 | 9.1027 | -0.021 | 89.32 | 88.69 | 89.40 | -0.006 | 36.5 |  | ✓ |
| `sweep 1, up leg, point 10 (15700 RPM)` | 15701.8 | 0.0 (-0.2 to 0.2) | 2.640 | 2.427 | 0.2901 | 9.1005 | -0.018 | 84.01 | 85.60 | 86.58 | -0.011 | 36.6 |  | ✓ |
| `sweep 1, up leg, point 11 (17200 RPM)` | 17200.5 | 0.0 (-0.1 to 0.3) | 2.821 | 2.608 | 0.3101 | 9.0966 | -0.001 | 88.41 | 90.57 | 89.88 | 0.035 | 36.8 |  | ✓ |
| `sweep 1, up leg, point 12 (18700 RPM)` | 18700.7 | 0.0 (-0.1 to 0.3) | 2.970 | 2.757 | 0.3265 | 9.0962 | 0.004 | 81.89 | 84.35 | 85.69 | 0.045 | 37.3 |  | ✓ |
| `sweep 1, up leg, point 13 (20000 RPM)` | 19998.9 | 0.0 (0.0 to 0.4) | 3.089 | 2.876 | 0.3396 | 9.0951 | 0.006 | 80.77 | 82.23 | 84.88 | 0.050 | 37.5 |  | ✓ |
| `sweep 1, down leg, point 1 (19250 RPM)` | 19250.0 | 0.026 | 3.089 | 2.877 | 0.3397 | 9.0935 | 0.009 | 78.12 | 80.64 | 84.24 | 0.056 | 37.4 |  | ✓ |
| `sweep 1, down leg, point 2 (17750 RPM)` | 17748.1 | 0.065 | 2.873 | 2.661 | 0.3159 | 9.0956 | 0.024 | 82.93 | 89.52 | 89.88 | 0.039 | 37.3 |  | ✓ |
| `sweep 1, down leg, point 3 (16250 RPM)` | 16249.1 | 0.046 | 2.639 | 2.427 | 0.2901 | 9.0987 | 0.019 | 79.74 | 87.06 | 85.82 | 0.025 | 37.3 |  | ✓ |
| `sweep 1, down leg, point 4 (14750 RPM)` | 14750.3 | 0.056 | 2.422 | 2.211 | 0.2662 | 9.1018 | 0.025 | 88.27 | 86.02 | 87.01 | -0.006 | 37.3 |  | ✓ |
| `sweep 1, down leg, point 5 (13250 RPM)` | 13251.0 | 0.086 | 2.214 | 2.002 | 0.2432 | 9.1045 | 0.043 | 88.75 | 89.31 | 90.32 | -0.005 | 37.6 |  | ✓ |
| `sweep 1, down leg, point 6 (11750 RPM)` | 11750.3 | 0.098 | 1.987 | 1.775 | 0.2181 | 9.1085 | 0.055 | 89.85 | 93.59 | 92.23 | 0.004 | 37.5 |  | ✓ |
| `sweep 1, down leg, point 7 (10250 RPM)` | 10250.7 | 0.090 | 1.760 | 1.548 | 0.1932 | 9.1096 | 0.058 | 86.18 | 89.74 | 94.06 | 0.013 | 37.0 |  | ✓ |
| `sweep 1, down leg, point 8 (8750 RPM)` | 8750.0 | 0.084 | 1.500 | 1.288 | 0.1646 | 9.1135 | 0.065 | 80.35 | 88.83 | 82.96 | 0.021 | 37.3 |  | ✓ |
| `sweep 1, down leg, point 9 (7250 RPM)` | 7250.0 | 0.069 | 1.340 | 1.128 | 0.1470 | 9.1165 | 0.061 | 84.58 | 88.61 | 86.94 | 0.014 | 37.3 |  | ✓ |
| `sweep 1, down leg, point 10 (5750 RPM)` | 5749.6 | 0.057 | 1.083 | 0.871 | 0.1188 | 9.1192 | 0.066 | 82.87 | 83.93 | 84.30 | 0.010 | 37.1 |  | ✓ |
| `sweep 1, down leg, point 11 (4250 RPM)` | 4249.9 | 0.043 | 0.849 | 0.637 | 0.0931 | 9.1216 | 0.068 | 74.55 | 80.37 | 79.92 | -0.002 | 37.2 |  | ✓ |
| `sweep 1, down leg, point 12 (2750 RPM)` | 2750.5 | 0.027 | 0.615 | 0.403 | 0.0674 | 9.1251 | 0.068 | 69.87 | 73.57 | 76.20 | 0.000 | 37.0 |  | ✓ |
| `the silence after` | – | -0.009 | 0.208 | – | 0.0228 | 9.1308 | – | 61.25 | 62.22 | 64.89 | – | – |  | ✓ |

### The room

Each microphone's A-weighted level in the silence before the sweeps and in the silence after them, from the WAV files, less the position's offset; the floor is their energy mean, or one silence's level alone, and more than 3 dB between them is a change.

| Microphone | The silence dB(A) | The silence after dB(A) | Change (dB) | Floor dB(A) | Changed |
|---|---:|---:|---:|---:|---|
| top | 61.25 | 61.25 | +0.00 | 61.25 | no |
| plane | 61.71 | 62.22 | +0.51 | 61.97 | no |
| bottom | 64.82 | 64.89 | +0.06 | 64.85 | no |

### The room's air

Each window's air, the means of the BMP280's and the SHT45's reads inside it, the pressure with the BMP280's offset from a weather station (`calibration.room_pressure_offset_pa`), and the air's density from them by CIPM-2007 (Picard and others); an input that is missing is replaced alone, standard pressure for the BMP280's, config.json's temperature for the SHT45's, and 50 % humidity, as the last column says.

| Window | Pressure (hPa) | Temperature (°C) | Humidity (%) | Density (kg/m³) | From |
|---|---:|---:|---:|---:|---|
| `the silence` | 1016.68 | 29.04 | 50.08 | 1.1636 | measured |
| `sweep 1, the zero before` | 1016.67 | 29.07 | 49.85 | 1.1635 | measured |
| `sweep 1, up leg, point 1 (2200 RPM)` | 1016.67 | 29.09 | 49.84 | 1.1634 | measured |
| `sweep 1, up leg, point 2 (3700 RPM)` | 1016.65 | 29.11 | 49.77 | 1.1634 | measured |
| `sweep 1, up leg, point 3 (5200 RPM)` | 1016.64 | 29.11 | 49.65 | 1.1634 | measured |
| `sweep 1, up leg, point 4 (6700 RPM)` | 1016.62 | 29.13 | 49.66 | 1.1632 | measured |
| `sweep 1, up leg, point 5 (8200 RPM)` | 1016.61 | 29.16 | 49.72 | 1.1631 | measured |
| `sweep 1, up leg, point 6 (9700 RPM)` | 1016.61 | 29.17 | 49.74 | 1.1630 | measured |
| `sweep 1, up leg, point 7 (11200 RPM)` | 1016.60 | 29.16 | 49.72 | 1.1631 | measured |
| `sweep 1, up leg, point 8 (12700 RPM)` | 1016.59 | 29.16 | 49.77 | 1.1631 | measured |
| `sweep 1, up leg, point 9 (14200 RPM)` | 1016.58 | 29.18 | 49.83 | 1.1630 | measured |
| `sweep 1, up leg, point 10 (15700 RPM)` | 1016.59 | 29.20 | 49.85 | 1.1629 | measured |
| `sweep 1, up leg, point 11 (17200 RPM)` | 1016.59 | 29.23 | 49.84 | 1.1627 | measured |
| `sweep 1, up leg, point 12 (18700 RPM)` | 1016.59 | 29.24 | 49.76 | 1.1627 | measured |
| `sweep 1, up leg, point 13 (20000 RPM)` | 1016.57 | 29.28 | 49.75 | 1.1625 | measured |
| `sweep 1, the zero at the turn` | 1016.57 | 29.33 | 49.68 | 1.1623 | measured |
| `sweep 1, down leg, point 1 (19250 RPM)` | 1016.58 | 29.37 | 49.73 | 1.1621 | measured |
| `sweep 1, down leg, point 2 (17750 RPM)` | 1016.57 | 29.37 | 49.79 | 1.1621 | measured |
| `sweep 1, down leg, point 3 (16250 RPM)` | 1016.58 | 29.40 | 49.76 | 1.1620 | measured |
| `sweep 1, down leg, point 4 (14750 RPM)` | 1016.57 | 29.42 | 49.87 | 1.1619 | measured |
| `sweep 1, down leg, point 5 (13250 RPM)` | 1016.57 | 29.46 | 49.79 | 1.1617 | measured |
| `sweep 1, down leg, point 6 (11750 RPM)` | 1016.58 | 29.50 | 49.57 | 1.1616 | measured |
| `sweep 1, down leg, point 7 (10250 RPM)` | 1016.59 | 29.53 | 49.57 | 1.1615 | measured |
| `sweep 1, down leg, point 8 (8750 RPM)` | 1016.59 | 29.54 | 49.56 | 1.1614 | measured |
| `sweep 1, down leg, point 9 (7250 RPM)` | 1016.60 | 29.56 | 49.61 | 1.1614 | measured |
| `sweep 1, down leg, point 10 (5750 RPM)` | 1016.62 | 29.54 | 49.58 | 1.1615 | measured |
| `sweep 1, down leg, point 11 (4250 RPM)` | 1016.63 | 29.55 | 49.62 | 1.1614 | measured |
| `sweep 1, down leg, point 12 (2750 RPM)` | 1016.65 | 29.58 | 49.62 | 1.1613 | measured |
| `sweep 1, the zero after` | 1016.65 | 29.60 | 49.56 | 1.1612 | measured |
| `the silence after` | 1016.64 | 29.62 | 49.56 | 1.1612 | measured |

### The zeros

Each zero's cell mean, its drift since the zero before, the armed ESC's idle current and the wake's pressure at rest.

| Zero | Cell mean (counts) | Drift (g) | Idle current (A) | Wake (Pa) | Flags | Check |
|---|---:|---:|---:|---:|---|---|
| `sweep 1, the zero before` | -223979.0 | – | 0.0237 | -0.041 |  | ✓ |
| `sweep 1, the zero at the turn` | -216056.2 | 0.4210 | 0.0233 | -0.041 |  | ✓ |
| `sweep 1, the zero after` | -216000.6 | 0.0030 | 0.0232 | -0.042 | `zero_drift` | ✓ |

### Events

| Time | Kind | Client | Text |
|---|---|---|---|
| 18:09:38 | `reply` | `usb` | `check level=warning code=weighed_mass text=the weighed mass, -1.65 g, is under -0.5 g: a lead caught, or a stale calibration` |
| 18:09:39 | `event` |  | `event time_us=16432701 kind=start text=baseline base05: 1 sweep of 13 points up and 12 down, dwell 10 s` |
| 18:09:39 | `event` |  | `event time_us=16759752 kind=silence text=the silence, 10 s` |
| 18:09:49 | `event` |  | `event time_us=27130695 kind=sweep text=sweep 1 of 1` |
| 18:09:50 | `warning` |  | `warning time_us=27761649 code=card_slow text=experiments/2026-12-21_1809_base05/audio/silence_plane.wav took 526 ms to write` |
| 18:11:27 | `warning` |  | `warning time_us=124827351 code=card_slow text=experiments/2026-12-21_1809_base05/audio/sweep1_up_06_bottom.wav took 527 ms to write` |
| 18:11:40 | `warning` |  | `warning time_us=138339008 code=card_slow text=experiments/2026-12-21_1809_base05/audio/sweep1_up_07_plane.wav took 548 ms to write` |
| 18:11:41 | `warning` |  | `warning time_us=138961319 code=card_slow text=experiments/2026-12-21_1809_base05/audio/sweep1_up_07_top.wav took 616 ms to write` |
| 18:11:42 | `warning` |  | `warning time_us=139531707 code=card_slow text=experiments/2026-12-21_1809_base05/audio/sweep1_up_07_bottom.wav took 565 ms to write` |
| 18:11:54 | `warning` |  | `warning time_us=152353234 code=card_slow text=experiments/2026-12-21_1809_base05/audio/sweep1_up_08_plane.wav took 620 ms to write` |
| 18:11:55 | `warning` |  | `warning time_us=152907034 code=card_slow text=experiments/2026-12-21_1809_base05/audio/sweep1_up_08_top.wav took 547 ms to write` |
| 18:13:04 | `event` |  | `event time_us=221491194 kind=turn text=sweep 1 of 1: the up leg ends at 20000 RPM` |
| 18:13:53 | `warning` |  | `warning time_us=271230653 code=card_slow text=experiments/2026-12-21_1809_base05/audio/sweep1_down_01_bottom.wav took 619 ms to write` |
| 18:14:07 | `warning` |  | `warning time_us=285297228 code=card_slow text=experiments/2026-12-21_1809_base05/audio/sweep1_down_02_plane.wav took 564 ms to write` |
| 18:14:08 | `warning` |  | `warning time_us=285936627 code=card_slow text=experiments/2026-12-21_1809_base05/audio/sweep1_down_02_top.wav took 632 ms to write` |
| 18:14:09 | `warning` |  | `warning time_us=286514295 code=card_slow text=experiments/2026-12-21_1809_base05/audio/sweep1_down_02_bottom.wav took 571 ms to write` |
| 18:15:51 | `warning` |  | `warning time_us=389033134 code=card_slow text=experiments/2026-12-21_1809_base05/audio/sweep1_down_09_plane.wav took 539 ms to write` |
| 18:15:52 | `warning` |  | `warning time_us=389629279 code=card_slow text=experiments/2026-12-21_1809_base05/audio/sweep1_down_09_top.wav took 591 ms to write` |
| 18:16:06 | `warning` |  | `warning time_us=403573756 code=card_slow text=experiments/2026-12-21_1809_base05/audio/sweep1_down_10_plane.wav took 641 ms to write` |
| 18:16:06 | `warning` |  | `warning time_us=404175207 code=card_slow text=experiments/2026-12-21_1809_base05/audio/sweep1_down_10_top.wav took 595 ms to write` |
| 18:16:07 | `warning` |  | `warning time_us=404827070 code=card_slow text=experiments/2026-12-21_1809_base05/audio/sweep1_down_10_bottom.wav took 646 ms to write` |
| 18:16:43 | `event` |  | `event time_us=441116694 kind=zero_drift text=sweep 1 of 1: the zeros are more than 0.1 g apart` |
| 18:16:46 | `event` |  | `event time_us=444403705 kind=silence text=the silence after the sweeps, 10 s` |
| 18:16:57 | `event` |  | `event time_us=454808772 kind=done text=done: 1 sweep; the room's floor, the energy mean of the two silences: top 61.3, plane 62.0, bottom 64.9 dB(A), the two within 3 dB of each other` |
| 18:16:58 | `event` |  | `event time_us=455850694 kind=report text=2026-12-21_1809_base05: results.json not written, 56 KB free: report id=2026-12-21_1809_base05 writes it later` |

---

The check: a mean agrees within 0.01 % or 0.001 of its unit near zero, widened by half the last digit points.csv printed; a level within 0.01 dB (`doc/analysis.md`, "The analyzer"). points.csv's thrust, idle draw and wake are held against the zero they agree with, as each experiment's section says: the last zero before each window (the engine's decision D2), as the board writes them, where both rules or neither agree, or the zero line, straight between the zeros either side; the charts draw the zero line. Levels through the board's A-weighting, its filter given the file's first half second, turned about a quadratic fitted to its first millisecond, as the history no file holds. A window is worked out only from its own boot's lines, all of them there; one that cannot be is named as not checked, and leaves the check partly done, never trusted. The board's results.json, where a folder holds one, is held to the analyzer's own functions fed the numbers points.csv printed: a number within half a unit in the sixth significant digit it printed. g/W is thrust over the power less the ESC's idle draw, both from the zero line. This first cut sets each settled point against its base at equal speed, thrust and electrical power, its levels, one-third-octave bands, level above 18 kHz and tones, with verdicts that join loudness and efficiency; it gives each settled point's spectra, the loudest point's spectra and tones against the base's dwell at equal speed and the noise across the run in 1/24-octave bands; it leaves out the 95 % intervals, the orders and the synchronous average, the cepstrum, the targets (`--thrust`, `--power`), the Pareto view, the backgrounds' corrections and the psychoacoustics of `doc/analysis.md`.
