#!/usr/bin/env python3

# propeller_prober project, Copyright (c) 2026 Leonid Moiseichuk under MIT License

"""The propeller check's tests: tools/propeller_check.py on propellers these tests draw themselves.

    uv run --locked --python 3.13 python -B -m unittest tools/test_propeller_check.py   # from the root
    uv run --locked --python 3.13 python -B -m unittest tools.test_propeller_check.Pitch  # one class

Every propeller here is built from closed shells whose every number is known: a hub, a tube round
its bore; blades whose sections at every radius are drawn on the cylinder of that radius, at a pitch
angle of atan(pitch ÷ (2π r)), climbing counter-clockwise for a positive pitch, with a shape given
across the chord; loop blades, each one shell whose two pitched arms join round a bend at the tip;
boxes, rods, slabs and parts of rings. So each test can say what the check must find:

- the files read alike as ASCII and binary, a binary header that says `solid` still binary, and
  broken files refused, each in its own words;
- a surface with a triangle missing or turned over, one turned inside out, slivers that are no
  fault, and a sheet round no volume, which cannot be checked;
- the volume and the centre of mass of a box and a tube, and the mass in PLA and PETG;
- the axis from the bore, wherever the model lies and however far its box's centre is from the
  bore; the bore nearest the centre of mass, and never a half ring, an oval or a rod nearer it;
  the axis found when the solid is thinner across its blades than along it; the top named by the
  model's +Z, or its +Y;
- the bore across its flats against the M5 thread less what a print loses, a loose one said, none
  at all a change; the hub's thickness against the adapter's thread; its ends flat all round, not
  on a cone, and a hexagonal hub flat only out to its flats;
- two and three blades; three loop blades counted as three though mid-radius cuts them six times;
  the count's rule, a stray piece outvoted and a band joining the tips counted by its sections;
- the section on a cylinder: a slab whose triangles it crosses four times, and a ring;
- the pitch angle at 50, 75 and 90 % of the tip radius; which way it pulls, against an independent
  sum of the air's push on the blades spinning; the same turned over and the other way mirrored,
  `direction=reversed` then typed; no pitch, blades that disagree, and the push disputing them;
- the face that goes up from a thicker leading edge or a camber, turned over the other face, none
  from an even section, and the two-votes-to-one rule;
- the imbalance of a known box off the axis, towards its angle; F = m e ω²; the balance verdict
  either side of its threshold, and none for an even propeller;
- the strength limit against the firmware's own figures; the size against the stand's largest and
  the cage's microphone; the diameter to type rounded up;
- hubs as printed hubs are drawn: the nut sunk into a hexagonal recess or a washer into a round one
  over the bore, the narrower hole the bore; a chamfered bore, the hub as thick as its flat ends are
  apart; a bore wall the file leaves in two pieces;
- each limit either side of its edge: the bore, and the circle its change names for a coarse
  polygon; the hub's thickness; the tips against the microphone; the bore nearest the centre of
  mass, not the largest; a centre of mass off along the axis, which is no imbalance;
- a file in inches said to be too small, one in metres refused; five coarse blades; a left-handed
  propeller lying askew; a hub off its blades' centre, its imbalance against a centre of mass
  worked out here by another form of the divergence theorem;
- the program: a fit propeller exits 0, one to change, a file that cannot be read or checked 1, a
  command-line mistake 2, the last line saying so; its output UTF-8 whatever the code page; a
  Python without numpy told to run it through uv.
"""

import contextlib
import io
import math
import os
import struct
import subprocess
import sys
import tempfile
import unittest

import numpy

TOOLS = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, TOOLS)
import propeller_check as check  # noqa: E402  (this folder's, loaded after the path is set)
import stand  # noqa: E402


# ============================================================== drawing propellers

def tube(inner, outer, bottom, top, segments=96, centre=(0.0, 0.0), top_rise=0.0):
    """**A closed ring round the axis** (a hub, or a hole's wall): its inner wall facing the axis,
    each triangle's corners counter-clockwise seen from outside the solid. `top_rise` lifts the top
    face's outer edge, so that the top is a shallow cone, not flat."""
    angles = numpy.linspace(0, 2 * math.pi, segments, endpoint=False)
    triangles = []
    for k in range(segments):
        a = angles[k]
        b = angles[(k + 1) % segments]

        def point(radius, angle, height):
            return (centre[0] + radius * math.cos(angle), centre[1] + radius * math.sin(angle), height)

        outer_bottom = (point(outer, a, bottom), point(outer, b, bottom))
        outer_top = (point(outer, a, top + top_rise), point(outer, b, top + top_rise))
        inner_bottom = (point(inner, a, bottom), point(inner, b, bottom))
        inner_top = (point(inner, a, top), point(inner, b, top))
        triangles += [(outer_bottom[0], outer_bottom[1], outer_top[1]), (outer_bottom[0], outer_top[1], outer_top[0]),
                      (inner_bottom[0], inner_top[1], inner_bottom[1]), (inner_bottom[0], inner_top[0], inner_top[1]),
                      (outer_top[0], outer_top[1], inner_top[1]), (outer_top[0], inner_top[1], inner_top[0]),
                      (outer_bottom[0], inner_bottom[1], outer_bottom[1]),
                      (outer_bottom[0], inner_bottom[0], inner_bottom[1])]
    return numpy.array(triangles, dtype=float)


def arc_wall(inner, outer, bottom, top, first, last, centre, segments=48):
    """**Part of a ring, closed at both ends**: from `first` to `last` degrees counter-clockwise
    round `centre`, its inner wall facing the centre."""
    angles = numpy.radians(numpy.linspace(first, last, segments + 1))
    triangles = []

    def point(radius, angle, height):
        return (centre[0] + radius * math.cos(angle), centre[1] + radius * math.sin(angle), height)

    for k in range(segments):
        a = angles[k]
        b = angles[k + 1]
        outer_bottom = (point(outer, a, bottom), point(outer, b, bottom))
        outer_top = (point(outer, a, top), point(outer, b, top))
        inner_bottom = (point(inner, a, bottom), point(inner, b, bottom))
        inner_top = (point(inner, a, top), point(inner, b, top))
        triangles += [(outer_bottom[0], outer_bottom[1], outer_top[1]), (outer_bottom[0], outer_top[1], outer_top[0]),
                      (inner_bottom[0], inner_top[1], inner_bottom[1]), (inner_bottom[0], inner_top[0], inner_top[1]),
                      (outer_top[0], outer_top[1], inner_top[1]), (outer_top[0], inner_top[1], inner_top[0]),
                      (outer_bottom[0], inner_bottom[1], outer_bottom[1]),
                      (outer_bottom[0], inner_bottom[0], inner_bottom[1])]
    for angle, closing in ((angles[0], False), (angles[-1], True)):
        corners = (point(inner, angle, bottom), point(outer, angle, bottom), point(outer, angle, top),
                   point(inner, angle, top))
        pair = [(corners[0], corners[1], corners[2]), (corners[0], corners[2], corners[3])]
        if closing:
            pair = [(first, third, second) for first, second, third in pair]
        triangles += pair
    return numpy.array(triangles, dtype=float)


def stretched(triangles, centre, x, y):
    """The triangles stretched about `centre` by `x` along the model's X and `y` along its Y: an oval
    made of a ring."""
    result = triangles.copy()
    result[:, :, 0] = centre[0] + (result[:, :, 0] - centre[0]) * x
    result[:, :, 1] = centre[1] + (result[:, :, 1] - centre[1]) * y
    return result


def rod(radius, bottom, top, centre, segments=48):
    """**A solid round rod** along the axis: its wall faces out, away from its centre."""
    angles = numpy.linspace(0, 2 * math.pi, segments, endpoint=False)
    triangles = []
    middle_bottom = (centre[0], centre[1], bottom)
    middle_top = (centre[0], centre[1], top)
    for k in range(segments):
        a = angles[k]
        b = angles[(k + 1) % segments]
        a_bottom = (centre[0] + radius * math.cos(a), centre[1] + radius * math.sin(a), bottom)
        b_bottom = (centre[0] + radius * math.cos(b), centre[1] + radius * math.sin(b), bottom)
        a_top = (a_bottom[0], a_bottom[1], top)
        b_top = (b_bottom[0], b_bottom[1], top)
        triangles += [(a_bottom, b_bottom, b_top), (a_bottom, b_top, a_top),
                      (middle_top, a_top, b_top), (middle_bottom, b_bottom, a_bottom)]
    return numpy.array(triangles, dtype=float)


