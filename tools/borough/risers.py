"""Light and weather sixteen steps across a four-tile run and one 192 px rise."""

from pathlib import Path
from random import Random

import numpy as np
from PIL import Image, ImageDraw, ImageOps

PALETTE = {
    "iron": ("#4e505b", "#262631", "#afa395"),
    "concrete": ("#787982", "#40414d", "#bfb8b0"),
    "signal": ("#55535b", "#282732", "#efad40"),
    "tile": ("#678492", "#344756", "#b6cace"),
    "stone": ("#a69d8b", "#5d554f", "#e6cfa1"),
    "carpet": ("#802236", "#45132b", "#dd9a53"),
}


def steps(key: str) -> Image.Image:
    """Meet the top flight exactly at (224,0) with a 56 by 28 tread width."""
    image = Image.new("RGBA", (280, 334))
    p = ImageDraw.Draw(image)
    tread, rise, rim = PALETTE[key]
    rng = Random(917)
    for i in reversed(range(16)):
        x, y = 14 * i, 304 - 19 * i
        p.polygon(
            [(x, y), (x, y - 12), (x + 56, y + 16), (x + 56, y + 28)], rise, "#111521"
        )
        p.polygon(
            [(x, y - 12), (x + 14, y - 19), (x + 70, y + 9), (x + 56, y + 16)], tread
        )
        p.line((x, y - 12, x + 56, y + 16), rim, 2)
        p.line((x, y - 9, x + 56, y + 19), "#292737")
        _step_grain(p, rng, (x, y), (rise, rim, tread))
        if key in ("signal", "iron"):
            _step_seams(p, x, y)
        if i % 4 == 0:
            _step_glints(p, x, y)
    return image


def _step_grain(p, rng, position, palette):
    """Weather the tread surface in a repeatable order."""
    x, y = position
    rise, rim, tread = palette
    for _ in range(64):
        dx, dy = rng.randrange(56), rng.randrange(17) - 17
        shade = rng.choice(["#5d5a58", rise, rim, tread])
        p.point((x + dx + 5, y + dy + dx // 2), shade)


def _step_seams(p, x, y):
    """Mark the narrow seams of an iron flight."""
    for dx in range(2, 54, 7):
        p.line(
            (x + dx, y - 11 + dx // 2, x + dx + 12, y - 17 + dx // 2),
            "#292b39",
            1,
        )


def _step_glints(p, x, y):
    """Set paired warm highlights at every fourth tread."""
    for dx in (2, 43):
        p.line((x + dx, y - 6 + dx // 2, x + dx + 9, y - 2 + dx // 2), "#c87739", 6)
        p.line((x + dx, y - 6 + dx // 2, x + dx + 9, y - 2 + dx // 2), "#ffdf94", 2)


def handrail(style: str) -> Image.Image:
    """Run a thin, continuous handrail down the near stringer."""
    image = Image.new("RGBA", (228, 372))
    p = ImageDraw.Draw(image)
    colour = "#edbe64" if style == "brass" else "#aaaab0"
    for x in range(1, 227, 28):
        y = 305 - x * 19 // 14
        p.line((x, y, x, y + 65), "#181722", 5)
        p.line((x - 1, y, x - 1, y + 65), colour, 1)
    for y, width in [(0, 7), (29, 4), (60, 9)]:
        p.line((0, y + 306, 225, y + 1), "#191821", width)
        p.line((0, y + 304, 225, y - 1), colour, 2)
    return image


def ladder() -> Image.Image:
    """Hook both uprights over the sill, with a kick plate behind the rungs."""
    image = Image.new("RGBA", (70, 258))
    p = ImageDraw.Draw(image)
    for i in (0, 192):
        p.polygon(
            [(1, i + 13), (68, i + 46), (70, i + 60), (2, i + 28)], "#363b49", "#161a25"
        )
    for i in range(13):
        y = 17 + i * 16
        p.line((12, y, 57, y + 23), "#11151f", 7)
        p.line((12, y - 2, 57, y + 21), "#b3afa1", 2)
    for x, y in [(11, 0), (56, 22)]:
        p.line((x, y + 3, x, y + 220), "#15151c", 10)
        p.line((x - 2, y + 4, x - 2, y + 218), "#d99145", 4)
        p.line((x - 4, y + 4, x - 4, y + 218), "#f3ce83")
        p.line((x - 2, y + 15, x - 2, y + 22), "#26212a", 6)
    return image


def landing() -> Image.Image:
    """Backing and cheek plates locate a cutaway's missing upper floor."""
    image = Image.new("RGBA", (112, 79))
    p = ImageDraw.Draw(image)
    p.polygon(
        [(0, 28), (56, 0), (111, 28), (111, 49), (55, 78), (0, 49)],
        "#292d39",
        "#111622",
    )
    p.polygon([(0, 28), (56, 0), (111, 28), (55, 56)], "#424451", "#adaa9d")
    for i in range(6):
        p.line((8 * i, 28 - 4 * i, 56 + 8 * i, 56 - 4 * i), "#2e3039", 2)
    for i in range(4):
        x = 14 * i + 7
        p.line((x, x // 2 + 35, x + 6, x // 2 + 38), "#e3a550", 4)
    return image


def register(
    stair: Path,
    target: Path,
    contacts: tuple[tuple[int, int], tuple[int, int], tuple[int, int]],
    outline: list[tuple[int, int]],
) -> None:
    """Map the two landings and the transverse vector onto the three-cell flight."""
    origin, run, width = contacts
    picture = Image.open(stair).convert("RGBA")
    target_axes = np.array([[224, 168], [-304, 84]])
    matrix = np.array([run, width]).T @ np.linalg.inv(target_axes)
    shift = np.array(origin) - matrix @ np.array([128, 390])
    transform = np.column_stack((matrix, shift)).flatten().tolist()
    # Split the near balustrade so it can cover boots as the operative passes.
    edge = Image.new("L", picture.size)
    ImageDraw.Draw(edge).polygon(outline, 255)
    for part, mask in [("a", ImageOps.invert(edge)), ("n", edge)]:
        layer = Image.new("RGBA", picture.size)
        layer.paste(picture, mask=mask)
        layer.transform(
            (520, 496), Image.Transform.AFFINE, transform, Image.Resampling.BICUBIC
        ).save(target.with_name(f"{part}.{target.name}.png"))


def ceremonial(source: Path, output: Path) -> None:
    """Keep the museum and shopping centre on the standard run and rise."""
    register(
        source / "baluster.png",
        output / "marble",
        ((308, 291), (-155, -223), (-160, 81)),
        [
            (0, 0),
            (78, 46),
            (132, 98),
            (175, 141),
            (204, 184),
            (218, 193),
            (229, 218),
            (232, 277),
            (223, 322),
            (0, 332),
        ],
    )
    register(
        source / "escalator.png",
        output / "glass",
        ((50, 265), (164, -190), (93, 46)),
        [
            (66, 311),
            (65, 262),
            (75, 239),
            (126, 215),
            (212, 69),
            (223, 60),
            (280, 36),
            (297, 36),
            (297, 311),
        ],
    )


def build(source: Path, output: Path) -> None:
    """Export material variants for the same links, e.g. a.stone.png."""
    ceremonial(source, output)
    for key in PALETTE:
        steps(key).save(output / f"a.{key}.png")
    for key in ("silver", "brass"):
        handrail(key).save(output / f"n.{key}.png")
    landing().save(output / "t.cap.png")
    ladder().save(output / "t.ladder.png")
