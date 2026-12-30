"""Tenant gestures, carried tools and workshop hands in the two Still Here plates."""

import math

from .workshop import AMBER, DARK, Pivot, clock


def desmond(r):
    """Draw the cactus towards the lapel and look down at its pink flower."""
    r.pivot_part(
        [(36, 23), (54, 15), (56, 48), (45, 54), (36, 42)],
        (43, 45),
        Pivot(degrees=9 * r.load, shift=(-r.load, 0), backing=4),
    )
    r.pivot_part(
        [(3, -1), (39, -1), (39, 18), (29, 23), (9, 19)],
        (24, 20),
        Pivot(degrees=-5 * r.load),
    )


def carmen(r):
    """A three-finger roll on the tin before waiting for an answer."""
    for i in range(3):
        y = 30 - (3 if r.tick == 2 * i else 1 if r.tick == 2 * i + 1 else 0)
        r.line([(31 + i * 2, 35), (33 + i * 2, y)], "#733722", 2)
        r.line([(31 + i * 2, 34), (33 + i * 2, y)], "#e9a765")
    r.pivot_part(
        [(11, 0), (45, -2), (45, 19), (34, 25), (25, 19), (20, 18)],
        (30, 19),
        Pivot(degrees=-4 * r.load),
    )


def edie(r):
    """Tip the board towards the reader. The walking stick stays put."""
    r.pivot_part(
        [(12, 18), (29, 18), (42, 29), (30, 50), (20, 48), (10, 40)],
        (22, 46),
        Pivot(degrees=8 * r.load, backing=4),
    )


def rafa(r):
    """Slide the free hand across the flour-dusted apron."""
    r.pivot_part(
        [(1, 35), (15, 38), (26, 59), (17, 67), (3, 55)],
        (10, 43),
        Pivot(degrees=10 * r.load, shift=(r.load, 0), backing=4),
    )


def kit(r):
    """Adjust the sunglasses above the bridge of the nose."""
    r.pivot_part(
        [(15, 6), (26, 2), (37, 8), (36, 22), (29, 25), (24, 17)],
        (24, 20),
        Pivot(degrees=6 * r.swing),
    )
    r.pivot_part(
        [(23, 45), (34, 20), (59, 24), (48, 56)],
        (40, 46),
        Pivot(degrees=5 * r.load, backing=5),
    )


def gurdeep(r):
    """Rock the telescopic handle as the suitcase stands upright on the rollers."""
    r.pivot_part(
        [(-3, 64), (19, 57), (19, 39), (35, 44), (39, 64), (30, 95), (0, 98)],
        (11, 96),
        Pivot(degrees=3 * r.load, backing=3),
    )


def darlene(r):
    """Lift the carrier by its handle with her elbow taking the weight."""
    r.pivot_part(
        [
            (48, 34),
            (64, 39),
            (76, 52),
            (74, 91),
            (49, 91),
            (46, 72),
            (39, 65),
            (39, 50),
        ],
        (50, 43),
        Pivot(degrees=3 * r.load, shift=(0, -3 * r.load), backing=4),
    )


def mei(r):
    """Settle the loaves inside the shopping bag while the wheels stay planted."""
    r.pivot_part(
        [(37, 47), (43, 34), (60, 32), (67, 48), (45, 54)],
        (47, 49),
        Pivot(degrees=7 * r.swing, shift=(0, r.load)),
    )
    r.pivot_part(
        [(26, 31), (40, 29), (44, 40), (34, 41), (25, 40)],
        (26, 35),
        Pivot(degrees=7 * r.swing),
    )


def nico(r):
    """Hitch the bedroll with both shoulders and tighten the short straps."""
    face = r.image.copy()
    r.pivot_part(
        [(-2, 12), (32, 5), (65, 6), (66, 29), (51, 31), (25, 25), (-2, 36)],
        (41, 22),
        Pivot(degrees=3 * r.swing, shift=(0, -3 * r.load), backing=3),
    )
    r.restore(face, [(33, 0), (50, -2), (52, 18), (49, 27), (33, 23), (30, 12)])


def val(r):
    """Rock the chair on the rims, with the casters planted on the same tile."""
    r.spot((12, 58), (9, 14), "#4b3430")
    angle = r.swing * 0.45
    r.spindle((12, 58), ((9, 14), 8, angle), ("#dc712e", 1))
    r.line([(12, 58), clock((12, 58), (9, 14), angle)], AMBER, 2)
    r.spot((12, 58), (2, 2), "#89604a")
    r.pivot_part(
        [(6, 23), (16, 28), (13, 44), (7, 43)], (12, 27), Pivot(degrees=-7 * r.swing)
    )


def noor(r):
    """Tap the folders against the opposite palm twice in quick succession."""
    raise_file = (0, 2, 4, 1, 0, 2, 3, 0, 0, 0, 0, 0)[r.tick]
    r.pivot_part(
        [(36, 34), (40, 18), (57, 17), (56, 44), (39, 45)],
        (43, 43),
        Pivot(degrees=4 * r.swing, shift=(0, -raise_file), backing=4),
    )