def prism(corners, bottom, top):
    """**A closed prism** on a triangle given counter-clockwise seen from +Z, from `bottom` to `top`."""
    low = [(x, y, bottom) for x, y in corners]
    high = [(x, y, top) for x, y in corners]
    triangles = [(high[0], high[1], high[2]), (low[0], low[2], low[1])]
    for k in range(3):
        j = (k + 1) % 3
        triangles += [(low[k], low[j], high[j]), (low[k], high[j], high[k])]
    return numpy.array(triangles, dtype=float)


def box(low, high):
    """**A closed box** from its lowest corner to its highest, its faces facing out."""
    x0, y0, z0 = low
    x1, y1, z1 = high
    corners = numpy.array([(x0, y0, z0), (x1, y0, z0), (x1, y1, z0), (x0, y1, z0),
                           (x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)], dtype=float)
    faces = [(0, 2, 1), (0, 3, 2), (4, 5, 6), (4, 6, 7), (0, 1, 5), (0, 5, 4),
             (1, 2, 6), (1, 6, 5), (2, 3, 7), (2, 7, 6), (3, 0, 4), (3, 4, 7)]
    return corners[numpy.array(faces)]


def lens(thickness):
    """An even section, pointed at both ends: its two sides `thickness` × 4 ξ (1 - ξ) ÷ 2 either
    side of the chord, ξ from the clockwise end."""
    return (lambda xi: 2 * thickness * xi * (1 - xi), lambda xi: -2 * thickness * xi * (1 - xi))


def leading_thick(thickness):
    """A section thicker towards its counter-clockwise end: its thickness `thickness` × 27 ÷ 4 × ξ²
    (1 - ξ), at most `thickness` at two thirds of the chord, the centre of its area at 0.6."""
    def half(xi):
        return thickness * 27 / 4 * xi * xi * (1 - xi) / 2
    return (half, lambda xi: -half(xi))


def cambered(camber, thickness):
    """A thin cambered section: its mean line `camber` × 4 ξ (1 - ξ) above the chord, a lens's
    thickness about it."""
    def middle(xi):
        return camber * 4 * xi * (1 - xi)

    def half(xi):
        return 2 * thickness * xi * (1 - xi)

    return (lambda xi: middle(xi) + half(xi), lambda xi: middle(xi) - half(xi))


def blade(angle, root, tip, pitch, chord, shape, rows=60, steps=24):
    """**A blade as one closed shell**, along `angle` (degrees) from radius `root` to `tip`: at each
    radius r its section drawn on the cylinder of that radius, a chord of `chord` mm sloping at
    atan(pitch ÷ (2π r)), climbing counter-clockwise for a positive pitch, its middle at the height
    0 and at `angle`; the section's sides `shape` gives, two functions of ξ, the way along the chord
    from its clockwise end, in chords off it, towards the top for the first."""
    upper, lower = shape
    xis = numpy.linspace(0, 1, steps + 1)
    radii = numpy.linspace(root, tip, rows + 1)
    outline = []
    for radius in radii:
        slope = math.atan(pitch / (2 * math.pi * radius))
        along = numpy.array([math.cos(slope), math.sin(slope)])
        across = numpy.array([-math.sin(slope), math.cos(slope)])
        start = -chord / 2 * along
        points = []
        # The outline: the first side from the clockwise end to the other, then the second back,
        # the two ends shared.
        for xi in xis:
            points.append(start + xi * chord * along + upper(xi) * chord * across)
        for xi in xis[-2:0:-1]:
            points.append(start + xi * chord * along + lower(xi) * chord * across)
        ring = []
        for s, h in points:
            theta = math.radians(angle) + s / radius
            ring.append((radius * math.cos(theta), radius * math.sin(theta), h))
        outline.append(ring)
    outline = numpy.array(outline)
    count = outline.shape[1]
    triangles = []
    for j in range(rows):
        for m in range(count):
            a = outline[j, m]
            b = outline[j, (m + 1) % count]
            c = outline[j + 1, (m + 1) % count]
            d = outline[j + 1, m]
            triangles += [(a, d, c), (a, c, b)]
    # The ends: strips between the two sides, the root's facing in, the tip's out.
    n = steps
    for j, facing_out in ((0, False), (rows, True)):
        ring = outline[j]

        def side(i, first):
            if i == 0 or i == n:
                return ring[0] if i == 0 else ring[n]
            return ring[i] if first else ring[2 * n - i]

        for i in range(n):
            quad = (side(i, True), side(i + 1, True), side(i + 1, False), side(i, False))
            pieces = [(quad[0], quad[1], quad[2]), (quad[0], quad[2], quad[3])]
            for piece in pieces:
                if any(numpy.allclose(piece[p], piece[q]) for p, q in ((0, 1), (1, 2), (0, 2))):
                    continue
                if facing_out:
                    piece = (piece[0], piece[2], piece[1])
                triangles.append(piece)
    return numpy.array(triangles, dtype=float)


def loop_blade(angle, root, bend, gap, chord, thickness, pitch_angle, steps=40):
    """**A loop blade, a toroidal one, as one closed shell**: two arms out from `root` to `bend`,
    `gap` either side of the direction `angle` (degrees), joined round a half circle at the tip; its
    section a diamond `chord` long and `thickness` thick, at `pitch_angle` (degrees) to the turn on
    both arms, climbing counter-clockwise for a positive angle, its slope easing through zero round
    the bend."""
    path = []
    slopes = []
    for x in numpy.linspace(root, bend, steps):
        path.append((x, -gap, 0.0))
        slopes.append(pitch_angle)
    for k in range(1, steps):
        turned = -math.pi / 2 + math.pi * k / steps
        path.append((bend + gap * math.cos(turned), gap * math.sin(turned), 0.0))
        slopes.append(pitch_angle * math.cos(math.pi * k / steps))
    for x in numpy.linspace(bend, root, steps):
        path.append((x, gap, 0.0))
        slopes.append(-pitch_angle)
    path = numpy.array(path)
    up = numpy.array([0.0, 0.0, 1.0])
    rings = []
    for k, place in enumerate(path):
        if k == 0:
            heading = path[1] - path[0]
        elif k == len(path) - 1:
            heading = path[-1] - path[-2]
        else:
            heading = path[k + 1] - path[k - 1]
        heading = heading / numpy.linalg.norm(heading)
        side = numpy.cross(up, heading)
        slope = math.radians(slopes[k])
        first = math.cos(slope) * side + math.sin(slope) * up
        second = -math.sin(slope) * side + math.cos(slope) * up
        rings.append([place + chord / 2 * first, place + thickness / 2 * second,
                      place - chord / 2 * first, place - thickness / 2 * second])
    rings = numpy.array(rings)
    triangles = []
    for k in range(len(rings) - 1):
        for m in range(4):
            a = rings[k, m]
            b = rings[k, (m + 1) % 4]
            c = rings[k + 1, (m + 1) % 4]
            d = rings[k + 1, m]
            triangles += [(a, b, c), (a, c, d)]
    first_ring = rings[0]
    last_ring = rings[-1]
    triangles += [(first_ring[0], first_ring[2], first_ring[1]), (first_ring[0], first_ring[3], first_ring[2]),
                  (last_ring[0], last_ring[1], last_ring[2]), (last_ring[0], last_ring[2], last_ring[3])]
    return turned_about_axis(numpy.array(triangles), angle)


def turned_about_axis(triangles, degrees):
    """The triangles turned about the model's Z by `degrees`, counter-clockwise seen from +Z."""
    angle = math.radians(degrees)
    turn = numpy.array([[math.cos(angle), -math.sin(angle), 0], [math.sin(angle), math.cos(angle), 0], [0, 0, 1]])
    return triangles @ turn.T


def moved(triangles, matrix, shift=(0.0, 0.0, 0.0)):
    """The triangles through a 3 × 3 matrix, then shifted. A matrix whose determinant is below zero
    mirrors the model; its triangles' corners are then reordered, so that they still face out."""
    result = triangles @ numpy.asarray(matrix, dtype=float).T + numpy.asarray(shift)
    if numpy.linalg.det(matrix) < 0:
        result = result[:, [0, 2, 1], :]
    return result


