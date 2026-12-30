"""Render both gameplay reels and validate their decoded streams in scratch."""

import json
import subprocess
import sys
import tempfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
REELS = (("stage", 1400, 56.0), ("inference", 1080, 43.2))


def subtitle_decoder():
    """Use the pinned renderer build because system FFmpeg may omit mov_text."""
    result = subprocess.run(
        ["uv", "run", "--no-project", "--with", "imageio-ffmpeg==0.6.0", "python", "-c",
         "import imageio_ffmpeg; print(imageio_ffmpeg.get_ffmpeg_exe())"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
    )
    return result.stdout.strip()


def inspect(path, expected_frames, expected_seconds, decoder):
    """Require one complete video, audio and subtitle stream."""
    probe = subprocess.run(
        ["ffprobe", "-v", "error", "-count_frames", "-show_streams", "-show_format", "-of", "json", str(path)],
        check=True,
        capture_output=True,
        text=True,
    )
    report = json.loads(probe.stdout)
    streams = report["streams"]
    by_type = {kind: [stream for stream in streams if stream["codec_type"] == kind]
               for kind in ("video", "audio", "subtitle")}
    assert all(len(group) == 1 for group in by_type.values()), f"missing or duplicate streams in {path}"
    video = by_type["video"][0]
    assert (video["width"], video["height"]) == (1920, 1080), f"wrong video size in {path}"
    assert int(video["nb_read_frames"]) == expected_frames, f"wrong decoded frame count in {path}"
    assert video["avg_frame_rate"] == "25/1", f"wrong frame rate in {path}"
    assert int(by_type["audio"][0]["nb_read_frames"]) > 0, f"empty audio in {path}"
    subtitles = subprocess.run(
        [decoder, "-v", "error", "-nostdin", "-i", str(path), "-map", "0:s:0", "-f", "srt", "pipe:1"],
        check=True,
        capture_output=True,
    )
    assert subtitles.stdout.strip(), f"empty decoded subtitles in {path}"
    duration = float(report["format"]["duration"])
    assert abs(duration - expected_seconds) <= 0.25, f"wrong duration in {path}: {duration}"


def main(parent):
    """Keep the rendered files in a caller-owned scratch task for review."""
    if not parent.is_dir():
        raise ValueError(f"scratch output directory does not exist: {parent}")
    rendered = Path(tempfile.mkdtemp(prefix="reels-", dir=parent))
    subprocess.run(["bash", "tools/preview/reels.sh", str(rendered)], cwd=ROOT, check=True)
    decoder = subtitle_decoder()
    for name, frames, seconds in REELS:
        path = rendered / f"{name}.mp4"
        inspect(path, frames, seconds, decoder)
        print(f"verified {path}: {frames} frames, {seconds:g} seconds, video/audio/subtitles")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("usage: python3 tools/preview/verify_reels.py SCRATCH_TASK_DIR")
    main(Path(sys.argv[1]).resolve())
