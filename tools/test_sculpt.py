"""Check Voxel Forge recipes against the campaign geometry embedded in Rust."""

import sys
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

import sculpt

SECTIONS = Path(__file__).resolve().parents[1] / "examples/tenement/play/sections"


class SculptTests(unittest.TestCase):
    """Keep the authored recipes and playable section payload synchronized."""

    def test_all_recipes_match_embedded_sections(self) -> None:
        generated = (
            "\n\n".join(
                sculpt.encode(sculpt.sculpt(stage, recipe))
                for stage, recipe in enumerate(sculpt.PLANS, 1)
            )
            + "\n"
        )
        self.assertEqual(len(sculpt.PLANS), 29)
        self.assertEqual(generated, SECTIONS.read_text(encoding="utf-8"))

    def test_cli_writes_all_vox_models_and_the_embedded_sections(self) -> None:
        with (
            TemporaryDirectory() as directory,
            patch.object(sys, "argv", ["sculpt.py", directory]),
        ):
            sculpt.main()
            out = Path(directory)
            self.assertEqual((out / "sections").read_bytes(), SECTIONS.read_bytes())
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


if __name__ == "__main__":
    unittest.main()