def rotation(axis, degrees):
    """The matrix that turns by `degrees` about `axis`, by Rodrigues' formula."""
    axis = numpy.asarray(axis, dtype=float)
    axis = axis / numpy.linalg.norm(axis)
    angle = math.radians(degrees)
    cross = numpy.array([[0, -axis[2], axis[1]], [axis[2], 0, -axis[0]], [-axis[1], axis[0], 0]])
    return numpy.eye(3) + math.sin(angle) * cross + (1 - math.cos(angle)) * cross @ cross


#: The test propeller's sizes, mm: a 5.1 mm bore through a 12 mm hub 6 mm thick, the M5 bore the
#: check wants; blades from the hub's edge to 50 mm, 10 mm chords, 80 mm of pitch.
BORE = 5.1
HUB_RADIUS = 6.0
HUB_HALF = 3.0
TIP = 50.0
CHORD = 10.0
PITCH = 80.0

#: Half a turn about the model's X: the propeller turned over. A mirror in Z.
TURNED_OVER = rotation((1, 0, 0), 180)
MIRROR_Z = numpy.diag([1.0, 1.0, -1.0])


def propeller(blades=2, shape=None, pitch=PITCH, lengths=None, bore=BORE, hub_half=HUB_HALF, hub_rise=0.0,
              extra=()):
    """**A test propeller**: the hub, then `blades` blades evenly round it, each to its own length
    from `lengths` when given, and any extra shells."""
    if shape is None:
        shape = lens(0.08)
    parts = [tube(bore / 2, HUB_RADIUS, -hub_half, hub_half, top_rise=hub_rise)]
    for k in range(blades):
        tip = TIP
        if lengths is not None:
            tip = lengths[k]
        parts.append(blade(360 * k / blades, HUB_RADIUS, tip, pitch, CHORD, shape))
    parts.extend(extra)
    return numpy.concatenate(parts)


def loops(count=3):
    """**A toroidal test propeller**: the hub and `count` loop blades evenly round it."""
    parts = [tube(BORE / 2, HUB_RADIUS, -HUB_HALF, HUB_HALF)]
    for k in range(count):
        parts.append(loop_blade(360 * k / count, 7.0, 40.0, 6.0, 7.5, 1.2, 30.0))
    return numpy.concatenate(parts)


def write_binary(path, triangles, header=b"binary test propeller"):
    """A binary STL file: an 80-byte header, the count, then each triangle's zero normal, corners and
    two spare bytes."""
    with open(path, "wb") as file:
        file.write(header.ljust(80, b" "))
        file.write(struct.pack("<I", len(triangles)))
        for triangle in triangles:
            file.write(struct.pack("<3f", 0, 0, 0))
            for corner in triangle:
                file.write(struct.pack("<3f", *corner))
            file.write(b"\0\0")


def write_ascii(path, triangles):
    """An ASCII STL file, each number written in full."""
    lines = ["solid test"]
    for triangle in triangles:
        lines.append("  facet normal 0 0 0")
        lines.append("    outer loop")
        for corner in triangle:
            lines.append("      vertex " + " ".join(repr(float(value)) for value in corner))
        lines.append("    endloop")
        lines.append("  endfacet")
    lines.append("endsolid test")
    with open(path, "w", encoding="ascii", newline="\n") as file:
        file.write("\n".join(lines) + "\n")


def air_push(triangles, turning_counter_clockwise=True):
    """**An independent look at which way a shape pushes**: spun about the model's Z, each
    triangle that moves into the air is pushed back along its normal, as the square of its speed
    into the air times its area (Newton's impact model: crude, but its sign is the direction the
    air is driven). Returns the push along +Z on the solid: above zero when it pulls towards +Z."""
    middles = triangles.mean(axis=1)
    cross = numpy.cross(triangles[:, 1] - triangles[:, 0], triangles[:, 2] - triangles[:, 0])
    area = numpy.linalg.norm(cross, axis=1) / 2
    normal = cross / numpy.maximum(numpy.linalg.norm(cross, axis=1), 1e-30)[:, None]
    sense = 1.0 if turning_counter_clockwise else -1.0
    velocity = sense * numpy.stack((-middles[:, 1], middles[:, 0], numpy.zeros(len(middles))), axis=1)
    into = numpy.einsum("ij,ij->i", normal, velocity)
    meeting = into > 0
    push = -(normal[meeting] * (area[meeting] * into[meeting] ** 2)[:, None]).sum(axis=0)
    return float(push[2])


def measured(triangles):
    """The check's numbers and its judgement of some triangles."""
    result = check.measure(triangles)
    return result, check.judge(result)


# ============================================================== the tests

class Reading(unittest.TestCase):
    """ASCII and binary files read alike; a binary header that starts with `solid` is still binary;
    broken files are refused in words."""

    @classmethod
    def setUpClass(cls):
        cls.folder = tempfile.TemporaryDirectory()
        cls.triangles = propeller(blades=2)

    @classmethod
    def tearDownClass(cls):
        cls.folder.cleanup()

    def path(self, name):
        return os.path.join(self.folder.name, name)

    def test_ascii_and_binary_alike(self):
        write_ascii(self.path("a.stl"), self.triangles)
        write_binary(self.path("b.stl"), self.triangles)
        ascii_read = check.read_stl(self.path("a.stl"))
        binary_read = check.read_stl(self.path("b.stl"))
        numpy.testing.assert_array_equal(ascii_read, self.triangles)
        numpy.testing.assert_allclose(binary_read, self.triangles, atol=1e-5)

    def test_binary_whose_header_says_solid(self):
        write_binary(self.path("c.stl"), self.triangles, header=b"solid but binary")
        numpy.testing.assert_allclose(check.read_stl(self.path("c.stl")), self.triangles, atol=1e-5)

    def test_ascii_named_in_another_alphabet(self):
        # A solid's name in UTF-8, as a CAD program in another language writes it, at both ends.
        write_ascii(self.path("named.stl"), self.triangles)
        with open(self.path("named.stl"), "rb") as file:
            data = file.read()
        data = data.replace(b"solid test", "solid hélice_ω".encode("utf-8"))
        with open(self.path("named.stl"), "wb") as file:
            file.write(data)
        numpy.testing.assert_array_equal(check.read_stl(self.path("named.stl")), self.triangles)

    def test_broken_files_refused(self):
        write_binary(self.path("d.stl"), self.triangles)
        with open(self.path("d.stl"), "rb") as file:
            data = file.read()
        cases = {"short.stl": (data[:-7], "neither"), "empty.stl": (b"", "neither"),
                 "zero.stl": (b"solid".ljust(80) + struct.pack("<I", 0), "no triangles"),
                 "words.stl": (b"solid x\n vertex 1 2 three\nendsolid\n", "not three numbers"),
                 "nan.stl": (b"solid x\n vertex 1 2 nan\n vertex 1 2 3\n vertex 4 5 6\nendsolid\n", "finite"),
                 "uneven.stl": (b"solid x\n vertex 1 2 3\n vertex 1 2 3\nendsolid\n", "three to each triangle"),
                 "none.stl": (b"solid x\nendsolid\n", "no vertex"),
                 "cut.stl": (b"solid x\n vertex 1 2 3\n vertex 1 2 3\n vertex 1 2", "cut short")}
        for name, (content, words) in cases.items():
            with open(self.path(name), "wb") as file:
                file.write(content)
            with self.subTest(name=name):
                with self.assertRaises(ValueError) as raised:
                    check.read_stl(self.path(name))
                self.assertIn(words, str(raised.exception))


