#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.13.*"
# dependencies = ["pillow==12.3.0", "opencv-python-headless==4.12.0.88", "cuprum==0.2.0b2"]
# ///
"""Inspect scenery against the game grid, a standing operative and a CRT desk."""

import re
from argparse import ArgumentParser, Namespace
from dataclasses import dataclass
from itertools import batched, product
from pathlib import Path

import cv2
from atlas import read
from borough.bays import SHEETS
from borough.fittings import (
    SCENERY,
    certificates,
    register,
    reservations,
    signature,
    span,
    validate,
)
from borough.mounts import pivot
from borough.projection import IDEAL, fit, measure, prepare
from borough.proof import atlas_overlay, card, plate
from PIL import Image


def deviation(image, axis):
    """Describe dominant directions and flag long edges that deserve another look."""
    if axis == "q":
        return "check curved or elevated silhouette by eye"
    values = []
    for edge in measure(image):
        if edge.length:
            warning = edge.reliable(image.width) and abs(abs(edge.angle) - IDEAL) > 1.6
            flag = "!" if warning else ""
            values.append(f"{flag}{edge.angle:+.1f} deg / {edge.length}px")
    return "   ".join(values) or "no measurable straight edge"


@dataclass(frozen=True)
class Trial:
    """Projected footprint and optional correction from an artist's take."""

    key: str
    axis: str
    size: tuple[int, int]
    width: int | None = None
    angles: tuple[float, float] | None = None


def validate_cutout(image: Image.Image) -> None:
    """Reject unusable alpha and oversized submissions before writing files."""
    if image.getbbox() is None or image.getchannel("A").getextrema()[0] == 255:
        raise ValueError("cutout must have both transparent and visible pixels")
    if image.height > 2400 or image.width > 3264:
        raise ValueError("cutout exceeds the native floor view")


def examine(path: Path, output: Path, trial: Trial) -> None:
    """Write a native trial, review board and proposed register line to scratch."""
    key, axis, size = trial.key, trial.axis, trial.size
    width, angles = trial.width, trial.angles
    if not re.fullmatch("[a-z][a-z0-9]*", key):
        raise ValueError("choose a short lower-case name")
    with Image.open(path) as raw:
        image = fit(prepare(raw), width, axis, angles) if width else raw.convert("RGBA")
    validate_cutout(image)
    receipt = signature(image, axis)
    board = plate(image, size, receipt.faces(size), pivot(key, image.size))
    image.save(output / f"p.{key}.png")
    board.save(output / f"{key}-proof.png")
    print(deviation(image, axis))
    print(receipt.receipt(key, [(size, receipt.faces(size))]))


def cards(source, stock, output):
    """Show the footprint and make problem silhouettes easy to locate at 1:1."""
    sites = reservations()
    order = sorted(stock, key=lambda k: (min(sites[k].values(), default=100), k))
    for key in order:
        with Image.open(source / f"p.{key}.png") as file:
            image = file.convert("RGBA")
        if key == "torrent":
            image = image.crop((0, 0, image.height, image.height))
        axis = stock[key].axis
        info = deviation(image, axis)
        if "!" in info:
            print(key, info)
        for (size, flip), stage in (sites[key] or {((1, 1), False): 0}).items():
            a, b = size
            view = plate(image, size, flip, pivot(key, image.size))
            label = f"{stage:02} {key} {image.width}x{image.height}  {a}x{b} " + (
                "mirror" if flip else axis
            )
            view.save(
                output / f"{stage:02}-{key}-{a}x{b}-{'left' if flip else 'right'}.png"
            )
            yield card(view, label, info)


def wall_cards(source, output):
    """Show continuous three-cell walls, e.g. four bays of the clinic."""
    for sheet, rows in SHEETS.items():
        for family, index in product(rows, range(4)):
            yield wall_card(source, output, sheet, f"{family}{index}")


