"""Rake spectator rows towards the pitch and build the cinema's raised screen."""

from random import Random

from PIL import Image, ImageEnhance

from .edges import shear
from .relief import Relief

RED = ("#381829", "#7b2837", "#bc3c40", "#fb8461")
BLUE = ("#0c2337", "#1c405b", "#326f8a", "#73b6c0")
BONE = ("#403d48", "#766b75", "#978c83", "#e3d8ac")
STEEL = ("#181825", "#11131e", "#5b6472")
AISLE = ("#252837", "#181c26", "#414252")
SLAB = ("#434452", "#292a39", "#62626b")


def _seat(
    model: Relief,
    origin: tuple[float, float, float],
    colours: tuple[str, str, str, str],
) -> None:
    """Seat pans point towards decreasing world x. Both stands share a pitch."""
    x, y, h = origin
    dark, shade, seat, trim = colours
    model.box(STEEL, (x - 0.07, x + 0.10), (y - 0.09, y + 0.09), (h, h + 22))
    model.box(
        (dark, dark, shade),
        (x - 0.28, x + 0.23),
        (y - 0.256, y + 0.256),
        (h + 19, h + 23),
    )
    model.box(
        (shade, shade, seat),
        (x - 0.28, x + 0.21),
        (y - 0.24, y + 0.24),
        (h + 23, h + 26),
    )
    model.line(trim, 1, (x - 0.28, y - 0.21, h + 26), (x - 0.28, y + 0.23, h + 26))
    corners = [
        (x + 0.21, y - 0.24, h + 22),
        (x + 0.32, y - 0.22, h + 46),
        (x + 0.32, y - 0.15, h + 50),
        (x + 0.32, y + 0.15, h + 50),
        (x + 0.32, y + 0.24, h + 46),
        (x + 0.21, y + 0.24, h + 22),
    ]
    model.face(dark, *corners)
    model.line(seat, 3, *corners[:5])
    model.line(trim, 1, *corners[:4])
    model.face(
        shade,
        (x + 0.24, y - 0.20, h + 26),
        (x + 0.32, y - 0.18, h + 46),
        (x + 0.32, y + 0.18, h + 46),
        (x + 0.24, y + 0.20, h + 26),
    )
    for dy in (-0.13, 0.13):
        model.line(seat, 2, (x + 0.26, y + dy, h + 28), (x + 0.30, y + dy, h + 41))
        model.light((x + 0.27, y + dy, h + 29), 1, "#1e1830")
    model.line(trim, 1, (x + 0.31, y - 0.04, h + 43), (x + 0.31, y + 0.04, h + 43))


def _terrace(model, x, h, rng):
    """Cast one tier, with a concrete aisle down the side of the bank."""
    model.box(SLAB, (x - 0.5, x + 0.5), (-2, 2), (0, h))
    for i in range(55):
        s, t = x + rng.uniform(-0.49, 0.38), rng.uniform(-1.98, 1.98)
        model.line(rng.choice(("#4d4e60", "#81818c")), 1, (s, t, h), (s + 0.065, t, h))
    model.line("#aaa498", 2, (x - 0.5, -2, h), (x - 0.5, 2, h))
    model.line("#c39342", 3, (x - 0.5, 1.25, h), (x + 0.5, 1.25, h))
    for _ in range(72):
        s, t = x + rng.uniform(-0.49, 0.44), rng.uniform(-1.97, 1.91)
        z = rng.randrange(h)
        tone = rng.choice(("#1e212e", "#373745", "#51515d", "#5e5860"))
        model.line(tone, 1, (s, 2, z), (s + 0.045, 2, z))
        model.line(tone, 1, (x + 0.50, t, z), (x + 0.50, t + 0.05, z))
    for dz, tone, w in [(2, "#161926", 4), (5, "#30303d", 2), (h - 2, "#726b67", 1)]:
        model.line(tone, w, (x - 0.5, 2, dz), (x + 0.5, 2, dz), (x + 0.5, -2, dz))
    model.box(AISLE, (x, x + 0.5), (1.27, 2), (h, h + 6))
    for y in (-1.85, -1.32, -0.73, 0.35, 1.14, 1.8):
        low = rng.randrange(4, h)
        model.line("#272934", 2, (x + 0.5, y, low), (x + 0.5, y, h - 1))
        model.light((x + 0.5, y, h - 4), 2, "#171923")
        model.light((x + 0.5, y, h - 3), 1, "#a18462")
    for s in (x - 0.41, x + 0.38):
        model.line("#161825", 2, (s, 2, 0), (s, 2, h))
        model.line("#928c87", 1, (s + 0.03, 2, h - 6), (s + 0.03, 2, h))
    model.line("#d1b278", 2, (x, 1.27, h + 6), (x, 2, h + 6))
    for y in (-1.48, -0.62, 0.27, 1.05):
        model.box(STEEL, (x + 0.41, x + 0.50), (y - 0.06, y + 0.06), (0, h + 1))
        model.light((x + 0.5, y, h - 5), 1, "#8f8a89")


