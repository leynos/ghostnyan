# Choose and maintain a DBSP circuit

Use the contracts in `examples/tenement/play/combat/mod.rs`. The two
implementations live beside it in `incremental.rs` and `direct.rs`. Read the
pinned `Cargo.lock` and local crate sources when changing operators. Keep
circuit handles with one deployed battle. Avoid global state shared between
tests, trials, or branches of a game tree.

## Event example

`Ballistics` builds a single-worker `RootCircuit`. It pushes one
`(power, armour, penetration, chance, roll)` tuple with weight +1, steps, and
consolidates `filter(hit).map(impact)`. No emitted value means zero damage. A
hit fully absorbed by armour can also deal zero. Preserve the roll if the user
interface needs to distinguish these cases.

For `(32, 6, 4, 70, 69)`, the roll is strictly below 70. Effective armour is
`max(0, 6 - 4)`, so damage is 30. The same shot with roll 70 misses. Check a
hit, miss, and hit in one session to catch accidental accumulation. A preview
can evaluate deterministic damage without consuming a roll.

The output is keyed by amount alone. Two simultaneous hits for 30 can
consolidate into one row of weight two. Reading the first amount would lose a
hit and its owner. Before batching, carry an event identifier and target
through the complete pipeline, account for misses, and specify how ordered
interrupts affect the batch.

## Retained relation example

A `Row` is `(actor, capability, payload, score)`. The current capability codes
are 0 for wait, 1 for shoot, 2 for step, and 3 for report. Payload encodes a
target or recipient in the first component, or a full tile for movement. Check
the decoder when introducing another action. An unrecognized kind can otherwise
fall through to wait.

Use sets for both `Facts.enabled` and `Facts.offers`. For each relation send
the old-only rows with weight −1 and the new-only rows with +1. Push both
deltas before a single step. Index offers by `required(row)`, index enabled
keys by `(actor, capability)`, and join to recover the full row. Integrate the
consolidated **changes** into the caller's active set. Commit the new input
snapshot only after success. A zero-row delta leaves prior matches intact.

Use this sequence to check a new key or invalidate a stale score. Assume two
fixed offers `A = (4, 1, (3, 0, 0), 97)` and `B = (5, 1, (3, 0, 0), 97)`.

1. Enable both guns and submit both offers. Expect `+A, +B`.
2. Repeat unchanged. Expect no delta and active set `{A, B}`.
3. Remove only `(5, 1)`. Expect `−B` and active set `{A}`, even though both
   offers still exist. A join by weapon alone fails here.
4. Change A's score to 96 and restore the second gun. Expect `−A, +A′, +B`.
   Counting slots alone masks a stale winner.
5. Remove offer B while its gun remains enabled. Expect `−B`. Remove the gun
   on the next step. Expect no further removal.

For set semantics, unexpected non-unit multiplicity indicates a broken
assumption. Diagnose duplicate keys, repeated insertions, or missed
retractions. The current implementation returns an error. Propagate step
errors. If a caller needs recovery after a partial update, rebuild from a known
committed state before retrying. Silently switching evaluators or retrying the
same deltas against uncertain state can double-apply changes.

## Independent checks

At each prefix compare the integrated result with a fresh scan of all offers
whose own key is enabled. Generate sequences of insertions, deletions,
unchanged steps, simultaneous changes, and independent actors. Retain the
smallest failing history as a named test. The two paths share `required`,
`hit`, and `impact`. Agreement cannot catch the same wrong predicate on both
sides. Add hand-calculated boundary cases and an observable battle outcome.