class Surface(unittest.TestCase):
    """A closed surface counts no open and no misturned edge; a triangle missing opens three edges,
    one turned over misturns three; a file turned inside out is turned back, its volume the same."""

    def test_closed(self):
        result = check.measure(propeller(blades=2))
        self.assertEqual((result["open_edges"], result["misturned_edges"]), (0, 0))
        self.assertTrue(measured(propeller(blades=2))[1]["fit"])

    def test_missing_triangle(self):
        triangles = propeller(blades=2)[1:]
        result, judged = measured(triangles)
        self.assertEqual(result["open_edges"], 3)
        self.assertTrue(any(change.startswith("surface") for change in judged["changes"]))

    def test_triangle_turned_over(self):
        triangles = propeller(blades=2).copy()
        triangles[5] = triangles[5][[0, 2, 1]]
        result, judged = measured(triangles)
        self.assertEqual(result["misturned_edges"], 3)
        self.assertTrue(any(change.startswith("surface") for change in judged["changes"]))

    def test_slivers(self):
        triangles = propeller(blades=2)
        a, b = triangles[0][0], triangles[0][1]
        nudged = b + 1e-6
        slivers = numpy.array([(a, b, nudged), (a, nudged, b)])
        result, judged = measured(numpy.concatenate((triangles, slivers)))
        self.assertEqual(result["slivers"], 2)
        self.assertEqual((result["open_edges"], result["misturned_edges"]), (0, 0))
        self.assertFalse(any(change.startswith("surface") for change in judged["changes"]))

    def test_inside_out(self):
        triangles = propeller(blades=2)
        straight = check.measure(triangles)
        inside_out = check.measure(triangles[:, [0, 2, 1], :])
        self.assertFalse(straight["turned"])
        self.assertTrue(inside_out["turned"])
        self.assertAlmostEqual(inside_out["volume"], straight["volume"], places=6)
        self.assertEqual(inside_out["misturned_edges"], 0)


class Solid(unittest.TestCase):
    """The volume and the centre of mass of shapes whose own are known."""

    def test_box(self):
        volume, centre, _ = check.mass_properties(box((1, 2, 3), (4, 6, 8)))
        self.assertAlmostEqual(volume, 3 * 4 * 5, places=9)
        numpy.testing.assert_allclose(centre, (2.5, 4, 5.5), atol=1e-9)

    def test_tube(self):
        segments = 96
        volume, _, _ = check.mass_properties(tube(2.0, 6.0, -1.0, 2.0, segments=segments))
        # A polygon of n sides on radius r has area n r² sin(2π / n) ÷ 2.
        area = segments * math.sin(2 * math.pi / segments) / 2 * (6.0 ** 2 - 2.0 ** 2)
        self.assertAlmostEqual(volume, area * 3.0, places=6)

    def test_mass(self):
        result, judged = measured(propeller(blades=2))
        self.assertAlmostEqual(judged["masses"]["PLA"], result["volume"] * 1.24 / 1000, places=9)
        self.assertAlmostEqual(judged["masses"]["PETG"], result["volume"] * 1.27 / 1000, places=9)


class Axis(unittest.TestCase):
    """The axis is the bore's, not the box's: blades of 50 and 30 mm put the box's centre 10 mm off
    the bore, and the model is turned and moved anywhere; with a second, larger hole beside the hub,
    the bore nearest the centre of mass is the one."""

    def test_uneven_blades_anywhere(self):
        turn = rotation((1, 2, 0.5), 70)
        shift = numpy.array([20.0, -13.0, 7.0])
        triangles = moved(propeller(blades=2, lengths=(50.0, 30.0)), turn, shift)
        result = check.measure(triangles)
        expected = turn @ numpy.array([0.0, 0.0, 1.0])
        self.assertAlmostEqual(abs(float(result["axis"] @ expected)), 1.0, places=9)
        numpy.testing.assert_allclose(result["centre"], shift, atol=1e-6)
        corners = triangles.reshape(-1, 3)
        box_centre = (corners.min(axis=0) + corners.max(axis=0)) / 2
        self.assertGreater(numpy.linalg.norm(box_centre - shift), 5)
        self.assertAlmostEqual(result["tip_diameter"], 100.0, places=6)
        self.assertAlmostEqual(result["bore"]["diameter"], BORE, places=6)

    def test_bore_nearest_the_centre_of_mass(self):
        decoy = tube(3.5, 4.5, -2.0, 2.0, centre=(0.0, 10.0))
        triangles = numpy.concatenate((decoy, propeller(blades=2)))
        result = check.measure(triangles)
        numpy.testing.assert_allclose(result["centre"], (0, 0, 0), atol=1e-6)
        self.assertAlmostEqual(result["bore"]["diameter"], BORE, places=6)

    def test_only_a_round_whole_inward_hole(self):
        # Each decoy is centred on the centre of mass, nearer it than the bore: half a ring (round,
        # facing in, but half the turn), an oval (whole, facing in, but not round) and a rod (round
        # and whole, but facing out).
        uneven = propeller(blades=2, lengths=(50.0, 30.0))
        _, centre_of_mass, _ = check.mass_properties(uneven)
        middle = (float(centre_of_mass[0]), float(centre_of_mass[1]))
        self.assertGreater(math.hypot(*middle), 4)
        decoys = {"half": arc_wall(3.0, 3.6, -2.0, 2.0, 90, 270, middle),
                  "oval": stretched(tube(3.0, 3.6, -2.0, 2.0, centre=middle), middle, 1.3, 0.8),
                  "rod": rod(3.0, -2.0, 2.0, middle)}
        for name, decoy in decoys.items():
            with self.subTest(decoy=name):
                result = check.measure(numpy.concatenate((decoy, uneven)))
                numpy.testing.assert_allclose(result["centre"], (0, 0, 0), atol=1e-6)
                self.assertAlmostEqual(result["bore"]["diameter"], BORE, places=6)

    def test_steep_blades_on_a_thick_hub(self):
        # Steep wide blades on an 11.4 mm hub: the solid is thinner across its blades than along its
        # axis, so the first guess is wrong, and the next one finds the bore.
        triangles = numpy.concatenate((tube(BORE / 2, HUB_RADIUS, -5.7, 5.7),
                                       blade(0, HUB_RADIUS, TIP, 300.0, 14.0, lens(0.08)),
                                       blade(180, HUB_RADIUS, TIP, 300.0, 14.0, lens(0.08))))
        _, _, spread = check.mass_properties(triangles)
        _, vectors = numpy.linalg.eigh(spread)
        self.assertLess(abs(vectors[2, 0]), 0.5)
        result = check.measure(triangles)
        numpy.testing.assert_allclose(result["axis"], (0, 0, 1), atol=1e-9)
        self.assertAlmostEqual(result["bore"]["diameter"], BORE, places=6)

    def test_model_sense(self):
        for direction, expected, name in (((0, 0, -1.0), (0, 0, 1), "+Z"), ((0.6, 0, -0.8), (-0.6, 0, 0.8), "+Z"),
                                          ((0, -1.0, 0), (0, 1, 0), "+Y"), ((-1.0, 0, 0), (1, 0, 0), "+X")):
            turned, found = check.model_sense(numpy.array(direction))
            numpy.testing.assert_allclose(turned, expected)
            self.assertEqual(found, name)

    def test_top_named_by_the_model(self):
        result = check.measure(moved(propeller(blades=2), TURNED_OVER))
        numpy.testing.assert_allclose(result["axis"], (0, 0, 1), atol=1e-9)
        self.assertEqual(result["top_name"], "+Z")
        standing = check.measure(moved(propeller(blades=2), rotation((1, 0, 0), 90)))
        self.assertEqual(standing["top_name"], "+Y")


