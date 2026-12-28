# Launch Ghost Nyan and keep a record of cleared operations

Status: COMPLETE. Approved with the flash warning amendment. Branch `campaign`,
above `paired-balance` at 547d919. No separate roadmap item.

## Purpose

Run `cargo run` from the checkout. The player should see the illustrated title
from the world of *Still Here*, choose four accessibility settings, play *No
Hot Water* and return next session to replay it or start *Wash Day*. Complete
each of the 29 playable operations in order. Provide a way to pause, inspect
controls, return to the title, retry and move on without restarting the app.

## Context and orientation

At 547d919 `src/main.rs` prints a greeting. The 12,575 lines under
`examples/tenement` include a 343-line window and command dispatcher, the
379-line `play/mod.rs` controller, an audio adapter, a heads-up display (HUD)
and the actual three-storey game in `play/view`. The `play/venues` catalogue
contains the name, area and item. The example also drives films, the atlas and
self-play. The film evidence runner invokes the example test target directly.

The [landmarks plan](landmarks.md) allowed 15,000 code, 5,000 configuration and
3,000 documentation lines per milestone across a substantially larger art and
gameplay change. No repeated increases surfaced in that plan or in the vertical
stage and presentation plans. A small front end needs enough room for its save
failures, visual design and end-to-end tests.

## Conformance basis

Use the player's 28 December 2026 request, [design](../design-doc.md) sections
10 to 12 and the [campaign guide](../Ghost-Nyan-Campaign-Guide.md). At 547d919,
follow the decisions on [geometry](../adrs/adr-0001-operation-geometry.md) and
[district sections](../adrs/adr-0003-district-sections.md). Preserve the
[trial evidence](../adrs/adr-0004-paired-trials-and-bounded-histories.md). No
separate terms of reference apply. M1 covers launch, settings, unlocks and
replay. The game's current objective rules govern success. Use the existing
portraits, emblem, colours, lettering and printing effects in
`tools/preview/night/printwork.py`. Follow the ExecPlans and scratch skills.

## Constraints

One shared simulation, input path, window and renderer. Preserve the existing
tenement example commands and offline playback. Keep developer navigation,
seeds and self-play separate from player progress. Keep all 29 existing
expanded boards and their real objectives, including the two rescues in the
first. Exclude new tactical rules, mid-battle saves, cloud accounts, store
packaging and campaign story systems. Do not buy media or publish player data.
Keep files within 400 lines, build in `target/` and keep evidence under
`../ghostnyan.scratch/active/campaign/`. Begin after approval.

## Tolerances (exception triggers)

After staging, use `git diff --cached --numstat 547d919` and count additions
minus deletions per category. Allow 6,000 net code lines for the menus,
profile, window integration, accessibility and tests including contingency for
the game harness. Allow 1,500 net configuration lines for the manifest,
lockfile and declarative fixtures and 1,500 net documentation lines for guides,
index and architecture. Classify whole files by purpose, with scripts and tests
counted as code. Exclude ExecPlans and binary media from every count. Stop for
approval before exceeding a limit, adding an online service, changing combat or
abandoning data compatibility.

## Milestones and plateaus

M1 delivers one playable, tested change in a draft PR above #23. Start with
failing tests for a new player, victory, loss and invalid saves. Promote the
real game from development dependencies. Share its implementation with the
tooling, keeping a single set of gameplay tests. Check every active caller when
moving a test target. Introduce a small campaign controller with distinct
title, selection, briefing, settings, play, pause and outcome states. Keep
battle state alive across pause. Retain keyboard and mouse operation.

Wire voice and timed dialogue captions independently of effects and audio
hardware. Apply reduced motion in the menus and game. Make optional flashes
independent of movement and default them on. Show a static warning before any
animated image on every launch with flashes enabled. Offer an immediate opt-out
and identify the setting in Options. Skip this page when disabled. No input may
skip a locked mission. Only a terminal win on the current operation advances
the frontier. Previous wins remain replayable. The last victory must end the
sequence cleanly. Report save failures and retain playable session progress.
Document the launch, controls, storage and boundary decision. Review visual
captures and compare live play with the trailer. Check conformance against all
four requested settings, real outcomes and relaunch before publishing.

## Interfaces and dependencies

Use the package library for shared runtime code. Keep the normal binary and the
example as separate callers. The campaign owns the current screen and the
cleared prefix of a stable, ordered venue catalogue. Reuse `Game::city` with
seed zero, the battle result, `pixels`, `winit`, `rodio`, `ab_glyph`, `image`,
Serde and the existing tests. Keep presentation and disk access out of the
battle. Use a directory lookup supplied at launch and a small storage adapter
that accepts an opened directory. Use caret requirements for `dirs` 7,
`cap-std` and `cap-tempfile` 4.0.3 or equivalent `cap-directories` 4.0.3 for
application directories. Use existing locked versions when promoting other
dependencies.

