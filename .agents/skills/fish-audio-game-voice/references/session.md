# Select the interface and reconcile paid takes

Inspect the actual session's available tools. The Fish Audio connector, the
HTTP speech endpoint, and Story Studio expose different fields and recovery
paths. Keep the user's selected route. The checked-in preview scripts consume
approved audio files and do not submit generation requests.

## Connected Fish Audio tool

Use the current tool schema for field names, supported models, byte limits, and
pricing. The connector reviewed for this workflow exposes these steps.

1. Check the connected team and allowance with `get_credit_balance`. Confirm
   the authorized voice through `get_voice` or audition suitable library
   candidates with `search_voices`. Avoid creating a clone or changing another
   project's casting to source a routine line.
2. Build one request per cue. Pin `voice_id`, `model`, `language`, and any
   intentional speed or normalization choice. For short calls an explicit
   language avoids unreliable detection. Consider `s3-pro` for clarity or
   `drama-3` for directed dialogue when the connector offers them. Match a
   previously approved model before comparing alternatives.
3. Request a quote through `text_to_speech` with `dry_run` set to true when
   supported. Include the exact tags and voices. Cost can depend on UTF-8
   bytes, voice, and plan. A quote is separate from authorization to generate.
   Run a single approved pilot and compare actual usage before a batch.
4. Record the request identity and submission time locally before generation.
   For `running` persist `task_id` and use `get_speech` after the indicated
   `poll_after_seconds`. Bound the total wait. Resume the same task later if
   needed. For a successful response, save and decode the returned audio.
5. If the submission loses its acknowledgement, check `list_speech_history`
   for the same team, time, and text. Short previews alone can be ambiguous. If
   history returns zero or multiple plausible matches, leave the request
   unresolved and do not resubmit. Check the team, original time window,
   provider receipts, and any later history update before another charge. A
   terminal failure, a missing download, and an unknown submission each need a
   different response. Re-download a successful take if needed. Do not
   resynthesize it merely because a local file is incomplete.

Story Studio is an optional editing route for a longer production. Inspect
`studio_help` before Studio calls in a session. Keep the project, speaker,
block, and selected take associated. Adopting a take or creating a shared link
changes remote state and is outside routine local mixing.

## Authorized HTTP or SDK workflow

Check the
[speech endpoint](https://docs.fish.audio/api-reference/endpoint/openapi-v1/text-to-speech.md).
Direct `POST /v1/tts` selects the model via the `model` header, with
`reference_id` and `text` in the body. Its direct response can be binary audio.
Connector fields such as `voice_id`, `task_id`, and `dry_run` are not a
portable HTTP request. Avoid relying on either interface's model default. The
provider documents fallback for unknown model names, so validate the chosen
name before sending. Keep authorization inside the client and omit request
headers and download URLs from shared output.

For scripting, separate a local script manifest from a generation adapter.
Compute a stable key from cue ID, synthesis text, voice reference, model,
settings, language, and desired format. Version retakes. Use the following
state transitions as a design pattern, adapting to the interface.

```plaintext
accepted local audio and matching key  → reuse after decoding and checksum
known task in progress                → poll the saved task
submitted with unknown outcome        → reconcile provider history
completed task with damaged download  → recover the existing audio
new authorized cue                    → submit once and persist the receipt
```

Use bounded timeouts and file sizes. Decode to the end and check the selected
stream, duration, speech content, and file identity before promoting an output.
A successful HTTP status alone cannot establish an intact recording. Save the
chosen dry file and checksum. A reproducible edit depends on these local takes,
even when synthesizing the same words twice sounds different.