class Hub(unittest.TestCase):
    """The bore across its flats against the M5 thread less what a print loses; the hub's thickness
    against the thread above the flange; its ends' flatness round the bore."""

    def test_bore_drawn_to_the_thread(self):
        _, judged = measured(propeller(blades=2, bore=5.0))
        self.assertTrue(any(change.startswith("bore") for change in judged["changes"]))
        _, judged = measured(propeller(blades=2, bore=5.12))
        self.assertFalse(any(change.startswith("bore") for change in judged["changes"]))

    def test_flats_narrower_than_the_circle(self):
        coarse = numpy.concatenate((tube(5.12 / 2, HUB_RADIUS, -HUB_HALF, HUB_HALF, segments=12),
                                    blade(0, HUB_RADIUS, TIP, PITCH, CHORD, lens(0.08)),
                                    blade(180, HUB_RADIUS, TIP, PITCH, CHORD, lens(0.08))))
        result, judged = measured(coarse)
        self.assertAlmostEqual(result["bore"]["diameter"], 5.12, places=6)
        self.assertAlmostEqual(result["bore"]["narrowest"], 5.12 * math.cos(math.pi / 12), places=6)
        self.assertTrue(any(change.startswith("bore") for change in judged["changes"]))

    def test_loose_bore(self):
        _, judged = measured(propeller(blades=2, bore=5.4))
        self.assertFalse(any(change.startswith("bore") for change in judged["changes"]))
        self.assertTrue(any("loose" in note for note in judged["notes"]))
        _, judged = measured(propeller(blades=2))
        self.assertFalse(any("loose" in note for note in judged["notes"]))

    def test_no_bore(self):
        solid_hub = box((-HUB_RADIUS, -HUB_RADIUS, -HUB_HALF), (HUB_RADIUS, HUB_RADIUS, HUB_HALF))
        triangles = numpy.concatenate((solid_hub, blade(0, HUB_RADIUS + 0.5, TIP, PITCH, CHORD, lens(0.08)),
                                       blade(180, HUB_RADIUS + 0.5, TIP, PITCH, CHORD, lens(0.08))))
        result, judged = measured(triangles)
        self.assertIsNone(result["bore"])
        self.assertTrue(any(change.startswith("bore: none found") for change in judged["changes"]))
        self.assertFalse(judged["fit"])

    def test_hub_thickness(self):
        self.assertAlmostEqual(check.THICKEST_HUB, 7.0, places=9)
        result, judged = measured(propeller(blades=2, hub_half=5.7))
        self.assertAlmostEqual(result["bore"]["thickness"], 11.4, places=6)
        self.assertTrue(any(change.startswith("hub:") and "thick" in change for change in judged["changes"]))
        result, judged = measured(propeller(blades=2, hub_half=3.4))
        self.assertFalse(any("thick" in change for change in judged["changes"]))

    def test_flat_ends(self):
        result, judged = measured(propeller(blades=2))
        self.assertGreaterEqual(result["bore"]["flat_bottom"], 2 * HUB_RADIUS - 0.5)
        self.assertGreaterEqual(result["bore"]["flat_top"], 2 * HUB_RADIUS - 0.5)
        self.assertFalse(any("flat" in change for change in judged["changes"]))
        result, judged = measured(propeller(blades=2, hub_rise=1.0))
        self.assertLess(result["bore"]["flat_top"], BORE + 2 * check.FLAT_RING)
        self.assertTrue(any("top end is not flat" in change for change in judged["changes"]))
        # A hexagonal hub is flat all round only out to its flats, 6 cos 30° = 5.196 mm: the last
        # ring sampled inside them is 2.55 + 10 × 0.25 = 5.05 mm.
        hexagonal = numpy.concatenate((tube(BORE / 2, HUB_RADIUS, -HUB_HALF, HUB_HALF, segments=6),
                                       blade(0, HUB_RADIUS, TIP, PITCH, CHORD, lens(0.08)),
                                       blade(180, HUB_RADIUS, TIP, PITCH, CHORD, lens(0.08))))
        result = check.measure(hexagonal)
        self.assertAlmostEqual(result["bore"]["flat_top"], 2 * (BORE / 2 + 10 * 0.25), places=6)
        self.assertAlmostEqual(result["bore"]["flat_bottom"], 2 * (BORE / 2 + 10 * 0.25), places=6)


class Blades(unittest.TestCase):
    """Two and three blades; three loop blades whose arms join at their tips, cut six times at mid
    radius yet three blades; and the rule's fallback, a band joining the tips, from its tables."""

    def test_two_and_three(self):
        self.assertEqual(check.measure(propeller(blades=2))["blades"], 2)
        self.assertEqual(check.measure(propeller(blades=3))["blades"], 3)

    def test_loops_joined_at_the_tip(self):
        result = check.measure(loops(3))
        self.assertEqual(result["blades"], 3)
        self.assertEqual(result["loops"][0.5], 6)
        self.assertEqual(result["pieces"][0.5], 3)

    def test_band_joining_the_tips(self):
        pieces = {share: 1 for share in check.COUNT_SHARES}
        sections = {share: 3 for share in check.COUNT_SHARES}
        sections[0.9] = 0
        self.assertEqual(check.blade_count(pieces, sections), 3)
        pieces[0.4] = 4
        self.assertEqual(check.blade_count(pieces, sections), 4)
        # A stray piece at one radius does not outvote the count found at the others.
        pieces = {share: 3 for share in check.COUNT_SHARES}
        pieces[0.85] = 4
        self.assertEqual(check.blade_count(pieces, sections), 3)


class Pitch(unittest.TestCase):
    """The pitch angle at 50, 75 and 90 % of the tip radius is atan(pitch ÷ (2π r)); a positive
    pitch pulls turning counter-clockwise seen from the top, as an independent sum of the air's push
    agrees; turned over it pulls the same way, and mirrored the other way, set reversed at setup."""

    def test_pitch_angles(self):
        for blades in (2, 3):
            result = check.measure(propeller(blades=blades))
            for share in check.PITCH_SHARES:
                expected = math.degrees(math.atan(PITCH / (2 * math.pi * share * TIP)))
                curves = [curve for curve in result["sections"][share] if not curve["ring"]]
                self.assertEqual(len(curves), blades)
                for curve in curves:
                    with self.subTest(blades=blades, share=share):
                        self.assertAlmostEqual(curve["pitch_angle"], expected, delta=0.2)
                        self.assertAlmostEqual(curve["chord"], CHORD, delta=0.1)

    def test_pulls_as_the_air_says(self):
        triangles = propeller(blades=3)
        self.assertGreater(air_push(triangles, turning_counter_clockwise=True), 0)
        self.assertLess(air_push(triangles, turning_counter_clockwise=False), 0)
        _, judged = measured(triangles)
        self.assertEqual(judged["direction"], "counter-clockwise")
        self.assertIn("direction=normal", judged["setup"])
        self.assertFalse(any(change.startswith("direction") for change in judged["changes"]))

    def test_turned_over_the_same(self):
        turned = moved(propeller(blades=3), TURNED_OVER)
        self.assertGreater(air_push(turned, turning_counter_clockwise=True), 0)
        _, judged = measured(turned)
        self.assertEqual(judged["direction"], "counter-clockwise")

    def test_mirrored_the_other_way(self):
        mirrored = moved(propeller(blades=3), MIRROR_Z)
        self.assertLess(air_push(mirrored, turning_counter_clockwise=True), 0)
        result, judged = measured(mirrored)
        self.assertLess(result["sections"][0.75][0]["pitch_angle"], 0)
        self.assertEqual(judged["direction"], "clockwise")
        self.assertIn("direction=reversed", judged["setup"])
        self.assertTrue(any(change.startswith("direction") for change in judged["changes"]))

    def test_air_push_sign(self):
        self.assertGreater(check.measure(propeller(blades=2))["air_push"], 0)
        self.assertLess(check.measure(moved(propeller(blades=2), MIRROR_Z))["air_push"], 0)

    def test_flat_mixed_and_disputed(self):
        _, judged = measured(propeller(blades=2, pitch=0.0))
        self.assertEqual(judged["direction"], "flat")
        self.assertTrue(any(change.startswith("direction") for change in judged["changes"]))
        mixed = numpy.concatenate((tube(BORE / 2, HUB_RADIUS, -HUB_HALF, HUB_HALF),
                                   blade(0, HUB_RADIUS, TIP, PITCH, CHORD, lens(0.08)),
                                   blade(180, HUB_RADIUS, TIP, -PITCH, CHORD, lens(0.08))))
        _, judged = measured(mixed)
        self.assertEqual(judged["direction"], "mixed")
        self.assertTrue(any(change.startswith("direction") for change in judged["changes"]))
        result = check.measure(propeller(blades=2))
        result["air_push"] = -0.3
        judged = check.judge(result)
        self.assertEqual(judged["direction"], "disputed")
        self.assertTrue(any(change.startswith("direction") for change in judged["changes"]))

    def test_loop_arms_pull_alike(self):
        triangles = loops(3)
        self.assertGreater(air_push(triangles), 0)
        result, judged = measured(triangles)
        arms = [curve for curve in result["sections"][0.5] if not curve["ring"]]
        self.assertEqual(len(arms), 6)
        for arm in arms:
            self.assertAlmostEqual(arm["pitch_angle"], 30.0, delta=3.0)
        self.assertEqual(judged["direction"], "counter-clockwise")


