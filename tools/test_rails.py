"""Prove generated railing continuity, free ends and climb clearance."""

import unittest
from itertools import product

from borough import blocks
from borough.site import Site
from sculpt import VENUES, build


class RailGeometry(unittest.TestCase):
    """Keep rail stamps at true edges without covering stair arrivals."""

    def test_furniture_does_not_remove_exposed_rail_panels(self):
        def rails(with_prop, position):
            site = Site(2, "slab")
            site.deck(1, "maple", (-4, -4, 4, 4))
            if with_prop:
                site.prop("flowerpot", *position, 1)
            site.finish()
            return {
                (name, x, y, z)
                for name, x, y, z, _, _ in site.pieces
                if name.lstrip("+").lstrip("-").startswith("r.")
            }

        for position in ((4, 0), (0, 4)):
            with self.subTest(position=position):
                self.assertEqual(
                    rails(True, position),
                    rails(False, position),
                    "edge furniture must not erase rails in either orientation",
                )

    def test_rail_ends_have_one_matching_post(self):
        site = Site(2, "slab")
        site.deck(1, "maple", (-3, -3, 3, 3))
        site.openings.add((3, 1, 1))
        site.finish()
        panels = [
            (name, x, y, z)
            for name, x, y, z, _, _ in site.pieces
            if name.lstrip("+").lstrip("-").startswith("r.")
            and not name.endswith("-post")
        ]
        posts = [
            (name, x, y, z)
            for name, x, y, z, _, _ in site.pieces
            if name.endswith("r.night-post")
        ]
        starts = {(x, y, z) for _, x, y, z in panels}
        free = {
            (x, y + 1, z) if "-r." in name else (x + 1, y, z)
            for name, x, y, z in panels
        } - starts
        actual = [
            (x, y + 1, z) if "-r." in name else (x + 1, y, z)
            for name, x, y, z in posts
        ]
        self.assertEqual(set(actual), free, "cap every true end, including gaps")
        self.assertEqual(len(actual), len(free), "shared vertices need one upright")

    def test_wash_day_gallery_keeps_railing_behind_laundry_and_planters(self):
        site, _, _ = build(blocks.washday)
        rails = {
            (x, y)
            for name, x, y, z, _, _ in site.pieces
            if z == 1
            and name.lstrip("+").lstrip("-") == "r.night"
        }
        expected = {
            (-9, 5),
            *((x, -4) for x in range(-8, -4)),
            (-9, 1),
            (-9, 2),
            (4, -4),
        }
        self.assertTrue(expected <= rails, "restore all eight reported F2 panels")
        for x, y in ((-11, 5), (-6, -5), (-10, 2), (4, -5)):
            self.assertIsNotNone(site.block(x, y, 1, 1), "keep the adjacent prop")

    def test_fence_run_has_a_single_terminal_upright(self):
        for count, side in product((1, 3), (False, True)):
            with self.subTest(count=count, side=side):
                site = Site(2, "slab")
                site.fence(0, 10, -8, count, side=side)
                site.finish()
                posts = [
                    (name, x, y, z)
                    for name, x, y, z, _, _ in site.pieces
                    if name.lstrip("+").lstrip("-") == "r.mesh-post"
                ]
                self.assertEqual(len(posts), 1, "one far upright per fence run")
                _, x, y, z = posts[0]
                end = (10, -9 + count, 0) if side else (9 + count, -8, 0)
                self.assertEqual((x, y, z), end, "post follows the last panel")

    def test_terminal_post_keeps_stair_arrival_in_view(self):
        site, _, _ = build(VENUES[27])
        self.assertIn((-11, -2, 1), site.exits, "check the upper arrival")
        self.assertNotIn(
            ("-r.glass-post", -10, -3, 1, 1, 1),
            site.pieces,
            "a free end beside the arrival must not mask the climbing figure",
        )
        self.assertIn(
            ("-r.glass-post", -10, 1, 1, 1, 1),
            site.pieces,
            "another end on the same rail must still have its upright",
        )


if __name__ == "__main__":
    unittest.main()
