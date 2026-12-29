# ADR 0008: In-memory DBSP

## Status

Accepted on 2026-12-28. Amends the implementation of
[operation geometry and combat](adr-0001-operation-geometry.md) and
[portable action evaluation](adr-0006-portable-action-evaluation.md). The
platform selection and semantics of the
[defender decisions](adr-0002-defender-decisions.md) are unchanged.

[Amended by ADR-0010 (2026-12-29)](adr-0010-evaluator-selection.md).

## Date

2026-12-28.

## Context and problem statement

An operation feeds a single shot to a stream processor. We also need to
maintain eligible orders as defenders lose and regain capabilities. Neither
operation needs an HTTP server, object storage or durable checkpoints.

[Issue 16](https://github.com/leynos/ghostnyan/issues/16) tracks the audit
failure inherited from Feldera DBSP 0.98. A minimal application depending only
on version 0.401.0 still resolves affected versions of `cookie`, `h2`, `rkyv`
and `zstd-safe` with default features disabled. Cargo audits the lockfile
regardless of which paths the game exercises.

## Decision outcome

Specialize the two DBSP stream operations in the tactical engine. The battle
controls time, supplies the roll and owns the current facts. Keep the
implementation private to play and its tests. No background worker, general
circuit builder or serialized state is required.

- A shot has weight one and lasts one step. Filter it by the exclusive hit
  threshold and map a hit to damage. No row means zero damage. For example,
  rolls of 69, 70 and 69 at 70 per cent yield a hit, a miss and a hit. The
  battle must retain the target while consuming each result.
- A proposal remains eligible while its actor has the required capability.
  For each change, join the **change in proposals** with the **previous
  capabilities**, then join the **current proposals** with the **change in
  capabilities**. Additions have weight one and removals have weight minus one.
  Integrate the combined changes into the ordered eligible set. This counts a
  simultaneous change once. Removing a rifle and its offer together retracts
  the old match exactly once.

The second rule follows by expanding the difference of the new and old joins.
Terms for current offers joined with previous capabilities cancel. Test the
maintained set against a fresh join at every step, including no change,
replacements and changes affecting another actor.

## Consequences

Keep `make rust-audit` unchanged and audit the complete lockfile. Disabling a
platform feature would leave optional packages in that file. An unconditional
full scan would lose the incremental contract.

The specialized operations assume unique input rows and one shot per step.
Revisit the representation before introducing duplicate proposals or batched
fire. Include shot and target identifiers before consolidating a batch.
Existing Feldera measurements describe that implementation alone. Reassess the
runtime if more operators, storage or parallel execution become necessary.

## Amendments

[ADR 0010](adr-0010-evaluator-selection.md) makes both in-memory operations the
default on Windows as well as Unix. Their input contracts are unchanged.
