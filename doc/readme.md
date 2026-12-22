# propeller_prober: design and method

What the stand measures and how well, how propellers compare, sound, strength, safety and risks.

## What is measured

| Quantity | How | Why |
|---|---|---|
| Thrust | one TAL221 100 g bar load cell under the motor, read by an HX711 | the propeller's job |
| Electrical power | an INA226 on the ESC's supply: its voltage, and its current through a shunt | what the ESC and the motor draw ([why not the motor alone](#comparing-propellers)); thrust per watt |
| Speed | the ESC's electrical speed over bidirectional DShot, divided by the motor's pole pairs | the x axis, the speed loop, the tones' frequencies |
| Sound | three I2S MEMS microphones (INMP441 class) on the cage's wall, recorded through each dwell | spectra, one-third-octave bands, the A-weighted level |
| Wake pressure | an SDP810-500Pa differential pressure sensor in the cage: its P+ barb open in the wake 15 mm from the axis, P- tubed out to still air outside the cage ([stand.md](stand.md#the-holder-the-cell-and-the-support)) | how one ring of the disc is loaded against the average, thrust over the disc's area ([analysis.md](analysis.md#thrust-and-efficiency)) |
| Vibration | a QMI8658C six-axis sensor under the motor's seat, its accelerometer's three axes read about 1,880 times a second, band about 500 Hz ([pinmap.md](pinmap.md#the-qmi8658c)) | imbalance and the stand's modes, against the base ([analysis.md](analysis.md#vibration)) |
| The room's air | the BMP280 of an AHT20 and BMP280 module under the screen, and an SHT45 in a slot of its own beside the electronics ([pinmap.md](pinmap.md#the-aht20-the-bmp280-and-the-sht45)) | the air's density per dwell, and the wake probe's correction ([analysis.md](analysis.md#thrust-and-efficiency)) |

Everything is static: still air, no forward speed; torque and shaft power are not measured. How
each quantity is averaged over a dwell: [analysis](protocol.md#analysis).

## Ranges and expected numbers

| | Range | Set by |
|---|---|---|
| Diameter, blades | 50-100 mm, 2 or 3 blades; up to 200 mm a future option | the designs; the stand is sized for them ([checks](stand.md#checks)). For larger ones the range rule, the power limits and the watch stop what the stand cannot take; more needs a larger cell, motor and supply |
| Speed windows, suggested | 2,800-14,900 RPM (100 mm), 5,000-19,800 RPM (75 mm), 11,000-23,000 RPM (50 mm) | bottom: thrust within ±2 % ([below](#what-each-sensor-resolves)); top: printed strength at 100 and 75 mm ([below](#printed-propeller-strength)), the motor at 9 V at 50 mm |
| Thrust | about 3-83 g over those windows | the windows; a heavily loaded design can reach the cell's range, where a sweep stops climbing ([the range rule](protocol.md#the-range-rule)) |
| Electrical power | about 1-20 W at the ESC over those windows | the windows; a sweep stops climbing at the soft power limit ([the range rule](protocol.md#the-range-rule)), and the motor stops past the hard one ([limits](protocol.md#limits)) |
| Sound | 60 Hz-15 kHz, levels at the microphones' places in the cage | the microphones' −3 dB points |

With n the speed in revolutions per second, D the diameter in metres and B the number of blades:
thrust T = C_T ρ n² D⁴ (N), the propeller's shaft power P = C_P ρ n³ D⁵ (W), blade-passing
frequency BPF = B n (Hz) and tip speed V_tip = π D n (m/s). C_T = 0.11 and C_P = 0.065, each
uncertain by ±50 % (most small propellers in UIUC's data fall inside that band; a high-pitch one,
the KP folding 96 × 70 mm, has almost twice that C_T); ρ = 1.2 kg/m³; 1 g = 9.81 mN. Computed:

| Tip speed, thrust, PLA root stress | 5,000 RPM | 10,000 RPM | 15,000 RPM |
|---|---|---|---|
| 50 mm | 13 m/s, 0.58 g, 0.11 MPa | 26 m/s, 2.3 g, 0.42 MPa | 39 m/s, 5.3 g, 0.96 MPa |
| 75 mm | 20 m/s, 3.0 g, 0.24 MPa | 39 m/s, 12 g, 0.96 MPa | 59 m/s, 27 g, 2.2 MPa |
| 100 mm | 26 m/s, 9.3 g, 0.42 MPa | 52 m/s, 37 g, 1.7 MPa | 79 m/s, 84 g, 3.8 MPa: past the PLA limit ([below](#printed-propeller-strength)) |
| Blade-passing frequency, 2 / 3 blades, any diameter | 167 / 250 Hz | 333 / 500 Hz | 500 / 750 Hz |

Equal thrust needs four times the speed at half the diameter, so each propeller gets its own window;
blade-passing frequencies in the windows lie between about 90 Hz and 1.2 kHz, harmonics to 15 kHz.
At full throttle on 9 V the motor would turn about 24,000 RPM at 50 mm, 22,500 at 75 mm and 18,600
at 100 mm (a motor model's estimates): the 50 mm window ends at 23,000 RPM, near 95 % throttle.

## What each sensor resolves

**Thrust.** The cell, not its converter, sets the floor: its hysteresis, repeatability and creep
are each ±0.05 % of full scale, ±0.05 g (the TAL221 datasheet), together ±0.05-0.07 g here, and its
zero drifts about 0.01 g per °C. The HX711's noise, about 3 mg per sample (50 nV against about
19 µV per gram at the module's [excitation](pinmap.md#the-hx711-and-the-load-cell); an estimate),
averages away over a dwell. Thrust is within each band above these speeds (computed from the floor):

| Thrust within | 50 mm | 75 mm | 100 mm |
|---|---|---|---|
| ±5 % | 6,500-7,700 RPM | 2,900-3,400 RPM | 1,600-1,900 RPM |
| ±2 % | 10,300-12,200 RPM | 4,600-5,400 RPM | 2,600-3,100 RPM |
| ±1 % | 14,600-17,300 RPM | 6,500-7,700 RPM | 3,700-4,300 RPM |

**Speed.** The ESC sends the electrical period with a 9-bit mantissa: each reading is within
0.2-0.4 %, and a dwell averages thousands of them. A wrong pole count is a whole-ratio error (7/6 is
17 %) until a blade-passing tone confirms it ([the pole count](bringup.md#the-pole-count)). An
option, not built: a laser through the disc onto a BPW34 photodiode would time each blade, checking
the pole count and the hub's grip (a VL53L0X or VL53L1X takes 15-20 ms a range, too slow for one).

**Electrical power.** The module's 0.1 Ω shunt reads only to 0.82 A, so a 10 mΩ one replaces it
([parts](assembly.md#parts)): the INA226's 81.92 mV range and 2.5 µV step then read up to 8.2 A in
0.25 mA steps. Its 1 % tolerance is the accuracy: a scale error that cancels between runs.

**Sound.** The microphone's own noise is 33 dB(A) SPL; a propeller rises above it from a tip speed
of about 20-25 m/s (an estimate): 7,600-9,500 RPM at 50 mm, 5,100-6,400 at 75 mm and 3,800-4,800 at
100 mm. Levels are relative: nominally dB SPL ≈ dBFS + 120 (−26 dBFS at 94 dB SPL), but a genuine
INMP441 is specified to ±3 dB and a clone not at all, so each microphone keeps its position and a
swap of two measures their difference ([the microphones](bringup.md#the-microphones)).

**Wake pressure.** The SDP810's zero repeats to 0.05 Pa and its span to 0.5 % (its datasheet),
against 4-104 Pa of average loading; its P- tube makes it 1.2-2.7 % low, alike every run (computed).

**Vibration.** Under the motor, the QMI8658C's band, about 500 Hz, holds imbalance at the shaft's
rate, 47-383 Hz, and the vertical mode, 95-236 Hz, in z ([stand.md](stand.md#checks)); the holder's
sway, 702-820 Hz, and higher blade tones are the microphones'. Its noise, 3.3-4.5 mg RMS per axis,
0.17-0.24 mg in a 0.9 Hz bin (computed), shows imbalance from low in each window (an estimate).

**The room's air.** Once the BMP280 is checked at [bring-up](bringup.md#the-rooms-air), the air's
density holds to about 0.15 % (computed, [the SHT45's place](stand.md#overview) included), and the
analyzer corrects the wake's reading for the room's pressure ([why](protocol.md#analysis)).

## Comparing propellers

**Against thrust, not only speed.** Designs compare fairly at equal thrust: one quieter at a given
speed that needs more speed for the same thrust is no better ([analysis.md](analysis.md)).

**The base.** Any saved experiment can be the base, its points copied or not: the analyzer's report
draws both against measured RPM, so they compare by eye, and each delta takes the base's value
interpolated at the point's measured RPM, never extrapolated ([the base](protocol.md#the-base)).

**Across diameters** a bias stays, the stand's largest at 50 mm: the wake's push on the motor's top,
the seat's floor and the cell's beam, which cancels only between designs that load the disc alike.

**Thrust per watt** (g/W, electrical) rates propeller, motor and ESC together, the motor's phases
being out of a DC monitor's reach. The ESC's idle draw, up to a third of the lowest readings, is
read at every zero and taken out ([analysis](protocol.md#analysis)); its losses under load, about
1-3 %, stay in. The drive's remaining losses, an estimated 0.6-1.9 W, are in every reading, so 5 %
less shaft power moves the electrical power by a computed 0.3-1.9 % at 50 mm and 10,000-15,000 RPM,
and 3-4 % at 100 mm and 10,000 RPM.

**How many sweeps.** At a scatter of 1 % from sweep to sweep (an assumption until measured),
Student's t at 95 % confidence (two-sided, equal sweeps of each propeller) resolves a difference of
4.3 % with 2 sweeps of each, 2.3 % with 3, 1.5 % with 5 and 0.94 % with 10 (computed).

## Sound

- **Three places** on the cage's wall ([the microphones' places](stand.md#the-microphones-places)):
  above the propeller on the intake side; in the rotor plane, where the tones of blade thickness
  and steady loading are strongest; below it on the wake side. Levels hold at those places only,
  not free-field: the cage's reflections are the same in every run and in the base.
- **Three, not six.** Each microphone is compared only with itself in the base, so its own
  sensitivity cancels, and a second one at the same height would hear the same sound, which the
  dwell's Welch average already smooths. The spares stay spares, for the swap test and
  replacements; a second microphone at a height, if ever wanted, joins that height's I2S bus in the
  stereo frame's right slot, with no new pin ([the microphones](pinmap.md#the-microphones)).
- **Weighting.** Two blades at the bottom of the 100 and 75 mm windows pass at 93-167 Hz, which
  A-weighting cuts by 13-20 dB (computed): levels are A-weighted, [tones](analysis.md) unweighted.

## Printed-propeller strength

A spinning blade pulls on its root with a stress of about ρ_material × V_tip² / 2, exact for a
blade of constant section (a tapered one is lower; no credit is taken). For PLA (1.24 g/cm³, about
15 MPa across its layers) a safety factor of 4 keeps the tip under 78 m/s (computed) at any size:

| Diameter | Speed limit, PLA, factor 4 | Thrust there | Safety factor at 10,000 RPM | at 15,000 RPM | at 20,000 RPM |
|---|---|---|---|---|---|
| 50 mm | 29,700 RPM | 21 g | 35 | 16 | 8.8 |
| 75 mm | 19,800 RPM | 46 g | 16 | 7.0 | 3.9 |
| 100 mm | 14,900 RPM | 83 g | 8.8 | 3.9 | 2.2 |

A sweep's top above the limit is refused ([points](protocol.md#points)). The 15 MPa is approximate,
and none is assumed for PETG or ASA: for another material the limit scales with the square root of
layer strength over density, both typed at setup. What fails first:

1. **The hub:** bore, thread, nut. Thrust lifts the propeller against its lock nut, checked before
   every experiment ([the propeller mount](stand.md#the-propeller-mount)).
2. **Layers across the blade.** Printed pointing up, a blade carries its pull across layer bonds,
   the weakest direction, where the 15 MPa comes from; printed flat, along them.
3. **Sharp roots.** Thrust also bends the root: at 100 mm and 14,000 RPM a 10 mm chord 1.5 mm thick
   adds about 2.6 MPa to the 3.3 MPa pull, 3 mm thick 0.65 MPa (estimates): thicken and fillet it.
4. **Imbalance** shakes the stand, adds a once-per-revolution tone and fatigues the hub: balance it.
5. **Heat.** A hub on a bell warmed by a long run can pass PLA's 55-60 °C; PETG and ASA hold better.

## Safety

- **Eyes and the rotor plane.** The cage keeps large pieces in and its lid catches a propeller that
  comes off, thrown upward; a blade that lets go strikes the wall with about an airsoft pellet's
  energy, which the wall's drop test covers ([the cage](stand.md#the-cage)). Slivers can still pass
  its openings: eye protection for everyone near is the rule, and nobody stands in the rotor plane.
- **Hands only with the charger unplugged**, which cuts the ESC's supply: the hard stop, and the
  safe state for hands (a computer on the board's USB keeps only the board up). Hold the motor's
  bell, not the propeller, when a propeller goes on or comes off: the hand on the bell then takes
  the push and the twist, not the cell ([the holder](stand.md#the-holder-the-cell-and-the-support)).
- **The stops**: the big red STOP on every page and the Escape key, `stop` on the console, the
  board's [limits and watch](protocol.md#limits-the-watch-and-stops), and losing the last page or
  console during a run; each zeroes the throttle at once, and the motor coasts to a halt, or
  brakes, with an ESC set as the bench's is ([a stop](protocol.md#a-stop)). After a stop by the
  watch or a limit, unplug the charger, inspect the propeller, and confirm the inspection at Retry.
- **Speed.** A throttle ceiling set from the measured voltage holds the motor near the speed cap
  whatever the speed reading says, with an alarm above 9 V ([the supply](protocol.md#the-supply)).
- **Prints.** Inspect before each experiment (cracks, layer gaps, a loose hub), balance, and retire
  a propeller that has struck anything.

## Risks

1. **Cell drift and creep** at small forces: the cell is zeroed before, at the turn (unless
   `top_turn_zero=no`) and after each sweep, and the motor's seat keeps its warmth off the cell.
2. **The wires across the cell** carry a little force past it: held by the channel's pin and the
   ribbon's clip, they take the same route every run, and the cell is calibrated with them in place.
3. **A stand resonance in a dwell**: the tap test finds the modes, and the setup warns near one.
4. **The cage's own effect** on thrust and power, measured once; on sound, the same in every run.
5. **Low Reynolds number**, about 7,000-40,000 over the windows (chord at 0.75 of the radius taken
   as D/10; computed): a ranking at one speed may not hold at another ([references](#references)).
6. **The ESC's settings** change losses and noise, so each experiment's config.json records them;
   its lowest steady speed may lie above a large propeller's useful start.
7. **Interference** from the ESC, the step-down converter and the radio on every sensor's lead,
   checked with the motor still and turning; the screen's SPI and refresh, with the motor still.
8. **The supply**: the ESC's capacitor may trip a charger at plug-in ([the fix](pinmap.md#power)); a
   wrong trigger setting shows on the voltmeter, and the limits follow the measured voltage.
9. **The board's 5 V input** has no fuse or clamp: a failed converter could pass the supply to it.
10. **The link**: attaching the USB console can reset the board, so the console is attached
    between experiments, or held for a scripted experiment's whole run.
11. **Runs out of reach of the charger's plug**: only the software stops act; a supply cut the
    board can open, a relay or a load switch, is the option, not built.
12. **New firmware**: card writes are kept out of every measurement window, and the host's analyzer
    checks the board's means against the raw files ([analysis.md](analysis.md#the-analyzer)).
13. **A base from another day** carries that day's air and motor temperature: the setup's check
    warns of a base over 30 days old or a room over 5 °C apart, read from the base's config.json,
    and sets its conditions beside today's; the coefficients take each dwell's measured air
    density, and nothing corrects the motor's temperature ([the base](protocol.md#the-base)).
14. **Aliasing in the vibration sensor**, whose filter is specified only to its band: lines above
    940 Hz fold in, the motor's too; the analyzer marks them ([analysis.md](analysis.md#vibration)).

## Open questions

**Still to settle:** the seat's form on the cell ([stand.md](stand.md#the-motor-on-the-cell)) and
the ESC's chirps in idle. **Still to measure:** the motor's length and screw pattern, the cell's
real deflection, the wall's drop test, the vibration sensor's rejection above 940 Hz, the tower
bus's gap between transactions (`sensor`'s `poll_us` and `gap_us` give its means), everything the
[first power-on](assembly.md#9-first-power-on) and [bring-up](bringup.md) measure, and, over the
first experiments, the scatter from sweep to sweep; and, over more propellers, the vibration's
watch and ceiling, whose defaults are a first guess from the motor alone and the standard propeller
([limits](protocol.md#limits)), and the thrust watch's 0.1 g floor, from the dry runs' noise
([the watch](protocol.md#the-watch)).

**Two cores.** Answered: from firmware 0.7 the P4 runs both of its cores, the system's work on
core 0 -- the Wi-Fi through ESP-Hosted and lwIP, the web server, the card, the USB console's
driver, the telnet console and the display -- and the measurement's on core 1 -- the DShot line and
the speed loop, the tower, the microphones, the load cell, the internal bus, the ESC's telemetry
and the main loop with its limits, the experiment and every console command (firmware/src/main.rs,
"Two cores"). Every experiment before it ran on one core, which [the board's
health](protocol.md#the-boards-health) measured 46-84 % busy from second to second through the
toroidal propeller's run of 2026-12-22 (propellers/toroidal_3fins_100mm_data, health.csv); a test
image of the stand's board ran clean on both cores for 30 minutes of Wi-Fi downloads beside a
WebSocket client. What was made for one core was looked at again: the HX711's critical section is
now the dual-core one, a spinlock of its own that nothing else takes
(firmware/src/drivers/hx711.rs); the channels between threads hold across the cores
(firmware/src/channels.rs, tested on the desktop with both ends on threads of their own, and under
Miri for their memory orderings); and the health reads each core's idle task on its own core,
health.csv's `cpu0_percent` and `cpu1_percent` beside `cpu_percent`, now the busier core's. **The
board's first evidence**: firmware 0.7.0 itself ran a 30-minute soak of Wi-Fi downloads clean; but
its dry run on the stand, 15 dwells of 10 s, lost 2,322 vibration samples a dwell (median), 13 %,
against 0.6.1's 44, and 507 in the silence before them, with no DShot frames, against 12; core 1 was
busier, 69 % (median), than the one core had been, 59 %, and core 0 stayed at 2.1-2.3 % through
every window. The likely cause, from the firmware's image, ESP-IDF's source and the tower's
simulation, not yet from a measurement on the board: on two cores every FreeRTOS critical section
also takes a spinlock, and ESP-IDF's I2C master driver takes about thirty-six of them a transfer,
which lengthens every gap between the vibration sensor's transfers and leaves no margin for an
SDP810 read or a DShot frame's work on core 1 (firmware/src/drivers/tower_bus.rs). From firmware
0.7.1 the tower's bus makes its own transfers, one interrupt and one task notification each, and
`sensor` gives their mean times and what a critical section costs on the tower's core. **Still to
come from the board**: 0.7.1's dry run compared with 0.6.1's for samples lost, the silence's and the
dwells', and with the same dry run of an image built with `--features tower_on_master_driver`, back
on the master driver, for `sensor`'s times, which tests the cause; the threads' cores and the
tower's stack (`memory command=tasks`), the cell's results, the ESC's replies, each core's load and
no `lease_lapsed`.

## References

- UIUC Propeller Data Site, the source of C_T and C_P here; its volume 2 holds propellers of 4
  inches and less and four 3D-printed designs: <https://m-selig.ae.illinois.edu/props/propDB.html>
- "Propeller Performance Data at Low Reynolds Numbers", AIAA paper 2011-1255:
  <https://m-selig.ae.illinois.edu/pubs/BrandtSelig-2011-AIAA-2011-1255-LRN-Propellers.pdf>
- "Reynolds Number Effects on the Performance of Small-Scale Propellers", AIAA paper 2014-2151:
  <https://m-selig.ae.illinois.edu/pubs/DetersAnandaSelig-2014-AIAA-2014-2151.pdf>
- TAL221 (HTC), datasheet linked from <https://www.sparkfun.com/mini-load-cell-100g-straight-bar-tal221.html>
- HX711 (Avia Semiconductor): <https://cdn.sparkfun.com/datasheets/Sensors/ForceFlex/hx711_english.pdf>
- INA226 (Texas Instruments): <https://www.ti.com/product/INA226>
- INMP441 (TDK InvenSense), datasheet revision 1.1, linked from <https://www.digikey.com/en/products/detail/tdk-invensense/INMP441ACEZ-R7/2606606>
- SDP8xx (Sensirion), datasheet linked from <https://sensirion.com/products/catalog/SDP810-500Pa>
- QMI8658C (QST), datasheet linked from <https://www.lcsc.com/product-detail/C2842151.html>
- BMP280 (Bosch Sensortec): <https://www.bosch-sensortec.com/media/boschsensortec/downloads/datasheets/bst-bmp280-ds001.pdf>
- AHT20 (Aosong), datasheet version 1.1: <https://cdn-learn.adafruit.com/assets/assets/000/091/676/original/AHT20-datasheet-2020-4-16.pdf>
- SHT4x (Sensirion), datasheet linked from <https://sensirion.com/products/catalog/SHT45>
- ILI9341 (Ilitek): <https://cdn-shop.adafruit.com/datasheets/ILI9341.pdf>
- CIPM-2007, the density of moist air: Picard and others, Metrologia 45 (2008) 149-155: <https://doi.org/10.1088/0026-1394/45/2/004>
