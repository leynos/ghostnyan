"""Visualize checked policy histories and the round-three fork at two hit points."""

from collections import Counter
from functools import lru_cache
from math import sin

from film import GOLD, INK, MINT, PAPER, RED, label, ramp
from PIL import Image, ImageDraw
from scorebook import PLANS

from .evidence import ALTERNATE, FIRST, SECOND, THIRD
from .plates import IRON, VIOLET, bar, isolate, paper
from .printwork import SLATE, STEEL, headline, portrait, spots, type_line

PLAN_COLOUR = {"rush": GOLD, "cover": VIOLET, "blackout": MINT}


@lru_cache(maxsize=3)
def panel(name):
    """One lead action per squad policy, including who carries it out."""
    unit, action = {
        "rush": ("COPPER", "RACE FOR THE ROOF"),
        "cover": ("INDIGO", "DISABLE RIFLES"),
        "blackout": ("SILVER", "CUT THE POWER"),
    }[name]
    colour = PLAN_COLOUR[name]
    im = Image.new("RGB", (632, 980), SLATE)
    im.paste(portrait(unit, 632, 754))
    p = ImageDraw.Draw(im)
    p.polygon([(0, 648), (633, 575), (633, 980), (0, 980)], SLATE)
    p.line((0, 648, 633, 575), colour, 8)
    spots(im, (280, 626, 633, 980), (154, 161, 178, 43))
    bar(im, 22, 567, 221, 76, colour)
    type_line(im, 49, 587, unit, 36, INK)
    headline(im, 16, 678, name.upper(), 123, colour, 564)
    type_line(im, 43, 844, action, 35, PAPER, 558)
    return im


def strategies(i):
    im = paper().copy()
    for n, name in enumerate(PLANS):
        x = 4 + n * 640
        card = panel(name)
        y = im.height - round(card.height * ramp((i - n * 7) / 19))
        if y == im.height:
            continue
        im.paste(card, (x, y))
        at = [54, 86, 119][n]
        if i < at:
            ImageDraw.Draw(im, "RGBA").rectangle(
                (x, y, x + card.width - 1, im.height - 1), (5, 13, 21, 113)
            )
        else:
            length = round(627 * ramp((i - at) / 12))
            ImageDraw.Draw(im).line((x, 998, x + length, 998), PLAN_COLOUR[name], 9)
    return im


def coordinate(history):
    """Give even histories with the same final square separate leaf coordinates."""
    idx = 0
    for plan in history:
        idx = idx * len(PLANS) + PLANS.index(plan)
    count = 3 ** len(history)
    return 110 + len(history) * 308, 280 + round(650 * (idx + 0.5) / count)


def branch(p, history, colour, progress, weight):
    """Progressively expose a curved branch in the ordered visit log."""
    x, y = coordinate(history[:-1])
    u, v = coordinate(history)
    points = [
        (x + (u - x) * t, y + (v - y) * ramp(t))
        for k in range(15)
        if (t := k / 14) <= progress
    ]
    if len(points) > 1:
        p.line(points, colour, weight)
    if progress == 1:
        r = 4 if len(history) > 3 else 6
        p.ellipse((u - r, v - r, u + r, v + r), colour)


def _results(im, nodes, i):
    """Colour the complete final layer by outcome, including unfinished histories."""
    p = ImageDraw.Draw(im)
    leaves = Counter(n["status"] for path, n in nodes.items() if len(path) == 4)
    p.line((1431, 184, 1431, 933), IRON, 4)
    type_line(im, 1497, 214, "HISTORIES", 31, PAPER)
    count = sum(1 for path in nodes if i >= len(path) * 35 + 13)
    headline(im, 1452, 271, f"{count:03}", 163, GOLD)
    type_line(im, 1497, 463, "WITH PREFIXES", 27, STEEL)
    for n, (key, words, ink) in enumerate(
        [("Won", "EXTRACTED", MINT), ("Live", "STILL IN PLAY", PAPER)]
    ):
        y = 536 + n * 197
        if i > 171 + n * 14:
            headline(im, 1466, y, f"{leaves[key]:02}", 115, ink)
            type_line(im, 1498, y + 122, words, 29, ink, 363)


