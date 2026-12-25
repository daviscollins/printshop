"""
Makes the demo's models and pictures, all drawn here from simple shapes, so there's nothing of anyone's in them.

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
from pathlib import Path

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


def lattice_pod(radius=22, height=60, strands=10):
    out = lathe([(0, 0), (radius + 1.5, 0), (radius + 1.5, 4), (0, 4)])
    out += lathe([(radius - 2, height - 4), (radius + 1.5, height - 4), (radius + 1.5, height), (radius - 2, height), (radius - 2, height - 4)])
    for k in range(strands):
        for way in (1, -1):

            def point(a, u, k=k, way=way):
                angle = TAU * k / strands + way * u * 1.9
                r = radius + 1.2 * math.cos(a)
                side = 1.2 * math.sin(a) / radius
                return (r * math.cos(angle + side), r * math.sin(angle + side), u * height)

            out += surface(point, 8, 30)
    return out


def puppy(facets):
    """A sitting puppy from a few faceted balls. Fewer facets give it the low-poly look."""
    a, u = facets, max(4, facets * 2 // 3)
    out = ball(18, 0, 6, 24, a, u, 1, 1.05, 1.3)  # body
    out += ball(16, 0, -6, 54, a, u)  # head
    out += ball(8, 0, -20, 50, a, u, 1, 1.1, 0.8)  # muzzle
    out += ball(2.6, 0, -28.5, 52, 10, 8)  # nose
    for side in (-1, 1):
        out += ball(7, side * 14, -3, 62, a, u, 0.45, 0.8, 1.5)  # ear
        out += ball(2, side * 6, -20, 59, 8, 6)  # eye
        out += ball(7, side * 9, -13, 7, a, u, 0.8, 1.6, 0.95)  # front paw
        out += ball(10, side * 15, 10, 10, a, u, 0.8, 1.3, 1)  # haunch
    out += ball(5, 0, 26, 20, a, u, 0.8, 1.9, 0.8)  # tail
    return out


def hexagon_cell(x, y, r, height, wall):
    out = []
    outer, inner = ring(6, r, TAU / 12), ring(6, r - wall, TAU / 12)
    for i in range(6):
        j = (i + 1) % 6
        o0, o1, i0, i1 = ((x + p[0], y + p[1]) for p in (outer[i], outer[j], inner[i], inner[j]))
        out += prism([o0, o1, i1, i0], height)
    return out


def hex_tiles(radius=9, rings=3, gap=1.2, height=4, solid=False):
    out = []
    step = radius * math.sqrt(3) + gap
    for q in range(-rings, rings + 1):
        for r in range(max(-rings, -q - rings), min(rings, -q + rings) + 1):
            x, y = step * (q + r / 2), step * r * math.sqrt(3) / 2
            out += prism([(x + px, y + py) for px, py in ring(6, radius, TAU / 12)], 1.4 if solid else height)
            if solid:
                out += move(hexagon_cell(x, y, radius * 0.72, height - 1.4, 2), z=1.4)
    return out


def shelf_hexagons(accent=False):
    out = []
    for x, y in ((0, 0), (52, 0), (26, 45)):
        out += hexagon_cell(x, y, 30, 22, 3)
        out += prism([(x + px, y + py) for px, py in ring(6, 27 if not accent else 14, TAU / 12)], 2)
    return out


def display_stand(tiers=3):
    out = []
    for i in range(tiers):
        out += box(130, 34, 10 * (i + 1), y=i * 34)
        for x in (-42, 0, 42):
            out += box(36, 2, 3, x, i * 34 + 11, 10 * (i + 1))
    return out


GLYPHS = {
    "G": "01110 10000 10111 10001 01110",
    "A": "01110 10001 11111 10001 10001",
    "R": "11110 10001 11110 10010 10001",
    "E": "11111 10000 11110 10000 11111",
}


def nameplate(word="GARAGE", cell=4):
    width = len(word) * 6 * cell
    out = prism(rounded(width + 16, 40, 6), 4)
    for n, letter in enumerate(word):
        for row, bits in enumerate(GLYPHS[letter].split()):
            for col, bit in enumerate(bits):
                if bit == "1":
                    out += box(cell, cell, 2, -width / 2 + (n * 6 + col + 1) * cell, (2 - row) * cell, 4)
    return out


def egg(radius=20, x=0, y=0):
    def at(a, v):
        b = math.pi * (v - 0.5)
        r = radius * math.cos(b) * (1 - 0.14 * math.sin(b))
        return (x + r * math.cos(a), y + r * math.sin(a), radius * 1.32 * (math.sin(b) + 1))

    return surface(at, 40, 28)


def carton():
    out = prism(rounded(150, 104, 14), 6)
    for i in range(3):
        for j in range(2):
            out += move(cup(17, 22, 24, 2.4, around=40), (i - 1) * 46, (j - 0.5) * 46, 4)
    return out


def fried_egg():
    white = lathe([(0, 0), (38, 0), (38, 3), (30, 4.5), (0, 4.5)], 80, lambda a, z: 1 + 0.12 * math.sin(3 * a) + 0.06 * math.sin(5 * a + 1))
    yolk = ball(13, 4, -3, 4, sz=0.65)
    return white, yolk


def ribbed_pot(ribs=18):
    return cup(34, 46, 70, 2.2, lambda a, z: 1 + 0.035 * math.sin(ribs * a), 120)


def scoop_bucket():
    out = prism(rounded(90, 70, 16), 3)
    outer, inner = rounded(90, 70, 16), rounded(84, 64, 13)
    for i in range(len(outer)):
        j = (i + 1) % len(outer)
        out += prism([outer[i], outer[j], inner[j], inner[i]], 72, 3)
    out += box(46, 6, 14, y=38, z=60) + box(46, 3, 36, y=42, z=38)  # the clip over a rail
    paw = prism(ring(20, 11), 2)
    for dx, dy in ((-13, 12), (-5, 19), (5, 19), (13, 12)):
        paw += prism([(dx + x, dy + y) for x, y in ring(14, 4.2)], 2)
    stood = [tuple((p[0], -p[2], p[1]) for p in t) for t in paw]  # onto the front face
    return out, move(stood, 0, -35, 30)


def spiky_ball():
    core = ball(20, z=38, around=32, up=20)
    spikes = []
    golden = math.pi * (3 - math.sqrt(5))
    for k in range(42):
        h = 1 - 2 * (k + 0.5) / 42
        r = math.sqrt(1 - h * h)
        d = (r * math.cos(golden * k), r * math.sin(golden * k), h)
        u = (-d[1], d[0], 0) if abs(d[2]) < 0.99 else (1, 0, 0)
        length = math.hypot(*u)
        u = tuple(c / length for c in u)
        v = (d[1] * u[2] - d[2] * u[1], d[2] * u[0] - d[0] * u[2], d[0] * u[1] - d[1] * u[0])
        base = [tuple(18 * d[i] + 4.5 * (math.cos(t) * u[i] + math.sin(t) * v[i]) + (38 if i == 2 else 0) for i in range(3)) for t in (TAU * s / 8 for s in range(8))]
        tip = (36 * d[0], 36 * d[1], 36 * d[2] + 38)
        spikes += [(base[s], base[(s + 1) % 8], tip) for s in range(8)]
    return core, spikes


def squeezer(flat=False, length=72, teeth=14):
    """The body and the toothed key of a tube squeezer."""
    if flat:
        body = prism(rounded(length, 26, 4), 16) + box(length - 16, 5, 1.5, z=16)
    else:
        body = lay_down(lathe([(0, 0), (12, 0), (13, 3), (13, length - 3), (12, length), (0, length)], 48))
        body = move(body, -length / 2, 0, 13)
    key_points = []
    for i in range(teeth * 2):
        r = 15 if i % 2 == 0 else 11.5
        key_points.append((r * math.cos(TAU * i / (teeth * 2)), r * math.sin(TAU * i / (teeth * 2))))
    key = prism(key_points, 8) + prism(ring(24, 4), 20, 8)
    return move(body, 0, 18), move(key, 0, -22)


def planter():
    return cup(36, 50, 84, 1.4, lambda a, z: 1 + 0.07 * math.sin(9 * a + z / 9), 144)


def inner_pot():
    return cup(30, 41, 62, 1.8, around=72)


def spine_segment(x=0, y=0):
    out = prism([(x + px, y + py) for px, py in ring(32, 17)], 3)
    for side in range(3):
        angle = TAU * side / 3
        out += move(turn_z(box(5, 14, 12, z=3), angle), x + 11 * math.cos(angle), y + 11 * math.sin(angle))
    out += move(ball(6, around=20, up=12), x, y, 9) + move(lathe([(0, 3), (3.5, 3), (3.5, 9), (0, 9)], 20), x, y)
    return out


def spine_stack(n=9):
    out = []
    for i in range(n):
        out += move(turn_z(spine_segment(), i * 0.28), z=i * 13)
    return out


def spine_base():
    return lathe([(0, 0), (34, 0), (34, 6), (24, 12), (12, 14), (10, 24), (0, 24)])


def spool_adapter():
    return lathe([(27, 0), (42, 0), (42, 4), (32, 6), (32, 34), (27, 34), (27, 0)])


# ── Colors ──

COLORS = {  # Bambu's own hex values, from app/printshop/catalog.json
    "white": ("PLA Basic", "#FFFFFF"),
    "black": ("PLA Basic", "#000000"),
    "gray": ("PLA Basic", "#8E9089"),
    "red": ("PETG Basic", "#D6001C"),
    "yellow": ("PETG Basic", "#FCE300"),
    "navy": ("PETG Basic", "#001489"),
    "green": ("PLA Basic", "#BECF00"),
    "apple": ("PLA Matte", "#C2E189"),
    "iceblue": ("PLA Matte", "#A3D8E1"),
    "lilac": ("PLA Matte", "#AE96D4"),
    "silksilver": ("PLA Silk+", "#C8C8C8"),
    "silkwhite": ("PLA Silk+", "#FFFFFF"),
    "galaxy": ("PLA Galaxy", "#424379"),
    "teal": ("PLA Translucent", "#009FA1"),
    "orange": ("PLA Translucent", "#FF6A13"),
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


def render(objects, width, height, yaw=-0.6, pitch=0.55, backdrop=None, seed=0, fill=0.8):
    """Draws the objects. Without a backdrop the rest is see-through, the way slicers make a model's picture."""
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
    if backdrop:
        rng = random.Random(seed)
        top, bottom = backdrop
        for y in range(h):
            mix = y / h
            base = [top[i] * (1 - mix) + bottom[i] * mix for i in range(3)]
            grain = rng.uniform(-3, 3)
            for x in range(w):
                light = 1.08 - 0.22 * math.hypot(x / w - 0.35, y / h - 0.3)
                at = (y * w + x) * 4
                pixels[at : at + 4] = bytes((*(max(0, min(255, int(c * light + grain))) for c in base), 255))
        # A soft shadow under it
        floor = h / 2 - (min(ys) - my) * zoom
        half = (max(xs) - min(xs)) / 2 * zoom
        for y in range(max(0, int(floor - half * 0.35)), min(h, int(floor + half * 0.35))):
            for x in range(max(0, int(w / 2 - half * 1.25)), min(w, int(w / 2 + half * 1.25))):
                d = math.hypot((x - w / 2) / (half * 1.2), (y - floor + half * 0.05) / (half * 0.32))
                if d < 1:
                    at = (y * w + x) * 4
                    for i in range(3):
                        pixels[at + i] = int(pixels[at + i] * (1 - 0.38 * (1 - d)))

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


