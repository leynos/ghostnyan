#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "imageio-ffmpeg==0.6.0"]
# ///
"""Rebuild the field films offline from native game frames and bundled sound."""

from argparse import ArgumentParser
from pathlib import Path

from night import still
from night.stock import GAME, Rushes


def main():
    """Use a caller-owned render directory. Reuse verified lossless takes."""
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--game", type=Path, default=GAME)
    args = parser.parse_args()
    out = args.directory.resolve()
    out.mkdir(exist_ok=True, parents=True)
    still.render(out, Rushes(args.game, out / "camera"))


if __name__ == "__main__":
    main()
