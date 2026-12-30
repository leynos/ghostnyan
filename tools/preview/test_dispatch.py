#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "imageio-ffmpeg==0.6.0"]
# ///
"""Exercise the field films with the release game and real audio and video pipes."""

import sys
import unittest
import wave
from array import array
from dataclasses import replace
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

import dispatch
from dispatch import main
from night import logic, still
from night.edit import ACTION, END, REEL, Cut, markers, validate
from night.sound import Soundtrack, captions, cast, mix
from night.stock import FX, GAME, MEDIA, NATIVE, Rushes, Take, samples


class Continuity(unittest.TestCase):
    """Keep every retimed shot, line and recorded decision on the correct tick."""

    def test_whole_reel(self):
        validate(REEL, 1680)
        for cut in REEL:
            if not cut.take:
                continue
            with self.subTest(cut=cut.kind):
                self.check_cut(cut)

    def check_cut(self, cut: Cut) -> None:
        self.assertEqual(cut.tick(0), cut.first)
        self.assertEqual(cut.tick(cut.duration - 1), cut.last - 1)
        for tick in range(cut.first, cut.last):
            first = cut.at(tick) - cut.start
            self.assertEqual(cut.tick(first), tick)
            if first:
                self.assertLess(cut.tick(first - 1), tick)

    def test_dispatch_passes_game_and_output_to_renderer(self):
        with TemporaryDirectory() as name:
            output = Path(name) / "film"
            game = Path(name) / "game"
            game.write_bytes(b"stub executable")
            with (
                patch.object(
                    sys, "argv", ["dispatch.py", str(output), "--game", str(game)]
                ),
                patch("dispatch.still.render") as render,
            ):
                main()
            self.assertTrue(output.is_dir(), "dispatcher did not prepare output")
            render.assert_called_once()
            target, rushes = render.call_args.args
            self.assertEqual(target, output)
            self.assertEqual(rushes.game, game)
            self.assertEqual(rushes.directory, output / "camera")

    def test_survey_prints_stage_number_and_caption(self):
        from night.still import survey
        from PIL import Image

        sheet = survey(Image.new("RGB", (1680, 960)), 12, 0.5)
        self.assertEqual(sheet.size, (1920, 1080))
        for box in [(30, 900, 130, 1050), (245, 945, 690, 1050)]:
            low, high = sheet.crop(box).convert("L").getextrema()
            self.assertGreater(high - low, 100, f"missing type in {box}")

    def test_cues_only_during_included_actions(self):
        clock = """37 cue shot
805 cue shot
842 cue shot
1383 cue pickup
1462 cue shot
2177 cue shot
2534 cue clear"""
        self.assertEqual(
            list(markers(REEL, clock)),
            [
                (267, "shot"),
                (787, "shot"),
                (839, "shot"),
                (1141, "pickup"),
                (1444, "clear"),
            ],
        )

    def test_reject_broken_edit(self):
        for start in [3, 5]:
            with (
                self.subTest(start=start),
                self.assertRaisesRegex(ValueError, "incomplete"),
            ):
                validate([Cut(0, 4, "a", None), Cut(start, 8, "b", None)], 8)
        with self.assertRaisesRegex(ValueError, "range"):
            Cut(0, 20, "stairs", ACTION, 0, ACTION.frames + 1)

    def test_changed_game_or_authoring_invalidates_camera(self):
        keys = {
            take.key("a")
            for take in [
                ACTION,
                replace(ACTION, seed=1),
                replace(ACTION, stage=2),
                replace(ACTION, commands=b"1\n"),
            ]
        }
        self.assertEqual(len(keys), 4)
        self.assertNotIn(ACTION.key("b"), keys)
        for record in [
            "",
            "2633 verified 25 decisions Won",
            "2634 verified 24 decisions Won",
            "2634 verified 25 decisions Lost",
        ]:
            with (
                self.subTest(record=record),
                self.assertRaisesRegex(ValueError, "expected"),
            ):
                ACTION.verify(record)

    def test_camera_boundaries(self):
        """Decode a complete take and refuse to return either partial or stale film."""
        take = Take(1, b"3\n", 3)
        with TemporaryDirectory() as name:
            path = Path(name)
            movie, _ = Rushes(GAME, path).capture(take)
            first, second, last = samples(movie, 0, 3)
            self.assertEqual(first.size, NATIVE)
            self.assertEqual(list(samples(movie, 1, 2)), [second, last])
            with self.assertRaisesRegex(EOFError, "before frame 3"):
                list(samples(movie, 2, 2))
            movie.write_bytes(b"damaged")
            with self.assertRaisesRegex(ValueError, "damaged cache"):
                Rushes(GAME, path).capture(take)

    def test_failed_verification_publishes_nothing(self):
        with TemporaryDirectory() as name:
            path = Path(name)
            with self.assertRaisesRegex(ValueError, "verified 1 decisions"):
                Rushes(GAME, path).capture(Take(1, b"1\n", 1, 1))
            self.assertEqual(list(path.iterdir()), [])