class Face(unittest.TestCase):
    """The face that goes up: a thicker edge leads, a camber bulges towards the side pulled to; the
    same propeller turned over goes on turned over; an even section leaves either face."""

    def test_thicker_edge_leads(self):
        triangles = propeller(blades=2, shape=leading_thick(0.12))
        result, judged = measured(triangles)
        curve = result["sections"][0.75][0]
        self.assertAlmostEqual(curve["along"], 0.6, delta=0.02)
        self.assertEqual(judged["face"], "top")
        self.assertGreater(judged["votes"]["thick_top"], 0)
        _, judged = measured(moved(triangles, TURNED_OVER))
        self.assertEqual(judged["face"], "over")

    def test_camber(self):
        triangles = propeller(blades=2, shape=cambered(0.06, 0.03))
        result, judged = measured(triangles)
        curve = result["sections"][0.5][0]
        self.assertAlmostEqual(curve["along"], 0.5, delta=0.02)
        self.assertGreater(curve["camber"], 0.03)
        self.assertEqual(judged["face"], "top")
        self.assertGreater(judged["votes"]["camber_top"], 0)
        _, judged = measured(moved(triangles, TURNED_OVER))
        self.assertEqual(judged["face"], "over")

    def test_two_votes_to_one(self):
        def votes_for(thick_top, camber_over):
            sections = []
            for _ in range(thick_top):
                sections.append({"ring": False, "pitch_angle": 20.0, "along": 0.7, "camber": 0.0})
            for _ in range(camber_over):
                sections.append({"ring": False, "pitch_angle": 20.0, "along": 0.5, "camber": -0.05})
            return check.face_up({"sections": {0.5: sections}}, "counter-clockwise")[0]
        self.assertEqual(votes_for(2, 1), "top")
        self.assertEqual(votes_for(3, 2), "unclear")
        self.assertEqual(votes_for(1, 2), "over")
        self.assertEqual(votes_for(0, 0), "either")
        self.assertEqual(check.face_up({"sections": {}}, "mixed")[0], "unclear")

    def test_even_section(self):
        _, judged = measured(propeller(blades=2, shape=lens(0.08)))
        self.assertEqual(judged["face"], "either")


class Sections(unittest.TestCase):
    """The section's curves: a flat triangular slab whose top is crossed four times and its walls'
    triangles four times each, cut into the two pieces of the circle inside it, each a rectangle in
    the unrolled plane; and a ring round the hub, a ring."""

    def frame(self, triangles):
        mesh = check.Mesh(triangles)
        return mesh, mesh.points[:, 0], mesh.points[:, 1], mesh.points[:, 2]

    def test_cut_four_times(self):
        mesh, x, y, height = self.frame(prism(((-100.0, -20.0), (100.0, -20.0), (0.0, 25.0)), -0.5, 0.5))
        places, curves = check.section(mesh, x, y, height, 30.0)
        self.assertEqual(len(curves), 2)
        # The circle leaves the triangle through its bottom edge at asin(-20 / 30), -41.81°, and
        # through each slanted edge, whose line lies 22.8 mm from the axis, at 25.23° and 154.77°:
        # the left edge's normal at the angle atan2(100, 45) meets the circle where the cosine from
        # it is -2500 / (|(100, 45)| × 30), and the right edge is its mirror.
        slanted = math.degrees(math.atan2(100, 45))
        leaving = math.degrees(math.acos(-2500 / math.hypot(100, 45) / 30)) + slanted - 180
        arc = math.radians(leaving - math.degrees(math.asin(-20 / 30)))
        for cuts in curves:
            curve = check.measure_curve(places, cuts, 30.0)
            self.assertFalse(curve["ring"])
            self.assertAlmostEqual(curve["chord"], math.hypot(30.0 * arc, 1.0), delta=1e-6)

    def test_ring(self):
        mesh, x, y, height = self.frame(tube(BORE / 2, HUB_RADIUS, -HUB_HALF, HUB_HALF))
        places, curves = check.section(mesh, x, y, height, 4.0)
        self.assertEqual(len(curves), 2)
        for cuts in curves:
            self.assertTrue(check.measure_curve(places, cuts, 4.0)["ring"])


class Balance(unittest.TestCase):
    """A box of known size 9 mm off the axis between two even blades: its mass times its distance is
    the imbalance, towards its own angle; the force is F = m e ω²; past 10 % of the cell's rating at
    the strength limit it must be balanced, and an even propeller need not be."""

    def test_known_box(self):
        weight = box((-2.0, 7.0, -1.0), (2.0, 11.0, 1.0))
        result, judged = measured(propeller(blades=2, extra=(weight,)))
        expected = 4 * 4 * 2 * 1.24 / 1000 * 9.0
        self.assertAlmostEqual(judged["imbalance"]["PLA"], expected, delta=expected * 1e-6)
        self.assertAlmostEqual(result["offset_angle"], 90.0, delta=1e-6)
        self.assertTrue(any(change.startswith("balance") for change in judged["changes"]))

    def test_even_propeller(self):
        result, judged = measured(propeller(blades=3))
        self.assertLess(result["offset"], 1e-6)
        self.assertFalse(any(change.startswith("balance") for change in judged["changes"]))

    def test_force(self):
        # 1 g·mm at 10,000 RPM: 10⁻⁶ kg·m × (2π × 10,000 ÷ 60)² ÷ 9.80665 × 1000 gf.
        self.assertAlmostEqual(check.force_grams(1.0, 10_000), 111.82, delta=0.01)
        self.assertAlmostEqual(check.force_grams(1.0, 20_000) / check.force_grams(1.0, 10_000), 4.0, places=9)

    def test_threshold(self):
        limit = check.strength_limit(100.0)
        allowed = check.BALANCE_SHARE * stand.CELL_RATING
        self.assertAlmostEqual(allowed, 10.0, places=9)
        radius = 9.0
        # A box whose imbalance is just under the threshold, then just over it.
        for share, balanced in ((0.99, True), (1.02, False)):
            imbalance = allowed / check.force_grams(1.0, limit) * share
            side = (imbalance / (1.24 / 1000 * radius * 2.0)) ** 0.5
            weight = box((-side / 2, radius - side / 2, -1.0), (side / 2, radius + side / 2, 1.0))
            _, judged = measured(propeller(blades=2, extra=(weight,)))
            with self.subTest(share=share):
                self.assertEqual(not any(change.startswith("balance") for change in judged["changes"]), balanced)


class Limits(unittest.TestCase):
    """The strength limit against the firmware's own figures (crates/experiment/src/strength.rs);
    the size against the stand's largest and the cage's microphone; the diameter to type rounded up."""

    def test_strength_limit(self):
        for diameter, expected in ((50, 29_706), (75, 19_804), (100, 14_853)):
            with self.subTest(diameter=diameter):
                self.assertEqual(math.floor(check.strength_limit(diameter)), expected)

    def test_size(self):
        _, judged = measured(propeller(blades=2))
        self.assertFalse(any("largest" in note for note in judged["notes"]))
        larger = numpy.concatenate((tube(BORE / 2, HUB_RADIUS, -HUB_HALF, HUB_HALF),
                                    blade(0, HUB_RADIUS, 55.2, PITCH, CHORD, lens(0.08)),
                                    blade(180, HUB_RADIUS, 55.2, PITCH, CHORD, lens(0.08))))
        result, judged = measured(larger)
        self.assertAlmostEqual(result["tip_diameter"], 110.4, places=6)
        self.assertTrue(any("largest" in note for note in judged["notes"]))
        self.assertIn("diameter_mm=110.4", judged["setup"])
        huge = numpy.concatenate((tube(BORE / 2, HUB_RADIUS, -HUB_HALF, HUB_HALF),
                                  blade(0, HUB_RADIUS, 150.0, PITCH, CHORD, lens(0.08)),
                                  blade(180, HUB_RADIUS, 150.0, PITCH, CHORD, lens(0.08))))
        _, judged = measured(huge)
        self.assertTrue(any(change.startswith("size") for change in judged["changes"]))

    def test_diameter_rounded_up(self):
        parts = numpy.concatenate((tube(BORE / 2, HUB_RADIUS, -HUB_HALF, HUB_HALF),
                                   blade(0, HUB_RADIUS, 49.42, PITCH, CHORD, lens(0.08)),
                                   blade(180, HUB_RADIUS, 49.42, PITCH, CHORD, lens(0.08))))
        _, judged = measured(parts)
        self.assertIn("diameter_mm=98.9", judged["setup"])