def wall_card(source, output, sheet, key):
    """Inspect a single registered wall against its three-cell footprint."""
    with Image.open(source / f"w.{key}.png") as image:
        if image.size != (168, 276):
            raise ValueError(f"invalid three-cell projection: {key}")
        view = plate(image.convert("RGBA"), (3, 0), False, (-84, -234))
    view.save(output / f"wall-{key}.png")
    return card(view, key, f"{sheet}    3 cells / 192 px rise")


def sheets(views, output, prefix):
    """Reduce all parts of a card together, e.g. sixteen walls per sheet."""
    total = 0
    for index, batch in enumerate(batched(views, 16)):
        grid = Image.new("RGB", (1600, 1152), "#192330")
        for n, view in enumerate(batch):
            grid.paste(view, (400 * (n % 4), 288 * (n // 4)))
        grid.save(output / f"{prefix}{index:02}.jpg", quality=95)
        total += len(batch)
    return total


def sweep(source, output):
    """Validate the kit and render sheets of sixteen cards per page."""
    stock = register()
    validate(source, stock)
    total = sheets(cards(source, stock, output), output, "scale")
    for part, rows in certificates(stock, reservations()).items():
        (output / f"fittings-{part}.txt").write_text("\n".join(rows) + "\n")
    print(f"{len(stock)} props in {total} configurations")


def arguments() -> ArgumentParser:
    """Describe the four projection checks and their input requirements."""
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    commands = parser.add_subparsers(required=True, dest="command")
    trial = commands.add_parser("trial", help="inspect an uninstalled PNG")
    trial.add_argument("key")
    trial.add_argument("image", type=Path)
    trial.add_argument("axis", choices=["x", "y", "b", "q"])
    trial.add_argument("size", type=span)
    trial.add_argument(
        "--width",
        type=int,
        choices=range(1, 1537),
        metavar="PX",
        help="trim, grade, rectify and resize raw PixelLab art",
    )
    trial.add_argument("--angles", type=float, nargs=2, metavar=("LEFT", "RIGHT"))
    check = commands.add_parser("sweep", help="compare every placement to its register")
    check.add_argument("--source", type=Path, default=SCENERY)
    walls = commands.add_parser(
        "walls", help="review each projected bay beside an adult"
    )
    walls.add_argument("--source", type=Path, default=SCENERY)
    atlas = commands.add_parser("atlas", help="overlay full-resolution city maps")
    atlas.add_argument(
        "--game",
        type=Path,
        default=SCENERY.parents[3] / "target/release/examples/tenement",
    )
    return parser


def run_trial(args: Namespace, parser: ArgumentParser) -> None:
    """Validate rectification before measuring a candidate."""
    can_rectify = args.width and args.axis != "q"
    if args.angles and not can_rectify:
        parser.error("--angles needs --width and straight faces")
    examine(
        args.image,
        args.output,
        Trial(
            args.key,
            args.axis,
            args.size,
            args.width,
            tuple(args.angles) if args.angles else None,
        ),
    )


def annotate_atlas(args: Namespace) -> None:
    """Render all three floors of each shipped stage."""
    for stage, floor in product(range(1, 30), range(3)):
        stem = f"{stage:02}-{floor}-iso"
        frame, _, cells = read(args.game, stage, floor, "deck")
        atlas_overlay(frame, cells, args.output / f"{stem}.jpg")


def main():
    """Use 'trial', 'sweep', 'walls' or 'atlas' with a scratch output directory."""
    cv2.setNumThreads(1)
    parser = arguments()
    args = parser.parse_args()
    if args.output.resolve() == SCENERY.resolve():
        parser.error("review outside the game directory")
    args.output.mkdir(parents=True, exist_ok=True)
    if args.command == "trial":
        run_trial(args, parser)
    elif args.command == "walls":
        print(
            sheets(wall_cards(args.source, args.output), args.output, "bays"),
            "wall bays",
        )
    elif args.command == "sweep":
        sweep(args.source, args.output)
    else:
        annotate_atlas(args)


if __name__ == "__main__":
    main()
