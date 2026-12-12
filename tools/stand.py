#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""Draw the stand's pictures and print every number doc/stand.md quotes, and the electronics'
heights doc/assembly.md quotes.

Writes five SVG files into doc/: stand_overview.svg (the README's picture),
stand_side.svg, stand_cell.svg, stand_cage.svg and stand_plan.svg.  Lengths
are in millimetres and masses in grams.  Heights are measured up from the
base's top face; along the cell, distances run from the motor's axis towards
the electronics, the side every cable leaves the cage by.

Change a size below, run the script, and update doc/stand.md from what it
prints; never edit a drawing.  Once bring-up has weighed the motor assembly,
set MOVING_MASS_WEIGHED to it.

    python3 tools/stand.py          # from any folder

Python 3 standard library only.
"""

import math
from pathlib import Path

# ============================================================== parameters

# ---- the propellers the stand is for (doc/readme.md, Ranges and expected numbers)
DIAMETERS = (50, 75, 100)                           # mm
PROPELLER_MASS = {50: 1.0, 75: 2.0, 100: 3.0}       # g, a printed two-blade propeller (estimates)
WINDOW_TOP = {50: 23000, 75: 19800, 100: 14900}     # RPM: the top of each suggested window
WINDOW_BOTTOM = {50: 11000, 75: 5000, 100: 2800}    # RPM: the bottom of each suggested window
FULL_THROTTLE = {50: 24000, 75: 22490, 100: 18600}  # RPM at full throttle on 9 V (estimates, doc/readme.md's ranges)
WORST_THRUST = 141.0        # g: the seller's 128 g with a 100 mm propeller at 8.5 V, scaled to 9 V (estimate)
THRUST_COEFFICIENT = 0.11   # C_T, static
SPREAD = 0.5                # C_T may be off by this share either way
AIR_DENSITY = 1.2           # kg/m³
GRAVITY = 9.81              # m/s²
RANGE_PERCENT = 90          # config.json's range_percent: the range rule ends the climb at this net load
FORCE_LIMIT_PERCENT = 110   # config.json's force_limit_percent: the board stops the motor here
BLADE_MASS = 1.5            # g, one blade of a 100 mm print; it scales with the diameter cubed
BLADE_CENTRE = 0.4          # a blade's centre of mass, as a share of the radius

# ---- the cell: TAL221 100 g (HTC datasheet, via SparkFun)
CELL_RATING = 100.0         # g
CELL_SIZE = (47.0, 12.0, 6.0)   # length, width, thickness
CELL_END_BLOCK = 7.0        # each end block's length; the beam between them carries the gauges
CELL_BEAM_WIDTH = 8.0       # the beam's narrowed middle (scaled from the drawing)
CELL_HOLE_PITCH = 40.0      # from the free end's two holes to the fixed end's two
CELL_HOLE_SPACING = 6.0     # the two holes at each end, side by side across the width
CELL_SLOT_PITCH = 20.0      # the dumbbell slot's two holes
CELL_LEAD = 110.0           # the cell's own leads, from its fixed end
CELL_BEND = (0.020, 0.050)  # mm at full scale: an estimate, not in the datasheet
SAFE_OVERLOAD = 1.5         # of the rating
CELL_TEMPERATURE = 40       # °C, the top of its rated range
CELL_FREE_END = 1.4         # g of the cell that moves with its free end
CELL_MASS = 6.0             # g with its leads (estimate)

# ---- the stack on the cell's free end, from the propeller down
PROPELLER_PLANE = 150.0     # the hub's middle above the base, the same for every size
HUB = (6.0, 12.0)           # a printed hub: thickness, diameter; its bore takes the M5 thread
HUB_BORE = 5.0
SHAFT = (6.0, 2.0)          # the motor's shaft above the bell: length, diameter
FLANGE = (2.0, 12.0)        # the adapter's flange under the hub: thickness, diameter
COLLET = (9.5, 8.0)         # the adapter's collet: length, diameter
COLLET_GAP = 0.5            # the motor's bell to the collet
ADAPTER_LENGTH = 23.0       # collet end to thread end (the short Hyperion HP-ADAP-20S-P, a retailer's
                            # figure; measure the adapter used)
NUT = (4.0, 8.0)            # the M5 lock nut over a 0.5 mm washer: thickness, across flats
MOTOR = (24.0, 17.8)        # length (the longer of two listings: measure it), diameter
MOTOR_SCREWS = (4, 12.7)    # the motor's own M2 screws, from below through the seat: count, hole circle
                            # (a 9 mm square, usual for 1404 motors: measure it)
SEAT = (9.0, 18.0)          # the printed seat on the free end, the heat break: thickness, diameter
SEAT_RELIEF = 0.5           # a step under the seat over the beam, so that it bears on the end block only
                            # (0.2 mm is the printer's finest step)
SCREW_HEAD = (3.0, 5.5)     # the seat's two M3 screws, from below: head height, diameter
INSERT = (4.0, 4.6)         # an M3 brass heat-set insert in the seat: length, diameter
KEY = (2.5, 18.0)           # the hex key for the seat's screws: size, short arm (ISO 2936)
KEY_IN_HEAD = 2.0           # how far its short arm goes into a screw head's hex socket, at the deepest
                            # (ISO 4762 asks at least 1.3 mm for M3; an estimate)
THREAD_PITCH = 0.5          # M3, for the support's optional screw

# ---- the holder, the support and the base: one ASA print with the cage's three lockers
BASE_THICKNESS = 10.0
BASE_MARGIN = 8.0           # round the cage's feet, out to the base's edge
HOLDER = (45.0, 85.0, 60.0) # the post: its faces near and far from the motor's axis, its width
POCKET = (4.0, 3.0)         # the pocket for the cell's fixed end: depth, side walls
SUPPORT = (12.0, 10.0, 1.0) # the fin under the cell: width, reach past the motor's axis, gap under the cell
SLOT = (10.0, 30.0)         # across the support under the free end, for the seat's screws: length, depth
CHANNEL = (6.0, 8.0)        # the wire channel under the cell, the phase leads and their joints: width, depth
CHANNEL_MOUTH = 12.0        # from the motor's axis: the notch in the support's side where the phase leads enter
CHANNEL_DOWN = 50.0         # from the motor's axis: where the channel turns down through the holder
CHANNEL_WIDE = (10.0, 8.0)  # from that turn to the base's edge, with the cell's extension: width, depth
PIN = (85.0, 3.0)           # the printed pin across the channel: height above the base, diameter
TIE = 5.0                   # the base's tie point, from its edge, outside the wall: two slots for a cable tie
LEAD_LOOP = 25.0            # the phase leads' slack loop, from the motor to the channel
PHASE_LEAD = 1.9            # a 0.5 mm² silicone lead, across
MOTOR_LEADS = (45.0, 13.0)  # the motor's own three leads: insulated length, bare end (measured)
PHASE_JOINT = (3.0, 6.0)    # a joint lengthening a motor lead: across its heat-shrink, snug on the lead,
                            # at most; its solder lap, the bared end's length
JOINT_SLEEVE = 3.0          # the heat-shrink's reach onto the insulation either side of a joint
EXTENSION = 4.5             # the cell's shielded 4-core extension, across (estimate: measure it)
SPLICE = 7.0                # its splice to the cell's own leads under heat-shrink, across (estimate)
ASA_DENSITY = 1.07          # g/cm³
ASA_MODULUS = 2.0e9         # Pa
JOINT_SHARE = 0.5           # the base, lying on the bench, taken to halve the holder's stiffness at its foot

# ---- the motor assembly the cell carries, besides its printed seat (estimates until weighed)
MOVING_PARTS = (("motor", 7.9),
                ("2 M3 x 10 screws and the seat's 2 inserts", 2.4),
                ("the motor's M2 screws", 0.4),
                ("adapter, lock nut and washer", 3.0))
MOVING_MASS_WEIGHED = None  # g: the motor assembly as weighed at bring-up; None keeps the estimate
MOVING_BUDGET = 50.0        # g: the most the motor assembly may weigh, whatever form its seat takes

# ---- the cage: an ASA lattice cylinder with a lid, twisted onto the base
CAGE_INNER = 300.0          # diameter inside
CAGE_HEIGHT = 300.0         # the base's top to the lid's top
LATTICE = (10.0, 2.0, 5.0)  # depth, bar, opening; the bars at ±45°
BAND = 6.0                  # a solid band at each end of the wall
FOOT = (20.0, 20.0)         # height (the gap under the wall), width along the wall
FEET_ANGLES = (60.0, 180.0, 300.0)  # degrees from the electronics side: none there, where the cables leave
TAB = (8.0, 3.0)            # a foot's tab, pointing in: length, height
LOCKER = (18.0, 8.0)        # a locker on the base, inside the wall: length, height; its lip holds a tab
TWIST = 15.0                # degrees
CLIP = (24.0, 9.0)          # one of the lid's three clips, over the feet: height, width
PRINTER = (350.0, 350.0)    # the bed's side, the build height
BED_MARGIN = 5.0
DROP = (0.5, 2.0)           # the drop test: the mass in kg, and the energy as a multiple of the design energy

# ---- the microphones: on the wall's inside, one vertical line on the electronics side
MODULE = (14.0, 14.0, 5.0)  # a module's height and width, and its port's distance in from the wall (estimate)
MODULE_CLEARANCE = 2.0      # a module's edge to the nearest band
SOCKET_GAP = 45.0           # the cage's outside to the sockets at the perfboard's edge
LIFT_CLEARANCE = 20.0       # the cage's feet over the adapter's top while it is lifted off
ASIDE_GAP = 20.0            # between the base and the cage set down beside it
LEAD_LIMIT = 1000.0         # a microphone's lead (doc/pinmap.md, The microphones)
LEAD_STEP = 50.0            # the leads are cut to a multiple of this
LEAD_SLACK = 100.0          # mm: ties, bends and a hand's slack
LEADS_STAY_PLUGGED = False  # True: cut long enough to set the cage aside still plugged in; False: unplugged first

# ---- the wake probe: the SDP810-500Pa itself stands in the cage, its barbs up, screwed to a printed
#      tray on a post, and the open end of its P+ barb is the mouth.  A silicone tube on its P- barb
#      runs, with its four wires, down the post, along a groove in the base and out under the wall to
#      still air at the electronics, under a hood.  The part's sizes are Sensirion's: the SDP8xx
#      datasheet's Figure 2 (SDP81x, the tube version), linked from
#      https://sensirion.com/products/catalog/SDP810-500Pa with its STEP model.  Across the cell's
#      line, +1 is the side behind the cell in the side views, above it in the plan.
WAKE_RADIUS = 15.0          # the P+ barb's open end from the motor's axis, across the cell's line
WAKE_SIDE = 1               # the side of the cell's line the probe stands on
LEADS_SIDE = -1             # the side of the support the phase leads' notch is cut in
P_MINUS_ALONG = -1          # the side of P+ that P- lies on, along the cell: -1, towards the support's tip,
                            # puts its tube downstream of the mouth in a counter-clockwise propeller's swirl
SENSOR_BODY = (29.0, 18.0, 10.25)   # the SDP810's body: length, width, and height from its barbs' face to
                                    # its pins' face
SENSOR_BARBS = (12.6, 4.5)  # its two barbs: their axes apart, along its length; in from one long face
BARB = ((0.0, 4.0), (2.6, 4.0), (2.6, 8.0), (3.85, 8.0), (3.85, 4.0), (7.0, 4.0), (7.0, 5.2),
        (11.0, 3.5), (13.5, 3.5))  # a barb's outline, out from the face to its open end: (distance, across)
BARB_BORE = (2.0, 2.5)      # a barb's bore, and its opening, chamfered at the end
SENSOR_UNDER = 3.4          # what stands out of the pins' face, at most: the pins, 2.7 ± 0.7 mm, and the hooks, 3.3
SENSOR_PINS = (2.0, 2.75)   # its four pins: pitch, along its length; their row off its middle, away from the
                            # barbs.  From the P+ end: SDA, GND, VDD, SCL, marked "1"
SENSOR_EARS = (24.0, 2.9)   # its two holes, through it on its middle line: apart, across
SENSOR_SCREW = (2.5, 14.0)  # the M2.5 screws through them, from above into brass inserts in the tray: size, length
                            # (Sensirion asks 0.1 N m, 0.2 at most)
SENSOR_MASS = 6.0           # g, at most
SLEEVE = (6.0, 30.0, 2.5)   # the optional printed sleeve on the P+ barb's end: across, its rim sharp; the cone
                            # inside, from the rim to the barb's end, its angle across (Gracey's best open
                            # tube, NACA Report 1303, has one of 30° or less); how far it reaches over the end
OPEN_TUBE = (28.0, 20.0)    # degrees off its axis within which an open tube reads within 1 % of the dynamic
                            # pressure (NACA Report 1303): a sharp rim with a cone of 30° or less, the sleeve; a
                            # blunt end opening 0.6-0.8 of its width, the bare barb, between Gracey's tubes
                            # opening 0.125 and 0.98 of theirs, 11° and 23° (his figure 5: an estimate)
TRAY = 7.0                  # the tray under the pins' face, which the body is screwed to: thick; a recess in it
                            # takes the pins, their joints and the wires; two pockets take the hooks
JOINT = 1.5                 # a wire's soldered joint on a pin, beyond the pin's end (estimate)
POST = (10.0, 10.0, 8.0)    # the post under the tray at the P- barb: along the cell, across, its socket's depth
U_TURN = 11.5               # the P- tube's bend over to the post's outer face: its radius, to the tube's middle
WAKE_CLEARANCE = 2.0        # the least gap from the probe to a moving part or the support
WAKE_TIP = 0.9              # a share of R: a mouth centred further out would read the tip vortices
PROBE_OUT_FOR_KEY = True    # True: the probe comes out of its socket before the seat's screws are turned
KEY_LONG = 56.0             # the hex key's long arm (ISO 2936)
TUBE = (4.0, 6.0)           # the P- tube, silicone: bore (Sensirion's choice for the SDP8xx), outside
TUBE_BEND = 10.0            # the least radius the tube bends to without a kink
LEAD4 = 3.5                 # the SDP810's four wires as one round lead, across (estimate)
BORE_WALL = 1.0             # the least print round a hole or a bore
PROBE_GROOVE = (10.0, 7.0)  # the open groove in the base for the tube and the lead side by side: width, depth
I2C_IN = 100.0              # the I2C block, where the tube opens under its hood: in from the perfboard's edge
                            # facing the cage, by the INA226 (an estimate)
SENSOR_RANGE = 500.0        # Pa: the SDP810-500Pa's full scale, either way
SENSOR_FLOW = (6.17e-7, 62.0)   # Sensirion's constants for an SDP8xx's own flow: q_c in kg/s, dp_c in Pa
AIR_VISCOSITY = 1.82e-5     # Pa s, at 20 °C

# ---- the vibration sensor: a QMI8658C on its 8-pin module, flat on the holder's top on the probe's side of the
#      cell's line, its pin row across the cell near the holder's far face, held by two M2 screws through its two
#      holes into brass inserts (doc/pinmap.md, The QMI8658C).  The module's sizes are read off the listing's
#      dimensioned photograph: measure it before printing.
VIBRATION_BOARD = (21.0, 16.0, 1.6) # the module: along its pin row, across it, thick
VIBRATION_PARTS = 1.2       # its parts over the board, at most (estimate)
VIBRATION_HOLES = (2.1, 17.5, 1.8)  # its two holes: across, their centres apart along the pin row, and in from the
                                    # edge away from the pins (estimates)
VIBRATION_PADS = 1.3        # its pads' centres in from the pin edge (estimate)
VIBRATION_PIN_EDGE = 3.0    # the pin edge in from the holder's far face
VIBRATION_ACROSS = 5.0      # the module's near edge from the cell's line
VIBRATION_EDGE = 2.0        # the least print between the module and the holder's edges, the pocket or the channel
VIBRATION_MASS = (0.1, 0.7) # g: its parts; its two screws, two inserts, the ribbon's end and the solder (estimates);
                            # its board's from its size
FR4 = (1.85, 18e9)          # the module's board: g/cm³, and its modulus in Pa (estimate)
M2_INSERT = (3.0, 3.6)      # an M2 brass heat-set insert: length, diameter (estimate: measure it)
M2_SCREW = (6.0, 3.8, 1.3)  # the module's two M2 screws: length, the pan head's diameter and height
RIBBON = (4, 1.27, 0.9)     # its lead, flat ribbon of 28 AWG (3M 3302 type): cores, pitch, thickness
RIBBON_TIE = (5.0, 10.0)    # a small cable tie through two slots in the holder's far face holds the ribbon this far
                            # below the top, so that the module's pin edge stays down; the farthest from the pins it
                            # may be
RIBBON_GROOVE = (8.0, 3.0, 2.0)     # the ribbon's own groove along the base, beyond the probe's: width, depth, and the
                                    # print between the two
RIBBON_APART = 30.0         # the least distance from the phase leads and the cell's extension where it runs beside them

# ---- the room's air: an SHT45 breakout upright in a printed slot of its own, open above and below, out of the
#      electronics' box on the long side the I2C block is on, at the perfboard's height: beside the ESC, the shunt and
#      the Mini360, never above them in their rising warm air; its own lead to the I2C block's column 2 (doc/pinmap.md,
#      The SEN0253 and the SHT45).
SHT45_ALONG = 50.0          # the slot's middle along that side, in from the perfboard's edge facing the cage
SHT45_SLOT = (16.0, 10.0)   # the slot seen from above: along the side, and out from it (estimates)

# ---- the electronics beside the cage: one printed tray, clamped to the bench like the base, holds the IO board with
#      the P4 board on four short posts and, over it on four tall ones, the perfboard, its edge facing the cage
#      SOCKET_GAP from the cage; the display stands on the perfboard's far end on a printed A-frame
#      (doc/assembly.md, 4. Power).  The leads are still measured down to the bench and across to the perfboard's
#      edge or the I2C block, the perfboard's height over the bench left to their LEAD_SLACK.
PERFBOARD = (150.0, 1.6)    # the perfboard: along, from its edge facing the cage; thick
IO_BOARD = (45.0, 1.6)      # the IO board seen from the side, across its sockets (DFRobot's drawing); thick
P4_TOP = 16.0               # the P4 board's top over the IO board's: its socket, pins, board and USB-C (estimate)
ANTENNA = (11.0, 15.0)      # the Wi-Fi module's antenna under the P4 board, at its far end: its top over the IO
                            # board's (estimate); the least clearance to copper Espressif recommends
ELECTRONICS_TRAY = (3.0, 5.0, 5.0)  # the electronics' tray: its floor, the IO board's short posts, its margin round
                                    # the perfboard (estimates)
JUMPERS = (2.5, 14.0, 8.0, 5.0)     # over the IO board's top: its pins' plastic, a Dupont housing, the wire's bend (a
                                    # 5 mm radius and 3 mm straight) and room to spare, under the perfboard (estimates)
DISPLAY = (50.0, 4.4, 4.0)  # the display module in landscape: its height, its thickness without the header (LCDwiki's
                            # MSP2806), and the A-frame's face beyond it, top and bottom
EYES = (400.0, 700.0)       # a seated person's eyes over the bench and away from the display (estimates)

# ---- the pictures
ELECTRONICS = (190.0, 90.0) # the electronics' box beside the cage: along, across (a place, not a size)

# ============================================================== geometry and numbers


def below(top, thickness):
    """A (bottom, top) pair from a top and a thickness."""
    return (top - thickness, top)


def middle(pair):
    return (pair[0] + pair[1]) / 2


def cross(first, second):
    """The cross product of two vectors given as (x, y, z)."""
    return (first[1] * second[2] - first[2] * second[1], first[2] * second[0] - first[0] * second[2],
            first[0] * second[1] - first[1] * second[0])


def axis_name(vector):
    """A vector along one of the stand's axes, named as config.json's vibration_axes names it: x, -y and so on."""
    for name, component in zip("xyz", vector):
        if component > 0:
            return name
        if component < 0:
            return "-" + name
    raise ValueError("a zero vector names no axis")


def contraction(depth, radius):
    """The slipstream's radius this far below a disc of this radius, as a share of the radius it
    left the disc at.  Actuator-disc theory: the air speeds up from v at the disc to
    v (1 + z / sqrt(z² + R²)) on the axis, and a stream tube narrows as its air speeds up."""
    return math.sqrt(1 / (1 + depth / math.sqrt(depth ** 2 + radius ** 2)))


def height_gap(low, high):
    """How far apart two height ranges are; zero or less when they share some height."""
    return max(high[0] - low[1], low[0] - high[1])


def apart(across, up):
    """The gap between two parts whose nearest faces are this far apart across and up: a part
    beside another, sharing some of its height, is only as far away as across says."""
    if across <= 0 and up <= 0:
        return max(across, up)
    return math.hypot(max(across, 0.0), max(up, 0.0))


def barb_bands(face):
    """A barb as (bottom, top, radius) bands, from its face at this height to its open end; a band
    that tapers takes its larger radius, on the safe side."""
    bands = []
    for (low, low_across), (high, high_across) in zip(BARB, BARB[1:]):
        if high > low:
            bands.append((face + low, face + high, max(low_across, high_across) / 2))
    return bands


def collar(face):
    """The barb's widest part, its collar: (bottom, top) above the base."""
    widest = max(across for _, across in BARB)
    heights = [distance for distance, across in BARB if across == widest]
    return (face + min(heights), face + max(heights))


def in_key_sweep(x_pair, across_pair, grow):
    """Whether a rectangle seen from above, along the cell and across its line (unsigned, on the
    probe's side), grown by this much, meets the sweep of the hex key's long arm: from the seat's
    screw on that side, out of the support's side, as far either way as the slot's ends let it, as
    long as the arm.  Tested on a 0.5 mm grid."""
    pivot = CELL_HOLE_SPACING / 2
    swing = math.atan2(SLOT[0] / 2, SUPPORT[0] / 2 - pivot)
    low_x, high_x = min(x_pair) - grow, max(x_pair) + grow
    low_y, high_y = min(across_pair) - grow, max(across_pair) + grow
    steps_x = int(math.ceil((high_x - low_x) / 0.5))
    steps_y = int(math.ceil((high_y - low_y) / 0.5))
    for i in range(steps_x + 1):
        x = low_x + (high_x - low_x) * i / steps_x
        for j in range(steps_y + 1):
            y = low_y + (high_y - low_y) * j / steps_y - pivot
            if y > 0 and math.atan2(abs(x), y) <= swing and math.hypot(x, y) <= KEY_LONG:
                return True
    return False


def plan_overlap(first, second):
    """Whether two shapes seen from above share any area: each a ('box', x pair, across pair) or a
    ('circle', x, across, radius), across unsigned on the probe's side."""
    if first[0] == "circle" and second[0] == "box":
        first, second = second, first
    if first[0] == "box" and second[0] == "box":
        return (min(first[1][1], second[1][1]) > max(first[1][0], second[1][0])
                and min(first[2][1], second[2][1]) > max(first[2][0], second[2][0]))
    if first[0] == "box":
        _, x, y, radius = second
        nearest_x = min(max(x, first[1][0]), first[1][1])
        nearest_y = min(max(y, first[2][0]), first[2][1])
        return math.hypot(x - nearest_x, y - nearest_y) < radius
    return math.hypot(first[1] - second[1], first[2] - second[2]) < first[3] + second[3]


def layout():
    """Every height and position the pictures and the numbers use; refuses a layout that does not fit."""
    g = {}
    plane = PROPELLER_PLANE
    g["plane"] = plane
    # The stack on the cell's free end, from the propeller down: each part sits on the one below.
    g["hub"] = (plane - HUB[0] / 2, plane + HUB[0] / 2)
    g["flange"] = below(g["hub"][0], FLANGE[0])
    g["collet"] = below(g["flange"][0], COLLET[0])
    g["thread_end"] = g["collet"][0] + ADAPTER_LENGTH
    g["motor"] = below(g["collet"][0] - COLLET_GAP, MOTOR[0])
    g["seat"] = below(g["motor"][0], SEAT[0])
    g["cell"] = below(g["seat"][0], CELL_SIZE[2])
    # Under the cell: the seat's screw heads over a slot across the support, the support
    # 1 mm under the cell, and the wire channel along the support's top from its mouth,
    # a notch in the support's side past the slot.
    g["heads"] = below(g["cell"][0], SCREW_HEAD[0])
    g["support_top"] = g["cell"][0] - SUPPORT[2]
    g["slot"] = (SLOT[0] / 2, g["support_top"] - SLOT[1])                    # half-length, floor
    g["channel"] = below(g["support_top"], CHANNEL[1])
    g["pocket"] = (g["cell"][0], g["cell"][0] + POCKET[0])                     # floor, rim
    # Along the cell: the free end's holes on the motor's axis, the fixed end's a pitch away.
    half = CELL_END_BLOCK / 2
    g["cell_x"] = (-half, CELL_HOLE_PITCH + half)
    g["free_end_x"] = (-half, half)
    g["fixed_end_x"] = (CELL_HOLE_PITCH - half, CELL_HOLE_PITCH + half)
    g["pocket_x"] = (g["fixed_end_x"][0], g["fixed_end_x"][1] + POCKET[1])
    g["support_x"] = (-SUPPORT[1], HOLDER[0])
    g["mouth_x"] = (CHANNEL_MOUTH - CHANNEL[0] / 2, CHANNEL_MOUTH + CHANNEL[0] / 2)
    # The motor's own leads end in the channel: the phase wire lengthens them there.  Each joint
    # is a solder lap where a lead's insulation ends, under heat-shrink that reaches onto the
    # insulation either side.  Two of the leads are cut back by one lap and by two, so that the
    # laps follow one another; neighbouring sleeves overlap, so two joints may lie stacked.
    # The uncut lead's lap, the last, begins where its insulation ends.
    shortest = MOTOR_LEADS[0] - 2 * PHASE_JOINT[1]
    g["joints_x"] = (CHANNEL_MOUTH + shortest - LEAD_LOOP,
                     CHANNEL_MOUTH + MOTOR_LEADS[0] + PHASE_JOINT[1] - LEAD_LOOP)
    # Down through the holder and along the base the channel is wider: CHANNEL_WIDE's width
    # across the holder, its depth along the cell.
    g["down_x"] = (CHANNEL_DOWN - CHANNEL_WIDE[1] / 2, CHANNEL_DOWN + CHANNEL_WIDE[1] / 2)
    g["base_groove"] = -CHANNEL_WIDE[1] / 2     # the wires' height in the base's groove
    # The cage, and the base: the smallest 10 mm step that keeps BASE_MARGIN round the wall.
    g["inner"] = CAGE_INNER / 2
    g["outer"] = g["inner"] + LATTICE[0]
    g["lid"] = below(CAGE_HEIGHT, LATTICE[0])
    g["wall"] = (FOOT[0], g["lid"][0])
    g["bands"] = ((FOOT[0], FOOT[0] + BAND), below(g["lid"][0], BAND))
    g["base_half"] = 5 * math.ceil(2 * (g["outer"] + BASE_MARGIN) / 10)
    # The microphones' ports: the highest place on the wall, the propeller's plane, the lowest.
    rise = MODULE_CLEARANCE + MODULE[0] / 2
    g["port"] = g["inner"] - MODULE[2]
    g["microphones"] = (("MIC_TOP", g["bands"][1][0] - rise), ("MIC_PLANE", plane),
                        ("MIC_BOTTOM", g["bands"][0][1] + rise))
    # The wake probe: the SDP810 itself, barbs up, screwed by its ears to a tray, the tray on a post,
    # the post in a socket in the base; one print, the tray and the post.  Heights: the P+ barb's open
    # end, the mouth, at the cell's top; down the barb to the barbs' face; the body; its pins' face,
    # with the pins and hooks under it in the tray's recess; the tray.  Along the cell: P+ on the
    # motor's axis, P- SENSOR_BARBS[0] from it on the side P_MINUS_ALONG gives.  Across the cell's
    # line the distances are unsigned, WAKE_SIDE giving the side: the barbs on WAKE_RADIUS, the body's
    # long face nearer the line SENSOR_BARBS[1] nearer still, so that the body lies beyond the barbs.
    g["wake_mouth"] = g["cell"][1]
    g["wake_depth"] = plane - g["wake_mouth"]
    g["barb_face"] = g["wake_mouth"] - BARB[-1][0]
    g["sensor"] = below(g["barb_face"], SENSOR_BODY[2])
    g["sensor_under"] = g["sensor"][0] - SENSOR_UNDER
    g["tray"] = below(g["sensor"][0], TRAY)
    g["minus_x"] = P_MINUS_ALONG * SENSOR_BARBS[0]
    body_x = g["minus_x"] / 2
    g["sensor_x"] = (body_x - SENSOR_BODY[0] / 2, body_x + SENSOR_BODY[0] / 2)
    g["sensor_across"] = (WAKE_RADIUS - SENSOR_BARBS[1], WAKE_RADIUS - SENSOR_BARBS[1] + SENSOR_BODY[1])
    g["pins_across"] = middle(g["sensor_across"]) + SENSOR_PINS[1]
    g["pins_x"] = []
    for step in (-1.5, -0.5, 0.5, 1.5):          # SDA, GND, VDD, SCL, from the P+ end
        g["pins_x"].append(body_x + P_MINUS_ALONG * step * SENSOR_PINS[0])
    g["collar"] = collar(g["barb_face"])
    # The optional sleeve over the P+ barb's end: its cone runs from its sharp rim down to the barb's
    # end at SLEEVE[1] across, so the rim stands that much higher.
    tip = BARB[-1][1]
    g["sleeve"] = (g["wake_mouth"] - SLEEVE[2],
                   g["wake_mouth"] + (SLEEVE[0] - tip) / 2 / math.tan(math.radians(SLEEVE[1] / 2)))
    # The P- tube: pushed onto its barb as far as the collar, then over in a half circle to the post's
    # outer face, the side away from the cell's line, down it, and bent along the base into the
    # groove, open on top, from the post to the base's edge, the tube on its side nearer the line and
    # the lead beside it.  The post stands under the tray's far edge at the P- barb, inside the tube.
    g["tube_down"] = WAKE_RADIUS + 2 * U_TURN
    g["u_top"] = g["wake_mouth"] + U_TURN + TUBE[1] / 2
    g["post_x"] = (g["minus_x"] - POST[0] / 2, g["minus_x"] + POST[0] / 2)
    g["post_across"] = (g["tube_down"] - TUBE[1] / 2 - POST[1], g["tube_down"] - TUBE[1] / 2)
    g["groove_across"] = (g["post_across"][1], g["post_across"][1] + PROBE_GROOVE[0])
    g["tube_z"] = TUBE[1] / 2 - PROBE_GROOVE[1]
    g["lead_across"] = g["groove_across"][1] - LEAD4 / 2
    g["lead_z"] = LEAD4 / 2 - PROBE_GROOVE[1]
    # The hex key's long arm, under the seat's screw heads: at its highest the short arm's tip is in a
    # head; at its lowest the screw has backed out of its insert.
    g["key_top"] = g["heads"][0] + KEY_IN_HEAD - KEY[1] + KEY[0]
    g["key_band"] = (g["key_top"] - KEY[0] - INSERT[0], g["key_top"])
    g["lift"] = POST[2] + 2                      # the probe lifted out of its socket, and 2 mm more
    # The vibration sensor on the holder's top, across the cell's line on the probe's side like the probe, the
    # distances unsigned: its pin edge VIBRATION_PIN_EDGE in from the far face, its pin row across the cell from
    # VIBRATION_ACROSS out, and its two holes along the edge away from the pins.
    g["vibration_x"] = (HOLDER[1] - VIBRATION_PIN_EDGE - VIBRATION_BOARD[1], HOLDER[1] - VIBRATION_PIN_EDGE)
    g["vibration_across"] = (VIBRATION_ACROSS, VIBRATION_ACROSS + VIBRATION_BOARD[0])
    g["vibration_z"] = (g["pocket"][0], g["pocket"][0] + VIBRATION_BOARD[2])
    g["vibration_pads"] = g["vibration_x"][1] - VIBRATION_PADS
    holes_x, holes_across = g["vibration_x"][0] + VIBRATION_HOLES[2], middle(g["vibration_across"])
    g["vibration_holes"] = ((holes_x, holes_across - VIBRATION_HOLES[1] / 2),
                            (holes_x, holes_across + VIBRATION_HOLES[1] / 2))
    g["vibration_near"] = math.hypot(g["vibration_x"][0], g["vibration_across"][0])
    # Every propeller's slipstream at the height of the module's parts, where it is widest over the module.
    parts_top = g["vibration_z"][1] + VIBRATION_PARTS
    g["vibration_slipstream"] = []
    for d in DIAMETERS:
        g["vibration_slipstream"].append(d / 2 * contraction(plane - parts_top, d / 2))
    # Its ribbon: from the pads over the pin edge to the far face, tied there, down it at the module's middle, out
    # along the base's top at the far face's foot, flat across the probe's groove, then in a groove of its own,
    # RIBBON_GROOVE[2] beyond the probe's, to the base's edge.
    g["ribbon_across"] = middle(g["vibration_across"])
    g["ribbon_groove"] = (g["groove_across"][1] + RIBBON_GROOVE[2],
                          g["groove_across"][1] + RIBBON_GROOVE[2] + RIBBON_GROOVE[0])
    g["ribbon_turn"] = HOLDER[1] + RIBBON_GROOVE[0] / 2     # the leg across the base, along the far face's foot
    g["ribbon_tie"] = g["pocket"][0] - RIBBON_TIE[0]
    # The electronics, heights above the base's top: the tray on the bench, the IO board on its short posts, the
    # perfboard JUMPERS over the IO board, to a whole millimetre; the display's face tilted back from vertical
    # by the angle at which a seated person's eyes look down on it.
    g["perfboard_x"] = (g["outer"] + SOCKET_GAP, g["outer"] + SOCKET_GAP + PERFBOARD[0])
    io_top = -BASE_THICKNESS + ELECTRONICS_TRAY[0] + ELECTRONICS_TRAY[1] + IO_BOARD[1]
    g["io_board"] = below(io_top, IO_BOARD[1])
    jumpers = 0.0
    for length in JUMPERS:
        jumpers += length
    g["jumpers"] = jumpers
    g["rise"] = math.ceil(jumpers)
    g["perfboard"] = (g["io_board"][1] + g["rise"], g["io_board"][1] + g["rise"] + PERFBOARD[1])
    g["tilt"] = math.degrees(math.atan2(EYES[0], EYES[1]))
    # The SHT45's slot beside the perfboard: its middle along the cell's line from the motor's axis.
    g["sht45_x"] = g["perfboard_x"][0] + SHT45_ALONG

    failures = []
    # The slot: room round the heads, a tip left beyond it, and depth for the key's short arm
    # under a head while the screw backs out of its insert.
    if g["slot"][0] < SCREW_HEAD[1] / 2 + 1:
        failures.append("the slot under the free end does not clear the seat's screw heads")
    if g["support_x"][0] > -g["slot"][0] - 3:
        failures.append("the support's tip beyond the slot is thinner than 3 mm")
    if g["slot"][1] > g["heads"][0] - (KEY[1] + KEY[0] + INSERT[0]):
        failures.append("the slot is too shallow for the hex key's short arm under a screw")
    # The phase leads: no lead under the seat's screws, and flat in the channel, 3 mm clear of the cell.
    if g["mouth_x"][0] < max(g["slot"][0] + 2, SEAT[1] / 2):
        failures.append("the channel's mouth is not past the slot and the seat")
    if 3 * PHASE_LEAD > CHANNEL[0]:
        failures.append("the three phase leads do not lie flat side by side in the channel")
    if g["channel"][0] + PHASE_LEAD + 3 > g["cell"][0]:
        failures.append("the phase leads come within 3 mm of the cell")
    # The joints, their heat-shrink included, lie in the channel between its notch and its turn
    # down.  The three sleeves may not meet at one point, and where two overlap they lie one over
    # the other, beside the third lead, still 3 mm under the cell.
    if (g["joints_x"][0] - JOINT_SLEEVE < g["mouth_x"][1]
            or g["joints_x"][1] + JOINT_SLEEVE > g["down_x"][0]):
        failures.append("the motor leads' joints are not all between the channel's notch and its turn down")
    if PHASE_JOINT[1] + 2 * JOINT_SLEEVE > 2 * PHASE_JOINT[1]:
        failures.append("the three joints' heat-shrink meets at one point")
    if PHASE_JOINT[0] + PHASE_LEAD > CHANNEL[0]:
        failures.append("a joint and a lead do not pass side by side in the channel")
    if g["channel"][0] + 2 * PHASE_JOINT[0] + 3 > g["cell"][0]:
        failures.append("two joints stacked come within 3 mm of the cell")
    if not 0 < PIN[0] < g["channel"][0]:
        failures.append("the pin is not in the channel's part down the holder")
    if g["down_x"][0] < g["fixed_end_x"][1] or g["down_x"][1] > HOLDER[1]:
        failures.append("the channel does not turn down inside the holder, past the cell's fixed end")
    if CHANNEL_WIDE[1] > BASE_THICKNESS - 2:
        failures.append("the channel along the base leaves its floor thinner than 2 mm")
    if SPLICE + PHASE_LEAD > CHANNEL_WIDE[0] or SPLICE > CHANNEL_WIDE[1]:
        failures.append("the extension's splice and a phase lead do not pass side by side")
    heights = sorted(z for _, z in g["microphones"])
    for lower, upper in zip(heights, heights[1:]):
        if upper - lower < MODULE[0] + 1:
            failures.append("two microphones overlap on the wall")
    if g["wall"][1] > PRINTER[1]:
        failures.append("the wall with its feet is taller than the printer")
    if 2 * g["outer"] + 2 * BED_MARGIN > PRINTER[0] or 2 * g["base_half"] + 2 * BED_MARGIN > PRINTER[0]:
        failures.append("the wall or the base does not fit the bed")
    if math.hypot(HOLDER[1], HOLDER[2] / 2) > g["inner"] - 1 - LOCKER[0] - 5:
        failures.append("the holder reaches the cage's lockers")
    # The wake probe stands on the static side and touches nothing that moves: its P+ barb, and the
    # sleeve when fitted, beside the seat, the cell and the motor; the P- tube's bend beside the seat
    # and the motor; the body and the tray beside the support, under the cell's height.  The phase
    # leads come down on the support's other side.
    sleeve_radius = SLEEVE[0] / 2
    widest = max(across for _, across in BARB) / 2
    bend_in = math.hypot(g["minus_x"], WAKE_RADIUS) - TUBE[1] / 2      # the P- tube's nearest to the axis
    bend_z = (g["collar"][1], g["u_top"])
    seat_gaps, cell_gaps, motor_gaps = [], [], []
    for low, high, radius in barb_bands(g["barb_face"]) + [(g["sleeve"][0], g["sleeve"][1], sleeve_radius)]:
        seat_gaps.append(apart(WAKE_RADIUS - radius - SEAT[1] / 2, height_gap((low, high), g["seat"])))
        cell_gaps.append(apart(WAKE_RADIUS - radius - CELL_SIZE[1] / 2, height_gap((low, high), g["cell"])))
        motor_gaps.append(apart(WAKE_RADIUS - radius - MOTOR[1] / 2, height_gap((low, high), g["motor"])))
    seat_gaps.append(apart(bend_in - SEAT[1] / 2, height_gap(bend_z, g["seat"])))
    motor_gaps.append(apart(bend_in - MOTOR[1] / 2, height_gap(bend_z, g["motor"])))
    cell_gaps.append(apart(g["sensor_across"][0] - CELL_SIZE[1] / 2, height_gap(g["sensor"], g["cell"])))
    probe_z = (-POST[2], g["barb_face"])                     # the post's foot to the body's top
    g["wake_gaps"] = (("seat", min(seat_gaps)), ("cell", min(cell_gaps)), ("motor", min(motor_gaps)),
                      ("support", apart(g["sensor_across"][0] - SUPPORT[0] / 2,
                                        height_gap(probe_z, (0.0, g["support_top"])))))
    for name, gap in g["wake_gaps"]:
        if gap < WAKE_CLEARANCE:
            failures.append(f"the wake probe comes within {WAKE_CLEARANCE:g} mm of the {name}")
    if WAKE_SIDE == LEADS_SIDE:
        failures.append("the wake probe stands on the phase leads' side, where it meets their loop")
    # A propeller turning counter-clockwise, seen from above, swirls its wake the same way: on the
    # probe's side the air passes the mouth going towards -WAKE_SIDE along the cell.  P- and its tube
    # stand downstream, where their own wake misses the mouth.
    if P_MINUS_ALONG != -WAKE_SIDE:
        failures.append("the P- barb's tube stands upstream of the mouth in a counter-clockwise propeller's swirl")
    # The hex key's long arm sweeps a fan, at the heights key_band gives, out of the support's side.
    # Whatever of the probe lies in it keeps the key out: then the probe comes out of its socket before
    # the seat's screws are turned.
    low_parts = ((g["sensor_x"], g["sensor_across"], (g["tray"][0], g["sensor"][1])),
                 (g["post_x"], g["post_across"], (-POST[2], g["tray"][1])))
    g["key_blocked"] = False
    for x_pair, across_pair, z_pair in low_parts:
        if height_gap(z_pair, g["key_band"]) < WAKE_CLEARANCE and in_key_sweep(x_pair, across_pair, KEY[0] / 2):
            g["key_blocked"] = True
    if g["key_blocked"] and not PROBE_OUT_FOR_KEY:
        failures.append("the wake probe stands in the hex key's swing")
    # It lifts straight out of its socket, by g["lift"], with nothing of the stand over any part of it
    # in that height: each part seen from above against the seat, the motor, the largest propeller,
    # the cell and the seat's screws, whose bottoms the lift must not reach.
    probe_shapes = ((("box", g["sensor_x"], g["sensor_across"]), g["barb_face"]),
                    (("circle", 0.0, WAKE_RADIUS, max(widest, sleeve_radius)), g["sleeve"][1]),
                    (("circle", g["minus_x"], WAKE_RADIUS, widest), g["wake_mouth"]),
                    (("box", (g["minus_x"] - TUBE[1] / 2, g["minus_x"] + TUBE[1] / 2),
                      (WAKE_RADIUS - TUBE[1] / 2, g["tube_down"] + TUBE[1] / 2)), g["u_top"]),
                    (("box", g["post_x"], g["post_across"]), g["tray"][1]))
    heads = (CELL_HOLE_SPACING + SCREW_HEAD[1]) / 2
    stand_shapes = (("the seat", ("circle", 0.0, 0.0, SEAT[1] / 2), g["seat"][0]),
                    ("the motor", ("circle", 0.0, 0.0, MOTOR[1] / 2), g["motor"][0]),
                    ("a propeller", ("circle", 0.0, 0.0, max(DIAMETERS) / 2), g["hub"][0]),
                    ("the cell", ("box", g["cell_x"], (-CELL_SIZE[1] / 2, CELL_SIZE[1] / 2)), g["cell"][0]),
                    ("the seat's screws", ("box", (-SCREW_HEAD[1] / 2, SCREW_HEAD[1] / 2), (-heads, heads)),
                     g["heads"][0]))
    for shape, top in probe_shapes:
        for name, other, bottom in stand_shapes:
            message = f"the wake probe does not lift out of its socket from under {name}"
            if plan_overlap(shape, other) and bottom < top + g["lift"] and message not in failures:
                failures.append(message)
    # Its mouth samples every propeller's slipstream, bare and with the sleeve: inside its edge,
    # outside the shadow of the hub and the motor under it, and short of the tip.  The tip check
    # takes the mouth's centre: with the sleeve, a 50 mm propeller's rim nears its slipstream's edge.
    for name, height, opening in (("the barb's", g["wake_mouth"], BARB_BORE[1]),
                                  ("the sleeve's", g["sleeve"][1], SLEEVE[0])):
        for d in DIAMETERS:
            share = contraction(plane - height, d / 2)
            if WAKE_RADIUS + opening / 2 > d / 2 * share:
                failures.append(f"a {d} mm propeller's slipstream misses {name} mouth's outer edge")
            if (WAKE_RADIUS - opening / 2) / share < max(HUB[1], MOTOR[1]) / 2:
                failures.append(f"{name} mouth samples the shadow of a {d} mm propeller's hub and the motor")
            if WAKE_RADIUS / share > WAKE_TIP * d / 2:
                failures.append(f"{name} mouth samples a {d} mm propeller's tip")
    # The sleeve: a cone 30° across or less from its sharp rim to the barb's end, a wall round the
    # end, gripping only the end's straight part.
    straight = 0.0
    if BARB[-1][1] == BARB[-2][1]:
        straight = BARB[-1][0] - BARB[-2][0]
    if SLEEVE[1] > 30 or (SLEEVE[0] - tip) / 2 < BORE_WALL or not 0 < SLEEVE[2] <= straight:
        failures.append("the sleeve is not a cone of 30° or less round the barb's end, on its straight part")
    # The tray's recess takes the pins and their joints over a 2 mm floor; the post carries the tray's
    # far edge, and the lead passes through its top to its outer face; the tube bends over to it
    # without a kink.
    if TRAY < SENSOR_UNDER + JOINT + 2:
        failures.append("the tray's recess does not take the pins and their joints over a 2 mm floor")
    if not SENSOR_BODY[2] + 2 <= SENSOR_SCREW[1] <= SENSOR_BODY[2] + TRAY - 1:
        failures.append("the SDP810's screws do not reach 2 mm into the tray, or come out under it")
    if g["post_across"][0] > g["sensor_across"][1] - 2 or LEAD4 + 2 * BORE_WALL > POST[0]:
        failures.append("the post does not reach 2 mm under the tray, or the lead does not pass through its top")
    if U_TURN < TUBE_BEND:
        failures.append("the P- tube bends over to the post tighter than it can without a kink")
    # The groove: the tube and the lead side by side in it, the base's floor 2 mm under it and under
    # the post's socket; it passes the holder's side with 1 mm of print, and 3 mm from the wire
    # channel's tie slots, CHANNEL_WIDE's width and 2 mm either side, as the plan draws them.
    if TUBE[1] + LEAD4 + 0.5 > PROBE_GROOVE[0] or max(TUBE[1], LEAD4) + 0.5 > PROBE_GROOVE[1]:
        failures.append("the P- tube and the lead do not lie side by side in their groove")
    if max(PROBE_GROOVE[1], POST[2]) > BASE_THICKNESS - 2:
        failures.append("the probe's groove or its post's socket leaves the base's floor thinner than 2 mm")
    if g["groove_across"][0] < max(HOLDER[2] / 2 + 1, CHANNEL_WIDE[0] / 2 + 2 + 3):
        failures.append("the probe's groove passes the holder with under 1 mm of print, or the tie slots within 3 mm")
    # The vibration sensor: VIBRATION_EDGE inside the holder's top, and as far from the pocket and from the channel's
    # turn down through the holder; its inserts in solid print, BORE_WALL from the channel and the holder's faces;
    # its screws long enough to pass through their inserts; outside every slipstream, by WAKE_CLEARANCE.
    module = ("box", g["vibration_x"], g["vibration_across"])
    if (g["vibration_x"][0] < HOLDER[0] + VIBRATION_EDGE or g["vibration_x"][1] > HOLDER[1] - VIBRATION_EDGE
            or g["vibration_across"][1] > HOLDER[2] / 2 - VIBRATION_EDGE):
        failures.append(f"the vibration sensor is not {VIBRATION_EDGE:g} mm inside the holder's top")
    pocket_across = CELL_SIZE[1] / 2 + POCKET[1] + VIBRATION_EDGE
    turn_across = CHANNEL_WIDE[0] / 2 + VIBRATION_EDGE
    for name, x_pair, across_pair in (("the pocket", g["pocket_x"], (-pocket_across, pocket_across)),
                                      ("the channel's turn down", g["down_x"], (-turn_across, turn_across))):
        grown = ("box", (x_pair[0] - VIBRATION_EDGE, x_pair[1] + VIBRATION_EDGE), across_pair)
        if plan_overlap(module, grown):
            failures.append(f"the vibration sensor comes within {VIBRATION_EDGE:g} mm of {name}")
    turn = ("box", g["down_x"], (-CHANNEL_WIDE[0] / 2, CHANNEL_WIDE[0] / 2))
    message = "an M2 insert under the vibration sensor is not in solid print"
    for x, across in g["vibration_holes"]:
        reach = M2_INSERT[1] / 2 + BORE_WALL
        if (plan_overlap(("circle", x, across, reach), turn) or x - reach < HOLDER[0] or x + reach > HOLDER[1]
                or across + reach > HOLDER[2] / 2) and message not in failures:
            failures.append(message)
    if M2_SCREW[0] - VIBRATION_BOARD[2] < M2_INSERT[0]:
        failures.append("the vibration sensor's M2 screws do not pass through their inserts")
    for d, edge in zip(DIAMETERS, g["vibration_slipstream"]):
        if edge + WAKE_CLEARANCE > g["vibration_near"]:
            failures.append(f"the vibration sensor stands in a {d} mm propeller's slipstream")
    # Its ribbon: tied within RIBBON_TIE[1] of the pins; flat in its groove over 2 mm of floor; RIBBON_APART from the
    # phase leads and the cell's extension where it runs beside them, down the far face from their turn inside the
    # holder and along the base from their channel, and never in that channel; flat over the probe's tube and lead,
    # which lie under the base's top.
    width = RIBBON[0] * RIBBON[1]
    if VIBRATION_PIN_EDGE + RIBBON_TIE[0] > RIBBON_TIE[1]:
        failures.append(f"the ribbon is tied down more than {RIBBON_TIE[1]:g} mm from the vibration sensor's pins")
    if width + 0.5 > RIBBON_GROOVE[0] or RIBBON[2] > RIBBON_GROOVE[1] or RIBBON_GROOVE[1] > BASE_THICKNESS - 2:
        failures.append("the ribbon's groove does not take it flat over 2 mm of floor")
    if (HOLDER[1] - g["down_x"][1] < RIBBON_APART or g["ribbon_groove"][0] - CHANNEL_WIDE[0] / 2 < RIBBON_APART
            or g["ribbon_across"] - width / 2 < CHANNEL_WIDE[0] / 2):
        failures.append(f"the ribbon runs within {RIBBON_APART:g} mm of the phase leads, or into their channel")
    if g["tube_z"] + TUBE[1] / 2 > 0 or g["lead_z"] + LEAD4 / 2 > 0:
        failures.append("the ribbon does not lie flat over the probe's tube and lead")
    # The SHT45's slot: beside the perfboard along its whole length.
    if not SHT45_SLOT[0] / 2 <= SHT45_ALONG <= PERFBOARD[0] - SHT45_SLOT[0] / 2:
        failures.append("the SHT45's slot does not stand beside the perfboard")
    # The electronics: the perfboard's copper ANTENNA[1] or more over the Wi-Fi module's antenna.
    if g["rise"] - ANTENNA[0] < ANTENNA[1]:
        failures.append(f"the perfboard's copper comes within {ANTENNA[1]:g} mm of the Wi-Fi antenna")
    if failures:
        raise SystemExit("stand.py: " + "; ".join(failures))
    return g


def newtons(grams):
    return grams / 1000 * GRAVITY


def thrust(diameter, rpm, coefficient=THRUST_COEFFICIENT):
    """Static thrust in grams: T = C_T ρ n² D⁴, n in revolutions per second, D in metres."""
    n = rpm / 60
    return coefficient * AIR_DENSITY * n ** 2 * (diameter / 1000) ** 4 / GRAVITY * 1000


def speed_for(diameter, grams, coefficient):
    """The RPM at which a propeller gives this thrust: the thrust law solved for n."""
    return math.sqrt(newtons(grams) / (coefficient * AIR_DENSITY * (diameter / 1000) ** 4)) * 60


def frequency(stiffness, grams):
    """A mass on a spring, in Hz."""
    return math.sqrt(stiffness / (grams / 1000)) / (2 * math.pi)


def shortfall(length, pressure):
    """How much lower a flow-through SDP8xx reads, as a share of its reading, through tubes of this
    length in mm (both barbs' together) and TUBE's bore, at this pressure in Pa.  The sensor needs a
    small flow, which loses pressure along the tube (Hagen-Poiseuille's law): Sensirion's formula,
    in its differential pressure engineering guide, section 4.2.2,
    https://sensirion.com/media/documents/C3059EE6/667E9FD4/DP_AN_Engineering_Guide_V1.0.pdf"""
    flow, reference = SENSOR_FLOW
    loss = 64 * length / 1000 * AIR_VISCOSITY * flow / (math.pi * (TUBE[0] / 1000) ** 4 * AIR_DENSITY * pressure)
    epsilon = -loss * (math.sqrt(1 + 8 * pressure / reference) - 1)
    return 1 / (1 + epsilon) - 1


def sampling(height, opening, diameter):
    """Where a mouth this high, its opening this wide, samples a propeller of this diameter: its depth
    below the disc in radii, the radius on the disc its air came through and that radius's share of
    R, the shares at the opening's two edges, and the slipstream's edge at its height."""
    radius = diameter / 2
    depth = PROPELLER_PLANE - height
    share = contraction(depth, radius)
    return (depth / radius, WAKE_RADIUS / share, WAKE_RADIUS / share / radius,
            (WAKE_RADIUS - opening / 2) / share / radius, (WAKE_RADIUS + opening / 2) / share / radius,
            radius * share)


def covered(boxes, edge):
    """The area in mm² of these boxes together, seen from above, (x pair, across pair) each, that lies
    inside a circle of this radius round the motor's axis: counted on a 0.25 mm grid."""
    step = 0.25
    low_x, high_x = min(min(x) for x, _ in boxes), max(max(x) for x, _ in boxes)
    low_y, high_y = min(min(y) for _, y in boxes), max(max(y) for _, y in boxes)
    count = 0
    for i in range(int(round((high_x - low_x) / step))):
        x = low_x + (i + 0.5) * step
        for j in range(int(round((high_y - low_y) / step))):
            y = low_y + (j + 0.5) * step
            if math.hypot(x, y) > edge:
                continue
            for x_pair, y_pair in boxes:
                if min(x_pair) <= x <= max(x_pair) and min(y_pair) <= y <= max(y_pair):
                    count += 1
                    break
    return count * step * step


def figures(g, budget=False):
    """Every number the page quotes, computed once: for the motor assembly as estimated or weighed,
    or, with budget, for the heaviest it may be (MOVING_BUDGET)."""
    f = {}
    largest = max(DIAMETERS)

    # The moving parts: the seat from its size, the rest as listed, until weighed.
    seat = math.pi * (SEAT[1] / 2) ** 2 * SEAT[0] * ASA_DENSITY / 1000
    f["parts"] = (("seat, ASA, from its size", seat),) + MOVING_PARTS
    f["estimate"] = 0.0
    for _, grams in f["parts"]:
        f["estimate"] += grams
    if budget:
        f["moving"], f["moving_source"] = MOVING_BUDGET, "the budget"
    elif MOVING_MASS_WEIGHED is None:
        f["moving"], f["moving_source"] = f["estimate"], "an estimate until weighed"
    else:
        f["moving"], f["moving_source"] = MOVING_MASS_WEIGHED, "weighed"

    # The support's gap against the cell's bend: the moving parts already press
    # the free end down; the safe overload lies a little further.
    rest = f["moving"] / CELL_RATING
    f["rest"] = (rest * CELL_BEND[0], rest * CELL_BEND[1])
    f["to_overload"] = ((SAFE_OVERLOAD - rest) * CELL_BEND[0], (SAFE_OVERLOAD - rest) * CELL_BEND[1])
    f["gap_scale"] = (SUPPORT[2] / CELL_BEND[1], SUPPORT[2] / CELL_BEND[0])
    f["twentieth"] = THREAD_PITCH / 20
    # The hex key in the slot, each screw worked from its own side: the long arm leaves the
    # support's side and swings either way until it meets the slot's ends.
    f["key_swing"] = math.degrees(math.atan2(g["slot"][0], SUPPORT[0] / 2 - CELL_HOLE_SPACING / 2))

    # Thrust against the cell's range: the net load is thrust less the moving
    # parts and the propeller, upward positive.  The board's rules take the bare
    # moving mass, leaving the propeller out, on the safe side.
    f["range_thrust"] = RANGE_PERCENT / 100 * CELL_RATING + f["moving"]
    f["force_thrust"] = FORCE_LIMIT_PERCENT / 100 * CELL_RATING + f["moving"]
    heavy = THRUST_COEFFICIENT * (1 + SPREAD)
    f["thrust"] = {}
    for d in DIAMETERS:
        preload = f["moving"] + PROPELLER_MASS[d]
        top = thrust(d, WINDOW_TOP[d])
        f["thrust"][d] = (top, top - preload, thrust(d, WINDOW_TOP[d], heavy))
    f["heavy_range_rpm"] = speed_for(largest, f["range_thrust"], heavy)
    f["worst_net"] = WORST_THRUST - f["moving"] - PROPELLER_MASS[largest]

    # Ground effect at constant power (Cheeseman and Bennett): T / T∞ = 1 / (1 - (R / 4h)²).
    f["ground"] = {}
    for d in DIAMETERS:
        f["ground"][d] = (g["plane"] / d, (1 / (1 - (d / 2 / (4 * g["plane"])) ** 2) - 1) * 100)

    # Vibration.  The holder's section is its post and the support beside it,
    # one print; the free end's load acts a lever from the section's centroid,
    # so the holder tilts by M h / E I and the free end drops the tilt times the lever.
    sections = (((HOLDER[0], HOLDER[1]), HOLDER[2]), (g["support_x"], SUPPORT[0]))
    area, first_moment = 0.0, 0.0
    for (low, high), width in sections:
        area += (high - low) * width
        first_moment += (high - low) * width * middle((low, high))
    centroid = first_moment / area
    along, across = 0.0, 0.0
    for (low, high), width in sections:
        length = high - low
        along += width * length ** 3 / 12 + length * width * (middle((low, high)) - centroid) ** 2
        across += length * width ** 3 / 12
    height = g["pocket"][0] / 1000
    f["holder"] = ASA_MODULUS * along * 1e-12 / ((centroid / 1000) ** 2 * height) * JOINT_SHARE
    f["cell_stiffness"] = (newtons(CELL_RATING) / (CELL_BEND[1] / 1000), newtons(CELL_RATING) / (CELL_BEND[0] / 1000))
    f["modes"] = {}
    for d in (None,) + DIAMETERS:
        mass = f["moving"] + CELL_FREE_END
        if d is not None:
            mass += PROPELLER_MASS[d]
        pair = []
        for k in f["cell_stiffness"]:
            pair.append(frequency(1 / (1 / k + 1 / f["holder"]), mass))
        f["modes"][d] = pair
    # The holder swaying with what it carries; a cantilever's own mass counts 33/140 at its top.
    top_mass = CELL_MASS + f["moving"] + PROPELLER_MASS[largest] + 33 / 140 * area * g["pocket"][0] * ASA_DENSITY / 1000
    sway_stiffness = (3 * ASA_MODULUS * across * 1e-12 / height ** 3 * JOINT_SHARE,
                      3 * ASA_MODULUS * along * 1e-12 / height ** 3 * JOINT_SHARE)
    f["sway"] = (frequency(sway_stiffness[0], top_mass), frequency(sway_stiffness[1], top_mass))
    # And with the vibration sensor on the holder's top: its board from its size, its parts and fixings as listed.
    f["vibration_board"] = VIBRATION_BOARD[0] * VIBRATION_BOARD[1] * VIBRATION_BOARD[2] / 1000 * FR4[0]
    f["vibration_mass"] = f["vibration_board"]
    for grams in VIBRATION_MASS:
        f["vibration_mass"] += grams
    loaded = top_mass + f["vibration_mass"]
    f["sway_sensor"] = (frequency(sway_stiffness[0], loaded), frequency(sway_stiffness[1], loaded))
    f["tones"] = []
    for order in (1, 2, 3):
        highest = 0.0
        for d in DIAMETERS:
            highest = max(highest, WINDOW_TOP[d] * order / 60)
        f["tones"].append(highest)

    # The cage.
    pitch = LATTICE[1] + LATTICE[2]
    wall_height = g["wall"][1] - g["wall"][0]
    f["open"] = (LATTICE[2] / pitch) ** 2
    f["open_wall"] = f["open"] * (wall_height - 2 * BAND) / wall_height
    f["wall_bed"] = 2 * g["outer"] + 2 * BED_MARGIN
    f["base_bed"] = 2 * g["base_half"] + 2 * BED_MARGIN
    f["lockers_outside"] = 10 * math.ceil(2 * (g["outer"] + 1 + LOCKER[0] + BASE_MARGIN) / 10)
    wall = math.pi * (2 * g["inner"] + LATTICE[0]) * wall_height * LATTICE[0] * (1 - f["open_wall"])
    feet = len(FEET_ANGLES) * FOOT[1] * (LATTICE[0] * FOOT[0] + TAB[0] * TAB[1])
    lid = math.pi * g["outer"] ** 2 * LATTICE[0] * (1 - f["open"])
    f["cage_mass"] = ((wall + feet) * ASA_DENSITY / 1000, lid * ASA_DENSITY / 1000)
    # The drop test: twice the energy of a blade let go at full throttle on 9 V, the worst size.
    f["design_energy"] = 0.0
    for d in DIAMETERS:
        speed = 2 * math.pi * BLADE_CENTRE * d / 2000 * FULL_THROTTLE[d] / 60
        f["design_energy"] = max(f["design_energy"], BLADE_MASS * (d / 100) ** 3 / 1000 * speed ** 2 / 2)
    f["drop_energy"] = math.ceil(DROP[1] * f["design_energy"] * 10) / 10       # rounded up to 0.1 J
    f["drop_height"] = f["drop_energy"] / (DROP[0] * GRAVITY)

    # The microphones: each port's distance from the hub and angle from the axis, 0° straight up.
    f["microphones"] = []
    for name, z in g["microphones"]:
        rise = z - g["plane"]
        f["microphones"].append((name, z, math.hypot(g["port"], rise), math.degrees(math.atan2(g["port"], rise))))
    # Each lead runs out through the wall, down its outside, over the base's edge and across
    # the bench to its socket.  To set the cage aside, still plugged in, it is lifted clear of
    # the adapter and put down beside the base: the leads' foot then lies furthest away.
    lift = g["thread_end"] + LIFT_CLEARANCE
    aside = g["base_half"] + ASIDE_GAP + g["outer"]
    home = math.hypot(SOCKET_GAP, BASE_THICKNESS)
    f["aside"] = (lift, aside, math.sqrt(SOCKET_GAP ** 2 + aside ** 2 + (lift + BASE_THICKNESS) ** 2) - home)
    f["leads"] = []
    for name, z in g["microphones"]:
        length = (g["outer"] - g["port"]) + z + BASE_THICKNESS + SOCKET_GAP
        f["leads"].append((name, length, length + f["aside"][2]))
    # The leads are cut for the cage at home and unplugged before it lifts off; with
    # LEADS_STAY_PLUGGED, long enough to set it aside still plugged in.
    longest_home, longest_aside = 0.0, 0.0
    for _, home_length, aside_length in f["leads"]:
        longest_home = max(longest_home, home_length)
        longest_aside = max(longest_aside, aside_length)
    f["lead_cuts"] = (LEAD_STEP * math.ceil((longest_home + LEAD_SLACK) / LEAD_STEP),
                      LEAD_STEP * math.ceil((longest_aside + LEAD_SLACK) / LEAD_STEP))
    if LEADS_STAY_PLUGGED:
        f["lead_longest"], f["lead_cut"] = longest_aside, f["lead_cuts"][1]
    else:
        f["lead_longest"], f["lead_cut"] = longest_home, f["lead_cuts"][0]

    # The wires in the stand.  The phase leads: the loop, the channel under the
    # cell from its mouth, down the holder, along the base to its edge.  The cell's
    # cable: over the holder's top into the channel, down, along the base.
    wire_z = middle(g["channel"])
    out = g["base_half"] - CHANNEL_DOWN
    f["phase_run"] = LEAD_LOOP + (CHANNEL_DOWN - CHANNEL_MOUTH) + (wire_z - g["base_groove"]) + out
    # From the base's edge the phase leads go down to the bench and across it, with the other tower leads, to
    # MOTOR_PLUG by the ESC at the perfboard's edge facing the cage; cut like those leads, with LEAD_SLACK to a whole
    # LEAD_STEP, from the motor.  Parted, the plug frees them to slide back in the channel, so that the motor, lifted
    # off the cell, reaches a scale on the base beside the support (doc/bringup.md, Calibrating the load cell):
    # phase_back is how far they slide before the plug's half on them reaches the base's edge.
    bench = g["outer"] + SOCKET_GAP - g["base_half"]      # across the bench, the base's edge to the perfboard's edge
    f["phase_route"] = f["phase_run"] + (BASE_THICKNESS + g["base_groove"]) + bench
    f["phase_cut"] = LEAD_STEP * math.ceil((f["phase_route"] + LEAD_SLACK) / LEAD_STEP)
    f["phase_back"] = f["phase_cut"] - f["phase_run"]
    to_channel = CHANNEL_DOWN - g["cell_x"][1]
    down = middle(g["cell"]) - g["base_groove"]
    f["cell_run"] = to_channel + down + out
    f["cell_lead_end"] = CELL_LEAD - to_channel - down      # past the channel's bend into the base
    # How full the channel is: round wires against its section.
    leads = 3 * math.pi / 4 * PHASE_LEAD ** 2
    f["fill"] = (leads / (CHANNEL[0] * CHANNEL[1]),
                 (math.pi / 4 * SPLICE ** 2 + leads) / (CHANNEL_WIDE[0] * CHANNEL_WIDE[1]),
                 (math.pi / 4 * EXTENSION ** 2 + leads) / (CHANNEL_WIDE[0] * CHANNEL_WIDE[1]))
    # Where two joints' sleeves overlap: the two joints and the third lead.
    f["joint_fill"] = math.pi / 4 * (2 * PHASE_JOINT[0] ** 2 + PHASE_LEAD ** 2) / (CHANNEL[0] * CHANNEL[1])
    # How far under the cell the phase leads lie: flat, and where two joints lie stacked.
    f["clearance"] = (g["cell"][0] - g["channel"][0] - PHASE_LEAD,
                      g["cell"][0] - g["channel"][0] - 2 * PHASE_JOINT[0])
    # The motor's leads as cut for their joints: each insulation end plus one bared lap.
    f["lead_cuts_motor"] = []
    for back in (0, 1, 2):
        f["lead_cuts_motor"].append(MOTOR_LEADS[0] - back * PHASE_JOINT[1] + PHASE_JOINT[1])

    # The wake probe.  For each propeller, where the bare barb's opening, and the sleeve's rim when
    # it is fitted, sample it: sampling's depth, ring, shares and slipstream's edge.
    f["wake"], f["wake_sleeve"] = {}, {}
    for d in DIAMETERS:
        f["wake"][d] = sampling(g["wake_mouth"], BARB_BORE[1], d)
        f["wake_sleeve"][d] = sampling(g["sleeve"][1], SLEEVE[0], d)
    # What the mouth's reading is set against: the average loading, thrust over the disc's area, in
    # Pa, at each window's bottom and top, and at its top with C_T at the top of its spread.
    f["loading"] = {}
    f["heaviest"] = 0.0
    for d in DIAMETERS:
        area = math.pi * (d / 2000) ** 2
        f["loading"][d] = (newtons(thrust(d, WINDOW_BOTTOM[d])) / area, newtons(thrust(d, WINDOW_TOP[d])) / area,
                           newtons(thrust(d, WINDOW_TOP[d], heavy)) / area)
        f["heaviest"] = max(f["heaviest"], f["loading"][d][2])
    # The P- tube: on its barb from the collar to the end, over in its half circle to the post, down
    # it to the bend into the groove, along the groove to the base's edge, down to the bench, on to
    # the perfboard's edge facing the cage, where the microphones' sockets are, and in to the I2C
    # block, where it opens under its hood; cut, like their leads, with LEAD_SLACK to a whole
    # LEAD_STEP.  The P+ barb has no tube, so the line is the P- tube alone: how much lower the
    # sensor reads through it, at the least and the greatest average loading of any window.
    route = ((g["wake_mouth"] - g["collar"][1]) + math.pi * U_TURN + (g["wake_mouth"] - g["tube_z"] - TUBE_BEND)
             + math.pi / 2 * TUBE_BEND + (g["base_half"] - g["minus_x"] - TUBE_BEND)
             + (BASE_THICKNESS + g["tube_z"]) + bench + I2C_IN)
    cut = LEAD_STEP * math.ceil((route + LEAD_SLACK) / LEAD_STEP)
    least, most = None, 0.0
    for low, high, _ in f["loading"].values():
        if least is None or low < least:
            least = low
        most = max(most, high)
    f["tube"] = (route, cut, least, shortfall(cut, least), most, shortfall(cut, most))
    # The four wires: from their joints at the pins' ends, through the tray's recess and the post's
    # top to its outer face, down it with the tube, along the groove beside it and on to the plug
    # they share with the vibration sensor's ribbon, TOWER_I2C_SOCKET's, at the perfboard's edge
    # facing the cage; cut the same way.  Along the base they run lead_across from the cell's line,
    # where the phase leads run.
    route = (math.hypot(middle((g["pins_x"][0], g["pins_x"][-1])) - g["minus_x"], g["post_across"][1] - g["pins_across"])
             + (g["sensor_under"] - g["lead_z"]) + (g["base_half"] - g["minus_x"])
             + (BASE_THICKNESS + g["lead_z"]) + bench)
    f["lead"] = (route, LEAD_STEP * math.ceil((route + LEAD_SLACK) / LEAD_STEP))
    # The vibration sensor's ribbon, from its pads: over the pin edge to the far face, down it from the module's top,
    # along the far face's foot to its groove, along the groove to the base's edge, down to the bench and on to the
    # plug it shares with the SDP810's lead at the perfboard's edge facing the cage, beside the microphones'; cut the
    # same way.
    route = ((HOLDER[1] - g["vibration_pads"]) + g["vibration_z"][1] + (middle(g["ribbon_groove"]) - g["ribbon_across"])
             + (g["base_half"] - g["ribbon_turn"]) + BASE_THICKNESS + bench)
    f["ribbon"] = (route, LEAD_STEP * math.ceil((route + LEAD_SLACK) / LEAD_STEP))
    # The module held by its screws alone, its pin edge free: a cantilever of FR4 from under the screws' heads,
    # whose first mode is 3.516 / 2π √(E I / (ρ A)) / L², with I / A = t² / 12.
    free = (VIBRATION_BOARD[1] - VIBRATION_HOLES[2] - M2_SCREW[1] / 2) / 1000
    thickness = VIBRATION_BOARD[2] / 1000
    f["vibration_ring"] = (3.516 / (2 * math.pi) * thickness / free ** 2
                           * math.sqrt(FR4[1] / (12 * FR4[0] * 1000)))
    # The module's axes in the stand's: x along the cell towards the electronics, z up and y = z × x, so that the
    # three are right-handed.  Its printed X points away from its pins, which face the holder's far face, and its
    # Z up; its Y is Z × X, as the chip's axes are right-handed too.
    module_x, module_z = (-1, 0, 0), (0, 0, 1)
    f["vibration_axes"] = (module_x, cross(module_z, module_x), module_z)
    # The SHT45's lead: from the breakout, at the perfboard's height in its slot, out of the slot, along the box's
    # side to the I2C block and down to the IO board's top, where its column 2 is; cut the same way.
    route = SHT45_SLOT[1] + abs(I2C_IN - SHT45_ALONG) + (g["perfboard"][1] - g["io_board"][1])
    f["sht45_lead"] = (route, LEAD_STEP * math.ceil((route + LEAD_SLACK) / LEAD_STEP))
    # The probe in the slipstream, seen from above at the body's top: the share of each propeller's
    # slipstream there that the body covers, and that the body, the P- tube's bend and the post cover;
    # and, crudely, the thrust it adds: the ground effect of a plane at the body's top, as above, in
    # that share.
    body = (g["sensor_x"], g["sensor_across"])
    bend = ((g["minus_x"] - TUBE[1] / 2, g["minus_x"] + TUBE[1] / 2),
            (WAKE_RADIUS - TUBE[1] / 2, g["tube_down"] + TUBE[1] / 2))
    post = (g["post_x"], g["post_across"])
    depth = PROPELLER_PLANE - g["barb_face"]
    f["blockage"] = {}
    for d in DIAMETERS:
        edge = d / 2 * contraction(depth, d / 2)
        area = math.pi * edge ** 2
        share = covered([body], edge) / area
        plane_gain = 1 / (1 - (d / 2 / (4 * depth)) ** 2) - 1
        f["blockage"][d] = (edge, share, covered([body, bend, post], edge) / area, share * plane_gain)
    return f


def report(g, f, budget):
    """The printout: every number doc/stand.md quotes, in groups; budget holds the same figures
    for the heaviest motor assembly the budget allows."""
    rows = []

    def group(title):
        rows.append("")
        rows.append(title)

    def row(label, value, note=""):
        rows.append(f"  {label:<50} {value:<30} {note}".rstrip())

    largest = max(DIAMETERS)
    group("Heights above the base's top, mm")
    row("base", f"{-BASE_THICKNESS:.0f} to 0", f"{2 * g['base_half']:.0f} mm square")
    row("support's top", f"{g['support_top']:.1f}", f"{SUPPORT[2]:.1f} mm under the cell")
    for name, pair in (("cell", g["cell"]), ("seat", g["seat"]), ("motor", g["motor"])):
        row(name, f"{pair[0]:.1f} to {pair[1]:.1f}")
    row("adapter, collet to thread end", f"{g['collet'][0]:.1f} to {g['thread_end']:.1f}",
        f"{ADAPTER_LENGTH:.0f} mm long")
    row("propeller plane", f"{g['plane']:.1f}", f"the middle of a {HUB[0]:.0f} mm hub")
    row("cage: the gap under the wall, the wall, the lid",
        f"0 to {g['wall'][0]:.0f}, to {g['wall'][1]:.0f}, to {g['lid'][1]:.0f}")
    row("microphones", ", ".join(f"{name} {z:.0f}" for name, z in g["microphones"]))
    row("the wake probe's mouth, the P+ barb's open end", f"{g['wake_mouth']:.1f}",
        f"{WAKE_RADIUS:g} mm from the axis, {g['wake_depth']:.1f} mm below the propeller's plane")
    row("the SDP810's body, its tray", f"{g['sensor'][0]:.2f} to {g['sensor'][1]:.1f}, {g['tray'][0]:.2f} to "
        f"{g['tray'][1]:.2f}", f"its pins and hooks down to {g['sensor_under']:.2f}")

    group("The holder, the support and the wire channel")
    row("holder", f"{HOLDER[1] - HOLDER[0]:.0f} x {HOLDER[2]:.0f} mm, {g['pocket'][0]:.0f} mm tall",
        f"pocket {POCKET[0]:.0f} mm deep; one print with the base, the support and the lockers")
    row("support", f"{SUPPORT[0]:.0f} mm wide",
        f"to {SUPPORT[1]:.0f} mm past the axis; {SUPPORT[2]:.1f} mm under the cell")
    row("the slot across the support under the free end", f"{SLOT[0]:.0f} mm long, {SLOT[1]:.0f} mm deep",
        f"floor at {g['slot'][1]:.0f} mm; the seat's screw heads hang over it")
    row("the seat", f"Ø{SEAT[1]:.0f} x {SEAT[0]:.0f} mm",
        f"the heat break: the cell is rated to {CELL_TEMPERATURE} °C; a {SEAT_RELIEF:g} mm step under it "
        "clears the beam")
    row("the seat's two screws, from below", f"M3 x {CELL_SIZE[2] + INSERT[0]:.0f}",
        "through the free end's holes into brass inserts in the seat")
    row(f"a {KEY[0]:g} mm hex key in the slot", f"swings ±{f['key_swing']:.0f}°",
        "its short arm up into a screw, its long arm out of the support's side")
    row("the motor's own M2 screws, through the seat", f"{MOTOR_SCREWS[0]} on a {MOTOR_SCREWS[1]:g} mm circle",
        "from below, their heads sunk in the seat")
    row("wire channel under the cell", f"{CHANNEL[0]:.0f} x {CHANNEL[1]:.0f} mm",
        f"from a notch {CHANNEL_MOUTH:.0f} mm from the axis; the phase leads flat, {f['fill'][0] * 100:.0f} % full, "
        f"{f['clearance'][0]:.1f} mm under the cell")
    cuts = ", ".join(f"{length:.0f}" for length in f["lead_cuts_motor"])
    row("the joints lengthening the motor's leads", f"{g['joints_x'][0]:.0f}-{g['joints_x'][1]:.0f} mm from the axis",
        f"its own leads {MOTOR_LEADS[0]:.0f} mm insulated, {MOTOR_LEADS[1]:.0f} mm bare, cut to {cuts} mm, "
        f"each bared {PHASE_JOINT[1]:g} mm; heat-shrink {PHASE_JOINT[1] + 2 * JOINT_SLEEVE:g} mm long, "
        f"Ø{PHASE_JOINT[0]:g} mm at most; two stacked {f['clearance'][1]:.1f} mm under the cell, "
        f"{f['joint_fill'] * 100:.0f} % full there")
    row("from the turn down the holder to the base's edge", f"{CHANNEL_WIDE[0]:.0f} x {CHANNEL_WIDE[1]:.0f} mm",
        f"turning down {CHANNEL_DOWN:.0f} mm from the axis; pin {PIN[1]:.0f} mm at {PIN[0]:.0f} mm")
    row("its fill at the splice / past it", f"{f['fill'][1] * 100:.0f} / {f['fill'][2] * 100:.0f} %",
        f"Ø{SPLICE:g} / Ø{EXTENSION:g} mm with the 3 phase leads, Ø{PHASE_LEAD:g} mm (estimates)")
    row("the tie point", f"{TIE:.0f} mm in from the base's edge",
        "outside the wall: two slots, either side of the channel, for a cable tie round the extension")
    row("phase leads, the motor to the base's edge", f"{f['phase_run']:.0f} mm",
        f"after a {LEAD_LOOP:.0f} mm slack loop")
    row("on to MOTOR_PLUG, at the perfboard's edge", f"{f['phase_route']:.0f} mm, cut to {f['phase_cut']:.0f}",
        f"from the motor: down to the bench and across it with the other tower leads, to the plug by the ESC; and "
        f"{LEAD_SLACK:.0f} mm of slack: the plug parted, they slide {f['phase_back']:.0f} mm back in the channel "
        "before its half on them reaches the base's edge, so that the motor, lifted off the cell, reaches a scale on "
        "the base beside the support")
    if abs(f["cell_lead_end"]) < 3:
        where = "at the channel's turn into the base"
    else:
        where = f"{f['cell_lead_end']:+.0f} mm past the channel's turn into the base"
    row("the cell's cable to the base's edge", f"{f['cell_run']:.0f} mm",
        f"its own {CELL_LEAD:.0f} mm leads end {where}")

    group("The support's gap and the cell (the bend is an estimate: not in the datasheet)")
    row("the cell's bend at full scale", f"{CELL_BEND[0]:.3f}-{CELL_BEND[1]:.3f} mm")
    row("down at rest, under the moving parts", f"{f['rest'][0]:.3f}-{f['rest'][1]:.3f} mm")
    row(f"further down to the {SAFE_OVERLOAD * 100:.0f} % safe overload",
        f"{f['to_overload'][0]:.3f}-{f['to_overload'][1]:.3f} mm")
    row(f"a load closing the {SUPPORT[2]:.1f} mm gap",
        f"{f['gap_scale'][0]:.0f}-{f['gap_scale'][1]:.0f} times full scale")
    if f["twentieth"] < f["to_overload"][0]:
        verdict = "inside the shortest travel to the overload"
    else:
        verdict = "NOT inside the shortest travel to the overload"
    row("the option's screw: a twentieth of a turn back", f"{f['twentieth']:.3f} mm", verdict)

    group(f"Moving parts on the cell, {f['moving_source']}")
    for name, grams in f["parts"]:
        row(name, f"{grams:.1f} g")
    if MOVING_MASS_WEIGHED is None:
        row("together", f"{f['moving']:.1f} g", "set MOVING_MASS_WEIGHED once the motor assembly is weighed")
    else:
        row("together", f"{f['moving']:.1f} g", f"weighed; the estimate was {f['estimate']:.1f} g")
    if f["moving"] <= MOVING_BUDGET:
        verdict = "under it"
    else:
        verdict = "OVER it"
    row("the budget: the motor, its seat and the adapter", f"{MOVING_BUDGET:.0f} g", verdict)

    group("The propeller mount")
    row("the motor's shaft above the bell", f"Ø{SHAFT[1]:.0f} x {SHAFT[0]:.0f} mm")
    row("a printed hub", f"{HUB[0]:.0f} mm thick", f"a {HUB_BORE:.0f} mm bore for the adapter's M5 thread")

    group(f"Thrust against the cell's range (C_T {THRUST_COEFFICIENT}; net load upward, with the propeller)")
    for d in DIAMETERS:
        top, net, heavy_top = f["thrust"][d]
        row(f"{d} mm at its window's top, {WINDOW_TOP[d]:,} RPM", f"thrust {top:.1f} g, net {net:+.1f} g",
            f"C_T +{SPREAD * 100:.0f} %: thrust {heavy_top:.1f} g")
    row(f"range rule, {RANGE_PERCENT} % net", f"thrust {f['range_thrust']:.1f} g", "with the bare moving mass")
    row(f"force limit, {FORCE_LIMIT_PERCENT} % net", f"thrust {f['force_thrust']:.1f} g")
    row(f"{largest} mm at C_T +{SPREAD * 100:.0f} % reaches the range rule at",
        f"{round(f['heavy_range_rpm'], -2):,.0f} RPM", f"its window's top {WINDOW_TOP[largest]:,} RPM")
    row(f"the worst case at 9 V, {WORST_THRUST:.0f} g of thrust", f"net {f['worst_net']:.1f} g",
        f"{f['worst_net'] / CELL_RATING * 100:.0f} % of the rating; safe overload {SAFE_OVERLOAD * 100:.0f} %; "
        "the thrust scaled from the seller's figure (estimate)")

    group("Ground effect at constant power")
    for d in DIAMETERS:
        ratio, gain = f["ground"][d]
        row(f"{d} mm", f"{ratio:.1f} diameters up", f"+{gain:.2f} %")

    group("Vibration")
    for d in (None,) + DIAMETERS:
        name = "no propeller" if d is None else f"{d} mm"
        low, high = f["modes"][d]
        row(f"vertical mode, {name}", f"{low:.0f}-{high:.0f} Hz")
    row("the holder under the free end", f"{f['holder'] / 1e6:.1f} MN/m",
        f"in series with the cell's {f['cell_stiffness'][0] / 1e3:.1f}-{f['cell_stiffness'][1] / 1e3:.1f} kN/m")
    row("the holder's sway, across / along the cell", f"{f['sway'][0]:,.0f} / {f['sway'][1]:,.0f} Hz", "estimates")
    row(f"  with the vibration sensor's {f['vibration_mass']:.1f} g on its top",
        f"{f['sway_sensor'][0]:,.0f} / {f['sway_sensor'][1]:,.0f} Hz",
        f"{(f['sway_sensor'][0] / f['sway'][0] - 1) * 100:+.1f} %")
    row("the highest tones: shaft / 2 blades / 3 blades", " / ".join(f"{tone:,.0f}" for tone in f["tones"]) + " Hz")

    group("The cage")
    row("inside / outside / tall", f"{CAGE_INNER:.0f} / {2 * g['outer']:.0f} / {CAGE_HEIGHT:.0f} mm")
    row("lattice: depth / bars / openings", f"{LATTICE[0]:.0f} / {LATTICE[1]:.0f} / {LATTICE[2]:.0f} mm",
        f"bars at ±45°; {f['open'] * 100:.0f} % open, {f['open_wall'] * 100:.0f} % with the {BAND:.0f} mm bands")
    row("feet, from the electronics side", ", ".join(f"{angle:.0f}°" for angle in FEET_ANGLES),
        f"{FEET_ANGLES[1] - FEET_ANGLES[0]:.0f}° apart, {FOOT[0]:.0f} mm tall; "
        f"a {TWIST:.0f}° twist locks their tabs under the lockers")
    row("the wall with its feet", f"{g['wall'][1]:.0f} mm tall",
        f"a bed of {f['wall_bed']:.0f} mm; the base {f['base_bed']:.0f}")
    row("lockers outside the wall would need a base of", f"{f['lockers_outside']:.0f} mm",
        f"the bed is {PRINTER[0]:.0f}")
    row("ASA: the wall with its feet / the lid", f"{f['cage_mass'][0]:,.0f} / {f['cage_mass'][1]:.0f} g", "estimates")
    row("tip to wall", " / ".join(f"{g['inner'] - d / 2:g}" for d in DIAMETERS) + " mm",
        " / ".join(f"{d}" for d in DIAMETERS) + " mm propellers")
    row("design energy", f"{f['design_energy']:.2f} J", f"a {largest} mm blade let go at full throttle on 9 V")
    row("drop test", f"{f['drop_energy']:.1f} J", f"{DROP[0]:.1f} kg from {f['drop_height']:.2f} m")

    group(f"At the {MOVING_BUDGET:.0f} g budget: the same rules for the heaviest motor assembly")
    row("range rule / force limit", f"thrust {budget['range_thrust']:.1f} / {budget['force_thrust']:.1f} g")
    row(f"{largest} mm at C_T +{SPREAD * 100:.0f} % reaches the range rule at",
        f"{round(budget['heavy_range_rpm'], -2):,.0f} RPM", f"its window's top {WINDOW_TOP[largest]:,} RPM")
    row(f"the worst case at 9 V, {WORST_THRUST:.0f} g of thrust", f"net {budget['worst_net']:.1f} g",
        f"{budget['worst_net'] / CELL_RATING * 100:.0f} % of the rating")
    row("down at rest / further to the safe overload",
        f"{budget['rest'][0]:.3f}-{budget['rest'][1]:.3f} / {budget['to_overload'][0]:.3f}-{budget['to_overload'][1]:.3f} mm")
    if budget["twentieth"] < budget["to_overload"][0]:
        verdict = "inside the shortest travel to the overload"
    else:
        verdict = "NOT inside the shortest travel to the overload"
    row("the option's screw: a twentieth of a turn back", f"{budget['twentieth']:.3f} mm", verdict)
    for d in (None,) + DIAMETERS:
        name = "no propeller" if d is None else f"{d} mm"
        low, high = budget["modes"][d]
        row(f"vertical mode, {name}", f"{low:.0f}-{high:.0f} Hz")
    row("the holder's sway, across / along the cell", f"{budget['sway'][0]:,.0f} / {budget['sway'][1]:,.0f} Hz",
        "estimates")
    row(f"  with the vibration sensor's {budget['vibration_mass']:.1f} g on its top",
        f"{budget['sway_sensor'][0]:,.0f} / {budget['sway_sensor'][1]:,.0f} Hz",
        f"{(budget['sway_sensor'][0] / budget['sway'][0] - 1) * 100:+.1f} %")

    group(f"Microphones: ports {g['port']:.0f} mm from the axis, {MODULE[2]:.0f} mm in from the wall "
          f"(estimate), modules {MODULE_CLEARANCE:.0f} mm clear of the bands")
    for name, z, distance, angle in f["microphones"]:
        row(name, f"{z:.0f} mm above the base", f"{distance:.0f} mm from the hub, {angle:.0f}° from the axis")
    lift, aside, extra = f["aside"]
    row("setting the cage aside", f"+{extra:.0f} mm of lead", f"lifted {lift:.1f} mm, set down {aside:.0f} mm away")
    for name, home, set_aside in f["leads"]:
        row(f"{name}'s lead, home / set aside", f"{home:.0f} / {set_aside:.0f} mm")
    if f["lead_cut"] <= LEAD_LIMIT:
        verdict = f"under the {LEAD_LIMIT:,.0f} mm limit"
    else:
        verdict = f"OVER the {LEAD_LIMIT:,.0f} mm limit"
    if LEADS_STAY_PLUGGED:
        how = "set aside still plugged in"
    else:
        how = "unplugged before the cage lifts off"
    row("all three leads cut to", f"{f['lead_cut']:.0f} mm",
        f"the longest, {f['lead_longest']:.0f} mm, and {LEAD_SLACK:.0f} mm of slack; {verdict}; {how}")
    row("cut for home / set aside plugged in", f"{f['lead_cuts'][0]:.0f} / {f['lead_cuts'][1]:.0f} mm",
        "LEADS_STAY_PLUGGED chooses")

    group(f"The wake probe: the SDP810-{SENSOR_RANGE:.0f}Pa in the cage, barbs up, its P+ barb's open end the "
          "mouth (the contraction from actuator-disc theory)")
    row("the mouth, the P+ barb's open end: from the axis", f"{WAKE_RADIUS:g} mm",
        f"across the cell's line, on the side away from the phase leads; a Ø{BARB_BORE[0]:g} mm bore opening to "
        f"Ø{BARB_BORE[1]:g} in a Ø{BARB[-1][1]:g} mm end")
    row("its plane: above the base / below the disc", f"{g['wake_mouth']:.1f} / {g['wake_depth']:.1f} mm",
        "at the cell's top")
    row("the SDP810 (Sensirion's datasheet, the SDP81x)",
        f"{SENSOR_BODY[0]:g} x {SENSOR_BODY[1]:g} x {SENSOR_BODY[2]:g} mm",
        f"its barbs {BARB[-1][0]:g} mm long, {SENSOR_BARBS[0]:g} mm apart, {SENSOR_BARBS[1]:g} mm in from a long "
        f"face; {SENSOR_MASS:g} g at most")
    if P_MINUS_ALONG < 0:
        towards = "towards the support's tip"
    else:
        towards = "towards the holder"
    row("its P- barb, from P+ along the cell", f"{SENSOR_BARBS[0]:g} mm {towards}",
        f"{math.hypot(g['minus_x'], WAKE_RADIUS):.1f} mm from the axis; downstream of the mouth in the swirl of "
        "a propeller turning counter-clockwise seen from above")
    row("its body: along the cell / across the line",
        f"{g['sensor_x'][0]:.1f} to {g['sensor_x'][1]:.1f} / {g['sensor_across'][0]:.1f}-{g['sensor_across'][1]:.1f} mm",
        f"{g['sensor'][0]:.2f}-{g['sensor'][1]:.1f} mm above the base, its pins and hooks under it to "
        f"{g['sensor_under']:.2f}; the pins, SDA to SCL from the P+ end, {g['pins_x'][0]:.1f} to "
        f"{g['pins_x'][-1]:.1f} along, {g['pins_across']:.2f} across")
    row("the tray, under its pins' face", f"{TRAY:g} mm thick",
        f"{g['tray'][0]:.2f}-{g['tray'][1]:.2f} mm above the base; the body screwed to it through its two holes, "
        f"Ø{SENSOR_EARS[1]:g} and {SENSOR_EARS[0]:g} mm apart, by M{SENSOR_SCREW[0]:g} x {SENSOR_SCREW[1]:g} screws "
        "into brass inserts; a recess under the pins for them, their joints and the wires, and pockets for its two "
        "hooks")
    row("the post, under the tray's far edge", f"{POST[0]:g} x {POST[1]:g} mm",
        f"{g['post_x'][0]:.1f} to {g['post_x'][1]:.1f} along the cell, {g['post_across'][0]:.1f}-"
        f"{g['post_across'][1]:.1f} across; its foot in a socket {POST[2]:g} mm deep, out of which it lifts; one "
        "print with the tray")
    row("the optional sleeve on the P+ barb's end", f"Ø{SLEEVE[0]:g} mm, a {SLEEVE[1]:g}° cone",
        f"{g['sleeve'][1] - g['wake_mouth']:.1f} mm deep from its sharp rim to the barb's end, the rim "
        f"{g['sleeve'][1]:.1f} mm above the base; it grips the end's last {SLEEVE[2]:g} mm")
    row("read within 1 %: with the sleeve / the bare barb", f"±{OPEN_TUBE[0]:g}° / ±{OPEN_TUBE[1]:g}°",
        "off the barb's axis (NACA Report 1303; the bare barb's an estimate)")
    names, gaps = [], []
    for name, gap in g["wake_gaps"]:
        names.append(name)
        gaps.append(f"{gap:.1f}")
    row("gaps: " + " / ".join(names), " / ".join(gaps) + " mm", f"at least {WAKE_CLEARANCE:g} mm, the sleeve fitted")
    if g["key_blocked"]:
        verdict = "the probe stands in its swing: lift it out before the seat's screws are turned"
    else:
        verdict = "clear of the probe"
    row("the hex key's long arm", f"{g['key_band'][0]:.1f}-{g['key_band'][1]:.1f} mm above the base",
        f"{verdict}; it lifts {g['lift']:g} mm straight up out of its socket, nothing of the stand over it")
    for d in DIAMETERS:
        depth, sampled, share, inner, outer, edge = f["wake"][d]
        row(f"{d} mm: the disc's ring the barb samples", f"{sampled:.1f} mm, {share:.2f} R",
            f"its opening {inner:.2f}-{outer:.2f} R; {depth:.2f} R below the disc, where the slipstream's edge is "
            f"{edge:.1f} mm from the axis")
    for d in DIAMETERS:
        depth, sampled, share, inner, outer, edge = f["wake_sleeve"][d]
        row(f"{d} mm: the ring with the sleeve", f"{sampled:.1f} mm, {share:.2f} R",
            f"its rim {inner:.2f}-{outer:.2f} R; {depth:.2f} R below the disc, the slipstream's edge "
            f"{edge - WAKE_RADIUS - SLEEVE[0] / 2:.1f} mm past the rim")
    for d in DIAMETERS:
        low, high, heavy_high = f["loading"][d]
        row(f"{d} mm: average loading T/A over its window", f"{low:.1f}-{high:.1f} Pa",
            f"{WINDOW_BOTTOM[d]:,}-{WINDOW_TOP[d]:,} RPM; C_T +{SPREAD * 100:.0f} %: {heavy_high:.1f} Pa at the top")
    row("the sensor's range", f"±{SENSOR_RANGE:.0f} Pa",
        f"{SENSOR_RANGE / f['heaviest']:.1f} times the heaviest average loading, {f['heaviest']:.1f} Pa")
    route, cut, least, least_short, most, most_short = f["tube"]
    row(f"the P- tube, {TUBE[0]:g} mm bore, {TUBE[1]:g} mm outside", f"{route:.0f} mm, cut to {cut:.0f}",
        f"bent over to the post's outer face at a radius of {U_TURN:g} mm, down it, along an open {PROBE_GROOVE[0]:g} x "
        f"{PROBE_GROOVE[1]:g} mm groove {g['groove_across'][0]:.0f}-{g['groove_across'][1]:.0f} mm from the cell's "
        f"line, past the holder and under the wall, to the I2C block, {I2C_IN:.0f} mm in from the perfboard's edge, "
        f"where it opens under a hood; and {LEAD_SLACK:.0f} mm of slack")
    row(f"through those {cut:.0f} mm the sensor reads low by", f"{least_short * 100:.1f} / {most_short * 100:.1f} %",
        f"at {least:.1f} / {most:.1f} Pa (Sensirion's formula); the same in every run")
    route, cut = f["lead"]
    row("the four wires, as one lead", f"{route:.0f} mm, cut to {cut:.0f}",
        f"from the pins through the tray and the post's top, down the post with the tube, beside it in the groove, "
        f"{g['lead_across']:.0f} mm from the phase leads along the base, to the plug it shares with the ribbon at "
        f"TOWER_I2C_SOCKET, on the perfboard's edge; and {LEAD_SLACK:.0f} mm of slack")
    shares, totals, gains = [], [], []
    for d in DIAMETERS:
        edge, body, everything, gain = f["blockage"][d]
        shares.append(f"{body * 100:.0f}")
        totals.append(f"{everything * 100:.0f}")
        gains.append(f"{gain * 100:.1f}")
    sizes = " / ".join(f"{d}" for d in DIAMETERS)
    row("the body seen from above, at its top", f"{SENSOR_BODY[0] * SENSOR_BODY[1]:.0f} mm²",
        f"{PROPELLER_PLANE - g['barb_face']:.1f} mm under the disc, it covers " + " / ".join(shares)
        + f" % of a {sizes} mm propeller's slipstream there; with the P- tube's bend and the post, "
        + " / ".join(totals) + " %")
    row("the thrust it adds, crudely", " / ".join(gains) + " %",
        "the ground effect of a plane at its top, in the share it covers; the same in every run, and a sweep with "
        "the probe lifted out measures it")

    group("The vibration sensor: the QMI8658C on its module, flat on the holder's top")
    row("the module (the listing's photograph)",
        f"{VIBRATION_BOARD[0]:g} x {VIBRATION_BOARD[1]:g} x {VIBRATION_BOARD[2]:g} mm",
        f"its parts up to {VIBRATION_PARTS:g} mm; two Ø{VIBRATION_HOLES[0]:g} mm holes "
        f"{VIBRATION_HOLES[1]:g} mm apart, {VIBRATION_HOLES[2]:g} mm in from the edge away from its pins (estimates: "
        "measure it)")
    if WAKE_SIDE > 0:
        plus_y = "+y"
    else:
        plus_y = "-y"
    row("on the holder's top: along the cell / across",
        f"{g['vibration_x'][0]:.0f}-{g['vibration_x'][1]:.0f} / {g['vibration_across'][0]:.0f}-"
        f"{g['vibration_across'][1]:.0f} mm",
        f"{g['vibration_z'][0]:.0f} mm above the base, on the probe's side ({plus_y}); its pin row across the cell, "
        f"{VIBRATION_PIN_EDGE:g} mm in from the holder's far face; {VIBRATION_EDGE:g} mm or more from the holder's "
        f"edges, the pocket and the channel's turn down, {g['vibration_x'][0] - g['down_x'][1]:.0f} mm from that turn")
    (hole_x, low), (_, high) = g["vibration_holes"]
    row(f"two M2 x {M2_SCREW[0]:g} screws into inserts: along / across", f"{hole_x:.1f} / {low:.1f} and {high:.1f} mm",
        f"Ø{M2_INSERT[1]:g} x {M2_INSERT[0]:g} mm brass inserts in solid print; the screws "
        f"{M2_SCREW[0] - VIBRATION_BOARD[2]:.1f} mm into the print")
    row("the slipstream's edge there: " + " / ".join(f"{d}" for d in DIAMETERS) + " mm",
        " / ".join(f"{edge:.0f}" for edge in g["vibration_slipstream"]) + " mm from the axis",
        f"at its parts' top, {g['vibration_z'][1] + VIBRATION_PARTS:.1f} mm above the base; the module's nearest "
        f"corner {g['vibration_near']:.0f} mm")
    row("its mass on the holder's top", f"{f['vibration_mass']:.1f} g",
        f"the board {f['vibration_board']:.1f} g from its size at {FR4[0]:g} g/cm³; its parts, screws, inserts, the "
        "ribbon's end and the solder estimates")
    row("held by its screws alone, it rings first at", f"{f['vibration_ring'] / 1000:.1f} kHz",
        "a cantilever of FR4 from under the screws' heads, its pin edge free (the modulus an estimate)")
    names = []
    for vector in f["vibration_axes"]:
        names.append(axis_name(vector))
    row("its printed X, Y, Z in the stand's axes", ",".join(names),
        "config.json's vibration_axes; x along the cell towards the electronics, z up, y = z × x, so " + plus_y
        + " is the probe's side: X points away from its pins, Z up, Y = Z × X")
    route, cut = f["ribbon"]
    row(f"its ribbon, {RIBBON[0]} cores {RIBBON[1]:g} mm apart", f"{route:.0f} mm, cut to {cut:.0f}",
        f"tied {VIBRATION_PIN_EDGE + RIBBON_TIE[0]:g} mm from its pins; down the holder's far face, "
        f"{HOLDER[1] - g['down_x'][1]:.0f} mm from the phase leads' turn inside it; across the probe's groove flat "
        f"over its tube and lead; along its own groove, {RIBBON_GROOVE[0]:g} x {RIBBON_GROOVE[1]:g} mm, "
        f"{g['ribbon_groove'][0]:.0f}-{g['ribbon_groove'][1]:.0f} mm from the cell's line, "
        f"{g['ribbon_groove'][0] - CHANNEL_WIDE[0] / 2:.0f} mm from the phase leads' channel; under the wall to the "
        f"plug it shares with the SDP810's lead at TOWER_I2C_SOCKET, on the perfboard's edge; and "
        f"{LEAD_SLACK:.0f} mm of slack")

    group("The room's air: the SHT45 in its slot, out of the electronics' box")
    row("the slot, seen from above", f"{SHT45_SLOT[0]:g} x {SHT45_SLOT[1]:g} mm",
        "the SHT45 upright in it at the perfboard's height, open above and below; on the box's long side, the I2C "
        "block's, beside the ESC, the shunt and the Mini360, never above them (estimates)")
    row("its middle", f"{g['sht45_x'] - g['outer']:.0f} mm from the cage's outside",
        f"{SHT45_ALONG:g} mm along the perfboard from its edge facing the cage")
    route, cut = f["sht45_lead"]
    row("its lead", f"{route:.0f} mm, cut to {cut:.0f}",
        f"out of the slot, along the box's side to the I2C block, {I2C_IN:.0f} mm in from the perfboard's edge, and "
        f"down to the IO board's top, to column 2 (an estimate); and {LEAD_SLACK:.0f} mm of slack")

    group("The electronics beside the cage: the tray, the IO board, the perfboard and the display's stand")
    row("the perfboard's underside over the IO board's top", f"{g['rise']:.0f} mm",
        " + ".join(f"{length:g}" for length in JUMPERS) + f" = {g['jumpers']:g} mm: the pins' plastic, a Dupont "
        "housing, the wire's bend and room to spare (estimates), to a whole mm")
    row("the tray's posts: short / tall",
        f"{ELECTRONICS_TRAY[1]:g} / {ELECTRONICS_TRAY[1] + g['rise'] + IO_BOARD[1]:g} mm",
        f"the tall ones {g['rise'] + IO_BOARD[1]:g} mm taller: the {g['rise']:.0f} mm and the IO board's "
        f"{IO_BOARD[1]:g} (the short ones an estimate)")
    row("the P4 board's top under the perfboard", f"{g['rise'] - P4_TOP:.0f} mm",
        f"its top {P4_TOP:g} mm over the IO board's (estimate)")
    row("the Wi-Fi antenna under the perfboard's copper", f"{g['rise'] - ANTENNA[0]:.0f} mm",
        f"{ANTENNA[1]:g} mm or more, as Espressif recommends; the antenna's top {ANTENNA[0]:g} mm over the IO board "
        "(estimate)")
    row("the display's face", f"tilted back {g['tilt']:.0f}°",
        f"towards eyes {EYES[0] / 1000:g} m over the bench and {EYES[1] / 1000:g} m away (estimates)")
    return rows


# ============================================================== SVG

FONT = "Liberation Sans, Arial, Helvetica, sans-serif"
SIZES = {"label": 13.0, "small": 11.5, "bold": 13.0, "dimtext": 12.0, "title": 18.0, "note": 12.5}

# Helvetica's advance widths in thousandths of the font size, which Arial and
# Liberation Sans share; any other character counts 556.  Enough to start a
# leader at a label's end and to keep labels apart.
WIDTHS = {}
for characters, width in (("ijl'", 222), (" ,.:;/ftI", 278), ("r-()", 333), ("°", 400), ("Jcksvxyz", 500),
                          ("+=×±", 584), ("FTZ", 611), ("ABEKPSVXY", 667), ("CDHNRUw", 722), ("GOQØ", 778),
                          ("mM", 833), ("%", 889), ("W", 944)):
    for character in characters:
        WIDTHS[character] = width

STYLE = f"""
text {{ font-family: {FONT}; fill: #1b2631; }}
.label {{ font-size: 13px; }}
.small {{ font-size: 11.5px; }}
.bold {{ font-size: 13px; font-weight: bold; }}
.title {{ font-size: 18px; font-weight: bold; }}
.note {{ font-size: 12.5px; fill: #34495e; }}
.dimtext {{ font-size: 12px; fill: #6e2c00; }}
.halo {{ stroke: #ffffff; stroke-width: 3.5px; stroke-linejoin: round; paint-order: stroke; }}
.paper {{ fill: #ffffff; }}
.bench {{ fill: #f4ece2; stroke: #b6a594; stroke-width: 1; }}
.fixed {{ fill: #d5d8dc; stroke: #4d5656; stroke-width: 1; }}
.baseplan {{ fill: #eef0f2; stroke: #4d5656; stroke-width: 1.2; }}
.seat {{ fill: #a9dfbf; stroke: #1e8449; stroke-width: 1; }}
.cell {{ fill: #f7dc6f; stroke: #9a7d0a; stroke-width: 1; }}
.hole {{ fill: #ffffff; stroke: #9a7d0a; stroke-width: 0.8; }}
.motor {{ fill: #aab7b8; stroke: #1c2833; stroke-width: 1; }}
.adapter {{ fill: #d0d3d4; stroke: #1c2833; stroke-width: 0.8; }}
.steel {{ fill: #2c3e50; stroke: #1c2833; stroke-width: 0.6; }}
.glue {{ fill: #7d6608; }}
.propeller {{ fill: #a569bd; stroke: #5b2c6f; stroke-width: 0.8; }}
.disc {{ fill: #a569bd; fill-opacity: 0.35; stroke: #5b2c6f; stroke-width: 1; }}
.discplan {{ fill: none; stroke: #6c3483; stroke-width: 1.4; stroke-dasharray: 6 3; }}
.wall {{ fill: #aed6f1; stroke: #2874a6; stroke-width: 0.8; }}
.band {{ fill: #5dade2; stroke: #1f618d; stroke-width: 0.8; }}
.farlattice {{ fill: url(#farlattice); stroke: none; }}
.face {{ fill: url(#facelattice); stroke: #2874a6; stroke-width: 1; }}
.ring {{ fill: #aed6f1; stroke: #2874a6; stroke-width: 0.8; fill-rule: evenodd; }}
.backfoot {{ fill: #d6eaf8; stroke: #5d6d7e; stroke-width: 0.8; }}
.microphone {{ fill: #e67e22; stroke: #6e2c00; stroke-width: 1; }}
.port {{ fill: #1b2631; }}
.phase {{ fill: none; stroke: #922b21; stroke-width: 2.2; stroke-linecap: round; }}
.phasehidden {{ fill: none; stroke: #922b21; stroke-width: 1.8; stroke-dasharray: 5 3; }}
.cellwire {{ fill: none; stroke: #b7950b; stroke-width: 2.2; stroke-linecap: round; }}
.cellhidden {{ fill: none; stroke: #b7950b; stroke-width: 1.8; stroke-dasharray: 5 3; }}
.micwire {{ fill: none; stroke: #a04000; stroke-width: 1.3; }}
.bundle {{ fill: none; stroke: #4d5656; stroke-width: 6; stroke-linecap: round; }}
.hidden {{ fill: none; stroke: #4d5656; stroke-width: 1; stroke-dasharray: 5 3; }}
.pin {{ fill: #1b2631; stroke: #ffffff; stroke-width: 1; }}
.notch {{ fill: #eef0f2; stroke: #4d5656; stroke-width: 1; }}
.tie {{ fill: none; stroke: #1b2631; stroke-width: 2.4; stroke-linecap: round; }}
.leader {{ fill: none; stroke: #566573; stroke-width: 0.9; }}
.dot {{ fill: #566573; }}
.dimension {{ fill: none; stroke: #6e2c00; stroke-width: 1; }}
.dimhead {{ fill: #6e2c00; }}
.axis {{ fill: none; stroke: #1c2833; stroke-width: 0.8; stroke-dasharray: 12 3 2 3; }}
.plane {{ fill: none; stroke: #6c3483; stroke-width: 1.2; stroke-dasharray: 12 3 2 3; }}
.box {{ fill: #e9f7ef; stroke: #1d8348; stroke-width: 1.4; }}
.arrow {{ fill: none; stroke: #1d8348; stroke-width: 2; }}
.arrowhead {{ fill: #1d8348; }}
.inset {{ fill: #ffffff; stroke: #1b2631; stroke-width: 1.2; }}
.marker {{ fill: none; stroke: #1b2631; stroke-width: 1.2; }}
"""

# The wake probe's classes, added only to the pictures that draw it, so that the others stay as they were.
PROBE_STYLE = """.probe { fill: #d6eaf8; stroke: #1f618d; stroke-width: 1; }
.probehidden { fill: none; stroke: #1f618d; stroke-width: 1.2; stroke-dasharray: 4 2.5; }
.sensor { fill: #34495e; stroke: #17202a; stroke-width: 1; }
.sensorhidden { fill: none; stroke: #17202a; stroke-width: 1.2; stroke-dasharray: 4 2.5; }
.bore { fill: #ffffff; stroke: none; }
.tubefill { fill: #a3e4d7; stroke: #148f77; stroke-width: 1; }
.tube { fill: none; stroke: #148f77; stroke-width: 2.2; stroke-linecap: round; }
.tubehidden { fill: none; stroke: #148f77; stroke-width: 1.4; stroke-dasharray: 5 3; }
.lead { fill: none; stroke: #1a5276; stroke-width: 2.2; stroke-linecap: round; }
.slipstream { fill: none; stroke: #6c3483; stroke-width: 1.1; stroke-dasharray: 5 3; }
.streamline { fill: none; stroke: #6c3483; stroke-width: 1.3; }
.streamhead { fill: #6c3483; }
"""

# The vibration sensor's and the SHT45's classes, for the two pictures that draw them.
SENSOR_STYLE = """.vibration { fill: #8e44ad; stroke: #4a235a; stroke-width: 0.8; }
.part { fill: #1b2631; stroke: none; }
.ribbon { fill: none; stroke: #7f8c8d; stroke-width: 3; stroke-linejoin: round; }
.room { fill: #1a5276; stroke: #0b2f4a; stroke-width: 0.8; }
"""

# The electronics' classes, for the README's picture.
ELECTRONICS_STYLE = """.perfboard { fill: #d4b483; stroke: #7e5109; stroke-width: 0.8; }
.display { fill: #c0392b; stroke: #78281f; stroke-width: 0.8; }
.glass { fill: #1b2631; stroke: none; }
"""


def number(value):
    """A coordinate with at most two decimals, written the same way on every run."""
    return f"{value:.2f}".rstrip("0").rstrip(".")


def escape(content):
    return content.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def text_width(content, size, bold=False):
    total = 0
    for character in content:
        total += WIDTHS.get(character, 556)
    width = total * size / 1000
    if bold:
        width *= 1.08
    return width


def rect(x, y, width, height, css, extra=""):
    return (f'<rect x="{number(x)}" y="{number(y)}" width="{number(width)}" height="{number(height)}" '
            f'class="{css}"{extra}/>')


def line(x1, y1, x2, y2, css):
    return f'<line x1="{number(x1)}" y1="{number(y1)}" x2="{number(x2)}" y2="{number(y2)}" class="{css}"/>'


def circle(x, y, r, css, extra=""):
    return f'<circle cx="{number(x)}" cy="{number(y)}" r="{number(r)}" class="{css}"{extra}/>'


def ellipse(x, y, rx, ry, css):
    return f'<ellipse cx="{number(x)}" cy="{number(y)}" rx="{number(rx)}" ry="{number(ry)}" class="{css}"/>'


def points(pixels):
    return " ".join(f"{number(x)},{number(y)}" for x, y in pixels)


def polygon(pixels, css, extra=""):
    return f'<polygon points="{points(pixels)}" class="{css}"{extra}/>'


def polyline(pixels, css):
    return f'<polyline points="{points(pixels)}" class="{css}"/>'


def path(data, css, extra=""):
    return f'<path d="{data}" class="{css}"{extra}/>'


def text(x, y, content, css, anchor="start"):
    return f'<text x="{number(x)}" y="{number(y)}" class="{css}" text-anchor="{anchor}">{escape(content)}</text>'


def arrowhead(x, y, angle, css, size=8.0):
    """A filled arrowhead with its tip at (x, y), pointing along angle (radians, on screen)."""
    back = (x - size * math.cos(angle), y - size * math.sin(angle))
    side = size * 0.42
    return polygon([(x, y), (back[0] + side * math.sin(angle), back[1] - side * math.cos(angle)),
                    (back[0] - side * math.sin(angle), back[1] + side * math.cos(angle))], css)


def arrow(start, end, css, head_css, size=9.0):
    angle = math.atan2(end[1] - start[1], end[0] - start[0])
    shaft = (end[0] - size * 0.8 * math.cos(angle), end[1] - size * 0.8 * math.sin(angle))
    return [line(start[0], start[1], shaft[0], shaft[1], css), arrowhead(end[0], end[1], angle, head_css, size)]


def lattice_pattern(name, scale, colour, background):
    """The wall's diamond lattice to scale: one bar each way through the tile's middle, turned 45°."""
    pitch = (LATTICE[1] + LATTICE[2]) * scale
    half = pitch / 2
    return (f'<pattern id="{name}" patternUnits="userSpaceOnUse" width="{number(pitch)}" height="{number(pitch)}" '
            f'patternTransform="rotate(45)"><rect width="{number(pitch)}" height="{number(pitch)}" '
            f'fill="{background}"/><path d="M0,{number(half)} H{number(pitch)} M{number(half)},0 V{number(pitch)}" '
            f'stroke="{colour}" stroke-width="{number(LATTICE[1] * scale)}" fill="none"/></pattern>')


class View:
    """Millimetres to pixels: the pixel (px, py) shows the point (0, 0), and up is up."""

    def __init__(self, scale, px, py):
        self.scale, self.px, self.py = scale, px, py

    def __call__(self, x, z):
        return (self.px + x * self.scale, self.py - z * self.scale)

    def box(self, x_pair, z_pair, css, extra=""):
        left, top = self(min(x_pair), max(z_pair))
        right, bottom = self(max(x_pair), min(z_pair))
        return rect(left, top, right - left, bottom - top, css, extra)

    def shape(self, mm_points, css, extra=""):
        return polygon([self(x, z) for x, z in mm_points], css, extra)

    def trace(self, mm_points, css):
        return polyline([self(x, z) for x, z in mm_points], css)

    def curve(self, start, *controls, css="phase"):
        """A cubic Bézier path through millimetre points: start, then the controls and ends in threes."""
        x, y = self(*start)
        data = [f"M{number(x)},{number(y)}"]
        for index in range(0, len(controls), 3):
            corners = [self(*point) for point in controls[index:index + 3]]
            data.append("C" + " ".join(f"{number(px)},{number(py)}" for px, py in corners))
        return path(" ".join(data), css)


class Sheet:
    """One picture: shapes in drawing order, then the leaders, then the labels over everything."""

    def __init__(self, width, height, title, note):
        self.width, self.height = width, height
        self.defs = []
        self.shapes = [rect(0, 0, width, height, "paper"), text(24, 34, title, "title"), text(24, 56, note, "note")]
        self.leaders = []
        self.texts = []
        self.title = title
        self.style = ""

    def add(self, *items):
        for item in items:
            if isinstance(item, list):
                self.shapes.extend(item)
            else:
                self.shapes.append(item)

    def label(self, x, y, lines, anchors=(), align="start", css="label"):
        """Lines of text from the baseline (x, y), with a leader to each anchor from the nearer side
        of the line nearest it."""
        size = SIZES[css]
        step = size * 1.22
        for anchor_x, anchor_y in anchors:
            nearest, distance = 0, None
            for index in range(len(lines)):
                gap = abs(y + index * step - size * 0.35 - anchor_y)
                if distance is None or gap < distance:
                    nearest, distance = index, gap
            width = text_width(lines[nearest], size, css == "bold")
            if align == "end":
                left = x - width
            elif align == "middle":
                left = x - width / 2
            else:
                left = x
            middle_y = y + nearest * step - size * 0.35
            if anchor_x > left + width + 3:
                start = (left + width + 3, middle_y)
            elif anchor_x < left - 3:
                start = (left - 3, middle_y)
            elif anchor_y < middle_y:
                start = (anchor_x, y - size * 0.95)
            else:
                start = (anchor_x, y + (len(lines) - 1) * step + size * 0.4)
            self.leaders.append(line(start[0], start[1], anchor_x, anchor_y, "leader"))
            self.leaders.append(circle(anchor_x, anchor_y, 2.0, "dot"))
        for index, content in enumerate(lines):
            self.texts.append(text(x, y + index * step, content, css + " halo", align))

    def svg(self):
        head = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{self.width}" height="{self.height}" '
                f'viewBox="0 0 {self.width} {self.height}">\n'
                "<!-- Generated by tools/stand.py: do not edit. Change its parameters and run it again. -->\n"
                f"<title>{escape(self.title)}</title>\n<style>{STYLE}{self.style}</style>\n"
                f"<defs>{''.join(self.defs)}</defs>\n")
        return head + "\n".join(self.shapes + self.leaders + self.texts) + "\n</svg>\n"