def revolve(profile, segments=96):
    """**A closed solid of revolution about the model's Z** from its outline (r, z), a closed polygon:
    each edge of the outline swept round, its triangles turned to face out."""
    angles = numpy.linspace(0, 2 * math.pi, segments, endpoint=False)
    triangles = []
    for k, (first_radius, first_height) in enumerate(profile):
        second_radius, second_height = profile[(k + 1) % len(profile)]
        for j in range(segments):
            a = angles[j]
            b = angles[(j + 1) % segments]
            # The quadrilateral between the outline edge's two ends at angle a and at angle b.
            places = ((first_radius, a, first_height), (first_radius, b, first_height),
                      (second_radius, b, second_height), (second_radius, a, second_height))
            corners = [(radius * math.cos(angle), radius * math.sin(angle), height) for radius, angle, height in places]
            triangles += [(corners[0], corners[1], corners[2]), (corners[0], corners[2], corners[3])]
    triangles = numpy.array(triangles, dtype=float)
    if check.signed_volume(triangles) < 0:
        triangles = triangles[:, [0, 2, 1], :]
    return triangles


def even_blades(count, tip=TIP, pitch=PITCH, chord=CHORD, rows=60, steps=24, lift=0.0):
    """`count` even blades round the hub, each `lift` mm up the axis."""
    return [blade(360 * k / count, HUB_RADIUS, tip, pitch, chord, lens(0.08), rows=rows, steps=steps)
            + numpy.array([0.0, 0.0, lift]) for k in range(count)]


class HubShapes(unittest.TestCase):
    """A hub as printed hubs are drawn: the nut sunk into a hexagonal recess, a round counterbore for a
    washer, a chamfered bore's mouth; and a bore wall the file leaves in two pieces."""

    def test_nut_recess_over_a_tight_bore(self):
        # A 5.0 mm bore, too small, under a hexagonal recess 8.1 mm across its flats and 3 mm deep: the
        # thread passes the narrower, which is the bore; the recess is said, the hub 3 mm to its floor.
        recess = 8.1 / 2 / math.cos(math.pi / 6)
        hub = numpy.concatenate((tube(2.5, HUB_RADIUS, -3.0, 0.0),
                                 tube(recess, HUB_RADIUS / math.cos(math.pi / 6), 0.0, 3.0, segments=6)))
        result, judged = measured(numpy.concatenate([hub] + even_blades(3)))
        self.assertAlmostEqual(result["bore"]["diameter"], 5.0, places=6)
        self.assertAlmostEqual(result["bore"]["thickness"], 3.0, places=6)
        self.assertEqual(len(result["bore"]["recesses"]), 1)
        self.assertAlmostEqual(result["bore"]["recesses"][0]["diameter"], 2 * recess, places=6)
        self.assertTrue(any(change.startswith("bore: drawn 5.00") for change in judged["changes"]))
        self.assertTrue(any(note.startswith("a recess") and "above" in note for note in judged["notes"]))
        self.assertFalse(any("loose" in note for note in judged["notes"]))

    def test_round_counterbore(self):
        hub = numpy.concatenate((tube(BORE / 2, HUB_RADIUS, -3.0, 0.0), tube(4.5, HUB_RADIUS, 0.0, 3.0)))
        result, judged = measured(numpy.concatenate([hub] + even_blades(3)))
        self.assertAlmostEqual(result["bore"]["diameter"], BORE, places=6)
        self.assertAlmostEqual(result["bore"]["recesses"][0]["diameter"], 9.0, places=6)
        self.assertTrue(judged["fit"])

    def test_chamfered_mouth(self):
        # A 5.1 mm bore chamfered 0.5 mm at both ends: the hub is as thick as its flat ends are apart,
        # and they are flat from the chamfer's edge out.
        for thickness, fit in ((6.0, True), (8.0, False)):
            half = thickness / 2
            hub = revolve([(BORE / 2 + 0.5, -half), (HUB_RADIUS, -half), (HUB_RADIUS, half), (BORE / 2 + 0.5, half),
                           (BORE / 2, half - 0.5), (BORE / 2, -half + 0.5)])
            result, judged = measured(numpy.concatenate([hub] + even_blades(3)))
            with self.subTest(thickness=thickness):
                self.assertAlmostEqual(result["bore"]["length"], thickness - 1.0, places=6)
                self.assertAlmostEqual(result["bore"]["thickness"], thickness, places=6)
                self.assertAlmostEqual(result["bore"]["flat_top_from"], BORE + 1.0, places=6)
                self.assertFalse(any("not flat" in change for change in judged["changes"]))
                self.assertEqual(judged["fit"], fit)

    def test_bore_wall_in_two_pieces(self):
        # The bore's wall cut at 0° and 180° by a corner in the middle of the seam on one side only, so
        # that no edge there is shared: two half walls, neither round the turn, one bore together.
        hub = tube(BORE / 2, HUB_RADIUS, -HUB_HALF, HUB_HALF)
        pieces = []
        for k in range(96):
            # tube() draws eight triangles a segment, the fourth the inner wall's along its first edge.
            for j in range(8):
                triangle = hub[8 * k + j]
                if j == 3 and k in (0, 48):
                    bottom, top, other = triangle
                    middle = (bottom + top) / 2
                    pieces += [(bottom, middle, other), (middle, top, other)]
                else:
                    pieces.append(tuple(triangle))
        split = numpy.array(pieces, dtype=float)
        result = check.measure(numpy.concatenate([split] + even_blades(3)))
        self.assertGreater(result["open_edges"], 0)
        self.assertIsNotNone(result["bore"])
        self.assertAlmostEqual(result["bore"]["diameter"], BORE, places=6)


class Edges(unittest.TestCase):
    """Each limit either side of its edge: the bore, the advice for a coarse one, the hub's thickness,
    the bore nearest the centre of mass and not the largest, the tips against the microphone, and a
    centre of mass off along the axis that is no imbalance."""

    def test_bore_either_side_of_the_limit(self):
        # 96 sides: the circle drawn so that the flats are 5.09 mm, then 5.1 mm, across.
        for flats, tight in ((5.09, True), (5.1, False)):
            circle = flats / math.cos(math.pi / 96)
            _, judged = measured(propeller(blades=2, bore=circle))
            with self.subTest(flats=flats):
                self.assertEqual(any(change.startswith("bore") for change in judged["changes"]), tight)

    def test_bore_advice_fits_a_coarse_polygon(self):
        # A 30-sided bore drawn at 5.1 mm is 5.07 mm across its flats: too tight; the circle the change
        # names, drawn with the same 30 sides, is not.
        coarse = numpy.concatenate([tube(5.1 / 2, HUB_RADIUS, -HUB_HALF, HUB_HALF, segments=30)] + even_blades(2))
        _, judged = measured(coarse)
        change = [change for change in judged["changes"] if change.startswith("bore")][0]
        circle = float(change.split(" mm circle")[0].split(" a ")[-1])
        self.assertGreater(circle, 5.1)
        redrawn = numpy.concatenate([tube(circle / 2, HUB_RADIUS, -HUB_HALF, HUB_HALF, segments=30)] + even_blades(2))
        _, judged = measured(redrawn)
        self.assertFalse(any(change.startswith("bore") for change in judged["changes"]))

    def test_hub_either_side_of_the_limit(self):
        for half, thick in ((3.5, False), (3.55, True)):
            _, judged = measured(propeller(blades=2, hub_half=half))
            with self.subTest(thickness=2 * half):
                self.assertEqual(any(change.startswith("hub:") and "thick" in change for change in judged["changes"]),
                                 thick)

    def test_nearest_not_largest(self):
        # A decoy tube twice as tall as the hub, so larger in area than the bore, 12 mm off the axis.
        decoy = tube(3.5, 4.5, -6.0, 6.0, centre=(0.0, 12.0))
        result = check.measure(numpy.concatenate((decoy, propeller(blades=2))))
        numpy.testing.assert_allclose(result["centre"], (0, 0, 0), atol=1e-6)
        self.assertAlmostEqual(result["bore"]["diameter"], BORE, places=6)

    def test_tips_either_side_of_the_microphone(self):
        # The microphone in the propeller's plane is 145 mm from the axis, 5 mm in from the wall.
        for tip, reaches in ((143.0, False), (147.0, True)):
            parts = numpy.concatenate([tube(BORE / 2, HUB_RADIUS, -HUB_HALF, HUB_HALF)] + even_blades(2, tip=tip))
            _, judged = measured(parts)
            with self.subTest(tip=tip):
                self.assertEqual(any(change.startswith("size") for change in judged["changes"]), reaches)

    def test_centre_of_mass_up_the_axis(self):
        # Blades 2 mm up the axis put the centre of mass above the bore's middle and on the axis: no
        # imbalance.
        triangles = numpy.concatenate([tube(BORE / 2, HUB_RADIUS, -HUB_HALF, HUB_HALF)] + even_blades(3, lift=2.0))
        _, centre_of_mass, _ = check.mass_properties(triangles)
        self.assertGreater(centre_of_mass[2], 0.5)
        result, judged = measured(triangles)
        self.assertLess(result["offset"], 1e-6)
        self.assertFalse(any(change.startswith("balance") for change in judged["changes"]))


