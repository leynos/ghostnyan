"""Anchor the railway turnout, goals, trough and hanging exhibits in projection."""

from math import hypot, pi, sin
from random import Random

from PIL import Image, ImageDraw

from .inlays import Inlay
from .surfaces import facade, span


def turnout():
    """Join sidings five rails apart with an S curve through nine sleepers' bays."""
    art = Inlay(17)

    def position(t, offset):
        x, y = -2 + 5 * t * t * (3 - 2 * t), 9 * t - 4.5
        slope = 30 * t * (1 - t)
        normal = offset / hypot(9, slope)
        return (x + 9 * normal, y - slope * normal)

    for i in range(1, 36):
        t = i / 36
        _turnout_sleeper(art, position, t)
    for offset in (-0.63, 0.63):
        _turnout_rail(art, position, offset)
    return art.image


def _turnout_sleeper(art, position, t):
    """Draw one sleeper across the turnout centerline."""
    for colour, width in [("#181622", 10), ("#664d3d", 6), ("#936b50", 1)]:
        art.line(colour, width, position(t, -0.95), position(t, 0.95))


def _turnout_rail(art, position, offset):
    """Trace the layered rail line along one turnout side."""
    for k, colour, width in [
        (0, "#141722", 9),
        (0.01, "#826e58", 6),
        (0.035, "#a09480", 4),
        (0.05, "#deecf2", 1),
    ]:
        art.line(colour, width, *[position(i / 128, offset + k) for i in range(129)])


def net(side):
    """Build the back net away from midfield at either end of the stadium."""
    result = Image.new("RGBA", (434, 364))
    pen = ImageDraw.Draw(result)

    def point(cross, back, up):
        return (
            round(217 + 56 * (side * back - cross)),
            round(257 + 28 * (side * back + cross) - up),
        )

    def line(a, b, colour, width=1):
        pen.line([point(*a), point(*b)], colour, width)

    twine = "#a3b9b6a0"
    for step in range(37):
        y = step / 8 - 2.25
        line((y, 0, 137), (y, 0.62, 134), twine)
        line((y, 0.62, 134), (y, 1.28, 0), twine)
    for height in range(0, 138, 8):
        v = 1.28 - height * 0.0049
        line((-2.25, v, height), (2.25, v, height), twine)
        _net_crossbar(line, height, v, twine)
    for end in (-2.25, 2.25):
        _net_terminal(line, end, twine)
    for colour, width in [("#151e28", 10), ("#cbc0ac", 7), ("#fffae8", 3)]:
        line((-2.25, 0, 137), (2.25, 0, 137), colour, width)
    return result


def _net_crossbar(line, height, v, twine):
    """Tie the horizontal net line to both upright edges."""
    for end in (-2.25, 2.25):
        line((end, 0, height), (end, v, height), twine)


def _net_terminal(line, end, twine):
    """Weave and frame one end of the stadium net."""
    for step in range(1, 9):
        line((end, step * 0.16, 0), (end, step * 0.077, 134), twine)
    for colour, width in [("#1e2530", 9), ("#b7b19c", 6), ("#fffad9", 2)]:
        line((end, 0, 137), (end, 0, 0), colour, width)
        line((end, 0, 0), (end, 1.28, 0), colour, width)
        line((end, 0, 137), (end, 0.62, 134), colour, width)


def suspension():
    """Span the suspension cables 125 pixels left and 165 right of the fossil."""
    image = Image.new("RGBA", (840, 106))
    pen = ImageDraw.Draw(image)
    for x in range(0, 840, 42):
        for width, c in [(9, "#15191d"), (4, "#746737"), (1, "#cc9756")]:
            pen.line((x, 8, x + 21, 48, x + 42, 8), c, width)
    for h in (7, 48):
        pen.rectangle((0, h - 6, 840, h + 5), "#17121a", "#604023", 2)
        pen.line((0, h - 1, 840, h - 1), "#e6a647", 3)
    for x in [295, 585]:
        pen.rectangle((x - 7, 43, x + 6, 61), "#57505a", "#a49568", 1)
        pen.line((x, 59, x, 105), "#181924", 7)
        pen.line((x, 59, x, 105), "#827c9a", 2)
    return image


