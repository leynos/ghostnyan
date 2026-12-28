# Give each operation a place, motion and a balance test

Status: approved, 27 December 2026. All three milestones are authorized.

## Outcome and scope

Make all 29 expanded operations recognizable from their setting and playable
across changes in elevation. Show the squad's actual route, stance and actions
without losing track of units behind scenery. Evaluate the result with
repeatable contests on those same boards. Retain the compact boards and
existing films as comparison material. Refresh the existing atlas.

## Context and orientation

Start at 5b19a8d (PR #20). The 4,353 lines of play and map tooling include a
single courtyard recipe in `tools/sculpt.py`, section decoding under
`examples/tenement/play/district`, a frame compositor in `district` beside
`play`, UI code under `play/hud`, and compact trials in `play/matches.rs`. The
atlas exporter reads the game executable. A lower level currently gets dimmed,
the selected actor can slide, and displaying a new floor skips its climb. No
comparable numeric budget revisions were found in the behaviour, presentation
or vertical stage plans.

## Conformance basis

The [location index](../location-guide.md) maps gallery images to missions. Use
the local originals, including the separate tenement, for the first milestone.
Sections 2, 7 and 12 of the [design](../design-doc.md) and
[ADR 1](../adrs/adr-0001-operation-geometry.md) govern movement, obstruction
and inspection in milestones 1 and 2.
[ADR 2](../adrs/adr-0002-defender-decisions.md) and
[the behaviour RFC](../rfcs/rfc-0001-dbsp-behaviour.md) govern knowledge,
search and replay in milestone 3. Compare Vibe Coder at 746e8d6, ADRs 006 and
011, for paired trials and rejection of unreliable evidence. There is no
separate terms of reference.

## Milestones and progress

- [x] 2026-12-27 13:14 UTC. Survey the starting code, seek an independent
  visual critique and identify the compact-only evaluation path.
- [x] 2026-12-27 13:16 UTC. The user approved all three milestones.
- [x] 2026-12-27 14:57 UTC. Validate 29 distinct Voxel Forge layouts, compare
  29 playable cameras and 87 floor exports with the gallery, and incorporate
  the independent visual review in a second pass.
- [x] 2026-12-27 15:44 UTC. Complete a third placement pass, add 76
  fitted sources, test deployment visibility and the lower water channel, and
  record model choices and recovered validation errors.
- [x] 2026-12-28 00:39 UTC. Reconcile the saved job identifiers before
  resuming. Decode 396 environment and 267 motion outputs. Leave three
  unacknowledged submissions alone.
- [x] 2026-12-28 00:53 UTC. Independently review the fourth render. Reproduce
  and fix nine clipped access labels, the freight roof, the break in the
  outfalls and a physically blocked but connected staircase. Exercise 116
  climbs and randomly corrupt the embedded grid with proptest.
- [x] 2026-12-28 01:16 UTC. Complete the seventh render, including the
  car park well, registered mall escalator, lower channel and stadium arc.
  Review a further 16 venues independently. Check six assigned posts per board
  and give the liner and stands the same roof protection as freight.
- [x] M1. Use Voxel Forge scenes to author distinct rooms, contours, voids,
  barriers, landings, galleries and multi-cell footprints. Combine original
  PixelLab textures, large sprites up to 512 pixels and repeated components.
  Include the bowl and stage, Korean bell pavilion, baths, track and power
  plant, pumpjacks, pipework, fences, waterfall, planting and sorting lines.
  Give every venue its own focal composition and material palette. Compare
  in-game and atlas frames to originals, obtain independent review and iterate
  before refreshing the existing atlas.
- [x] 2026-12-28 01:22 UTC. Export 29,816 walkable cells across 87
  floors. Check all 232 views including the compact plans, model downloads and
  narrow displays. Publish atlas version 3 with the approved public audience.
  Pass all eight local gates, 193 game tests and 15 sculpt tests.
- [x] 2026-12-28 02:15 UTC. Reconcile 862 outputs, pack 51 pages and check
  3,716 frame borders. Test the order feed, input lock, moving camera and
  floor, boot and bar composition. Recheck the museum ladder and all other
  ascents. Publish atlas version 4. Verify the recorded tenement extraction in
  four rounds and 25 decisions.
- [x] 2026-12-28 03:50 UTC. Compare 480 configurations of 414 cutouts,
  128 wall panels and 87 decks with a standing operative, a monitor on a desk
  and the projected grid. Replace or remount problem art, add local wear,
  obtain a further independent visual comparison and re-inspect the changes.
  Check that a gallery never overlaps the museum skeleton, the two grabs or the
  large waterwheel. Re-export 29,332 accessible cells. Verify the local atlas
  in a browser including the movable scale comparison.
- [x] 2026-12-28 03:52 UTC. Publish the fifth atlas with the public
  audience, the registration tools and the revised models. Keep the two
  requested films separate from the site.
- [x] M2. Animate the accepted actions of both sides. Drive direction, gait,
  climbing, weapons, reactions, interaction, utility and hit responses from
  visible events. Interpolate markers and camera. Draw translucent floor
  markings behind actors and overhead information in front. Preserve occlusion
  cues, fog, picking, reduced motion and simulation outcomes.
- [x] 2026-12-28 04:11 UTC. Deliver Still Here from the live tenement
  replay. Inspect the 29 cuts, confirm 1,680 decoded pictures, ten radio cues
  and a complete stereo mix. Upload with subtitles and cover. YouTube confirmed
  private visibility. Keep identifiers out of the public tree.
- [x] M3. Exercise the expanded campaign with distinct squad strategies,
  paired seeds and versioned balance candidates. Record outcomes, pacing,
  failure modes and representative replay traces. Refine and repeat with
  held-out seeds. Document results, provide playable comparisons and retain
  human review before adopting a new default. Check a small explicit tree of
  choices with Stateright. Retain the complete prefix so different histories
  cannot be merged because their positions happen to match.
- [x] 2026-12-28 05:08 UTC. Reproduce 783 pilot games, 2,088 held-out games
  and a separate 2,088 opening comparisons on the expanded maps. Check 252,556
  recorded decisions, a 121-node tree and the two continuations of the tenement
  replay. Retain the shipped setting. Publish the procedure, scores and
  limitations in the [self-play guide](../self-play.md).
- [x] Complete the second requested film. Show the real DBSP inputs, executable
  behavioural scenarios and checked decision tree in the explainer. Keep the
  masters in scratch and off the atlas. The user subsequently requested
  verified private YouTube uploads via `youtubeuploader`.
- [x] 2026-12-28 05:11 UTC. Check all 3,360 frames of The Missing Shot for
  decoding errors and inspect 24 frames, including the last. Verify the mix and
  English captions. YouTube confirmed private visibility on upload.
- [x] 2026-12-28 05:23 UTC. Match atlas deployments to trial seeds. Compare
  52,983 terrain entries with their sculpted boards and reproject all 232
  landings. Verify 174 unchanged images and 87 gridded views. Check that the
  linked scale tool restores the same position across devices and that a
  downloaded comparison distinguishes a reserved tile from walkable floor.
- [x] 2026-12-28 05:26 UTC. Publish atlas version 6 with the same public
  audience. Preserve the earlier films and keep the two new masters private.
- [x] 2026-12-28 05:27 UTC. Extend the tree check to five phases on the
  tenement and pier. Each has 202 histories after stopping on extraction. Break
  the paired results down by location and check that the original three
  summaries remain identical.

## Constraints

Keep game data offline and reference images local. Use the scratch skill for
generated evidence, the Sites skill for atlas updates and the existing PixelLab
subscription for original art. No new purchases. Keep build output under
target. Preserve the current DBSP and Bevy ownership boundaries. Rendering must
never spend points, reveal hidden contacts or alter the replay stream. Do not
weaken tests, CI or security checks.

## Tolerances (exception triggers)

Review each milestone independently. Measure net additions with
`git diff --numstat 5b19a8d` after staging, summing each category separately.
Allow 15,000 lines of production code, tests and executable tooling for 29
layouts, a motion pipeline and a trial runner, including contingency for new
fixtures. Allow 5,000 lines of authored configuration and recipes and 3,000
lines of guides and decisions. Exclude ExecPlans, binary assets and
machine-generated section data. Keep individual code files at 400 lines or
less. Escalate before exceeding these bounds, changing access, spending outside
the subscription or changing combat rules beyond the requested balancing work.
Prefer existing Voxel Forge capabilities. If a concrete gap remains, scope a
separate upstream PR with its own tests.

## Risks

A beautiful sprite can obscure a route or occupy a second tile. Compare
footprints, shadows and depth at native scale and through overlap tests. Test
both sides of transitions. Split large art at physical seams and anchor parts
to the same grid. Vary texture phase without sliding the texture on camera
moves. Compare mobile and desktop views. Record inherited hosted failures
separately. PR #20 currently fails its dependency audit.

## Verification plan

Add failing examples before changing behaviours and repeat them after
implementation. M1 requires deterministic Voxel Forge output, three or more
connected floors per stage, the previous 9 to 16 times compact size band, clear
spawns and paired landings, A* routes and visual comparison of all stages. Run
`uv run tools/atlas.py "$out" --city` with the new executable. M2 requires
tick-by-tick tests of actual commands and image sequences including diagonal
moves, reversed climbs, interrupted actions, transparent occlusion and hidden
enemies. M3 requires replay agreement, stable seeds, complete paired trials,
rejection of invalid comparisons and published local reproduction instructions.
Use deterministic tests, properties and behavioural scenarios for these finite
contracts.

Capture frames through the game executable and reuse the existing preview
media. Check selected frames, captions, audio levels, timing, decoding and the
rendered endings with FFmpeg and ffprobe. Compare displayed state counts,
decisions and results with the logs.

For each milestone run make check-fmt, lint, test, test-ui,
test-workflow-contracts, typecheck, markdownlint and nixie in order, then cargo
test --example tenement. Review the staged diff, commit and push each milestone
as a draft above its predecessor. Check hosted results. Keep the previous Site
available until a working replacement is verified.

## Surprises and discoveries

The existing trial runner always constructs a compact district. Its results
cannot measure gameplay on the expanded maps.

A connected landing disappeared when the floor selector removed its entire
upper deck. Preserve a small area beyond the flight and cap its cut edge only
while that area is exposed. The first camera also lost the most distinctive
feature of several stages. Survey the deployment and the landmark together,
with a native close-up available on demand.

## Decision log

On 28 December the user confirmed that the existing public atlas should receive
the new maps. Preserve that audience. Keep both new films separate and upload
them with private visibility and notifications disabled.

Use the same deterministic model for interactive play, animation capture and
self-play. Keep the three changes reviewable separately. Compare candidates on
matching stages and seeds so the environment cannot bias the result.

### Expanded trial protocol

Freeze the three policies and tune on seeds 0, 1 and 2. Reserve 101, 211, 307,
401, 503, 601, 701 and 809 for a single evaluation of the frozen candidates.
Cover all 29 stages and keep a separate row per stage, policy, seed and pack.
The first comparison varies only hostile shot power. Use 24 as the shipped
control and try 32 and 45 from the existing weapon table. Keep the hit rule,
action costs and deadline fixed. Review health, command counts, losses, route
failures and round of extraction alongside win rate. Require identical fresh
runs, full replay, a clean invariant check and a complete matrix before
comparison. An error invalidates the comparison. No score can select a shipped
pack.

Run Stateright separately on short sequences of the same squad policies. One
edge covers one player phase and the intervening defenders. Retain full
histories, verify replays at every node and report the bound, terminals and
shortest witnesses. Compare a small tree with a direct enumeration. Do not
count branches as independent matches.

### Follow-up on the pier

One pilot defeat on stage 21, seed 1, prompted a separate comparison. The
loader occupied the objective. After Copper fell, Silver crossed the same
landing in both directions and ran out of time. Blackout in phase one followed
by Cover recovered the tickets in four rounds in this case.

Keep the fixed-policy results and the film unchanged. Before examining new
results, register a separate `opening-v1` comparison on seeds 997, 1009, 1103,
1213, 1301, 1409, 1511 and 1601. Run the same 29 locations and three patrols.
Give each opening the same continuation, Cover from the second phase onwards.
Compare each opening with Cover from the start on the same patrol, stage and
seed. Count wins with four survivors, wins by round four and paired changes in
each direction. Run the same replay checks. Reject any attempt to pool the two
protocols. No policy or setting can promote itself.

## Outcomes and retrospective

A ready-to-use picture of a whole ramp was too small for a vehicle. The revised
version uses the same asphalt sample on several projected turns inside a real
opening. The printed hazard lip had to stop at that curve. The first view of
the liner hid the entire passenger deck. Exposing its leading edge revealed two
machinery sprites puncturing the carpet. Both now have negative tests against a
solid slab. See the [workshop](../production/landmarks.md) for the transferable
procedure.

One ladder left a climber behind the rungs. Sampling only the landings had
missed it. Moving the rung plane behind the hands exposed a second independent
failure where the museum hoist blocked the middle of the climb. Reposition the
hoist and repeat the depth test on the whole flight in both directions.

Even a correctly aligned and reserved plinth could hang over a cutaway. Keep
its full floor visible or reject the cut if a stair needs the space. The
comparison of a bare prop against a completed gallery caught four pixels of
railing across a crane. Recessing a different edge left one isolated cell. The
reachability check rejected that board before export. Repeat the visual and
connectivity passes together.

The compact courier initially sent long orders across blind landings. The pilot
exposed 771 blocked orders. Renew the route after three steps, at changes of
floor and around bends, and reload where necessary. The repeat had no blocked
orders, but one legal loop still lost the pier. Preserve the loss as a
regression case and offer a playable handover before the decision.

Against heavy patrols the fixed Cover plan kept 91 more squads intact than
Rush, which won 57 more games by round four. In the separate opening trial,
Rush followed by Cover achieved both goals in 194 of 232 games. Cover from the
start did so in 123. Neither result warrants an automatic change to enemy
weapons. The ten-round mission goal alone failed to distinguish the plans on
the held-out seeds.

Use an early disarm as a control. A trace that ends with no shots can mean the
shield lost four opportunities or that it never had any. Requiring the opening
shot caught that difference. A full dry run of the editor also caught a
strategy panel sliding below the frame between otherwise sound stills.

Checking the same deployment on the atlas and in a trial exposed a metadata
error. The exporter had recorded the last floor number as the seed. A service
cabinet could therefore differ when replaying the supposed seed. Pass the floor
by name. Use the active board to label the ground under the reference figure. A
staircase seen through a cutaway can lie on another level.

## Revision note

Added the requested films as local evidence for the animation and balancing
milestones. The requested scale, grid and furnishing review forms a separate
checkpoint before filming. Preserve the three-PR stack and existing access
settings.