# ============================================================== shared parts of the side views


def holder_outline(g, bottom=0.0):
    """The support and the holder, one print, seen from the side: the fin under the cell with
    its slot under the free end, then the post, whose top is the pocket's floor."""
    top = g["support_top"]
    half, floor = g["slot"]
    x0 = g["support_x"][0]
    return [(x0, bottom), (x0, top), (-half, top), (-half, floor), (half, floor), (half, top),
            (g["fixed_end_x"][0], top), (g["fixed_end_x"][0], g["pocket"][0]), (HOLDER[1], g["pocket"][0]),
            (HOLDER[1], bottom)]


def seat_outline(g):
    """The seat from the side: it bears on the free end block, and a step under it clears the beam."""
    low, high = g["seat"]
    edge, radius = g["free_end_x"][1], SEAT[1] / 2
    return [(-radius, low), (edge, low), (edge, low + SEAT_RELIEF), (radius, low + SEAT_RELIEF),
            (radius, high), (-radius, high)]


def draw_stand(view, g, sheet):
    """The stand from the side, cut along the cell: the holder and the support, the pocket's far
    wall, the cell, the seat, the motor, the adapter and the propeller."""
    sheet.add(view.shape(holder_outline(g), "fixed"))
    sheet.add(view.box((g["fixed_end_x"][1], g["pocket_x"][1]), g["pocket"], "fixed"))
    draw_cell(view, g, sheet)
    draw_screw(view, g, sheet)
    sheet.add(view.shape(seat_outline(g), "seat"))
    sheet.add(view.box((-MOTOR[1] / 2, MOTOR[1] / 2), g["motor"], "motor"))
    draw_adapter(view, g, sheet)
    x, y = view(0, g["plane"])
    sheet.add(ellipse(x, y, 50 * view.scale, 4 * view.scale, "disc"))


