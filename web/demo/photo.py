"""
Draws the demo's "photos", which have to read as pictures someone took and not as more model pictures: a camera
with perspective, a real surface and wall, soft light and shadows, layer lines on the prints, a blurred
background, and grain.
"""

import math
import random

SCALE = 2  # samples per pixel, each way
CREASE = 0.76  # faces meeting more sharply than this keep a hard edge

# What things are made of: color, how shiny, how tight the shine is. "print" ones show their layers.
STUFF = {
    "ceramic": ((236, 231, 220), 0.5, 60),
    "coffee": ((74, 44, 28), 0.5, 90),
    "graphite": ((48, 50, 56), 0.3, 40),
    "glass": ((24, 28, 36), 0.9, 140),
    "screen": ((70, 118, 190), 0.5, 120),
    "steel": ((168, 172, 178), 0.9, 30),
    "brass": ((190, 152, 82), 0.8, 30),
    "soil": ((66, 46, 34), 0.0, 1),
    "leaf": ((88, 136, 78), 0.18, 18),
    "succulent": ((122, 162, 134), 0.2, 20),
    "pencil": ((236, 178, 40), 0.35, 40),
    "wood": ((214, 176, 128), 0.08, 10),
    "cookie": ((200, 140, 76), 0.05, 6),
    "icing": ((246, 238, 228), 0.3, 30),
    "paper": ((240, 236, 226), 0.02, 4),
    "cover": ((52, 92, 108), 0.12, 14),
    "cover2": ((164, 74, 60), 0.12, 14),
    "marble": ((60, 130, 190), 1.0, 120),
    "marble2": ((200, 70, 80), 1.0, 120),
    "die": ((244, 240, 232), 0.4, 50),
    "pip": ((28, 28, 32), 0.2, 20),
    "pebble": ((150, 146, 138), 0.1, 10),
}


def add(a, b):
    return (a[0] + b[0], a[1] + b[1], a[2] + b[2])


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def mul(a, s):
    return (a[0] * s, a[1] * s, a[2] * s)


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def unit(a):
    length = math.sqrt(dot(a, a)) or 1
    return (a[0] / length, a[1] / length, a[2] / length)


def smooth_normals(mesh):
    """A normal for every corner, blended with the neighbors that don't meet it at a sharp edge."""
    faces = [cross(sub(b, a), sub(c, a)) for a, b, c in mesh]
    units = [unit(n) for n in faces]
    shared = {}
    for i, triangle in enumerate(mesh):
        for p in triangle:
            shared.setdefault((round(p[0], 2), round(p[1], 2), round(p[2], 2)), []).append(i)
    out = []
    for i, triangle in enumerate(mesh):
        corners = []
        for p in triangle:
            total = (0, 0, 0)
            for j in shared[(round(p[0], 2), round(p[1], 2), round(p[2], 2))]:
                if dot(units[i], units[j]) > CREASE:
                    total = add(total, faces[j])
            corners.append(unit(total))
        out.append(corners)
    return out


def raster(points, width, height, plot):
    """Calls plot(index, u, v, t) for every sample inside the triangle."""
    (x0, y0), (x1, y1), (x2, y2) = points
    area = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0)
    if abs(area) < 1e-9:
        return
    for y in range(max(0, int(min(y0, y1, y2))), min(height, int(max(y0, y1, y2)) + 1)):
        py = y + 0.5
        for x in range(max(0, int(min(x0, x1, x2))), min(width, int(max(x0, x1, x2)) + 1)):
            px = x + 0.5
            u = ((x1 - px) * (y2 - py) - (x2 - px) * (y1 - py)) / area
            v = ((x2 - px) * (y0 - py) - (x0 - px) * (y2 - py)) / area
            if u >= 0 and v >= 0 and u + v <= 1:
                plot(y * width + x, u, v, 1 - u - v)


def make_noise(seed):
    rng = random.Random(seed)
    table = [rng.random() for _ in range(4096)]

    def noise(x, y):
        ix, iy = math.floor(x), math.floor(y)
        fx, fy = x - ix, y - iy
        fx, fy = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)

        def at(i, j):
            return table[(i * 73 + j * 179) & 4095]

        top = at(ix, iy) * (1 - fx) + at(ix + 1, iy) * fx
        low = at(ix, iy + 1) * (1 - fx) + at(ix + 1, iy + 1) * fx
        return top * (1 - fy) + low * fy

    return noise


