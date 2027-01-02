#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "numpy==2.3.5"]
# ///
"""Build projected repeat sheets and register PNG modules for the Rust painter."""

import argparse
from pathlib import Path

from borough import (
    edges,
    effects,
    fittings,
    joinery,
    helix,
    inlays,
    installations,
    midway,
    mounts,
    patina,
    risers,
    slip,
    stands,
    surfaces,
    works,
)

TOOLS = Path(__file__).parent
DISTRICT = TOOLS.parent / "examples/tenement/district"


def catalogue(name):
    """Keep equipment A–L and M–Z in separate lists for faster review."""
    if not name.startswith("p."):
        return "scenery"
    return "furniture" if name < "p.m" else "fittings"


def main():
    """Rebuild from checked-in inputs. Use --index after adding a prop."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--index", action="store_true", help="only refresh the PNG index"
    )
    args = parser.parse_args()
    output = DISTRICT / "scenery"
    if not args.index:
        surfaces.build(TOOLS / "borough/patterns", output)
        edges.build(output)
        joinery.build(TOOLS / "borough/patterns/joinery", output)
        helix.build(TOOLS / "borough/patterns", output)
        slip.build(TOOLS / "borough/patterns", output)
        stands.build(TOOLS / "borough/patterns", output)
        patina.build(output)
        works.build(output)
        effects.build(output)
        midway.build(output)
        risers.build(TOOLS / "borough/patterns", output)
        inlays.build(TOOLS / "borough/patterns", output)
        installations.build(TOOLS / "borough/patterns", output)
    stock = fittings.register()
    fittings.validate(output, stock)
    names = sorted(art.stem for art in output.glob("*.png"))
    sites = fittings.reservations(names=set(names))
    fittings.check_uses(fittings.certificates(stock, sites))
    mounts.export(stock, DISTRICT / "pivots.in")
    for group in ("furniture", "fittings", "scenery"):
        entries = "".join(
            f'    "{name}",\n' for name in names if catalogue(name) == group
        )
        (DISTRICT / (group + ".in")).write_text("scenery!(key,\n" + entries + ")\n")


if __name__ == "__main__":
    main()
