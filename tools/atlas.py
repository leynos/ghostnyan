#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "cuprum==0.2.0b2"]
# ///
"""Build the campaign atlas from a compiled tenement example and a mission seed."""

import argparse
import json
from io import BytesIO
from pathlib import Path
from typing import TypeAlias

from cuprum import Program, ProgramCatalogue, scoped, sh
from PIL import Image, ImageDraw, ImageFont

Cell: TypeAlias = tuple[str, int, int, int, int, int]
Metadata: TypeAlias = dict[str, int | str | list[tuple[str, int, int]]]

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


def run_game(game: Path, mission: int, seed: int, mode: str = "atlas") -> bytes:
    """Capture the byte-exact manifest and PNG from the selected game."""
    program = Program(str(game))
    catalogue = ProgramCatalogue.from_programs(program, name="atlas-game")
    with scoped(catalogue=catalogue):
        result = sh.make(program)(mode, str(mission), str(seed)).run_bytes_sync(
            timeout=120
        )
    if not result.ok:
        raise RuntimeError(result.stderr.decode(errors="replace"))
    return result.stdout


def parse_stream(raw: bytes) -> tuple[Image.Image, str, str, str, list[str]]:
    """Decode the complete protocol before accepting any board cells."""
    try:
        text, data = raw.split(b"\n\n", 1)
        title, *rows = text.decode("utf-8").splitlines()
        name, area, item = title.split("|")
        im = Image.open(BytesIO(data))
        im.load()
        if im.format != "PNG":
            raise ValueError("image is not PNG")
        return im.convert("RGB"), name, area, item, rows
    except (ValueError, UnicodeError, OSError) as exc:
        raise RuntimeError("Invalid atlas stream") from exc


def parse_cell(line: str, size: tuple[int, int]) -> Cell:
    """Reject a projected centre clipped by the exported canvas."""
    kind, *coords = line.split()
    x, y, z, u, v = map(int, coords)
    width, height = size
    if not (56 <= u < width - 56 and 28 <= v < height - 28):
        raise ValueError(f"Clipped cell {line}")
    return kind, x, y, z, u, v


def read(
    game: Path, mission: int, seed: int = 0, *, floor: int | None = None
) -> tuple[Image.Image, Metadata, list[Cell]]:
    """Reject a partial stream before writing a map."""
    mode, selector = _request(seed, floor)
    im, name, area, item, rows = parse_stream(run_game(game, mission, selector, mode))
    cells = [parse_cell(line, im.size) for line in rows]
    terrain_cells = {(x, y, z) for k, x, y, z, *_ in cells if k == "floor"}
    markers = [c for c in cells if c[0] in KEYS]
    if not all(tuple(c[1:4]) in terrain_cells for c in markers):
        raise ValueError(f"Marker outside floor in {name}")
    return (
        im,
        {
            "id": mission,
            "name": name,
            "area": area,
            "item": item,
            "seed": seed,
            "tiles": len(terrain_cells),
        },
        cells,
    )


def _request(seed: int, floor: int | None) -> tuple[str, int]:
    """Keep compact seeds separate from expanded floor indices."""
    if floor is None:
        return "atlas", seed
    if seed != 0 or floor not in range(3):
        raise ValueError("district floors 0 to 2 require seed zero")
    return "deck", floor


def glyph(
    draw: ImageDraw.ImageDraw, point: tuple[int, int], kind: str, radius: int
) -> None:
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


def centre(x: int, y: int, z: int, extent: int) -> tuple[int, int]:
    """Place ground and gallery cells on separate aligned grids."""
    left, step = 112, 78
    split = left + (extent + 6) * step + 90
    return (
        split + (x - extent + 4) * step if z else left + (x + 5) * step,
        184 + (y + 4) * step,
    )


def headings(draw: ImageDraw.ImageDraw, extent: int) -> None:
    """Draw floor names and axes once per panel."""
    left, step = 112, 78
    split = left + (extent + 6) * step + 90
    label = ImageFont.truetype(str(FONT), 27)
    coord = ImageFont.truetype(str(FONT), 21)
    for start, level in [(left, "00   STREET"), (split, "01   GALLERY")]:
        draw.text((start - 36, 49), level, fill=GOLD, font=label)
        draw.line((start - 36, 95, start + 310, 95), fill=GOLD, width=3)
    for z in (0, 1):
        for x in range(extent - 4 if z else -5, extent + 1):
            draw.text(
                (centre(x, 0, z, extent)[0], 121),
                str(x),
                font=coord,
                fill="#a6bbcd",
                anchor="mm",
            )
    for y in range(-4, 6):
        draw.text(
            (40, centre(0, y, 0, extent)[1]),
            str(y),
            font=coord,
            fill="#a6bbcd",
            anchor="mm",
        )


def floor_tiles(draw: ImageDraw.ImageDraw, cells: list[Cell], extent: int) -> None:
    """Draw walkable and obstructed cells before objective glyphs."""
    for k, x, y, z, *_ in cells:
        if k not in ("floor", "blocked"):
            continue
        floor_tile(draw, centre(x, y, z, extent), z, k)


def floor_tile(
    draw: ImageDraw.ImageDraw, point: tuple[int, int], z: int, kind: str
) -> None:
    """Draw one cell and its obstruction or floor detail."""
    a, b = point
    box = (a - 37, b - 37, a + 37, b + 37)
    draw.rectangle(
        box,
        fill=("#28475a" if z else "#253545") if kind == "floor" else "#161e29",
        outline="#415265",
    )
    if kind == "blocked":
        hatch(draw, point)
    else:
        draw.rectangle((a - 1, b - 1, a + 1, b + 1), fill="#65778b")