Keep the DBSP circuits on Unix. Isolate event evaluation and capability
matching so the same rules work with an ordered set on Windows. Check both
implementations against each other and against the pre-change pilot.

Store a bounded versioned record under the per-user local data directory and
put preferences under the platform config directory. Use XDG on Linux, the
corresponding known folders on Windows and Application Support on macOS. Write
by replacing a sibling temporary file. Handle missing files separately from
invalid, future and inaccessible data. Avoid overwriting unreadable data.

## Verification plan

- Every prefix from zero to 29 allows exactly the completed missions and the
  next one. Parameterize boundaries and generate mixed success, failure and
  replay sequences. Check that losses, locked starts, repeated victories and
  trying to skip from 1 to 3 never award progress. Check an actual successful
  mission 1 through the player interface, a timeout, and all maps through the
  real simulation. Distinguish a win from a still-running animation.
- The disk contract assumes the OS supplies an application directory and
  supports same-directory replacement. Test real file round trips, second
  launch, truncated, oversized, unsupported and unwritable records, including a
  failed replacement leaving the previous save intact. Inject directories in
  unit tests. Exercise isolated XDG roots on Linux through a subprocess. Record
  any native Windows and macOS validation gaps.
- Headless frames and real window input must agree. Inspect menu focus,
  hover, text fit, mission objectives, exits, end screens and paused play. Test
  voice without captions and captions without voice or a device, reduced
  movement, suppressed flashes and ordinary effects. Compare actual rendered
  differences and cue routing, and verify unchanged tactical outcomes.
- Use the existing behaviour-driven test harness for player-visible
  progression. In `examples/tenement/play/campaign.feature` specify M1 as
  follows. Keep scenarios synchronized with implementation.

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

These are finite state and real integration checks. No new formal proof or
external service is needed. Hardware-specific audio and display behaviour
remain subject to tests on available hosts.

## Concrete steps and acceptance

Use the repository root. Record the baseline. First run the new focused tests
with `cargo test --lib campaign`, expecting missing behaviour. Run them again
after implementation and after refactoring. Use `cargo run --locked` and
`cargo run --release --locked --example tenement -- replay-check` to confirm
the title and the existing extraction check. In a separate test directory under
scratch, win once, close the game, reopen it and play both choices. Capture the
real game with a virtual display where required. Save logs for each gate in
scratch. Run these in sequence.

```sh
make check-fmt
make lint
make test
make test-ui
make test-workflow-contracts
make typecheck
make markdownlint
make nixie
cargo test --locked --lib
cargo test --locked --example tenement
CAMPAIGN_EVIDENCE="$out" make test-campaign-window
```

