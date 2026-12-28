# Keep Deploy responsive while the audio device opens

Approved on 28 December 2026. This is the audio follow-up to the
[WSLg investigation](../debugging/debugging-plan-2026-12-28-deployment.md).

## Outcome and orientation

Click **Start Campaign** and **Deploy** in `cargo run`. The squad should appear
and accept input even if a sound service never answers. With a working sound
server, the first radio line, original score and movement cues should play. On
the affected Windows Subsystem for Linux desktop (WSLg), an X11 window survived
the deployment but the first map took about 20 seconds to appear. The audio
indicator then read **OFF**. The default PipeWire service listed no output,
while WSLg provided a separate PulseAudio socket.

At e774ce8, `examples/tenement/play/radio.rs` calls `Audio::open` from
`Game::deploy`. In `play/audio.rs`, Rodio opens the device synchronously. This
holds the window thread until the device responds. The same sound adapter is
used by the workshop. The outcome must apply to both callers.

## Conformance basis

This is the freeze reported against the 28 December preview. The
[campaign](campaign.md) and [fieldwork](fieldwork.md) contracts require a
silent flash warning, independent subtitles, optional music and persistent
unlocks. Preserve [local progress](../adrs/adr-0005-local-campaign-progress.md)
and the simulation in [the design](../design-doc.md). No separate roadmap item
or terms of reference apply. Use the scratch, Rust Router, Rust unit testing
and ExecPlans skills.

## Constraints

Keep display selection in the preceding change. No asset, settings file,
campaign, simulation, system package or desktop configuration changes. Do not
disable the user's music to pass a test. Do not redirect audio for other
processes. Use only private test sessions unless the owner approves a specific
additional live test. Leave the released tag and binaries unchanged. Use the
normal worktree target and keep evidence under
`../ghostnyan.scratch/evidence/deploy-crash/` while its manifest is current.

## Tolerances (exception triggers)

Keep each source file under 400 lines. Allow 900 net code and test lines, 300
net documentation lines excluding this plan and 1,500 net manifest and lockfile
lines, measured with `git diff --cached --numstat` by file purpose. Limit
direct dependency changes to Rodio and its audio backend CPAL. Stop for
approval if a system daemon, unsafe Rust, new runtime prerequisites, unbounded
queues, or a different save format would be needed.

## M1. Sound and deployment

First reproduce a slow or absent output independently of the original crash.
Write a failing test that holds device setup behind a gate. Require an
interactive map before releasing the gate. A renderer waiting for audio must
fail. Introduce a single bounded device owner. Keep device opening and shutdown
away from the event loop, isolate device errors, and respect pause, mute,
cancellation, replacement and the separate voice, door, effect and music
channels. Expire stale transient sounds. Repeated deployments must not multiply
blocked attempts. Leave headless simulations silent.

Prefer CPAL's native PulseAudio support on Linux where available, using a
compatible Rodio release. Test the private sound route and a missing device.
Keep the existing platform defaults outside Linux. Update the player and
developer guidance with the observed behaviour and dependencies. The working
X11 fix is the rollback point. If a sound backend fails validation, retain the
independent display fix and report the failing configuration.

## Verification plan

The evidence must distinguish a process that merely exists from a map that
responds. Use a private X virtual framebuffer and a temporary player profile.
Record the time between clicking Deploy and the first tactical header, then
change operative and pause. Exercise a stalled device, a failed device and a
functioning one. A private audio capture should contain non-silent samples for
each enabled channel. Check the opening line, independent captions, exact score
loop, pause and resume, a mission change and exit. Use bounded waits and
deterministic synchronization for tests, with wall times reported separately.
The device may never finish. Verify that the UI remains usable and a dropped
session cannot emit delayed sound. A thread inside an operating system call
cannot necessarily be cancelled. Keep at most one such attempt outstanding. Do
not block the window on joining it.

Use named cases and the two existing journeys in
`examples/tenement/play/campaign.feature` for finite behaviours.

```gherkin
Feature: Campaign progress
  Scenario: Return after extraction
    Given a new campaign
    When the squad wins No Hot Water and the game reopens
    Then No Hot Water can be replayed and Wash Day is available

  Scenario: A defeat leaves the next operation locked
    Given a new campaign
    When the squad runs out of time in No Hot Water
    Then only No Hot Water is available
```

The journeys cover persistence. A held device and real playback are separate
adapter tests. The model assumes the audio library honours its public mixer and
playback interfaces. A private sound monitor checks that assumption, within the
limits of a virtual device. No game proof obligation changes.

Run the following commands from the repository root. All should succeed.
Compare the Windows build and replay with the existing MinGW toolchain when
available. The UI lane can report that there are no compile-time cases.