def draw_cell(view, g, sheet):
    """The cell from the side: its body and the dumbbell slot through it."""
    sheet.add(view.box(g["cell_x"], g["cell"], "cell"))
    centre = middle(g["cell"])
    left, right = CELL_HOLE_PITCH / 2 - CELL_SLOT_PITCH / 2, CELL_HOLE_PITCH / 2 + CELL_SLOT_PITCH / 2
    sheet.add(view.box((left, right), (centre - 0.4, centre + 0.4), "hole"))
    for x in (left, right):
        sheet.add(circle(*view(x, centre), CELL_SIZE[2] * 0.38 * view.scale, "hole"))
    sheet.add(view.box((left, right), (centre - 0.4, centre + 0.4), "hole", ' style="stroke:none"'))


def draw_screw(view, g, sheet):
    """The heads of the seat's two screws under the free end, one behind the other."""
    sheet.add(view.box((-SCREW_HEAD[1] / 2, SCREW_HEAD[1] / 2), g["heads"], "steel"))


def draw_adapter(view, g, sheet):
    """The collet adapter, the propeller's hub, the washer and the lock nut, on the axis."""
    top = g["hub"][1]
    sheet.add(view.box((-COLLET[1] / 2, COLLET[1] / 2), g["collet"], "adapter"),
              view.box((-FLANGE[1] / 2, FLANGE[1] / 2), g["flange"], "adapter"),
              view.box((-2.5, 2.5), (top, g["thread_end"]), "adapter"),
              view.box((-HUB[1] / 2, HUB[1] / 2), g["hub"], "propeller"),
              view.box((-NUT[1] / 2 - 1, NUT[1] / 2 + 1), (top, top + 0.5), "steel"),
              view.box((-NUT[1] / 2, NUT[1] / 2), (top + 0.5, top + 0.5 + NUT[0]), "steel"))


