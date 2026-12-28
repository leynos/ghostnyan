#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0"]
# ///
"""Build the campaign atlas from a compiled tenement example and a mission seed."""

import argparse
import json
import subprocess
from io import BytesIO
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
FONT = Path(__file__).parent / "preview/media/DMMono_400Regular.ttf"
INK = "#101620"
WHITE = "#f7f1df"
GOLD = "#ffca09"
MINT = "#65ffdb"
RED = "#ff6748"
KEYS = {
    "crew": ("+", MINT),
    "defender": ("!", RED),
    "cache": ("C", GOLD),
    "resident": ("R", GOLD),
    "exit": ("E", MINT),
    "power": ("P", MINT),
    "stairs": ("S", WHITE),
    "ladder": ("L", WHITE),
}


def read(game, mission, seed=0, *, floor=None):
    """Read a compact deployment or a seed-zero district, e.g. read(game, 1, floor=2)."""
    if floor is not None and (seed != 0 or floor not in range(3)):
        raise ValueError("district floors 0 to 2 require seed zero")
    mode, selector = ("atlas", seed) if floor is None else ("deck", floor)
    raw = subprocess.run(
        [game, mode, str(mission), str(selector)],
        capture_output=True,
        timeout=120,
        check=False,
    )
    if raw.returncode:
        raise RuntimeError(raw.stderr.decode(errors="replace"))
    text, data = raw.stdout.split(b"\n\n", 1)
    title, *rows = text.decode().splitlines()
    name, area, item = title.split("|")
    cells = []
    im = Image.open(BytesIO(data)).convert("RGB")
    for line in rows:
        kind, *coords = line.split()
        x, y, z, u, v = map(int, coords)
        if not (56 <= u < im.width - 56 and 28 <= v < im.height - 28):
            raise ValueError(f"Clipped cell {line}")
        cells.append((kind, x, y, z, u, v))
    floor = {(x, y, z) for k, x, y, z, *_ in cells if k == "floor"}
    markers = [c for c in cells if c[0] in KEYS]
    if not all(tuple(c[1:4]) in floor for c in markers):
        raise ValueError(f"Marker outside floor in {name}")
    return (
        im,
        {
            "id": mission,
            "name": name,
            "area": area,
            "item": item,
            "seed": seed,
            "tiles": len(floor),
        },
        cells,
    )


def glyph(draw, point, kind, radius):
    """Use shape and lettering as well as colour to distinguish orders."""
    x, y = point
    char, colour = KEYS[kind]
    box = (x - radius, y - radius, x + radius, y + radius)
    if kind in ("crew", "defender"):
        draw.ellipse(box, fill=INK, outline=colour, width=3)
        draw.text(
            point,
            char,
            fill=colour,
            font=ImageFont.truetype(str(FONT), radius + 4),
            anchor="mm",
        )
    else:
        draw.rectangle(box, fill=colour, outline=INK, width=2)
        draw.text(
            point,
            char,
            fill=INK,
            font=ImageFont.truetype(str(FONT), radius + 4),
            anchor="mm",
        )