```sh
out=../ghostnyan.scratch/evidence/deploy-crash
cargo test --locked --lib play::audio
cargo test --locked --lib play::campaign
make check-fmt
make lint
make test
make test-ui
make test-workflow-contracts
make typecheck
make markdownlint
make nixie
cargo test --locked --no-default-features --lib
CAMPAIGN_EVIDENCE="$out" make test-campaign-window
cargo run --release --locked --example tenement -- replay-check
git diff --cached --check
```

## Risks

A new decoder can alter sample counts. Keep the existing gapless trimming and
audibility checks. Keep PulseAudio tests off the owner's speakers. Failure in
the audio thread must not poison an order, leak sounds between missions or
change the selected voice and music settings.

## Progress

- [x] 2026-12-28 18:18 UTC. Observed a separate delay and silent output
  during a stable X11 session.
- [x] 2026-12-28 18:22 UTC. A private PipeWire server without an output
  held the window thread for the whole 75-second test. The ALSA null device
  took 0.196 seconds to reach the first tactical frame.
- [x] 2026-12-28 18:24 UTC. The owner approved M1 and one final WSLg test
  with audio after the private checks.
- [x] 2026-12-28 18:32 UTC. A named pipe held the real ALSA configuration
  until the map responded. The display-only build failed at Deploy.
- [x] 2026-12-28 18:37 UTC. The new worker let both operations finish. A
  second trace showed device setup waiting while the window drew the map.
- [x] 2026-12-28 18:44 UTC. The focused audio and campaign tests passed.
  A private PulseAudio monitor captured the enabled channels and silence during
  mute, pause and the return to the title.
- [x] 2026-12-28 18:46 UTC. The owner-authorized WSLg game reached the
  tactical map in 0.173 seconds. It changed operative and storey, toggled mute,
  stayed open for 90 seconds and returned to the title. The game exited
  normally. Weston recorded no new failure.
- [x] 2026-12-28 18:51 UTC. M1 passed the local gates, 467 default tests,
  465 tests without default features, both window operations and the Linux and
  Windows x86-64 replay checks.
- [x] 2026-12-28 18:51 UTC. Restarted the mission six times with both
  audio backends stalled. The campaign made one connection to the private
  server and exited normally while the device was still unavailable.

## Surprises & discoveries

The private null audio device used in earlier window tests hid the wait on the
affected desktop. The first private PulseAudio fixture also exposed a
configuration difference. The server and client expected their user
configuration under different directories. Giving the entire fixture one
private home and its usual `.config` directory let the native client connect.

Rodio's mixer can return no sample on an idle channel. The software test must
keep advancing both stereo channels so the next source starts at a frame
boundary. The first 125 ms of the score fade are also too quiet for the
audibility threshold. Test half a second, covering the 400 ms fade.

The private PulseAudio server accepted a connection without replying. CPAL left
a helper waiting for that reply while the game worker tried ALSA. Holding the
ALSA configuration open let us observe both threads. Their identifiers stayed
the same across all six restarts. Counting threads by name alone would have
mistaken the helper for a second attempt.

## Decision log

Separate the window fix from device startup so either can be reviewed alone. The
[output adapter](../../examples/tenement/play/audio/output.rs) owns one native
stream per window. A worker publishes the mixer once. The last client
disconnects a zero-capacity channel to release the stream. This lets the window
exit while the system is still opening a device. No retry starts until a new
application launch.

The [session](../../examples/tenement/play/audio/mod.rs) can defer the score
and one replaceable radio line. Expire speech at 300 ms. Drop movement and door
contacts if they miss their frame. The ribbon distinguishes a pending open from
silence. Keep the existing loop length and compare recordings as signed 16-bit
samples after the decoder change.

## Outcomes & retrospective

The same private display reached the map in 0.204 seconds with no PipeWire
output, 0.214 seconds with a failed device and 0.214 seconds with a null
device. These individual timings describe one run. The durable window
regression checks the order of events instead. It withholds the device until a
player can use the turn controls. A bounded write then proves there was a
reader.

The isolated monitor captured 48 kHz stereo. At the first tenement door, select
operative four, zoom in and move from `(4, 5, 0)` to `(8, 5, 0)`. The recording
contained both door cues, both foot contacts and the selection. Compare a short
part of each source against the captured samples at every possible start within
that move. All five normalized correlations exceeded 0.98. The initial and
restarted radio calls, covering-fire reply and music also matched their
sources. Repeating the capture at the desktop rate of 44.1 kHz gave normalized
correlations above 0.98 for all nine comparisons. The loop still returns to its
first sample after 4,388,571 stereo frames.

The live test used the same debug executable as its private rehearsal. WSLg
reported one active, unmuted 44.1 kHz stereo stream for the game. Only the
private test captured samples. The desktop check measured from the Deploy key
to the first gold pixels of the tactical header. The dzn warning still
appeared. No display or sound settings on the host were changed.
