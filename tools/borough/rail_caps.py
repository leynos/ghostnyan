"""Finish exposed railing runs with one upright at each clear end vertex."""


def _panels(pieces):
    """Yield railing panels, retaining their art name and grid direction."""
    for name, x, y, z, _, _ in pieces:
        art = name.lstrip("+")
        if art.lstrip("-").startswith("r.") and not art.endswith("-post"):
            yield name, x, y, z, art.startswith("-")


def _end_and_support(x, y, z, side):
    """Locate the free vertex and the climb cell hidden behind its upright."""
    if side:
        return (x, y + 1, z), (x - 1, y + 1, z)
    return (x + 1, y, z), (x + 1, y - 1, z)


def cap_rail_ends(site):
    """Add a post only where an exposed rail end has climb clearance."""
    rails = list(_panels(site.pieces))
    starts = {(x, y, z) for _, x, y, z, _ in rails}
    capped = set()
    for name, x, y, z, side in rails:
        end, next_support = _end_and_support(x, y, z, side)
        if end in starts or end in capped:
            continue
        if end in site.exits or next_support in site.exits:
            continue
        capped.add(end)
        site.mark(name + "-post", x, y, z)
