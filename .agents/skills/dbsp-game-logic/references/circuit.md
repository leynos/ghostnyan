# Choose and maintain a DBSP circuit

Read `examples/tenement/play/combat/mod.rs` and
[ADR 0008](../../../../docs/adrs/adr-0008-in-memory-dbsp.md). The default
`dbsp` feature selects two specialized in-memory operations in
`combat/incremental/mod.rs`. The direct evaluator in `combat/direct.rs`
recomputes the join. Keep each battle's facts and ordered output in its own
`battle/tactics/mod.rs` state. A trial or replay starts from fresh state.

## Event example

`Ballistics` consumes one `(power, armour, penetration, chance, roll)` event of
weight +1. Filter it through `hit` and apply `impact` only to a hit. The output
of one step has at most one value, so an `Option` suffices. An empty output and
a hit fully absorbed by armour both yield zero. Preserve the roll if the
interface needs to distinguish them.

For `(32, 6, 4, 70, 69)`, the roll is strictly below 70. Effective armour is
`max(0, 6 - 4)`, so damage is 30. The same shot with roll 70 misses. Check a
hit, miss, and hit in one session to catch accidental accumulation. A preview
can evaluate deterministic damage without consuming a roll.

The battle retains the target until it applies the result. If you batch two
hits for 30, the amount alone cannot tell you who took each hit. Carry the
event and target identifiers through the pipeline, account for misses, and
specify how ordered interrupts affect the batch before changing the input
contract.

## Retained relation example

A `Row` is `(actor, capability, payload, score)`. The current capability codes
are 0 for wait, 1 for shoot, 2 for step, and 3 for report. Payload encodes a
target or recipient in the first component, or a full tile for movement. Check
the decoder when introducing another action. An unrecognized kind can otherwise
fall through to wait.

Use sets for both `Facts.enabled` and `Facts.offers`. A removed row has weight
−1 and an inserted row has weight +1. For one step, form the change in the
eligible set in two parts.

1. Join changed offers to the **previous** enabled keys using
   `required(row)`. Retain each matching row's signed weight.
2. For each changed key, look up **current** offers with that actor and
   capability. `offers_for` uses the lowest and highest possible payloads and
   scores as inclusive bounds. Add the key's signed weight to each matching row.

Discard zero weights. Removing a gun and its offer together retracts the old
match once in step one. Adding an offer while removing its gun contributes +1
in step one and −1 in step two. Applying just the first change would admit an
impossible shot. Using the old offers in both steps would miss a gun and offer
arriving together.

The range lookup limits the work of a changed equipment key. The caller still
constructs the input sets and compares them with the previous sets. Count those
costs when deciding whether an incremental join helps.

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

Validate all non-zero changes before touching `active`. An insertion must have
weight +1 and be absent. A retraction must have weight −1 and be present.
Return an error on the first violation, leaving both the previous facts and the
entire active set unchanged. Commit the new facts after the join succeeds, even
if the output did not change. Test an inconsistent set that contains the first
match and lacks the second. Partial application would incorrectly remove the
first.

## Independent checks

At each prefix compare the integrated result with a fresh scan of all offers
whose own key is enabled. Generate sequences of insertions, deletions,
unchanged steps, simultaneous changes, and independent actors. Retain the
smallest failing history as a named test. The two paths share `required`,
`hit`, and `impact`. Agreement cannot catch the same wrong predicate on both
sides. Add hand-calculated boundary cases and an observable battle outcome.
