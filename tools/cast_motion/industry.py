"""Mechanical work cycles with independent turrets, cables and projected wheels."""

import math

from .workshop import AMBER, DARK, Pivot, clock


def sidney(r):
    """Two lift cylinders take up the slack under the lattice bridge."""
    height = round(5 * r.load)
    r.pivot_part(
        [(-2, -2), (118, -2), (118, 41), (4, 61), (-2, 59)],
        (52, 48),
        Pivot(shift=(0, -height), backing=5),
    )
    for x, y in ((40, 53), (94, 43)):
        r.line([(x, y - height), (x - 3, y + 9)], "#715038", 4)
        r.line([(x - 1, y - height), (x - 4, y + 10)], "#dfcca4", 1)


def milk_teeth(r):
    """Let five low-pressure jets curl, each at a different point in its cycle."""
    for i in range(5):
        x, y = 61 + 14 * i, 106 - 2.3 * i
        points = [(x, y)]
        for j in range(1, 5):
            lift = math.sin(r.phase + i * 0.6 - j)
            points.append((x + j * 1.4 + lift * 1.5, y + j * (3.2 + 0.8 * lift)))
        r.line(points, "#6993b6", 2)
        r.line(points[:3], "#c1d9ef")
        r.spot(points[-1], (1, 1), "#799bbc")


def mutual(r):
    """Haul the magnet on its centre chain, leaving all four feet planted."""
    lift = round(12 * r.load)
    r.pivot_part(
        [
            (83, 138),
            (106, 134),
            (114, 109),
            (120, 107),
            (121, 117),
            (138, 136),
            (151, 140),
            (150, 174),
            (81, 178),
        ],
        (118, 98),
        Pivot(shift=(0, -lift), backing=1),
    )
    for x in (101, 135):
        r.line([(118, 105 - lift), (x, 144 - lift)], "#392d2e", 3)
        for j in range(7):
            r.spot(
                (118 + (x - 118) * j / 7, 105 - lift + 39 * j / 7), (1, 1), "#af9180"
            )


def lou(r):
    """Take up slack on four ropes while all four wheel bogies stay planted."""
    lift = round(9 * r.load)
    pillar = r.image.copy()
    r.pivot_part(
        [(48, 117), (110, 100), (178, 123), (181, 198), (125, 218), (43, 186)],
        (112, 128),
        Pivot(shift=(0, -lift), backing=1),
    )
    for x, y in ((75, 65), (91, 68), (107, 69), (122, 78)):
        r.line([(x, y), (x - 2, 113 - lift)], DARK, 2)
        r.line([(x + 1, y), (x - 1, 113 - lift)], "#887058")
    # The far wheel is visible beneath the moving load at its original bearing.
    r.restore(
        pillar,
        [
            (77, 196),
            (107, 195),
            (120, 201),
            (123, 212),
            (112, 222),
            (81, 221),
            (73, 211),
        ],
    )
    # Paint the fixed nearer leg over the load, at its original registration.
    r.restore(
        pillar,
        [
            (130, 96),
            (160, 100),
            (150, 173),
            (155, 176),
            (159, 214),
            (131, 216),
            (122, 186),
            (126, 178),
        ],
    )


