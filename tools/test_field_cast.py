#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "numpy==2.3.5", "scipy==1.18.1"]
# ///
"""Exercise the plate importer with contaminated masks and the published cast."""

import json
import tempfile
import unittest
from pathlib import Path

import field_cast as actors
import numpy as np
from PIL import Image, ImageDraw


class Register(unittest.TestCase):
    """Catch omissions before a bad export can displace an existing sheet."""

    def setUp(self):
        self.people = [
            {"i": index, "size": f"{columns}×{rows}", "name": f"actor {index}"}
            for index, (columns, rows) in enumerate(actors.SPANS, 1)
        ]

    def test_missing_identity(self):
        del self.people[20]
        with self.assertRaisesRegex(ValueError, "identity"):
            actors.check_people(self.people)

    def test_duplicate_in_place_of_missing_identity(self):
        self.people[1]["i"] = 1
        with self.assertRaisesRegex(ValueError, "identity"):
            actors.check_people(self.people)

    def test_machine_cannot_be_shrunk_to_an_infantry_slot(self):
        self.assertEqual(actors.SPANS[39], (3, 3), "Bandstand covers nine cells")
        self.people[39]["size"] = "1×1"
        with self.assertRaisesRegex(ValueError, "footprint"):
            actors.check_people(self.people)

    def test_lou_keeps_the_printed_source_and_uses_a_larger_berth(self):
        self.assertEqual(self.people[18]["size"], "3×2")
        actors.check_people(self.people)
        lou = json.loads((actors.ART / "guide.json").read_text())["people"][18]
        self.assertEqual(lou["span"], [4, 3])
        self.assertEqual(lou["frame"][3], 423)
        self.assertIn("freight box", lou["look"])
        self.people[18]["size"] = "4×3"
        with self.assertRaisesRegex(ValueError, "footprint"):
            actors.check_people(self.people)

    def test_pack_expands_lou_without_changing_the_source_book(self):
        people = [
            {
                **person,
                "side": "Ally",
                "meta": "work",
                "look": "blue container",
                "line": "ready",
            }
            for person in self.people
        ]
        plates = [
            [Image.new("RGBA", (12, 20), "red") for _ in range(10)] for _ in range(6)
        ]
        actors.check_people(people)
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            actors.pack(people, [[19]], plates, output)
            guide = json.loads((output / "guide.json").read_text(encoding="utf-8"))
        self.assertEqual(people[18]["size"], "3×2", "source footprint remains printed")
        self.assertEqual(guide["people"][18]["span"], [4, 3], "field berth grows")
        self.assertIn("small blue freight box", guide["people"][18]["look"])

    def test_clipped_accessory(self):
        page = Image.new("RGB", (360, 300), (85, 100, 132))
        ink = ImageDraw.Draw(page)
        ink.rectangle((110, 50, 210, 250), "black")
        ink.rectangle((190, 130, 359, 145), "orange")
        with self.assertRaisesRegex(ValueError, "edge"):
            actors.isolate(page, 2, columns=1, rows=1)

    def test_keep_uniform_and_weapon_beyond_grid_but_drop_shadow(self):
        page = Image.new("RGB", (440, 260), (85, 100, 132))
        ink = ImageDraw.Draw(page)
        shadow = (47, 52, 72)
        ink.ellipse((80, 202, 290, 230), shadow)
        ink.rectangle((75, 40, 180, 211), shadow, outline="black", width=5)
        ink.rectangle((171, 110, 265, 119), "gold")
        ink.rectangle((320, 30, 390, 211), "maroon")
        a, b = actors.isolate(page, 2, columns=2, rows=1)
        self.assertEqual(a.size, (191, 172), "the entire barrel must survive")
        self.assertEqual(b.size, (71, 182), "the other figure must stay separate")
        self.assertEqual(a.getpixel((66, 105)), (*shadow, 255))
        self.assertEqual(a.getpixel((190, 75)), (255, 215, 0, 255))

    def test_all_packed_frames(self):
        library = json.loads((actors.ART / "guide.json").read_text())
        with Image.open(actors.ART / "field.png") as page:
            occupied = np.zeros((page.height, page.width), bool)
            for index, row in enumerate(library["people"], 1):
                x, y, w, h = row["frame"]
                area = occupied[y - 1 : y + h + 1, x - 1 : x + w + 1]
                self.assertEqual(area.shape, (h + 2, w + 2), row["name"])
                self.assertFalse(area.any(), row["name"])
                occupied[y : y + h, x : x + w] = True
                image = page.crop((x - 1, y - 1, x + w + 1, y + h + 1))
                self.assertEqual(image.getbbox(), (1, 1, w + 1, h + 1), row["name"])
                self.assertEqual(row["i"], index)
                expected = (4, 3) if index == 19 else actors.SPANS[index - 1]
                self.assertEqual(tuple(row["span"]), expected)
            self.assertEqual(len(library["people"]), 60)
            self.assertFalse(np.asarray(page)[~occupied, 3].any(), "orphan pixel")

    def test_pack_writes_distinct_synthetic_figures_and_missions(self):
        people = [
            {
                **person,
                "side": "Ally",
                "meta": "test role",
                "look": "test silhouette",
                "line": "test line",
            }
            for person in self.people
        ]
        people[6].update(name="Floodlight Kaur", look="forces her into. She used to light")
        people[9].update(name="Evelyn Quill, acting registrar", look="She has personally certified two of her own")
        colours = [(index * 3, index * 4, index * 2, 255) for index in range(1, 61)]
        plates = [
            [
                Image.new("RGBA", (12, 20), colour)
                for colour in colours[start : start + 10]
            ]
            for start in range(0, 60, 10)
        ]
        with tempfile.TemporaryDirectory() as temporary:
            output = Path(temporary) / "cast"
            actors.pack(people, [[1, 2], [60]], plates, output)
            library = json.loads((output / "guide.json").read_text(encoding="utf-8"))
            singh, quill = (library["people"][i] for i in (6, 9))
            self.assertEqual(singh["name"], "Floodlight Singh")
            self.assertEqual(singh["look"], "forces him into. He used to light")
            self.assertEqual(quill["name"], "Albion Quill, acting registrar")
            self.assertEqual(quill["look"], "He has personally certified two of his own")
            self.assertEqual(library["stages"], [[1, 2], [60]])
            self.assertEqual(len(library["people"]), 60)
            self.assertEqual(len(list(output.glob("plate-*.png"))), 6)
            with Image.open(output / "field.png") as field:
                for index in (0, 29, 59):
                    x, y, width, height = library["people"][index]["frame"]
                    self.assertEqual(
                        field.getpixel((x + width // 2, y + height // 2)),
                        colours[index],
                        f"figure {index + 1} must retain its own colour",
                    )

    def test_pack_rewrites_rosette_labels_in_new_guide(self):
        people = [
            {
                "i": index,
                "name": f"actor {index}",
                "side": "resident",
                "meta": "pink rosette" if 51 <= index <= 53 else "no marker",
                "look": "coat",
                "line": "ready",
            }
            for index in range(1, 61)
        ]
        figure = Image.new("RGBA", (1, 20), (220, 34, 120, 255))
        plates = [[figure] * 10 for _ in range(6)]
        with tempfile.TemporaryDirectory() as folder:
            actors.pack(people, [], plates, Path(folder))
            guide = json.loads((Path(folder) / "guide.json").read_text())
        for index in (51, 52, 53):
            self.assertEqual(
                guide["people"][index - 1]["meta"],
                "magenta rosette",
                "packed guide uses the corrected role label",
            )


if __name__ == "__main__":
    unittest.main()
