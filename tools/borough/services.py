"""Pipe and conveyor placement on the same cells as solid cover."""

from itertools import pairwise

DELTAS = {"n": (0, -1), "e": (1, 0), "s": (0, 1), "w": (-1, 0)}


def chain(site, material, z, points, *, parcels=False, manifold=False):
    """Route a belt or main through orthogonal control points on a single level."""
    if len(points) < 2:
        raise ValueError("a service run needs at least two control points")
    cells = []
    for (a, b), (x, y) in pairwise(points):
        if (a == x) == (b == y):
            raise ValueError(f"empty or diagonal service run {a, b, x, y}")
        n = abs(x - a) + abs(y - b)
        cells.extend((a + (x - a) * i // n, b + (y - b) * i // n) for i in range(n))
    cells.append(points[-1])
    if len(set(cells)) != len(cells):
        raise ValueError("a service run cannot cross itself")
    if manifold:
        if material != "pipe":
            raise ValueError("only a pipe can join a tank")
        for (x, y), (a, b) in [(cells[0], cells[1]), (cells[-1], cells[-2])]:
            if not site.block(2 * x - a, 2 * y - b, z, 1):
                raise ValueError(f"unconnected manifold at {x, y, z}")
    compass = {offset: k for k, offset in DELTAS.items()}
    for i, (x, y) in enumerate(cells):
        ends = {
            compass[(a - x, b - y)]
            for a, b in cells[max(0, i - 1) : i + 2]
            if (a, b) != (x, y)
        }
        key = "".join(sorted(ends))
        if len(ends) == 1:
            u, v = DELTAS[key]
            if material == "pipe":
                key = ("joint" if manifold else "tap") + key
            else:
                key = "".join(sorted((key, compass[-u, -v])))
        site.prop(f"b.{material}{key}", x, y, z, height=1)
        if parcels and i % 3 == 1:
            site.mark("p.packets", x, y, z)
