"""Project Anchor Tenant's two glazed balustrades around the tactical stair."""

from pathlib import Path

from PIL import Image, ImageDraw

# The lower and upper inset foot anchors are (128, 446) and (352, 142).
# Perpendicular offsets of 30 by 15 leave an aisle and two equipment casings.
_SIZE = (548, 552)
_EDGE = "#10121e"
_STEEL = "#9aaebb"


def _treads(draw):
    """Register every nosing to the same sixteen rises as the other flights."""
    for index in reversed(range(16)):
        x, y = 98 + 14 * index, 431 - 19 * index
        draw.polygon(
            [(x, y), (x, y - 12), (x + 60, y + 18), (x + 60, y + 30)],
            "#364450", _EDGE,
        )
        draw.polygon(
            [(x, y - 12), (x + 14, y - 19), (x + 74, y + 11), (x + 60, y + 18)],
            _STEEL,
        )
        for dx in range(4, 60, 4):
            h = y + dx // 2
            draw.line((x + dx, h - 11, x + dx, h - 2), "#192232", 2)
            draw.line((x + dx, h - 12, x + dx + 13, h - 18), "#516773")
        draw.line((x, y - 12, x + 60, y + 18), "#e0f4ef", 2)
        for dx in (0, 54):
            h = y + dx // 2 - 12
            draw.line((x + dx, h, x + dx + 12, h - 6), "#ffc44e", 5)


def _panel(draw, origin, near):
    """Project both ends of the rubber return along the horizontal landings."""
    x, y = origin
    rim = [
        (x - 14, y - 4), (x - 25, y - 11), (x - 28, y - 37),
        (x - 23, y - 52), (x, y - 64), (x + 224, y - 368),
        (x + 245, y - 378), (x + 254, y - 376), (x + 257, y - 339),
        (x + 252, y - 323),
    ]
    foot = [(x - 14, y + 7), (x, y), (x + 224, y - 304), (x + 252, y - 318)]
    draw.polygon(rim + foot[::-1], (55, 202, 222, 93 if near else 116))
    for dx in range(0, 225, 56):
        top = y - 63 - dx * 19 // 14
        draw.line((x + dx, top, x + dx, top + 61), "#244355", 3)
        draw.line((x + dx + 1, top, x + dx + 1, top + 61), "#9fcad0")
        draw.line((x + dx + 3, top + 14, x + dx + 13, top - 5), (192, 246, 255, 97), 3)
    for width, ink in [(13, _EDGE), (9, "#1b2c38"), (3, "#536d7a")]:
        draw.line(rim, ink, width, joint="curve")
    for width, ink in [(14, _EDGE), (10, "#475967"), (4, _STEEL)]:
        draw.line(foot, ink, width, joint="curve")
    draw.line([(a, b + 7) for a, b in rim[3:7]], "#6ae1e6", 2)


def _casing(draw):
    """Enclose the drive below the near rail with brushed service panels."""
    for i in reversed(range(8)):
        x, y = 158 + i * 28, 461 - i * 38
        bottom = 463 - i * 14
        draw.polygon(
            [(x, y), (x + 28, y - 38), (x + 28, bottom - 14), (x, bottom)],
            "#344354" if i % 2 else "#384858", _EDGE,
        )
        draw.line((x, y + 10, x + 28, y - 28), "#a57640", 2)
        if i > 2:
            draw.line((x + 2, y + 17, x + 2, bottom - 3), "#60717d")
            for row in range(5):
                h = bottom - 12 - row * 4
                draw.line((x + 6, h, x + 23, h - 9), "#141f2a", 2)
    draw.line((158, 463, 382, 351), _EDGE, 5)


def export(output: Path) -> None:
    """Write two registered layers for the Anchor Tenant climb.

    Parameters
    ----------
    output : Path
        Existing scenery directory. For example, export(Path("scenery"))
        writes a.glass.png behind the rider and n.glass.png in front.
    """
    back = Image.new("RGBA", _SIZE)
    front = Image.new("RGBA", _SIZE)
    draw = ImageDraw.Draw(back)
    _panel(draw, (98, 431), False)
    _treads(draw)
    draw = ImageDraw.Draw(front)
    _casing(draw)
    _panel(draw, (158, 461), True)
    back.save(output / "a.glass.png")
    front.save(output / "n.glass.png")
