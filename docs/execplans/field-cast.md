# Bring the field guide cast into the campaign

Status: COMPLETE. Approved on 29 December 2026.

Branches: `field-cast`, `district-cast` and `cast-motion`, stacked in that
order above `portable-dbsp`. No numbered roadmap item.

## Purpose and observable outcome

Meet the people and machines from Heavy Weather, Night People and Still Here
inside Ghost Nyan. Opening a mission should show its cast. Deploying in No Hot
Water should reveal Desmond and Mrs Ortiz with their own belongings and
turquoise armbands. Inspect Bandstand in The Home Crowd and compare it with a
person. Its feet must span the ground intended for a command machine.

## Context and orientation

Start at the portable evaluator change above preview 623780c. Paths below are
relative to the repository. Read `docs/contents.md`,
`docs/repository-layout.md`, `docs/production/sprites.md`,
`docs/production/motion.md`, the local `isometric-sprite-animation` skill and
`tools/choreograph.py`. The tactical renderer uses 112 × 56 ground diamonds and
a roughly 102-pixel adult. It currently fits every body to 128 × 128 cells. In
`examples/tenement/play/`, `motion/studio.rs` loads one action at a time.
`motion/mod.rs` attaches seven combat poses to observed events. `battle/mod.rs`
owns four operatives, three defenders and two rescue points in the tenement.
`district/` shares its board with routing. `view/` composes the floors.
`campaign/` handles briefing, input and deployment. The new identities must not
depend on combat slot numbers alone.

The motion, district, campaign and view roots span about 3,100 lines. The
landmarks plan allowed 15,000 net code lines, 5,000 configuration lines and
3,000 documentation lines for a much broader change. The earlier character
fidelity study used cinematic strips. Neither record shows repeated budget
increases. This task reuses the game camera, motion player, action timing,
scene composer and campaign state.

## Conformance basis

