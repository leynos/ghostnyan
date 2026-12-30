"""Compile reviewed performances into cropped, pivoted PNG pages and frame tables."""

import json
from itertools import product
from pathlib import Path

import numpy as np
from field_cast import field_page
from PIL import Image

from .paint import ORIGIN
from .patrol import ACTIONS, CYCLES, LINKS, perform

LIMIT = (2048, 4096)
MOVES = CYCLES | ACTIONS


def _palette(name, colour, mask):
    """Keep the reviewed Night People colours stable as Lou's share of the page grows."""
    if name == "night":
        source = Path(__file__).with_name("night.hex")
        colours = bytes.fromhex(source.read_text(encoding="ascii"))
        if len(colours) != 255 * 3:
            raise ValueError("Night People needs 255 RGB colours")
        palette = Image.new("P", (1, 1))
        palette.putpalette(colours)
        return palette
    # A bounded sample covers the whole performance, including the fallen pose.
    screen = np.asarray(colour)[mask]
    pixels = screen[:: max(1, len(screen) // (256 * 1024))]
    return Image.fromarray(pixels[:, None, :]).quantize(colors=255)


def indexed(page, name):
    """Reserve one transparent index and quantize visible colours without noise."""
    colour = page.convert("RGB")
    mask = np.asarray(page.getchannel("A")) > 76
    palette = _palette(name, colour, mask)
    im = colour.quantize(palette=palette, dither=Image.Dither.NONE)
    data = np.asarray(im).copy()
    data[~mask] = 255
    im = Image.frombytes("P", im.size, data.tobytes())
    colours = palette.getpalette()[:765]
    im.putpalette(colours + [0] * (765 - len(colours)) + [0, 0, 0])
    im.info["transparency"] = 255
    return im


class Atlas:
    """Deduplicate equal registered poses while retaining the timing of each strip."""

    def __init__(self):
        self.images = []
        self.indices = {}
        self.boxes = []
        self.rows = {}

    def add(self, row, pose, origin=ORIGIN):
        """Keep boots and guns inside their cells and preserve the ground pivot."""
        box = pose.getbbox()
        if box is None:
            raise ValueError(f"empty pose in {row}")
        left, top, right, bottom = box
        if min(left, top, pose.width - right, pose.height - bottom) < 2:
            raise ValueError(f"pose in {row} meets margin at {box}")
        tile = pose.crop(box)
        key = (tile.size, tile.tobytes())
        if key not in self.indices:
            self.indices[key] = len(self.images)
            self.boxes.append({})
            self.images.append(tile)
        self.rows.setdefault(row, []).append(
            (self.indices[key], origin[0] - left, origin[1] - top)
        )

    def write(self, destination, name, *, preserve_alpha=False):
        """Share the field-page packing order and add a signed pivot per frame."""
        page = field_page(self.boxes, self.images, size=LIMIT)
        image = page if preserve_alpha else indexed(page, name)
        records = {
            row: [[*self.boxes[key]["frame"], u, v] for key, u, v in addresses]
            for row, addresses in self.rows.items()
        }
        if (
            not preserve_alpha
            and 255 in np.asarray(image)[np.asarray(page.getchannel("A")) > 76]
        ):
            raise ValueError("a solid texel was assigned to the transparent index")
        image.save(destination / f"{name}.png", compress_level=9)
        entries = [
            f'  "{key}": {json.dumps(row, separators=(",", ":"))}'
            for key, row in records.items()
        ]
        (destination / f"{name}.json").write_text(
            "{\n" + ",\n".join(entries) + "\n}\n", encoding="utf-8"
        )
        return name, len(self.images), image.size


def active(name, destination):
    """Clockwise strips start east. Vertical links use their single actual approach."""
    atlas = Atlas()
    moves = MOVES | ({"rest": 12} if name == "35b" else {})
    for action, count in moves.items():
        views = [LINKS[action]] if action in LINKS else range(8)
        for view, frame in product(views, range(count)):
            atlas.add(action, perform(name, view, action, frame))
    return atlas.write(Path(destination), name)
