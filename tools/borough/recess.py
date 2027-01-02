"""Join miniature interiors to the original PixelLab masonry and metalwork."""

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

from . import alcoves

# Bounds in each 224-pixel source bay, before the common projection.
WINDOWS = {
    "estate1": (14, 45, 210, 193),
    "dispatch1": (15, 35, 210, 157),
    "relay1": (10, 13, 214, 210),
}


def inset(patterns, key, flat):
    """Fit a recessed room behind a bay, e.g. estate1 keeps its brick surround."""
    if key not in WINDOWS and key not in alcoves.MODELS:
        return flat
    model = alcoves.MODELS.get(key, key)
    with Image.open(patterns / f"{model}.png") as room:
        if room.size != flat.size:
            raise ValueError(f"wrong room size for {key}: {room.size}")
        if key in alcoves.MODELS:
            return alcoves.recessed(flat, room, key)
        face = flat.convert("RGB")
        if key == "relay1":
            return _switchgear(room, face)
        lining = _finish(room, face)
    box = WINDOWS[key]
    face.paste(lining.crop(box), box)
    p = ImageDraw.Draw(face)
    x, y, u, v = box
    p.polygon([(x, y), (x + 16, y), (x + 16, v - 14), (x, v)], "#29212a")
    p.polygon([(x, v), (x + 16, v - 14), (u, v - 14), (u, v)], "#644b3b")
    p.line((x + 16, y, x + 16, v - 14, u, v - 14), "#b6956e", 2)
    p.line((x, v, u, v), "#e4af71", 2)
    p.line((x + 3, y, x + 3, v - 3), "#100f19", 3)
    _glazing(p, box, key)
    return face


def _switchgear(room, face):
    """Light the painted harness and glazed ceramic ribs with the Sculta relief."""
    # The three stacks stand proud of the rusty backplate. Cast their shadows
    # down and right, preserving the highlights on the ceramic itself.
    lining = np.asarray(room.convert("L"), dtype=float)
    relief = np.clip((lining - 86) / 100, 0, 1)
    shadow = Image.fromarray((relief * 255).astype(np.uint8)).filter(
        ImageFilter.GaussianBlur(3)
    )
    shade = np.roll(np.asarray(shadow, dtype=float), (8, 11), axis=(0, 1))
    light = 1.08 + 0.26 * relief - 0.72 * shade / 255
    y, x = np.indices(lining.shape)
    light *= 0.52 + 0.48 * np.clip(np.minimum(x - 26, y - 12) / 20, 0, 1)

    # Fit the entire loom behind the steel return. Cropping to the opening
    # would cut through the lower loop and its two cable clamps.
    panel = face.crop(WINDOWS["relay1"]).resize((187, 182), Image.Resampling.LANCZOS)
    lit = np.asarray(panel, dtype=float) * light[13:195, 26:213, None]
    _steel_return(face)
    face.paste(Image.fromarray(np.clip(lit, 0, 255).astype(np.uint8)), (26, 13))
    return face


def _steel_return(face):
    """Fold the weathered metal of the frame around the recess."""
    # Each step into the aperture projects up and right in the flat plate.
    # The common façade shear then brings it onto the second isometric axis.
    sill = face.crop((10, 210, 214, 222)).resize((204, 16))
    side = face.crop((0, 13, 10, 210)).resize((16, 197))
    for i in range(16):
        face.paste(side.crop((i, 0, i + 1, 197 - i)), (10 + i, 13))
        face.paste(sill.crop((0, 15 - i, 204 - i, 16 - i)), (10 + i, 209 - i))
    p = ImageDraw.Draw(face)
    for x in (14, 78, 145, 196):
        p.line((x, 207, x + 12, 195), "#17161e", 3)
        p.line((x + 2, 207, x + 14, 195), "#746054")
    p.line((10, 209, 26, 194, 213, 194), "#0d0e17", 3)
    p.line((10, 208, 213, 208), "#867566")
    p.line((12, 13, 12, 207), "#53505d")


def _finish(room, face):
    """Use the original panel as grain without retaining its flat silhouettes."""
    rgb = np.asarray(room).astype(float)
    y, x = np.indices(rgb.shape[:2])
    old = np.asarray(face).astype(float)
    rgb += 0.32 * (old - np.roll(old, 1, axis=1))
    rgb *= [1.13, 0.91, 0.73]
    rgb += np.maximum(0, 1 - abs((x + 0.42 * y) % 110 - 43) / 9)[:, :, None] * [
        18,
        19,
        20,
    ]
    rgb *= np.clip(1.18 - abs(x - 110) / 310 - abs(y - 98) / 322, 0.45, 1)[:, :, None]
    return Image.fromarray(np.clip(rgb, 0, 255).astype(np.uint8))


def _glazing(p, box, key):
    """Set glazing bars in front of machinery and safety mesh over the belt."""
    x, y, u, v = box
    if key == "dispatch1":
        for i in range(x + 18, u, 7):
            for j in range(y + 6, v - 12, 7):
                p.point((i, j), "#552d26")
                p.point((i + 3, j + 3), "#43232a")
    for i in (x, *([72, 126, 180] if key == "estate1" else [68, 142]), u):
        p.line((i, y, i, v), "#15141f", 5)
        p.line((i + 2, y, i + 2, v), "#937454")
    p.line((x, 78, u, 78), "#15141f", 5)
    p.line((x, 80, u, 80), "#896445")


def storefront(original):
    """Build a closed three-cell shop cornice with a properly mitred return."""
    image = Image.new("RGBA", (203, 309))
    image.alpha_composite(original, (0, 71))
    p = ImageDraw.Draw(image)
    for row, depth, tone, side in [
        (39, 34, "#56444a", "#2e2636"),
        (30, 12, "#22202f", "#141322"),
        (25, 6, "#856248", "#453337"),
    ]:
        p.polygon(
            [(31, row + 84), (201, row), (201, row + depth), (31, row + 84 + depth)],
            tone,
            "#100f18",
        )
        p.polygon(
            [
                (0, row + 68),
                (31, row + 84),
                (31, row + 84 + depth),
                (0, row + 68 + depth),
            ],
            side,
            "#14121b",
        )
        p.line((32, row + 85, 200, row + 1), "#d2ab72")
    p.polygon([(0, 93), (169, 9), (201, 25), (31, 109)], "#37303e", "#82717a")
    for i in range(4, 165, 14):
        p.line((i, 93 - i // 2, i + 30, 108 - i // 2), "#171925")
    for i in range(40, 198, 14):
        p.line((i, 138 - i // 2, i + 5, 136 - i // 2), "#b68550", 2)
    return image
