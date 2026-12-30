"""Draw independent 2:1 registration grids and life-size scale comparators."""

from functools import cache
from itertools import product

from PIL import Image, ImageDraw, ImageFont, ImageOps

from .fittings import ROOT, SCENERY


@cache
def adult():
    """Hold a 102 px operative upright, with the boot sole at row 117."""
    path = SCENERY.parents[1] / "play/motion/art/onyx-pace.png"
    with Image.open(path) as sheet:
        pose = sheet.crop((0, 256, 128, 384))
    figure = Image.new("RGBA", pose.size, "#c3fff3")
    figure.putalpha(pose.getchannel("A"))
    return figure


def _box(pen, origin, size, finish):
    """Project one rectangular face set from the unrotated workshop drawing."""
    base, colours = finish

    def project(x, y, z):
        return origin[0] + (x - y) * 56, origin[1] + (x + y) * 28 - z

    x, y = size[0] / 2, size[1] / 2
    bottom, top = base
    for vertices, colour in [
        ([(-x, y, bottom), (x, y, bottom), (x, y, top), (-x, y, top)], colours[1]),
        ([(x, -y, bottom), (x, y, bottom), (x, y, top), (x, -y, top)], colours[0]),
        ([(-x, -y, top), (x, -y, top), (x, y, top), (-x, y, top)], colours[2]),
    ]:
        pen.polygon(
            [project(*point) for point in vertices], fill=colour, outline="#0d1621"
        )


def gauge(canvas, x, y):
    """Place an adult and a CRT desk on the baseline, e.g. at a ticket office."""
    canvas.alpha_composite(adult(), (x - 64, y - 118))
    pen = ImageDraw.Draw(canvas)
    ink = ("#40777d", "#5c9189", "#92b5ab")
    for side in (-1, 1):
        _box(pen, (x + 78 + 24 * side, y + 12 * side), (0.08, 0.4), ((0, 44), ink))
    _box(pen, (x + 78, y), (1.15, 0.57), ((41, 45), ink))
    _box(pen, (x + 83, y - 3), (0.37, 0.28), ((46, 50), ink))
    _box(
        pen,
        (x + 83, y - 3),
        (0.49, 0.32),
        ((49, 71), ("#5b747d", "#d1d1af", "#f1f0c6")),
    )
    _box(
        pen,
        (x + 74, y + 2),
        (0.36, 0.015),
        ((52, 68), ("#112537", "#133d4c", "#0d1a2b")),
    )
    _box(pen, (x + 65, y + 6), (0.35, 0.12), ((45, 47), ink))
    pen.line((x - 38, y, x - 38, y - 102), "#8de8c9")
    for mark in (0, 51, 102):
        pen.line((x - 41, y - mark, x - 35, y - mark), "#8de8c9")


def lattice(image, centre, opacity):
    """Composite both sets of grid lines over the pixels under inspection."""
    grid = Image.new("RGBA", image.size)
    pen = ImageDraw.Draw(grid)
    cx, cy = centre
    radius = max(image.size)
    for row, sign in product(range(-(radius // 28 + 2), radius // 28 + 3), (-1, 1)):
        y = cy + row * 56 - 28
        pen.line(
            (
                cx - radius,
                y - sign * (radius // 2),
                cx + radius,
                y + sign * (radius // 2),
            ),
            (126, 235, 224, opacity),
        )
    image.alpha_composite(grid)


def atlas_overlay(frame, cells, output):
    """Check native deck coordinates before labelling a floor, e.g. 06-1-iso.jpg."""
    image = frame.convert("RGBA")
    if not cells or any(
        (u, v) != (1632 + 56 * (x - y), 1242 + 28 * (x + y))
        for _, x, y, _, u, v in cells
    ):
        raise ValueError("deck pins have drifted from the grid")
    if image.size != (3264, 2400):
        raise ValueError(f"need a full-size city floor, got {image.size}")
    lattice(image, (1632, 1242), 76)
    for i, j in [(-9, -5), (-7, 6), (0, 0), (6, -5), (8, 5)]:
        gauge(image, 1632 + 56 * (i - j), 1242 + 28 * (i + j))
    image.convert("RGB").save(output, quality=95)


def _plinth(image, origin, a, b):
    x, y = origin
    vertices = [
        (x + 28 * (i - j), y + 14 * (i + j))
        for i, j in [(-a, -b), (a, -b), (a, b), (-a, b)]
    ]
    ImageDraw.Draw(image).polygon(vertices, fill="#504034", outline="#faba35", width=2)


def plate(image, size, flip, offset):
    """Show a proposed seat on its actual footprint, with no rescaling of the actor."""
    a, b = size
    left, top = offset
    right = left + image.width
    bottom = top + image.height
    left_margin = max(-left, (a + b) * 28, 68) + 22
    right_margin = max(right, (a + b) * 28, 68) + 184
    above = max(164, -top + 28, 14 * (a + b) + 16)
    below = max(bottom + 8, 14 * (a + b) + 12, 40)
    width, height = left_margin + right_margin, above + below
    x, y = left_margin, above
    marker = (
        x + 28 * ((a + 1) % 2 - (b + 1) % 2),
        y + 14 * ((a + 1) % 2 + (b + 1) % 2),
    )
    canvas = Image.new("RGBA", (width, height), "#243341")
    lattice(canvas, marker, 102)
    _plinth(canvas, (x, y), a, b)
    ImageDraw.Draw(canvas).line((0, y, width, y), "#ad715a")
    canvas.alpha_composite(
        ImageOps.mirror(image) if flip else image, (x + left, y + top)
    )
    lattice(canvas, marker, 52)
    gauge(canvas, width - 135, y)
    pen = ImageDraw.Draw(canvas)
    pen.line((x - 6, y, x + 6, y), "#f3603e", 2)
    pen.line((x, y - 5, x, y + 5), "#f3603e", 2)
    return canvas


@cache
def _font():
    return ImageFont.truetype(ROOT.parent / "preview/media/DMMono_400Regular.ttf", 14)


def card(view, title, details):
    """Fit the entire view to a card at once to preserve relative proportions."""
    target = Image.new("RGB", (398, 286), "#192330")
    view.thumbnail((396, 244), Image.Resampling.LANCZOS)
    target.paste(view, (199 - view.width // 2, 41))
    pen = ImageDraw.Draw(target)
    pen.text((6, 3), title, fill="#ffca09", font=_font())
    pen.text((6, 20), details, fill="#fff9e7", font=_font())
    return target
