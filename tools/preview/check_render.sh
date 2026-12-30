#!/usr/bin/env bash
# Exercise the complete offline render in an isolated directory after warm-up.
set -euo pipefail
cd "$(dirname "$0")/../.."
out=$(mktemp -d -- "${1:?Supply an existing scratch directory}/render-check.XXXXXXXX")
printf 'Render evidence in %s\n' "$out"
timeout --kill-after=10s 15m bash tools/preview/render.sh "$out"
timeout 2m ffprobe -v error -count_frames -show_streams -of json \
    "$out/ghost-nyan.mp4" > "$out/streams.json"
jq -e '
  (.streams | length == 3) and
  (.streams[0] | .codec_name == "h264" and .width == 1440 and .height == 810
    and .r_frame_rate == "25/1" and .nb_read_frames == "1400"
    and (.duration | tonumber) == 56) and
  (.streams[1] | .codec_name == "aac" and .channels == 2
    and ((.duration | tonumber) - 56 | fabs) < 0.1) and
  (.streams[2] | .codec_name == "mov_text" and .tags.language == "eng"
    and (.nb_frames | tonumber) > 0)
' "$out/streams.json"
# Some system FFmpeg builds lack a timed-text decoder. Use the render toolchain.
encoder=$(uv run --offline --no-project --with imageio-ffmpeg==0.6.0 python -c \
    "import imageio_ffmpeg; print(imageio_ffmpeg.get_ffmpeg_exe())")
timeout 30s "$encoder" -nostdin -v error -i "$out/ghost-nyan.mp4" \
    -map 0:s:0 -f srt "$out/radio.srt"
diff -u --strip-trailing-cr -B tools/preview/radio.srt "$out/radio.srt"
