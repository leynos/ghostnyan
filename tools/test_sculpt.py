"""Run beside sculpt.py with the Voxel Forge interpreter, without a graphics device."""

import sys
import unittest
from itertools import pairwise, product
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

import sculpt
from borough import civic, harbour
from borough.bays import FAMILIES, ORDER, course, patterned
from borough.services import chain, manifold
from borough.site import (
    LIMITS,
    RESERVED,
    SOLID,
    SURFACE,
    FenceRun,
    PropStyle,
    Site,
    area,
    encode,
)
from borough.wear import dress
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

    def test_each_gallery_has_contrasting_surfaces(self):
        for recipe in VENUES:
            site = recipe()
            for (x, y, z, side), bay in site.elevations.items():
                if bay[:-1] not in FAMILIES:
                    continue
                dx, dy = (0, 3) if side else (3, 0)
                neighbours = [(x + dx, y + dy, z, side), (x, y, z + 1, side)]
                for point in neighbours:
                    with self.subTest(stage=site.number, panel=bay, neighbour=point):
                        self.assertNotEqual(
                            site.elevations.get(point), bay, "repeated bay"
                        )

    def test_empty_manual_elevation_is_rejected(self) -> None:
        site = Site(1, "slab")
        with self.assertRaisesRegex(ValueError, "empty elevation"):
            site.wall_sequence(min(FAMILIES), (0, 0, 1, False), "")

    def test_course_has_quiet_bays_and_a_single_focal_opening(self):
        for family in sorted(FAMILIES):
            with self.subTest(family=family):
                run = course(family, ((0, 1, 0), False), 9, {})
                self.assertEqual(run, course(family, ((0, 1, 0), False), 9, {}))
                self.assertEqual(run.count(family + str(ORDER[family][3])), 1)
                self.assertTrue(all(a != b for a, b in pairwise(run)))
                self.assertGreaterEqual(
                    sum(v[-1] in {str(k) for k in ORDER[family][:2]} for v in run), 5
                )
        for invalid in ["1", "0134", "01311"]:
            with self.assertRaisesRegex(ValueError, "sequence"):
                patterned("ward", 4, invalid)

    def test_wear_is_local_and_avoids_reserved_cells(self):
        grid = list(area(LIMITS))

        def painted(reversed_order, protected):
            site = Site(1, "terrazzo")
            if protected:
                site.solid(0, (8, -8, 8, -8))
                site.exits.add((9, -8, 0))
                site.mark("d.rail", (6, -10, 0), (1, 21))
            dress(
                site, grid[::-1] if reversed_order else grid, SURFACE, (RESERVED, SOLID)
            )
            return {
                (x, y, z): key for key, x, y, z, _, _ in site.pieces if key != "d.rail"
            }

        plain = painted(False, False)
        result = painted(True, True)
        self.assertGreater(len(plain), 30)
        self.assertGreater(len(set(plain.values())), 6)
        self.assertEqual(
            result, painted(False, True), "iteration order changed the wear"
        )
        spared = {(8, -8, 0), (9, -8, 0)} | {(6, y, 0) for y in range(-10, 11)}
        self.assertTrue(
            spared & plain.keys(), "this sample must have wear on the track"
        )
        self.assertFalse((spared | RESERVED) & result.keys())
        self.assertEqual(
            {p: k for p, k in plain.items() if p[0] < 5},
            {p: k for p, k in result.items() if p[0] < 5},
            "a new wall redressed distant cells",
        )

    def test_cutaway_keeps_the_kiosk_door_on_a_floor(self):
        site = Site(28, "asphalt")
        site.deck(1, "slab", (-6, -9, 1, -4))
        site.shelf(1, (-6, -9, -2, -7))
        site.prop("ticketing", (-2, -8, 1), PropStyle(size=(3, 2)))
        edge = (-1, -8, 1)
        self.assertNotIn(edge, site.ledges)
        site.finish()
        self.assertIn(edge, site.ledges)
        self.assertNotIn((0, -8, 1), site.ledges, "keep unrelated floor cut away")
        self.assertIn(
            ("+p.ticketing@3x2", -2, -8, 1, 1, 1),
            [p for p in site.pieces if "ticketing" in p[0]],
        )

    def test_whole_plinth_cannot_override_a_stair_cut(self):
        site = Site(28, "slab")
        site.deck(1, "slab", (-6, -9, 1, -4))
        site.shelf(1, (-6, -9, -2, -7))
        site.foreground.add((-1, -8, 1))
        site.prop("ticketing", (-2, -8, 1), PropStyle(size=(3, 2)))
        with self.assertRaisesRegex(ValueError, "plinth"):
            site.finish()

    def test_ferry_has_clear_access_past_the_waiting_room(self):
        terminal = harbour.ferry()
        terminal.finish()
        for x, y in product(range(8, 12), range(3, 11)):
            self.assertIsNone(
                terminal.block(x, y, 0, 1), f"traffic lane blocked at {x, y}"
            )

    def test_tall_prop_removes_only_the_intruding_slab(self):
        site = Site(6, "slab")
        for floor in (1, 2):
            site.deck(floor, "maple", (-10, -7, -4, -2))
        site.prop("portico", (-7, -5, 0), PropStyle(size=(5, 1)))
        site.finish()
        for x in range(-9, -4):
            self.assertIsNone(
                site.block(x, -5, 1), "gallery slices through the stone arch"
            )
            self.assertEqual(site.block(x, -5, 1, 2), SOLID)
            self.assertIsNone(site.block(x, -5, 1, 3))
            self.assertIsNotNone(
                site.block(x, -5, 2), "roof cut despite a clear storey"
            )
            self.assertIsNotNone(site.block(x, -4, 1), "cut too far into the gallery")
        self.assertEqual(site.block(-7, -5, 0, 3), SOLID, "missing lower support")

    def test_headroom_rejects_a_landing_or_furniture_above_the_arch(self):
        for conflict in ("landing", "cabinet"):
            site = Site(6, "slab")
            site.deck(1, "maple", (-10, -7, -4, -2))
            site.prop("portico", (-7, -5, 0), PropStyle(size=(5, 1)))
            if conflict == "landing":
                site.exits.add((-8, -5, 1))
            else:
                site.prop("service", (-8, -5, 1))
            with self.subTest(conflict=conflict):
                with self.assertRaisesRegex(ValueError, "headroom: portico"):
                    site.finish()
                self.assertIsNotNone(site.block(-9, -5, 1), "refusal left partial cut")

    def test_through_pipes_need_a_receiver_at_both_ends(self):
        site = Site(14, "tread")
        site.prop("verticaltank", (5, -6, 0))
        path = [(5, -5), (5, -3)]
        with self.assertRaisesRegex(ValueError, "unconnected manifold"):
            manifold(site, 0, path)
        self.assertIsNone(site.block(5, -5, 0, 1), "failed joint left half a pipe")
        site.prop("iron", (5, -2, 0))
        with self.assertRaisesRegex(ValueError, "unconnected manifold"):
            manifold(site, 0, path)
        self.assertIsNone(site.block(5, -5, 0, 1), "wrong receiver left half a pipe")
        site = Site(14, "tread")
        site.prop("verticaltank", (5, -6, 0))
        site.prop("verticaltank", (5, -2, 0))
        manifold(site, 0, path)
        chain(site, "pipe", 0, [(8, -5), (11, -5)])
        keys = {p[0] for p in site.pieces}
        self.assertTrue(
            {"b.pipejoints", "b.pipejointn", "b.pipetape", "b.pipetapw"} <= keys, keys
        )
        self.assertIn("b.pipens", keys, "middle must have no end cap")

    def test_gantry_jaws_do_not_share_track_or_upper_floor(self):
        site = harbour.stacks()
        site.finish()
        for y, start, end in [(-6, 3, 7), (1, 3, 6)]:
            for x in range(start, end + 1):
                self.assertEqual(site.block(x, y, 0, 1), SOLID, "unreserved bogie")
                self.assertIsNone(site.block(x, y, 1), "platform through crane")
        self.assertIn(("d.dockside", -3, 1, 0, 14, 1), site.pieces)
        self.assertIn(("d.landside", 1, -6, 0, 10, 1), site.pieces)
        self.assertNotIn((5, -2), site.deployment, "actor inside suspended cargo")


if __name__ == "__main__":
    unittest.main()
