"""Register individual bearings, hinges and tool contacts on the supplied field ink."""

import json
import math
from dataclasses import dataclass
from functools import cache
from pathlib import Path

from field_cast import ART
from PIL import Image, ImageChops, ImageDraw, ImageEnhance, ImageFilter

from .pages import Atlas

BORDER = 18
STEPS = 12
BOOKS = ("night", "weather", "tenants")
AMBER = "#ffcb70"
DARK = "#241c24"


@cache
def stock():
    """Read the same crop coordinates and ground supports as the mission roster."""
    index = json.loads((ART / "guide.json").read_text(encoding="utf-8"))
    with Image.open(ART / "field.png") as source:
        page = source.convert("RGBA")
    return {
        p["i"]: (page.crop((x, y, x + w, y + h)), tuple(p["pivot"]))
        for p in index["people"]
        for x, y, w, h in (p["frame"],)
    }


def local(x, y):
    return round(BORDER + x), round(BORDER + y)


def clock(centre, radii, angle):
    """Locate a spoke on the projected elliptical face of a wheel or capstan."""
    x, y = centre
    a, b = radii
    return x + a * math.cos(angle), y + b * math.sin(angle)


@dataclass(frozen=True)
class Pivot:
    """One rigid part's angle, displacement and backing width."""

    degrees: float = 0
    shift: tuple = (0, 0)
    backing: int = 2


class Rig:
    """Only the specified attachment moves. The chassis or planted boots stay put."""

    def __init__(self, person, tick):
        source, pivot = stock()[person]
        self.pivot = local(*pivot)
        self.image = Image.new(
            "RGBA", (source.width + 2 * BORDER, source.height + 2 * BORDER)
        )
        self.image.paste(source, (BORDER, BORDER))
        self.tick = tick
        self.phase = tick * math.tau / STEPS
        self.swing = math.sin(self.phase)
        self.load = (1 - math.cos(self.phase)) / 2

    def line(self, path, colour, width=1):
        ImageDraw.Draw(self.image).line(
            [local(*p) for p in path], fill=colour, width=width
        )

    def spot(self, centre, radii, colour):
        x, y = centre
        u, v = radii
        box = (local(x - u, y - v), local(x + u, y + v))
        ImageDraw.Draw(self.image).ellipse(box, fill=colour)

    def spindle(self, centre, spokes, ink):
        """Turn the spokes in the plane of the rim. Keep the housing stationary."""
        radii, count, angle = spokes
        colour, weight = ink
        for i in range(count):
            edge = clock(centre, radii, angle + i * math.tau / count)
            self.line([centre, edge], colour, weight)
        self.spot(centre, (weight, weight), DARK)

    def pivot_part(self, outline, joint, pose):
        """Separate a rigid moving part from the original at its measured seam."""
        offset = tuple(round(v) for v in pose.shift)
        if abs(pose.degrees) < 0.01 and offset == (0, 0):
            return
        matte = Image.new("L", self.image.size)
        ImageDraw.Draw(matte).polygon([local(*p) for p in outline], fill=255)
        brass = Image.new("RGBA", self.image.size)
        brass.paste(self.image, mask=matte)
        self.image.paste((0, 0, 0, 0), mask=matte)
        if pose.backing:
            self.backing(brass, pose.backing)
        arm = brass.rotate(
            pose.degrees,
            Image.Resampling.BICUBIC,
            center=local(*joint),
            translate=offset,
        )
        self.image.alpha_composite(arm)

    def restore(self, plate, outline):
        """Reapply a foreground support in front of a piece on a rear bearing."""
        mask = Image.new("L", self.image.size)
        ImageDraw.Draw(mask).polygon([local(*p) for p in outline], fill=255)
        self.image.paste(plate, mask=mask)

    def backing(self, brass, width):
        """Show a shaded length of sleeve under a piston where its base is exposed."""
        overlap = self.image.getchannel("A").filter(
            ImageFilter.MaxFilter(2 * width + 1)
        )
        seam = ImageEnhance.Brightness(brass).enhance(0.52)
        seam.putalpha(ImageChops.multiply(brass.getchannel("A"), overlap))
        self.image.alpha_composite(seam)


def routines():
    """Each station identity has one directed activity, including both rescue roles."""
    from .industry import WORKS
    from .neighbours import STREET
    from .residents import TENANTS

    return STREET | WORKS | TENANTS


def performance(person, tick):
    rig = Rig(person, tick)
    routines()[person](rig)
    return rig.image, rig.pivot


def stationary(book, destination):
    """Group by book for bounded decode and retain a separate cadence per actor."""
    page = Atlas()
    for person in sorted(routines()):
        if BOOKS[(person - 1) // 20] == book:
            for tick in range(STEPS):
                page.add(str(person), *performance(person, tick))
    return page.write(Path(destination), book, preserve_alpha=book == "tenants")
