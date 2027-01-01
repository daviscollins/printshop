"""
Makes the demo's models and pictures, all drawn here from simple shapes, so there's nothing of anyone's in them.
photo.py draws the ones that stand in for photos.

    python3 -B web/demo/generate.py      (needs ffmpeg, to make the pictures JPEGs)

Writes web/demo/public/ and web/src/demo/assets.json. Run it again after changing a shape.
"""

import hashlib
import io
import json
import math
import random
import shutil
import struct
import subprocess
import zipfile
import zlib
from multiprocessing import Pool
from pathlib import Path

from photo import take

WEB = Path(__file__).resolve().parent.parent
PUBLIC = WEB / "demo" / "public"
ICONS = WEB.parent / "app" / "static"
TAU = math.tau


# ── Shapes: each is a list of triangles, each three (x, y, z) in millimeters, wound counterclockwise from outside ──


def quad(a, b, c, d):
    return [(a, b, c), (a, c, d)]


def move(mesh, x=0, y=0, z=0):
    return [tuple((p[0] + x, p[1] + y, p[2] + z) for p in t) for t in mesh]


def turn_z(mesh, angle):
    c, s = math.cos(angle), math.sin(angle)
    return [tuple((p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]) for p in t) for t in mesh]


def lay_down(mesh):
    """Turns what stands along z to lie along x."""
    return [tuple((p[2], p[1], -p[0]) for p in t) for t in mesh]


def surface(point, around, up):
    """A closed wall from point(angle, 0..1)."""
    out = []
    for i in range(around):
        for j in range(up):
            a, b = TAU * i / around, TAU * (i + 1) / around
            u, v = j / up, (j + 1) / up
            out += quad(point(a, u), point(b, u), point(b, v), point(a, v))
    return out


def lathe(profile, around=64, wave=None):
    """Spins [(radius, height)] around z. The profile runs from the bottom center, up the outside, to the top center."""
    out = []
    for (r0, z0), (r1, z1) in zip(profile, profile[1:]):
        for i in range(around):
            a, b = TAU * i / around, TAU * (i + 1) / around

            def at(r, z, angle):
                scale = wave(angle, z) if wave and r > 0 else 1
                return (r * scale * math.cos(angle), r * scale * math.sin(angle), z)

            out += quad(at(r0, z0, a), at(r0, z0, b), at(r1, z1, b), at(r1, z1, a))
    return out


def prism(points, height, z=0):
    """A flat shape, counterclockwise and visible from its middle, pulled up."""
    cx = sum(p[0] for p in points) / len(points)
    cy = sum(p[1] for p in points) / len(points)
    out = []
    for (x0, y0), (x1, y1) in zip(points, points[1:] + points[:1]):
        out.append(((cx, cy, z + height), (x0, y0, z + height), (x1, y1, z + height)))
        out.append(((cx, cy, z), (x1, y1, z), (x0, y0, z)))
        out += quad((x0, y0, z), (x1, y1, z), (x1, y1, z + height), (x0, y0, z + height))
    return out


def ring(n, radius, turn=0):
    return [(radius * math.cos(TAU * i / n + turn), radius * math.sin(TAU * i / n + turn)) for i in range(n)]


def box(w, d, h, x=0, y=0, z=0):
    return prism([(x - w / 2, y - d / 2), (x + w / 2, y - d / 2), (x + w / 2, y + d / 2), (x - w / 2, y + d / 2)], h, z)


def rounded(w, d, r, steps=8):
    out = []
    for cx, cy, start in ((w / 2 - r, d / 2 - r, 0), (-w / 2 + r, d / 2 - r, 1), (-w / 2 + r, -d / 2 + r, 2), (w / 2 - r, -d / 2 + r, 3)):
        out += [(cx + r * math.cos((start + i / steps) * TAU / 4), cy + r * math.sin((start + i / steps) * TAU / 4)) for i in range(steps + 1)]
    return out


def ball(radius, x=0, y=0, z=0, around=28, up=18, sx=1, sy=1, sz=1):
    def at(a, v):
        b = math.pi * (v - 0.5)
        return (
            x + radius * sx * math.cos(b) * math.cos(a),
            y + radius * sy * math.cos(b) * math.sin(a),
            z + radius * sz * math.sin(b),
        )

    return surface(at, around, up)


def cup(r_bottom, r_top, height, wall=2.0, wave=None, around=96):
    profile = [(0, 0)]
    steps = 24
    for i in range(steps + 1):
        profile.append((r_bottom + (r_top - r_bottom) * i / steps, height * i / steps))
    for i in range(steps + 1):
        t = 1 - i / steps * (1 - wall / height)
        profile.append((r_bottom + (r_top - r_bottom) * t - wall, height * t))
    profile.append((0, wall))
    return lathe(profile, around, wave)


def band(r0, r1, z0, z1, around=64):
    """A closed slice of a cone, for stripes of another color."""
    return lathe([(0, z0), (r0, z0), (r1, z1), (0, z1)], around)


def tube(r, height, x=0, y=0, z=0, around=32):
    return move(lathe([(0, 0), (r, 0), (r, height), (0, height)], around), x, y, z)


