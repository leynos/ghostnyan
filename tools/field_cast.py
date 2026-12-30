#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "numpy==2.3.5", "scipy==1.18.1"]
# ///
"""Register the six supplied field guide plates without cutting along cell borders."""

import argparse
import json
from pathlib import Path

import numpy as np
from borough.proof import plate as support_view
from PIL import Image
from scipy import ndimage as ndi

ART = Path(__file__).resolve().parents[1] / "examples/tenement/play/cast/art"
BOOKS = ("Night-People", "Heavy-Weather", "Still-Here-NPCs")
CELL = 384
# One measured pool of ground shadow per painted plate. Match its *ramp* to the
# surrounding blue-grey on the same plate. A global blue key eats the rail crew.
SHADOWS = (
    (54, 59, 74),
    (52, 63, 86),
    (47, 52, 72),
    (49, 59, 82),
    (47, 50, 69),
    (47, 51, 66),
)
WIDE = {
    **dict.fromkeys((15, 16, 17, 32, 34, 56, 58), (2, 1)),
    **dict.fromkeys((18, 20, 36, 38), (2, 2)),
    **dict.fromkeys((19, 37), (3, 2)),
    40: (3, 3),
}
SPANS = tuple(WIDE.get(i, (1, 1)) for i in range(1, 61))
# The source book still gives Lou a 3×2 base. His field wheels need a wider berth.
FIELD_SPANS = {19: (4, 3)}
# Painted height, percentage along the horizontal axis under the load,
# distance from the lowest ink to the floor centre. Flying bodies use a lift.
# The ground contact can be well behind an umbrella, rifle or shopping cart.
MARKS = (
    (96, 43, 9),
    (108, 50, 9),
    (101, 51, 8),
    (105, 58, 8),
    (103, 55, 9),
    (100, 39, 7),
    (112, 49, 8),
    (117, 60, 6),
    (85, 29, 8),
    (110, 48, 7),
    (49, 47, 8),
    (68, 37, 10),
    (56, 50, -37),
    (75, 50, 8),
    (90, 48, 16),
    (172, 47, 17),
    (125, 44, 26),
    (202, 52, 32),
    (423, 50, 69),
    (211, 50, 34),
    (94, 54, 9),
    (107, 38, 9),
    (80, 41, 6),
    (80, 39, 11),
    (104, 52, 9),
    (109, 49, 9),
    (110, 47, 8),
    (113, 34, 10),
    (109, 47, 9),
    (128, 48, 11),
    (72, 39, 6),
    (110, 49, 8),
    (85, 50, 5),
    (136, 50, 8),
    (66, 50, -54),
    (171, 46, 12),
    (192, 50, 29),
    (176, 43, 15),
    (132, 36, 9),
    (294, 51, 35),
    (108, 49, 8),
    (94, 46, 7),
    (94, 43, 6),
    (103, 46, 9),
    (104, 49, 7),
    (105, 63, 7),
    (103, 43, 8),
    (92, 33, 8),
    (104, 52, 8),
    (79, 49, 6),
    (99, 54, 7),
    (106, 42, 7),
    (103, 44, 6),
    (104, 43, 8),
    (105, 49, 9),
    (142, 48, 15),
    (108, 34, 7),
    (132, 50, 14),
    (103, 41, 6),
    (38, 50, 3),
)


def check_people(people):
    """Fail on a missing ID or a guide change that needs re-registration."""
    if [entry["i"] for entry in people] != list(range(1, 61)):
        raise ValueError("identity sequence differs from the six plates")
    for row, (width, depth) in zip(people, SPANS, strict=True):
        if row["size"] != f"{width}×{depth}":
            raise ValueError(f"unexpected footprint for {row['name']}")


def foreground(page, plate):
    """Flood only from patches of empty background, including holes in equipment."""
    data = np.asarray(page, dtype=np.float32)
    background = np.median(data[::10, ::6].reshape(-1, 3), axis=0)
    shadow = np.array(SHADOWS[plate], dtype=np.float32)
    ramp = background - shadow
    if ramp @ ramp < 500:
        raise ValueError("insufficient separation between ground and backdrop")
    level = np.sum((data - shadow) * ramp, axis=2) / (ramp @ ramp)
    nearest = shadow + np.clip(level, -0.17, 1.2)[:, :, None] * ramp
    match = np.max(np.abs(data - nearest), axis=2) <= 10
    clear = np.max(np.abs(data - background), axis=2) <= 7
    seeds = ndi.binary_erosion(clear, iterations=2)
    return ~ndi.binary_propagation(seeds, mask=match)


