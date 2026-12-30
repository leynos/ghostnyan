# Clear the parking bays and stair routes

## Scope and milestone

Use the [district grid](../users-guide.md#modular-tenement-and-workshop) and
the existing PixelLab pieces. The depth pass can hide an actor behind boards
but cannot create a missing stairwell. Keep custom maps editable. This single
milestone covers both bundled districts and their layout tests. It excludes
game collision rules, new art and changes to the fixed reference.

## Procedure and acceptance

Use the scratch skill for expiring captures. With the pinned Rust toolchain, run
`cargo test --example tenement clearance` on the old and new layouts. Check
that fences and ladders leave room for every truck, both landings support each
climber and the upper floor leaves the flight open. Split the floor and move
obstacles where checks fail. Inspect the boots, tail and rifle on both flights
in `cargo run --example tenement` and the mezzanine in
`cargo run --example tenement -- yard`. Review the full 480-tick loop. If the
geometry is clear but depth still clips a sprite, isolate the offending surface
before changing the renderer.

Run `make check-fmt lint test test-ui test-workflow-contracts typecheck`, then
`make markdownlint nixie` and the full example tests. The two map files can be
restored together to reproduce the original intersections.

## Results

All five layout cases failed against the previous maps. The two parking checks
found fences inside the vehicle footprints. Both metal stairs lacked a lower
landing, and the wooden flight had boards overhead. All five passed after
moving the fences, extending the landings and splitting the flat floor.
