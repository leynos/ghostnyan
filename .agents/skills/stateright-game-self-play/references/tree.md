# Model the decision history

Read `examples/tenement/play/trials/tree.rs` beside `trials/mod.rs` and
`battle/record/survey.rs`. The model uses
[Stateright's Model contract](https://docs.rs/stateright/0.31.0/stateright/trait.Model.html).

## Build the model

1. Fix a scenario consisting of stage, seed, and patrol. The initial node
   deploys the battle with the empty history and checks its outcome.
2. Store a complete sequence of plans and its checked outcome or failure
   in each comparable, hashable node. Keep the Bevy world and retained DBSP
   facts outside the key. Rebuild them from deployment for each successor.
3. Offer Rush, Cover, and Blackout at live nodes below the phase bound.
   Append one plan, submit the normal squad orders, and resolve the opposing
   phase if the mission continues. A terminal node has no successors. A live
   leaf at the bound remains live. A failed replay is an invalid state.
4. Express successful validation as `Property::always`. Express extraction
   and the existence of a casualty separately as `Property::sometimes`. These
   witnesses may come from different histories. To require both on one path,
   write a joint predicate with any necessary history information.
5. Use the single-worker breadth-first checker and `StateRecorder`. Require
   completion, match the unique state count, and independently validate the
   visit log. Sort by depth and stable policy order. A discovery can be
   replaced, so cross-check its predicate and membership before choosing the
   shortest witness from the sorted, complete log.

## Validate the tree independently

Start a set with the empty history. For each sorted visit, remove the exact
history once and reject unknown or duplicate visits. For each open node add all
legal one-plan extensions. Require no missing histories at the end. A
successful witness alone cannot certify a full search.

With three plans and no early endings, the count through depth `d` is
`(3^(d+1) - 1) / 2`. At depth two the root, three children, and nine
grandchildren total 13. Enumerate this product directly, execute each script,
and compare the full result with the visit for that history. Early terminal
states legitimately shrink the tree. The implementation accepts depths one
through five, at most 364 histories. A negative result covers only this model,
deployment, action set, and bound.

```sh
cargo test --locked --lib -- play::trials::tree
cargo test --locked --lib -- reject_illegal_frames
```

If a branch fails, record the shortest reproducing prefix. Isolate the first
bad order with `Tape::through`. Replay checks the recorded consequences of the
order. Re-running the policy independently detects nondeterministic selection.
A policy can be wrong in exactly the same way on both runs, so retain
independent rule checks and a behavioural regression.

## Prevent silent state corruption

Reject a missing slot, off-floor placement, overlapping living units, invalid
reserve, heat, ammunition, duplicate package ownership, and premature victory.
For a reaction, compare the previous reserve, current reserve, and target with
the acting defender. Check discarded partial phases and pending notices. Start
from a genuine legal prefix, mutate one property at a time, and verify the
named failure. A catch-all replay mismatch alone leaves the particular
invariant untested.
