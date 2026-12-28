"""Choose floor details from the local material, use and shelter of a cell."""

from random import Random

# A piece of broken rail or a stripe should never become ambiguous scenery.
CLEAN = {"redtrack", "corral", "harbour", "ballast"}
CERAMIC = {"faience", "terrazzo", "lockers", "checker", "limestone", "veined"}
INDUSTRIAL = {"tread", "grating", "rust", "oil", "bronze"}
EQUIPMENT = {5, 7, 8, 13, 14, 15, 16, 17, 24, 25, 27}
GROUNDS = {2, 9, 18, 23, 26}
VARIANTS = 4


def _options(number, kind, sheltered):
    """Keep fallen leaves outside and oily cable runs out of public rooms."""
    if kind in CLEAN:
        return ()
    if kind == "moss":
        return ("leaves", "tuft")
    if kind == "carpet":
        return ("paper", "dust", "dust")
    if kind in {"ice", "faience", "lockers"}:
        return ("water", "splashes", "drain", "fracture")
    if kind in CERAMIC:
        return ("dust", "paper", "fracture", "inset")
    if kind in INDUSTRIAL:
        return ("scrape", "grease", "bolts", "rust", "scrape")
    if kind == "maple":
        return ("paper", "dust", "scrape")
    if kind == "pier":
        return ("scrape", "splashes", "paper", "rust")
    common = ["fracture", "dust", "paper", "patch"]
    if number in EQUIPMENT:
        common.extend(("grease", "bolts"))
    if number in GROUNDS:
        common.extend(("leaves", "leaves", "tuft"))
    if not sheltered:
        common.extend(("water", "water", "drain", "splashes"))
    return common


def _adjacent(point):
    x, y, z = point
    return [(x - 1, y, z), (x, y - 1, z), (x + 1, y, z), (x, y + 1, z)]


def _detail(site, point, kind, solid, protected):
    x, y, z = point
    sheltered = z < 2 and site.block(x, y, z + 1) is not None
    choices = _options(site.number, kind, sheltered)
    if not choices:
        return None
    neighbours = _adjacent(point)
    busy = any(site.block(*p, 1) for p in neighbours)
    # Reseed per address so adding a bench never redraws the whole floor.
    rng = Random(f"{site.number}:{x},{y},{z}/{kind}")
    if rng.random() >= (0.24 if busy else 0.104):
        return None
    if site.number in EQUIPMENT and busy and kind in INDUSTRIAL | {"slab", "asphalt"}:
        # A lead must issue from the equipment edge, with space at its free end.
        for side in range(2):
            edge = neighbours[side + 2]
            if (
                site.block(*neighbours[side], 1) == solid
                and site.block(*edge)
                and not site.block(*edge, 1)
                and edge not in protected
                and rng.random() < 0.5
            ):
                return ("-" if side else "") + f"d.lead{rng.randrange(VARIANTS)}"
    return f"d.{rng.choice(choices)}{rng.randrange(VARIANTS)}"


def dress(site, grid, materials, reserved, solid):
    """Decorate a finished volume without painting shafts, exits or objectives."""
    protected = reserved | site.exits | {(x, y, 0) for x, y in site.deployment}
    for key, x, y, z, w, h in site.pieces:
        if key in {"d.rail", "d.dockside", "d.landside", "d.trackbed"}:
            protected.update((x + i, y + j, z) for i in range(w) for j in range(h))
    for z in range(3):
        for x, y in grid:
            point = (x, y, z)
            material = site.block(*point)
            if not material or point in protected or site.block(*point, 1):
                continue
            if key := _detail(site, point, materials[material], solid, protected):
                site.mark(key, *point)
