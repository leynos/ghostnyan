# ADR 0006: Portable action evaluation

## Status

Superseded by [ADR 0010](adr-0010-evaluator-selection.md) on 2026-12-29.

Accepted on 2026-12-28. Keep the incremental circuits on Unix and use the
equivalent finite operations on Windows. This amends the implementation choice
in [ADR 0002](adr-0002-defender-decisions.md).

[Amended by ADR-0008 (2026-12-28)](adr-0008-in-memory-dbsp.md).

## Date

2026-12-28.

## Context and problem statement

The [campaign](adr-0005-local-campaign-progress.md) needs a working binary on
platforms with different storage conventions. The
[DBSP 0.98 storage module](https://docs.rs/crate/dbsp/0.98.0/source/src/storage/dirlock/mod.rs)
imports Unix file descriptors and metadata even for an in-memory circuit. The
compiler must resolve those imports before the game can run on Windows.

## Decision outcome

Select two operations at compile time in
[the combat module](../../examples/tenement/play/combat/mod.rs). Enable the
`dbsp` Cargo feature by default and include the dependency on Unix targets
only. The direct evaluator also builds on Unix with `--no-default-features`.
There is no change of implementation in response to a failed circuit step.

- `FireControl` consumes one event. Apply the same exclusive hit threshold and
  armour function in both implementations. A miss returns zero damage.
- `ActionJoin` admits proposals matching an enabled pair of actor and
  capability. DBSP integrates the signed changes. The direct path replaces the
  eligible set by scanning the current offers. Both produce the same ordered
  set for ranking, observation and recording.

Keep both contracts private to the tactical engine. Only the battle and its
tests drive them. Keep observation, action generation, search, random draws and
phase advancement in their existing owners. Both executables use the same
selection. Windows uses the same profile format and mission sequence.

## Known risks and limitations

A new input key or damage rule could make the two evaluators disagree. Share
the key and predicate, compare both on generated histories and run the
[paired pilot](../self-play.md) with each selection. Keep the independent
boundary tests for the rules themselves. Direct trial timings cannot stand in
for DBSP performance. Reassess the selection if DBSP supports Windows.

## Amendments

[ADR 0008](adr-0008-in-memory-dbsp.md) replaces the Feldera runtime with
in-memory operations. The `dbsp` feature now selects those operations on Unix
without enabling an external dependency. Windows and Unix builds with default
features disabled retain the direct evaluator. The two operations still share
the same equipment keys, shot predicate and damage function.