def locker_outline(g):
    """A locker on the base inside the wall, in (distance from the axis, height): its body,
    and its lip over the foot's tab."""
    inner = g["inner"]
    lip_outer, lip_inner, body_inner = inner - 1, inner - TAB[0] - 2, inner - 1 - LOCKER[0]
    return [(lip_outer, LOCKER[1]), (body_inner, LOCKER[1]), (body_inner, 0), (lip_inner, 0),
            (lip_inner, TAB[1] + 0.5), (lip_outer, TAB[1] + 0.5)]


def draw_cage_section(view, g, sheet):
    """The cage cut through the axis: the far wall's lattice seen through, the two cut walls
    with their bands, the lid, and the foot opposite the electronics, its tab under its locker."""
    inner, outer = g["inner"], g["outer"]
    sheet.add(view.box((-inner, inner), g["wall"], "farlattice"))
    for sign in (-1, 1):
        sheet.add(view.box((sign * inner, sign * outer), g["wall"], "wall"))
        for band in g["bands"]:
            sheet.add(view.box((sign * inner, sign * outer), band, "band"))
    sheet.add(view.box((-outer, outer), g["lid"], "wall"))
    sheet.add(view.box((-outer, -inner), (0, g["wall"][0]), "band"))
    sheet.add(view.box((-inner, -inner + TAB[0]), (0, TAB[1]), "band"))
    sheet.add(view.shape([(-r, z) for r, z in locker_outline(g)], "fixed"))


