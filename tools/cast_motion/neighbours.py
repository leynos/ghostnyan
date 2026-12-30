"""Night shift gestures measured from the first two plates and the sentry detail."""

import math

from .workshop import AMBER, Pivot, clock


def luz(r):
    """Lean on the trolley, peering over the top of the shopping."""
    r.pivot_part(
        [(11, 27), (15, -2), (49, -2), (45, 21), (31, 15), (24, 25)],
        (30, 19),
        Pivot(degrees=-8 * r.load),
    )
    r.pivot_part(
        [(39, 54), (48, 42), (61, 43), (62, 55), (51, 59)],
        (53, 58),
        Pivot(degrees=4 * r.swing),
    )


def june(r):
    """Counter-rotate the two tape reels beneath June's hand at the headphones."""
    for i, centre in enumerate(((9, 62), (19, 66))):
        r.spot(centre, (4, 4), "#453450")
        r.spindle(centre, ((3, 3), 3, (1 - 2 * i) * r.phase / 3), ("#d1bfb4", 1))
    r.pivot_part(
        [(42, 25), (50, 22), (62, 34), (62, 48), (51, 45), (49, 35)],
        (49, 27),
        Pivot(degrees=5 * r.swing),
    )


def han(r):
    """Balance the closed umbrella over the shoulder with the handle out behind."""
    r.pivot_part(
        [
            (-3, -3),
            (16, -3),
            (23, 9),
            (29, 9),
            (31, 18),
            (23, 20),
            (8, 23),
            (8, 13),
            (-3, 13),
        ],
        (27, 16),
        Pivot(degrees=7 * r.swing),
    )


def bess(r):
    """Work each jaw of the tongs about the far rivet."""
    r.pivot_part(
        [(50, 71), (60, 71), (73, 80), (73, 87), (52, 76)],
        (51, 74),
        Pivot(degrees=-7 * r.load),
    )
    r.pivot_part(
        [(49, 76), (55, 78), (68, 87), (67, 94), (51, 87)],
        (51, 76),
        Pivot(degrees=8 * r.load),
    )


def mint(r):
    """The free end of the tail flicks up behind the stacked signs."""
    r.pivot_part(
        [(0, 45), (20, 45), (17, 53), (13, 57), (14, 80), (-3, 78)],
        (15, 49),
        Pivot(degrees=-14 * math.sin(r.phase + 0.3)),
    )
    r.pivot_part(
        [(14, 53), (24, 45), (28, 47), (24, 55), (20, 68), (15, 68)],
        (24, 50),
        Pivot(degrees=8 * r.swing),
    )


def rusk(r):
    """Hold the reel steady and let the unspooled tape catch the air."""
    r.pivot_part(
        [(28, 64), (35, 61), (61, 75), (61, 97), (37, 88), (35, 76)],
        (30, 65),
        Pivot(degrees=12 * r.swing, backing=1),
    )
    r.spot(clock((15, 44), (5, 6), r.phase), (1, 1), "#ec8358")


def singh(r):
    """Dip the lamp against its mounting bracket without disturbing the helmet."""
    r.pivot_part(
        [(-2, 0), (27, -2), (42, 12), (38, 32), (34, 40), (0, 44)],
        (29, 32),
        Pivot(degrees=-9 * r.load, backing=4),
    )


def choir(r):
    """The three microphones turn in sequence."""
    for i, (points, hub) in enumerate(
        (
            ([(-2, 12), (22, 11), (26, 32), (6, 43), (-2, 36)], (15, 33)),
            ([(17, -2), (42, -2), (43, 18), (35, 28), (22, 25)], (31, 23)),
            ([(41, 1), (64, 1), (61, 28), (52, 32), (43, 22)], (49, 25)),
        )
    ):
        r.pivot_part(
            points, hub, Pivot(degrees=12 * math.sin(r.phase - 1.45 * i), backing=1)
        )


def skip(r):
    """Balance on the skates while swinging the long retrieval hook at the wrist."""
    r.pivot_part(
        [(60, 45), (66, 42), (92, 62), (92, 76), (71, 80), (71, 62)],
        (64, 48),
        Pivot(degrees=12 * r.swing),
    )
    r.pivot_part(
        [(-2, 21), (16, 16), (22, 19), (20, 28), (-2, 40)],
        (17, 21),
        Pivot(degrees=-5 * r.swing),
    )


