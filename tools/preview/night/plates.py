"""Printed case file, native combat close-ups and mechanical type for both acts."""

from functools import lru_cache

from film import GOLD, INK, MINT, PAPER, RED, TypeStyle, label, ramp
from PIL import Image, ImageDraw

from .printwork import SLATE, STEEL, bars, brand, headline, portrait, spots
from .stock import ROOT, SIZE

VIOLET = "#c3a1fa"
IRON = "#40526a"


@lru_cache(maxsize=3)
def paper(tint=SLATE):
    """Return an unlettered mechanical drawing sheet. Copy it before overprinting."""
    im = Image.new("RGB", SIZE, INK)
    pen = ImageDraw.Draw(im, "RGBA")
    pen.polygon([(1520, 0), (1920, 0), (1920, 1080), (1240, 1080)], tint)
    for x in range(-1920, 3850, 120):
        pen.line((x, 0, x + 2160, 1080), (84, 149, 171, 26), 2)
        pen.line((x, 0, x - 2160, 1080), (84, 149, 171, 26), 2)
    spots(im, (1360, 0, 1920, 1080), (107, 124, 175, 28))
    return im


def bar(im, origin, size, ink=GOLD):
    """Strike a slanted band to the right, e.g. a redacted line of fire."""
    x, y = origin
    width, height = size
    d = min(26, height // 4)
    ImageDraw.Draw(im).polygon(
        [(x + d, y), (x + width + d, y), (x + width, y + height), (x, y + height)], ink
    )


def header(im, section, deck, clock):
    """Keep the reading direction and time track fixed between spreads."""
    p = ImageDraw.Draw(im)
    p.rectangle((0, 0, 1920, 96), INK)
    brand(im, (57, 21), 58)
    label(im, (143, 36), "GHOST NYAN", TypeStyle(32, GOLD, mono=True, limit=1320))
    p.line((375, 29, 375, 72), IRON, 3)
    label(im, (415, 37), section, TypeStyle(30, PAPER, mono=True, limit=840))
    label(im, (1370, 38), deck, TypeStyle(26, STEEL, mono=True, limit=455))
    bars(im, (1828, 30), (3, 7, 36), GOLD)
    p.rectangle((0, 96, 1920, 99), IRON)
    p.rectangle((0, 96, round(1920 * clock), 99), GOLD)


@lru_cache(maxsize=32)
def sprite(who, look, zoom=4, animation=("pace", 0)):
    """Print a single cell from the game's directional animation page."""
    clip, frame = animation
    path = ROOT / "examples/tenement/play/motion/art" / f"{who}-{clip}.png"
    x, y = frame * 128, look * 128
    with Image.open(path) as sheet:
        panel = sheet.crop((x, y, x + 128, y + 128)).convert("RGBA")
    return panel.resize((zoom * 128,) * 2, Image.Resampling.NEAREST)


def still(im, who, look, anchor):
    """Print a unit with the same centre and baseline as its other takes."""
    facing, zoom = look
    x, baseline = anchor
    cel = sprite(who, facing, zoom)
    position = x - cel.width // 2, baseline - cel.height
    im.paste(cel, position, cel)


def isolate(frame, centre, rect, width):
    """Crop around a named photograph without stretching its 2:1 geometry."""
    x, y = centre
    w, h = rect
    height = round(h * width / w)
    left = round(x - width / 2)
    top = round(y - height / 2)
    return frame.crop((left, top, left + width, top + height)).resize(
        rect, Image.Resampling.NEAREST
    )


@lru_cache(maxsize=1)
def cover():
    """Screen-print Indigo's original portrait against interrupted gun sights."""
    face = portrait("INDIGO", 992, 1320)
    im = Image.new("RGB", SIZE, "#4e245c")
    im.paste(face, (928, -31))
    p = ImageDraw.Draw(im)
    p.polygon([(0, 0), (1211, 0), (932, 1080), (0, 1080)], INK)
    p.polygon([(0, 0), (597, 0), (121, 1080), (0, 1080)], "#121c2a")
    p.polygon([(1117, 0), (1220, 0), (944, 1080), (910, 1080)], RED)
    p.line((1217, 0, 940, 1080), GOLD, 8)
    p.line((1101, 0, 898, 1080), VIOLET, 3)
    spots(im, (610, 0, 1120, 1080), (150, 94, 202, 34))
    brand(im, (86, 81), 100)
    headline(im, (200, 98), "GHOST NYAN", TypeStyle(84, PAPER, mono=False, limit=405))
    label(im, (707, 120), "FIELD FILE   02", TypeStyle(28, GOLD, mono=True, limit=317))
    return im


def opening(i):
    """Register the masthead over two impacts then hold the cover for the question."""
    im = cover().copy()
    for n, (word, size, y, width, ink) in enumerate(
        [("THE MISSING", 225, 269, 963, PAPER), ("SHOT", 352, 496, 891, GOLD)]
    ):
        dx = round(1120 * (ramp((i - n * 5) / 13) - 1))
        if 7 <= i - n * 5 <= 14:
            label(im, (79 + dx, y + 14), word, TypeStyle(size, RED, limit=width))
        headline(im, (57 + dx, y), word, TypeStyle(size, ink, mono=False, limit=width))
    if i >= 18:
        bar(im, (82, 880), (783, 74), GOLD)
        label(
            im,
            (122, 900),
            "INSIDE THE SIMULATION",
            TypeStyle(37, INK, mono=True, limit=700),
        )
    p = ImageDraw.Draw(im, "RGBA")
    for j in range(78):
        x = 943 + (j * 71 - i * 4) % 1078
        y = (j * j * 7 + i * (10 + 3 * (j % 5))) % 1120
        p.line((x, y, x - 10, y + 39), (207, 224, 255, 68), 2)
    return im


def duel(frame, kind, i, tick):
    """Follow both actors, and label the result only after the filmed impact."""
    first = kind == "miss"
    time = ramp(i / (103 if first else 65))
    width = round((628 - 98 * time) if first else (530 - 34 * time))
    im = isolate(frame, (830, 287), SIZE, width)
    hit = tick >= (68 if first else 217)
    p = ImageDraw.Draw(im, "RGBA")
    p.polygon([(0, 0), (493, 0), (235, 1080), (0, 1080)], (6, 10, 19, 226))
    p.line((493, 0, 235, 1080), GOLD if first else VIOLET, 7)
    label(im, (53, 175), "TENEMENT  /  01", TypeStyle(29, GOLD, mono=True, limit=330))
    headline(
        im,
        (28, 249),
        "SHIELD" if first else "INDIGO",
        TypeStyle(108, PAPER, mono=False, limit=344),
    )
    label(
        im,
        (50, 385),
        "SNAP SHOT" if first else "SURGE",
        TypeStyle(31, STEEL, mono=True, limit=1320),
    )
    label(
        im,
        (50, 440),
        "ROUND 01" if first else "ROUND 02",
        TypeStyle(30, STEEL, mono=True, limit=1320),
    )
    if hit:
        colour = RED if first else MINT
        bar(im, (28, 565), (251, 93), colour)
        label(
            im, (53, 583), "MISS" if first else "43 DMG", TypeStyle(70, INK, limit=204)
        )
        label(
            im,
            (48, 691),
            "ROLL 98" if first else "RIFLE OUT",
            TypeStyle(30, colour, mono=True, limit=215),
        )
    return im
