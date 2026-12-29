"""Secure each loose weapon on a climbing harness, clear of the working hands."""

from PIL import ImageDraw, ImageEnhance

from .paint import piece, point, shift, turn
from .wardrobe import source

# The turntable's east profile exposes the receiver, drum, stock and muzzle.
# A carrying loop and the toe of the stock sit behind the salvaged profile.
ARMS = {
    "21": (
        [
            (8, 65),
            (21, 67),
            (32, 60),
            (29, 54),
            (20, 55),
            (17, 48),
            (13, 49),
            (12, 57),
            (7, 58),
        ],
        (11, 60),
        (-13, 57),
        118,
    ),
    "22": (
        [
            (11, 68),
            (30, 62),
            (45, 55),
            (43, 50),
            (24, 51),
            (22, 43),
            (18, 44),
            (17, 53),
            (10, 54),
        ],
        (15, 59),
        (-20, 60),
        122,
    ),
    "23": (
        [(9, 66), (24, 65), (46, 61), (44, 53), (25, 52), (12, 57)],
        (14, 61),
        (-20, 57),
        108,
    ),
    "27": (
        [(10, 69), (23, 69), (30, 62), (56, 62), (57, 52), (10, 51)],
        (14, 59),
        (-22, 51),
        113,
    ),
    "29": (
        [
            (9, 72),
            (29, 71),
            (41, 68),
            (41, 58),
            (30, 58),
            (29, 50),
            (19, 50),
            (19, 62),
            (9, 62),
        ],
        (15, 66),
        (-15, 60),
        112,
    ),
}

# The broad outer face points south-west when the wearer faces a ladder.
PANELS = {
    "22-shield": (
        [
            (-8, 64),
            (-2, 71),
            (20, 72),
            (24, 67),
            (24, 32),
            (21, 29),
            (21, 13),
            (1, 11),
            (1, 31),
            (-8, 32),
        ],
        (-27, -20),
    ),
    "26": (
        [(1, 78), (29, 87), (33, 85), (35, 16), (30, 12), (8, 8), (2, 11)],
        (-36, -9),
    ),
}


def pack_weapon(name):
    """Turn the assembly about the breech, without rescaling its length."""
    loop, (x, y), (u, v), angle = ARMS[name]
    weapon = piece(source(name, 0), loop)
    draw = ImageDraw.Draw(weapon)
    draw.line([point(x + 1, y), point(x - 12, y)], fill="#191620", width=5)
    draw.line([point(x + 1, y + 1), point(x - 12, y + 1)], fill="#665851", width=2)
    draw.line([point(x - 12, y + 2), point(x - 12, y - 5)], fill="#20191b", width=4)
    draw.line([point(x - 12, y + 1), point(x - 12, y - 4)], fill="#8e7662")
    return turn(weapon, (x, y), angle, (u - x, v - y))


def attach(trunk, name):
    """Rainbird and Vale already have stowed barrels on their climbing plates."""
    if name in PANELS:
        outline, offset = PANELS[name]
        shield = piece(source(name, 3), outline)
        trunk.alpha_composite(shift(shield, *offset))
    if name in ARMS:
        _, _, (x, y), _ = ARMS[name]
        trunk.alpha_composite(ImageEnhance.Brightness(pack_weapon(name)).enhance(0.88))
        draw = ImageDraw.Draw(trunk)
        for dy in (0, 11):
            loop = [point(x - 6 - dy * 0.3, y + dy), point(x + 3, y + dy - 3)]
            draw.line(loop, fill="#271c1a", width=3)
            draw.line(loop, fill="#967352")
