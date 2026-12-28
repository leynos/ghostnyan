"""Sculpt each operation in Voxel Forge. Export the models and game together."""

import argparse
from dataclasses import dataclass, field
from pathlib import Path

from borough import (
    blocks,
    civic,
    culture,
    harbour,
    mills,
    offices,
    promenade,
    quay,
    transit,
)
from borough.site import MISSION, RESERVED, encode
from voxel_forge.vox_io import export_vox

VENUES = [
    blocks.tenement,
    blocks.washday,
    civic.baths,
    blocks.mall,
    *offices.VENUES,
    civic.soundcheck,
    civic.pavilion,
    *transit.VENUES,
    *mills.VENUES,
    *culture.VENUES,
    *promenade.VENUES,
    *quay.VENUES,
    *harbour.VENUES,
]


@dataclass
class Grid:
    """Decoded floor, deployment and paired vertical links for one section."""

    floor: set[tuple[int, int, int]] = field(default_factory=set)
    deployment: list[str] = field(default_factory=list)
    expected: set[tuple[int, int, int]] = field(default_factory=set)
    actual: set[tuple[int, int, int]] = field(default_factory=set)
    links: dict[tuple[int, int, int], tuple[int, int, int]] = field(
        default_factory=dict
    )


def verify(section):
    """Walk the exported grid, rejecting isolated cells and one-ended climbs."""
    rows = section.splitlines()[:63]
    if len(rows) != 63 or any(len(row) != 29 for row in rows):
        raise ValueError("a district needs three complete 29 by 21 surfaces")
    grid = _read_board(rows)
    _validate_board(grid)
    _check_reachability(grid)
    return len(grid.floor)


def _read_board(rows):
    """Decode walkable cells, shaft reservations and reciprocal links."""
    grid = Grid()
    for row, line in enumerate(rows):
        z, y = divmod(row, 21)
        for x, symbol in enumerate(line):
            p = x - 14, y - 10, z
            if symbol in "123456":
                _record_deployment(grid, p, symbol)
            if symbol in ".SH123456":
                grid.floor.add(p)
            if symbol == "^":
                grid.actual.add(p)
            if symbol in "SH":
                _record_climb(rows, p, symbol, grid)
    return grid


def _record_deployment(grid, p, symbol):
    """Keep squad posts on unique, free ground cells."""
    if p[2] != 0 or p[:2] in MISSION:
        raise ValueError("deployment requires a free ground tile")
    grid.deployment.append(symbol)


def _closed_shaft(rows, p, run):
    """Require an unoccupied opening for every step above the lower landing."""
    x, y, z = p
    return (
        z == 2
        or y + 10 < run
        or any(rows[(z + 1) * 21 + y + 10 - k][x + 14] != "-" for k in range(run))
    )


def _record_climb(rows, p, symbol, grid):
    """Reject obstructed shafts before registering either end of a link."""
    x, y, z = p
    run = 5 if symbol == "S" else 1
    if _closed_shaft(rows, p, run):
        raise ValueError(f"closed shaft above {p}")
    grid.expected.update((x, y - k, z) for k in range(1, run))
    q = x, y - run, z + 1
    if p in grid.links or q in grid.links:
        raise ValueError(f"shared landing at {p}")
    grid.links[p], grid.links[q] = q, p


def _validate_board(grid):
    """Check reservations, posts and the four vertical connections."""
    if grid.expected != grid.actual:
        raise ValueError(
            f"incorrect shaft reservation at {sorted(grid.expected ^ grid.actual)}"
        )
    if sorted(grid.deployment) != list("123456"):
        raise ValueError("expected six unique ground posts")
    if len(grid.links) != 8:
        raise ValueError(f"expected four pairs of landings, got {grid.links}")
    missing = (RESERVED | set(grid.links)) - grid.floor
    if missing:
        raise ValueError(f"unsupported mission cells: {missing}")


def _check_reachability(grid):
    """Flood through horizontal cells and the authored vertical links."""
    todo = [(-3, 5, 0)]
    unseen = grid.floor.copy()
    while todo:
        p = todo.pop()
        if p not in unseen:
            continue
        unseen.remove(p)
        x, y, z = p
        todo.extend([(x + 1, y, z), (x - 1, y, z), (x, y - 1, z), (x, y + 1, z)])
        if p in grid.links:
            todo.append(grid.links[p])
    if unseen:
        raise ValueError(
            f"{len(unseen)} unreachable cells including {sorted(unseen)[:6]}"
        )


def build(recipe):
    """Freeze and check a single venue, for example build(civic.baths)."""
    site = recipe()
    site.finish()
    section = encode(site)
    count = verify(section)
    return site, section, count


def main():
    """Write portable VOX sources and the embedded game sections together."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    output = parser.parse_args().directory
    output.mkdir(parents=True, exist_ok=True)
    sections = []
    for stage, recipe in enumerate(VENUES, 1):
        site, section, count = build(recipe)
        if site.scene.name != f"district-{stage:02}":
            raise ValueError(f"incorrect mission order: {recipe.__name__}")
        export_vox(site.scene, output / f"{stage:02}.vox")
        print(f"{stage:02} {recipe.__name__} {count} accessible tiles")
        sections.append(section)
    (output / "sections").write_text("\n\n".join(sections) + "\n")


if __name__ == "__main__":
    main()