def surface_color(kind, x, y, noise):
    """The color of the table at a spot, in millimeters."""
    if kind in ("oak", "walnut"):
        plank = math.floor((y + 500) / 62)
        grain = noise(x / 70 + plank * 7, y / 3.2) * 0.6 + noise(x / 16, y / 1.3) * 0.4
        base = (188, 142, 94) if kind == "oak" else (104, 70, 48)
        shade = 0.74 + grain * 0.48 + ((plank * 37) % 5 - 2) * 0.035
        if (y + 500) % 62 < 0.9:
            shade *= 0.6
        return mul(base, shade)
    if kind == "mat":
        line = min(x % 20, y % 20) < 0.7
        return (142, 186, 162) if line else mul((46, 104, 82), 0.92 + noise(x / 2, y / 2) * 0.16)
    if kind == "linen":
        weave = noise(x / 0.9, y / 14) * 0.5 + noise(x / 14, y / 0.9) * 0.5
        return mul((206, 194, 172), 0.8 + weave * 0.34 + noise(x / 60, y / 60) * 0.08)
    if kind == "slate":
        return mul((92, 98, 106), 0.78 + noise(x / 25, y / 25) * 0.3 + noise(x / 2, y / 2) * 0.14)
    if kind == "chess":
        if abs(x) < 116 and abs(y) < 116:
            light = (math.floor(x / 29) + math.floor(y / 29)) % 2
            return mul((218, 188, 142) if light else (116, 76, 50), 0.88 + noise(x / 40, y / 2.5) * 0.24)
        return mul((74, 48, 32), 0.85 + noise(x / 60, y / 3) * 0.3)
    return mul((222, 218, 210), 0.94 + noise(x / 4, y / 4) * 0.1)  # a white desk


