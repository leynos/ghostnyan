# Keep the targeting diamond under the mouse during play

Approved on 29 December 2026. Work started above `cast-motion` at `6b72697`. No
numbered roadmap item. This addresses the 29 December Linux playtest and the
requested adjustment to Longshore Lou.

## Purpose and observable outcome

In No Hot Water, sweep from the hydrant towards the open paving across the
street. The white centre should identify the square the player would click on
the first rendered sample using that input. The rim should glide a short way as
in the original trailer without crossing the courtyard behind the pointer.
Recover time for the window to show fresh frames during ordinary movement.

## Context and orientation

The downloaded Linux preview at 218977f and its predecessor at 623780c already
use the same Linux inference path. On an isolated X display at 1440 by 980 the
preview can reach 30 frames per second while taking 824 to 851 ms to move the
white centre 448 pixels on screen. The earlier executable takes a similar time.
An initial slower sample took over a second. Check both frame time and the
number of presentations to arrival. WSLg routes the real window through
XWayland. A virtual display cannot reproduce final desktop latency.

In `src/window/mod.rs` winit delivers a stream of coordinates and redraw
requests. The game clock schedules 33 ms steps. Under `examples/tenement/play`
the campaign forwards live motion through `campaign/input.rs` and `picking.rs`.
The battle computes prices. The drawing code in `hud/signals.rs` approaches the
target by 28 world pixels per tick, even after a long move. The cursor and dot
in `hud/ground.rs` both use that old position. Clicking uses the real position.
The scene in `examples/tenement/scene/window.rs` feeds a scaled district into
`hud/scale.rs`. The game then draws text at native resolution. The command line
film and the game share draw and playback code.

Consult the repository scratch, Rust router, Leta and ExecPlans skills. The
earlier operative-menu plan allowed 4,500 net code lines for orders, devices
and the window. The much narrower deployment-audio fix allowed 900. Neither
records repeated increases. This task reuses both paths, existing motion tests,
the campaign window driver and the current stack. Reuse the supplied plates and
motion workshop for Lou. No new simulation features or options.

## Conformance basis

Use `docs/design-doc.md` section 12 for accurate free inspection and
`docs/users-guide.md` for motion, floor and mouse contracts. Preserve
`docs/adrs/adr-0012-field-motion.md` for observed actors and replay,
`docs/adrs/adr-0010-evaluator-selection.md` for Linux and Windows parity and
the X11 choice in `docs/debugging/debugging-plan-2026-12-28-deployment.md`.
Update the live interface and drawing notes in `docs/developers-guide.md`. No
separate terms of reference or technical design governs this repair.

## Constraints

