#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0"]
# ///
"""Compose the Ghost Nyan concept film. Read six RGBA shots and emit RGB frames."""

import math
import sys
from dataclasses import dataclass
from functools import lru_cache
from itertools import pairwise
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont, ImageOps

MEDIA = Path(__file__).parent / "media"
SIZE = (1440, 810)
INK, PAPER, GOLD, RED, MINT = "#0b1019", "#fff9e7", "#ffca09", "#ff4830", "#65ffdb"
# Campaign number, mission, location, portrait and camera destination.
CUTS = [
    ("01", "NO HOT WATER", "TENEMENT", 0, (450, 380)),
    ("07", "PARTY LINE", "TELEPHONE EXCHANGE", 2, (510, 410)),
    ("10", "ON DIVERSION", "HOSPITAL", 1, (924, 410)),
    ("16", "SECOND CASTING", "STEEL FOUNDRY", 0, (980, 406)),
    ("18", "WINTER GARDEN", "CONSERVATORY", 2, (530, 397)),
    ("22", "COLD STORAGE", "WHOLESALE MARKET", 1, (1020, 456)),
]


def ramp(value):
    """Interpolate with zero velocity at both ends."""
    t = min(1, max(0, value))
    return t * t * (3 - 2 * t)


@lru_cache(maxsize=180)
def lettering(text, size, colour, mono):
    """Set a tight headline with a racing slant or a monospaced caption."""
    face = "DMMono_400Regular" if mono else "Oswald_700Bold"
    font = ImageFont.truetype(MEDIA / f"{face}.ttf", size)
    left, top, right, bottom = font.getbbox(text)
    offset = 0 if mono else math.ceil(size * 0.17)
    layer = Image.new("RGBA", (right - left + offset + 4, bottom - top + 4))
    ImageDraw.Draw(layer).text((2 - left, 2 - top), text, colour, font)
    if mono:
        return layer
    return layer.transform(
        layer.size,
        Image.Transform.AFFINE,
        (1, 0.17, -offset, 0, 1, 0),
        Image.Resampling.BICUBIC,
    )


@dataclass(frozen=True)
class TypeStyle:
    """Typography for a film caption, e.g. TypeStyle(22, GOLD, mono=True)."""

    size: int
    colour: str = PAPER
    mono: bool = False
    limit: int = 1400


def label(im: Image.Image, xy: tuple[int, int], text: str, style: TypeStyle) -> None:
    """Place type from its upper left corner within the available width."""
    layer = lettering(text, style.size, style.colour, style.mono)
    limit = style.limit
    if layer.width > limit:
        layer = layer.resize((limit, layer.height), Image.Resampling.LANCZOS)
    im.paste(layer, tuple(map(round, xy)), layer)


@lru_cache
def plate(index):
    """Load one static illustration panel at presentation resolution."""
    if index < 0:
        return ImageOps.fit(Image.open(MEDIA / "scout.png").convert("RGB"), SIZE)
    sheet = Image.open(MEDIA / "unit.png").convert("RGB")
    return ImageOps.fit(
        sheet.crop((index * 512, 0, index * 512 + 512, 1024)),
        (480, 810),
        centering=(0.5, 0.12),
    )


def cover(t):
    """Open on the field scout with rain crossing the masthead."""
    im = plate(-1).copy()
    pen = ImageDraw.Draw(im, "RGBA")
    for i in range(150):
        x, y = (i * 127 - int(146 * t)) % 1450, (i * i * 13 + int(t * 520)) % 840
        pen.line((x, y, x - 9, y + 32), (184, 219, 250, 85))
    for i, (word, c) in enumerate([("GHOST", PAPER), ("NYAN", GOLD)]):
        x = 48 - 750 * (1 - ramp((t - 0.18 * i) / 0.45))
        label(im, (x, 181 + 207 * i), word, TypeStyle(247, c))
    if t > 0.58:
        pen.polygon([(86, 114), (453, 114), (444, 157), (77, 157)], RED)
        label(
            im, (94, 124), "NEW YORK   /   TACTICAL RPG", TypeStyle(21, INK, mono=True)
        )
        label(
            im,
            (70, 623),
            "S I X   F I E L D   O P E R A T I O N S",
            TypeStyle(20, mono=True),
        )
    return im