def take(items, surface="oak", wall=(203, 196, 184), yaw=-0.5, pitch=0.42, zoom=1.0, seed=0, width=480, height=600, focus=None):
    """
    `items` is [(mesh, material, is_subject)]; a material is a name in STUFF or ("print", "#RRGGBB", shine).
    Returns width * height * 4 bytes of RGBA.
    """
    w, h = width * SCALE, height * SCALE
    noise = make_noise(seed)
    subject = [p for mesh, _, main in items if main for t in mesh for p in t]
    low = [min(p[i] for p in subject) for i in range(3)]
    high = [max(p[i] for p in subject) for i in range(3)]
    middle = ((low[0] + high[0]) / 2, (low[1] + high[1]) / 2, (low[2] + high[2]) * 0.46)

    # The camera looks at the middle of the subject, from far enough to fit it
    forward = unit((-math.sin(yaw) * math.cos(pitch), math.cos(yaw) * math.cos(pitch), -math.sin(pitch)))
    right = unit(cross(forward, (0, 0, 1)))
    up = cross(right, forward)
    lens = 3.0  # in half screen heights
    aspect = w / h
    distance = 0
    for p in subject:
        q = sub(p, middle)
        distance = max(
            distance,
            abs(dot(q, right)) * lens / (aspect * 0.8) - dot(q, forward),
            abs(dot(q, up)) * lens / 0.68 - dot(q, forward),
        )
    distance /= zoom
    eye = sub(middle, mul(forward, distance))

    def project(p):
        q = sub(p, eye)
        depth = dot(q, forward)
        return (w / 2 + dot(q, right) / depth * lens * h / 2, h / 2 - dot(q, up) / depth * lens * h / 2), depth

    # ── the sun, or a window: where its shadows fall ──
    sun = unit((-0.55, -0.45, 0.72))
    side = unit(cross((0, 0, 1), sun))
    over = cross(sun, side)
    everything = [p for mesh, _, _ in items for t in mesh for p in t]
    reach = [(dot(p, side), dot(p, over)) for p in everything] + [(dot((p[0], p[1], 0), side), dot((p[0], p[1], 0), over)) for p in everything]
    reach += [(dot(sub(p, mul(sun, p[2] / sun[2])), side), dot(sub(p, mul(sun, p[2] / sun[2])), over)) for p in everything]
    left = min(r[0] for r in reach) - 8
    bottom = min(r[1] for r in reach) - 8
    size = max(max(r[0] for r in reach) + 8 - left, max(r[1] for r in reach) + 8 - bottom)
    res = 900
    shadow = [-1e9] * (res * res)
    for mesh, _, _ in items:
        for triangle in mesh:
            flat = [((dot(p, side) - left) / size * res, (dot(p, over) - bottom) / size * res) for p in triangle]
            heights = [dot(p, sun) for p in triangle]

            def cast(at, u, v, t):
                z = u * heights[0] + v * heights[1] + t * heights[2]
                if z > shadow[at]:
                    shadow[at] = z

            raster(flat, res, res, cast)

    taps = [(0, 0)] + [(r * math.cos(a * 2.4), r * math.sin(a * 2.4)) for a, r in ((i, 1.6 + i * 0.75) for i in range(10))]

    def lit_by_sun(p):
        x = (dot(p, side) - left) / size * res
        y = (dot(p, over) - bottom) / size * res
        mine = dot(p, sun) + 1.4
        seen = 0
        for dx, dy in taps:
            i, j = int(x + dx), int(y + dy)
            seen += not (0 <= i < res and 0 <= j < res) or shadow[j * res + i] <= mine
        return seen / len(taps)

    # ── how much each spot of table is hemmed in, which darkens it where things stand ──
    cell = 2.0
    near = {}
    for p in everything:
        if p[2] < 14:
            near[(int(p[0] // cell), int(p[1] // cell))] = 1
    for _ in range(2):
        spread = {}
        for (i, j), value in near.items():
            for di in range(-2, 3):
                for dj in range(-2, 3):
                    spread[(i + di, j + dj)] = spread.get((i + di, j + dj), 0) + value / 25
        near = spread

    def hemmed(x, y):
        fx, fy = x / cell - 0.5, y / cell - 0.5
        i, j = math.floor(fx), math.floor(fy)
        fx, fy = fx - i, fy - j
        top = near.get((i, j), 0) * (1 - fx) + near.get((i + 1, j), 0) * fx
        low_ = near.get((i, j + 1), 0) * (1 - fx) + near.get((i + 1, j + 1), 0) * fx
        return min(1, (top * (1 - fy) + low_ * fy) * 1.8)

    # ── which thing each sample sees ──
    depth = [math.inf] * (w * h)
    hit = [None] * (w * h)
    for mesh, material, _ in items:
        normals = smooth_normals(mesh)
        for triangle, corner in zip(mesh, normals):
            seen = [project(p) for p in triangle]
            if min(s[1] for s in seen) <= 1:
                continue
            inverse = [1 / s[1] for s in seen]

            def paint(at, u, v, t):
                a, b, c = u * inverse[0], v * inverse[1], t * inverse[2]
                z = 1 / (a + b + c)
                if z < depth[at]:
                    depth[at] = z
                    a, b, c = a * z, b * z, c * z
                    hit[at] = (material, triangle, corner, a, b, c)

            raster([s[0] for s in seen], w, h, paint)

    wall_y = high[1] + max(70, (high[0] - low[0]) * 0.55)
    colors = [None] * (w * h)
    distances = [0.0] * (w * h)
    for y in range(h):
        for x in range(w):
            at = y * w + x
            sx, sy = (x + 0.5 - w / 2) / (lens * h / 2), (h / 2 - y - 0.5) / (lens * h / 2)
            ray = add(forward, add(mul(right, sx), mul(up, sy)))
            found = hit[at]
            if found:
                material, triangle, corner, a, b, c = found
                p = add(add(mul(triangle[0], a), mul(triangle[1], b)), mul(triangle[2], c))
                n = unit(add(add(mul(corner[0], a), mul(corner[1], b)), mul(corner[2], c)))
                if dot(n, ray) > 0:
                    n = mul(n, -1)
                if isinstance(material, tuple):
                    hexed, shine = material[1], material[2]
                    base = [int(hexed[i : i + 2], 16) * 0.92 + 10 for i in (1, 3, 5)]
                    ridge = math.sin(p[2] * math.tau / 1.5)
                    base = mul(base, 1 + 0.085 * ridge * (1 - abs(n[2])))
                    tight = 50 if shine > 0.5 else 22
                else:
                    base, shine, tight = STUFF[material]
                    base = mul(base, 0.93 + noise(p[0] / 3 + p[2] / 5, p[1] / 3) * 0.14)
                sunlit = lit_by_sun(add(p, mul(n, 0.8)))
                around = 0.62 + 0.38 * min(1, p[2] / 16 + max(0, n[2]))
                distances[at] = depth[at]
            else:
                floor = -eye[2] / ray[2] if ray[2] < -1e-6 else math.inf
                behind = (wall_y - eye[1]) / ray[1] if wall is not None and ray[1] > 1e-6 else math.inf
                if behind < floor:
                    p = add(eye, mul(ray, behind))
                    n = (0, -1, 0)
                    base = mul(wall, 0.9 + noise(p[0] / 6, p[2] / 6) * 0.06 + noise(p[0] / 90, p[2] / 90) * 0.14)
                    shine, tight = 0, 1
                    sunlit = lit_by_sun(p)
                    around = 0.7 + 0.3 * min(1, p[2] / 60)
                    distances[at] = behind
                elif floor < math.inf:
                    p = add(eye, mul(ray, floor))
                    n = (0, 0, 1)
                    base = surface_color(surface, p[0], p[1], noise)
                    shine, tight = (0.12, 20) if surface in ("oak", "walnut", "chess") else (0, 1)
                    sunlit = lit_by_sun(p)
                    around = 1 - 0.55 * hemmed(p[0], p[1])
                    distances[at] = floor
                else:
                    colors[at] = wall or (180, 176, 170)
                    distances[at] = distance * 4
                    continue
            facing = max(0, dot(n, sun))
            half = unit(sub(sun, unit(ray)))
            gleam = shine * sunlit * max(0, dot(n, half)) ** tight * 150
            sky = (0.46 + 0.12 * n[2]) * around
            fill = max(0, n[0] * 0.8 - n[1] * 0.2) * 0.12
            colors[at] = (
                base[0] * (sky * 0.96 + fill + facing * sunlit * 0.74) + gleam,
                base[1] * (sky * 0.98 + fill + facing * sunlit * 0.69) + gleam,
                base[2] * (sky * 1.06 + fill + facing * sunlit * 0.6) + gleam,
            )

    # ── down to size, then what a lens and a sensor do to it ──
    pixels = [[0.0, 0.0, 0.0] for _ in range(width * height)]
    far = [0.0] * (width * height)
    for y in range(height):
        for x in range(width):
            at = y * width + x
            for j in range(SCALE):
                for i in range(SCALE):
                    s = (y * SCALE + j) * w + x * SCALE + i
                    for c in range(3):
                        pixels[at][c] += min(255, colors[s][c]) / (SCALE * SCALE)
                    far[at] += distances[s] / (SCALE * SCALE)

    # Sums of everything above and to the left, so that any square's average is four lookups
    sums = [[0.0] * ((width + 1) * (height + 1)) for _ in range(3)]
    for c in range(3):
        table = sums[c]
        for y in range(height):
            run = 0.0
            for x in range(width):
                run += pixels[y * width + x][c]
                table[(y + 1) * (width + 1) + x + 1] = table[y * (width + 1) + x + 1] + run

    def average(x, y, r):
        x0, x1 = max(0, x - r), min(width, x + r + 1)
        y0, y1 = max(0, y - r), min(height, y + r + 1)
        area = (x1 - x0) * (y1 - y0)
        row0, row1 = y0 * (width + 1), y1 * (width + 1)
        return [(t[row1 + x1] - t[row1 + x0] - t[row0 + x1] + t[row0 + x0]) / area for t in sums]

    sharp = focus or distance
    rng = random.Random(seed + 1)
    out = bytearray(width * height * 4)
    for y in range(height):
        for x in range(width):
            at = y * width + x
            off = abs(far[at] - sharp) / sharp
            blur = max(0, off - 0.09) * 26
            color = pixels[at]
            if blur > 0.3:
                r = min(9, max(1, int(blur + 0.5)))
                soft = [(a + b) / 2 for a, b in zip(average(x, y, r), average(x, y, max(1, r // 2)))]
                mix = min(1, blur)
                color = [color[c] * (1 - mix) + soft[c] * mix for c in range(3)]
            vignette = 1.06 - 0.42 * (((x / width - 0.47) ** 2) + ((y / height - 0.44) ** 2))
            grain = rng.gauss(0, 3.2)
            for c in range(3):
                value = max(0, min(1, color[c] * vignette / 255))
                value = value * 0.8 + value * value * (3 - 2 * value) * 0.2  # a touch of contrast
                out[at * 4 + c] = max(0, min(255, int(value * 255 + grain)))
            out[at * 4 + 3] = 255
    return out
