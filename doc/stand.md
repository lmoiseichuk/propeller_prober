# The stand

The mechanics. [tools/stand.py](../tools/stand.py) draws every picture here and the README's and
prints every number on this page: change a size there, never a drawing.

## Overview

![The whole stand cut through the motor's axis, with its main heights](stand_side.svg)

*The stand cut through the motor's axis along the load cell, the electronics to the right.*

The motor stands on the free end of one TAL221 100 g bar load cell, its axis vertical and the
propeller on top, pulling up: the motor assembly's weight presses the cell down, and thrust lifts
it. Every part of the stand is printed in ASA, which stays stiff when warm, unlike PLA or PETG, and
every screw into a print goes into a brass heat-set insert. The base, 340 mm square and 10 mm thick,
is one print with the holder, the support and the cage's three lockers, so no joint can creep, and
it is clamped to the bench. The propeller turns 150 mm above the base, half-way up the 300 mm cage.
The holder, the cables and the microphones are all on one side: the side facing the electronics.
The SHT45 stands among the electronics, upright in a printed slot of its own, 16 × 10 mm and open
above and below, beside the perfboard on the I2C block's side, 95 mm from the cage; its lead to
column 2 is cut to 200 mm ([pinmap.md](pinmap.md#the-aht20-the-bmp280-and-the-sht45)). There it
reads the air the propeller draws within a few tenths of a degree, 0.1 % of its density, while it
stands beside or below the ESC, the shunt and the Mini360, never above their warm air (estimates).
The first evening's comparison found it warmer than the room: 28.1 °C beside a reference
thermometer's 23.6 to 24.0 °C, which `calibration.room_temperature_offset_c` takes off until the
SHT45 moves out of the electronics' air ([bring-up](bringup.md#the-rooms-air)). The AHT20 and BMP280
module under the screen reads warm too, the BMP280's die 2.65 °C and the AHT20 2.40 °C over the room
on the bench, beside the SHT45's 3.00 °C, and each has an offset of its own, the BMP280's the room's
temperature while the SHT45 does not answer.

## The holder, the cell and the support

![The holder, the cell, the support, the motor, the vibration sensor and the probe](stand_cell.svg)

*The cell's mount from the side, the vibration sensor under the seat; right, the wake probe.*

**The holder** is a post 40 × 60 mm, 96 mm tall. The cell's fixed end, the end its cable leaves
from, sits on its top in a pocket with 4 mm walls at its near face, glued by the end block only
([assembly](assembly.md#2-the-holder-the-cell-and-the-motor)).

**The support** is a fin 12 mm wide under the cell, from the holder to 14 mm from the motor's axis,
its top 3 mm under the cell. It ends 5 mm short of the seat's box, so that the free end, the seat
and all under it overhang it in air, the cell by 17.5 mm: nothing that moves may touch it, or it
would take load from the cell. It carries the wire channel and the ribbon's clip and holds nothing
up: if the cell broke, the motor assembly would hang on its leads in the closed cage. Nor does it
save the cell from a push: the free end moves only about 0.020-0.050 mm under the full 100 g (an
estimate: the datasheet gives no figure), so the cell passes its 150 % safe overload when the free
end is pushed 0.026-0.065 mm below where it rests. The rule that protects it: **hold the motor's
bell, not the propeller, when a propeller goes on or comes off.**

**The wire channel.** The motor's three phase leads leave it in a 27 mm loop down beside the seat
into a notch in the support's side at its end, 17 mm from the motor's axis: over a 25.2 mm drop it
is nearly taut, as long as their joints in the channel allow. With the vibration sensor's ribbon,
the only wires on the moving side, they carry the same small share of the load every run while their
routes stay the same, and [calibration](bringup.md#calibrating-the-load-cell) includes it. From the
notch the channel, 6 mm wide and 8 mm deep, runs along the support's top under the cell, the leads
flat in it, untwisted, 9 mm clear of the cell. The motor's own leads, 45 mm insulated with 13 mm
bare ends, are lengthened in it, 23-41 mm from the axis, by three staggered joints under heat-shrink
3 mm across at most; where two overlap they lie stacked, 5 mm clear. The channel turns down through
the holder, where the cell's cable joins it without crossing the moving side, and runs along the
base to its edge, where the wires leave under the cage's wall; from that turn it is 10 × 8 mm, for
the cell's extension and its splice, which lies at the turn, where the cell's own 110 mm leads end.
A printed pin, 3 mm across, crosses the channel in the holder over the wires, so that a pull on a
cable outside stops short of the cell and the motor. A cable tie through the base's tie point, 5 mm
in from its edge, grips the extension's jacket, so that a pull on it stops before the splice. From
the motor to the base's edge the phase leads run about 270 mm, the cell's cable 230 mm; to
MOTOR_PLUG by the ESC, the phase leads are cut 450 mm from the motor.

**The wake probe.** The SDP810-500Pa stands barbs up in the cage on a post, its P+ barb's open end
the mouth: at the cell's top, 102 mm above the base, 15 mm from the axis across the cell's line, as
far from the seat as a 50 mm propeller's slipstream allows. As the wake contracts, it samples the
disc 20 mm out: 0.39 R of a 100 mm propeller, 0.53 R of a 75 mm, 0.82 R of a 50 mm. The bare barb
reads to 1 % within about ±20° of its axis, a sleeve coned 30° to a sharp rim, to ±28°: recommended
for the swirl's 10-30°. P-, downstream in the swirl, is tubed with the four wires down the post,
along a groove and under the wall: 600 mm of tube to its hood at the I2C block, 450 mm of wire to
TOWER_I2C_SOCKET's plug. The body covers 12-18 % of the slipstream, adding noise and some thrust,
alike every run; it stays home while the seat's screws turn, and lifts out for the quietest runs.

**The vibration sensor.** The QMI8658C's module ([pinmap.md](pinmap.md#the-qmi8658c)) lies flat
under the seat's floor, under the motor, where the motor's vibration starts: its back on the print,
its parts down, its pins towards the holder, its middle 4.8 mm off the axis, 3.5 mm clear of the
probe. Two M2 × 5 screws hold it from below in brass inserts, never foam tape, which would ring
inside its band; so held, it rings first near 5.3 kHz. No metal touches it: the seat's screw heads
stand 5 mm over its back. Its X points away from its pins, Y along them and Z out of its parts'
side: in the stand's right-handed axes, x along the cell towards the electronics, z up and y towards
the probe, these are -x, y and -z (`stand.vibration_axes`). The wake's push on the 250 mm² of the
floor and the module out of the motor's shadow, crudely 14, 6 and 3 % of the thrust at 50, 75 and
100 mm, is read with it, the same in every run of a design. Its ribbon, tied under the floor, leaves
in a flat 25 mm bow to a clip on the support's side away from the phase leads, then down it and in
its own groove, 42 mm from theirs, to the plug it shares with the SDP810's wires: cut to 500 mm.

## The motor on the cell

Drawn in [the cell's picture](#the-holder-the-cell-and-the-support). **The seat is a first idea:**
its final form is settled with the cell in hand. Whatever its form, it bears on the end block only,
keeps the motor's warmth off the cell (rated to 40 °C) and, with all it carries, stays under 50 g
([the checks](#checks)). As drawn it is one ASA print: a disc Ø18 × 9 mm on the free end, a 0.5 mm
step under it (0.2 mm is the printer's finest) clearing the beam, over a box round the end block,
open towards the holder, whose end wall keeps its floor from swaying; the floor is open under the
screw heads. Two M3 × 10 screws hold it from below through the end block's holes into brass inserts;
a 2.5 mm hex key reaches them up through the opening, the vibration sensor off, its long arm on the
phase leads' side. The motor stands on the seat on its four M2 screws, driven through the opening
first, their heads sunk in the disc, on a 12.7 mm circle (a 9 mm square: measured in assembly). All
the free end carries weighs about 20.4 g as drawn (an estimate), used below until
[bring-up](bringup.md#calibrating-the-load-cell) measures it with the cell as `moving_mass_g`.

## The cage

![The cage seen from the electronics side, and its twist lock](stand_cage.svg)

*The cage from the electronics side, microphones inside the near wall; right, a foot cut through.*

The cage is a printed ASA lattice cylinder, 300 mm across inside (320 outside) and 300 mm tall to
the lid's top, standing over the stand like an upside-down bin. Its wall is a diamond lattice 10 mm
deep, 2 mm bars at ±45° with 5 mm openings, 51 % open, with a 6 mm solid band at each end. The wall
prints whole with its feet, 290 mm tall, on a bed of 330 mm or more (the base needs 350); in ASA
about 1.5 kg, the lid 0.4 kg (estimates). A 100 mm propeller's tips are 100 mm from the wall.
**The lid**, the same lattice, sits on the top band on three clips and stays on: it catches a
propeller that comes off. The whole cage lifts off to change a propeller.

**The twist lock.** Three feet, 20 mm tall, leave a gap under the wall for the wake and the cables.
They stand 120° apart, one opposite the electronics side and none on it, and each ends in a tab
pointing in. Set down with its feet beside the three lockers on the base, inside the wall, the cage
turns 15° until each tab clicks under its locker's lip; twisted home, its microphones are on the
electronics side. Outside the wall the lockers would need a 380 mm base, larger than the 350 mm bed.

**The drop test.** Before the wall is printed, a coupon of its lattice, printed the same way, takes
a 0.5 kg mass dropped from 0.47 m onto its bars: 2.3 J, twice the 1.14 J of a 100 mm blade let go at
full throttle on 9 V. Nothing may pass through; dented or cracked bars are allowed.

## The microphones' places

![The stand from above, the electronics to the right](stand_plan.svg)

*From above, lid left out: the cables, the P- tube and the microphones are on the electronics side.*

The three microphones sit inside the wall, one above the other, on the electronics side:

| Microphone | Height above the base | Where | From the hub |
|---|---|---|---|
| MIC_TOP | 275 mm | just under the top band, on the intake side | 191 mm |
| MIC_PLANE | 150 mm | in the propeller's plane | 145 mm |
| MIC_BOTTOM | 35 mm | just over the bottom band, on the wake side | 185 mm |

Each module's port faces the motor's axis, about 5 mm in from the wall (an estimate), its edge 2 mm
clear of the nearest band; MIC_BOTTOM's port has a foam cap against the wake that leaves under the
wall. Each lead runs down the wall's outside to its plug at the perfboard beside the cage
([pinmap.md](pinmap.md#the-microphones)). MIC_TOP's needs 345 mm with the cage home, so all three
are cut to 450 mm and unplugged before the cage lifts off; to set it aside plugged in, 800 mm.

## The propeller mount

Drawn in [the cell's picture](#the-holder-the-cell-and-the-support). A collet adapter turns the
motor's 2 mm shaft into a thread, gripping the 6 mm of shaft above the bell; the short M5 one of
[the parts list](assembly.md#parts), 23 mm long (a retailer's figure), puts the propeller's plane
150 mm above the base. A printed hub needs a bore to the thread, 5 mm for M5, flat parallel faces
and about 6 mm of thickness. The propeller goes on under a washer and a lock nut, which thrust pulls
it against: check it before every experiment, holding the bell
([above](#the-holder-the-cell-and-the-support)). A usual tractor propeller goes on front face up,
turning counter-clockwise seen from above; the motor's direction is set to match at bring-up
([bringup.md](bringup.md#first-turns-and-stops)).

## Checks

**Thrust against the cell's range.** All the free end carries, 20.4 g, presses the cell down and
thrust lifts it. At the top of each window ([readme.md](readme.md#ranges-and-expected-numbers)),
with the propeller's own weight, the cell's net load is 9.0 g down at 50 mm, 24.0 g up at 75 mm and
59.6 g up at 100 mm. A 100 mm design loaded half as much again would reach the range rule, at
110.4 g of thrust, at about 14,000 RPM, below its window's top, and stop climbing there
([protocol.md](protocol.md#the-range-rule)). The most the motor can lift at 9 V, about 141 g with a
100 mm propeller (scaled from the seller's figure; an estimate), would put 117.6 g up on the cell:
past the force limit, where the board stops the motor, and under the 150 % safe overload. At the
50 g budget the range rule moves to 140 g of thrust, above any window's top: 88 g up at most.
**Ground effect.** The propeller turns 3.0, 2.0 and 1.5 diameters above the base at 50, 75 and
100 mm: the base adds about 0.17, 0.39 and 0.70 % to the thrust, the same in every run.

**Vibration.** The motor on the cell, with the 1.4 g of the cell that moves with it, is a mass on a
spring: 150-236 Hz without a propeller and 141-222 Hz with a 100 mm one (95-149 Hz at the budget),
the spread being the cell's unknown stiffness, so the shaft's or the blades' frequency crosses it in
every window (at the budget, all but 50 mm). The holder, its support short, sways at 803 and 820 Hz
across and along the cell, 702 and 717 Hz at the budget (estimates): among the three-blade tones, at
the budget the 50 mm two-blade ones too. The tap test measures them
([bringup.md](bringup.md#the-tap-test)); the setup warns of a point near one
([protocol.md](protocol.md#points)). **A rubber washer** under the motor keeps the mean thrust and
changes little: its screws clamp past it, and the cell, read ten times a second, averages these
modes away. Soft grommets would isolate but let the motor bob and rock; the tap test decides.
