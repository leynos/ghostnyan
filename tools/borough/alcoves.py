"""Clip the Sculta stage behind original carved frames and leaded glazing."""

from random import Random

import numpy as np
from PIL import Image, ImageDraw, ImageEnhance, ImageFilter

MODELS = {
    "exhibit1": "exhibit1",
    "exhibit2": "exhibit2",
    "boxes1": "boxes1",
    "market2": "market2",
    "garden0": "garden3",
    "garden3": "garden3",
    "garden4": "garden4",
    "garden5": "garden3",
}


def recessed(flat, plate, key):
    """Keep the register of the original aperture, e.g. a museum arch."""
    surface = flat.convert("RGB")
    room = plate.convert("RGB")
    if key.startswith("exhibit"):
        _stone(surface, room, key == "exhibit1")
    elif key == "boxes1":
        _box(surface, room)
    elif key == "market2":
        _cold(surface, room)
    else:
        _winter(surface, room, key)
    return surface


def _stone(surface, room, occupied):
    """Seat painted marble in a lit niche with a return and cast shadow."""
    mask = Image.new("L", surface.size)
    p = ImageDraw.Draw(mask)
    p.ellipse((50, 31, 174, 144), 255)
    p.rectangle((51, 86, 173, 217), 255)
    insert = Image.blend(room, Image.new("RGB", room.size, "#120f1b"), 0.26)
    grain = np.asarray(surface.crop((0, 38, 20, 183))).astype(float)
    grain = np.tile(grain - grain.mean(axis=0), (2, 12, 1))[:224, :224]
    y, x = np.indices((224, 224))
    light = np.maximum(0, 1 - ((x - 123) / 71) ** 2 - ((y - 127) / 120) ** 2)
    field = np.array(insert) * (0.62 + 0.52 * light[:, :, None]) + grain * 0.35
    insert = Image.fromarray(np.clip(field, 0, 255).astype(np.uint8))
    p = ImageDraw.Draw(insert)
    p.polygon([(48, 30), (69, 25), (69, 197), (48, 218)], "#514035")
    p.line(
        [(68, 65), (68, 164)] if occupied else [(68, 65), (68, 197), (174, 197)],
        "#b48d6c",
        2,
    )
    if occupied:
        p.line((60, 166, 134, 166, 168, 132), "#d3b58a", 2)
        p.line((60, 174, 134, 174, 168, 140), "#281b1f", 2)
        p.rectangle((82, 184, 117, 194), "#412b23", "#a38253")
        for y in (187, 190):
            p.line((87, y, 111, y), "#caa571")
    p.arc((50, 30, 174, 146), 174, 355, "#382a2b", 11)
    p.arc((58, 39, 173, 147), 180, 340, "#725849", 2)
    if occupied:
        marble = Image.new("L", room.size)
        ImageDraw.Draw(marble).polygon(
            [
                (94, 159),
                (96, 142),
                (74, 124),
                (73, 111),
                (92, 100),
                (85, 73),
                (85, 58),
                (105, 46),
                (126, 46),
                (135, 53),
                (132, 77),
                (123, 98),
                (147, 102),
                (156, 120),
                (136, 134),
                (130, 159),
            ],
            255,
        )
        shadow = marble.filter(ImageFilter.GaussianBlur(4))
        insert.paste("#18141e", (25, -26, 249, 198), shadow)
        insert.paste(surface, (0, -14), marble)
    insert = Image.blend(insert, surface, 0.11) if not occupied else insert
    surface.paste(insert, mask=mask)


def _box(surface, room):
    """Set the upholstered tier between the swags, behind the projecting rail."""
    opening = Image.new("L", surface.size)
    p = ImageDraw.Draw(opening)
    p.polygon(
        [
            (83, 57),
            (113, 69),
            (145, 58),
            (163, 99),
            (179, 118),
            (175, 134),
            (138, 177),
            (26, 177),
            (48, 135),
            (48, 120),
            (68, 93),
        ],
        255,
    )
    p = ImageDraw.Draw(surface)
    hem = surface.crop((35, 71, 53, 115)).resize((38, 42))
    p.rectangle((8, 139, 215, 215), "#1b1017")
    p.polygon(((8, 139), (215, 139), (165, 187), (8, 187)), "#300f19")
    surface.paste(hem, (9, 139))
    inset = ImageEnhance.Brightness(room).enhance(0.97)
    surface.paste(Image.blend(inset, surface, 0.06), mask=opening)


def _cold(surface, room):
    """Light the chilled display through condensation on the original panes."""
    room = room.convert(
        "RGB", (0.55, 0.26, 0.16, 0, 0.2, 0.64, 0.16, 0, 0.25, 0.25, 0.5, 0)
    )
    p = ImageDraw.Draw(room)
    for x, y in [(32, 129), (100, 146), (134, 131), (182, 144)]:
        p.rectangle((x, y, x + 12, y + 6), "#c6e4e3")
        p.line((x + 2, y + 2, x + 8, y + 2), "#48697c")
    for x, u in [(20, 67), (72, 110), (119, 156), (161, 204)]:
        pane = (x, 73, u, 179)
        surface.paste(Image.blend(surface.crop(pane), room.crop(pane), 0.45), pane)
    p = ImageDraw.Draw(surface)
    p.polygon([(19, 179), (32, 165), (204, 165), (204, 179)], "#3e5655")
    p.line((19, 179, 32, 165, 204, 165), "#aebba6", 2)


def _winter(surface, room, key):
    """Show a different skyline or planting layer through each iron frame."""
    rgb = np.asarray(surface).astype(float)
    y, x = np.indices(rgb.shape[:2])
    glass = (rgb[:, :, 2] > 55) & (x > 17) & (x < 208) & (y > 24) & (y < 210)
    backdrop = np.asarray(room)
    mix = {"garden3": 0.2, "garden4": 0.84, "garden5": 0.44}.get(key, 0.39)
    rgb[glass] = rgb[glass] * (1 - mix) + backdrop[glass] * mix
    image = Image.fromarray(rgb.astype(np.uint8))
    p = ImageDraw.Draw(image)
    rng = Random(key)
    if key == "garden4":
        for i in range(80, 121, 8):
            for j in range(91, 151, 10):
                if rng.random() < 0.42:
                    p.rectangle(
                        (i, j, i + 3, j + 4), rng.choice(["#fcc688", "#63bbc8"])
                    )
    trees = {
        "garden3": [36, 198],
        "garden4": [38, 185],
        "garden5": [42, 63, 96, 141, 169],
        "garden0": [182],
    }
    for base in trees[key]:
        height = rng.randrange(27, 69) if key != "garden5" else rng.randrange(70, 151)
        p.line((base, 206, base - 5, 206 - height), "#112838", 4)
        for i in range(55):
            a = base + rng.randrange(-22, 22)
            b = 206 - height + rng.randrange(-24, 36)
            p.ellipse(
                (a - 5, b - 2, a + 6, b + 4),
                rng.choice(["#0b2435", "#103449", "#1c4d5b", "#164158"]),
            )
    surface.paste(image, mask=Image.fromarray(glass.astype(np.uint8) * 255))
