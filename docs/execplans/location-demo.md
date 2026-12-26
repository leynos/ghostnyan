# Switch between five live districts

## Outcome and scope

Run `cargo run --example tenement -- demo` with the pinned Rust toolchain and a
window system. Select five locations while the animation keeps its place. This
is one presentation milestone. It adds no combat simulation or remote asset
dependency. Use the
[district grid](../users-guide.md#modular-tenement-and-workshop) and the
[PixelLab notes](../pixellab-field-notes.md). The original local location shots
and API credentials stay outside the deliverable.

## Plan and checks

1. Use the scratch skill for expiring captures. Compare shots 12, 13, 16, 18
   and 26. Identify a landmark, colour cue and unobstructed patrol per scene.
   Generate separate props, walls and surfaces. Check silhouettes at game scale
   before placing a full row.
2. Extend the district tests to load hospital, conservatory, foundry,
   exchange and market. Run `cargo test --example tenement district_examples`
   before and after. Require visible movement, supported stairs and open patrol
   routes. Inspect the five exports at multiple ticks. If a silhouette
   vanishes, first inspect its footprint and the nearest wall.
3. Keep the existing viewer and export commands. Test wraparound and direct
   selection. Switch during motion and pause, resize and exit in the real
   window. Review the result against the five references and document the
   useful corrections. Run `make check-fmt lint test test-ui`,
   `make test-workflow-contracts typecheck markdownlint nixie` and
   `cargo test --example tenement`. Revert the milestone together if the
   catalogue and embedded pieces diverge.

## Progress

Selected the five subjects for contrasting light, geometry and silhouettes.

## Findings and verification

All five new names initially failed the district example test. The revised maps
load, animate and pass the route checks. The first patrol check also found a
rail at a route boundary. Distinguish an edge behind the first step from an
edge crossing the route. The
[field notes](../pixellab-field-notes.md#five-location-production-pass) record
the visual revisions and the cost of the generation batch.

The window test selected all five locations under software Vulkan. A paused
round trip from hospital to market and back produced identical pixels. A
resized click selected the conservatory. Playback changed the next capture. The
480-frame preview switched every 96 ticks. The bundled and standard input
foundry exports matched at tick 30. The complete sheet matched before and after
skipping off-screen stamps. The painter still approximates large props by their
anchors. Future maps need visual inspection for overhangs.