def last_word(r):
    """Raise a player-organ stop and pass the docket over the front roller."""
    x = (49, 58, 70, 80, 91, 96)[r.tick // 2]
    y = 25 + abs(70 - x) * 0.7
    r.line([(x, y - 6), (x, y + 15)], "#4d2717", 4)
    r.line([(x - 1, y - 6), (x - 1, y + 14)], AMBER)
    r.pivot_part(
        [(87, 146), (114, 143), (119, 162), (123, 177), (85, 181)],
        (100, 149),
        Pivot(degrees=-5 * r.swing, shift=(0, 4 * r.load), backing=5),
    )
    for i in range(5):
        v = (4 * i + 2 * r.tick) % 24
        start = 81 + 6 * math.sin(v * math.pi / 40)
        r.line([(start, 144 + v), (start + 16, 142 + v)], "#b6968b")


def rimshot(r):
    """Rock the gun mounts around the hoop while the drive holds its position."""
    r.pivot_part(
        [(-2, 55), (26, 46), (48, 54), (61, 70), (59, 83), (2, 77)],
        (18, 61),
        Pivot(degrees=6 * r.swing),
    )
    r.pivot_part(
        [(89, 44), (110, 47), (128, 58), (128, 78), (94, 71)],
        (96, 57),
        Pivot(degrees=-7 * r.swing),
    )


def surveyor(r):
    """Let the light rotate within the raised blue drum, behind the glass."""
    height = round(4 * r.load)
    r.pivot_part(
        [(9, -2), (60, -2), (59, 25), (10, 25)],
        (34, 20),
        Pivot(shift=(0, -height), backing=4),
    )
    for i in range(5):
        angle = r.phase + math.tau * i / 5
        if math.sin(angle) > 0:
            x, y = clock((33, 15 - height), (9, 2), angle)
            r.line([(x, y - 6), (x, y + 2)], "#83ebe9", 2)


def parallax(r):
    """Counter-steer the outer dishes as the taller mast seeks a signal."""
    for i, (outline, joint) in enumerate(
        (
            ([(-2, 20), (29, 21), (43, 57), (7, 63)], (16, 55)),
            ([(36, -2), (90, -2), (89, 38), (49, 39), (41, 28)], (57, 35)),
            ([(89, 32), (126, 22), (126, 69), (89, 64)], (98, 58)),
        )
    ):
        r.pivot_part(
            outline, joint, Pivot(degrees=math.sin(r.phase - i * 1.7) * 13, backing=3)
        )


def boxcar(r):
    """Change elevation on each bank independently, preserving their sockets."""
    r.pivot_part(
        [(-2, -2), (54, 0), (56, 53), (32, 59), (-2, 55)],
        (45, 45),
        Pivot(degrees=7 * r.load),
    )
    r.pivot_part(
        [(64, -2), (122, -2), (122, 48), (86, 49), (62, 29)],
        (80, 39),
        Pivot(degrees=-5 * r.swing),
    )


def kerbstone(r):
    """Settle the barrel on its trunnions above the armoured glacis."""
    r.pivot_part(
        [(107, 52), (130, 48), (210, 60), (210, 106), (119, 80), (110, 71)],
        (118, 66),
        Pivot(degrees=7 * r.load, backing=4),
    )
    r.spot((104 + 5 * r.swing, 39), (2, 1), "#e87854")


def firebreak(r):
    """Balance the fire hose against the tank bank and flicker only the pilot tip."""
    r.pivot_part(
        [(119, 79), (145, 82), (187, 109), (187, 137), (149, 118), (117, 101)],
        (126, 90),
        Pivot(degrees=4 * r.swing, backing=4),
    )
    x, y = 165, 111 - 3 * r.swing
    r.line(
        [(x, y), (x + 8, y + 5), (x + 16 + 3 * r.load, y + 10 + 2 * r.swing)],
        "#ef972f",
        3,
    )
    r.line([(x, y), (x + 10, y + 6)], "#ffe8a0", 2)


def radome(r):
    """Project the rotating ribs on the upper skin of the fixed radar pedestal."""
    centre = (132, 29)
    for i in range(7):
        angle = r.phase + i * math.tau / 7
        rim = clock(centre, (41, 9), angle)
        cap = clock((132, 24), (10, 2), angle)
        r.line([cap, rim], "#9f7253")
        if i == 0:
            r.spot(rim, (3, 1), "#a34828")
    r.spot((132, 24), (8, 2), "#ffedcf")
    # The red slit is a mechanical aperture, with the glint carried along it.
    x = 157 + round(9 * r.swing)
    r.line([(x, 96), (x + 5, 95)], "#ffc39f", 2)


def bandstand(r):
    """Sweep the platform's two independent side mounts under the turning dish."""
    for points, hub, angle in (
        (
            [(32, 115), (70, 114), (88, 129), (88, 160), (57, 159), (35, 145)],
            (48, 135),
            6 * r.swing,
        ),
        (
            [(211, 111), (241, 110), (270, 119), (270, 155), (219, 146)],
            (224, 127),
            -5 * r.swing,
        ),
    ):
        r.pivot_part(points, hub, Pivot(degrees=angle, backing=4))
    radome(r)


WORKS = {
    16: sidney,
    17: milk_teeth,
    18: mutual,
    19: lou,
    20: last_word,
    32: rimshot,
    33: surveyor,
    34: parallax,
    36: boxcar,
    37: kerbstone,
    38: firebreak,
    40: bandstand,
}
