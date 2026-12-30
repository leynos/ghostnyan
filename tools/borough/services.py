"""Pipe and conveyor placement on the same cells as solid cover."""

from collections.abc import Sequence
from itertools import pairwise

from .site import PropStyle, Site

Point = tuple[int, int]

DELTAS = {"n": (0, -1), "e": (1, 0), "s": (0, 1), "w": (-1, 0)}


def _tank_at(site, x, y, z):
    """Require the adjoining voxel to belong to a placed vertical tank."""
    return any(_tank_contains(piece, x, y, z) for piece in site.pieces)


def _tank_contains(piece, x, y, z):
    """Check a candidate tank footprint at one level."""
    key, cx, cy, level, width, depth = piece
    return (
        key.lstrip("-").split("@", 1)[0] == "p.verticaltank"
        and level == z
        and cx - width // 2 <= x <= cx + (width - 1) // 2
        and cy - depth // 2 <= y <= cy + (depth - 1) // 2
    )


def chain(site: Site, material: str, z: int, points: Sequence[Point]) -> None:
    """Route a plain run, e.g. chain(site, "pipe", 0, [(0, 0), (0, 2)])."""
    _place_chain(site, _route_cells(points), (material, z, {}))


def manifold(site: Site, z: int, points: Sequence[Point]) -> None:
    """Join two tanks, e.g. manifold(site, 1, [(0, 0), (0, 2)]) between adjacent taps."""
    cells = _route_cells(points)
    _check_manifold(site, "pipe", z, cells)
    _place_chain(site, cells, ("pipe", z, {"manifold": True}))


def parcel_belt(site: Site, z: int, points: Sequence[Point]) -> None:
    """Place parcels every third cell, e.g. parcel_belt(site, 0, [(1, 0), (5, 0)])."""
    _place_chain(site, _route_cells(points), ("belt", z, {"parcels": True}))


def _route_cells(points: Sequence[Point]) -> list[Point]:
    """Expand control points and reject loops before placing anything."""
    if len(points) < 2:
        raise ValueError("a service run needs at least two control points")
    cells = []
    for (a, b), (x, y) in pairwise(points):
        cells.extend(_segment((a, b), (x, y)))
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
    n = abs(x - a) + abs(y - b)
    return [(a + (x - a) * i // n, b + (y - b) * i // n) for i in range(n)]


def _check_manifold(site, material, z, cells):
    """Require both exposed pipe ends to land against an installed tank."""
    if material != "pipe":
        raise ValueError("only a pipe can join a tank")
    for (x, y), (a, b) in [(cells[0], cells[1]), (cells[-1], cells[-2])]:
        if not _tank_at(site, 2 * x - a, 2 * y - b, z):
            raise ValueError(f"unconnected manifold at {x, y, z}")


def _place_chain(site, cells, spec):
    """Emit connectors in walk order so parcel spacing stays deterministic."""
    material, z, options = spec
    parcels = options.get("parcels", False)
    manifold = options.get("manifold", False)
    compass = {offset: k for k, offset in DELTAS.items()}
    for i, (x, y) in enumerate(cells):
        key = _joint_key(cells, i, (material, manifold, compass))
        site.prop(f"b.{material}{key}", (x, y, z), PropStyle(height=1))
        if parcels and i % 3 == 1:
            site.mark("p.packets", (x, y, z))


def _joint_key(cells, i, spec):
    """Name straight runs, bends and tank-facing endpoints."""
    material, manifold, compass = spec
    ends = _neighbour_directions(cells, i, compass)
    key = "".join(sorted(ends))
    return _terminal_key(key, material, manifold, compass) if len(ends) == 1 else key


def _neighbour_directions(cells, i, compass):
    """Read the directions of the preceding and following service cells."""
    x, y = cells[i]
    return {
        compass[(a - x, b - y)]
        for a, b in cells[max(0, i - 1) : i + 2]
        if (a, b) != (x, y)
    }


def _terminal_key(key, material, manifold, compass):
    """Cap a pipe at a tap or complete the drawn conveyor belt."""
    u, v = DELTAS[key]
    if material == "pipe":
        return ("joint" if manifold else "tap") + key
    return "".join(sorted((key, compass[-u, -v])))
