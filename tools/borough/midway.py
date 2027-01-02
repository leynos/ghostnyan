"""Bake head-on and departing bumper cars and brushed conductor plates."""

import numpy as np
from PIL import Image, ImageDraw

from .surfaces import paving


def _plate():
    """Alternate live bus strips with bakelite spacers and riveted seams."""
    y, x = np.indices((256, 256))
    rng = np.random.default_rng(54)
    grain = rng.normal(0, 4, x.shape) + rng.normal(0, 3, (1, 256))
    rgb = np.stack([grain + 54, grain + 65, grain + 80], axis=2)
    rgb[x % 16 == 0] = [18, 19, 30]
    rgb[x % 16 == 1] = [115, 118, 134]
    rgb[y % 64 == 0] = [22, 26, 34]
    rgb[y % 64 == 1] = [139, 119, 88]
    rgb[(x % 16 == 8) & (y % 32 == 4)] = [170, 155, 124]
    return paving(rgb.astype(np.uint8))


def _car(front):
    """Project an end elevation with collector pole, vinyl seat and rubber skirt."""
    image = Image.new("RGBA", (96, 132))
    p = ImageDraw.Draw(image)
    p.line((49, 62, 49, 4), "#100e21", 5)
    p.line((48, 62, 48, 5), "#a3a4b7", 1)
    p.ellipse((44, 0, 54, 7), "#daa536", "#161527", 2)
    p.ellipse((47, 1, 51, 3), "#fff8c4")
    for y, ink in [
        (69, "#0b0911"),
        (64, "#242537"),
        (61, "#12121d"),
        (57, "#87869a"),
        (55, "#171425"),
    ]:
        p.ellipse((1, y, 94, y + 61), ink, "#090816")
    for y, ink in [(56, "#591228"), (53, "#bd2826"), (49, "#f95437"), (47, "#972129")]:
        p.ellipse((7, y, 88, y + 58), ink, "#241123")
    p.rounded_rectangle((17, 37, 79, 84), 14, "#181326", "#da8b52", 2)
    for x in (23, 50):
        p.rounded_rectangle((x, 40, x + 22, 72), 6, "#352435", "#0d1023", 2)
        for i in range(4):
            p.line((x + 4 + i * 4, 46, x + 4 + i * 4, 64), "#493644")
    if front:
        p.ellipse((33, 62, 63, 78), "#1d1b24", "#727086", 3)
        p.line((35, 70, 62, 70), "#827e93", 2)
    p.rounded_rectangle((12, 77, 83, 105), 13, "#d12724", "#721530", 2)
    p.polygon([(35, 78), (59, 78), (64, 104), (31, 104)], "#ff991f")
    p.line((33, 101, 34, 83, 58, 83), "#ffdb63", 2)
    p.line((44, 87, 51, 87, 45, 98), "#4d2441", 3)
    for x in (18, 66):
        p.ellipse((x, 88, x + 10, 97), "#fffbde" if front else "#d31d2d", "#271a39", 2)
        p.line((x, 102, x + 9, 105), "#ffe886", 2)
    if not front:
        p.rounded_rectangle((15, 36, 80, 90), 11, "#293465", "#10101d", 3)
        p.rounded_rectangle((19, 39, 76, 85), 10, "#374997", "#8081db", 2)
        for y in range(49, 76, 5):
            p.line((27, y, 68, y), "#17152b", 3)
    return image


def build(output):
    """Write arena art, e.g. build(scenery) supplies the pier's contact plates."""

    _plate().save(output / "g.contactplate.png")
    for face, name in [(True, "bumpernose"), (False, "bumpertail")]:
        _car(face).save(output / f"p.{name}.png")
