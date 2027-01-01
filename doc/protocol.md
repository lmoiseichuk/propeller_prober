# propeller_prober: protocol

How the stand is used from its web pages, an experiment's rules, the files on the card and, last,
the line protocol. The board runs every sweep and holds every limit, whatever a client does.

## Using the stand

1. **Mount the propeller, close the cage, plug in the charger.** Hands on the stand only with the
   charger out ([the rules](readme.md#safety)), the cage off only with its microphone plugs out.
2. **The board starts and weighs the propeller** (below); its screen's codes join its Wi-Fi and
   open the home page ([The screen](#the-screen)), which shows the mass and offers a new experiment.
3. **Set up:** the setup page makes the experiment's [config.json](#configjson) from the device's
   and the last setup, and copies a base's points if asked, so that the two compare point for point
   ([The base](#the-base)).
4. **Start:** the board runs the experiment to its end ([An experiment](#an-experiment)) and keeps
   it as one folder: its config.json and every file ([Data files](#data-files)).
5. **Results:** the board writes the run's summary, results.json, at each experiment's end, and
   the results page draws it: the top-level numbers, basic charts against the speed and every
   dwell ([The report](#the-report)); the host's analyzer checks it, and does everything deeper,
   the comparison with the base among it, in step 7.
6. **Pack:** the experiments page packs any set, A, B, C ..., into one ZIP ([Download](#download)).
7. **Analyze:** the host's analyzer takes the packs and does the detailed analysis
   ([analysis.md](analysis.md)).

**Weighing.** Calibration keeps the empty cell's reading, `empty_counts`
([bring-up](bringup.md#calibrating-the-load-cell)). At boot, at each `zero` or `average` and through
the silence, the still cell's load less `moving_mass_g` is what was added since: the propeller, with
any nut of its own, shown on the pages as last weighed and kept in the experiment's config.json; the
setup page asks for no weighing of its own: bring-up weighs with `average` over USB
([bring-up](bringup.md#calibrating-the-load-cell)). The cell's drift
([readme.md](readme.md#what-each-sensor-resolves)) leaves it within about ±0.1-0.2 g (an estimate),
10-20 % of a 1 g propeller and 3-7 % of a 3 g one, roughest at boot, the cell warming. Thrust keeps
its zero lines.

### The pages

| Address | Holds |
|---|---|
| `/` | home: what runs now; the supply (its voltage, the setting, `supply_top_rpm`, the banner above 9.9 V at rest, and the PD trigger's guide, [usb_pd.png](usb_pd.png), folded: which of its switches ask for which voltage); the weighed mass; the card's free space; a link to set up a new experiment |
| `/setup` | in steps: 1. the base, picked from the saved experiments, newest first, its points copied into the sweep in the same set (`base=<id> copy_points=yes`), with its name, kind and state; 2. the name, the stand's clock, a description in ASCII; 3. what is on the shaft, a propeller or nothing, a baseline (`kind`), and which way the motor turns (`direction`), with what the cell last weighed; the propeller (its name, the diameter, which its strength limit needs, and optionally the blades, the material, PLA unless another's layer strength and density are typed, and a mass from a scale); 4. the sweep (start, top, step up, step down, down offset, dwell, sweeps, and whether the motor stops for a zero at the top's turn, `top_turn_zero`), and the vibration's watch and ceiling for this experiment alone, each starting from the device's default on Settings: the watch's rise over a point's median in % (`watch_vibration_percent`, 0 off), the least rise in g it fires on (`watch_vibration_floor_g`) and the ceiling in g RMS (`vibration_limit_g`, 0 off) ([The watch](#the-watch), [Limits](#limits)); 5. the room's air as the board reports it, the BMP280's pressure and the SHT45's temperature and humidity made the room's with `calibration.room_temperature_offset_c`, or while the SHT45 does not answer the BMP280's temperature made the room's with `calibration.bmp280_temperature_offset_c` ([config.json](#configjson)), the part named as `get room_temperature_from` names it, a temperature typed only while neither answers, and Listen, each microphone's A-weighted level now (`listen`); under Testing the stand, the simulated motor (`dry_run`); a "?" by every field with its help; then the board's check: the weighed mass, the strength limit beside `supply_top_rpm`, the unloaded speed the throttle ceiling allows, `speed_cap_rpm` × `throttle_margin`, and the thrusts at which the range rule and the force stop act, lifting and pushing, with the PD trigger's guide folded under them; with a base, its conditions beside today's in a table, each the check warns of marked ([The base](#the-base)); a summary of points per leg, duration, card space and every finding from `experiment check`. Start stays disabled while a refusal stands |
| `/run` | the progress; live speed and target, throttle, thrust, current, power, the ESC's temperature and each microphone's A-weighted level; bars for speed against the cap, thrust against the range and power against the soft limit; the watch's nearest rule and its share of its band; each dwell's point drawn on the live charts as it finishes; after a stop, a red banner, then Retry or End; Retry an interrupted experiment; once it is over, or interrupted, a link to its results |
| `/experiments` | the baselines and experiments: kind, date, name, propeller, state; each one's setup, events and files; any set ticked and downloaded as one ZIP ([Download](#download)); a Results link a row, which says when its report is not made yet; Delete, asked Yes or No, never the running one |
| `/results/<id>` | [the report](#the-report) drawn from the experiment's results.json, which the page reads with `GET /files/experiments/<id>/results.json`, so that it shows with the WebSocket closed: the run's summary, basic charts against the speed and every dwell; with none on the card, or one of another format, Make the report (`report id=<id>`); with one, the file to save, and the base its config.json names as a link to that experiment's own results, nothing read from it. While the card is held, 409, or another download runs, 503, it reads again every 2 s for 30 s at most, at once when an `event kind=report` says this report is written, and when the run that held the card ends; a read with no answer in 15 s is given up and asked again the same way |
| `/device` | Settings: every [parameter](#parameters) with its value, default, range and help, set one at a time, Save writing the kept ones into the `parameters` of the device's [config.json](#configjson); under them, config.json's own members in a panel of their own (`config`), each with its value, its kind and range and its help behind a "?", set one at a time and kept in the file at once (`config set`), none of them while an experiment runs or without a card; the network's settings, never its passphrase ([Transport](#transport)), kept for the next restart, with Restart, and a scan of the channels (`wifi scan`) whose rows put a channel in the form: none of them while an experiment runs; the card (eject, mount); the firmware, the uptime and the last reset's reason; the Wi-Fi clients with their longest pong gap; **Sensors**, folded until opened, its contents link opening it, then `sensor command=get` every 3 s while it stays open and no experiment runs or waits, whose commands would each be a row of its events.csv: first the room's temperature the experiments take, the SHT45's plus `calibration.room_temperature_offset_c`, or while it does not answer the BMP280's plus `calibration.bmp280_temperature_offset_c`, the part it came from named (the `room` field of the two parts' lines), then the three sensors' own side by side, the SHT45's, the BMP280's and the AHT20's, each with its age, and a line saying why the three differ and which the experiments use, with that part's offset in use or where to set one; then a row a part, what it is, its readings with their units -- each of the three's own, its offset and its reading made the room's -- their age and its state, a failed part's words under its readings, stacked a part at a time on a phone; paused, or once the board does not answer, the last readings stay with their ages counted on from the last answer; the parts' self-test (`probe`), each problem, and each well part's reading where its self-test took one |
| every page | **the big red STOP**, always on screen, which sends `stop`, as does the Escape key; the page says that unplugging the charger is the stop that works when the software does not |

### The screen

| Screen | Shows |
|---|---|
| start | the logo, 240 px tall, for 5 s, at every start, on the display over the perfboard ([pinmap.md](pinmap.md#the-display)) |
| codes | two QR codes side by side, on the left the join code, which joins the stand's Wi-Fi, on the right the page's code, which opens the home page, with the network's name, the page's address and the boot checks, "all parts found" or those missing; until a client makes contact with its first line, a page's `hello` on the WebSocket or any line on the USB console ([Transport](#transport)); none with the Wi-Fi off (`wifi off`, or a `wifi` warning); at error correction M, versions 3 and 2 with the defaults, the join code at most version 10, drawn 4 px a module, or 3 px for the longest settings (computed) |
| idle | the supply's voltage, large, with its setting; the weighed propeller; the card's space; the last experiment; the network's name, its clients and the page's address, never the passphrase; a word for each boot check: card, config.json, HX711, INA226, SDP810, BMP280, SHT45, QMI8658C, Wi-Fi |
| run | point n of N and the phase, `dry` before it in a [dry run](#the-dry-run), whose RPM is the simulated motor's; the measured RPM, large, with its target; thrust, power, current, the ESC's temperature, the time left, the watch's nearest rule and the progress; redrawn every `status_period_ms` outside the windows |
| recording | drawn once before each window: the point, its target, when the window ends, the last point's result; for the silence and the silence after, which have no point, "the silence" |
| stopped | the run page's red banner, word for word, drawn once the recording has stopped, until Retry or End, or until the supply moving from the experiment's voltage ends the run ([The supply](#the-supply)) |
| switches | the PD trigger's switches while someone sets them, in place of the codes or the idle screen: the supply's voltage, large, with the setting it matches now; the switches CFG1, CFG2 and CFG3, 1 and 0 as [its guide](usb_pd.png) prints them, and the voltage each setting asks for, the row of the setting matched in white. The voltage is set while setting up, the motor at rest: the screen shows from a change of the supply between two levels, each held for a second -- a setting, or near none -- until 30 s after the last change, and only while the motor is disarmed. A second with a reading under 4 V is the supply gone, at once, so neither its coming nor its going, the charger in or out or the board starting, nor an outage however short, is a change; and nothing is judged while the motor is armed or for 2 s after, its voltage sagging under load ([The supply](#the-supply)) |
| BOOT held | while the board's BOOT button is held, the seconds left until the defaults come back ([Transport](#transport)); then, for 3 s and while BOOT is still held, that they are back for the next restart, or why not; in place of any screen but the recording page, and never inside a recording, a zero, an average or a listen, where the hold counts on unseen |
| every screen | above 9.9 V at rest, a band, as on the pages; **no update inside a recording, a zero, an average or a listen** ([Audio](#audio)); no part in any stop |

To see the codes again, restart the board (Restart on the device page, `restart`, or the charger out
and in) with no page or console left attached, as one that reconnects is a client: no button, no
timer. **The codes are made at each start** from the settings in use, read from NVS into RAM and
never stored, so a change, which takes effect at the next restart, shows in them from that start.
The join code is `WIFI:T:WPA;S:<name>;P:<passphrase>;;`
([ZXing](https://github.com/zxing/zxing/wiki/Barcode-Contents)), with `\ ; , : "` escaped and a name
or passphrase that could be read as hexadecimal in double quotes; the page's code is the address,
`http://192.168.71.1/` by default. The firmware draws in strips, without a frame buffer, with
esp-idf-hal's SPI driver and DMA, mipidsi 0.10.0 (MIT) for the ILI9341, embedded-graphics 0.8.2 and
profont 0.7.0, and qrcodegen-no-heap 1.8.1 (MIT).

## An experiment

An **experiment** is what one Start does, with a propeller, or with the motor alone in a
**baseline**; its **base** is the saved experiment it is compared with. It runs to its end by
itself: **the silence**; 1 to 10 **sweeps** (1 by default), each an up leg, then a down leg, of
**points**, target speeds each held for a **dwell**, a recording; then **the silence after** the
sweeps, which shows whether the room stayed as it was. **Nothing starts by itself:** only Start or
`experiment start`, never a boot, a reset or a page connecting; only Retry resumes one.

### Points

Five numbers in RPM, set at setup or copied from the base, make a sweep's points. **Up:**
`start_rpm`, then `step_up_rpm` higher each time while below `top_rpm`, then `top_rpm`. **Down:**
`top_rpm` − `down_offset_rpm`, then `step_down_rpm` lower each time while at or above `start_rpm`;
the offset is the down step unless set, so the top is not measured twice; half a step puts the down
points between the up ones; 0 measures the top again. **The 100 mm example**, 3,000 to 14,000 RPM in
steps of 1,000, down offset 500: 12 points up and 11 down, about 7 minutes (an estimate) and
112 MB ([Audio](#audio)). `experiment check` rates each finding; a refusal disables Start.

| Finding | When |
|---|---|
| Refused | a top above the propeller's strength limit ([readme.md](readme.md#printed-propeller-strength)); in a baseline, a top above 23,000 RPM, the highest a planned propeller uses, or above 90 % of `supply_top_rpm`; no clock; no card; less free space than the experiment plus 64 MB; `pole_pairs`, the calibration or config.json's `motor.lowest_steady_rpm`, which the [spin-up](#states) needs (`no_lowest_steady`), not set, which a dry run's check notes instead, its speed being simulated; over 60 points in a leg; a field out of range |
| Warned | a top above `supply_top_rpm`; a start below 1.2 times the motor's lowest steady speed; a point whose rotation frequency, or one of its first three blade-passing harmonics, is within 5 % of a mode of the stand; a base whose conditions differ, as its config.json keeps them ([The base](#the-base)), each a warning of its own: the date (`base_date`, over 30 days apart), the room temperature (`base_room`, over 5 °C, if both were measured or typed), the supply's voltage at rest (`base_supply`, over 10 % from the base's, another setting), the firmware (`base_firmware`), `pole_pairs` (`base_pole_pairs`), kv (`base_kv`), the ESC's settings (`base_esc_settings`) and its RPM range, which no member holds yet, so it is never compared; a base whose conditions could not be read (`base_unread`), saying why -- no such experiment on the card, no config.json, a file that is not an experiment's, the card's thread silent for 10 s -- the rest of the check then as without a base; a microphone reading only zeros, as an unplugged one does, while its bus runs (the buses are stopped between experiments: the silence finds one, and `probe` or `listen` before it); the SDP810, the vibration sensor or a room sensor not answering, the experiment then running without them; a weighed mass under −0.5 g or over 20 g (a foreign object, a lead caught, a stale calibration), over 0.5 g in a baseline or under 0.3 g with a propeller; no zero at the top's turn (`no_turn_zero`), with a down leg to run on into: the down leg's thrust then rests on the zero before the up leg, and the zero line on two zeros a whole sweep apart, so a mount that settles or a cell that drifts is spread over all of it -- a note instead in a baseline, whose thrust is the motor's alone |

### Steps

| Step | What happens |
|---|---|
| 0. Silence | once, first: each microphone and the vibration sensor record a dwell's length, the motor still and the ESC unarmed, and the propeller is weighed |
| 1. Arm | zero throttle for `arm_ms` (the ESC arms after about 1 s), while the board sets `speed_cap_rpm` to the top × 1.03 and its limits from the supply ([The supply](#the-supply)); then the spin direction, `direction`, as DShot's command 20 (the ESC's own, set at bring-up to counter-clockwise seen from above) or 21 (reversed, clockwise) in ten frames of zero throttle, which AM32 takes armed and still and keeps until it loses power; the throttle rises only after them. The cell shows the outcome: a propeller that turns the wrong way for its blades pushes, its thrust below zero, and the run warns of it (`pushing`) |
| 2. Zero before | the motor still for 3 s, then the cell, the wake's pressure and the current, the armed ESC's idle draw, averaged for 5 s |
| 3. The up leg | point by point: **ramp** to the target, the leg's first point from rest after the [spin-up](#states); **settle**, the 0.5 s mean speed within ±0.5 % of it for 2 s (not in 15 s: the target is sent again, then the point is flagged `unsettled` and the leg goes on); **dwell**, one recording of sound and vibration `dwell_s` long, **10 s by default, 5 to 30 s**, thrust, power and speed averaged over exactly its window; **save**, during the next settle: the WAV files, then the analysis, which the next dwell waits for, so that a slow card lengthens a settle and costs no sample |
| 4. Turn | **down to the start first**: the run's `start_rpm` sent as the target, and the speed loop brings its set point down at `ramp_down_rpm_per_s`, slower than the motor slows by itself, so that the ESC need not brake (measured with the motor alone: through a baseline's ramps down from 19,250 to 2,750 RPM at the default 1,000 RPM/s the ESC's current stayed at 74 mA or more, the speed following the set point): about 18 s from 20,000 RPM to 2,200, nothing recorded meanwhile, `phase=turn`; once the set point is there, `speed rpm=0`, and the motor coasts; once the speed reads 0, 3 s more, then a zero. A leg that ends at the start, or one that ends while the motor still spins up from rest, gives `speed rpm=0` at once. Every stop a run plans comes down so -- each leg's end, of every sweep and attempt, and the end a failed card makes -- and no other: a limit, the heartbeat, a client's stop (End while running) and the watch give zero throttle at once ([A stop](#a-stop)). **With no zero at the turn** (`top_turn_zero=no`; yes by default) the up leg's end is no stop: its last point, or the point a rule turned it at ([The range rule](#the-range-rule)), is followed straight by the down leg's first, the loop ramping its set point there at `ramp_down_rpm_per_s` -- no slow-down to the start, no `speed rpm=0`, no coast, no zero, no spin-up -- and `event kind=turn` still says the up leg ended, and that the motor runs on: `sweep <n> of <m>: the up leg ends at <rpm> RPM; no zero at the turn: the motor runs on into the down leg without stopping`. The sweep keeps its zero before and its zero after; a leg turned before its first dwell, with no down leg, comes down to the zero after as ever. It saves each sweep the turn's slow-down, coast and zero, and the down leg's climb from rest: about 27 s at the example's 14,000 RPM |
| 5. The down leg | as step 3; then **the zero after**, as at the turn, down to the start first, which starts the next sweep; after the last, `disarm`, then the silence after; zeros more than 0.1 g apart flag the sweep `zero_drift` |
| 6. Silence after | once, after the last sweep's `disarm`, the ESC idle for 3 s, past the start-up tune AM32 plays 2 s after its last frame ([bring-up](bringup.md#the-escs-settings)): as step 0, each microphone and the vibration sensor record a dwell's length, the motor still. Each microphone's level, less its offset, is set beside its level in the silence: the **room's floor** is their energy mean, 10 lg((10^(a/10) + 10^(b/10)) ÷ 2) for the levels a and b, the level over both windows, and a change of more than 3 dB, either way, flags the silence after's row `room_changed` and gives a `room_changed` warning: something nearby started or stopped, and the floor held at neither end. config.json's `room_noise` keeps both silences' levels, so that a Retry by id after a reset compares with the silence read back. A stop there makes no wait, nothing being left to run ([After a stop](#after-a-stop-or-a-reset)); End ends it, `ended`, its event saying that every sweep ran. A run ended before its last sweep was done, or interrupted and not resumed, has the silence alone |
| The zero line | runs straight from each zero to the next: thrust = (zero − raw) ÷ `counts_per_gram`, as thrust unloads the cell, and zeros taken with the propeller on and still keep its and the motor's weight out of the thrust; the wake's pressure is the SDP810's reading less its own zero line, which takes out the sensor's offset. The board writes each row of points.csv as its window ends, so it reckons it against the last zero before the window, and the line between the zeros either side is the analyzer's ([analysis.md](analysis.md#the-analyzer)). **With no zero at the turn** the down leg's rows are reckoned against the zero before the up leg, and the analyzer's line runs from the zero before to the zero after under both legs: a shift between them -- a mount that settles, as one did by 1.68 g in the first baseline's up leg, caught by its zero at the turn -- is spread over the whole sweep, and the analyzer warns of zeros more than 0.1 g apart |

**Real runs are on** (`REAL_RUNS` in firmware/src/sequencer.rs), since the first runs with the
motor and the cell. With it off, an experiment that is not a [dry run](#the-dry-run) records its
silence, then ends, `ended`, with `event kind=ended` saying why, the ESC never armed, the motor
never driven and the silence after never reached, and its README.txt and the check's note
(`silence_only`) say so. A stop in its silence makes it wait, as any run's.

### The dry run

A **dry run** (`experiment set dry_run=yes`), a simulated run on the pages, under Set up's
Testing the stand, is a rehearsal: every step above runs -- the silence, the arming, the zeros,
each point's ramp, settle, dwell and save, the turns, every sweep, the silence after, the end,
and every stop, Retry and End -- with two differences, so that the setup, the pages and the whole
file pipeline are proven before the motor and the cell are in.

1. **The ESC is armed at zero throttle only**, and the board itself holds it there, below the
   experiment: from such an arming until a `disarm`, a stop and an arming again included, every
   speed and throttle above zero is refused, whoever asks, and zero is sent whatever is asked. The
   frames, the arming, the supply's limits, the ESC's idle draw at the zeros and its telemetry are
   all real. Its arming waives no refusal but `not_calibrated`.
2. **The speed is simulated**: a model of the motor follows the targets through the ramps and a
   lag, with a little noise, and the settle, the watch's speed rule, the status line's `rpm` and
   the dwells' `rpm` read it.

**Marked in every file and line**: its id is `<date>_<HHMM>_dry_<name>`, its config.json says
`"dry_run": "yes"`, its README.txt opens with "DRY RUN: the motor was never driven; speeds are
simulated, every other reading is real", and every points.csv row, `dwell` line and status line
carries the flag `dry_run`; telemetry.csv stays wholly real, the ESC `armed`, its throttle 0 and
its own speed 0. The check notes the calibration, `pole_pairs` and the lowest steady speed missing
rather than refuse them, its speed being simulated; every other refusal stands.

### The range rule

Three rules end an up leg early, without stopping the motor: a dwell in progress finishes, a ramp
stops, the last point reached becomes the sweep's top and the down leg goes on from it, after the
turn's zero, or straight on with no zero at the turn ([Steps](#steps), 4). A range turn outside a
dwell, on a ramp or a settle, has no row of its point: the first zero after the turn carries
`in_range` -- the turn's, or with no zero at the turn the zero after -- and a stop before that zero
leaves the turn to its `range` event alone.

| Rule | Turns the up leg when | Flag; what the run page says (the report counts the flag) |
|---|---|---|
| The range rule | the cell's net load, both ways, passes `range_percent` of `cell_rating_g` in two samples running. The thrust is reckoned from a zero with the motor and the propeller resting on the cell: lifting, the load is the thrust less `moving_mass_g`, the propeller's weight left out; pushing, it is the moving mass and the propeller's weight, as weighed, with the push, the weight counted; each on the safe side. With the defaults, 90 g of lift plus the moving mass, or 90 g less both weights of push | `in_range`; *the propeller ran out of the cell's range: a larger cell would be needed* |
| The power rule | a dwell's mean power at the ESC, the INA226's V × I, passes the soft limit: `power_soft_percent` of the charger's power, `charger_current_ma` × the dwell's mean voltage, capped at 90 % of `power_hard_limit_w` so that the climb turns before the motor is stopped | `near_power`; *the soft power limit was reached* |
| Two unsettled points | two points in a row are unsettled, as at the throttle ceiling ([The supply](#the-supply)) | `unsettled` |

## The base

Any saved experiment, a baseline or a propeller's, can be another's base, picked at setup
(`base=<id>`); nothing is refused, and the steps need not match. **Copying its
points** (`copy_points=yes`) puts its five numbers in the draft, still editable, so that the dwells
land on its targets. [The analyzer](analysis.md#the-analyzer)'s report draws both on the same
charts against measured RPM, to compare by eye even where the points differ, and works out **the
deltas**: the base's value at each point's measured RPM, interpolated linearly between its two
nearest settled points (each the mean of its legs and sweeps), in g, W, % and dB; outside the
base's RPM range there is no delta (`no_base`): nothing is extrapolated. The board's own report
compares nothing with the base: its results page links to the base's ([The report](#the-report)).
**The base's conditions** are read from its config.json whenever a `set` names it --
the date it started, the room's temperature, the voltage its supply kept (its setting × 1000 where
the file holds no readable voltage, as an older one does), the firmware, `pole_pairs`, kv and
`esc.settings`, a member missing or unreadable compared with nothing -- and the check warns of each
that differs from today's ([Points](#points)); the setup page sets them beside today's, marking
those it warns of. The room's temperature is each one's as its config.json recorded it at Start: a
base begun before `calibration.room_temperature_offset_c` recorded the SHT45's own, and one begun
with another offset the SHT45's plus that one, or from firmware 0.5 on, the SHT45 silent at its
Start, the BMP280's plus its own, as its `room_temperature_from` says, so that a warning between the
two can be an offset's change, which their files show. Until the read has answered, for at most 10 s, the check notes it
(`base_reading`) and Start answers `busy`. **A baseline** gives kv, the least-squares slope
through the origin of RPM against throttle ÷ 1999 × the measured voltage, over its upper half's
settled points; this firmware does not work it out yet: the analyzer does
([analysis.md](analysis.md#the-analyzer)), and it is set by hand at
[bring-up](bringup.md#the-first-baseline).

## Limits, the watch and stops

### Limits

| Condition, whatever a client does | Stop reason | Value in the `stop` line |
|---|---|---|
| the speed above 105 % of `speed_cap_rpm` for 100 ms | `overspeed` | RPM |
| the cell's net load ([The range rule](#the-range-rule)), lifting or pushing, above `force_limit_percent` of `cell_rating_g` in two samples running: 110 g on the cell either way with the defaults, 825 g with a 750 g cell | `force_limit` | g |
| the throttle above zero and no good reply from the ESC for 100 ms (an unpowered ESC, a broken signal wire), or no INA226 result for 300 ms, about four, on which every voltage, current and power limit and the throttle ceiling depend | `esc_silent`, `ina226_silent` | ms |
| the throttle above zero and every good reply from the ESC reporting zero speed, or none ([The ESC's speed and packet](#the-escs-speed-and-packet)), for 500 ms, but during a [spin-up](#states) for 6.6 s, its three attempts' 2 s and the two pauses between, so that the attempts, each counted from its own rise from zero throttle and none longer than 2.1 s, end first: a motor lead open, a jammed propeller, a motor that does not start, which the speed loop would otherwise drive to the throttle ceiling and start at that throttle when the fault clears; or a spin-up whose three attempts all failed, each given up by the ESC or holding no speed in 2 s and none then -- a motor left in the ESC's open-loop start, one that never turned, a heavy propeller the ESC could not start -- each failure a `no_rotation` warning, and the stop followed by one that names the attempts' throttles | `no_rotation` | ms; for the spin-up, since its first attempt began |
| the supply above `supply_max_mv`, or, while the throttle is above zero, below the floor: `supply_min_mv` less 0.54 Ω × the current ([The supply](#the-supply)) | `supply_high`, `supply_low` | mV |
| the current above `current_max_ma` for 200 ms | `current_high` | mA |
| the power at the ESC above `power_hard_limit_w` for 200 ms: the hard limit | `power_high` | W |
| while the throttle is above zero, in any phase -- a ramp between points, the top, the turn's slow-down, a settle as a dwell, where the watch is not armed -- any axis's vibration above `vibration_limit_g`: its RMS less its mean over the last 0.5 s, its loudest 50 ms block left out, the experiment's own ceiling ([config.json](#configjson)), else the parameter's: the vibration ceiling | `vibration_high` | the axis, its level in g RMS to 0.01, the ceiling in g and the motor's speed in RPM, separated by colons: `y:11.42:11:5950`, `-` for a speed not known |
| in an experiment, the last live client lost ([Transport](#transport), Liveness), judged while it runs, in its silence too, the ESC still unarmed, but not in the silence after, the ESC disarmed and nothing left to arm, and not while it waits; judged again after a card that failed ends it, while its motor still comes down to the start ([A stop](#a-stop)); under manual control, no line from the USB console for `heartbeat_usb_ms` | `heartbeat` | ms since the last sign of life; 0 when the connection closed |
| a rule of the watch, or `trip` at bring-up ([Commands](#commands)) | `watch_thrust`, `watch_power`, `watch_sound`, `watch_speed`, `watch_vibration`; `trip` | the excursion, signed: %, or dB for sound; for `trip`, the rule fired |
| a client's stop: the page's STOP button or the Escape key, or `stop` on the console | `client` | the client: `usb`, `browser1` ... |

**The vibration ceiling**: the tower's thread sums every vibration sample kept into 50 ms blocks
of its own moments, in the stand's axes, and hands each block closed to the main loop, which works
out the last ten's level, the quantity of points.csv's `vibration_x_mg` ... `vibration_z_mg` over
0.5 s, and the motor judges it once a block. The levels are worked out on the main loop because
firmware 0.6.0, which worked them out in the tower's thread, lost about one more vibration sample
a block than 0.5.0; they are the same to the bit either way.
**11 g RMS by default** (`vibration_limit_g`): twice the motor alone's highest
level in the base of 2026-12-21, y 5.3-5.6 g at 18,700-19,250 RPM (x 1.4 g, z 1.0 g) -- the base
kept now, of 2026-12-22, with the screws holding the motor replaced, reads at most 2.4 g -- and about where a pure
vibration clips the sensor's ±16 g, 11.3 g RMS. **The defaults stop the standard three-blade
100 mm propeller**, the ceiling and the watch's vibration rule both, on its up leg at 6,700 RPM: its
recordings replayed through the blocks, y rose within that dwell from 3 g to 12 g, a resonance, its
highest 0.5 s at 11.96 g, where points.csv's mean over the whole window reads 9.9 g; coming down,
11.15 g over 0.5 s at 5,950 RPM (11.0 g over the window); and an earlier run of it read 14.5 g over
a whole window at 9,700 RPM, its samples clipping at ±16 g, so the true levels were higher. It
finished both runs without damage. For such a propeller, turn both off for its experiment,
`experiment set vibration_limit_g=0 watch_vibration_percent=0`, as [the
README](../README.md#from-the-command-line) does: a ceiling of 16 g is the same as 0, as no RMS the
sensor reads can pass it, and anything under about 15 g may stop it. **One wild sample never stops
a run**: the tower's I2C has no CRC, and one corrupt byte makes one axis of one sample anything
from -16 to +16 g. The loudest block is left out on each axis, and a block with that sample in it
is either left out or quieter than the block left out in its place, so the level is never above
what nine true blocks show; without it one such sample alone would add 0.31 g² over 0.5 s, a still
stand reading 0.55 g. Only kept samples go in: a misread poll byte, which makes the lost-sample
counter jump by 256, is a count, never a value. A first guess, to be refined with the runs to come.

AM32 reports zero speed while it is not turning the motor; with a throttle but no back-EMF it steps
the motor every 22.5 ms, and its reply, the period of its last six steps, reads zero within about
0.16 s (computed), and below 917 electrical RPM, 153 RPM on the bench's motor, its sine start-up
being off ([bring-up](bringup.md#the-escs-settings)). A motor that does turn in that open-loop
start, slower than AM32 hears its back-EMF, reports its slow speed instead, about 1,000 to 1,500
electrical RPM on the bench's motor, for 2.4 s at throttle 60 before AM32 gives up: a spin-up's
attempt ends first, at 2 s. With the motor alone and the standard propeller every start reported a
speed within 50 ms; a printed propeller of 6 g, 110 mm across, started at 136 reported none for
about its first 0.3 s, and twice in three starts a speed near 0.3 s and then zeros, which stopped
the motor at 0.8 s while AM32 was still starting it. Once AM32 has given a start up, drawing its
idle current, a higher throttle with no zero between does not make it try again, and a zero does.
So during a spin-up the zeros are the spin-up's to judge: they fail an attempt, which pauses at zero
throttle and tries again a step higher, three attempts in all.

### The watch

Five rules, run by the board in a dwell only, client or none. Each compares each new sample with the
running dwell's median, seeded with the settle's last 2 s so that it is armed from the first sample;
no band is narrower than six robust standard deviations (1.4826 × the median absolute deviation).
The defaults rest on a model (estimates): a lost blade takes 33-50 % of the thrust and 19-47 % of
the electrical power at 100 mm; a rattle raises a 50 ms level by about 10 dB. **Power's floor**:
the motor alone draws 0.6 W at 2,200 RPM and 3.9 W at 22,000 at 9 V, and the INA226's results of
its current scatter by more than 12 % of that -- two running +20 % at 5,200 RPM and +27 % (0.61 W)
at 12,700 in the bench's first baseline and its retry, each a stop on the percentage alone -- so an
excursion must pass both: 12 % from 8.3 W up, 1 W below, where the thrust rule still watches a
propeller. A floor near a point's whole power leaves that point's power unwatched, so it is set
no higher than 10 W, a quarter of the 40 W hard limit. **Thrust's floor**, `watch_thrust_floor_g`,
0.1 g: a dry run's thrust is the load cell's noise about 0 g, where 15 % of the median is nothing,
and a dry run of a propeller was stopped at "thrust fell 8,757 % in 0.2 s at 12,700 RPM" with the
motor never driven. In three dry runs' 75 dwells the cell's single samples, about 11 a second, lay
at most 0.009 g from their dwell's median, and their robust deviation was at most 0.0035 g, six of
them 0.021 g; 0.1 g is five times that and eleven times the largest sample, and under 15 % of a
light propeller's thrust at 2,200 RPM, the standard propeller's 1.85 g, 0.28 g, so that from
0.67 g up the band is the percentage's. Replayed through the rule, the noisiest of those dwells
passed its band with no floor and stayed under a tenth of it with 0.1 g.

**Vibration**, `watch_vibration`: each axis's level in the tower's 50 ms blocks, the quantity of
points.csv's `vibration_x_mg` ... `vibration_z_mg`, against that axis's own running median, upwards
only, as a loosening or a crack raises it. It fires when one axis runs more than twice its median --
`watch_vibration_percent` 100: the band is that share of the median -- and at least
`watch_vibration_floor_g`, 1 g, above it, for 0.5 s, ten blocks running, so that one wild sample,
which raises a single block, never fires it; a block more than 1.5 blocks after the one before --
the stream begun again, a block of under two samples -- breaks the run, so that two wild samples
either side of a gap are not 0.5 s either. The floor keeps the motor alone's low speeds, 0.03 to
0.4 g RMS at 2,200 RPM, from stopping on a doubling of nothing. The stop names the axis. The
standard propeller's resonance fires it ([Limits](#limits)): x rose fourfold within its dwell at
6,700 RPM. The three are the experiment's own, its draft's from the kept parameters (`experiment
set`, [Commands](#commands)), kept in its config.json's `vibration` and used by Retry by id. A first
guess from the stand's measured levels, to be refined.

| Rule | Compares | Default | Must hold for |
|---|---|---|---|
| `watch_thrust` | each thrust sample with the dwell's median; off in a baseline | ±15 % (`watch_thrust_percent`) and at least 0.1 g (`watch_thrust_floor_g`) | two samples |
| `watch_power` | each INA226 result of V × I with the dwell's median | ±12 % (`watch_power_percent`) and at least 1 W (`watch_power_floor_w`) | two results |
| `watch_sound` | each microphone's A-weighted level in 50 ms blocks with its median | +10 dB (`watch_sound_db`) at two microphones, or at the only one kept | 200 ms (`watch_sound_ms`) |
| `watch_speed` | the speed with its set point | ±5 % and at least 150 RPM (`watch_speed_percent`) | 50 ms (`watch_speed_ms`) |
| `watch_vibration` | each axis's RMS less its mean in the tower's 50 ms blocks with that axis's median | +100 % (`watch_vibration_percent`) and at least 1 g (`watch_vibration_floor_g`) on any axis, the experiment's own | 0.5 s |

### A stop

Every stop sets the throttle to zero at once and the motor coasts, never brakes: a charger cannot
take braking energy, and a brake would load a possibly cracked hub with up to 8 times its working
torque; a coast halves the speed in 0.29-0.37 s (computed). An ESC whose AM32 keeps complementary
PWM on brakes at zero throttle instead ([bring-up](bringup.md#the-escs-settings)), 1,750 RPM to 0
in about 0.2 s on the bench, its energy, as the speed squared, back into the supply: a USB charger
shut itself off at every `speed rpm=0` from 22,000 RPM with the motor alone, not at the one tried
from 20,000 RPM, and never from 10,000 RPM or below; another charger may shut off lower. So a
run's planned stops come down to its start under the loop before their zero throttle
([Steps](#steps), 4); a stop cannot wait for that, and with such an ESC one from high speed may
still trip the charger. A card that fails at speed ends the run, `event kind=ended`, and its motor
then comes down the same way, up to about 18 s from 20,000 RPM, the status line's
`experiment_state=ended` with `phase=turn`: the heartbeat is still judged, and `stop` or
`experiment end` cuts it at once. If the speed has not fallen below 90 % of its value at the stop
within 0.5 s, the board stops sending DShot frames and holds the line low, so that AM32's
signal-loss failsafe stops the motor (`warning` `esc_runaway`). The recording in
progress is kept as it stands, with the stop's sound, and the run page shows a red banner: *Stopped
by the watch: thrust fell 48 % in 0.3 s at 13,000 RPM, sweep 2, up leg, point 11. Unplug the charger
to inspect the propeller.* The vibration rule's names its axis, *Stopped by the watch: vibration y
rose 140 % in 0.5 s at 6,700 RPM, ...*; the ceiling's gives its value's axis, level, ceiling and the
motor's speed, never the point's target, as it stops in a ramp too: *Stopped by the vibration
ceiling: the y axis at 11.42 g RMS over 0.5 s, above its 11 g, at 5,950 RPM, sweep 1, down leg, point
4. Unplug the charger to inspect the propeller.*

### After a stop or a reset

**After a stop** the experiment waits, its stopped points kept and flagged `aborted`: Retry
(`experiment retry`) runs the sweep again from its start, End (`experiment end`) ends it, and so
does the supply held at rest more than 10 % from the experiment's voltage ([The
supply](#the-supply)). A stop in
the silence after makes no wait, every sweep having run: it is kept in `stops`, a recording under
way is flagged `aborted`, and the run goes on to its end. A client's own stop and a link-loss stop
need nothing more; after any other, Retry first asks the operator to
confirm that the propeller was inspected (`experiment retry inspected=yes`), even after a restart,
and `arm` answers `inspection_needed` until then or a restart: Retry with the confirmation lets
`arm` take it again. Unplugging the charger to inspect is a reset. **An experiment that waits still
owns the card** until End: no download beside it, as none beside one that runs. **After a reset** (a watchdog, a brownout, the charger out or tripping, the USB console
attached) the motor stops; at boot an experiment left running is marked `interrupted`, its files cut
back to their last complete line, a file the reset caught before its rename removed, the boot line
and `event kind=interrupted` added to its events.csv, and Retry on the run page, or
`experiment retry id=<id>`, restarts that sweep with the values it ran with, its supply's voltage
among them, refused while the supply holds no voltage steadily, or one more than 10 % from it
([The supply](#the-supply)), its
config.json gaining
the new boot's clock in `resumptions`: only an unwritten recording is lost, with the rows not yet
written, which wait at most through a window and the second before it. Retry by id is refused too
while the microphones' buses or offsets, the vibration sensor's axes or the room sensors'
temperature offsets the board records with -- [config.json](#configjson)'s `microphone_buses`,
`calibration.microphone_offsets_db`, `stand.vibration_axes`,
`calibration.room_temperature_offset_c`, `calibration.bmp280_temperature_offset_c` and
`calibration.aht20_temperature_offset_c`, after their fallbacks -- differ from those the
experiment's own config.json says it ran with, each named with both values, so that its later
recordings come from the same sockets and in the same axes as its earlier ones, the board's own
levels take off the offsets its points.csv takes, and its later rows' room, and each part's reading
made the room's, is that part's plus the same offset as its earlier rows' -- the BMP280's too,
which is the room's while the SHT45 is silent: set the device's config.json back, or begin a new
experiment instead; an experiment begun before the room's temperature offset ran with 0 °C, and one
begun before the BMP280's and the AHT20's, on firmware 0.4 or earlier, with 0 °C for each. An
experiment begun on a firmware that did not read these members yet ran on the default buses, at
0 dB and in `-x,y,-z`, whatever its config.json says, which Retry by id cannot tell: begin it again
rather than retry it by id. After the last sweep, its
config.json saying every sweep done, Retry by id records the silence after alone, no sweep run
again and the ESC never armed, or is done at once if that was kept too. Retry by id asks for the
inspection after a stop that needs one, as Retry does, and always for a run that is not a dry run
and was in a sweep, not yet in its silence after, as the board cannot know what reset it; a dry
run turned nothing. A stop reaches config.json, where Retry by id reads it, once the window under
way at it, if any, has run to its end and been kept: reset before then, a dry run is resumed with
no inspection asked for that stop.

## The supply

A PD trigger asks the USB-C PD charger for one fixed voltage ([pinmap.md](pinmap.md#power)): 5, 9,
12, 15 or 20 V, 9 V the default, chosen while setting up by the trigger's three switches as
[its guide](usb_pd.png) shows, the pages showing it beside the supply and the screen while the
supply changes ([The screen](#the-screen)). **The stand works from the voltage the INA226
measures, not from the setting asked for**: a charger may not offer that voltage, and the trigger
then gives another, or none. The INA226's bus voltage V, averaged over 1 s, is the supply's;
`supply_top_rpm` = kv × V is the unloaded top speed. The setting V lies within 10 % of, if any, is
only a label: `supply_setting_v`, and the screen's switches map.

**Each `arm`** takes V at rest and refuses (`supply`) only no reading, no supply (under 4,000 mV),
more than the stand takes (above 21,000 mV, the 20 V setting's +5 %), or a supply still settling:
the newest INA226 reading more than 2 % from V, as just after a load ended or a charger was
plugged in, when arming a second later goes through. From that V:

- `supply_max_mv` = V + 5 %, at least + 500 mV, rounded up to 100 mV: above it, at any moment the
  ESC is armed, a `supply_high` stop;
- the floor = V − 0.54 Ω × the current the INA226 reads − 500 mV, judged at each INA226 result
  while the throttle is above zero: under it, a `supply_low` stop; and frames go to the ESC only
  while the supply is above it. 0.54 Ω is twice the leads' estimate of 0.27 Ω, for the estimate's
  error and the charger's own droop. `supply_min_mv`, shown and never set by hand, is the floor at
  no current, V − 500 mV rounded down to 100 mV;
- `current_max_ma` = `charger_current_ma` at the setting V matches, from config.json, less 200 mA
  for the board's branch; for a V near no setting, the smallest current in config.json's table.

Armed at 15.00 V, the floor is 14.50 V at no current, 13.96 V at 1 A and 12.88 V at 3 A; a 12 V
charger gives at most 12.6 V, less its leads' drop, so 15 V turned to 12 V stops the motor at once
at any load, as every turn of the switches does. Computed for kv 2,900 RPM/V, the default current,
and each charger at its setting's voltage:

| At rest | Use | `supply_max_mv` | `supply_min_mv` | The floor at 2.8 A | `current_max_ma` | Soft limit | `supply_top_rpm` |
|---|---|---|---|---|---|---|---|
| 5 V | the USB rule ([pinmap.md](pinmap.md#the-host-usb-and-wi-fi)); below the ESC's rated range, so whether the motor runs is a [bring-up](bringup.md#first-turns-and-stops) check | 5,500 | 4,500 | 2,988 | 2,800 | 11.25 W | 14,500 |
| 9 V | the default; motor work with people near, under a low top that the throttle ceiling holds | 9,500 | 8,500 | 6,988 | 2,800 | 20.25 W | 26,100 |
| 12 V | when the charger offers it | 12,600 | 11,500 | 9,988 | 2,800 | 27 W | 34,800 |
| 15 V | a test that needs it | 15,800 | 14,500 | 12,988 | 2,800 | 33.75 W | 43,500 |
| 20 V | a test that needs it | 21,000 | 19,500 | 17,988 | 2,800 | 36 W: 75 % of 60 W, capped at 90 % of 40 W | 58,000 |

**An experiment keeps its voltage**: config.json's `supply.voltage_mv`, the voltage the supply
holds steadily at Start -- V's second steady, its lowest reading within 2 % of its mean, and the
voltage the motor holds at rest and the newest INA226 reading each within 2 % of it -- or, with
none then, a switch just turned, the first voltage V holds at rest after; `supply.setting_v` is
its label. **A switch turned while it runs ends it at once**: V held a second at rest more than
10 % from the experiment's voltage -- every PD setting is 20 % or more from the next, and a charger
drifts far less -- ends the experiment in any step, waiting after a stop and the silence after
included, as End does but with no stop of its own: `event kind=ended` says what the supply did
(`ended by the supply: it moved from 12030 mV to 9012 mV at rest, the 9 V setting`), the window in
progress is kept to its end and flagged `aborted`, the points so far are kept, and the ESC is
disarmed once the motor is still. Nothing runs at another voltage: a run that waits ends rather
than wait for Retry, and Retry by id of a run that kept a voltage is refused (`refused`) while the
supply holds no voltage steadily, or one more than 10 % from it -- an experiment from before
`voltage_mv` keeps its `setting_v` × 1000 -- the experiment staying interrupted until the switches
are set back; a run that kept none takes the first voltage held at rest. At rest is the throttle
at zero for 2 s, V's second then free of the load, and a second with an INA226 reading under 4 V
is the supply gone, never a voltage held, so that no outage, however short, is taken for a switch.
As the stand meets a switch turned:

- **the ESC unarmed, in a silence, or stopped, the run waiting**: it ends about 2 s after the
  switch;
- **the ESC armed at zero throttle** -- the arming, a zero, a turn's coast, a whole dry run --
  turned up, an INA226 reading passes `supply_max_mv` at once, a `supply_high` stop that asks for
  the inspection, and the waiting run ends about 2 s after the switch; turned down, the supply
  falls under the floor, the frames stop, and the run ends about 2 s after;
- **the motor turning**: `supply_high` or `supply_low` stops it at once, at any load, and the run
  ends 3 s after the stop.

In every case never sooner than 3 s after the throttle last fell to zero, at a turn's coast or a
stop that came while the motor turned: nothing is judged for 2 s after it, and a voltage then holds
its second.

A stop that asks for the inspection makes the next arming answer `inspection_needed` until Retry
with `inspected=yes` or a restart ([After a stop or a reset](#after-a-stop-or-a-reset)). V under
4 V, the charger out, ends nothing: the supply is judged again once it is back. A boot with the
charger out says nothing of the supply; a voltage held at rest more than 10 % from the one before
is said once, as a `supply` warning.

**Above 9.9 V at rest an alarm stands**, the top of the 9 V setting's band: a banner on every page,
the `above_9v` flag, and `supply_top_rpm` beside the strength limit on the setup and run pages,
since full throttle then nears breaking a print. **The throttle ceiling** holds the motor's voltage
to what `speed_cap_rpm` × `throttle_margin` needs unloaded, whatever the cable's sag and without
reading the speed: `throttle_max` = 1999 × `speed_cap_rpm` × `throttle_margin` ÷ (kv × V), at most
1999, set at arm and from each INA226 result; the margin allows for the load's I × R drop, so a
hard load may end a leg a step early.

## Data files

Everything is on the 64 GB microSD card, one FAT32 volume prepared as
[bringup.md](bringup.md#before-the-first-run) says, in open formats any tool reads offline:
uncompressed PCM WAV; CSV, JSON and text in plain ASCII, C locale (a point for decimals, no
thousands separators), LF line endings. A JSON file, README.txt and every recording are written as
`<name>.new`, synced, then renamed, so that a power cut leaves either the whole file or its `.new`:
at boot a config.json's `.new` is finished if it is whole, and any other `.new` of the experiment
the cut interrupted is removed. results.json is written the same way; one a reset caught is removed
by the next report of that experiment, whose data is whole, as the report is written once the
running marker is gone. **The running marker**, `experiments/running.txt`, holds the id of the
experiment that runs: written at Start before anything of its folder, again by Retry by id, and
removed at its end before the report, the run's last file, so that a reset during the report finds
nothing to mark interrupted, it is how the boot finds an interrupted experiment, that one folder
alone, never reading the rest.

```
config.json                 the device's: the stand's configuration and every default
manual/<id>_<position>.wav  recordings made with `record`
experiments/running.txt     the id of the experiment that runs, while it runs
experiments/<id>/           <id> = <YYYY-MM-DD>_<HHMM>_<name>, from its start
  README.txt                the folder's layout, units and format version, for any tool
  index.csv                 one row per file: sweep, leg, point, microphone, target, speed, window
  config.json               the device's keys and its own, written at Start, then as it goes
  telemetry.csv             every telemetry line
  points.csv                one row per dwell, zero and silence: the board's means and levels
  events.csv                commands with their clients, replies, stops, warnings, events, notes
  health.csv                the board's health once a second: its load, free memory, chip temperature
  audio/                    one WAV file per dwell and microphone, and each silence's
  vibration/                one WAV file per dwell, and each silence's
  results.json              the run's summary and every dwell: written as it ends, and by `report`
```

### config.json

**The device's**, at the card's root, is read at boot and at each mount; written by `save` or the
device page's Save, which put the kept parameters in, and by `config set` or the device page's
config.json panel, one member at a time, each named below by its dotted name and taking the form its
row gives, `-` clearing it; never in an experiment; editable on a computer too. Unreadable
(`warning` `config`) or without a card, the board runs on built-in defaults, and without a card
refuses experiments. **An experiment's**, in its folder, written at Start, then as it goes, holds
the same keys in the same format, with the values the experiment ran with -- where the board could
not take the device's `microphone_buses`, an offset of `calibration.microphone_offsets_db` or
`stand.vibration_axes`, what it used instead: the default buses, null for that offset, as 0 dB was
taken off, or `-x,y,-z` -- and those added below: it is complete on its own, so that a pack read
years later needs nothing else. Neither holds the Wi-Fi settings ([Transport](#transport)).

| Key | Holds |
|---|---|
| `parameters` | every kept [parameter](#parameters) with its value, the default until changed, and `kv_source` beside `kv`: `parameters.kv_source`, `nominal` or the id of the baseline whose points measured kv, one word of letters, digits and `- _ . : +`, at most 64, set at [bring-up](bringup.md#the-first-baseline), which `save` keeps as the file holds it |
| `microphone_buses` | `microphone_buses.top`, `microphone_buses.plane` and `microphone_buses.bottom`, the I2S bus each position's socket is on, a whole number from 0 to 2, `{"top": 1, "plane": 0, "bottom": 2}` by default ([pinmap.md](pinmap.md#the-microphones)): the board records each position on its bus, and reads its levels there, when the three are set, 0 to 2 and all different, and otherwise on those default buses, with a `config` warning saying why when the file is read or a bus is set |
| `charger_current_ma` | `charger_current_ma.5`, `charger_current_ma.9`, `charger_current_ma.12`, `charger_current_ma.15` and `charger_current_ma.20`, the charger's current at each setting, a whole number of mA from 500 to 10,000, from its label, 3,000 at each by default: `current_max_ma` and the soft limit follow ([The supply](#the-supply)) |
| `calibration` | the cell's last calibration ([bringup.md](bringup.md#calibrating-the-load-cell)): `calibration.date`, its day as `YYYY-MM-DD`; `calibration.known_mass_g`, the known weight's mass, 1 to 200 g; `calibration.averages_counts.empty`, `calibration.averages_counts.assembly`, `calibration.averages_counts.pan` and `calibration.averages_counts.weight`, the four averages E, A, P and W behind `empty_counts`, `counts_per_gram` and `moving_mass_g`, in counts; `calibration.microphone_offsets_db.top`, `calibration.microphone_offsets_db.plane` and `calibration.microphone_offsets_db.bottom`, each microphone's offset from the swap test ([bringup.md](bringup.md#the-microphones)), -20 to 20 dB, 0 dB where none is set, or where the one set cannot be taken, with a `config` warning, which the board takes off its levels -- the status line's, `listen`'s and points.csv's, the silences' included -- and the analyzer off its own; `calibration.room_pressure_offset_pa`, the BMP280's offset from a weather station's pressure, -2,000 to 2,000 Pa, 0 until checked ([bringup.md](bringup.md#the-rooms-air)); `calibration.room_temperature_offset_c`, the SHT45's, a reference thermometer's temperature beside the stand less the SHT45's own, -10 to 10 °C, 0 until checked, 0 °C where none is set or where the one set cannot be taken, with a `config` warning, recorded then as null ([bringup.md](bringup.md#the-rooms-air)): **the SHT45's temperature plus this offset is the room's temperature everywhere the board uses or reports one, while the SHT45 answers** -- `get room_temperature_c`, points.csv's `room_temperature_c`, config.json's `room_temperature_c` at Start, the setup's check -- and the room's relative humidity is the SHT45's moved to that temperature: the vapour pressure at the sensor, its relative humidity times the saturation pressure at its own temperature, over the saturation pressure at the room's, held to 100 %, each saturation pressure by the Magnus formula over water, e_s(t) = 6.112 hPa × exp(17.62 t ÷ (243.12 °C + t)) (WMO-No. 8, Annex 4.B; crates/experiment's air.rs), so that 41.2 % at the SHT45's 28.1 °C is 49.2 % in a room at 25.1 °C. The air's density depends on the vapour pressure, which the correction leaves as the SHT45 measured it. `sensor command=get name=sht45` shows the SHT45's own reading beside the room's, so that a later check against a reference finds the offset again; the analyzer names the offset when it is not 0 and never adds it again. **`calibration.bmp280_temperature_offset_c` and `calibration.aht20_temperature_offset_c`**, the BMP280's and the AHT20's, the same for each part's own temperature, by the same rule: -10 to 10 °C, 0 until checked, 0 °C where none is set or where the one set cannot be taken, with a `config` warning, recorded then as null. The BMP280's temperature plus its offset is **the room's temperature while the SHT45 does not answer**, read by read, and the room then has no humidity; the offset never reaches the BMP280's own compensation of its pressure, which takes its die's temperature as measured. The AHT20's temperature plus its offset, its humidity moved to that temperature by the same rule, goes to its columns made the room's alone, never the room's. Each of the three is kept as typed and read as a 32-bit float, so that a hundredth of a degree typed is a hundredth added, and shown to 0.01; each part's reading made the room's has a column of its own in points.csv ([The CSV files](#the-csv-files)), and `sensor` shows each beside the part's own. All three are found from one reference thermometer's reading, three subtractions ([bringup.md](bringup.md#the-rooms-air)) |
| `motor`, `esc` | `motor.lowest_steady_rpm`, the lowest speed the bare motor holds, 100 to 50,000 RPM: the setup's check warns of a start below 1.2 times it ([Points](#points)), and the [spin-up](#states) aims at it: without it `speed` above zero is refused, and the check refuses a real run (`no_lowest_steady`); `motor.pole_pairs_check`, how `pole_pairs` was confirmed, at most 80 characters; `motor.runs_at_5_v`, `yes` or `no`; `motor.resistance_ohm`, 0.01 to 10 Ω, the resistance between two of the ESC's motor pads with MOTOR_PLUG joined, the leads and the plug included, read four-wire at [bring-up](bringup.md#first-turns-and-stops) (a seller's figure leaves them out), for [the analyzer](analysis.md#thrust-and-efficiency); `esc.firmware`, the ESC's firmware and its version, at most 80 characters, and `esc.settings`, its settings as written, at most 160, which the setup's check compares with a base's ([bringup.md](bringup.md#the-escs-settings)) |
| `stand` | `stand.modes_hz`, the stand's modes from the tap test ([bringup.md](bringup.md#the-tap-test)), 1 to 8 numbers from 1 to 5,000 Hz, and `stand.modes_date`, its day; `stand.wake_radius_mm` and `stand.wake_height_mm`, the wake probe's mouth from the motor's axis and above the base, 0 to 300 mm, as measured at [bring-up](bringup.md#the-wake-probe), else 15 mm and 102 mm, as [stand.md](stand.md#the-holder-the-cell-and-the-support) places it, which `save` adds where the file has none; `stand.vibration_axes`, the vibration sensor's axes in the stand's, x along the cell towards the electronics, z up and y across: x, y and z each once, a `-` before one turned round, separated by commas, a right-handed set, `-x,y,-z` as stand.md mounts it, which [bring-up](bringup.md#the-vibration-sensor) confirms. The board writes the vibration files in these axes, each recording in the axes in force at its start, a resumed experiment's in those it ran with, as Retry by id refuses others ([After a stop or a reset](#after-a-stop-or-a-reset)), and in `-x,y,-z`, with a `config` warning saying why, when the member is not set or not such a set |
| **Added in an experiment's** | |
| `kind`, `direction`, `id`, `name`, `state`, `firmware` | `propeller` or `baseline`; the motor's spin, `normal` (the ESC's own, counter-clockwise seen from above) or `reversed`, `normal` when a file from before the setting has none; `<YYYY-MM-DD>_<HHMM>_<name>`; the name; `running`, `done`, `ended` or `interrupted`; the firmware's version |
| `description`, `room_temperature_c`, `started`, `finished` | as typed at setup; the room's temperature measured at Start, the SHT45's plus `calibration.room_temperature_offset_c`, or while the SHT45 did not answer the BMP280's plus `calibration.bmp280_temperature_offset_c`, typed only without either; the wall times of its start and end, in ISO 8601 |
| `room_temperature_from` | the part `room_temperature_c` came from: `SHT45`, `BMP280` (the SHT45 silent at Start), or `typed`; null without a temperature. From firmware 0.5, written right after `room_temperature_c`; a file from before has none, its measured temperature the SHT45's. Retry by id reads it back and writes it again as it was |
| `clock` | the board's microsecond 0, dated: the `time` line in force at Start, which no later one moves while the experiment runs, arrived at `set_time_us`, at the wall time `unix_ms` with its `utc_offset_min`, from the client `by` |
| `supply`, `propeller` | the voltage the experiment keeps, `voltage_mv`, with `setting_v`, the PD setting it lies within 10 % of, its label, null for none ([The supply](#the-supply)), and the voltage at rest at the start and the end, `start_mv` and `end_mv`; the propeller's fields, its weighed mass ([Using the stand](#using-the-stand)) and its strength limit |
| `sweep`, `base` | the sweep's fields, `top_turn_zero` among them, `yes` or `no`, `yes` when a file from before the choice has none, `speed_cap_rpm`, and `points_from`, the experiment whose points were copied (`copy_points=yes`), if any; the base's id |
| `vibration` | the experiment's own watch on vibration and its ceiling, the draft's `watch_vibration_percent`, `watch_vibration_floor_g` and `vibration_limit_g`, which the run and Retry by id use, beside `parameters`' kept ones of the same names, a new draft's defaults. From firmware 0.6, written right after `sweep`; a file from before has none, and reads as both off, so that Retry by id runs it as it ran |
| `stops` | each stop's reason, value, sweep, leg and point, and when its inspection was confirmed |
| `wake_sensor`, `wake_scale`, `vibration_sensor`, `vibration_scale`, `room_sensors` | the sensors found at Start, each empty without one: the SDP810, by its product id, `SDP810-500Pa`, and the counts per pascal it streams, 60; the vibration sensor, its WHO_AM_I and REVISION_ID, raw, and its counts per g, 2,048; the room's, `BMP280` and `SHT45` |
| `room_noise` | the room's noise, for information, written last, in five members, the levels in dB(A), each an object by position, `{"top": 38.212, "plane": 36.904, "bottom": null}`: `listen_dba`, the levels of the last `listen` answered before Start, as its reply gave them, to 0.1 dB, null for a `-`, all null without one in the 15 minutes before Start; `listen_age_s`, the whole seconds from that answer to Start, null without one; `silence_dba` and `silence_after_dba`, each microphone's level in the silence and in the silence after, less its offset, to 0.001 dB, null for one not recorded, all null until that silence is kept; `floor_dba`, the room's floor, their energy mean ([Steps](#steps), 6), to 0.001 dB, null where either is missing. Retry by id reads the member back whole: it compares the silence after with `silence_dba`, and, finding the silence after kept too, keeps its levels and works the floor from the two again; a file without the member reads as all null, and each member missing as null |

### The CSV files

Commas, a header row whose names carry their units, an empty cell for no value; times in µs since
boot, dated by the experiment's `clock`. **telemetry.csv**: every telemetry line, its keys the
header; **events.csv**: `time_us`, `client` (empty for the board), `kind` (`command`, `reply`,
`boot`, `stop`, `warning`, `event`, `note`, `clock`, `client`, `card`), `text`, the line verbatim, a
passphrase shown `(hidden)`: every command a client sends but `heartbeat`, BOOT's 5 s hold as the
command `wifi defaults` from `boot_button` ([Transport](#transport)), and every line the board sends
but those another file holds (`telemetry`, `status`, `item`, `check`, `file_data`, `file_end`,
`average`, `recorded`, `saved`, `dwell`), the `check` lines `experiment start` answers with kept,
the findings the operator accepted; **points.csv**:

| Column, one row per dwell, per zero and for each silence | Meaning |
|---|---|
| `sweep`, `leg`, `index`, `kind` | the sweep from 1; `up` or `down`; the point's place in its leg from 1; `dwell`, or `silence`, `zero_before`, `zero_turn` (none in a sweep with no zero at the turn), `zero_after` or `silence_after` with the leg empty, and the sweep too for the silences |
| `target_rpm`, `start_us`, `end_us`, `samples` | the point's target; the window, and the cell samples in it |
| `flags` | separated by `;`: `unsettled`, `aborted`, `throttle_limited`, `in_range`, `near_power`, `zero_drift`, `card_error`, `room_changed` |
| `thrust_g`, `cell_mean`, `cell_deviation`, `rpm`, `supply_v`, `current_a`, `power_w`, `power_less_idle_w` | the window's means ([Analysis](#analysis)), to six significant digits but `cell_mean`, to 0.1 count, as six digits would drop a count's units from a million on and the zero line is a difference of such means: thrust from the last zero before the window, which with no zero at the turn is, for the down leg, the zero before the up leg; the cell's raw count, with its standard deviation; speed, voltage, current, V × I, and V × I less the ESC's idle draw; in the silence after, the thrust is the cell's drift since the zero after, the idle draw the armed ESC's, and the speed empty, the ESC disarmed |
| `sound_top_dba`, `sound_plane_dba`, `sound_bottom_dba` | each microphone's A-weighted level over the window ([Analysis](#analysis)), to 0.001 dB |
| `wake_pa`, `wake_deviation_pa` | the wake's pressure over the window less the last zero's, and the standard deviation of telemetry's values in it ([Analysis](#analysis)), in Pa to 0.001; for a zero or a silence, the mean as read; empty without the SDP810 |
| `vibration_x_mg`, `vibration_y_mg`, `vibration_z_mg`, `vibration_rate_hz`, `vibration_lost` | each axis's RMS less its mean over the window, in the stand's axes, in mg to 0.001; the sensor's measured rate, in Hz to 0.001; the samples missed in the window, 0 expected ([Analysis](#analysis)); empty without the sensor |
| `room_pressure_pa`, `room_temperature_c`, `room_humidity_percent` | the room's air over the window, the means of once-a-second reads: Pa to 0.1, °C to 0.01, % to 0.01; each empty without its sensor; the temperature and the humidity the room's, the SHT45's made the room's with `calibration.room_temperature_offset_c` ([config.json](#configjson)), the pressure as read; from firmware 0.5, each read the SHT45 gave nothing in has the BMP280's temperature made the room's with `calibration.bmp280_temperature_offset_c`, and no humidity, so that a window in which the SHT45 was lost or came back mixes the two parts' reads, the SHT45's own columns holding only the reads it gave |
| `esc_temperature_c` | the ESC's temperature over the window, the mean of its telemetry packets, in °C to 0.1; empty without them |
| `watch_thrust`, `watch_power`, `watch_sound`, `watch_speed`; `watch_vibration`, the file's last column, after the room sensors' readings made the room's | each rule's largest excursion at the point, signed, as a share of its band, the vibration's the highest of the three axes': the headroom [bring-up](bringup.md#the-watch) reads; `watch_vibration` from firmware 0.6: a folder begun before has none, and one such resumed by Retry by id on 0.6 keeps its header, its later rows carrying the cell past it; the analyzer before 0.17 takes it for a column this table does not give and reports a folder from firmware 0.6 on as a problem |
| `sht45_temperature_c`, `sht45_humidity_percent`, `bmp280_temperature_c`, `aht20_temperature_c`, `aht20_humidity_percent` | **each room sensor's own reading over the window**, before any offset, in °C and % to 0.01: the SHT45's temperature and humidity and the BMP280's own temperature, its die's, the means of the once-a-second reads inside it, as the room's columns are; the AHT20's, the mean of its measurements read inside it, one every 2 s while an experiment runs, each one its self-test passed ([Analysis](#analysis), the room's air); each empty without a reading of its part in the window. All three parts sit among the electronics and read their warmth; set beside the room's columns, they let the offset be judged again from any run ([analysis.md](analysis.md#the-rooms-sensors)). The columns after the watch's, from firmware 0.4: a folder begun before has none of them, and one such resumed by Retry by id on 0.4 or later keeps its header, its later rows carrying the five cells past it, which a reader that takes columns by name passes over; neither the format version nor the protocol's moves, but the analyzer before 0.15 takes the five for columns this table does not give and reports a folder from firmware 0.4 on as a problem |
| `sht45_room_temperature_c`, `sht45_room_humidity_percent`, `bmp280_room_temperature_c`, `aht20_room_temperature_c`, `aht20_room_humidity_percent` | **each room sensor's reading made the room's over the window**, in °C and % to 0.01, the means of the same reads as its own columns: the SHT45's temperature plus `calibration.room_temperature_offset_c` and its humidity moved to it, the BMP280's temperature plus `calibration.bmp280_temperature_offset_c`, the AHT20's temperature plus `calibration.aht20_temperature_offset_c` and its humidity moved to it ([config.json](#configjson), the `calibration` row); each empty without a reading of its part in the window. The board adds each offset; a reader takes these as written and learns from the experiment's config.json alone which offsets were used, never adding one itself. Set beside the room's columns, they show whether the three calibrations agree. The columns after the room sensors' own, from firmware 0.5: a folder begun before has none of them, and one such resumed by Retry by id on 0.5 keeps its header, its later rows carrying the five cells past it; the analyzer before 0.16 takes the five for columns this table does not give and reports a folder from firmware 0.5 on as a problem |

**health.csv**: the board's health, a row a second ([below](#the-boards-health)).

### The board's health

The main board's own state, read once a second on the main loop whatever runs, so that a run's
report shows whether the board itself had room: how busy each of its two cores was, and the busier
of them, its memory free and its chip's temperature. The status line ends with the last second's values, and an experiment keeps
every second's in **health.csv**, from Start to its last rows, a dry run's too, written with the
other rows and never inside a window ([Audio](#audio)). A folder begun on a firmware before
0.2 has no health.csv; one such resumed by Retry by id on 0.2 or later begins it, its header first,
at its first row. Neither the format version nor the protocol's moves: a reader before them takes
the line's fields by name and ignores a file it does not know. **From firmware 0.7, which runs two
cores** (core 0 the system's: the Wi-Fi, the card, the web server and the display; core 1 the
measurement's: the DShot line, the sensors and the main loop), each core's load follows, appended
after `chip_c` in the line and the file alike, so that every column before keeps its place, and
`cpu_percent` is the busier core's; a file of an earlier firmware, which ran one core, has the
first six columns alone, and its `cpu_percent` is that core's.

| Column, one row a second | Meaning |
|---|---|
| `time_us` | when the values were read: the moment the main loop's core's idle task's counter was read |
| `cpu_percent` | the busier core's load, the greater of `cpu0_percent` and `cpu1_percent`, in % to 0.1, empty when either is: the one with the least room. Before firmware 0.7, the one core's load, read as each core's is now |
| `internal_free_kb`, `internal_min_kb` | the internal RAM free now, and the least since boot, or since the last `memory command=reset` ([Commands](#commands)), each internal heap's own low-water mark summed, which can be less than was ever free at one moment, each heap's least coming at its own (`memory` gives each heap's own), in KB of 1,024 bytes, rounded down: the RAM the Wi-Fi, the web server and the report share; [the report](#the-report) is begun only with 48 KB free |
| `psram_free_kb` | the PSRAM free, in KB, empty without PSRAM: the recordings', the vibration's and telemetry's buffers are taken once, at boot, and kept; beside them the card's thread, and the download thread for a pack, take blocks that each gives back within the same job, so that a row taken at such a moment reads up to some tens of KB less: at Start, 32 KB to clear the new folder's cluster, then README.txt's text, some 36 KB at its peak, then config.json's, some 23 KB; before each save, config.json's text again, and a long name's 512 bytes for each path as each recording's file is written; at the first save, 32 KB to clear `audio/`'s cluster, then 32 KB for `vibration/`'s (`memory`'s `scratch=fatfs`, [Commands](#commands), counts FatFs's); after the run, [the report](#the-report)'s working memory; and outside a run, a `record`'s files' and a [pack](#download)'s list of its files: sizes from the board's code measured on the desktop; on the board a dry run's PSRAM least fell 33 KB at Start, README.txt's peak |
| `chip_c` | the chip's own temperature sensor, in °C, empty without it (`warning chip_temperature` at boot): ESP-IDF's driver, which works it out in whole degrees, cut down, before it takes off the chip's eFuse calibration in tenths, so that it moves in 1 °C steps and its tenth is the same in every reading; printed to 0.1. Asked for 20 to 80 °C, the driver starts in its range of -10 to 80 °C, under 1 °C of error by Espressif's table: the silicon's temperature, above the board's and the room's. Read once at boot, its settling and its range picked then. A reading past 80 °C moves the driver to its range of 20 to 100 °C, under 2 °C of error, for the rest of the boot, unless the chip reads below 20 °C or reaches 100 °C, which moves it to 50 to 125 °C, under 3 °C; each move holds core 1, the main loop's, with its interrupts off for 300 µs |
| `cpu0_percent`, `cpu1_percent` | from firmware 0.7: the share of the time since the reading before, a second, that core 0, the system's, and core 1, the measurement's, did not spend in its FreeRTOS idle task, in % to 0.1: from each idle task's run-time counter, which the scheduler keeps in µs of esp_timer's clock, read against the previous reading, so that within a boot each row but the first covers the time since the row before it. Each counter is read on its own core, by a task running there in place of its idle task, as a counter read from the other core while its idle task runs lacks the time since that task's last switch: core 1's on the main loop, at `time_us`, core 0's by ESP-IDF's IPC task, which preempts core 0 for a few microseconds a second while the main loop waits. Empty in the first second after boot, and for a second whose two readings disagree (the idle time longer than the time between them), never a guess. Keeping the counters costs one read of the clock at every switch between tasks: at some 25,000 switches a second while the tower's bus streams, nearly all on core 1, about 1 % of that core at 0.4 µs a read, up to 2.5 % at a whole microsecond; and in internal RAM, about 1.6 KB with the temperature sensor's driver, and 8 bytes more for every FreeRTOS queue, semaphore and mutex: estimates, not yet measured on the board |

### Audio

`audio/sweep<n>_<leg>_<nn>_<position>.wav`, such as `sweep2_down_07_plane.wav`,
`audio/silence_<position>.wav` and `audio/silence_after_<position>.wav`: mono, 24-bit PCM at
48,000 samples/s, after a header of exactly 512 bytes (`fmt `, then a padding chunk) so that the
samples start on a sector: 144,000 bytes/s, 1,440,512 bytes for 10 s. Three microphones make
4.32 MB a 10 s dwell and 12.96 MB at 30 s, written in 2.2-6.5 s at 6-2 MB/s; telemetry.csv adds
about 2 kB/s, and a 64 GB card, about 63 GB usable, holds about 560 experiments like
[the 100 mm example](#points), [vibration](#vibration) included.
In the files of every firmware before 0.9 each sample is one bit late: twice what the microphone
sent, its sign turned where the sound was loud, as the levels in points.csv, `listen`'s and the
status line's were worked out from it. The analyzer puts such a file right as it reads it
([analysis.md](analysis.md#recordings-read-one-bit-late)); another program shows it 6 dB too loud.
The I2S buses clock only while something needs them: an experiment from its start to its end,
`record` from its command to its files, a probe for 2.3 s or a listen for 2.5 s. An INMP441 sends
zeros for about 85 ms after its clock starts, so a recording never begins in a bus's first 110 ms,
and the `sound_` levels are empty while the buses are stopped; a 30 s recording, its vibration and
telemetry's 256 KB need 13.7 MB of PSRAM (computed).
No card write and no screen update fall inside a recording, a zero, an average or a listen: a card
may stay busy for 250 ms, and the current pulses of either would disturb the measurement.

### Vibration

`vibration/sweep<n>_<leg>_<nn>.wav`, `vibration/silence.wav` and `vibration/silence_after.wav` cover
the audio's windows and are listed in index.csv with `vibration` as the microphone: 4 channels of
16-bit PCM, x, y and z in the stand's axes (`stand.vibration_axes`, [config.json](#configjson)) at
2,048 counts per g, then the sample counter's low 16 bits, so that each file shows its own gaps,
after a 512-byte header like the audio's whose rate is the window's measured rate rounded to 1 Hz
(points.csv has it exact): at 1,880 samples/s, 15,040 bytes/s, 150,912 bytes for 10 s and 451,712
for 30 s.

### Download

The experiments page downloads any set of experiments as one ZIP, while none runs or waits after a
stop: each one's folder
as on the card, with a README.txt and `index.json` listing each one's id, kind, name, propeller,
base and firmware; ticking an experiment ticks its base too, for the analyzer. Every file is stored,
its CRC-32 after its bytes, and the reply gives the pack's exact length first; a pack past 4 GiB or
65,535 files is refused. The radio carries about 1 MB/s at 20 dBm a room away (measured: 4.6 MB in
4.6 s), and a download comes close: about 940 KB/s, its card reads and the C6's transfers taking
turns on the P4's one SDMMC host, about 2 minutes for the example's 112 MB. The card is read into a
64 KB chunk of the internal RAM the DMA reaches, taken as the access point starts: a heap with no
64 KB in one piece then gives the longest of 32, 16, 8 and 4 KB, a slower download, and each later
download asks for a longer one, keeping its own until the heap gives it; one without even 4 KB
answers each download `503` until it has one, `no 4 KB of DMA-capable internal RAM in one piece for
a download's buffer`. A pack's list of its files is the board's PSRAM's, so that a pack of many
experiments takes no more of the internal RAM than one. A card reader, after `card eject`, is faster
still for a large pack, and `file get` over the USB console, about 165 KB/s while a file comes and
about 130 KB/s across a whole fetch with tools/fetch.py, its board restarts included (a 68 MB
experiment in about 9 minutes), uses neither the radio nor the C6.
`GET /pack?folder=<path>` packs one folder of the card the same way, `manual` for `record`'s
files.

## Analysis

The board computes only what the run, the watch and the results page need, each dwell's during the
next settle ([why](analysis.md#what-the-board-computes)); spectra, bands, cepstra, psychoacoustics
and comparisons are the host's, and [its analyzer](analysis.md#the-analyzer) checks these numbers.

| Quantity | The board's rule |
|---|---|
| The window | an HX711 sample counts when ready at least 100 ms after the dwell's window opens, as it covers the 100 ms before; an INA226 result at least 68 ms after, as it covers 67.7 ms (16 averages of a bus and a shunt conversion, 2.116 ms each); a telemetry line's `wake_pa` at least `telemetry_period_ms` after, as it covers the period before; a vibration sample or a room read when taken inside the window |
| Thrust, speed | thrust from the last zero before the window, each row written as its window ends -- with no zero at the turn, the down leg's from the zero before the up leg -- the zero line between the zeros either side the analyzer's ([Steps](#steps)); speed n̄, the mean electrical RPM weighted by each line's good replies, ÷ `pole_pairs` |
| Voltage, current, power | V = `ina226_bus_raw` × 1.25 mV; I = `ina226_shunt_raw` × 2.5 µV ÷ `shunt_milliohm`; P_el, the mean of V × I; and P_el less V × the ESC's idle draw, the last zero's idle current, as thrust's |
| The wake's pressure | the SDP810, streaming differential pressure (its command 0x3615), samples 2,000 times a second and averages until read, an exact mean while the reads come at most 25 ms apart (the SDP8xx datasheet), so the board reads it at least 50 times a second, a whole number of times per telemetry line (three at 50 ms), and the line carries their mean, raw ÷ 60, the 500 Pa part's scale, in Pa. Each read takes the pressure word and its CRC alone, 3 bytes, then a NACK and a STOP, which the datasheet allows (6.3.1): 101 µs at 384 kHz on the tower's bus, straight after a vibration burst (below), or on its own while the vibration sensor is silent. `wake_pa` is the window's mean of those lines less the last zero's ([Steps](#steps)), and `wake_deviation_pa` their standard deviation: the total-pressure rise at the mouth ([analysis.md](analysis.md#thrust-and-efficiency)). Sensirion calibrates the SDP810 at 966 hPa, so in a room at p hPa it reads p ÷ 966 times the true value, about 5 % high at sea level ([Sensirion](https://sensirion.com/media/documents/FEAE3023/667EC183/DP_AN_Signal_Compensation_V1.0_1.pdf), 3.1): the analyzer multiplies it by 966 ÷ p with the BMP280's pressure plus its offset, or standard pressure without the BMP280, as its `density_from` says; the board keeps the raw value. A probe lifted out of the cage for the quietest acoustic runs, its mouth capped, reads its zero throughout; their base is recorded the same way. The firmware adapts an existing Rust driver for the SDP8xx to this short read |
| Sound | per dwell and microphone, and for each silence: the A-weighted RMS level in dB from the nominal sensitivity, p = x × √2 ÷ 420,426 Pa for x counts ([readme.md](readme.md#what-each-sensor-resolves)), less the unit's offset from the swap test, `calibration.microphone_offsets_db` ([config.json](#configjson)), 0 dB where none is set |
| Vibration | the sensor ([pinmap.md](pinmap.md#the-qmi8658c)) in its 6-axis mode, the gyroscope on, unread, as the accelerometer's clock and filter, at 1,880 samples/s by its datasheet's revision 0.9 (1,793.6 by revision A: the measured rate settles it), ±16 g, its FIFO and its locking mode off; started after its 150 ms turn-on, at 0x6B or else 0x6A, with CTRL1 first, register auto-increment on, little-endian, then the rest one register at a time; WHO_AM_I reads 0x05 and REVISION_ID is kept raw, as it cannot tell a QMI8658C from a QMI8658A; the first samples after the gyroscope starts are dropped. No interrupt line: the board polls the sample counter's low byte at 384 kHz on the tower's bus, 104 µs a poll, and when it steps reads that sample once, in one burst of 6 bytes from register 0x35, the three axes: 221 µs of the 532 µs period, so 3,760 samples/s would not fit (computed). The count is the poll's byte, which the board's clock extends to the full count, as the byte wraps every 136 ms; the chip's temperature is not read. A burst must end before the next update, which would mix two samples: a step's earliest moment is the later of the last poll that missed it, its byte loaded 75 µs after its call, and the previous step's earliest moment plus the rule's constant, the measured period less 2 µs (505 µs, and no sample kept, until about half a second of steps has measured it: revision 0.9 allows up to 1,974 Hz, a 507 µs period), and a burst that ends more than that constant after its step's earliest moment is dropped as overtaken. Each SDP810 read waits for a burst and follows it at once, never between a poll and its burst; so does the board's own work while samples are kept, its status for `probe` once a second, straight after a burst that no read follows, with room for 0.2 ms of it, or after the first such burst once 20 ms late, never between two polls (computed, at 25-39 µs between transactions: a 0.2 ms pause between two polls costs a sample in about one second of three at 1,797 samples/s; straight after a burst, none from 1,790 to 1,885 samples/s). This holds, nothing dropped, while the gap between two transactions, those pauses aside, stays under about 46 µs at 1,880 samples/s, 62 µs at 1,793.6 and 38 µs at 1,974, with the SDP810's reads (computed). A step of more than one counts the samples between as lost, as does each sample dropped. Each transfer is the board's own, one interrupt and one task notification, not ESP-IDF's I2C master driver's: on the master driver firmware 0.7.0's dry run lost 13 % of the samples on two cores, most likely as the driver's thirty-six or so critical sections a transfer each take a spinlock as well there, which lengthens every gap between two transfers past what this allows; an image built with `--features tower_on_master_driver`, its firmware version ending in `+master_driver`, keeps the master driver to test that on the board (firmware/src/drivers/tower_bus.rs). `sensor` gives the mean times of a poll, a burst and the thread's gap between two, from which the bus's idle time between two transfers follows, and what a critical section costs on the tower's core. With the master driver this took about 11-23 % of a core, core 1's (estimates); with the board's own transfers less, not yet measured. Per window: each axis's RMS less its mean, in mg; the rate, the counter's steps over the board's time between the window's first and last samples, within about 15 ppm (computed); the samples lost, `vibration_lost` |
| The room's air | the BMP280's pressure and temperature and the SHT45's temperature and humidity, read once a second throughout, the pressure as read, each part's reading made the room's with its own offset as it is read ([config.json](#configjson)), the room's temperature the SHT45's while it answers, else the BMP280's: `calibration.room_pressure_offset_pa` and the air's density are the analyzer's ([analysis.md](analysis.md#thrust-and-efficiency)); per window, the means of the reads inside it, each part's own reading beside the room's, the SHT45's before the offset and the BMP280's own temperature, and each made the room's ([The CSV files](#the-csv-files)). The BMP280 is looked for at 0x76, then 0x77, the address its module's strap sets, by its chip id, 0x58, and kept at the one that answers. The module's AHT20, at 0x38, is reset at boot by its own command, an `i2c` warning if it does not answer, which costs nothing but its probe and its columns, and measured by `probe`, by `sensor command=get` and, while an experiment runs, every 2 s, on every other read of the room's air, windows included: its datasheet's advice against its own warming, an 80 ms measurement 4 % of the time where 10 % is its bound; each measurement in two halves 80 ms apart on the internal bus's thread, which never waits for it, some 1.3 ms of the bus at 100 kHz, beside the INA226's flag every 5 ms and the BMP280's and the SHT45's reads every second; per window, the mean of its measurements read inside it that its self-test passed, in points.csv's own columns: one it failed is left out, and `sensor command=list` gives the part as failed with the verdict's words. Never for the room: under the display's stand it reads the electronics' warm air, so it never stands in for the SHT45; its reading made the room's with `calibration.aht20_temperature_offset_c` goes to its columns made the room's alone. **Without the SHT45**, from firmware 0.5, the room's temperature is the BMP280's made the room's with `calibration.bmp280_temperature_offset_c`, read by read, and points.csv's humidity is empty, as the `room_silent` warning says; when the SHT45 answers again, the next read's is its own once more. Without both, points.csv's temperature is empty too and the temperature is typed at setup ([config.json](#configjson)'s `room_temperature_c`) |
| Deltas | none: the deltas to the base, as [The base](#the-base) describes, and with two or more sweeps each point's mean and range across them, the legs averaged, are [the analyzer's](analysis.md#the-analyzer); the board's report gives each quantity's least and greatest alone ([The report](#the-report)) |

## The report

**results.json**, the run's summary, is the board's own: written into the experiment's folder at
its end, as its last file -- once the running marker is removed, so that no reset can mark it
interrupted, and before the card is given back, so that no download reads it half-written, its
`event kind=report` then events.csv's last row; none when a write of the run's failed, its
`warning card` said -- and again by `report id=<id>` ([Commands](#commands)), for any experiment on
the card. It holds the run's top-level numbers and every dwell, and nothing deeper: the deltas to
a base, each point's mean and range across the sweeps, the zero line drawn again, spectra and
every comparison are [the analyzer's](analysis.md#the-analyzer) alone. It is made from the
experiment's points.csv, config.json and events.csv and the size of its folder, and from nothing
else: the board keeps no row in memory once it is written, and a report made again later can only
come from the card. The board reads points.csv a line at a time, twice -- once for the summary,
then for the dwells, each written as it is read -- and events.csv once, holding nothing that grows
with the rows, in PSRAM, but for three buffers of 4 KB, the card read into them and written from
them alone, in the internal RAM the DMA reaches, which the Wi-Fi shares. Of config.json it keeps
the members it copies alone, reading the rest through, so that a large file's whole tree is never
held. It begins only with 48 KB of internal RAM free and, of the RAM the DMA reaches, 15 KB free,
in a piece of 5 KB at least; at a run's end with less, its event says so and `report id=<id>`
writes it later. The analyzer works the whole document out again from the same
files, each read by the board's own rules, and checks every member but the values of `made`,
`made_by` and `notes`, the board's own, against its own.

**results.json, format 2**: one JSON object in plain ASCII with LF ends, each dwell on a line of
its own, its members in this order, so that it is written as it is read. A number copied from
points.csv or config.json keeps the shortest text that reads back as the same double (14853.07; a
whole one, as 3000, without a point); one worked out -- the duration, g/W and a room's floor -- has
six significant digits, from full double precision, rounded only as it is printed (287.000; from
100,000 on, no point); a count is an integer. A value that is missing is `null`.

| Member | Holds |
|---|---|
| `format`, `made`, `made_by` | `propeller_prober results 2`, which a reader of another format refuses; when the report was made, in ISO 8601 by the stand's clock, `null` without one; the firmware's version |
| `experiment` | config.json's own members, copied one by one, each `null` where it is missing or of another type: `id`, `kind`, `name`, `description`, `dry_run` as a boolean, `state`, `direction`, `firmware`, `started`, `finished`; `propeller`, its `id`, `diameter_mm`, `blades`, `material`, `weighed_mass_g` and `strength_limit_rpm`; `sweep`, its `start_rpm`, `top_rpm`, `step_up_rpm`, `step_down_rpm`, `down_offset_rpm`, `dwell_s`, `sweeps` and `speed_cap_rpm`; and `base`, the id config.json names, a text copied and never read. Not config.json's `stops`, a record for each stop, which `summary.stops` counts from events.csv; of the members read, at most 128 values are kept, the board's own config.json keeping 32, so that one a hand has filled past that is unreadable to the report, a note saying so |
| `summary.duration_s` | `finished` less `started`, in s; `null` without either |
| `summary.points` | `planned`, the dwells the sweep plans, its up and its down points ([Points](#points)) × `sweeps`, `null` when config.json's sweep cannot be read, its sweeps are not a whole number, or a leg would pass 60 points; `recorded`, points.csv's dwell rows, every attempt's; `settled`, those flagged neither `unsettled` nor `aborted`; `unsettled`; `aborted` |
| `summary.flags` | for each of points.csv's flags, in [its column's](#the-csv-files) order, the dwell rows carrying it, 0 included; `other`, those carrying any other word, a dry run's `dry_run` among them |
| `summary.card_bytes` | the bytes of every file in the experiment's folder, its subfolders' too, but results.json and its `.new`, counted as the report is written: a run's end adds the report's event to events.csv after |
| `summary.ranges` | for `rpm`, `thrust_g`, `power_w`, `power_less_idle_w`, `current_a`, `supply_v`, `sound_top_dba`, `sound_plane_dba`, `sound_bottom_dba` and `esc_temperature_c`: `min` and `max`, copied, over the dwell rows not flagged `aborted` that hold the value, and `dwells`, how many held it; `null` and 0 when none did |
| `summary.best_grams_per_watt` | the greatest thrust ÷ power less the ESC's idle draw over the settled dwells with a thrust and that power above 0, the first in the file on a tie: `grams_per_watt`, worked out; that dwell's `sweep`, `attempt`, `leg` and `index`; and its `rpm`, `thrust_g` and `power_less_idle_w`, copied; `null` when no dwell gives one |
| `summary.room` | for each microphone, `top`, `plane` and `bottom`: `before_dba`, its level in the first silence with a window, and `after_dba`, in the last silence after, copied; `floor_dba`, the energy mean of those present; `changed`, whether the two are more than 3.0 dB apart, `null` without both |
| `summary.stops`, `summary.warnings` | events.csv's stop rows by their `reason` and its warning rows by their `code`, each with how many rows carried it, in the order each first came, `-` for a row that names none: at most 64 codes of up to 64 bytes, a note counting the rows of the rest; `null`, with a note, when events.csv cannot be read. Read as the report is written: at a run's end a warning said while it is written reaches events.csv after, as its event does |
| `dwells` | `columns`, then `rows`: every dwell row of points.csv, in file order: its sweep, attempt (1 where points.csv has no such column), leg, index, target, speed, thrust, power, power less the ESC's idle draw, current and the three levels, copied; g/W, the thrust ÷ the power less idle where that power is above 0, worked out, else `null`; and its flags as printed, `""` for none |
| `notes` | what the report could not read, or left out, in words: a config.json it could not read, a line cut short or too long, a column missing, codes past the bound; the first 64, then one more that counts the rest |

**The results page** ([The pages](#the-pages), `/results/<id>`) draws results.json with the pages'
own SVG charts, no library: one script draws a chart (charts.js, which the run page's live charts
use too), another the report from the document alone (report.js), asking the page for nothing and
needing no connection. Every text, the description, the notes and the stops' and warnings' codes
among them, is set as text, never as HTML; a number the document holds as `null` is a dash, or
words for none, in the summary and the table, and left out of a chart. A document of another
`format`, an earlier firmware's format 1 among them, is refused, with Make it again to write it
with this firmware. Its parts:

| Part | Shows |
|---|---|
| Header | the name, the id, the kind and the state, a dry run's mark, and the description, as text |
| Summary | the sweeps planned and how long the run took; the sweep's plan, from config.json; the points planned and recorded, settled, unsettled and aborted; the card's space; each quantity's least and greatest, the speed measured, or simulated in a dry run, a range over fewer dwells than the rest saying so, and one line, none, when no dwell has a value, as in a run of its silence alone; the best g/W, the dwell it came from and its thrust and power less the idle draw; each microphone's levels with its room: the floor, both silences when they are more than 3 dB apart, or the one silence alone; the flags, the stops and the warnings, each with its count; when the report was made, and by which firmware; then the report's notes |
| Against the speed | thrust, the power with and without the ESC's idle draw, thrust per watt less the idle draw (g/W) and each microphone's A-weighted level against measured RPM: each sweep's attempts in its colour, the analyzer's palette, the up legs filled and solid, the down legs open and dashed, an aborted dwell an x left out of its line; on each microphone's chart its room's floor as a dotted line, or the one silence's level; a chart no dwell has a value for named, not drawn; then that the deltas, the points' ranges across the sweeps and the spectra are the analyzer's |
| The dwells | every dwell's row, as results.json holds it, folded until opened |

Over the report the page offers results.json to save, and the base its config.json names as a link
to that experiment's own results page; the board reads nothing of the base for this report, and
[the analyzer](analysis.md#the-analyzer) sets the two side by side. The board writes no page of
its own to the card: a downloaded pack's report is the analyzer's report.html and report.md.

## Console and scripting

### Transport

| Topic | Rule |
|---|---|
| Clients | A browser on the stand's Wi-Fi is the working interface; a computer on the board's USB, with the Python tool, is for debugging the firmware, testing and deep analysis; a telnet console on port 23 (`telnet 192.168.71.1`, `nc`, a script's socket) takes the same lines over the Wi-Fi, ended by CR LF, sharing the four network clients' places with the browsers, named `telnet<n>` as browsers are `browser<n>`. All are equal: any may command, and `stop` always; manual motor control is the USB console's alone. Opening the USB port can reset the board (it follows DTR and RTS): attach between experiments, in raw mode, and with a plain cable only as [pinmap.md](pinmap.md#the-host-usb-and-wi-fi) allows |
| Wi-Fi | The board's Wi-Fi co-processor runs a WPA2 access point for at most 4 stations, forwarding nothing. Its DHCP names the stand as the DNS server, which answers every name with the stand's address, and the HTTP server redirects a request for a page made to any other host name, a phone's captive-portal check or one of [the pages](#the-pages), to the home page at the stand's address (`302 Found`): so a phone opens the home page by itself ([bring-up](bringup.md#the-web-pages)), and no page is served under a name whose WebSocket the `Origin` check, in the Lines row, would refuse. At the stand's own address a page it does not have stays `404 Not Found`. That one server serves the pages, gzip-compressed from the board's flash, with their style sheets, scripts and pictures under `/assets/` (the charts are the pages' own SVG drawing, no library); the WebSocket, `/ws`; a file from the card, `GET /files/<path>`; and ZIP packs, `GET /pack?id=<id>&id=<id>...` ([Download](#download)), these two never while an experiment runs |
| Wi-Fi defaults | the name `propeller_<DEVID>`, DEVID being the last four hexadecimal digits of the board's Wi-Fi MAC address, so that two stands do not clash; the passphrase `++<DEVID>++`, `++A1B2++` with the name `propeller_A1B2`: different on every stand, but no secret, since anyone who knows this rule reads it off the network's name, so change it at [bring-up](bringup.md#the-web-pages) (its 8 characters are WPA2's least; one set with `wifi set` takes 12 or more); channel 9, clear of 1, 6 and 11, the channels most networks nearby take, 20 MHz wide, at 20 dBm, which carried downloads at 1.0-1.4 MB/s a room away where 8 dBm carried about 120 KB/s; `wifi set` moves it where a network nearby uses 9; the address 192.168.71.1, clear of the 192.168.1.x most home routers use: `http://192.168.71.1/` |
| Wi-Fi settings | the name, a passphrase of 12 characters or more, the channel, the power and the address, kept in the board's NVS, in its flash, and never on the card: not in any config.json, a pack or a log, so a card that leaves the stand carries no network secret. `wifi set`, over USB or on the device page, changes them for the next restart; `wifi defaults`, over USB only, or the board's BOOT button held for 5 s while it runs, brings the defaults back for the next restart, and the screen's codes follow the settings from that start ([The screen](#the-screen)). The hold runs `wifi defaults` as the USB console would, refused where that is, and its reply goes to the USB console. So: join the defaults, change them, restart, join the new network |
| Security | the stand is reached only on its own network and reaches nothing, by construction: the firmware has no station mode beyond a scan's listening (`wifi scan`), which never joins a network, no routing or bridging, no outbound connection and no internet, and it is written over USB only, never over the network. The pages change settings, the network's included, restart the board, run experiments and download or delete files, and nothing else: no shell, no upload that runs, no setting that turns any of the above on. So the only exposure is what someone who joins can do on the pages, and the passphrase keeps strangers off, above all from starting the motor; for more, a new passphrase, a lower `power_dbm`, or `wifi off` over USB, which leaves the USB console the only way in. No accounts, no TLS, no firewall: none is needed. The passphrase is never logged and never on a page, the device page included, in a file or on the card; the stand's own screen shows it only inside the join code, from a start until the first client, to someone at the stand, who could restore the defaults with BOOT, or over USB, anyway |
| Liveness | The board pings each browser every 500 ms, answered below the page's scripts, so that a background tab is not lost; a browser is lost after `heartbeat_wifi_ms` without a pong, or at once when its connection closes, the console after `heartbeat_usb_ms` without a line ([Limits](#limits)); a telnet console, never pinged, is lost when its connection closes, TCP's keepalive ending one whose link vanished about 11 s later |
| Lines | ASCII, ended by LF (a CR before it is ignored): a name, then `key=value` fields separated by single spaces, `-` for no value; only a last `text` or `description` value holds spaces. On the WebSocket, `/ws`, one line per text frame; a page speaks first, with `hello`, and the handshake needs the board's `Origin`, or none. At most 200 bytes from a client, 4,200 from the board, no checksum. On USB each line goes out whole, in one write, so that ESP-IDF's own log lines fall between the board's lines and never inside one; `file get`'s lines alone go to the USB driver a packet at a time, to wait for the host rather than lose a byte, and a log line of ESP-IDF's printed meanwhile can land inside one, which the host's checks of the pieces and the CRC-32 find; a line cut by a stalled host is ended before the next line the host gets, and a line written while the host takes not even that end is dropped. Replies go to the asking client; `stop`, `warning`, `event` and `dwell` lines to all; `telemetry` and `status` as `show` asks, dropped for a client whose queue is full (`warning` `link_full`) |

### Commands

One reply each, after any `item`, `check` or `file_data` lines: `ok <command> [key=value ...]`, or
`error <command> code=<code> text=<words>`, the code from its row, `syntax` or `unknown_command`.
An `experiment` command's reply and error name its sub-command, `ok experiment check ...` and
`error experiment check code=no_draft text=...`, as replies carry no request's id.
**USB**: refused from a browser (`usb_only`) and, except `trip`, in an experiment
(`experiment_running`). **In an experiment**, from Start until its last file is closed, every
command that would write the card or the flash, read the card, talk on the internal bus, run the
microphones' buses, change the screen or pause the stand's network answers `experiment_running` as
well: `set`, `save`, `config set`, `restart`, `probe`, `sensor command=probe`, `listen`, `scan`, `screen test`, `file`,
`report`, `card` and `wifi` but their `status`, and `experiment new`, `set`, `list` and `start`;
so does `memory command=reset`, which would move health.csv's `internal_min_kb` under the run's own rows,
and `memory command=tasks`, which holds both cores' scheduling for a millisecond or so;
`time` answers and moves no clock.

| Command | The board | Reply; errors |
|---|---|---|
| `arm [direction=normal\|reversed]` **USB**; `disarm` **USB** | reads the supply, sets its limits and `throttle_max` ([The supply](#the-supply)), then sends zero throttle for `arm_ms`, armed if the ESC answered in the last 500 ms, and the spin direction, the ESC's own unless `reversed` ([Steps](#steps), 1. Arm); stops sending frames, and the ESC disarms | `ok arm direction=<normal\|reversed>`; `ok disarm`; `syntax`; `esc_silent`, `not_calibrated`, `supply`, `inspection_needed`, `busy` (a restart waits) |
| `speed rpm=<target>` **USB** | the speed loop's target, through the ramps, from rest after the [spin-up](#states); 0 sets the throttle to zero at once, and the motor coasts, still armed | `ok speed rpm=<target>`; `no_pole_pairs`, `no_speed_cap`, `above_speed_cap`, `not_armed`, `stopped`, `no_lowest_steady` (a target above zero, config.json's `motor.lowest_steady_rpm` not set) |
| `throttle value=<n>` **USB** | open-loop throttle, 0 to `throttle_manual_max` DShot steps, for bring-up; the loop is off until the next `speed` | `ok throttle value=<n>`; `bad_argument`, `not_armed`, `stopped` |
| `zero duration_ms=<ms>`, `average duration_ms=<ms>` **USB** | averages the cell over 100-60,000 ms, the motor still and the ESC disarmed; `zero` keeps the mean as the zero, as the board does at boot | an `average` line, then `ok zero` or `ok average`; `armed`, `bad_argument` (the duration outside 100-60,000 ms), `busy` (a zero or an average runs, a recording runs or its files are being written, a report is being written, a download from the card runs, the card still mounting, config.json being read, or a restart waits), `hx711_late` (no cell sample in the window, its `average` line with `mean=-`: a zero leaves the zero as it was) |
| `record id=<n> duration_ms=<ms>` **USB** | records the kept microphones and the vibration sensor for 100-30,000 ms into `manual/<id>_<position>.wav` and `manual/<id>_vibration.wav`; the id 1-65,535 | `ok record id=<n>`, then `recorded` and `saved` lines; `exists`, `busy` (a recording runs or its files are being written, a listen runs, a zero or an average runs, a report is being written, config.json is being read or written, which may change the buses and the axes in use, a download from the card runs, the card is still mounting, or a restart waits), `no_card`, `card_full`, `bad_argument` (the id or duration out of range, no microphone kept, a kept microphone's bus not running), `no_memory` (no PSRAM for recordings) |
| `trip rule=<rule>` **USB** | in a dwell, for bring-up: fires a rule of the watch with every consequence, the inspection it asks for included ([bringup.md](bringup.md#the-watch)), carried out at the next pass | `ok trip`, then the `stop` line at the next pass; `not_armed` (no experiment, or not in a dwell with the watch armed), `busy` (the experiment's folder still being made or read, or the last command's orders still being carried out) |
| `wifi set name=<name> passphrase=<text> channel=<n> power_dbm=<n> address=<address>`, any of them; `wifi status`; `restart` | keeps the network's settings for the next restart ([Transport](#transport)); the settings in use, and whether a restart is pending; closes the files and restarts the board, once a recording or its files' writing has ended and the card's queued work is done | `ok wifi set name=<name> channel=<n> power_dbm=<n> address=<address>`, the passphrase never shown or logged; `ok wifi status name=<name> channel=<n> power_dbm=<n> address=<address> restart_pending=<yes\|no>`, and while a restart is pending the settings kept for it, `kept_name= kept_channel= kept_power_dbm= kept_address= passphrase_changes=<yes\|no>`; `ok restart`, then a `boot` line; `bad_argument`, `armed`, `experiment_running` |
| `wifi scan [from=<n>] [to=<n>] [duration_s=<n>]` | listens on channels `from` to `to` (1-11, all by default) for `duration_s` in all (2-60 s, 11 by default), at most 1.5 s on each, back on its own channel between them, and names the quietest: the load is the power of every network heard, weighed by how far its signal reaches into the channel (the OFDM mask: 2, 6, 20 and 28 dB down at 1 to 4 channels). It hears only networks that beacon, never ESP-NOW or Bluetooth: keep a channel they use out of the range. Answered when the scan ends; browsers are not lost for its silence | an `item channel channel=<n> networks=<n> strongest_dbm=<x\|-> load_dbm=<x\|->` line each, then `ok wifi scan quietest=<n> current=<n> networks=<n> duration_ms=<n>`; `armed`, `refused`, `bad_argument` |
| `wifi defaults` **USB**; `wifi on` **USB**; `wifi off` **USB** | the default settings, for the next restart; the Wi-Fi on, or off, kept across restarts until `wifi on`, the stand then on USB alone | `ok wifi defaults`; `ok wifi on`; `ok wifi off`; `armed`, as each writes the board's flash, which would hold up the frames to the ESC |
| `stop` | always, in an experiment too: [a stop](#a-stop) | a `stop` line, then `ok stop` |
| `hello`; `heartbeat`; `time unix_ms=<n> utc_offset_min=<n>` | greets a client and sends it a `card` line; keeps the console live; the wall time and the minutes east of UTC (JavaScript's `getTimezoneOffset()`, sign turned), sent by a page and the Python tool on connecting: the first after boot sets the clock, later ones move it only between experiments | `ok hello protocol=<n> firmware=<version> time_us=<n>`; none; `ok time time_us=<n>` |
| `status`; `show telemetry=on\|off status=on\|off` | sends a `status` line; sets which lines this client receives | `ok status`; `ok show telemetry=<on\|off> status=<on\|off>` |
| `get <name>`; `set <name>=<value> ...`; `save` | a [parameter](#parameters) or a reading; sets parameters; writes the kept ones into the device's config.json | `ok get <name>=<value>`; `ok set <name>=<value> ...`, then each calibration value a change of `cell_rating_g` cleared; `ok save`; `bad_argument`, `armed` (one that changes only while disarmed), `experiment_running`, `no_card`, `busy` (save: the card's config.json not read yet since its mount, so a save would write the defaults over it; a recording or a listen runs; a report is being written; the card still mounting; a restart waits), `card_error` (save: the file not written) |
| `clients`; `help` | lists the live clients; lists the commands | `item client name=<name> address=<address> connected_s=<n> longest_gap_ms=<n>`; `item command text=<the command and its arguments>` |
| `memory [command=get]`; `memory command=reset`; `memory command=tasks` | the heap, every number read before the first line goes out, each region's blocks walked once under its own lock, its interrupts off while it is walked, measured on the board at 2 µs for the TCM, about 10 µs for the LP RAM and 150-190 µs for the L2MEM's largest region through a dry run, which each region's `walk_us` measures, from before its lock is asked for to after it is given back, so that a thread that runs before the lock is taken counts too: 1.8 ms once, in a run's silence, the microphones' threads running: for internal RAM (`internal`, what `malloc` takes from: the L2MEM, and the LP RAM and the TCM, which no DMA reaches), the RAM the DMA reaches (`dma`, the L2MEM alone) and PSRAM, the free bytes, the largest block one allocation can have and the least free, summed over the regions that answer as ESP-IDF sums them, the largest block the largest of any one, so that a summed least can be less than was ever free at one moment, each region's least coming at its own; then each region alone, named by the P4's address map (`l2mem`, `lp_ram`, `tcm`, `psram`), its first address as the boot log prints it, its size, its own three, its least exact, and its walk's time; then the blocks FatFs took from PSRAM since boot while the card's thread made a folder or wrote a file, the largest of them, 32 KB for clearing a folder's new cluster, and those PSRAM could not give, which went to internal RAM; then the length of the download thread's chunk, 0 while it holds none, the one block of the L2MEM it keeps for good, which takes the longest piece the heap gives, up to 64 KB, at its start and again at each download: RAM freed in the L2MEM may show there first, as a longer chunk, rather than as free bytes. The least counts from boot, or from the last `memory command=reset`, which sets every region's to its free bytes now, the status line's `internal_min_kb` and health.csv's with it; not in an experiment. `command=tasks`: every FreeRTOS task, its name, the core it runs on (`0`, `1`, or `any` for one that may run on either, which none should: a task made for no core is made for core 0), its own priority and the least its stack has had free since it started, in bytes, then how many tasks there are on each core and how long FreeRTOS's listing took, which holds both cores' scheduling with the asking core's interrupts off while it scans each stack from its end: a millisecond or so, estimated; not while the ESC is armed or a recording runs, not in an experiment | `item memory caps=<internal\|dma\|psram> regions=<n> free_bytes=<n> largest_bytes=<n> least_bytes=<n>` each, `item memory region=<l2mem\|lp_ram\|tcm\|psram> start=0x<hex> size_bytes=<n> free_bytes=<n> largest_bytes=<n> least_bytes=<n> walk_us=<n>` each, `item memory scratch=fatfs psram_blocks=<n> largest_bytes=<n> internal_blocks=<n>`, `item memory chunk=download bytes=<n>`, then `ok memory regions=<n> least_since_us=<n> walk_us=<n> longest_walk_us=<n>`: the moment the least counts from, 0 for boot, and the walks' time, all of them and the longest one region's; `ok memory command=reset least_since_us=<n>`; `item memory task=<name> core=<0\|1\|any> priority=<n> stack_least_bytes=<n>` each, then `ok memory command=tasks tasks=<n> core0=<n> core1=<n> any=<n> walk_us=<n>`; `syntax`, `failed` (ESP-IDF did not reset the marks; or its list of heap regions did not read as the firmware was built to read it, a region's heap outside the region, and nothing else is printed; or FreeRTOS's list of the tasks did not fit its room), `armed` (`command=tasks` while armed), `busy` (`command=tasks` while a recording runs or its files are written), `experiment_running` (`command=reset` or `command=tasks` in an experiment) |
| `parameters [name=<name>]` | lists every [parameter](#parameters), for the device page: its value, its default, whether config.json keeps it, whether it changes only while disarmed, whether `set` takes it and the range it takes; with a name, that one alone and what it does, the device page's help behind its "?", asked one at a time as the whole list with every help would fill a client's 8 KB queue | an `item parameter name=<name> value=<v> default=<v> kept=<yes\|no> disarmed=<yes\|no> settable=<yes\|no> range=<text>` line each, with ` text=<what it does>` last for the one named, then `ok parameters count=<n>`; `bad_argument` |
| `config`; `config set name=<name> text=<value>` | lists config.json's own members, for the device page's config.json panel: every member [config.json](#configjson)'s table names, by its dotted name, its path in the file, with its value as the board's copy of the file holds it, its kind, its range and its help, the words behind the panel's "?", which go in the list, as the whole of it stays well under a client's 8 KB queue; from that copy, so it answers with no card and in an experiment too; sets one, the value everything after `text=`, spaces and all, `-` clearing it to `null`: checked against the member's kind and range, then config.json read again, the member put at its path, the objects it lies in made where missing and every other member kept in the file's order, the file written whole as `save` writes it, and the board's copy changed before the reply, so that the members the board reads take it at once | an `item member name=<name> value=<v\|-> kind=<kind> range=<r\|-> text=<what it holds>` line each, then `ok config count=<n>`: `value` as the file holds it, a list's numbers separated by commas, each space in a text written `%20` and each `%` `%25`, `-` for none; `kind` `whole`, `number`, `date`, `yes_no`, `text`, `word`, `axes` or `list`; `range` a number's or a list's numbers' `<lowest>-<highest>`, `YYYY-MM-DD`, `yes\|no`, a text's or a word's most characters, or `-` for none; `ok config set name=<name> value=<v\|->`, the value as the file now holds it, written as in the list; `syntax`, `bad_argument` (an unknown name, with the table's first names; a value outside its member's form or range, in words that give them), `experiment_running`, `busy` (as `save`: a recording, a zero, an average, a listen or a report runs, the card still mounting or its config.json not read since, or a restart waits), `no_card`, `refused` (a file that is not JSON, which `save` replaces, keeping it as config.json.bad; a path through a value that is not an object; a file that would pass the 16 KB a config.json may have), `card_error` (the file not read or not written) |
| `probe [part]` | each part's self-test, or the one named: `ina226`, `bmp280`, `sht45` (each identified, still set as the board set it, and read once), `aht20` (answering, its calibration loaded, sent its initialisation first if not, and one measurement read 80 ms on with a good CRC and a temperature from -10 to 60 °C, the bus's other work going on meanwhile), `esc` (the last second's replies), `esc_telemetry` (a packet within the last second while frames ask for them), `display` (its power mode read back over its SDO, at most a second old), `card` (mounted, answering, and a 512-byte file written and read back, from internal RAM, then again from the LP RAM and from the TCM, the memories malloc() reaches that the card's DMA does not, which the SD driver must have copied through its own buffer, each way; not checked while a recording runs) and `microphone_top`, `microphone_plane`, `microphone_bottom` (samples arriving and varying over the latest whole second, but not as a slot read one SCK early gives them, never negative and some in the top quarter of the range -- one sign alone is no fault, as an INMP441's output wanders far from zero for seconds after its clock starts --, nor as one read one SCK late does, none of them odd, its bus's clock and lost frames; a stopped bus runs for 2.3 s first, so that its rate is measured too, and its answer comes then) | an `item probe part=<part> problem=yes [<reading>] text=<words>` line for each part with a problem, and an `item probe part=<part> problem=no <reading> text=well` line for each well part whose self-test took a reading, nothing for another well part, then `ok probe problems=<n>`: the reading as fields, the BMP280's `pressure_pa` and its own `temperature_c`, the SHT45's own `temperature_c` and `humidity_percent`, before any offset, the AHT20's `temperature_c` and `humidity_percent`, also beside a problem its self-test found in it, an AHT20 too warm among them; a client that counted the items as problems reads `problem=`; `bad_argument`, `busy` (a probe or a listen runs) |
| `sensor command=list\|get\|probe [name=<part>]` | **every part's readings side by side**, from what the board's threads published, never asking a bus but for one AHT20 measurement; the parts, in this order: `ina226`, `bmp280`, `sht45`, `aht20`, `hx711`, `sdp810`, `qmi8658c`, `microphone_top`, `microphone_plane`, `microphone_bottom`, `esc`, `chip` (the P4's own temperature sensor) and `supply` (the INA226's last second). `list`: each part's bus (`internal`, `tower`, `gpio`, `i2s<n>`, `dshot`, `-`), its address, whether it has been found since boot (`-` for a microphone while its bus is stopped, as the bus's verdict goes with it), its state -- `running`, read continuously and well; `idle`, there and not read now: the AHT20 between reads outside an experiment, `running` at 0.5 Hz in one, a microphone whose bus is stopped, the ESC with no frames going; `absent`, never found since boot, the chip's sensor among them when its driver did not start; `failed`, found or started and not answering or not as it should -- the AHT20 too when its frame fails its self-test, its reading shown beside the words, in an experiment the run's last one that passed -- the last error's words in `text` -- the age of its last reading and how often the board reads it while it runs, `-` for a part that is not running. `get`: its readings, each field's unit in its name ([The `sensor` command's readings](#the-sensor-commands-readings)). `probe`: `probe [part]`'s self-test, its parts `probe`'s. A microphone's bus is never started for `sensor`: its level shows while something else runs it. **The AHT20**, which nothing reads continuously outside an experiment, is measured once for a `get` that asks for it, 80 ms on the bus's thread, answered then; not again within 2 s of its last reading, as its datasheet advises against its own warming; and never for `get` while an experiment runs, which measures it every 2 s itself, so that a `get` in one gives the run's last reading, nor while a recording, a zero, an average or a listen runs outside one, the rule that keeps windows clean ([Audio](#audio)): a `get` of every part then gives its last reading, with why it was not read again, and a read asked just before one of them begins is not begun, or its result is left unread in the part, so no transfer of `get`'s to the AHT20 lands inside one | `item sensor name=<part> bus=<bus> address=<0xhh\|-> found=<yes\|no\|-> state=<running\|idle\|absent\|failed> age_ms=<n\|-> rate_hz=<x\|-> text=<why, then what the part gives>` lines, then `ok sensor command=list count=<n>`; `item sensor name=<part> state=<state> age_ms=<n\|-> <field>=<value> ... [text=<words>]` lines, then `ok sensor command=get count=<n>`; for `probe`, `probe`'s `item probe` lines, then `ok sensor command=probe problems=<n>`; `syntax` (no `command=`, a word that is not `key=value`, another key, or one given twice, each naming what it takes), `bad_argument` (another command than the three, or a part `list` and `get` do not know, naming them; for `probe`, a part `probe` does not know), `busy` (`get name=aht20` while the AHT20 may not be read outside an experiment, with why; for `probe`, as `probe`), `experiment_running` (`probe`) |
| `listen` | the room's noise now, as the silences measure it ([Steps](#steps), 6): each kept microphone's bus runs, a stopped one started, for 2.5 s, with no screen update, card work or download beside it, and each microphone's A-weighted level less its offset (`calibration.microphone_offsets_db`, [config.json](#configjson), 0 dB where none is set) is the energy mean of its newest 40 levels of 50 ms, 2 s, all past the bus's first 150 ms (the INMP441's zeros and the filter's settling). The answer is kept, and an experiment started within 15 minutes records it in config.json's `room_noise` | `ok listen sound_top_dba=<x\|-> sound_plane_dba=<x\|-> sound_bottom_dba=<x\|->` 2.5 s later, in dB(A) to 0.1, `-` for a position not kept, a bus not running, a microphone not live (`probe` says why), a bus not yet 2.15 s past its start or a block of zeros in the 2 s; `syntax` (an argument given), `bad_argument` (no microphone kept), `busy` (a listen or a probe runs), `armed` (a listen hears the room with the motor still and the ESC disarmed, as the silences do), `busy` (a recording runs or its files are being written, a restart waits, a report is being written, or a download from the card runs), in that order |
| `scan` | every address from 0x08 to 0x77 on the internal I2C bus that acknowledges, for bring-up | an `item device address=0x<hh> part=<the part expected there, or ->` line each, the parts expected `aht20` at 0x38, `ina226` at 0x40, `sht45` at 0x44 and `bmp280` at 0x76 and at 0x77, then `ok scan devices=<n>`; `busy` |
| `screen test` | colour bars on the display for 5 s, red, green, blue, white and black from the left: swapped red and blue are the colour order, white shown black an inversion | `ok screen test`; `syntax` |
| `experiment list`; `file list folder=<path>` | lists the experiments, a folder of `experiments/` each, oldest first, from its config.json: `-` for a value the file does not give, and for every value from it but the id of a folder without a config.json that reads; `report` whether results.json is in its folder, whatever its config.json; lists a folder | `item experiment id=<id> kind=<kind> state=<state> name=<name> propeller=<id\|-> base=<id\|-> dry_run=<yes\|no> report=<yes\|no>` lines, then `ok experiment list count=<n>`, 0 on a card without `experiments/`; `item file path=<path> bytes=<n>`; `no_card`, `busy`, `card_error` |
| `experiment new kind=propeller\|baseline`; `experiment set <field>=<value> ...` | a draft of an experiment's config.json, from the device's and the last setup: the board's one draft, the same for every client, kept until a restart; sets the draft's sweep (`start_rpm`, `top_rpm`, `step_up_rpm`, `step_down_rpm`, `down_offset_rpm`, `dwell_s`, `sweeps`, `top_turn_zero=yes\|no`, yes unless set: no runs from the up leg straight into the down leg, with no zero at the turn, [Steps](#steps), 4), `base` (an experiment's id, or `-` for none: a set that names one reads its conditions from its config.json on the card's thread for the check, the same id again included, and is answered before the read ends, the read given up if that thread has not answered in 10 s, as for `copy_points=yes`, and the check then warning `base_unread`; [The base](#the-base)), `copy_points=yes` (the base's five point numbers into the draft, read from its config.json, its conditions in the same read), `kind=propeller\|baseline` (what is on the shaft: a change clears the propeller's fields, and a name still the old kind's word takes the new one's), `direction=normal\|reversed` (the motor's spin: the ESC's own, counter-clockwise seen from above, or clockwise; [Steps](#steps), 1. Arm), `name` (1-40 letters, digits, `-`, `_`), `room_temperature_c`, `description`, the propeller's `propeller`, `diameter_mm`, `blades`, `mass_g` (from a scale, optional), `material`, `layer_strength_mpa`, `density_g_cm3`, the vibration's watch and ceiling for this experiment, `watch_vibration_percent` (0-1,000 %), `watch_vibration_floor_g` (0-16 g) and `vibration_limit_g` (0-16 g; 0 turns either rule off), a new draft's from the kept parameters of those names as its dwell is from `dwell_s` ([The watch](#the-watch), [Limits](#limits)), and `dry_run=yes\|no` (yes: a simulated run, the motor never turns and its speed is simulated), all or none, as `set` is; `-` clears a field that may be empty | `ok experiment new`; `ok experiment set <field>=<value> ...`, each field as the draft now holds it, in the order given, then the five numbers and `points_from` that `copy_points=yes` brought, the description last; `experiment_running`, `bad_argument`, `no_draft`, and for `base=<id>` or `copy_points=yes`, `no_card` or `busy` (the card busy, or, for `copy_points=yes`, its thread silent for 10 s) |
| `experiment draft`; `experiment state` | the draft, for a page that joins mid-setup; the running or last experiment, for a page that joins late | `ok experiment draft kind=<kind> <field>=<value> ... points_from=<id\|-> description=<words\|->`, every field `set` takes but `copy_points`, the description last, each value as `set` takes it back; `ok experiment state id=<id\|-> state=<idle\|running\|waiting\|done\|ended\|interrupted> phase=<phase\|-> kind=<kind\|-> name=<name\|-> dry_run=<yes\|no\|-> stop_reason=<reason\|-> stop_value=<value\|-> text=<words\|->`, `phase` as the status line's while it runs, the last stop's reason and value as its `stop` line gave them (`not_armed` or `speed_refused` and the motor's answer for an order the motor refused in the run), `text` the stop's banner while it waits, and once it is over what ended it or what the boot's recovery did; `no_draft` |
| `experiment check`; `experiment start` | checks the draft ([Points](#points)), and gives the setup page's limits: the supply's unloaded top speed; the propeller's strength limit, rounded down; the unloaded speed the throttle ceiling allows, `speed_cap_rpm` (the top × 1.03) × `throttle_margin`; the thrusts at which the range rule and the force stop act, `range_percent` and `force_limit_percent` of `cell_rating_g`, each plus `moving_mass_g` lifting, and below zero, less it and the weighed propeller, pushing; checks it again, with the same `check` lines, then holds the card, writes the running marker, then the folder, README.txt, config.json and the CSV files' headers, and starts it | a `check level=<refusal\|warning\|note> code=<code> text=<words>` line per finding, refusals first (with real runs off, a note `silence_only` for an experiment that is not a dry run; while the base's conditions are still being read, a note `base_reading`), then, for `experiment check` with a base whose conditions were read, an `item condition code=<code> today=<value> base=<value>` line for each condition either side knows, in the Warned row's order, `code` the warning it gives when the two differ, each value as the check compares it, `-` for a side not known -- the dates `YYYY-MM-DD` at the stand's clock's offset, the room in °C, the supply at rest in mV, a text with each space as `%20` and each `%` as `%25` -- then `ok experiment check refusals=<n> warnings=<n> up_points=<n> down_points=<n> minutes=<n> card_mb=<n> weighed_mass_g=<x> supply_top_rpm=<n> strength_limit_rpm=<n> ceiling_rpm=<n> range_thrust_g=<x> force_thrust_g=<x> range_push_g=<x> force_push_g=<x>`, `-` for a value not known; `ok experiment start id=<id>` once the folder is on the card; `no_draft`, `refused` (also for a folder of that id on the card already, two experiments of one name started in one minute, or a marker an earlier experiment left), `no_clock`, `no_card`, `card_full`, `experiment_running`, `armed` (the silence needs the ESC unarmed), `busy` (a recording, a zero, a listen or a download holds the card, a report is being written, the card still mounting or its config.json being read or written, the base's conditions still being read, or its thread too busy to make the folder in 10 s), `card_error` (the folder not made) |
| `experiment points [from=<n>]` | the running or last experiment's dwells since this boot's Start or Retry by id, as their `dwell` lines, from the n-th, counted from 0 in the order they came (0 by default), at most 40, so that a page that joined late asks again from where it got to | the `dwell` lines, to the asking client alone, then `ok experiment points count=<n>`, the lines in this answer, 0 past the last; `syntax`, `bad_argument` |
| `experiment retry [id=<id>] [inspected=yes]`; `experiment end`; `experiment note text=<text>` | after a stop, the sweep again from its start, or with an id an interrupted experiment from its interrupted sweep, or its silence after ([After a stop or a reset](#after-a-stop-or-a-reset)), each carried out at the next pass; ends the experiment at once (`ended`), from waiting or while it runs, then a client's stop first and the motor disarmed once it has coasted to 0, or, after a card that failed at speed, while its motor still comes down to the start ([A stop](#a-stop)), that client's stop alone; an operator's note in events.csv, also into the last experiment's once it is over, but not one a reset interrupted, its times another boot's | `ok experiment retry`; `ok experiment end`; `ok experiment note`; `inspection_needed` (a stop or the motor asks for the inspection, and `inspected=yes` was not given); for Retry, `refused` (none waits, or the experiment is over, not `interrupted`, another's marker is on the card, or, for Retry by id of an experiment that kept a voltage, the supply holds no voltage steadily, or one more than 10 % from it, or, for Retry by id, the buses, offsets, axes or room sensors' temperature offsets the board records with differ from those the experiment's config.json says it ran with, each named with both values), `busy` (the stopped recording still being saved; for Retry by id also a recording, a zero, an average, a listen or a download holding the card, a report being written, the card still mounting or its config.json being read or written, or a restart waiting; or the card's thread busy), `experiment_running` (Retry by id while another runs or waits), `armed`, `no_clock` (Retry by id: what it writes is dated by this boot's clock), `no_card`, `not_found`, `card_error`; for End, `refused` (none runs or waits) and `busy`; for a note, `refused` (none to note), `busy` (its folder still being made or read, or the card busy as for Start), `no_card` and `card_error` |
| `file get path=<path>`; `file delete path=<path>` | reads a file back, for the Python tool, not in an experiment, a tick's pause after each line, and on USB each line waiting for the host to take it rather than losing a byte; deletes a file or a folder, never the running experiment | `file_data index=<n> data=<base64>` lines of 3,072 bytes each, `file_end bytes=<n> crc32=<hex>`, then `ok file get`; `ok file delete`; `not_found`, `experiment_running`, `refused`, `no_card`, `busy` (a recording, a zero, an average, a listen or a report runs, the card still mounting, a restart waits; for a delete, a download runs; for a get, no 3 KB of internal RAM in one piece for its buffer, `no 3 KB of internal RAM in one piece for the file's buffer: <m> KB of internal RAM free, <d> KB of it DMA-capable, <k> KB in one piece; try again later`, its buffer the RAM the DMA reaches when there is a piece of it, and any internal RAM otherwise, a slower read), `stalled` (the USB host took nothing of a line for 500 ms: the file stops there, a line perhaps cut, and the next line the host gets starts with a line end of its own; this answer is itself lost when the host still takes nothing as it is written, and the Python tool then fails the get for want of a reply) |
| `card status`; `card test size_mb=<n>`; `card eject`; `card mount` | the card's state; writes and reads back n MB, rounded up to whole 32 KB, in 32 KB pieces, or in the longest of 16, 8 and 4 KB when the internal RAM the DMA reaches has no 32 KB in one piece for the test's buffer, not while armed; closes the files and unmounts the card, not in an experiment; mounts it again | `ok card status mounted=<yes\|no> total_mb=<n> free_mb=<n>`; `ok card test size_mb=<n> piece_kb=<32\|16\|8\|4> write_mb_per_s=<x> longest_write_ms=<n> read_mb_per_s=<x>`, `longest_write_ms` the longest piece's write, or the file's sync if that took longer; `ok card eject`; `ok card mount`; `card_error`, `busy` (not while a recording, a listen or a report runs, the card still mounting, or a restart waits; a mount reads config.json again before any `save`; for a test, no 4 KB of the internal RAM the DMA reaches in one piece for its buffer, `no 4 KB of DMA-capable internal RAM in one piece for the test's buffer: <m> KB of internal RAM free, <d> KB of it DMA-capable, <k> KB in one piece; try again later`, the card not touched) |
| `report id=<id>` | writes an experiment's results.json again, the run's summary and every dwell ([The report](#the-report)), from its points.csv, config.json and events.csv and the size of its folder, and from no base: a base is the analyzer's; never in an experiment; on the card's thread, the card held against downloads while it writes, then the `event kind=report` a run's end says, to every client and into no events.csv, as a report made again belongs to no run | `ok report id=<id> duration_ms=<n>` once written; `syntax` (anything but `id=`, a `base=` among it); `bad_argument` (an id that is not an experiment's); `busy` (a recording, a zero, an average, a listen or another report runs, a download from the card runs, the card still mounting, a restart waits, or less internal RAM free than a report may take, 48 KB, or of the RAM the DMA reaches less than 15 KB, or no piece of 5 KB, room for the report's three 4 KB buffers, which the job too answers `busy` for when it can no longer have one, `no 4 KB of DMA-capable internal RAM in one piece for the report's buffers`); `no_card`; `not_found` (no such experiment on the card, or no points.csv in it: nothing written); `refused` (its points.csv has a header the report cannot read, `points.csv lacks the column kind`); `card_error` (the card refused a read or a write, the file named); `experiment_running` |

### The `sensor` command's readings

Each part's `get` line, `item sensor name=<part> state=<state> age_ms=<n|-> ...`, its `age_ms` the
milliseconds since the reading, `-` for none, and a field of its own `_age_ms` for a reading of
another age; `-` for a value not read; a `text` last where there is something to say: why a part
is idle or failed, why the AHT20 was not read now. A value with a space would carry it as `%20`, a
percent sign as `%25`, as `config`'s `item member` values do. A whole `get` stays under 4 KB, half the 8 KB
past which a browser's status lines are dropped, and a whole `list` under 6 KB, every field and note
at its longest (crates/firmware_host's tests).

| Part | Its fields |
|---|---|
| `ina226` | `bus_mv` and `current_ma`: its newest result, one every 67.7 ms, the current through `shunt_milliohm` |
| `bmp280` | `pressure_pa` as read, `calibration.room_pressure_offset_pa` the analyzer's; `temperature_c`, its own, its die's among the electronics, which its pressure's compensation keeps; `offset_c`, `calibration.bmp280_temperature_offset_c` in use; `room_temperature_c`, the two summed, the room's temperature while the SHT45 does not answer; `room`, `yes` while it is the room's, else `no` |
| `sht45` | `temperature_c` and `humidity_percent`, its own, as it measured them beside the electronics; `offset_c`, `calibration.room_temperature_offset_c` in use; `room_temperature_c` and `room_humidity_percent`, its own made the room's ([config.json](#configjson), the `calibration` row), the room's which the experiments take while it answers; `room`, `yes` while they are the room's, else `no` |
| `aht20` | `temperature_c` and `humidity_percent`: its last reading, a `get`'s, a probe's or, in an experiment, the run's; `offset_c`, `calibration.aht20_temperature_offset_c` in use; `room_temperature_c` and `room_humidity_percent`, its reading made the room's with it, worked again at once when the offset changes, never the room's, so no `room` |
| `hx711` | `raw_counts`, its newest count; once calibrated, `load_g`, the cell's load from its empty reading, (count − `empty_counts`) ÷ `counts_per_gram`, and `thrust_g`, from the zero, as the force stop reads it |
| `sdp810` | `pressure_pa`, the last telemetry line's `wake_pa`, before the zero line; `temperature_c`, its own, read at its stream's start, and `temperature_age_ms` |
| `qmi8658c` | `x_g`, `y_g` and `z_g`, each axis's mean over the last telemetry line's period in the stand's axes (`stand.vibration_axes`), about +1 g on z with the stand level, as an accelerometer reads gravity's reaction; `vibration_mg`, the line's; then its bus's times over the last 10 s, each a mean in µs: `poll_us` and `burst_us`, a poll's and a burst's call to return, 104 µs and 221 µs of them on the bus, and `gap_us`, the tower's thread's own time from a transfer's return to the next one's call: `poll_us` less 104, plus `gap_us`, is about the bus's idle time between two transfers, which must stay under about 62 µs at 1,793.6 samples/s for none to be dropped ([Analysis](#analysis)); then `critical_section_ns`, what one FreeRTOS critical section, entered and left, cost on the tower's core, and `interrupt_mask_ns`, the interrupt threshold raised and restored alone, all of one on one core but its nesting count, both measured once as the tower's thread starts, `-` before; its own temperature is not read, as its bus carries only its samples |
| `microphone_top`, `microphone_plane`, `microphone_bottom` | `level_dba`, the A-weighted level over the last 0.5 s less its offset, the status line's, while its bus runs and the microphone hears |
| `esc` | `electrical_rpm`, its latest good reply's, and `rpm`, the motor's with `pole_pairs` set, both while good replies keep coming, `-` once the latest is over 100 ms old, as the motor's rules take a speed, so that a disarmed ESC's last spin never shows as its speed, the reply's age still in `age_ms`; `temperature_c`, its latest telemetry packet's, and `temperature_age_ms`; the packet's voltage and current left out, meaningless on this ESC ([The ESC's speed and packet](#the-escs-speed-and-packet)), which `get esc_voltage_mv` and `get esc_current_ma` give as sent |
| `chip` | `temperature_c`, the board's health's `chip_c` ([The board's health](#the-boards-health)); `absent` when its sensor's driver did not start at boot |
| `supply` | `supply_mv` and `lowest_mv`, the mean and the lowest of the INA226's results of the last second; `setting_v`, the PD setting matched at rest; `rest_mv`, the voltage held at rest ([The supply](#the-supply)) |

**Nothing a run's timing can feel.** `list` and `get` are answered on the main loop from copies the
threads publish, each lock held for a copy of a few numbers, as the status line takes its own, with
no bus transfer, card work or screen update; the telemetry line keeps its tower values for them, a
copy of five numbers a line, and the means of the vibration's axes it adds, three divisions. A
browser's lines go to its queue, which the main loop never waits on; the USB console's are written
as every reply's are, the main loop waiting for the host as long as `help` or `config` makes it
wait. The one bus transfer, the AHT20's measurement, runs on the internal bus's own thread, under
the main loop's priority, between its other reads, as a probe's does: never begun for `get` while
an experiment runs or a recording, a zero, an average or a listen does, and a measurement under way
when one begins is left unread in the part, which the main loop tells the bus's thread after every
command and every pass, so that no transfer of `get`'s to the AHT20 lands inside one; an
experiment's own, every 2 s, is the run's ([Analysis](#analysis), the room's air). The device page's Sensors panel
asks nothing while an experiment runs or waits; the board says `done` or `ended` as soon as the
run's steps are over, while the motor may still coast and before the report is written and the
folder closed, so the panel's asks in those seconds can still be `command` and `reply` rows of
that run's events.csv, which its summary of stops and warnings passes over.

### Parameters

Kept ones load from [config.json](#configjson) at boot and `save` writes them; an experiment runs
with the values it started with; those marked *disarmed* change only while the ESC is disarmed.

| Name | Default | Meaning | Kept |
|---|---|---|---|
| `pole_pairs`, `shunt_milliohm` | none, 10 | RPM = electrical RPM ÷ `pole_pairs`, `speed` refused until it is set ([bringup.md](bringup.md#the-pole-count)); the INA226's shunt in mΩ, R010 on the module ([pinmap.md](pinmap.md#the-ina226)); disarmed | yes |
| `speed_cap_rpm`, `throttle_max`, `throttle_margin`, `throttle_manual_max` | 0, 1999, 1.2, 200 | the speed cap: a higher target refused (`above_speed_cap`), 105 % of it for 100 ms a stop, an experiment's set to its top × 1.03 at its arming and put back at its disarming; the throttle ceiling, the loop's highest throttle, set at arm and from each INA226 result, never by `set` ([The supply](#the-supply)); its margin for the load's I × R drop; `throttle`'s limit, 10 %; `speed_cap_rpm` and `throttle_margin` disarmed | `throttle_margin` |
| `feed_forward`, `kp`, `ki` | at arm, 0.05, 0.5 | the loop's throttle per RPM, set at every arm to 1999 ÷ (kv × V), and the [spin-up](#states)'s first throttle its product with the lower of `motor.lowest_steady_rpm` and the target; its gains ([bringup.md](bringup.md#the-speed-loop)), `ki` held while the throttle is at a limit or the ESC reports zero speed | `kp`, `ki` |
| `ramp_up_rpm_per_s`, `ramp_down_rpm_per_s`, `arm_ms`, `dshot_rate`, `dshot_frames_per_s` | 2000, 1000, 1500, 600, 1000 | the ramps, gently down so that no braking energy reaches the charger, between points and at each leg's end, which comes down to the start at `ramp_down_rpm_per_s` before its zero throttle ([Steps](#steps), 4); 10-100,000 RPM/s; ms of zero throttle before the ESC counts as armed; DShot300 or DShot600; frames per second, 500-4,000; the last three disarmed | yes |
| `cell_rating_g`, `counts_per_gram`, `empty_counts`, `moving_mass_g` | 100, none, none, none | the cell's rated load in g, the base of the range rule's and the force stop's percentages, a change clearing the calibration, as a new cell needs one; counts per gram of downward load, signed; the cell's reading with nothing on its free end; the motor assembly's mass in g, as the cell weighs it; the last three set by the [calibration](bringup.md#calibrating-the-load-cell), `arm` refused until then (`not_calibrated`); disarmed | yes |
| `range_percent`, `force_limit_percent`, `power_soft_percent`, `power_hard_limit_w` | 90, 110, 75, 40 | % of `cell_rating_g` for [the range rule](#the-range-rule) and the force stop; % of the charger's power for the soft limit, at most 90 % of the hard limit; the hard limit in W, the motor's maximum ([Limits](#limits)) | yes |
| `supply_max_mv`, `supply_min_mv`, `current_max_ma` | 10000, 7000, 2800 | set at every arm from the voltage at rest ([The supply](#the-supply)); `supply_min_mv` only shown, never set by hand | no |
| `heartbeat_usb_ms`, `heartbeat_wifi_ms`, `telemetry_period_ms`, `status_period_ms` | 1000, 3000, 50, 500 | the console's [liveness](#transport), and a browser's, 1,000-3,000, set at bring-up to three times the longest pong gap ([bringup.md](bringup.md#the-first-baseline)); the telemetry line's period, 10-50 ms, so that no sample is overwritten unprinted; the status line's, 100-10,000 ms, or 0 for only on `status` | yes |
| `kv`, `dwell_s`, `microphones` | 2900, 10, `top,plane,bottom` | RPM per volt, from a baseline ([The base](#the-base)): this firmware does not measure it yet, so it is set with `set`, and `parameters.kv_source` with `config set` ([bringup.md](bringup.md#the-first-baseline)); the dwell in s a new draft starts with, 5 to 30; the positions recorded, not changed during a recording | yes |
| `watch_thrust_percent`, `watch_thrust_floor_g`, `watch_power_percent`, `watch_power_floor_w`, `watch_sound_db`, `watch_sound_ms`, `watch_speed_percent`, `watch_speed_ms` | 15, 0.1, 12, 1, 10, 200, 5, 50: as [the watch](#the-watch) gives | its thresholds; 0 turns a rule off, but `watch_thrust_floor_g` and `watch_power_floor_w`, the thrust rule's floor in g and the power rule's in W, each 0 to 10, which 0 leaves to its percentage alone | yes |
| `watch_vibration_percent`, `watch_vibration_floor_g`, `vibration_limit_g` | 100, 1, 11 | the watch on vibration, % of an axis's median above it, 0 to 1,000, 0 off, and its floor in g, 0 to 16 ([The watch](#the-watch)); the vibration ceiling in g RMS, 0 to 16, 0 off, and 16 never reached, the same as 0 ([Limits](#limits)): the defaults a new experiment's draft starts from, which `experiment set` changes for that experiment alone; outside an experiment, under manual control, `vibration_limit_g` is the ceiling | yes |
| Readings, `get` only | | `supply_mv`; `supply_setting_v`, the setting matched at rest, `-` while none matches; `supply_top_rpm`; `kv_source`, `nominal` or the baseline kv was worked out from, config.json's `parameters.kv_source`, set with `config set` ([bring-up](bringup.md#the-first-baseline)); `weighed_mass_g` ([Using the stand](#using-the-stand)); `room_pressure_pa`, `room_temperature_c`, `room_humidity_percent`, the room's air, the BMP280's pressure as read and the SHT45's temperature and humidity made the room's with `calibration.room_temperature_offset_c`, or while the SHT45 does not answer the BMP280's temperature made the room's with `calibration.bmp280_temperature_offset_c` ([config.json](#configjson)), `-` without its sensor; `room_temperature_from`, the part the room's temperature is from now, `sht45` or `bmp280`, `-` without one, which a firmware before 0.5 refuses as a reading it does not have; `esc_voltage_mv`, `esc_current_ma`, the voltage and current in the ESC's latest telemetry packet as it sent them, which the telemetry line leaves out ([The ESC's speed and packet](#the-escs-speed-and-packet)), `-` before one; `firmware`, `uptime_s`, `reset_reason`, `clock`, `card_free_mb`, `experiment`; `experiment_state`, the sequencer's, as `experiment state` gives it: `idle`, `running`, `waiting` (after a stop), `done`, `ended` (after `experiment end`, a card that failed, the supply moving from its voltage, or its silence with real runs off) or `interrupted` (a reset cut it short) | no |

### States

| State | Frames to the ESC | Motor | Leaves by |
|---|---|---|---|
| `idle` | none | still; the ESC disarmed | `arm`: to `arming`; the state after every reset: the motor never turns without `arm`, then `speed` or `throttle` |
| `arming` | zero throttle | still | after `arm_ms`: to `armed` if the ESC answered, else to `idle` with `esc_silent`; no reply at all 1 s in, the line held low 3 s, which restarts AM32, then the frames again, five tries in all, each said by an `esc_silent` warning |
| `armed` | zero throttle | still or coasting | a target or throttle above zero: to `run`; `disarm`: to `idle`; a stop: to `stopped` |
| `run` | the speed loop's throttle; from rest the spin-up's, zero in its pauses | turning, or being started | `speed rpm=0`: to `armed`; a stop: to `stopped` |
| `stopped` | zero throttle, so that the coast shows in the telemetry; none, the line held low, after `esc_runaway` | coasting, then still | `arm`: to `arming`, answered `inspection_needed` as [After a stop](#after-a-stop-or-a-reset) says; `disarm`: to `idle` |
| any, while the supply reads below the floor ([The supply](#the-supply): the ESC unpowered, the board on USB alone) | none, the line held low, so that no current flows into the ESC's signal pad | still | |

**The spin-up.** The speed loop does not start the motor: from rest its throttle would climb with
the set point's ramp, and a throttle that moves through AM32's open-loop start loses the motor. So a
`speed` above zero from the open loop -- after arming, `speed rpm=0` or `throttle`, and so at each
leg's first point and after a Retry -- with no speed reported, one below config.json's
`motor.lowest_steady_rpm`, or one above `speed_cap_rpm` (a garbled reply), first aims at the lower
of `motor.lowest_steady_rpm` and the target, and starts the motor in **up to three attempts, each
from zero throttle** (after `throttle` the first too, the throttle zero for 0.3 s before it). An
attempt holds one throttle in every pass, the first `feed_forward` × that speed, rounded, at least 1
and at most `throttle_max`: the throttle that turns the unloaded motor at about that speed, 136 at
9.13 V for a 2,900 kv motor whose lowest steady speed is 1,800 RPM. The set point reads 0 meanwhile.
Once the latest reply, read at every pass of the main loop, about once a millisecond, has reported a
speed in the band for 0.1 s -- from half the speed aimed at, but never below 3,000 electrical RPM ÷
`pole_pairs`, about twice the fastest AM32's open-loop start reported on the bench, to twice it --
the loop takes over with no bump: its set point the median of the last five replies, its integral
the throttle held less `feed_forward` × that set point, then the ramp to the target. A reply out of
the band, or a pass with none, starts the 0.1 s again. **An attempt has failed** when the ESC has
given it up -- every reply zero, or none, for 0.25 s, counted from the later of the end of its first
0.25 s and its last sign of turning, replies above zero 5 ms running, so that a single garbled reply
keeps nothing alive -- or when it has held no speed in 2 s and holds none then, a hold under way at
2 s getting its 0.1 s. Then **zero throttle for 0.3 s**, the ESC armed and its frames going on, the
motor coasting, and the next attempt **half the first throttle higher**: 136, 204 and 252 at 9.13 V,
83, 125 and 166 at 15 V; never past 252, the throttle whose DShot value, 299, is the last under the
300 at which AM32's stuck-rotor protection allows a start 10 blind steps instead of 100, and never
past `throttle_max`. Each failure is a `no_rotation` warning: `start attempt 1 of 3 at throttle 136
failed after 0.55 s, its replies zero from 0.30 s on: zero throttle for 0.3 s, then attempt 2 at
204`. **Each attempt starts from zero** because AM32 gives a failed start up, at its idle current,
and tries again only after zero throttle: measured on a 6 g printed propeller, whose start at 136
AM32 gave up after about 0.3 s, which 204 and 252 with no zero between did not revive, and which
started at 200 from rest. A reply above zero keeps an attempt's throttle, since one that moves while
AM32 turns the motor can lose it; a failure judged on zeros takes a risk it cannot see, as AM32
replies zero below 153 RPM even while it turns the rotor. The hand-over then takes the throttle
held, with no bump as before, and **for the next 1,000 zero crosses**, about 28 revolutions of a
motor with 6 pole pairs, counted from the replies' speeds, each at most the set point, **the loop's
throttle stays at 252 or below**, `throttle_limited` while that holds it: AM32 forgets its count of
blind steps after 1,000 zero crosses, or after 100 while its input, the throttle + 47, is under 200;
from an input of 300 it cuts the motor once that count has passed 10, and after a raised attempt the
count may be 20 or more while the loop, its integral from the throttle held, would ask past 252
within a fraction of a second. A spin-up handed over above 252, below about 5 V, gets no such hold.
A motor a raised attempt started may first turn faster than the speed aimed at, up to twice it
unloaded: with a speed cap set just over a low target, an `overspeed` stop. The third attempt
failed: a `no_rotation` stop ([Limits](#limits)), its value the ms since the first attempt began,
then a `no_rotation` warning that names the attempts, `start attempt 3 of 3 at throttle 252 failed
after 0.50 s, its replies zero throughout: the motor did not start in 3 attempts, at throttle 136,
204 and 252`; the rule of 0.5 s of zeros waits for the attempts meanwhile. A jammed propeller is so
driven for 1.5 s, 0.5 s at each throttle, the stop 2.1 s after the first rise, where it once was for
0.5 s: at 252 about 1.15 V on the motor at any supply, 1.7 to 2.9 A in its windings, 6 to 10 mN·m,
about half of what a 6 g propeller needed at 6,700 RPM, 2 to 3 J over the 1.5 s, and about 0.2 to
0.4 A from a 9 V supply (estimates, from the motor's 0.4 Ω at bring-up and the 0.66 Ω its 6,700 RPM
point gives). A motor turning between its lowest steady speed and the speed cap is taken by the loop
at its speed, with no spin-up. A new target during the spin-up changes the target alone. Every stop
acts through the spin-up as through the loop, in an attempt or a pause, and a dry run's
arming never reaches it.

**A dry run's arming** ([The dry run](#the-dry-run)) goes through the same states, its throttle
always 0: it never reaches `run`, and from its `arming` to its `disarm` no target or throttle above
zero is taken, a stop and an arming again included.

### Telemetry and status lines

At 9 V, at 8,000 RPM in the 100 mm example; each is one line on the wire, times in µs since boot:

```
telemetry sequence=5925 time_us=296512340 state=run target_rpm=8000 set_point_rpm=8000 throttle=671
  good_replies=50 bad_replies=0 electrical_rpm=56014 cell_time_us=296471902 cell_raw=104125
  ina226_time_us=296498117 ina226_bus_raw=7189 ina226_shunt_raw=1344 esc_time_us=296463519
  esc_temperature_c=27 esc_voltage_mv=- esc_current_ma=- wake_pa=21.550
  vibration_mg=9.6 recording=7 flags=watch_armed
status sequence=593 time_us=296750112 clock=2026-12-06T15:12:31+01:00 supply_mv=8986
  supply_setting_v=9 supply_top_rpm=26059 state=run experiment=2026-12-06_1510_p08a
  experiment_state=running phase=dwell sweep=1 sweeps=2 leg=up point=6 points=12 remaining_s=651
  target_rpm=8000 rpm=8002 throttle=671 thrust_g=23.90 current_ma=336 power_mw=3019
  esc_temperature_c=27 sound_top_dba=68.5 sound_plane_dba=71.2 sound_bottom_dba=66.9 watch_rule=watch_power
  watch_percent=18 clients=1 flags=watch_armed cpu_percent=37.4 internal_free_kb=70 internal_min_kb=61
  psram_free_kb=18214 chip_c=45.3 cpu0_percent=21.0 cpu1_percent=37.4
```

| Line | Holds |
|---|---|
| `telemetry` | every `telemetry_period_ms`, raw: the HX711's 24-bit count and the INA226's registers (1.25 mV and 2.5 µV, signed, per step), each with the time its sample was ready and `-` in the lines after, so that none is lost at 50 ms or less; `electrical_rpm`, the mean of the period's good replies from the ESC that carry a speed, `-` with none ([The ESC's speed and packet](#the-escs-speed-and-packet)); the ESC's telemetry packet the line asked for ([pinmap.md](pinmap.md#the-esc-and-the-motor)), with the time it arrived: its temperature in °C, `-` when none came or its checksum failed, and `esc_voltage_mv` and `esc_current_ma` always `-`; `wake_pa`, the mean of the SDP810's reads over the line's period ([Analysis](#analysis)), before its zero line, in Pa to 0.001, `-` without it; `vibration_mg`, the three axes' combined RMS over the line's period, each less its mean, in mg to 0.1, `-` without the sensor; `recording`, the experiment's recording in progress, counted from 1, the silence the first, the silence after the last, `-` outside one; built every period whether a client shows it or not, so a gap in `sequence` is a dropped line |
| `status` | every `status_period_ms` and on `status`, what the pages show, averaged over its interval: `phase` is `silence` (in either silence; in the silence after, `sweep` the last, `leg`, `point` and `points` `-` and `remaining_s=0`), `arm`, `zero`, `ramp`, `settle`, `dwell`, `save` or `turn` (a leg's end: its slow-down to the start, then its coast; also a card's end while its motor comes down, `experiment_state=ended`); `remaining_s` counts the points to come at the mean time a point has taken, the `sound_` levels are A-weighted over 0.5 s (empty while the microphones' buses are stopped: [Audio](#audio)), and `watch_percent` is the nearest rule's excursion in % of its band; last, after `flags`, the board's health, the last second's values under health.csv's names ([The board's health](#the-boards-health)), `-` for one not read |
| `flags` | words separated by commas, gathered over the interval, `-` for none: `in_range`, `near_power`, `throttle_limited`, `above_9v`, `watch_armed`, `near_speed_cap` (above 95 % of the cap), `heartbeat_late` (past half the liveness timeout: the USB console's under manual control, every live client's in an experiment), `hx711_late` (no cell sample for 300 ms), `lost_sample`, `vibration_lost` (vibration samples missed in the interval), `i2c_error`, `audio_overrun`, `card_error`, `link_drop` (this client's lines dropped), `dry_run` (the experiment that runs is a dry run, on the status line alone: telemetry stays wholly real) |

### The ESC's speed and packet

A good reply from the ESC, whole and its checksum right, whose period is shorter than 60 µs,
1,000,000 electrical RPM, carries no speed: after a restart, AM32 sends a period of 2 µs from the
motor's start to its first commutation, and it restarts whenever its frames stop for 0.5 s (2 s
unarmed), as they do at the board's restart and at a disarm. Taken as a speed, that one reply put
about 600,000 into the mean of a run's first line. It counts in `good_replies`, and is kept out of
`electrical_rpm`, out of the speed the limits and the speed loop read, and out of the turning
replies the `no_rotation` rule looks for.

Of the ESC's telemetry packet the board keeps the temperature, which nothing else on the stand
measures. `esc_voltage_mv` and `esc_current_ma` stay in the line and in telemetry.csv, always `-`:
at no load the stand's ESC sends a voltage of 0 and, as its current, about 41,500 mA in steps of
40 mA -- AM32's default arithmetic (20 mV per A) on an input at 0.83 V, its 9.13 V supply through
AM32's default 1:11 divider; under load its voltage rises with the INA226's current, to 310 mV at
about 0.45 A, as a current sensor's output would, and its current, noisily, to as much as
52,000 mA. So its build most likely reads its divider as its current and its current sensor as its
voltage. The INA226 measures both. `get esc_voltage_mv` and `get esc_current_ma` answer what the
ESC last sent, for bring-up. AM32 acts on these readings itself, so the ESC's own current limit and
low-voltage cutoff stay off ([bring-up](bringup.md#the-escs-settings)).

### Other lines

| Line | When |
|---|---|
| `boot protocol=<n> firmware=<version> reset_reason=<reason>`; `card state=<ok\|none\|error> free_mb=<n>` | first after every reset; after `boot`, on `hello`, and when the card's state changes |
| `average start_us=<n> end_us=<n> samples=<n> mean=<counts> deviation=<counts>` | after `zero` and `average`: the window, its samples, their mean and standard deviation |
| `recorded id=<n> start_us=<n> end_us=<n> frames=<n> dropped=<n>`; `saved id=<n> files=<n> bytes=<n>` | when a recording ends (its window, from the latest bus's first frame; frames per microphone; frames lost to DMA overruns, 0 expected), and when its files are closed: `record`'s by its id, an experiment's by its recording's number, the silence 1 |
| `event time_us=<n> kind=<kind> text=<words>` | the sequencer's progress: `start`, `silence` (each silence's window: `the silence, <dwell_s> s`, then `the silence after the sweeps, <dwell_s> s`), `sweep`, `point`, `turn`, `range` and `power` (the up leg turned by [the range or the power rule](#the-range-rule)), `zero_drift`, `stopped` (the run waits after a stop: its text the stopped page's sentence, the banner), `inspected`, `retry`, `done` (with each microphone's floor, [Steps](#steps), 6), `ended` (what ended it: End, a card that failed, the supply moving from its voltage, [The supply](#the-supply), or real runs off), `interrupted`; and `clock`, `client`, `card` (also at boot: how long the mount and the free-space scan took, and a save a power cut interrupted, finished; and after a card job that gave the card buffers its DMA cannot take, in the LP RAM or the TCM, which the SD driver copied through its own buffer, `probe card`'s own test buffers aside: how many, and where the first lay, `a buffer given to the card lay where its DMA cannot take it, at 0x<address>, in <memory>: copied through the SD driver's own buffer`), `report` (results.json written, at a run's end and on `report`: `<id>: results.json written, <n> dwells, in <ms> ms`; or not, `<id>: results.json not written (<code>): <why>`; either ending `; the card's thread kept <n> bytes of its stack; begun with <m> KB of internal RAM free, <d> KB of it DMA-capable, <k> KB in one piece`, the least of its stack that thread has had free since it started, and the internal RAM free as the report began, the part of it the DMA reaches and that part's largest piece, for bring-up; and at a run's end with less internal RAM free than a report may take, `<id>: results.json not written, <n> KB free: report id=<id> writes it later`, or with enough free but too little of it that the DMA reaches for the report's buffers, `<id>: results.json not written, <n> KB free, <d> KB of it DMA-capable, <k> KB in one piece: report id=<id> writes it later`, or with the buffers no longer to be had as the job began, `<id>: results.json not written (busy): <why>: report id=<id> writes it later`) |
| `dwell sweep=<n> leg=<up\|down> point=<n> rpm=<n> thrust_g=<x> power_w=<x> sound_top_dba=<x> sound_plane_dba=<x> sound_bottom_dba=<x> flags=<words>` | when a dwell's analysis ends: what the run page draws as the sweep goes |
| `stop time_us=<n> reason=<reason> value=<value>` | the board stopped the motor: [Limits](#limits) lists the reasons and values |
| `warning time_us=<n> code=<code> text=<words>` | something is wrong, and the motor runs on: `hx711_late`; `i2c` (naming the device; a part that holds its bus low silences the rest of that bus, on the internal one the INA226, whose silence stops the motor (`ina226_silent`), so the board clocks a bus free, nine clocks on SCL, at boot and after this warning); `bad_replies` (over 10 % of the ESC's replies failed in the last second); `lease_lapsed` (frames the DShot line sent at zero throttle since the last second, with how many, because the main loop, which renews the line's lease on every pass, was held for over 250 ms: the ESC was sent zero throttle meanwhile); `no_rotation` (a [spin-up](#states)'s start attempt failed, given up by the ESC or holding no speed in 2 s: zero throttle for 0.3 s, then the next attempt, a step higher; after the third, following its `no_rotation` stop, the attempts' throttles named); `audio_overrun`; `microphone_silent` (a microphone read only zeros through the silence: unplugged, or its lead broken; the experiment goes on without it, its zeros kept out of the watch and the analysis); `pushing` (a dwell's mean thrust below zero by over 1 % of `cell_rating_g`, once a run: the propeller presses the motor down, turning the wrong way for its blades or mounted upside down; the run goes on, the force stop guarding the cell both ways); `room_changed` (a microphone's level in the silence after more than 3 dB from its level in the silence, each such microphone named with the change and both levels: equipment started or stopped nearby, and the room's floor, their energy mean, held at neither end; the silence after's row is flagged, and the run is done as usual); `wake_silent` (the SDP810 not answering at boot, or no good read for 1 s although its stream was restarted: the experiment goes on without the wake's pressure, which no limit or rule of the watch reads); `wake_full_scale` (a read beyond the SDP810's ±500 Pa, its output railing at about ±546 Pa: that window's mean is then a bound); `vibration_silent` (the vibration sensor not answering at boot or Start, or its counter still for 100 ms: the experiment runs on without vibration, which no limit or rule of the watch reads); `vibration_full_scale` (a sample at ±16 g: that window's RMS is a bound); `esc_telemetry_silent` (no good telemetry packet for 1 s while frames go to the ESC: its telemetry lead or that lead's return; the experiment runs on without the ESC's temperature, which no limit or rule of the watch reads); `room_silent` (the BMP280 or the SHT45 not answering, or another chip at the BMP280's address, its chip id named: the experiment runs on, the density then from what answers, the room's temperature the BMP280's made the room's while the SHT45 is silent, with a typed temperature or standard pressure in place of the one missing); `link_full` (naming the client); `esc_runaway` (no slowing 0.5 s after a stop: the frames stopped; unplug the charger); `supply` (the voltage held at rest moved more than 10 % from the one before); `config` (the device's config.json unreadable: the built-in defaults in use; a kept parameter in it refused; or a member the board reads itself that it cannot take, `microphone_buses`, `calibration.microphone_offsets_db`, `stand.vibration_axes`, `calibration.room_temperature_offset_c`, `calibration.bmp280_temperature_offset_c` or `calibration.aht20_temperature_offset_c`, named with why and with what is used instead); `card` (a write failed, the card is full, or a recording's files were not written in 15 s, its thread stuck: the experiment ends after the dwell, the motor coming down to the start before its zero throttle, as at a leg's end, [A stop](#a-stop); when a transfer to the card failed in the job, the text ends with the first one, `; the card's first failed transfer: <command>, <n> bytes from 0x<address>, in <memory>: <ESP-IDF's error>`, `into` for `from` in a read's, and `, which the cache sync refuses` before the error when ESP-IDF's cache sync could not take its buffer); `card_slow` (a write over 500 ms); `journal_full` (rows an experiment's telemetry.csv or events.csv could not keep, their PSRAM block or channel full, with how many: the gap shows in `sequence`); `card_low` (under 1 GB free); `wifi` (the Wi-Fi did not start: USB only; or a part of it did not start, or stopped, named in the text -- the web server, the telnet console, the captive portal's DNS responder -- the access point running on); and at boot, a part of the board that did not start: `nvs`, `boot` (the peripherals), `dshot` (the DShot line or its thread: no frames at all), `esc_telemetry` (UART1), `display` (also a panel that reset itself and was set up again, or bands of a picture not sent, tried again with the next), `card` (its thread did not start), `microphone` (an I2S bus that did not start, or a recording given up on that came back late), `chip_temperature` (the chip's temperature sensor: `chip_c` stays empty, [The board's health](#the-boards-health)) |
| `item`, `check`, `file_data`, `file_end` | in answer to the command that asked, to that client only ([Commands](#commands)) |
