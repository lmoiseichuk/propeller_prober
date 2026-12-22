# Propeller analysis

propeller_prober's analyzer 0.19.0, a first cut, made 2026-12-22T17:15:36-05:00: 1 experiment(s) and 0 loose recording(s) from `propellers/base_data`.

## The runs

Each run as the legends and tables below name it: its propeller and diameter, from config.json, its supply where the runs' differ, and its name; the mass the propeller was declared with and the stand's weighing of it; the supply's voltage kept at Start; its dwells settled of those recorded, and the dwells its sweep planned; the highest speed a dwell reached, with its thrust and power, "not settled" where that dwell did not; what ended each up leg's climb; and the operator's notes, as typed.

| Run | Experiment | Propeller | Diameter (mm) | Mass (g) | Weighed (g) | Blades | Material | Supply (V) | Firmware | Settled | Top reached | What ended the climb | Notes |
|---|---|---|---:|---:|---|---:|---|---:|---|---|---|---|---|
| `the motor alone (base061)` | [`2026-12-22_1432_base061`](#2026-12-22_1432_base061) | none | – | – | nothing mounted: the cell read -1.692 g | – | – | 8.96 | `0.6.e36223b` | 25 of 25 (25 planned) | 19,997 RPM, 0.4 g, 3.3 W | its planned top, 20,000 RPM | `motor alone, holder off, the cell re-zeroed (empty_counts -166090): firmware 0.6.1's reference for the two-core test` |

## Experiments

| Experiment | Run | Kind | Dry run | State | The board's numbers | Its results.json | Files | The room | Base |
|---|---|---|---|---|---|---|---|---|---|
| [`2026-12-22_1432_base061`](#2026-12-22_1432_base061) | `the motor alone (base061)` | `baseline` | no | `done` | ✓ trusted | ✓ agrees | ✓ | changed: top -4.8 dB, plane -4.3 dB |  |

## `2026-12-22_1432_base061`

**Run:** `the motor alone (base061)`, as the legends and tables name it.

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

![The board's health over the run](charts/2026-12-22_1432_base061_01_board_health.svg)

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

![Thrust against speed](charts/2026-12-22_1432_base061_02_thrust_against_speed.svg)

**Electrical power against speed.** The mean of V × I at the ESC, from the INA226's results in each window.

![Electrical power against speed](charts/2026-12-22_1432_base061_03_power_against_speed.svg)

**The top microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The room changed by -4.8 dB between the silences at this microphone: the floor held at neither end.

![The top microphone's A-weighted level against speed](charts/2026-12-22_1432_base061_04_sound_top_against_speed.svg)

**The plane microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps. The room changed by -4.3 dB between the silences at this microphone: the floor held at neither end.

![The plane microphone's A-weighted level against speed](charts/2026-12-22_1432_base061_05_sound_plane_against_speed.svg)

**The bottom microphone's A-weighted level against speed.** From each dwell's WAV file through the board's A-weighting, less the position's offset; the dotted line is the room's floor, the energy mean of the silences before and after the sweeps.

![The bottom microphone's A-weighted level against speed](charts/2026-12-22_1432_base061_06_sound_bottom_against_speed.svg)

### Loudness against thrust and power

Not drawn against thrust: a baseline makes no thrust, so its cell reads only its own noise.

**The A-weighted level against electrical power.** Each settled point's A-weighted level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), against its electrical power, the mean of V × I at the ESC, each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds: a panel per microphone, their levels on one axis.

![The A-weighted level against electrical power](charts/2026-12-22_1432_base061_07_level_against_power.svg)

**The level above 18 kHz against speed.** Each settled point's level above 18 kHz, above most adults' hearing: unweighted, from 18 kHz to the file's Nyquist frequency, 24 kHz at 48,000 a second, from its Welch power, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`), each settled point the mean of its dwells, its legs and sweeps pooled, joined in the order of their target speeds. The INMP441-class microphones are specified to 15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not specify: set propeller against propeller at one microphone, both meet the same response. Nothing above the Nyquist frequency is recorded.

![The level above 18 kHz against speed](charts/2026-12-22_1432_base061_08_above_18khz_against_speed.svg)

### Sound per frequency

Each settled point's one-third-octave bands (IEC 61260-1, base ten), A-weighted, the mean in dB of its dwells: each band's power its bins' density × the bin width, from the same Welch power as the spectra, a bin straddling a band's edge shared in proportion, each bin weighted by the A-weighting its window's dB(A) comes from, so that each window's bands add up, by energy, to its A-weighted level. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The levels are in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly. A band with no power is drawn at the scale's floor, one without a value left blank. The unweighted bands are in point_bands.csv.

**The A-weighted one-third-octave bands.** 25 settled points, in speed order; a colour every 5 dB from 5 to 95 dB(A).

![The A-weighted one-third-octave bands](charts/2026-12-22_1432_base061_09_third_octave_map.svg)

### Spectra per point

Each settled point's spectra, a chart each in speed order: above, each microphone's spectrum, the mean in dB of its dwells', each 1/24-octave band the loudest of its 2.93 Hz bands (Welch's method, Hann windows of 16,384 samples at 48 kHz overlapping by half), as the noise across the run is, from 20 Hz to the Nyquist frequency, 24 kHz at 48,000 a second, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`); the region above 18 kHz, above most adults' hearing, shaded: the microphones are specified to 15 kHz, so a level there reads low, by an amount the part does not specify. The tones at the point's mean speed as dashed rules. Below, its one-third-octave bands, A-weighted, as steps, each microphone's dB(A), its dwells' mean, in the legend. A point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them, reading low in both bands. The 20, 25 and 31.5 Hz bands are narrower than three of the spectrum's 2.93 Hz bands, so read roughly.

<details>
<summary>Spectra per point: 25 charts</summary>

**The point of 2200 RPM.** 2,201 RPM measured, 1 dwell.

![The point of 2200 RPM](charts/2026-12-22_1432_base061_10_point_spectrum.svg)

**The point of 2750 RPM.** 2,750 RPM measured, 1 dwell.

![The point of 2750 RPM](charts/2026-12-22_1432_base061_11_point_spectrum.svg)

**The point of 3700 RPM.** 3,700 RPM measured, 1 dwell.

![The point of 3700 RPM](charts/2026-12-22_1432_base061_12_point_spectrum.svg)

**The point of 4250 RPM.** 4,250 RPM measured, 1 dwell.

![The point of 4250 RPM](charts/2026-12-22_1432_base061_13_point_spectrum.svg)

**The point of 5200 RPM.** 5,200 RPM measured, 1 dwell.

![The point of 5200 RPM](charts/2026-12-22_1432_base061_14_point_spectrum.svg)

**The point of 5750 RPM.** 5,750 RPM measured, 1 dwell.

![The point of 5750 RPM](charts/2026-12-22_1432_base061_15_point_spectrum.svg)

**The point of 6700 RPM.** 6,700 RPM measured, 1 dwell.

![The point of 6700 RPM](charts/2026-12-22_1432_base061_16_point_spectrum.svg)

**The point of 7250 RPM.** 7,250 RPM measured, 1 dwell.

![The point of 7250 RPM](charts/2026-12-22_1432_base061_17_point_spectrum.svg)

**The point of 8200 RPM.** 8,200 RPM measured, 1 dwell.

![The point of 8200 RPM](charts/2026-12-22_1432_base061_18_point_spectrum.svg)

**The point of 8750 RPM.** 8,750 RPM measured, 1 dwell.

![The point of 8750 RPM](charts/2026-12-22_1432_base061_19_point_spectrum.svg)

**The point of 9700 RPM.** 9,700 RPM measured, 1 dwell.

![The point of 9700 RPM](charts/2026-12-22_1432_base061_20_point_spectrum.svg)

**The point of 10250 RPM.** 10,250 RPM measured, 1 dwell.

![The point of 10250 RPM](charts/2026-12-22_1432_base061_21_point_spectrum.svg)

**The point of 11200 RPM.** 11,199 RPM measured, 1 dwell.

![The point of 11200 RPM](charts/2026-12-22_1432_base061_22_point_spectrum.svg)

**The point of 11750 RPM.** 11,750 RPM measured, 1 dwell.

![The point of 11750 RPM](charts/2026-12-22_1432_base061_23_point_spectrum.svg)

**The point of 12700 RPM.** 12,699 RPM measured, 1 dwell.

![The point of 12700 RPM](charts/2026-12-22_1432_base061_24_point_spectrum.svg)

**The point of 13250 RPM.** 13,250 RPM measured, 1 dwell.

![The point of 13250 RPM](charts/2026-12-22_1432_base061_25_point_spectrum.svg)

**The point of 14200 RPM.** 14,199 RPM measured, 1 dwell.

![The point of 14200 RPM](charts/2026-12-22_1432_base061_26_point_spectrum.svg)

**The point of 14750 RPM.** 14,751 RPM measured, 1 dwell.

![The point of 14750 RPM](charts/2026-12-22_1432_base061_27_point_spectrum.svg)

**The point of 15700 RPM.** 15,701 RPM measured, 1 dwell.

![The point of 15700 RPM](charts/2026-12-22_1432_base061_28_point_spectrum.svg)

**The point of 16250 RPM.** 16,250 RPM measured, 1 dwell.

![The point of 16250 RPM](charts/2026-12-22_1432_base061_29_point_spectrum.svg)

**The point of 17200 RPM.** 17,199 RPM measured, 1 dwell.

![The point of 17200 RPM](charts/2026-12-22_1432_base061_30_point_spectrum.svg)

**The point of 17750 RPM.** 17,752 RPM measured, 1 dwell.

![The point of 17750 RPM](charts/2026-12-22_1432_base061_31_point_spectrum.svg)

**The point of 18700 RPM.** 18,701 RPM measured, 1 dwell.

![The point of 18700 RPM](charts/2026-12-22_1432_base061_32_point_spectrum.svg)

**The point of 19250 RPM.** 19,247 RPM measured, 1 dwell.

![The point of 19250 RPM](charts/2026-12-22_1432_base061_33_point_spectrum.svg)

**The point of 20000 RPM.** 19,997 RPM measured, 1 dwell.

![The point of 20000 RPM](charts/2026-12-22_1432_base061_34_point_spectrum.svg)

</details>

### The loudest point

The settled dwell with the greatest A-weighted level at any microphone, each level as the charts take it: its loads, its levels, its spectra and its tones.

- **Dwell:** `sweep 1, down leg, point 6 (11750 RPM)`, 11,750 RPM measured
- **Loads:** thrust 0.5 g; electrical power 1.9 W; 1.7 W less the ESC's idle draw; 0.31 g/W less idle
- **Levels:** top 90.8 dB(A), 99.8 dB unweighted; plane 91.9 dB(A), 101.0 dB unweighted; bottom 89.9 dB(A), 98.9 dB unweighted; the loudest at the plane microphone

**Notes:**

* `a baseline has no propeller: the shaft's orders alone, no blade-passing tone`

**The loudest point's spectrum.** Welch's method over the whole recording, Hann windows of 16,384 samples at 48 kHz, as long at another rate, overlapping by half: the level in each band of 2.93 Hz, a tone at its own level, in dB SPL less the position's offset (`none in config.json's calibration: 0 dB assumed`). The tones from the measured speed, 11,750 RPM, as dashed rules.

![The loudest point's spectrum](charts/2026-12-22_1432_base061_35_loudest_spectrum.svg)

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

![The top microphone's noise across the run](charts/2026-12-22_1432_base061_36_noise_map_top.svg)

**The plane microphone's noise across the run.** 27 windows.

![The plane microphone's noise across the run](charts/2026-12-22_1432_base061_37_noise_map_plane.svg)

**The bottom microphone's noise across the run.** 27 windows.

![The bottom microphone's noise across the run](charts/2026-12-22_1432_base061_38_noise_map_bottom.svg)

### The wake

The wake is the SDP810's mean at the mouth -- the P+ barb's open end, facing up into the wake -- less its zero line, straight between the zeros either side of each dwell, × 966 ÷ p for the window's pressure p in hPa: Sensirion calibrates the part at 966 hPa, so in a room at p hPa it reads p ÷ 966 of the true pressure (protocol.md, "Analysis"), here × 0.9511 to 0.9512.

A baseline's wake is the motor's own, no propeller turning: it reads zero throughout, within ±0.5 Pa of its zero line at every dwell, as it should -- the probe in place and the probe lifted out read alike.

**The wake against speed.** Each dwell's wake, its legs and sweeps as the speed charts draw them, an unsettled dwell too.

![The wake against speed](charts/2026-12-22_1432_base061_39_wake_against_speed.svg)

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

![The vibration against speed](charts/2026-12-22_1432_base061_40_vibration_against_speed.svg)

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
