#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "numpy==2.3.5", "scipy==1.18.1"]
# ///
"""Register reviewed turnarounds as eight field bearings with a shared boot line."""

import argparse
import hashlib
import json
from pathlib import Path

import numpy as np
from field_cast import scale, unpack
from PIL import Image
from scipy import ndimage as ndi

# East clockwise in play. In the studio the camera sees the front first.
ORDER = (2, 1, 0, 7, 6, 5, 4, 3)
WIDTH, HEIGHT = 192, 160
FOOT = (96, 136)
# A head and an antenna are different reference points. Measure each stance.
STANCES = (
    ("21", 100),
    ("22", 109),
    ("23", 103),
    ("24", 103),
    ("26", 110),
    ("27", 111),
    ("29", 109),
    ("30", 128),
    ("31", 73),
    ("35b", 71),
    ("39", 132),
    ("22-shield", 109),
)


def studies():
    """Keep only accepted guides, including the retry of Hornet's missing turn."""
    path = Path(__file__).with_name("field-turns.json")
    recipes = json.loads(path.read_text(encoding="utf-8"))
    if list(recipes["studies"]) != [name for name, _ in STANCES]:
        raise ValueError("expected one approved brief per bearing strip")
    return recipes


def briefs(books, output):
    """Pair every prompt with the plate crop used in the art session, offline."""
    recipes = studies()
    figures = [body for sheet in unpack(books) for body in sheet]
    output.mkdir(parents=True)
    for name, details in recipes["studies"].items():
        figure = figures[details["person"] - 1]
        figure.save(output / f"{name}-reference.png")
        prompt = (
            details["description"] + "\n" + recipes["templates"][details["template"]]
        )
        (output / f"{name}.txt").write_text(prompt, encoding="utf-8")


def verify_takes(source):
    """Check archived PNG bytes before trying to reproduce the reviewed page."""
    for name, details in studies()["studies"].items():
        digest = hashlib.sha256((source / f"{name}.png").read_bytes())
        if digest.hexdigest() != details["sha256"]:
            raise ValueError(f"unreviewed source for {name}")


def components(image):
    """Extract a body by connectivity, keeping protruding barrels in the same view."""
    values = np.asarray(image)
    mask = values[:, :, 3] > 128
    labels, _ = ndi.label(mask, np.ones((3, 3)))
    count = np.bincount(labels.ravel())
    groups = {}
    for number, bounds in enumerate(ndi.find_objects(labels), 1):
        if count[number] < 5500:
            continue
        slot, piece = component(image, labels, number, bounds)
        if slot in groups or slot not in range(8):
            raise ValueError(f"overlapping turns at {slot}")
        groups[slot] = piece
    if len(groups) != 8:
        raise ValueError(f"expected eight turns, got {len(groups)}")
    return groups


def component(image, labels, number, bounds):
    """Isolate one labelled turn after checking its crop and grid position."""
    ys, xs = bounds
    width, height = image.size
    if touches_edge(xs, ys, image.size):
        raise ValueError("turn touches the edge of the source")
    x = (xs.start + xs.stop) * 2 // width
    y = (ys.start + ys.stop) // height
    values = np.asarray(image)
    piece = values[ys, xs].copy()
    piece[labels[ys, xs] != number] = 0
    return x + 4 * y, Image.fromarray(piece)


def touches_edge(xs, ys, size):
    """Reject crops with no transparent gutter on any side."""
    width, height = size
    return xs.start == 0 or ys.start == 0 or xs.stop == width or ys.stop == height


def contact(figure, flight):
    """Find the centre of the two supports independently of weapon length."""
    if flight:
        return figure.width // 2, figure.height + 50
    mask = np.asarray(figure.getchannel("A")) > 125
    rows = max(5, figure.height // 8)
    feet = np.flatnonzero(mask[-rows:].any(axis=0))
    x = int(feet.min() + feet.max()) // 2
    return x, figure.height - min(8, figure.height // 16)


def register(raw, name, target):
    """Check every registered frame for clear gutters before packing."""
    data = components(raw)
    # Hornet came back with both rear obliques exchanged. Its twin vents face us.
    sequence = (2, 1, 0, 7, 6, 3, 4, 5) if name == "35b" else ORDER
    for view in sequence:
        figure = scale(data[view], target)
        x, y = contact(figure, name.startswith("35"))
        left, top = FOOT[0] - x, FOOT[1] - y
        if (
            min(left, top, WIDTH - left - figure.width, HEIGHT - top - figure.height)
            < 2
        ):
            raise ValueError(f"clipped view {name} {view} at {left},{top}")
        frame = Image.new("RGBA", (WIDTH, HEIGHT))
        frame.paste(figure, (left, top))
        yield frame


def pack(source):
    """Keep a second Regular loadout for assignments requiring a physical shield."""
    page = Image.new("RGBA", (8 * WIDTH, len(STANCES) * HEIGHT))
    for index, (name, height) in enumerate(STANCES):
        with Image.open(source / f"{name}.png") as original:
            turns = register(original.convert("RGBA"), name, height)
            for direction, frame in enumerate(turns):
                page.paste(frame, (direction * WIDTH, index * HEIGHT))
    return page


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument(
        "--briefs", action="store_true", help="extract references from books"
    )
    mode.add_argument(
        "--verify", action="store_true", help="require approved source hashes"
    )
    parser.add_argument("source", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    if args.briefs:
        briefs(args.source, args.output)
        return
    if args.verify:
        verify_takes(args.source)
    pack(args.source).save(args.output)


if __name__ == "__main__":
    main()