def hatch(draw: ImageDraw.ImageDraw, point: tuple[int, int]) -> None:
    """Mark an impassable tile with short diagonal strokes."""
    a, b = point
    for offset in range(-24, 25, 12):
        draw.line(
            (a + offset - 11, b + 25, a + offset + 11, b - 25),
            fill="#566271",
            width=2,
        )


def overhead(cells: list[Cell]) -> Image.Image:
    """Draw aligned floor plans at the same scale with separate upper landings."""
    extent = max(x for _, x, *_ in cells)
    split = 112 + (extent + 6) * 78 + 90
    im = Image.new("RGB", (split + 6 * 78 + 44, 1050), INK)
    draw = ImageDraw.Draw(im)
    headings(draw, extent)
    floor_tiles(draw, cells, extent)
    for k, x, y, z, *_ in cells:
        if k in KEYS:
            glyph(draw, centre(x, y, z, extent), k, 24)
    coord = ImageFont.truetype(str(FONT), 21)
    for j, (k, _) in enumerate(KEYS.items()):
        a = 98 + j * ((im.width - 110) // 8)
        glyph(draw, (a, 990), k, 19)
        draw.text((a + 29, 990), k.upper(), font=coord, fill=WHITE, anchor="lm")
    return im


def export(game: Path, out: Path, mission: int, seed: int) -> Metadata:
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
        else:
            floor_plan_cell(draw, k, (a,b))
    return im


def floor_plan_cell(draw, kind, point):
    """Draw one cutaway tile or objective marker."""
    if kind in KEYS:
        glyph(draw, point, kind, 20)
        return
    a, b = point
    colour = "#2b4758" if kind == "floor" else "#171e29"
    draw.rectangle((a - 24, b - 24, a + 24, b + 24), fill=colour, outline="#476071")
    if kind == "blocked":
        draw.line((a - 20, b + 20, a + 20, b - 20), fill="#697886", width=2)


Grid = dict[tuple[int, int], str]


def _terrain_cell(
    kind: str, point: tuple[int, int], board: Grid, landings: Grid
) -> None:
    """Record one floor, obstruction or vertical landing."""
    if not (-14 <= point[0] <= 14 and -10 <= point[1] <= 10):
        raise ValueError(f"outside district at {point}")
    if kind in ("floor", "blocked"):
        _floor_cell(kind, point, board)
    elif kind in ("stairs", "ladder"):
        _landing_cell(kind, point, landings)


def _floor_cell(kind: str, point: tuple[int, int], board: Grid) -> None:
    """Reject overlapping floor and obstruction records."""
    if point in board:
        raise ValueError(f"terrain overlap at {point}")
    board[point] = "." if kind == "floor" else "#"


def _landing_cell(kind: str, point: tuple[int, int], landings: Grid) -> None:
    """Reject duplicate vertical route markers."""
    if point in landings:
        raise ValueError(f"landing overlap at {point}")
    landings[point] = "S" if kind == "stairs" else "H"


def _overlay_landings(board: Grid, landings: Grid) -> None:
    """Every stair or ladder marker must sit on an active floor."""
    for point, kind in landings.items():
        if board.get(point) != ".":
            raise ValueError(f"missing floor at landing {point}")
        board[point] = kind


def terrain(cells):
    """Index the active board at [y + 10][x + 14], e.g. S at a stair landing."""
    board = {}
    landings = {}
    for kind, x, y, *_ in cells:
        _terrain_cell(kind, (x, y), board, landings)
    _overlay_landings(board, landings)
    return [
        "".join(board.get((x, y), "-") for x in range(-14, 15)) for y in range(-10, 11)
    ]


def _deck_summary(im, meta, cells):
    """Keep terrain and projected markers tied to one exported floor."""
    return {
        "tiles": meta["tiles"],
        "terrain": terrain(cells),
        "edges": [
            (k, x, y) for k, x, y, *_ in cells if k.startswith(("wall-", "door-"))
        ],
        "width": im.width,
        "height": im.height,
        "pins": [(k, u, v) for k, _, _, _, u, v in cells if k in KEYS],
    }


def _export_deck(game, out, mission, level):
    """Validate and write both projections for one named floor."""
    im, meta, cells = read(game, mission, floor=level)
    if not cells or any(c[3] != level for c in cells):
        raise ValueError(f"Invalid section {mission}/{level}")
    key = f"{mission:02}-{level}"
    width = 2176
    height = round(im.height * width / im.width)
    im.resize((width, height), Image.Resampling.LANCZOS).save(
        out / f"{key}-iso.webp", quality=83, method=4
    )
    floor_plan(cells).save(out / f"{key}-plan.png")
    return meta, _deck_summary(im, meta, cells)


def city(game, out, mission):
    """Export one stage with a switchable floor index for the operations atlas."""
    sections = [_export_deck(game, out, mission, level) for level in range(3)]
    meta = sections[-1][0]
    decks = [deck for _, deck in sections]
    meta.update(seed=0, tiles=sum(d["tiles"] for d in decks), decks=decks)
    return meta


def export_all(game: Path, out: Path, seed: int) -> None:
    """Write the stage index only after every image pair has been exported."""
    maps = [export(game, out, i, seed) for i in range(1, 30)]
    (out / "stages.json").write_text(json.dumps(maps, indent=2) + "\n", encoding="utf8")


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
    if not args.city:
        export_all(args.game, args.directory, args.seed)
        return
    maps = [city(args.game, args.directory, i) for i in range(1, 30)]
    (args.directory / "stages.json").write_text(
        json.dumps(maps, indent=2) + "\n", encoding="utf8"
    )


if __name__ == "__main__":
    main()
