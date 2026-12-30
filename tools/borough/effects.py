"""Local illumination and registration details of individual stage apparatus."""

from math import exp
from random import Random

import numpy as np
from PIL import Image, ImageDraw, ImageFilter


def beam():
    """A shallow, weakening fan of light above the cinema seats."""
    # The reel projector lens is (+33,-36). The torn cloth is (+50,-174)
    # from the proscenium. Their stands are 13 cells east and 10 north.
    length = 56 * (13 + 10) + 50 - 33
    fall = 28 * (13 - 10) + 192 - 174 + 36
    v, u = np.indices((458, length + 104))
    distance = u / length
    width = 4 + distance * 91
    centre = 132 + distance * fall
    shaft = np.exp(-(((v - centre) / width) ** 2))
    falloff = np.clip((length + 104 - u) / 104, 0, 1)
    dust = 1 + 0.09 * np.sin((v - centre) / (width * 0.08))
    flare = np.exp(-(((u - length) / 78) ** 2 + ((v - centre) / 69) ** 2))
    opacity = (167 - 116 * distance) * shaft * dust * falloff + 44 * flare
    result = np.empty((*distance.shape, 4), dtype=np.uint8)
    result[:, :, :3] = [253, 226, 187]
    result[:, :, 3] = opacity.astype(np.uint8)
    return Image.fromarray(result)


def row():
    """Place footlights at the foot of a single screen or platform."""
    image = Image.new("RGBA", (512, 292))
    pen = ImageDraw.Draw(image)
    for i in range(8):
        x, y = 51 + 56 * i, 40 + 28 * i
        pen.ellipse((x - 7, y - 5, x + 7, y + 5), "#ff7932")
        pen.line((x - 4, y - 1, x + 4, y + 2), "#ffedb9", 5)
    return image


def pour():
    """Stack open moulds under a horizontal stream of molten metal."""
    image = Image.new("RGBA", (160, 208))
    p = ImageDraw.Draw(image)
    p.polygon(
        [(24, 160), (80, 188), (136, 160), (136, 116), (79, 88), (24, 116)],
        "#21202a",
        "#0d1318",
    )
    for i in range(4):
        p.line((25 + i * 16, 118 + i * 8, 25 + i * 16, 158 + i * 8), "#87422d", 4)
        p.line((133 - i * 16, 118 + i * 8, 133 - i * 16, 158 + i * 8), "#a87554", 3)
    for i, c in enumerate(("#ff660e", "#ff9b27", "#ffe568", "#ffffc6")):
        p.line((52, 101, 108, 129), c, 39 - i * 9)
    return image


def cables():
    """Suspension for the striker between two lateral roof beams."""
    image = Image.new("RGBA", (184, 398))
    p = ImageDraw.Draw(image)
    for x, y in [(39, 238), (139, 190)]:
        p.line((x, 0, x, y), "#2f201e", 6)
        for i in range(1, y, 5):
            p.line((x - 2, i + 2, x + 2, i), "#b38760", 3)
    return image


def wash():
    """Fade calm blue water into cracked, drained porcelain tiles."""
    image = Image.new("RGBA", (772, 416))
    p = ImageDraw.Draw(image)
    rng = Random(47)
    for i in range(18):
        p.ellipse(
            (i * 7, 48 + i * 5, 771 - i * 6, 360 - i * 4), (8, 30, 42, min(166, 8 * i))
        )
    image = image.filter(ImageFilter.GaussianBlur(16))
    p = ImageDraw.Draw(image)
    for _ in range(550):
        x = rng.randint(80, 690)
        y = rng.randint(64, 340)
        intensity = int(130 * exp(-((y - 208) ** 2 + (x - 380) ** 2 / 4) / 15876))
        p.line((x, y, x + rng.randint(6, 39), y), (123, 165, 193, intensity))
    return image


def build(output):
    """Bake stage-specific fittings. For example p.cables joins the bell and eaves."""
    beam().save(output / "p.beam.png")
    pour().save(output / "b.pour.png")
    row().save(output / "d.footlights.png")
    cables().save(output / "p.cables.png")
    wash().save(output / "d.wash.png")
