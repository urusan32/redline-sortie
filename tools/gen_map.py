#!/usr/bin/env python3
"""Writes the first cut of assets/maps/varn.tmx, a normal Tiled map.

Coordinates follow the schematic in the design document. Once the map has been
edited by hand in Tiled, stop running this: it overwrites the file.
"""
import math
import random
import sys
from pathlib import Path

W, H, T = 128, 96, 32
OUT = Path(__file__).resolve().parent.parent / "assets/maps"
rng = random.Random(11)

WATER_GRASS, WATER_ROCK, FOREST, FARM, RIDGE, TARMAC, ROAD, MISC = (i * 16 + 1 for i in range(8))


def sch(x, y):
    """Schematic (SVG) coordinates to world units."""
    return ((x - 24) / 712 * W * T, (y - 64) / 420 * H * T)


def bez(a, b, c, d, n=24):
    for i in range(n):
        t = i / n
        k = (1 - t) ** 3, 3 * t * (1 - t) ** 2, 3 * t * t * (1 - t), t ** 3
        yield tuple(sum(k[j] * p[i2] for j, p in enumerate((a, b, c, d))) for i2 in (0, 1))


river = [sch(*p) for p in [*bez((470, 64), (440, 140), (500, 220), (470, 296)),
                           *bez((470, 296), (440, 372), (450, 420), (480, 484)), (480, 484)]]


def river_x(y):
    for (x0, y0), (x1, y1) in zip(river, river[1:]):
        if y0 <= y <= y1:
            return x0 + (x1 - x0) * (y - y0) / max(y1 - y0, 1e-6)
    return river[0][0] if y < 0 else river[-1][0]