class Units(unittest.TestCase):
    """An STL file has no unit: one in inches is said to be too small, one in metres refused in words."""

    def test_inches(self):
        _, judged = measured(propeller(blades=2) / 25.4)
        self.assertTrue(any(change.startswith("size") and "inches" in change for change in judged["changes"]))

    def test_metres(self):
        with self.assertRaises(ValueError) as raised:
            check.measure(propeller(blades=2) / 1000)
        self.assertIn("metres", str(raised.exception))


class OtherPropellers(unittest.TestCase):
    """Propellers the other tests do not draw: five coarse blades, a left-handed one lying askew, and a
    hub off the blades' centre."""

    def test_five_coarse_blades(self):
        triangles = numpy.concatenate([tube(BORE / 2, HUB_RADIUS, -HUB_HALF, HUB_HALF)]
                                      + even_blades(5, pitch=120.0, chord=8.0, rows=20, steps=8))
        result, judged = measured(triangles)
        self.assertEqual(result["blades"], 5)
        for share in check.PITCH_SHARES:
            expected = math.degrees(math.atan(120.0 / (2 * math.pi * share * TIP)))
            curves = [curve for curve in result["sections"][share] if not curve["ring"]]
            self.assertEqual(len(curves), 5)
            for curve in curves:
                self.assertAlmostEqual(curve["pitch_angle"], expected, delta=0.2)
        self.assertEqual(judged["direction"], "counter-clockwise")

    def test_left_handed_askew(self):
        # Mirrored in X, which turns its hand as a mirror in Z does, then turned about a slanted axis
        # and moved far off: it pulls only turning clockwise.
        mirrored = moved(propeller(blades=3), numpy.diag([-1.0, 1.0, 1.0]))
        turn = rotation((0.3, -1.0, 0.4), 123)
        triangles = moved(mirrored, turn, (-40.0, 25.0, 300.0))
        self.assertLess(air_push(moved(mirrored, numpy.eye(3))), 0)
        result, judged = measured(triangles)
        self.assertAlmostEqual(abs(float(result["axis"] @ (turn @ numpy.array([0.0, 0.0, 1.0])))), 1.0, places=9)
        self.assertEqual(judged["direction"], "clockwise")
        self.assertIn("direction=reversed", judged["setup"])

    def test_hub_off_the_blades_centre(self):
        # The hub and its bore 0.4 mm off the three blades' centre, the whole turned and moved: the axis
        # through the bore, and the imbalance the blades' mass off it, by the centre of mass worked out
        # here with the divergence theorem on F = (0, 0, z), another form than the check's.
        triangles = numpy.concatenate([tube(BORE / 2, HUB_RADIUS + 0.4, -HUB_HALF, HUB_HALF, centre=(0.4, 0.0))]
                                      + even_blades(3))
        a, b, c = triangles[:, 0], triangles[:, 1], triangles[:, 2]
        weighted = numpy.cross(b - a, c - a)[:, 2] / 2
        middles = ((a + b) / 2, (b + c) / 2, (c + a) / 2)
        volume = (weighted * (a[:, 2] + b[:, 2] + c[:, 2]) / 3).sum()
        centre_x = (weighted * sum(m[:, 0] * m[:, 2] for m in middles) / 3).sum() / volume
        centre_y = (weighted * sum(m[:, 1] * m[:, 2] for m in middles) / 3).sum() / volume
        offset = math.hypot(centre_x - 0.4, centre_y)
        turn = rotation((1.0, 1.0, 0.2), 40)
        result, judged = measured(moved(triangles, turn, (5.0, 6.0, 7.0)))
        numpy.testing.assert_allclose(result["centre"], turn @ numpy.array([0.4, 0.0, 0.0]) + (5.0, 6.0, 7.0),
                                      atol=1e-6)
        self.assertAlmostEqual(result["offset"], offset, delta=1e-6)
        self.assertAlmostEqual(judged["imbalance"]["PLA"], volume * 1.24 / 1000 * offset, delta=1e-6)
        self.assertTrue(any(change.startswith("balance") for change in judged["changes"]))


class Program(unittest.TestCase):
    """The program on files: a fit propeller says so and exits 0; one to change lists the change
    and exits 1, as does a file that cannot be read; a command-line mistake exits 2."""

    @classmethod
    def setUpClass(cls):
        cls.folder = tempfile.TemporaryDirectory()

    @classmethod
    def tearDownClass(cls):
        cls.folder.cleanup()

    def run_main(self, arguments):
        printed = io.StringIO()
        with contextlib.redirect_stdout(printed):
            status = check.main(arguments)
        return status, printed.getvalue()

    def test_fit(self):
        path = os.path.join(self.folder.name, "fit.stl")
        write_binary(path, propeller(blades=3))
        status, printed = self.run_main([path])
        self.assertEqual(status, check.EXIT_FIT)
        self.assertIn("verdict: fit to print and spin as it is", printed)
        self.assertIn("at setup: diameter_mm=100.0 blades=3 direction=normal", printed)
        self.assertTrue(printed.rstrip().endswith(check.EXIT_WORDS[check.EXIT_FIT]))

    def test_change(self):
        path = os.path.join(self.folder.name, "tight.stl")
        write_ascii(path, propeller(blades=3, bore=5.0))
        status, printed = self.run_main([path])
        self.assertEqual(status, check.EXIT_CHANGE)
        self.assertIn("verdict: change it first", printed)
        self.assertIn("- bore:", printed)
        self.assertTrue(printed.rstrip().endswith(check.EXIT_WORDS[check.EXIT_CHANGE]))

    def test_unreadable(self):
        fit = os.path.join(self.folder.name, "fit_too.stl")
        write_binary(fit, propeller(blades=3))
        broken = os.path.join(self.folder.name, "broken.stl")
        with open(broken, "wb") as file:
            file.write(b"not a model")
        status, printed = self.run_main([fit, broken])
        self.assertEqual(status, check.EXIT_CHANGE)
        self.assertIn("cannot be read", printed)
        sheet = os.path.join(self.folder.name, "sheet.stl")
        write_ascii(sheet, numpy.array([((0, 0, 0), (10, 0, 0), (0, 10, 0))], dtype=float))
        status, printed = self.run_main([fit, sheet])
        self.assertEqual(status, check.EXIT_CHANGE)
        self.assertIn("cannot be checked: its triangles enclose no volume", printed)

    def test_any_code_page(self):
        # A file named in Greek, the output a pipe in Windows' cp1252: the name printed as UTF-8.
        path = os.path.join(self.folder.name, "propeller_ω.stl")
        write_binary(path, propeller(blades=3))
        environment = dict(os.environ, PYTHONIOENCODING="cp1252", PYTHONDONTWRITEBYTECODE="1")
        finished = subprocess.run([sys.executable, "-B", os.path.join(TOOLS, "propeller_check.py"), path],
                                  capture_output=True, env=environment, timeout=600)
        self.assertEqual(finished.returncode, check.EXIT_FIT, finished.stderr.decode("utf-8", "replace"))
        self.assertIn("propeller_ω.stl".encode("utf-8"), finished.stdout)

    def test_without_numpy(self):
        # -S leaves out the site's libraries, numpy among them: the check says to run it through uv.
        path = os.path.join(self.folder.name, "any.stl")
        write_binary(path, propeller(blades=3))
        finished = subprocess.run([sys.executable, "-B", "-S", os.path.join(TOOLS, "propeller_check.py"), path],
                                  capture_output=True, text=True, timeout=600)
        self.assertEqual(finished.returncode, check.EXIT_USAGE)
        self.assertIn("uv run --locked --python 3.13 tools/propeller_check.py", finished.stderr)
        self.assertNotIn("Traceback", finished.stderr)

    def test_usage(self):
        with contextlib.redirect_stderr(io.StringIO()):
            with self.assertRaises(SystemExit) as raised:
                check.main([])
        self.assertEqual(raised.exception.code, check.EXIT_USAGE)


if __name__ == "__main__":
    unittest.main()
