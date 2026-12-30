#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "cuprum==0.2.0b2"]
# ///
"""Verify the atlas protocol and publication files with decoded images."""

import json
import sys
import unittest
from io import BytesIO
from pathlib import Path
from tempfile import TemporaryDirectory
from types import SimpleNamespace
from unittest.mock import patch

import atlas
from PIL import Image

GAME: Path | None = None


def stream(rows: list[str], *, size: tuple[int, int] = (640, 480)) -> bytes:
    """Build a small complete producer stream for parser failure tests."""
    image = Image.new("RGBA", size, "#253545")
    data = BytesIO()
    image.save(data, format="PNG")
    return (
        ("No Hot Water|Tenement|Registry\n" + "\n".join(rows)).encode()
        + b"\n\n"
        + data.getvalue()
    )

    def test_grid_has_edges_beside_the_tenement_door(self):
        _, _, cells = atlas.read(GAME, 1, floor=0)
        edges = [(k, x, y) for k, x, y, *_ in cells if k.startswith(("wall", "door"))]
        self.assertIn(("door-x", 8, 5), edges)
        self.assertIn(("wall-x", 8, 6), edges)
        self.assertIn(("wall-y", 9, 10), edges)
        plan = atlas.floor_plan(cells)
        a, b = 780 + 8 * 50 - 25, 580 + 5 * 50
        self.assertNotEqual(plan.getpixel((a, b)), plan.getpixel((a, b + 50)))
        self.assertEqual(
            plan.getpixel((a - 15, b + 50)), plan.getpixel((a + 15, b + 50))
        )

    def test_compact_board_keeps_the_chosen_seed(self):
        with tempfile.TemporaryDirectory() as folder:
            out = Path(folder)
            meta = atlas.export(GAME, out, 21, 101)
            self.assertEqual(meta["seed"], 101)
            with Image.open(out / "21-iso.webp") as image:
                self.assertEqual(image.size, (meta["width"], meta["height"]))

class AtlasTests(unittest.TestCase):
    """Exercise the consumer and its file output at observable boundaries."""

    def test_failed_game_command_does_not_export(self) -> None:
        with patch.object(atlas.sh, "make") as make:
            make.return_value.return_value.run_bytes_sync.return_value = (
                SimpleNamespace(ok=False, stderr=b"unknown mission")
            )
            with self.assertRaisesRegex(RuntimeError, "unknown mission"):
                atlas.read(Path("game"), 30, 0)

    def test_read_rejects_partial_stream_and_truncated_png(self) -> None:
        complete = stream(["floor 0 0 0 100 100"])
        for data in (b"partial", complete[: len(complete) // 2]):
            with (
                self.subTest(length=len(data)),
                patch.object(atlas, "run_game", return_value=data),
                self.assertRaisesRegex(RuntimeError, "Invalid atlas stream"),
            ):
                atlas.read(Path("game"), 1, 0)

    def test_read_rejects_clipped_cell_and_off_floor_marker(self) -> None:
        examples = [
            (["floor 0 0 0 40 100"], "Clipped cell"),
            (["floor 0 0 0 100 100", "exit 1 0 0 120 100"], "Marker outside floor"),
        ]
        for rows, error in examples:
            with (
                self.subTest(error=error),
                patch.object(atlas, "run_game", return_value=stream(rows)),
                self.assertRaisesRegex(ValueError, error),
            ):
                atlas.read(Path("game"), 1, 0)

    def test_export_writes_both_views_and_pins(self) -> None:
        rows = ["floor 0 0 0 100 100", "exit 0 0 0 100 100"]
        with (
            TemporaryDirectory() as directory,
            patch.object(atlas, "run_game", return_value=stream(rows)),
        ):
            out = Path(directory)
            metadata = atlas.export(Path("game"), out, 1, 7)
            with Image.open(out / "01-iso.webp") as image:
                self.assertEqual(image.size, (640, 480))
            with Image.open(out / "01-plan.png") as image:
                self.assertGreater(image.width, 640)
                x, y = atlas.centre(0, 0, 0, 0)
                self.assertNotEqual(image.getpixel((x + 30, y)), (16, 22, 32))
            self.assertEqual(metadata["pins"], [("exit", 100, 100)])
            self.assertEqual(metadata["tiles"], 1)

    def test_index_appears_only_after_all_pairs(self) -> None:
        with TemporaryDirectory() as directory:
            out = Path(directory)
            with (
                patch.object(atlas, "export", side_effect=RuntimeError("stage failed")),
                self.assertRaisesRegex(RuntimeError, "stage failed"),
            ):
                atlas.export_all(Path("game"), out, 3)
            self.assertFalse((out / "stages.json").exists())
            with patch.object(
                atlas,
                "export",
                side_effect=lambda _, __, i, seed: {"id": i, "seed": seed},
            ):
                atlas.export_all(Path("game"), out, 3)
            stages = json.loads((out / "stages.json").read_text(encoding="utf8"))
            self.assertEqual([entry["id"] for entry in stages], list(range(1, 30)))
            self.assertTrue(all(entry["seed"] == 3 for entry in stages))

    def test_cli_passes_seed_and_binary_to_every_stage(self) -> None:
        with TemporaryDirectory() as directory:
            out = Path(directory) / "atlas"
            args = ["atlas.py", str(out), "--game", "game", "--seed", "11"]
            with (
                patch.object(sys, "argv", args),
                patch.object(
                    atlas,
                    "export",
                    side_effect=lambda _, __, i, seed: {"id": i, "seed": seed},
                ) as export,
            ):
                atlas.main()
            self.assertTrue(out.is_dir())
            self.assertEqual(export.call_count, 29)
            self.assertEqual(export.call_args_list[0].args, (Path("game"), out, 1, 11))
            self.assertEqual(
                export.call_args_list[-1].args, (Path("game"), out, 29, 11)
            )
            self.assertEqual(
                len(json.loads((out / "stages.json").read_text(encoding="utf8"))), 29
            )

    def test_real_game_stream_and_export(self) -> None:
        if GAME is None:
            self.skipTest(
                "pass a prebuilt tenement binary to exercise the process boundary"
            )
        with TemporaryDirectory() as directory:
            image, metadata, cells = atlas.read(GAME, 1, 0)
            exported = atlas.export(GAME, Path(directory), 1, 0)
            self.assertEqual(image.size, (2016, 1260))
            self.assertEqual(
                metadata["tiles"], sum(kind == "floor" for kind, *_ in cells)
            )
            self.assertTrue(any(kind == "exit" for kind, *_ in cells))
            self.assertEqual(exported["name"], metadata["name"])
            self.assertTrue((Path(directory) / "01-plan.png").is_file())


if __name__ == "__main__":
    if len(sys.argv) == 2:
        GAME = Path(sys.argv.pop()).resolve()
    unittest.main()
