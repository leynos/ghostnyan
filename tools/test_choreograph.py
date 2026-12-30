#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "numpy==2.3.5"]
# ///
"""Check the registration contract on the actual pages and on hostile inputs."""

import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from choreograph import (
    CAST,
    HERO_ONLY,
    PAGES,
    SIDE,
    SQUAD,
    TARGET,
    fit,
    main,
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
                count += self.check_page(actor, clip, length)
        self.assertEqual(count, 3716)

    def check_page(self, actor: str, clip: str, length: int) -> int:
        """Check dimensions and every orientation in a packed page."""
        count = 0
        rows = 3 if clip == "links" else 8
        with Image.open(TARGET / f"{actor}-{clip}.png") as page:
            self.assertEqual(page.size, (length * SIDE, rows * SIDE))
            self.assertEqual(page.mode, "RGBA")
            for y in range(0, page.height, SIDE):
                count += self.check_row(page, y, f"{actor} {clip}")
        return count

    def check_row(self, page: Image.Image, y: int, name: str) -> int:
        """Require a non-static strip with room around each pose."""
        count = 0
        poses = set()
        for x in range(0, page.width, SIDE):
            label = f"{name} at {x},{y}"
            cell = page.crop((x, y, x + SIDE, y + SIDE))
            box = cell.getbbox()
            self.assertIsNotNone(box, label)
            left, top, right, bottom = box
            self.assertGreater(min(left, top, SIDE - right, SIDE - bottom), 0, label)
            poses.add(cell.tobytes())
            count += 1
        self.assertGreater(len(poses), 1, f"static {name} row {y}")
        return count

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

    @staticmethod
    def link_takes(root: Path) -> None:
        """Build visually distinct climbing, descending and rising samples."""
        for channel, take in enumerate(("rise7", "drop3", "climb")):
            colour = tuple(190 if i == channel else 32 for i in range(3))
            source = root / f"copper-{take}"
            source.mkdir()
            for frame in range(PAGES["links"]):
                image = Image.new("RGBA", (160, 160))
                ImageDraw.Draw(image).rectangle(
                    (50 + frame, 20, 95 + frame, 150), colour
                )
                image.save(source / f"{frame}.png")

    def test_packer_writes_complete_link_sheet_from_fresh_takes(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            self.link_takes(root)
            output = root / "packed"
            with (
                patch("choreograph.CAST", ("copper",)),
                patch.object(
                    sys,
                    "argv",
                    [
                        "choreograph.py",
                        str(root),
                        "--output",
                        str(output),
                        "--only",
                        "links",
                    ],
                ),
            ):
                main()
            self.assertEqual(
                [path.name for path in output.iterdir()], ["copper-links.png"]
            )
            with Image.open(output / "copper-links.png") as sheet:
                self.assertEqual(sheet.size, (12 * SIDE, 3 * SIDE))
                for row in range(3):
                    cells = [
                        sheet.crop(
                            (i * SIDE, row * SIDE, (i + 1) * SIDE, (row + 1) * SIDE)
                        )
                        for i in range(12)
                    ]
                    self.assertTrue(
                        all(cell.getbbox() for cell in cells), f"empty row {row}"
                    )
                    peaks = [hi for _, hi in cells[0].getextrema()[:3]]
                    self.assertEqual(peaks.index(max(peaks)), row, "wrong take in row")
                    self.assertNotEqual(cells[0].tobytes(), cells[-1].tobytes())


if __name__ == "__main__":
    unittest.main()
