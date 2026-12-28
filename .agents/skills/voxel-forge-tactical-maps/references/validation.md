# Validate geometry, navigation, and appearance separately

## Build and check the embedded map

Run from the root after installing a reviewed section. Set `vpython` and `out`
as in the entrypoint. Use the repository build prerequisites.

```sh
"$vpython" tools/test_sculpt.py
"$vpython" tools/test_partitions.py
cargo test --locked --lib -- play::board::tests
cargo test --locked --lib -- play::battle::door_tests
cargo test --locked --lib -- play::district::towers::tests
cargo test --locked --lib -- play::motion::tests
cargo test --locked --lib -- play::motion::crossing_tests
cargo build --locked --release --example tenement
game=target/release/examples/tenement
uv run tools/test_atlas.py
"$game" city 1 0 "$out/opening.png" 10
```

For a complete comparison use `uv run tools/atlas.py "$out/atlas" --city` with
`--game "$game"`. The expanded atlas uses seed zero. The omniscient export
serves inspection only. Keep diagnostic information out of the player's
observations.

The city export shrinks the 3264 × 2400 image to 2176 × 1600. Use
`tools/qualify.py` in `atlas` mode or `atlas.read(game, 10, floor=1)` in
`tools/atlas.py` for an image and pins in native coordinates. When drawing on
the resized city image, scale both pin coordinates by two thirds. A misplaced
overlay here can look like a broken landing.

## Assign each guarantee to an independent check

- **Shape and connectivity.** The builder checks dimensions, deployment,
  shaft equality, and four-way flood fill with explicit links from the exit.
  The runtime loader checks all floor cells with the game's edges.
  `District::validate` also requests actual A* routes to actors, objectives,
  and links. A route to the objective alone can miss an isolated cupboard.
- **Cost.** Verify no walkable route through cover. An orthogonal step costs
  four action points, a diagonal six, a door crossing eight, and a link twenty.
  Both flanking cells and all four incident sides must clear for a diagonal. In
  generated small boards compare A* with repeated relaxation from independently
  enumerated legal edges. Compare cost and reachability, allowing tied paths.
  Reprice every returned edge and check endpoints.
- **Sight.** Check both directions at a grazing corner and through a closed
  door. The partition ray examines all four sides on a corner tie. The
  `exact_sight` property compares with an independent segment test. Cross-floor
  sight in this prototype is limited to the actual linked endpoints. A visible
  lower floor in a cutaway grants no extra tactical sight.
- **Projection.** For each affected storey compare overhead cells and native
  isometric pins. Inspect a unit at deployment and at several points of each
  ascent and descent. `sightlines_to_climbs` removes the deliberate near-rail
  masking for its test. Inspect the rail in the completed scene as well.

Mutate a known-good fixture one detail at a time. Confirm the target record
exists before mutation, then expect a specific error for a buried post, extra
shaft cell, duplicate partition, missing bay, or blocked threshold. Retain the
smallest failing seed or section as a regression.

## Decide whether a proof is useful

The existing workflow uses executable validation, behavioural examples, and
generated properties. No Kani or Verus proof is implied. For a new proof
proposal, define a mathematical board, legal edges, costs, and correspondence
to the implementation before choosing tools.

A candidate lemma concerns `Pos::estimate`. Its lower bound is
`max(3 × planar Manhattan distance, 20 × absolute floor difference)`. The first
term falls by at most three on an orthogonal edge, six on a diagonal, and
fifteen on a link of planar span at most five. Only the link can reduce the
second term, by at most twenty. Every reduction is bounded by its edge cost.
Their maximum is therefore consistent. Adding the two terms would overestimate
a single link from the foot of a five-cell stair to its landing, predicting 35
for a 20-point crossing. Revisit the lemma for discounts, teleportation, or
larger spans.

- For an exact **bounded** check, use Kani on a small representation, such as
  a two-by-two corner with four independent wall or door sides and occupied
  flanks. Specify the integer range, loop bounds, and complete legal input
  domain. Check that the harness admits both successful and rejected cases.
- For a reusable **unbounded** lemma, consider Verus over mathematical
  integers and a separate refinement argument for bounded game coordinates,
  overflow, and edge construction. A heuristic consistency proof alone cannot
  establish parser correctness, path reconstruction, or draw order.

If adopting [rust-prover-tools](https://github.com/leynos/rust-prover-tools),
check the consuming repository's pins, harnesses, and supported platforms
first. Installing a prover or adding a workflow is a separate change. Report
exact assumptions, successful obligations, and uncovered cases. Never assume
the desired conclusion or conceal an incomplete proof.