def _check_plate_edge(page, identity, bounds, mask):
    """Allow only the two measured top contacts on the supplied plates."""
    plate, index = identity
    xs, ys = bounds
    for actual, boundary in (
        (xs.start, 0),
        (xs.stop, page.width),
        (ys.stop, page.height),
    ):
        if actual == boundary:
            raise ValueError(f"figure touches plate edge at cell {index}")
    if ys.start != 0:
        return
    # Mint's sign and one curl on Des touch the top of the supplied art.
    top = {(0, 4): (1604, 1623), (4, 0): (147, 153)}.get((plate, index))
    edge = np.flatnonzero(mask[0]) + xs.start
    if (edge[0], edge[-1]) != top:
        raise ValueError(f"figure touches plate edge at cell {index}")


def _ordered_bodies(bodies, plate, count):
    """Reject missing or unassigned connected silhouettes."""
    if len(bodies) != count:
        raise ValueError(f"plate {plate} has {len(bodies)} complete bodies")
    return [bodies[i] for i in range(count)]


def _slot(page: Image.Image, bounds: tuple[slice, slice], grid: tuple[int, int]) -> int:
    """Assign a silhouette by its centre, even when the edges cross cells."""
    xs, ys = bounds
    columns, rows = grid
    col = (xs.start + xs.stop) * columns // (2 * page.width)
    row = (ys.start + ys.stop) * rows // (2 * page.height)
    return row * columns + col


def _body(
    page: Image.Image,
    identity: tuple[int, int],
    bounds: tuple[slice, slice],
    mask: np.ndarray,
) -> Image.Image:
    """Cut a single validated component, excluding neighbouring silhouettes."""
    _check_plate_edge(page, identity, bounds, mask)
    xs, ys = bounds
    body = page.crop((xs.start, ys.start, xs.stop, ys.stop))
    body.putalpha(Image.fromarray(mask))
    return body


def isolate(page, plate, columns=5, rows=2):
    """Recover connected silhouettes before assigning each centre to a guide slot."""
    if page.mode != "RGB":
        raise ValueError("expected an RGB plate")
    labels, _ = ndi.label(foreground(page, plate), np.ones((3, 3), int))
    counts = np.bincount(labels.ravel())
    bodies = {}
    for label, (ys, xs) in enumerate(ndi.find_objects(labels), 1):
        if counts[label] < 120:
            continue
        index = _slot(page, (xs, ys), (columns, rows))
        if index in bodies:
            raise ValueError(f"multiple bodies in cell {index}")
        bodies[index] = _body(page, (plate, index), (xs, ys), labels[ys, xs] == label)
    return _ordered_bodies(bodies, plate, rows * columns)


def _guide_assignment(path):
    """Read the site's one expected JSON assignment without evaluating JavaScript."""
    assignment = path.read_text(encoding="utf-8").split("=", maxsplit=1)
    if len(assignment) != 2 or assignment[0].strip() != "const [C,M,A,R,E]":
        raise ValueError("expected field guide data.js")
    return json.loads(assignment[1].strip().removesuffix(";"))


def _check_stage(ids):
    """Reject an empty stage or two appearances of one identity."""
    if not ids or len(set(ids)) != len(ids):
        raise ValueError("empty or duplicate mission cast")


def _check_roster(stage_ids):
    """Require every supplied identity across the authored appearances."""
    roster = [i for ids in stage_ids for i in ids]
    if len(roster) != 107:
        raise ValueError("incomplete mission casting")
    if set(roster) != set(range(1, 61)):
        raise ValueError("incomplete mission casting")


def _stage_ids(missions):
    """Keep the printed sequence and membership of the field guide export."""
    if [m["n"] for m in missions] != list(range(1, 30)):
        raise ValueError("unexpected mission sequence")
    stage_ids = [m["ids"] for m in missions]
    for ids in stage_ids:
        _check_stage(ids)
    _check_roster(stage_ids)
    return stage_ids


def read_guide(path):
    """Parse the site's exported JSON array as data without executing JavaScript."""
    people, missions, *_ = _guide_assignment(path)
    check_people(people)
    return people, _stage_ids(missions)


