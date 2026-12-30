#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.13.*"
# dependencies = ["pillow==12.3.0", "opencv-python-headless==4.12.0.88", "cuprum==0.2.0b2"]
# ///
"""Exercise the furniture import contract, measured perspective and game anchors."""

import tempfile
import unittest
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import patch

import cv2
import numpy as np
from borough import fittings, projection, proof
from borough.mounts import pivot
from PIL import Image, ImageDraw, ImageOps
from qualify import Trial, annotate_atlas, examine


class Comparison(unittest.TestCase):
    def test_annotation_supplies_the_floor_by_keyword(self):
        args = SimpleNamespace(game=Path("game"), output=Path("atlas"))
        with (
            patch("qualify.read", autospec=True, return_value=(None, {}, [])) as read,
            patch("qualify.atlas_overlay") as paint,
        ):
            annotate_atlas(args)
        self.assertEqual(paint.call_count, 87)
        read.assert_any_call(args.game, 29, floor=2)

    """Challenge calibration with wrong slopes, seats, feet and frame coordinates."""

    def test_actual_dustbin_is_hydrant_height(self):
        # Bags on the left used to mask a half-height can in the bounding box.
        with Image.open(fittings.SCENERY / "p.trash.png") as rubbish:
            alpha = rubbish.getchannel("A").point(lambda n: 255 if n >= 128 else 0)
            can = alpha.crop((3 * rubbish.width // 4, 0, rubbish.width, rubbish.height))
            _, top, _, base = can.getbbox()
        with Image.open(fittings.SCENERY / "p.hydrant.png") as hydrant:
            self.assertAlmostEqual(base - top, hydrant.height, delta=6)

    def test_two_wrong_axes_become_steep_and_shallow_faces_of_one_grid(self):
        image = Image.new("RGBA", (420, 286))
        pen = ImageDraw.Draw(image)
        for y in range(5, 150, 21):
            pen.line([(9, y + 65), (209, y), (409, y + 130)], "#fcad5a", 5)
        edges = projection.measure(image)
        for edge in edges:
            self.assertTrue(edge.reliable(420), edge)
            self.assertGreater(abs(abs(edge.angle) - projection.IDEAL), 4, edge)
        fixed = projection.fit(image, 420, "b")
        left, right = projection.measure(fixed)
        for edge, want in [(left, -projection.IDEAL), (right, projection.IDEAL)]:
            self.assertTrue(edge.reliable(fixed.width), edge)
            self.assertAlmostEqual(edge.angle, want, delta=0.6, msg=str(edge))
        self.assertIs(
            projection.fit(image, 420, "q"), image, "a wheel must keep its aspect"
        )
        with self.assertRaisesRegex(ValueError, "left then right"):
            projection.rectify(image, (0.52, -0.40))

    def test_faint_strokes_cannot_warp_a_window(self):
        evidence = projection.Edges(31, 54)
        self.assertFalse(evidence.reliable(420))
        self.assertEqual(evidence.slope(1, 420), 0.5)
        edge = projection.Edges(-34, 221)
        self.assertTrue(edge.reliable(420))
        self.assertLess(edge.slope(-1, 420), -0.6)

    def test_card_keeps_actor_and_desktop_at_native_scale(self):
        figure = proof.adult()
        _, head, _, boots = figure.getbbox()
        self.assertEqual((boots - head, boots), (102, 118))
        for width in (62, 620):
            with self.subTest(width=width):
                image = Image.new("RGBA", (width, 180), "#912c21")
                card = proof.plate(image, (2, 1), True, (-width // 2, -135))
                colours = card.get_flattened_data()
                self.assertIn((195, 255, 243, 255), colours, "missing operative")
                self.assertIn((241, 240, 198, 255), colours, "missing CRT lid")
                self.assertIn((64, 119, 125, 255), colours, "missing desk")

    def test_misregistered_camera_fails_before_export(self):
        frame = Image.new("RGB", (3264, 2400))
        pins = [("ground", 3, 2, 0, 1688, 1382)]
        with tempfile.TemporaryDirectory() as tmp:
            output = Path(tmp) / "map.jpg"
            for wrong in [[], [("ground", 3, 2, 0, 1687, 1382)]]:
                with self.assertRaisesRegex(ValueError, "drifted"):
                    proof.atlas_overlay(frame, wrong, output)
                self.assertFalse(output.exists())
            proof.atlas_overlay(frame, pins, output)
            with Image.open(output) as checked:
                self.assertEqual(checked.size, frame.size)
                self.assertGreater(
                    checked.getpixel((1632, 1214))[1], 30, "grid vertex missing"
                )

    def test_rail_gauge_under_both_bogies(self):
        # Each interval isolates one bogie. Exclude other skirting, the
        # coupler itself and the grilled front of the wagon from the sample.
        for key, regions in [
            ("carriage", [(155, 275), (550, 675)]),
            ("depot", [(130, 270), (545, 680)]),
            ("coupler", [(78, 110), (151, 183)]),
            ("railtrolley", [(61, 95), (105, 141)]),
            ("tram", [(201, 282), (550, 652)]),
        ]:
            with self.subTest(vehicle=key):
                contacts = self.contacts(key, 1)
                for left, right in regions:
                    near = max(contacts[left:right])
                    self.assertAlmostEqual(
                        near, 0.63 * 56, delta=4, msg=f"{key} at {left}"
                    )

    def test_crane_runs_across_the_quay(self):
        contacts = self.contacts("crane", -1)
        for left, right, y in [
            (40, 120, 3.31),
            (160, 230, 3.31),
            (478, 556, -4.07),
            (604, 684, -4.07),
        ]:
            self.assertAlmostEqual(
                max(contacts[left:right]),
                y * 56,
                delta=3,
                msg=f"bogie at column {left} misses its runway",
            )

    @staticmethod
    def contacts(key, direction):
        """Unproject opaque wheel bottoms onto the axis perpendicular to the rail."""
        with Image.open(fittings.SCENERY / f"p.{key}.png") as original:
            image = original.convert("RGBA")
        if key == "depot":
            image = ImageOps.mirror(image)
        dx, dy = pivot(key, image.size)
        y, x = np.where(np.asarray(image)[:, :, 3] >= 128)
        out = np.full(image.width, -np.inf)
        np.maximum.at(out, x, (y + dy) + direction * 0.5 * (x + dx))
        return out


class Intake(unittest.TestCase):
    """Verify the gate before allowing an unreviewed sprite into the atlas index."""

    def setUp(self):
        storage = tempfile.TemporaryDirectory()
        self.addCleanup(storage.cleanup)
        self.root = Path(storage.name)
        self.image = Image.new("RGBA", (110, 85))
        ImageDraw.Draw(self.image).rounded_rectangle(
            (12, 8, 94, 69), radius=9, fill="#d3ac4b"
        )
        self.path = self.root / "raw.png"
        self.image.save(self.path)

    def test_offline_trial_leaves_original_untouched(self):
        raw = self.path.read_bytes()
        with redirect_stdout(StringIO()) as stream:
            examine(self.path, self.root, Trial("booth", "y", (2, 1), 166))
        self.assertTrue((self.root / "booth-proof.png").exists())
        self.assertEqual(raw, self.path.read_bytes())
        self.assertIn("booth 166 124 y", stream.getvalue())
        self.assertTrue(stream.getvalue().strip().endswith("-2x1"), "wrong mirror")
        with Image.open(self.root / "p.booth.png") as result:
            self.assertEqual(result.size, (166, 124))

    def test_empty_or_opaque_candidates_never_create_receipts(self):
        for value in ("#24152600", "#000000ff"):
            Image.new("RGBA", (80, 96), value).save(self.path)
            with self.assertRaisesRegex(ValueError, "transparent"):
                examine(self.path, self.root, Trial("reject", "b", (2, 1)))
            self.assertFalse((self.root / "p.reject.png").exists())

    def test_missing_changed_and_unreviewed_art(self):
        spec = fittings.signature(self.image, "b")
        kit = {"desk": spec}
        with self.assertRaisesRegex(ValueError, "missing desk"):
            fittings.validate(self.root, kit)
        self.image.save(self.root / "p.desk.png", compress_level=0)
        fittings.validate(self.root, kit)
        self.image.putpixel((12, 8), (13, 24, 47, 255))
        self.image.save(self.root / "p.desk.png")
        self.image.save(self.root / "p.sink.png")
        with self.assertRaisesRegex(ValueError, "changed desk, unreviewed sink"):
            fittings.validate(self.root, kit)

    def test_new_span_and_unindexed_floor_are_blocked(self):
        spec = fittings.signature(self.image, "y")
        section = self.root / "sections"
        body = ".\n" * 63 + "+-p.desk@2x1 5 6 0 1 1\n"
        section.write_text(body)
        original = fittings.reservations(section, {"p.desk"})
        rows = fittings.certificates({"desk": spec}, original)
        self.assertIn("-2x1", rows["a-l"][0])
        for part, lines in rows.items():
            (self.root / f"fittings-{part}.txt").write_text("\n".join(lines))
        fittings.check_uses(rows, self.root)
        section.write_text(body.replace("2x1", "3x1"))
        changed = fittings.reservations(section)
        with self.assertRaisesRegex(ValueError, "review .*desk"):
            fittings.check_uses(
                fittings.certificates({"desk": spec}, changed), self.root
            )
        section.write_text(body + "d.rail 6 7 0 1 2\n")
        with self.assertRaisesRegex(ValueError, "stage 1: missing module d.rail"):
            fittings.reservations(section, {"p.desk"})
        for wrong in ("-1x4", "1x0", "1x22", "30x1", "two", "2x3x4"):
            with self.assertRaises(ValueError):
                fittings.span(wrong)

    def test_registered_campaign(self):
        stock = fittings.register()
        names = {path.stem for path in fittings.SCENERY.glob("*.png")}
        fittings.validate(fittings.SCENERY, stock)
        sites = fittings.reservations(names=names)
        fittings.check_uses(fittings.certificates(stock, sites))
        self.assertGreater(len(sites), 400)


if __name__ == "__main__":
    cv2.setNumThreads(1)
    unittest.main()
