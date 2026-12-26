#!/usr/bin/env python3
"""Draws the PLACEHOLDER pixel art. Deterministic: same script, same pixels.

Every file it writes can be replaced by a Solstice sprite of the same name.
Units are drawn once, nose up; the game makes the 32 headings itself.

    python3 tools/gen_art.py            # everything
    python3 tools/gen_art.py kestrel    # just one sprite
"""
import math
import random
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).parent))
from palette import RGB, rgba  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent / "assets"
SPRITES = {}


def sprite(fn):
    SPRITES[fn.__name__] = fn
    return fn


def canvas(w=32, h=None):
    im = Image.new("RGBA", (w, h or w), (0, 0, 0, 0))
    return im, ImageDraw.Draw(im)


def mirror(im):
    """Copy the left half onto the right, so units are perfectly symmetrical."""
    a = np.array(im)
    w = a.shape[1]
    a[:, w // 2:] = a[:, :w // 2][:, ::-1]
    return Image.fromarray(a)


def outline(im, colour="ink"):
    a = np.array(im)
    solid = a[..., 3] > 0
    p = np.pad(solid, 1)
    near = p[:-2, 1:-1] | p[2:, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]
    a[near & ~solid] = rgba(colour)
    return Image.fromarray(a)


def poly(d, pts, c):
    d.polygon(pts, fill=rgba(c))


def rect(d, x0, y0, x1, y1, c):
    d.rectangle((x0, y0, x1, y1), fill=rgba(c))


# --- aircraft (nose up) ------------------------------------------------------

@sprite
def kestrel():
    im, d = canvas()
    poly(d, [(14, 12), (3, 21), (3, 23), (14, 21)], "silver")      # wing
    poly(d, [(3, 21), (3, 23), (8, 22), (8, 18)], "blue")          # wing tip
    d.line([(14, 12), (4, 20)], fill=rgba("white"))
    poly(d, [(14, 23), (9, 28), (9, 29), (14, 27)], "grey")        # tail
    poly(d, [(15, 1), (13, 7), (12, 14), (12, 25), (14, 29), (15, 29)], "white")
    rect(d, 12, 15, 12, 25, "grey")
    rect(d, 14, 8, 15, 13, "blue")                                 # canopy
    rect(d, 14, 8, 14, 9, "ice")
    rect(d, 14, 17, 15, 24, "silver")
    rect(d, 13, 28, 15, 29, "steel")
    return outline(mirror(im))


@sprite
def bulwark():
    im, d = canvas()
    rect(d, 1, 13, 14, 18, "grey")                                 # broad straight wing
    rect(d, 1, 13, 14, 13, "white")
    rect(d, 1, 13, 3, 18, "blue")
    rect(d, 5, 17, 6, 20, "slate")                                 # bomb racks
    rect(d, 9, 17, 10, 20, "slate")
    rect(d, 7, 26, 14, 28, "grey")
    rect(d, 7, 26, 7, 28, "blue")
    poly(d, [(14, 2), (11, 6), (11, 27), (15, 29), (15, 2)], "silver")
    rect(d, 11, 7, 11, 26, "steel")
    rect(d, 9, 19, 11, 25, "steel")                                # engine pods
    rect(d, 9, 19, 9, 24, "silver")
    rect(d, 13, 6, 15, 10, "navy")
    rect(d, 14, 6, 14, 8, "sky")
    rect(d, 14, 14, 15, 23, "white")
    return outline(mirror(im))


@sprite
def dart():
    im, d = canvas(24)
    poly(d, [(11, 1), (2, 19), (2, 21), (8, 18), (11, 21)], "orange")
    poly(d, [(11, 1), (8, 9), (8, 17), (11, 19)], "yellow")
    d.line([(9, 5), (2, 19)], fill=rgba("red"))
    rect(d, 10, 6, 11, 9, "blood")
    rect(d, 10, 20, 11, 21, "red")
    return outline(mirror(im))


@sprite
def mule():
    im, d = canvas(48)
    poly(d, [(22, 14), (2, 22), (2, 26), (22, 27)], "orange")
    d.line([(22, 14), (2, 22)], fill=rgba("yellow"))
    d.line([(22, 27), (2, 26)], fill=rgba("blood"))
    for x in (7, 14):
        rect(d, x, 17, x + 3, 25, "blood")
        rect(d, x, 17, x + 3, 18, "ink")
    rect(d, 12, 38, 22, 41, "orange")
    rect(d, 12, 41, 22, 41, "blood")
    poly(d, [(23, 4), (19, 9), (18, 34), (22, 43), (23, 43)], "red")
    rect(d, 18, 12, 18, 33, "blood")
    rect(d, 21, 8, 23, 11, "ink")
    rect(d, 21, 15, 23, 35, "orange")
    rect(d, 22, 18, 23, 20, "yellow")
    return outline(mirror(im))


# --- ground units ------------------------------------------------------------

@sprite
def buggy():
    im, d = canvas(20)
    for y in (3, 12):
        rect(d, 4, y, 5, y + 3, "ink")
    rect(d, 6, 2, 9, 16, "red")
    rect(d, 6, 2, 6, 16, "blood")
    rect(d, 8, 4, 9, 7, "orange")
    rect(d, 7, 9, 9, 12, "plum")
    rect(d, 9, 5, 9, 10, "yellow")
    return outline(mirror(im))


@sprite
def truck():
    im, d = canvas(26)
    for y in (4, 13, 18):
        rect(d, 6, y, 7, y + 3, "ink")
    rect(d, 8, 2, 12, 7, "red")
    rect(d, 9, 3, 12, 4, "plum")
    rect(d, 8, 9, 12, 23, "orange")
    rect(d, 8, 9, 8, 23, "blood")
    rect(d, 10, 9, 11, 23, "yellow")
    rect(d, 8, 15, 12, 16, "blood")
    return outline(mirror(im))


@sprite
def flak_base():
    im, d = canvas()
    d.ellipse((2, 2, 29, 29), fill=rgba("soil"))
    for i in range(14):
        a = i * math.tau / 14
        x, y = 15.5 + 12 * math.cos(a), 15.5 + 12 * math.sin(a)
        d.ellipse((x - 3, y - 2, x + 3, y + 2), fill=rgba("sand"))
        d.point((round(x), round(y + 2)), fill=rgba("soil"))
    d.ellipse((6, 6, 25, 25), fill=rgba("loam"))
    d.ellipse((9, 9, 22, 22), fill=rgba("blood"))
    return outline(im)


@sprite
def flak_gun():
    im, d = canvas()
    rect(d, 12, 2, 13, 15, "slate")
    rect(d, 12, 2, 13, 3, "yellow")
    rect(d, 10, 12, 15, 21, "red")
    rect(d, 10, 12, 10, 21, "orange")
    rect(d, 13, 15, 15, 18, "plum")
    return outline(mirror(im))


@sprite
def gun_base():
    im, d = canvas(28)
    poly(d, [(8, 2), (19, 2), (25, 8), (25, 19), (19, 25), (8, 25), (2, 19), (2, 8)], "crag")
    poly(d, [(9, 5), (18, 5), (22, 9), (22, 18), (18, 22), (9, 22), (5, 18), (5, 9)], "wine")
    for x, y in ((8, 4), (19, 4), (8, 23), (19, 23)):
        rect(d, x - 1, y - 1, x, y, "orange")
    return outline(im)


@sprite
def gun_top():
    im, d = canvas(28)
    rect(d, 9, 2, 10, 13, "slate")                                 # twin barrels
    rect(d, 9, 2, 10, 3, "orange")
    poly(d, [(13, 9), (8, 12), (8, 18), (13, 21)], "red")
    rect(d, 8, 12, 8, 18, "blood")
    rect(d, 12, 13, 13, 17, "yellow")
    return outline(mirror(im))


@sprite
def sam_base():
    im, d = canvas(36)
    rect(d, 3, 3, 32, 32, "crag")
    rect(d, 6, 6, 29, 29, "slate")
    for x in range(3, 33, 6):                                      # hazard edge
        rect(d, x, 3, x + 2, 4, "yellow")
        rect(d, x, 31, x + 2, 32, "yellow")
    d.ellipse((9, 9, 26, 26), fill=rgba("wine"))
    return outline(im)


@sprite
def sam_top():
    im, d = canvas(36)
    rect(d, 9, 8, 17, 27, "blood")
    rect(d, 9, 25, 17, 27, "plum")
    for x in (10, 15):                                             # rockets on their rails
        rect(d, x, 7, x + 2, 24, "sand")
        rect(d, x, 4, x + 2, 8, "red")
        rect(d, x + 1, 3, x + 1, 4, "red")
    return outline(mirror(im))


@sprite
def seeker():
    im, d = canvas(16)
    rect(d, 6, 2, 7, 13, "sand")
    rect(d, 6, 1, 7, 4, "red")
    rect(d, 4, 10, 5, 13, "orange")
    return outline(mirror(im))


@sprite
def fuel():
    im, d = canvas(32)
    d.ellipse((3, 3, 28, 28), fill=rgba("blood"))
    d.ellipse((5, 4, 26, 25), fill=rgba("orange"))
    d.ellipse((8, 6, 21, 19), fill=rgba("yellow"))
    d.ellipse((13, 11, 18, 16), fill=rgba("blood"))
    d.line([(4, 22), (27, 22)], fill=rgba("blood"))
    return outline(im)


@sprite
def scrap():
    im = rubble(40, 9, ["crag", "steel", "grey", "blood", "orange", "slate"], 17)
    d = ImageDraw.Draw(im)
    rect(d, 6, 24, 17, 32, "red")                                  # crusher
    rect(d, 6, 24, 17, 25, "orange")
    rect(d, 9, 27, 14, 30, "ink")
    return outline(im)


@sprite
def generator():
    im, d = canvas(36)
    rect(d, 3, 7, 32, 28, "wine")
    rect(d, 3, 7, 32, 9, "red")
    for x in (6, 19):
        d.ellipse((x, 11, x + 11, 22), fill=rgba("ink"))
        d.ellipse((x + 2, 13, x + 9, 20), fill=rgba("steel"))
        rect(d, x + 5, 13, x + 6, 20, "ink")
        rect(d, x + 2, 16, x + 9, 17, "ink")
    for x in range(6, 30, 5):
        rect(d, x, 25, x + 2, 26, "yellow")
    return outline(im)


# --- sites -------------------------------------------------------------------

@sprite
def bay():
    im, d = canvas(64)
    rect(d, 4, 6, 31, 59, "wine")
    rect(d, 4, 6, 31, 8, "red")
    rect(d, 4, 6, 6, 59, "red")
    rect(d, 10, 12, 31, 53, "ink")                                 # open launch shaft
    for y in range(14, 53, 6):
        rect(d, 12, y, 31, y + 1, "plum")
    for y in range(10, 58, 8):
        rect(d, 7, y, 9, y + 3, "yellow")
    rect(d, 28, 16, 31, 50, "violet")
    rect(d, 30, 16, 31, 50, "orchid")
    rect(d, 4, 56, 31, 59, "blood")
    rect(d, 0, 26, 3, 38, "crag")
    im = mirror(im)
    im.alpha_composite(dart(), (20, 22))
    return outline(im)


@sprite
def mast():
    im, d = canvas(48)
    d.ellipse((7, 7, 40, 40), fill=rgba("crag"))
    d.ellipse((10, 10, 37, 37), fill=rgba("wine"))
    for a in (45, 135, 225, 315):
        r = math.radians(a)
        d.line([(24, 24), (24 + 21 * math.cos(r), 24 + 21 * math.sin(r))], fill=rgba("grey"), width=2)
    d.ellipse((17, 17, 30, 30), fill=rgba("violet"))
    d.ellipse((20, 20, 27, 27), fill=rgba("orchid"))
    rect(d, 23, 23, 24, 24, "white")
    return outline(im)


@sprite
def mast_dish():
    im, d = canvas(48)
    d.pieslice((8, 6, 39, 37), 200, 340, fill=rgba("orchid"))
    d.pieslice((12, 11, 35, 34), 200, 340, fill=rgba("violet"))
    rect(d, 23, 10, 24, 24, "yellow")
    return outline(im)


@sprite
def pad():
    im, d = canvas(96)
    rect(d, 6, 6, 89, 89, "slate")
    rect(d, 9, 9, 86, 86, "steel")
    for x in range(9, 87, 13):
        d.line([(x, 9), (x, 86)], fill=rgba("slate"))
        d.line([(9, x), (86, x)], fill=rgba("slate"))
    d.ellipse((17, 17, 78, 78), outline=rgba("ice"), width=3)
    rect(d, 34, 32, 38, 63, "white")
    rect(d, 57, 32, 61, 63, "white")
    rect(d, 34, 45, 61, 49, "white")
    for x, y in ((6, 6), (82, 6), (6, 82), (82, 82)):
        rect(d, x, y, x + 7, y + 7, "blue")
        rect(d, x + 2, y + 2, x + 5, y + 5, "ice")
    return outline(im)


@sprite
def pad_forward():
    """A tarp and a drum stencilled VARN."""
    im, d = canvas(96)
    poly(d, [(10, 14), (84, 8), (88, 82), (14, 88)], "navy")
    poly(d, [(14, 17), (81, 12), (84, 79), (18, 84)], "blue")
    for i in range(1, 5):
        d.line([(14 + i, 17 + 13 * i), (81 + i // 2, 12 + 13 * i)], fill=rgba("navy"))
    d.ellipse((22, 20, 75, 73), outline=rgba("ice"), width=3)
    for (x, y) in ((8, 12), (82, 6), (86, 80), (12, 86)):
        rect(d, x, y, x + 3, y + 3, "sand")
    d.ellipse((72, 66, 89, 83), fill=rgba("sky"))
    d.ellipse((75, 69, 86, 80), fill=rgba("ice"))
    rect(d, 77, 73, 84, 75, "navy")
    return outline(im)


@sprite
def pad_closed():
    im, d = canvas(96)
    for i in range(0, 72, 12):
        for a, b in (((12 + i, 12), (17 + i, 12)), ((12 + i, 83), (17 + i, 83)),
                     ((12, 12 + i), (12, 17 + i)), ((83, 12 + i), (83, 17 + i))):
            d.line([a, b], fill=rgba("ice"), width=2)
    return im


@sprite
def hangar():
    im, d = canvas(64)
    rect(d, 4, 10, 59, 55, "steel")
    for i, c in enumerate(("blue", "sky", "ice", "sky", "blue", "navy")):
        rect(d, 4, 10 + i * 8, 59, 17 + i * 8, c)
    for x in range(10, 60, 10):
        d.line([(x, 10), (x, 55)], fill=rgba("navy"))
    rect(d, 4, 10, 6, 55, "white")
    return outline(im)


def rubble(size, seed, colours, r):
    rng = random.Random(seed)
    im, d = canvas(size)
    c = size / 2
    for _ in range(int(size * 2.4)):
        a, q = rng.random() * math.tau, r * math.sqrt(rng.random())
        x, y = c + q * math.cos(a), c + q * math.sin(a)
        s = rng.randint(1, max(2, size // 14))
        col = rng.choice(colours if q < r * .75 else ["ink", "crag"])
        if rng.random() < .5:
            rect(d, x - s, y - 1, x + s, y + 1, col)
        else:
            poly(d, [(x - s, y), (x, y - s), (x + s, y + s)], col)
    return outline(im)


@sprite
def rubble_bay():
    return rubble(64, 1, ["ink", "plum", "wine", "crag", "blood", "steel"], 28)


@sprite
def rubble_mast():
    return rubble(48, 2, ["ink", "crag", "steel", "violet", "plum"], 19)


@sprite
def rubble_flak():
    return rubble(32, 3, ["ink", "loam", "soil", "blood", "crag"], 12)


@sprite
def rubble_pad():
    return rubble(96, 4, ["ink", "slate", "steel", "navy", "crag"], 42)


@sprite
def rubble_small():
    return rubble(36, 6, ["ink", "crag", "blood", "steel", "wine"], 14)


# --- ground damage: one tile each, laid over the terrain ---------------------

def crater(seed, rim, bowl, floor, debris):
    rng = random.Random(seed)
    im, d = canvas(T)

    def blob(r, c):
        pts = []
        for i in range(14):
            a, q = i * math.tau / 14, r * rng.uniform(.82, 1.08)
            pts.append((15.5 + q * math.cos(a), 15.5 + q * math.sin(a)))
        poly(d, pts, c)

    blob(15, rim)
    blob(11.5, bowl)
    blob(7.5, floor)
    for _ in range(26):
        a, q = rng.random() * math.tau, rng.uniform(9, 15)
        x, y = 15.5 + q * math.cos(a), 15.5 + q * math.sin(a)
        rect(d, x, y, x + rng.randint(0, 1), y, rng.choice(debris))
    return im


@sprite
def crater_soil():
    return crater(1, "soil", "loam", "ink", ["loam", "ink", "straw", "soil"])


@sprite
def crater_rock():
    return crater(2, "crag", "loam", "ink", ["stone", "ink", "sand", "crag"])


@sprite
def crater_tarmac():
    im = crater(3, "crag", "loam", "ink", ["steel", "ink", "grey", "stone"])
    d = ImageDraw.Draw(im)
    for pts in ([(5, 9), (1, 4), (0, 4)], [(26, 22), (30, 28), (31, 28)], [(24, 6), (29, 1)], [(7, 25), (2, 30)]):
        d.line(pts, fill=rgba("ink"))
    return im


@sprite
def crater_forest():
    """The whole stand is flattened, so this one fills its tile."""
    rng = random.Random(4)
    im = speckle("loam", [("soil", 22, 3), ("ink", 16, 2), ("pine", 12, 2)], 4)
    d = ImageDraw.Draw(im)
    for _ in range(7):                                             # fallen trunks
        x, y, a = rng.randrange(4, 28), rng.randrange(4, 28), rng.random() * math.tau
        d.line([(x, y), (x + 7 * math.cos(a), y + 7 * math.sin(a))], fill=rgba("ink"), width=2)
        d.point((x, y), fill=rgba("orange"))
    d.ellipse((10, 10, 21, 21), fill=rgba("ink"))
    return im


@sprite
def bridge_gone():
    """What sticks out of the river where a span was."""
    im, d = canvas(T)
    for x, y, w, h in ((3, 6, 5, 3), (20, 4, 8, 3), (12, 13, 4, 6), (22, 19, 6, 4), (5, 23, 9, 3)):
        rect(d, x - 1, y - 1, x + w + 1, y + h + 1, "foam")
        rect(d, x, y, x + w, y + h, "steel")
        rect(d, x, y + h, x + w, y + h, "crag")
    rect(d, 13, 14, 14, 18, "ink")
    return im


# --- ordnance ----------------------------------------------------------------

@sprite
def missile():
    im, d = canvas(16)
    rect(d, 7, 2, 7, 12, "white")
    rect(d, 7, 2, 7, 4, "sky")
    rect(d, 5, 10, 6, 12, "blue")
    return outline(mirror(im))


@sprite
def bomb():
    im, d = canvas(12)
    rect(d, 4, 2, 5, 8, "steel")
    rect(d, 5, 2, 5, 6, "silver")
    rect(d, 3, 8, 5, 9, "blue")
    return outline(mirror(im))


# --- terrain -----------------------------------------------------------------
# Row n of the tileset is one 16-tile corner set (bit 0 = NW, 1 = NE, 2 = SE,
# 3 = SW corner is material A). The last row holds full-tile variants.

T = 32


def value_noise(seed, cells):
    rng = np.random.RandomState(seed)
    g = rng.rand(cells, cells)
    out = np.zeros((T, T))
    for y in range(T):
        for x in range(T):
            fx, fy = x * cells / T, y * cells / T
            x0, y0 = int(fx), int(fy)
            tx, ty = fx - x0, fy - y0
            tx, ty = tx * tx * (3 - 2 * tx), ty * ty * (3 - 2 * ty)
            a = g[y0][x0] * (1 - tx) + g[y0][(x0 + 1) % cells] * tx
            b = g[(y0 + 1) % cells][x0] * (1 - tx) + g[(y0 + 1) % cells][(x0 + 1) % cells] * tx
            out[y, x] = a * (1 - ty) + b * ty
    return out


def speckle(base, spots, seed):
    rng = random.Random(seed)
    im = Image.new("RGBA", (T, T), rgba(base))
    for colour, n, w in spots:
        for _ in range(n):
            x, y = rng.randrange(T), rng.randrange(T)
            for i in range(w):
                im.putpixel(((x + i) % T, y), rgba(colour))
    return im


def m_grass(seed=1):
    return speckle("grass", [("meadow", 16, 2), ("forest", 9, 1), ("meadow", 8, 1)], seed)


def m_rock(seed=2):
    return speckle("rock", [("stone", 13, 3), ("crag", 10, 2), ("stone", 8, 1)], seed)


def m_water(seed=3):
    return speckle("river", [("deep", 9, 6), ("foam", 3, 4)], seed)


def m_farm(seed=4):
    im = Image.new("RGBA", (T, T))
    for y in range(T):
        for x in range(T):
            im.putpixel((x, y), rgba(("straw", "straw", "sand", "soil")[y % 4]))
    rng = random.Random(seed)
    for _ in range(14):
        im.putpixel((rng.randrange(T), rng.randrange(T)), rgba("meadow"))
    return im


def m_forest(seed=5):
    im = Image.new("RGBA", (T, T), rgba("pine"))
    rng = random.Random(seed)
    for i in range(20):
        x, y, r = rng.randrange(T), rng.randrange(T), rng.randint(3, 5)
        for dx in range(-r, r + 1):
            for dy in range(-r, r + 1):
                if dx * dx + dy * dy <= r * r:
                    c = "ink" if dy > r * .7 else "grass" if (dx + dy) < -r * .8 else "forest"
                    if c != "ink":
                        im.putpixel(((x + dx) % T, (y + dy) % T), rgba(c))
    return im


def m_ridge(seed=6):
    im = speckle("stone", [("sand", 12, 3), ("rock", 12, 3)], seed)
    d = ImageDraw.Draw(im)
    d.line([(4, 20), (12, 14), (18, 18), (27, 9)], fill=rgba("crag"))
    d.line([(4, 19), (12, 13), (18, 17), (27, 8)], fill=rgba("sand"))
    return im


def m_tarmac(seed=7):
    return speckle("slate", [("steel", 6, 2), ("ink", 3, 1)], seed)


def corner_set(a, b, edge, seed, rough=.42):
    """16 tiles of material a blended over b along a wobbly, tileable edge."""
    noise = (value_noise(seed, 4) + value_noise(seed + 50, 8) * .6) / 1.6 - .5
    out = []
    aa, bb = np.array(a), np.array(b)
    for bits in range(16):
        nw, ne, se, sw = (bits & 1, bits >> 1 & 1, bits >> 2 & 1, bits >> 3 & 1)
        u = np.linspace(0, 1, T)[None, :]
        v = np.linspace(0, 1, T)[:, None]
        f = (nw * (1 - u) + ne * u) * (1 - v) + (sw * (1 - u) + se * u) * v
        f = f + noise * rough * (4 * f * (1 - f) + .15) * 2
        m = f > .5
        if bits == 15:
            m[:] = True
        if bits == 0:
            m[:] = False
        t = np.where(m[..., None], aa, bb)
        p = np.pad(m, 1, mode="edge")
        inner = m & ~(p[:-2, 1:-1] & p[2:, 1:-1] & p[1:-1, :-2] & p[1:-1, 2:])
        t[inner] = rgba(edge)
        out.append(Image.fromarray(t.astype("uint8")))
    return out


def road_set(surface, edge):
    """16 overlay tiles by connected side: 1 = N, 2 = E, 4 = S, 8 = W."""
    out = []
    for bits in range(16):
        im, d = canvas(T)
        for grow, c in ((7, edge), (5, surface)):
            lo, hi = 16 - grow, 15 + grow
            rect(d, lo, lo, hi, hi, c)
            if bits & 1:
                rect(d, lo, 0, hi, 16, c)
            if bits & 2:
                rect(d, 16, lo, 31, hi, c)
            if bits & 4:
                rect(d, lo, 16, hi, 31, c)
            if bits & 8:
                rect(d, 0, lo, 16, hi, c)
        out.append(im)
    return out


def bridge():
    im, d = canvas(T)
    rect(d, 0, 5, 31, 26, "steel")
    for x in range(0, 32, 8):
        rect(d, x, 5, x, 26, "slate")
    rect(d, 0, 4, 31, 6, "silver")
    rect(d, 0, 25, 31, 27, "crag")
    for x in range(3, 32, 16):
        rect(d, x, 15, x + 7, 16, "yellow")
    return im


def tileset():
    grass, rock = m_grass(), m_rock()
    clear = Image.new("RGBA", (T, T), (0, 0, 0, 0))
    rows = [
        corner_set(m_water(), grass, "sand", 11),
        corner_set(m_water(), rock, "crag", 12),
        corner_set(m_forest(), grass, "pine", 13),
        corner_set(m_farm(), grass, "soil", 14, .1),
        corner_set(m_ridge(), rock, "crag", 15),
        corner_set(m_tarmac(), clear, "steel", 16, .02),
        road_set("sand", "soil"),
        [m_grass(21), m_grass(22), m_grass(23), m_rock(24), m_rock(25), m_rock(26),
         m_forest(27), m_forest(28), m_water(29), m_water(30), bridge(), clear, clear, clear, clear, clear],
    ]
    # flowers and boulders on the variants
    for i, c in ((1, "yellow"), (2, "white")):
        for x, y in ((5, 8), (9, 21), (24, 13), (19, 27)):
            rows[7][i].putpixel((x, y), rgba(c))
    for i in (4, 5):
        d = ImageDraw.Draw(rows[7][i])
        for x, y in (((8, 9), (22, 20)) if i == 4 else ((14, 16),)):
            d.ellipse((x - 4, y - 3, x + 4, y + 3), fill=rgba("crag"))
            d.ellipse((x - 4, y - 4, x + 3, y + 1), fill=rgba("stone"))
    im = Image.new("RGBA", (T * 16, T * len(rows)), (0, 0, 0, 0))
    for y, row in enumerate(rows):
        for x, t in enumerate(row):
            im.paste(t, (x * T, y * T))
    return im


# --- the final battles --------------------------------------------------------

# The Combine's three machines have to be told apart at a glance, so each has its
# own outline, material and size as well as its own colour.

def disc(d, x, y, r, c):
    d.ellipse((x - r, y - r, x + r, y + r), fill=rgba(c))


def crucible_head():
    """A blast furnace: square, riveted and heavy, with chimneys behind."""
    im, d = canvas(96)
    rect(d, 14, 62, 27, 93, "ink")                                              # chimneys
    rect(d, 16, 62, 25, 92, "crag")
    rect(d, 16, 62, 17, 92, "rock")
    rect(d, 16, 88, 25, 92, "orange")
    rect(d, 18, 89, 23, 92, "yellow")
    poly(d, [(47, 6), (22, 6), (8, 20), (8, 68), (20, 82), (47, 82)], "wine")    # the body
    poly(d, [(47, 9), (24, 9), (11, 22), (11, 66), (22, 79), (47, 79)], "blood")
    poly(d, [(47, 9), (24, 9), (11, 22), (15, 24), (26, 13), (47, 13)], "red")
    rect(d, 11, 22, 14, 64, "red")
    rect(d, 28, 46, 47, 74, "ink")                                              # the grate
    for y in range(49, 74, 6):
        rect(d, 31, y, 47, y + 2, "orange")
        rect(d, 39, y, 47, y + 2, "yellow")
    for x, y in ((18, 30), (18, 40), (18, 50), (18, 60), (26, 16), (36, 16), (26, 76), (36, 76)):
        rect(d, x, y, x + 2, y + 2, "ink")
        rect(d, x, y, x + 1, y + 1, "orange")
    return im, d


def ledger_head():
    """A great brass disc, ringed like a coin, with a listening dish each side."""
    im, d = canvas(96)
    disc(d, 14, 50, 14, "ink"), disc(d, 14, 50, 12, "soil"), disc(d, 14, 50, 9, "straw")
    disc(d, 47.5, 48, 38, "ink"), disc(d, 47.5, 48, 36, "soil")
    for i in range(48):                                                         # milled edge
        t = i * math.tau / 48
        x, y = 47.5 + 34 * math.cos(t), 48 + 34 * math.sin(t)
        rect(d, round(x) - 1, round(y) - 1, round(x), round(y), "yellow" if i % 2 else "loam")
    disc(d, 47.5, 48, 31, "straw"), disc(d, 47.5, 48, 28, "yellow"), disc(d, 47.5, 48, 25, "straw")
    disc(d, 47.5, 48, 18, "sand"), disc(d, 47.5, 48, 15, "soil"), disc(d, 47.5, 48, 13, "ink")
    for y in range(40, 57, 4):                                                  # columns of figures
        rect(d, 38, y, 42, y + 1, "sand")
        rect(d, 45, y, 47, y + 1, "white")
    rect(d, 44, 6, 47, 18, "sand")
    return im, d


def bellwether_head():
    """A long pale blade of a head, between two curled horns."""
    im, d = canvas(96)
    for r, c in ((19, "ink"), (17, "violet"), (12, "ink"), (10, "orchid"), (6, "ink"), (4, "ice")):  # the horn
        disc(d, 20, 52, r, c)
    poly(d, [(20, 33), (38, 38), (40, 50), (24, 44)], "violet")
    d.line([(20, 34), (38, 39)], fill=rgba("ice"), width=2)
    for t in range(0, 360, 40):                                                 # ridges on it
        x, y = math.cos(math.radians(t)), math.sin(math.radians(t))
        d.line([(20 + 12 * x, 52 + 12 * y), (20 + 17 * x, 52 + 17 * y)], fill=rgba("plum"), width=2)
    poly(d, [(47, 1), (41, 16), (34, 40), (32, 62), (38, 80), (47, 94)], "plum")
    poly(d, [(47, 5), (42, 18), (36, 41), (35, 62), (40, 78), (47, 89)], "silver")
    poly(d, [(47, 5), (45, 18), (42, 42), (43, 78), (47, 89)], "white")
    for y in (58, 66, 74):
        d.line([(36, y), (44, y + 5)], fill=rgba("violet"), width=2)
    return im, d


def hand(d, x, y, dx, dy, reach=20):
    """Four steel fingers, a thumb and a palm, pointing (dx, dy)."""
    for i in range(5):
        thumb = i == 4
        k = (i * 5 - 7.5) if not thumb else 12
        far = reach * (.45 if thumb else (.86, 1, .97, .78)[i])
        ox, oy = x - dy * k, y + dx * k
        tip = (ox + dx * far, oy + dy * far)
        d.line([(ox, oy), tip], fill=rgba("ink"), width=6)
        d.line([(ox, oy), tip], fill=rgba("silver"), width=4)
        d.line([(ox, oy), tip], fill=rgba("white"), width=1)
        for f in (.45, .75):
            q = (round(ox + dx * far * f), round(oy + dy * far * f))
            rect(d, q[0] - 1, q[1] - 1, q[0] + 1, q[1] + 1, "steel")
    d.ellipse((x - 10, y - 10, x + 10, y + 10), fill=rgba("ink"))
    d.ellipse((x - 8, y - 8, x + 8, y + 8), fill=rgba("grey"))
    d.ellipse((x - 5, y - 5, x + 2, y + 2), fill=rgba("silver"))


@sprite
def serpent_see():
    im, d = crucible_head()
    hand(d, 20, 44, .8, -.6, 24)                                                # over its eyes
    return outline(mirror(im))


@sprite
def serpent_see_open():
    im, d = crucible_head()
    poly(d, [(44, 28), (22, 20), (18, 32), (26, 42), (43, 40)], "ink")
    poly(d, [(42, 30), (24, 24), (21, 32), (28, 39), (41, 38)], "orange")
    poly(d, [(40, 32), (27, 27), (25, 32), (30, 37), (39, 36)], "yellow")
    rect(d, 31, 29, 34, 36, "white")
    return outline(mirror(im))


@sprite
def serpent_hear():
    im, d = ledger_head()
    hand(d, 17, 56, .1, -1, 25)                                                 # over its ears
    return outline(mirror(im))


@sprite
def serpent_hear_open():
    im, d = ledger_head()
    disc(d, 15, 50, 15, "ink"), disc(d, 15, 50, 13, "yellow"), disc(d, 15, 50, 10, "orange")
    disc(d, 15, 50, 7, "yellow"), disc(d, 15, 50, 4, "white")
    return outline(mirror(im))


@sprite
def serpent_speak():
    im, d = bellwether_head()
    hand(d, 32, 30, .82, -.57, 20)                                              # over its mouth
    return outline(mirror(im))


@sprite
def serpent_speak_open():
    im, d = bellwether_head()
    poly(d, [(47, 1), (39, 12), (35, 32), (47, 40)], "ink")
    poly(d, [(47, 8), (42, 15), (39, 31), (47, 36)], "orchid")
    for x, y in ((40, 12), (37, 19), (36, 26), (39, 33)):
        poly(d, [(x, y), (x + 6, y + 2), (x + 1, y + 5)], "white")
    return outline(mirror(im))


@sprite
def serpent_body_see():
    """Crucible: an ingot mould, square and hot down the middle."""
    im, d = canvas(56)
    rect(d, 1, 16, 9, 41, "ink"), rect(d, 2, 17, 8, 40, "crag"), rect(d, 2, 17, 3, 40, "rock")
    rect(d, 7, 5, 27, 50, "wine"), rect(d, 9, 7, 27, 48, "blood")
    rect(d, 9, 7, 27, 9, "red"), rect(d, 9, 7, 11, 48, "red")
    rect(d, 18, 13, 27, 43, "ink")
    for y in range(16, 42, 6):
        rect(d, 20, y, 27, y + 2, "orange")
        rect(d, 25, y, 27, y + 2, "yellow")
    for y in (13, 27, 41):
        rect(d, 13, y, 14, y + 1, "ink")
    return outline(mirror(im))


@sprite
def serpent_body_hear():
    """Ledger: a stack of coins, round and brassy."""
    im, d = canvas(56)
    disc(d, 27.5, 33, 20, "ink"), disc(d, 27.5, 33, 18, "loam"), disc(d, 27.5, 31, 18, "soil")
    disc(d, 27.5, 25, 20, "ink"), disc(d, 27.5, 25, 19, "yellow"), disc(d, 27.5, 25, 16, "straw")
    disc(d, 27.5, 25, 11, "sand"), disc(d, 27.5, 25, 9, "soil")
    rect(d, 23, 20, 27, 30, "ink")                                              # the square hole
    for i in range(24):
        t = i * math.tau / 24
        x, y = 27.5 + 18 * math.cos(t), 25 + 18 * math.sin(t)
        rect(d, round(x), round(y), round(x), round(y), "loam")
    return outline(mirror(im))


@sprite
def serpent_body_speak():
    """Bellwether: a rib and two swept blades, more gap than metal."""
    im, d = canvas(56)
    poly(d, [(27, 12), (14, 20), (1, 44), (4, 48), (18, 34), (27, 30)], "plum")
    poly(d, [(27, 14), (15, 22), (4, 43), (18, 31), (27, 27)], "violet")
    d.line([(25, 14), (14, 21), (3, 43)], fill=rgba("orchid"), width=2)
    poly(d, [(27, 2), (22, 18), (23, 42), (27, 54)], "silver")
    poly(d, [(27, 4), (25, 18), (25, 42), (27, 52)], "white")
    rect(d, 25, 22, 27, 26, "orchid")
    return outline(mirror(im))


def terra_figure(pose, sway):
    """Facing the camera, unlike everything else: she has to be read as a person."""
    im, d = canvas(56)
    s = sway
    # hair, long and loose, behind everything
    poly(d, [(22, 6), (18, 12), (15 - s, 24), (12 - s * 2, 36), (17 - s, 34), (20, 38), (36, 38), (39 - s, 34),
             (43 - s * 2, 37), (41 - s, 24), (38, 12), (34, 6)], "forest")
    d.line([(20, 10), (17 - s, 24), (14 - s * 2, 34)], fill=rgba("meadow"))
    d.line([(37, 11), (39 - s, 24), (41 - s * 2, 34)], fill=rgba("meadow"))
    for x in (17, 20, 36, 38):                                                   # locks of it
        d.line([(x + 1, 14), (x - s // 2, 25), (x - 1 - s, 35)], fill=rgba("grass"))
    for x in (14, 19, 37, 42):
        d.line([(x - s * 2, 35), (x - 1 - s * 2, 40)], fill=rgba("forest"), width=2)
    # arms
    arms = {"rest": [((22, 20), (17, 27), (13, 33)), ((34, 20), (39, 27), (43, 33))],
            "cast": [((22, 20), (15, 14), (11, 5)), ((34, 20), (41, 14), (45, 5))],
            "sweep": [((22, 20), (14, 19), (4, 16)), ((34, 20), (40, 25), (45, 22))]}[pose]
    for a, b, c in arms:
        d.line([a, b, c], fill=rgba("loam"), width=4, joint="curve")
        d.line([a, b, c], fill=rgba("soil"), width=1)
        rect(d, c[0] - 1, c[1] - 1, c[0] + 1, c[1] + 1, "loam")
        d.line([a, b], fill=rgba("straw"), width=5)                              # sleeves
        d.line([a, b], fill=rgba("sand"), width=2)
    # the dress, long and full
    poly(d, [(24, 18), (33, 18), (33, 28), (37, 38), (42 - s, 51), (35 - s, 54), (28 - s, 52), (21 - s, 54),
             (14 - s, 51), (20, 38), (24, 28)], "straw")
    poly(d, [(26, 18), (31, 18), (31, 28), (34, 42), (33 - s, 52), (25 - s, 52), (23, 42), (26, 28)], "sand")
    d.line([(27, 31), (22 - s, 52)], fill=rgba("soil"))
    d.line([(30, 31), (35 - s, 52)], fill=rgba("soil"))
    d.line([(28, 33), (28 - s, 51)], fill=rgba("straw"))
    d.line([(14 - s, 51), (21 - s, 54), (28 - s, 52), (35 - s, 54), (42 - s, 51)], fill=rgba("blood"), width=2)
    # neck and face
    rect(d, 27, 15, 30, 19, "loam")
    d.ellipse((23, 5, 34, 17), fill=rgba("loam"))
    rect(d, 25, 9, 32, 14, "soil")
    rect(d, 25, 11, 26, 11, "white")
    rect(d, 31, 11, 32, 11, "white")
    rect(d, 26, 11, 26, 11, "ink")
    rect(d, 31, 11, 31, 11, "ink")
    rect(d, 28, 14, 29, 14, "wine")
    poly(d, [(29, 4), (22, 5), (20, 15), (23, 14), (25, 9), (30, 7)], "grass")   # parted to one side
    poly(d, [(29, 4), (35, 5), (37, 15), (34, 14), (33, 9), (29, 7)], "grass")
    d.line([(28, 5), (23, 8), (21, 15)], fill=rgba("meadow"))
    d.line([(31, 5), (34, 8), (36, 15)], fill=rgba("meadow"))
    # belt, with the sun on it
    rect(d, 23, 27, 34, 29, "wine")
    rect(d, 26, 26, 31, 30, "orange")
    rect(d, 27, 25, 30, 31, "orange")
    rect(d, 27, 27, 30, 29, "yellow")
    rect(d, 28, 28, 29, 28, "white")
    return outline(im)


@sprite
def terra():
    return terra_figure("rest", 0)


@sprite
def terra_sway():
    return terra_figure("rest", 2)


@sprite
def terra_cast():
    return terra_figure("cast", 1)


@sprite
def terra_sweep():
    return terra_figure("sweep", 3)


@sprite
def talon():
    """Pryce's jet: the enemy's shape in friendlier colours."""
    im, d = canvas()
    poly(d, [(14, 9), (5, 13), (2, 24), (8, 21), (14, 23)], "steel")
    d.line([(14, 9), (5, 13), (2, 24)], fill=rgba("ice"))
    poly(d, [(15, 1), (12, 9), (11, 24), (13, 29), (15, 29)], "silver")
    rect(d, 14, 7, 15, 12, "navy")
    rect(d, 14, 15, 15, 24, "orange")
    poly(d, [(11, 23), (7, 28), (12, 28)], "blue")
    return outline(mirror(im))


@sprite
def pod():
    im, d = canvas(28)
    d.ellipse((3, 3, 24, 24), fill=rgba("navy"))
    d.ellipse((5, 5, 22, 22), fill=rgba("sky"))
    rect(d, 9, 9, 18, 18, "white")
    rect(d, 12, 10, 15, 17, "blue")
    rect(d, 10, 12, 17, 15, "blue")
    return outline(im)


@sprite
def clamp():
    im, d = canvas(52)
    rect(d, 6, 14, 25, 37, "crag")
    rect(d, 6, 14, 25, 16, "stone")
    for y in range(18, 36, 5):
        rect(d, 8, y, 10, y + 2, "yellow")
    rect(d, 15, 8, 25, 43, "slate")
    rect(d, 15, 8, 16, 43, "steel")
    d.ellipse((17, 17, 34, 34), fill=rgba("ink"))
    d.ellipse((19, 19, 32, 32), fill=rgba("steel"))
    return outline(mirror(im))


def girder(seed):
    im, d = canvas(48)
    r = random.Random(seed)
    a = r.uniform(.3, 1.1)
    c, s = math.cos(a), math.sin(a)
    at = lambda u, v: (24 + u * c - v * s, 24 + u * s + v * c)
    poly(d, [at(-21, -8), at(21, -8), at(18, 8), at(-19, 8)], "crag")
    poly(d, [at(-21, -8), at(21, -8), at(20, -5), at(-20, -5)], "stone")
    poly(d, [at(-19, 5), at(18, 5), at(18, 8), at(-19, 8)], "slate")
    for u in range(-15, 16, 10):
        d.line([at(u - 5, -5), at(u, 5), at(u + 5, -5)], fill=rgba("rock"), width=2)
    for _ in range(5):
        x, y = at(r.uniform(-19, 19), r.uniform(-7, 7))
        rect(d, round(x), round(y), round(x) + 1, round(y) + 1, "orange")
    return outline(im)


@sprite
def debris_a():
    return girder(3)


@sprite
def debris_b():
    return girder(11)


@sprite
def deck():
    """One tile of the tower's floor. It has to repeat."""
    im, d = canvas(64)
    rect(d, 0, 0, 63, 63, "slate")
    r = random.Random(5)
    for _ in range(26):
        x, y = r.randrange(62), r.randrange(62)
        rect(d, x, y, x + r.randrange(1, 3), y, "ink")
    for k in (0, 32):
        d.line([(k, 0), (k, 63)], fill=rgba("ink"))
        d.line([(0, k), (63, k)], fill=rgba("ink"))
        d.line([(k + 1, 0), (k + 1, 63)], fill=rgba("steel"))
    for x, y in ((4, 4), (28, 4), (4, 28), (28, 28), (36, 36), (60, 36), (36, 60), (60, 60)):
        d.point((x, y), fill=rgba("grey"))
    rect(d, 38, 6, 57, 25, "ink")
    for y in range(8, 25, 4):
        rect(d, 40, y, 55, y + 1, "steel")
    return im


@sprite
def shaft():
    """One tile of the tower's shaft: rails and cable runs, all going up."""
    im, d = canvas(64)
    rect(d, 0, 0, 63, 63, "plum")
    rect(d, 6, 0, 25, 63, "ink")
    for x in (9, 13, 17, 21):                                                   # cables
        rect(d, x, 0, x + 1, 63, "slate")
        rect(d, x, 0, x, 63, "steel" if x in (9, 17) else "crag")
    rect(d, 6, 28, 25, 33, "crag")
    rect(d, 6, 28, 25, 28, "rock")
    rect(d, 38, 0, 41, 63, "slate"), rect(d, 38, 0, 38, 63, "steel")            # a rail
    rect(d, 52, 0, 55, 63, "slate"), rect(d, 52, 0, 52, 63, "steel")
    for y in range(4, 64, 16):
        rect(d, 42, y, 51, y + 2, "slate")
        rect(d, 42, y, 51, y, "crag")
    return im


@sprite
def crown():
    """One tile of the deck at the top of the tower, out in the daylight."""
    im, d = canvas(64)
    rect(d, 0, 0, 63, 63, "rock")
    r = random.Random(9)
    for _ in range(40):
        x, y = r.randrange(61), r.randrange(62)
        rect(d, x, y, x + r.randrange(1, 4), y, r.choice(["stone", "crag"]))
    for k in (0, 32):
        rect(d, k, 0, k, 63, "crag"), rect(d, 0, k, 63, k, "crag")
        rect(d, k + 1, 0, k + 1, 63, "stone"), rect(d, 0, k + 1, 63, k + 1, "stone")
    for x, y in ((5, 5), (27, 5), (5, 27), (27, 27), (37, 37), (59, 37), (37, 59), (59, 59)):
        d.point((x, y), fill=rgba("ink"))
    return im


@sprite
def platform():
    """The Combine's battle platform, seen from above on its clamps."""
    im, d = canvas(384)
    m = 191.5
    ring = lambda r, c: d.ellipse((m - r, m - r, m + r, m + r), fill=rgba(c))
    arm = lambda a, r0, r1, w, c: poly(d, [
        (m + r0 * math.cos(a) - w * math.sin(a), m + r0 * math.sin(a) + w * math.cos(a)),
        (m + r1 * math.cos(a) - w * math.sin(a), m + r1 * math.sin(a) + w * math.cos(a)),
        (m + r1 * math.cos(a) + w * math.sin(a), m + r1 * math.sin(a) - w * math.cos(a)),
        (m + r0 * math.cos(a) + w * math.sin(a), m + r0 * math.sin(a) - w * math.cos(a))], c)
    for i in range(10):
        a = i * math.tau / 10
        arm(a, 60, 186, 13, "ink")
        arm(a, 60, 184, 11, "crag")
        arm(a, 150, 184, 7, "blood" if i % 2 else "wine")
        arm(a, 60, 150, 2, "red")
    ring(150, "ink"), ring(147, "crag"), ring(140, "slate"), ring(124, "ink"), ring(121, "steel")
    for i in range(40):                                                         # missile hatches
        a = i * math.tau / 40
        x, y = m + 131 * math.cos(a), m + 131 * math.sin(a)
        d.ellipse((x - 5, y - 5, x + 5, y + 5), fill=rgba("ink"))
        d.ellipse((x - 3, y - 3, x + 3, y + 3), fill=rgba("red" if i % 4 else "yellow"))
    ring(112, "crag"), ring(106, "slate")
    for i in range(12):                                                         # striker racks
        a = i * math.tau / 12 + .13
        arm(a, 60, 102, 8, "ink")
        arm(a, 64, 99, 5, "orange")
        arm(a, 70, 94, 2, "blood")
    ring(56, "ink"), ring(53, "wine"), ring(44, "blood"), ring(32, "ink"), ring(28, "red"), ring(16, "orange"), ring(7, "yellow")
    return outline(im)


# --- full-screen scenes (640x360) --------------------------------------------

W, H = 640, 360
BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16


def sky(stops):
    """Vertical gradient through palette colours, ordered-dithered."""
    a = np.zeros((H, W, 4), "uint8")
    span = H / (len(stops) - 1)
    for y in range(H):
        i = min(int(y / span), len(stops) - 2)
        t = y / span - i
        for x in range(W):
            a[y, x] = rgba(stops[i + (t > BAYER[y % 4, x % 4])])
    return Image.fromarray(a)


def hills(d, base, amp, seed, colour):
    rng = random.Random(seed)
    ph = [rng.random() * 9 for _ in range(3)]
    pts = [(x, base + amp * (math.sin(x / 97 + ph[0]) + .5 * math.sin(x / 41 + ph[1]) + .2 * math.sin(x / 13 + ph[2])))
           for x in range(0, W + 8, 4)]
    poly(d, pts + [(W, H), (0, H)], colour)


def side_jet(d, x, y, s=1.0, body="ink", canopy="blue"):
    """A jet in profile, nose right, standing on y."""
    p = lambda pts: [(x + a * s, y - b * s) for a, b in pts]
    d.polygon(p([(0, 26), (8, 50), (20, 50), (30, 32), (92, 34), (112, 28), (134, 21), (112, 15), (30, 13), (4, 17)]), fill=rgba(body))
    d.polygon(p([(80, 34), (90, 42), (100, 41), (112, 29)]), fill=rgba(canopy))
    d.polygon(p([(34, 20), (74, 20), (52, 16), (24, 14)]), fill=rgba("slate"))
    for gx in (40, 104):
        d.line(p([(gx, 14), (gx, 4)]), fill=rgba(body), width=max(1, int(2 * s)))
        cx, cy = x + gx * s, y - 4 * s
        d.ellipse((cx - 4 * s, cy - 4 * s, cx + 4 * s, cy + 4 * s), fill=rgba(body))


def scene_title():
    im = sky(["wine", "blood", "red", "orange", "yellow", "sand"])
    d = ImageDraw.Draw(im)
    d.ellipse((408, 156, 512, 260), fill=rgba("sand"))
    d.ellipse((416, 164, 504, 252), fill=rgba("white"))
    hills(d, 262, 14, 1, "blood")
    hills(d, 290, 12, 2, "wine")
    # the river, catching the light
    poly(d, [(452, 300), (474, 300), (560, 360), (420, 360)], "orange")
    poly(d, [(458, 304), (468, 304), (520, 360), (450, 360)], "yellow")
    hills(d, 326, 8, 5, "plum")
    # one jet, banking away, with a trail
    for i in range(210):
        x, y = 300 + i, 214 - i * .5 - (i / 40) ** 2
        if BAYER[int(y) % 4, x % 4] < .2 + i / 300:
            d.line([(x, y), (x, y + 1 + i // 90)], fill=rgba("white"))
    j = kestrel().resize((64, 64), Image.NEAREST).rotate(-52, Image.NEAREST)
    im.alpha_composite(j, (486, 52))
    return im


def scene_dusk():
    im = sky(["ink", "navy", "violet", "red", "orange"])
    d = ImageDraw.Draw(im)
    rng = random.Random(4)
    for _ in range(60):
        d.point((rng.randrange(W), rng.randrange(120)), fill=rgba("ice"))
    hills(d, 250, 10, 7, "wine")
    hills(d, 268, 6, 8, "plum")
    rect(d, 0, 284, W, H, "ink")
    rect(d, 0, 284, W, 285, "wine")
    for x in range(20, W, 70):
        rect(d, x, 300, x + 2, 301, "sky")
    rect(d, 40, 214, 190, 284, "ink")                              # hangar
    d.pieslice((40, 176, 190, 252), 180, 360, fill=rgba("ink"))
    rect(d, 70, 232, 160, 284, "loam")
    rect(d, 84, 242, 146, 284, "soil")
    side_jet(d, 330, 292, 1.5, "ink", "violet")
    rect(d, 566, 258, 573, 291, "ink")                             # Jo, waiting
    d.ellipse((565, 248, 574, 257), fill=rgba("ink"))
    return im


def scene_desk():
    im = Image.new("RGBA", (W, H), rgba("ink"))
    d = ImageDraw.Draw(im)
    a = np.array(im)
    for y in range(80, 300):                                       # torch beam, dithered
        half = 24 + (y - 80) * .62
        for x in range(W):
            e = abs(x - 350) / half
            if e < 1 and BAYER[y % 4, x % 4] > .35 + e * .65:
                a[y, x] = rgba("loam")
    im = Image.fromarray(a)
    d = ImageDraw.Draw(im)
    rect(d, 90, 250, 560, 262, "soil")
    rect(d, 90, 250, 560, 251, "straw")
    rect(d, 90, 263, 560, H, "plum")
    rect(d, 130, 176, 260, 249, "slate")                           # the radio
    rect(d, 130, 176, 260, 178, "steel")
    d.ellipse((142, 190, 182, 230), fill=rgba("ink"))
    d.ellipse((147, 195, 177, 225), outline=rgba("steel"))
    for i in range(3):
        d.ellipse((198 + i * 19, 190, 210 + i * 19, 202), fill=rgba("silver"))
    rect(d, 198, 214, 250, 220, "orange")
    rect(d, 222, 213, 223, 221, "red")
    d.line([(246, 176), (270, 96)], fill=rgba("steel"))
    # Jo, head down over the strip of paper
    poly(d, [(420, 250), (424, 196), (446, 176), (486, 176), (506, 200), (512, 250)], "navy")
    poly(d, [(424, 220), (380, 242), (384, 250), (436, 246)], "blue")
    d.ellipse((430, 134, 474, 182), fill=rgba("soil"))
    d.pieslice((426, 126, 482, 184), 200, 60, fill=rgba("loam"))
    d.ellipse((466, 140, 490, 160), fill=rgba("loam"))
    poly(d, [(318, 240), (388, 236), (392, 246), (322, 250)], "white")
    for i in range(4):
        rect(d, 328 + i * 14, 243 - i * .6, 336 + i * 14, 243 - i * .6, "steel")
    return im


# --- bitmap font --------------------------------------------------------------
# The classic public-domain 5x7 terminal font: five column bytes per glyph,
# lowest bit at the top, for characters 0x20 to 0x7E.

FONT = """
0000000000 00005F0000 0007000700 147F147F14 242A7F2A12 2313086462 3649562050 0000070000
001C224100 0041221C00 14083E0814 08083E0808 0050300000 0808080808 0060600000 2010080402
3E5149453E 00427F4000 4261514946 2141454B31 1814127F10 2745454539 3C4A494930 0171090503
3649494936 064949291E 0036360000 0056360000 0814224100 1414141414 0041221408 0201510906
324979413E 7E1111117E 7F49494936 3E41414122 7F4141221C 7F49494941 7F09090901 3E4149497A
7F0808087F 00417F4100 2040413F01 7F08142241 7F40404040 7F020C027F 7F0408107F 3E4141413E
7F09090906 3E4151215E 7F09192946 4649494931 01017F0101 3F4040403F 1F2040201F 3F4038403F
6314081463 0708700807 6151494543 007F414100 0204081020 0041417F00 0402010204 4040404040
0001020400 2054545478 7F48444438 3844444420 384444487F 3854545418 087E090102 0C5252523E
7F08040478 00447D4000 2040443D00 7F10284400 00417F4000 7C04180478 7C08040478 3844444438
7C14141408 081414187C 7C08040408 4854545420 043F444020 3C4040207C 1C2040201C 3C4030403C
4428102844 0C5050503C 4464544C44 0008364100 00007F0000 0041360800 1008081008
""".split()


def font():
    im, _ = canvas(6 * len(FONT), 8)
    for i, g in enumerate(FONT):
        for x, col in enumerate(bytes.fromhex(g)):
            for y in range(8):
                if col >> y & 1:
                    im.putpixel((i * 6 + x, y), rgba("white"))
    return im


SCENES = {"title": scene_title, "dusk": scene_dusk, "desk": scene_desk}


def main():
    want = set(sys.argv[1:])
    legal = {tuple(v) for v in RGB.values()}
    jobs = [(ROOT / "sprites" / f"{n}.png", n, f) for n, f in SPRITES.items()]
    jobs += [(ROOT / "scenes" / f"{n}.png", n, f) for n, f in SCENES.items()]
    jobs.append((ROOT / "font.png", "font", font))
    jobs.append((ROOT / "maps" / "terrain.png", "terrain", tileset))
    for path, name, fn in jobs:
        if want and name not in want:
            continue
        im = fn()
        used = {p[:3] for _, p in im.getcolors(1 << 20) if p[3]}
        assert used <= legal, f"{name} strays off the palette: {used - legal}"
        path.parent.mkdir(parents=True, exist_ok=True)
        im.save(path, optimize=True)
        print(f"{path.relative_to(ROOT.parent)}  {im.size[0]}x{im.size[1]}")


if __name__ == "__main__":
    main()