def rod(a, b, r, around=14):
    """A round stick from one point to another."""
    d = tuple(b[i] - a[i] for i in range(3))
    length = math.hypot(*d)
    d = tuple(c / length for c in d)
    u = (-d[1], d[0], 0) if abs(d[2]) < 0.99 else (1, 0, 0)
    u = tuple(c / math.hypot(*u) for c in u)
    v = (d[1] * u[2] - d[2] * u[1], d[2] * u[0] - d[0] * u[2], d[0] * u[1] - d[1] * u[0])

    def end(p, angle):
        return tuple(p[i] + r * (math.cos(angle) * u[i] + math.sin(angle) * v[i]) for i in range(3))

    out = []
    for k in range(around):
        s, t = TAU * k / around, TAU * (k + 1) / around
        out += quad(end(a, s), end(a, t), end(b, t), end(b, s))
        out += [(a, end(a, t), end(a, s)), (b, end(b, s), end(b, t))]
    return out


def outline(points, height, wall, z=0):
    """A thin wall along a closed line, like a cookie cutter."""
    inner = [(x * (1 - wall), y * (1 - wall)) for x, y in points]
    out = []
    for i in range(len(points)):
        j = (i + 1) % len(points)
        out += prism([points[i], points[j], inner[j], inner[i]], height, z)
    return out


def star(radius, inner=0.55, points=5):
    return [
        ((radius if i % 2 == 0 else radius * inner) * math.cos(TAU * i / (points * 2) + TAU / 4),
         (radius if i % 2 == 0 else radius * inner) * math.sin(TAU * i / (points * 2) + TAU / 4))
        for i in range(points * 2)
    ]


def heart(size, steps=40):
    out = []
    for i in range(steps):
        t = TAU * i / steps
        out.append((size * math.sin(t) ** 3, size * (13 * math.cos(t) - 5 * math.cos(2 * t) - 2 * math.cos(3 * t) - math.cos(4 * t)) / 16))
    return out


def ripple_vase():
    return cup(34, 48, 96, 1.4, lambda a, z: 1 + 0.07 * math.sin(11 * a + z / 8), 132)


def saucer():
    return lathe([(0, 0), (44, 0), (46, 7), (42, 7), (40, 3), (0, 3)])


def headphone_stand(wide=False):
    w = 96 if wide else 74
    stem = prism(rounded(w, 70, 18), 9) + box(20, 12, 196, y=12, z=9)
    saddle = [tuple((p[2] - 27, p[1] + 2, -p[0] * 0.62 + 210) for p in t) for t in lathe([(0, 0), (14, 0), (16, 4), (12, 10), (12, 44), (16, 50), (14, 54), (0, 54)], 40)]
    return stem, saddle


def dice_tower():
    walls = box(58, 5, 108, y=26, z=6) + box(5, 52, 108, x=-27, z=6) + box(5, 52, 108, x=27, z=6) + box(58, 5, 62, y=-26, z=52)
    for x in (-24, -8, 8, 24):
        walls += box(10, 8, 11, x, 26, 114) + box(10, 8, 11, x, -26, 114)
    for y in (-10, 10):
        walls += box(8, 10, 11, -27, y, 114) + box(8, 10, 11, 27, y, 114)
    tray = box(66, 118, 6, y=-30) + box(5, 66, 16, -30.5, -55, 6) + box(5, 66, 16, 30.5, -55, 6) + box(66, 5, 16, 0, -86.5, 6)
    return walls, tray


def lighthouse():
    red = band(36, 33, 0, 10) + band(28, 25, 34, 58) + band(20, 17, 82, 106) + lathe([(0, 136), (19, 136), (2, 156), (0, 156)], 48)
    white = band(31, 28, 10, 34) + band(25, 20, 58, 82) + band(21, 21, 106, 111) + tube(2, 9, z=154)
    glow = tube(11, 22, z=111)
    for k in range(8):
        red += rod((16 * math.cos(TAU * k / 8), 16 * math.sin(TAU * k / 8), 111), (16 * math.cos(TAU * k / 8), 16 * math.sin(TAU * k / 8), 136), 1.3, 8)
    return red, white, glow


def rocket():
    body = lathe([(0, 22), (14, 22), (22, 45), (23, 75), (19, 100), (0, 100)], 48)
    trim = lathe([(0, 100), (19, 100), (11, 120), (0, 134)], 48) + band(10, 13, 14, 22)
    for k in range(3):
        fin = [(14, 52), (40, 18), (42, 0), (32, 0), (15, 24)]
        flat = prism([(x, z) for x, z in fin], 5)
        trim += turn_z([tuple((p[0], p[2] - 2.5, p[1]) for p in t) for t in flat], TAU * k / 3 - TAU / 4)
    window = move([tuple((p[0], -p[2], p[1]) for p in t) for t in tube(8, 3)], 0, -21.5, 72)
    return body, trim, window


GLYPHS = {
    "A": "01110 10001 11111 10001 10001",
    "B": "11110 10001 11110 10001 11110",
    "E": "11111 10000 11110 10000 11111",
    "I": "11111 00100 00100 00100 11111",
    "L": "10000 10000 10000 10000 11111",
    "M": "10001 11011 10101 10001 10001",
    "N": "10001 11001 10101 10011 10001",
    "O": "01110 10001 10001 10001 01110",
    "S": "01111 10000 01110 00001 11110",
    "T": "11111 00100 00100 00100 00100",
}


