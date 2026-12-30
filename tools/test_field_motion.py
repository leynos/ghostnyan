#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "numpy==2.3.5", "scipy==1.18.1"]
# ///
"""Qualify contacts, overlaps and timing on field motion without any network requests."""

import argparse
import json
import sys
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

import numpy as np
from cast_motion.firing import raised, southwest_guard
from cast_motion.pages import MOVES, Atlas
from cast_motion.paint import board, point
from cast_motion.patrol import CYCLES, LINKS, perform
from cast_motion.rungs import grip, harness
from cast_motion.slings import attach
from cast_motion.stride import THIGH, TRACKS, Camera, legs, step
from cast_motion.supports import BASES, floor_contact
from cast_motion.wardrobe import SUITS, source
from cast_motion.workshop import BOOKS, STEPS, routines, stationary, stock
from field_cast import ART, field_page
from field_motion import station_grid
from field_turns import STANCES
from PIL import Image
from scipy.ndimage import label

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

    def assert_role_markers(self, pages):
        """Compare every tenant motion frame with its source marker pixels."""
        art = ART
        people = json.loads((art / "guide.json").read_text())["people"]
        frames = json.loads((pages / "tenants.json").read_text())
        with Image.open(art / "field.png") as still, Image.open(
            pages / "tenants.png"
        ) as motion:
            self.assertEqual(motion.mode, "RGBA", "tenant atlas retains full colour")
            still = still.convert("RGBA")
            motion = motion.convert("RGBA")
            for person in people[45:53]:
                identity = person["i"]
                x, y, width, height = person["frame"]
                original = np.asarray(
                    still.crop((x, y, x + width, y + height)), dtype=np.float32
                )
                red, green, blue = (original[:, :, channel] for channel in range(3))
                if identity <= 50:
                    mask = (green > red * 1.18) & (green > blue * 1.32) & (green > 75)
                    minimum = 4
                else:
                    mask = (
                        (red > green * 1.55)
                        & (blue > green * 1.55)
                        & (red > 110)
                        & (blue > 90)
                    )
                    minimum = 70
                    self.assertIn("magenta rosette", person["meta"])
                colours = {
                    tuple(rgb) for rgb in original[mask, :3].astype(np.uint8)
                }
                for pose, (x, y, width, height, *_) in enumerate(frames[str(identity)]):
                    sample = np.asarray(
                        motion.crop((x, y, x + width, y + height)).convert("RGB")
                    ).reshape(-1, 3)
                    painted = sum(tuple(rgb) in colours for rgb in sample)
                    self.assertGreaterEqual(
                        painted,
                        minimum,
                        f"marker on cast {identity} pose {pose} lost its original hue",
                    )

    def test_role_markers_keep_their_painted_colours_during_motion(self):
        self.assert_role_markers(PAGES)

    def test_stationary_generator_keeps_tenant_marker_colours(self):
        with TemporaryDirectory() as folder:
            candidate = Path(folder)
            stationary("tenants", candidate)
            self.assert_role_markers(candidate)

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
        for name, suit in SUITS.items():
            body = suit.body
            for action in CYCLES:
                with self.subTest(name=name, action=action):
                    for feet, _ in contacts(body, action):
                        _, chains = legs(body, feet, 0)
                        for hip, knee, foot in chains.values():
                            self.assertAlmostEqual(
                                np.linalg.norm(hip - knee), body.length * THIGH
                            )
                            self.assertAlmostEqual(
                                np.linalg.norm(knee - foot), body.length * (1 - THIGH)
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


def connected(image, rect):
    """Ignore isolated flecks, but fail a loose belt, boot or visible accessory."""
    x, y, w, h, _, _ = rect
    opaque = image[y : y + h, x : x + w] > 76
    components, count = label(opaque, np.ones((3, 3)))
    if count == 0:
        return False
    sizes = np.bincount(components.ravel())[1:]
    return sizes.sum() - sizes.max() < 16


class PackedArt(unittest.TestCase):
    """Treat the material the renderer actually decodes as the test fixture."""

    def test_crane_shares_the_reviewed_night_people_colours(self):
        source = Path(__file__).parent / "cast_motion" / "night.hex"
        palette = bytes.fromhex(source.read_text(encoding="ascii"))
        self.assertEqual(len(palette), 255 * 3)
        with Image.open(PAGES / "night.png") as page:
            self.assertEqual(page.info["transparency"], 255)
            self.assertEqual(bytes(page.getpalette()[:765]), palette)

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