def tree(nodes, i):
    """Show each visited branch, then pick the first history that loses an ally."""
    im = paper().copy()
    p = ImageDraw.Draw(im)
    for level, name in enumerate(["START", "ROUND 1", "ROUND 2", "ROUND 3", "ROUND 4"]):
        x = 110 + level * 308
        type_line(im, max(45, x - 94), 157, name, 29, STEEL)
        p.line((x, 272, x, 941), SLATE, 3)
        if i >= level * 35 + 13:
            total = sum(len(path) == level for path in nodes)
            label(im, (x - 34, 201), str(total), 62, GOLD, limit=94)
    for path, node in nodes.items():
        if not path:
            continue
        level = len(path)
        fraction = ramp((i - (level - 1) * 35 - 14) / 34)
        ink = PLAN_COLOUR[path[-1]]
        if i >= 171 and level == 4:
            ink = MINT if node["status"] == "Won" else PAPER
        if i >= 227 and path not in (FIRST, SECOND, THIRD):
            ink = IRON
        branch(p, path, ink, fraction, 5 if level <= 2 else 2)
    p.ellipse((99, 594, 121, 616), GOLD)
    if i < 227:
        for n, plan in enumerate(PLANS):
            ink = PLAN_COLOUR[plan]
            x = 74 + n * 402
            bar(im, x, 964, 42, 31, ink)
            type_line(im, x + 69, 963, plan.upper(), 29, ink)
    else:
        for n, path in enumerate((FIRST, SECOND, THIRD)):
            branch(p, path, RED if n == 2 else GOLD, 1, 7)
        x, y = coordinate(THIRD)
        r = 24 + int(4 * sin(i / 6))
        p.ellipse((x - r, y - r, x + r, y + r), outline=RED, width=6)
        type_line(
            im, 76, 959, "FIRST LOSS    /    RUSH   >   BLACKOUT   >   RUSH", 31, PAPER
        )
    _results(im, nodes, i)
    return im


def _history(im, paths, current):
    """Keep previous decisions on screen as the shot sequence advances."""
    for n, choice in enumerate(paths):
        y = 317 + 117 * n
        ink = PLAN_COLOUR[choice]
        frame = n + 1 == current
        bar(im, 51, y, 552, 93, ink if frame else SLATE)
        type_line(im, 92, y + 30, f"0{n + 1}", 33, INK if frame else STEEL)
        label(im, (192, y + 16), choice.upper(), 65, INK if frame else ink, limit=365)


def _health(im, hp, x, y, width):
    """Measure the visible HP strip against the same full eighty points."""
    p = ImageDraw.Draw(im)
    p.rectangle((x, y, x + width, y + 20), IRON)
    if hp:
        ink = MINT if hp > 20 else RED
        p.rectangle((x, y, x + round(width * hp / 80), y + 20), ink)
    for n in range(1, 8):
        a = x + round(width * n / 8)
        p.line((a, y, a, y + 20), INK, 4)


def rush(frame, kind, tick):
    """Compare the two actual 39-damage hits with the final downing hit."""
    n = {"one": 1, "two": 2, "three": 3}[kind]
    im = paper().copy()
    im.paste(isolate(frame, (829, 299), (1188, 833), 381), (677, 120))
    type_line(im, 704, 971, "GAME CAPTURE    /    ENEMY POWER 45", 24, STEEL)
    headline(im, 42, 151, "HEAVY PATROL", 101, PAPER, 565)
    _history(im, THIRD[:n], n)
    hp = max(0, 80 - 39 * (n - int(tick < 9)))
    colour = RED if hp <= 2 else MINT
    type_line(im, 73, 707, "INDIGO   /   HP", 33, STEEL)
    headline(im, 47, 765, f"{hp:02}" if hp else "DOWN", 149, colour, 537)
    if hp:
        type_line(im, 310, 835, "/ 80", 44, STEEL)
    _health(im, hp, 76, 939, 510)
    return im


def swap(frame, other, i):
    """Align both impacts using their cue ticks and the same two-phase prefix."""
    im = paper().copy()
    type_line(
        im,
        80,
        143,
        "01   RUSH    >    02   BLACKOUT    >    03   CHOOSE AGAIN",
        35,
        PAPER,
    )
    for n, (path, source) in enumerate([(THIRD, other), (ALTERNATE, frame)]):
        x = 70 + n * 912
        im.paste(isolate(source, (828, 292), (864, 530), 412), (x, 300))
        ink = PLAN_COLOUR[path[-1]]
        bar(im, x, 232, 358, 84, ink)
        label(im, (x + 34, 250), path[-1].upper(), 54, INK)
        if i < 88:
            words, shade = "INDIGO    02 HP", PAPER
        elif n == 0:
            words, shade = "00 HP   /   DOWN", RED
        elif i < 152:
            words, shade = "RIFLE DISABLED", MINT
        else:
            words, shade = "37 HP   /   MED KIT +35", MINT
        headline(im, x + 6, 857, words, 75, shade, 835)
        hp = 2 if i < 88 else (0 if n == 0 else (37 if i >= 152 else 2))
        _health(im, hp, x, 954, 863)
    return im