def marker(word, cell=2.2):
    """A plant label on a stake, standing up."""
    width = len(word) * 6 * cell + 8
    sign = prism(rounded(width, 22, 5), 4)
    letters = []
    for n, letter in enumerate(word):
        for row, bits in enumerate(GLYPHS[letter].split()):
            for col, bit in enumerate(bits):
                if bit == "1":
                    letters += box(cell, cell, 1.6, -width / 2 + 4 + (n * 6 + col + 0.5) * cell, (2 - row) * cell, 4)

    def stand(mesh):
        return [tuple((p[0], -p[2] + 2, p[1] + 52) for p in t) for t in mesh]

    return box(6, 3, 44) + stand(sign), stand(letters)


def door_sign(name, cell=3.4):
    """A name on a plate that leans back a little."""
    width = len(name) * 6 * cell + 14
    plate = prism(rounded(width, 36, 8), 4)
    letters = []
    for n, letter in enumerate(name):
        for row, bits in enumerate(GLYPHS[letter].split()):
            for col, bit in enumerate(bits):
                if bit == "1":
                    letters += box(cell, cell, 2.4, -width / 2 + 7 + (n * 6 + col + 0.5) * cell, (2 - row) * cell, 4)

    def stand(mesh):
        return [tuple((p[0], -p[2] + p[1] * 0.18, p[1] + 20) for p in t) for t in mesh]

    return box(width * 0.8, 22, 4, y=2) + stand(plate), stand(letters)


def phone_dock():
    out = prism(rounded(92, 74, 14), 12)
    out += box(74, 9, 12, y=-16, z=12)
    out += [tuple((p[0], p[1] + (p[2] - 12) * 0.28, p[2]) for p in t) for t in box(74, 9, 46, y=6, z=12)]
    return out


def facet_pot(sides=7):
    return lathe([(0, 0), (30, 0), (46, 38), (41, 66), (36, 66), (38, 40), (0, 56)], sides)


def rook():
    out = lathe([(0, 0), (15, 0), (15, 5), (11, 9), (8, 28), (12, 33), (13, 38), (13, 44), (0, 44)], 40)
    for k in range(5):
        out += turn_z(box(6, 7, 7, x=10, z=44), TAU * k / 5)
    return out


def pawn():
    return lathe([(0, 0), (12, 0), (12, 4), (8, 8), (5, 20), (9, 23), (5, 25), (0, 25)], 36) + ball(7.5, z=31)


def bishop():
    return lathe([(0, 0), (14, 0), (14, 5), (9, 10), (6, 32), (11, 35), (6, 38), (9, 48), (5, 57), (0, 60)], 40) + ball(3, z=62)


def castle_cup():
    out = cup(34, 34, 92, 4, around=64)
    for k in range(9):
        out += turn_z(box(9, 13, 12, x=32, z=92), TAU * k / 9)
    for z, turn in ((24, 0), (40, 0.5), (56, 0), (72, 0.5)):
        for k in range(14):
            out += turn_z(box(1.6, 11, 1.6, x=34.3, z=z), TAU * (k + turn) / 14)
    return out


def star_cutter():
    return outline(star(36), 16, 0.09)


def heart_cutter():
    return outline(heart(34), 16, 0.09)


def marble_run():
    posts, track = [], []
    for k in range(34):
        a, b = k * 0.34, (k + 1) * 0.34
        za, zb = 112 - k * 3.1, 112 - (k + 1) * 3.1
        for r, lift, thick in ((30, 5, 2.4), (44, 5, 2.4), (37, 0, 4.5)):
            track += rod((r * math.cos(a), r * math.sin(a), za + lift), (r * math.cos(b), r * math.sin(b), zb + lift), thick, 10)
        if k % 5 == 0:
            posts += tube(4, za, 37 * math.cos(a), 37 * math.sin(a))
    posts += tube(10, 124) + lathe([(0, 0), (52, 0), (52, 4), (0, 4)])
    return posts, track


def moon():
    rng = random.Random(4)
    craters = []
    for _ in range(26):
        z, a = rng.uniform(-1, 1), rng.uniform(0, TAU)
        r = math.sqrt(1 - z * z)
        craters.append(((r * math.cos(a), r * math.sin(a), z), rng.uniform(0.1, 0.34)))

    def at(a, v):
        b = math.pi * (v - 0.5)
        d = (math.cos(b) * math.cos(a), math.cos(b) * math.sin(a), math.sin(b))
        radius = 42
        for center, wide in craters:
            off = math.dist(d, center) / wide
            if off < 1.3:
                radius += -3.2 * max(0, 1 - off * off) + 1.1 * max(0, 1 - abs(off - 1) / 0.3)
        return (radius * d[0], radius * d[1], radius * d[2] + 44)

    return surface(at, 72, 48)


def gear(teeth, radius, height=10, x=0):
    points = []
    for i in range(teeth * 4):
        r = radius if i % 4 < 2 else radius * 0.82
        points.append((x + r * math.cos(TAU * i / (teeth * 4)), r * math.sin(TAU * i / (teeth * 4))))
    return prism(points, height), tube(radius * 0.22, height + 7, x)


def gear_pair():
    big, pin = gear(16, 34)
    small, pin2 = gear(9, 20, x=51)
    return big + small, pin + pin2


def bird_feeder():
    body = box(96, 70, 7) + box(8, 8, 60, -38, -27, 7) + box(8, 8, 60, 38, -27, 7) + box(8, 8, 60, -38, 27, 7) + box(8, 8, 60, 38, 27, 7)
    body += box(96, 4, 10, y=-33, z=7) + rod((-30, -46, 6), (30, -46, 6), 3)
    roof = []
    for side in (-1, 1):
        roof += quad((0, -46, 100), (side * 60, -46, 62), (side * 60, 46, 62), (0, 46, 100))
        roof += quad((0, -46, 94), (side * 60, -46, 56), (side * 60, 46, 56), (0, 46, 94))
        roof += quad((0, -46, 100), (side * 60, -46, 62), (side * 60, -46, 56), (0, -46, 94))
    return body, roof


