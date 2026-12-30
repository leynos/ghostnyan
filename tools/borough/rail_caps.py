"""Finish exposed railing runs with one upright at each clear end vertex."""

from collections.abc import Iterator
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from .site import Site


def _panels(site: "Site") -> Iterator[tuple[str, int, int, int, bool]]:
    """Yield railing panels, retaining their art name and grid direction."""
    for name, x, y, z, _, _ in site.pieces:
        art = name.lstrip("+")
        if art.lstrip("-").startswith("r.") and not art.endswith("-post"):
            yield name, x, y, z, art.startswith("-")


def _end_and_support(
    x: int, y: int, z: int, side: bool
) -> tuple[tuple[int, int, int], tuple[int, int, int]]:
    """Locate the free vertex and the climb cell hidden behind its upright."""
    if side:
        return (x, y + 1, z), (x - 1, y + 1, z)
    return (x + 1, y, z), (x + 1, y - 1, z)


def cap_rail_ends(site: "Site") -> None:
    """Add a post only where an exposed rail end has climb clearance.

    Parameters
    ----------
    site
        The assembled floor layout. For example, a single isolated panel
        receives one matching post in the same cell unless a climb exits
        behind that post. Call once from the final placement pass.
    """
    rails = list(_panels(site))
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
