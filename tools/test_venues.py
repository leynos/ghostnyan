"""Check stage-specific clearances, activity and audience sight lines."""

import unittest

from borough import culture, mills, promenade
from sculpt import build


def points(site, name):
    """Read a fitting's world positions independent of the active cutaway."""
    return [
        (x, y, z)
        for key, x, y, z, *_ in site.pieces
        if key.lstrip("+-").partition("@")[0] == "p." + name
    ]


class Venues(unittest.TestCase):
    """Check the recipes after the full Voxel Forge export pass."""

    def test_wells(self):
        site, _, _ = build(mills.oilfield)
        self.assertFalse(points(site, "autumn"))
        self.assertEqual(len(points(site, "rig")), 2)
        for x, y, _ in points(site, "rig"):
            for a in range(x - 3, x + 3):
                for b in range(y - 2, y + 2):
                    self.assertIsNone(site.block(a, b, 1), (a, b))

    def test_hanging_exhibit(self):
        site, _, _ = build(culture.museum)
        [(x, y, z)] = points(site, "skeleton")
        self.assertEqual(points(site, "suspension"), [(x, y, z)])
        for i in range(-4, 5):
            self.assertIsNone(site.block(x + i, y - i, 1), (x + i, y - i))
        self.assertEqual(len(points(site, "sarcophagus")), 3)

    def test_projection_axis(self):
        site, _, _ = build(culture.palace)
        [(x, y, z)] = points(site, "palace")
        [(a, b, c)] = points(site, "beamer")
        self.assertEqual(points(site, "beam"), [(a, b, c)])
        self.assertEqual((a, c), (x, z + 1))
        self.assertGreater(b, y)
        self.assertEqual(b - y, 14)
        for pier in (x - 1, x + 1):
            self.assertIn((pier, b, z), points(site, "alabaster"))
        for name in ("seats", "rack"):
            rows = {}
            for col, row, level in points(site, name):
                if not level:
                    rows.setdefault(row, []).append(col)
            for cols in rows.values():
                self.assertEqual(min(cols) + max(cols), 2 * x, cols)

    def test_arena(self):
        site, section, _ = build(promenade.pier)
        self.assertIn("g.contactplate", section)
        self.assertEqual(len(points(site, "bumpernose")), 1)
        self.assertIn("-p.bumper ", section)
        self.assertNotIn("p.iron ", section)

    def test_glasshouse_closes_the_corner(self):
        site, _, _ = build(culture.wintergarden)
        for z in range(3):
            corner = [site.elevations[-14, -10, z, side] for side in (False, True)]
            self.assertNotEqual(*corner)
            bays = {
                name for (_, _, level, _), name in site.elevations.items() if level == z
            }
            self.assertTrue({f"garden{i}" for i in range(6)} <= bays)

    def test_market(self):
        site, _, _ = build(promenade.market)
        stands = (
            "suite",
            "farmrack",
            "greens",
            "markettent",
            "fishmonger",
            "coldstock",
        )
        self.assertGreaterEqual(
            sum(z == 0 for name in stands for _, _, z in points(site, name)), 24
        )


if __name__ == "__main__":
    unittest.main()
