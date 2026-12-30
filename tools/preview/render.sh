#!/usr/bin/env bash
# Rebuild the entire concept film from the bundled takes and live map renderer.
set -euo pipefail
mkdir -p -- "${1:?Supply a render directory}"
out=$(realpath -- "$1")
cd "$(dirname "$0")/../.."
cargo build --locked --example tenement
renderer=$PWD/target/debug/examples/tenement
cd tools/preview
work=$(mktemp -d "$out/preview.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
encoder=$(uv run --no-project --with imageio-ffmpeg==0.6.0 python -c \
    "import imageio_ffmpeg; print(imageio_ffmpeg.get_ffmpeg_exe())")
inputs=()
for take in score.opus line{0..7}.mp3 {rain,metal,shot,bell,furnace,select}.opus; do
    inputs+=(-i "media/$take")
done
"$encoder" -v error "${inputs[@]}" -/filter_complex mix.ffgraph -map '[out]' "$work/mix.wav"

frames() {
    for map in tenement exchange hospital foundry conservatory market; do
        "$renderer" frames "$map" || exit 1
    done
}
frames | uv run --script film.py | "$encoder" -v error \
    -f rawvideo -pix_fmt rgb24 -s 1440x810 -r 25 -i pipe:0 \
    -i "$work/mix.wav" -i radio.srt -map 0:v -map 1:a -map 2:s \
    -threads 4 -c:v libx264 -preset veryfast -crf 16 -pix_fmt yuv420p -g 50 \
    -c:a aac -b:a 192k -c:s mov_text -metadata:s:s:0 language=eng \
    -disposition:s:0 0 -movflags +faststart "$work/film.mp4"
mv -f -- "$work/film.mp4" "$out/ghost-nyan.mp4"