def snap(x, y):
    """Centre of the tile holding a point, so roads sit on the grid."""
    return (int(x // T) * T + T // 2, int(y // T) * T + T // 2)


home, forward = sch(144, 404), sch(320, 182)
bridge_y = snap(*sch(470, 296))[1]
jx = snap(*sch(360, 296))[0]
rx = snap(*sch(636, 296))[0]
home_road = snap(home[0] + 330, sch(244, 404)[1])
west = [home_road, (jx, home_road[1]), (jx, bridge_y), (snap(river_x(bridge_y) - 190, 0)[0], bridge_y)]
east = [(snap(river_x(bridge_y) + 190, 0)[0], bridge_y), (rx, bridge_y), (rx, snap(0, 640)[1])]
convoy = [(rx, H * T - 16), (rx, snap(0, 640)[1])]
bridge = [west[-1], east[0]]


def blobs(n, xr, yr, rr):
    return [(rng.uniform(*xr), rng.uniform(*yr), rng.uniform(*rr), rng.uniform(.6, 1.6)) for _ in range(n)]


woods = blobs(26, (100, 2500), (60, 3000), (110, 290))
farms = [(rng.randrange(2, 62) * T, rng.randrange(4, 88) * T, rng.randrange(6, 12) * T, rng.randrange(5, 9) * T) for _ in range(20)]
ridges = blobs(26, (2700, 4050), (40, 3040), (110, 300))
clear = [(*home, 330), (*forward, 170), (*sch(636, 116), 330), (*sch(641, 362), 130), (*sch(470, 296), 230)]
# The smaller airfields: centre, and how many launch bays each has.
fields = [((3010, 1090), 2), ((3850, 1390), 1), ((2990, 2530), 2), ((3850, 2720), 1)]
clear += [(*at, 200) for at, _ in fields]


def wob(x, y):
    return 1 + .16 * math.sin(x / 61 + y / 83) + .12 * math.sin(x / 29 - y / 37)


def near_clear(x, y):
    return any(math.hypot(x - a, y - b) < r for a, b, r in clear)


def in_blob(bs, x, y):
    return not near_clear(x, y) and any(math.hypot((x - a) / s, y - b) < r * wob(x, y) for a, b, r, s in bs)


def is_water(x, y):
    return abs(x - river_x(y)) < 74 + 16 * math.sin(y / 170)


def is_west(x, y):
    return x < river_x(y)


def is_farm(x, y):
    return not near_clear(x, y) and abs(x - river_x(y)) > 200 and any(a <= x <= a + w and b <= y <= b + h for a, b, w, h in farms)


tarmac_rects = [(home[0] - 330, home[1] - 200, home[0] + 330, home[1] + 170),
                (sch(636, 116)[0] - 240, 90, sch(636, 116)[0] + 200, 690)]
tarmac_rects += [(x - 70 * n - 30, y - 100, x + 70 * n + 30, y + 100) for (x, y), n in fields]


def is_tarmac(x, y):
    return any(a <= x <= c and b <= y <= d for a, b, c, d in tarmac_rects)


def bits(fn, tx, ty):
    x, y = tx * T, ty * T
    return fn(x, y) | fn(x + T, y) << 1 | fn(x + T, y + T) << 2 | fn(x, y + T) << 3


def ground(tx, ty):
    x, y = (tx + .5) * T, (ty + .5) * T
    w = is_west(x, y)
    b = bits(is_water, tx, ty)
    if b == 15:
        return MISC + rng.choice((8, 9)) if rng.random() < .5 else WATER_GRASS + 15
    if b:
        return (WATER_GRASS if w else WATER_ROCK) + b
    if w:
        b = bits(lambda x, y: in_blob(woods, x, y) and not is_farm(x, y), tx, ty)
        if b == 15:
            return rng.choice((FOREST + 15, MISC + 6, MISC + 7))
        if b:
            return FOREST + b
        b = bits(is_farm, tx, ty)
        if b:
            return FARM + b
        return rng.choices((WATER_GRASS, MISC, MISC + 1, MISC + 2), (5, 4, 1, 1))[0]
    b = bits(lambda x, y: in_blob(ridges, x, y) and x > river_x(y) + 140, tx, ty)
    return RIDGE + b if b else rng.choices((WATER_ROCK, MISC + 3, MISC + 4, MISC + 5), (5, 4, 1, 1))[0]


road_cells = set()


def lay(path):
    for (x0, y0), (x1, y1) in zip(path, path[1:]):
        n = int(max(abs(x1 - x0), abs(y1 - y0)) // T)
        for i in range(n + 1):
            road_cells.add((int((x0 + (x1 - x0) * i / max(n, 1)) // T), int((y0 + (y1 - y0) * i / max(n, 1)) // T)))


for p in (west, east, convoy, bridge):
    lay(p)


def overlay(tx, ty):
    if (tx, ty) in road_cells:
        y = (ty + .5) * T
        if ty == bridge_y // T and bits(is_water, tx, ty):
            return MISC + 10
        m = sum(b for b, (dx, dy) in ((1, (0, -1)), (2, (1, 0)), (4, (0, 1)), (8, (-1, 0))) if (tx + dx, ty + dy) in road_cells)
        return ROAD + (m | 4 if ty == H - 1 else m)
    b = bits(is_tarmac, tx, ty)
    return TARMAC + b if b else 0


def csv(fn):
    return ",\n".join(",".join(str(fn(x, y)) for x in range(W)) for y in range(H))


oid = 0


def obj(name, kind, x, y, body="<point/>", props=""):
    global oid
    oid += 1
    p = f"<properties>{props}</properties>" if props else ""
    return f'  <object id="{oid}" name="{name}" type="{kind}" x="{x:g}" y="{y:g}">{p}{body}</object>'


def line(name, pts):
    x0, y0 = pts[0]
    s = " ".join(f"{x - x0:g},{y - y0:g}" for x, y in pts)
    return obj(name, "path", x0, y0, f'<polyline points="{s}"/>')


bx, by = river_x(bridge_y), bridge_y
ax, ay = sch(636, 116)
objects = [
    obj("home_1", "pad", home[0] - 110, home[1]),
    obj("home_2", "pad", home[0] + 110, home[1]),
    obj("forward", "pad", *forward),
    obj("nest_1", "flak", bx - 150, by - 90),
    obj("nest_2", "flak", bx + 10, by + 0),
    obj("nest_3", "flak", bx + 170, by + 90),
    obj("bay_north", "bay", ax - 40, 210),
    obj("bay_south", "bay", ax - 110, 500),
    obj("radar_mast", "mast", *sch(641, 362)),
    obj("hangar", "prop", home[0] - 220, home[1] - 130),
    obj("hangar", "prop", home[0] + 40, home[1] - 130),
    line("river", [(round(x), round(y)) for x, y in river]),
    line("patrol_west", west),
    line("patrol_east", east),
    line("bridge", bridge),
    line("convoy", convoy),
]
props = '<property name="path" value="{}"/><property name="at" type="float" value="{}"/>'
for i, (path, at) in enumerate((("patrol_west", .12), ("patrol_west", .38), ("patrol_west", .62), ("patrol_west", .9),
                                ("patrol_east", .3), ("patrol_east", .75), ("patrol_east", .1), ("patrol_east", .55),
                                ("convoy", .15), ("convoy", .35))):
    objects.append(obj(f"buggy_{i + 1}", "buggy", 40 * i, -40, props=props.format(path, at)))

bays = [(ax - 40, 210), (ax - 110, 500)]
for (x, y), n in fields:
    for i in range(n):
        bays.append((x + 140 * (i - (n - 1) / 2), y))
        objects.append(obj(f"bay_{len(bays)}", "bay", *bays[-1]))

# Defences and buildings on the east bank. Each airfield gets some of its own,
# and the rest are scattered.
scatter = random.Random(5)
defences = [(bx - 150, by - 90), (bx + 10, by), (bx + 170, by + 90)]
buildings = []


def blocked(x, y, gap):
    tx, ty = int(x // T), int(y // T)
    if any((tx + i, ty + j) in road_cells for i in (-1, 0, 1) for j in (-1, 0, 1)):
        return True
    if not (river_x(y) + 170 < x < W * T - 60 and 60 < y < H * T - 60):
        return True
    sites = [(p, 105) for p in bays + [sch(641, 362)]] + [(p, gap) for p in defences] + [(p, 62) for p in buildings]
    return any(math.hypot(x - p[0], y - p[1]) < r for p, r in sites)


def place(kind, near=None, reach=0, gap=62):
    for _ in range(4000):
        if near:
            a, r = scatter.uniform(0, math.tau), scatter.uniform(100, reach)
            x, y = near[0] + r * math.cos(a), near[1] + r * math.sin(a)
        else:
            x, y = scatter.uniform(2700, W * T - 60), scatter.uniform(60, H * T - 60)
        if not blocked(x, y, gap):
            x, y = round(x), round(y)
            (defences if kind in ("battery", "gun", "sam") else buildings).append((x, y))
            objects.append(obj(kind, kind, x, y))
            if kind == "fuel":                                     # tanks stand in pairs, and go up together
                buildings.append((x + 34, y))
                objects.append(obj(kind, kind, x + 34, y))
            return
    raise SystemExit(f"no room for another {kind}")


for near, guard in (((ax - 80, 380), ("gun", "gun", "battery", "sam")), (fields[0][0], ("gun", "battery")),
                    (fields[1][0], ("gun", "sam")), (fields[2][0], ("gun", "battery")), (fields[3][0], ("gun",)),
                    (sch(641, 362), ("gun", "sam", "battery"))):
    for kind in guard:
        place(kind, near, 260, 120)
    for kind in ("fuel", "scrap", "generator"):
        place(kind, near, 250)
for kind, n in (("sam", 2), ("battery", 4), ("gun", 5)):
    for _ in range(n):
        place(kind, gap=260)
for kind, n in (("fuel", 4), ("scrap", 7), ("generator", 4)):
    for _ in range(n):
        place(kind)

OUT.mkdir(parents=True, exist_ok=True)
target = OUT / "varn.tmx"
if target.exists() and "--force" not in sys.argv:
    sys.exit(f"{target} exists; pass --force to overwrite it")
(OUT / "terrain.tsx").write_text(f'''<?xml version="1.0" encoding="UTF-8"?>
<tileset version="1.10" tiledversion="1.10.2" name="terrain" tilewidth="{T}" tileheight="{T}" tilecount="128" columns="16">
 <image source="terrain.png" width="512" height="256"/>
</tileset>
''')
nl = "\n"
target.write_text(f'''<?xml version="1.0" encoding="UTF-8"?>
<map version="1.10" tiledversion="1.10.2" orientation="orthogonal" renderorder="right-down" width="{W}" height="{H}" tilewidth="{T}" tileheight="{T}" infinite="0" nextlayerid="4" nextobjectid="{oid + 1}">
 <tileset firstgid="1" source="terrain.tsx"/>
 <layer id="1" name="ground" width="{W}" height="{H}"><data encoding="csv">
{csv(ground)}
</data></layer>
 <layer id="2" name="overlay" width="{W}" height="{H}"><data encoding="csv">
{csv(overlay)}
</data></layer>
 <objectgroup id="3" name="objects">
{nl.join(objects)}
 </objectgroup>
</map>
''')
print("wrote", target)
