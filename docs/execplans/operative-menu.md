# Use the mouse to inspect floors and operate doors and landings

Status: IMPLEMENTED. The pull request records distribution checks against the
final commit.

Branch: `operative-menu` above `deployment-audio` (pull request #30).

Roadmap item: none. This living plan covers the 28 December playtest request.

## Purpose and big picture

In *No Hot Water*, select Onyx and walk to the stairs. The first arrival should
explain how to click Onyx and choose **Ascend**. Show the destination floor and
cost before committing. At a door, offer **Open** or **Close** without making
Onyx walk. Retain both rotation directions. Let a player inspect another floor
using visible buttons or mouse thumb buttons and cycle weapon settings with the
wheel. Deliver the same controls in all four preview downloads.

## Context and orientation

At `99fd2b6`, `src/window.rs` sends wheel input to campaign lists only. Under
`examples/tenement/play/`, `campaign/input.rs` separates menus and live play.
The game in `mod.rs` handles P and calls `view/mod.rs` for Page Up and Page
Down. The 273-line `controls.rs` already owns free turn previews, the landing
sign and U. The footer in `hud/compass.rs` draws the turn buttons. Extend this
panel and share the drawing and hit rectangles. Keep map inspection distinct
from travel.

In that same directory `board/partitions.rs` models doors as boundaries between
adjacent cells. `battle/record/mod.rs` replays orders. Movement in
`motion/stride.rs` briefly opens one door. The painter in
`examples/tenement/district/doors.rs` currently resets that door afterwards.
Manual opening must survive subsequent frames, observations and floor changes.

The [fieldwork plan](fieldwork.md) allowed 8,000 net code lines for geometry
and 6,000 for controls. The [campaign plan](campaign.md) allowed 6,000 for the
whole shell. Neither records repeated budget increases. This change reuses both
systems and the existing release builder. Consult the scratch, ExecPlans, Rust
Router, tactile interface, behavioural testing and GitHub stacks skills. Use
the checkout's own `target/` and the expiring sidecar
`../ghostnyan.scratch/active/operative-menu/` for evidence.

## Conformance basis

The player's requests and sections 2, 7 and 12 of the
[design](../design-doc.md) govern M1. No separate terms of reference apply.
Preserve
[observations](../adrs/adr-0002-defender-decisions.md), [progress](../adrs/adr-0005-local-campaign-progress.md)
and [portable decisions](../adrs/adr-0006-portable-action-evaluation.md).
Record the extension of [shared sides](../adrs/adr-0007-shared-sides.md) in a
new decision. Preserve automatic passage when no explicit order was given. The
acceptance checks below cover the input, geometry and release.

## Constraints

Only confirmed orders spend action points (AP). Keep old keyboard and sign
controls, menu scrolling, reserve protection, sound, reduced motion and save
files working. No information about unseen occupants may appear in a preview.
Use the same battle state for players, defenders, routes, sight and replay. Do
not modify the user's desktop, change campaign balance or merge the stack. Keep
the existing preview URL and platform names.

## Tolerances (exception triggers)

Use one application pull request and the existing separate preview builder.
Count net lines added minus deleted per whole file independently with
`git diff --cached --numstat 99fd2b6` for the application and
`git diff --numstat 47e16ca..build-preview-20261228` for the builder. Exclude
ExecPlans only. Allow 4,500 net code lines for Rust, executable scripts,
behavioural tests and window checks including regression coverage across
rendering and simulation. Allow 500 net configuration lines for declarative
fixtures and the complete builder workflow, and 900 net documentation lines for
all other prose, including the decision and guides. Keep source files within
400 lines. Stop for approval before exceeding these limits, adding
dependencies, changing storage, replacing a concurrently updated release or
weakening a check.

## Risks

A second opening can erase the first. Check multiple leaves after camera
changes. A click on the panel can otherwise reach a target behind it. Consume
each event once, including disabled controls. Check fractional scroll events
and focus loss. A changed stack has different ancestry from the existing tag.
Save the old references, release metadata and files, check all new artefacts,
and use expected old identifiers when publishing.

## Plan of work and milestones

### M1. Mouse controls and preview

Start each behaviour with a failing test, implement the smallest passing change
and refactor under test. Share the output cycle between P and the wheel. Wheel
down advances and up reverses. Map Back to Page Down and Forward to Page Up.
Add a visible floor selector with unavailable directions disabled. Keep
settings, playback, dragging and order previews isolated.

Offer both turn controls and applicable actions when clicking the selected
operative. Give a one-time hint per landing per mission, including the return
journey. Use the existing crossing validation for stairs and ladders. Label the
direction and cost of each action. Revalidate on confirmation. Manual door
orders cost 4 AP each from either adjacent cell. Leave the leaf in its ordered
state until explicitly changed. Crossing an already open door costs an ordinary
step. Keep automatic opening and closing through closed doors.

Document the controls in the game and guides. Exercise real pointer input under
a private display, inspect captures and run the gates. Publish a draft above
[pull request 30](https://github.com/leynos/ghostnyan/pull/30) and attach it to
stack 11. Qualify and refresh the preview from the exact passing commit. Record
hosted results on the pull request.

## Verification plan

Model an input as a transition from a screen, a gesture and a battle state.
Inspecting or cancelling leaves the battle unchanged. A crossing can only walk
to the linked destination. A door command changes one shared side and charges
once, preserving reserved AP. Replaying the same orders reconstructs the same
doors, observations and resources. Check normal, blocked, stale and
insufficient-AP cases, both travel directions, both sides of a door, multiple
doors and skipped animation. Use named Rust tests, a behavioural scenario and
actual window input. The small control sets and existing route checks suit
executable tests. No new mathematical assumptions require formal proof. Trust
native event delivery and check the available desktop backend with a private X
server.

## Concrete steps and acceptance

From the repository root on the pinned toolchain run the following commands.
The window check needs Xvfb, xdotool and ImageMagick. Use an isolated profile.

```sh
make fmt
make check-fmt
make lint
make test
make test-ui
make test-workflow-contracts
make typecheck
make markdownlint
make nixie
make rust-audit
make test-campaign-window
cargo test --locked --lib --no-default-features
cargo build --release --locked --example tenement
target/release/examples/tenement replay-check
target/release/examples/tenement city-check 1 0 < tools/preview/night/tenement.inputs
```

Expect successful gates, unchanged automatic routes and a win in the recorded
mission. Inspect the panel at both ends of a flight and beside a door. Confirm
that a wheel reversal restores the setting and that either floor control
changes only the viewed floor. Build Linux and Windows on x86-64 and Arm64 via
`.github/workflows/preview-20261228.yml` on the builder branch. Verify the
source, architecture, pilot outcomes, notices and checksums. Read back both
references and all six assets from the published prerelease.

## Idempotence and recovery

Repeat window tests with fresh saves. Keep the previous published files and
references until qualification succeeds. On partial publication, restore only
the affected release objects from the saved copies after checking their current
identifiers. Leave unrelated worktrees and branches intact.

## Interfaces and dependencies

Use existing winit events and pixels drawing, the game control layer, the
battle command log and the existing door art and audio. Keep input state out of
the simulation. Record durable door state in the battle for the lifetime of a
mission. No new service or save schema is required.

## Progress

- [x] 2026-12-28 21:51 UTC. Surveyed controls, geometry, release and tests.
      The unchanged checkout passed all nine local gates and 480 tests.
- [x] 2026-12-28 21:53 UTC. Approved the controls and preview refresh.
- [x] 2026-12-28 22:17 UTC. The private X11 window passed both winning
      routes, including fast scroll reversal and all four new local orders.
- [x] 2026-12-28 22:26 UTC. The direct evaluator passed 496 library tests.
      All 4,959 recorded matches kept their outcomes and fingerprints.
      Captured both landings and both door orders in the private window.
- [x] 2026-12-28 22:27 UTC. Documented the controls, the window test and
      [explicit door orders](../adrs/adr-0009-explicit-door-orders.md).
- [x] 2026-12-28 22:36 UTC. All nine gates passed, with 522 tests. The
      direct evaluator passed 510 tests and Clippy. The desktop test
      completed both operations again after the rendering fix.
- [ ] Stack the draft and qualify the four downloads against the source
      commit. Record the run and publication checks on the pull request.

## Surprises and discoveries

The old door animation has no lasting simulation state. Explicit opening
affects both the field of view and the cost of later paths.

The X11 window test advanced two settings on one wheel click. An input trace
showed a raw press and release, each producing the same line delta with a
modifier update beforehand. Filter only the matching release. Check the result
against **P** and against rapid changes of direction.

A guard at a far landing with an empty player rifle produced a reload hint.
Price the crossing with the movement rule before dispatching any attack or
selection. Both an ally and a guard now obstruct a landing.

Adding open sides to every recorded frame changed all existing digests despite
identical outcomes. Include the set in frame equality but omit an empty set
from the diagnostic representation. A mutation test detects a missing open
side. The pilot, holdout and opening series now match the preceding commit byte
for byte.

A cutaway with an empty intermediate storey dimmed the door twice and the
adjoining wall once. Count visible floor passes when shading a moving or open
leaf. Eighteen cases cover three designs, both axes and three depths, including
restoring the original colour and depth when the door closes.

## Decision log

2026-12-28. Keep the floor selector outside the operative panel so browsing
costs nothing and the player can always distinguish looking from climbing.

2026-12-28. Cache the quote for the duration of the menu, then revalidate on
confirmation. Apply the old automatic crossing to closed leaves only. Keep
partial wheel travel local to one gesture, screen and input mode.

## Outcomes and retrospective

The game and private window exercises cover the requested gestures. The
campaign survey checks both ends of every stair, ladder and door across all 29
missions. A separate replay check detects lost open doors. Neither the campaign
save format nor the keyboard shortcuts changed. The hosted build and download
checks require the final source commit.

## Revision note

2026-12-28. Initial draft includes the additional clickable floor controls.

2026-12-28. Approval covers the proposed directions and manual door state.

2026-12-28. Added the input findings, replay compatibility check and window
evidence after implementation.

2026-12-28. Recorded the cutaway correction and the final local checks.
