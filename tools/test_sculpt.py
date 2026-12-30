"""Run beside sculpt.py with the Voxel Forge interpreter, without a graphics device."""

import sys
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

import sculpt
from borough import civic
from borough.services import chain
from borough.site import FenceRun, PropStyle, Site, encode
from sculpt import VENUES, build, verify


class Districts(unittest.TestCase):
    """Guard exported campaign geometry and high-risk transitions."""

    def test_cli_writes_all_vox_models_and_the_embedded_sections(self) -> None:
        with (
            TemporaryDirectory() as directory,
            patch.object(sys, "argv", ["sculpt.py", directory]),
        ):
            sculpt.main()
            out = Path(directory)
            self.assertEqual(
                (out / "sections").read_bytes(),
                (
                    Path(__file__).resolve().parents[1]
                    / "examples/tenement/play/sections"
                ).read_bytes(),
            )
            self.assertEqual(
                sorted(path.name for path in out.glob("*.vox")),
                [f"{stage:02}.vox" for stage in range(1, 30)],
            )
            self.assertTrue(
                all(
                    (out / f"{stage:02}.vox").stat().st_size > 0
                    for stage in range(1, 30)
                ),
                "every stage must contain a VOX model",
            )

    def test_reproduce_embedded_sections(self):
        root = Path(__file__).resolve().parents[1]
        expected = (
            (root / "examples/tenement/play/sections")
            .read_text()
            .rstrip()
            .split("\n\n")
        )
        self.assertEqual(len(expected), 29)
        silhouettes = set()
        for i, (recipe, runtime) in enumerate(zip(VENUES, expected, strict=True), 1):
            with self.subTest(stage=i):
                site, section, count = build(recipe)
                self.assertEqual(site.scene.name, f"district-{i:02}")
                self.assertGreater(count, 700)
                self.assertEqual(runtime, section)
                decks = section.splitlines()[21:63]
                silhouettes.add(
                    "".join(c if c == "-" else "." for row in decks for c in row)
                )
        self.assertEqual(
            len(silhouettes), 29, "two locations have the same upper-storey outline"
        )

    def test_deployment_requires_six_different_free_posts(self):
        site = civic.baths()
        first, *others = site.deployment
        self.assertIn("1", encode(site).splitlines()[first[1] + 10])
        for bad in [others[0], (0, 1), (7, 5), (25, 5)]:
            with self.subTest(post=bad):
                site.deployment = (bad, *others)
                with self.assertRaisesRegex(ValueError, "deployment|post"):
                    verify(encode(site))

    def test_post_on_upper_storey_is_not_a_ground_deployment(self):
        site = civic.baths()
        original = encode(site)
        verify(original)
        rows = original.splitlines()
        _, y = site.deployment[0]
        rows[y + 10] = rows[y + 10].replace("1", ".")
        row = next(i for i in range(21, 42) if "." in rows[i])
        rows[row] = rows[row].replace(".", "1", 1)
        with self.assertRaisesRegex(ValueError, "ground"):
            verify("\n".join(rows))

    def test_service_run_needs_two_distinct_ends(self):
        for points in [[], [(6, 5)], [(8, 4), (8, 6), (8, 4)]]:
            site = Site(5, "slab")
            with self.subTest(points=points):
                with self.assertRaisesRegex(ValueError, "service run"):
                    chain(site, "belt", 0, points)
                self.assertEqual(
                    site.pieces, [], "refuse an invalid route before emitting parcels"
                )

    def test_cutaway_reveals_the_flight_without_sawing_up_the_gallery(self):
        site = Site(2, "slab")
        site.deck(1, "maple", (-14, -10, 14, 10))
        site.deck(2, "slab", (-14, -10, 14, 10))
        site.flights(((6, 5), (-10, 4)), ((-12, -2), (12, -6)))
        site.shelf(1, (-14, -10, 14, 10))
        site.finish()
        for x, y in [(7, 3), (8, 4), (-9, 4)]:
            with self.subTest(edge=(x, y)):
                self.assertIsNotNone(site.block(x, y, 1))
                self.assertNotIn((x, y, 1), site.ledges)
        self.assertIn((6, 0, 1), site.ledges, "keep the stairs connected")
        self.assertIn((-10, 3, 1), site.ledges, "show the ladder arrival")
        self.assertIn((12, 4, 1), site.ledges, "retain distant balconies")

    def test_channel_is_visible_but_impassable(self):
        site = Site(13, "slab")
        site.channel((-8, 6, 10, 10))
        self.assertIsNone(site.block(-8, 6, 0), "a spillway is not a shortcut")
        self.assertIsNotNone(site.block(-8, 6, 0, -4), "water lies a storey below")
        self.assertIsNotNone(site.block(-8, 5, 0), "preserve the approach")
        self.assertIn(("g.harbour", -8, 6, -1, 19, 5), site.pieces)
        with self.assertRaisesRegex(ValueError, "unsupported"):
            site.solid(0, (-8, 6, -8, 6))

    def test_solid_cannot_repaint_next_storey(self):
        for h in [0, 4]:
            site = Site(6, "slab")
            site.deck(1, "granite", (7, 4, 10, 7))
            with self.subTest(height=h):
                with self.assertRaisesRegex(ValueError, "height"):
                    site.solid(0, (7, 4, 10, 7), h)
                self.assertIsNone(site.block(7, 4, 0, 1))

    def test_footprint_and_flight_clearance(self):
        for number, recipe in enumerate(VENUES, 1):
            with self.subTest(stage=number):
                site, _, _ = build(recipe)
                for x, y, z in site.exits:
                    if z == 0 or site.block(x, y, z, 1) is not None:
                        continue
                    self.assertIn(
                        (x, y, z), site.ledges, "the high end should show from below"
                    )
                    self.assertIsNone(
                        site.block(x, y + 1, z),
                        "the flight must break through the floor",
                    )

    def test_unusable_intermediate_steps(self):
        rows = encode(civic.baths()).splitlines()
        column = 7 + 14
        self.assertEqual(rows[15][column], "S")
        for row, key in [(12, "#"), (14, "."), (32, "#"), (36, ".")]:
            changed = rows.copy()
            with self.subTest(row=row, material=key):
                changed[row] = rows[row][:column] + key + rows[row][column + 1 :]
                with self.assertRaisesRegex(ValueError, "shaft"):
                    verify("\n".join(changed))

    def test_double_booked_machine(self):
        site = Site(1, "asphalt")
        site.prop("riot", (-7, 5, 0), PropStyle(size=(3, 6)))
        with self.assertRaisesRegex(ValueError, "overlapping"):
            site.fence((-11, 6, 0), FenceRun(count=4))
        with self.assertRaisesRegex(ValueError, "mission cell"):
            site.prop("case", (-3, 5, 0))

    def test_landing_in_air(self):
        site = Site(1, "slab")
        with self.assertRaisesRegex(ValueError, "missing or double landing"):
            site.flights(((-8, 2), (11, -2)), ((9, -2), (-10, -6)))

    def test_shaft_clearance(self):
        site = civic.baths()
        with self.assertRaisesRegex(ValueError, "overlapping"):
            site.prop("case", (7, 4, 0))
        with self.assertRaisesRegex(ValueError, "landing"):
            site.prop("case", (7, 0, 1))

    def test_disconnected_island(self):
        site = civic.baths()
        self.assertGreater(verify(encode(site)), 700)
        site.deck(2, "tread", (1, 1, 2, 2))
        with self.assertRaisesRegex(ValueError, "unreachable"):
            verify(encode(site))

    def test_front_terrace_has_solid_support(self):
        site = civic.pavilion()
        self.assertIn((7, -3, 1), site.exposed)
        for x, y, z in site.exposed:
            for h in (1, 2, 3):
                self.assertIsNotNone(site.block(x, y, z - 1, h))

    def test_changing_route_moves_cover_with_the_pipe(self):
        site = Site(17, "asphalt")
        chain(site, "pipe", 0, [(5, -5), (5, -2), (8, -2)])
        self.assertEqual(len([p for p in site.pieces if p[0].startswith("b.pipe")]), 7)
        self.assertIsNotNone(site.block(5, -2, 0, 1))
        self.assertIsNone(site.block(6, -3, 0, 1))
        with self.assertRaisesRegex(ValueError, "diagonal"):
            chain(site, "pipe", 0, [(1, 0), (2, 1)])


if __name__ == "__main__":
    unittest.main()