def closing(t):
    """Resolve the radio exchange over the three operatives."""
    im = Image.new("RGB", SIZE, INK)
    for i in range(3):
        im.paste(plate(i), (480 * i, round(-810 * (1 - ramp((t - i * 0.11) / 0.28)))))
    pen = ImageDraw.Draw(im, "RGBA")
    pen.polygon([(0, 575), (1440, 499), (1440, 810), (0, 810)], (5, 9, 16, 236))
    pen.line((0, 575, 1440, 499), GOLD, 6)
    label(im, (54, 592), "GHOST", TypeStyle(149))
    label(im, (484, 592), "NYAN", TypeStyle(149, GOLD))
    if t > 0.75:
        label(im, (917, 604), "WE’RE STILL HERE.", TypeStyle(54, GOLD))
        label(
            im, (934, 680), "G A M E P L A Y   C O N C E P T", TypeStyle(19, mono=True)
        )
    return im


def intertitle(im, cut, t):
    """Slide a printed mission strip across the live map."""
    number, title, location, portrait, _ = cut
    x = round(-1570 * (1 - ramp(t / 0.16)) + 1570 * ramp((t - 1.22) / 0.35))
    y = 211
    pen = ImageDraw.Draw(im, "RGBA")
    pen.rectangle((x, y, x + 1440, y + 387), GOLD)
    for i in range(6):
        a = x + 851 + i * 18
        pen.polygon([(a, y), (a + 9, y), (a - 76, y + 387), (a - 85, y + 387)], INK)
    im.paste(plate(portrait).crop((0, 79, 480, 466)), (x + 960, y))
    pen.rectangle((x + 62, y + 55, x + 337, y + 101), INK)
    label(
        im, (x + 75, y + 66), f"OPERATION  /  {number}", TypeStyle(25, GOLD, mono=True)
    )
    label(im, (x + 42, y + 128), title, TypeStyle(158, INK, limit=744))
    label(im, (x + 55, y + 302), location, TypeStyle(31, INK, mono=True))


def camera(frame, focus, t):
    """Return a moving crop and the matching map-to-screen transform."""
    level = 0.53 * ramp((t - 1) / 5.8)
    w, h = (round(d / (1 + level)) for d in SIZE)
    x, y = (
        max(0, min(d - s, round(d / 2 + (p - d / 2) * level / 0.53 - s / 2)))
        for d, s, p in zip(SIZE, (w, h), focus)
    )
    view = frame.crop((x, y, x + w, y + h)).resize(SIZE, Image.Resampling.BILINEAR)
    return view, lambda a, b: (round((a - x) * 1440 / w), round((b - y) * 810 / h))


@dataclass(frozen=True)
class Reticle:
    """Corner colour and clearance in pixels, e.g. Reticle(RED, 28)."""

    colour: str = GOLD
    radius: int = 42


def bracket(
    im: Image.Image, point: tuple[int, int], text: str, style: Reticle = Reticle()
) -> None:
    """Leave the target visible between corner marks and a leader."""
    colour, r = style.colour, style.radius
    x, y = point
    pen = ImageDraw.Draw(im, "RGBA")
    for i in (-1, 1):
        for j in (-1, 1):
            a, b = x + i * r, y + j * r
            pen.line([(a - i * 17, b), (a, b), (a, b - j * 17)], colour + "44", 11)
            pen.line([(a - i * 17, b), (a, b), (a, b - j * 17)], colour, 4)
    width = lettering(text, 22, colour, True).width + 24
    left = x + r + 23 if x + r + width + 23 < 1420 else x - r - width - 23
    top = max(89, y - r - 40)
    pen.rectangle((left, top, left + width, top + 43), INK)
    pen.line((left, top, left + width, top), colour, 3)
    label(im, (left + 11, top + 11), text, TypeStyle(22, colour, mono=True))


def route(im, points, t, colour):
    """Trace the chosen path between a sequence of projected anchors."""
    pen = ImageDraw.Draw(im, "RGBA")
    for i, (p, q) in enumerate(pairwise(points)):
        if t < i:
            break
        end = tuple(a + (b - a) * ramp(t - i) for a, b in zip(p, q))
        pen.line((p, end), INK, 10)
        for width, alpha in ((21, "22"), (13, "44")):
            pen.line((p, end), colour + alpha, width)
        pen.line((p, end), colour, 5)
        pen.circle(p, 6, colour)
        pen.circle(end, 13, colour + "55")
        pen.circle(end, 7, colour)
        pen.circle(end, 3, PAPER)


