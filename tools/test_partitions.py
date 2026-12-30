"""Exercise the exported edge declarations with the Voxel Forge interpreter."""

import unittest

from borough import blocks, civic
from sculpt import build, verify


class Partitions(unittest.TestCase):
    """Break one part of a real flat at a time, leaving the deck intact."""

    def setUp(self):
        """Keep the independent flood test on the same complete operation."""
        _, self.section, _ = build(blocks.tenement)

    def substitute(self, before, after):
        """A stale fixture must fail before a negative test can pass."""
        self.assertIn(before, self.section)
        return self.section.replace(before, after, 1)

    def test_walking_space_flanks_the_wall(self):
        for level in (0, 1):
            with self.subTest(level=level):
                row = self.section.splitlines()[16 + 21 * level]
                self.assertEqual(row[21:23], "..")
                self.assertIn(f"-door.flat1 8 4 {level} 1 1", self.section)
                self.assertIn(f"@room 8 1 {level} 6 9", self.section)

    def test_missing_bay_is_not_an_entrance(self):
        with self.assertRaisesRegex(ValueError, "open perimeter"):
            verify(self.substitute("-w.flat3 8 1 0 1 1\n", ""))

    def test_painted_door_cannot_be_a_passage(self):
        with self.assertRaisesRegex(ValueError, "no door"):
            verify(self.substitute("-door.flat1 8 4 0", "-w.flat1 8 4 0"))

    def test_pool_tiles_are_faces_of_the_service_aisle(self):
        _, section, _ = build(civic.baths)
        rows = section.splitlines()
        for x, y in [(-8, 3), (-7, 3), (2, -6), (2, -7)]:
            self.assertEqual(rows[y + 10][x + 14], ".", (x, y))

    def test_door_must_match_its_art(self):
        with self.assertRaisesRegex(ValueError, "door panel"):
            verify(self.substitute("-door.flat1", "-door.flat3"))

    def test_door_cannot_open_into_a_solid(self):
        rows = self.section.splitlines()
        row = rows[15]
        self.assertEqual(row[22], ".")
        rows[15] = row[:22] + "#" + row[23:]
        with self.assertRaisesRegex(ValueError, "threshold"):
            verify("\n".join(rows))

    def test_no_door_without_a_checked_perimeter(self):
        with self.assertRaisesRegex(ValueError, "orphan door"):
            verify(self.substitute("@room 8 1 0 6 9\n", ""))

    def test_a_declared_breach_is_passable_but_not_an_intact_wall(self):
        build(blocks.washday)
        with self.assertRaisesRegex(ValueError, "open perimeter"):
            verify(self.substitute("-w.flat3 8 1 0", "-breach.flat3 8 1 0"))

    def test_double_bay_is_a_conflict(self):
        with self.assertRaisesRegex(ValueError, "duplicate partition"):
            verify(self.section + "\n-w.flat2 8 3 0 1 1")

    def test_no_wall_across_a_flight(self):
        for x, y, z in [(-8, 2, 0), (-8, -2, 1), (11, -2, 0)]:
            with (
                self.subTest(edge=(x, y, z)),
                self.assertRaisesRegex(ValueError, "obstructed flight"),
            ):
                verify(self.section + f"\nw.flat3 {x} {y} {z} 1 1")


if __name__ == "__main__":
    unittest.main()
