"""Register climbing coats, slung weapons and separate handholds for the ladder."""

import hashlib
import json
import math
from functools import cache
from pathlib import Path

from field_cast import scale
from field_turns import HEIGHT as ROW
from field_turns import STANCES
from field_turns import WIDTH as CELL
from PIL import Image

from .paint import ORIGIN, Surface, board, piece, point, sample, shift
from .slings import attach
from .wardrobe import SUITS
from .wardrobe import sheet as bearing_sheet

ROOT = Path(__file__).parent
GROUPS = (("21", "22", "23"), ("24", "27", "29"), ("26", "22-shield", "30"))
HEIGHTS = (111, 117, 119, 116, 124, 116, 119, 118, 137)
WIDTH, HEIGHT = 128, 160
PIVOT = (64, 144)


def briefs(output):
    """Print three north-east profiles with space for the wider shields and cannons."""
    output.mkdir(parents=True)
    templates = json.loads((ROOT / "rungs.json").read_text(encoding="utf-8"))
    names = [name for name, _ in STANCES]
    for i, actors in enumerate(GROUPS, 1):
        width = CELL if i == 3 else 120
        page = Image.new("RGBA", (3 * width, ROW))
        for column, name in enumerate(actors):
            x = 7 * CELL + (CELL - width) // 2
            y = ROW * names.index(name)
            source = bearing_sheet().crop((x, y, x + width, y + ROW))
            page.paste(source, (column * width, 0))
        pic = page.resize((page.width * 4, page.height * 4), Image.Resampling.NEAREST)
        pic.save(output / f"reference-{i}.png")
        description = templates[str(i)]["description"]
        (output / f"{i}.txt").write_text(description, encoding="utf-8")


def accepted_take(directory, index, row, actors):
    """Read only the approved take for a row of ladder costumes."""
    path = directory / f"{row + 1}.png"
    if hashlib.sha256(path.read_bytes()).hexdigest() != index[str(row + 1)]["accepted"]:
        raise ValueError(f"check source and handholds for {actors}")
    with Image.open(path) as original:
        return original.convert("RGBA")


