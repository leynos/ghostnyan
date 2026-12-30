# RFC 0001: DBSP behaviour

## Preamble

- **RFC number:** 0001
- **Status:** Proposed
- **Created:** 2026-12-27

## Summary

Give each defender a view of its surroundings and a reason for each action.
Maintain tactical facts with incremental dataflow (DBSP). Rank feasible orders
in Rust, commit one validated action and reconsider after every consequence.
Let a player, a test policy and a demo replay drive the same operation.

## Problem

A patrol should search the stairwell where it heard footsteps. Following
Copper's actual position through a wall would defeat stealth. A recording
should explain what the patrol knew, how it valued cover and which order it
committed. Exploring alternative moves must preserve the live game.

## Current state

[The phase loop](../../examples/tenement/play/battle/phase.rs) ranks every
living operative by visibility and true distance. It can route directly to a
hidden unit.
[Ballistics](../../examples/tenement/play/combat/incremental/mod.rs) applies the
[in-memory DBSP filter](../adrs/adr-0008-in-memory-dbsp.md) to one shot per
step. Bevy stores the units. The controller mixes keys, selection, sound and
animation with order execution.
[Lille's movement circuit](https://github.com/leynos/lille/blob/8ac3628/src/dbsp_circuit/streams/behaviour/decide/mod.rs)
joins targets, positions and fear. Combining movement vectors works there.
Here a step and a shot are mutually exclusive at one decision point.

## Goals and non-goals

Support reactive defenders, partial information, coordinated movement, bounded
deliberation and deterministic self-play. Preserve the
[prototype](../adrs/adr-0001-operation-geometry.md) deadline and one action per
defender for the initial experiments. Full enemy AP parity, online learning and
simultaneous joint planning are separate changes.

## Proposed design

### Command and observation boundaries

Keep pure value types for stable actor slots, tiles, equipment, commands,
facts, candidates and outcomes. Bind Bevy entity handles to slots in the
application. A command carries the actor and all choices needed to resolve it.
Preview queries are free. The application validates a command against the
current battle, resolves any permitted interruption, rechecks legality, then
applies the surviving action. A rejected command cannot advance a roll or spend
points. A reaction already resolved remains spent.

Expose a read-only projection to each policy. Separate an omniscient developer
trace from the projection and player feedback. Use a synchronous, optional
observer at command boundaries. A recorder can receive mission, seed, rules
revision, sequence, actor, intent, outcome, rolls and state digest. Animation
timing and camera changes belong to the demo adapter. A headless match must not
load graphics, audio or a wall clock. Keep frameworks out of the scoring and
search functions. Do not allocate a trait object per actor or invoke a callback
per tile.

### Recording and execution

Model the phase as a sequence of choices. Ending the player phase opens
defender slots in deployment order. Record each slot and choice, including
wait, independently of the policy. Resolve the ordered reaction, shot, damage,
drop, arrival and terminal events under their parent command. A lethal snapshot
cancels the pending attack. Recheck shooter, weapon, target and sight before
firing. An interrupted attack consumes its opportunity. An arrival reaction
leaves the completed step in place. Return the committed route for animation.
The controller must not repeat A* to reconstruct it.

Keep a plain unit value behind a Bevy component wrapper. Pass the board by
reference. Use typed commands for utilities and attacks with explicit aim and
output. The application translates results to presentation cues. Use a generic
event sink with a no-op implementation. Disabled tracing must skip hashing and
formatting. A recorder reports failures separately from committed orders so a
failed write never repeats an action. Compare canonical state in slot order,
including knowledge, claims, phase cursor, reaction availability and random
stream state. Exclude framework handles and cached views. A replay consumes
recorded choices and verifies their consequences, including ordered rolls, at
each step.

### Reactive decisions

After movement, damage, power changes and phase transitions, publish changed
facts to one circuit per match. Key by observer and stable identity. Replace a
fact by retracting its old tuple with weight minus one and inserting the new
tuple with weight one. A step with no changes retains previously materialized
candidates. Apply negative output weights as well as insertions. Clear all
state on mission restart.

Join capabilities, contacts, range and available routes to derive feasible
actions. Remove invalid candidates before scoring. A disabled gun excludes
shots and a broken drive excludes movement. A powered-down loader waits. Use
bounded integer utility contributions and a total order by descending utility,
then actor, action kind, target and tile. Always offer wait. Record
contributions only when requested. Choose again at the next legal decision
point. Never execute a retracted candidate. An independent full scan must
produce the same relation as integrated changes after every step, including
repeated replacements and deletions.

### Perception and reports

Only the sensor stage reads world truth. Sight confirms a tile, noise
identifies a region, loss of sight leaves a dated last contact and expiry
removes it. A guard with no contact holds or patrols. An investigator aims at a
remembered location. Share an observation only through an explicit
communication action on a working link. Power loss stops new reports and
preserves delivered memory. Include source, observation tick and recipient so
retransmission cannot refresh stale intelligence. The policy's route query sees
known obstacles. Validate the next edge against actual occupancy at execution.
A failed physical step can reveal an obstruction. Include the two side cells of
a diagonal in this rule. The current omniscient viewer is a developer view. In
player mode use a shared redacted projection for sprites, hit testing, bars,
feedback and routes. A policy never receives the developer trace or future
random draws.

### Coordination

Represent conflicts as edges between agents whose proposed orders compete for a
tile or protect the same approach. Resolve independent groups separately. For
the first version use stable sequential claims. Grant an exclusive destination
once, recompute the losing agent's alternatives and release on cancellation,
incapacity, completion or phase end. Reward supporting a threatened ally where
a weapon or shield still functions. Use only information known to the
participating agents. Avoid enumerating the Cartesian product of all agents'
options.

### Search and pruning

Maintain per-agent movement costs and visible firing opportunities separately.
Bind weapon, mode and target only for reachable, affordable combinations. Keep
A* in Rust. Check hard constraints before path refinement. Cache only within
one knowledge revision. Factor independent choices before considering
combinations.

Use a bounded Rust planner with immutable snapshots or small overlays. Keep the
live circuit, random stream and Bevy handles outside branch state. Evaluate a
short continuation, commit the first action and replan. Compare equivalent
states only with the same actor knowledge, objective, position, facing if
modelled, inventory, hazards, time and future options. Discard a dominated
label only when its replacement can reproduce every continuation with equal or
better value. More AP alone proves nothing when the route reveals information.
A conservative first rule collapses exact duplicate successors. An admissible
upper bound may discard branches strictly below the best complete value.
Preserve tie-breaking at equality.

Bound approximate search by deterministic expansion count. Keep a legal
incumbent even at zero budget. Report omissions separately from proven prunes.
Compare the chosen value with exhaustive search using identical horizon, legal
actions and scoring. Their difference is regret. Keep selective lookahead and
smaller action sets for low-priority actors behind measured policy settings.
Never use elapsed time to choose a replay action.

## Requirements

### Functional requirements

- A live encounter, self-play and playback use the same validated orders.
- A guard cannot respond to unobserved movement. Identical evidence and
  policy state yield identical decisions up to the next observation.
- A reaction cannot recurse. Reserve and cooling cannot spend the same AP.
  A replacement policy cannot grant another activation.
- A trace mismatch identifies the first divergent sequence. Missing input
  or a truncated run cannot silently become a successful mission.

### Technical requirements

Use a headless driver with interchangeable deterministic policies. Record both
sides' choices, outcomes, terminal reason and seeds. A round cap and a decision
cap bound every run. Include policy identity and parameters. Keep a compact
reproduction on failure. Replay decisions without consulting the original
policy. Seeded choices are explicit and independent of combat rolls. Compare
paired matches with exchanged policies only where roles are compatible. Split
results by mission, seed, outcome and policy.

Use the 29 venues as a workload. Count input changes, generated and retained
candidates, A* calls, expanded nodes, proven prunes and budget cuts. Compare
cold setup and warm decision latency separately against a direct evaluator,
with recording disabled and enabled. Measure the same release binary, hardware
and seeds. Report median and tail latency. Do not infer a speed advantage from
using DBSP.

Separate fixed-count paired trials from early-exit counterexample search. Keep
every terminal result, including cap exhaustion. Compare the full scan,
factorized generation and bounded lookahead separately. Record median, 95th and
99th percentiles, peak candidate counts, mean and worst regret and missed
decisive actions. Do not report a speedup from a smaller search horizon.
Require a fixture where a safe prune actually reduces expansions. Retracting a
winner must restore the runner-up. Histories converging on identical inputs
must match a freshly built circuit.

### Verification

Use proptest to generate legal command prefixes, invalid targets, sensor loss,
duplicate events and alternating power changes. Shrink failures and retain
minimal examples. Check full recomputation against incremental outputs, replay
against each committed state, and safe pruning against a tiny exhaustive
oracle. Perturb hidden positions while holding observation histories fixed.
Compare decisions and player-visible explanations. Vary input insertion order
to expose accidental tie-breaking.

Run executable Given/When/Then scenarios through the existing Skyjoust Bevy
harness. Each scenario begins with a positive control.

| Given                   | When                         | Then                                  |
| ----------------------- | ---------------------------- | ------------------------------------- |
| A rifle can fire        | A reaction kills the shooter | The planned shot spends no ammunition |
| A sighted scout         | She moves behind a wall      | Search uses her last sighting         |
| A working report link   | Power fails                  | Old reports persist and new ones stop |
| Two valid approaches    | Both guards claim one tile   | Only one enters and the other replans |
| A legal extraction      | The same commands replay     | Each digest and the result agree      |
| A small exhaustive case | Exact pruning runs           | The value and stable winner agree     |

_Table 1. Observable outcomes for defender decisions and replay._

Use a finite choice driver inspired by Loom's replay discipline. Explore orders
and choices directly. Thread scheduling tools apply only to actual concurrency.
The
[expanded trial model](../adrs/adr-0004-paired-trials-and-bounded-histories.md)
uses Stateright to retain complete histories of up to five choices. Coalescing
these histories into canonical snapshots would require showing that the key
preserves every future-relevant fact. See the
[worked comparison](../self-play.md) for a three-round witness, the executable
shield scenario and the independent fixed-count trials.

## Compatibility and migration

Follow the [execution plan](../execplans/behaviour.md). First preserve current
outcomes while separating inputs and observation. Enable new behaviour in the
playable example one milestone at a time. Keep the cinematic maps unchanged.
Version traces before changing rules and reject unknown revisions. Retain the
reference evaluator as a test oracle.

## Alternatives considered

A direct Rust evaluator offers a simple baseline for small encounters. A single
DBSP circuit containing the speculative search tree would retain large
intermediate products and complicate rollback. A behaviour tree per actor gives
designers explicit sequencing but would duplicate shared perception and
coordination work without a common fact layer.

## Open questions

How long should a remembered noise influence a search? How much regret is
acceptable for each difficulty? Which maps justify incremental maintenance over
a full scan? Resolve these with paired encounter reports.

## Recommendation

Start with the smallest circuit whose output changes an actual hostile order.
Require observable game effects, replay and reference agreement before
increasing planning depth.
