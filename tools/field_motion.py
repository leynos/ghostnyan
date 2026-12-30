#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "numpy==2.3.5", "scipy==1.18.1"]
# ///
"""Rebuild or inspect campaign performances from the reviewed offline sheets."""

import argparse
import json
from concurrent.futures import ProcessPoolExecutor
from dataclasses import dataclass
from pathlib import Path

from cast_motion import firing, rungs
from cast_motion.pages import MOVES, active
from cast_motion.patrol import LINKS
from cast_motion.reference import measure_skeleton
from cast_motion.supports import contacts
from cast_motion.workshop import BOOKS, stationary
from field_cast import ART
from field_turns import STANCES
from PIL import Image, ImageDraw


def build(name, output):
    """Keep worker inputs small and return metadata instead of raw decoded pages."""
    if name in BOOKS:
        return stationary(name, output)
    return active(name, output)


def compile_takes(output, jobs):
    """Reject existing paths, including incomplete earlier builds."""
    output.mkdir(parents=True)
    titles = [name for name, _ in STANCES] + list(BOOKS)
    with ProcessPoolExecutor(max_workers=jobs) as pool:
        tasks = [pool.submit(build, name, output) for name in titles]
        for task in tasks:
            print(*task.result(), flush=True)
    print(*contacts(output))
    firing.southwest_guard().save(output / "patrol.png", compress_level=9)


def read(directory, name):
    cells = json.loads((directory / f"{name}.json").read_bytes())
    with Image.open(directory / f"{name}.png") as page:
        return page.convert("RGBA"), cells


def paint(output, sheet, box, at):
    """Draw relative to the actual pivot, including an airborne actor's clear space."""
    x, y, w, h, u, v = box
    tile = sheet.crop((x, y, x + w, y + h))
    output.paste(tile, (at[0] - u, at[1] - v), tile)


@dataclass(frozen=True)
class ProofRow:
    """Ground line and column pitch for one inspection strip."""

    width: int
    height: int
    label: str
    below: int = 45


def row(proof, index, samples, layout):
    """Mark the ground line and a common vertical so jumps stay visible at 1:1."""
    draw = ImageDraw.Draw(proof)
    top = index * layout.height
    level = top + layout.height - layout.below
    draw.line([(0, level), (proof.width, level)], fill="#69757d")
    draw.text((6, top + 4), layout.label, fill="#f9cf73")
    for col, layers in enumerate(samples):
        foot = col * layout.width + layout.width // 2
        draw.line([(foot, level - 4), (foot, level + 4)], fill="#53d9c2")
        for sheet, box in layers:
            paint(proof, sheet, box, (foot, level))


def action_frames(clip, count):
    """Show one approach for links and two bearings for a travelling cycle."""
    frames = [j * (count - 1) // 3 for j in range(4)]
    if clip in LINKS:
        return [j * (count - 1) // 7 for j in range(8)]
    return [t + view * count for view in (1, 5) for t in frames]


def action_proof(art, output, name):
    sheet, cells = read(art, name)
    page = Image.new("RGB", (200 * 8, 200 * len(cells)), "#323342")
    for i, (clip, strip) in enumerate(cells.items()):
        count = MOVES.get(clip, 12)
        sequence = action_frames(clip, count)
        samples = [[(sheet, strip[t])] for t in sequence]
        row(page, i, samples, ProofRow(200, 200, f"{name}  /  {clip}"))
    page.save(output / f"{name}.png")


def station_grid(boxes):
    """Keep eight pixels around every registered pose and space above for type."""
    half = max(196, max(max(u, w - u) + 8 for _, _, w, _, u, _ in boxes))
    above = max(311, max(v + 22 for *_, v in boxes))
    below = max(45, max(h - v + 8 for _, _, _, h, _, v in boxes))
    return 2 * half, above + below, below


def station_proof(art, output):
    shadow, pads = read(art, "contact")
    for book in BOOKS:
        sheet, cells = read(art, book)
        for name, seq in cells.items():
            width, height, below = station_grid([pads[name][0], *seq])
            page = Image.new("RGB", (width * 4, height * 3), "#4d5660")
            for i in range(3):
                samples = [
                    [(shadow, pads[name][0]), (sheet, box)]
                    for box in seq[i * 4 : i * 4 + 4]
                ]
                label = f"{book} {name}  /  {4 * i}…{4 * i + 3}"
                row(page, i, samples, ProofRow(width, height, label, below))
            page.save(output / f"post-{name}.png")


def options():
    """Parse the one exclusive authoring command."""
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--pack", type=Path, metavar="NEW_DIR")
    mode.add_argument("--proof", type=Path, metavar="NEW_DIR")
    mode.add_argument("--measure", type=Path, metavar="SKELETON_JSON")
    mode.add_argument("--ladders", nargs=2, type=Path, metavar=("TAKES", "NEW_SHEET"))
    mode.add_argument("--aim", nargs=2, type=Path, metavar=("TAKES", "NEW_SHEET"))
    mode.add_argument("--ladder-briefs", type=Path, metavar="NEW_DIR")
    parser.add_argument(
        "--art", type=Path, default=ART / "motion", help="sheet directory for --proof"
    )
    parser.add_argument(
        "--jobs", type=int, choices=range(1, 5), default=4, help="workers for --pack"
    )
    return parser.parse_args()


def save_sheet(args):
    """Write a reviewed ladder or aim page without replacing existing art."""
    takes, path = args.ladders or args.aim
    art = rungs.pack(takes) if args.ladders else firing.pack(takes)
    with path.open("xb") as out:
        art.save(out, format="PNG", compress_level=9)


def proof_pages(args):
    """Render the checked motion contact sheets."""
    args.proof.mkdir(parents=True)
    for name, _ in STANCES:
        action_proof(args.art, args.proof, name)
    station_proof(args.art, args.proof)


def main():
    args = options()
    if args.measure:
        thigh, foot = measure_skeleton(json.loads(args.measure.read_bytes()))
        print(f"thigh {thigh:.5f}  toe {foot:.5f}")
    elif args.ladder_briefs:
        rungs.briefs(args.ladder_briefs)
    elif args.ladders or args.aim:
        save_sheet(args)
    elif args.proof:
        proof_pages(args)
    else:
        compile_takes(args.pack, args.jobs)


if __name__ == "__main__":
    main()
