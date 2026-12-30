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
    _validate_panel((key, panel, kind), origin, size)
    dx = int(key.startswith("-"))
    dy = 1 - dx
    span = 1 if panel in {"bath", "turn"} else 3
    for n in range(span):
        a, b = x + n * dy, y + n * dx
        side = ((a - dx, b - dy, z), (a, b, z))
        yield side, kind if n == 1 else "w"


def _validate_panel(identity, origin, size):
    """Reject unsupported sizes and unknown door artwork."""
    key, panel, kind = identity
    if not panel or size != (1, 1):
        raise ValueError(f"invalid partition: {key} {origin}")
    if kind == "door" and panel not in DOORS:
        raise ValueError(f"unknown door panel: {panel}")


def _frame(room):
    """List all four borders, including the least visible front edges."""
    x, y, z, w, h = room
    for a, b in product(range(x, x + w), (y, y + h)):
        yield (a, b - 1, z), (a, b, z)
    for a, b in product((x, x + w), range(y, y + h)):
        yield (a - 1, b, z), (a, b, z)


def _valid_extent(room):
    """Keep a room's rectangle on one of the three district floors."""
    x, y, z, w, h = room
    return -14 <= x < x + w <= 15 and -10 <= y < y + h <= 11 and z in range(3)


def _unsupported_cell(cell, rows, occupied):
    """Reject cells already claimed or lacking a traversable surface."""
    a, b, z = cell
    return cell in occupied or rows[21 * z + b + 10][a + 14] in "-^"


def _room_cells(room, rows, occupied):
    """Reserve the supported floor cells of one intact room."""
    x, y, z, w, h = room
    if not _valid_extent(room):
        raise ValueError("invalid room extent")
    for a, b in product(range(x, x + w), range(y, y + h)):
        if _unsupported_cell((a, b, z), rows, occupied):
            raise ValueError(f"overlapping or unsupported room at {a, b, z}")
        occupied.add((a, b, z))


def _room_perimeter(room, edges):
    """Require a closed perimeter with a usable entry."""
    frame = set(_frame(room))
    sides = [edges.get(edge) for edge in frame]
    x, y, z, _, _ = room
    if "breach" in sides or None in sides:
        raise ValueError(f"open perimeter at {x, y, z}")
    if "door" not in sides:
        raise ValueError(f"no door to room at {x, y, z}")
    return frame


def _rooms(rooms, edges, rows):
    """An intact flat has its own footprint and at least one usable door."""
    occupied = set()
    perimeter = set()
    for room in rooms:
        _room_cells(room, rows, occupied)
        perimeter.update(_room_perimeter(room, edges))
    for side, kind in edges.items():
        if kind == "door" and side not in perimeter:
            raise ValueError(f"orphan door at {side}")


def _check_flights(links, edges, rows):
    """Neither the rising nor the descending route can pass through plaster."""
    for (x, y, z), top, upper in _rising_flights(links):
        for row, floor in product(range(top + 1, y + 1), (z, upper)):
            if _flight_is_obstructed((x, row, floor), (z, top), rows, edges):
                raise ValueError(f"obstructed flight at {x, row, floor}")


def _rising_flights(links):
    """Visit each stair once, from lower floor to upper landing."""
    for (x, y, z), (_, top, upper) in links.items():
        if upper > z:
            yield (x, y, z), top, upper


def _flight_is_obstructed(landing, flight, rows, edges):
    """A podium face ends flush below the first tread of the lower floor."""
    x, row, floor = landing
    lower, top = flight
    podium = (
        floor == lower and row == top + 1 and rows[lower * 21 + top + 10][x + 14] == "#"
    )
    return not podium and ((x, row - 1, floor), (x, row, floor)) in edges


def _record_sides(edges, stamp, floor, links):
    """Reject overlapping stamps and blocked door thresholds."""
    key, origin, size = stamp
    for side, kind in _sides(key, origin, size):
        _check_side(side, kind, edges, (floor, links))
        edges[side] = kind


def _check_side(side, kind, edges, surface):
    """Enforce unique edges and traversable openings."""
    if side in edges:
        raise ValueError(f"duplicate partition at {side}")
    if kind in {"door", "breach"} and not _clear_threshold(side, surface):
        raise ValueError(f"obstructed threshold at {side}")


def _clear_threshold(side, surface):
    """Both cells beside an opening must be walkable and link-free."""
    floor, links = surface
    return all(point in floor and point not in links for point in side)


def _record_line(line, edges, rooms, surface):
    """Parse one architectural stamp and reserve its structural edges."""
    token, *fields = line.split()
    x, y, z, w, h = map(int, fields)
    key = token.removeprefix("+")
    if key == "@room":
        rooms.append((x, y, z, w, h))
    floor, links = surface
    _record_sides(edges, (key, (x, y, z), (w, h)), floor, links)


def _bidirectional_stops(edges):
    """Return both traversals of every wall edge, excluding openings."""
    closed = {edge for edge, kind in edges.items() if kind not in {"door", "breach"}}
    return closed | {(b, a) for a, b in closed}


def walls(lines, floor, links):
    """Validate a complete section and return both directions of each hard stop."""
    edges = {}
    rooms = []
    for line in lines[63:]:
        _record_line(line, edges, rooms, (floor, links))
    _check_flights(links, edges, lines)
    _rooms(rooms, edges, lines)
    return _bidirectional_stops(edges)
