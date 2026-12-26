# Build an editable tenement scene

## Goal and scope

Reconstruct the rainy tenement reference as two editable layouts for the first
playable slice in the supplied design. The template has no game roadmap yet.
Keep combat and visibility simulation outside this example.

## Milestone and acceptance

Use the scratch and Rust router skills. With the pinned nightly, obtain
transparent sprites and material tiles through PixelLab, inspect them, and
place them in depth order using a common grid. Keep credentials and job
responses outside Git. Stop on quota failure. Compare exported frames for both
layouts and animation changes, and exercise the pixels window. Run make
check-fmt, make lint, make test, make test-ui and make test-workflow-contracts
in order. Reject missing assets and malformed maps. Rebuild from committed art
without network access after Cargo fetch.

## Progress and decisions

- [x] Locate the reference and confirm API access.
- [x] Build and verify both scenes.

## Results and lessons

The example embeds two layouts and accepts an alternative on standard input.
Both windows ran with software Vulkan under Xvfb. The raid loaded from standard
input matched its embedded export byte for byte at tick one. All 13 example
tests passed. A failed strip-length check caught a virtual canvas error before
delivery. The [field notes](../pixellab-field-notes.md) cover recovery, costs
and endpoint selection.

The [viewer guide](../users-guide.md#tenement-viewer) documents the fixed
camera, decorative links, rain and four-frame idle loops. The art is an
interpretation of the supplied composition. Keep simulation, additional facings
and action animation outside this milestone.
