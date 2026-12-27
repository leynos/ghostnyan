"""Sculpt the campaign in Voxel Forge and export sparse storeys for play."""

import argparse
from pathlib import Path

from voxel_forge.model import VoxelScene
from voxel_forge.vox_io import export_vox

# West and east wing widths, courtyard depth, bridge row and stair side.
# The order follows play/venues. Positive sides put the main stair east.
PLANS = [
    (8, 6, 4, 5, -1),
    (5, 8, 6, 2, 1),
    (6, 6, 3, 7, -1),
    (7, 7, 5, 4, 1),
    (8, 5, 7, 3, -1),
    (6, 8, 4, 6, 1),
    (7, 5, 6, 1, 1),
    (5, 6, 4, 5, -1),
    (5, 5, 3, 4, 1),
    (8, 8, 6, 6, -1),
    (6, 7, 5, 1, -1),
    (5, 8, 3, 7, 1),
    (5, 7, 3, 3, -1),
    (8, 6, 5, 2, 1),
    (6, 5, 7, 7, -1),
    (7, 6, 4, 3, 1),
    (5, 5, 5, 6, -1),
    (8, 7, 3, 5, 1),
    (7, 8, 5, 7, -1),
    (6, 7, 4, 2, 1),
    (5, 7, 6, 6, 1),
    (7, 5, 4, 1, -1),
    (8, 8, 3, 7, 1),
    (5, 6, 6, 4, -1),
    (5, 5, 3, 1, -1),
    (7, 7, 3, 6, 1),
    (8, 5, 6, 5, 1),
    (6, 8, 3, 2, -1),
    (6, 6, 7, 3, 1),
]
PALETTE = dict(
    zip(
        ".=~#HS^abcdefghiWw",
        [
            "61564a",
            "627686",
            "29718a",
            "402f31",
            "e8bc48",
            "f49647",
            "718f95",
            "cc6737",
            "b4966a",
            "a0c7c5",
            "ad9b78",
            "ecaa5c",
            "9c6546",
            "715741",
            "8c958a",
            "73717b",
            "3b4556",
            "3b4557",
        ],
        strict=True,
    )
)


def sculpt(stage, recipe):
    """Cut a courtyard from the podium, then build two linked roof towers."""
    west, east, depth, bridge, side = recipe
    scene = VoxelScene(f"district-{stage:02}")

    def box(z, left, right, back, front, key):
        scene.fill_box(left, right, z * 4, z * 4, back, front, "#" + PALETTE[key])

    box(0, -14, 14, -10, 10, ".")
    for x in range(-14, 15):
        for y in range(-10, 11):
            if abs(x) + abs(y) > 18 + stage % 5:
                scene.remove(x, 0, y)
            elif abs(x) <= 4 and y >= depth + 3:
                box(
                    0,
                    x,
                    x,
                    y,
                    y,
                    "~" if stage in (3, 9, 13, 18, 21, 25, 28, 29) else "#",
                )
    for z in (1, 2):
        scene.add_layer(f"Deck {z}")
        scene.active_layer = z
        outer = 14 - z
        front = 9 if z == 1 else bridge
        box(z, -outer, -14 + west, -10, front, ".")
        box(z, 14 - east, outer, -10, front, ".")
        back = -3 if z == 1 else -7
        box(z, -10, 10, -10, back, ".")
        row = bridge if z == 1 else bridge - depth
        box(z, -10, 10, row, row + 1, "=")

    # Locate each flight in a four-cell shaft. A ladder has no horizontal run.
    for z, edge, x in [(0, -2, side * (7 + stage % 3)), (1, -6, -side * 9)]:
        for run, col in [(4, x), (0, -side * 11 if z == 0 else side * 10)]:
            for step in range(run + 1):
                scene.remove(col, 4 * (z + 1), edge + step, z + 1)
                scene.place(
                    col,
                    4 * z,
                    edge + step,
                    "#" + PALETTE["^" if step < run else ("S" if run else "H")],
                    z,
                )
            scene.place(col, 4 * (z + 1), edge - 1, "#" + PALETTE["="], z + 1)
            for h in range(1, 4):
                scene.place(col, 4 * z + h, edge + run - h * run // 4, "#f49647", z)

    # Stagger two-cell partitions, preserving a cross-aisle at every landing.
    for z in (0, 1):
        for y in [-5, 0, 4] if z == 0 else [-6, 4]:
            for x in range(-12 + (stage + y) % 3, 12, 4):
                if abs(x) < 6 and y >= 0 or abs(x) >= 6 and y <= 0:
                    continue
                layer = scene.layers[z]
                if all(
                    layer.blocks.get((u, 4 * z, y)) == "#61564a" for u in (x, x + 1)
                ):
                    for u, key in [(x, "W"), (x + 1, "w")]:
                        scene.fill_box(
                            u, u, 4 * z, 4 * z + 2, y, y, "#" + PALETTE[key], z
                        )

    # Reserve the bases of equipment as physical cover.
    for z, layer in enumerate(scene.layers):
        for (x, h, y), colour in list(layer.blocks.items()):
            if colour != "#" + PALETTE["."] or y in (-7, -3, 2) or h % 4:
                continue
            if abs(x) < 6 and -3 <= y <= 6:
                continue
            if (x + stage + z) % 4 or (y + stage // 3 + z) % 4:
                continue
            key = "abcdefghi"[(x * 3 + y * 5 + z + stage) % 9]
            scene.place(x, h, y, "#" + PALETTE[key], z)
            scene.place(x, h + 1, y, "#" + PALETTE[key], z)
    return scene


def encode(scene):
    """Read back finished horizontal sections, retaining holes and cover."""
    symbols = {"#" + value: key for key, value in PALETTE.items()}
    cells = {
        (x, y, h): symbols[colour]
        for x, h, y, colour, _ in scene.all_blocks()
        if h % 4 == 0
    }
    return "\n".join(
        "".join(cells.get((x, y, h), "-") for x in range(-14, 15))
        for h in (0, 4, 8)
        for y in range(-10, 11)
    )


def main():
    """Write portable VOX sources and the embedded game sections together."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    output = parser.parse_args().directory
    output.mkdir(parents=True, exist_ok=True)
    sections = []
    for stage, recipe in enumerate(PLANS, 1):
        scene = sculpt(stage, recipe)
        export_vox(scene, output / f"{stage:02}.vox")
        sections.append(encode(scene))
    (output / "sections").write_text("\n\n".join(sections) + "\n")


if __name__ == "__main__":
    main()
