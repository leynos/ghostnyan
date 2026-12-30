# Reduce the branching factor without losing the question

First identify the search being reduced. A retained join filters one actor's
actions. The defender planner expands potential movement continuations.
Stateright explores whole squad plans across phases. Each has a different
notion of equivalence and a different oracle.

## Defender search

Read `examples/tenement/play/battle/planner.rs` and `battle/tactics/mod.rs`.
Only eligible choices reach the planner. Hide unseen coordinates before
generating choices. Collapse duplicate steps with the same future options to
their highest immediate score. A route that exposes a sensor, costs more action
points, or changes facing may need its own state.

The current continuation takes one further edge or stops. Its utility is 64
minus Manhattan distance and eight times the absolute floor gap. A normal edge
can improve that value by at most two. At a vertical link use 64 as a global
upper bound. Add the immediate score and prune only when the sum is strictly
less than the incumbent. Equality might reverse the deterministic intent
tie-break. A stair that crosses floors defeats a planar-only bound.

Keep a legal wait for a zero budget. Separate mathematically bounded prunes
from the **omitted** branches left by a cap. Nine expansions cover eight
neighbours plus one link only under the current board contract. Revisit that
limit after allowing multiple exits from a cell. Compare both score and winning
intent to a separate exhaustive enumerator on small generated boards with
obstacles, ties, missing abilities, and vertical shortcuts.

Use a fresh task from the main checkout. If a task already exists, set `out` to
its path and omit the creation step. Linked worktrees should use the main
checkout's sidecar via `git scratch create --root`.

```sh
set -eu
git scratch create active defender-audit --purpose "Compare compact search limits"
out=../ghostnyan.scratch/active/defender-audit
cargo test --locked --lib -- play::battle::planner
cargo build --locked --release --example tenement
game=target/release/examples/tenement
sha256sum "$game" > "$out/game.sha256"
for budget in 9 1 0
do
  "$game" audit "$budget" > "$out/audit-$budget.csv"
done
sha256sum --check "$out/game.sha256"
```

Check that all three datasets have the same complete input matrix before adding
up work. Run this in the same shell. The zero budget is a negative control for
these encounters.

```sh
python3 - "$out" <<'PY'
import csv
from itertools import product
from pathlib import Path
import sys

expected = set(product(range(1, 30), range(3), (0, 6)))
fields = "candidates routes expanded pruned omitted regret".split()
for limit in (9, 1, 0):
    with (Path(sys.argv[1]) / f"audit-{limit}.csv").open(newline="") as stream:
        rows = list(csv.DictReader(stream))
    keys = {(int(r["mission"]), int(r["seed"]), int(r["hold"])) for r in rows}
    if keys != expected or len(rows) != len(expected) or any(int(r["budget"]) != limit for r in rows):
        raise SystemExit(f"invalid or incomplete audit at budget {limit}")
    totals = {name: sum(int(row[name]) for row in rows) for name in fields}
    print(limit, len(rows), totals)
    if limit == 9 and (totals["omitted"] or totals["regret"]):
        raise SystemExit("exact search omitted work or lost utility")
    if limit == 0 and (totals["expanded"] or min(totals["omitted"], totals["regret"]) <= 0):
        raise SystemExit("zero budget did not expose a costly omission")
PY
```

The `trial-*` commands have no budget override. They use the battle default of
nine and reject incomplete defender search in checked outcomes. The `audit`
command supplies the override on compact boards. A comparison on expanded
boards would need a separate instrumented experiment.

These compact audits cover 29 maps, three seeds, and two schedules per budget.
Check candidates, routes, expansions, safe prunes, omissions, and regret
alongside setup, play, and replay timings. Counts include speculative bids.
Regret means exhaustive score minus selected score. Zero regret can still hide
a different tie winner. A lower budget that performs well on a sample has no
general optimality guarantee. Keep approximations out of the exact scorebook.

For example, on the compact campaign at the fieldwork milestone, budgets one
and nine each expanded 142 continuations and safely pruned 5,043 across 174
games. Budget zero omitted 145 continuations. The resulting utility gap was
9,437 across 67 games with positive regret. The number of candidates also
changed because different decisions led to different states. To isolate one
decision, replay the common prefix and feed the same observations to each
planner. Never interpret the difference between two whole-match counts as the
savings at one identical board.

## Whole histories

The existing tree enumerates all live extensions up to its bound. Shorten the
bound or define a smaller plan set only when the claim narrows with it.
Terminal branches can stop. A casualty alone does not imply defeat. Dropping a
losing-looking branch could destroy the only witness for a safety property. An
unvisited branch is unknown.

Before merging states, construct two histories with identical positions and
different ammunition, reserves, random states, door state, or contact memory. A
later shot may be legal in only one. A sufficient equivalence must preserve the
checked predicates, available actions, and corresponding successors under every
future action, including the remaining depth. Two independent-looking orders
may compete for a tile or consume the same random stream. Prove the commutation
assumptions before suppressing an order permutation.

If proposing a reduced checker, retain the full-history reference model.
Compare reachable predicates, shortest witness depths, and successor sets after
expansion on small products. Record visits per depth, terminal counts,
duplicates, memory, elapsed time, and every excluded branch by reason. A new
quotient model needs its own completeness test. The current log checker
deliberately rejects missing histories.