@lru_cache
def scout_poses():
    """Use the district walk cycle with the same seven-pixel boot offset."""
    art = MEDIA.parents[2] / "examples/tenement/district/art"
    strip = Image.open(art / "recon.png").convert("RGBA")
    return [strip.crop((148 * i, 0, 148 * (i + 1), 148)) for i in range(16)]


def advance(im, at, t):
    """Play three strides on clear decking, then turn and hold aim."""
    progress = min(3, max(0, (t - 1.55) * 2))
    x, y = 344 + 56 * progress, 518 - 28 * progress
    pose = scout_poses()[int(progress * 16) % 16]
    if progress == 3:
        pose = ImageOps.mirror(pose)
    left, top = at(x - 74, y - 141)
    right, bottom = at(x + 74, y + 7)
    scaled = pose.resize((right - left, bottom - top), Image.Resampling.NEAREST)
    im.paste(scaled, (left, top), scaled)
    return at(x - 42, y - 90)


def raid(im, at, t):
    """Show a movement forecast followed by a component attack and reserve."""
    path = [at(344 + 56 * i, 518 - 28 * i) for i in range(4)]
    pen = ImageDraw.Draw(im, "RGBA")
    if t < 3.25:
        for x, y in path:
            pen.polygon(
                [(x - 53, y), (x, y - 26), (x + 53, y), (x, y + 26)],
                (255, 197, 0, 42),
                GOLD,
                2,
            )
        route(im, path, (t - 1.5) * 2.2, GOLD)
        advance(im, at, t)
        return "MOVE  /  TURN 90°", "100 AP   -12 WALK   -2 TURN   = 86 AP"
    muzzle = advance(im, at, t)
    target = at(143, 321)
    if t < 4.6:
        route(im, [muzzle, target], (t - 3.25) * 2, RED)
        bracket(im, target, "RIFLE   70%", Reticle(RED, 28))
        return "AIM AT RIFLE", "86 AP   -40 AIM + COMPONENT   = 46 AP"
    if t < 4.8:
        pen.line((muzzle, target), PAPER, 6)
        pen.circle(target, round(120 * (4.8 - t)), GOLD)
    bracket(im, target, "DISABLED", Reticle(MINT, 28))
    if t < 6:
        return "RIFLE DISABLED", "30 DAMAGE   /   24 INTEGRITY     HEAT 58"
    return "COVER THE LANDING", "30 AP RESERVED   /   16 REST     HEAT 54"


def exchange(im, at, t):
    """Follow the audible test and the patch back to the recorder."""
    rack = at(568, 285)
    if t < 4:
        radius = round(190 * ((t - 0.8) % 1))
        ImageDraw.Draw(im).circle(rack, radius, outline=GOLD, width=2)
        bracket(im, rack, "COURT LINE")
        return "TEST THE RACK", "100 AP   -15 TEST   = 85 AP    /    BELL"
    route(im, [rack, at(650, 367), at(400, 500)], (t - 4) * 1.7, MINT)
    bracket(im, at(400, 500), "RECORDER", Reticle(MINT))
    return "PATCH THE LINE", "TAPE RECORDING   /   SWITCHBOARD LIVE"


