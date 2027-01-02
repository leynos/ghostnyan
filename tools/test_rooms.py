#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "numpy==2.3.5"]
# ///
"""Exercise the wall painter with and without correctly sized room plates."""

import tempfile
import unittest
from pathlib import Path

from borough import recess, surfaces
from PIL import Image

PATTERNS = Path(__file__).parent / "borough/patterns"


class Rooms(unittest.TestCase):
    """Test exterior continuity and depth through the actual panel generator."""

    def test_complete_cornice(self):
        with Image.open(PATTERNS / "rooms/shutters.png") as shop:
            fascia = recess.storefront(shop)
            self.assertEqual(fascia.getchannel("A").getbbox()[1], 9)
            for x in range(32, 197):
                self.assertTrue(
                    all(fascia.getpixel((x, 125 - x // 2 + y))[3] for y in range(32)),
                    f"hole at {x}",
                )
            self.assertEqual(fascia.getpixel((60, 217)), shop.getpixel((60, 146)))

    def test_recess_is_local(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            surfaces.elevations(PATTERNS / "bays", out)
            for name, families in surfaces.SHEETS.items():
                with Image.open(PATTERNS / f"bays/{name}.png") as sheet:
                    for j, family in enumerate(families):
                        key = family + "1"
                        if key not in recess.WINDOWS:
                            continue
                        with (
                            self.subTest(bay=key),
                            Image.open(out / f"w.{key}.png") as face,
                        ):
                            flat = sheet.crop((224, 224 * j, 448, 224 * (j + 1)))
                            original = surfaces.facade(flat)
                            self.assertEqual(face.size, (168, 276))
                            self.assertEqual(
                                face.crop((0, 0, 4, 276)).tobytes(),
                                original.crop((0, 0, 4, 276)).tobytes(),
                            )
                            self.assertNotEqual(
                                face.getpixel((83, 145)), original.getpixel((83, 145))
                            )
                            with Image.open(
                                Path(__file__).parents[1]
                                / "examples/tenement/district/scenery"
                                / f"w.{key}.png"
                            ) as actual:
                                self.assertEqual(actual.tobytes(), face.tobytes())

    def test_misregistered_plate_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            Image.new("RGB", (223, 224)).save(root / "relay1.png")
            with self.assertRaisesRegex(ValueError, "relay1"):
                recess.inset(root, "relay1", Image.new("RGB", (224, 224)))


if __name__ == "__main__":
    unittest.main()