def bookends():
    out, snow = [], []
    for x, size in ((-52, 1.0), (44, 0.78)):
        peak = [(-40, 0), (40, 0), (14, 58), (4, 46), (-8, 86)]
        flat = prism([(a * size, b * size) for a, b in peak], 14)
        out += [tuple((p[0] + x, p[2] - 7, p[1] + 4) for p in t) for t in flat] + box(84 * size, 56, 4, x, 18)
        cap = prism([(a * size, b * size) for a, b in ((-18, 68), (-8, 86), (2, 68), (-5, 72), (-11, 66))], 3)
        snow += [tuple((p[0] + x, p[2] - 10, p[1] + 4) for p in t) for t in cap]
    return out, snow


def robot():
    body = prism(rounded(44, 32, 9), 46, 16) + prism(rounded(52, 40, 14), 34, 66)
    for side in (-1, 1):
        body += box(13, 20, 16, side * 12) + rod((side * 25, 0, 54), (side * 34, -6, 30), 5.5) + ball(7, side * 34, -6, 28)
    face = ball(6, -11, -20, 85) + ball(6, 11, -20, 85) + tube(2, 14, z=100) + ball(5, 0, 0, 117)
    return body, face


def ring_dish():
    return lathe([(0, 0), (34, 0), (48, 8), (52, 18), (48, 18), (42, 10), (8, 6), (5, 30), (0, 32)], 96, lambda a, z: 1 + (0.09 * math.sin(8 * a) if z > 6 else 0))


def whale():
    body = ball(30, z=30, sx=1.65, sy=1, sz=0.95) + ball(16, 48, 0, 30, sx=1.5, sz=0.6)
    for side in (-1, 1):
        body += ball(14, 70, side * 12, 36, sx=0.8, sy=1.2, sz=0.25) + ball(12, -6, side * 29, 16, sx=1.3, sy=0.8, sz=0.3)
    spout = rod((-22, 0, 56), (-22, 0, 72), 2.5) + ball(5, -28, 0, 75) + ball(5, -16, 0, 75) + ball(4, -22, -24, 38) + ball(4, -22, 24, 38)
    return body, spout


# ── Colors ──

def spool_adapter():
    return lathe([(27, 0), (42, 0), (42, 4), (32, 6), (32, 34), (27, 34), (27, 0)])


COLORS = {  # Bambu's own hex values, from server/rules/src/catalog.json
    "white": ("PLA Basic", "#FFFFFF"),
    "black": ("PLA Basic", "#000000"),
    "gray": ("PLA Basic", "#8E9089"),
    "red": ("PLA Basic", "#C12E1F"),
    "sunflower": ("PLA Basic", "#FEC600"),
    "pink": ("PLA Basic", "#F55A74"),
    "purple": ("PLA Basic", "#5E43B7"),
    "turquoise": ("PLA Basic", "#00B1B7"),
    "blue": ("PLA Basic", "#0086D6"),
    "green": ("PLA Basic", "#00AE42"),
    "apple": ("PLA Matte", "#C2E189"),
    "iceblue": ("PLA Matte", "#A3D8E1"),
    "lilac": ("PLA Matte", "#AE96D4"),
    "terracotta": ("PLA Matte", "#B15533"),
    "bone": ("PLA Matte", "#CBC6B8"),
    "silkgold": ("PLA Silk+", "#F4A925"),
    "silksilver": ("PLA Silk+", "#C8C8C8"),
    "orange": ("PLA Translucent", "#FF6A13"),
    "petgteal": ("PETG Matte", "#00C7B1"),
    "clear": ("PETG Translucent", "#D5D5D5"),
}

# ── 3MF ──

LICENSE = "CC0"


def model_xml(objects):
    parts, items = [], []
    for number, (mesh, _) in enumerate(objects, 1):
        index, vertices, triangles = {}, [], []
        for triangle in mesh:
            corners = []
            for point in triangle:
                key = tuple(round(c, 3) for c in point)
                if key not in index:
                    index[key] = len(vertices)
                    vertices.append(key)
                corners.append(index[key])
            if len(set(corners)) == 3:
                triangles.append(corners)
        v = "".join(f'<vertex x="{x}" y="{y}" z="{z}"/>' for x, y, z in vertices)
        t = "".join(f'<triangle v1="{a}" v2="{b}" v3="{c}"/>' for a, b, c in triangles)
        parts.append(f'<object id="{number}" type="model"><mesh><vertices>{v}</vertices><triangles>{t}</triangles></mesh></object>')
        items.append(f'<item objectid="{number}" transform="1 0 0 0 1 0 0 0 1 128 128 0"/>')
    return (
        '<?xml version="1.0" encoding="UTF-8"?><model unit="millimeter" '
        'xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">'
        f"<resources>{''.join(parts)}</resources><build>{''.join(items)}</build></model>"
    )


