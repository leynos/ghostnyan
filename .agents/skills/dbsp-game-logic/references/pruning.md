# Prune a combinatorial thicket before it grows

Separate three questions. What can this actor know? Which of those actions can
the actor legally take? Which legal actions are worth expanding? A mistaken
answer to the first two changes the rules. A heuristic answer to the third
trades decision quality for time.

## Place the query

1. Write a direct, exhaustive evaluator on a small board. Define equality for
   observers, eligible actions, tie order, winner, and committed effects.
   Decide whether rejected offers and their reasons are part of diagnostics.
2. Count rows per observer at each step. Measure fan-out across visible
   targets, weapons, modes, and reachable tiles. Include the cost of building
   the facts. An incremental join still pays for a full scan upstream if the
   caller rebuilds all opportunities.
3. Push stable, observer-local restrictions before high-cardinality joins.
   Derive target offers from live sight and potential steps from legal
   neighbours. Index by the keys that relate the facts. Avoid constructing
   every actor × target × tile × weapon and filtering the product afterwards.
   Keep cheap, independent action families in separate relations until
   arbitration.
4. Preserve invalidation. When a door changes, refresh every sight line that
   depends on it. For a key change, retract the old key too. Check a no-op step
   and the first subsequent change. Ghost Nyan retains other slots while
   selecting one actor. After a world change, `refresh_candidates` rebuilds the
   capability and offer relations for online defenders in slots 4–6. A defender
   must be alive, and slot 6 also needs its controller online.
5. Collapse alternatives only if successor options, evidence, costs, and
   tie behaviour are equivalent. Keep the best immediate score among equivalent
   first steps. Include a path-dependent hazard or orientation counterexample
   before extending the equivalence.

For example, filtering out every shot by a disarmed guard before the join can
preserve the order but destroys evidence that four targets remain in sight.
Keep offers and permissions separate when that evidence matters. Joining solely
on weapon can multiply offers when another guard arrives. A set at the end can
mask this error until the second guard loses its gun.

Try a two-actor counterexample. Offer each guard two shots. Both guards have a
working rifle. Joining by rifle type alone admits eight pairs instead of four.
Retract one guard's rifle. A join on the owning guard and component now admits
precisely the other guard's two shots. The bad join still admits all four, each
with weight one. Checking only the final count after the first step or applying
`distinct` would miss part of this failure. Check the signed withdrawals, the
retained opportunities and the next no-op step as well.

## Bound the remaining search

The current planner is Rust code downstream of the join. For a first step `p`,
the best continuation is to stop or take one further edge. Its score is
`64 - planar_distance - 8 * floor_difference`, using absolute distances. An
ordinary edge improves planar Manhattan distance by at most two. At a link use
the global ceiling of 64. Prune only if immediate utility plus the ceiling is
**strictly below** the current winner. An equal value can still win the tie. A
stair can beat a planar bound. A future bonus can invalidate both bounds.

Treat an expansion limit as a separate approximation. A fixed cap on offers
before the join can discard the only permitted shot. A cap after immediate
ranking can discard the best continuation. Retain a legal wait, count omitted
work separately from safe prunes, and aggregate work from speculative bids. For
a learned or heuristic ranking, start by reordering the exhaustive search and
check that the exact winner is unchanged before testing truncation.

## Check the reduction

Run `cargo test --locked --lib -- play::battle::planner`. Extend
`exact_ordering` with ties, vertical shortcuts, and blocked edges. Compare the
complete ordered winner to the exhaustive result on generated small boards. A
zero utility gap alone misses a different action with the same value. Use
`cut_counts` to prove the limit can bind. Compare the observed action under
identical evidence with and without an unseen enemy.

Collect input and delta sizes, peak intermediate rows, admitted rows per slot,
unique first steps, expanded, pruned, omitted, and score regret. Instrument
missing counters in the offline diagnostic path if needed. Separate counters
that already exist in `planner::Work` from new measurements. Recheck runtime
and paired outcomes with `$stateright-game-self-play` if the decision changes.
