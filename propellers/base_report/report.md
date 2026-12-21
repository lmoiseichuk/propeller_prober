# Propeller analysis

propeller_prober's analyzer 0.10.0, a first cut, made 2026-12-21T18:34:01-05:00: 1 experiment(s) and 0 loose recording(s) from `propellers/base_data`.

## Experiments

| Experiment | Kind | Dry run | State | The board's numbers | Its results.json | Files | The room | Base | At equal thrust |
|---|---|---|---|---|---|---|---|---|---|
| [`2026-12-21_1809_base05`](#2026-12-21_1809_base05) | `baseline` | no | `done` | ✓ trusted | ✓ agrees | ✓ | steady |  | — |

## `2026-12-21_1809_base05`

- **Kind:** `baseline`
- **Name:** `base05`
- **State:** `done`
- **Firmware:** `0.1.3671f96`
- **Started:** `2026-12-21T18:09:38-05:00`
- **Sweeps:** `1`
- **Dwell:** `10 s`
- **Where:** `propellers/base_data`
- **Sensors:** cell: calibrated; wake: `SDP810-500Pa`; vibration: yes; microphones: `top, plane, bottom`
- **Supply:** 9,133 mV, near the 9 V setting; the charger 3,000 mA; the motor's unloaded top 26,486 RPM (kv × V)
- **Limits at the experiment's voltage:** the throttle ceiling 1866 of 1999 (while armed, the board works it out again at each INA226 result from the loaded voltage, so under load it was higher by the supply's sag); the soft limit 20.55 W; the range rule at 101.67 g lifting, -78.33 g pushing; the force stop at 121.67 g lifting, -98.33 g pushing; the cell rated 100 g; the propeller weighed -1.652 g
- **Room's floor:** top 61.3, plane 62.0, bottom 64.9 dB(A), the energy mean of the two silences
- **kv measured:** `3,213 RPM/V, over the upper 13 of its 25 settled points; it ran with 2,900 (nominal), +10.8 %`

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

### Against speed

**Thrust against speed.** Thrust from the zero line, straight between the zeros either side of each dwell.

![Thrust against speed](charts/2026-12-21_1809_base05_01_thrust_against_speed.svg)

**Electrical power against speed.** The mean of V × I at the ESC, from the INA226's results in each window.

![Electrical power against speed](charts/2026-12-21_1809_base05_02_power_against_speed.svg)

**The top microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps.

