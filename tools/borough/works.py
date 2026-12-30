"""Join pipes, transfer belts and lamp columns on a square lattice."""

from itertools import combinations
from math import cos, hypot, pi, sin, tau

from PIL import Image, ImageDraw

from .edges import shear
from .relief import Relief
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


def rim(centre, tangent, radius, index):
    """Trace a pipe cross-section in the plane normal to its last straight."""
    x, y = centre
    u, v = tangent
    theta = tau * index / 32
    return (
        round(x + radius * u * cos(theta)),
        round(y + radius * (v * cos(theta) + sin(theta))),
    )


def flange(pen, centre, facing):
    """Close a cut in two layers of forged steel with eight brass studs."""
    u, v = facing
    tangent = (u, -v)
    x, y = centre
    for step, colour, r in [
        (-5, "#1b1a26", 22),
        (-3, "#66575b", 21),
        (0, "#231f28", 21),
        (0, "#957b66", 19),
        (0, "#3c343a", 15),
        (0, "#615256", 11),
    ]:
        offset = (x + step * u, y + step * v)
        pen.polygon([rim(offset, tangent, r, i) for i in range(32)], colour)
    for i in range(0, 32, 4):
        a, b = rim(centre, tangent, 17, i)
        pen.rectangle((a - 1, b - 1, a + 1, b + 2), "#211e25")
        pen.line((a - 1, b - 1, a + 1, b - 1), "#e5c592", 2)


def handwheel(pen, centre):
    """Set a red shut-off on the upper feed, clear of the cheek bolts."""
    x, y = centre
    for c, w in [("#1c141e", 9), ("#987341", 6), ("#e8bd80", 2)]:
        pen.line((x, y, x, y + 31), c, w)
    for h, c, w in [(3, "#250f20", 5), (0, "#b5332c", 4), (-1, "#ff8561", 1)]:
        pen.ellipse((x - 16, y + h - 8, x + 16, y + h + 8), outline=c, width=w)
        pen.line((x - 14, y + h, x + 14, y + h), c, w)
        pen.line((x, y - 6 + h, x, y + 6 + h), c, w)
    pen.rectangle((x - 2, y - 2, x + 2, y + 2), "#d8b887", "#3f3337")


def terminal(key, joined):
    """Face a cut towards the empty cell or run a coupling into a tank."""
    a, b = DELTAS[key]
    stop = 0.95 if joined else 0.4
    path = [
        (a * (0.5 - (stop + 0.5) * i / 28), b * (0.5 - (stop + 0.5) * i / 28), b, -a)
        for i in range(29)
    ]
    image = pipe(path)
    cap = Image.new("RGBA", image.size)
    facing = (-(a - b), -(a + b) * 0.5)
    for h in (50, 95):
        flange(ImageDraw.Draw(cap), project(-a * 0.4, -b * 0.4, h), facing)
    if joined or a + b > 0:
        cap.alpha_composite(image)
        image = cap
    else:
        image.alpha_composite(cap)
    handwheel(ImageDraw.Draw(image), project(-a * 0.08, -b * 0.08, 139))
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


def loom():
    """Hang four cloth-covered lines between an exchange bank and a console."""
    model = Relief(260, 300, 48)
    _loom_supports(model)
    _loom_lines(model)
    return model.image


def _loom_supports(model: Relief) -> None:
    """Place rails and attachment points before the hanging cloth."""
    for y, h in [(-1.35, 174), (1.61, 135)]:
        for x in (-0.29, 0.29):
            model.line("#111320", 7, (x, y, h - 8), (x, y, 188))
            model.line("#847969", 2, (x + 0.02, y, h - 8), (x + 0.02, y, 188))
        for z in (184, 190):
            model.line("#1c1620", 6, (-0.32, y, z), (0.32, y, z))
            model.line("#b79b74", 2, (-0.32, y, z + 2), (0.32, y, z + 2))


def _loom_lines(model: Relief) -> None:
    """Drape each cloth strip from the installed support rails."""
    for k, tone in enumerate(("#765044", "#3b4459", "#bc6c45", "#817059")):
        x = k * 0.128 - 0.19
        line = []
        for i in range(45):
            t = i / 44
            y = -1.35 + t * 2.96
            height = 188 - (29 + k % 3 * 7) * sin(pi * t)
            line.append((x, y, height))
        model.line("#121320", 7, *line)
        model.line(tone, 3, *[(a, b, h + 2) for a, b, h in line])
        for p in (line[3], line[41]):
            model.light(p, 3, "#2c2930")
            model.light(p, 1, "#ffd289")


def lattice():
    """Brace the exposed span over the spillway at each 56 px edge."""
    flat = Image.new("RGBA", (56, 79))
    pen = ImageDraw.Draw(flat)
    for a, b in [(0, 54), (54, 0)]:
        pen.line((a, 8, b, 73), "#0e1422", 11)
        pen.line((a, 8, b, 73), "#434f5f", 7)
        pen.line((a, 5, b, 70), "#6b6866", 2)
    for x in (1, 55):
        pen.line((x, 2, x, 74), "#1f2431", 8)
        pen.line((x - 2, 2, x - 2, 74), "#818894", 1)
    for y in (5, 26, 71):
        pen.line((0, y, 56, y), "#1a1a26", 10)
        pen.line((0, y - 2, 56, y - 2), "#615a51", 4)
        pen.line((0, y - 3, 56, y - 3), "#cc9e67", 1)
        for x in (3, 50):
            pen.ellipse((x - 1, y - 2, x + 2, y + 1), "#151922", "#8e8388")
    for x in range(0, 56, 14):
        pen.polygon([(x, 5), (x + 5, 5), (x + 9, 12), (x + 4, 12)], "#c39a53")
    return shear(flat)


def build(output):
    """Bake two straight sections and all four elbows per line type."""
    for pair in combinations(sorted(DELTAS), 2):
        path = list(curve(pair))
        suffix = "".join(pair)
        pipe(path).save(output / f"b.pipe{suffix}.png")
        conveyor(path).save(output / f"b.belt{suffix}.png")
    for key in DELTAS:
        terminal(key, False).save(output / f"b.pipetap{key}.png")
        terminal(key, True).save(output / f"b.pipejoint{key}.png")
    loom().save(output / "p.loom.png")
    lattice().save(output / "e.lattice.png")
    lantern().save(output / "b.street.png")
