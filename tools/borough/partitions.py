"""Read architectural edges from the actual stamps, independently of Rust."""

from itertools import product

DOORS = {"flat1", "ward3", "cells1"}
WALLS = {"w", "door", "cut", "breach"}


def _sides(key, origin, size):
    """A three-cell bay starts at the back vertex of the named diamond."""
    kind, _, panel = key.lstrip("-").partition(".")
    x, y, z = origin
    if kind not in WALLS or z < 0:
        return
    if not panel or size != (1, 1):
        raise ValueError(f"invalid partition: {key} {origin}")
    if kind == "door" and panel not in DOORS:
        raise ValueError(f"unknown door panel: {panel}")
    dx = int(key.startswith("-"))
    dy = 1 - dx
    span = 1 if panel in {"bath", "turn"} else 3
    for n in range(span):
        a, b = x + n * dy, y + n * dx
        side = ((a - dx, b - dy, z), (a, b, z))
        yield side, kind if n == 1 else "w"


def _frame(x, y, z, w, h):
    """List all four borders, including the least visible front edges."""
    for a, b in product(range(x, x + w), (y, y + h)):
        yield (a, b - 1, z), (a, b, z)
    for a, b in product((x, x + w), range(y, y + h)):
        yield (a - 1, b, z), (a, b, z)


def _rooms(rooms, edges, rows):
    """An intact flat has its own footprint and at least one usable door."""
    occupied = set()
    perimeter = set()
    for x, y, z, w, h in rooms:
        if not (-14 <= x < x + w <= 15 and -10 <= y < y + h <= 11 and z in range(3)):
            raise ValueError("invalid room extent")
        for a, b in product(range(x, x + w), range(y, y + h)):
            if (a, b, z) in occupied or rows[21 * z + b + 10][a + 14] in "-^":
                raise ValueError(f"overlapping or unsupported room at {a, b, z}")
            occupied.add((a, b, z))
        frame = set(_frame(x, y, z, w, h))
        perimeter.update(frame)
        sides = [edges.get(edge) for edge in frame]
        if "breach" in sides or None in sides:
            raise ValueError(f"open perimeter at {x, y, z}")
        if "door" not in sides:
            raise ValueError(f"no door to room at {x, y, z}")
    for side, kind in edges.items():
        if kind == "door" and side not in perimeter:
            raise ValueError(f"orphan door at {side}")


def _check_flights(links, edges, rows):
    """Neither the rising nor the descending route can pass through plaster."""
    for (x, y, z), (_, top, upper) in links.items():
        if upper <= z:
            continue
        for row, floor in product(range(top + 1, y + 1), (z, upper)):
            # A podium face ends flush under the last tread. The same
            # partition on the landing floor would block the traveller.
            if floor == z and row == top + 1 and rows[z * 21 + top + 10][x + 14] == "#":
                continue
            if ((x, row - 1, floor), (x, row, floor)) in edges:
                raise ValueError(f"obstructed flight at {x, row, floor}")


def walls(lines, floor, links):
    """Validate a complete section and return both directions of each hard stop."""
    edges = {}
    rooms = []
    for line in lines[63:]:
        token, *fields = line.split()
        x, y, z, w, h = map(int, fields)
        key = token.removeprefix("+")
        if key == "@room":
            rooms.append((x, y, z, w, h))
        for side, kind in _sides(key, (x, y, z), (w, h)):
            if side in edges:
                raise ValueError(f"duplicate partition at {side}")
            if kind in {"door", "breach"} and any(
                p not in floor or p in links for p in side
            ):
                raise ValueError(f"obstructed threshold at {side}")
            edges[side] = kind
    _check_flights(links, edges, lines)
    _rooms(rooms, edges, lines)
    closed = {edge for edge, kind in edges.items() if kind not in {"door", "breach"}}
    return closed | {(b, a) for a, b in closed}
