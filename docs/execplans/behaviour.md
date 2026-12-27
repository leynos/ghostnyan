# Give Ghost Nyan defenders observable, replayable decisions

## Outcome and scope

Starting at gameplay PR #8, a player should see defenders react to what they
can know. A developer should be able to replay decisions without a window,
compare policies under the same seeds and reproduce a bad choice. Follow
[RFC 0001](../rfcs/rfc-0001-dbsp-behaviour.md), the
[game design](../design-doc.md) sections 3, 7 and 9, and the
[operation decision](../adrs/adr-0001-operation-geometry.md). Keep the existing
two-level example, Bevy units, A* routes and DBSP shots. Exclude network play,
campaign balance, training, a new shared crate and replacement artwork.

## Milestones and progress

Each milestone ends in one independently gated draft pull request on its
predecessor. Use the hexagonal architecture, Rust router, scratch and GitHub
stacks skills. Begin in the checkout with the pinned Rust tools and ALSA
development headers. Keep logs under a dated scratch task.

1. [x] Propose the behaviour rules and test contracts. Review them against
   the existing example with an independent reviewer. Record revisions.
2. [x] Extract domain commands, read models and optional recording at the
   boundary. Compare a headless extraction with the existing Bevy scenario.
   Preserve the outcome, AP, heat, rolls and order. Demonstrate replay.
3. [x] Drive live hostile actions with DBSP facts and deterministic ranking.
   Compare every incremental update with a reference evaluator on generated
   histories. Run a seeded player policy against defenders through the same
   commands and reproduce its trace.
4. [x] Restrict targeting to local observations. Exercise sound, last known
   positions and explicit reports across a switchable link. Two worlds with the
   same observations must yield identical intentions.
5. [x] Coordinate reservations and support. Demonstrate two defenders
   contesting a destination and replanning when the winner can no longer move.
   Check exclusive claims and order independence.
6. [x] Bound tactical search, prune safely, and compare with exhaustive
   tiny cases. Run instrumented self-play over campaign seeds, report work and
   utility loss, and replay an interesting decision in the game.

## Verification plan

For each code milestone start with a failing regression exercising the public
behaviour. Use rstest for examples, proptest for histories and the Skyjoust
rstest-bdd harness for in-game consequences. Run
`cargo test --locked --example tenement` before and after each change. Use
`cargo run --locked --example tenement -- play 1 0` for interactive inspection
or pass an output PNG path as the last argument for headless inspection. Verify
the changed behaviour through actual commands in each case. Record new CLI
examples alongside implementation.

Before each commit run
`make check-fmt lint test test-ui test-workflow-contracts` in order, then
`make typecheck markdownlint nixie`. Check the diff, push, verify the remote
head and base, then start the next branch. Retain draft status. Revert a layer
by returning to its parent branch.

## Decisions and tolerances

Keep the first implementation single-worker and sequential. Compare release
builds on the same host and seeds, separating initialization, action cost and
rendering. Record counts as well as timings. Reject hidden-information leaks,
illegal orders, divergent replay and unsound pruning. Stop to resolve a
conflict with the approved rules, a required new service or a change to the
public game format. A slower experiment may remain opt-in with evidence.

## Discovery and outcomes

The current hostile loop reads hidden locations. The existing movement oracle
and scenario provide an initial regression baseline. No production change
belongs in the proposal layer.

The owner approved all five code layers. The independent architecture review
found that a single end-phase command obscured enemy choices and that the
controller recalculated routes. Record each defender choice and return the
accepted route. Keep actor slots and borrowed boards inside the rules boundary.
Use a lethal snapshot for the interruption scenario because the current
reaction cannot select a component.

The first implementation uses an optional typed in-memory tape at the command
boundary. Exact slot snapshots replace a digest for seven units. This avoids
collisions and does no snapshot work during ordinary play. The headless replay
check covers all three opponent decisions and returns the accepted route to the
renderer.

The reactive policy joins equipment to observer-specific proposals. The
prototype has three hostile slots, so each refresh replaces just one slot's
facts. The reference scan checks the entire materialized relation after
arbitrary updates. Four seeded encounters compare every frame on repeat runs.

The observer tests moved a hidden operative after a noise event. Investigation
kept the same first step. A separate smoke fixture verifies that a preview can
propose a route that physical occupancy rejects without spending AP.

The rescue regression exposed a lost sighting. Onyx saw a guard before reaching
the first resident, then tried to cut across its corner on the second route.
Retain observed blockers until the next hostile phase or confirmed death.
Remembering a blocker grants no targeting information.

The conflict fixture gives both defenders the only empty approach. Removing the
shield drive between proposal and commitment restores the guard's retreat.
Grants last one decision. Replaying the resulting order requires no persistent
reservation state.

The planner uses two movement decisions on a frozen observed board. It
deduplicates identical moves and bounds progress even at stair links. The audit
compares the recorded evaluation with exhaustive continuation values. Use
`audit 9`, `audit 1` and `audit 0` with identical seeds. The first sweep showed
that an immediate extraction gave the defenders little opportunity. Pair each
run with a six-round delay. Visual inspection of a replay also exposed the
previous player-only phase label. Store the next defender in the frame and
reject repeated activations.

The in-memory demo reproduces a command prefix from a seed. It supports
headless frame export, with no persisted cross-version file format. The
single-worker implementation is a functional experiment. No release-mode speed
advantage over direct evaluation has been established.
