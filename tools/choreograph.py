#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "numpy==2.3.5"]
# ///
"""Register downloaded PixelLab takes on a common boot pivot for the game."""

import argparse
from pathlib import Path

import numpy as np
from PIL import Image

SQUAD = ("onyx", "silver", "copper", "indigo")
CAST = (*SQUAD, "guard", "shield", "walker")
SIDE = 128
SOLES = 118
TARGET = Path(__file__).resolve().parents[1] / "examples/tenement/play/motion/art"
# One page per action. Columns are time, rows run clockwise from east.
PAGES = {
    "pace": 12,
    "links": 12,
    "shoot": 8,
    "flinch": 8,
    "down": 11,
    "use": 10,
    "mag": 10,
    "brace": 10,
    "stun": 10,
}
HERO_ONLY = {"brace", "stun", "use", "mag"}
HALF_TURN = {"down", "brace", "stun"}


def resolve(actor, action, direction):
    """Use the inspected pilot takes and account for three missing responses."""
    if action == "links":
        return ("rise7", "drop3", "climb")[direction], False
    if action == "use" and direction == 6 and actor in ("copper", "indigo"):
        return "mag6", False
    mirror = (
        direction in (3, 4, 5)
        and action in HALF_TURN
        or actor == "guard"
        and action == "shoot"
        and direction == 4
        or actor == "onyx"
        and direction == 3
        or actor == "indigo"
        and direction == 0
        and action not in HALF_TURN
    )
    if mirror:
        direction = (4 - direction) % 8
    if action == "pace":
        if actor == "onyx" and direction == 7:
            return "pace-loop", False
        if actor not in SQUAD and direction == 1:
            return "stride-loop", False
    return f"{action}{direction}", mirror


def read(path):
    """Reject empty or opaque frames before they can enter a page."""
    with Image.open(path) as raw:
        frame = raw.convert("RGBA")
    box = frame.getbbox()
    if frame.size != (160, 160) or not box or frame.getextrema()[3][0]:
        raise ValueError(f"invalid 160-pixel cutout {path}")
    return frame


def light(frame):
    """Give dark uniforms a cool, one-pixel skylight on their upper edges."""
    pixels = np.array(frame)
    body = pixels[:, :, 3] > 96
    rim = body & ~np.pad(body[:-1], ((1, 0), (0, 0)))
    rgb = pixels[:, :, :3].astype(np.float32)
    rgb = np.minimum(255, rgb * 1.15 + (3, 5, 9))
    rgb[rim] = np.minimum(255, rgb[rim] + (29, 36, 42))
    pixels[:, :, :3] = rgb.astype(np.uint8)
    pixels[~body] = 0
    return Image.fromarray(pixels)


def remove_sparks(frame, take):
    """Discard generated white sparks on quiet utility and contact frames."""
    if not take.startswith(("mag", "use", "stun")):
        return frame
    pixels = np.array(frame)
    spark = (pixels[:, :, 0] > 201) & (pixels[:, :, 1] > 166)
    pixels[spark] = 0
    return Image.fromarray(pixels)


def fit(frames, cols, sway):
    """Leave a transparent border without changing scale between frames."""
    while cols > 0:
        baseline = round(frames[0].getbbox()[3] * cols / 160)
        tiles = []
        for frame in frames:
            scaled = frame.resize((cols, cols), Image.Resampling.NEAREST)
            left, top, right, bottom = scaled.getbbox()
            anchor = max(bottom - sway, min(bottom + sway, baseline))
            dx, dy = (SIDE - cols) // 2, SOLES - anchor
            if min(left + dx, top + dy, SIDE - right - dx, SIDE - bottom - dy) < 1:
                break
            tile = Image.new("RGBA", (SIDE, SIDE))
            tile.paste(scaled, (dx, dy))
            tiles.append(light(tile))
        else:
            return tiles
        cols -= 1
    raise ValueError("take does not fit")


def register(actor, source, take, count):
    """Scale the whole take once, keeping a crouch shorter than its first pose."""
    frames = [remove_sparks(read(source / f"{i}.png"), take) for i in range(count)]
    base = frames[0].getbbox()
    height = 113 if actor == "walker" else 102
    ratio = height / (base[3] - base[1])
    if take == "climb":
        ratio = (115 if actor == "walker" else 110) / 148
    # A swinging leg can approach the camera without raising the shoulders.
    sway = 6 if take.startswith(("rise", "drop", "climb", "pace", "stride")) else 3
    return fit(frames, round(160 * ratio), sway)


def pack(root, actor, page):
    """Construct a complete sheet. No online generation or missing-frame fill."""
    count = PAGES[page]
    rows = 3 if page == "links" else 8
    sheet = Image.new("RGBA", (SIDE * count, SIDE * rows))
    for direction in range(rows):
        take, mirror = resolve(actor, page, direction)
        source = root / f"{actor}-{take}"
        for i, frame in enumerate(register(actor, source, take, count)):
            if mirror:
                frame = frame.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
            sheet.paste(frame, (SIDE * i, SIDE * direction))
    return sheet


def main():
    """Run e.g. uv run tools/choreograph.py downloads --only pace links."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--output", type=Path, default=TARGET)
    parser.add_argument("--only", choices=PAGES, nargs="+", default=list(PAGES))
    args = parser.parse_args()
    args.output.mkdir(exist_ok=True, parents=True)
    for actor in CAST:
        for page in args.only:
            if actor in SQUAD or page not in HERO_ONLY:
                sheet = pack(args.root, actor, page)
                sheet.save(args.output / f"{actor}-{page}.png")


if __name__ == "__main__":
    main()
