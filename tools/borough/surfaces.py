"""Paint four-by-four repeat sheets with wet highlights in projected space."""

import zlib
from collections.abc import Container, Sequence
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

from . import recess
from .bays import SHEETS

# RGB of diffuse light, reflectance and material repeat length (world cells).
SURFACES = {
    "slab": ((71, 76, 87), 19, 2),
    "asphalt": ((39, 45, 57), 22, 1),
    "granite": ((37, 45, 57), 28, 1),
    "tread": ((57, 61, 71), 11, 1),
    "redtrack": ((136, 48, 47), 11, 1),
    "maple": ((93, 65, 52), 12, 2),
    "ballast": ((61, 60, 67), 3, 1),
    "bronze": ((42, 61, 65), 10, 2),
    "harbour": ((20, 39, 58), 26, 1),
    "veined": ((153, 150, 144), 23, 2),
    "sandstone": ((100, 95, 95), 12, 2),
    "carpet": ((102, 26, 44), 5, 2),
    "moss": ((40, 67, 55), 2, 1),
    "rust": ((81, 68, 64), 12, 2),
    "grating": ((48, 52, 61), 8, 1),
    "lockers": ((98, 121, 126), 21, 2),
    "pier": ((76, 67, 65), 16, 2),
    "checker": ((104, 94, 92), 19, 2),
    "clinker": ((82, 56, 58), 10, 2),
    "ice": ((115, 148, 167), 27, 2),
    "oil": ((39, 40, 48), 23, 2),
    "limestone": ((115, 121, 132), 14, 2),
    "faience": ((53, 96, 110), 18, 1),
    "terrazzo": ((66, 66, 78), 15, 1),
    "corral": ((126, 92, 41), 8, 2),
}
TINT = np.array([0.82, 0.94, 1.15])


def grain(rng, size, grid):
    """Interpolate a toroidal value field across material boundaries."""
    x, y = np.indices((size, size)) * grid / size
    ix, iy = x.astype(int), y.astype(int)
    dx, dy = x - ix, y - iy
    field = rng.standard_normal((grid, grid))
    return sum(
        field[(ix + i) % grid, (iy + j) % grid] * a * b
        for i, a in enumerate([1 - dx, dx])
        for j, b in enumerate([1 - dy, dy])
    )