def barb_outline(face, centre):
    """A barb's outline seen from its side, in (across, height) millimetres: up one side from its
    face at this height to its open end and down the other, round its axis at this distance."""
    up, down = [], []
    for distance, across in BARB:
        up.append((centre + across / 2, face + distance))
        down.append((centre - across / 2, face + distance))
    return up + down[::-1]


def probe_side(g, bottom):
    """The wake probe seen from the side, along the cell's line, as (points, class) in drawing
    order: the tray on its post, broken off at the bottom; the SDP810's body and its two barbs; and
    the P- tube over the P- barb and up into its bend, which hides the bend's far leg."""
    post, body, tray = g["post_x"], g["sensor_x"], g["tray"]
    printed = [(post[0], bottom), (post[0], tray[0]), (body[0], tray[0]), (body[0], tray[1]), (body[1], tray[1]),
               (body[1], tray[0]), (post[1], tray[0]), (post[1], bottom)]
    sensor = [(body[0], g["sensor"][0]), (body[1], g["sensor"][0]), (body[1], g["sensor"][1]),
              (body[0], g["sensor"][1])]
    half = TUBE[1] / 2
    tube = [(g["minus_x"] - half, g["collar"][1]), (g["minus_x"] + half, g["collar"][1]),
            (g["minus_x"] + half, g["u_top"]), (g["minus_x"] - half, g["u_top"])]
    return ((printed, "probe"), (sensor, "sensor"), (barb_outline(g["barb_face"], 0.0), "sensor"),
            (barb_outline(g["barb_face"], g["minus_x"]), "sensor"), (tube, "tubefill"))


