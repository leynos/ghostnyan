---
name: fish-audio-game-voice
description: >-
  Direct and integrate Fish Audio speech for tactical game radio, trailers,
  or narrated gameplay. Use for consistent casting, pronunciation, cue
  timing, safe generation recovery, subtitles, and mix verification.
---

# Fish Audio game voice

Begin with the approved action or cut. Decide what the speaker knows, what the
listener must understand, and the last frame before another line or important
sound. A victory line claiming everyone survived is wrong if one operative
fell. Bind the cue to the observed outcome.

## Choose the job

1. **Reuse an approved take.** Inspect `examples/tenement/play/sounds/`,
   `tools/preview/media/`, and `tools/preview/media/voices/`. Rebuilding an
   existing game or film uses local recordings and requires no live service.
2. **Write or direct a take.** Read
   [casting and timing](references/direction.md) for line length, continuity,
   pronunciation, and splitting narration into replaceable clips. Keep the
   spoken input separate from the display text.
3. **Generate or resume.** Check authorization and the current connector.
   Read [the Fish Audio procedure](references/session.md) before any billable
   call. Match pending jobs or history first. An interrupted response can
   already represent a charged recording.
4. **Integrate and listen.** Follow [mix and playback](references/mix.md)
   to test the dry voice, processed speech alone, and the encoded result with
   music and effects. Check subtitles with voice disabled. Follow
   [the export check](references/export.md) before distributing any files.

## Inspect an existing line

Use Bash from the repository root. Allow only selected measurements into shared
logs. FFmpeg can print provider tags even with `-hide_banner`.

```sh
set -euo pipefail
take=examples/tenement/play/sounds/guard.mp3
ffprobe -v error -show_entries format=duration:stream=codec_name,sample_rate,channels -of json "$take"
ffmpeg -hide_banner -nostats -nostdin -i "$take" -af 'silencedetect=n=-40dB:d=0.08,volumedetect' -f null - 2>&1 |
  awk '$1 ~ /^\[(Parsed_volumedetect_[0-9]+|silencedetect)$/ && $5 ~ /^-?[0-9]+([.][0-9]+)?$/ {
    if ($4 ~ /^(mean_volume|max_volume|silence_start|silence_end):$/) print $4, $5
    if ($4 == "max_volume:") seen=1
  } END {if (!seen) exit 1}'
```

The bundled cue is about 1.20 seconds of 44.1 kHz mono speech, including its
tail. The campaign gives the caption 58 ticks at 30 Hz. Use decoded samples and
a listening pass to choose bounds for a replacement. A waveform can confirm
energy but cannot judge a misread name.

Deliver the selected local audio, transcript, cue timing, reproducible offline
mix or game binding, and known limitations. Keep provider receipts and
credentials private. Treat public sharing and voice creation as separate
actions requiring their own authorization.
