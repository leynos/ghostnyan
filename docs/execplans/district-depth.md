# Resolve occlusion in the moving district

## Purpose and scope

In the [modular viewer](../users-guide.md#modular-tenement-and-workshop), a
patrol should pass behind a nearer crate and emerge in front as it advances. An
operative on a stair should stay between the treads and the handrail. Work in
`examples/tenement/district` on the two district maps only. Keep the pinned
Rust toolchain, embedded art and existing map grammar. The registered shot and
the small grids retain their own composition rules. Collision and game
simulation remain outside this presentation change.

## One milestone

- [x] Run the existing example suite and inspect the two layouts.
- [x] Replace the line-order regression with tests of physical coverage.
- [x] Resolve scenery and moving feet in the same coordinate system. Inspect
  the stair endpoints, near rails, crossing routes and light beams in motion.
- [x] Update the guides and verify the final scene.

Use the scratch skill for images and logs and the Rust router for the pinned
toolchain. A cell projects along either ground axis by 28 pixels down. Use
twice that distance for depth so sloping edges advance one unit per column.
Check mirrored edges and upper floors independently. Keep the static bake. If a
surface loses coverage, inspect the involved pieces before changing the maps.
Compare both declaration orders with real art and exclude rain from pixel
assertions. Run `cargo test --example tenement` before and after. Launch
`cargo run --example tenement` and add `-- yard` for the workshop. Compare
samples across the 480-tick actor cycle against the earlier exports. Require
`make check-fmt`, `make lint`, `make test`, `make test-ui`,
`make test-workflow-contracts`, `make typecheck`, `make markdownlint` and
`make nixie` before publishing. Revert this milestone as a unit to recover the
old painter order.

## Findings

Nine regression cases failed under the earlier placement order. A first depth
pass left the basement banister visible through the flat. Giving the upper
floor one cell of depth per storey covered the cap and kept the stair endpoints
aligned. The beam now advances along its axis to avoid a hard horizontal cut.
Inspected samples across both 480-frame cycles, including enlarged views of
each exterior landing.
