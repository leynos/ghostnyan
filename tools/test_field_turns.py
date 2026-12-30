#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "numpy==2.3.5", "scipy==1.18.1"]
# ///
"""Exercise view extraction independently of the paid art services."""

import unittest

import field_turns as turns
from field_cast import ART
from PIL import Image, ImageDraw


def sheet(count=8):
    """Encode the original camera direction in the ink of each test figure."""
    canvas = Image.new("RGBA", (800, 336))
    draw = ImageDraw.Draw(canvas)
    for i in range(count):
        x, y = 60 + (i % 4) * 200, 16 + (i // 4) * 168
        draw.rectangle((x, y, x + 78, y + 127), fill=(i, 80, 122, 255))
    return canvas


class Bearings(unittest.TestCase):
    """Fail incomplete or overlapping sheets before they reach the packer."""

    def test_missing_view(self):
        with self.assertRaisesRegex(ValueError, "got 7"):
            turns.components(sheet(7))

    def test_two_figures_same_cell(self):
        image = sheet()
        ImageDraw.Draw(image).rectangle((5, 10, 50, 141), fill="white")
        with self.assertRaisesRegex(ValueError, "overlapping"):
            turns.components(image)

    def test_clipped_accessory(self):
        image = sheet()
        ImageDraw.Draw(image).line((0, 44, 66, 44), width=3, fill="white")
        with self.assertRaisesRegex(ValueError, "edge"):
            turns.components(image)

    def test_source_order_and_hornet_correction(self):
        for name, sequence in [
            ("21", (2, 1, 0, 7, 6, 5, 4, 3)),
            ("35b", (2, 1, 0, 7, 6, 3, 4, 5)),
        ]:
            with self.subTest(name=name):
                cells = turns.register(sheet(), name, 72)
                observed = []
                for image in cells:
                    left, top, right, bottom = image.getbbox()
                    observed.append(image.getpixel(((left + right) // 2, top + 20))[0])
                    expected = 86 if name == "35b" else 140
                    self.assertEqual(bottom, expected, "ground or hovering contact")
                self.assertEqual(tuple(observed), sequence)

    def test_unregistered_antenna(self):
        with self.assertRaisesRegex(ValueError, "clipped view"):
            list(turns.register(sheet(), "22", 154))

    def test_published_page(self):
        recipes = turns.studies()
        self.assertEqual(
            len(recipes["studies"]), 12, "eleven actors and two loadouts for Regular"
        )
        with Image.open(ART / "turns.png") as page:
            self.assertEqual(page.size, (1536, 1920))
            for row, (name, _) in enumerate(turns.STANCES):
                with self.subTest(name=name):
                    views = set()
                    for facing in range(8):
                        x, y = 192 * facing, 160 * row
                        frame = page.crop((x, y, x + 192, y + 160))
                        bounds = frame.getbbox()
                        self.assertIsNotNone(bounds, "missing body")
                        a, b, c, d = bounds
                        self.assertGreaterEqual(min(a, b, 192 - c, 160 - d), 2)
                        views.add(frame.tobytes())
                    self.assertEqual(len(views), 8, "check for a repeated bearing")


if __name__ == "__main__":
    unittest.main()
