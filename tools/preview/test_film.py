#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0"]
# ///
"""Exercise the cinematic timeline with the bundled art and blank districts."""

import io
import unittest

import film
from PIL import Image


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


if __name__ == "__main__":
    unittest.main()