BACKDROPS = [
    ((214, 190, 156), (168, 138, 104)),  # wood
    ((226, 224, 218), (188, 184, 176)),  # paper
    ((78, 84, 92), (44, 47, 53)),  # slate
    ((184, 196, 182), (132, 148, 134)),  # sage
]

# ── What's in the demo ──


def one(mesh, color):
    return [(mesh, color)]


def both(pair, first, second):
    return [(pair[0], first), (pair[1], second)]


FINE = {"layer_height": "0.16"}
MODELS = {
    "AMS desiccant pods/lattice_pod.3mf": (one(lattice_pod(), "gray"), {}),
    "puppy figure/puppy_faceted.3mf": (one(puppy(9), "gray"), {"layer_height": "0.28"}),
    "puppy figure/puppy_smooth.3mf": (one(puppy(24), "gray"), {}),
    "puppy figure/puppy_smooth_white.3mf": (one(puppy(24), "white"), FINE),
    "puppy figure/puppy_smooth_black.3mf": (one(puppy(24), "black"), {**FINE, "wall_loops": "3"}),
    "toy car shelf/hexagons.3mf": (one(shelf_hexagons(), "navy"), {}),
    "toy car shelf/hexagons_red.3mf": (one(shelf_hexagons(True), "red"), {}),
    "toy car shelf/display_stand.3mf": (one(display_stand(2), "black"), {}),
    "toy car shelf/display_stand_3_tiers.3mf": (one(display_stand(3), "black"), {}),
    "toy car shelf/nameplate.3mf": (one(nameplate(), "yellow"), {}),
    "wobbly eggs/egg_carton.3mf": (one(carton(), "apple"), {}),
    "wobbly eggs/egg_shell.3mf": (one(egg(), "white"), {"wall_loops": "3"}),
    "wobbly eggs/fried_egg.3mf": (both(fried_egg(), "white", "yellow"), {}),
    "fidget hexagon/fidget_hexagon.3mf": (one(hex_tiles(), "black"), {}),
    "fidget hexagon/fidget_hexagon_v2.3mf": (one(hex_tiles(solid=True), "galaxy"), {"wall_loops": "8"}),
    "ribbed pot/ribbed_pot.3mf": (one(ribbed_pot(), "teal"), {}),
    "scoop bucket/scoop_bucket.3mf": (both(scoop_bucket(), "green", "black"), {}),
    "spiky ball/spiky_ball.3mf": (both(spiky_ball(), "lilac", "iceblue"), {}),
    "tube squeezer/tube_squeezer.3mf": (both(squeezer(), "white", "gray"), {}),
    "tube squeezer/tube_squeezer_silk.3mf": (both(squeezer(), "silksilver", "silkwhite"), {"outer_wall_speed": "50"}),
    "tube squeezer/tube_squeezer_45deg.3mf": (both(squeezer(teeth=18), "silksilver", "silkwhite"), FINE),
    "tube squeezer/tube_squeezer_flat.3mf": (both(squeezer(flat=True), "silksilver", "silkwhite"), {}),
    "mini planter/inner_pot.3mf": (one(inner_pot(), "clear"), {}),
    "mini planter/wavy_planter.3mf": (one(planter(), "orange"), {"spiral_mode": "1", "wall_loops": "1"}),
    "cable spine/spine_stack.3mf": (one(spine_stack(), "clear"), {}),
    "cable spine/spine_segment.3mf": (one(spine_segment(), "clear"), {}),
    "cable spine/spine_base.3mf": (one(spine_base(), "black"), {}),
    "spool_adapter.3mf": (one(spool_adapter(), "black"), {}),
}

