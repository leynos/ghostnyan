"""Select unoccluded armour and register each belt and overhanging accessory."""

from dataclasses import dataclass
from functools import cache

from field_cast import ART
from field_turns import FOOT, HEIGHT, STANCES, WIDTH
from PIL import Image

from .paint import ORIGIN, Fabric, board, piece
from .stride import Body


@cache
def sheet():
    """The eight registered bearings remain the identity source for every action."""
    with Image.open(ART / "turns.png") as page:
        return page.convert("RGBA")


@cache
def source(name, view):
    index = next(i for i, (key, _) in enumerate(STANCES) if key == name)
    return cell_at(sheet(), index, view)


def cell_at(page, index, view):
    """Give a turn or a raised weapon the same point between the planted boots."""
    x, y = WIDTH * view, HEIGHT * index
    cell = page.crop((x, y, x + WIDTH, y + HEIGHT))
    canvas = board()
    canvas.paste(cell, (ORIGIN[0] - FOOT[0], ORIGIN[1] - FOOT[1]))
    return canvas


@dataclass(frozen=True)
class Suit:
    """Hip height, leg radius and spread are independent of the head and weapons."""

    body: Body
    scan: tuple
    cuts: tuple
    role: str = "guard"

    def fabric(self, name):
        view, hip, knee, ankle = self.scan
        return Fabric.scan(source(name, view), self.body, (hip, knee, ankle))

    def jacket(self, name, view, art=None):
        seam = self.cuts[view]
        if isinstance(seam, int):
            seam = [(-100, seam), (100, seam)]
        polygon = [(-110, 155), *seam, (110, 155)]
        ink = source(name, view) if art is None else art
        top = piece(ink, polygon)
        if name != "26":
            return top
        if art is not None:
            return top
        barrel = PISTOL[view]
        if barrel:
            left, right, height = barrel
            top.alpha_composite(
                piece(ink, [(left, 46), (left, height), (right, height), (right, 46)])
            )
        return top


def seam(y, *line):
    """Run along a belt with local dips behind a pouch, cape or shield."""
    return [(-110, y), *line, (110, y)]


def skirt(left, right, height=39):
    """Retain the split tail of a coat on either side of the knees."""
    return seam(
        height,
        (-63, 7),
        (left - 5, 9),
        (left, height),
        (right, height),
        (right + 6, 8),
        (64, 8),
    )


def shield(left, right, lower, height=40):
    return seam(height, (left, height), (left, lower), (right, lower), (right, height))


CLOAK = (
    seam(37, (-48, 8), (-20, 8), (3, 37)),
    skirt(-11, 14),
    skirt(-13, 15),
    skirt(-14, 12),
    seam(36, (3, 36), (10, 9), (51, 8)),
    seam(37, (-16, 35), (-8, 8), (9, 8), (11, 16), (22, 11), (40, 9)),
    seam(40, (-51, 9), (-11, 14), (-4, 8), (0, 13), (10, 10), (44, 11)),
    seam(39, (-48, 10), (-14, 12), (-4, 9), (12, 15), (16, 32)),
)
COAT = (
    seam(42, (-65, 9), (-15, 11), (1, 40)),
    skirt(-13, 20, 44),
    skirt(-14, 14, 40),
    skirt(-19, 12, 45),
    seam(40, (1, 40), (11, 13), (60, 7)),
    seam(41, (-16, 41), (-13, 12), (-2, 18), (18, 16), (43, 15)),
    seam(41, (-50, 11), (-8, 14), (0, 11), (11, 17), (44, 14)),
    seam(41, (-56, 18), (-24, 24), (-16, 14), (-4, 18), (11, 8), (17, 36)),
)
# The lowered pistol hangs past the belt on the side opposite the shield.
PISTOL = (
    (1, 13, 27),
    (-35, -20, 27),
    (-35, -19, 28),
    (-39, -22, 33),
    None,
    (24, 36, 37),
    (25, 41, 34),
    (26, 41, 32),
)
IVORY = (
    shield(20, 30, 10),
    shield(10, 38, 12),
    shield(4, 40, 8),
    shield(1, 36, 6),
    shield(-30, 1, 5),
    shield(-32, -20, 10),
    shield(-34, -26, 9),
    shield(-29, -18, 10),
)
SLATE = (
    shield(10, 31, 10),
    shield(9, 36, 9),
    shield(5, 31, 9),
    shield(-8, 25, 9),
    shield(-22, 10, 8),
    shield(-33, -17, 11),
    shield(-35, -23, 10),
    shield(16, 28, 10),
)
BELT = (
    shield(20, 30, 17),
    shield(2, 18, 14),
    shield(0, 8, 15),
    shield(-13, -1, 12),
    shield(-28, -17, 15),
    39,
    39,
    38,
)

SUITS = {
    "21": Suit(
        Body(40, 5.9, 7.2),
        (2, (-7, 40), (-12, 26), (-17, 7)),
        (33, 34, 36, 35, 33, 36, 37, 35),
    ),
    "22": Suit(
        Body(43, 7.3, 9.5),
        (2, (-10, 42), (-17, 24), (-21, 7)),
        (38, 39, 40, 39, 39, 39, 39, 38),
    ),
    "23": Suit(
        Body(43, 8.4, 10),
        (2, (-9, 42), (-16, 27), (-24, 6)),
        (38, 40, 39, 39, 38, 38, 38, 39),
    ),
    "24": Suit(Body(42, 5.2, 7.5), (2, (-8, 40), (-12, 28), (-15, 6)), CLOAK),
    "26": Suit(Body(43, 7.5, 9), (2, (-9, 40), (-11, 27), (-17, 7)), IVORY, "shield"),
    "27": Suit(Body(43, 8.9, 11), (2, (-13, 40), (-23, 25), (-30, 6)), BELT),
    "29": Suit(
        Body(42, 7.0, 8.2),
        (2, (-10, 39), (-16, 24), (-22, 6)),
        (36, 36, 35, 37, 35, 35, 36, 36),
    ),
    "30": Suit(Body(47, 9.7, 12), (2, (-9, 44), (-12, 30), (-19, 10)), COAT),
    "31": Suit(
        Body(25, 4.0, 11, True),
        (1, (-9, 25), (-17, 11), (-13, 4)),
        (21, 19, 19, 20, 22, 19, 20, 19),
        "walker",
    ),
    "39": Suit(
        Body(66, 4.6, 11, True),
        (2, (-11, 65), (-14, 35), (-18, 10)),
        (68, 66, 57, 67, 66, 66, 65, 66),
        "walker",
    ),
    "22-shield": Suit(
        Body(43, 7.3, 9.5), (2, (-9, 41), (-12, 25), (-16, 7)), SLATE, "shield"
    ),
}