def bend_outline(g, bottom, side):
    """The P- tube seen along the cell, in (across, height) millimetres on the probe's side: up from
    the barb's collar, over in its half circle to the post's outer face, and down it to this height."""
    half, centre = TUBE[1] / 2, WAKE_RADIUS + U_TURN
    outer, inner = [], []
    for step in range(25):
        angle = math.pi * step / 24
        outer.append((side * (centre - (U_TURN + half) * math.cos(angle)),
                      g["wake_mouth"] + (U_TURN + half) * math.sin(angle)))
        inner.append((side * (centre - (U_TURN - half) * math.cos(angle)),
                      g["wake_mouth"] + (U_TURN - half) * math.sin(angle)))
    return ([(side * (WAKE_RADIUS - half), g["collar"][1])] + outer
            + [(side * (g["tube_down"] + half), bottom), (side * (g["tube_down"] - half), bottom)]
            + inner[::-1] + [(side * (WAKE_RADIUS + half), g["collar"][1])])


def draw_probe_end(g, sheet, left, top, scale):
    """The wake probe seen along the cell, cut through the motor's axis and seen from the electronics
    side, its side to the right: beyond the cut, the post and the P- tube bent over to it; the stack
    on the free end and the support's tip behind the slot; the SDP810 and its tray cut through, with
    the P+ barb's bore and, dashed, the optional sleeve on its end; and each propeller's slipstream
    narrowing from its tip (actuator-disc theory), with the air that reaches the mouth.  Returns the
    view."""
    span, heights = (-14.0, 54.0), (62.0, 156.0)
    width, height = (span[1] - span[0]) * scale, (heights[1] - heights[0]) * scale
    view = View(scale, left - span[0] * scale, top + heights[1] * scale)
    side = WAKE_SIDE

    def across(*distances):
        """Distances from the cell's line, put on the probe's side, in the view's left-to-right order."""
        placed = []
        for value in distances:
            placed.append(side * value)
        return (min(placed), max(placed))

    sheet.defs.append(f'<clipPath id="probe">{rect(left, top, width, height, "inset")}</clipPath>')
    sheet.add(rect(left, top, width, height, "inset"), '<g clip-path="url(#probe)">')
    plane = g["plane"]
    sheet.add(line(*view(span[0], plane), *view(span[1], plane), "plane"),
              line(*view(0, heights[0]), *view(0, heights[1]), "axis"))
    # The slipstreams' edges, from each propeller's tip, marked on the plane, down past the mouth.
    for d in DIAMETERS:
        edge = []
        for step in range(41):
            z = plane - (plane - heights[0]) * step / 40
            edge.append(view(side * d / 2 * contraction(plane - z, d / 2), z))
        tip = view(side * d / 2, plane)
        sheet.add(polyline(edge, "slipstream"), line(tip[0], tip[1] - 5, tip[0], tip[1] + 5, "streamline"))
    # Beyond the cut: the post up to the tray's top, and the P- tube from its barb, behind the P+ barb,
    # over to the post and down it.
    sheet.add(view.box(across(*g["post_across"]), (heights[0], g["tray"][1]), "probe"),
              view.shape(bend_outline(g, heights[0], side), "tubefill"))
    # The stack and the support's tip behind the slot, as in the side views; the screws' heads cut through.
    sheet.add(view.box((-SUPPORT[0] / 2, SUPPORT[0] / 2), (heights[0], g["support_top"]), "fixed"))
    for centre in (-CELL_HOLE_SPACING / 2, CELL_HOLE_SPACING / 2):
        sheet.add(view.box((centre - SCREW_HEAD[1] / 2, centre + SCREW_HEAD[1] / 2), g["heads"], "steel"))
    sheet.add(view.box((-CELL_SIZE[1] / 2, CELL_SIZE[1] / 2), g["cell"], "cell"),
              view.box((-SEAT[1] / 2, SEAT[1] / 2), g["seat"], "seat"),
              view.box((-MOTOR[1] / 2, MOTOR[1] / 2), g["motor"], "motor"))
    draw_adapter(view, g, sheet)
    # The tray and the SDP810's body cut through, and the P+ barb cut through its axis, its bore
    # white and chamfered at the open end; the sleeve's two walls dashed over the barb's end.
    sheet.add(view.box(across(*g["sensor_across"]), g["tray"], "probe"),
              view.box(across(*g["sensor_across"]), g["sensor"], "sensor"))
    outline = []
    for x, z in barb_outline(g["barb_face"], WAKE_RADIUS):
        outline.append((side * x, z))
    sheet.add(view.shape(outline, "sensor"))
    bore, opening, mouth = BARB_BORE[0] / 2, BARB_BORE[1] / 2, g["wake_mouth"]
    chamfer = mouth - (opening - bore)
    sheet.add(view.shape([(side * (WAKE_RADIUS - bore), g["barb_face"]), (side * (WAKE_RADIUS + bore), g["barb_face"]),
                          (side * (WAKE_RADIUS + bore), chamfer), (side * (WAKE_RADIUS + opening), mouth),
                          (side * (WAKE_RADIUS - opening), mouth), (side * (WAKE_RADIUS - bore), chamfer)], "bore"))
    tip, rim = BARB[-1][1] / 2, SLEEVE[0] / 2
    for sign in (-1, 1):
        sheet.add(view.shape([(side * (WAKE_RADIUS + sign * tip), g["sleeve"][0]),
                              (side * (WAKE_RADIUS + sign * rim), g["sleeve"][0]),
                              (side * (WAKE_RADIUS + sign * rim), g["sleeve"][1]),
                              (side * (WAKE_RADIUS + sign * tip), mouth)], "probehidden"))
    # The air the mouth reads, from the disc down: the middle propeller's.
    middle_diameter = DIAMETERS[len(DIAMETERS) // 2]
    start = WAKE_RADIUS / contraction(g["wake_depth"], middle_diameter / 2)
    stream = []
    for step in range(21):
        z = plane - (plane - mouth - 2) * step / 20
        stream.append(view(side * start * contraction(plane - z, middle_diameter / 2), z))
    sheet.add(polyline(stream, "streamline"),
              arrowhead(*stream[-1], math.atan2(stream[-1][1] - stream[-2][1], stream[-1][0] - stream[-2][0]),
                        "streamhead", 6.0))
    sheet.add("</g>", rect(left, top, width, height, "marker"))
    return view


def draw_microphones(view, g, sheet):
    """The three modules on the wall's inside, on the electronics side, their ports dark."""
    for _, z in g["microphones"]:
        sheet.add(view.box((g["port"], g["inner"]), (z - MODULE[0] / 2, z + MODULE[0] / 2), "microphone"))
        sheet.add(circle(*view(g["port"], z), 2.0, "port"))


def draw_vibration_side(view, g, sheet, bottom):
    """The vibration sensor on the holder's top seen from the side, one screw behind the other: its board, its chip
    and its tallest part, the regulator, a screw's head and, dashed in the holder, its insert and the screw's end;
    then its ribbon from the pads over the far face's top edge and down it to this height, and the tie that holds
    it there."""
    edge, pins = g["vibration_x"]           # the edge away from the pins, and the pin edge
    low, high = g["vibration_z"]
    sheet.add(view.box((edge, pins), (low, high), "vibration"))
    # The chip and the regulator, read off the photograph: from the edge away from the pins, their length, height.
    for start, length, tall in ((3.4, 2.0, 0.9), (4.4, 3.0, VIBRATION_PARTS)):
        sheet.add(view.box((edge + start, edge + start + length), (high, high + tall), "part"))
    hole = g["vibration_holes"][0][0]
    sheet.add(view.box((hole - M2_INSERT[1] / 2, hole + M2_INSERT[1] / 2), (low - M2_INSERT[0], low), "hidden"),
              view.box((hole - 1.0, hole + 1.0), (high - M2_SCREW[0], low - M2_INSERT[0]), "hidden"),
              view.box((hole - M2_SCREW[1] / 2, hole + M2_SCREW[1] / 2), (high, high + M2_SCREW[2]), "steel"))
    half = RIBBON[2] / 2
    sheet.add(view.trace([(g["vibration_pads"], high + half), (pins + 0.6, high + half), (HOLDER[1] - 1.0, low + half),
                          (HOLDER[1] + half, low - 1.0), (HOLDER[1] + half, bottom)], "ribbon"))
    sheet.add(view.trace([(HOLDER[1] - 0.6, g["ribbon_tie"]), (HOLDER[1] + RIBBON[2] + 0.8, g["ribbon_tie"])], "tie"))


def draw_electronics(view, g, sheet):
    """The electronics beside the cage, seen from the side as the stand is: the tray on the bench with its posts,
    the IO board on the short ones and the P4 board on it, the perfboard on the tall ones with a socket at its edge
    facing the cage, and on its far end the display's A-frame, the display on the face towards the seated person
    and the SEN0253 under it.  Returns points for the labels: the display, the SEN0253, the perfboard's far end and
    the P4 board."""
    near, far = g["perfboard_x"]
    margin = ELECTRONICS_TRAY[2]
    floor = -BASE_THICKNESS + ELECTRONICS_TRAY[0]
    io_middle = near + I2C_IN                   # the IO board's I2C block, I2C_IN in from the perfboard's edge
    io_edges = (io_middle - IO_BOARD[0] / 2, io_middle + IO_BOARD[0] / 2)
    sheet.add(view.box((near - margin, far + margin), (-BASE_THICKNESS, floor), "fixed"))
    for x in (near + 3.5, far - 3.5):           # the tall posts at the perfboard's corners
        sheet.add(view.box((x - 3.5, x + 3.5), (floor, g["perfboard"][0]), "fixed"))
    for x in (io_middle - 16, io_middle + 16):  # the short posts under the IO board's holes, 32 mm apart
        sheet.add(view.box((x - 3, x + 3), (floor, g["io_board"][0]), "fixed"))
    sheet.add(view.box(io_edges, g["io_board"], "steel"))
    # The P4 board on its two socket rows, near the IO board's edge, and a USB-C socket on its top at the far end.
    board_edges = (io_edges[0] + 3, io_edges[0] + 28)
    top = g["io_board"][1] + P4_TOP
    for x in (board_edges[0], board_edges[1] - 2.5):
        sheet.add(view.box((x, x + 2.5), (g["io_board"][1], top - 4.8), "steel"))
    sheet.add(view.box(board_edges, (top - 4.8, top - 3.2), "steel"),
              view.box((middle(board_edges) - 4.5, middle(board_edges) + 4.5), (top - 3.2, top), "adapter"))
    sheet.add(view.box((near, far), g["perfboard"], "perfboard"),
              view.box((near + 1, near + 6), (g["perfboard"][1], g["perfboard"][1] + 7), "steel"))
    # The A-frame: its face, the display's height and DISPLAY[2] more top and bottom, tilted back g["tilt"] from
    # vertical towards the cage; its back leg the same; 3 mm thick.  The display lies on the face, the SEN0253
    # on the perfboard under the ridge.
    face = DISPLAY[0] + 2 * DISPLAY[2]
    tilt = math.radians(g["tilt"])
    base = g["perfboard"][1]
    foot = far - 3.0
    ridge = (foot - face * math.sin(tilt), base + face * math.cos(tilt))
    back = ridge[0] - face * math.sin(tilt)
    out = (math.cos(tilt), math.sin(tilt))      # the face's outward normal, towards the seated person
    sheet.add(view.shape([(foot, base), ridge, (back, base), (back + 3.5, base), (ridge[0], ridge[1] - 4.0),
                          (foot - 3.5, base)], "fixed"))
    sheet.add(view.box((ridge[0] - 16, ridge[0] + 16), (base, base + 4), "steel"))
    up = (-math.sin(tilt), math.cos(tilt))      # along the face, from its foot to the ridge
    start = (foot + DISPLAY[2] * up[0], base + DISPLAY[2] * up[1])
    end = (start[0] + DISPLAY[0] * up[0], start[1] + DISPLAY[0] * up[1])
    thick = DISPLAY[1]
    sheet.add(view.shape([start, end, (end[0] + thick * out[0], end[1] + thick * out[1]),
                          (start[0] + thick * out[0], start[1] + thick * out[1])], "display"))
    # The panel's glass on the display's face, 4 mm short of its two ends.
    corners = []
    for along, depth in ((4, thick), (DISPLAY[0] - 4, thick), (DISPLAY[0] - 4, thick - 1.6), (4, thick - 1.6)):
        corners.append((start[0] + along * up[0] + depth * out[0], start[1] + along * up[1] + depth * out[1]))
    sheet.add(view.shape(corners, "glass"))
    centre = middle((start[0], end[0])) + thick * out[0], middle((start[1], end[1])) + thick * out[1]
    return {"display": view(*centre), "sen0253": view(ridge[0] + 10, base + 2), "perfboard": view(far - 10, base),
            "p4": view(middle(board_edges), top - 4)}


# ============================================================== the pictures


def draw_overview(g):
    """The README's picture: the stand in its cage, the electronics beside it, no wiring."""
    sheet = Sheet(960, 530, "propeller_prober: the stand and the electronics",
                  "Side view, cut through the motor's axis. The propeller pulls up; the cage stands over the "
                  "stand; the electronics sit beside it.")
    view = View(1.15, 380, 455)
    inner, outer, half = g["inner"], g["outer"], g["base_half"]
    sheet.defs.append(lattice_pattern("farlattice", view.scale, "#d6e6f3", "#ffffff"))
    bench_top = view(0, -BASE_THICKNESS)[1]
    sheet.add(rect(20, bench_top, 920, 13, "bench"))
    sheet.add(view.box((-half, half), (-BASE_THICKNESS, 0), "fixed"))
    draw_cage_section(view, g, sheet)
    draw_stand(view, g, sheet)
    draw_microphones(view, g, sheet)
    # The microphones' leads down the wall's outside, and every cable in one bundle to the electronics.
    lead_x = outer + 3
    for _, z in g["microphones"]:
        sheet.add(view.trace([(inner, z), (lead_x, z)], "micwire"))
    sheet.add(view.trace([(lead_x, g["microphones"][0][1]), (lead_x, 2), (half, 2), (half + 4, -BASE_THICKNESS + 3)],
                         "micwire"))
    # The electronics on their tray, and the cables in one bundle up to the perfboard's edge facing the cage.
    sheet.style = ELECTRONICS_STYLE
    points = draw_electronics(view, g, sheet)
    sheet.add(text(view(g["perfboard_x"][0] + 10, 0)[0], view(0, g["perfboard"][1] + 13)[1], "electronics", "bold"))
    socket = g["perfboard"][1] + 3.5
    sheet.add(view.curve((half + 4, -BASE_THICKNESS + 3), (g["perfboard_x"][0] - 18, -BASE_THICKNESS + 3),
                         (g["perfboard_x"][0] - 12, socket), (g["perfboard_x"][0], socket), css="bundle"))

    sheet.label(24, 118, ["lid: it catches a", "propeller that comes off"], [view(-105, 296)])
    sheet.label(24, 196, ["cage: a printed lattice", "cylinder, twisted onto", "the base"], [view(-155, 225)])
    sheet.label(24, 286, ["propeller"], [view(-50, g["plane"])])
    sheet.label(24, 318, ["motor"], [view(-MOTOR[1] / 2, middle(g["motor"]))])
    sheet.label(24, 346, ["load cell"], [view(g["cell_x"][0], middle(g["cell"]))])
    sheet.label(24, 384, ["holder and support:", "one print with the base"], [view(g["support_x"][0], 58)])
    sheet.label(24, 506, ["base, clamped to the bench"], [view(-120, -5)])
    sheet.label(598, 232, ["three microphones, on the", "wall's inside, on the side", "facing the electronics"],
                [view(inner, z) for _, z in g["microphones"]])
    sheet.label(805, 366, ["the display on its", "printed stand, the", "SEN0253 under it"],
                [points["display"], points["sen0253"]], css="small")
    sheet.label(805, 420, ["the perfboard, on", "four posts"], [points["perfboard"]], css="small")
    sheet.label(805, 454, ["the P4 board, on the tray"], [points["p4"]], css="small")
    middle_x = g["perfboard_x"][0] - 14
    sheet.label(view(middle_x, 0)[0], 506, ["one cable bundle"], [view(middle_x, 16)], "middle")
    return sheet


def draw_side(g):
    """The whole stand cut through the motor's axis along the cell, with its main heights."""
    sheet = Sheet(1000, 630, "The stand, cut through the motor's axis",
                  "Heights in mm above the base's top. The electronics are to the right: the holder, the cables "
                  "and the microphones are on that side.")
    view = View(1.6, 470, 568)
    inner, outer, half = g["inner"], g["outer"], g["base_half"]
    sheet.defs.append(lattice_pattern("farlattice", view.scale, "#d6e6f3", "#ffffff"))
    bench_top = view(0, -BASE_THICKNESS)[1]
    sheet.add(rect(20, bench_top, 960, 13, "bench"))
    sheet.add(view.box((-half, half), (-BASE_THICKNESS, 0), "fixed"))
    draw_cage_section(view, g, sheet)
    left, plane_y = view(-outer, g["plane"])
    right, _ = view(outer, g["plane"])
    sheet.add(line(left, plane_y, right, plane_y, "plane"))
    draw_stand(view, g, sheet)
    draw_microphones(view, g, sheet)
    lead_x = outer + 3
    for _, z in g["microphones"]:
        sheet.add(view.trace([(inner, z), (lead_x, z)], "micwire"))
    sheet.add(view.trace([(lead_x, g["microphones"][0][1]), (lead_x, 2), (half, 2)], "micwire"))
    exit_point = view(half, g["base_groove"])
    sheet.add(arrow((exit_point[0], bench_top - 6), (968, bench_top - 6), "arrow", "arrowhead"))

    # A ruler for every height, and the heights that matter written out.
    ruler = 150
    for z in range(0, int(CAGE_HEIGHT) + 1, 10):
        y = view(0, z)[1]
        if z % 50 == 0:
            sheet.add(line(ruler - 9, y, ruler, y, "dimension"), text(ruler - 13, y + 4, f"{z}", "dimtext", "end"))
        else:
            sheet.add(line(ruler - 4, y, ruler, y, "dimension"))
    sheet.add(line(ruler, view(0, 0)[1], ruler, view(0, CAGE_HEIGHT)[1], "dimension"))
    sheet.label(24, view(0, CAGE_HEIGHT)[1] - 14, ["mm above the base"], css="dimtext")
    sheet.label(view(-inner + 8, 0)[0], plane_y - 22, ["propeller plane,", f"{g['plane']:.0f} mm"])
    edge = view(-16, 0)[0]
    sheet.label(edge, view(0, 124)[1] + 4, [f"motor, {g['motor'][0]:.0f}-{g['motor'][1]:.0f} mm"],
                [view(-MOTOR[1] / 2, 123)], "end")
    sheet.label(edge, view(0, 107)[1] + 4, [f"seat, {g['seat'][0]:.0f}-{g['seat'][1]:.0f} mm"],
                [view(-SEAT[1] / 2, middle(g["seat"]))], "end")
    sheet.label(edge, view(0, 89)[1] + 4, [f"load cell, {g['cell'][0]:.0f}-{g['cell'][1]:.0f} mm"],
                [view(g["cell_x"][0], g["cell"][1] - 1)], "end")
    sheet.label(edge, view(0, 71)[1] + 4, [f"support, top at {g['support_top']:.0f} mm"],
                [view(g["support_x"][0], 70)], "end")
    sheet.label(view(middle(HOLDER[:2]), 0)[0], view(0, 50)[1], ["holder"], align="middle")
    sheet.label(view(-half + 4, 0)[0], view(0, -BASE_THICKNESS / 2)[1] + 4,
                [f"base, {BASE_THICKNESS:.0f} mm thick"], css="small")
    sheet.label(view(-inner + 8, 0)[0], view(0, 52)[1], ["foot and locker:", "the twist lock"],
                [view(-inner + 10, LOCKER[1] - 1)])
    text_x = view(outer + 18, 0)[0]
    sheet.label(text_x, view(0, CAGE_HEIGHT)[1] + 4, [f"lid, top at {CAGE_HEIGHT:.0f} mm"], [view(128, 296)])
    for name, z in g["microphones"]:
        sheet.label(text_x, view(0, z)[1] + 4, [f"{name}, {z:.0f} mm"], [view(g["inner"], z)])
    sheet.label(text_x, view(0, 214)[1], ["cage wall: a lattice", f"{LATTICE[0]:.0f} mm deep"],
                [view(outer - 4, 212)])
    sheet.label(text_x + 12, view(0, 14)[1], [f"the gap under the wall, {FOOT[0]:.0f} mm:",
                                              "the cables leave here"], [view(outer + 1, 10)])
    sheet.label(968, bench_top + 32, ["to the electronics"], align="end")
    return sheet


def draw_cell_view(g):
    """The holder, the cell and the support enlarged: the glued end, the 1 mm gap, the channel and
    its pin, the motor on its seat, the phase leads' loop and the adapter; and the wake probe, dashed
    behind the support, and drawn again seen along the cell."""
    sheet = Sheet(1000, 620, "The holder, the cell and the support",
                  "Seen from the side, enlarged; what lies inside or behind the prints is dashed.")
    sheet.style = PROBE_STYLE + SENSOR_STYLE
    view = View(4.5, 326, 799)
    bottom = 55.0
    # The support and the holder, broken off above the base.
    outline = holder_outline(g, bottom)[1:-1]
    teeth = []
    step = (HOLDER[1] - g["support_x"][0]) / 16
    for index in range(17):
        teeth.append((HOLDER[1] - index * step, bottom + (1.2 if index % 2 else 0.0)))
    sheet.add(view.shape(outline + teeth, "fixed"))
    # The channel: from the notch in the support's near side along its top under the cell,
    # and down through the holder, wider there.
    floor = g["channel"][0]
    sheet.add(view.trace([(g["mouth_x"][1], floor), (g["down_x"][0], floor), (g["down_x"][0], bottom + 1.5)],
                         "hidden"))
    sheet.add(view.trace([(g["down_x"][1], g["pocket"][0]), (g["down_x"][1], bottom + 1.5)], "hidden"))
    sheet.add(view.box(g["mouth_x"], g["channel"], "notch"))
    wire_z = floor + PHASE_LEAD / 2 + 0.5
    sheet.add(view.trace([(g["mouth_x"][1], wire_z), (CHANNEL_DOWN - 1, wire_z), (CHANNEL_DOWN - 1, bottom + 1.5)],
                         "phasehidden"))
    sheet.add(view.trace([(CHANNEL_DOWN + 1, g["pocket"][0]), (CHANNEL_DOWN + 1, bottom + 1.5)], "cellhidden"))
    sheet.add(circle(*view(CHANNEL_DOWN, PIN[0]), PIN[1] / 2 * view.scale, "pin"))
    # The plane, behind the stack, short of the probe's own picture.
    left, plane_y = view(-28, g["plane"])
    right, _ = view(40, g["plane"])
    sheet.add(line(left, plane_y, right, plane_y, "plane"))
    # The cell, the screws' heads over the slot, the seat, the motor, the adapter.
    draw_cell(view, g, sheet)
    draw_screw(view, g, sheet)
    sheet.add(view.shape(seat_outline(g), "seat"))
    sheet.add(view.box((-MOTOR[1] / 2, MOTOR[1] / 2), g["motor"], "motor"))
    draw_adapter(view, g, sheet)
    # The cell's cable over the holder's top into the channel, then the pocket's near wall in
    # front of the glued end; the phase leads' loop, in front of the cell, down into the notch.
    exit_z = middle(g["cell"])
    sheet.add(view.curve((g["cell_x"][1], exit_z), (CHANNEL_DOWN - 2.5, exit_z), (CHANNEL_DOWN + 1, exit_z),
                         (CHANNEL_DOWN + 1, g["pocket"][0]), css="cellwire"))
    sheet.add(view.box(g["pocket_x"], g["pocket"], "fixed"))
    start = (MOTOR[1] / 2 - 1, g["motor"][0] + 1.5)
    sheet.add(view.curve(start, (CHANNEL_MOUTH - 1, start[1]), (CHANNEL_MOUTH + 0.5, start[1] - 2),
                         (CHANNEL_MOUTH + 0.5, start[1] - 7), (CHANNEL_MOUTH + 0.5, 100), (CHANNEL_MOUTH, 97),
                         (CHANNEL_MOUTH, wire_z), css="phase"))
    sheet.add(view.trace([(CHANNEL_MOUTH, wire_z), (g["mouth_x"][1], wire_z)], "phase"))
    # The joints lengthening the motor's own leads, staggered along the channel, one at a time.
    joint_low = floor + 0.5
    for index in range(3):
        start_x = g["joints_x"][0] + index * PHASE_JOINT[1]
        sheet.add(view.box((start_x + 0.4, start_x + PHASE_JOINT[1] - 0.4),
                           (joint_low, joint_low + PHASE_JOINT[0]), "phasehidden"))
    # The wake probe behind the support and the cell, dashed over them: its tray on its post, the
    # SDP810 and its barbs, and the P- tube rising into its bend, which runs away from the cell's line.
    hidden = {"probe": "probehidden", "sensor": "sensorhidden", "tubefill": "tubehidden"}
    for points, css in probe_side(g, bottom + 1.5):
        sheet.add(view.shape(points, hidden[css]))
    # The vibration sensor on the holder's top, and its ribbon down the far face.
    draw_vibration_side(view, g, sheet, bottom + 1.5)

    # The gap, enlarged in a circle above the beam.
    source = (24.0, g["support_top"] + SUPPORT[2] / 2)
    centre_mm = (24.0, 125.0)
    radius = 49.5
    centre = view(*centre_mm)
    zoom = 20.0

    def inset(x, z):
        return (centre[0] + (x - source[0]) * zoom, centre[1] - (z - source[1]) * zoom)

    sheet.defs.append(f'<clipPath id="inset">{circle(centre[0], centre[1], radius, "inset")}</clipPath>')
    marker = view(*source)
    sheet.add(circle(marker[0], marker[1], 8, "marker"),
              line(marker[0], marker[1] - 8, centre[0], centre[1] + radius, "marker"),
              circle(centre[0], centre[1], radius, "inset"))
    span = radius / zoom + 1
    top_left = inset(source[0] - span, g["cell"][0] + 3)
    cell_bottom = inset(0, g["cell"][0])[1]
    support_top = inset(0, g["support_top"])[1]
    sheet.add('<g clip-path="url(#inset)">',
              rect(top_left[0], top_left[1], 2 * span * zoom, cell_bottom - top_left[1], "cell"),
              rect(top_left[0], support_top, 2 * span * zoom, 3 * zoom, "fixed"), "</g>",
              circle(centre[0], centre[1], radius, "marker"))
    x_arrows = centre[0] - 14
    sheet.add(arrow((x_arrows, cell_bottom - 26), (x_arrows, cell_bottom), "dimension", "dimhead", 7))
    sheet.add(arrow((x_arrows, support_top + 26), (x_arrows, support_top), "dimension", "dimhead", 7))
    sheet.add(text(x_arrows + 8, (cell_bottom + support_top) / 2 + 4.5, f"{SUPPORT[2]:g} mm", "dimtext"))

    # Labels.
    sheet.label(190, view(0, 156)[1], ["propeller's hub,", f"{g['plane']:.0f} mm above the base"],
                [view(-HUB[1] / 2, g["plane"])], "end")
    sheet.label(190, view(0, 141)[1], ["adapter: a collet on the", "shaft, an M5 lock nut"],
                [view(-COLLET[1] / 2, 140)], "end")
    sheet.label(190, view(0, 97)[1], ["phase leads: a short slack", "loop into the notch, then",
                                      "three staggered joints"],
                [view(CHANNEL_MOUTH, wire_z + 0.6), view(g["joints_x"][0] + 1.5 * PHASE_JOINT[1], joint_low)], "end")
    sheet.label(190, view(0, 80)[1] + 6, [f"support: {SUPPORT[2]:g} mm under the", "cell, one print with the",
                                          "holder and the base"], [view(g["support_x"][0], 75)], "end")
    sheet.label(190, view(0, 64)[1], ["slot across the support:", "the seat's screws are", "turned from here"],
                [view(0, middle((g["slot"][1], g["tray"][0])))], "end")
    sheet.label(view(0, 0)[0], view(0, middle(g["motor"]))[1] + 4, ["motor"], align="middle")
    sheet.label(view(0, 0)[0], view(0, middle(g["seat"]))[1] - 6, ["seat, the", "heat break"], align="middle",
                css="small")
    sheet.label(view(middle(HOLDER[:2]) + 4, 0)[0], view(0, 62)[1], ["holder"], align="middle")
    right_x = 795
    sheet.label(right_x, view(0, 113)[1], [f"load cell, TAL221 {CELL_RATING:.0f} g"], [view(35, g["cell"][1])])
    sheet.label(right_x, view(0, 106)[1], ["fixed end, glued into the", "pocket in the holder's top"],
                [view(middle(g["pocket_x"]), middle(g["pocket"]))])
    sheet.label(right_x, view(0, 98.2)[1], ["vibration sensor, screwed flat", "on the holder's top; its ribbon",
                                            "tied, then down the far face"],
                [view(g["vibration_x"][0] + 5.9, g["vibration_z"][1] + VIBRATION_PARTS),
                 view(HOLDER[1] + RIBBON[2] / 2, g["pocket"][0] - 3)])
    sheet.label(right_x, view(0, 85.33)[1], ["the cell's cable"], [view(CHANNEL_DOWN + 1, 92)])
    sheet.label(right_x, view(0, 79.33)[1], ["pin across the channel:", "it holds the wires"],
                [view(CHANNEL_DOWN, PIN[0])])
    sheet.label(right_x, view(0, 69.33)[1], ["wire channel (dashed): from", "the notch under the cell,",
                                             "down the holder, wider there,", "out along the base"],
                [view(g["down_x"][1], 72)])
    # Its leaders go to the P- tube and to the end of the P- barb's collar, both above the phase
    # leads' leaders, which a leader to the body, lower down, would cross.
    collar_end = g["minus_x"] - max(across for _, across in BARB) / 2
    sheet.label(190, view(0, 116)[1], ["wake probe (dashed), behind", "the support: the SDP810,",
                                       "barbs up, on its tray and", "post; its P- tube"],
                [view(g["minus_x"] - TUBE[1] / 2, g["u_top"] - 3), view(collar_end, middle(g["collar"]))],
                "end")

    # The wake probe seen along the cell, beside the stack.
    left, top, scale = 520, 94, 2.15
    end = draw_probe_end(g, sheet, left, top, scale)
    sheet.add(text(left, top - 20, "The wake probe, seen along the cell", "bold"),
              text(left, top - 5, "cut at the motor's axis, seen from the electronics side", "small"))
    side = WAKE_SIDE
    if side > 0:
        align = "start"
    else:
        align = "end"
    for d in DIAMETERS:
        foot = end(side * d / 2 * contraction(g["plane"] - 125, d / 2), 125)
        sheet.label(foot[0] + 3 * side, foot[1] + 4, [f"{d}"], align=align, css="dimtext")
    stream_start = WAKE_RADIUS / contraction(g["wake_depth"], DIAMETERS[len(DIAMETERS) // 2] / 2)
    label_x = end(54, 0)[0] + 18
    sheet.label(label_x, end(0, 152)[1] + 4,
                ["the air the mouth reads left the", f"disc about {stream_start:.0f} mm out"],
                [end(side * stream_start, g["plane"])])
    largest = max(DIAMETERS)
    sheet.label(label_x, end(0, 137)[1] + 4, ["the slipstreams' edges, dashed, from",
                                              "the tips of " + ", ".join(f"{d}" for d in DIAMETERS[:-1])
                                              + f" and {largest} mm propellers"],
                [end(side * largest / 2 * contraction(g["plane"] - 137, largest / 2), 137)])
    bend = math.radians(60)
    sheet.label(label_x, end(0, 121)[1] + 4, ["the P- tube, from its barb behind P+,", "over to the post and down it"],
                [end(side * (WAKE_RADIUS + U_TURN + (U_TURN + TUBE[1] / 2) * math.cos(bend)),
                     g["wake_mouth"] + (U_TURN + TUBE[1] / 2) * math.sin(bend))])
    sheet.label(label_x, end(0, 104)[1] + 4, ["the mouth, the P+ barb's open end, " f"{WAKE_RADIUS:g} mm",
                                              f"from the axis, {g['wake_depth']:.0f} mm under the plane;",
                                              "dashed, the optional sleeve"],
                [end(side * (WAKE_RADIUS + SLEEVE[0] / 2), g["sleeve"][1])])
    sheet.label(label_x, end(0, 81)[1] + 4, ["the SDP810 cut through, on its tray"],
                [end(side * (g["sensor_across"][1] - 3), middle(g["sensor"]))])
    # A scale bar.
    bar_left, bar_y = 726, 596
    sheet.add(line(bar_left, bar_y, bar_left + 10 * view.scale, bar_y, "dimension"),
              line(bar_left, bar_y - 4, bar_left, bar_y + 4, "dimension"),
              line(bar_left + 10 * view.scale, bar_y - 4, bar_left + 10 * view.scale, bar_y + 4, "dimension"),
              text(bar_left - 8, bar_y + 4, "10 mm", "dimtext", "end"))
    return sheet


def projected(radius, angle, along=0.0):
    """A point on the plan, seen from the electronics side: its distance across the view."""
    return radius * math.sin(math.radians(angle)) + along * math.cos(math.radians(angle))


def draw_cage(g):
    """The cage seen from the electronics side: lattice, lid and clips, feet, the microphones' line
    with their heights; and its twist lock cut through a foot."""
    sheet = Sheet(1000, 600, "The cage, seen from the electronics side",
                  "The microphones sit on the inside of the near wall, one above the other; heights in mm above "
                  "the base.")
    view = View(1.3, 380, 520)
    inner, outer, half = g["inner"], g["outer"], g["base_half"]
    sheet.defs.append(lattice_pattern("facelattice", view.scale, "#b8d7ec", "#f8fbfe"))
    bench_top = view(0, -BASE_THICKNESS)[1]
    sheet.add(rect(20, bench_top, 600, 13, "bench"))
    sheet.add(view.box((-half, half), (-BASE_THICKNESS, 0), "fixed"))
    # Through the gap under the wall: the lockers, and the foot at the back.
    for angle in FEET_ANGLES:
        if math.cos(math.radians(angle)) < 0:
            edges = []
            for along in (-FOOT[1] / 2, FOOT[1] / 2):
                edges.append(projected(outer, angle, along))
            sheet.add(view.box((min(edges), max(edges)), (0, FOOT[0]), "backfoot"))
            continue
        corners = []
        for radius in (inner - 1 - LOCKER[0], inner - 1):
            for along in (-FOOT[1] / 2, FOOT[1] / 2):
                corners.append(projected(radius, angle, along))
        sheet.add(view.box((min(corners), max(corners)), (0, LOCKER[1]), "fixed"))
    # The wall's face with its bands, the lid, the clips and the feet on the near side.
    sheet.add(view.box((-outer, outer), g["wall"], "face"))
    for band in g["bands"]:
        sheet.add(view.box((-outer, outer), band, "band"))
    sheet.add(view.box((-outer, outer), g["lid"], "band"))
    for angle in FEET_ANGLES:
        if math.cos(math.radians(angle)) < 0:
            continue
        centre = projected(outer, angle)
        sheet.add(view.box((centre - CLIP[1] / 2, centre + CLIP[1] / 2),
                           (g["lid"][1] + 2 - CLIP[0], g["lid"][1] + 2), "band"))
        edges = []
        for radius in (inner, outer):
            for along in (-FOOT[1] / 2, FOOT[1] / 2):
                edges.append(projected(radius, angle, along))
        sheet.add(view.box((min(edges), max(edges)), (0, FOOT[0]), "band"))
    # The microphones' line, the modules, and their leads down the outside.
    sheet.add(view.trace([(0, g["wall"][0] + 2), (0, g["wall"][1] - 2)], "axis"))
    left, plane_y = view(-outer, g["plane"])
    right, _ = view(outer, g["plane"])
    sheet.add(line(left, plane_y, right, plane_y, "plane"))
    for index, (_, z) in enumerate(g["microphones"]):
        lead = MODULE[1] / 2 + 3 + index * 2.5
        sheet.add(view.trace([(MODULE[1] / 2, z), (lead, z), (lead, -1)], "micwire"))
    for _, z in g["microphones"]:
        sheet.add(view.box((-MODULE[1] / 2, MODULE[1] / 2), (z - MODULE[0] / 2, z + MODULE[0] / 2), "microphone"))
        sheet.add(circle(*view(0, z), 2.2, "port"))
    sheet.add(view.box((-CHANNEL_WIDE[0] / 2, CHANNEL_WIDE[0] / 2), (-CHANNEL_WIDE[1], 0), "steel"))

    # The twist lock, cut through a foot, four times larger.
    scale = 4.0
    lock = View(scale, 700 - 126 * scale, 372 + 32 * scale)
    sheet.add(text(690, 350, "The twist lock, cut through a foot", "bold"),
              text(690, 366, f"A {TWIST:.0f}° turn slides each foot's tab under its locker's lip.", "small"))
    sheet.add(lock.box((126, 166), (-BASE_THICKNESS, 0), "fixed"),
              lock.shape(locker_outline(g), "fixed"),
              lock.box((inner, outer), (0, FOOT[0]), "band"),
              lock.box((inner - TAB[0], inner), (0, TAB[1]), "band"),
              lock.box((inner, outer), (FOOT[0], FOOT[0] + BAND), "band"),
              lock.box((inner, outer), (FOOT[0] + BAND, 32), "wall"))
    under = lock(0, -BASE_THICKNESS)[1] + 16
    sheet.add(text(lock(126, 0)[0], under, "the cage's inside", "small"),
              text(lock(166, 0)[0], under, "outside", "small", "end"))
    marker = view(projected(outer - 5, FEET_ANGLES[0]), FOOT[0] / 2)
    sheet.add(circle(marker[0], marker[1], 20, "marker"),
              line(marker[0] + 20, marker[1] - 4, 690, 440, "marker"))

    # Labels.
    sheet.label(160, view(0, 296)[1] + 4, ["lid, on three clips"], [view(-105, 296)], "end")
    sheet.label(160, view(0, 226)[1], ["lattice wall,", f"{LATTICE[0]:.0f} mm deep:", f"{LATTICE[1]:.0f} mm bars,",
                                       f"{LATTICE[2]:.0f} mm openings"], [view(-outer + 4, 214)], "end")
    sheet.label(160, view(0, 46)[1], ["feet: three,", "120° apart, none", "on this side"],
                [view(-projected(outer - 5, FEET_ANGLES[0]), 12)], "end")
    sheet.label(148, view(0, -5)[1] + 4, ["base"], [view(-half + 2, -5)], "end")
    label_x = view(MODULE[1] / 2 + 14, 0)[0]
    for name, z in g["microphones"]:
        if name == "MIC_PLANE":
            sheet.label(label_x, view(0, z)[1] - 6, [f"{name}, {z:.0f} mm"])
        else:
            sheet.label(label_x, view(0, z)[1] + 4, [f"{name}, {z:.0f} mm"])
    sheet.label(view(outer + 6, 0)[0], plane_y + 4, ["propeller plane"])
    sheet.label(label_x, view(0, 104)[1], ["each lead: out through the", "lattice, down the outside,",
                                           "to the electronics"], [view(MODULE[1] / 2 + 3 + 2.5, 100)])
    sheet.label(view(0, 0)[0], bench_top + 34, ["wire channel's exit: the motor's and the cell's leads"],
                [view(0, -CHANNEL[1] / 2)], "middle")
    lock_labels = ((FOOT[0] + BAND / 2, "bottom band", (outer - 3, FOOT[0] + BAND / 2)),
                   (12, "foot", (outer - 3, 12)),
                   (4.5, "locker's lip", (inner - 4, LOCKER[1] - 2)),
                   (-1, "tab, under the lip", (inner - 2, TAB[1] / 2)),
                   (-8, "base", (163, -5)))
    for z, content, anchor in lock_labels:
        sheet.label(870, lock(0, z)[1] + 4, [content], [lock(*anchor)])
    return sheet


def draw_plan(g):
    """The stand from above: which side the microphones are on, the electronics side, the wake probe
    with the way out of its tube and its wires, and the SHT45's slot beside the electronics."""
    sheet = Sheet(1000, 560, "The stand from above",
                  "The lid is not drawn. Every cable and the P- tube leave the cage on one side, towards the "
                  "electronics, and the microphones are on that side.")
    sheet.style = PROBE_STYLE + SENSOR_STYLE
    view = View(1.05, 360, 330)
    inner, outer, half = g["inner"], g["outer"], g["base_half"]
    sheet.add(view.box((-half, half), (-half, half), "baseplan"))
    # The wall, the feet under it, the lockers inside it, and the feet's tabs under the lockers (dashed).
    ring = []
    for radius, start, end in ((outer, 0, 360), (inner, 360, 0)):
        for index in range(97):
            angle = math.radians(start + (end - start) * index / 96)
            ring.append(view(radius * math.cos(angle), radius * math.sin(angle)))
    sheet.add(polygon(ring, "ring"))

    def piece(angle, radii, along):
        """A part round the axis at this angle: (distance, sideways) corners, turned into place."""
        cosine, sine = math.cos(math.radians(angle)), math.sin(math.radians(angle))
        corners = []
        for radius, side in ((radii[0], -along), (radii[1], -along), (radii[1], along), (radii[0], along)):
            corners.append(view(radius * cosine - side * sine, radius * sine + side * cosine))
        return corners

    for angle in FEET_ANGLES:
        sheet.add(polygon(piece(angle, (inner, outer), FOOT[1] / 2), "band"),
                  polygon(piece(angle, (inner - 1 - LOCKER[0], inner - 1), FOOT[1] / 2), "fixed"),
                  polygon(piece(angle, (inner - TAB[0], inner), FOOT[1] / 2 - 3), "hidden"))
    twist = []
    for index in range(13):
        bearing = math.radians(180 + TWIST - TWIST * index / 12)
        twist.append(view(166 * math.cos(bearing), 166 * math.sin(bearing)))
    sheet.add(polyline(twist, "arrow"),
              arrowhead(*twist[-1], math.atan2(twist[-1][1] - twist[-2][1], twist[-1][0] - twist[-2][0]), "arrowhead"))
    # The stand: the support, the holder with its pocket, the cell, the motor, a 100 mm propeller.
    sheet.add(view.box(g["support_x"], (-SUPPORT[0] / 2, SUPPORT[0] / 2), "fixed"),
              view.box(HOLDER[:2], (-HOLDER[2] / 2, HOLDER[2] / 2), "fixed"),
              view.box(g["pocket_x"], (-CELL_SIZE[1] / 2 - POCKET[1], CELL_SIZE[1] / 2 + POCKET[1]), "fixed"))
    left, right = g["cell_x"]
    inside_left, inside_right = g["free_end_x"][1], g["fixed_end_x"][0]
    wide, narrow = CELL_SIZE[1] / 2, CELL_BEAM_WIDTH / 2
    sheet.add(view.shape([(left, -wide), (inside_left, -wide), (inside_left, -narrow), (inside_right, -narrow),
                          (inside_right, -wide), (right, -wide), (right, wide), (inside_right, wide),
                          (inside_right, narrow), (inside_left, narrow), (inside_left, wide), (left, wide)], "cell"))
    sheet.add(circle(*view(0, 0), MOTOR[1] / 2 * view.scale, "motor"),
              circle(*view(0, 0), 50 * view.scale, "discplan"))
    # The wake probe: its groove along the base, dashed; the post's part beyond the SDP810's body,
    # which hides the tray; the optional sleeve's rim round the P+ barb's open end, the mouth; and the
    # P- tube from its barb over to the post.
    side = WAKE_SIDE

    def placed(pair):
        """Distances from the cell's line, put on the probe's side."""
        return (side * pair[0], side * pair[1])

    mouth_y = side * WAKE_RADIUS
    sheet.add(view.box((g["post_x"][0], half), placed(g["groove_across"]), "hidden"),
              view.box(g["post_x"], placed(g["post_across"]), "probe"),
              view.box(g["sensor_x"], placed(g["sensor_across"]), "sensor"),
              circle(*view(0, mouth_y), SLEEVE[0] / 2 * view.scale, "probe"),
              circle(*view(0, mouth_y), BARB_BORE[1] / 2 * view.scale, "port"),
              view.box((g["minus_x"] - TUBE[1] / 2, g["minus_x"] + TUBE[1] / 2),
                       placed((WAKE_RADIUS - TUBE[1] / 2, g["tube_down"] + TUBE[1] / 2)), "tubefill"))
    # The vibration sensor on the holder's top with its two screws' heads, and its ribbon's groove along the base,
    # dashed.
    sheet.add(view.box((HOLDER[1], half), placed(g["ribbon_groove"]), "hidden"),
              view.box(g["vibration_x"], placed(g["vibration_across"]), "vibration"))
    for x, across in g["vibration_holes"]:
        sheet.add(circle(*view(x, side * across), M2_SCREW[1] / 2 * view.scale, "steel"))
    # The wires in the base's channel out to the edge, the tie point, the microphone, its leads,
    # the electronics; the P- tube and the probe's lead along their groove.
    sheet.add(view.box((HOLDER[1], half), (-CHANNEL_WIDE[0] / 2, CHANNEL_WIDE[0] / 2), "hidden"))
    box_x = (g["outer"] + SOCKET_GAP, g["outer"] + SOCKET_GAP + ELECTRONICS[0])
    sheet.add(view.trace([(HOLDER[1], -1.2), (box_x[0], -1.2)], "phase"),
              view.trace([(HOLDER[1], 1.2), (box_x[0], 1.2)], "cellwire"),
              view.trace([(g["minus_x"], side * g["tube_down"]), (box_x[0], side * g["tube_down"])], "tube"),
              view.trace([(g["minus_x"], side * g["lead_across"]), (box_x[0], side * g["lead_across"])], "lead"))
    for offset in (8.0, 10.0, 12.0):
        sheet.add(view.trace([(g["inner"], offset), (box_x[0], offset)], "micwire"))
    # The vibration sensor's ribbon: over the holder's top to the far face, along its foot across the probe's
    # groove, along its own groove and on to the electronics' corner.
    groove = side * middle(g["ribbon_groove"])
    across = side * g["ribbon_across"]
    sheet.add(view.trace([(g["vibration_pads"], across), (g["ribbon_turn"], across), (g["ribbon_turn"], groove),
                          (half, groove), (box_x[0], side * (ELECTRONICS[1] / 2 - 1))], "ribbon"))
    # The SHT45 in its slot, out of the electronics' box on the long side the I2C block is on, the side the P- tube
    # reaches it from, the sensor dark in the slot.
    slot_y = side * (ELECTRONICS[1] / 2 + SHT45_SLOT[1] / 2)
    sheet.add(view.box((g["sht45_x"] - SHT45_SLOT[0] / 2, g["sht45_x"] + SHT45_SLOT[0] / 2),
                       (slot_y - SHT45_SLOT[1] / 2, slot_y + SHT45_SLOT[1] / 2), "probe"),
              circle(*view(g["sht45_x"], slot_y), 2.0, "room"))
    tie_x = half - TIE
    sheet.add(view.trace([(tie_x, -CHANNEL_WIDE[0] / 2 - 2), (tie_x, CHANNEL_WIDE[0] / 2 + 2)], "tie"))
    sheet.add(view.box((g["port"], g["inner"]), (-MODULE[1] / 2, MODULE[1] / 2), "microphone"))
    sheet.add(view.box(box_x, (-ELECTRONICS[1] / 2, ELECTRONICS[1] / 2), "box"))
    centre = view(middle(box_x), 0)
    sheet.add(text(centre[0], centre[1] - 8, "electronics", "bold", "middle"),
              text(centre[0], centre[1] + 10, "the perfboard, the display", "small", "middle"),
              text(centre[0], centre[1] + 25, "on it, the P4 board under it", "small", "middle"))

    # Labels.
    sheet.label(view(-half, 0)[0], view(0, half)[1] - 28, [f"base, {2 * half:.0f} mm square: one print with",
                                                           "the holder, the support and the lockers"],
                [view(-half + 12, half - 8)], css="small")
    sheet.label(view(-half, 0)[0] - 10, view(0, 32)[1], ["feet: three, 120° apart,", "none on the electronics",
                                                         f"side; a {TWIST:.0f}° twist locks", "them under the lockers"],
                [view(-outer + 4, 0), twist[6]], "end", "small")
    sheet.label(view(-110, 0)[0], view(0, -66)[1], ["the stand: holder, support,", "cell, motor; a 100 mm",
                                                    "propeller's circle, dashed"], [view(20, -3)], css="small")
    angle = math.radians(205)
    sheet.label(view(-half, 0)[0] - 10, view(0, -62)[1], [f"cage wall: Ø{CAGE_INNER:.0f} inside,",
                                                          f"Ø{2 * outer:.0f} outside"],
                [view(155 * math.cos(angle), 155 * math.sin(angle))], "end", "small")
    angle = math.radians(FEET_ANGLES[2])
    sheet.label(view(outer + 30, 0)[0] - 14, view(0, -118)[1], ["locker on the base,", "inside the wall"],
                [view(140 * math.cos(angle), 140 * math.sin(angle))], css="small")
    sheet.label(view(outer + 30, 0)[0], view(0, 215)[1], ["the vibration sensor's ribbon: down the",
                                                          "holder's far face, flat over the probe's",
                                                          "groove, then in a groove of its own, to the",
                                                          "plug it shares with the SDP810's lead"],
                [view(125, groove)])
    slot_right = g["sht45_x"] + SHT45_SLOT[0] / 2
    sheet.label(view(slot_right, 0)[0] + 14, view(0, slot_y)[1] - 1,
                ["the SHT45 in its own slot, open above and below"], [view(slot_right, slot_y)], css="small")
    sheet.label(view(43, 0)[0], view(0, -49.5)[1], ["vibration", "sensor on the", "holder's top"],
                [view(middle(g["vibration_x"]), side * g["vibration_across"][0])], css="small")
    sheet.label(view(outer + 30, 0)[0], view(0, 140)[1], ["the three microphones, one above the other,",
                                                          "on the wall's inside, on the electronics side"],
                [view(middle((g["port"], g["inner"])), MODULE[1] / 2)])
    sheet.label(view(outer + 30, 0)[0], view(0, 90)[1], ["the electronics side: every cable", "leaves the cage here"],
                [view(half + 10, 10)], css="bold")
    sheet.label(view(outer + 30, 0)[0], view(0, -62)[1], ["tie point: a cable", "tie round the cell's",
                                                          "extension"],
                [view(tie_x, -CHANNEL_WIDE[0] / 2 - 1.5)], css="small")
    # The first line short, clear of the locker over its end.
    sheet.label(view(-93, 0)[0], view(0, side * 112)[1], ["wake probe: the SDP810,",
                                                          "barbs up, on a post, its P+ barb's",
                                                          f"open end the mouth, {WAKE_RADIUS:g} mm from the",
                                                          "axis; the P- tube and the four wires",
                                                          "down the post, along a groove in the base"],
                [view(0, mouth_y)], css="small")
    return sheet


def main():
    root = Path(__file__).resolve().parent.parent
    g = layout()
    f = figures(g)
    budget = figures(g, budget=True)
    for name, draw in (("stand_overview.svg", draw_overview), ("stand_side.svg", draw_side),
                       ("stand_cell.svg", draw_cell_view), ("stand_cage.svg", draw_cage),
                       ("stand_plan.svg", draw_plan)):
        target = root / "doc" / name
        target.write_text(draw(g).svg(), encoding="utf-8")
        print(f"wrote {target.relative_to(root)}")
    for content in report(g, f, budget):
        print(content)


if __name__ == "__main__":
    main()
