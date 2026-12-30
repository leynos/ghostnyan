# Diagnose an unexpected order

Use a fresh task directory for `out` under the repository scratch convention.
From the repository root the following captures do not open a window or a
player profile. They require `jq` for inspection.

```sh
set -eu
: "${out:?set out to the task directory}"
cargo build --locked --release --example tenement
game=target/release/examples/tenement
for scene in shield early
do
  "$game" city-explain 1 0 < "tools/preview/night/$scene.inputs" \
    > "$out/$scene.json" 2> "$out/$scene.log"
  jq -c '.[] | select(.slot == 5) |
    [.turn,.gun,.proposed.shoot,.admitted.shoot,.removed.shoot,.chosen]' "$out/$scene.json"
done
```

For the original shield fixture, the first two lines come from `shield` and the
last from `early`.

```jsonl
[1,true,4,4,0,{"Shoot":3}]
[2,false,4,0,4,{"Report":6}]
[1,false,4,0,0,{"Report":6}]
```

Each line is a separate JSON value. If commands or the map have changed,
inspect the log for a rejected command, wrong target, or a different sight line
before changing the expected result. The early control has zero eligible shots
throughout. It cannot demonstrate the retraction of an existing offer.

## Locate the first mismatch

- **Proposed count changed.** Inspect current visibility and the exact
  decision boundary. Check the input stream and map seed before changing a join.
- **Wrong admitted set.** Inspect actor keys, enabled deltas, stale scores,
  and the accumulated set after every step. Compare with the direct scan.
- **Eligible but never chosen.** Inspect the deduplicated intent list,
  continuation bounds, stable ties, and temporary ownership of a tile. The
  ledger compares the actor's current rows with those at its last completed
  decision. A removal followed by reinsertion can disappear from this net
  count. Speculative bids may update facts before that actor acts.
- **Chosen without an effect.** Inspect the cursor, reaction, current
  occupancy, and equipment at execution. Separate a cancelled shot from a
  hidden event. Compare the private tape with the visible sequence.

## Measure the right interval

Build once per feature selection and record the executable identity, host,
evaluator, and workload. Separate cold deployment, generation of facts, the
join and consolidation, ranking, and commit. Feed identical histories to the
two evaluators and establish result equality before timing. Include unchanged,
sparse, and wholesale updates. Report sample count, median, tail, and input
cardinalities. Time enough repetitions to exceed timer resolution.

`audit 9` measures a compact encounter with recording and exhaustive audit.
Playback omits planning. Subtracting these times cannot isolate DBSP cost. A
comparison of Windows direct evaluation and Unix DBSP also changes the
platform. Earlier Feldera timings describe the old implementation. Keep
measurements separate from extrapolations.
