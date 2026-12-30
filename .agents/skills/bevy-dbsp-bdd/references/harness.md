# Wire a headless Bevy scenario

Use the `rstest-bdd`, `rstest-bdd-harness`, and macro versions in `Cargo.toml`
with the pinned
[Skyjoust harness](https://github.com/leynos/skyjoust/tree/aaeadfbbbb5e838ae28457042ae578aeff2c7e73/crates/rstest-bdd-harness-bevy).
A similarly named upstream crate may expose different contexts. Check
`Cargo.lock` before copying an example to another project.

## Match the feature to its function

Run from the repository root.

```sh
rg -n 'Scenario:|#\[scenario|fn shield_radio' examples/tenement/play
cargo test --locked --lib -- --list | grep -E 'shield_radio|interruption|coordination'
```

The shield example in `examples/tenement/play/battle/radio_tests.rs` binds the
fifth scenario by zero-based index. Its registration has the following shape.
Reuse the existing registration when editing this case.

```rust
#[scenario(
    path = "examples/tenement/play/extraction.feature",
    index = 4,
    harness = BevyHarness,
    attributes = BevyAttributePolicy
)]
fn shield_radio() {}
```

For a new scenario, prefer a unique name such as `name = "Enter a flat"`. When
inserting or reordering scenarios, check **all** downstream indices and their
Gherkin bindings. Appending avoids moving an existing registration. Import
`BevyAttributePolicy`, `BevyHarness`, and `BevyScenario` from
`rstest_bdd_harness_bevy`. Import `given`, `when`, `then`, and `scenario` from
`rstest_bdd_macros`. Register each distinct phrase once in the applicable step
registry. An `And` continues the preceding step type.

## Keep the fixture alive

Use the injected `#[from(rstest_bdd_harness_context)] scenario: &BevyScenario`
parameter on each step. In the housing estate example the Given body is
equivalent to the following code with `District` and `Battle` in scope.

```rust
let map = District::generate(2, 0).expect("valid map");
let battle = Battle::new(map).expect("deploy the squad");
scenario.with_world(|world| world.insert_non_send(battle));
```

There are two worlds here. The harness stores the battle in the scenario world
as a non-send value. The battle owns the world containing its units. Read units
through `battle.unit(slot)`. Querying the outer world for combatants will miss
them. Use `world.non_send_mut::<Battle>()` to issue commands and
`world.non_send::<Battle>()` to inspect state inside `with_world`.

End that borrow before entering another `with_world`, `with_app`,
`scenario.update()`, or `scenario.update_times(n)`. Nested access panics in the
pinned harness. Ghost Nyan advances the battle by commands such as `act` and
`end`. For a schedule-driven project, install the relevant systems, enqueue
input, release borrows, and tick the explicit number of frames. Check that each
decision advances once. Repainting a window should never advance an extra turn.

## Keep the test discriminating

Start `record()` at deployment before the first recorded order. Use
`inspect_decisions()` for private arbitration counts and `watch()` for
observable actions. A call to `take_events()` drains the latter. Read it once
and check all claims on the captured sequence. If the fixture manually edits a
unit or map, confirm that playback can reproduce the edit. Otherwise use a
deployment-driven scenario for replay and keep the synthetic fixture focused on
the local invariant.

Do not reset the battle in a Then step. Copy small values needed for a
before-and-after comparison while borrows are short. Include stage, seed,
actor, and the failed expectation in diagnostics. A feature that passes only
after inspecting privileged data should also verify that the public observation
obeys the information boundary.
