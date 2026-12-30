#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "cuprum==0.2.0b2"]
# ///
"""Check exported comparisons against the release game's actual camera protocol."""

import tempfile
import unittest
from pathlib import Path

import atlas
from PIL import Image

GAME = atlas.ROOT / "target/release/examples/tenement"


class Deployment(unittest.TestCase):
    """The third argument means a seed for compact play and a floor for districts."""

    def test_compact_board_keeps_the_chosen_seed(self):
        with tempfile.TemporaryDirectory() as folder:
            out = Path(folder)
            meta = atlas.export(GAME, out, 21, 101)
            self.assertEqual(meta["seed"], 101)
            with Image.open(out / "21-iso.webp") as image:
                self.assertEqual(image.size, (meta["width"], meta["height"]))
            _, _, zero_cells = atlas.read(GAME, 21, 0)
            chosen, _, chosen_cells = atlas.read(GAME, 21, 101)
            with Image.open(out / "21-plan.png") as plan:
                expected = atlas.overhead(chosen_cells)
                self.assertEqual(plan.size, expected.size)
                self.assertEqual(
                    plan.convert("RGB").tobytes(), expected.convert("RGB").tobytes()
                )
            self.assertEqual(chosen.size, (meta["width"], meta["height"]))
            zero_floor = {
                (x, y, z) for kind, x, y, z, *_ in zero_cells if kind == "floor"
            }
            chosen_floor = {
                (x, y, z) for kind, x, y, z, *_ in chosen_cells if kind == "floor"
            }
            self.assertGreater(
                len(chosen_floor),
                len(zero_floor),
                "seed 101 must enlarge the playable wing, not just its metadata",
            )

    def test_district_keeps_the_deployment_seed_across_floors(self):
        with tempfile.TemporaryDirectory() as folder:
            out = Path(folder)
            meta = atlas.city(GAME, out, 21)
            self.assertEqual(len(meta["decks"]), 3)
            self.assertEqual(meta["tiles"], sum(d["tiles"] for d in meta["decks"]))
            self.assertEqual(len(list(out.glob("21-*-plan.png"))), 3)
            self.assertEqual(len(list(out.glob("21-*-iso.webp"))), 3)
            self.assertEqual(meta["seed"], 0, "the upper floor is not the seed")
            for deck in meta["decks"]:
                self._assert_deck(deck)

    def _assert_deck(self, deck):
        """Check floor area and both projected traversal landings."""
        rows = deck["terrain"]
        self.assertEqual(len(rows), 21)
        self.assertEqual({len(row) for row in rows}, {29})
        ground = "".join(rows)
        self.assertEqual(sum(c in ".SH" for c in ground), deck["tiles"])
        for kind, mark in (("stairs", "S"), ("ladder", "H")):
            pins = {tuple(pin[1:]) for pin in deck["pins"] if pin[0] == kind}
            self.assertTrue(pins, "both types of landing must be present")
            projected = {
                (1632 + 56 * (x - y), 1242 + 28 * (x + y))
                for y, row in enumerate(rows, -10)
                for x, code in enumerate(row, -14)
                if code == mark
            }
            self.assertEqual(projected, pins, "misplaced landing")

    def test_scale_check_can_distinguish_cover_from_a_gap(self):
        data = [
            ("blocked", -14, -10, 2, 1408, 570),
            ("floor", 14, 10, 2, 1856, 1914),
            ("crew", 14, 10, 2, 1856, 1914),
        ]
        rows = atlas.terrain(data)
        self.assertEqual(rows[0], "#" + "-" * 28)
        self.assertEqual(rows[-1], "-" * 28 + ".")
        with self.assertRaisesRegex(ValueError, "overlap"):
            atlas.terrain([*data, ("floor", -14, -10, 2, 1408, 570)])
        with self.assertRaisesRegex(ValueError, "outside"):
            atlas.terrain([*data, ("blocked", -15, -10, 2, 1352, 542)])
        stair = ("stairs", 14, 10, 2, 1856, 1914)
        self.assertEqual(atlas.terrain([stair, *data])[-1][-1], "S")
        with self.assertRaisesRegex(ValueError, "landing overlap"):
            atlas.terrain([*data, stair, stair])
        with self.assertRaisesRegex(ValueError, "missing floor"):
            atlas.terrain([stair])

    def test_district_rejects_an_unrepresentable_deployment(self):
        for seed, floor in [(1, 0), (0, -1), (0, 3)]:
            with (
                self.subTest(seed=seed, floor=floor),
                self.assertRaisesRegex(ValueError, "require seed zero"),
            ):
                atlas.read(GAME, 21, seed, floor=floor)


if __name__ == "__main__":
    unittest.main()
