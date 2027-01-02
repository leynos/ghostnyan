#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "numpy==2.3.5"]
# ///
"""Exercise the wall painter with and without correctly sized room plates."""

import tempfile
import unittest
from itertools import pairwise
from pathlib import Path

from borough import recess, surfaces
from PIL import Image, ImageStat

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

    def test_recessed_fittings_follow_the_depth_axis(self):
        """Trace edges before the window bars and balcony mask the fixtures."""
        edges = [
            ("estate1", range(66, 87), 150),  # Washer seam
            ("dispatch1", range(55, 72), 150),  # Parcel lid
            *(("boxes1", range(x - 8, x + 9), x + 117) for x in (45, 78, 111)),
        ]
        for name, span, origin in edges:
            with (
                self.subTest(room=name, span=span),
                Image.open(PATTERNS / f"rooms/{name}.png") as plate,
            ):
                grey = surfaces.facade(plate).convert("L")
                intercepts = []
                for x in span:
                    # A depth edge has constant y + x/2 on the 112 × 56 grid.
                    centre = origin - x // 2
                    strip = [
                        grey.getpixel((x, y)) for y in range(centre - 6, centre + 7)
                    ]
                    drops = [a - b for a, b in pairwise(strip)]
                    self.assertGreater(max(drops), 24, f"edge missing at column {x}")
                    edge = centre - 6 + drops.index(max(drops))
                    intercepts.append(edge + x / 2)
                drift = max(intercepts) - min(intercepts)
                self.assertLessEqual(drift, 1.5, f"{name} drifts {drift} px off grid")

    def test_party_line_retains_the_wiring_and_worn_ceramic(self):
        with Image.open(PATTERNS / "bays/foundry.png") as sheet:
            flat = sheet.crop((224, 224, 448, 448))
        bay = recess.inset(PATTERNS / "rooms", "relay1", flat)
        # Test the final projection at the atlas resolution. A single
        # straight red stroke across the bottom misses the riser and bend.
        face = surfaces.facade(bay).resize((112, 184), Image.Resampling.LANCZOS)

        def samples(x, y, width, height):
            for col in range(x, x + width):
                for row in range(y, y + height):
                    yield face.getpixel((col, row + col // 2))[:3]

        for label, box in (
            ("riser", (85, 24, 23, 57)),
            ("bend", (75, 86, 29, 24)),
            ("lower return", (47, 96, 32, 16)),
        ):
            with self.subTest(region=label):
                red = sum(r > 70 and r > 2 * max(g, b) for r, g, b in samples(*box))
                self.assertGreater(red, 18, f"missing red cable at {label}")

        for x in (20, 47, 73):
            with self.subTest(stack=x):
                warm = sum(r > 165 and r > b + 22 for r, g, b in samples(x, 29, 22, 34))
                self.assertGreater(warm, 8, f"lost porcelain highlights at {x}")

    def test_model_casts_a_shadow_behind_the_ceramics(self):
        with Image.open(PATTERNS / "bays/foundry.png") as sheet:
            panel = sheet.crop((224, 224, 448, 448))
        lit = recess.inset(PATTERNS / "rooms", "relay1", panel)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            Image.new("L", panel.size, 0).save(root / "relay1.png")
            plain = recess.inset(root, "relay1", panel)
        for centre in (67, 119, 166):
            steel = (centre + 15, 70, centre + 24, 108)
            before = sum(plain.crop(steel).convert("L").get_flattened_data())
            after = sum(lit.crop(steel).convert("L").get_flattened_data())
            self.assertGreater(before, 0, "the backing plate must be visible")
            self.assertLess(after, before * 0.9, f"lost cast shadow at {centre}")

    def test_balcony_projects_beyond_the_wall_plane(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            surfaces.elevations(PATTERNS / "bays", out)
            with Image.open(out / "w.boxes1.png") as box:
                alpha = box.getchannel("A")
                # Remove the wall shear. The underside should bow over the
                # carpet in the middle and end flush at the neighbouring bays.
                profile = [
                    alpha.crop((x, 0, x + 1, box.height)).getbbox()[3] - x // 2
                    for x in range(box.width)
                ]
                self.assertGreater(min(profile[40:65]), 202, "balcony flush with wall")
                self.assertLessEqual(max(profile), 214, "balcony covers the next tile")
                self.assertEqual(profile[:4], [193] * 4, "bow crosses left joint")
                self.assertEqual(profile[-4:], [193] * 4, "bow crosses right joint")

    def test_chairs_have_individual_velvet_panels(self):
        with Image.open(PATTERNS / "rooms/boxes1.png") as room:
            panels = set()
            for x in (46, 90, 134):
                cloth = room.crop((x, 105, x + 21, 136))
                tone = ImageStat.Stat(cloth)
                self.assertGreater(tone.mean[0], 2 * tone.mean[1], "lost red dye")
                self.assertGreater(tone.stddev[0], 20, f"flat upholstery at {x}")
                panels.add(cloth.tobytes())
            self.assertEqual(len(panels), 3, "neighbouring seats repeat their nap")

    def test_special_bays(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            surfaces.elevations(PATTERNS / "bays", out)
            views = set()
            for index in range(6):
                with Image.open(out / f"w.garden{index}.png") as panel:
                    views.add(panel.crop((30, 90, 138, 186)).tobytes())
            self.assertEqual(len(views), 6, "repeated conservatory skyline")
            for key in (
                "exhibit1",
                "exhibit2",
                "boxes1",
                "market2",
                "garden4",
                "garden5",
            ):
                with self.subTest(key=key), Image.open(out / f"w.{key}.png") as panel:
                    self.assertEqual(panel.size, (168, 276))
                    art = (
                        Path(__file__).parents[1] / "examples/tenement/district/scenery"
                    )
                    with Image.open(art / f"w.{key}.png") as actual:
                        self.assertEqual(panel.tobytes(), actual.tobytes())
                    self.assertEqual(panel.getpixel((167, 0))[3], 0)
                    self.assertEqual(panel.getpixel((0, 275))[3], 0)

    def test_misregistered_plate_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            Image.new("RGB", (223, 224)).save(root / "relay1.png")
            with self.assertRaisesRegex(ValueError, "relay1"):
                recess.inset(root, "relay1", Image.new("RGB", (224, 224)))


if __name__ == "__main__":
    unittest.main()