![The top microphone's A-weighted level against speed](charts/2026-12-21_1809_base05_03_sound_top_against_speed.svg)

**The plane microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps.

![The plane microphone's A-weighted level against speed](charts/2026-12-21_1809_base05_04_sound_plane_against_speed.svg)

**The bottom microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps.

![The bottom microphone's A-weighted level against speed](charts/2026-12-21_1809_base05_05_sound_bottom_against_speed.svg)

### Loudness against thrust and power

Not drawn against thrust: a baseline makes no thrust, so its cell reads only its own noise.

**The A-weighted level against electrical power.** Each settled point's A-weighted level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its electrical power, the mean of V × I at the ESC, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis.

![The A-weighted level against electrical power](charts/2026-12-21_1809_base05_06_level_against_power.svg)

**The level above 18 kHz against speed.** Each settled point's level above 18 kHz, above most adults' hearing: unweighted, from 18 kHz to the file's Nyquist frequency, 24 kHz at 48,000 a second, from its Welch power, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response. Nothing above the Nyquist frequency is recorded.

![The level above 18 kHz against speed](charts/2026-12-21_1809_base05_07_above_18khz_against_speed.svg)

### Sound per frequency

Each settled point's one-third-octave bands (IEC 61260-1, base ten), A-weighted, the mean in dB of its dwells: each band's power its bins' density × the bin width, from the same Welch power as the spectra, a bin straddling a band's edge shared in proportion, each bin weighted by the A-weighting its window's dB(A) comes from, so that each window's bands add up, by energy, to its A-weighted level. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The levels are in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. A band with no power is drawn at the scale's floor, one without a value left blank. The unweighted bands are in point_bands.csv.

**The A-weighted one-third-octave bands.** 25 settled points, in speed order; a colour every 5 dB from 5 to 95 dB(A).

![The A-weighted one-third-octave bands](charts/2026-12-21_1809_base05_08_third_octave_map.svg)

### Spectra per point

Each settled point's spectra, a chart each in speed order: above, each microphone's spectrum, the mean in dB of its dwells', each 1/24-octave band the loudest of its 2.93 Hz bands (Welch's method, Hann windows of 16,384 samples at 48 kHz overlapping by half), as the noise across the run is, from 20 Hz to the Nyquist frequency, 24 kHz at 48,000 a second, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the region above 18 kHz, above most adults' hearing, shaded: the microphones are specified to 15 kHz, so a level there reads low, by an amount the part does not specify. The tones at the point's mean speed as dashed rules. Below, its one-third-octave bands, A-weighted, as steps, each microphone's dB(A), its dwells' mean, in the legend. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly.

<details>
<summary>Spectra per point: 25 charts</summary>

**The point of 2200 RPM.** 2,200 RPM measured, 1 dwell.

![The point of 2200 RPM](charts/2026-12-21_1809_base05_09_point_spectrum.svg)

**The point of 2750 RPM.** 2,750 RPM measured, 1 dwell.

![The point of 2750 RPM](charts/2026-12-21_1809_base05_10_point_spectrum.svg)

**The point of 3700 RPM.** 3,700 RPM measured, 1 dwell.

![The point of 3700 RPM](charts/2026-12-21_1809_base05_11_point_spectrum.svg)

**The point of 4250 RPM.** 4,250 RPM measured, 1 dwell.

![The point of 4250 RPM](charts/2026-12-21_1809_base05_12_point_spectrum.svg)

**The point of 5200 RPM.** 5,201 RPM measured, 1 dwell.

![The point of 5200 RPM](charts/2026-12-21_1809_base05_13_point_spectrum.svg)

**The point of 5750 RPM.** 5,750 RPM measured, 1 dwell.

![The point of 5750 RPM](charts/2026-12-21_1809_base05_14_point_spectrum.svg)

**The point of 6700 RPM.** 6,700 RPM measured, 1 dwell.

![The point of 6700 RPM](charts/2026-12-21_1809_base05_15_point_spectrum.svg)

**The point of 7250 RPM.** 7,250 RPM measured, 1 dwell.

![The point of 7250 RPM](charts/2026-12-21_1809_base05_16_point_spectrum.svg)

**The point of 8200 RPM.** 8,200 RPM measured, 1 dwell.

![The point of 8200 RPM](charts/2026-12-21_1809_base05_17_point_spectrum.svg)

**The point of 8750 RPM.** 8,750 RPM measured, 1 dwell.

![The point of 8750 RPM](charts/2026-12-21_1809_base05_18_point_spectrum.svg)

**The point of 9700 RPM.** 9,699 RPM measured, 1 dwell.

![The point of 9700 RPM](charts/2026-12-21_1809_base05_19_point_spectrum.svg)

**The point of 10250 RPM.** 10,251 RPM measured, 1 dwell.

![The point of 10250 RPM](charts/2026-12-21_1809_base05_20_point_spectrum.svg)

**The point of 11200 RPM.** 11,199 RPM measured, 1 dwell.

![The point of 11200 RPM](charts/2026-12-21_1809_base05_21_point_spectrum.svg)

**The point of 11750 RPM.** 11,750 RPM measured, 1 dwell.

![The point of 11750 RPM](charts/2026-12-21_1809_base05_22_point_spectrum.svg)

**The point of 12700 RPM.** 12,700 RPM measured, 1 dwell.

![The point of 12700 RPM](charts/2026-12-21_1809_base05_23_point_spectrum.svg)

**The point of 13250 RPM.** 13,251 RPM measured, 1 dwell.

![The point of 13250 RPM](charts/2026-12-21_1809_base05_24_point_spectrum.svg)

**The point of 14200 RPM.** 14,200 RPM measured, 1 dwell.

![The point of 14200 RPM](charts/2026-12-21_1809_base05_25_point_spectrum.svg)

**The point of 14750 RPM.** 14,750 RPM measured, 1 dwell.

![The point of 14750 RPM](charts/2026-12-21_1809_base05_26_point_spectrum.svg)

**The point of 15700 RPM.** 15,702 RPM measured, 1 dwell.

![The point of 15700 RPM](charts/2026-12-21_1809_base05_27_point_spectrum.svg)

**The point of 16250 RPM.** 16,249 RPM measured, 1 dwell.

![The point of 16250 RPM](charts/2026-12-21_1809_base05_28_point_spectrum.svg)

**The point of 17200 RPM.** 17,200 RPM measured, 1 dwell.

![The point of 17200 RPM](charts/2026-12-21_1809_base05_29_point_spectrum.svg)

**The point of 17750 RPM.** 17,748 RPM measured, 1 dwell.

![The point of 17750 RPM](charts/2026-12-21_1809_base05_30_point_spectrum.svg)

**The point of 18700 RPM.** 18,701 RPM measured, 1 dwell.

![The point of 18700 RPM](charts/2026-12-21_1809_base05_31_point_spectrum.svg)

**The point of 19250 RPM.** 19,250 RPM measured, 1 dwell.

![The point of 19250 RPM](charts/2026-12-21_1809_base05_32_point_spectrum.svg)

**The point of 20000 RPM.** 19,999 RPM measured, 1 dwell.

![The point of 20000 RPM](charts/2026-12-21_1809_base05_33_point_spectrum.svg)

</details>

### The loudest point

The settled dwell with the greatest A-weighted level at any microphone, each level as the charts take it: its loads, its levels, its spectra and its tones.

- **Dwell:** `sweep 1, down leg, point 7 (10250 RPM)`, 10,251 RPM measured
- **Loads:** thrust 0.1 g; electrical power 1.8 W; 1.5 W less the ESC's idle draw; 0.06 g/W less idle
- **Levels:** top 86.2 dB(A), 94.9 dB unweighted; plane 89.7 dB(A), 98.9 dB unweighted; bottom 94.1 dB(A), 102.7 dB unweighted; the loudest at the bottom microphone

**Notes:**

* `a baseline has no propeller: the shaft's orders alone, no blade-passing tone`

**The loudest point's spectrum.** Welch's method over the whole recording, Hann windows of 16,384 samples at 48 kHz, as long at another rate, overlapping by half: the level in each band of 2.93 Hz, a tone at its own level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The tones from the measured speed, 10,251 RPM, as dashed rules.

![The loudest point's spectrum](charts/2026-12-21_1809_base05_34_loudest_spectrum.svg)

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

![The top microphone's noise across the run](charts/2026-12-21_1809_base05_35_noise_map_top.svg)

**The plane microphone's noise across the run.** 27 windows.

![The plane microphone's noise across the run](charts/2026-12-21_1809_base05_36_noise_map_plane.svg)

**The bottom microphone's noise across the run.** 27 windows.

![The bottom microphone's noise across the run](charts/2026-12-21_1809_base05_37_noise_map_bottom.svg)

### The dwells and the silences

The analyzer's values, from telemetry.csv and the WAV files; a dry run's speed is points.csv's, simulated. Thrust and the power less the ESC's idle draw from the zero line, and g/W the one over the other, where that power is above zero.

| Point | Speed (RPM) | Thrust (g) | Power (W) | Less idle (W) | Current (A) | Supply (V) | g/W less idle | top dB(A) | plane dB(A) | bottom dB(A) | ESC (°C) | Flags | Check |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `the silence` | – | – | 0.213 | – | 0.0234 | 9.1318 | – | 61.25 | 61.71 | 64.82 | – |  | ✓ |
| `sweep 1, up leg, point 1 (2200 RPM)` | 2199.9 | -0.016 | 0.540 | 0.325 | 0.0592 | 9.1291 | -0.050 | 72.51 | 78.95 | 73.23 | 34.7 |  | ✓ |
| `sweep 1, up leg, point 2 (3700 RPM)` | 3700.0 | -0.036 | 0.787 | 0.571 | 0.0862 | 9.1254 | -0.063 | 79.47 | 83.85 | 82.66 | 35.1 |  | ✓ |
| `sweep 1, up leg, point 3 (5200 RPM)` | 5201.0 | -0.056 | 1.027 | 0.812 | 0.1126 | 9.1228 | -0.069 | 84.30 | 87.23 | 83.27 | 35.1 |  | ✓ |
| `sweep 1, up leg, point 4 (6700 RPM)` | 6700.0 | -0.066 | 1.253 | 1.038 | 0.1374 | 9.1187 | -0.063 | 87.11 | 90.20 | 86.84 | 35.2 |  | ✓ |
| `sweep 1, up leg, point 5 (8200 RPM)` | 8199.8 | -0.073 | 1.496 | 1.282 | 0.1642 | 9.1144 | -0.057 | 85.29 | 87.86 | 88.67 | 35.3 |  | ✓ |
| `sweep 1, up leg, point 6 (9700 RPM)` | 9698.9 | -0.067 | 1.734 | 1.519 | 0.1902 | 9.1121 | -0.044 | 81.95 | 87.83 | 90.78 | 36.0 |  | ✓ |
| `sweep 1, up leg, point 7 (11200 RPM)` | 11199.5 | -0.044 | 2.080 | 1.866 | 0.2284 | 9.1074 | -0.023 | 87.60 | 88.93 | 90.70 | 36.0 |  | ✓ |
| `sweep 1, up leg, point 8 (12700 RPM)` | 12700.3 | -0.037 | 2.309 | 2.095 | 0.2536 | 9.1049 | -0.018 | 87.12 | 88.94 | 88.27 | 36.3 |  | ✓ |
| `sweep 1, up leg, point 9 (14200 RPM)` | 14200.0 | -0.048 | 2.476 | 2.262 | 0.2720 | 9.1027 | -0.021 | 89.32 | 88.69 | 89.40 | 36.5 |  | ✓ |
| `sweep 1, up leg, point 10 (15700 RPM)` | 15701.8 | -0.045 | 2.640 | 2.427 | 0.2901 | 9.1005 | -0.018 | 84.01 | 85.60 | 86.58 | 36.6 |  | ✓ |
| `sweep 1, up leg, point 11 (17200 RPM)` | 17200.5 | -0.002 | 2.821 | 2.608 | 0.3101 | 9.0966 | -0.001 | 88.41 | 90.57 | 89.88 | 36.8 |  | ✓ |
| `sweep 1, up leg, point 12 (18700 RPM)` | 18700.7 | 0.012 | 2.970 | 2.757 | 0.3265 | 9.0962 | 0.004 | 81.89 | 84.35 | 85.69 | 37.3 |  | ✓ |
| `sweep 1, up leg, point 13 (20000 RPM)` | 19998.9 | 0.016 | 3.089 | 2.876 | 0.3396 | 9.0951 | 0.006 | 80.77 | 82.23 | 84.88 | 37.5 |  | ✓ |
| `sweep 1, down leg, point 1 (19250 RPM)` | 19250.0 | 0.026 | 3.089 | 2.877 | 0.3397 | 9.0935 | 0.009 | 78.12 | 80.64 | 84.24 | 37.4 |  | ✓ |
| `sweep 1, down leg, point 2 (17750 RPM)` | 17748.1 | 0.065 | 2.873 | 2.661 | 0.3159 | 9.0956 | 0.024 | 82.93 | 89.52 | 89.88 | 37.3 |  | ✓ |
| `sweep 1, down leg, point 3 (16250 RPM)` | 16249.1 | 0.046 | 2.639 | 2.427 | 0.2901 | 9.0987 | 0.019 | 79.74 | 87.06 | 85.82 | 37.3 |  | ✓ |
| `sweep 1, down leg, point 4 (14750 RPM)` | 14750.3 | 0.056 | 2.422 | 2.211 | 0.2662 | 9.1018 | 0.025 | 88.27 | 86.02 | 87.01 | 37.3 |  | ✓ |
| `sweep 1, down leg, point 5 (13250 RPM)` | 13251.0 | 0.086 | 2.214 | 2.002 | 0.2432 | 9.1045 | 0.043 | 88.75 | 89.31 | 90.32 | 37.6 |  | ✓ |
| `sweep 1, down leg, point 6 (11750 RPM)` | 11750.3 | 0.098 | 1.987 | 1.775 | 0.2181 | 9.1085 | 0.055 | 89.85 | 93.59 | 92.23 | 37.5 |  | ✓ |
| `sweep 1, down leg, point 7 (10250 RPM)` | 10250.7 | 0.090 | 1.760 | 1.548 | 0.1932 | 9.1096 | 0.058 | 86.18 | 89.74 | 94.06 | 37.0 |  | ✓ |
| `sweep 1, down leg, point 8 (8750 RPM)` | 8750.0 | 0.084 | 1.500 | 1.288 | 0.1646 | 9.1135 | 0.065 | 80.35 | 88.83 | 82.96 | 37.3 |  | ✓ |
| `sweep 1, down leg, point 9 (7250 RPM)` | 7250.0 | 0.069 | 1.340 | 1.128 | 0.1470 | 9.1165 | 0.061 | 84.58 | 88.61 | 86.94 | 37.3 |  | ✓ |
| `sweep 1, down leg, point 10 (5750 RPM)` | 5749.6 | 0.057 | 1.083 | 0.871 | 0.1188 | 9.1192 | 0.066 | 82.87 | 83.93 | 84.30 | 37.1 |  | ✓ |
| `sweep 1, down leg, point 11 (4250 RPM)` | 4249.9 | 0.043 | 0.849 | 0.637 | 0.0931 | 9.1216 | 0.068 | 74.55 | 80.37 | 79.92 | 37.2 |  | ✓ |
| `sweep 1, down leg, point 12 (2750 RPM)` | 2750.5 | 0.027 | 0.615 | 0.403 | 0.0674 | 9.1251 | 0.068 | 69.87 | 73.57 | 76.20 | 37.0 |  | ✓ |
| `the silence after` | – | -0.009 | 0.208 | – | 0.0228 | 9.1308 | – | 61.25 | 62.22 | 64.89 | – |  | ✓ |

### The room

Each microphone's A-weighted level in the silence before the sweeps and in the silence after them, from the WAV files, less the position's offset; the floor is their energy mean, or one silence's level alone, and more than 3 dB between them is a change.

| Microphone | The silence dB(A) | The silence after dB(A) | Change (dB) | Floor dB(A) | Changed |
|---|---:|---:|---:|---:|---|
| top | 61.25 | 61.25 | +0.00 | 61.25 | no |
| plane | 61.71 | 62.22 | +0.51 | 61.97 | no |
| bottom | 64.82 | 64.89 | +0.06 | 64.85 | no |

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
