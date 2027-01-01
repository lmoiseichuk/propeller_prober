# propeller_prober: analysis

What an experiment collects, what the board computes and why only that, and what the analyzer
computes, for one question: **at a given thrust and a given power, how loud is the propeller, and at
which frequencies?** Against the base, each shows what it adds or saves. Part of it is built, in
[the analyzer](#the-analyzer); the rest is design.

## What is collected

Each experiment is one folder on the card, in open formats for offline analysis in any tool
([data files](protocol.md#data-files)); the experiments page packs any set into one ZIP with an
index ([download](protocol.md#download)).

| What | Measured as | Kept | Used for |
|---|---|---|---|
| The setup | the setup page, and the device's config.json at the start | the experiment's config.json ([its keys](protocol.md#configjson)), complete on its own: the propeller and its mass weighed on the cell ([weighing](protocol.md#using-the-stand)), the supply, the base, the room's temperature at the start, the stops, the calibration, the microphones' offsets, the stand's modes | every calculation |
| Thrust | the HX711's counts, 10 a second ([pinmap.md](pinmap.md#the-hx711-and-the-load-cell)) | every sample in telemetry.csv; each window's thrust, mean count and standard deviation in points.csv | thrust, net lift, the cell's drift and scatter |
| Speed | the ESC's electrical period over DShot, about 1,000 replies a second, ÷ `pole_pairs` | each telemetry line's mean, 20 lines a second ([telemetry](protocol.md#telemetry-and-status-lines)); each window's mean | the x axis, the coefficients, the shaft's angle |
| Voltage, current, power | the INA226, a result every 67.7 ms ([the board's analysis](protocol.md#analysis)) | its registers in telemetry.csv; each window's means, V × I, and V × I less the ESC's idle draw | efficiency, the motor model |
| The ESC's temperature | the ESC's telemetry packets, 20 a second, which carry its own coarser voltage and current too ([pinmap.md](pinmap.md#the-esc-and-the-motor)) | every packet in telemetry.csv; each window's mean temperature in points.csv | the ESC's heating; a second reading of the INA226's voltage and current |
| The wake's pressure | the SDP810 in the cage, its P+ barb's open end the mouth in the wake, P- tubed out to still air, read at least 50 times a second; the ring of the disc it samples, per diameter, in [stand.md](stand.md#the-holder-the-cell-and-the-support); at 50 mm the bare barb's opening reaches 0.89 R and a sleeve's rim 0.98 R, by the slipstream's edge, where the tip vortices pass | each telemetry line's mean in telemetry.csv; each window's mean and standard deviation in points.csv | the local loading ([below](#thrust-and-efficiency)) |
| Sound | one WAV file per microphone and dwell, at the rate and depth of [the audio files](protocol.md#audio) | audio/; each window's A-weighted level | everything acoustic |
| Vibration | the vibration sensor under the motor's seat, its three axes about 1,880 times a second ([the files](protocol.md#vibration)) | vibration/, a WAV file per dwell; each window's RMS per axis, measured rate and lost samples in points.csv | imbalance, the stand's modes ([below](#vibration)) |
| The room's air | the BMP280 under the screen and the SHT45 in its slot beside the electronics, read once a second; the module's AHT20 beside the BMP280, every 2 s in a run | each window's means in points.csv, the room's and, from firmware 0.4, each part's own before any offset, and from firmware 0.5 each made the room's by the board with its own offset; the temperature at Start in config.json, and from 0.5 the part it came from | the air's density per dwell; the wake's pressure corrected ([below](#thrust-and-efficiency)); each part set beside the room's, to judge each part's offset again ([below](#the-rooms-sensors)) |
| The silences; the zeros | sound and vibration with the motor still, before the sweeps and after them, and a `listen` before Start, if any; the cell, the wake's pressure and the idle current before, at the turn -- unless the sweep runs straight on, `top_turn_zero` no -- and after each sweep | audio/ and vibration/; points.csv; config.json's `room_noise` | the backgrounds, the room's floor and its change, the zero lines, the idle draw |
| Events | commands, stops, warnings, notes | events.csv | what happened, and when |
| The board's health | its core's load, from firmware 0.7 each of its two cores' and the busier's, its internal RAM and PSRAM free and its chip's temperature, once a second ([the board's health](protocol.md#the-boards-health)) | health.csv, from firmware 0.2 on | whether the board itself had room through the run ([below](#the-boards-health)) |

[Sizes](protocol.md#audio): 4.32 MB of sound and 0.15 MB of vibration a 10 s dwell, about 103 MB a
23-point sweep, nearly all of it sound. **Not collected**: torque, a mark on the shaft, sound in the
ramps; so shaft power and the shaft's angle are estimates.

## What the board computes

What [the board's analysis](protocol.md#analysis) lists, and no more: sums, medians and one filter a
sample, cheap, checkable and ready in time for the run, the watch and the results page. Spectra,
models and comparisons would compete with the recordings and the card's writes and tie each method
to a firmware release; on a computer they rerun on old experiments.

## What the host computes

Python 3 with numpy, scipy and matplotlib, and [MOSQITO](https://github.com/Eomys/MoSQITo) for the
psychoacoustic models, installed with them, its models design until built; each number per dwell
and microphone, drawn against speed, thrust and power.

### Thrust and efficiency

**Thrust** comes from telemetry.csv's counts and the zero lines ([steps](protocol.md#steps)), which
keep the propeller's weight out; its mass is a cost instead: **net lift**, thrust less that mass, is
what a craft gains. A sweep with no zero at its turn has one zero line, from its zero before to its
zero after, under both legs. The ground effect ([stand.md](stand.md#checks)) and the cage's effect
([bring-up](bringup.md#the-cages-effect)), alike in every run of a diameter, are optional
corrections for absolute numbers; across diameters [a bias stays](readme.md#comparing-propellers).

**Efficiency.** C_T and C_P as [readme.md](readme.md#ranges-and-expected-numbers) defines them, ρ
per dwell by CIPM-2007 from the room's pressure, temperature and humidity (to 0.15 %, computed);
without them, a typed temperature and standard pressure (3 °C or 1 kPa is 1 % of ρ, computed). The
analyzer computes ρ ([the analyzer](#the-analyzer)); the coefficients are still design. Shaft
power comes from a motor model: the motor's current I solves P = E I + R I², with E = N ÷ kv for N
in RPM, R between two leads (the experiment's [config.json](protocol.md#configjson)) and P the power
less the idle draw times the ESC's [97-99 % efficiency](readme.md#comparing-propellers); shaft power
is E (I − I₀), I₀ solving the same on the baseline at that speed: an estimate, poor at light load.
**The figure of merit** FM = √(2/π) C_T^1.5 ÷ C_P, ideal power by momentum theory over power spent
(0.45 at readme.md's coefficients, computed), rates the propeller on shaft power, the drive on
electrical. **Thrust per watt** (g/W) is read against thrust, the fair way; its **efficient band**
is the thrust range within 5 % of its best. Electrical g/W peaks where the drive's fixed losses stop
dominating; the propeller's own is read on the figure of merit, as even an ideal propeller's g/W
falls as 1/√T. **Energy**: the power to hold a target thrust, and the minutes a battery lasts at it.

**Hysteresis and repeatability.** Each leg is read at the other's speeds; a gap beyond the sweeps'
scatter points at warmth (the zero lines remove only straight drift; with no zero at the turn a
shift inside the sweep is spread over both legs, and reads as such a gap), a creeping print, a
slipping hub, or air recirculating in the room, which raised some of a rotor's harmonics by over
15 dB in a closed chamber (Stephenson and others). Means across sweeps carry 95 % intervals
(Student's t), differences between experiments intervals for unequal scatter (Welch's t-test); a
propeller remounted and measured again gives the scatter between mountings, which comparisons
include.

**Local loading.** The mouth faces up into the wake: by momentum theory its total-pressure rise, the
SDP810's reading × 966 ÷ p for the room's pressure p in hPa ([why](protocol.md#analysis)), is the
**local loading** of the disc's ring that air came through, further out as the wake contracts
([per diameter](#what-is-collected)). Its **ratio** to the average, thrust over area, is that ring's
share: at equal thrust and diameter it tells apart blades that load the disc differently. Cautions:
swirl meets the mouth at about 10-30° (estimated), and its own dynamic pressure adds tan² of that angle
to the reading, about 3 % at 10° and 33 % at 30°; the barb reads to 1 % within about ±20°, a coned
sleeve ±28° (Gracey); turbulence adds a few percent, which no dwell removes; the motor and seat bend
the wake's core, so the ring is estimated; the probe sounds in each wake.
**Built**, in [the analyzer](#the-analyzer): the wake from the zero line × 966 ÷ p at each dwell and
settled point, the ring r/R from the mouth's place through tools/stand.py's own contraction, the
average loading and the ratio per point, per sweep and over the run, each a ratio of sums, with the
spread across the sweeps; the wake set against the base, at equal thrust between propellers, and
every experiment's drawn together.

### Acoustics

**Built now, in [the analyzer](#the-analyzer): the loudest point, the noise across the run, and
each settled point's one-third-octave bands, level above 18 kHz, spectrum and tones.** Each
microphone's file is read once, its levels and its Welch power shared by all of them, a file read
one bit late put right first ([below](#recordings-read-one-bit-late)).
**The loudest point** is the settled dwell, one not flagged `unsettled` or `aborted`, with the
greatest A-weighted level at any microphone, each level the analyzer's own from the WAV file less
the position's offset, else points.csv's; the first in points.csv's order wins a tie. The report
gives its loads (the target and measured speed, thrust, electrical power, the power less the ESC's
idle draw and g/W less idle, as the charts take them), each microphone's A-weighted and unweighted
level less its offset, or the file's own at the nominal sensitivity where the offsets are unknown,
and each microphone's **spectrum** by Welch's method over the whole recording: Hann windows of
16,384 samples at 48 kHz, as long in time at another rate, overlapping by half, 2.93 Hz bands, 28
windows averaged over the shortest dwell, scaled so that a tone reads at its own level, in dB SPL
less the offset, or at the nominal sensitivity where the offsets are unknown, as the caption then
says. The chart runs from 20 Hz to 20 kHz. Its **tones** come from the measured speed n: the shaft,
n ÷ 60; the blade-passing frequency (BPF), B × n ÷ 60 for config.json's `propeller.blades` B, and
its harmonics to 5 × BPF or 20 kHz, or, for a baseline or blades not given, the shaft's own orders
to 5 ×; and the motor's electrical frequency, `pole_pairs` × n ÷ 60. A tone below 20 Hz, a slow
dwell's shaft, is in the table and not on the chart. A tone's level is the greatest band within
±2 % of it, and at least a band either side, which takes in a tone halfway between two bands, 1.4 dB
low. **The delta to the base** sets it against the base's settled dwell with recordings nearest in
measured speed, accepted within 5 %: its spectra drawn beneath in grey, each tone's level there at
the same order of the base's own measured speed, and the difference, microphone by microphone;
further than 5 %, the spectrum is drawn alone and a line says so. A line says too when the base's
microphones' offsets are unknown and this experiment's are not, or the other way about: each
difference then carries that microphone's offset. Then the strongest five other peaks of the
loudest microphone's spectrum, local maxima away from the tones, each standing 6 dB or more above
the floor around it, the median of the bands within a sixth of an octave either side and at least
ten bands either side, each as a multiple of the shaft: a Welch average's ripple on a broadband
floor is a local maximum too, and so is the top of a broad hump of noise, and neither is a peak; a
tone that a wandering speed spreads is one peak, its louder maximum, and none is kept within a
louder one's reach.
**The noise across the run** maps, for each microphone, every recorded window in the order
measured -- the silence, each dwell, an unsettled or aborted one marked, the silence after -- a
column each, its spectrum in 1/24-octave bands from 20 Hz to 20 kHz: each band the greatest of the
2.93 Hz bands in it, so that the colours read on the spectrum's scale and a tone keeps its level,
and its contrast against the noise, at every frequency, where an energy mean would read it 8 dB low
at 1 kHz and 18 dB at 10 kHz; broadband noise reads a dB or two above its level per band. One colour
scale serves all of a run's microphones, from its quietest band to its loudest in 5 dB steps; a
column with no file, one the analyzer cannot read or one too short for a spectrum is left blank,
and the caption counts each; each dwell's column is marked at its shaft, BPF and 2 × BPF, a
baseline's or a propeller's whose blades are not given at its shaft alone, so that the tones'
staircase reads against the marks. A dry run gets neither tones nor marks, as its speeds are
simulated; its levels, spectra and map are drawn. A run of its silence alone, as every run that is
not a dry run while the firmware's real runs are off, has no loudest point, and a map of its one
column, two with a silence after.
**Each recorded window's bands**, at each microphone, come from the same Welch power: its
**one-third-octave bands** (IEC 61260-1, base ten), 31 of them, their exact mid frequencies
1000 × 10^(x/10) Hz for x from −17 to 13, nominally 20 Hz to 20 kHz, their edges the mid frequency
× 10^(±1/20). A band's power is its bins' density × the bin width: Welch's power, scaled so that a
tone reads at its own level, ÷ the Hann window's equivalent noise bandwidth, 1.5 bins, which reads
noise and tones alike; a bin straddling a band's edge is shared in proportion, each bin a rectangle
one bin wide about its frequency. Each band is given unweighted (Z) and A-weighted, each bin
weighted by the power gain of the filter the window's dB(A) comes from, the board's at 48 kHz,
IEC 61672-1's at another rate, so that the A-weighted bands add up, by energy, to the window's
A-weighted level, but for the sound outside them: below 17.8 Hz, where the weighting leaves little,
and from 22.4 kHz to the Nyquist frequency, which the board's filter weighs only 9.2 to 9.3 dB down,
so that a tone there counts in the window's dB(A) and in its level above 18 kHz but in no band. A
band reaching above the file's Nyquist frequency has no value; one with no power is drawn at its
scale's floor and written as no value. The 20, 25 and 31.5 Hz bands are narrower than three of the
spectrum's 2.93 Hz bands, so read roughly. A file of one value throughout, zeros or a microphone
stuck at one count, has no level, weighted or not, as the board calls such a microphone not live:
its filter's rounding alone would read some −300 dB SPL. **The level above 18 kHz**, above most
adults' hearing, is unweighted, from 18 kHz to the Nyquist frequency, 24 kHz at 48,000 a second:
dB(A) weighs that sound 7.7 to 9.3 dB down (the board's filter, computed), where louder bands below
hide it, so it has a level of its own. Its caution: the INMP441-class microphones are specified to
15 kHz, their −3 dB point, so a level above 18 kHz reads low, by an amount the part does not
specify; set propeller against propeller at one microphone, both meet the same response; nothing
above the Nyquist frequency is recorded. At each settled dwell, the loudest point's **tones** are
read at the dwell's own measured speed, by the loudest point's rules, and at the orders of every
experiment set against it as its base, so that a comparison reads none of its files again; none in a
dry run. **Each settled point**, a target speed with its settled dwells pooled over legs, attempts
and sweeps, takes each quantity as the arithmetic mean, in dB, of its dwells' values, a dwell
without one left out: the A-weighted level as the charts take it, so that at equal speed it is
deltas.csv's, a dwell points.csv gives no window keeping its level from there; the unweighted level,
the level above 18 kHz, each band and each tone; and its **spectrum** in the noise map's 1/24-octave
bands, each the loudest of its 2.93 Hz bands, continued past 20 kHz to the Nyquist frequency. A
point's bands, each the mean in dB of its dwells', come close to its A-weighted level where its
dwells' spectra are alike, and fall below it where a tone crosses a band's edge between them,
reading low in both bands: so they add up to its dB(A) only as far as its dwells' spectra agree.
Each level's **scatter across the sweeps** is the greatest less the least of each sweep's mean
there, with two sweeps or more. Each file's Welch power is let go as soon as no later step reads it,
so that the analyzer holds about one experiment's at a time.

**The rest of this section is design**, not in the analyzer yet: the C-weighted level, the
backgrounds' corrections, the longer windows for tones, a spectrogram within a dwell, orders and
the synchronous average, harmonics against tip speed, modulation, impulses and coherence, and
directivity.

**Levels.** Pascals by each microphone's nominal sensitivity less its swap-test offset
([readme.md](readme.md#what-each-sensor-resolves)); per dwell the Z-, A- and C-weighted levels
(IEC 61672-1) and the one-third-octave bands (IEC 61260-1), the bands and the A-weighted and
unweighted levels built ([above](#acoustics)). **Two backgrounds**: the
room's floor, and the baseline at the same speed, which adds the drive's, a real source at these
sizes (Zawodny and others), though quieter unloaded; so a propeller's own sound is the total less
the baseline alone. **The room's floor** is the energy mean of the silence before the sweeps and the
silence after them, 10 lg((10^(a/10) + 10^(b/10)) ÷ 2) for their levels a and b: the level over
both windows, as they are equally long. Two silences more than 3 dB apart at a microphone mean
equipment started or stopped nearby, the floor held at neither end and a correction near it is
doubtful: the board flags the silence after's row `room_changed`. With one silence, as in a run
ended early, the floor is its level. A band within 3 dB of its background is an upper bound,
flagged and left out; 3-10 dB above, it is corrected to L + 10 lg(1 − 10^(−ΔL/10)).

**Spectra.** Welch's method, Hann windows overlapping by half, of 32,768 samples (1.46 Hz) for tones
and 4,096 (11.7 Hz) for broadband: over a 10 s dwell a broadband bin scatters by −1.8/+1.5 dB and
±0.6 dB (95 %, computed), so bands and smoothed spectra are compared, never bins. A spectrogram of a
dwell shows what its mean hides: the speed hunting, near tones beating, recirculation building.
The 32,768-sample spectrum is built for loose recordings, each peak read between its bins by a
parabola through the three bins' levels in dB ([bring-up's checks](#the-analyzer)); for an
experiment's tones it is design.

**Orders and the synchronous average.** Each recording is resampled to the shaft's angle (computed
order tracking; Fyfe and Munck), keeping orders sharp as the speed wanders: 0.5 % spreads a 5 kHz
harmonic over ±25 Hz. With no mark on the shaft, the angle is the blade-passing tone's phase in a
band narrower than the shaft rate, which keeps blade differences out; telemetry's speed centres it.
Time-synchronous averaging over a 10 s dwell's 470-3,800 revolutions keeps what is locked to the
shaft and lowers the rest by 27-36 dB (computed; Braun): the average is the tonal part, the residual
the broadband, their energies the tonal share: a lower bound, as tones whose phase wanders leak out.

**Harmonics against tip speed**, on logarithmic axes, for each blade-passing harmonic k × B × n and
each broadband band: the slope in dB per decade is ten times the power of speed a source follows, 50
for turbulent trailing-edge noise (Brooks, Pope and Marcolini), 60 for a compact dipole (Curle). A
change of slope marks a new mechanism: a resonance, laminar vortex shedding, a blade that flexes.

**Modulation, impulses, coherence.** The envelope (Hilbert transform) of a broadband band, 2-8 kHz
say, has a line at the blade-passing frequency when each blade's noise swells as it passes, and at
the shaft's when one blade is louder. Kurtosis and crest factor by band (spectral kurtosis; Antoni)
flag impulses, a loose hub or a rattling lid, against the base's (a sine's kurtosis is 1.5, noise's
3). Coherence between microphones is near 1 at the tones; noise at one microphone alone, growing
fast with speed, is flow on its port, which the coherent output power removes (Bendat and Piersol).

**Directivity, crudely.** The places lie 41° above the plane, in it and 38° below
([stand.md](stand.md#the-microphones-places)). Steady loading's tones vanish on the axis; in Gutin's
formula thrust's term adds to torque's on the wake side, so they peak up to 17° below the plane,
2-11 dB louder at the bottom microphone than the top (computed); thickness noise peaks in the plane;
thrust fluctuating as each blade passes the cell radiates along the axis. Below 285-376 Hz the
microphones are in the hub's near field; the base and lid reflect; the holder shades the bottom one.

### Recordings read one bit late

**Built, in [the analyzer](#the-analyzer).** Every firmware before 0.9 read each microphone one
clock late: of a sample's 24 bits the first, its sign, was lost, and a 0 came in behind the last. A
value v arrived as 2 v cut to 24 bits. **Every level is 6.02 dB too high** for it, in points.csv as in
the files, which changes no comparison between two of them. **And a value beyond half of the
microphone's full scale**, 114 dB SPL for a tone that just reaches it, **has its sign turned**, which
crackles and adds noise of its own, up to another 6.5 dB in a window's A-weighted level. Of the first
eight experiments' 363 recordings, all read so, 61 hold such samples: 57 of the bottom microphone's,
in the propeller's air stream, and four of the plane's, at the higher speeds. So a loud window's
level, set against a quiet one's, was too high by more than either's 6.02 dB.
**Found by the file itself**: none of its samples is odd, where a microphone's own lowest bit is as
often 1 as 0. The firmware's version is not asked.
**Put right as it is read, never on the disk** (tools/analyzer/late_bit.py): a card's files, and
those kept in [propellers/](../propellers), stay as the board wrote them. A recording that never came
near half of full scale is halved, which is exact. In a louder one each sample has two readings, one
full scale apart, and the sound around it decides: a linear predictor of order 32, learnt from the
recording, says what each sample should be from those before it, and runs of samples are turned to
their other reading wherever that lowers the squared misses' sum, until no run does.
**How well**, on sounds whose every sample is known: the 24 loudest recordings, put right, made 7 %
quicker, softer or louder, and read one bit late again. About one sample in 10,000 comes back wrong,
nearly all in the few loudest, where the air drives the microphone to its limit for milliseconds; the
A-weighted level is then within 0.05 dB and each one-third-octave band within 0.2 dB.
**What follows it**: every level, band, spectrum and tone, so that a run read in step and a base read
late compare as they are; a level only the board has, `listen`'s before Start or one whose file is
missing, is taken 6.02 dB lower. points.csv's levels alone are held to the file as the board read it,
within the same 0.01 dB, as they were worked out from those samples. The report says so among each
experiment's facts, *Microphones' recordings*, and recordings.csv gives each such file's
`turned_samples`, 0 for one only halved, and its `as_read_a_weighted_db`, both empty for a file read
in step.

### The cepstrum

The **power cepstrum** is the inverse Fourier transform of the log power spectrum, here Welch's
average, so the noise between harmonics is averaged before the logarithm magnifies it (Bogert, Healy
and Tukey took its power spectrum; see Randall). The **complex cepstrum** keeps the unwrapped phase:
invertible, so an edited signal transforms back, but only a deterministic one whose phase unwraps
cleanly, such as the synchronous average (Childers, Skinner and Kemerait). For a propeller:

- **Rahmonics** at the blade-passing period 1/(B n) and its multiples, about 0.8-11 ms over the
  [windows](readme.md#ranges-and-expected-numbers): one peak for a family of harmonics, standing out
  when single harmonics drown in broadband noise. On the order-tracked signal the quefrency is in
  revolutions, so they stay at 1/B and 1 revolution at every speed and a sweep's cepstra line up.
- **Blade against blade.** Alike blades repeat every passage, every B-th rahmonic landing on a
  multiple of the shaft period 1/n; blades unlike in pitch, tracking or mass repeat only once a
  revolution, lifting the rahmonics at multiples of 1/n above their neighbours: the ratio indexes
  the difference. The motor's tones, at pole pairs × n, do too, so the baseline is the reference.
- **Liftering.** A short-pass lifter below the first rahmonic keeps the envelope: the broadband
  shape, with the cage's and the microphone's responses. A comb lifter clearing the rahmonics gives
  back, with the original phase, the signal without its tones (cepstral editing); keeping only
  quefrency 0 whitens it (pre-whitening; Borghesani and others) for a rattle's envelope spectrum.
- **Echoes.** An echo of strength r at delay τ adds log|1 + r e^(−j2πfτ)| to the log spectrum, a
  ripple of period 1/τ, so a peak at quefrency τ and smaller ones at 2τ, 3τ, alternating in sign.
  For a source at the hub (computed from [the places](stand.md#the-microphones-places)), the base
  returns 0.75, 0.55 and 0.15 ms after the direct sound at the top, plane and bottom microphones,
  the last mostly blocked by the holder; the lid 0.06, 0.50 and 0.69 ms; the far wall 0.79, 0.87 and
  0.80 ms; sources round a 100 mm disc spread each by up to ±0.2 ms. The half-open lattice reflects
  more at a few kilohertz than at the fundamentals (an estimate), so the peaks are weak, clearest in
  the synchronous average's residual: a comb samples the ripple only at its harmonics. Echoes stay
  put across speeds while rahmonics move as 1/n, meeting only at the fastest three-blade points; the
  room's, several milliseconds, meet them everywhere, so the room stays as it was between A and B.
- **Cepstral distance** over the coefficients a lifter keeps, quefrency 0 left out: by Parseval's
  theorem the RMS difference of two smoothed log spectra, in dB. Only quefrency 0 carries a gain,
  and a microphone's response and the cage's echoes add the same terms to every propeller at one
  place, so a difference cancels them; between sweeps of one propeller it gives the floor.
- **Timbre**: the cosine transform of log band energies (mel-frequency cepstral coefficients; Davis
  and Mermelstein), the first terms the spectrum's tilt and curvature: a few numbers a dwell.

**Where newer methods do better.** The cepstrum detects a family and times an echo, but a rahmonic
mixes its harmonics through the logarithm: levels and phases come from the order spectrum and the
synchronous average. Broadband noise the blades modulate is cyclostationary: its spectral
correlation shows which band carries which modulation (Antoni). A swept sine from a loudspeaker at
the hub's place measures the cage's response directly.

### Psychoacoustics

Per dwell and microphone: loudness in sone, N5 for a varying sound (ISO 532-1, Zwicker's method);
sharpness (DIN 45692); roughness, from modulation at about 15-300 Hz, and fluctuation strength, from
slower modulation (ECMA-418-2, or Fastl and Zwicker); tonality (ECMA-418-2) and each tone's
tone-to-noise and prominence ratios (ECMA-418-1); and psychoacoustic annoyance, which combines them
(Fastl and Zwicker). MOSQITO computes loudness, sharpness, roughness and the two ratios; tonality,
fluctuation strength and annoyance need code of their own. **Calibrated or relative:** levels, bands
and spectra compared at one microphone, the two ratios, the tonal share, kurtosis, coherence and the
cepstrum need no calibration: a sensitivity error cancels or never enters. The models depend on the
absolute level, through the hearing threshold and their compression: the nominal sensitivity's
[±3 dB](readme.md#what-each-sensor-resolves) moves loudness by about ±23 % where it doubles every
10 dB (computed), alike for A and B, so rankings hold well above threshold and values in sone do
not. None predicts what a listener outside hears: the cage's near field is nobody's ear.

### Vibration

Per dwell and axis, from the [vibration files](protocol.md#vibration) at the window's measured rate:
**spectra** by Welch's method, 2,048-sample Hann windows (0.9 Hz), in mg; **orders 1 and 2**,
tracked with the audio's shaft angle ([above](#acoustics)): order 1 is imbalance. Known only within
a blade passage, that angle cannot say where to balance: the **four-run method** does, from order 1
without and then with a trial mass at three places 120° apart. **Blade-passing orders** where the
band, about 500 Hz, holds them: below about 15,000 RPM with two blades, 10,000 with three
(computed). **The Campbell diagram** with [the tap test](bringup.md#the-tap-test)'s modes and their
damping. **Coherence** with the microphones below the band's edge tells the stand's shaking from the
air's sound. A, B and the base compare as their sound does. **Cautions** (computed): the chip's
filter is specified only to its band, so levels near and above the edge, the holder's sway's among
them, read low, and lines above the Nyquist frequency, about 940 Hz, fold back: three blades' tones
to about 640-940 Hz, above the band; second blade-passing harmonics near 1.5-2.3 kHz into it; the
gyroscope's drive, 12.5 times the rate, to exactly half the rate, a fixed line, and its second
harmonic to 0 Hz, which the mean removes; the ESC's PWM, 24 kHz by default, and the motor's own
tones, anywhere below the Nyquist frequency as the rate varies within its ±5 %, placed by each
dwell's measured rate. The analyzer marks lines fixed in frequency or off the shaft's orders.
**Built, in [the analyzer](#the-analyzer):** the stand's safety view, *Vibration* in each run's
section, after the wake and before the dwells' table, one section beside the run's own limits
([the vibration's limits](#the-vibrations-limits-and-the-stops)): each axis's RMS less its mean in
mg, points.csv's, the analyzer's own from the dwell's file where it read one, against the speed,
the base's beside it, and against the thrust, a panel per axis, the legs apart and a dwell that did
not settle a ×; each axis's samples at the sensor's rail, ±16 g at the board's 2,048 counts per g,
counted from the file, where the chip clipped them, so that the window's RMS reads low: a lower
bound, marked with an open triangle in the charts, ≥ in the tables, its share of the samples given.
The file's rail is 16-bit PCM's two ends and −32,767 too: the board writes the file in the stand's
axes, and an axis `stand.vibration_axes` turns round holds the chip's 32,767 as −32,767. **One way
for each dwell**: where the analyzer read the dwell's file, the file says which axes reached the
rail and how often, as it holds every sample the board's `vibration_full_scale` warning is raised
on; where it read none, that warning inside the dwell's window, in its own boot, marks all three of
its axes ≥, as the warning names no axis and counts no sample, its share then "warned". The charts
are on a logarithmic scale, so that a run that shakes ten times another's leaves both readable, the
base's against speed over the run's speeds alone; the words give the largest RMS and the base's at
that speed, ≥ where a dwell of either point it is taken between reached the rail, the dwells that
reached the rail, and the run's watch and ceiling; a down leg whose
largest RMS is more than twice the up leg's interpolated at the same speed is said as a banner, as a
print or its seat may have changed at the top, where neither side rests on a dwell at the rail -- a
ratio of two lower bounds bounds nothing, and is said undecided; and one table, folded, gives every
dwell's three axes, its thrust with the range its zeros allow, its share at the rail, its highest
axis as a % of the ceiling and the watch's excursion as a share of its band. With dwells and no
level in any, the section is one sentence saying so. *The experiments together* draw every
propeller's vibration against thrust, a panel per axis, the stand's view at equal work; the section
of every run against one base draws it against speed ([every run against one
base](#every-run-against-one-base)); analysis.json's windows carry each dwell's samples and its
samples at the rail by axis (`vibration_samples`, `vibration_<axis>_rail`), and whether the board's
warning came inside it (`vibration_warned`). The spectra, the orders and the rest above are still
design.

### Diagnostics

- **Imbalance**: order 1, in the sound and the vibration, and the cell's scatter rising with speed,
  against the base's, as [bring-up](bringup.md#the-cages-effect) checks the first propeller.
- **Blades unlike**: the shaft orders between the blade-passing ones (for two blades, half the
  blade-passing frequency and its odd multiples), the cepstral index, and the synchronous average
  less its own average over one blade passage: what differs between the blades, as a waveform.
- **The drive**: the motor's tones at pole pairs × n and their multiples, and its bearings' at
  orders that are not whole numbers, are in the baseline too; baselines over months track its wear.
- **The stand**: a waterfall of every dwell's spectrum against speed, a Campbell diagram, draws
  orders as rays from the origin and [the tap test](bringup.md#the-tap-test)'s modes as vertical
  lines; a tone swelling where they cross is the stand's. Lines fixed in frequency and present in
  the silences are electrical ([the microphones](bringup.md#the-microphones)).

### Comparisons and verdicts

**Built now, in [the analyzer](#the-analyzer).** Each settled point is set against its base at equal
thrust, from the zero line, at equal electrical power and at equal speed: the point's mean x along
the axis over the dwells that have both the axis and the quantity, and the base's value there, in dB
for a level or a band, by its order of the shaft for a tone; none outside the base's range, never
extrapolated ([the base](protocol.md#the-base)). Along the speed the value is interpolated between
the base's two settled points nearest in speed, as deltas.csv's, and a point a few RPM past the
base's first or last settled point, within 1 % of its speed, is that point measured again -- one
target measured by two runs lands a few RPM apart, and no other target lies so near -- and takes its
value; along thrust and power, the base's
settled points are walked in the order of their target speeds, as a sweep visits them, and the value
is interpolated along the one stretch between two of them that holds the point's thrust or power.
Where the base's thrust or power falls back as its speed rises -- a printed blade that flexes at the
top of its sweep does -- two stretches or more may hold it: the base then has that thrust at two
speeds and two levels, so no base value is given there (`base_turns_back` in comparisons.csv, "turns
back" in the report), and a note names the base's speeds where it falls; the charts join each
experiment's points in the order of their targets, so that such a base is drawn turning back. A
baseline, the experiment or its base, is compared at equal speed only: it makes no thrust, and its
sound at a speed is the drive's, a background; its thrust and g/W are then given in their own units
alone, in comparisons.csv and analysis.json too, as a share of its thrust, the cell's noise, would
say nothing, and the headline gives its power in watts; and its own section, as a dry run's, draws
nothing against thrust. A dry run, either side, is not compared: nothing turned. Each axis sets the
loads beside the levels, each percentage 100 × the delta ÷ the base value's size: at equal speed the
thrust, the power and g/W less idle; at equal thrust the power, g/W and the speed; at equal power
the thrust, g/W and the speed. **The verdicts**, per axis, of the A-weighted, unweighted and
above-18-kHz levels at each microphone and at the microphones' energy mean, 10 lg of the mean of
10^(L/10) over the microphones both have: *the same* when every delta is exactly 0; *no difference
beyond the sweeps' scatter* when the scatter is known at every point compared and every |delta| lies
within it, the scatter at a point the larger of the experiment's there and the base's at its two
neighbours; else *louder* when every delta is above 0, *quieter* when every one is below, else
*mixed*, with the least and the greatest delta to a hundredth; with one sweep there is no scatter to
judge by, and the verdict says so; *not compared*, with the reason found -- the base has no level at
that microphone, one side has no settled point with a thrust, or with the level, or no point lies
within the base's range -- where there is no point to judge. **A level at its room's floor**, within
3 dB of the energy mean of its experiment's two silences' levels, is mostly the room's and the
microphones' own noise, and only a bound: a delta against a base at its floor is at least what it
reads, one at this experiment's floor at most, and with both there says nothing; a verdict is
judged on the points above both floors, the others left out and counted, and with none it is
*louder by at least* when every point has the base alone at its floor and every delta above 0,
*quieter by at least* when every point has this experiment alone at its floor and every delta below
0, else *not compared*, saying why: a propeller with a tone above 18 kHz against a base with nothing
there is louder by at least what it reads, never by exactly that. **The headlines**, on the microphones'
mean of dB(A), join loudness and efficiency: at equal thrust, with the power, *quieter and more
efficient*, *louder but more efficient*, *quieter but less efficient* or *louder and less
efficient*; at equal power, with the thrust, *quieter and stronger*, *louder but stronger*, *quieter
but weaker* or *louder and weaker*; a mixed side, or one within the scatter or the same, said as it
is, the loads judged by the same rule in their own units; at equal speed, the loudness, the thrust
and the power, each with its sign; and after each, a sentence of its own for the level above 18 kHz.
Their numbers are given to a tenth, or to a hundredth where a tenth would read 0.0, and a mixed
verdict's range to a hundredth, so that none reads -0.0. **The experiments together**, when two or
more with levels that turned are analysed: the microphones' mean of dB(A) against thrust and against
power, g/W less idle against thrust, and the level above 18 kHz against thrust, a dry run left out; a
baseline, which makes no thrust, stands there as a column near 0 g, the cell's noise, and the words say so;
against speed, as the wake is drawn, the x axis is the propellers' span, a baseline drawn over it alone.
Each run is named as the table of the runs names it ([every run against one
base](#every-run-against-one-base)), its up leg a solid line with filled marks and its down leg
dashed with open ones, so that a leg's offset is not read as the speed's, and a dwell that did not
settle a × of its colour off both lines.
**The rest is design**: the 95 % intervals by Welch's t-test, the targets `--thrust` and `--power`,
the Pareto view, the backgrounds' corrections and the psychoacoustics, as below.

A, B and C are set against their base at equal thrust, equal electrical power and equal speed,
interpolated within the ranges they share, never extrapolated ([the base](protocol.md#the-base)):
each microphone's level, A-weighted and unweighted; the spectra at the target thrusts, overlaid; the
difference in each one-third-octave band and blade-passing order, with a 95 % interval from the
sweeps' scatter or, with one sweep, a floor from the dwell's Welch segments, so marked, as they
leave out the scatter between sweeps and mountings. A short table at a few target thrusts or powers
(`--thrust`, `--power`, not built yet) gives each one's power or thrust, g/W, level, dominant
frequencies and difference to the base. **The Pareto view** puts each propeller at a target thrust
as a point of g/W against loudness: those no other beats on both form the front. **Verdicts** come
with the numbers behind them, so that a reader can disagree: *quieter at the same thrust*, *cheaper
at the same loudness*, both, or *louder but more efficient*, naming the bands or orders that make
the difference; *efficient but narrow* (a high best figure of merit, a narrow band) or *forgiving*
(a lower best, a wide band); *quiet and economical but weak* (low loudness and good g/W, the target
thrust out of reach in its window); *tonal* or *broadband* (the tonal share, the strongest tone's
tone-to-noise ratio); *harsh* (sharpness or roughness above the others' at equal loudness);
*unbalanced* or *blades unlike* (order 1 or the blade index above the base's); *hysteretic* (legs
apart beyond the scatter); *no difference* (every interval spans zero).

### Every run against one base

**Built, in [the analyzer](#the-analyzer).** A report of several runs reads as one comparison: who
is who first, then each run against one base, the same for every run, so that each reads beside the
others in one place. No run is set against another: the base alone is the reference. To set C
against A, make A the base, `--base <A's id>`, and analyse the two: a propeller as the base makes
thrust, so C is then compared with it at equal speed and at equal thrust and electrical power, as
[comparisons and verdicts](#comparisons-and-verdicts) says, within A's range and never extrapolated,
and the experiments table's column *At equal thrust* gives C's headline there in short; that column
is shown only where some run has such a headline, which only a run set against a propeller can, as
against the motor alone there is no thrust to be equal to, and a run without one reads a dash there.
**The motor alone is never set against a propeller**: a baseline among the inputs when `--base`
names a propeller keeps its own base, or none, as it makes no thrust to compare and its g/W against
the propeller's would read -100 %; its section says so, it is left out of the section of every run
against that base, which names it, and it is drawn with the rest in the experiments together.

**In short**, the report's first section where two propellers or more reach a common thrust: one row
a run, its electrical power and its mean A-weighted level at up to three round thrusts -- the
greatest every run reaches, the greatest more than half of them reach, and the one midway -- the
least power first and in bold, a dash where a run has no settled points either side of the thrust.
Beside each quantity, *Legs apart*: the most a settled point of the run's down leg differs from its
own up leg at the same thrust. It is what one propeller did twice within minutes, so a smaller
difference between two runs says little; the levels are not ranked for that reason. Under the table,
*What stands out*, sentences the analyzer writes from the same data, each only where the data shows
it: the least and the most power; the levels' range at each thrust beside those runs' own legs, and
the thrusts where it is no wider than they are; the runs whose legs are 3 dB or more apart; the runs
that settled only below the greatest thrust; those the throttle's ceiling, set from `top_rpm`, held
at their top; and those the stand weighed far from their declared mass.

**The table of the runs**, next, before any check: each run's name, as every legend
and table gives it -- the propeller's id and diameter from config.json, or "the motor alone" for a
baseline, its supply to a tenth of a volt where the runs' supplies differ, its own name in
parentheses where the propeller's id is not already it, a propeller without an id called by the
run's name once, and its id after it where two would read
alike -- its id linked to its section, the propeller, its diameter, the mass it was declared with
(`propeller.mass_g`) and the stand's weighing of it (`propeller.weighed_mass_g`), the two set apart
where they differ by more than 1 g and 20 %, for a baseline what the cell read with nothing mounted,
the blades, the material, the supply kept at Start, the firmware, its dwells settled of those
recorded and the dwells its sweep planned, a dry run said so, the highest speed a dwell reached with
its thrust and power, "not settled" where that dwell did not and "simulated" in a dry run, what ended
each up leg's climb -- the range or power rule in the analyzer's own words with the speed it turned
at, two points in a row unsettled, which the board turns at and gives no event of its own, a stop and
its reason, or the planned top reached -- and the operator's notes as typed, each `%20` a space and
`%25` a percent sign again. Each run's section gives its name first, under the heading, which stays
its id, the anchor the tables link by. The experiments table names each run beside its id, names
the base so beside its own, and flags a base whose supply is more than 10 % from the run's, the
board's own `base_supply` rule.

**Each run's line**, under its facts: its dwells settled of those recorded, and of those planned;
each that did not, its target and the speed it reached, and where the throttle held it, the throttle
ceiling at the run's voltage, the throttle's mean and greatest over each dwell from telemetry.csv --
a mean below the ceiling where the throttle reached it for part of the window, a greatest above it
where the board, working the ceiling out again from the loaded supply, raised it as the supply
sagged -- and the volts the mean gave the motor, the throttle's share of the supply; its top; what
ended its climb; and, where no target speed was measured settled on both legs, as one sweep with its
down leg offset measures none, that a leg's offset cannot be told from the speed's own effect there.
The facts give the operator's notes too, and the declared mass beside the weighing. **A dwell that
did not settle**, unsettled or aborted, is a × of its colour in every chart that draws dwells or
points, off its leg's line, which joins the settled ones alone, the legend and the caption naming
the mark; **the loudest point** names a louder dwell that did not settle, which it passes over.
**The Events** show the setup check's warnings and refusals at Start, the replies to the client that
started the run, beside the stops, warnings and notes.

**Against the base**, each run's table gives each settled point's leg, "both" where its dwells were
on each; against the motor alone **the propeller's own thrust per watt**, the thrust over the power
less idle less the base's at the point's speed, in place of the run's g/W less the base's, which
would set the thrust against the cell's noise. That delta of power is the power the propeller adds
to the unloaded motor's, and it also carries the load's own losses in the motor's windings and the
ESC, which grow with the current: so the share is the propeller's and the drive's together, not the
propeller's at its shaft, which [the motor model](#thrust-and-efficiency) would give. **A base whose
supply differs** by more than 10 % is said in a sentence there, with the ESC's idle draw at each
voltage, the mean over each run's zeros of the idle current times the supply: the base's power and
sound are then a drive's at its own voltage, whose losses and noise at the run's were not measured.

**The range the zeros allow**: where the cell's zero moved by more than 0.1 g between the zeros
either side of a dwell, the board's `zero_drift`, the zero may have moved at any moment between its
two readings, so the true zero under the dwell lies between them and the true thrust between the
dwell's thrust against the zero before alone and against the zero after alone. The zero line's
thrust lies between the two, but in their middle only for a dwell midway between the zeros, so the
report gives the line's thrust and, in brackets, those two ends, "7.4 (6.1 to 7.7)", never a ± about
the line. A point's ends are the mean of its dwells', and a value interpolated between two points
has its ends interpolated the same way. Each value made from the thrust has its range moved with
it: g/W by the same share as the thrust, a delta from the run's least less the base's greatest to
the run's greatest less the base's least, a percentage at each corner of the two ranges, and a value
at a thrust -- the power or the level at the base's thrust, or at a round thrust -- with the run's
points moved to each end of theirs and the thrust looked up at each end of its own. Each is given to
the decimals that show the first significant digit of half the range's width, rounded to that one
digit first, never more than the column's own; a range that rounds to nothing leaves the value
alone.

**The headlines** of *Which is louder*, where two runs or more are set against one base, are judged
again over the range every one of them reached, from the greatest of their least speeds, or
thrusts, on the microphones' mean A-weighted level to the least of their greatest, a point within
1 % of either end counted in, as one target measured by two runs lands a few RPM apart, so that the
runs' headlines read alike; where the runs share no range, each run's headline is over its own,
said so. The table of every verdict keeps each run's own range, and says that its means may differ
from the headline's for it.

**Every run against the base**, a section after the experiments together for each base two runs or
more are set against, a dry run left out: the plain quantities with the base beside them against
the speed -- thrust, electrical power, the microphones' mean A-weighted level and each axis's
vibration, the last on a logarithmic scale, so that a run shaking ten times another's leaves both
readable, and without the base where it recorded none -- then each run's delta against the base at
its own points' speeds, the base interpolated between its two settled points nearest in speed, or
its end point's own within 1 % past it, and never extrapolated: thrust, electrical power, power less
idle, against the motor alone the propeller's own thrust per watt and against a propeller the delta
of g/W less idle in %, the A-weighted level a panel per microphone and one for their mean, and the
vibration a panel per axis; against a propeller, the electrical power in % and the mean level at
equal thrust too. Against speed the x axis is the runs' span and a twentieth of it either side, the
base drawn over that alone, as a base that runs on to 20,000 RPM would squeeze the propellers into
a corner. Each run in its colour, its legs apart, a dwell that did not settle a × off both lines, a
value whose dwell reached the vibration sensor's rail marked with an open triangle, a lower bound;
the base a thin grey line, its down leg dashed; a delta's chart dots the base's 0. The words name the
runs whose supplies differ from the base's, those that measured no speed on both legs and those,
the base too, whose zero moved; against the motor alone they say that nothing there is at equal
thrust. **The common tables** follow, one per quantity: a row per settled point of the base, its
leg, its speed and its own value, then a column per run, the run's value at the base's speed between
its own two settled points nearest in speed, or its end point's own within 1 % past it, never
extrapolated, a dash outside its range, and a row no run reaches left out: the thrust with the range
its zeros allow, the base's so too, the deltas of electrical power and of the power less idle, the
propeller's own thrust per watt or the delta of g/W in %, the mean level's delta and the largest
axis's vibration, ≥ where a dwell beside it reached the rail, the base's column so too; against a
propeller, the power's delta in % and the level's at the base's thrusts, the run walked along the
one stretch of its points that holds the thrust. After each value, the leg it is from: a value within
1 % of one of the run's points is that point measured again, ↑ on its up leg and ↓ on its down leg;
else ↑ or ↓ where both points it lies between are on that leg, and ↕ where one is on each or a point
holds both, as a leg's offset may then sit in the value. **Each run at equal thrust**, last against
the motor alone, which makes none: each propeller's own electrical power, power less idle, g/W less
idle -- the thrust over the power less idle there -- and mean level, at round thrusts two propellers
or more reach, the multiples of 0.5, 1, 2, 2.5 or 5 g times a power of ten that give at most
eight of them, a dash for a run that does not reach one, so that a run that stopped early is compared
as far as it went and the others go on; each run along its own settled points walked by target, never extrapolated, its leg's
mark after each: its own values side by side, none set against another. analysis.json gives each
run's name (`labels`), each base with its runs (`against_base`), and for each experiment its line
(`run`), its notes as typed, each point's thrust range by its zeros (`zero_ranges_g`) and the
propeller's own thrust per watt (`propeller_shares`); a comparison's axis carries its headline over
the shared range (`shared`).

## The analyzer

```
uv run tools/analyze.py INPUT ... [--base ID] [--zero-rule {auto,last,line}] [--out FOLDER] [--png] [--open] [--quiet]
    [--electrical-rpm ID=RPM,...] [--blades N] [--swap-test S,A,B,C,D] [--tap-test TOP,ACROSS,ALONG]
    [--moving-mass-g GRAMS] [--room-test ID] [--listen top=DBA,plane=DBA,bottom=DBA] [--vibration-test IDS]
    [--display-test OFF,ON] [--overlay A,B]
```

A command-line Python program, run on Windows, macOS and Linux alike through uv, which brings
Python, numpy, scipy, matplotlib and MOSQITO, its models design until built, at the versions uv.lock
pins ([the README](../README.md#the-analyzer-on-any-computer)); run by a Python without them, as a
computer's own `python3`, it says to run it through uv, exit status 2. uv.lock holds one set for
Python 3.10, one for 3.11 and one for 3.12 and later, between which a number written in full
precision can differ in its last digits and a chart in the report be laid out a fraction of a point
apart. Every text file it writes is
UTF-8 with LF line ends on each system, its paths as the system joins them, a backslash between the
folders on Windows, and it prints in UTF-8 whatever the system's code page. It reads no file a
computer adds to a folder it shows: macOS's .DS_Store and `._<name>`, Windows' Thumbs.db and
desktop.ini. It takes ZIP packs, folders copied from the card and loose WAV files,
such as bring-up's in manual/, of which it gives levels, spectra and bring-up's checks (below), and
for a vibration file each axis's mean in g, gravity's share, by which bring-up checks how the sensor
lies, beside its RMS in mg and the samples lost, in the axes the board wrote it. It finds each experiment by its config.json, its README.txt naming
format version 1, the only one the board has written, as another's files may mean something else,
and its base by the pack's index: a missing base is named, on the terminal too with what to do --
tick it with the experiment on the experiments page, or add its pack or folder -- and its deltas
left out; a ZIP file cut short while it was downloaded, an empty one among them, or one whose
directory a download or a copy damaged, is said so, to be downloaded again, exit status 1. A path
beginning `~/` that the shell left as typed, as it does inside quotes, is read from the home
folder. It writes into one folder, by default named after the first input, `pack_analysis` for
pack.zip and `pack_and_2_more_analysis` for it and two more, in the folder it runs in, each run of
characters a shell would need quoted one `_`, so that `pack_of_2_experiments (1).zip` gives
`pack_of_2_experiments_1_analysis` (`--out` names another): report.md, in GitHub-flavoured Markdown
for any Markdown viewer -- GitHub, GitLab, VS Code's preview, Obsidian, or a terminal as plain text
-- every text from an input in it literal, never read as markup, and beside it in charts/ every
chart above, each a file of its own, SVG, or PNG with `--png`, which report.md links; report.html,
made from report.md, the same words, tables and charts for any browser, each chart's size read from
its file, offline and with no script, which a double-click opens and `--open` opens in the system's
browser; CSV tables per dwell and microphone, per point, per experiment, per comparison and per
target; and analysis.json, every number with the analyzer's version and settings. A file there it
does not write, an earlier run's chart, is left as it is, and report.md links only this run's
charts; an analysis of other experiments or recordings the folder held is replaced, and a line
names them and says how to keep each, as every pack of a base and a propeller has the same name.
The last lines it prints give report.html's full path, with the system's command to open it when
`--open` finds no browser to start, and the exit status in words, a command-line mistake's too.
**Bring-up's checks** ([bringup.md](bringup.md)), on the loose recordings, come in the report under
*Loose recordings*: *Bring-up's checks*, what is not as expected first, then what to set and the
checks' table; then *The pole count*, *The swap test*, *The tap test* and *Recordings overlaid*,
each with its chart (`loose_NN_pole_count`, `loose_NN_swap_test`, `loose_NN_tap_<id>_<axis>`,
`loose_NN_overlay_<a>_<b>`), *The strongest peaks* and *Each file's spectrum*, folded where long,
each file's own charts keeping the numbers they had before these. Each file is grouped by the record
id of its name, `<id>_<position>.wav` or `<id>_vibration.wav`, and of two files of one name, as a
folder and its ZIP give them, only the first is read by the checks. **A microphone's start.** The
board starts a microphone's bus for each recording, and the microphone's output falls from a large
offset, about an eighth of full scale on the stand's first six files, then returns slowly over about
2 s: all below 10 Hz, where it would be a loose file's unweighted level and peak, 20 to 30 dB above
the sound's, and nothing of its A-weighted level or its bands (1 dB at most, the scatter of two
stretches of noise). So a loose microphone file's unweighted level and peak are taken above 10 Hz,
the file run forwards and backwards through Butterworth's high-pass of the second order, which takes
0.8 dB at the lowest band's edge, 17.8 Hz; and its start is left out only where its sound above
10 Hz has not settled: the 50 ms blocks before the first two in a row whose power above 10 Hz lies
within 6 dB of the median of the second half's blocks, at most half the file, the seconds left out
in its notes and its table (nothing on the six files). A file that settled before it began, as an
experiment's does, loses nothing, so that a loose file's bands are a window's for the same file; a
microphone's taps are looked for above 20 Hz. **The microphones' files.** Each gets the fine
spectrum and its ten strongest peaks by the loudest point's rule, each read between the bins within
0.016 of a bin and 0.33 dB, high (loose_peaks.csv); the access point's beacons' comb, a peak within
±0.3 Hz of each of the first 200 multiples of 9.765625 Hz, five in a row a comb, as a room's own
lines fall on single multiples by chance, a file of one value throughout not judged; and the
display's lines near 60-80 Hz and 22.0-23.4 kHz, the three strongest in each band against the ten
bins either side, record 35 held to no line standing 6 dB above record 34's spectrum there. Record
33's A-weighted levels lie above the microphones' own 33 dB(A), each within 3 dB of `listen`'s level
when `--listen` gives it, and within 3 dB of their mean. Records 34 and 35, and any pair given with
`--overlay`, are overlaid, each band's difference given. **The vibration files** are held to
bring-up's ranges in the axes the board wrote them, the stand's: no gap in the counter, a rate of
1,700-1,975 Hz, each axis's mean within ±0.2 g of +1 g in z and 0 in x and y; and in the vibration
sensor's own records, 51 to 60 or `--vibration-test`, a second long or more, 3-5 mg RMS on each axis,
more in z, each axis's three strongest lines named with their RMS and the RMS without them, and z's
strongest line from 47.5 to 354 Hz listed, near the vertical mode. Any other record's RMS is listed,
not judged: the pole count's motor turns, the swap test's loudspeaker plays on the base, the tap
test's stand is tapped. **The pole count** takes the records given with `--electrical-rpm`, and
without it names records 21 to 23 when they are there and asks for their speeds. Its line f is the
strongest whose frequency scales from record to record as the electrical RPM does within 1 %, none
of the motor's own electrical tones, whole multiples of the electrical RPM ÷ 60, which scale too and
would give pole pairs = blades ÷ m: pole pairs = blades × electrical RPM ÷ (60 f) in each record, and
`set pole_pairs=<n>`, with `motor.pole_pairs_check`'s words, when two records or more agree within
1 % on a whole number and no other line that scales in every record, within 10 dB of it, gives
another, as the shaft's
once-a-turn tone gives the blades times the count, another order of the tone, which the magnets
counted through the bell decide. A record whose line misses is named with its own; one without a
file or a line, with what to do. A motor with no more pole pairs than the propeller has blades,
its blades' tone on its own electrical tone, cannot be counted so. **The swap test**, records 36 to
40 or `--swap-test`: in each one-third-octave band from 100 Hz to 10 kHz where all four levels stand
20 dB above the silence's, every one as bring-up asks, the modules' difference −(D before − D after)
÷ 2 and the field's (D before + D after) ÷ 2, D the top's level less the other place's, each the
mean over those bands; each offset, the top's module 0 dB, within ±3 dB, a repeat within 0.5 dB. One
`config set` of `calibration.microphone_offsets_db.<position>` a microphone, in the board's sign,
which takes it off the levels: a repeat's the tests' mean; none for an offset beyond ±3 dB, a faulty
module or a blocked port, nor where repeats disagree. **The tap test**, records 41 to 43 or
`--tap-test`: each tap a sample further from the median than ten times the median absolute
deviation of the quietest 0.1 s, 0.5 s after the last and twice as far as the 50 ms that end 25 ms
before it, in z, y and x in turn and in the sound; the 0.5 s after each, its second half tapered,
zero-padded and the taps' powers averaged, the three strongest modes, each 10 dB above the median an
octave either side and 3 dB above the stretches before the taps, where a steady line stands as high;
none at full scale, ±16 g, −32,767 too as in a dwell's file ([above](#vibration)); the damping ratio
ζ = σ ÷ (2π f) from the envelope of a band ±10 % about
the strongest mode, σ the slope of its logarithm from 3 to 30 dB below its peak, within 10 % up to
ζ = 0.035 and high beyond it (0.05 reads 0.061); in the side's sound, the holder's sway, its
strongest mode from 200 Hz that is none of the vibration files', near stand.md's 702-820 Hz and not
below 491 Hz; with `--moving-mass-g`, the parameter `moving_mass_g`, the cell's stiffness
k = (M + 1.4 g) × (2π f)² and its deflection per gram of thrust; and `stand.modes_hz`, each record's
mode in its own axis and each sway, with `stand.modes_date` to type, when every check of the test is
as expected. **The tables.** bringup.csv has a row a check: `check`, `record_ids` (the records,
separated by `;`), `position_or_axis`, `measured` (a number, or the modes' text in the
`stand_modes` row), `unit`, `expected`, `verdict` (`as expected`, `not as expected`, or `not judged`
for a number bring-up gives no range for), `note` and `to_set`; loose_peaks.csv has a row a peak:
`record_id`, `file`, `position`, `rank`, `frequency_hz`, `level_db` and `above_floor_db`; each loose
microphone file is a row of bands.csv of kind `loose`, its experiment empty and `record_id` and
`file` in the last two columns; recordings.csv has `record_id` and `start_left_out_s` too, before
the two of [a file read one bit late](#recordings-read-one-bit-late). analysis.json's `loose_recordings` gain `record_id`, `position`,
`start_left_out_s`, `z_bands_db`, `a_bands_db`, `above_18khz_db`, `fine` (the peaks, the comb and
the display's lines), `tap` (the taps' times and each channel's modes, each [Hz, dB of the
channel's units squared], and damping) and a vibration file's `vibration_full_scale`; its `bringup`,
null without a loose recording, holds `settings`, `records`, `repeated`, `rows`, `pole_count`,
`swap_tests`, `tap_test` and `overlays`. None of it changes the exit status.
**The loudest point and the noise across the run**
([acoustics](#acoustics)) come in the report after each experiment's charts and deltas; in
analysis.json, `loudest_point` (its dwell, loads and levels, its tones with the base's and the
differences, its peaks, its base dwell and its notes) and `noise_map` (the microphones mapped and
the windows); in tones.csv, a row per experiment, tone and microphone, the base's level and the
difference beside; and in loudest_spectra.csv, the loudest point's spectra from 20 Hz to 20 kHz,
the base's beside them.
**The bands, the points and the comparisons** ([acoustics](#acoustics), [comparisons and
verdicts](#comparisons-and-verdicts)) come in the report after each experiment's charts and deltas,
before the loudest point: *Which is louder*, with a base, its three headlines, each with its
sentence for the level above 18 kHz, a table of every verdict and every point's comparison, folded;
*Loudness against thrust and power*, the A-weighted level against thrust and against power, g/W less
idle against thrust, the level above 18 kHz against the speed and, for a propeller with blades
given, the blade-passing tone's level against the speed, a panel per microphone on one axis, the
base in grey where the two are compared along that axis and the caption saying why where it is not
drawn; *Sound per frequency*, the A-weighted one-third-octave bands across the settled points (the
unweighted ones in point_bands.csv) and, with a base, each band's delta at equal speed and at equal
thrust on a scale symmetric about 0, red louder and blue quieter, spanning 90 % of the deltas, a
cell with no base value hatched, as the scale's middle step is all but white, and a microphone with
no delta at all left out; *Spectra per point*, folded, each settled point's spectrum to the Nyquist
frequency, the region above 18 kHz shaded, and its A-weighted bands, the base's point nearest in
speed within 5 % dotted, a point whose files hold only zeros a line in its chart's place; and, with
two experiments or more with levels, a dry run left out, *The experiments together* after the
experiments table, whose column *At equal thrust*, shown where a run is set against a propeller,
gives each headline in short; before the experiments table, *In short*, the runs at the same thrust,
and *The runs*, who is who, and after the
experiments together, with two runs or more set against one base, *Every run against the base*
([every run against one base](#every-run-against-one-base)). They come in
bands.csv, a row per experiment, recorded window and microphone, its levels and its 31 bands
unweighted (`z_<nominal>`) and A-weighted (`a_<nominal>`); point_bands.csv, a row per settled point
and microphone, its loads, levels, bands and tones; point_spectra.csv, each point's spectrum in
1/24-octave bands, the base's nearest point within 5 % beside; comparisons.csv, a row per point,
axis, quantity and microphone or the mean, `no_base` where the base has no value there, outside its
range or at a microphone it lacks, `base_turns_back` where two stretches of its thrust or power hold
the point's, and `base_at_floor`, `experiment_at_floor` or `both_at_floor` where a level lies at its
room's floor ([comparisons and verdicts](#comparisons-and-verdicts)); verdicts.csv, a row per axis,
level and microphone or the mean, its words saying
why a level is not compared; and analysis.json's `comparisons`, each experiment's base, each axis's
headline and verdicts and the notes, and `bands`, the 31 bands' nominal and exact mid frequencies. A
missing value is an empty cell or a null, never a NaN or an infinity. An SVG chart's numbers are
kept to a tenth of a point, but an image's, a map's, whose transform scales each of its pixels.
**The room's air and the wake's loading** ([thrust and efficiency](#thrust-and-efficiency)) come in
the report too. **The air**: each window's pressure, points.csv's BMP280 mean plus config.json's
`calibration.room_pressure_offset_pa`, its temperature and humidity, the SHT45's, and the air's
density from them by CIPM-2007 (tools/analyzer/air.py); an input that is missing is replaced alone,
the pressure by standard pressure, 1013.25 hPa, the temperature by config.json's
`room_temperature_c`, else 20 °C, the humidity by 50 %, each named where it is used. The
experiment's facts give the run's density and the ranges it came from, *Air*, and the diameter the
loading rests on, *Diameter*; *The room's air* under *The room* gives each window's. **The wake**:
each dwell's SDP810 mean less its zero line, × 966 ÷ p for its window's pressure p in hPa, standard
pressure where the BMP280 gave none, in the table of the dwells; a window is only a bound, marked ≥,
when a telemetry line in it reads beyond ±500 Pa or a `wake_full_scale` warning came inside it in its
own boot. For a propeller that turned and lifts, with `propeller.diameter_mm`: the average loading,
the zero line's thrust over the disc's area, T ÷ (π D² ÷ 4) with 9.80665 mN a gram, and the ratio of
the wake to it at each dwell whose average loading is at least four times each zero's uncertainty
under it, so that neither zero alone moves the ratio by more than a quarter: the wake's, bring-up's
±0.5 Pa at the zeros, so 2 Pa at least; and the cell's, the largest step from one of the sweep's
zeros to the next, as an average loading, since the zero line, straight between them, may have put
that step anywhere. A settled point's ratio, a sweep's and the run's are ratios of sums, the wakes
summed over the average loadings summed, so that each point counts by its load and a light one,
whose thrust's zero moves it most, least; a sweep's and the run's at the targets every sweep has,
bounds left out. **The ring** the mouth samples comes from `stand.wake_radius_mm` and
`stand.wake_height_mm`, else stand.md's place, which tools/stand.py gives: the mouth lies
tools/stand.py's propeller plane less its height below the disc, and stand.py's own contraction,
imported, never copied, takes its distance from the axis back to the disc, r and r/R, with a caution
where the mouth is outside the slipstream, its ring past 0.9 R or within the motor's radius. **A wake
reading zero throughout**, within ±0.5 Pa of its zero line at every dwell, of a propeller whose
greatest average loading reaches 2 Pa, is said to be a probe lifted out of the wake, its mouth
capped, in a banner with the experiment's others, and given no ratio; a baseline's is as expected.
**A propeller that pushes**, its top settled point's thrust below zero, leaves the mouth in its
inflow: no ring and no ratio. The report's section *The wake's loading*, *The wake* where no ratio is
worked out, comes after the acoustics, before the table of the dwells, so that the deltas and the
headlines that sum them up stay together: what the wake is and why the correction; the ring; the
average loading and the ratio, how 1 % in the diameter moves it 2 %, the least loading and the
zeros behind it, the range over the points, the run's ratio and the sweeps' spread; the wake against
speed and against thrust and the ratio against thrust, each dwell drawn as the speed charts draw
them, the base in grey where it has the quantity, against thrust only a propeller, the ratio only at
equal diameter; each settled point's wake less its zero, the correction, the wake, the standard
deviation of telemetry's lines as read, the pressure, the density, the average loading and the ratio,
and with two sweeps or more each one's range across them and the ratio's spread, (the greatest − the
least) ÷ the ratio; each sweep's ratio; the wake against the base, at equal thrust where both are
propellers, a different diameter said, else at equal speed, folded, as against a baseline it is the
wake again; and what the wake cannot tell, the cautions above, said once, under the first propeller
that has them, the later ones linking there. A baseline's, a pushing propeller's and a lifted probe's
section is shorter: what it has. *The experiments together* gains the wake against speed and against
thrust and the ratio against thrust, with a dotted line at 1, a dry run, a lifted probe and a pushing
propeller left out, and the diameters named once, and in the legends, where they differ. In wake.csv,
a row per experiment and settled point: `target_rpm`, `rpm`, `dwells`, `sweeps`, `thrust_g`,
`wake_zero_line_pa`, `correction`, `wake_corrected_pa`, `wake_deviation_pa` (as read),
`wake_corrected_pa_low`, `wake_corrected_pa_high`, `wake_bound`, `air_pressure_hpa`,
`air_temperature_c`, `air_humidity_percent`, `density_kg_m3`, `density_from`, `average_loading_pa`,
`local_loading_ratio`, `local_loading_ratio_low`, `local_loading_ratio_high`,
`local_loading_ratio_spread_percent`, the experiment's `diameter_mm`, `ring_mm`, `ring_share` and
`wake_state` (`reads`, `zero`, `pushing`, `dry` or `none`), and a `note` saying why no ratio is
given; in wake_sweeps.csv, a row per experiment and sweep, its points and dwells, whether the sweeps
shared their targets, its ratio, its difference from the run's in %, the run's ratio and the
sweeps' spread; in the analyzer's points.csv, appended, each window's `air_pressure_pa`,
`air_temperature_c`, `air_humidity_percent`, `density_kg_m3`, `density_from`, `wake_bound`,
`average_loading_pa` and `local_loading_ratio`; in experiments.csv, appended,
`air_pressure_low_hpa`, `air_pressure_high_hpa`, `density_low_kg_m3`, `density_high_kg_m3`,
`density_from`, `room_pressure_offset_pa`, `diameter_mm`, `wake_state`, `wake_ring_mm`,
`wake_ring_share`, `wake_bounds`, `local_loading_ratio` (the run's) and
`local_loading_ratio_spread_percent`; in comparisons.csv, rows of `wake_corrected_pa` and
`local_loading_ratio` at each axis, judged by no verdict, against a baseline the wake in pascals
alone and no ratio, a point at full scale noted `experiment_at_full_scale`, `base_at_full_scale` or
`both_at_full_scale` as a level at its floor is; and in analysis.json, each experiment's `air`, the
run's ranges and sources, and `wake`, its state, the ring, the zeros' steps and each point's and
sweep's numbers under wake.csv's names, each window's `recomputed.wake_largest_pa` and its derived
air, `wake_bound`, `thrust_zero_step_g`, `average_loading_pa` and `local_loading_ratio`, and the
analyzer's settings, the air's and the wake's numbers among them.
**The deltas against the base** at equal speed ([the base](protocol.md#the-base)) come in
deltas.csv, analysis.json and a table under each experiment's charts: each settled point, the mean
of its legs and sweeps, set against the base's value at its speed, interpolated between the base's
two nearest settled points, in g and %, in W and % for the electrical power and for the power less
the ESC's idle draw, and in dB for each microphone, `no_base` outside the base's range; each
percentage is 100 × the delta ÷ the base value's size, so that a pushing propeller's takes its
delta's sign as a lifting one's does. As the comparisons rule, a dry run, either side, is set against
nothing, each of its settled points a row with the note `dry_run` and no number, and against a
baseline, either side, the thrust has no percentage, as in comparisons.csv, since a share of a
baseline's thrust, the cell's noise, would say nothing. analysis.json's `settled` gives each settled point its **range
across the sweeps**: each sweep's value there is the mean of its settled dwells, legs and attempts
pooled, and the range the least and the greatest of those, with two sweeps or more. **Thrust per
watt** (g/W), in the report's table of the dwells and the analyzer's own points.csv, is the zero
line's thrust over the zero line's power less the ESC's idle draw, where that power is above zero
([readme.md](readme.md#comparing-propellers)). **The head's numbers**, the analyzer's own, the
board's report carrying none, come from config.json alone, in the report's facts ("Supply" and
"Limits at the experiment's voltage") and analysis.json's `head`: the experiment's voltage V,
`supply.voltage_mv`, or `setting_v` × 1000 in an older file; the motor's unloaded top speed, kv × V;
the charger's current, the table's entry at the setting, else its smallest entry, else 3,000 mA, and
the soft limit it gives ([the range rule](protocol.md#the-range-rule)); the throttle ceiling at V,
1999 × the speed cap (the top × 1.03, rounded up to a whole RPM) × `throttle_margin` ÷ (kv × V),
within 1 to 1999 ([the supply](protocol.md#the-supply)), which the board, while armed, works out
again at each INA226 result from the loaded voltage, so that under load it was higher by the
supply's sag; and the thrusts at which the range rule and the force stop act, lifting and pushing.
**kv from a baseline**, [the base](protocol.md#the-base)'s slope through the origin of RPM against
throttle ÷ 1999 × the measured voltage over its upper half's settled points, each dwell's throttle
the mean of its telemetry lines, comes in experiments.csv (`kv_rpm_per_v`, `kv_points`),
analysis.json's `kv` and the report's facts, beside the kv the baseline ran with and the difference
in %; a dry run measures none, its speeds simulated from the kv it was given. **The check of the
board's numbers** comes first: it recomputes the means and levels in points.csv from telemetry.csv
and the WAV files, by the board's own window rules and A-weighting filter, and trusts the board's
numbers when every mean agrees within 0.01 %, or 0.001 of its unit near zero, and every level within
0.01 dB, a failure naming the dwell and the quantity. It finds too **which zero** points.csv's
thrust, idle draw and wake are reckoned from: the board writes each row against the last zero before
its window ([points.csv](protocol.md#the-csv-files)), and a board holding a leg's rows until its
closing zero would write them from the zero line between the zeros either side; `--zero-rule auto`,
the default, works those numbers out under both and holds points.csv to the one they all agree
with, the last zero where both or neither do, the experiment's section saying which and check.csv's
`zero_rule` column too, while `--zero-rule last` or `line` holds every experiment to that one. **A
sweep with no zero at its turn** (config.json's `sweep.top_turn_zero` no; a file without the member
zeroed at every turn) has two zeros: the board holds its down leg against the zero before the up
leg, the zero line runs from the zero before to the zero after under both legs, and `auto` chooses
between them as ever. The report names the choice among the experiment's facts ("Zero at the top's
turn"), and where such a sweep ran on into a down leg and its two zeros are more than 0.1 g apart,
by the analyzer's own cell means, says so in a banner, *No zero at the turn*: that drift is spread
over the whole sweep, where a zero at the turn would show in which leg it came; a sweep with no
down leg came down to its zero after as with a zero at the turn, and is not warned of.
analysis.json's `turn_zero` holds the choice and each such sweep, its attempt and how far apart its
zeros are. It
runs on [the first
baseline](bringup.md#the-first-baseline) and after every firmware change; the filter is checked once
against IEC 61672-1's tolerances. **The board's report**, results.json ([the
report](protocol.md#the-report), which the board writes: the run's summary and every dwell), is
checked whenever a folder holds one. The analyzer works the whole document out again from the files
the board read -- points.csv's numbers as it printed them, config.json, events.csv's stops and
warnings, and the sizes of the folder's files -- and from nothing else of telemetry.csv or the WAV
files, each read by the board's own rules: config.json alone, never its `.new`, as the board's
reader takes it, and points.csv and events.csv a line at a time, a line longer than the board reads
or a quote run past a line's end left out. It compares every member but the values of `made`,
`made_by` and `notes`, the board's own: a whole number, a word, a boolean or a null equal; a number
the board copied, from points.csv or config.json, the very double; one it worked out -- the
duration, a thrust per watt, a room's floor -- within half a unit in the sixth significant digit it
printed, whatever its JSON token; the document's members and the summary's by name and in the
format's order, one missing, one the format does not have or one out of its place a disagreement;
the stops' and the warnings' codes each with its count, and their order; the dwells matched by
sweep, attempt, leg and index, each row in the format's shape and order, a row on one side only
named. `card_bytes`, and the stops and the warnings, agree with the files as they are, or as they
were before a run's end added its report's own rows to events.csv. The file gets a verdict of its
own, in experiments.csv (`results_json`), analysis.json (`results_check`), check.csv (a row per
comparison, its `where` beginning `results.json:`, its `points_csv` column results.json's value) and
the report, and a disagreement makes the exit status 1. A results.json an earlier firmware wrote, in
its earlier format, is a note, not checked, and one of a format the analyzer does not know is not
compared, with a row saying so; a results.json.new, a report a reset cut, is a note, not a problem
with the folder: `report id=<id>` makes results.json again. **The room** comes from points.csv's two
silence rows: each microphone's floor and its change between the silences, from the analyzer's own
levels, drawn on the sound charts as a dotted line and listed in a table, with a banner when the two
are more than 3 dB apart. It checks the board's `room_changed` flag against points.csv's two levels,
allowing 0.001 dB at the 3 dB edge for their rounding; its own levels may sit up to about 0.02 dB
from the board's, so within that of the edge its table may judge a microphone otherwise than the
flag. A microphone whose level in the silence config.json's `room_noise` does not hold is left out
of that check, as the board had nothing to compare it with: an experiment begun on a firmware before
the silence after and resumed on one with it. With one silence the floor is its level. config.json's
`room_noise` adds the last `listen` before Start, when there was one, to the report's facts; with
neither the silence rows nor the member, the report says nothing about the room's noise.

**The room's temperature and humidity arrive corrected.** The board adds config.json's
`calibration.room_temperature_offset_c` to the SHT45's temperature, and moves its humidity to that
temperature, before it writes points.csv ([protocol.md](protocol.md#configjson), the `calibration`
row): the analyzer takes points.csv's `room_temperature_c` and `room_humidity_percent` as they are,
never adds the offset again, and names it among the report's facts, "Room's temperature", and in
analysis.json's `parameters_used`, `room_temperature_offset_c`, 0 for a file from before it. From
firmware 0.5 on, a read in which the SHT45 gave nothing has the BMP280's temperature plus
`calibration.bmp280_temperature_offset_c` as the room's, and no humidity: the analyzer counts those
windows by their own columns -- the room's temperature there, the SHT45's own empty -- names them in
the "Room's temperature" and "Air" facts and in the window table's words, with the BMP280's offset,
or says the SHT45 silent throughout where it gave no window's, and takes their temperature as
measured, their humidity as missing. A window with neither part takes config.json's temperature, in
place of the SHT45's and the BMP280's, named by the part config.json's `room_temperature_from` says
it came from: the SHT45's or the BMP280's at Start, or typed at setup.

### The room's sensors

From firmware 0.4 on, points.csv ends with each room sensor's own reading over the window, before
any offset ([protocol.md](protocol.md#the-csv-files)): the SHT45's `sht45_temperature_c` and
`sht45_humidity_percent`, the BMP280's own temperature, its die's, `bmp280_temperature_c`, and the
AHT20's `aht20_temperature_c` and `aht20_humidity_percent`, the AHT20 measured every 2 s while the
experiment runs. **Such a folder needs analyzer 0.15 or later**: an earlier one takes the five
columns for columns protocol.md does not give and reports the folder as a problem.

Each reads the air where it stands: the BMP280 and the AHT20 share one module under the display's
stand, the SHT45 stands in its slot beside the perfboard
([pinmap.md](pinmap.md#the-aht20-the-bmp280-and-the-sht45)), and the electronics warm each
differently, which is why the room's temperature is the SHT45's plus
`calibration.room_temperature_offset_c`. Each part's own accuracy adds a little, typically ±0.1 °C
and ±1 % for the SHT45, ±0.3 °C and ±2 % for the AHT20, and ±0.5 °C at 25 °C for the BMP280, whose
temperature is its die's, kept to compensate its pressure (their datasheets). A relative humidity
belongs to its own part's temperature: the same air reads higher where it is cooler, so the SHT45's
and the AHT20's agree only once both are moved to one temperature.

The report's *The room's air* opens with a table of them over the run, beside the room's, which the
experiments take: for each, the mean of its windows' means and their range, its temperature and,
where it measures one, its humidity; how far its temperature stands above the room's, the mean of
the part's less the room's over the windows that have both -- the SHT45's the offset turned round,
as the board made the room's from it; its humidity at the room's temperature, the mean over the
same windows of the part's humidity moved there, its vapour pressure kept, by the Magnus formula
the board moves the SHT45's with ([protocol.md](protocol.md#configjson), the `calibration` row) --
the SHT45's the room's own, the AHT20's where the two parts compare; and the windows with its
reading. The words name the offset in use and every row of dashes, a part with no reading at all,
and the room's too without the SHT45, whose air's density then took config.json's temperature and
an assumed humidity; under the table, why the parts differ. With an offset set, the window table's
words and the "Air" fact name the room's temperature and humidity as the SHT45's plus it. Set beside
a reference thermometer's reading of the room, the table gives the offset again from any run, and
shows run by run whether the three drift apart.

They come in the analyzer's points.csv, appended after the room's air, the five columns as
points.csv printed them, each part made the room's and then the watch's vibration column after
them; in experiments.csv, appended after the board's health's, the mean, the least and the
greatest of the windows' means for the room's temperature and humidity and for each part's own,
named `<sensor>_<quantity>_<mean, low or high>_<unit>` -- `room_temperature_mean_c`,
`sht45_humidity_low_percent`, `aht20_temperature_high_c` -- with `room`, `sht45`, `bmp280` (its
temperature alone) and `aht20`; then each part's numbers against the room's, the ones to follow run
by run, `sht45_above_room_c`, `bmp280_above_room_c` and `aht20_above_room_c`, then
`sht45_humidity_at_room_percent` and `aht20_humidity_at_room_percent`; then
`room_temperature_offset_c`; and in analysis.json, each window's `points_csv_room_sensors` and the
experiment's `room_sensor_readings`, named apart from config.json's `room_sensors`, the parts found
at Start: `recorded`, whether points.csv has the parts' columns, `windows`, `offset_c`, and
`sensors`, the room's then each part's, each with its `temperature` and `humidity` (`mean`, `low`,
`high`, `windows`, or null), `above_room_c` and `humidity_at_room_percent`. A folder from a firmware
before 0.4 has none of the five columns: no problem is said and no table is drawn, its parts'
columns are empty, and the room's own come from its room columns as ever.

**From firmware 0.5 on, each part made the room's by the board.** points.csv ends with five more
columns ([protocol.md](protocol.md#the-csv-files)), `sht45_room_temperature_c`,
`sht45_room_humidity_percent`, `bmp280_room_temperature_c`, `aht20_room_temperature_c` and
`aht20_room_humidity_percent`: each part's own plus its offset from config.json --
`calibration.room_temperature_offset_c` the SHT45's, `calibration.bmp280_temperature_offset_c` and
`calibration.aht20_temperature_offset_c` -- its humidity moved to that temperature, as the board
worked them. **Such a folder needs analyzer 0.16 or later**: an earlier one takes the five columns
for columns protocol.md does not give and reports the folder as a problem. The analyzer takes them
as written and learns from config.json alone which offsets the board used: it never adds one.
From firmware 0.6 on, one more column follows them, the watch's vibration rule's,
`watch_vibration` ([below](#the-vibrations-limits-and-the-stops)), and **such a folder needs
analyzer 0.17 or later**: an earlier one takes that column too for one protocol.md does not give
and reports the folder as a problem. Analyzer 0.18 reads every folder 0.17 reads, and no new file
format: what it adds is its report's, every run against one base
([above](#every-run-against-one-base)) and the one section on vibration ([above](#vibration)).
From firmware 0.7 on, health.csv ends with two more columns, each core's load, and **such a folder
needs analyzer 0.19 or later**: an earlier one reports them as columns protocol.md does not give
health.csv. Analyzer 0.19 reads every folder 0.18 reads, a one-core health.csv as before
([the board's health](#the-boards-health)).

For such a folder the report's *The room's air* opens with their table instead: for each part, the
mean of its own temperature, the offset config.json names, "none set" where it names none, the mean
of its temperature made the room's and their range, how far that stands above the room's -- the
mean over the windows that have both and whose room's temperature another part gave, so that the
BMP280 is never set against its own reading, which would pull its difference to 0 and show it agreed
where nothing was compared, and is a dash where the SHT45 gave no window's; near 0 where its offset
agrees with the room's part's, the SHT45's 0 itself but in a window it was lost or came back in, and
a part's own warmth where its offset is still 0 -- its humidity made the room's and how far that
stands above the room's humidity, and the windows with it;
the room's row first, with its temperature, range and humidity. The words above it say which part
gave the room's temperature, from the windows' own columns: the SHT45's where it gave a reading in
the window, the BMP280's where the room's temperature is there and the SHT45's own empty, and how
many of each, a count of none left unsaid; a window in which the SHT45 was lost or came back counts
as the SHT45's, its room's mean mixing the two parts' reads. The words under it say why the parts differ, and that one
reference thermometer's reading gives all three offsets again.

They come in the analyzer's points.csv, appended after the parts' own, as points.csv printed them,
only the watch's vibration column after them; in experiments.csv, appended after the room
sensors' own, `bmp280_temperature_offset_c` and `aht20_temperature_offset_c` as the board used
them, 0 where config.json names none, as `room_temperature_offset_c` has always been written --
the table and analysis.json say "none set" and null there -- each part's mean made the room's,
`sht45_room_temperature_mean_c`, `bmp280_room_temperature_mean_c`, `aht20_room_temperature_mean_c`,
`sht45_room_humidity_mean_percent` and `aht20_room_humidity_mean_percent`, each against the room's,
`sht45_room_above_room_c`, `bmp280_room_above_room_c`, `aht20_room_above_room_c` and
`aht20_room_humidity_above_room_percent`, and `room_temperature_bmp280_windows`; and in
analysis.json, each window's `points_csv_room_sensors` with them, and `room_sensor_readings`'s
`corrected`: `windows`, `room_from` (the windows by the part the room's temperature came from),
`room_none`, `room` (the room's `temperature` and `humidity`), and `sensors`, each part's `sensor`,
`offset_member`, `offset_c`, `own_c`, `room_temperature` and `room_humidity` (`mean`, `low`, `high`,
`windows`, or null), `above_room_c` and `humidity_above_room_percent`. **A folder from firmware 0.4
or earlier has its room read exactly as analyzer 0.15 read it**: no new arithmetic on its room
sensors, its report's room the same; its new experiments.csv columns are empty and `corrected` is
null.

### The board's health

From firmware 0.2 on, each experiment's health.csv holds the main board's own state once a second
([protocol.md](protocol.md#the-boards-health)): the share of the time since the reading before
that its core spent outside FreeRTOS's idle task, its internal RAM free and the least since boot,
its PSRAM free and its chip's temperature. **From firmware 0.7 the board runs two cores**, core 0
the system's and core 1 the measurement's: each core's load follows in two columns appended,
`cpu0_percent` and `cpu1_percent`, and `cpu_percent` is the busier core's. A file without them is
one core's, read as before. The analyzer's tools/analyzer/health.py reads it into a section of
its own, **Board health**, after the experiment's *Files*: a line on its rows,
seconds and boots; the flags, in plain words, or that there are none, claimed only of the values
some row has, and the others named as not read; one chart, four panels on one time axis, top to
bottom the CPU's load on 0 to 100 % (for two cores, each core's, core 0's muted under core 1's, in
place of the busier's), the chip's temperature, the internal RAM free, with its least since boot
muted under it, and the PSRAM free, the two memories from 0 KB, each on an axis of its
own rather than two scales on one, the flags' thresholds dotted, a panel no row has a value for
saying so, the silences and each sweep's up and down legs shaded behind from points.csv, each on
the boot telemetry.csv placed it in and none on another's, a restart a rule, and a run of more
than 1,000 rows thinned to each stretch's least and greatest, so that a spike of one second still
shows; a table of each value's least, greatest and mean, and the rows that have it, each core's
for two cores, the CPU's then named the busier core's; and a note on where the internal RAM's
lowest came from.

**The flags**: the internal RAM's lowest during the run under 48 KB, the least the board's report
is begun with at a run's end ([the report](protocol.md#the-report)), or under 32 KB, little left
before an allocation fails. That lowest is the least of the once-a-second reads of what was free
and of the heaps' low-water marks where they fell during the run, each boot from its own first row,
as before it a mark may be the boot's own; the marks are each internal heap's least summed, which
can be less than was ever free at one moment, so a lowest that is theirs says so. The CPU, or for
two cores the busier core, over 90 % for longer than a second: rows in a row each over it, each
row's load covering the time since the row before it, the board's reading before, which is a
second unless a busy core held up
the main loop that reads it, and rows more than 10 s apart not readings in a row, the later
covering its second alone. The chip over 70 °C.

They come in experiments.csv, appended after the room's columns, `cpu_percent_max`,
`internal_free_min_kb` (the lowest the flags take), `psram_free_min_kb` and `chip_c_max`, empty
without health.csv, and, appended after every other column from analyzer 0.19 on,
`cpu0_percent_max` and `cpu1_percent_max`, empty without each core's load; and in analysis.json's
`health`: its rows, boots and seconds, each value's least, greatest, mean and rows, each core's
null for one core, `cores`, 1 or 2, the lowest internal RAM and where it came from,
`lowest_internal_from`, `reads` or `low_water_marks`, the CPU's spells over 90 % and the flags,
each with its code (`report_guard`, `low_ram`, `busy`, `hot`) and its words. A malformed
health.csv is a problem with the folder: a header without one of its six columns, or with one
it does not give (each core's two are given, and read where they are), each named, and one naming
a column twice or without `time_us`, which reads no row at all; a last line cut without its line
end; and a line with more cells than the header, a time that is not a whole number of µs, a value
that is not a number as the board prints one (digits, a minus sign and a point: no exponent, `nan`
or `inf`), a KB that is not whole or is below 0, or a load, the CPU's or a core's, or a
temperature outside 0 to 100 % or the sensor's -40 to 125 °C, each such line named, the first
five, and left out. An empty cell is no value, not a problem. An experiment without
health.csv, as every one before firmware 0.2, says "no health.csv: recorded from firmware 0.2 on"
in that section, and nothing more.

### The vibration's limits and the stops

The board stops a run on vibration two ways ([the watch](protocol.md#the-watch) and
[limits](protocol.md#limits)): the watch's rule `watch_vibration`, in a dwell, and the ceiling
`vibration_high`, wherever the motor turns; each experiment runs with its own, config.json's
`vibration` member, beside the kept parameters a new draft starts from. The analyzer
(tools/analyzer/vibration.py) puts them among the report's facts, "Vibration's watch and ceiling",
as the run had them, a rule at 0 off, and for a file without the member, as an experiment begun on
a firmware before them, that the run had neither; "Thrust's floor", `parameters.watch_thrust_floor_g`,
the least fall or rise the thrust rule fires on beside its 15 %, none in an older file, and none in
a baseline, whose thrust rule is off; and
"Stops", each of config.json's `stops` in words, what stopped the run, its value in its unit and
where: the ceiling's value read as its axis, its level, the ceiling and the motor's speed, the
watch's as its rule and excursion. **A stop's reason the analyzer does not know** is shown as the
board wrote it, literal, never an error and never a cause of a failing exit status, so that a
firmware's new limit reads at once. The section *Vibration* ([above](#vibration)), the run's one,
words the run's watch and ceiling again and sets each dwell's RMS less its mean on each axis -- from
its file, else points.csv's -- beside the ceiling, the highest axis as a whole % of it, marked near
from 90 % as shown, and points.csv's `watch_vibration`, the rule's largest excursion in the dwell as
a share of its band: a dwell's level is over its whole window and the ceiling's over 0.5 s, so a
dwell near the ceiling may have held 0.5 s above it. A dwell at the sensor's ±16 g, by its file's
samples at the rail or, where the analyzer read no file for it, by the board's
`vibration_full_scale` warning inside it, in its own boot, has levels that are bounds, marked "≥", as
the wake's are at the SDP810's full scale, and its share of the ceiling a bound with them. With no
level in any dwell, the section says so in one sentence. points.csv's `watch_vibration` column, the
file's last from firmware 0.6 on, after each room sensor's reading made the room's, which analyzer
0.17 or later reads ([the room's sensors](#the-rooms-sensors)), is taken when it is there and
missing in a folder from before it, and, like the watch's other columns, never checked: no other
file holds it. It comes in the analyzer's points.csv appended last too, after the room sensors'
readings made the room's, so that every column before keeps its place.

## What runs where

| Work | The board, during the run | The analyzer, afterwards |
|---|---|---|
| Window means; each microphone's A-weighted level | the power rule, the results page | recomputed and checked |
| The room: each microphone's floor and its change between the silences | the `room_changed` flag and warning, the floors in `event kind=done`, config.json's `room_noise` | the flag checked; the floor and the change from its own levels, in the report |
| The watch, and the vibration ceiling | in real time; the ceiling over 0.5 s wherever the motor turns, ramps included | its headroom, from points.csv; the vibration's beside its ceiling and band, and the stops in words, in the report ([above](#the-vibrations-limits-and-the-stops)) |
| Vibration | each axis's RMS per window, the rate and the samples lost | the RMS and the gaps checked; a loose file's means in g and spectra, held to bring-up's ranges, and the tap test's modes, damping and the cell's stiffness; an experiment's spectra and orders design |
| Bring-up's loose recordings: the pole count, the microphones and the swap test, the vibration sensor, the tap test | the recordings, `record id=<n>` into manual/ | yes: [bring-up's checks](#the-analyzer), each with what to set, in its report, bringup.csv, loose_peaks.csv and analysis.json's `bringup` |
| The run's summary -- the points, each quantity's least and greatest, the best g/W, the room, the card's space, the stops and the warnings -- with basic charts against the speed and every dwell; ZIP packs | results.json and the results page ([the report](protocol.md#the-report)); the experiments page | checked member by member; read |
| Deltas to the base, each point's mean and range across the sweeps, the base drawn beside the experiment | — | yes, in its report |
| The loudest point's loads, levels, spectra and tones against the base's at equal speed; the noise across the run, every recorded window's spectrum in 1/24-octave bands | — | yes: the loudest point in its report, analysis.json, tones.csv and loudest_spectra.csv; the noise across the run in its report, analysis.json keeping only its microphones and its count of windows |
| Each window's and each settled point's one-third-octave bands, Z and A, and level above 18 kHz; each point's spectrum and tones | — | yes: in its report, bands.csv, point_bands.csv and point_spectra.csv |
| Each point against the base at equal speed, thrust and power; the verdicts, joining loudness and efficiency; the experiments together | — | yes: in its report, comparisons.csv, verdicts.csv and analysis.json's `comparisons` |
| The room's air, each window's density; the wake × 966 ÷ p, the average loading, the local loading's ratio to it, the ring the mouth samples | each window's means of the BMP280's and the SHT45's reads, and `wake_pa` from the last zero, as read | yes: in its report's facts and *The wake's loading*, wake.csv, wake_sweeps.csv, its points.csv, experiments.csv and comparisons.csv, and analysis.json's `air` and `wake` |
| Each room sensor's own reading, the SHT45's and the AHT20's temperature and humidity and the BMP280's own temperature, beside the room's | each window's means of the parts' reads, before any offset, in points.csv's last columns, the AHT20 measured every 2 s in a run | yes: the table at the head of *The room's air*, its points.csv, experiments.csv and analysis.json's `room_sensor_readings` ([above](#the-rooms-sensors)) |
| The board's health: each core's load and the busier's (from firmware 0.7; before it, its one core's), its internal RAM and PSRAM free, its chip's temperature | read once a second, at the end of the status line and in health.csv ([the board's health](protocol.md#the-boards-health)) | the section, its chart, table and flags, experiments.csv's columns and analysis.json's `health` ([above](#the-boards-health)) |
| [Thrust and efficiency](#thrust-and-efficiency), [acoustics](#acoustics), [the cepstrum](#the-cepstrum), [psychoacoustics](#psychoacoustics), [vibration](#vibration), [diagnostics](#diagnostics), [comparisons and verdicts](#comparisons-and-verdicts) | — | the parts the rows above name, and of thrust and efficiency the thrust from the zero lines, g/W less idle, kv from a baseline, the head's numbers, the air's density and the local loading; the rest design, as each section says: thrust and efficiency's coefficients and motor model, the rest of acoustics and of comparisons, the cepstrum, psychoacoustics, an experiment's vibration and diagnostics; MOSQITO installed with numpy, scipy and matplotlib, its models design until built |

## References

- IEC 61672-1:2013, sound level meters, with the A, C and Z weightings: <https://webstore.iec.ch/en/publication/5708>
- IEC 61260-1:2014, octave-band and fractional-octave-band filters: <https://webstore.iec.ch/en/publication/5063>
- ISO 532-1:2017, loudness by Zwicker's method: <https://www.iso.org/standard/63077.html>
- DIN 45692:2009-08, sharpness: <https://www.dinmedia.de/en/standard/din-45692/117635111>
- ECMA-418-1, prominent discrete tones, and ECMA-418-2, the Sottek hearing model: <https://ecma-international.org/publications-and-standards/standards/ecma-418/>
- Welch, 1967, the averaged periodogram: <https://doi.org/10.1109/TAU.1967.1161901>
- Childers, Skinner and Kemerait, 1977, "The cepstrum: a guide to processing": <https://doi.org/10.1109/PROC.1977.10747>
- Randall, 2017, "A history of cepstrum analysis and its application to mechanical problems": <https://doi.org/10.1016/j.ymssp.2016.12.026>
- Borghesani, Pennacchi, Randall, Sawalhi and Ricci, 2013, cepstrum pre-whitening: <https://doi.org/10.1016/j.ymssp.2012.11.001>
- Fyfe and Munck, 1997, "Analysis of computed order tracking": <https://doi.org/10.1006/mssp.1996.0056>
- Braun, 2011, "The synchronous (time domain) average revisited": <https://doi.org/10.1016/j.ymssp.2010.07.016>
- Antoni, 2006, "The spectral kurtosis": <https://doi.org/10.1016/j.ymssp.2004.09.001>
- Antoni, 2009, "Cyclostationarity by examples": <https://doi.org/10.1016/j.ymssp.2008.10.010>
- Davis and Mermelstein, 1980, mel-frequency cepstral coefficients: <https://doi.org/10.1109/TASSP.1980.1163420>
- Bendat and Piersol, Random Data, 4th edition, 2010: <https://doi.org/10.1002/9781118032428>
- Gracey, "Wind-tunnel investigation of a number of total-pressure tubes at high angles of attack", NACA Report 1303, 1957: <https://ntrs.nasa.gov/citations/19930092297>
- Gutin, "On the sound field of a rotating propeller", NACA TM 1195, 1948: <https://ntrs.nasa.gov/citations/20030068996>
- Curle, 1955, aerodynamic sound and solid boundaries: <https://doi.org/10.1098/rspa.1955.0191>
- Brooks, Pope and Marcolini, "Airfoil self-noise and prediction", NASA RP-1218, 1989: <https://ntrs.nasa.gov/citations/19890016302>
- Zawodny, Boyd and Burley, 2016, small rotors' and their motors' noise: <https://ntrs.nasa.gov/citations/20160009054>
- Stephenson, Weitsman and Zawodny, 2019, recirculation in closed anechoic chambers: <https://doi.org/10.1121/1.5092213>
- Fastl and Zwicker, Psychoacoustics: Facts and Models, 3rd edition, 2007: <https://doi.org/10.1007/978-3-540-68888-4>
- Picard and others, 2008, "Revised formula for the density of moist air (CIPM-2007)": <https://doi.org/10.1088/0026-1394/45/2/004>
