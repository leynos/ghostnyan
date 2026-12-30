"""Join pipes, transfer belts and lamp columns on a square lattice."""

from itertools import combinations
from math import hypot

from PIL import Image, ImageDraw

from .services import DELTAS


def project(x, y, h):
    """Register a local support at (80,160), e.g. project(0,0,120) is its lamp."""
    return round(80 + 56 * (x - y)), round(160 + 28 * (x + y) - h)


def curve(pair):
    """Trace a quadratic bend and its perpendicular in the ground plane."""
    (a, b), (c, d) = (DELTAS[key] for key in pair)
    for i in range(29):
        t = i / 28
        x, y = (
            0.5 * ((1 - t) ** 2 * a + t * t * c),
            0.5 * ((1 - t) ** 2 * b + t * t * d),
        )
        vx, vy = t * c - (1 - t) * a, t * d - (1 - t) * b
        length = hypot(vx, vy)
        yield x, y, vy / length, -vx / length


def band(pen, path, section, ink):
    """Paint one projected strip with a material colour and width."""
    width, h = section
    colour, pixels = ink
    pen.line(
        [project(x + u * width, y + v * width, h) for x, y, u, v in path],
        colour,
        pixels,
    )


def pipe(path):
    """Bridge a metal pedestal with two continuous, clamped mains."""
    image = Image.new("RGBA", (160, 208))
    p = ImageDraw.Draw(image)
    for u, width, c in [(0, 16, "#1c1820"), (-2, 10, "#50372e"), (-4, 2, "#906e54")]:
        p.line((80 + u, 83, 80 + u, 161), c, width)
    p.ellipse((63, 155, 97, 165), "#353240", "#151820", 2)
    for level in (50, 95):
        for light, width, c in [
            (-3, 37, "#10121a"),
            (-2, 30, "#403333"),
            (2, 22, "#78503e"),
            (7, 10, "#644337"),
            (9, 5, "#bd8662"),
            (11, 2, "#bdd5db"),
        ]:
            band(p, path, (0, level + light), (c, width))
        for light, c, width in [
            (0, "#1e1d29", 41),
            (4, "#62565a", 34),
            (9, "#bea67c", 22),
            (11, "#f1c298", 4),
        ]:
            band(p, path[13:16], (0, level + light), (c, width))
    return image


def conveyor(path):
    """Hinge rollers along the arc with two guard strips and a running light."""
    image = Image.new("RGBA", (160, 208))
    p = ImageDraw.Draw(image)
    x, y, u, v = path[14]
    for edge in (-0.38, 0.38):
        a, b = project(x + u * edge, y + v * edge, 0)
        p.line((a, b, a, b - 62), "#121720", 10)
        p.line((a - 2, b, a - 2, b - 59), "#555766", 3)
        p.line((a + 1, b - 23, a + 1, b - 34), "#946834", 4)
        p.line((a - 6, b, a + 6, b), "#101017", 4)

    _conveyor_bed(p, path)
    _conveyor_rollers(p, path)
    _conveyor_guards(p, path)
    return image


def _roller(point, h):
    """Project one transverse roller across the belt."""
    x, y, u, v = point
    return [project(x + u * d, y + v * d, h) for d in (-0.46, 0.46)]


def _conveyor_bed(p, path):
    """Draw the stacked belt and its side rails."""
    for h in range(42, 63):
        band(p, path, (0, h), ("#161923", 4))
        for d in (-0.46, 0.46):
            c = "#414454" if h > 45 else "#13131b"
            band(p, path, (d, h), (c, 3))


def _conveyor_rollers(p, path):
    """Place regularly highlighted transverse rollers."""
    for i, point in enumerate(path):
        p.line(_roller(point, 61), "#23242e", 5)
        if i % 3 == 0:
            p.line(_roller(point, 62), "#676771", 3)
            p.line(_roller(point, 63), "#9a9da7", 1)


def _conveyor_guards(p, path):
    """Cap both edges with guard strips and running lights."""
    for d in (-0.46, 0.46):
        for h, width, c in [(62, 6, "#121621"), (65, 3, "#727787"), (67, 1, "#b6c1d4")]:
            band(p, path, (d, h), (c, width))
        x, y, u, v = path[14]
        a, b = project(x + u * d, y + v * d, 59)
        p.ellipse((a - 4, b - 3, a + 4, b + 3), "#81202b")
        p.line((a - 2, b, a + 2, b), "#ff9e87", 3)


def lantern():
    """Cast a narrow pool of lamplight from a tall cast-iron street fitting."""
    image = Image.new("RGBA", (160, 208))
    p = ImageDraw.Draw(image)
    for w, top, bot, c in [
        (26, 145, 161, "#10121a"),
        (18, 137, 155, "#262732"),
        (9, 39, 150, "#181620"),
        (17, 126, 130, "#463b35"),
        (26, 45, 50, "#5c4b36"),
    ]:
        p.line((80, top, 80, bot), c, w)
        p.line((81 - w // 2, top, 81 - w // 2, bot), "#796555", 1)
    for i in range(5):
        p.line(
            (77 + i, 47, 77 + i, 134),
            ["#685346", "#513f32", "#332627", "#171720", "#15141d"][i],
        )
    p.polygon([(65, 18), (94, 18), (90, 45), (69, 45)], "#ffcd73", "#9a7252", 3)
    p.polygon([(70, 22), (83, 22), (81, 41), (73, 41)], "#fff2bd")
    p.line((84, 19, 82, 44), "#73503b", 2)
    p.polygon([(58, 19), (80, 3), (101, 19)], "#302d2e", "#8e7768")
    p.line((58, 20, 102, 20), "#141420", 2)
    return image


def build(output):
    """Bake two straight sections and all four elbows per line type."""
    for pair in combinations(sorted(DELTAS), 2):
        path = list(curve(pair))
        suffix = "".join(pair)
        pipe(path).save(output / f"b.pipe{suffix}.png")
        conveyor(path).save(output / f"b.belt{suffix}.png")
    lantern().save(output / "b.street.png")
