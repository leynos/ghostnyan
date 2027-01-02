"""Continuous lips, rails, structural supports and lighting at isometric seams."""

from math import sin
from random import Random

import numpy as np
from PIL import Image, ImageDraw


def shear(flat):
    """Project one vertical, tile-wide strip between two deck vertices."""
    width = flat.width
    face = Image.new("RGBA", (width, flat.height + width // 2))
    for col in range(width):
        face.paste(flat.crop((col, 0, col + 1, flat.height)), (col, col // 2))
    return face


def parapet(style):
    """Expose a distinct profile on the near edge of each floor cell."""
    height = {"mesh": 124, "stone": 56, "glass": 61}.get(style, 62)
    flat = Image.new("RGBA", (56, height))
    pen = ImageDraw.Draw(flat)
    metal = {"night": "#8c94a9", "brass": "#ffcd77", "mesh": "#878997"}.get(
        style, "#eed897"
    )
    detail = {
        "filigree": _filigree,
        "mesh": _mesh,
        "stone": _stone,
        "glass": _glass,
    }.get(style)
    if detail:
        detail(pen, height)
    for y in [2, height - 4] if style in ("stone", "glass", "mesh") else [2, 26, 47]:
        pen.line((0, y, 56, y), "#0d1018", 6 if y == 2 else 4)
        pen.line((0, y - 1, 56, y - 1), metal, 2 if y == 2 else 1)
    pen.line((3, 2, 3, height), "#17181d", 6)
    pen.line((1, 0, 1, height), metal, 1)
    return shear(flat)


def _filigree(pen, _height):
    """Draw the ornamental uprights and inset rings."""
    for x in (15, 41):
        pen.line((x, 6, x, 59), "#0c1522", 5)
        pen.line((x + 1, 9, x + 1, 59), "#6e8e86", 1)
        for y in (8, 31):
            pen.ellipse((x - 11, y, x + 11, y + 22), outline="#151825", width=5)
            pen.ellipse((x - 10, y, x + 10, y + 20), outline="#708b7d", width=1)
        pen.polygon([(x, 18), (x - 5, 28), (x, 36), (x + 5, 28)], "#534d38", "#be9655")
    pen.line((29, 4, 29, 58), "#112032", 5)
    pen.line((29, 5, 29, 58), "#977b55", 1)


def _mesh(pen, height):
    """Lay the opposing wire diagonals before the top braces."""
    for x in range(-130, 196, 7):
        for side in (-1, 1):
            end = x + side * height
            pen.line((x, 0, end, height), "#151720de", 2)
            pen.line((x, 1, end, height + 1), "#878697b2")
    for y in (7, 16):
        pen.line((0, y, 56, y - 2), "#9899a5")


def _stone(pen, _height):
    """Cut three inset courses into the parapet."""
    pen.rectangle((0, 4, 56, 56), "#454047")
    for i in range(3):
        pen.rectangle(
            (i + 6, 12 + i, 50 - i, 46 - i),
            outline=("#292934", "#877d70", "#302f38")[i],
        )
    pen.polygon([(28, 18), (45, 29), (28, 40), (11, 29)], "#716964", "#b09c7c")
    pen.line((0, 6, 56, 6), "#958678", 2)


def _glass(pen, height):
    """Leave the pane translucent for depth-aware compositing."""
    pen.rectangle((0, 3, 55, height - 4), "#77abc142")
    pen.polygon([(30, 4), (42, 4), (12, 55), (0, 55)], "#bee8ff34")

def _parapet_post(style: str) -> Image.Image:
    """Move the panel's own upright to its far projected vertex."""
    panel = parapet(style)
    post = Image.new("RGBA", panel.size)
    post.paste(panel.crop((0, 0, 7, panel.height - 25)), (49, 25))
    return post


def lip(style):
    """Give the deck a load-bearing beam or a cantilevered slab."""
    concrete = style in ("plinth", "white")
    light = {
        "plinth": "#918779",
        "white": "#e1ddcd",
        "girder": "#666c78",
        "signal": "#ecb952",
    }[style]
    size = 30 if concrete else 21
    image = Image.new("RGBA", (56, size), "#171a25")
    p = ImageDraw.Draw(image)
    p.rectangle((0, 2, 54, size - 5), "#48464b" if concrete else "#303542")
    p.line((0, 0, 56, 0), light, 3)
    p.line((0, size - 5, 56, size - 5), light)
    for x in range(4, 56, 16):
        if style == "signal":
            p.polygon([(x, 3), (x + 8, 3), (x, 14), (x - 8, 14)], "#c78d38")
        else:
            p.ellipse((x, 6, x + 2, 8), fill="#181b22", outline="#746e6a")
    return shear(image)


def pillar(kind):
    """Build a one-storey support with a cap and a weight-bearing foot."""
    width = 34 if kind == "iron" else 52
    tall = 193
    image = Image.new("RGBA", (width + 12, tall + 24))
    if kind == "caststone":
        return _cast_stone(image)
    if kind == "alabaster":
        return _alabaster(image)
    p = ImageDraw.Draw(image)
    tones = {
        "tile": ["#313745", "#537c91", "#294966", "#122536"],
        "iron": ["#3e4550", "#939caa", "#383a46", "#171a24"],
        "concrete": ["#454555", "#81818b", "#555764", "#343440"],
    }[kind]
    _pillar_body(p, (width, tall), tones, kind)
    return _shade_pillar(image, kind, width, tall)


def _pillar_body(p, size, tones, kind):
    """Build the coloured shaft and its collars before shading."""
    width, tall = size
    p.rectangle((6, 10, width + 6, tall + 10), tones[0], "#171622")
    for x, colour in [(11, tones[1]), (16, tones[2]), (width * 2 // 3, tones[3])]:
        p.rectangle((x, 10, width + 5, tall + 10), colour)
    if kind in ("tile", "concrete"):
        _pillar_mortar(p, size, kind)
    for y in (8, 28, tall - 12, tall + 8):
        stone = "#8d8479" if kind == "concrete" else "#cd9045"
        p.rectangle((2, y - 7, width + 10, y + 6), "#28262d", "#181824")
        p.line((3, y - 5, width + 9, y - 5), stone, 3)
        p.line((4, y + 2, width + 8, y + 2), "#695f55", 2)
    if kind == "iron":
        _iron_flutes(p, width, tall)


def _pillar_mortar(p, size, kind):
    """Space horizontal joints to match the support material."""
    width, tall = size
    for y in range(12, tall, 13 if kind == "tile" else 58):
        p.line((6, y, width + 6, y), "#212737a5")


def _stone_course(p, y, size, colours):
    """Project a square stone course with a lit left face and shaded return."""
    radius, height = size
    top, left, right = colours
    depth = radius // 2
    a, b, c, d = (32, y - depth), (32 + radius, y), (32, y + depth), (32 - radius, y)
    bottom = (32, c[1] + height)
    outline = "#211f29"
    p.polygon((d, c, bottom, (d[0], y + height)), left, outline)
    p.polygon((c, b, (b[0], y + height), bottom), right, outline)
    p.polygon((a, b, c, d), top, outline)
    p.line(((d[0] + 2, y), (32, c[1] - 1), (b[0] - 2, y)), "#f7e4bc")


def _alabaster(image):
    """Set a fluted shaft between stepped stone and bronze courses."""
    p = ImageDraw.Draw(image)
    stone = ("#e4d5b8", "#bcb19e", "#766c68")
    bronze = ("#b9905f", "#765236", "#412f31")
    _stone_course(p, 193, (30, 8), bronze)
    _stone_course(p, 183, (28, 10), stone)
    _stone_course(p, 178, (24, 6), bronze)
    _stone_course(p, 23, (20, 156), stone)
    for side, shade, light in ((-1, "#766656", "#f6ebce"), (1, "#493f41", "#ab9782")):
        for offset in (4, 9, 14, 18):
            x = 32 + side * offset
            y = 38 - offset // 2
            p.line((x, y, x, y + 142), shade, 2)
            p.line((x + 2, y + 1, x + 2, y + 141), light)
    _stone_course(p, 23, (24, 6), bronze)
    _stone_course(p, 18, (28, 6), stone)
    _stone_course(p, 15, (30, 5), bronze)
    _stone_course(p, 13, (22, 2), stone)
    return _shade_pillar(image, "alabaster", 52, 193)


def _iron_flutes(p, width, tall):
    """Rivet both visible edges of an iron support."""
    for x in (8, width):
        _iron_flute(p, x, tall)


def _iron_flute(p, x, tall):
    """Rivet one edge of the cast iron column."""
    p.line((x, 36, x, tall - 21), "#687385", 3)
    for y in range(40, tall - 21, 21):
        p.ellipse((x - 2, y - 1, x + 2, y + 3), "#101423", "#95928b")


def _shade_pillar(image, kind, width, tall):
    """Apply the seeded value field after all support details are drawn."""
    ink = np.array(image)
    v, u = np.indices(ink.shape[:2])
    rng = np.random.default_rng(width)
    texture = rng.normal(size=v.shape) * 6 + rng.normal(size=(1, image.width)) * 5
    factor = 0.62 + 0.29 * np.sin((v + 8) / tall * np.pi) - 0.21 * (u / image.width)
    if kind != "alabaster":
        factor += 0.13
    rgb = ink[:, :, :3] * factor[..., None] + texture[..., None]
    ink[:, :, :3] = np.clip(rgb, 0, 255)
    return Image.fromarray(ink)


def shadow(size):
    """Feather a contact patch without darkening the walker's silhouette."""
    w = (106, 210, 340, 485, 660)[size - 1]
    v, u = np.indices((w // 2, w))
    blur = (u / w - 0.5) ** 2 * 4 + (2 * v / w - 0.5) ** 2 * 4
    s = np.zeros((*v.shape, 4), dtype=np.uint8)
    s[:, :, :3] = (4, 5, 12)
    s[:, :, 3] = (np.maximum(0, 1 - blur) ** 0.7 * 197).astype(np.uint8)
    return Image.fromarray(s)


def reflection(colour):
    """Scatter light across a wet patch using sparse, horizontal highlights."""
    rng = Random(132)
    image = Image.new("RGBA", (216, 280))
    p = ImageDraw.Draw(image)
    for i in range(88, 0, -1):
        opacity = int(2 + (88 - i) * 0.44)
        p.ellipse((108 - i, 123 - i, 108 + i, 123 + i * 1.55), (*colour, opacity))
    for _ in range(750):
        y = rng.randrange(-83, 137)
        f = (137 - y) / 240
        x = 108 + int(rng.gauss(0, 6 + (1 - f) * 26) + 8 * sin(y * 0.54))
        a = int(rng.uniform(6, 190) * f)
        p.line((x - 3, y + 124, x + rng.randrange(2, 18), y + 124), (*colour, a))
    return image


def build(output):
    """Export the modular trim and decals, e.g. r.mesh.png for one fence bay."""
    for style in ("night", "stone", "glass", "brass", "mesh", "filigree"):
        parapet(style).save(output / f"r.{style}.png")
        _parapet_post(style).save(output / f"r.{style}-post.png")
    for style in ("white", "plinth", "girder", "signal"):
        lip(style).save(output / f"e.{style}.png")
    for style in ("tile", "iron", "concrete", "alabaster", "caststone"):
        pillar(style).save(output / f"p.{style}.png")
    for size in range(1, 6):
        shadow(size).save(output / f"d.shadow{size}.png")
    for key, colour in [
        ("warm", (255, 176, 94)),
        ("neon", (219, 93, 255)),
        ("ice", (147, 210, 255)),
        ("cinder", (255, 82, 28)),
    ]:
        reflection(colour).save(output / f"d.{key}.png")


def _cast_stone(image):
    """Cast a ribbed pier with ties recessed into both shuttered faces."""
    p = ImageDraw.Draw(image)
    concrete = ("#b7b4aa", "#858692", "#52566b")
    collar = ("#96836c", "#625a53", "#393744")
    _stone_course(p, 192, (30, 8), collar)
    _stone_course(p, 185, (26, 8), concrete)
    _stone_course(p, 20, (22, 166), concrete)
    for face in (-1, 1):
        for dx in (3, 17):
            x = 32 + dx * face
            y = 31 - dx // 2
            p.line((x, y, x, y + 163), "#353647")
            p.line((x - 1, y, x - 1, y + 163), "#9d9da2")
        for y in range(43, 190, 44):
            x = 32 + 10 * face
            p.ellipse((x - 2, y, x + 2, y + 4), "#363442", "#929095")
    _stone_course(p, 19, (26, 6), collar)
    _stone_course(p, 15, (30, 5), concrete)
    return _shade_pillar(image, "caststone", 52, 193)