def bank(red):
    """Seat five people per tier inside a 3 × 4 footprint, leaving a side aisle."""
    model = Relief(392, 294, 98)
    rng = Random(51 if red else 67)
    for row, x in enumerate((-1, 0, 1)):
        h = 9 + row * 12
        _terrace(model, x, h, rng)
        for i in range(5):
            colours = RED if red else BLUE
            if i + row * 5 in ((2, 8, 12) if red else (0, 6, 12)):
                colours = BONE
            _seat(model, (x, -1.6 + i * 0.62, h), colours)
    for y in (-1.9, -0.37, 1.21):
        model.line("#0f1524", 6, (1.45, y, 9), (1.45, y, 104))
        model.line("#706c6c", 2, (1.45, y, 13), (1.45, y, 104))
    for z in (67, 103):
        model.line("#141928", 6, (1.45, -1.95, z), (1.45, 1.23, z))
        model.line("#b7a387", 2, (1.45, -1.95, z + 2), (1.45, 1.23, z + 2))
    return model.image


def palace(source):
    """Mount the torn PixelLab cloth on the back of a nine-cell theatre stage."""
    backdrop = (
        Image.open(source / "proscenium.png")
        .convert("RGBA")
        .crop((0, 0, 684, 432))
        .resize((504, 368), Image.Resampling.LANCZOS)
    )
    model = Relief(672, 756, 168)
    model.box(("#34232d", "#221b29", "#684337"), (-4.5, 4.5), (-1.5, 1.5), (0, 32))
    rng = Random(301)
    for i in range(28):
        y = -1.42 + i * 0.106
        model.line("#362534", 2, (-4.5, y, 33), (4.5, y, 33))
        for _ in range(5):
            x = rng.uniform(-4.4, 3.8)
            model.line("#a6724c", 1, (x, y, 34), (x + 0.56, y, 34))
    for layer in (10, 25):
        model.line("#90634c", 2, (-4.5, 1.5, layer), (4.5, 1.5, layer))
    face = shear(backdrop)
    shadow = ImageEnhance.Brightness(face).enhance(0.38)
    for i in range(20, -1, -1):
        a, b = model.xy(-4.5, -0.9 - i / 56, 399)
        model.image.alpha_composite(shadow if i else face, (a, b))
    for h, ink in [(32, "#322330"), (38, "#bf9554"), (40, "#402835")]:
        model.line(ink, 3, (-4.5, -0.9, h), (4.5, -0.9, h))
    for i in range(-4, 5):
        x = i + 0.06
        model.box(STEEL, (x - 0.14, x + 0.14), (1.1, 1.39), (31, 42))
        model.light((x, 1.22, 43), 6, "#c4683d")
        model.light((x, 1.22, 43), 3, "#ffe6a8")
    return model.image


def build(source, output):
    """Rebuild both colourways and the complete projected proscenium."""
    for colour in ("red", "blue"):
        bank(colour == "red").save(output / f"p.{colour}bank.png")
    palace(source).save(output / "p.palace.png")