def overhead(cells):
    """Draw aligned floor plans at the same scale with separate upper landings."""
    extent = max(x for _, x, *_ in cells)
    left = 112
    step = 78
    split = left + (extent + 6) * step + 90
    im = Image.new("RGB", (split + 6 * step + 44, 1050), INK)
    draw = ImageDraw.Draw(im)
    label = ImageFont.truetype(str(FONT), 27)
    coord = ImageFont.truetype(str(FONT), 21)

    def centre(x, y, z):
        return (
            split + (x - extent + 4) * step if z else left + (x + 5) * step,
            184 + (y + 4) * step,
        )

    for start, level in [(left, "00   STREET"), (split, "01   GALLERY")]:
        draw.text((start - 36, 49), level, fill=GOLD, font=label)
        draw.line((start - 36, 95, start + 310, 95), fill=GOLD, width=3)
    for z in (0, 1):
        for x in range(extent - 4 if z else -5, extent + 1):
            draw.text(
                (centre(x, 0, z)[0], 121),
                str(x),
                font=coord,
                fill="#a6bbcd",
                anchor="mm",
            )
    for y in range(-4, 6):
        draw.text(
            (40, centre(0, y, 0)[1]), str(y), font=coord, fill="#a6bbcd", anchor="mm"
        )
    for k, x, y, z, *_ in cells:
        if k not in ("floor", "blocked"):
            continue
        a, b = centre(x, y, z)
        box = (a - 37, b - 37, a + 37, b + 37)
        draw.rectangle(
            box,
            fill=("#28475a" if z else "#253545") if k == "floor" else "#161e29",
            outline="#415265",
        )
        if k == "blocked":
            for offset in range(-24, 25, 12):
                draw.line(
                    (a + offset - 11, b + 25, a + offset + 11, b - 25),
                    fill="#566271",
                    width=2,
                )
        else:
            draw.rectangle((a - 1, b - 1, a + 1, b + 1), fill="#65778b")
    for k, x, y, z, *_ in cells:
        if k in KEYS:
            glyph(draw, centre(x, y, z), k, 24)
    for j, (k, _) in enumerate(KEYS.items()):
        a = 98 + j * ((im.width - 110) // 8)
        glyph(draw, (a, 990), k, 19)
        draw.text((a + 29, 990), k.upper(), font=coord, fill=WHITE, anchor="lm")
    return im


def export(game, out, mission, seed):
    im, meta, cells = read(game, mission, seed)
    key = f"{mission:02}"
    im.save(out / f"{key}-iso.webp", quality=93, method=4)
    meta.update(width=im.width, height=im.height)
    meta["pins"] = [(k, u, v) for k, _, _, _, u, v in cells if k in KEYS]
    overhead(cells).save(out / f"{key}-plan.png", compress_level=6)
    return meta


def floor_plan(cells):
    """Keep a common grid across cutaways so landings can be compared."""
    im = Image.new("RGB", (1560, 1160), INK)
    draw = ImageDraw.Draw(im)
    for k, x, y, _, *_ in cells:
        a, b = 780 + x * 50, 580 + y * 50
        if k.startswith(("door-", "wall-")):
            x0, y0 = a - 25, b - 25
            dx, dy = (0, 1) if k.endswith("-x") else (1, 0)
            draw.line((x0, y0, x0 + 50 * dx, y0 + 50 * dy), fill=WHITE, width=5)
            if k.startswith("door-"):
                draw.line(
                    (x0 + 6 * dx, y0 + 6 * dy, x0 + 44 * dx, y0 + 44 * dy),
                    fill=GOLD,
                    width=8,
                )
        elif k in KEYS:
            glyph(draw, (a, b), k, 20)
        else:
            colour = "#2b4758" if k == "floor" else "#171e29"
            draw.rectangle(
                (a - 24, b - 24, a + 24, b + 24), fill=colour, outline="#476071"
            )
            if k == "blocked":
                draw.line((a - 20, b + 20, a + 20, b - 20), fill="#697886", width=2)
    return im


def terrain(cells):
    """Index the active board at [y + 10][x + 14], e.g. S at a stair landing."""
    board = {}
    landings = {}
    for kind, x, y, *_ in cells:
        point = (x, y)
        if not (-14 <= x <= 14 and -10 <= y <= 10):
            raise ValueError(f"outside district at {point}")
        if kind in ("floor", "blocked"):
            if point in board:
                raise ValueError(f"terrain overlap at {point}")
            board[point] = "." if kind == "floor" else "#"
        elif kind in ("stairs", "ladder"):
            if point in landings:
                raise ValueError(f"landing overlap at {point}")
            landings[point] = "S" if kind == "stairs" else "H"
    for point, kind in landings.items():
        if board.get(point) != ".":
            raise ValueError(f"missing floor at landing {point}")
        board[point] = kind
    return [
        "".join(board.get((x, y), "-") for x in range(-14, 15)) for y in range(-10, 11)
    ]


def city(game, out, mission):
    """Export one stage with a switchable floor index for the operations atlas."""
    decks = []
    for level in range(3):
        im, meta, cells = read(game, mission, floor=level)
        if not cells or any(c[3] != level for c in cells):
            raise ValueError(f"Invalid section {mission}/{level}")
        key = f"{mission:02}-{level}"
        im.resize((2176, 1600), Image.Resampling.LANCZOS).save(
            out / f"{key}-iso.webp", quality=83, method=4
        )
        floor_plan(cells).save(out / f"{key}-plan.png")
        decks.append(
            {
                "tiles": meta["tiles"],
                "terrain": terrain(cells),
                "edges": [
                    (k, x, y)
                    for k, x, y, *_ in cells
                    if k.startswith(("wall-", "door-"))
                ],
                "width": im.width,
                "height": im.height,
                "pins": [(k, u, v) for k, _, _, _, u, v in cells if k in KEYS],
            }
        )
    meta.update(tiles=sum(d["tiles"] for d in decks), decks=decks)
    return meta


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--seed", type=int, default=0)
    parser.add_argument(
        "--game", type=Path, default=ROOT / "target/debug/examples/tenement"
    )
    parser.add_argument(
        "--city",
        action="store_true",
        help="Export three storeys per stage at seed zero",
    )
    args = parser.parse_args()
    if args.city and args.seed:
        parser.error("--city requires seed zero")
    args.directory.mkdir(exist_ok=True, parents=True)
    maps = [
        city(args.game, args.directory, i)
        if args.city
        else export(args.game, args.directory, i, args.seed)
        for i in range(1, 30)
    ]
    (args.directory / "stages.json").write_text(
        json.dumps(maps, indent=2) + "\n", encoding="utf8"
    )


if __name__ == "__main__":
    main()
