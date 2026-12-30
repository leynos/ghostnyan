"""Pipe and conveyor placement on the same cells as solid cover."""

from collections.abc import Mapping, Sequence
from itertools import pairwise

from .site import PropStyle, Site

Point = tuple[int, int]

DELTAS = {"n": (0, -1), "e": (1, 0), "s": (0, 1), "w": (-1, 0)}


def chain(site: Site, material: str, z: int, points: Sequence[Point]) -> None:
    """Route a belt or main through orthogonal control points on one level."""
    _place_chain(site, (material, z, points), parcels=False)


def parcel_chain(site: Site, material: str, z: int, points: Sequence[Point]) -> None:
    """Route a conveyor and mark regularly spaced parcels along it."""
    _place_chain(site, (material, z, points), parcels=True)


def _place_chain(
    site: Site, route: tuple[str, int, Sequence[Point]], parcels: bool
) -> None:
    """Emit connectors in walk order so parcel spacing stays deterministic."""
    material, z, points = route
    cells = _route_cells(points)
    compass = {offset: key for key, offset in DELTAS.items()}
    for i, (x, y) in enumerate(cells):
        key = _joint_key(cells, i, compass)
        site.prop(f"b.{material}{key}", (x, y, z), PropStyle(height=1))
        if parcels and i % 3 == 1:
            site.mark("p.packets", (x, y, z))


def _route_cells(points: Sequence[Point]) -> list[Point]:
    """Expand control points and reject loops before placing anything."""
    if len(points) < 2:
        raise ValueError("a service run needs at least two control points")
    cells = []
    for start, end in pairwise(points):
        cells.extend(_segment(start, end))
    cells.append(points[-1])
    if len(set(cells)) != len(cells):
        raise ValueError("a service run cannot cross itself")
    return cells


def _segment(start: Point, end: Point) -> list[Point]:
    """Expand one non-empty orthogonal section without repeating its endpoint."""
    a, b = start
    x, y = end
    if (a == x) == (b == y):
        raise ValueError(f"empty or diagonal service run {a, b, x, y}")
    length = abs(x - a) + abs(y - b)
    return [
        (a + (x - a) * i // length, b + (y - b) * i // length) for i in range(length)
    ]


def _joint_key(cells: Sequence[Point], i: int, compass: Mapping[Point, str]) -> str:
    """Name straight runs and bends from neighbouring service cells."""
    x, y = cells[i]
    ends = {
        compass[(a - x, b - y)]
        for a, b in cells[max(0, i - 1) : i + 2]
        if (a, b) != (x, y)
    }
    if len(ends) == 1:
        u, v = DELTAS[next(iter(ends))]
        ends.add(compass[-u, -v])
    return "".join(sorted(ends))
