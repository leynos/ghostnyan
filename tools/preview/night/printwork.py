"""Ink, portraits and lettering shared by the two wide-screen night films."""

from dataclasses import replace
from functools import lru_cache
from itertools import product

from film import GOLD, INK, MINT, PAPER, RED, TypeStyle, label, ramp
from PIL import Image, ImageDraw, ImageOps

from .stock import MEDIA, SIZE

SLATE = "#131e2d"
STEEL = "#9aafba"
BANDS = (GOLD, MINT, RED, "#b484ef")
CREW = ("ONYX", "SILVER", "COPPER", "INDIGO")


def headline(im, position, words, style):
    """Put a second pass of dark ink beneath a slanted display line."""
    x, y = position
    label(im, (x + 3, y + 6), words, replace(style, colour=INK))
    label(im, position, words, style)


def bars(im, position, pattern, colour):
    """Draw a registration mark at the end of a nameplate."""
    x, y = position
    count, width, height = pattern
    pen = ImageDraw.Draw(im)
    for i in range(count):
        a = x + 2 * width * i
        b = a + width
        slant = height // 5
        pen.polygon(
            [(a + slant, y), (b + slant, y), (b, y + height), (a, y + height)], colour
        )


def brand(im, position, size, inks=(GOLD, INK)):
    """Draw the field emblem at icon or title size."""

    x, y = position
    colour, ink = inks

    def points(path):
        return [(x + u * size // 100, y + v * size // 100) for u, v in path]

    pen = ImageDraw.Draw(im)
    silhouette = [(4, 3), (33, 16), (67, 16), (96, 3), (96, 65), (50, 97), (4, 65)]
    pen.polygon(points(silhouette), colour)
    for side in (1, -1):
        pen.polygon(
            points(
                [
                    (50 + side * u, v)
                    for u, v in [(37, 37), (6, 48), (6, 57), (24, 54), (37, 46)]
                ]
            ),
            ink,
        )


def spots(im, box, colour):
    """Lay a coarse, fading screen tint over a restrained band of colour."""
    x0, y0, x1, y1 = box
    pen = ImageDraw.Draw(im, "RGBA")
    for x, y in product(range(x0, x1, 10), range(y0, y1, 10)):
        r = round(4 * ((x - x0) / (x1 - x0)) ** 1.7)
        if r:
            pen.ellipse((x - r, y - r, x + r, y + r), colour)


@lru_cache(maxsize=16)
def portrait(unit, width, height):
    """Return the matching printed face, including Indigo's separate cover."""
    if unit not in CREW:
        raise ValueError(f"unknown subject {unit}")
    if unit == "INDIGO":
        sheet = Image.open(MEDIA / "indigo.png").convert("RGB")
    else:
        n = {"ONYX": 0, "COPPER": 1, "SILVER": 2}[unit]
        with Image.open(MEDIA / "unit.png") as page:
            sheet = page.crop((512 * n, 0, 512 * n + 512, 1024)).convert("RGB")
    return ImageOps.fit(sheet, (width, height), centering=(0.5, 0.18))


@lru_cache(maxsize=2)
def _splash():
    return ImageOps.fit(Image.open(MEDIA / "scout.png").convert("RGB"), SIZE)


def opening(frame, tag, line):
    """Let the masthead fall into register in two passes over the scout."""
    im = _splash().copy()
    p = ImageDraw.Draw(im, "RGBA")
    for i in range(190):
        x = (i * 117 - frame * 6) % 1960
        y = (i * i * 7 + frame * (14 + 3 * (i % 5))) % 1130
        p.line((x, y, x - 10, y + 35), (185, 226, 253, 82), 1 if i % 4 else 2)
    for i, (word, colour) in enumerate([("GHOST", PAPER), ("NYAN", GOLD)]):
        t = frame - i * 5
        x = 52 - round(950 * (1 - ramp(t / 15)))
        y = 239 + i * 258
        if 10 <= t <= 16:
            label(im, (x + 14, y + 8), word, TypeStyle(304, RED, limit=905))
        headline(im, (x, y), word, TypeStyle(304, colour, mono=False, limit=905))
    if frame > 12:
        p.polygon([(121, 151), (637, 151), (622, 212), (106, 212)], RED)
        label(im, (133, 167), tag, TypeStyle(30, INK, mono=True, limit=466))
    if frame >= 22:
        p.line((98, 787, 906, 787), GOLD, 4)
        brand(im, (99, 818), 69)
        label(im, (188, 839), line, TypeStyle(30, PAPER, mono=True, limit=749))
    return im


def closing(frame, title, footer):
    """Bring the four field prints down over the last chord, one per beat."""
    im = Image.new("RGB", SIZE, INK)
    for i, unit in enumerate(("ONYX", "SILVER", "COPPER", "INDIGO")):
        y = -round(930 * (1 - ramp((frame - i * 3) / 10)))
        x = i * 480
        im.paste(portrait(unit, 480, 890), (x, y))
        ImageDraw.Draw(im).rectangle((x, y, x + 3, y + 890), INK)
    p = ImageDraw.Draw(im, "RGBA")
    p.polygon([(0, 769), (1920, 661), (1920, 1080), (0, 1080)], (4, 9, 19, 243))
    p.line((0, 769, 1920, 661), GOLD, 9)
    p.polygon([(0, 797), (8, 797), (8, 1080), (0, 1080)], GOLD)
    spots(im, (1360, 737, 1920, 1080), (71, 112, 129, 39))
    if frame > 8:
        brand(im, (69, 833), 133)
        headline(im, (217, 827), "GHOST", TypeStyle(165, PAPER, mono=False, limit=455))
        headline(im, (676, 827), "NYAN", TypeStyle(165, GOLD, mono=False, limit=354))
    if frame > 17:
        x = 1123 + round(890 * (1 - ramp((frame - 17) / 9)))
        headline(im, (x, 800), title, TypeStyle(91, GOLD, mono=False, limit=730))
        label(im, (x + 14, 924), footer, TypeStyle(24, PAPER, mono=True, limit=690))
    return im


def stripe(im, frame, duration=7):
    """Advance a pair of travelling ink strokes across a single hard cut."""
    if 0 <= frame < duration:
        pen = ImageDraw.Draw(im)
        for distance, colour, w in [(86, INK, 136), (0, GOLD, 47), (-54, RED, 11)]:
            x = round((2770 * frame) / (duration - 1)) - 263 + distance
            pen.polygon(
                [(x, 0), (x + w, 0), (x + w - 266, 1080), (x - 266, 1080)], colour
            )
    return im