def make_3mf(objects, settings, thumbnail, plates=None):
    colors = list(dict.fromkeys(color for _, color in objects))
    project = {
        "filament_colour": [COLORS[c][1] + ("80" if "Translucent" in COLORS[c][0] else "") for c in colors],
        "filament_settings_id": [f"Bambu {COLORS[c][0]} @BBL P2S" for c in colors],
        "layer_height": "0.2",
        "wall_loops": "2",
        "sparse_infill_density": "15%",
        "sparse_infill_pattern": "gyroid",
        **settings,
    }
    config = "".join(
        f'<object id="{n}"><metadata key="extruder" value="{colors.index(c) + 1}"/></object>'
        for n, (_, c) in enumerate(objects, 1)
    )
    for plate, members in enumerate(plates or [], 1):
        inside = "".join(
            f'<model_instance><metadata key="object_id" value="{m}"/><metadata key="instance_id" value="0"/></model_instance>'
            for m in members
        )
        config += f'<plate><metadata key="plater_id" value="{plate}"/>{inside}</plate>'
    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w", zipfile.ZIP_DEFLATED) as archive:
        for name, data in (
            ("3D/3dmodel.model", model_xml(objects)),
            ("Metadata/model_settings.config", f"<config>{config}</config>"),
            ("Metadata/project_settings.config", json.dumps(project)),
            ("Metadata/plate_1.png", thumbnail),
        ):
            info = zipfile.ZipInfo(name, (2026, 1, 1, 0, 0, 0))  # the same bytes every run
            info.compress_type = zipfile.ZIP_DEFLATED
            archive.writestr(info, data)
    return buffer.getvalue()


# ── Pictures ──


def png(width, height, pixels):
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    rows = b"".join(b"\0" + bytes(pixels[y * width * 4 : (y + 1) * width * 4]) for y in range(height))
    header = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b"")


def render(objects, width, height, yaw=-0.6, pitch=0.55, fill=0.8):
    """Draws the objects on nothing, the way slicers make a model's picture."""
    scale_up = 2
    w, h = width * scale_up, height * scale_up
    cy, sy, cp, sp = math.cos(yaw), math.sin(yaw), math.cos(pitch), math.sin(pitch)

    def view(p):
        x, y = p[0] * cy - p[1] * sy, p[0] * sy + p[1] * cy
        return (x, p[2] * cp + y * sp, y * cp - p[2] * sp)  # right, up, away

    faces = [([view(p) for p in t], color) for mesh, color in objects for t in mesh]
    xs = [p[0] for f, _ in faces for p in f]
    ys = [p[1] for f, _ in faces for p in f]
    zoom = fill * min(w / (max(xs) - min(xs)), h / (max(ys) - min(ys)))
    mx, my = (max(xs) + min(xs)) / 2, (max(ys) + min(ys)) / 2

    pixels = bytearray(w * h * 4)
    depth = [math.inf] * (w * h)
    light = (-0.45, 0.6, -0.66)
    for points, color in faces:
        (ax, ay, az), (bx, by, bz), (cx, cy_, cz) = points
        nx = (by - ay) * (cz - az) - (bz - az) * (cy_ - ay)
        ny = (bz - az) * (cx - ax) - (bx - ax) * (cz - az)
        nz = (bx - ax) * (cy_ - ay) - (by - ay) * (cx - ax)
        length = math.hypot(nx, ny, nz)
        if not length:
            continue
        if nz > 0:  # lit from the side that's seen
            nx, ny, nz = -nx, -ny, -nz
        lit = max(0, (nx * light[0] + ny * light[1] + nz * light[2]) / length)
        hexed = COLORS[color][1]
        rgb = [int(hexed[i : i + 2], 16) for i in (1, 3, 5)]
        shade = bytes((*(min(255, int((c * 0.86 + 14) * (0.42 + 0.68 * lit))) for c in rgb), 255))
        (x0, y0), (x1, y1), (x2, y2) = (((p[0] - mx) * zoom + w / 2, h / 2 - (p[1] - my) * zoom) for p in points)
        area = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0)
        if abs(area) < 1e-9:
            continue
        for y in range(max(0, int(min(y0, y1, y2))), min(h, int(max(y0, y1, y2)) + 1)):
            py = y + 0.5
            for x in range(max(0, int(min(x0, x1, x2))), min(w, int(max(x0, x1, x2)) + 1)):
                px = x + 0.5
                u = ((x1 - px) * (y2 - py) - (x2 - px) * (y1 - py)) / area
                v = ((x2 - px) * (y0 - py) - (x0 - px) * (y2 - py)) / area
                t = 1 - u - v
                if u < 0 or v < 0 or t < 0:
                    continue
                z = u * az + v * bz + t * cz
                at = y * w + x
                if z < depth[at]:
                    depth[at] = z
                    pixels[at * 4 : at * 4 + 4] = shade

    small = bytearray(width * height * 4)
    for y in range(height):
        for x in range(width):
            spots = [((y * 2 + j) * w + x * 2 + i) * 4 for j in (0, 1) for i in (0, 1)]
            alpha = sum(pixels[s + 3] for s in spots)
            at = (y * width + x) * 4
            if alpha:
                for c in range(3):
                    small[at + c] = sum(pixels[s + c] * pixels[s + 3] for s in spots) // alpha
                small[at + 3] = alpha // 4
    return png(width, height, small)


def jpeg(data):
    command = ["ffmpeg", "-v", "error", "-f", "png_pipe", "-i", "-", "-q:v", "4", "-pix_fmt", "yuvj420p", "-f", "mjpeg", "-"]
    return subprocess.run(command, input=data, capture_output=True, check=True).stdout