def inez(r):
    """The coiled cable follows her wrist as she checks the fastening."""
    r.pivot_part(
        [(0, 51), (15, 49), (30, 53), (28, 75), (1, 74)],
        (10, 55),
        Pivot(degrees=9 * r.swing, backing=4),
    )
    r.pivot_part(
        [(40, 66), (56, 57), (74, 59), (74, 90), (42, 81)],
        (56, 60),
        Pivot(degrees=-4 * r.swing, backing=3),
    )


def maud(r):
    """Swing the low lantern about its wire handle like a pendulum."""
    r.pivot_part(
        [(54, 42), (64, 41), (72, 54), (72, 78), (52, 79), (52, 54)],
        (59, 42),
        Pivot(degrees=12 * r.swing, backing=1),
    )


def ken(r):
    """Point along the platform, rotating about the hand holding the baton."""
    r.pivot_part(
        [(46, 36), (55, -1), (66, -1), (64, 32), (50, 39)],
        (50, 35),
        Pivot(degrees=-21 * r.load, backing=1),
    )


def odette(r):
    """Tap twice with the jaw end and lift back to the mark."""
    lift = (0, 1, 2, 5, 8, 0, 2, 7, 0, 0, 0, 0)[r.tick]
    r.pivot_part(
        [(26, 51), (56, 23), (70, 20), (71, 46), (48, 48), (29, 58)],
        (27, 55),
        Pivot(degrees=lift, backing=4),
    )


def blink(r, centres, closed):
    for x, y in centres:
        r.spot((x, y), (2, 2), DARK)
        if closed:
            r.line([(x - 1, y), (x + 1, y)], "#995c2d")
        else:
            r.spot((x, y), (1, 1), AMBER)


def ada(r):
    """Turn the brass brake valve in its oblique plane, then blink."""
    centre = (27, 18)
    r.spot(centre, (14, 12), "#442b1c")
    angle = r.load * math.pi / 2
    r.spindle(centre, ((15, 12), 5, angle), ("#c88c3e", 3))
    for i in range(5):
        edge = clock(centre, (15, 12), angle + math.tau * i / 5)
        r.line([centre, edge], AMBER)
    r.spot(centre, (4, 4), "#986331")
    r.spot((26, 17), (2, 2), "#e6ac64")
    blink(r, ((69, 38), (77, 37)), r.tick == 7)


def tine(r):
    """Slide a pair of forks down the mast while the operator waves."""
    r.pivot_part(
        [(37, 36), (54, 34), (53, 50), (80, 54), (80, 69), (39, 59)],
        (45, 48),
        Pivot(shift=(0, 6 * r.load), backing=4),
    )
    r.pivot_part(
        [(6, 59), (14, 54), (27, 65), (24, 76), (9, 69)],
        (12, 59),
        Pivot(degrees=17 * r.swing),
    )
    blink(r, ((23, 24), (28, 24)), r.tick == 2)


def bolero(r):
    """Test the pressure of both curved jaws against the cylinder."""
    r.pivot_part(
        [(38, 57), (52, 58), (55, 67), (93, 70), (92, 85), (46, 82), (37, 71)],
        (42, 60),
        Pivot(degrees=-4 * r.load, backing=4),
    )
    r.pivot_part(
        [(122, 39), (139, 53), (141, 85), (119, 85), (119, 68), (127, 65)],
        (129, 52),
        Pivot(degrees=5 * r.load, backing=3),
    )
    blink(r, ((76, 16), (84, 15)), r.tick == 10)


def finch(r):
    """Close the long thumb against each finger, then open the palm."""
    r.pivot_part(
        [(48, 56), (54, 51), (61, 56), (53, 73), (46, 73)],
        (54, 55),
        Pivot(degrees=20 * r.load),
    )
    for i in range(3):
        x = 59 + i * 5
        angle = -10 * max(0, math.sin(r.phase - i * 0.8))
        r.pivot_part(
            [(x, 63), (x + 5, 66), (x + 6, 87), (x - 6, 83)],
            (x + 2, 66),
            Pivot(degrees=angle),
        )


def pip(r):
    """Scan left to right and fold the suitcase handle flat."""
    r.pivot_part(
        [(8, -1), (26, -1), (22, 6), (9, 9)], (17, 6), Pivot(shift=(0, 2 * r.load))
    )
    for x, y in ((23, 14), (27, 13)):
        r.spot((x, y), (2, 2), DARK)
        r.line(
            [(x + r.swing - 1, y), (x + r.swing + 1, y)], AMBER, 1 if r.tick == 7 else 2
        )


TENANTS = {
    41: desmond,
    42: carmen,
    43: edie,
    44: rafa,
    45: kit,
    46: gurdeep,
    47: darlene,
    48: mei,
    49: nico,
    50: val,
    51: noor,
    52: inez,
    53: maud,
    54: ken,
    55: odette,
    56: ada,
    57: tine,
    58: bolero,
    59: finch,
    60: pip,
}
