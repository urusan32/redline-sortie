#!/usr/bin/env python3
"""Draws the artwork Steam shows for the game, from the game's own sprites.

    python3 tools/gen_steam.py

Writes to steam/. Each picture is drawn small and scaled up by a whole number,
like the game itself, so the pixels stay square. README.md says where each goes.
"""
import math
import random
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

sys.path.insert(0, str(Path(__file__).parent))
from gen_art import BAYER, outline, poly  # noqa: E402
from palette import RGB, rgba  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "steam"
FONT = Image.open(ROOT / "assets" / "font.png").convert("RGBA")


def sky(w, h, stops):
    """Vertical gradient through palette colours, ordered-dithered."""
    y, x = np.mgrid[:h, :w]
    at = y / h * (len(stops) - 1)
    i = at.astype(int)
    pick = i + (at - i > BAYER[y % 4, x % 4])
    return Image.fromarray(np.array([rgba(s) for s in stops], "uint8")[pick])


def hills(d, w, h, base, amp, seed, colour):
    ph = [random.Random(seed * 10 + i).random() * 9 for i in range(3)]
    ridge = [(x, base + amp * (math.sin(x / 97 + ph[0]) + .5 * math.sin(x / 41 + ph[1]) + .2 * math.sin(x / 13 + ph[2])))
             for x in range(0, w + 8, 4)]
    poly(d, ridge + [(w, h), (0, h)], colour)


def double(im):
    """Scale2x: twice the size, with diagonals smoothed and no new colours."""
    a = np.array(im)
    p = np.pad(a, ((1, 1), (1, 1), (0, 0)))
    up, down, left, right = p[:-2, 1:-1], p[2:, 1:-1], p[1:-1, :-2], p[1:-1, 2:]
    same = lambda m, n: (m == n).all(-1)
    edge = ~same(up, down) & ~same(left, right)
    out = a.repeat(2, 0).repeat(2, 1)
    for oy, v in ((0, up), (1, down)):
        for ox, s in ((0, left), (1, right)):
            out[oy::2, ox::2][edge & same(v, s)] = v[edge & same(v, s)]
    return Image.fromarray(out)


def plane(im, name, x, y, heading, doublings):
    """A sprite centred on x, y; heading 0 is east and 90 is up."""
    s = Image.open(ROOT / "assets" / "sprites" / f"{name}.png").convert("RGBA")
    for _ in range(doublings):
        s = double(s)
    s = s.rotate(heading - 90, Image.NEAREST, expand=True)
    im.alpha_composite(s, (round(x - s.width / 2), round(y - s.height / 2)))


def trail(im, x, y, heading, length, width, colours, bend=0.0):
    """Dithered smoke behind a plane: solid at x, y and thinning out."""
    px = im.load()
    for i in range(length):
        t = i / length
        a = math.radians(heading + bend * t)
        cx, cy = x - math.cos(a) * i, y + math.sin(a) * i
        r = width * (1 - t * .6)
        for qy in range(int(cy - r), int(cy + r) + 1):
            for qx in range(int(cx - r), int(cx + r) + 1):
                if 0 <= qx < im.width and 0 <= qy < im.height and math.hypot(qx - cx, qy - cy) <= r \
                        and BAYER[qy % 4, qx % 4] >= t:
                    px[qx, qy] = rgba(colours[min(int(t * len(colours)), len(colours) - 1)])


def blast(im, x, y, r, seed):
    rng = random.Random(seed)
    d = ImageDraw.Draw(im)
    puffs = [(rng.random() * math.tau, rng.uniform(.3, .8), rng.uniform(.35, .6)) for _ in range(11)]
    for colour, size in (("ink", 1.12), ("blood", 1), ("orange", .8), ("yellow", .55), ("white", .3)):
        for a, off, s in puffs:
            cx, cy, q = x + math.cos(a) * off * r * size, y + math.sin(a) * off * r * size, r * s * size
            d.ellipse((cx - q, cy - q, cx + q, cy + q), fill=rgba(colour))
    for _ in range(16):
        a, q = rng.random() * math.tau, r * rng.uniform(1.2, 1.8)
        px, py = x + math.cos(a) * q, y + math.sin(a) * q
        d.rectangle((px, py, px + 1, py + 1), fill=rgba(rng.choice(["yellow", "orange", "white"])))


def word(text, scale, colour):
    im = Image.new("RGBA", (len(text) * 6 - 1, 7))
    for i, c in enumerate(text):
        g = (ord(c) - 32) * 6
        im.paste(FONT.crop((g, 0, g + 5, 7)), (i * 6, 0))
    a = np.array(im.resize((im.width * scale, 7 * scale), Image.NEAREST))
    a[a[..., 3] > 0] = rgba(colour)
    return Image.fromarray(a)


