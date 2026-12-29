# Architectural decision record (ADR) 0002: Defender decisions

## Status

Accepted for the playable example.

[Amended by ADR-0006 (2026-12-28)](adr-0006-portable-action-evaluation.md).

[Amended by ADR-0010 (2026-12-29)](adr-0010-evaluator-selection.md).

## Date

2026-12-27.

## Context and problem statement

A hostile policy used to follow the nearest operative through walls.
[The game design](../design-doc.md) requires local knowledge and reserves.
[The behaviour proposal](../rfcs/rfc-0001-dbsp-behaviour.md) also needs
repeatable decisions with instrumentation that a live player can omit.

## Decision

Keep [the operation board](adr-0001-operation-geometry.md) authoritative.
Refresh each defender's evidence at decision boundaries. Join proposals against
capabilities in a single-worker DBSP circuit. Rank the current slot's resulting
actions in Rust. An activation buys one order. The circuit never advances the
battle or owns the random stream.

For movement, evaluate one further step or stop on the same observed board.
Collapse identical first steps to their best immediate score. Continuing from
the same position with unchanged evidence has identical options in this model.
Revisit this equivalence before adding route-dependent hazards, facing,
variable hostile action costs or discoveries inside a branch.

The continuation value starts at 64 and loses one point per Manhattan tile and
eight per floor from the goal. An ordinary step improves distance by at most
two. At a vertical link use the global ceiling of 64. Prune only when the
immediate score plus that ceiling falls strictly below the incumbent. Keep ties
for stable action ordering. Nine expansions cover eight neighbours and one
link. A smaller limit can omit a better action.

## Consequences

Observers can lose contact and routes can fail on confirmation. A claim exists
only during arbitration. A recorded command includes its actor, and the
defender sequence supplies the phase cursor. Replay verifies the consequences
of recorded orders and skips policy search. A new recording from the same seed
separately tests policy determinism.

The audit totals per-decision regret, including speculative bids. This measures
local utility loss. A win rate measures mission outcomes. Neither quantity
estimates the benefit of DBSP over direct evaluation. The example still
rebuilds small input sets and tests the incremental join against a direct scan.
Reconsider the cost before scaling to larger squads.

## Amendments

[ADR 0006](adr-0006-portable-action-evaluation.md) keeps this decision for the
default Unix build and specifies equivalent direct evaluation on Windows. The
ranking, activation and observation rules remain the same.

[ADR 0010](adr-0010-evaluator-selection.md) supersedes ADR 0006. The default
build now evaluates the same incremental join on Windows and Unix.