def albion(r):
    """Feed a perforated receipt through the slot, then fold the end back."""
    r.pivot_part(
        [(16, 85), (28, 87), (22, 104), (12, 99)],
        (21, 87),
        Pivot(degrees=8 * r.swing, shift=(0, 4 * r.load), backing=4),
    )
    for i in (0, 3, 6):
        y = 86 + (i + r.tick) % 9
        r.line([(17, y), (22, y + 1)], "#927d70")


def mop(r):
    """Aim the periscope, then revolve the brushes contrary to one another."""
    r.pivot_part(
        [(18, 17), (19, -2), (36, -2), (35, 17)], (25, 15), Pivot(degrees=14 * r.swing)
    )
    for direction, centre in ((1, (19, 43)), (-1, (38, 39))):
        r.spindle(centre, ((8, 3), 5, direction * r.phase * 0.4), ("#9e8571", 1))


def concertina(r):
    """The far end of each bellow follows the movement of the hound's neck."""
    stroke = round(4 * r.load)
    r.pivot_part(
        [
            (34, 27),
            (47, 23),
            (72, 47),
            (72, 68),
            (49, 68),
            (44, 53),
            (40, 43),
            (31, 35),
        ],
        (35, 29),
        Pivot(degrees=-6 * r.load, shift=(stroke, 0), backing=4),
    )
    for i in range(5):
        x = 24 + (3 + stroke / 5) * i
        y = 22 + 2.4 * i
        r.line([(x, y + 10), (x + 2, y + 3), (x + 6, y)], "#662126", 2)
        r.line([(x + 1, y + 8), (x + 3, y + 3), (x + 5, y + 2)], "#c75943")


def gilt(r):
    """Turn four counter-rotating fans and carry the camera cradle below them."""
    for i, centre in enumerate(((11, 19), (20, 5), (54, 5), (62, 19))):
        r.spindle(centre, ((7, 3), 3, (1 - 2 * (i % 2)) * r.phase), ("#786360", 1))
    r.spot((40 + r.swing * 2, 38), (1, 1), "#f36e46")
    r.pivot = (r.pivot[0] + round(r.swing), r.pivot[1] + round(3 * math.cos(r.phase)))


def courier(r):
    """The locker on the driver's right oscillates against its hinge."""
    r.pivot_part(
        [(-1, 30), (18, 26), (18, 49), (-1, 58)], (17, 39), Pivot(degrees=6 * r.swing)
    )
    r.pivot_part(
        [(48, 20), (67, 24), (68, 54), (49, 51)], (49, 37), Pivot(degrees=-6 * r.swing)
    )
    r.spot((22 + r.swing * 2, 4), (1, 2), "#ffeb99")


def siphon(r):
    """Balance the claws over the marked ends of a cable."""
    r.pivot_part(
        [(26, 59), (38, 54), (72, 76), (68, 93), (34, 87)],
        (40, 63),
        Pivot(degrees=9 * r.swing),
    )
    r.pivot_part(
        [(93, 44), (107, 55), (100, 86), (76, 87), (74, 70)],
        (93, 53),
        Pivot(degrees=-12 * r.load),
    )
    r.spot(clock((56, 21), (13, 16), r.phase), (2, 2), AMBER)


def witness(r):
    """Pivot the visor with the hand that holds the binoculars."""
    r.pivot_part(
        [(27, -2), (60, -2), (61, 29), (48, 30), (38, 25), (31, 20), (24, 13)],
        (33, 22),
        Pivot(degrees=-8 * r.swing),
    )
    r.spot((48, 12 + 2 * r.swing), (1, 1), "#f16037")


def pilot(r):
    """Keep the pilot jet blue at the base while the free flame wavers."""
    r.pivot_part(
        [(36, 40), (64, 39), (87, 49), (87, 70), (58, 67), (48, 59), (45, 57)],
        (40, 49),
        Pivot(degrees=4 * r.swing),
    )
    x, y = 81, 63 - 3 * r.swing
    r.line(
        [(x, y), (x + 1, y - 4), (x + 2 + r.swing * 2, y - 7 - 2 * r.load)], AMBER, 2
    )
    r.line([(x, y), (x + 1, y - 3)], "#a9dbfa", 2)


STREET = {
    1: luz,
    2: june,
    3: han,
    4: bess,
    5: mint,
    6: rusk,
    7: singh,
    8: choir,
    9: skip,
    10: albion,
    11: mop,
    12: concertina,
    13: gilt,
    14: courier,
    15: siphon,
    25: witness,
    28: pilot,
}
