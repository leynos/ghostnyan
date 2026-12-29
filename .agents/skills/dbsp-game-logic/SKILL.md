---
name: dbsp-game-logic
description: >-
  Implement or debug incremental in-game rules with DBSP, including
  actor-specific NPC eligibility, retractions, shot resolution, pruning
  combinatorial thickets in joins, and parity with direct Rust evaluation.
---

# DBSP game logic

Start with a decision the player can observe. For example, a shield operator
with a broken rifle can still radio a sighting. Identify the actor, observation
boundary, changing facts, resulting order, and who may learn the outcome.

## Choose the computation

- Use an **event** for a single resolved attack. Evaluate the supplied roll
  once. Ghost Nyan uses `FireControl` for this deliberately small example.
- Use a **retained relation** when a change can invalidate many offers. Join
  proposals to the owning actor's working equipment via `ActionJoin`. For the
  weighted update and a worked failure, read
  [the circuit walkthrough](references/circuit.md).
- Keep pathfinding, ordering, reaction windows, and random draws in their
  existing owners. For a tiny one-off predicate, measure the direct operation
  before committing to a circuit. Step at the relevant input boundary,
  independently of rendering. One activation may include several speculative
  joins before committing a single order.

## Follow one decision through Ghost Nyan

Paths below start at `examples/tenement/play/`. Read
[ADR 0002](../../../docs/adrs/adr-0002-defender-decisions.md), the
[evaluator selection](../../../docs/adrs/adr-0010-evaluator-selection.md), and
the [in-memory operators](../../../docs/adrs/adr-0008-in-memory-dbsp.md) before
changing the boundary.

1. Identify current sightings, friendly blockers, remembered contacts, and
   reports in `battle/intel.rs`. Memory may drive investigation. Generate a
   shot only from present sight. Hold evidence fixed and move a hidden target
   to check that privileged coordinates cannot influence the choice.
2. Build offers in `battle/tactics/mod.rs` from that evidence. Preserve
   unchanged slots when refreshing the actor. Bind both slot and capability in
   `combat/mod.rs`. Keep the direct scan and incremental join in agreement.
3. Rank eligible rows for this slot. Keep the highest immediate score for each
   equivalent intent. Revisit equivalence when route, facing, or a discovery
   can change subsequent choices. Preserve stable ties in `battle/planner.rs`.
4. Arbitrate contested steps in `battle/team.rs`. Discard temporary claims and
   check physical occupancy, phase cursor, and live equipment again in
   `battle/phase.rs`. A reaction can invalidate an admitted shot. Mutate the
   Bevy battle only through the normal command path.
5. Keep private decisions separate from `battle/witness.rs` events. A viewer
   can know a hit without seeing the shooter. Record acknowledged orders and
   consequences in `battle/record/`. Playback must bypass defender search.

For growing joins and repeated paths, read
[how to prune a combinatorial thicket](references/pruning.md) before limiting
offers or suppressing duplicates.

## Demonstrate the change

From the repository root on Windows or Unix, run the relevant comparisons.

```sh
cargo test --locked --lib --features dbsp -- play::combat
cargo test --locked --lib --no-default-features -- play::combat
cargo test --locked --lib --features dbsp -- play::battle::tactics
cargo test --locked --lib --features dbsp -- fire_control
cargo test --locked --lib --no-default-features -- fire_control
```

Require a non-zero count for each intended filter. The default build compares
the incremental evaluator with the direct reference. Both builds check how the
selected join handles incomplete prior results. Use
[the trace recipe](references/trace.md) for a stale decision, a change to
scoring, or a claim about speed.

Report the data that changed, the admitted and withdrawn actions, the chosen
order, and an independently checked effect. State the build selection, seed,
and whether the result concerns one event, a history, or a population.
