"""A cut through the spiral car park, centred on a circular gap in the voxels."""

from math import cos, pi, sin

import numpy as np
from PIL import Image, ImageDraw

from .surfaces import swatch

CENTRE = 500
CORE = 146
RADIUS = 376
MIDDLE = (RADIUS + CORE) // 2


def point(angle, radius, drop=0):
    """Project a horizontal circular section, for example at a pier's foot."""
    return (
        round(CENTRE + radius * cos(angle)),
        round(CENTRE + radius * sin(angle) / 2 + drop),
    )


def spiral(r, angle, course, lift=0):
    """Lose one storey per turn. The lip starts at the left exit to the apron."""
    return point(angle, r, 192 * (course + (angle - pi) / (2 * pi)) - lift)


def wet_surface(source):
    """Use the same wet asphalt and projection as adjoining parking bays."""
    material = swatch(source, "asphalt")
    v, u = np.ogrid[-CENTRE:CENTRE, -CENTRE:CENTRE]
    x = np.floor((2 * v + u + 1.5) * 64 / 112).astype(int)
    y = np.floor((2 * v - u + 0.5) * 64 / 112).astype(int)
    street = material[y % 256, x % 256]
    radius = np.hypot(u, 2 * v)
    tyre = np.minimum(abs(radius - 240), abs(radius - 322))
    wet = 1 - 0.38 * np.exp(-((tyre / 15) ** 2)) + 0.15 * np.sin(radius / 2)
    street = np.clip(street * wet[..., None], 0, 255).astype(np.uint8)
    return Image.fromarray(street).convert("RGBA")


def glow(art, xy, colour, span):
    """Cast a local pool of light on the previously painted level."""
    x, y = xy
    v, u = np.ogrid[-span:span, -span:span]
    ink = np.empty((2 * span, 2 * span, 4), dtype=np.uint8)
    ink[:, :, :3] = colour
    ink[:, :, 3] = np.clip(150 * np.exp(-4 * (u * u + v * v) / span**2), 0, 255)
    art.alpha_composite(Image.fromarray(ink), (x - span, y - span))


def pier(art, angle):
    """Weather the piers as they disappear into the well below the apron."""
    x, y = point(angle, RADIUS - 6)
    p = ImageDraw.Draw(art)
    for side, colour in [
        (-22, "#11131c"),
        (-17, "#464655"),
        (-13, "#34333d"),
        (6, "#23242b"),
        (15, "#191e26"),
    ]:
        p.rectangle((x + side, y, x + 21, y + 450), colour)
    for drop in (0, 192, 384):
        v = y + drop
        p.rectangle((x - 21, v + 20, x + 20, v + 58), "#171922", "#3b3841")
        for i in range(-18, 12, 13):
            p.polygon(
                [
                    (x + i, v + 56),
                    (x + i + 7, v + 56),
                    (x + i + 13, v + 23),
                    (x + i + 6, v + 23),
                ],
                "#876535",
            )
        glow(art, (x, v + 84), (241, 130, 54), 68)
        p.rectangle((x - 10, v + 71, x + 9, v + 84), "#251922")
        p.rectangle((x - 7, v + 75, x + 6, v + 82), "#ffe5b3", "#e7a45e")
        p.line((x, v + 75, x, v + 82), "#4c3324")


def rail(p, curve):
    """Space posts by angle and break the highlight at the post collars."""
    for i in range(0, len(curve), 10):
        x, y = curve[i]
        p.line((x, y, x, y - 40), "#16151b", 6)
        p.line((x - 2, y, x - 2, y - 40), "#907357", 2)
        p.line((x + 1, y - 8, x + 1, y - 30), "#4a4850")
    for lift in (17, 38):
        p.line([(x, y - lift) for x, y in curve], "#141622", 6)
        p.line([(x, y - lift - 2) for x, y in curve], "#ad9375", 2)


def lane(art, street, course):
    """Paint from the lowest turn upwards, with a break where the ramp enters."""
    angles = [pi + i * pi / 180 for i in range(361)]
    inner = [spiral(CORE, t, course) for t in angles]
    outer = [spiral(RADIUS, t, course) for t in angles]
    p = ImageDraw.Draw(art)
    _lane_rim(p, inner)
    art.paste(street, (0, 0), _lane_mask(art.size, inner, outer, course))
    _lane_marks(p, art, angles, course)
    rail(p, inner[:182])


