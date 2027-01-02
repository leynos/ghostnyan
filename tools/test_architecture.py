"""Check occupied cells and architectural edges with the Voxel Forge interpreter."""

import unittest

from borough import blocks, civic, offices, transit
from borough.site import shoulder
from sculpt import build


class Structures(unittest.TestCase):
    """Use finished, navigable sites so checks include automatic cuts."""

    def test_play_frame_has_clearance(self):
        site, _, _ = build(blocks.washday)
        [(x, y)] = [(x, y) for k, x, y, *_ in site.pieces if k.startswith("p.geodesic")]
        left, back, right, front = shoulder(x, y, (2, 2))
        for key, a, b, *_ in site.pieces:
            if key.lstrip("+-") == "r.mesh":
                self.assertFalse(
                    left - 1 <= a <= right + 1 and back - 1 <= b <= front + 1,
                    f"mesh at {a, b} touches climbing frame",
                )

    def test_chamber_has_door_and_approaches(self):
        _, section, _ = build(offices.court)
        self.assertIn("@room -7 -7 0 3 3", section)
        self.assertIn("door.cells1 -7 -4 0", section)
        self.assertIn("p.portico@5x1 ", section)
        for y in (-5, -4, -3):
            self.assertNotIn(section.splitlines()[y + 10][8], "#-^")

    def test_pavilion_bearings(self):
        site, _, _ = build(civic.pavilion)
        [(a, b)] = [
            (x, y) for k, x, y, *_ in site.pieces if k.lstrip("+") == "p.pagodaroof"
        ]
        posts = [
            (x - a, y - b)
            for k, x, y, *_ in site.pieces
            if k.lstrip("+") == "p.carving"
        ]
        self.assertCountEqual(posts, [(i, j) for i in (-2, 2) for j in (-2, 2)])

    def test_parked_cars_between_stripes(self):
        site, _, _ = build(transit.garage)
        parked = []
        for key, x, y, z, *_ in site.pieces:
            name, _, span = key.lstrip("+-").partition("@")
            if name not in {"p.sedan", "p.taxicab", "p.pickup", "p.saloon", "p.coupe"}:
                continue
            if -9 < x < 7 and abs(y) >= 7:
                parked.append(z)
                self.assertIn(span, ("2x4", "2x3"), (key, x, y, z))
                self.assertIn(x, (-7, -3, 1, 5))
                self.assertIn(y, (-9, -8, 9))
        self.assertGreaterEqual(len(parked), 9)
        self.assertEqual(set(parked), {0, 1, 2})


if __name__ == "__main__":
    unittest.main()