# ── What's in the demo ──


def one(mesh, color):
    return [(mesh, color)]


def both(pair, first, second):
    return [(pair[0], first), (pair[1], second)]


def pair(meshes, *colors):
    return list(zip(meshes, colors))


FINE = {"layer_height": "0.16"}
VASE = {"spiral_mode": "1", "wall_loops": "1"}
MODELS = {
    "ripple vase/ripple_vase.3mf": (one(ripple_vase(), "petgteal"), VASE),
    "ripple vase/saucer.3mf": (one(saucer(), "black"), {}),
    "headphone stand/headphone_stand.3mf": (pair(headphone_stand(), "black", "black"), {}),
    "headphone stand/headphone_stand_wide.3mf": (pair(headphone_stand(True), "purple", "sunflower"), {"wall_loops": "4"}),
    "Games/marble run/marble_tower.3mf": (pair(marble_run(), "turquoise", "sunflower"), {}),
    "Games/dice tower/dice_tower.3mf": (pair(dice_tower(), "gray", "purple"), {}),
    "Gifts/lighthouse/lighthouse.3mf": (pair(lighthouse(), "red", "white", "sunflower"), {}),
    "toy rocket/rocket.3mf": (pair(rocket(), "white", "red", "blue"), {}),
    "toy rocket/rocket_silk.3mf": (pair(rocket(), "silksilver", "silkgold", "purple"), FINE),
    "Kitchen/herb markers/basil.3mf": (pair(marker("BASIL"), "terracotta", "white"), {}),
    "Kitchen/herb markers/mint.3mf": (pair(marker("MINT"), "apple", "black"), {}),
    "phone dock/phone_dock.3mf": (one(phone_dock(), "bone"), {}),
    "succulent pot/facet_pot.3mf": (one(facet_pot(), "pink"), {}),
    "succulent pot/facet_pot_five_sides.3mf": (one(facet_pot(5), "iceblue"), {}),
    "Games/chess set/rook.3mf": (one(rook(), "bone"), FINE),
    "Games/chess set/bishop.3mf": (one(bishop(), "bone"), FINE),
    "Games/chess set/pawn.3mf": (one(pawn(), "terracotta"), FINE),
    "Gifts/For Leo/castle pencil cup/castle_cup.3mf": (one(castle_cup(), "turquoise"), {}),
    "Kitchen/cookie cutters/star_cutter.3mf": (one(star_cutter(), "red"), {"wall_loops": "3"}),
    "Kitchen/cookie cutters/heart_cutter.3mf": (one(heart_cutter(), "pink"), {"wall_loops": "3"}),
    "Kitchen/cookie cutters/both_cutters.3mf": (pair([star_cutter(), heart_cutter()], "red", "pink"), {"wall_loops": "3"}),
    "moon lantern/moon.3mf": (one(moon(), "white"), {"wall_loops": "1"}),
    "Games/gear fidget/gears.3mf": (pair(gear_pair(), "sunflower", "black"), {}),
    "bird feeder/bird_feeder.3mf": (pair(bird_feeder(), "apple", "terracotta"), {}),
    "mountain bookends/bookends.3mf": (pair(bookends(), "purple", "white"), {}),
    "robot buddy/robot.3mf": (pair(robot(), "iceblue", "black"), {}),
    "Gifts/For Mia/ring dish/ring_dish.3mf": (one(ring_dish(), "lilac"), {}),
    "pocket whale/whale.3mf": (pair(whale(), "blue", "white"), {}),
    "Gifts/For Leo/door sign/door_sign.3mf": (pair(door_sign("LEO"), "blue", "white"), {}),
    "Gifts/For Mia/door sign/door_sign.3mf": (pair(door_sign("MIA"), "pink", "white"), {}),
    "spool_adapter.3mf": (one(spool_adapter(), "black"), {}),
}

# Which objects are on which plate, where there's more than one plate
PLATES = {"Kitchen/cookie cutters/both_cutters.3mf": [[1], [2]]}

# ── Photos ──


def printed(path, x=0, y=0, z=0, turn=0):
    """A print, as it sits in a photo."""
    out = []
    for mesh, color in MODELS[path][0]:
        line, hexed = COLORS[color]
        out.append((move(turn_z(mesh, turn), x, y, z), ("print", hexed, 0.75 if "Silk" in line else 0.28), True))
    return out


def prop(mesh, stuff):
    return [(mesh, stuff, False)]


def mug(x, y):
    handle = []
    for k in range(10):
        a, b = math.pi * (k / 10 - 0.5), math.pi * ((k + 1) / 10 - 0.5)
        handle += rod((x + 30 + 18 * math.cos(a), y, 42 + 22 * math.sin(a)), (x + 30 + 18 * math.cos(b), y, 42 + 22 * math.sin(b)), 5, 10)
    return prop(move(cup(30, 33, 80, 5, around=48), x, y) + handle, "ceramic") + prop(tube(27, 2, x, y, 68), "coffee")


def books(x, y, turn=0.2):
    out = []
    for z, w, d, stuff, skew in ((0, 130, 92, "cover", 0), (20, 118, 86, "cover2", 0.14)):
        out += prop(move(turn_z(box(w, d, 4, z=z) + box(w, d, 4, z=z + 16), turn + skew), x, y), stuff)
        out += prop(move(turn_z(box(w - 5, d - 5, 12, z=z + 4), turn + skew), x, y), "paper")
    return out


