#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "numpy==2.3.5"]
# ///
"""Exercise the district art builders at their written-PNG boundary."""

import shutil
import tempfile
import unittest
from pathlib import Path

from borough import edges, effects, joinery, midway, mounts, patina, slip, stands, works
from PIL import Image

ROOT = Path(__file__).parent
PATTERNS = ROOT / "borough/patterns"
FONT = ROOT / "preview/media/DMMono_400Regular.ttf"


class DistrictArt(unittest.TestCase):
    """Check names, scale, cutout masks and visible paint on fresh output."""

    def assert_cutout(self, path, size):
        with Image.open(path) as image:
            self.assertEqual(image.size, size, f"wrong scale: {path.name}")
            self.assertEqual(image.mode, "RGBA", f"not a cutout: {path.name}")
            alpha = image.getchannel("A")
            self.assertEqual(alpha.getextrema()[0], 0, f"opaque: {path.name}")
            self.assertGreater(alpha.getbbox()[2], 0, f"blank: {path.name}")
            self.assertGreater(
                len(image.getcolors(image.width * image.height) or []), 2
            )

    def test_structural_cutouts(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            joinery.build(PATTERNS / "joinery", output)
            self.assert_cutout(output / "p.sarcophagus.png", (57, 148))
            self.assert_cutout(output / "p.lookout.png", (250, 309))
            self.assert_cutout(output / "p.pagodaroof.png", (830, 524))
            with Image.open(output / "p.portico.png") as arch:
                self.assertEqual(arch.getpixel((145, 230))[3], 0, "door hidden")
                self.assertEqual(arch.getpixel((100, 230))[3], 255, "missing jamb")
        pier = edges.pillar("caststone").getchannel("A")
        for y in (2, 213):
            self.assertEqual(pier.getpixel((32, y)), 255, "missing cap or foot")
            self.assertEqual(pier.getpixel((10, y)), 0, "flat course")

    def test_midway_registration(self):
        with tempfile.TemporaryDirectory() as directory:
            out = Path(directory)
            midway.build(out)
            self.assert_cutout(out / "g.contactplate.png", (448, 224))
            for facing in ("nose", "tail"):
                self.assert_cutout(out / f"p.bumper{facing}.png", (96, 132))
            with (
                Image.open(out / "p.bumpernose.png") as front,
                Image.open(out / "p.bumpertail.png") as rear,
            ):
                self.assertNotEqual(front.getpixel((45, 51)), rear.getpixel((45, 51)))

    def test_beam_hits_the_cloth(self):
        image = effects.beam()
        left, top = mounts.pivot("beam", image.size)
        for x, y in [(33, -36), (14 * 56 + 50, -14 * 28 + 192 - 174)]:
            column = image.crop((x - left, 0, x - left + 1, image.height))
            alpha = list(column.getchannel("A").get_flattened_data())
            self.assertGreater(max(alpha), 60)
            core = [i for i, a in enumerate(alpha) if a * 2 >= max(alpha)]
            self.assertLess(abs((core[0] + core[-1]) / 2 + top - y), 3)

    def test_ground_wear_is_generated(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            patina.build(output)
            names = {path.name for path in output.glob("*.png")}
            self.assertEqual(len(names), 15 * patina.VARIANTS)
            self.assertIn("d.fracture0.png", names)
            self.assertIn("d.lead3.png", names)
            for path in output.glob("*.png"):
                self.assert_cutout(path, (224, 112))

    def test_workshop_services_are_generated(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            works.build(output)
            names = {path.name for path in output.glob("*.png")}
            self.assertEqual(len(names), 23)
            for name, size in {
                "p.loom.png": (260, 300),
                "e.lattice.png": (56, 107),
                "b.street.png": (160, 208),
            }.items():
                self.assert_cutout(output / name, size)

    def test_stands_are_generated_from_a_temp_source(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source, output = root / "source", root / "output"
            source.mkdir()
            output.mkdir()
            shutil.copy2(PATTERNS / "proscenium.png", source / "proscenium.png")
            stands.build(source, output)
            self.assertEqual(
                {path.name for path in output.iterdir()},
                {"p.redbank.png", "p.bluebank.png", "p.palace.png"},
            )
            self.assert_cutout(output / "p.redbank.png", (392, 294))
            self.assert_cutout(output / "p.bluebank.png", (392, 294))
            self.assert_cutout(output / "p.palace.png", (672, 756))

    def test_ferry_and_concourse_are_generated_from_a_temp_source(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "tools/borough/patterns"
            output = root / "output"
            source.mkdir(parents=True)
            output.mkdir()
            font = root / "tools/preview/media/DMMono_400Regular.ttf"
            font.parent.mkdir(parents=True)
            shutil.copy2(FONT, font)
            shutil.copy2(PATTERNS / "rust.png", source / "rust.png")
            slip.build(source, output)
            self.assertEqual(
                {path.name for path in output.iterdir()},
                {"p.ferryboat.png", "p.lane.png", "p.ticketing.png"},
            )
            for name, size in {
                "p.ferryboat.png": (1008, 880),
                "p.lane.png": (336, 330),
                "p.ticketing.png": (280, 306),
            }.items():
                self.assert_cutout(output / name, size)


if __name__ == "__main__":
    unittest.main()
