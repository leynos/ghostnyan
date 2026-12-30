---
name: bevy-dbsp-bdd
description: >-
  Write or troubleshoot headless rstest-bdd scenarios that drive a real Bevy
  battle and DBSP decisions. Use for behavioural regressions, Gherkin wiring,
  observer effects, and replay checks.
---

# Behavioural testing with Bevy and DBSP

Start with a plausible implementation that looks right but fails the rule. For
example, a guard that never had a valid shot also ends up with zero shots.
Design the Given step so that the wrong implementation cannot pass by doing
nothing.

## Choose the smallest useful check

- Use `rstest` tables for arithmetic, exact thresholds, and finite variants.
- Use `proptest` for changing relations, order permutations, or generated
  boards. Compare with a separate oracle at each state transition.
- Use `rstest-bdd` for the sequence a player or observer experiences. Link a
  real decision to an observable outcome. Keep an internal invariant as a
  supporting assertion when the outcome alone is ambiguous.
- For renderer or audio promises, capture the actual output in addition to the
  headless scenario. A correct event log cannot establish audible sound.

## Bind a scenario

1. Locate `examples/tenement/play/extraction.feature` and its bindings in
   `play/tests/mod.rs` and `play/battle/` under `examples/tenement/`. The crate
   root `src/lib.rs` includes these modules. Run library tests.
2. Write the feature in game terms. Pin the map family, stage, seed, and
   initial phase in the fixture. A compact `District::generate` and expanded
   `District::tower` are different deployments even with the same numbers.
3. Follow [the harness recipe](references/harness.md) for step injection,
   non-send state, and scenario indices. Keep one battle and its retained facts
   across the steps of one example. Start each example afresh.
4. Drive an actual order. Assert that the actor could act beforehand, what
   changed, what stayed intact, and which effects the observer received. Replay
   from deployment if the setup is reproducible. Use
   [the discrimination cases](references/cases.md) to select a control.

## Verify the intended test ran

From the repository root on Unix with the default DBSP feature available, run
the relevant named scenarios and the independent evaluator properties.

```sh
cargo test --locked --lib --features dbsp -- shield_radio
cargo test --locked --lib --features dbsp -- interruption
cargo test --locked --lib --features dbsp -- coordination
cargo test --locked --lib --features dbsp -- play::combat::tests
cargo test --locked --lib --no-default-features -- shield_radio
```

Inspect both the discovered test names and pass counts. A successful command
with zero matches supplies no evidence. The last command tests portability. On
Windows even the default build uses the direct evaluator. Report which path
ran, the failing history or seed if any, and the user-visible difference the
regression prevents.