def ladder_body(image, col, name, height):
    """Crop a figure only after confirming a clear gutter on all sides."""
    box = (col * image.width // 3, 0, (col + 1) * image.width // 3, image.height)
    cutout = image.crop(box)
    bounds = cutout.getchannel("A").point(lambda a: 255 if a > 16 else 0).getbbox()
    if not bounds:
        raise ValueError(f"bad ladder gutter for {name}: {bounds}")
    if min(*bounds[:2], cutout.width - bounds[2], cutout.height - bounds[3]) < 2:
        raise ValueError(f"bad ladder gutter for {name}: {bounds}")
    return scale(cutout.crop(bounds), height)


def pack(directory):
    """Pack first poses separately so the field build needs no online requests."""
    page = Image.new("RGBA", (WIDTH * 3, HEIGHT * 3))
    index = json.loads((ROOT / "rungs.json").read_text(encoding="utf-8"))
    for row, actors in enumerate(GROUPS):
        image = accepted_take(directory, index, row, actors)
        for col, name in enumerate(actors):
            body = ladder_body(image, col, name, HEIGHTS[row * 3 + col])
            x = col * WIDTH + PIVOT[0] - body.width // 2
            y = row * HEIGHT + PIVOT[1] - body.height
            page.paste(body, (x, y))
    return page


@cache
def sheet():
    """Use one offline sheet for all nine human ladder costumes."""
    with Image.open(ROOT / "rungs.png") as page:
        return page.convert("RGBA")


def climbing(name):
    row, col = next(
        (i, group.index(name)) for i, group in enumerate(GROUPS) if name in group
    )
    x, y = col * WIDTH, row * HEIGHT
    image = board()
    image.paste(
        sheet().crop((x, y, x + WIDTH, y + HEIGHT)),
        (ORIGIN[0] - PIVOT[0], ORIGIN[1] - PIVOT[1]),
    )
    return image


# Hip, far and near shoulders, near elbow and fist, far fist, helmet crown.
# Coordinates are measured above the travelling ground pivot of each cutout.
JOINTS = {
    "21": ((-6, 45), (-10, 74), (4, 72), (10, 67), (15, 80), (-4, 106), 96),
    "22": ((-6, 46), (-12, 80), (9, 75), (16, 68), (21, 84), (-3, 112), 100),
    "23": ((-7, 45), (-11, 82), (3, 73), (12, 68), (20, 84), (-4, 114), 102),
    "24": ((-4, 47), (-7, 78), (10, 72), (17, 68), (22, 82), (4, 112), 97),
    "27": ((-8, 51), (-16, 91), (8, 82), (17, 74), (23, 91), (-6, 120), 106),
    "29": ((-6, 44), (-15, 82), (3, 72), (12, 68), (15, 82), (-3, 111), 97),
    "26": ((-5, 45), (-13, 86), (8, 78), (16, 73), (22, 86), (-5, 114), 102),
    "22-shield": ((-7, 44), (-10, 82), (5, 77), (12, 73), (19, 85), (-2, 113), 101),
    "30": ((-7, 50), (-12, 98), (12, 91), (24, 85), (33, 103), (-1, 132), 118),
}


@cache
def harness(name):
    """Detach the near sleeve, keeping the far shoulder behind the helmet."""

    body = climbing(name)
    (a, h), _, (u, v), elbow, hand, far, crown = JOINTS[name]
    hem = [(-55, h), (a + 9, h), (a + 9, h + 16)]
    if name == "24":
        hem = [(-46, 12), (-2, 12), (11, h + 16)]
    if name == "26":
        hem = [(-34, 40), (-14, 40), (-12, h), (8, h), (9, h + 15)]
    if name == "22-shield":
        hem = [(-47, h), (-8, h), (-6, 34), (-2, 34), (3, h + 15)]
    if name == "30":
        hem = [(-62, 12), (1, 15), (11, 55), (13, h + 18)]
    loop = [(-55, crown), *hem, (u + 9, v - 8), (u + 6, v + 5), (u + 3, crown)]
    trunk = piece(body, loop)
    # Keep the hood, helmet and pack beneath the opening for the far sleeve.
    border = {
        "21": -10,
        "22": -8,
        "23": -7,
        "24": -9,
        "26": -7,
        "27": -9,
        "29": -9,
        "30": -10,
        "22-shield": -8,
    }[name]
    sleeve_cut = piece(
        trunk,
        [
            (border - 11, crown + 1),
            (border + 5, crown + 1),
            (border, crown - 7),
            (border - 7, crown - 11),
        ],
    )
    from PIL import ImageChops

    trunk.putalpha(
        ImageChops.subtract(trunk.getchannel("A"), sleeve_cut.getchannel("A"))
    )
    radius = 4 if name == "24" else 5
    arm = sample(body, (u, v), elbow, radius)
    sleeve = sample(body, elbow, hand, radius)
    x, y = point(*far)
    glove = body.crop((x - 5, y - 5, x + 6, y + 6))
    attach(trunk, name)
    return trunk, arm, sleeve, glove


def grip(high, t):
    """Hold the rung for half a cycle, then reach up two rungs to the next grip."""
    x, y = high
    phase = t % 12
    height = y - 32 * phase / 6
    if phase > 6:
        progress = (phase - 6) / 6
        height += 64 * progress**2 * (3 - 2 * progress)
        x -= 4 * math.sin(math.pi * progress)
    return x, height


def arm(name, near, t, lowered):
    """Fold the elbow towards the viewer as each glove takes its turn."""
    _, back, shoulder, _, (x, y), far, _ = JOINTS[name]
    _, plate, sleeve, glove = harness(name)
    start = shoulder if near else back
    end = grip((x, y + 18) if near else far, t + (6 if near else 0))
    end = (end[0], end[1] + lowered)
    radius = 5.8 if name in ("27", "30") else 4.7
    length = max(32, far[1] - back[1] + 4)
    dx, dy = end[0] - start[0], end[1] - start[1]
    bend = math.sqrt(max(0, length**2 - dx**2 - dy**2)) / 2
    centre = (
        start[0] + dx * 0.6 - bend * 0.34,
        start[1] + dy / 2 - bend * 0.69,
        1 + bend * 0.6,
    )
    canvas = Surface()
    canvas.link(((*start, 0), centre), (radius * 1.1, radius * 0.88), plate)
    canvas.link((centre, (*end, 1)), (radius * 0.89, radius * 0.74), sleeve)
    ink = canvas.raster()
    u, v = point(*end)
    ink.alpha_composite(glove, (u - 5, v - 5))
    return ink


def climb(name, tick, lowered):
    """Keep one hand on the ladder while the other reaches past it."""
    (x, h), *_ = JOINTS[name]
    ink = arm(name, False, tick, lowered)
    ink.alpha_composite(harness(name)[0])
    ink.alpha_composite(arm(name, True, tick, lowered))
    return shift(ink, -x - 2, h - SUITS[name].body.height + lowered)
