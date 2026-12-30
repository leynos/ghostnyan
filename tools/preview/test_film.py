#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0"]
# ///
"""Exercise the cinematic timeline with the bundled art and blank districts."""

import io
from pathlib import Path
import unittest
from unittest import mock

import film
import walkthrough
from PIL import Image


class FrameToken:
    """Keep compositor cadence tests independent of large pixel buffers."""

    def __init__(self, value):
        self.value = value

    def tobytes(self):
        return self.value


def token_frame(source):
    """Read one synthetic game frame from an isolated stream."""
    value = source.read(1)
    if not value:
        raise EOFError("Missing game frame")
    return value


class PreviewTests(unittest.TestCase):
    """Check what an editor sees at the key cuts."""

    def test_short_input(self):
        """A truncated export must never become a successful shorter film."""
        with self.assertRaisesRegex(EOFError, "TENEMENT tick 0"):
            film.compose(io.BytesIO(b"incomplete"), lambda _: None)

    def test_cut_order(self):
        """Every operation has a unique title strip and a moving HUD."""
        names = [cut[0] for cut in film.CUTS]
        self.assertEqual(names, ["01", "07", "10", "16", "18", "22"])
        blank = Image.new("RGB", film.SIZE)
        titles = set()
        for index in range(6):
            card = film.shot(blank, index, 1)
            number = names[index]
            expected = Image.new("RGB", film.SIZE, film.INK)
            title = f"OPERATION  /  {number}"
            film.label(
                expected, (75, 277), title, film.TypeStyle(25, film.GOLD, mono=True)
            )
            digits = (75, 277, 335, 306)
            self.assertEqual(
                card.crop(digits).tobytes(),
                expected.crop(digits).tobytes(),
                f"render the correct chapter number for {number}",
            )
            titles.add(card.crop((0, 211, 960, 598)).tobytes())
            start = film.shot(blank, index, 2).crop((0, 685, 1440, 800))
            end = film.shot(blank, index, 7).crop((0, 685, 1440, 800))
            self.assertNotEqual(start.tobytes(), end.tobytes(), names[index])
        self.assertEqual(len(titles), 6)

    def test_first_turn(self):
        """Check projected boot travel and the example turn's AP budget."""
        im = Image.new("RGB", film.SIZE)

        def identity(x, y):
            return round(x), round(y)

        start = film.advance(im, identity, 1.55)
        turned = Image.new("RGB", film.SIZE)
        end = film.advance(turned, identity, 3.2)
        self.assertEqual(im.getbbox(), (299, 392, 388, 519), "scout starts on deck")
        self.assertEqual(turned.getbbox(), (468, 308, 557, 435), "scout reaches cover")
        self.assertEqual((end[0] - start[0], end[1] - start[1]), (3 * 56, -3 * 28))
        remaining = 100 - 3 * 4 - 2
        self.assertIn(f"= {remaining} AP", film.raid(im, identity, 2)[1])
        self.assertIn(f"= {remaining - 40} AP", film.raid(im, identity, 4)[1])
        self.assertIn(
            "30 AP RESERVED   /   16 REST     HEAT 54", film.raid(im, identity, 7)[1]
        )


class WalkthroughTests(unittest.TestCase):
    """Check stage and inference frame counts, cadence and input bounds."""

    def stage_tokens(self, data):
        chunks = []
        with (
            mock.patch.object(walkthrough, "frame", side_effect=token_frame),
            mock.patch.object(
                walkthrough,
                "title",
                side_effect=lambda index, end=False: FrameToken(
                    bytes((69 if end else 84, index))
                ),
            ),
            mock.patch.object(
                walkthrough,
                "board",
                side_effect=lambda raw, index: FrameToken(bytes((raw[0], index % 256))),
            ),
        ):
            walkthrough.stage(io.BytesIO(data), chunks.append)
        return chunks

    def inference_tokens(self, data):
        chunks = []
        with (
            mock.patch.object(walkthrough, "frame", side_effect=token_frame),
            mock.patch.object(
                walkthrough,
                "inference_frame",
                side_effect=lambda raw, index, tick, step: FrameToken(
                    bytes((raw[0], index, tick))
                ),
            ),
        ):
            walkthrough.inference(io.BytesIO(data), chunks.append)
        return chunks

    def test_stage_counts_and_repeats_each_game_frame(self):
        chunks = self.stage_tokens(bytes(index % 256 for index in range(625)))
        self.assertEqual(len(chunks), 70 + 625 * 2 + 80)
        self.assertEqual(chunks[0], bytes((84, 0)))
        self.assertEqual(chunks[70:74], [bytes((0, 0))] * 2 + [bytes((1, 1))] * 2)
        self.assertEqual(chunks[-1], bytes((69, 79)))

    def test_stage_rejects_short_and_surplus_game_frames(self):
        with self.assertRaisesRegex(EOFError, "Missing game frame"):
            self.stage_tokens(bytes(624))
        with self.assertRaisesRegex(ValueError, "extra game frames"):
            self.stage_tokens(bytes(626))

    def test_search_captions_match_recorded_contacts(self):
        rows = Path(__file__).with_name("inference.trace").read_text().splitlines()
        for index, slot, name in [(17, 5, "SHIELD"), (18, 6, "LOADER")]:
            self.assertIn(f"Defender({slot}, Step(", rows[index])
            self.assertIn("turn: 2, source: Eyes", rows[index])
            self.assertEqual(
                walkthrough.STEPS[index][:3], (name, "SEARCH", "MEMORY   /   R02")
            )

    def test_inference_counts_and_repeats_each_decision_frame(self):
        chunks = self.inference_tokens(bytes(index % 256 for index in range(360)))
        self.assertEqual(len(chunks), 360 * 3)
        self.assertEqual(chunks[:6], [bytes((0, 0, 0))] * 3 + [bytes((1, 0, 1))] * 3)
        self.assertEqual(chunks[-1], bytes((103, 19, 17)))

    def test_inference_rejects_short_and_surplus_game_frames(self):
        with self.assertRaisesRegex(EOFError, "Missing game frame"):
            self.inference_tokens(bytes(359))
        with self.assertRaisesRegex(ValueError, "extra game frames"):
            self.inference_tokens(bytes(361))


if __name__ == "__main__":
    unittest.main()
