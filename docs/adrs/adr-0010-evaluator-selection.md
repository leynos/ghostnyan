# ADR 0010: Select the combat evaluator by feature

## Status

Accepted on 2026-12-29. Supersedes
[portable action evaluation](adr-0006-portable-action-evaluation.md). Use
in-memory DBSP by default on every supported target.

## Date

2026-12-29.

## Context and problem statement

Feldera's storage code required Unix interfaces. After the switch to
[in-memory operators](adr-0008-in-memory-dbsp.md), Windows still rebuilt the
entire set of eligible orders at each decision. Its test builds also skipped
the comparisons between the two evaluators. The in-memory operators use
ordinary Rust collections and require no platform services.

## Decision outcome

The default `dbsp` Cargo feature selects the incremental equipment join and the
single-shot filter on every target. Building without that feature selects the
direct evaluator. The game and the replay driver share the selection. Neither
changes evaluator after an error.

Keep the private `FireControl` and `ActionJoin` ports. The battle owns the
rolls, facts and ordered result. For example, disabling one rifle retracts the
matching shots and leaves another guard's choices intact. Both implementations
use the same equipment key, hit threshold and damage rule.

## Verification

Compare the selected default evaluator with the direct reference after each
step in generated histories. Valid inputs produce identical results. An
incomplete previous result distinguishes the selections. The incremental join
rejects a missing retraction before changing any row. The direct scan rebuilds
the result from current facts alone.