def hospital(im, at, t):
    """Track the recon stair animation after allocating generator power."""
    bracket(im, at(952, 268), "THEATRE ON", Reticle(MINT))
    if t < 4:
        return "POWER THE THEATRE", "LIFT OFFLINE   /   KEEP POWER TO ROUND 05"
    phase = int(t * 25) // 2 + 16
    step = min(72, phase, 160 - phase) - 8
    point = at(820 + step * 224 // 64, 752 - step * 304 // 64 - 53)
    bracket(im, point, "STAIRS", Reticle(GOLD, 55))
    return "TAKE THE STAIRS", "ROUTE B   /   THEATRE STILL ONLINE"


def foundry(im, at, t):
    """Compress three consecutive control rounds into three beats."""
    count = min(3, int(t / 2))
    pen = ImageDraw.Draw(im)
    for i in range(3):
        x, y = at(626 + i * 58, 496)
        pen.rectangle((x, y, x + 52, y + 17), MINT if i < count else INK, MINT, 2)
    bracket(im, at(680, 411), "CASTING" if count < 3 else "COMPLETE", Reticle(MINT, 68))
    if count < 3:
        return (
            "HOLD THE CONSOLE",
            f"CONTROL   {count} / 3 ROUNDS    HOT ZONE   -10 HEAT",
        )
    return "FINCH HAS A BODY", "CONTROL   3 / 3 ROUNDS    CAST COMPLETE"


def garden(im, at, t):
    """Attach the optical range preview to the moving patrol."""
    tick = int(t * 25) // 2 % 96
    step = min(32, tick % 48)
    x = 512 + 112 * (step if tick < 48 else 32 - step) // 32
    y = 346 + (x - 512) // 2
    direction = 1 if tick < 48 else -1
    reach = 3 + 9 * (1 - ramp((t - 2) / 1.8))
    end = x + direction * 56 * reach
    ImageDraw.Draw(im, "RGBA").polygon(
        [at(x, y), at(end, y), at(end, y + direction * 56 * reach)],
        (255, 202, 9, 46),
        GOLD,
        2,
    )
    bracket(im, at(x, y - 53), f"OPTICAL   {math.ceil(reach)} TILES")
    if t < 4:
        return "MOVE UNDER MIST", "IRRIGATION ON   /   SIGHT RANGE REDUCED"
    bracket(im, at(400, 462), "RECON", Reticle(MINT))
    return "SLIP PAST", "OUT OF SIGHT   /   BEDS STILL WATERED"


def market(im, at, t):
    """Compare the shutter penalty with the one-use tool override."""
    if t < 4:
        bracket(im, at(1073, 406), "SHUTTER", Reticle(RED, 66))
        return "FORCE THE SHUTTER?", "REFRIGERATION OFFLINE FOR 1 ROUND"
    if t < 5.4:
        bracket(im, at(1073, 406), "OVERRIDE")
        return "USE THE TOOLBOX", "ONE USE   /   BYPASS THE SHUTDOWN"
    bracket(im, at(1240, 483), "COLD CHAIN OK", Reticle(MINT, 64))
    return "PROTECT THE INSULIN", "TOOLBOX SPENT   /   ZERO ROUNDS LOST"


ACTIONS = (raid, exchange, hospital, foundry, garden, market)


def shot(frame, index, t):
    """Composite a chapter, tactical annotation and timed status strip."""
    cut = CUTS[index]
    im, at = camera(frame, cut[-1], t)
    if t > 1.22:
        action, detail = ACTIONS[index](im, at, t)
        pen = ImageDraw.Draw(im, "RGBA")
        pen.polygon([(0, 0), (445, 0), (421, 68), (0, 68)], (6, 10, 18, 230))
        label(im, (27, 18), cut[0], TypeStyle(35, GOLD))
        label(im, (95, 23), cut[2], TypeStyle(23, mono=True))
        pen.polygon([(1091, 0), (1440, 0), (1440, 60), (1071, 60)], INK)
        label(im, (1125, 18), "GAMEPLAY CONCEPT", TypeStyle(24, mono=True))
        pen.polygon([(0, 685), (1440, 685), (1440, 810), (0, 810)], (6, 10, 18, 232))
        pen.polygon([(0, 685), (648, 685), (602, 810), (0, 810)], GOLD)
        label(im, (31, 717), action, TypeStyle(68, INK, limit=545))
        label(
            im,
            (680, 706),
            "GHOST NYAN    //    FIELD ORDERS",
            TypeStyle(18, GOLD, mono=True),
        )
        label(im, (679, 748), detail, TypeStyle(28, mono=True, limit=727))
        pen.rectangle((0, 802, round(1440 * t / 8), 809), RED)
    if t < 1.57:
        intertitle(im, cut, t)
    return im


def _native_frame(source, index: int, tick: int) -> Image.Image:
    """Decode a complete RGBA tick or report the failing chapter."""
    size = SIZE[0] * SIZE[1] * 4
    raw = source.read(size)
    if len(raw) != size:
        raise EOFError(f"Short input at {CUTS[index][2]} tick {tick}")
    return Image.frombytes("RGBA", SIZE, raw).convert("RGB")


def compose(source, send):
    """Read exactly 600 native frames, with two camera samples per tick."""
    for n in range(100):
        send(cover(n / 25))
    for index in range(len(CUTS)):
        for tick in range(100):
            frame = _native_frame(source, index, tick)
            for n in (tick * 2, tick * 2 + 1):
                send(shot(frame, index, n / 25))
    if source.read(1):
        raise ValueError("Unexpected data after market")
    for n in range(100):
        send(closing(n / 25))


if __name__ == "__main__":
    compose(sys.stdin.buffer, lambda im: sys.stdout.buffer.write(im.tobytes()))
