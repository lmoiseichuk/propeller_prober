#!/usr/bin/env python3

# propeller-prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""Draw the stand's pictures and print every number doc/stand.md quotes.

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

# ---- the pictures
ELECTRONICS = (190.0, 90.0) # the electronics' box beside the cage: along, across (a place, not a size)

# ============================================================== geometry and numbers


def below(top, thickness):
    """A (bottom, top) pair from a top and a thickness."""
    return (top - thickness, top)


def middle(pair):
    return (pair[0] + pair[1]) / 2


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
    f["sway"] = (frequency(3 * ASA_MODULUS * across * 1e-12 / height ** 3 * JOINT_SHARE, top_mass),
                 frequency(3 * ASA_MODULUS * along * 1e-12 / height ** 3 * JOINT_SHARE, top_mass))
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
                f"<title>{escape(self.title)}</title>\n<style>{STYLE}</style>\n<defs>{''.join(self.defs)}</defs>\n")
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


def draw_microphones(view, g, sheet):
    """The three modules on the wall's inside, on the electronics side, their ports dark."""
    for _, z in g["microphones"]:
        sheet.add(view.box((g["port"], g["inner"]), (z - MODULE[0] / 2, z + MODULE[0] / 2), "microphone"))
        sheet.add(circle(*view(g["port"], z), 2.0, "port"))


# ============================================================== the pictures