def pencil(a, b):
    d = tuple(b[i] - a[i] for i in range(3))
    tip = tuple(b[i] + d[i] * 0.09 for i in range(3))
    return prop(rod(a, b, 4, 6), "pencil") + prop(rod(b, tip, 2.2, 6), "wood")


def die(x, y, size=18, turn=0.4):
    half = size / 2
    pips = []
    for px, py in ((-1, -1), (0, 0), (1, 1)):
        pips += ball(size / 11, px * size / 4, py * size / 4, size, around=10, up=6, sz=0.4)
    for px, pz in ((-1, 1), (1, -1)):
        pips += ball(size / 11, px * size / 4, -half, half + pz * size / 4, around=10, up=6, sy=0.4)
    return prop(move(turn_z(box(size, size, size), turn), x, y), "die") + prop(move(turn_z(pips, turn), x, y), "pip")


def leaves(x, y, z, seed, count=22, size=15, stuff="leaf", lift=1.0):
    rng = random.Random(seed)
    out = []
    for i in range(count):
        a = i * 2.4 + rng.uniform(-0.3, 0.3)
        t = i / count
        reach = size * (1.5 - t)
        up = size * (0.25 + t * 1.3) * lift
        leaf = ball(size * (0.72 - 0.3 * t), around=12, up=8, sx=1.35, sy=0.55, sz=0.3)
        tilt = 0.25 + t * 0.9
        leaf = [tuple((p[0] * math.cos(tilt) - p[2] * math.sin(tilt), p[1], p[0] * math.sin(tilt) + p[2] * math.cos(tilt)) for p in tri) for tri in leaf]
        out += move(turn_z(move(leaf, reach * 0.55), a), x, y, z + up * 0.5)
    return prop(out, stuff)


def pebbles(spots):
    out = []
    for i, (x, y, r) in enumerate(spots):
        out += ball(r, x, y, r * 0.45, around=14, up=8, sx=1.3 if i % 2 else 1, sz=0.55)
    return prop(out, "pebble")


def pot_of_soil(x, y):
    return prop(move(cup(36, 46, 46, 3, around=40), x, y), "ceramic") + prop(tube(40, 3, x, y, 39), "soil")


def phone(x, y):
    def lean(mesh):
        return [tuple((p[0] + x, p[1] + y + (p[2] - 12) * 0.28, p[2]) for p in t) for t in mesh]

    return prop(lean(box(68, 8, 138, y=-6, z=12)), "graphite") + prop(lean(box(62, 0.6, 128, y=-10.4, z=17)), "screen")


def cookies(spots):
    out = []
    for x, y, turn, shape in spots:
        points = star(30) if shape == "star" else heart(28)
        out += prop(move(turn_z(prism(points, 8), turn), x, y), "cookie")
        out += prop(move(turn_z(prism([(a * 0.62, b * 0.62) for a, b in points], 1.5, 8), turn), x, y), "icing")
    return out


def headphones():
    """Resting on the stand."""
    band_, cups = [], []
    for k in range(20):
        a, b = math.pi * k / 20, math.pi * (k + 1) / 20
        band_ += rod((62 * math.cos(a), 2, 160 + 62 * math.sin(a)), (62 * math.cos(b), 2, 160 + 62 * math.sin(b)), 7, 10)
    for side in (-1, 1):
        cups += ball(30, side * 62, 2, 142, sx=0.55, sz=1.15)
    return prop(band_, "graphite") + prop(cups, "steel")