def arch(source):
    """A dark, recessed grated outlet with a curved brick voussoir ring."""
    base = span(source / "spillbrick.png", 192, 192)
    pen = ImageDraw.Draw(base)
    for offset, c in [
        (0, "#171419"),
        (4, "#705448"),
        (6, "#373337"),
        (17, "#b48f69"),
        (19, "#231d20"),
        (25, "#0b0e17"),
    ]:
        pen.rounded_rectangle(
            (15 + offset, 9 + offset, 177 - offset, 238), radius=80 - offset, fill=c
        )
    for x in range(46, 150, 11):
        y = 108 - round(max(0, 55**2 - (x - 96) ** 2) ** 0.5)
        pen.line((x, y, x, 191), "#382f31", 6)
        pen.line((x, y, x, 191), "#645049", 1)
    for col in [11, 181]:
        pen.rectangle((col - 5, 72, col + 5, 98), "#2b1818", "#665445", 1)
        pen.rectangle((col - 3, 76, col + 3, 95), "#ffc871")
    return facade(base)


def stream(phase):
    """Simulate separate plumes, falling wisps and foam breaking up at impact."""
    image = Image.new("RGBA", (320, 320))
    pen = ImageDraw.Draw(image)
    rng = Random(230)
    for _ in range(950):
        depth = rng.random()
        cross = 52 * rng.uniform(-1, 1)
        t = (rng.random() + phase / 16) % 1
        x = 230 + cross + depth * 18 - 71 * t
        y = 138 + cross * 0.48 + depth * 12 + (100 + rng.uniform(-22, 20)) * t * t
        colour = rng.choice(
            ("#4c778bb2", "#a6d6edc3", "#d3efffba", "#9cc3d6e5", "#ffffffeb")
        )
        length = min(1.02 - t, rng.uniform(0.035, 0.14))
        pen.line(
            (x, y, x - 71 * length, y + 210 * t * length),
            colour,
            round((depth + 1.2) * 2),
        )
    foam = Image.new("RGBA", image.size)
    pen = ImageDraw.Draw(foam)
    for _ in range(1024):
        angle = rng.random() * 2 * pi
        radius = (rng.random() + phase / 16) % 1
        x = 158 + 112 * radius * sin(angle)
        y = 237 + 32 * radius * sin(angle + pi / 2) + 0.34 * (x - 158)
        a = round(252 * (1 - radius**2))
        pen.line(
            (x, y, x + rng.uniform(2, 17), y),
            rng.choice([(161, 205, 231, a), (236, 247, 255, a)]),
            rng.randrange(1, 5),
        )
    image.alpha_composite(foam)
    mist = Image.new("RGBA", image.size)
    spray = ImageDraw.Draw(mist)
    for _ in range(470):
        dx = rng.uniform(-57, 57)
        t = (rng.random() + phase / 16) % 1
        dy = t * (t - 1) * rng.uniform(32, 135)
        x = 158 + dx - rng.uniform(8, 58) * t
        y = 242 + dx * 0.46 + 16 * t + dy + rng.gauss(0, 7)
        spray.line((x, y, x + 2, y - 1), (202, 234, 255, rng.randint(65, 255)), 2)
    return Image.alpha_composite(image, mist)


def build(source, output):
    """Bake fixtures as pieces, e.g. sixteen consecutive frames for p.torrent."""
    turnout().save(output / "d.points.png")
    for sign, name in [(-1, "home"), (1, "away")]:
        net(sign).save(output / f"p.{name}.png")
    suspension().save(output / "p.suspension.png")
    arch(source).save(output / "w.sluice.png")
    sheet = Image.new("RGBA", (16 * 320, 320))
    for frame in range(16):
        sheet.paste(stream(frame), (frame * 320, 0))
    sheet.save(output / "p.torrent.png")