def unpack(source):
    """Keep the book and page order fixed independently of directory enumeration."""
    for plate in range(len(SHADOWS)):
        folder = source / BOOKS[plate // 2]
        with Image.open(folder / f"plate-{plate % 2 + 1}.png") as image:
            if image.size != (1774, 887):
                raise ValueError(f"unexpected resolution on plate {plate}")
            yield isolate(image, plate)


def scale(body, height):
    """Resample colour premultiplied by opacity, clearing RGB under zero alpha."""
    width = round(body.width * height / body.height)
    image = body.resize((width, height), Image.Resampling.LANCZOS)
    values = np.asarray(image).copy()
    values[values[:, :, 3] < 18] = 0
    frame = Image.fromarray(values)
    return frame.crop(frame.getbbox())


def portraits(bodies):
    """Leave a transparent gutter around each close-up to simplify offline reuse."""
    page = Image.new("RGBA", (5 * CELL, 2 * CELL))
    for index, body in enumerate(bodies):
        height = round(body.height * (CELL - 8) / max(body.size))
        picture = scale(body, height)
        x = index % 5 * CELL + (CELL - picture.width) // 2
        y = index // 5 * CELL + (CELL - picture.height) // 2
        page.paste(picture, (x, y))
    return page


def field_page(entries, figures, size=(1024, 2048)):
    """Pack the actual-size figures in height order, independent of their supports."""
    width = size[0]
    page = Image.new("RGBA", size)
    x, y, bottom = 1, 1, 1
    for i, frame in sorted(enumerate(figures), key=lambda row: -row[1].height):
        if x + frame.width >= width:
            x, y = 1, bottom + 1
        if y + frame.height >= page.height or x + frame.width >= width:
            raise ValueError("field image exceeds packing budget")
        page.paste(frame, (x, y))
        entries[i]["frame"] = [x, y, *frame.size]
        x += frame.width + 2
        bottom = max(bottom, y + frame.height + 1)
    return page.crop((0, 0, width, bottom))


def _field_entry(person, mark, span, figure):
    """Keep field identity text and its actual painted footprint together."""
    _, centre, drop = mark
    entry = {key: person[key] for key in ("i", "name", "side", "meta", "look", "line")}
    if (person["i"], person["name"]) == (7, "Floodlight Kaur"):
        entry["name"] = "Floodlight Singh"
        entry["look"] = entry["look"].replace("forces her into", "forces him into").replace(
            "She used to light", "He used to light"
        )
    if (person["i"], person["name"]) == (10, "Evelyn Quill, acting registrar"):
        entry["name"] = "Albion Quill, acting registrar"
        entry["look"] = entry["look"].replace("She has personally", "He has personally").replace(
            "two of her own", "two of his own"
        )
    if 51 <= person["i"] <= 53:
        entry["meta"] = entry["meta"].replace("pink rosette", "magenta rosette")
    # Heavy Weather's final field is a proposed weapon range. The playable
    # rules own all distance previews, even for these illustrated weapons.
    if 21 <= person["i"] <= 40:
        entry["meta"] = person["meta"].rsplit(" · ", 1)[0]
    if person["i"] == 19:
        entry["look"] = person["look"].replace(
            "blue container", "small blue freight box"
        )
    entry["span"] = list(FIELD_SPANS.get(person["i"], span))
    entry["pivot"] = [round(figure.width * centre / 100), figure.height - drop]
    return entry


def pack(people, stages, plates, output):
    """Write the playing pieces, six close-up sheets and the shared identity index."""
    entries, figures = [], []
    for i, (person, mark, span) in enumerate(zip(people, MARKS, SPANS, strict=True)):
        figure = scale(plates[i // 10][i % 10], mark[0])
        entries.append(_field_entry(person, mark, span, figure))
        figures.append(figure)
    field = field_page(entries, figures)
    output.mkdir(parents=True, exist_ok=True)
    field.save(output / "field.png", optimize=True)
    for n, page in enumerate(plates):
        portraits(page).save(output / f"plate-{n + 1}.png", optimize=True)
    text = _guide_json(entries, stages)
    (output / "guide.json").write_text(text, encoding="utf-8")


def _guide_json(entries: list[dict], stages: list[list[int]]) -> str:
    """Preserve the one-record-per-line format for reviewing individual edits."""
    rows = ",\n".join("    " + json.dumps(p, ensure_ascii=False) for p in entries)
    missions = ",\n".join("    " + json.dumps(s) for s in stages)
    return (
        '{\n  "people": [\n'
        + rows
        + '\n  ],\n  "stages": [\n'
        + missions
        + "\n  ]\n}\n"
    )


def proofs(art, output):
    """Check at native size with the scenery workshop's person, desk and grid."""
    people = json.loads((art / "guide.json").read_text(encoding="utf-8"))["people"]
    output.mkdir(parents=True)
    with Image.open(art / "field.png") as sheet:
        for number, entry in enumerate(people, 1):
            x, y, width, height = entry["frame"]
            body = sheet.crop((x, y, x + width, y + height))
            dx, dy = entry["pivot"]
            view = support_view(body, entry["span"], False, (-dx, -dy))
            view.save(output / f"{number:02}.png")


def main():
    """Read local authorized copies. The game never depends on the original books."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="fresh directory for inspection")
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--books", type=Path, help="local book folders and data.js")
    source.add_argument(
        "--proof", action="store_true", help="compare embedded figures to an adult"
    )
    args = parser.parse_args()
    if args.output.exists():
        parser.error("choose a fresh directory to preserve the previous registration")
    if args.proof:
        proofs(ART, args.output)
    else:
        people, stages = read_guide(args.books / "data.js")
        pack(people, stages, list(unpack(args.books)), args.output)


if __name__ == "__main__":
    main()
