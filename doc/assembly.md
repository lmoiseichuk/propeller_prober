# propeller_prober: assembly

How the stand is built: the parts list, then nine stages in order, each with its picture, its steps
and the checks that a meter, the voltmeter or the board shows. The wires are
[pinmap.md](pinmap.md)'s and the dimensions [stand.md](stand.md)'s; once the board boots on the
charger, [bringup.md](bringup.md) takes over.

## Parts

The names are the ones [pinmap.md](pinmap.md) and the wiring drawings use.

| Part | Name | Quantity | Note |
|---|---|---|---|
| ESP32-P4 board on its IO board, and a 64 GB microSDXC card | P4 | 1 each | built with DFRobot's FireBeetle 2 ESP32-P4 kit (DFR1237), whose pins [pinmap.md](pinmap.md#the-p4s-pins) gives; any ESP32-P4 board with a Wi-Fi co-processor and a microSD slot serves; the card of a high-endurance type, formatted FAT32 ([bring-up](bringup.md#before-the-first-run)); 128 GB serves too |
| ESC, Lumenier Razor Pro F4 45A 2-6S AM32 | ESC | 1 | |
| capacitor, 220 µF 35 V, low-ESR electrolytic | CAPACITOR | 1 | comes with the ESC |
| brushless outrunner, C10 2900 KV, sold as MM1404A | MOTOR | 1 | with its M2 screws |
| USB-C PD trigger module, 20 V 5 A | PD_TRIGGER | 1 | its voltage set by switches |
| USB-C PD charger, and a USB-C cable rated 3 A, 1 m or shorter | CHARGER | 1 each | 3 A at 9 V on its label |
| panel voltmeter, 3-30 V, two wires | VOLTMETER | 1 | shows what the charger and the trigger give |
| Mini360 step-down module | MINI360 | 1 | the usual chip is an MP2307: read the marking |
| 1N5817 Schottky diode | DIODE | 1 | |
| INA226 module, CJMCU-226 type | INA226 | 1 | R010 replaces R100 on the module: 10 mΩ, 1 %, size 2512, 0.5 W or more |
| differential pressure sensor, Sensirion SDP810-500Pa | SDP810 | 1 | the version with tube barbs, at address 0x25: not the SDP800, which has no barbs, nor the SDP811, at 0x26 |
| silicone tube, 4 mm bore (4 × 6 mm) | | about 0.6 m | from the SDP810's P- barb out of the cage to its hood; the bore [Sensirion's guide](https://sensirion.com/media/documents/C3059EE6/667E9FD4/DP_AN_Engineering_Guide_V1.0.pdf) recommends for its barbs |
| AHT20 and BMP280 module, four pins: VCC (or VDD or VIN), GND, SCL and SDA | AHT20_BMP280 | 1 | on 3.3 V; the BMP280 read for the room's pressure, at 0x76 or 0x77 as the module's strap sets, the AHT20 never read for the room, only by `probe`, `sensor command=get` and every 2 s in a run, for points.csv's own columns; its pull-ups, if any, measured in [stage 6](#6-the-ina226) ([pinmap.md](pinmap.md#the-aht20-the-bmp280-and-the-sht45)) |
| SHT45 breakout | SHT45 | 1 | its pull-ups cut if it has them |
| 4-core flexible lead, unshielded, about Ø3.5 mm | | about 1 m | the SDP810's lead, to the tower's I2C plug, and the SHT45's, to I2C column 2: no shield, which would add to a bus's capacitance ([pinmap.md](pinmap.md#the-sdp810)) |
| HX711 module | HX711 | 1 | one supply pin, VCC |
| TAL221 100 g straight-bar load cell | LOAD_CELL | 1 | |
| QMI8658C six-axis module, 8 pins, 21 × 16 mm, no header pins | QMI8658C | 1 | I2C only: its INT pad stays unwired, the board polling ([pinmap.md](pinmap.md#the-qmi8658c)) |
| 1.27 mm flat ribbon, 28 AWG (3M 3302 type), 4 cores | | about 0.6 m | the vibration sensor's lead, cut to the length [stand.md](stand.md#the-holder-the-cell-and-the-support) gives; it joins the SDP810's lead behind the tower's I2C plug |
| INMP441-class I2S microphone module | MIC_TOP, MIC_PLANE, MIC_BOTTOM | 3 | a small open-cell foam cap, as on a lapel microphone, for MIC_BOTTOM |
| JST XH connector, 5 pins, or a clone sold as XH2.54: a shrouded header, and a housing with its crimps; a 5-core flexible lead | MIC_TOP_SOCKET, MIC_PLANE_SOCKET, MIC_BOTTOM_SOCKET | 3 each | the header on the perfboard, the housing on the lead; 2.5 mm pitch, which fits 2.54 mm perfboard at five pins or fewer; crimps SXH-001T-P0.6 (28-22 AWG), or the clone's own, one wire each; the leads cut to the length [stand.md](stand.md#the-microphones-places) gives |
| JST XH connector, 4 pins, as above; a 2.2 kΩ resistor | TOWER_I2C_SOCKET, LOAD_CELL_SOCKET; TOWER_SDA_PULLUP, TOWER_SCL_PULLUP | 1 each | the housings on the tower's I2C lead and on the cell's extension, both labelled, being alike; the resistors, the tower's I2C pull-ups at its socket ([pinmap.md](pinmap.md#the-qmi8658c)) |
| green LED, a plain one of about 2 V (565-575 nm), and a 1.5 kΩ resistor, both size 1206 | MIC_TOP_LAMP, MIC_PLANE_LAMP, MIC_BOTTOM_LAMP, SDP810_LAMP; MIC_TOP_LAMP_RESISTOR, MIC_PLANE_LAMP_RESISTOR, MIC_BOTTOM_LAMP_RESISTOR, SDP810_LAMP_RESISTOR | 4 each | each LED in series with its resistor near the far end of a lead, by the part it shows: lit while its plug is in and powered, dark, or a microphone's dimmer, if a supply core breaks before it ([pinmap.md](pinmap.md#the-microphones)) |
| 4-core shielded cable | | about 0.5 m | the cell's extension, to LOAD_CELL_SOCKET's plug; two twisted pairs if it has them |
| 0.5 mm² silicone wire | | 3 × 0.6 m | the motor's phase leads: they lengthen its own in the channel and run out under the cage's wall to MOTOR_PLUG, at the perfboard's edge by the ESC; short ones join the plug to the ESC's motor pads |
| servo extension lead of the JR or Futaba kind: three pins at 2.54 mm, with a latch | MOTOR_PLUG | 1 | cut into two pigtails, each 3 cm or shorter (9 cm if its wire is 22 AWG, not 26), so that its thin wire adds no more than its contacts: the male, its pins, on the motor's phase leads; the female, its sockets shrouded, on the ESC's, live when the plug is parted; no maker rates such contacts, but similar crimp contacts are rated 3 A on 22 AWG wire, enough for the phases at 9 V ([pinmap.md](pinmap.md#the-esc-and-the-motor)) |
| perfboard, about 90 × 150 mm | | 1 | its wires reach the IO board's pins as Dupont jumper wires |
| 2.8-inch 240 × 320 SPI display, ILI9341, no touch, with an SD socket (LCDwiki's MSP2806 type) | DISPLAY | 1 | 3.3 V only: no regulator fitted, its VCC feeds the panel; the SD socket unused |
| 10 kΩ resistor, and a 1 µF ceramic capacitor | RESET_RESISTOR, RESET_CAPACITOR | 1 each | the display's power-on reset, at its header |
| Dupont jumper wires, 2.54 mm, female at the IO board's end | | about 48 | from the perfboard and the display's header to the IO board's pins; four, cut, end the SHT45's lead, and four go to the AHT20 and BMP280 module, cut and soldered to its pads, or female at both ends onto a header it came with fitted |
| propeller adapter: collet, 2 mm bore, with its nut and washer | | 1 | the E-flite EFLM1920; or the MECCANIXITY 2 mm × 4.7 mm, a pack of two (Amazon B0D17G2S44); or the short Hyperion HP-ADAP-20S-P (M5, 23 mm); not a prop saver or a set screw, which slip or sit off centre |
| printed parts, ASA | | 1 set | the base with the holder, the support and the three lockers, the ribbon's clip and groove; the motor seat, as drawn ([a first idea](stand.md#the-motor-on-the-cell)); the channel's pin; the cage wall with its feet; the lid; the wake probe, its tray and post in one piece, and the sleeve for its P+ barb, if wanted ([stand.md](stand.md#the-holder-the-cell-and-the-support)); a small hood for the P- tube's end, closed towards the cage and open on the far side, so that the tube sees the room's pressure but no draught: never a cap, which makes the reading zero; the SHT45's slot, open above and below ([stand.md](stand.md#overview)); the electronics' tray, with four short posts for the IO board and four, 31.6 mm taller, for the perfboard; the display's stand, an A-frame open at both ends, its face tilted back 30 degrees; for [calibrating the cell](bringup.md#calibrating-the-load-cell), a rest, a column standing on the base under the seat's floor, clear of the probe, with a boss on its top that enters the floor's opening, and a light pan, a propeller's hub ([stand.md](stand.md#the-propeller-mount)) rising in a cup over the nut, the weight standing on its flat top, which has a hole for the nut driver |
| M3 brass heat-set inserts and M3 × 10 screws | | 16 each | 2 the seat on the cell's free end, 8 the electronics' tray, 4 the display on its stand, 2 the stand on the perfboard |
| M2.5 brass heat-set inserts and M2.5 × 14 screws; M2 inserts and M2 × 5 screws | | 2 each | the SDP810 on the wake probe's tray; the vibration sensor under the motor's seat |
| two-part epoxy, slow-setting | | 1 | the cell's end block into the holder |
| hook-up wire, double-sided foam tape, small cable ties, heat-shrink tubing, silicone sealant | | | heavy wire for the supply leads, thin for the rest, in [pinmap.md](pinmap.md)'s colours; clear heat-shrink over the SDP810's lamp |

Spares, outside the build: a second board kit and card, a second TAL221 100 g and a 750 g cell, two
HX711 modules, a second motor, three microphone modules. Not listed: a computer (HOST in
[pinmap.md](pinmap.md#the-host-usb-and-wi-fi)), a phone, and bench tools, among them a crimping tool
for the XH contacts and those bring-up needs: an Arduino Nano as AM32's link, a 0.01 g scale, a 50 g
weight of OIML class M1 or F2 (or a 40-60 g mass weighed on that scale), a small loudspeaker, a
two-channel oscilloscope, a logic analyzer and a current-limited bench supply.

### The plugs between the tower and the perfboard

The tower is the cage and the base, with all that stands on them; each name links its pin order.

| Name | Pins | Carries | Where it sits | Comes out |
|---|---|---|---|---|
| [MIC_TOP_SOCKET](pinmap.md#the-microphones) | 5 | the top microphone's I2S bus and its supply | the perfboard's edge facing the cage | before the cage lifts off |
| [MIC_PLANE_SOCKET](pinmap.md#the-microphones) | 5 | the plane microphone's I2S bus and its supply | the same edge | before the cage lifts off |
| [MIC_BOTTOM_SOCKET](pinmap.md#the-microphones) | 5 | the bottom microphone's I2S bus and its supply | the same edge | before the cage lifts off |
| [TOWER_I2C_SOCKET](pinmap.md#the-qmi8658c) | 4 | the tower's I2C bus and its supply: the vibration sensor and the SDP810 | the same edge | only to part the base from the electronics |
| [MOTOR_PLUG](pinmap.md#the-esc-and-the-motor) | 3 | the motor's three phases | the same edge, by the ESC | to part the base from the electronics; at bring-up, to [test a stop](bringup.md#first-turns-and-stops) |
| [LOAD_CELL_SOCKET](pinmap.md#the-hx711-and-the-load-cell) | 4 | the load cell's excitation and signal | the perfboard's far end, beside the HX711 | only to part the base from the electronics |

The one link that is not a plug is the SDP810's P- tube, its end under its hood.

## The build in order

1. [Printing](#1-printing): the parts measured, the lattice drop-tested, every part printed.
2. [The holder, the cell and the motor](#2-the-holder-the-cell-and-the-motor): the cell glued in.
3. [The cage and the microphones](#3-the-cage-and-the-microphones): the twist lock, the microphones.
4. [Power](#4-power): the PD trigger, the voltmeter, the Mini360 set with the board as its load.
5. [The ESC and the motor leads](#5-the-esc-and-the-motor-leads): capacitor, signal and phases.
6. [The INA226](#6-the-ina226): the shunt, the supply through it; the SDP810, the room's sensors.
7. [The HX711, the load cell and the vibration sensor](#7-the-hx711-the-load-cell-and-the-vibration-sensor):
   the cell's plug; the vibration sensor's ribbon from the seat to the tower's I2C plug.
8. [The microphones' leads](#8-the-microphones-leads): the sockets, the leads and their plugs.
9. [First power-on](#9-first-power-on): the display, the perfboard, the firmware, the codes.

Throughout: the charger and the board's USB are out while anything is soldered, and the board's USB
goes in only with the charger out ([why](pinmap.md#the-host-usb-and-wi-fi)). Each wire is one row of
its section's table in [pinmap.md](pinmap.md), in that row's colour. No propeller goes on and
nothing makes the motor turn: that begins in [bringup.md](bringup.md).

## 1. Printing

![The stand in a side section](stand_side.svg)

*The printed parts in place: the base with the holder, the support, the seat, the cage and its lid.*

1. Measure with calipers what the prints must fit: the motor's length and its mounting holes, the
   cell's end blocks, the inserts, the adapter's thread and length, the vibration sensor; with the
   cell in hand, settle the seat's form ([stand.md](stand.md#the-motor-on-the-cell)). Where one
   differs from [tools/stand.py](../tools/stand.py)'s parameters, set it there and run it again;
   then model each part in CAD from [stand.md](stand.md)'s dimensions and the script's printout.
2. Print a coupon of the cage's lattice as the wall will be printed, and drop-test it as
   [stand.md](stand.md#the-cage) sets out, a tube guiding the mass onto the bars.
3. Print in ASA every printed part of [the list](#parts). Print the holder, the support, the seat
   and the wake probe solid.
4. Set every insert of [the parts list](#parts) with the iron's insert tip, square and flush.

- **Check:** nothing went through the coupon; if anything did, the lattice changes before the wall.
- **Check:** the cell's end block slides into the holder's pocket without force, the seat sits flat
  on the cell's free end, and the lid clips onto the wall's top band.

## 2. The holder, the cell and the motor

![The cell's mount, enlarged](stand_cell.svg)

*The holder and glued end block, the support and its channel, the seat, motor and vibration sensor.*

1. Clamp the base to the bench, level both ways on a small spirit level, shimmed if needed.
2. Off the stand, cut the motor's leads to 51, 45 and 39 mm, each bared 6 mm, and solder the phase
   wire onto each, lapped, under 12 mm of heat-shrink 3 mm across at most; then fit the adapter and
   tighten its collet, so that this push never reaches the cell, and screw the motor to the seat.
3. Screw the seat to the cell's free end with its two screws from below, the cell's arrow pointing
   down. Hold the free end block while they tighten, so that the beam takes no torque.
4. Splice the shielded extension to the cell's four leads, its cores paired as
   [pinmap.md](pinmap.md#the-hx711-and-the-load-cell) gives, each joint under heat-shrink, the
   shield cut back and insulated here.
5. Fit dry, nothing glued. Feed the extension down the channel and out at the base's edge until
   the splice lies at the turn ([stand.md](stand.md#the-holder-the-cell-and-the-support)); lay the
   motor's leads in through the notch at the support's end, flat, their joints just inside the
   channel, and feed them out the same way. Then set the fixed end block in the pocket.
6. Glue the fixed end block with two-part epoxy on its underside and sides only, never on the beam,
   which carries the gauges. Push it home and wipe off what squeezes out. Nothing else loads the
   cell until the epoxy has cured fully, as its label gives.
7. Press the pin across the channel, over the seven wires; tie the extension down at the tie point.
   Solder MOTOR_PLUG's male pigtail onto the phase wires, cut as stand.md gives, under heat-shrink.
8. After the cure, holding the seat, tighten its two screws again with a 2.5 mm hex key up through
   its floor ([stand.md](stand.md#the-motor-on-the-cell)): prints relax.
9. Off the stand, cut the ribbon as stand.md gives and solder it to the vibration sensor's pads from
   its parts' side, in [pinmap.md](pinmap.md#the-qmi8658c)'s order, trimmed flush behind. Holding
   the seat, screw the module under it as [stand.md](stand.md#the-holder-the-cell-and-the-support)
   places it, tie the ribbon there and fix it in its clip on the support, a flat bow between.

- **Check:** in the dry fit and again after gluing, a strip of paper passes all round the beam's
  narrow middle, inside the seat's box and over the support: only the end blocks touch anything.
- **Check:** a 2.5 mm drill shank slides between the cell and the support.
- **Check:** a pull on the wires at the base's edge moves nothing in the loops or at the cell; the
  phase leads' loop touches only the motor and the notch, the ribbon's bow only its tie and clip.
- **Tip:** a stiff wire pushed through the channel first pulls the leads after it.
- **Tip:** from here on, hold the motor's bell, never the propeller or the adapter, whenever
  anything on the motor is pushed or turned ([why](stand.md#the-holder-the-cell-and-the-support)).

## 3. The cage and the microphones

![The cage from the side](stand_cage.svg)

*The cage: lattice wall, lid, feet and lockers, and the three microphones at their heights.*

![The stand from above](stand_plan.svg)

*From above: the microphones on the side facing the electronics, where the cables leave the cage.*

1. Clip the lid onto the wall's top band.
2. Set the cage over the stand, each foot beside its locker, and twist it home. Pencil one mark
   across the cage's bottom band and the base.
3. Cut the three microphone leads to the one length [stand.md](stand.md#the-microphones-places)
   gives, solder each to its module as [pinmap.md](pinmap.md#the-microphones) lists the wires, the
   module's L/R pad linked to its GND pad and its lamp across VCC and GND on the sound port's face,
   clear of the port and not shining into it; label each lead's far end top, plane or bottom.
4. Lift the cage off and lay it on its side. Stick each module to the inside of the wall with
   double-sided foam tape, on the side that faces the electronics when the cage is home: the three
   on one vertical line at the heights [stand.md](stand.md#the-microphones-places) gives, clear of
   the bands, each sound port facing the motor's axis. Pass each lead out through the lattice beside
   its module, and pencil each module's outline on the wall.
5. Fit the foam cap over the bottom microphone's port.

- **Check:** pulled firmly by hand, the lid holds.
- **Check:** each foot locks under its locker. Lifted off and twisted home five times, the cage
  brings its mark back to the base's within about 1 mm.
- **Check:** seen through the lattice, the wall is the same distance from the motor's bell all
  round, within about 2 mm, and touches nothing.
- **Check:** with the cage home, the microphones' line is on the electronics side, as in the plan.
- **Tip:** the microphones move with the cage, so a cage that does not come home to its mark moves
  them too: trim the feet or the lockers until it does.
- **Tip:** a module taken off goes back inside its outline, on fresh tape.

## 4. Power

![The power wiring](wiring_power.svg)

*The charger, the PD trigger, the voltmeter, the Mini360, the diode and the board's VIN.*

1. Place the parts on the perfboard: the PD trigger at one edge, its USB-C socket outwards; the ESC
   with its motor pads towards the cage; the three microphone sockets and TOWER_I2C_SOCKET on the
   edge facing the cage; the HX711 at the far end, about 10 cm from the Mini360 and the ESC, with
   LOAD_CELL_SOCKET beside it: the display's stand goes over the HX711, facing the operator's seat.
2. Screw the IO board to the tray's short posts, its I2C-block end outwards, and clamp the tray
   beside the base; the perfboard goes onto the tall posts in [stage 9](#9-first-power-on).
3. Set the PD trigger to 9 V with its switches, as [its guide](usb_pd.png) shows. Plug the charger
   in with nothing on the trigger's output, read that output with a multimeter, and unplug.
4. Wire the voltmeter across the trigger's output, where it can be read from the bench.
5. Wire the rest of [pinmap.md's Power section](pinmap.md#power) but the heavy lead to the
   INA226, which waits for [stage 6](#6-the-ina226). The Mini360's IN- lead goes on last: on the
   ESC's LiPo- pad, it is the one joint between the motor's ground and the logic ground.
6. Set the Mini360 with the board as its load. First, with the VIN and GND jumpers off the board
   and the charger in, turn the trimmer down until the output stops falling. Then unplug the
   charger, put the VIN and GND jumpers on (the board's USB out), plug the charger in again and turn
   the trimmer up until VIN at the board reads 5.0-5.05 V, about 5.25 V at the Mini360. Lock the
   trimmer with a drop of glue: the stand vibrates.

- **Check:** the trigger's output on the multimeter: about 9 V, positive on OUT+; once it is wired,
  the voltmeter within about 0.1 V of the multimeter.
- **Check:** the ESC's LiPo- pad to the board's GND: open before the Mini360's IN- lead goes on,
  0 Ω after.
- **Check:** the charger out and a computer on the board's USB: the Mini360's output near 0 V, the
  diode keeping the computer's 5 V off it.
- **Tip:** the voltmeter shows at once what a charger gives: some offer no 12 V, some no 9 V; 15 or
  20 V where 9 V was set means a switch is not closed, and many triggers then ask for the highest
  voltage: unplug before anything else is wired.
- **Tip:** before a setting above 9 V, read the Mini360's chip marking: its input rating must pass
  that setting's `supply_max_mv` ([protocol.md](protocol.md#the-supply)); an MP2307's 23 V does.

## 5. The ESC and the motor leads

![The ESC wiring](wiring_esc.svg)

*The ESC with its capacitor, the signal lines from the board and the phase leads to the motor.*

1. Solder the capacitor across the ESC's LiPo+ and LiPo- pads on its own short leads, its stripe
   to LiPo-. The ESC's positive supply waits for [stage 6](#6-the-ina226).
2. Wire the two signal wires, DShot to PWM and the telemetry from TLM, each twisted with its own
   ground return, as [pinmap.md's ESC section](pinmap.md#the-esc-and-the-motor) lists; the LED pad
   stays empty.
3. Solder short phase wires to the ESC's motor pads and MOTOR_PLUG's female pigtail onto them, in
   any order, under heat-shrink; tie them at the perfboard's edge and join the plug, latched.

- **Check:** with everything unplugged, the ESC's LiPo+ to LiPo- on the ohms range: a reading that
  climbs as the capacitor charges, never a short.
- **Check:** each signal wire reads 0 Ω end to end and open to every other pin, the other signal
  wire's included; each return reads 0 Ω to the board's GND.
- **Check:** MOTOR_PLUG latched, the three pairs of phases read alike at the ESC's motor pads.
- **Tip:** a wrong direction is set right in [the ESC's settings](bringup.md#the-escs-settings).
- **Tip:** the DShot wire and its return are Dupont jumpers on the board's pins: setting the ESC
  takes them off there, the telemetry's staying on ([bringup.md](bringup.md#the-escs-settings)).
- **Tip:** outside the channel, keep the phase leads away from the sensors' leads, the SDP810's too.

## 6. The INA226

![The INA226 wiring](wiring_ina226.svg)

*The INA226 in the ESC's supply, with its VBS wire and its I2C leads to the board.*

1. Replace the module's R100 with the R010, with hot air or an iron on each end.
2. Wire the heavy lead from the trigger's output to IN+ ([Power](pinmap.md#power)), then
   [pinmap.md's INA226 section](pinmap.md#the-ina226): the VBS wire, the I2C leads to the board,
   and last the heavy lead from IN- onto the ESC's LiPo+. Before its SDA and SCL go on, measure
   the module's pull-ups: the board on a computer's USB, the charger out, and only the module's
   VCC and GND on column 3, read SDA's voltage to GND, then its current to GND on the meter's mA
   range; the voltage divided by the current is the pull-up, none fitted where SDA reads near
   0 V. SCL the same.
3. With the cage off, thread a 4-core lead up through the post's top into the tray and solder it
   to the SDP810's pins as [pinmap.md's SDP810 section](pinmap.md#the-sdp810) lists, SDA and SCL on
   cores that do not touch, the barbs covered against flux. Screw the part to the tray, barbs up,
   the "1" away from the holder, the joints in the recess: snug, 0.1 N m as Sensirion asks.
   Low on the post, above the groove, fit its lamp across VDD and GND, under clear heat-shrink.
4. Push the tube onto the P- barb, at the "1", to its collar; seal the sleeve, if fitted, onto P+.
   Tie tube and lead to the post, set it in its socket and lay them along the groove and under the
   wall ([stand.md](stand.md#the-holder-the-cell-and-the-support)): the lead's end for the tower's
   I2C plug in stage 7, the tube's end under its hood. P+ closed by a fingertip, a gentle suck on
   that end holds. Leave the part whole: no barb cut, nothing taken off.
5. Read the AHT20 and BMP280 module's printed pin names against
   [pinmap.md's table](pinmap.md#the-aht20-the-bmp280-and-the-sht45). Solder a cut jumper to each
   of its four pads, its header left off, or, where it came with the header fitted, plug a jumper
   female at both ends onto each pin. Measure its pull-ups as the INA226's in step 2, its VCC and
   GND alone on column 1: powered, as an ohmmeter from SDA to VCC would read through the module's
   regulator, where it has one, and not the pull-ups behind it. Lay it on the perfboard where the
   display's stand will shade it, in the air through the stand's open ends, its SDA and SCL on
   column 1 too. Solder a 4-core lead to the SHT45's breakout, set the breakout in its slot
   ([stand.md](stand.md#overview)) and plug the lead's four jumper ends onto column 2.

- **Check:** with everything unplugged, IN+ to IN- reads as the meter's probes touching each other,
  and so does the trigger's OUT+ to the ESC's LiPo+; LiPo+ to LiPo- still climbs, never a short.
- **Check:** a strip of paper passes between the probe and the support, the cell and all it carries.
- **Check:** on each line, the two modules' pull-ups together, in parallel, 1.75 kΩ or more: one
  alone where the other has none, R1 × R2 ÷ (R1 + R2) for both; 3.5 kΩ or more each always
  passes, 4.7 or 10 kΩ being usual. Less, and the lower ones come off, or the bus sinks more than
  its 3 mA ([why](pinmap.md#the-aht20-the-bmp280-and-the-sht45)).
- **Tip:** the shunt's value goes into config.json in [bringup.md](bringup.md#the-ina226s-shunt).

## 7. The HX711, the load cell and the vibration sensor

![The HX711 wiring](wiring_hx711.svg)

*The cell's leads through the shielded lead and its plug to the HX711, and the HX711 to the board.*

1. Check that the HX711 module ties RATE (the chip's pin 15) low
   ([why](pinmap.md#the-hx711-and-the-load-cell)); if not, cut its trace and tie it to ground.
2. Fit LOAD_CELL_SOCKET, labelled, beside the HX711 and wire both as
   [pinmap.md](pinmap.md#the-hx711-and-the-load-cell) lists. Run the cell's extension to it and
   crimp on its plug, the shield joined to the E- core before its crimp: grounded at this end only.
3. From its clip, lay the vibration sensor's ribbon down the support and in its own groove
   ([stand.md](stand.md#the-holder-the-cell-and-the-support)) to where the SDP810's lead ends.
4. Fit and wire TOWER_I2C_SOCKET, labelled, with its pull-ups ([pinmap.md](pinmap.md#the-qmi8658c)).
   Behind its plug, splice the ribbon's and the SDP810's cores pin by pin, each under heat-shrink.

- **Check:** at the extension's end, before its plug goes on: about 1.09 kΩ across E+ and E- and
  about 1.00 kΩ across S+ and S-, the cell's bridge through the splice; nothing to the shield.
- **Check:** the board on a computer's USB, the charger out: a little under 3.3 V across E+ and E-.
- **Check:** each pin of the tower's I2C plug reads 0 Ω to its pad on the module and on the SDP810,
  and to no other; plugged in, the board on USB as above: SDP810_LAMP lit; SDA and SCL at 3.2-3.3 V
  while no firmware drives the bus, the board not yet flashed or started in its download mode, BOOT
  held while the USB goes in. With the stand's firmware running, its polls of the vibration sensor
  keep the bus busy most of the time and a meter reads about 2 V on SDA and SCL: the check is then
  the console's, no `vibration_silent` or `wake_silent` warning after the `boot` line.

## 8. The microphones' leads

![The microphones' wiring](wiring_microphones.svg)

*Each microphone on its own lead, socket and bus.*

1. Fix the three sockets along the perfboard's edge facing the cage, labelled top, plane and
   bottom, and wire each as [pinmap.md's microphone section](pinmap.md#the-microphones) lists.
2. Tie each lead down the wall's outside with small cable ties, from where it leaves the lattice to
   the bottom band.
3. Crimp on each lead's plug and push it into the socket its label names.

- **Check:** with a meter, each plug pin reads 0 Ω to its module's pad and to no other, and each
  module's L/R 0 Ω to its GND.
- **Check:** with the cage home, no lead pulls taut; unplugged, the cage twists off, lifts clear and
  goes home again, and each plug goes back into the socket its label names.
- **Check:** the board on a computer's USB, the charger out: 3.3 V between each socket's 3V3 and GND
  pins, and each lamp lit once its plug is in.

## 9. First power-on

![Every part and wire](wiring.svg)

*The whole stand's wiring, drawn by tools/wiring.py from pinmap.md's tables.*

1. Screw the display to its stand, its header at the right seen from the front, as the firmware
   draws, and wire it as [pinmap.md](pinmap.md#the-display) lists: at the header, tie LED to VCC and
   solder the reset's resistor and capacitor. Its VCC jumper goes on last: on the board's USB, the
   charger out, its free end reads 3.3 V, never 5 V. Screw the stand to the perfboard by its feet.
2. Put the perfboard onto its four tall posts, its jumpers already on the IO board's pins.
3. With the charger out and a computer on the board's USB, flash the firmware.
4. Unplug the USB and plug the charger into the trigger.
5. Scan the screen's join code, the left one, with a phone, which joins the stand's Wi-Fi, then the
   page's code beside it, which opens the home page ([protocol.md](protocol.md#the-screen)); a phone
   that will not load the page needs its mobile data off ([bring-up](bringup.md#the-web-pages)).

- **Check:** the perfboard set on its posts, 30 mm over the IO board, leaves 25 mm or more of the IO
  board's I2C-block end out: the USB-C sockets, BOOT, the card slot and the power block at hand, the
  card's side free of jumpers, nothing to reach under the display's stand; the Wi-Fi antenna 19 mm
  under its copper, past the 15 mm Espressif recommends.
- **Check:** after flashing, the console shows a `boot` line and no `warning` line about a sensor
  ([protocol.md](protocol.md#other-lines)).
- **Check:** with the charger in, the voltmeter shows 9 V and the ESC plays its power-on tones once
  on plugging in; a second set within about a second: the charger tripped
  ([the fix](pinmap.md#power)); a set every 2.6 s or so is AM32 waiting for frames
  ([bring-up](bringup.md#the-escs-settings)).
- **Check:** the screen shows the logo for 5 s, then both codes, every part found but the card and
  config.json, which bring-up adds; the codes go once the page loads, with its big red STOP.

The stand is built. [bringup.md](bringup.md) continues from here: the network, the card, the ESC's
settings, calibration and the first turns.
