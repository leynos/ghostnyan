"""Pair the lowered and shouldered positions without exchanging the planted feet."""

import hashlib
import json
from functools import cache
from pathlib import Path

from field_turns import HEIGHT, STANCES, WIDTH, register
from PIL import Image

from .paint import point, shift
from .wardrobe import cell_at, source

ROOT = Path(__file__).parent
# Offsets in field pixels after comparing contact and belt lines, east clockwise.
# The bearer with the tall white shield has a third key between the two extremes.
CORRECTIONS = {
    "21": (0, 0, 1, 0, -1, 0, 0, 0),
    "22": (1, 0, 0, 0, -1, 0, 0, 1),
    "23": (0, 0, 0, 0, 1, 0, 1, 0),
    "26": (0, 0, 0, 1, 2, -1, 0, -1),
    "26-mid": (0, 0, 0, 0, 0, 0, 0, 0),
    "27": (2, 1, -1, -2, 0, 1, -1, -1),
    "29": (2, 0, 0, -1, -1, 0, 0, 0),
    "22-shield": (-2, 1, 2, 2, 0, 1, -1, -2),
}


def pack(directory):
    """Require the matching approved source and recheck all eight gutters."""
    index = json.loads((ROOT / "aim.json").read_text(encoding="utf-8"))
    if list(index) != list(CORRECTIONS):
        raise ValueError("the firing keys have changed order")
    page = Image.new("RGBA", (WIDTH * 8, HEIGHT * len(index)))
    for row, (key, entry) in enumerate(index.items()):
        path = directory / f"{entry['source']}.png"
        if hashlib.sha256(path.read_bytes()).hexdigest() != entry["accepted"]:
            raise ValueError(f"check firing pose for {key}")
        name = entry["character"]
        with Image.open(path) as art:
            poses = register(art.convert("RGBA"), name, dict(STANCES)[name])
            for view, cell in enumerate(poses):
                page.paste(cell, (WIDTH * view, HEIGHT * row))
    return page


@cache
def sheet():
    with Image.open(ROOT / "aim.png") as page:
        return page.convert("RGBA")


@cache
def raised(name, view):
    """Use the original kit below the seam, including boots and their placement."""
    row = list(CORRECTIONS).index(name)
    x = CORRECTIONS[name][view]
    art = shift(cell_at(sheet(), row, view), x, 0)
    old = source(name.removesuffix("-mid"), view)
    # Belt ammunition hangs to the knee. The pistol has to clear the thigh first.
    seam = {"26": 26, "26-mid": 26, "22-shield": 10, "27": 13}.get(name, 39)
    y = point(0, seam)[1]
    art.paste(old.crop((0, y, old.width, old.height)), (0, y))
    return art


def release(name, view, tick):
    """Select the planted key and the pitch of the arm about the shoulder."""
    if name not in CORRECTIONS or tick in (0, 7):
        return None
    if name == "26" and tick in (1, 6):
        return raised("26-mid", view), 0, 0
    pitch = (0, -14, -5, 0, 6, 1, -11, 0)[tick]
    drop = (0, 4, 1, 0, -2, 0, 4, 0)[tick]
    return raised(name, view), pitch, drop


def southwest_guard():
    """Keep the planted southwest guard and take the lift from the opposite view."""
    from choreograph import PAGES, SIDE, TARGET

    # The original southwest take lights the holster and has no raised rifle.
    # The opposite shoulder reaches the correct belt seam seven pixels earlier.
    count = PAGES["shoot"]
    row = Image.new("RGBA", (SIDE * count, SIDE))
    with Image.open(TARGET / "guard-shoot.png") as page:
        art = page.convert("RGBA")
    ready = art.crop((0, 3 * SIDE, SIDE, 4 * SIDE))
    for tick in range(count):
        left = SIDE * tick
        pose = ready.copy()
        if 0 < tick < count - 1:
            upper = art.crop((left, SIDE, left + SIDE, SIDE + 63))
            layer = upper.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
            pose.paste((0, 0, 0, 0), (0, 0, SIDE, 63))
            pose.paste(layer, (-7, 0))
        row.paste(pose, (left, 0))
    return row
