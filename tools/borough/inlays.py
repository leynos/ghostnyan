"""Perspective-correct markings for pools, roads, tram beds and playing fields."""

from itertools import product
from math import cos, pi, sin
from random import Random

import numpy as np
from PIL import Image, ImageDraw

from . import track


class Inlay:
    """A deck marking measured in world units, e.g. Inlay(3) spans three tiles."""

    def __init__(self, side=1):
        self.image = Image.new("RGBA", (side * 112, side * 56))
        self.pen = ImageDraw.Draw(self.image)

    def point(self, x, y):
        """Project local displacements, e.g. point(0,0) is the image centre."""
        u = self.image.width / 2 + 56 * (x - y)
        v = self.image.height / 2 + 28 * (x + y)
        return (round(u), round(v))

    def poly(self, colour, *points):
        """Add a stripe or stone, e.g. poly('white', (-1,0), (1,0), (0,1))."""
        self.pen.polygon([self.point(x, y) for x, y in points], colour)

    def line(self, colour, pixels, *points):
        """Draw a stroke on the ground, e.g. line('red', 3, (0,0), (1,1))."""
        self.pen.line([self.point(x, y) for x, y in points], colour, pixels)

    def circle(self, radius, colour, pixels):
        """Project a roundel, e.g. circle(1, 'white', 2)."""
        self.line(
            colour,
            pixels,
            *[
                (cos(i * pi / 128) * radius, sin(i * pi / 128) * radius)
                for i in range(257)
            ],
        )


def rails():
    """Run continuous bright steel rails across a gravel bed and timber ties."""
    art = Inlay(3)
    for i in (-0.375, -0.125, 0.125, 0.375):
        art.line("#16151c", 9, (-0.94, i), (0.94, i))
        art.line("#5c4b43", 5, (-0.93, i), (0.93, i))
        art.line("#947661", 1, (-0.93, i - 0.04), (0.93, i - 0.04))
    for x in (-0.63, 0.63):
        for i in (-0.375, 0.125):
            art.line("#242029", 7, (x - 0.12, i), (x + 0.12, i))
        for dx, c, w in [
            (0, "#0f1017", 10),
            (-0.015, "#74503d", 7),
            (-0.034, "#b7aea6", 4),
            (-0.06, "#eae2d8", 1),
        ]:
            art.line(c, w, (x + dx, -0.5), (x + dx, 0.5))
    return art.image


def runway(offset):
    """Cast one flush crane track with tie plates below the bogie contact line."""
    art = Inlay(2)
    for u in (-0.325, 0.175):
        art.line("#1c1921", 14, (u, offset - 0.29), (u, offset + 0.29))
        art.line("#58473c", 9, (u, offset - 0.28), (u, offset + 0.28))
        for end in (-0.22, 0.22):
            art.line("#b68758", 3, (u, offset + end), (u + 0.03, offset + end))
    for dy, c, w in [
        (0, "#101320", 14),
        (-0.016, "#524953", 9),
        (-0.032, "#9f8d77", 4),
        (-0.073, "#efe3d3", 1),
    ]:
        art.line(c, w, (-0.5, offset + dy), (0.5, offset + dy))
    return art.image


def crossing():
    """Set timber planks flush with the rails, leaving flangeways exposed."""
    art = Inlay(3)
    for a, b in [(-1.42, -0.73), (-0.54, 0.54), (0.73, 1.42)]:
        for i in range(4):
            y = i * 0.25 - 0.5
            art.poly("#24222be2", (a, y), (b, y), (b, y + 0.25), (a, y + 0.25))
            art.poly(
                "#725b49" if i % 2 else "#695046",
                (a, y),
                (b, y),
                (b, y + 0.22),
                (a, y + 0.22),
            )
            art.line("#8d7e68", 1, (a, y), (b, y))
            art.line("#473e3f", 1, (a + 0.07, y + 0.13), (b - 0.08, y + 0.15))
            for x in (a + 0.08, b - 0.08):
                art.line("#1e2130", 3, (x, y + 0.06), (x, y + 0.12))
    return art.image


def lines(output):
    """Generate individual paint marks with independent starts and ends."""
    for name, width, pigment in [
        ("lane", 0.093, "#0b1622e1"),
        ("stripe", 0.045, "#deaf4abf"),
        ("redline", 0.15, "#9a272edd"),
        ("white", 0.048, "#e7e6e3ce"),
        ("dash", 0.055, "#ffffeed4"),
    ]:
        art = Inlay()
        v = 0.25 if name == "dash" else 0.5
        art.poly(pigment, (-width, -v), (width, -v), (width, v), (-width, v))
        art.image.save(output / f"d.{name}.png")
    art = Inlay(3)
    art.line("#0c1622ed", 7, (-0.74, 0), (0.74, 0))
    art.image.save(output / "d.tee.png")
    rails().save(output / "d.rail.png")
    art = Inlay()
    art.poly("#171e27", (-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5))
    art.poly("#868178", (-0.43, -0.43), (0.43, -0.43), (0.43, 0.43), (-0.43, 0.43))
    art.line("#ebd9c9", 2, (-0.43, 0.43), (-0.43, -0.43), (0.43, -0.43))
    art.image.save(output / "d.stone.png")
    art = Inlay(3)
    for y in (-0.45, 0.45):
        art.line("#d29636", 3, (-0.5, y), (0.5, y))
    for i in range(4):
        x = i / 4 - 0.48
        art.line("#fcbe5aa8", 6, (x, -0.39), (x + 0.37, 0.39))
    art.image.save(output / "d.hatch.png")