def logo(scale):
    """The title as the menu has it, over the red line it is named for."""
    top, low = word("REDLINE", scale, "white"), word("SORTIE", scale, "yellow")
    pad = 2 + scale // 2
    im = Image.new("RGBA", (top.width + pad * 2, scale * 18 + pad * 2))
    im.alpha_composite(top, (pad, pad))
    im.alpha_composite(low, (pad, pad + scale * 9))
    y = pad + scale * 17
    ImageDraw.Draw(im).rectangle((pad, y, pad + top.width - 1, y + scale - 1), fill=rgba("red"))
    face = outline(outline(im))
    shade = np.array(face)
    shade[shade[..., 3] > 0] = rgba("ink")
    out = Image.new("RGBA", im.size)
    drop = scale // 2
    out.alpha_composite(Image.fromarray(shade).crop((0, 0, im.width - drop, im.height - drop)), (drop, drop))
    out.alpha_composite(face)
    return out


def valley(w, h, horizon, sun, r):
    im = sky(w, horizon + 16, ["wine", "blood", "red", "orange", "yellow", "sand"])
    full = Image.new("RGBA", (w, h), rgba("plum"))
    full.paste(im)
    d = ImageDraw.Draw(full)
    x, y = sun
    d.ellipse((x - r * 1.18, y - r * 1.18, x + r * 1.18, y + r * 1.18), fill=rgba("sand"))
    d.ellipse((x - r, y - r, x + r, y + r), fill=rgba("white"))
    hills(d, w, h, horizon, 10, 1, "blood")
    hills(d, w, h, horizon + 22, 9, 2, "wine")
    hills(d, w, h, horizon + 46, 6, 5, "plum")
    return full


SMOKE = ["white", "silver", "sand"]
FIRE = ["yellow", "orange", "blood"]


def capsule():
    """Portrait, 600x900: the library grid."""
    im = valley(200, 300, 236, (58, 178), 34)
    trail(im, 100, 116, 52, 190, 4, SMOKE, -18)
    plane(im, "kestrel", 126, 82, 52, 2)
    trail(im, 46, 188, 60, 60, 2, FIRE)
    plane(im, "dart", 50, 180, 60, 1)
    blast(im, 158, 182, 17, 3)
    t = logo(4)
    im.alpha_composite(t, ((200 - t.width) // 2, 216))
    return im, 3


def wide():
    """Landscape, 920x430: recent games."""
    im = valley(460, 215, 172, (300, 142), 32)
    trail(im, 352, 80, 28, 250, 4, SMOKE, -22)
    plane(im, "kestrel", 380, 64, 28, 2)
    trail(im, 290, 150, 32, 60, 2, FIRE)
    plane(im, "dart", 298, 144, 32, 1)
    blast(im, 410, 148, 15, 3)
    im.alpha_composite(logo(5), (16, 14))
    return im, 2


def hero():
    """Banner, 3840x1240, behind the logo on the game's page. No text: Steam
    lays the logo over the lower left, and crops the sides on small screens."""
    im = valley(960, 310, 236, (590, 196), 50)
    trail(im, 620, 116, 24, 420, 5, SMOKE, -20)
    plane(im, "kestrel", 654, 98, 24, 2)
    for x, y, a in ((566, 190, 34), (618, 214, 28)):
        trail(im, x - 6, y + 5, a, 80, 2, FIRE)
        plane(im, "dart", x, y, a, 1)
    trail(im, 760, 176, -24, 110, 2, SMOKE, 40)
    blast(im, 780, 184, 20, 3)
    return im, 4


def title():
    """Transparent, for laying over the banner."""
    return logo(8), 4


def icon():
    im = sky(64, 64, ["blood", "red", "orange", "yellow"])
    ImageDraw.Draw(im).ellipse((-14, 34, 34, 82), fill=rgba("white"))
    plane(im, "kestrel", 32, 32, 45, 1)
    return im, 4


def main():
    OUT.mkdir(exist_ok=True)
    legal = set(RGB.values())
    for fn in (capsule, wide, hero, title, icon):
        im, scale = fn()
        used = {p[:3] for _, p in im.getcolors(1 << 20) if p[3]}
        assert used <= legal, f"{fn.__name__} strays off the palette: {used - legal}"
        name = {"title": "logo"}.get(fn.__name__, fn.__name__)
        im = im.resize((im.width * scale, im.height * scale), Image.NEAREST)
        im.save(OUT / f"{name}.png", optimize=True)
        print(f"steam/{name}.png  {im.width}x{im.height}")


if __name__ == "__main__":
    main()
