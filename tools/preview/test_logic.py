#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "imageio-ffmpeg==0.6.0"]
# ///
"""Exercise the explanatory film with genuine traces and short native clips."""

import json
import unittest
from dataclasses import replace
from pathlib import Path
from subprocess import run
from tempfile import TemporaryDirectory

from night import choices, evidence
from night.edit import retimed, validate
from night.logic import opposite
from night.sound import captions
from night.stock import GAME, NATIVE, Rushes
from night.timeline import LENGTH, SCENES, dialogue


class Wording(unittest.TestCase):
    def test_exact_behaviours_required(self):
        evidence.verify_checks("\n".join(f"test {k} ... ok" for k in evidence.TESTS))
        for output in [
            "test result: ok. 0 passed",
            "\n".join(f"test {k}2 ... ok" for k in evidence.TESTS),
            "\n".join(f"test {k} ... ignored" for k in evidence.TESTS),
        ]:
            with (
                self.subTest(output=output),
                self.assertRaisesRegex(ValueError, "shield_radio"),
            ):
                evidence.verify_checks(output)

    def test_choose_shield_scenario_by_title(self):
        feature = evidence.FEATURE.read_text()
        extra = "\n  Scenario: A later case\n    Given another order\n"
        scenario = evidence.shield_scenario(feature + extra)
        self.assertIn("When Indigo disables the rifle", scenario)
        self.assertIn("And the shield reports to the loader", scenario)
        self.assertNotIn("another order", scenario)
        for invalid in [extra, feature + feature]:
            with self.assertRaisesRegex(ValueError, "shield scenario"):
                evidence.shield_scenario(invalid)

    def test_story_requires_a_real_retraction(self):
        with TemporaryDirectory() as name:
            path = Path(name)
            feature = evidence.shield_scenario(evidence.FEATURE.read_text())
            (path / "shield.feature").write_text(feature)
            for title, take in [("shield", evidence.SHIELD), ("early", evidence.EARLY)]:
                trace = run(
                    [GAME, "city-explain", "1", "0"],
                    input=take.commands,
                    capture_output=True,
                    check=True,
                    timeout=45,
                )
                take.verify(trace.stderr.decode())
                (path / f"{title}.json").write_bytes(trace.stdout)
                (path / f"{title}.log").write_bytes(trace.stderr)
            case = evidence.shield(path)
            self.assertEqual(
                case.after["admitted"]["shoot"], case.early["admitted"]["shoot"]
            )
            self.assertEqual(case.after["removed"]["shoot"], 4)
            self.assertEqual(case.early["removed"]["shoot"], 0)
            self.assertEqual(case.steps[0], ["Given", "the shield can shoot Indigo"])
            (path / "shield.feature").write_text("Another scene")
            with self.assertRaisesRegex(ValueError, "recorded shield scenario"):
                evidence.shield(path)
            (path / "shield.feature").write_text(feature)
            file = path / "shield.json"
            trace = json.loads(file.read_bytes())
            for row in trace:
                row["removed"]["shoot"] = 0
            file.write_text(json.dumps(trace))
            with self.assertRaisesRegex(ValueError, "report"):
                evidence.shield(path)

    def test_english_subtitles_cover_each_recording(self):
        lines, subs = dialogue()
        self.assertEqual(len(lines), 15)
        self.assertIn("Stateright", captions(subs, LENGTH))
        for speech in lines:
            self.assertTrue(speech.file.is_file())
            cues = [s for s in subs if s.file == speech.file]
            self.assertEqual(cues[0].start, speech.start)
            self.assertEqual(cues[-1].end, speech.end)
            self.assertEqual(
                " ".join(" ".join(s.words.split()) for s in cues), speech.words
            )
            self.assertTrue(all(len(s.words.splitlines()) <= 2 for s in cues))


class Fork(unittest.TestCase):
    def test_panel_enters_from_the_first_visible_row(self):
        paper = choices.paper()
        for n, plan in enumerate(choices.PLANS):
            with self.subTest(plan=plan):
                x = 4 + n * 640
                box = (x, 100, x + 632, paper.height)
                start = choices.strategies(n * 7).crop(box)
                entering = choices.strategies(n * 7 + 1).crop(box)
                self.assertEqual(start, paper.crop(box))
                self.assertNotEqual(entering, start)
                self.assertEqual(
                    entering.crop((0, 0, 632, 900)), start.crop((0, 0, 632, 900))
                )

    def test_subject_and_orders_belong_to_the_cache_key(self):
        clip = evidence.CLIPS[evidence.ALTERNATE]
        alternatives = [
            clip,
            replace(clip, contact=("heavy-v1", "rush,blackout,cover", 3)),
            replace(clip, contact=("heavy-v1", "rush,blackout,rush", 4)),
            replace(clip, contact=("line-v1", "rush,blackout,cover", 4)),
            replace(clip, contact=None),
        ]
        self.assertEqual(
            len({take.key("game") for take in alternatives}), len(alternatives)
        )
        with self.assertRaisesRegex(ValueError, "friendly"):
            replace(clip, commands=b"1 end").command(GAME)

    def test_impact_and_treatment_clocks(self):
        validate(SCENES, LENGTH)
        swap = next(cut for cut in SCENES if cut.kind == "swap")
        self.assertEqual(swap.at(9), swap.start + 86)
        self.assertEqual(opposite(85), 6)
        self.assertEqual(opposite(86), 7)
        self.assertEqual(swap.at(31), swap.start + 152)
        for cut in SCENES:
            if cut.take:
                for tick in range(cut.first, cut.last):
                    first = cut.at(tick) - cut.start
                    self.assertEqual(cut.tick(first), tick)
                    if first:
                        self.assertLess(cut.tick(first - 1), tick)
        with self.assertRaisesRegex(ValueError, "hold"):
            replace(swap, hold=swap.duration)

    def test_squad_choices_never_share_a_screen_point(self):
        paths = [()]
        for depth in range(4):
            paths += [
                (*p, plan) for p in paths if len(p) == depth for plan in choices.PLANS
            ]
        points = {choices.coordinate(path) for path in paths}
        self.assertEqual(len(points), 121)
        self.assertTrue(all(0 < x < 1400 and 265 < y < 945 for x, y in points))

    def test_clips_follow_replayed_orders_on_screen(self):
        with TemporaryDirectory() as name:
            rushes = Rushes(GAME, Path(name))
            swap = next(c for c in SCENES if c.kind == "swap")
            _, log = rushes.capture(swap.take)
            self.assertIn("9 cue shot", log)
            self.assertIn("31 cue metal", log)
            self.assertIn("51 cue guard", log)
            prints = {}
            for frame, im in retimed(rushes, swap):
                self.assertEqual(im.size, NATIVE)
                if frame in (0, 86, 152, 226):
                    prints[frame] = im.crop((685, 272, 788, 392)).tobytes()
            self.assertEqual(len(set(prints.values())), 4)
            with self.assertRaisesRegex(EOFError, "missing end"):
                list(retimed(rushes, replace(swap, last=1), lambda i: 1))


if __name__ == "__main__":
    unittest.main()