Use the 29 December 2026
[field guide](https://ghost-nyan-field-guide.leynos.chatgpt.site/) for stable
identities, sizes and mission lists. Match its order of Night People, Heavy
Weather and Still Here. The supplied archives are
`/mnt/d/Downloads/Ghost-Nyan-Night-People.zip`,
`/mnt/d/Downloads/Ghost-Nyan-Heavy-Weather.zip` and
`/mnt/d/Downloads/Ghost-Nyan-Still-Here-NPCs.zip`. Each contains its text and
two numbered plates, five figures per row. Keep originals in private scratch.
Commit the accepted transparent art and the necessary casting metadata. Follow
`docs/design-doc.md` sections 7, 8 and 12, the campaign guide and ADRs 0001,
0003, 0005 and 0007 for observation, space, controls and barriers. No separate
terms of reference apply.

## Constraints

Integrate all 60 distinct characters in the running game, with all 107 mission
associations. Preserve the four operatives, existing orders, save format,
campaign progression, active defender limits and observation rules. Respect
faction, role, mobility and story continuity. Keep equipment and personal
belongings attached. Use the figures as supplied rather than inventing
substitute people. Treat this as a cast and animation change. The proposed
individual weapons, new AI rules, escort system, extra objectives and campaign
branches in the books are separate gameplay design work. Identify staged roles
honestly. Do not advertise abilities unavailable in play. Preserve the compact
comparison scenes and the published build, films and site. Keep authoring tools
and network access out of the runtime.

## Tolerances (exception triggers)

Relative to the parent of `field-cast`, count staged and committed net lines
with `git diff --numstat <parent>` after staging. Allow up to 10,000 net code
lines for import, tests, layout, animation, interaction and scene integration,
including a third for additional checks. Allow 3,000 net configuration lines
for authored sizes, casting and recipes and 2,000 net documentation lines for
guides, decisions and production notes. Count each file once by purpose.
Exclude ExecPlans, binary pages and generated atlas coordinates. Keep source
files within 400 lines. Stop before exceeding a budget, buying credits,
changing saved progress or implementing new combat systems. Use only the
existing subscription balance. Recheck it before submitting work. A depleted
allowance permits use of archived PixelLab motion and local pose tools.

## Risks

A plate cell can contain a neighbour's weapon or a shadow. Review all edges
against contrasting backgrounds. A large chassis can obscure people, float
across floors or seal an exit. Validate the full footprint, depth and remaining
routes before accepting placement. A front pose cannot stand in for a rear
view. Test face direction and equipment side independently. Keep decoding
bounded, reuse active pages and compare loading and frame costs. A visually
convincing motion can still slide against the floor.

## Plan of work and milestones

### M1. Establish the cast and scale

First add failing fixture checks for a missing identity, a footprint collapsed
to one tile and a clipped accessory. Inventory existing PixelLab takes before
requests. Use the supplied angles for likeness, ImageGen for missing views or
hard isolation, PixelLab for turns or motion where allowance permits, MakeHuman
for useful human contact checks and Sculta for rigid machine or prop guides
where appropriate. Register complete poses on a single scale per actor.
Validate a person, a small robot, a wheeled figure and a large mech before
repeating across the cast. Pack cutouts above a shared ground pivot. Give large
units independent page dimensions. Add a game-accessible cast inspection view
tied to real missions. Check every entry at tactical size and close up,
including silhouettes without colour.

### M2. Integrate the cast in the field

First write tests that expose a wrong mission assignment, a large machine
straddling a wall and a hidden actor leaking into a live frame. Apply the
guide's cast to the briefing and playfield. Replace compatible defender and
rescue art with named actors. Show contacts, groups and additional machines in
their assigned settings with identifiable, animated roles. Keep inactive
appearances distinct from actionable targets. Follow the same floor, occlusion,
selection and observation rules as the existing presentation. Reserve every
occupied cell for solid set pieces, and check standing, turning and swept
clearance for moving bodies. Keep necessary routes open. Place large static
roles on suitable open ground. Never shrink them to fit an existing single-cell
combat slot.

### M3. Direct movement and qualify the release candidate

Drive active poses from the existing facing, travel, action and reaction
events. Adapt the prior PixelLab loops and key poses to stance, locomotion and
accessories. Check boots, wheels, track contact, weapon grip and shutdown. Use
distinct idle or work cycles for staged characters. Test first and last frames,
transitions, returns and interaction with cover. Inspect screenshots across all
29 missions and selected motion sequences at actual game size. Fix visible
defects and document substitutions, source limits and reproduction steps.
Deliver reviewed changes in draft stacked pull requests. Keep the released tag
untouched.

## Verification plan

An identity maps to one guide entry. A mission references an ordered set of
identities. The footprint is the set of ground cells under a body, not the
visible image rectangle. For each solid placement, require floor beneath every
cell, clear intervening edges, no overlap, and routes to required objectives
and extraction. Check every campaign board and pose table with examples and
generated operations where appropriate. No unbounded proof is needed. The
guide's identity mapping and proposed sizes are inputs. Visual similarity and
readable body mechanics require judgement on rendered frames.

Use Rust unit and Bevy behavioural tests for rescue, briefing, role, blocked
movement, visibility and replay. Repeat inspection with motion reduced. Test
that the two tenement residents disappear independently when rescued. Record
contact sheets, map overlays, before and after shots, seed and executable
identity in the scratch sidecar. Run the same pilot on both evaluator builds
for any changes to occupancy.

## Concrete steps and acceptance

Use `git scratch create active character-concepts` with a purpose when no task
exists. Keep Cargo builds in the checkout. Run these from the root after the
affected changes. Every named filter must discover tests.

```sh
uv run tools/test_choreograph.py
uv run tools/test_field_cast.py
uv run tools/test_field_turns.py
uv run tools/test_field_motion.py
cargo test --locked --lib play::motion
cargo test --locked --lib cast
cargo run --locked --release --example tenement -- replay-check
cargo run --locked --release --example tenement -- trial-series pilot
cargo run --locked --release
```

In the last command, inspect the cast, deploy, observe motion and select a
resident, then compare the large machine with its footprint. A headless capture
of the same campaign frames supports exhaustive review. Before each milestone
commit, run `make fmt`, `make check-fmt`, `make lint`, `make test`,
`make test-ui`, `make test-workflow-contracts`, `make typecheck`,
`make markdownlint`, `make nixie` and `make rust-audit` in order. Push the
validated commit and record the checks in its pull request.

## Idempotence and recovery

Keep request hashes, job identifiers, source takes and approvals in the scratch
ledger. Resume by identifier. Check for an uncertain submission before
retrying. Preserve accepted originals and regenerate into separate directories.
Replace a game page only after checking its manifest, alpha bounds, scale and
playback. An ordinary source checkout must play offline.

## Progress

- [x] 2026-12-29 14:05 UTC. Read the three archives and public field guide,
  reviewed six plates and matched all 60 names to 29 missions.
- [x] 2026-12-29 14:17 UTC. The user approved all three cast milestones.
- [x] 2026-12-29 14:49 UTC. Established the cast, inspected each registration
  and captured all 60 entries from the running campaign. Checked the
  operation-specific view and deployed from it.
- [x] 2026-12-29 15:28 UTC. Placed and reviewed all 107 appearances on the
  29 expanded maps. Compared both evaluators across the updated boards.
- [x] 2026-12-29 17:01 UTC. Reviewed the cast in motion, corrected the
  southwest guard shot and checked the packed pages and recorded pilot.

## Surprises & discoveries

There are 46 single-cell designs and 14 wider bodies. Bandstand occupies nine
cells. The API reported 1.5 subscription generations remaining, so the original
PixelLab takes and supplied art are critical inputs.

## Decision log

2026-12-29. Use authored sizes, the guide's mission membership and gameplay
roles as separate data. A large illustration alone cannot establish how many
tiles an actor needs. Keep the Windows selection change independent.

2026-12-29. Share the [registered drawings](../adrs/adr-0012-field-motion.md)
between battle and the guide. A viewer can inspect the poses even if that
mission's patrol never reaches the ladder. Load an observed uniform on first
display to avoid decoding the page during the first interruption.

## Outcomes & retrospective

M1. Reimporting the plates reproduced seven images and the manifest byte for
byte. A global background key damaged the blue uniforms. Flooding from open
patches preserved both the fabric and the gaps between spokes. The first
mission lists Desmond, Carmen, Jackknife and Regular. The guide and campaign
tests passed after both new navigation tests failed on the parent. The window
test cleared two missions. All 783 pilot records matched 218977f, including
decisions and trace hashes.

Recovered an inventory of 379 distinct PixelLab motion jobs with local frames.
The remaining generation balance was still 1.5. MakeHuman Core supplied a
neutral and two posed contact references. A Sculta model with four supports and
a separate dish checked the scale of the command vehicle. The guide shows the
original artwork. Field placement and movement follow in the next two
milestones.

M2. The `district-cast` branch adds 74 work areas, 30 active uniforms, two
tenants and one recoverable robot. All 14 multi-cell designs stay at assigned
posts. A large body cannot use a single-cell path. The stadium vehicle reserves
nine cells, and the dock crane needs six. The command ribbon names a station
without offering an attack. Smoke removes an unobserved worker from picking and
rendering. A carried Finch follows the actual drop point.

A legal floor plan initially left 30 posts behind foreground scenery or the
interface. A second check against health bars and instruction signs exposed 13
more conflicts. Moved 12 of these. A small translucent area over the POWER sign
keeps the last crane in a viable berth. The sign test failed on the original
opaque pixels before the change. Inspected all openings again with the revised
positions. Both evaluator builds produced identical files for 783 matches.
Relative to M1, 308 records changed and all outcomes stayed the same.

ImageGen supplied missing bearings for eleven mobile identities. Regular needs
two different loadouts, so the final page holds 96 angles. An opaque sheet with
a repeated view failed review. The replacement needed its two rear obliques
reordered. The packer reproduces the accepted page from the archived takes. The
combat roles follow the original action timings. The next milestone supplies
the articulated movement between these bearings.

M3. The `cast-motion` branch adds twelve equipped performances for the eleven
mobile identities and individual work cycles for the other 49. The
[field motion workshop](../production/field-motion.md) records the recovered
PixelLab timing, MakeHuman proportions, new ImageGen climbing and firing keys
and the rebuilding procedure. No additional PixelLab jobs were submitted. There
are 6,660 timing entries and 5,717 distinct packed rectangles for those
performances. A fresh build reproduced the pages and registers byte for byte.

Compared 29 openings and the frame before and at release for 49 shots. Three
rear views had a gap of over eight pixels at the muzzle. The corrected offsets
are within three pixels of ink in all 96 directions. The existing unnamed
patrol fired from the thigh in operations 6, 19 and 24. A reflected upper body
on its original boots corrected those three shots. The 783 pilot records stayed
byte-identical to M2. The guide offers twelve manual samples with motion
reduced. The live window saved both of the first two wins.

On this host, three release runs each of operations 1, 25, 26 and 27 gave
median first-frame times of 0.48 to 0.54 seconds, up from 0.47 to 0.49.
Subtracting a single frame from 101 frames sent to the null device gave 20.8 to
24.3 milliseconds per additional frame. Peak resident usage rose by 26 to 33
MiB. The test includes process start and excludes display.

## Revision note

2026-12-29. Initial plan based on the supplied designs and the current engine.

2026-12-29. Approval recorded. Start at 218977f after the Windows change.

2026-12-29. Record M1 scale and navigation evidence.

2026-12-29. Record M2 deployment, occlusion checks and evaluator comparison.

2026-12-29. Record M3 motion, field review and resource costs.
