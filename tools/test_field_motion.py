#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "numpy==2.3.5", "scipy==1.18.1"]
# ///
"""Qualify contacts, overlaps and timing on field motion without any network requests."""

import argparse
import json
import sys
import tempfile
import unittest
from itertools import product
from pathlib import Path
from unittest.mock import patch

import numpy as np
from cast_motion.firing import raised, southwest_guard
from cast_motion.pages import MOVES, Atlas, indexed
from cast_motion.paint import board, point
from cast_motion.patrol import CYCLES, LINKS, perform
from cast_motion.rungs import climb, grip, harness
from cast_motion.slings import attach
from cast_motion.stride import THIGH, TRACKS, Camera, legs, step
from cast_motion.supports import BASES, floor_contact
from cast_motion.wardrobe import SUITS, source
from cast_motion.workshop import BOOKS, STEPS, local, performance, routines, stationary, stock
from field_cast import ART, field_page
from field_motion import build, station_grid
from field_turns import STANCES
from PIL import Image
from motion_checks import assert_role_markers, connected

PAGES = ART / "motion"


def contacts(body, action):
    """Express each ankle and the travelling root in the same world coordinates."""
    track = TRACKS[action]
    length = CYCLES[action]
    for t in range(length + 1):
        feet = {side: step(body, track, t * 12 / length, side) for side in (-1, 1)}
        root = np.array([track.run, 0, track.rise]) * t / length
        yield feet, root


class Contacts(unittest.TestCase):
    """Prove the floor-plane arithmetic separately from colour and packing."""

    def test_ground_projection(self):
        for bearing, expected in enumerate(
            (
                (112, 0),
                (56, -28),
                (0, -56),
                (-56, -28),
                (-112, 0),
                (-56, 28),
                (0, 56),
                (56, 28),
            )
        ):
            stride = TRACKS["pace"].run / 2 if bearing % 2 else 112
            projected = Camera(bearing).project([stride, 0, 0])
            np.testing.assert_allclose(projected[:2], expected, atol=1e-6)

    def test_role_markers_keep_their_painted_colours_during_motion(self):
        assert_role_markers(self, PAGES, ART)

    def test_stationary_generator_keeps_tenant_marker_colours(self):
        with tempfile.TemporaryDirectory() as folder:
            candidate = Path(folder)
            stationary("tenants", candidate)
            assert_role_markers(self, candidate, ART)

    def test_support_foot_is_fixed_in_world(self):
        for name, suit in SUITS.items():
            for action in CYCLES:
                with self.subTest(name=name, action=action):
                    sequence = list(contacts(suit.body, action))
                    for side in (-1, 1):
                        planted = [feet[side] + root for feet, root in sequence]
                        waits = np.linalg.norm(np.diff(planted, axis=0), axis=1) < 1e-8
                        self.assertGreaterEqual(waits.sum(), 2)
                        self.assertGreater(np.linalg.norm(planted[-1] - planted[0]), 60)
                        np.testing.assert_allclose(
                            sequence[0][0][side], sequence[-1][0][side], atol=1e-6
                        )

    def test_hands_hold_a_rung_then_advance_two(self):
        point = (7, 110)

        def world(tick):
            x, y = grip(point, tick * 12 / 22)
            return (x, y + 64 * tick / 22)

        for tick in range(12):
            np.testing.assert_allclose(world(tick), point, atol=1e-6)
        np.testing.assert_allclose(world(22), (7, 174), atol=1e-6)
        self.assertLess(world(16)[0], point[0])

    def test_both_links_retain_the_measured_length(self):
        for (name, suit), action in product(SUITS.items(), CYCLES):
            with self.subTest(name=name, action=action):
                for feet, _ in contacts(suit.body, action):
                    _, chains = legs(suit.body, feet, 0)
                    lengths = [
                        np.linalg.norm(hip - knee) for hip, knee, _ in chains.values()
                    ]
                    self.assertTrue(
                        np.allclose(lengths, suit.body.length * THIGH),
                        f"{name} {action} has incorrect links: {lengths}",
                    )
                    shins = [
                        np.linalg.norm(knee - foot) for _, knee, foot in chains.values()
                    ]
                    self.assertTrue(
                        np.allclose(shins, suit.body.length * (1 - THIGH)),
                        f"{name} {action} has incorrect shins: {shins}",
                    )

    def test_hips_can_prepare_for_a_support_change(self):
        from cast_motion.patrol import weight_curve

        for name in SUITS:
            for action, count in CYCLES.items():
                with self.subTest(name=name, action=action):
                    samples = weight_curve(name, action)
                    self.assertEqual(len(samples), count)
                    acceleration = abs(samples - np.roll(samples, 1))
                    self.assertLessEqual(acceleration.max(), 2.51)

    def test_shouldered_weapon_keeps_its_owner_and_contact(self):
        sole = point(0, 8)[1]
        for name in ("21", "22", "23", "26", "27", "29", "22-shield"):
            for view in range(8):
                with self.subTest(loadout=name, bearing=view):
                    ready = np.asarray(source(name, view))
                    shot = np.asarray(perform(name, view, "fire", 3))
                    self.assertGreater(np.count_nonzero(shot != ready), 1000)
                    np.testing.assert_array_equal(shot, np.asarray(raised(name, view)))
                    np.testing.assert_array_equal(shot[sole:], ready[sole:])
                    for tick in (0, 7):
                        held = np.asarray(perform(name, view, "fire", tick))
                        np.testing.assert_array_equal(held, ready)

    def test_harness_keeps_the_weapon_on_the_ladder(self):
        for name in ("21", "22", "23", "26", "27", "29", "22-shield"):
            with self.subTest(loadout=name):
                sling = board()
                attach(sling, name)
                kit = np.asarray(sling)
                solid = kit[:, :, 3] > 180
                self.assertGreater(np.count_nonzero(solid), 180)
                trunk, *_ = harness(name)
                overlap = np.all(np.asarray(trunk) == kit, axis=2) & solid
                self.assertGreater(np.count_nonzero(overlap), 150)

    def test_wrong_ladder_facing_is_not_mirrored(self):
        with self.assertRaisesRegex(ValueError, "wrong approach"):
            perform("21", 3, "rungs", 5)

    def test_composed_ladder_keeps_body_and_moves_hands(self):
        for name in ("21", "22-shield", "30"):
            with (
                self.subTest(name=name),
                patch("cast_motion.rungs.climb", wraps=climb) as renderer,
            ):
                poses = [perform(name, 7, "rungs", tick) for tick in (0, 5, 11)]
                self.assertEqual(
                    renderer.call_count, 3, "gait must use the composed renderer"
                )
                alpha = [np.asarray(pose.getchannel("A")) for pose in poses]
                self.assertTrue(all(np.count_nonzero(a > 128) > 500 for a in alpha))
                self.assertGreater(np.count_nonzero(alpha[0] != alpha[1]), 50)
                self.assertGreater(np.count_nonzero(alpha[1] != alpha[2]), 50)
                self.assertTrue(
                    all(pose.getbbox() for pose in poses), "body must remain visible"
                )


