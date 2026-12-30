# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "numpy==2.3.5"]
# ///
"""Exercise generated stair art without writing into the checked-in atlas."""

import tempfile
import unittest
from pathlib import Path

from borough import escalator, risers
from PIL import Image, ImageDraw


class RiserArt(unittest.TestCase):
    """Guard image registration, separate rail layers and material variants."""

    def test_escalator_keeps_treads_behind_the_rider(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            escalator.export(root)
            with Image.open(root / "a.glass.png") as rear, Image.open(
                root / "n.glass.png"
            ) as front:
                for step in range(16):
                    x, y = 128 + 14 * step, 446 - 19 * step
                    with self.subTest(step=step):
                        self.assertEqual(rear.getpixel((x, y - 6))[3], 255)
                        self.assertEqual(front.getpixel((x, y - 56))[3], 0)
                        self.assertIn(front.getpixel((x + 36, y - 22))[3], range(1, 128))

    def test_registered_landings_keep_both_mask_layers(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = Image.new("RGBA", (400, 420))
            pen = ImageDraw.Draw(source)
            pen.rectangle((94, 346, 102, 354), fill="#ff0000")
            pen.rectangle((296, 346, 304, 354), fill="#00ff00")
            source.save(root / "flight.png")
            risers.register(
                root / "flight.png",
                root / "registered",
                ((98, 350), (224, -304), (168, 84)),
                [(0, 0), (200, 0), (200, 420), (0, 420)],
            )
            with Image.open(root / "a.registered.png") as art:
                far = art.copy()
            with Image.open(root / "n.registered.png") as art:
                near = art.copy()
            self.assertEqual(far.size, (548, 552))
            self.assertEqual(near.size, (548, 552))
            self.assertGreater(near.getpixel((128, 446))[0], 200)
            self.assertEqual(far.getpixel((128, 446))[3], 0)
            self.assertGreater(far.getpixel((330, 446))[1], 200)
            self.assertEqual(near.getpixel((330, 446))[3], 0)

    def test_build_exports_complete_material_and_ceremonial_set(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "source"
            output = root / "output"
            source.mkdir()
            output.mkdir()
            Image.new("RGBA", (320, 400), "#c08e66").save(source / "baluster.png")
            risers.build(source, output)
            images = {}
            for path in output.glob("*.png"):
                with Image.open(path) as art:
                    images[path.name] = art.copy()
            self.assertEqual(len(images), 14, "export every stair and rail variant")
            for material in risers.PALETTE:
                image = images[f"a.{material}.png"]
                self.assertEqual(image.size, (280, 334))
                self.assertIsNotNone(image.getbbox(), "treads must be painted")
            for name in ("marble", "glass"):
                for layer in ("a", "n"):
                    image = images[f"{layer}.{name}.png"]
                    self.assertEqual(image.size, (548, 552))
                    self.assertIsNotNone(image.getbbox(), "split rail must retain art")
            self.assertEqual(images["t.cap.png"].size, (112, 79))
            self.assertEqual(images["t.ladder.png"].size, (70, 258))


if __name__ == "__main__":
    unittest.main()
