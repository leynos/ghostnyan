# Make the campaign legible at the first crossing

**Complete on 28 December 2026.** Work began on `fieldwork`, based on
[`campaign` at 3ada487](https://github.com/leynos/ghostnyan/pull/24). The
[playtest release](https://github.com/leynos/ghostnyan/releases/tag/preview-20261228)
uses the tip of stack 11. The draft reviews remain open.

## Purpose

Run `cargo run`, start *No Hot Water* and send an operative through a door. The
squad should use a visible opening, with a moving door and a sound. It should
be possible to stand on either side of the wall. Follow the guidance for the
two rescues, the registry, stairs, ladders and extraction. Inspect the shield's
protection, aim with the mouse, turn in place and drag the view. Hear an
original score while playing. Verify that every other operation remains
playable.

## Context and orientation

At 3ada487 the 141-line `examples/tenement/play/board.rs` contains cells,
vertical links, A\* pathfinding and line of sight. A\* chooses a route with the
lowest action point (AP) cost. The Python Voxel Forge authoring code under
`tools/borough` stamps wall art separately from solid volumes. In `blocks.py`
the tenement occupies entire cells at column 8 and leaves one free at row 5. A
painted door carries no rule. The `trash` stamp combines several objects and
the can is only a fraction of its height.

The Rust loader in `play/district/towers.rs` has 399 lines. Extract focused
modules. Check `battle`, its recording and observation paths, `motion`, `view`,
`hud`, `picking.rs`, `audio.rs` and `src/window.rs`. The window also drives the
developer example. The campaign, films, self-play, test fixtures and atlas
share the board. Only playback currently retains bearing. The shield has 18
body armour. The briefcase belongs to a detained resident. The registry is
separate, initially on floor 3.

The [campaign plan](campaign.md) allowed 6,000 net code lines, 1,500
configuration lines and 1,500 documentation lines. The
[landmarks plan](landmarks.md) allowed 15,000, 5,000 and 3,000 respectively for
substantially more content. No repeated increases surfaced in these plans.
Reuse the scratch, ExecPlans and Audiogen skills. Put all evidence in
`../ghostnyan.scratch/active/fieldwork`, with build products in `target/`.

## Conformance basis

The player's 28 December 2026 playtest and two annotated examples govern the
work. Follow the [design](../design-doc.md) sections 2, 4, 7, 11 and 12. At
3ada487 the [geometry decision](../adrs/adr-0001-operation-geometry.md) governs
routing. Preserve the [observer rules](../adrs/adr-0002-defender-decisions.md)
and the [section contract](../adrs/adr-0003-district-sections.md). Recheck
[trials](../adrs/adr-0004-paired-trials-and-bounded-histories.md) and keep the
[profile contract](../adrs/adr-0005-local-campaign-progress.md) and
[platform parity](../adrs/adr-0006-portable-action-evaluation.md). No separate
terms of reference apply.

## Constraints

Keep one authoritative simulation. No actor can cross a blocked side, even
diagonally. No camera or preview may disclose hidden contacts. Only committed
actions can spend AP or update facing. Keep old saves, the independent speech,
caption, flash and motion settings, and the pre-title warning working. Preserve
the identity and objectives of the 29 districts. Retain the art direction of
the trailer. No adaptive music system, new campaign narrative system, tactical
armour rebalance, paid service outside existing tools or publication of media
is in scope.

## Tolerances (exception triggers)

Use one draft PR above #24. Compare each milestone against its starting commit
with `git diff --cached --numstat <base>`. Count additions minus deletions by
whole file, independently per category. Exclude ExecPlans from all counts,
binary media from line counts and generated `play/sections` from line counts
when checked against its generator. Count production, tests, Python recipes and
executable helpers as code, manifests, lockfiles, declarative tables and input
traces as configuration and other guides and decisions as documentation.

Allow M1 8,000 net code, 2,000 configuration and 1,500 documentation lines,
including the geometry migration, route tests, scene registration and replay
repairs. Allow M2 6,000, 1,500 and 1,500 respectively for the input, action,
guidance, music, integration and regression work. Keep code files within 400
lines. Stop and ask before exceeding these limits, deleting player data,
changing unrelated rules or relaxing any of the established checks.

## Milestones and plateaus

### M1. Walls, doors, street furniture and travel sounds

Give architectural partitions explicit sides. Keep volumetric obstacles for
machinery and real solid volumes. Audit the generated layouts, starting with
the pictured tenement. Align the artwork and passable threshold to the same
edge. Close unintended gaps. Distinguish intact rooms, open structures and
deliberate breaches. Validate declared intact boundaries, access, landings and
reachability in generation and on loading. Use the geometry for legal steps,
cost, sight, targeting, enemy movement, overlays and atlas output.

Open a door automatically on passage, show its cost before confirmation and
close it behind the actor. Use the design's 4 AP for a player opening, with
automatic closing. Animate the opening, threshold crossing and closing in both
directions. Distinguish door, street, stair and ladder sounds on contact.
Protect reduced motion and skipped playback from stale sights or sounds. Bring
the tenement dustbin itself to hydrant height. Check a person, the hydrant, the
can and the ground grid together. Update affected tools and fixtures only after
examining the new routes.

M1 is complete when both screenshots have tested corrections, and every board
loads and admits an extraction. Run the full gates below. Retain the original
base as the rollback point. M2 owns instructional overlays and mouse actions.

### M2. Direction, aim, guidance and music

Give the campaign a clear account of the job and why the residents and the item
matter. Reflect actual rescue, carrier, drop, recovery and extraction
conditions as they change. Explain a first encounter with the briefcase and a
shot at the shield. Explain the real damage and targeting rules. Make each
landing, destination floor, price and way to use the link legible before a
move. Keep guidance concise, usable without speech and clear of the map.

Right-click switches snapshot and aimed fire and refreshes the preview. Click
the stationary selected operative to choose one of eight directions. Preview
the shortest turn at 1 AP per 45 degrees. Show explicit clockwise and
anticlockwise controls, keyboard equivalents and a facing arrow. Respect the
chosen direction on a half-turn. Confirm once or cancel for free. Retain facing
in battle state, animation and replay. Preserve movement, component aim, the
existing camera keys and keyboard inspection. Middle-drag pans the map at the
current zoom without submitting or changing orders.

Add a quiet, looping original instrumental score with its own music control,
respecting mute, pause and the static warning. Keep voices intelligible.
Preserve prior version-one settings when music is absent. Record decisions,
controls, score and effect preparation in the guides. Finish with a real window
playthrough. Run the gates again and compare the branch with M1. Rollback uses
the validated M1 commit. Leave context-sensitive scoring for a deliberate
design.

### M3. Repository-local skills

Keep each skill in its own directory under `.agents/skills/`. Use the entry
point to select a concrete workflow and link to the longer recipes. Check every
directory name, front matter, launcher prompt, example path and filter. Use the
skill creator's `quick_validate.py` on each directory. Check the installed
scripts and manifests against the actual checkout. Exercise representative
commands with the existing assets, including the two shield traces, the
hospital stairs, the zero-budget negative control and the voice mix. Use the
same repository gates as the implementation. Do not submit new generation
requests or install skills globally. The approved game code at 09a5658 remains
the rollback point for this documentation layer.

### M4. Qualify the dated preview

Verify the bases and head revisions of PRs 24 through 27. Append them to stack
11 and create the named preview branch from the verified tip. Use
`build-preview-20261228` for a separate
[read-only workflow](../.github/workflows/preview-20261228.yml). Run the local
gates below plus actionlint before the build push. Require a native compiler,
campaign tests, replay and identical results across all four platforms. Inspect
architecture and hashes after collection. Place the dated tag on the source
commit and publish a prerelease containing the four qualified executables and
checksums. Verify downloaded copies. Stop on a ref collision or a mismatched
build and preserve existing artefacts.

## Verification plan

Start each changed contract with a failing regression, then implement and
simplify. Use deterministic examples, generated tests for edge and turn
histories, and the Bevy behaviour harness for visible sequences. Compare A*
prices with independent search on small boards. Show witnesses on both sides of
an edge and across a threshold. Deliberately remove a wall, bury a door, cut a
corner, obstruct a landing and aim through a wall. Check failures at the
responsible boundary. Include deliberate open spaces as positive cases. Check
routes both ways, insufficient AP, interrupted movement, replayed commands,
close animation, contact timing, floor changes and occlusion. Verify all
authored missions under seed zero. Keep self-play reproducible.

Exercise the controls against real screen coordinates in the window, including
scaling, zoom and lost drag focus. Confirm that cancelling turns or changing
aim costs nothing and a confirmed turn debits exactly once. Check all eight
directions, a wraparound, a half-turn and a failed turn. Verify the hints
against live state, including another operative reaching the exit first.
Compare screenshots and audio captures. Check the seam, mute, speech, effect
and reduced-motion combinations independently. A headless battle must work
without audio. No external service belongs on the runtime or test path. Finite
boards and bounded action sequences have direct executable oracles. No new
formal prover is necessary.

## Concrete steps and acceptance

Start in the repository root. Inspect the implementation and run relevant
baseline tests. Use `out=../ghostnyan.scratch/active/fieldwork`. Capture
commands, actual frames, sound checks and failures under that directory. Run
the Voxel Forge tests using the adjacent checkout's Python environment. Run
`../voxel-forge/.venv/bin/python tools/test_sculpt.py` to verify that the
generator reproduces the embedded sections byte for byte. Test affected film,
map and art tools. Inspect any differences against the previously recorded
fixtures. For each milestone run in order:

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
cargo test --locked --no-default-features --lib
CAMPAIGN_EVIDENCE="$out" make test-campaign-window
cargo run --release --locked --example tenement -- replay-check
cargo run --release --locked --example tenement -- trial-series pilot > "$out/pilot.json"
git diff --cached --check
```

All commands must pass. The UI compile lane may report no targets. Compare the
783 pilot records, explaining effects of geometry changes. Recheck the real
first two missions across a relaunch. Validate the game using `cargo run` and a
private virtual display if needed. Inspect the staged changes, commit and push
each milestone, then check hosted results separately. Do not weaken the
dependency audit tracked by #16 or change the Whitaker exception in #9.

## Risks

A decorative facade may be the back of a solid. Inspect the geometry and its
visible foot before classifying it. Door placement can invalidate routes and
recorded footage. Rehearse the actual missions and update verified input traces
together. Keep the current desktop and player files isolated during testing.
Monitor disk space before building. Rebuild reproducible intermediates as
necessary while preserving existing deliverables.

## Progress

- [x] 2026-12-28 15:06 UTC. Traced both screenshots, campaign boundaries,
  shot rules, movement graph, audio and input.
- [x] 2026-12-28 15:14 UTC. Received approval for both milestones, with
  explicit clockwise and anticlockwise controls. The baseline passed 356
  library tests, the eight art suites, 783 pilot records, replay, both window
  wins and 25 decisions in the night recording.
- [x] 2026-12-28 15:47 UTC. Rendered and checked all 87 floors. The 29,460
  walkable squares and six working doors agree with the sections. Played both
  directions of the tenement threshold. The first two window wins persisted.
  All 783 pilot outcomes matched the baseline.
- [x] 2026-12-28 15:54 UTC. Checked the four counterfactual clips against
  the 121 histories. The 2,088 held-out runs still support the narration.
  Updated the film checks and the movement workshop.
- [x] 2026-12-28 16:01 UTC. Published M1 in
  [draft PR 25](https://github.com/leynos/ghostnyan/pull/25) at baf9682.
- [x] 2026-12-28 16:32 UTC. Checked the controls, the independent soundtrack
  switch, the loop seam and captured sound. Inspected turn buttons at two
  window sizes and the second-storey cut in both directions.
- [x] 2026-12-28 16:40 UTC. Drove the window through 29 wins with real
  pointer and keyboard events. Rechecked the 121 histories and 2,088 held-out
  games. The results match M1. Facing contributes to the replay digest.
- [x] 2026-12-28 16:40 UTC. Completed M2 implementation and playtesting.
- [x] 2026-12-28 16:45 UTC. Published both game milestones in draft PR 25
  after the repository gates, native window and Windows replay passed.
- [x] 2026-12-28 16:48 UTC. Installed the
  [seven production skills](../contents.md#repository-local-agent-skills) on
  `production-skills` above the application. Validated the seven entry points
  and 22 reference documents. Rehearsed the hospital clip, observer trace and
  three pruning budgets using built assets.
- [x] 2026-12-28 16:52 UTC. Verified stack 11 through draft PR 26 and pushed
  `preview-20261228` at b4faf05. No pull requests were merged.
- [x] 2026-12-28 17:23 UTC. Reproduced the Windows failure and linked
  [PR 27](https://github.com/leynos/ghostnyan/pull/27). Both checkout styles
  now return the same 29 sections and 1,410 trace bytes. All 37 voice exports
  preserve timing, audio packets and decoded samples. The original binary
  failed the voice header check. The new local Linux and Windows builds passed.
  Advanced the preview branch and the native build selection to e774ce8.
- [x] 2026-12-28 17:39 UTC. All four
  [native builds](https://github.com/leynos/ghostnyan/actions/runs/52347783577)
  replayed the 2,634 frames and matched all 783 pilot outcomes. Both Windows
  hosts opened and closed responsive game windows.
- [x] 2026-12-28 17:45 UTC. Published the Linux and Windows executables for
  x86-64 and Arm64. The branch and tag `preview-20261228` both point to
  [e774ce8](https://github.com/leynos/ghostnyan/commit/e774ce8a704c50f77ade25f6c2b9a6644e7df83a).
  Downloaded all six release files again. They matched the originals byte for
  byte. Checked the machine types, voice exports and
  [checksums](https://github.com/leynos/ghostnyan/releases/download/preview-20261228/SHA256SUMS).
- [x] 2026-12-28 17:46 UTC. The Linux x86-64 executable completed all 29
  missions with keyboard and mouse input. All 87 briefing, deployment and
  result screens matched the earlier run pixel for pixel. The public download
  reopened that save, won *Vacant Possession* again and kept all 29 replays.

## Surprises & discoveries

The old wall and cell reservations disagreed. In the hospital, adding the
theatre perimeter exposed an isolated aisle. A second door restored access
without a break in the wall. The swimming baths had a similar extra strip
behind single-square tiles. An independent floor comparison must classify stair
shafts as blocked space in the plan. They reserve headroom above them.

In the tenement, Copper now goes round the corner on the way to the ladder. The
27 affected trials take a different sequence of decisions at the same overall
outcome. There are still 782 wins, including every seed-zero rush. The night
film's 25 decisions still win in 2,634 frames.

## Decision log

Use automatic doors so one confirmed route can carry a unit through a room.
Charge for the opening and include it in the forecast. Keep the soundtrack
non-adaptive as requested. Treat turning as an order so its cost and facing
survive a replay. The [shared side decision](../adrs/adr-0007-shared-sides.md)
separates partitions from solid volumes. Give the door its own audio channel so
a subsequent footstep can overlap the release of the latch.

## Outcomes & retrospective

The can now stands 59 pixels high beside a 63-pixel hydrant. The operative
stands on both sides of the same plaster wall. The
[threshold sequence](../production/motion.md#cross-a-threshold) shows the leaf,
sprite and occlusion responding to one order.

The [field controls](../users-guide.md#turn-and-aim) show a turn and two prices
for the same target. A second dial keeps a northward turn readable behind the
actor. Testing the readable area of a moving body exposed a hospital bed across
the stair approach. Moving the bed and timing the cutaway from the top step
preserved Indigo's silhouette both ways. Testing only the exit square would
have missed the problem.

The first Windows deployment failed before a turn began. A cross-built
executable had passed the replay on a Linux checkout. Building on each target
host tested the line endings that Git supplies there. Keep the checkout tests
beside the replay and exercise the actual window on a fresh profile.

## Revision note

- 28 December 2026. Drafted the two milestones for the playtest feedback.
- 28 December 2026. Recorded the first geometry and playthrough checks.
  The subsequent request for seven repository-local production skills has its
  own documentation milestone after M2. Validate the skill packages, links,
  examples, both pruning guides and the Fish Audio workflow without submitting
  paid work. Run the same repository checks before delivery.
- 28 December 2026. The player requested a preview from the top of the
  extended stack. After the skill milestone, verify the PR bases and add the
  application, fieldwork and skills to stack 11. Build the exact tip on Linux
  and Windows for x86-64 and AArch64. Use a separate packaging branch if needed
  to keep release-only work out of the playable source. Run the local gates
  before pushing a recipe. Require native replays, verify the ref and machine
  type, and compare SHA-256 checksums after download. Keep the preview branch
  and tag at the same source revision. Mark the GitHub release as a prerelease.
  Leave the draft reviews open.
- 28 December 2026. The first native Windows jobs failed both campaign
  journeys at deployment. A checkout with `core.autocrlf=true` reproduced the
  failure. Git expanded 28 blank separators to carriage return and line feed
  (CRLF) pairs. The reader saw one district and treated its first blank line as
  a stamp. The same conversion changes the expected inference trace. Resolve
  both on a small portability branch above the skills. Normalize CRLF in the
  embedded text once, keep bare carriage returns, spaces and final newlines
  significant, and use the same district reader in tests. Check the failing
  cases before the fix. Run the repository gates above plus
  `cargo test --locked --lib play::embedded`, the two campaign journeys,
  `trace` and native replays. Fast-forward the preview branch to the corrected
  stack tip and rebuild all four targets. Reject a different match outcome, a
  wrong architecture or a changed executable checksum.
- 28 December 2026. Preview inspection also found production identifiers in
  the header blocks of six embedded voice takes and the other film voices in
  the source download. Use the Fish Audio export recipe. Check every voice
  against the original compressed frames, decoded samples and timing. Keep
  music unchanged. Require the radio tests to detect a tagged original before
  replacing any file. Verify the shipped executables contain the clean takes.
