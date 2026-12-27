#!/usr/bin/env bash
# Render both verified gameplay reels into a caller-owned output directory.
set -euo pipefail
mkdir -p -- "${1:?Supply a render directory}"
out=$(realpath -- "$1")
cd "$(dirname "$0")/../.."
work=$(mktemp -d "$out/reels.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
cargo rustc --locked --example tenement -- -Copt-level=2 -Ccodegen-units=16
game=target/debug/examples/tenement
encoder=$(uv run --no-project --with imageio-ffmpeg==0.6.0 python -c 'import imageio_ffmpeg; print(imageio_ffmpeg.get_ffmpeg_exe())')
encode() {
    "$encoder" -v error -y -f rawvideo -pix_fmt rgb24 -s 1920x1080 -r 25 -i pipe:0         -i "$2" -i "tools/preview/$1.srt" -map 0:v -map 1:a -map 2:s -threads 5         -c:v libx264 -preset veryfast -crf 20 -pix_fmt yuv420p -g 50 -c:a aac         -b:a 160k -c:s mov_text -metadata:s:s:0 language=eng -movflags +faststart "$work/$1.mp4"
}
python tools/preview/stage_audio.py "$work" "$encoder"
"$game" stage-film | uv run --script tools/preview/walkthrough.py stage | encode stage "$work/mix.wav"
mv -f -- "$work/stage.mp4" "$out/stage.mp4"
"$game" inference-film | uv run --script tools/preview/walkthrough.py inference | encode inference "$work/inference.wav"
mv -f -- "$work/inference.mp4" "$out/inference.mp4"
