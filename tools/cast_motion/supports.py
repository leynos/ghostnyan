"""Ground the machines by their axles and struts, independently of moving tools."""

from functools import cache
from pathlib import Path

from field_cast import ART
from PIL import Image

from .pages import Atlas
from .workshop import stock

# Centre of each physical support in the corresponding field crop. The third
# value, where present, is the shadow radius of a castor, strut or track.
BASES = {
    1: [(11, 77), (29, 86), (49, 94, 10), (64, 86, 10)],
    2: [(13, 94), (50, 104)],
    3: [(21, 87), (47, 98)],
    4: [(21, 96), (54, 102)],
    5: [(26, 90), (59, 100)],
    6: [(7, 89), (36, 97)],
    7: [(24, 95, 21), (55, 108, 23)],
    8: [(30, 108), (54, 114)],
    9: [(10, 69), (39, 81)],
    10: [(31, 100), (61, 107)],
    11: [(8, 40, 10), (20, 46, 14), (37, 41, 12)],
    12: [(5, 55, 10), (37, 66, 11), (25, 50, 9)],
    13: [],
    14: [(17, 71), (47, 65)],
    15: [(2, 70, 11), (17, 82, 14), (107, 65, 11)],
    16: [(28, 166, 37), (69, 144, 39)],
    17: [(16, 96, 28), (37, 107, 30), (86, 90, 32)],
    18: [(18, 138, 36), (50, 195, 43), (98, 121, 29), (174, 170, 40)],
    19: [(38, 336, 78), (145, 303, 47), (207, 410, 84), (303, 363, 69)],
    20: [(4, 167, 10), (24, 187, 12), (57, 205, 13), (134, 180, 11), (144, 166, 10)],
    25: [(6, 90), (48, 100)],
    28: [(10, 98), (44, 110)],
    32: [(54, 105, 48)],
    33: [(4, 82, 10), (25, 73, 9), (62, 80, 10)],
    34: [(6, 119), (31, 127), (67, 132), (114, 123)],
    36: [(33, 163, 35), (91, 156, 33)],
    37: [(26, 149, 48), (67, 170, 51), (95, 186, 46), (171, 172, 44)],
    38: [(13, 153, 25), (55, 171, 30), (91, 149, 24), (138, 164, 30)],
    40: [(31, 264, 48), (103, 288, 49), (171, 248, 41), (231, 274, 48)],
    41: [(9, 98), (42, 105)],
    42: [(10, 86), (47, 92)],
    43: [(9, 87), (41, 92), (58, 89, 7)],
    44: [(10, 95), (51, 100)],
    45: [(9, 94), (40, 101)],
    46: [(2, 99, 10), (17, 102, 10), (31, 96), (57, 100)],
    47: [(15, 94), (35, 100)],
    48: [(7, 81), (26, 88), (46, 90, 9), (62, 86, 10)],
    49: [(20, 94), (55, 101)],
    50: [(12, 73, 20), (32, 77, 10), (55, 73, 10)],
    51: [(15, 89), (43, 96)],
    52: [(12, 95), (43, 102)],
    53: [(18, 93), (47, 100)],
    54: [(11, 93), (42, 100)],
    55: [(14, 95), (44, 102)],
    56: [(13, 121, 28), (48, 136, 39), (89, 128, 30)],
    57: [(10, 96), (49, 104, 20)],
    58: [(14, 111, 26), (58, 126, 26), (118, 116, 26)],
    59: [(17, 90), (47, 100)],
    60: [(2, 32, 6), (11, 36, 7), (32, 34, 6)],
}


@cache
def cushion(radius, strength):
    """Resample the game's contact shadow once at each required width."""
    with Image.open(ART.parents[2] / "art/contact.png") as source:
        pad = source.convert("RGBA").resize(
            (2 * radius, 2 * round(radius / 3)), Image.Resampling.LANCZOS
        )
    pad.putalpha(pad.getchannel("A").point(lambda a: round(a * strength)))
    return pad


def shade(plate, centre, radius, strength):
    x, y = centre
    pad = cushion(radius, strength)
    plate.alpha_composite(pad, (x - pad.width // 2, y - pad.height // 2))


def floor_contact(person):
    """Cast a faint chassis shadow and concentrate the darkest ink under each pad."""
    figure, (x, y) = stock()[person]
    points = BASES[person]
    border = 96
    tile = Image.new("RGBA", (figure.width + 2 * border, figure.height + 2 * border))
    origin = (x + border, y + border)
    width = round(figure.width * (0.63 if figure.width > 90 else 0.89))
    shade(tile, origin, width, 0.55 if points else 0.32)
    for u, v, *size in points:
        shade(tile, (u + border, v + border), size[0] if size else 16, 0.89)
    return tile, origin


def contacts(destination):
    atlas = Atlas()
    for person in BASES:
        atlas.add(str(person), *floor_contact(person))
    return atlas.write(Path(destination), "contact", preserve_alpha=True)
