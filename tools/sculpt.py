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


class Sculptor:
    """Apply one venue recipe to a native Voxel Forge scene."""

    def __init__(self, stage: int, recipe: tuple[int, int, int, int, int]) -> None:
        self.stage = stage
        self.west, self.east, self.depth, self.bridge, self.side = recipe
        self.scene = VoxelScene(f"district-{stage:02}")

    def box(
        self, z: int, columns: tuple[int, int], rows: tuple[int, int], key: str
    ) -> None:
        """Fill one horizontal storey span with a palette material."""
        left, right = columns
        back, front = rows
        self.scene.fill_box(left, right, z * 4, z * 4, back, front, "#" + PALETTE[key])

    def podium(self) -> None:
        """Cut the courtyard edge and stage-specific wet machinery bay."""
        self.box(0, (-14, 14), (-10, 10), ".")
        for x in range(-14, 15):
            for y in range(-10, 11):
                self.podium_cell(x, y)

    def podium_cell(self, x: int, y: int) -> None:
        """Remove the open edge or reserve the middle machinery bay."""
        if abs(x) + abs(y) > 18 + self.stage % 5:
            self.scene.remove(x, 0, y)
        elif self.is_machinery_bay(x, y):
            key = "~" if self.stage in (3, 9, 13, 18, 21, 25, 28, 29) else "#"
            self.box(0, (x, x), (y, y), key)

    def is_machinery_bay(self, x: int, y: int) -> bool:
        """Keep the wet or fenced strip inside the central podium."""
        if abs(x) > 4:
            return False
        return y >= self.depth + 3

    def decks(self) -> None:
        """Build staggered wings and two cross-building bridges."""
        for z in (1, 2):
            self.scene.add_layer(f"Deck {z}")
            self.scene.active_layer = z
            outer = 14 - z
            front = 9 if z == 1 else self.bridge
            self.box(z, (-outer, -14 + self.west), (-10, front), ".")
            self.box(z, (14 - self.east, outer), (-10, front), ".")
            back = -3 if z == 1 else -7
            self.box(z, (-10, 10), (-10, back), ".")
            row = self.bridge if z == 1 else self.bridge - self.depth
            self.box(z, (-10, 10), (row, row + 1), "=")

    def flight(self, z: int, edge: int, run: int, col: int) -> None:
        """Reserve a stair or ladder shaft and its paired upper landing."""
        for step in range(run + 1):
            self.scene.remove(col, 4 * (z + 1), edge + step, z + 1)
            key = "^" if step < run else ("S" if run else "H")
            self.scene.place(col, 4 * z, edge + step, "#" + PALETTE[key], z)
        self.scene.place(col, 4 * (z + 1), edge - 1, "#" + PALETTE["="], z + 1)
        for h in range(1, 4):
            self.scene.place(col, 4 * z + h, edge + run - h * run // 4, "#f49647", z)

    def shafts(self) -> None:
        """Locate paired flights on opposite sides of each upper deck."""
        for z, edge, x in [
            (0, -2, self.side * (7 + self.stage % 3)),
            (1, -6, -self.side * 9),
        ]:
            for run, col in [
                (4, x),
                (0, -self.side * 11 if z == 0 else self.side * 10),
            ]:
                self.flight(z, edge, run, col)

    def partition(self, z: int, x: int, y: int) -> None:
        """Place a two-cell wall only when both bases remain solid."""
        layer = self.scene.layers[z]
        if all(layer.blocks.get((u, 4 * z, y)) == "#61564a" for u in (x, x + 1)):
            for u, key in [(x, "W"), (x + 1, "w")]:
                self.scene.fill_box(u, u, 4 * z, 4 * z + 2, y, y, "#" + PALETTE[key], z)

    def partitions(self) -> None:
        """Stagger walls while retaining a cross-aisle at each landing."""
        for z in (0, 1):
            for y in [-5, 0, 4] if z == 0 else [-6, 4]:
                self.partition_row(z, y)

    def partition_row(self, z: int, y: int) -> None:
        """Keep the centre or outer cross-aisle free as required."""
        for x in range(-12 + (self.stage + y) % 3, 12, 4):
            if self.blocks_aisle(x, y):
                continue
            self.partition(z, x, y)

    @staticmethod
    def blocks_aisle(x: int, y: int) -> bool:
        """Choose which half of the aisle is protected at this row."""
        if abs(x) < 6:
            return y >= 0
        return y <= 0

    def equipment(self) -> None:
        """Reserve each prop's physical base on an available floor."""
        for z, layer in enumerate(self.scene.layers):
            for (x, h, y), colour in list(layer.blocks.items()):
                self.equipment_cell(z, (x, h, y), colour)

    def equipment_cell(self, z: int, cell: tuple[int, int, int], colour: str) -> None:
        """Place a fixture only on a free floor outside protected lanes."""
        x, h, y = cell
        if colour != "#" + PALETTE["."]:
            return
        if y in (-7, -3, 2):
            return
        if h % 4:
            return
        if abs(x) < 6 and -3 <= y <= 6:
            return
        if (x + self.stage + z) % 4:
            return
        if (y + self.stage // 3 + z) % 4:
            return
        key = "abcdefghi"[(x * 3 + y * 5 + z + self.stage) % 9]
        self.scene.place(x, h, y, "#" + PALETTE[key], z)
        self.scene.place(x, h + 1, y, "#" + PALETTE[key], z)

    def build(self) -> VoxelScene:
        """Cut the podium, connect both roofs and reserve solid fixtures."""
        self.podium()
        self.decks()
        self.shafts()
        self.partitions()
        self.equipment()
        return self.scene


def sculpt(stage: int, recipe: tuple[int, int, int, int, int]) -> VoxelScene:
    """Cut a courtyard from the podium, then build two linked roof towers."""
    return Sculptor(stage, recipe).build()


def encode(scene: VoxelScene) -> str:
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


def main() -> None:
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