Set `out` to the task's existing scratch path. The
[window test](../developers-guide.md#test-the-campaign-window-on-linux) needs
Xvfb, ImageMagick, xdotool, xauth, jq, GNU coreutils and a graphics driver. The
example is now a thin caller. Expect the library to run gameplay tests and the
example to compile with zero tests.

Run the
[evaluator comparison](../developers-guide.md#check-the-platform-evaluators).
Build the Windows target with MinGW and run the resulting test binary, pilot
and replay check on an available Windows host.

Rerun affected film and art checks. Inspect the complete staged diff and
confirm a clean build, all tests and no unreviewed changes. Commit and push the
milestone, then check hosted results. The inherited dependency audit is tracked
by #16 and the Whitaker exception by #9.

## Risks

A developer shortcut could award a win. Keep campaign input separate and
exercise escape paths. A transient write error could erase history. Use bounded
reads, preserve unsupported records and test interrupted writes. Rendering the
entire map at menu time could stall keyboard feedback. Measure the actual
development binary and cache static art as needed.

## Idempotence and recovery

Repeat validation using fresh scratch directories. Leave existing player files
alone. Keep the current on-disk version readable if writes fail. Roll back code
with a Git revert if required. Keep recovery artefacts in scratch.

## Progress

- [x] 2026-12-28 09:26 UTC. Survey the binary, window, catalogue, controller,
  platform directories, film materials and previous trial results.
- [x] 2026-12-28 09:30 UTC. The player requested M1 with flash effects on
  by default and an interstitial warning at launch.
- [x] 2026-12-28 10:09 UTC. Added profile and menu tests before their types
  existed, passed the focused cases and played all 29 districts through the
  window with normal keyboard and mouse events.
- [x] 2026-12-28 10:17 UTC. Captured the title, briefing and replay screens.
  Checked all 29 again after adding the story leads.
- [x] 2026-12-28 10:24 UTC. Verified the native window on defeat, retry and
  recovery from bad profile data. Reproduced the 783-row pilot.
- [x] 2026-12-28 10:31 UTC. The reproducible Linux window check won the
  first two operations across a relaunch on two graphics driver selections.
- [x] 2026-12-28 10:38 UTC. Played the release build outside the checkout.
  Reopened the save at mission ten and completed all remaining missions.
- [x] 2026-12-28 10:47 UTC. Built the Windows binary, ran native tests and
  compared all 783 pilot records to the original default Linux build.
- [x] 2026-12-28 10:51 UTC. Reviewed M1, checked the included assets against
  the Git index and passed all local gates. Publish as a draft above #23 and
  record the hosted results on the pull request.

## Surprises & discoveries

The application is a template greeting, while the example already owns
navigation between all 29 stages. Unrestricted navigation needs to stay in the
developer viewer.

Moving tests into the library exposed example-only tests that the lint job had
never compiled. Preserve their assertions and convert fallible setup to
explicit test failures. The library now runs these checks in the ordinary test
lane. Update the film's exact-name test invocation at the same time.

The shot sheets contain painted muzzle flashes. Hiding the tracer alone leaves
this burst visible. Replace the firing pose with steady art and a small recoil
when flashes are off. A negative test caught a mirrored glint that escaped the
ambient switch. A second one caught a dropped voice line on skipping a guard
pose.

A mapped window can precede the first painted frame. Driving a key immediately
after mapping lost the opening choice on one backend. Use the campaign's gold
ink on the expected page to synchronize the virtual display. The test then
reads the saved choices and verifies the clearance count after each victory.

DBSP 0.98 imports Unix metadata unconditionally from its directory lock. Moving
the launcher to a library exposed this constraint on Windows. Select only the
two evaluation operations per platform. The same defender logic and battle
outcomes must hold across builds.

## Decision log

Use a single local profile. A contiguous cleared prefix makes unlocking gaps
unrepresentable and leaves room to append more operations. Keep preferences
separate so a broken options file cannot hide campaign progress.

[ADR 0006](../adrs/adr-0006-portable-action-evaluation.md) keeps incremental
inference on Unix and uses the direct join on Windows. The generated-history
tests compare the evaluators in the default Unix build. Use the same table of
orders and seeds to check their observable behaviour.

## Outcomes & retrospective

The [player guide](../users-guide.md#play-the-campaign) describes the new
entrypoint and [ADR 0005](../adrs/adr-0005-local-campaign-progress.md) records
the storage contract. The first page is always still when flashes are on.
Disabling them there persists across relaunches. An older window cannot replace
a higher clearance count with a lower one.

On Linux, replayed Rush inputs as window clicks across the campaign and checked
the file after every extraction. The final report and mission selector showed
29 clearances. Verified the restart and replay path independently. The three
live-patrol policies each won all 29 seed-zero trials. This proves the maps can
be completed under current rules. It does not measure human difficulty.

With warm builds, the six one-tick developer runs of `city-check` for stages 1,
19 and 29 took 0.75–0.83 seconds before optimizing the PNG decoder and
0.60–0.63 seconds after. Removing the unused compact board alone showed no
clear time saving. Compared the native frame output byte for byte. Release
self-play retained all 783 rows. The tenement recording still verifies 25
decisions across 2,634 frames. The eight production test suites passed 71 tests.

The Linux window tests used a virtual display and an isolated audio device. In
a separate capture of the audio output, switching voice off silenced the
opening line. The subtitles stayed visible and the selection effect played in
both runs. The Windows GNU build ran the tests, extraction replay and pilot on
the Windows host. The Windows desktop, physical speakers and macOS were outside
the available test setup.

The default build passed 356 tests, including two generated comparisons of the
evaluators. The Windows test executable passed 354. The 783 pilot rows,
including their trace hashes, matched the original Linux results byte for byte
on Windows and on Linux with both selections. The film harness ran its five
named tests. The compile-time UI lane has no targets. The existing Whitaker
exception remains in place.

## Revision note

- 28 December 2026. Drafted the launch and campaign milestone.
- 28 December 2026. Apply the requested warning to M1 before the title.
- 28 December 2026. Record the Linux window test and self-play evidence.
- 28 December 2026. Add the evaluator comparison and Windows validation.
- 28 December 2026. Record the completed M1 checks and compatibility results.