class Radio(unittest.TestCase):
    """A silent mix can still contain the expected number of samples."""

    def test_voice_exports_start_with_audio(self):
        """Reject original ID3 job headers without printing their contents."""
        campaign = ("ready", "clear", "pickup", "lost", "guard")
        clips = [FX / f"{cue}.mp3" for cue in campaign]
        clips.extend(MEDIA.glob("line*.mp3"))
        clips.extend((MEDIA / "voices").glob("*.mp3"))
        for clip in clips:
            with self.subTest(clip=clip.name), clip.open("rb") as stream:
                sync = int.from_bytes(stream.read(2), "big") >> 5
                self.assertEqual(sync, 0x7FF, "expected MPEG frame sync at byte zero")

    def test_captions(self):
        takes = cast()
        srt = captions(takes, END)
        self.assertIn("00:00:00,400 --> 00:00:02,767", srt)
        self.assertIn("Tell them we're still here.", srt)
        for invalid in [[takes[0]] * 2, [replace(takes[0], end=END + 1)]]:
            with self.assertRaisesRegex(ValueError, "bad caption"):
                captions(invalid, END)

    def test_radio_after_first_second(self):
        """Catch a broken speech timestamp even with a working effects bus."""
        voices = cast()
        with TemporaryDirectory() as name:
            wav, _ = mix(
                Path(name), "test", END, Soundtrack(MEDIA / "score.opus", voices, [], 0)
            )
            with wave.open(str(wav)) as sound:
                self.assertEqual(sound.getnframes(), 56 * 48000)
                for line in voices:
                    with self.subTest(line=line.words):
                        sound.setpos(line.start * 1600)
                        block = sound.readframes((line.end - line.start) * 1600)
                        pcm = array("h", block)
                        self.assertGreater(sum(abs(v) > 500 for v in pcm), 1600)

    def test_subtitles_keep_their_own_intervals(self):
        voice = cast()[0]
        subtitle = replace(voice, start=18, end=44, words="Separate subtitle interval")
        with TemporaryDirectory() as name:
            _, caption = mix(
                Path(name),
                "subtitle-check",
                90,
                Soundtrack(MEDIA / "score.opus", [voice], [], 0, [subtitle]),
            )
            srt = caption.read_text()
            self.assertIn("00:00:00,600 --> 00:00:01,467", srt)
            self.assertIn("Separate subtitle interval", srt)
            self.assertNotIn(voice.words, srt)


class FilmSelection(unittest.TestCase):
    """Keep the CLI's default and explicit film routes distinct."""

    def test_default_and_logic_routes(self):
        with TemporaryDirectory() as name:
            game = Path(name) / "fixture-game"
            game.write_bytes(b"film selection fixture")
            for arguments, chosen, other in [
                ([], still, logic),
                (["--film", "logic"], logic, still),
            ]:
                with (
                    self.subTest(arguments=arguments),
                    patch(
                        "sys.argv",
                        ["dispatch.py", name, "--game", str(game), *arguments],
                    ),
                    patch.object(chosen, "render") as selected,
                    patch.object(other, "render") as unselected,
                ):
                    dispatch.main()
                    selected.assert_called_once()
                    unselected.assert_not_called()
                    self.assertEqual(selected.call_args.args[0], Path(name).resolve())


if __name__ == "__main__":
    unittest.main()