class PackedArt(unittest.TestCase):
    """Treat the material the renderer actually decodes as the test fixture."""

    def test_crane_shares_the_reviewed_night_people_colours(self):
        source = Path(__file__).parent / "cast_motion" / "night.hex"
        palette = bytes.fromhex(source.read_text(encoding="ascii"))
        self.assertEqual(len(palette), 255 * 3)
        with Image.open(PAGES / "night.png") as page:
            self.assertEqual(page.info["transparency"], 255)
            self.assertEqual(bytes(page.getpalette()[:765]), palette)
        sample = Image.new("RGBA", (4, 4))
        sample.putpixel((2, 2), (108, 71, 42, 255))
        built = indexed(sample, "night")
        self.assertEqual(built.info["transparency"], 255)
        self.assertEqual(bytes(built.getpalette()[:765]), palette)
        self.assertEqual(
            built.getpixel((0, 0)), 255, "clear pixel uses the reserved index"
        )
        self.assertNotEqual(built.getpixel((2, 2)), 255, "opaque ink survives indexing")

    def test_inspection_grid_clears_offset_loads_and_shadows(self):
        poses = [(0, 0, 350, 423, 175, 354), (2, 2, 412, 462, 216, 380)]
        shadow = (0, 0, 440, 170, 209, 48)
        width, height, below = station_grid([shadow, *poses])
        for _, _, w, h, x, y in [shadow, *poses]:
            self.assertGreaterEqual(width // 2 - max(x, w - x), 8)
            self.assertGreaterEqual(height - below - y, 22)
            self.assertGreaterEqual(below - (h - y), 8)

    def test_lou_raises_the_box_without_lifting_a_wheel(self):
        seq = json.loads((PAGES / "night.json").read_bytes())["19"]
        self.assertEqual(len(seq), 12)
        with Image.open(PAGES / "night.png") as page:
            frames = []
            for x, y, w, h, u, v in seq:
                self.assertEqual((w, h, u, v), (350, 423, 175, 354))
                frames.append(page.crop((x, y, x + w, y + h)).convert("RGBA"))
        self.assertEqual(len(BASES[19]), 4)
        for px, py, _ in BASES[19]:
            dx, dy = px - 175, py - 354
            self.assertLessEqual(abs(dx + 2 * dy), 4 * 56)
            self.assertLessEqual(abs(2 * dy - dx), 3 * 56)
            tyre = (px - 2, py - 2, px + 3, py + 3)
            for frame in frames:
                self.assertEqual(frame.crop(tyre), frames[0].crop(tyre))
        panel = (92, 213, 171, 265)
        self.assertNotEqual(frames[0].crop(panel), frames[6].crop(panel))
        self.assertEqual(frames[0].crop(panel), frames[6].crop((92, 199, 171, 251)))

    def test_lou_renderer_moves_the_load_and_keeps_the_supports(self):
        first, pivot = performance(19, 0)
        raised, next_pivot = performance(19, 6)
        self.assertEqual(pivot, next_pivot, "hoisting keeps the ground pivot")
        for px, py, _ in BASES[19]:
            x, y = local(px, py)
            wheel = (x - 2, y - 2, x + 3, y + 3)
            self.assertEqual(
                first.crop(wheel), raised.crop(wheel), "support stays planted"
            )
        panel = (*local(92, 213), *local(171, 265))
        lifted = (*local(92, 199), *local(171, 251))
        self.assertNotEqual(first.crop(panel), raised.crop(panel), "load moves upward")
        self.assertEqual(
            first.crop(panel), raised.crop(lifted), "load moves fourteen pixels"
        )

    def test_lou_contact_entry_aligns_all_four_supports(self):
        x, y, width, height, pivot_x, pivot_y = json.loads(
            (PAGES / "contact.json").read_bytes()
        )["19"][0]
        with Image.open(PAGES / "contact.png") as page:
            shadow = page.crop((x, y, x + width, y + height)).convert("RGBA")
        _, (source_x, source_y) = stock()[19]
        for px, py, _ in BASES[19]:
            target = (pivot_x + px - source_x, pivot_y + py - source_y)
            self.assertGreater(
                shadow.getpixel(target)[3], 150, f"support at {px},{py} has a shadow"
            )

    def test_reject_clipped_and_empty_parts(self):
        atlas = Atlas()
        with self.assertRaisesRegex(ValueError, "empty pose"):
            atlas.add("test", Image.new("RGBA", (10, 10)))
        with self.assertRaisesRegex(ValueError, "margin"):
            atlas.add("test", Image.new("RGBA", (10, 10), "red"))

    def test_crop_must_fit_between_two_transparent_gutters(self):
        figure = Image.new("RGBA", (15, 4), "red")
        entries = [{}]
        with self.assertRaisesRegex(ValueError, "packing budget"):
            field_page(entries, [figure], size=(16, 20))
        self.assertNotIn("frame", entries[0])
        page = field_page(entries, [figure], size=(17, 20))
        self.assertEqual(entries[0]["frame"], [1, 1, 15, 4])
        self.assertEqual(page.getbbox(), (1, 1, 16, 5))

    def test_patrol_lift_keeps_the_southwest_stance(self):
        with Image.open(PAGES / "patrol.png") as strip:
            np.testing.assert_array_equal(
                np.asarray(strip), np.asarray(southwest_guard())
            )
            for i in range(8):
                frame = strip.crop((128 * i, 0, 128 * (i + 1), 128))
                self.assertTrue(
                    connected(np.asarray(frame)[:, :, 3], (0, 0, 128, 128, 64, 111))
                )
                self.assertEqual(frame.getbbox()[3], 118, "guard lifted off the floor")

    def test_actor_coverage(self):
        active = {int(key.rstrip("b")) for key, _ in STANCES if "-" not in key}
        fixed = set(routines())
        self.assertEqual(set(range(1, 61)), active | fixed)
        self.assertFalse(active & fixed)
        self.assertEqual({k for k, _ in STANCES}, set(SUITS) | {"35b"})

    def test_reel_integrity(self):
        for page in [key for key, _ in STANCES] + list(BOOKS):
            entries = json.loads((PAGES / (page + ".json")).read_bytes())
            with Image.open(PAGES / (page + ".png")) as src:
                alpha = np.asarray(src.convert("RGBA"))[:, :, 3]
            with self.subTest(page=page):
                self.assertEqual(
                    {name: len(seq) for name, seq in entries.items()}, lengths(page)
                )
                for name, seq in entries.items():
                    for n, rect in enumerate(seq):
                        self.assertTrue(
                            connected(alpha, rect),
                            f"loose piece at {page} {name} frame {n}",
                        )

    def test_work_has_motion_and_retains_the_base(self):
        for book in BOOKS:
            seqs = json.loads((PAGES / (book + ".json")).read_bytes())
            with Image.open(PAGES / (book + ".png")) as src:
                page = src.convert("RGBA")
            for person, seq in seqs.items():
                with self.subTest(person=person):
                    self.assertGreaterEqual(len(set(map(tuple, seq))), 4)
                    self.check_pads(page, int(person), seq)

    def test_lou_keeps_four_wheels_planted_while_hoisting(self):
        self.assertEqual(len(BASES[19]), 4, "Lou needs four wheel contacts")
        seq = json.loads((PAGES / "night.json").read_bytes())["19"]
        with Image.open(PAGES / "night.png") as source:
            page = source.convert("RGBA")
        frames = [page.crop((x, y, x + w, y + h)) for x, y, w, h, *_ in seq]
        self.assertEqual(len(frames), STEPS, "Lou needs a complete work cycle")
        _, (ox, oy) = stock()[19]
        for px, py, *_ in BASES[19]:
            patch = (px - 2, py - 2, px + 3, py + 3)
            original = frames[0].crop(patch)
            self.assertGreater(original.getchannel("A").getextrema()[1], 128)
            for tick, frame in enumerate(frames[1:], 1):
                self.assertEqual(
                    frame.crop(patch).tobytes(),
                    original.tobytes(),
                    f"Lou's wheel at {px},{py} moved on tick {tick}",
                )
        fresh = [performance(19, tick) for tick in (0, 6)]
        for _, pivot in fresh:
            self.assertEqual(pivot, (ox + 18, oy + 18))
        for px, py, *_ in BASES[19]:
            patch = (px + 16, py + 16, px + 21, py + 21)
            self.assertEqual(
                fresh[0][0].crop(patch).tobytes(),
                fresh[1][0].crop(patch).tobytes(),
                f"fresh Lou wheel at {px},{py} moved while hoisting",
            )
        self.assertNotEqual(frames[0].tobytes(), frames[6].tobytes())

    def test_fresh_atlas_serializes_transparency_and_pivots(self):
        from cast_motion import pages

        pose = Image.new("RGBA", (16, 16))
        pose.paste((230, 60, 40, 255), (4, 4, 12, 12))
        atlas = Atlas()
        atlas.add("rest", pose, origin=(8, 13))
        atlas.add("rest", pose, origin=(9, 13))
        with (
            tempfile.TemporaryDirectory() as directory,
            patch.object(pages, "LIMIT", (64, 64)),
        ):
            atlas.write(Path(directory), "sample")
            records = json.loads((Path(directory) / "sample.json").read_text())
            with Image.open(Path(directory) / "sample.png") as image:
                self.assertEqual(image.mode, "P", "fresh sheet must be indexed")
                self.assertEqual(image.getpixel((0, 0)), 255)
                self.assertEqual(image.convert("RGBA").getpixel((0, 0))[3], 0)
                x, y, w, h, *_ = records["rest"][0]
                self.assertEqual((w, h), (8, 8))
                self.assertNotEqual(image.getpixel((x + 1, y + 1)), 255)
            self.assertEqual(len(records["rest"]), 2)
            self.assertEqual(records["rest"][0][:4], records["rest"][1][:4])
            self.assertEqual(records["rest"][1][4] - records["rest"][0][4], 1)

    def test_stationary_builder_renders_fresh_motion(self):
        with tempfile.TemporaryDirectory() as directory:
            name, _, _ = build("tenants", Path(directory))
            self.assertEqual(name, "tenants")
            rows = json.loads((Path(directory) / "tenants.json").read_text())
            self.assertTrue(rows, "builder must produce work roles")
            for actor, sequence in rows.items():
                self.assertEqual(len(sequence), STEPS, f"missing poses for {actor}")
                self.assertGreater(len(set(map(tuple, sequence))), 3, f"static {actor}")
            first = int(next(iter(rows)))
            generated = [performance(first, tick)[0] for tick in (0, 3, 6)]
            self.assertGreater(len({image.tobytes() for image in generated}), 1)

    def check_pads(self, page, person, seq):
        _, (ox, oy) = stock()[person]
        points = BASES[person]
        self.assertEqual(bool(points), person != 13, "only Gilt flies")
        shade, (cx, cy) = floor_contact(person)
        for px, py, *_ in points:
            dx, dy = px - ox, py - oy
            self.assertGreater(shade.getpixel((cx + dx, cy + dy))[3], 150)
            for t, (x, y, w, h, u, v) in enumerate(seq):
                tile = page.crop((x, y, x + w, y + h))
                patch = tile.crop((u + dx - 2, v + dy - 2, u + dx + 3, v + dy + 3))
                self.assertGreater(
                    patch.getchannel("A").getextrema()[1],
                    128,
                    f"lost support at {px},{py} on tick {t}",
                )


def lengths(page):
    if page in BOOKS:
        return {str(i): STEPS for i in routines() if BOOKS[(i - 1) // 20] == page}
    clips = MOVES | ({"rest": 12} if page == "35b" else {})
    return {name: count * (1 if name in LINKS else 8) for name, count in clips.items()}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(add_help=False)
    parser.add_argument("--pages", type=Path, default=PAGES)
    options, remaining = parser.parse_known_args()
    PAGES = options.pages
    unittest.main(argv=[sys.argv[0], *remaining])
