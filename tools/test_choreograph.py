#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "numpy==2.3.5"]
# ///
"""Check the registration contract on the actual pages and on hostile inputs."""

import tempfile
import unittest
from pathlib import Path

from choreograph import (
    CAST,
    HERO_ONLY,
    PAGES,
    SIDE,
    SQUAD,
    TARGET,
    fit,
    read,
    remove_sparks,
    resolve,
)
from PIL import Image, ImageDraw


class Motions(unittest.TestCase):
    """Inspect actual frames, including inactive stances and less usual angles."""

    def test_sheet_bounds(self):
        count = 0
        for actor in CAST:
            for clip, length in PAGES.items():
                if actor not in SQUAD and clip in HERO_ONLY:
                    continue
                rows = 3 if clip == "links" else 8
                with Image.open(TARGET / f"{actor}-{clip}.png") as page:
                    self.assertEqual(page.size, (length * SIDE, rows * SIDE))
                    self.assertEqual(page.mode, "RGBA")
                    for y in range(0, page.height, SIDE):
                        poses = set()
                        for x in range(0, page.width, SIDE):
                            label = f"{actor} {clip} at {x},{y}"
                            cell = page.crop((x, y, x + SIDE, y + SIDE))
                            box = cell.getbbox()
                            self.assertIsNotNone(box, label)
                            left, top, right, bottom = box
                            self.assertGreater(
                                min(left, top, SIDE - right, SIDE - bottom), 0, label
                            )
                            poses.add(cell.tobytes())
                            count += 1
                        self.assertGreater(
                            len(poses), 1, f"static {actor} {clip} row {y}"
                        )
        self.assertEqual(count, 3716)

    def test_fit_as_one_take(self):
        tall = Image.new("RGBA", (160, 160))
        ImageDraw.Draw(tall).rectangle((24, 4, 154, 155), "grey")
        low = Image.new("RGBA", tall.size)
        ImageDraw.Draw(low).rectangle((24, 78, 154, 155), "grey")
        first, last = fit([tall, low], 160, 3)
        self.assertEqual(first.getbbox()[3], last.getbbox()[3])
        self.assertEqual(first.getbbox()[0], last.getbbox()[0])
        self.assertGreater(last.getbbox()[1] - first.getbbox()[1], 40)
        self.assertGreater(first.getbbox()[1], 0)

    def test_missing_angles_are_explicit(self):
        self.assertEqual(resolve("guard", "shoot", 4), ("shoot0", True))
        self.assertEqual(resolve("indigo", "use", 6), ("mag6", False))
        self.assertEqual(resolve("copper", "use", 6), ("mag6", False))
        self.assertEqual(resolve("silver", "use", 6), ("use6", False))

    def test_no_false_flash_on_reload(self):
        raw = Image.new("RGBA", (3, 1))
        raw.putpixel((0, 0), (255, 241, 119, 255))
        raw.putpixel((1, 0), (50, 40, 39, 255))
        self.assertEqual(remove_sparks(raw, "mag1").getbbox(), (1, 0, 2, 1))
        self.assertEqual(remove_sparks(raw, "shoot1").getbbox(), (0, 0, 2, 1))

    def test_invalid_cutout(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "raw.png"
            for size, background in [(160, "#00000000"), (160, "black"), (128, "grey")]:
                Image.new("RGBA", (size, size), background).save(path)
                with self.assertRaisesRegex(ValueError, "invalid"):
                    read(path)


if __name__ == "__main__":
    unittest.main()
