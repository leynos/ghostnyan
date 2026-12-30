# Play a seeded Ghost Nyan operation

## Scope and decision gates

Deliver one playable prototype milestone following the first slice in
[the design](../design-doc.md) and [campaign](../Ghost-Nyan-Campaign-Guide.md).
Reuse the Rust district compositor and trailer assets. Keep reference studies
private. The prototype should admit every location, allow movement, combat and
extraction, and distinguish demonstration rules from campaign rules. A full
campaign economy and eight-direction animation are outside this pass.

Start with the local Lille DBSP implementation, Skyjoust harness experiment,
VoxelForge tools and rust-prover-tools guide. Use the scratch and Rust router
skills. Prefer executable geometry properties and independent cost checks to a
separate formal model until map semantics settle. Compare the rendered landings
and vehicles with the occupied footprints. Test alternate seeds and obstructed
routes. Treat a missing path as a failed map.

## Acceptance

Build the example and exercise a headless mission in a Bevy scenario. Inspect
contact sheets and the running interface. Check sound playback and operation
without an audio device. Run the repository gates in order with
`make check-fmt lint test test-ui test-workflow-contracts` and
`make typecheck markdownlint nixie`. Keep a single milestone commit so rollback
restores the existing viewer and its dependency set together.

## Implementation record

The milestone uses one two-level encounter generator for 29 locations and
preserves the six animated studies. See
[ADR 0001](../adrs/adr-0001-operation-geometry.md) for state ownership and
[the developer guide](../developers-guide.md#playable-operations) for the
export and verification procedure. Property tests cover routing, seed replay
and climbs. The stair checks exposed posts in both the hospital and
conservatory. The [contact sheet](../production/operations.jpg) records seed
zero after visual corrections.

The Bevy scenario exercises operation 2. A second test keeps the tenement live
until the last resident is safe. The interactive check follows the
[short first run](../users-guide.md#play-a-tactical-operation) in an X11
window. Headless images use the same drawing path with sound disabled.
VoxelForge receives a one-way blockout. Full campaign scripting, a voxel
importer and proof tooling remain outside the milestone.

## Regression discovered during validation

A second property run isolated cinema seed 402844878. Two possible rows of
random cover combined with fixed seating to seal the aisle. An independent
flood fill of the exported ground cells found a similar case at the market.
Moving one seat and one cart into the rear row reopened the route. Keep the
seed and enumerate the 4, 32 and 256 cover patterns per venue in the test
suite. The flood fill needs only orthogonal steps and explicit links because
legal diagonals already require both orthogonal neighbours.