def scenes():
    """{project: [what take() needs, one for each photo]}"""
    vase = printed("ripple vase/ripple_vase.3mf", z=3) + printed("ripple vase/saucer.3mf")
    return {
        "headphone stand": [
            dict(items=printed("headphone stand/headphone_stand_wide.3mf") + headphones() + books(-135, 70) + mug(115, 40),
                 surface="walnut", wall=(150, 164, 160), yaw=-0.42, pitch=0.24, zoom=0.94),
        ],
        "Games/dice tower": [
            dict(items=printed("Games/dice tower/dice_tower.3mf") + die(52, -62) + die(4, -55, 17, 1.1) + die(-66, -40, 20, 0.2) + books(-140, 90, -0.3),
                 surface="linen", wall=(94, 84, 100), yaw=-0.6, pitch=0.44),
        ],
        "Gifts/lighthouse": [
            dict(items=printed("Gifts/lighthouse/lighthouse.3mf") + pebbles([(-44, -20, 14), (-58, 4, 9), (40, -30, 11), (52, -8, 16), (-30, -44, 7), (30, 40, 20), (-46, 36, 17)]),
                 surface="slate", wall=(168, 190, 206), yaw=-0.3, pitch=0.2, zoom=0.92),
        ],
        "toy rocket": [
            dict(items=printed("toy rocket/rocket.3mf", -30, 0) + printed("toy rocket/rocket_silk.3mf", 44, 34, turn=0.9) + books(-150, 100, 0.5),
                 surface="oak", wall=(92, 110, 142), yaw=-0.2, pitch=0.3),
        ],
        "Kitchen/herb markers": [
            dict(items=pot_of_soil(-44, 0) + pot_of_soil(54, 16) + leaves(-44, 8, 38, 3, 26, 17) + leaves(54, 24, 38, 8, 34, 12)
                 + printed("Kitchen/herb markers/basil.3mf", -36, -28, 34, 0.12) + printed("Kitchen/herb markers/mint.3mf", 56, -12, 34, -0.15),
                 surface="oak", wall=(214, 206, 188), yaw=-0.1, pitch=0.4, zoom=0.95),
        ],
        "phone dock": [
            dict(items=printed("phone dock/phone_dock.3mf") + phone(0, 4) + mug(-112, 50) + pencil((66, -46, 4), (120, 30, 4)),
                 surface="desk", wall=(184, 176, 164), yaw=-0.5, pitch=0.3, zoom=0.68),
        ],
        "succulent pot": [
            dict(items=printed("succulent pot/facet_pot.3mf") + prop(tube(34, 2, z=55), "soil") + leaves(0, 0, 58, 5, 30, 19, "succulent")
                 + books(-130, 80, 0.3) + pebbles([(62, -30, 6), (76, -16, 4)]),
                 surface="oak", wall=(198, 186, 170), yaw=-0.3, pitch=0.3, zoom=0.92),
            dict(items=printed("succulent pot/facet_pot_five_sides.3mf") + prop(tube(32, 2, z=55), "soil") + leaves(0, 0, 58, 11, 18, 17, "succulent", 1.6)
                 + mug(105, 60),
                 surface="linen", wall=(210, 204, 192), yaw=0.4, pitch=0.34),
        ],
        "Games/chess set": [
            dict(items=printed("Games/chess set/rook.3mf", -43.5, -14.5) + printed("Games/chess set/bishop.3mf", -14.5, 14.5) + printed("Games/chess set/pawn.3mf", 14.5, -43.5)
                 + printed("Games/chess set/pawn.3mf", 43.5, -14.5) + printed("Games/chess set/pawn.3mf", 72.5, 43.5),
                 surface="chess", wall=(72, 64, 60), yaw=-0.55, pitch=0.42, zoom=0.9),
        ],
        "Gifts/For Leo/castle pencil cup": [
            dict(items=printed("Gifts/For Leo/castle pencil cup/castle_cup.3mf") + pencil((-6, 4, 6), (-30, 14, 140)) + pencil((8, -4, 6), (22, -6, 150))
                 + pencil((2, 8, 6), (10, 30, 132)) + pencil((-40, -62, 4), (48, -50, 4)) + books(130, 80, -0.4),
                 surface="desk", wall=(206, 168, 128), yaw=-0.25, pitch=0.3, zoom=0.92),
        ],
        "Kitchen/cookie cutters": [
            dict(items=printed("Kitchen/cookie cutters/star_cutter.3mf", -40, 34) + printed("Kitchen/cookie cutters/heart_cutter.3mf", 40, -26, turn=-0.3)
                 + cookies([(42, 56, 0.4, "star"), (-46, -42, 0.2, "heart"), (-96, 8, 1.0, "star")]),
                 surface="walnut", wall=None, yaw=-0.15, pitch=0.95, zoom=0.82),
        ],
        "ripple vase": [
            dict(items=vase + books(-135, 60, 0.25) + leaves(120, 50, 40, 2, 24, 22) + pot_of_soil(120, 50),
                 surface="walnut", wall=(58, 62, 78), yaw=-0.35, pitch=0.24, zoom=0.92),
        ],
    }


def shoot(job):
    name, number, seed, scene = job
    return name, number, jpeg(png(480, 600, take(seed=seed, **scene)))


def put(path, data):
    target = PUBLIC / path
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(data)


def fingerprint(data):
    return hashlib.sha256(data).hexdigest()[:32]


def main():
    shutil.rmtree(PUBLIC, ignore_errors=True)
    assets = {}
    for path, (objects, settings) in MODELS.items():
        plates = PLATES.get(path)
        thumbnail = render([objects[n - 1] for n in plates[0]] if plates else objects, 320, 320)
        data = make_3mf(objects, settings, thumbnail, plates)
        sha = fingerprint(data)
        put(f"file/{path}", data)
        put(f"save/{sha}/m.3mf", data)
        put(f"thumb/{sha}", thumbnail)
        assets[path] = {"sha": sha, "size": len(data)}

    jobs = []
    for project, shots in scenes().items():
        for i, scene in enumerate(shots, 1):
            jobs.append((project, i, len(jobs), scene))
    with Pool() as pool:
        for project, i, data in pool.map(shoot, jobs, chunksize=1):
            path = f"{project}/photo_{i}.jpg"
            key = fingerprint(data)
            put(f"file/{path}", data)
            put(f"photo/{key}", data)
            assets[path] = {"sha": key, "size": len(data)}

    for name in ("icon.svg", "icon-180.png", "icon-192.png", "icon-512.png", "icon-mask.png", "app.webmanifest"):
        shutil.copy(ICONS / name, PUBLIC / name)
    shutil.copy(WEB.parent / "server" / "rules" / "src" / "catalog.json", PUBLIC / "catalog.json")
    # These addresses have no extension, so the host needs telling what's there
    put("_headers", b"/thumb/*\n  Content-Type: image/png\n/photo/*\n  Content-Type: image/jpeg\n")
    (WEB / "src" / "demo").mkdir(exist_ok=True)
    (WEB / "src" / "demo" / "assets.json").write_text(json.dumps(assets, indent=2) + "\n")
    total = sum(f.stat().st_size for f in PUBLIC.rglob("*") if f.is_file())
    print(f"{len(MODELS)} models, {len(jobs)} photos, {total / 1e6:.1f} MB")


if __name__ == "__main__":
    main()