def swatch(source, key):
    """Combine low-frequency damp, stone colour and a seamless PixelLab pattern."""
    colour, shine, repeat = SURFACES[key]
    rng = np.random.default_rng(zlib.crc32(key.encode()))
    count = 256
    x, y = np.indices((count, count))
    ink = np.array(Image.open(source / (key + ".png")).convert("RGB"), dtype=float)
    ink = ink[(x // repeat) % 64, (y // repeat) % 64]
    contrast = 0.56 if key in ("checker", "corral", "grating", "carpet") else 0.39
    if key in ("oil", "terrazzo"):
        contrast = 0.14
    texture = (ink - ink.mean(axis=(0, 1))) * contrast + colour
    noise = rng.standard_normal((count, count))
    damp = grain(rng, count, 6) + grain(rng, count, 22) * 0.45
    relief = grain(rng, count, 40) * 4 + noise * 6 + damp * 6
    if key in ("slab", "granite", "veined", "limestone", "rust"):
        groove = np.minimum(x % 64, y % 64)
        relief += np.where(groove == 0, -29, np.where(groove == 1, 14, 0))
        if key in ("slab", "rust"):
            relief += np.where((abs(x % 32 - 4) + abs(y % 32 - 4)) < 2, -23, 0)
    ripple = grain(rng, count, 40) * 0.4 + noise * 0.55
    sparkle = np.clip(damp * 0.52 + ripple - 0.18, 0, 2.3) ** 2 * shine * 0.5
    return texture + relief[..., None] + sparkle[..., None] * TINT


def paving(texture):
    """Sample pixel centres so adjacent diamonds own every boundary pixel once."""
    sheet = np.zeros((224, 448, 4), dtype=np.uint8)
    v, u = np.indices((56, 112))
    x = (u + 0.5 - 56) / 112 + (v + 0.5) / 56
    y = (v + 0.5) / 56 - (u + 0.5 - 56) / 112
    mask = (x >= 0) & (x < 1) & (y >= 0) & (y < 1)
    for row in range(4):
        for col in range(4):
            cell = sheet[row * 56 : row * 56 + 56, col * 112 : col * 112 + 112]
            a, b = (
                ((row + y[mask]) * 64).astype(int),
                ((col + x[mask]) * 64).astype(int),
            )
            cell[mask, :3] = np.clip(texture[a, b], 5, 248)
            cell[mask, 3] = 255
    return Image.fromarray(sheet)


def facade(image, count=3):
    """Shear a vertical elevation about its top left vertex for the 2:1 camera."""
    width = count * 56
    flat = image.resize((width, 192), Image.Resampling.LANCZOS)
    face = Image.new("RGBA", (width, 192 + width // 2))
    for col in range(width):
        face.paste(flat.crop((col, 0, col + 1, 192)), (col, col // 2))
    pen = ImageDraw.Draw(face)
    for row, colour in [
        (0, "#666a73"),
        (2, "#171923"),
        (187, "#18191e"),
        (191, "#111522"),
    ]:
        pen.line((0, row, width, row + width // 2), fill=colour, width=2)
    return face


def architecture(source, key):
    """Grade stone and glass separately from the warmer emissive highlights."""
    source_image = Image.open(source / (key + ".png")).convert("RGB")
    pixels = np.array(source_image, dtype=float)
    if key == "concrete":
        pixels = pixels[72:144]
    variation = np.random.default_rng(37).normal(size=pixels.shape[:2]) * 5
    shadow = (
        np.array([0.69, 0.74, 0.82])
        + 0.36 * (pixels.max(axis=2) / 255)[:, :, None] ** 3
    )
    colour = (pixels * shadow + variation[:, :, None]).clip(5, 255)
    return facade(Image.fromarray(colour.astype("uint8")))


def span(base, width, height):
    """Repeat a relief texture with integral periods on an architectural panel."""
    tile = Image.open(base).convert("RGB")
    wall = Image.new("RGB", (width, height))
    for x in range(0, width, tile.width):
        for y in range(0, height, tile.height):
            wall.paste(tile, (x, y))
    return wall


def basin(source, lane):
    """Build a recessed bath wall with coping, scum line and turn marker."""
    tile = span(source / "faience.png", 64, 192)
    pixels = np.array(tile, dtype=float)
    r = np.arange(192) / 192
    pixels = pixels * [0.56, 0.62, 0.76] * (1 - r[:, None, None] * 0.51)
    wall = Image.fromarray(pixels.astype("uint8"))
    pen = ImageDraw.Draw(wall)
    for y, c, w in [
        (0, "#cfc5a7", 10),
        (8, "#28303a", 4),
        (60, "#234854", 4),
        (145, "#28404a", 2),
    ]:
        pen.line((0, y, 64, y), c, w)
    if lane:
        pen.rectangle((26, 54, 38, 191), "#11222c")
        pen.rectangle((9, 48, 55, 60), "#12222b")
    else:
        for radius, c in [(7, "#9a6f3a"), (5, "#ffc266"), (3, "#ffffd8")]:
            pen.ellipse((32 - radius, 42 - radius, 32 + radius, 42 + radius), c)
    return facade(wall, 1)


def _lintel(bay):
    """Bring ordinary doors below a transom for a 102 px adult."""
    flat = Image.new("RGB", (168, 192), "#211d25")
    flat.paste(bay.resize((168, 162), Image.Resampling.LANCZOS), (0, 30))
    pen = ImageDraw.Draw(flat)
    for x in range(0, 168, 28):
        pen.rectangle((x + 2, 3, x + 25, 25), "#283039", "#10111a", 2)
        pen.line((x + 4, 6, x + 22, 6), "#504637", 2)
    pen.line((0, 28, 168, 28), "#5c4e43", 2)
    return flat


def elevations(source, output):
    """Split the eight flat 4 × 4 sheets before projecting each three-cell bay."""
    domestic = {
        "flat1",
        "ward3",
        "salon2",
        "platform1",
        "cells1",
        "hold3",
        "waterworks3",
    }
    for name, rows in SHEETS.items():
        with Image.open(source / f"{name}.png") as sheet:
            if sheet.size != (896, 896):
                raise ValueError(f"incorrect bay width for {name}")
            _split_elevations(sheet, rows, domestic, output, source.parent / "rooms")


def _bowed_balcony(wall, original):
    """Wrap the gilded fascia around the front half of an elliptical balcony."""
    # On the 2:1 grid a point at (along, depth) projects to
    # (along - depth, (along + depth) / 2). Use the nearest intersection
    # with the rail for each column so even its foreshortened end closes.
    centre, radius, reach = 84, 72, 35
    size = radius**2 + reach**2
    x = np.arange(centre - int(np.sqrt(size)), centre + radius + 1)
    q = x - centre
    depth = reach * (radius * np.sqrt(size - q * q) - reach * q) / size
    along = (q + depth) / radius
    top = np.rint(114 + x / 2 + depth).astype(int)
    plate = np.asarray(original.convert("RGB"))
    columns = np.rint(112 + 103 * along).astype(int)
    bevel = np.rint(6 * along**2).astype(int)
    rows = np.linspace(139 + bevel, 213 + bevel // 3, 49).round().astype(int)
    gilding = plate[rows, columns]
    light = 0.48 + 0.82 * np.exp(-(((along - 0.24) / 0.55) ** 2))
    colour = gilding * light[None, :, None]
    art = np.array(wall)
    for i, (u, v) in enumerate(zip(x, top, strict=True)):
        art[v + 49 : v + 56, u] = (21, 14, 21, 255)
        art[v : v + 49, u, :3] = colour[:, i, :].clip(0, 255)
        art[v : v + 49, u, 3] = 255
    projected = Image.fromarray(art)
    pen = ImageDraw.Draw(projected)
    for line, tone, width in (
        (-3, "#1e1018", 8),
        (-3, "#bc7443", 5),
        (-5, "#ffdc87", 2),
        (0, "#542a20", 2),
        (3, "#d89c56", 1),
        (47, "#a86339", 1),
        (51, "#482b24", 2),
    ):
        pen.line(list(zip(x, top + line, strict=True)), tone, width)
    # Gold leaf catches the light at the crown and falls into shade at the returns.
    finished = np.array(projected)
    for u, v, gain in zip(x, top, light, strict=True):
        band = finished[v - 7 : v + 4, u, :3]
        band[:] = (band * gain).clip(0, 255)
    return Image.fromarray(finished)


def _split_elevations(
    sheet: Image.Image,
    rows: Sequence[str],
    domestic: Container[str],
    output: Path,
    rooms: Path,
) -> None:
    """Project each registered family after validating its parent sheet."""
    for j, family in enumerate(rows):
        for i in range(4):
            key = f"{family}{i}"
            x, y = 224 * i, 224 * j
            flat = sheet.crop((x, y, x + 224, y + 224))
            if key in domestic:
                flat = _lintel(flat)
            variants = [key, "garden4", "garden5"] if key == "garden0" else [key]
            for name in variants:
                wall = facade(recess.inset(rooms, name, flat))
                if name == "boxes1":
                    wall = _bowed_balcony(wall, flat)
                wall.save(output / f"w.{name}.png")


def build(source: Path, output: Path):
    """Bake the split paving sheets and architectural bays, e.g. g.slab.png."""
    elevations(source / "bays", output)
    with Image.open(source / "rooms/shutters.png") as shop:
        recess.storefront(shop).save(output / "p.shutters.png")
    for kind in SURFACES:
        paving(swatch(source, kind)).save(output / f"g.{kind}.png")
    for kind in (source / "elevations").read_text().split():
        architecture(source, kind).save(output / f"w.{kind}.png")
    basin(source, False).save(output / "w.bath.png")
    basin(source, True).save(output / "w.turn.png")