# Each picture: the model it's of, and how it was "taken"
PHOTOS = {
    "AMS desiccant pods": [("AMS desiccant pods/lattice_pod.3mf", -0.6, 0.5)],
    "puppy figure": [("puppy figure/puppy_smooth_white.3mf", -0.55, 0.25), ("puppy figure/puppy_faceted.3mf", 0.7, 0.3)],
    "toy car shelf": [("toy car shelf/hexagons.3mf", 0, 1.35), ("toy car shelf/display_stand_3_tiers.3mf", -0.5, 0.6)],
    "wobbly eggs": [("wobbly eggs/egg_carton.3mf", -0.4, 0.8), ("wobbly eggs/fried_egg.3mf", 0.2, 0.9)],
    "fidget hexagon": [("fidget hexagon/fidget_hexagon_v2.3mf", 0.1, 1.2)],
    "ribbed pot": [("ribbed pot/ribbed_pot.3mf", -0.3, 0.45)],
    "scoop bucket": [("scoop bucket/scoop_bucket.3mf", -0.45, 0.35)],
    "tube squeezer": [("tube squeezer/tube_squeezer_flat.3mf", -0.35, 0.7), ("tube squeezer/tube_squeezer.3mf", 0.4, 0.8)],
    "mini planter": [("mini planter/wavy_planter.3mf", -0.6, 0.4), ("mini planter/inner_pot.3mf", 0.3, 0.55)],
    "cable spine": [("cable spine/spine_stack.3mf", -0.6, 0.3)],
}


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
        thumbnail = render(objects, 320, 320)
        plates = None
        data = make_3mf(objects, settings, thumbnail, plates)
        sha = fingerprint(data)
        put(f"file/{path}", data)
        put(f"save/{sha}/m.3mf", data)
        put(f"thumb/{sha}", thumbnail)
        assets[path] = {"sha": sha, "size": len(data)}

    number = 0
    for project, shots in PHOTOS.items():
        for i, (model, yaw, pitch) in enumerate(shots, 1):
            data = jpeg(render(MODELS[model][0], 600, 750, yaw, pitch, BACKDROPS[number % 4], number, 0.72))
            path = f"{project}/photo_{i}.jpg"
            key = fingerprint(data)
            put(f"file/{path}", data)
            put(f"photo/{key}", data)
            assets[path] = {"sha": key, "size": len(data)}
            number += 1

    for name in ("icon.svg", "icon-180.png", "icon-192.png", "icon-512.png", "icon-mask.png", "app.webmanifest"):
        shutil.copy(ICONS / name, PUBLIC / name)
    shutil.copy(WEB.parent / "app" / "printshop" / "catalog.json", PUBLIC / "catalog.json")
    # These addresses have no extension, so the host needs telling what's there
    put("_headers", b"/thumb/*\n  Content-Type: image/png\n/photo/*\n  Content-Type: image/jpeg\n")
    (WEB / "src" / "demo").mkdir(exist_ok=True)
    (WEB / "src" / "demo" / "assets.json").write_text(json.dumps(assets, indent=2) + "\n")
    total = sum(f.stat().st_size for f in PUBLIC.rglob("*") if f.is_file())
    print(f"{len(MODELS)} models, {number} photos, {total / 1e6:.1f} MB")


if __name__ == "__main__":
    main()
