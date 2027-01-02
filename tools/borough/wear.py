"""Choose floor details from the local material, use and shelter of a cell."""

from __future__ import annotations

from collections.abc import Mapping, Sequence
from random import Random
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from .site import Site

Cell = tuple[int, int, int]
Materials = Mapping[str, str]

# A piece of broken rail or a stripe should never become ambiguous scenery.
CLEAN = {"contactplate", "redtrack", "corral", "harbour", "ballast"}
CERAMIC = {"faience", "terrazzo", "lockers", "checker", "limestone", "veined"}
INDUSTRIAL = {"tread", "grating", "rust", "oil", "bronze"}
EQUIPMENT = {5, 7, 8, 13, 14, 15, 16, 17, 24, 25, 27}
GROUNDS = {2, 9, 18, 23, 26}
VARIANTS = 4
SPECIAL = {
    "moss": ("leaves", "tuft"),
    "carpet": ("paper", "dust", "dust"),
    "ice": ("water", "splashes", "drain", "fracture"),
    "faience": ("water", "splashes", "drain", "fracture"),
    "lockers": ("water", "splashes", "drain", "fracture"),
    "maple": ("paper", "dust", "scrape"),
    "pier": ("scrape", "splashes", "paper", "rust"),
}


def _material_options(kind):
    """Select marks dictated by the ground material, before site-specific wear."""
    if kind in CLEAN:
        return ()
    if kind in SPECIAL:
        return SPECIAL[kind]
    if kind in CERAMIC:
        return ("dust", "paper", "fracture", "inset")
    if kind in INDUSTRIAL:
        return ("scrape", "grease", "bolts", "rust", "scrape")
    return None


def _options(number, kind, sheltered):
    """Keep fallen leaves outside and oily cable runs out of public rooms."""
    selected = _material_options(kind)
    if selected is not None:
        return selected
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


def _detail(site, point, context):
    """Select one deterministic mark for a walkable cell."""
    kind, solid, protected = context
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
    lead = (
        _lead(site, rng, (neighbours, solid, protected))
        if _has_lead_material(site.number, busy, kind)
        else None
    )
    if lead:
        return lead
    return f"d.{rng.choice(choices)}{rng.randrange(VARIANTS)}"


def _has_lead_material(number, busy, kind):
    """Restrict cables to occupied industrial equipment."""
    return number in EQUIPMENT and busy and kind in INDUSTRIAL | {"slab", "asphalt"}


def _lead(site, rng, context):
    """Draw a cable only from occupied equipment towards clear ground."""
    neighbours, solid, protected = context
    for side in range(2):
        edge = neighbours[side + 2]
        if not _open_lead(site, neighbours[side], edge, (solid, protected)):
            continue
        if rng.random() < 0.5:
            return ("-" if side else "") + f"d.lead{rng.randrange(VARIANTS)}"
    return None


def _open_lead(site, behind, edge, constraints):
    """A lead begins at solid machinery and ends on an open cell."""
    solid, protected = constraints
    return (
        site.block(*behind, 1) == solid
        and site.block(*edge)
        and not site.block(*edge, 1)
        and edge not in protected
    )


def dress(
    site: Site,
    grid: Sequence[tuple[int, int]],
    materials: Materials,
    occupancy: tuple[set[Cell], str],
) -> None:
    """Decorate a volume with (reserved cells, solid voxel) occupancy rules."""
    reserved, solid = occupancy
    protected = _protected(site, reserved)
    for z in range(3):
        for x, y in grid:
            _dress_cell(site, (x, y, z), (materials, solid, protected))


def _protected(site: Site, reserved: set[Cell]) -> set[Cell]:
    """Keep placed rail and platform footprints clear of decorative clutter."""
    protected = reserved | site.exits | {(x, y, 0) for x, y in site.deployment}
    for key, x, y, z, w, h in site.pieces:
        if key in {"d.rail", "d.dockside", "d.landside", "d.trackbed"}:
            protected.update((x + i, y + j, z) for i in range(w) for j in range(h))
    return protected


def _dress_cell(
    site: Site, point: Cell, context: tuple[Materials, str, set[Cell]]
) -> None:
    """Leave non-walkable and mission cells untouched."""
    materials, solid, protected = context
    material = site.block(*point)
    if _exclude_cell(site, point, material, protected):
        return
    if key := _detail(site, point, (materials[material], solid, protected)):
        site.mark(key, point)


def _exclude_cell(
    site: Site, point: Cell, material: str | None, protected: set[Cell]
) -> bool:
    """Skip empty, reserved and obstructed cells."""
    return not material or point in protected or bool(site.block(*point, 1))