def draw_overview(g):
    """The README's picture: the stand in its cage, the electronics beside it, no wiring."""
    sheet = Sheet(960, 530, "propeller-prober: the stand and the electronics",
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
    box_x = (280.0, 480.0)
    box_left, box_top = view(box_x[0], 60)
    box_right, _ = view(box_x[1], 60)
    start = view(half + 4, -BASE_THICKNESS + 3)
    sheet.add(line(start[0], start[1], box_left, start[1], "bundle"))
    sheet.add(rect(box_left, box_top, box_right - box_left, bench_top - box_top, "box"))
    centre = (box_left + box_right) / 2
    sheet.add(text(centre, box_top + 26, "electronics", "bold", "middle"),
              text(centre, box_top + 45, "the P4 board, the perfboard,", "small", "middle"),
              text(centre, box_top + 60, "the USB-C charger", "small", "middle"))

    sheet.label(24, 118, ["lid: it catches a", "propeller that comes off"], [view(-105, 296)])
    sheet.label(24, 196, ["cage: a printed lattice", "cylinder, twisted onto", "the base"], [view(-155, 225)])
    sheet.label(24, 286, ["propeller"], [view(-50, g["plane"])])
    sheet.label(24, 318, ["motor"], [view(-MOTOR[1] / 2, middle(g["motor"]))])
    sheet.label(24, 346, ["load cell"], [view(g["cell_x"][0], middle(g["cell"]))])
    sheet.label(24, 384, ["holder and support:", "one print with the base"], [view(g["support_x"][0], 58)])
    sheet.label(24, 506, ["base, clamped to the bench"], [view(-120, -5)])
    sheet.label(598, 232, ["three microphones, on the", "wall's inside, on the side", "facing the electronics"],
                [view(inner, z) for _, z in g["microphones"]])
    sheet.label(590, 446, ["one cable bundle"])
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
    its pin, the motor on its seat, the phase leads' loop and the adapter."""
    sheet = Sheet(1000, 620, "The holder, the cell and the support",
                  "Seen from the side, enlarged; what lies inside the prints is dashed.")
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
    # The plane, behind the stack.
    left, plane_y = view(-28, g["plane"])
    right, _ = view(100, g["plane"])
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
                [view(0, 74)], "end")
    sheet.label(view(0, 0)[0], view(0, middle(g["motor"]))[1] + 4, ["motor"], align="middle")
    sheet.label(view(0, 0)[0], view(0, middle(g["seat"]))[1] - 6, ["seat, the", "heat break"], align="middle",
                css="small")
    sheet.label(view(middle(HOLDER[:2]) + 4, 0)[0], view(0, 62)[1], ["holder"], align="middle")
    right_x = 795
    sheet.label(right_x, view(0, 113)[1], [f"load cell, TAL221 {CELL_RATING:.0f} g"], [view(35, g["cell"][1])])
    sheet.label(right_x, view(0, 106)[1], ["fixed end, glued into the", "pocket in the holder's top"],
                [view(middle(g["pocket_x"]), middle(g["pocket"]))])
    sheet.label(right_x, view(0, 97.5)[1], ["the cell's cable"], [view(CHANNEL_DOWN - 2, exit_z)])
    sheet.label(right_x, view(0, 90)[1], ["pin across the channel:", "it holds the wires"],
                [view(CHANNEL_DOWN, PIN[0])])
    sheet.label(right_x, view(0, 78)[1], ["wire channel (dashed): from", "the notch under the cell,",
                                          "down the holder, wider there,", "out along the base"],
                [view(g["down_x"][1], 72)])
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
    """The stand from above: which side the microphones are on, the electronics side."""
    sheet = Sheet(1000, 560, "The stand from above",
                  "The lid is not drawn. Every cable leaves the cage on one side, towards the electronics, "
                  "and the microphones are on that side.")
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
    # The wires in the base's channel out to the edge, the tie point, the microphone, its leads,
    # the electronics.
    sheet.add(view.box((HOLDER[1], half), (-CHANNEL_WIDE[0] / 2, CHANNEL_WIDE[0] / 2), "hidden"))
    box_x = (g["outer"] + SOCKET_GAP, g["outer"] + SOCKET_GAP + ELECTRONICS[0])
    sheet.add(view.trace([(HOLDER[1], -1.2), (box_x[0], -1.2)], "phase"),
              view.trace([(HOLDER[1], 1.2), (box_x[0], 1.2)], "cellwire"))
    for offset in (8.0, 10.0, 12.0):
        sheet.add(view.trace([(g["inner"], offset), (box_x[0], offset)], "micwire"))
    tie_x = half - TIE
    sheet.add(view.trace([(tie_x, -CHANNEL_WIDE[0] / 2 - 2), (tie_x, CHANNEL_WIDE[0] / 2 + 2)], "tie"))
    sheet.add(view.box((g["port"], g["inner"]), (-MODULE[1] / 2, MODULE[1] / 2), "microphone"))
    sheet.add(view.box(box_x, (-ELECTRONICS[1] / 2, ELECTRONICS[1] / 2), "box"))
    centre = view(middle(box_x), 0)
    sheet.add(text(centre[0], centre[1] - 8, "electronics", "bold", "middle"),
              text(centre[0], centre[1] + 10, "the P4 board,", "small", "middle"),
              text(centre[0], centre[1] + 25, "the perfboard", "small", "middle"))

    # Labels.
    sheet.label(view(-half, 0)[0], view(0, half)[1] - 14, [f"base, {2 * half:.0f} mm square: one print with the "
                                                           "holder, the support and the lockers"],
                [view(-half + 12, half - 8)], css="small")
    sheet.label(view(-half, 0)[0] - 10, view(0, 32)[1], ["feet: three, 120° apart,", "none on the electronics",
                                                         f"side; a {TWIST:.0f}° twist locks", "them under the lockers"],
                [view(-outer + 4, 0), twist[6]], "end", "small")
    sheet.label(view(-110, 0)[0], view(0, -66)[1], ["the stand: holder, support,", "cell, motor; a 100 mm",
                                                    "propeller's circle, dashed"], [view(20, -3)], css="small")
    angle = math.radians(235)
    sheet.label(view(-half + 18, 0)[0], view(0, -half)[1] + 26, [f"cage wall: Ø{CAGE_INNER:.0f} inside, "
                                                                 f"Ø{2 * outer:.0f} outside"],
                [view(155 * math.cos(angle), 155 * math.sin(angle))], css="small")
    angle = math.radians(FEET_ANGLES[2])
    sheet.label(view(95, 0)[0], view(0, -half)[1] + 26, ["locker on the base, inside the wall"],
                [view(140 * math.cos(angle), 140 * math.sin(angle))], css="small")
    sheet.label(view(outer + 30, 0)[0], view(0, 140)[1], ["the three microphones, one above the other,",
                                                          "on the wall's inside, on the electronics side"],
                [view(middle((g["port"], g["inner"])), MODULE[1] / 2)])
    sheet.label(view(outer + 30, 0)[0], view(0, 90)[1], ["the electronics side: every cable", "leaves the cage here"],
                [view(half + 10, 10)], css="bold")
    sheet.label(view(outer + 30, 0)[0], view(0, -62)[1], ["tie point: a cable tie round", "the cell's extension"],
                [view(tie_x, -CHANNEL_WIDE[0] / 2 - 1.5)], css="small")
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
