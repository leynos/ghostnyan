# Plan a consistent voice session

## Find the actual edit

- The original six-location film uses eight short, calm calls in one voice.
  Check `tools/preview/radio.srt`, `render.sh`, `mix.ffgraph`, and the numbered
  `media/line*.mp3` files together. The line order is also the mixer order.
- *Still Here* uses nine field takes in `tools/preview/media/voices/` plus
  `media/line7.mp3` for the original sign-off. Use `night/sound.py::cast` under
  `tools/preview/` to find each cue, caption, and file.
- *The Missing Shot* uses fifteen recordings with shorter clause captions
  in `tools/preview/night/timeline.py`. A changed balance result can make an
  existing line untrue. Reproduce the evidence before replacing the narration.
- The campaign maps cue names in `examples/tenement/play/audio/mod.rs` and
  gates them in `radio.rs`. Reuse a supported line for the same event where
  possible. Verify whose observation triggers it and whether it can interrupt
  another line.

The checked-in clips and timelines establish delivery and timing. They do not
establish a provider model version, voice identifier, or exact historical
request. Recover an authorized casting record if available. Treat any new
casting as a candidate and compare it with an approved dry take.

## Keep a small cue sheet

Give each cue a stable ID, speaker, intended event, earliest and latest frame,
clean caption, synthesis text, language, pronunciation choices, voice alias,
model and settings, source take, and approval status. Keep private identifiers
in a separate local manifest. This local example expresses a proposed pickup
line, with an explicit 30 Hz window.

```json
{
  "cue": "registry-pickup",
  "speaker": "field-lead",
  "start": 180,
  "end": 270,
  "fps": 30,
  "caption": "Registry secure. Take the east stairs.",
  "spoken": "Registry secure. Take the east stairs.",
  "language": "en"
}
```

Read it aloud in the allotted three seconds, leaving an audible breath before
the next cue. If it crowds the landing sound, shorten the wording or move its
start before speeding the performance. Record alternate reads separately.

## Cast and direct

Use a voice approved for this production. Lock the voice, explicit speech
model, language, speed, and normalization while comparing scripts. Audition one
quiet acknowledgement, a proper name, and an urgent command. Compare the first
and last take together with comparable loudness. A change in microphone
character, energy, or accent is easiest to hear across a cut.

Write an intention before adding controls. For the field lead try calm, close,
and economical speech with one stressed action. For narration use one claim at
a time with a pause over the evidence. Place a supported direction before the
affected words and listen for the model speaking the direction. Add radio
filtering in the mix, preserving a clean source.

## Control pronunciation and length

Maintain a line-specific pronunciation list. Trial “D B S P” against “DBSP”,
“State Right” against “Stateright”, and a spoken expansion of “20 AP”. Confirm
“Ghost Nyan”, “Helios”, and character names against an approved reading. Use
the accepted forms in synthesis text while retaining official spellings in
captions. Compare a complete phrase so surrounding stress and number
normalization are audible.

For a model supporting it, consult
[Fish Audio voice direction](https://docs.fish.audio/features/text-to-speech/drama-3.md)
for phonemes and stresses. A CLI pronunciation dictionary has its own
[versioned procedure](https://docs.fish.audio/cli/tts.md). Check interface
support before using tags. An alias or spelled-out phrase often suffices. Keep
markup out of subtitles.

Use one request per independently timed radio cue. Split long narration at
sentence or paragraph boundaries, preserving a full thought and its breath.
Group clauses that need a continuous performance and subdivide the caption
timings afterwards. Compare the seam aloud. Do not split inside a name, paired
direction, speaker turn, or pronunciation tag. Keep the same voice and delivery
settings for adjacent chunks. Provider-internal streaming chunks do not define
editorial cuts.