def _lane_rim(p, inner):
    """Layer the inner concrete wall beneath the running surface."""
    for lift, colour, width in [
        (-41, "#13161f", 6),
        (-25, "#282a32", 29),
        (-9, "#42414a", 12),
    ]:
        p.line([(x, y - lift) for x, y in inner], colour, width)
    for x, y in inner[::6]:
        p.line((x, y + 2, x, y + 36), "#1b1c27", 1)


def _lane_mask(size, inner, outer, course):
    """Keep street paint within the curved lane bounds."""
    mask = Image.new("L", size)
    pen = ImageDraw.Draw(mask)
    for i in range(360):
        pen.polygon(
            (outer[i], outer[i + 1], inner[i + 1], inner[i]),
            245 if course == 0 else 108,
        )
    return mask


def _lane_marks(p, art, angles, course):
    """Stripe the ramp and light three outer-rail warning beacons."""
    for r, colour, width in [
        (CORE + 8, "#9b7840", 5),
        (CORE + 19, "#604d36", 2),
        (356, "#836541", 4),
    ]:
        p.line([spiral(r, t, course) for t in angles], colour, width)
    for j in range(0, 360, 8):
        p.line([spiral(MIDDLE, t, course) for t in angles[j : j + 4]], "#afa386", 3)
    for j in (49, 139, 258):
        _lane_beacon(p, art, angles[j], course)


def _lane_beacon(p, art, angle, course):
    """Place the cool core and paired red edge lamps at one station."""
    x, y = spiral(302, angle, course)
    glow(art, (x, y), (185, 207, 238), 72)
    for r in (CORE + 50, RADIUS - 50):
        a, b = spiral(r, angle, course, 9)
        glow(art, (a, b), (255, 50, 39), 38)
        p.rectangle((a - 6, b - 3, a + 5, b + 2), "#ff6f48")
        p.line((a - 4, b, a + 4, b), "#ffdac3", 2)


def entrance(image, street):
    """Continue the uphill end onto the apron. The lower turn passes underneath."""
    mask = Image.new("L", street.size)
    inner, outer = [], []
    for i in range(170):
        a = CENTRE - CORE - round((i / 15) ** 2)
        b = CENTRE - RADIUS - round((i / 15) ** 2)
        inner.append((a, CENTRE + i))
        outer.append((b, CENTRE + i))
    ImageDraw.Draw(mask).polygon(inner + outer[::-1], 255)
    image.paste(street, (0, 0), mask)
    p = ImageDraw.Draw(image)
    for curve, offset in [(inner, -8), (inner, -19), (outer, 20)]:
        p.line([(x + offset, y) for x, y in curve], "#92703d", 3)
    for i in range(1, 160, 24):
        p.line([(x - (MIDDLE - CORE), y) for x, y in inner[i : i + 12]], "#afa386", 3)
    rail(p, inner)
    p.polygon(
        [
            (153, 560),
            (174, 537),
            (183, 561),
            (175, 554),
            (161, 586),
            (153, 584),
            (166, 552),
        ],
        "#b8b29c",
    )


def build(source, output):
    """Register the sunken ramp, using the same centre as the carved footprint."""
    street = wet_surface(source)
    art = Image.new("RGBA", street.size, "#0d131e")
    for angle in (1.17 * pi, 1.5 * pi, 1.83 * pi):
        pier(art, angle)
    for course in (1, 0):
        lane(art, street, course)
    v, u = np.ogrid[-CENTRE:CENTRE, -CENTRE:CENTRE]
    r = np.hypot(u, 2 * v)
    street.paste(art, (0, 0), Image.fromarray(np.uint8(r < RADIUS) * 255))
    entrance(street, wet_surface(source))
    street.putalpha(Image.fromarray(np.uint8(np.clip((459 - r) * 6, 0, 255))))
    p = ImageDraw.Draw(street)
    rim = [point(pi * i / 180, RADIUS) for i in range(-180, 116)]
    p.line(rim, "#161822", 19)
    p.line(rim, "#67605d", 10)
    p.line([(x, y - 4) for x, y in rim], "#c3a47c", 2)
    rail(p, rim)
    for t in (-2.25, -1.3, -0.4, 0.42, 1.45, 2.01):
        x, y = point(t, RADIUS, -39)
        glow(street, (x, y), (235, 124, 48), 51)
        p.rectangle((x - 5, y - 5, x + 5, y + 5), "#fbd8a9", "#4a2921")
    street.save(output / "i.helix.png")
