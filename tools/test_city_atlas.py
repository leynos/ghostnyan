#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "cuprum==0.2.0b2"]
# ///
"""Check three-storey atlas metadata and rendered projection files."""

import sys
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

import atlas
from PIL import Image

GAME: Path | None = None


def deck(level: int) -> tuple[Image.Image, dict, list[tuple]]:
    """Return a source-sized image and one floor-aligned marker."""
    image = Image.new("RGB", (3264, 2400), "#203264")
    meta = {
        "id": 1,
        "name": "No Hot Water",
        "area": "Tenement",
        "seed": level,
        "tiles": 1,
    }
    cells = [("floor", 0, 0, level, 1632, 1200), ("exit", 0, 0, level, 1632, 1200)]
    return image, meta, cells


class CityAtlasTests(unittest.TestCase):
    """Keep floor selection separate from the district seed and pin space."""

    def test_city_preserves_seed_and_pin_ratios_on_resized_images(self) -> None:
        with (
            TemporaryDirectory() as directory,
            patch.object(
                atlas, "read", side_effect=lambda _, __, *, floor: deck(floor)
            ) as read,
        ):
            out = Path(directory)
            metadata = atlas.city(Path("game"), out, 1)
            self.assertEqual(metadata["seed"], 0)
            self.assertEqual(metadata["tiles"], 3)
            self.assertEqual(read.call_count, 3)
            for level, record in enumerate(metadata["decks"]):
                self.assertEqual(
                    read.call_args_list[level].args, (Path("game"), 1)
                )
                self.assertEqual(read.call_args_list[level].kwargs, {"floor": level})
                self.assertEqual((record["width"], record["height"]), (3264, 2400))
                with Image.open(out / f"01-{level}-iso.webp") as image:
                    self.assertEqual(image.size, (2176, 1600))
                    _, u, v = record["pins"][0]
                    self.assertEqual(
                        (
                            round(u / record["width"] * image.width),
                            round(v / record["height"] * image.height),
                        ),
                        (1088, 800),
                    )
                with Image.open(out / f"01-{level}-plan.png") as image:
                    self.assertEqual(image.size, (1560, 1160))
                    self.assertNotEqual(image.getpixel((780 + 18, 580)), (16, 22, 32))

    def test_city_rejects_a_section_on_the_wrong_floor(self) -> None:
        def mismatched(_game: Path, _mission: int, *, floor: int):
            level = floor
            image, meta, cells = deck(level)
            if level == 1:
                cells[0] = ("floor", 0, 0, 2, 1632, 1200)
            return image, meta, cells

        with (
            TemporaryDirectory() as directory,
            patch.object(atlas, "read", side_effect=mismatched),
            self.assertRaisesRegex(ValueError, "Invalid section 1/1"),
        ):
            atlas.city(Path("game"), Path(directory), 1)

    def test_real_game_exports_all_three_decks(self) -> None:
        if GAME is None:
            self.skipTest("pass a prebuilt tenement binary to exercise deck streams")
        with TemporaryDirectory() as directory:
            metadata = atlas.city(GAME, Path(directory), 1)
            self.assertEqual(metadata["seed"], 0)
            self.assertEqual(len(metadata["decks"]), 3)
            for level, record in enumerate(metadata["decks"]):
                with Image.open(Path(directory) / f"01-{level}-iso.webp") as image:
                    expected = image.width * record["height"] / record["width"]
                    self.assertAlmostEqual(image.height, expected, delta=0.5)
            self.assertTrue(
                all((Path(directory) / f"01-{z}-iso.webp").is_file() for z in range(3))
            )


if __name__ == "__main__":
    if len(sys.argv) == 2:
        GAME = Path(sys.argv.pop()).resolve()
    unittest.main()