def crests(output):
    """Paint the mall mosaic, bronze bell socket and chopper landing zone."""
    art = Inlay(9)
    for r, colour, w in [(2.8, "#f0c753", 8), (2.58, "#fdefcc", 4)]:
        art.circle(r, colour, w)
    for x in (-0.89, 0.89):
        art.line("#e5e0d9", 21, (x, -1.72), (x, 1.72))
    art.line("#e5e0d9", 19, (-0.9, 0), (0.9, 0))
    art.image.save(output / "d.pad.png")
    for size, name in [(4.5, "mosaic"), (2.5, "bronze")]:
        art = Inlay(13 if size > 3 else 9)
        for i in range(64):
            angle = i * pi / 32
            outer = size if i % 4 == 0 else size * 0.75
            art.poly(
                "#b18446c3" if i % 2 else "#2b1d2aae",
                (0, 0),
                (outer * cos(angle), outer * sin(angle)),
                (size * 0.63 * cos(angle + 0.11), size * 0.63 * sin(angle + 0.11)),
            )
        for r, w, c in [
            (1, 6, "#887155"),
            (0.97, 2, "#ecc97d"),
            (0.93, 4, "#442c26"),
            (0.6, 4, "#d6bb78"),
        ]:
            art.circle(size * r, c, w)
        art.image.save(output / f"d.{name}.png")


def running_track(source, output):
    """Draw a single unbroken bend over a material-matched curved kerb."""
    art = Inlay(26)
    track.markings(art)
    art.image.save(output / "d.track.png")
    track.finish(source, output)


def bowl(source, output):
    """Sample a nine-cell skate surface into nine separately registered modules."""
    texture = Image.open(source / "bowl.png").convert("RGBA")
    # The top vertices stop above the front fascia. Only the walking surface
    # belongs in this atlas. Outer alpha feathers the joint to exposed concrete.
    uv = np.asarray(
        texture.crop((0, 2, 672, 341)).resize((1008, 504), Image.Resampling.LANCZOS)
    )
    y, x = np.indices((504, 1008))
    radius = abs(x - 503.5) / 504 + abs(y - 251.5) / 252
    rgb = uv[:, :, :3] * [0.79, 0.83, 0.97]
    face = np.dstack((rgb, uv[:, :, 3] * np.clip((1 - radius) * 10, 0, 1))).astype(
        np.uint8
    )
    rain = Image.fromarray(face)
    rng = Random(221)
    pen = ImageDraw.Draw(rain)
    for u, v in [
        (416, 268),
        (477, 245),
        (448, 290),
        (540, 358),
        (545, 150),
        (563, 142),
    ]:
        for _ in range(84):
            i, j = int(rng.gauss(u, 15)), int(rng.gauss(v, 17))
            pen.line(
                (i, j, i + rng.randrange(1, 16), j),
                rng.choice(("#392343", "#8c5491", "#be8bb5", "#3e435d")),
            )
    v, u = np.indices((168, 336))
    mask = abs(u - 167.5) / 168 + abs(v - 83.5) / 84 < 1
    for col, row in product(range(3), repeat=2):
        _bowl_tile(rain, mask, output, (col, row))


def _bowl_tile(rain, mask, output, position):
    """Mask and save one registered square of the skate bowl."""
    col, row = position
    u = 336 + (col - row) * 168
    v = 168 + (col + row - 2) * 84
    tile = np.array(rain.crop((u, v, u + 336, v + 168)))
    tile[~mask] = 0
    Image.fromarray(tile).save(output / f"d.bowl{col}{row}.png")


def whitecaps(output):
    """Break the water surface below an elevated bridge with bright foam."""
    rng = Random(5043)
    art = Inlay(5)
    for i in range(1500):
        x, y = rng.uniform(-1.2, 1.2), rng.uniform(-1.4, 1.4)
        knot = abs(sin(3 * x + 4 * y) + sin(2 * x - 4 * y) + 0.6 * sin(12 * y + x))
        opacity = int((0.8 + 0.2 * rng.random()) * max(0, knot - 0.54) * 82)
        u, v = art.point(x, y)
        art.pen.line(
            (u, v, u + rng.randrange(3, 29), v),
            (155, 203, 235, opacity),
            rng.randrange(1, 4),
        )
    art.image.save(output / "d.wake.png")


def build(source, output):
    """Register inlays, e.g. d.rail across consecutive Y cells."""
    lines(output)
    runway(0.31).save(output / "d.dockside.png")
    runway(-0.07).save(output / "d.landside.png")
    whitecaps(output)
    crossing().save(output / "d.crossing.png")
    crests(output)
    running_track(source, output)
    bowl(source, output)
