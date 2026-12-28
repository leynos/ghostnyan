# Prepare a clean MP3 without changing the take

A provider recording can carry private task information in container tags. Do
not paste unrestricted probe output into a prompt or public log. Keep the
original private. Generate a new file in the task directory and strip global
and stream metadata before distributing audio, including embedded game files.

## Check decoded audio as well as tags

The following Bash example targets the project's single-stream mono MP3
recordings. Use a fresh output name each time. A stream copy avoids an extra
lossy encode. With three original recordings, letting FFmpeg insert a Xing
header changed the start time by about 12 ms and changed the decoded audio.
Disabling that header preserved timing and decoded samples for these inputs.
Other MP3 files may need an existing gapless header. Test the specific source.

```sh
set -euo pipefail
: "${out:?set out to a fresh task directory}"
take=examples/tenement/play/sounds/guard.mp3
clean="$out/guard-clean.mp3"
ffmpeg -v error -nostdin -n -i "$take" -map 0:a:0 -c:a copy \
  -map_metadata -1 -map_metadata:s:a -1 -id3v2_version 0 -write_xing 0 "$clean"
ffprobe -v error -show_entries format_tags:stream_tags -of json "$clean" |
  jq -e '[.format.tags, .streams[].tags] | map(length) | add == 0' > /dev/null
for label in source clean
do
  file="$take"
  if [ "$label" = clean ]; then file="$clean"; fi
  ffprobe -v error -show_entries format=duration:stream=codec_name,sample_rate,channels,start_time \
    -of json "$file" > "$out/$label-timing.json"
  ffmpeg -v error -nostdin -i "$file" -map 0:a:0 -c:a pcm_s16le \
    -f hash -hash sha256 - > "$out/$label-pcm.sha256"
done
cmp "$out/source-timing.json" "$out/clean-timing.json"
cmp "$out/source-pcm.sha256" "$out/clean-pcm.sha256"
```

A failed check blocks use of that copy. Inspect the selected stream, codec
delay, leading silence, final syllable, and sample count. Keep the approved
source and avoid overwriting it during diagnosis. An identical PCM digest
checks the same decoded audio in this pipeline. It cannot establish the
recording's provenance or release rights.

For a multi-stream film, preserve the intended picture, audio, and subtitle
tracks. Use explicit maps, strip unreviewed metadata, and reapply only required
public fields such as the subtitle language. A single-stream MP3 command would
discard picture and captions. Verify track count, duration, outcome of the tag
check, and the first and last cues after encoding.
