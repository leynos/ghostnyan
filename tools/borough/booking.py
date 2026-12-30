"""Fit the ferry booking hall, its counter and its staff door to one deck."""

from math import cos, pi, sin

from PIL import Image, ImageDraw, ImageFont

from .relief import Relief
from .shipyard import INK, finish

TRIM = ("#977245", "#76502e", "#ffcf80")
TILE = ("#235058", "#14343f", "#589294")
BASE = ("#202436", "#181724", "#535261")


def _window(m, centre):
    """Set a speaking grille and a counter at elbow height."""
    left, right = centre - 0.37, centre + 0.37
    m.box(BASE, (left, right), (0.808, 0.839), (9, 112))
    m.box(TILE, (left + 0.03, right - 0.03), (0.84, 0.85), (12, 46))
    m.box(TRIM, (left + 0.04, right - 0.04), (0.85, 0.86), (51, 110))
    a, b = left + 0.072, right - 0.072
    m.face("#321f2c", (a, 0.86, 54), (a, 0.86, 108), (b, 0.86, 108), (b, 0.86, 54))
    for y, shade in (
        (57, "#895137"),
        (67, "#bb6f38"),
        (85, "#df9346"),
        (100, "#ffcd72"),
    ):
        m.line(shade, 9, (a, 0.86, y + 4), (b, 0.86, y + 4))
    for i in range(-2, 3):
        x = centre + i * 0.105
        m.line("#301e24", 2, (x, 0.87, 70), (x, 0.87, 107))
    for z in (68, 95):
        m.line(INK, 2, (a, 0.87, z), (b, 0.87, z))
    for side in (-1, 1):
        m.light((centre + 0.26 * side, 0.87, 40), 1, "#a38a60")
    m.box(BASE, (left, right), (0.82, 0.98), (46, 52))
    m.line(TRIM[2], 1, (left, 0.98, 52), (right, 0.98, 52))


def _staff(m):
    """Fit a 121 px staff door under a round clock on the short side."""
    m.box(BASE, (1.33, 1.37), (-0.61, 0.61), (2, 126))
    m.box(TRIM, (1.37, 1.4), (-0.56, 0.56), (2, 123))
    m.box(TILE, (1.4, 1.42), (-0.51, 0.51), (2, 120))
    for sign in (-1, 1):
        limits = sorted((sign * 0.06, sign * 0.44))
        m.box(BASE, (1.42, 1.425), limits, (12, 50))
        m.box(BASE, (1.42, 1.425), limits, (53, 111))
        low, high = limits[0] + 0.05, limits[1] - 0.05
        m.box(TILE, (1.425, 1.43), (low, high), (14, 47))
        for base in (56, 88):
            m.box(
                ("#98512d", "#b57141", "#ffdea0"),
                (1.425, 1.43),
                (low, high),
                (base, base + 18),
            )
        m.line(TRIM[2], 2, (1.45, sign * 0.11, 45), (1.45, sign * 0.11, 62))
    m.line(INK, 2, (1.43, 0, 3), (1.43, 0, 120))
    m.box(BASE, (1.34, 1.49), (-0.63, 0.63), (0, 4))


def _inscription(m, source):
    """Set individual lit letters on the sloping enamel fascia."""
    plaque = Image.new("L", (138, 18))
    font = ImageFont.truetype(
        source.parents[1] / "preview/media/DMMono_400Regular.ttf", 15
    )
    ImageDraw.Draw(plaque).text(
        (69, 9), "B O A R D I N G", font=font, fill=255, anchor="mm"
    )
    for x, y, level in _lit_letters(plaque):
        shade = "#ffeaba" if level > 136 else "#b98647"
        m.pen.point(m.xy((x - 69) / 56, 0.853, 131 - y), fill=shade)


def _lit_letters(plaque):
    """Yield only opaque lettering pixels in raster order."""
    for y in range(plaque.height):
        for x in range(plaque.width):
            level = plaque.getpixel((x, y))
            if level > 45:
                yield x, y, level


def _roof(m):
    """Roll the green copper canopy over the gabled end and fit a clock."""

    def arch(x, step):
        angle = step * pi / 12
        return x, -0.93 * cos(angle), 137 + 40 * sin(angle)

    m.face("#1d4248", *(arch(1.392, i) for i in range(13)))
    for i in range(12):
        shade = (
            "#254353",
            "#3e676d",
            "#3e7477",
            "#599799",
            "#37656f",
            "#255261",
            "#235660",
            "#1a4856",
            "#153742",
            "#142a38",
            "#112632",
            "#0f1c2c",
        )[i]
        m.face(
            shade, arch(-1.43, i), arch(-1.43, i + 1), arch(1.43, i + 1), arch(1.43, i)
        )
        m.line("#202f39", 1, arch(-1.43, i), arch(1.43, i))
    for edge in (-1.42, -0.96, -0.49, 0, 0.49, 0.96, 1.42):
        points = [arch(edge, i) for i in range(4, 13)]
        m.line(INK, 4, *points)
        m.line("#548589", 2, *points)
        m.light(points[-1], 1, TRIM[2])
    for radius, shade in ((18, INK), (16, TRIM[0]), (14, TRIM[2]), (12, "#1b3032")):
        m.light((1.45, 0, 146), radius, shade)
    m.line("#ffe799", 2, (1.45, 0.14, 142), (1.45, 0, 146), (1.45, 0, 156))


def ticketing(source):
    """Make a three-by-two counter with a roof below the 192 px slab."""
    m = Relief(280, 306, 70)
    m.box(BASE, (-1.37, 1.37), (-0.87, 0.87), (0, 8))
    m.box(TILE, (-1.33, 1.33), (-0.82, 0.82), (8, 137))
    for z in (8, 114, 131):
        m.line(TRIM[0], 2, (-1.36, 0.85, z), (1.36, 0.85, z), (1.36, -0.85, z))
        m.line(
            TRIM[2], 1, (-1.36, 0.85, z + 1), (1.36, 0.85, z + 1), (1.36, -0.85, z + 1)
        )
    for x in (-1.29, -0.43, 0.43, 1.29):
        m.box(TILE, (x - 0.045, x + 0.045), (0.82, 0.9), (9, 114))
        m.line("#739d94", 1, (x, 0.9, 10), (x, 0.9, 114))
    for centre in (-0.86, 0, 0.86):
        _window(m, centre)
    _staff(m)
    _inscription(m, source)
    _roof(m)
    return finish(m, source)
