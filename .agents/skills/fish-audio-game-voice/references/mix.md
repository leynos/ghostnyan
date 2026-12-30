# Align speech to a game or film

## In the campaign

Each `Sound::Voice` carries recording bytes, text, and reading time in 30 Hz
ticks. For an interleaved recording, divide the decoded sample count by the
channel count and sample rate. Round the duration in ticks **up** and allow
enough time to read the caption. Check the cue against any following message
because a new voice can replace the previous one.

Route voice independently of the subtitle and effects settings. Footsteps
should leave the caption intact. Advance it on simulation presentation ticks,
never on each redraw. Check speech enabled and disabled with each subtitle
setting, with no device, during pause, and while skipping an action. Test a
loss before extraction so the surviving squad does not claim universal success.

```sh
cargo test --locked --lib -- campaign_captions_cover_the_recording
cargo test --locked --lib -- campaign_dialogue
cargo test --locked --lib -- music_returns_to_the_first_sample_after_32_bars
```

These checks decode real clips and exercise routing. Listen in the running game
or inspect a captured audio stream to verify timing and intelligibility.

Keep the [campaign loop](../../../../docs/production/motion.md#loop-the-score)
separate from the film mix. Its gain stays fixed. Record a deployment with
voice and score, then a gap with score alone. Toggle **M** and check for
silence, unmute, pause and resume. Disable only music in **Options**. A cover
order should still produce a clear radio reply. Check the same line with voice
off and captions on. Using a null output tests device opening but provides no
samples to measure. Capture the actual device stream privately.

## In the 30 Hz films

Use `tools/preview/night/sound.py`, `timeline.py`, and `stock.py`. The first
trailer has its own timing and `mix.ffgraph`. Keep the clocks distinct.

1. Set the first included frame and first excluded frame. At 30 frames per
   second, frame 12 is 400 ms and 48 kHz contains 1,600 sample frames per
   picture. For a slow-motion replay, place an effect on the first showing of
   the event. Avoid double-playing a live acknowledgement underneath dialogue.
2. Inspect dry audio for leading silence and cut consonants. For trimmed
   effects reset timestamps after trimming. Keep the original file intact.
3. Reproduce the existing voice path when extending this edit. Its starting
   settings are a 94 Hz high-pass filter, compression at 2.6:1, and
   `loudnorm=I=-16:TP=-2:LRA=7` per line. These are project settings. Measure
   the actual result, especially for very short lines.
4. Resample to 48 kHz stereo. After loudness processing, regenerate timestamps
   with `asetpts=N/SR/TB` **before** the per-line `adelay`. The production edit
   once lost speech and its ducked music while effects continued to play. A
   valid file length failed to reveal the problem.
5. Sum the voice bus, pad to the cut, and split it into dialogue and control.
   Use the control signal for side-chain compression of the score. Sum the
   ducked bed, speech, and effects. Bound duration, apply the final limiter,
   and verify the fade leaves the last word audible.
6. Generate ordered, non-overlapping subtitles within the edit. For longer
   narration, the first caption must begin with its recording, the last caption
   must end with it, and the combined clauses must preserve every word. Recheck
   the evidence if a spoken number changes.

## Verify the master

For a viewer-free check with cached dependencies use
`uv run --offline tools/preview/test_dispatch.py Radio`. For the complete
checks use a prepared release viewer and the preview dependencies, from the
repository root. Set `film` to the encoded deliverable.

```sh
set -euo pipefail
uv run tools/preview/test_dispatch.py
uv run tools/preview/test_logic.py
ffprobe -v error -show_entries format=duration:stream=codec_name,sample_rate,channels,duration -of json "$film"
ffmpeg -hide_banner -nostdin -nostats -i "$film" -map 0:a:0 -af ebur128=peak=true -f null - 2>&1 |
  awk '/^[[:space:]]*(I:|LRA:|Peak:)[[:space:]]+-?[0-9]+([.][0-9]+)?[[:space:]]+(LUFS|LU|dBFS)$/ {
    print $1,$2,$3; seen++
  } END {if (seen < 3) exit 1}'
```

Inspect stream layout, durations, loudness, peaks, subtitle language, and first
and last syllables. Run the voice-only check in `test_dispatch.py`. It mutes
the bed and omits effects, then looks for more than 1,600 signed samples above
500 in absolute magnitude in **each** cue window. This guards against silence
in this mix. It cannot detect a wrong actor or inaudible word under music.
Listen to dry speech, the isolated bus, and the final encoded mix at a
consistent volume, especially across scene joins.

To check ducking separately, render with a non-zero score. In a scratch copy of
the mix, use `asplit` to export the bed before and after side-chain
compression, aligned to the same sample clock. Compare root mean square levels
over identical windows. In the reference edit the first twelve frames matched
before speech. During the line beginning “Helios”, the compressed bed was about
5.1 dB lower. Use the contrast with the silent control as evidence that speech
drives attenuation. Another mix may need different settings. Measure the score
alone to avoid confusing the added speech energy with less attenuation.