Preserve the action clock, art, occlusion order, order price and confirmation,
keyboard controls, drag, menus, floor changes, saves and audio. No global
driver change or WSL restart. Keep any window and input automation on an
isolated display with temporary storage. Keep ordinary builds in target and
evidence in the expiring hover-latency scratch directory. Run failing tests
before changing behaviour. No public API, new dependency or change to inference
rules. Refresh all four `preview-20261228` downloads with the cast and repair.
The player chose a 1.5× Lou carrying a smaller freight box. Keep the full
container and berth study in
[issue 36](https://github.com/leynos/ghostnyan/issues/36).

## Tolerances and risks

Allow one draft pull request above #35. Count additions minus deletions with
`git diff --cached --numstat 6b72697`. Exclude ExecPlans only and count each
other file once. Allow 2,400 net code lines for production, tests, executable
scripts and behaviour cases, including 600 for a measured drawing bottleneck.
Allow 100 net configuration lines for declarative fixtures and 500 net prose
lines for the controls, design and measurements including a third for
verification detail. No source module over 400 lines. Stop before exceeding a
limit, changing rules or visibility, altering the renderer backend, adding a
dependency, or risking the user's desktop. The release uses the existing four
native builds with the current recovery procedure.

Motion queues can delay a click or select the wrong cell. Treat press, release,
focus loss, keyboard and resize as ordering boundaries. Unobserved movement and
paused animation must stay hidden. Avoid storing a second interpretation of
geometry or stale copies of a changed floor. Measure cold start separately from
warmed painting and record frame variability.

## Plan of work and milestones

M1 covers the whole change. Reproduce with the two saved Linux executables and
the current branch. Add a failing test for a long sweep, immediate reversal and
a second input at one clock value. Keep the current destination, dot and price
in agreement even when no new tick has elapsed. Let the decorative rim slide
locally with a bounded remaining distance. Preserve reduced motion. Measure
input, drawing and presentation separately. Remove measured redundant work from
the expensive paths, including repeated sampling of the same presentation state
where safe. Coalesce obsolete motion only if useful, with a flush before
commands. Keep playback and sound advancing once per tick. Validate this
checkpoint separately, including identical self-play traces. Then re-register
Lou from the original plate. Keep the book footprint validation separate from
the occupied cells in Household Effects. Measure the lift, contact patches and
load against the projected grid. Show the same relative scale in the guide,
including the person and supports. Check the geometry, sight and ability to
complete all operations again. Extend tests, document observed trade-offs and
run all gates. Push the milestone and verify CI on its exact head. Leave the
stack unmerged.

## Verification plan

A sample consists of a view, a latest pointer, optional confirmed tile, motion
preference and tick. The battle owns all derived orders. Test the dot and cost
against an independently chosen tile before and after a reversal, a repeated
tick, leaving the map and switching floor. Cover a click during travel, a menu,
a drag and reduced motion. Prove convergence by bounding the remaining
displacement after any update and checking both axes and directions in
executable tests. More redraws within a tick cannot advance an actor or emit an
extra cue. Use identical command tapes as the oracle for unchanged play.
Compare any optimized drawing with the original on representative inputs. No
theorem prover is warranted for a visual timing contract. Assume the host
timestamps and private display damage events describe ordered presents. They
cannot establish physical monitor latency.

Use the Bevy harness in `examples/tenement/play` with these cases in
`examples/tenement/play/pointer.feature`.

```gherkin
Feature: Inspect the square that will receive the order
  Scenario: Move the pointer across the street
    Given a live street with two distant walkable squares
    When the pointer sweeps between them before the next tick
    Then the marker and price refer to the last square without spending AP

  Scenario: Leave the map during a sweep
    Given a live street with two distant walkable squares
    When the pointer leaves the map after a sweep
    Then the target marker and actionable preview are absent
```

## Concrete steps and acceptance

From the checkout, run
`cargo build --locked --release --bin ghostnyan --example tenement`. In a
disposable Xvfb session start the campaign, deploy, wait for the map, then send
pointer events between (342,566) and (790,566) at 1440 by 980. Also use the
adjacent (379,585). Measure from dispatch to the white centre, verifying that
it was absent first. Count presentations and report medians and tails for
stationary and 125 and 500 Hz sweeps. Use repeated paired runs. Aim for a
median of at most two presentations to the correct centre and a reduction of at
least 75 percent in median long sweep latency. Confirm improved warm frame cost
under movement without degrading steady play, and disclose any remaining
platform bottleneck.

Run `cargo test --lib pointer` before and after the fix. Verify the intended
red failure, then all green. Run the existing campaign test with
`CAMPAIGN_EVIDENCE` set to a new scratch subdirectory and
`make test-campaign-window`. Check both saved wins, first deployment and zoom
behaviour. Run `target/release/examples/tenement trial-series pilot` and
compare all 783 records with 6b72697. Verify movement, attacks, skip, menus,
sounds and the cinematic tick path. Compare all 783 records after registration
and explain any differences caused by Lou's expanded occupation of the yard.

Run `uv run tools/test_field_cast.py`, `uv run tools/test_field_turns.py` and
`uv run tools/test_field_motion.py`. Check the support proof, all twelve hoist
poses, the opening of stage 27 and the Field Guide at slot 19. Follow
[cast registration](../production/field-cast.md) and
[motion](../production/field-motion.md) for reproducible generation.

Run `make check-fmt`, `make lint`, `make test`, `make test-ui`,
`make test-workflow-contracts`, `make typecheck`, `make markdownlint`,
`make nixie` and `make rust-audit` in order. Check staged scope, commit and
push. Check the draft on the exact revision. For release, verify each native
build, saved progress and download digests before reporting.

## Idempotence and recovery

Repeat each measurement in its own scratch folder and private display. Stop
only the experiment's child processes. Retain source builds and the authorized
preview until verification. Revert the affected checkpoint if it misorders a
click, changes a replay or reveals a hidden unit.

## Interfaces and dependencies

Keep temporal feedback in the HUD, coordinates in the view and event timing in
the window. Extend existing private interfaces directly and document any shared
helper and its valid callers. Retain pixels, image, winit and the existing
behavioural harness. No additional persistent state.

## Progress

- [x] 29 December 2026. Reproduced the long chase in both preview versions.
- [x] 29 December 2026. Reproduced the failure in the Bevy and frame tests.
- [x] 29 December 2026. Fixed targeting and compared 304 rendered frames.
- [x] 29 December 2026. Registered Lou and checked all twelve hoist poses.
- [x] 29 December 2026. M1 implementation. Measured input and drawing and
      matched the default and direct evaluators across all 783 records.

## Surprises and discoveries

A correct route cost can accompany a marker still moving towards a previous
square. The tick-limited interpolation dominates the long sweep. The street
needed around 26 presentations even when the window held 30 frames per second.
The survey lens was the largest measured draw cost. Sampling three columns
together at that zoom and omitting the opaque panel rows preserved the original
two rounding steps.

A shared indexed sheet can change a completely different mission. Repacking Lou
changed the palette of all nineteen neighbours. The frame comparison for
operation 25 caught this. Keeping the reviewed 255 colours restored all 228
other poses. The cutouts, contact shadows and pivots for every other figure
match the previous sheets.

## Decision log

Keep immediate targeting distinct from decorative motion. Retain the fixed game
clock for recorded actions. The existing event order already supplies the
latest pointer to the next draw. Avoid another input queue. Compare the two
binaries under the same display driver. Report host load and use presentation
counts to separate motion from scheduling noise.

Use a four-by-three berth at (1, 3, 0). The first candidate clipped a wheel
against the foreground container. A clear alternative blocked the view of
another machine and the stairs. After comparing eight placements, move Onyx and
the shield guard one step each in the Voxel Forge deployment. Leave the
scenery, occlusion thresholds, stair access and twenty-foot yard containers
intact. Lift the small freight box by 14 pixels. Keep all four bogies planted.

## Outcomes and retrospective

On the WSL host, four paired runs compared the downloaded x86-64 Linux build
with the targeting and sampling repair. Run two private Xvfb displays at 1440
by 980, use the software Vulkan driver with four rendering threads and swap the
two sets of CPU cores between pairs. Count XDamage updates until the white
centre is present. Each executable received 24 long sweeps and 24 adjacent
steps. The median long sweep took 25 presentations before and two after. Median
delay fell from 884 to 39 ms over 448 pixels and from 92 to 47 ms for
neighbours. The 95th percentile for long sweeps fell from 925 to 54 ms. The
median of four run rates rose from 26.9 to 35.6 frames per second with 125 Hz
input and from 26.9 to 35.4 with 500 Hz input. With the mouse stationary it
rose from 28.3 to 30.4. These figures describe a private display. Concurrent
builds made earlier trials much noisier, with occasional delays of several
seconds on the old build.

After also clipping off-screen diamonds and copying interior views by rows,
compare the release film driver with `6b72697`. Alternate the builds three
times. Subtract one frame from 101 frames and divide by 100. In No Hot Water,
median survey time fell from 22.0 to 13.9 ms per frame. The close lens fell
from 11.3 to 8.3 ms. In Household Effects the corresponding figures were 23.5
to 14.9 ms and 13.1 to 10.8 ms. These measurements exclude display work.
Operations 1, 25, 26 and 27 matched the original RGBA bytes for 38 frames at
each lens before enlarging Lou. All 783 pilot records were byte-identical to
the cast build, including the decision counts and trace hashes.

After registration, only Household Effects changed in that comparison. The
other 28 operations retained all 756 pilot records. All 27 yard traces changed.
Eight runs changed their decision counts and three of those changed event
counts. All 27 still won with unchanged health, survivors and finish rounds.
Both evaluators produced identical pilot output, including the one loss in
operation 21. The pilot measures regression on fixed inputs.

## Revision note

29 December 2026. Drafted after observing the downloaded build on X11. Added
the approved release and the requested smaller freight box at 1.5× machine
scale. No changes to the yard's full-size containers.
