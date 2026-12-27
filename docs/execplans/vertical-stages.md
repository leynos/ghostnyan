# Sculpt playable multi-storey districts

## Outcome and scope

Start above stage-atlas (#19). Expand all 29 locations. Compare each with its
existing seed-zero playable cell count. Target 9 to 16 times that count across
at least three connected storeys per stage. Follow the
[design](../design-doc.md), [user guide](../users-guide.md) and
[art notes](../pixellab-field-notes.md). Keep compact fixtures for existing
films and behaviour comparisons. Exclude campaign rebalancing and new combat
rules. Preserve the private atlas audience.

## Implementation and acceptance

One milestone covers the playable maps and their publication.

1. [x] Record the baseline. Study the six cinematic maps and isometric game
   references for silhouettes, cutaways, light and legible paths. Use the
   installed Voxel Forge tools to sculpt repeatable volumes, voids, terraces
   and bridges. Export the actual geometry for Rust to consume offline. Vary
   floor plans and traversal by venue. Check regeneration byte for byte.
2. [x] Generate a reusable set of original PixelLab props using the existing
   account within its available balance. Build modular stairs, ladders,
   scaffolds and gantries. Keep art independent of walkability and reserve
   solid footprints. Inspect contact sheets and rendered junctions.
3. [x] Connect the expanded boards to play, camera and floor inspection.
   Check every stage for valid paired landings, connected walkable cells,
   unobstructed spawns and A* routes to objectives. Exercise floor transitions
   and picking. Retain command validation and replay ownership in the game.
4. [x] Render both projections for all stages using the same boards. Inspect
   every floor in contact sheets and detailed samples without X. Document the
   controls, generation recipes, limitations and visual findings. Refresh the
   existing private Sites atlas and verify stage and floor navigation.

## Verification and recovery

Use the scratch skill for evidence and the Sites skill for private deployment.
Run cargo test --example tenement before and after. Run make check-fmt, make
lint, make test, make test-ui, make test-workflow-contracts, make typecheck,
make markdownlint and make nixie in order before committing and pushing. Review
the diff and record the final commands and evidence below.

Keep the original compact maps accessible. Regenerate into scratch before
replacing outputs. Stop for an unavailable paid service requiring new funds, a
change of publication audience or loss of reproducibility. Retain the previous
private version until validation passes.

## Progress and decisions

Approved for implementation. The scale metric counts traversable positions in
three dimensions, excluding obstacles and decorative surfaces.

## Conformance basis and baseline

The starting revision is 4d87cfb. Sections 2, 7 and 12 of the game design
govern diagonal movement, explicit floor transitions and inspection. There is
no separate terms of reference for this expansion. The existing 148 example
tests passed. The 29 seed-zero missions total 2,412 walkable cells with 79 to
85 each. Around 1,000 per venue would satisfy the size target. The installed
Voxel Forge model exposes inclusive box fills, subtraction and visible layer
enumeration. Keep Y vertical at the authoring boundary.

## Evidence

Two runs of `tools/sculpt.py` produced byte-identical VOX files and sections.
The campaign contains 31,740 walkable positions. Individual stages range from
963 to 1,201 positions, or 12.04 to 15.01 times their own compact baselines.
All 151 example tests passed, including the two click-to-climb cases. The atlas
workflow uses `uv run tools/atlas.py "$out" --city` with the compiled example.
The browser matrix covers 29 stages, four layout choices including Compact and
two projections. The owner can download a three-storey VOX model from any
expanded view.
