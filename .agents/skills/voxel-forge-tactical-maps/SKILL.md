---
name: voxel-forge-tactical-maps
description: >-
  Sculpt multi-storey tactical maps with Voxel Forge and validate geometry,
  A* reachability, room boundaries, climb clearance, and occlusion. Use for
  map invariants, reproducible section exports, and scoped proof design.
---

# Voxel Forge tactical maps

Start with the tactical question. Where can the courier cross, what can block
the return, and which gallery changes the sight line? Mark the deployment,
objectives, alternate routes, transitions, and extraction on every storey.
Identify where the player needs an unobstructed view of a contact or landing.

## Reproduce the existing board

For Ghost Nyan, run from the repository root with `vpython` pointing to an
interpreter containing [Voxel Forge](https://github.com/leynos/voxel-forge).
Use a fresh task directory for `out`. Build the baseline before editing.

```sh
set -eu
: "${vpython:?set vpython to the interpreter with voxel_forge installed}"
: "${out:?set out to the task directory}"
"$vpython" -c 'from voxel_forge.model import VoxelScene'
"$vpython" tools/sculpt.py "$out/before"
cmp "$out/before/sections" examples/tenement/play/sections
```

This creates 29 inspection models and one game section file. Investigate a
difference before replacing the existing board. The recipes are authoritative.
A modified VOX file does not update the game.

## Choose the change

1. Read [the section contract](references/sculpt.md) to place decks, cuts,
   upper clearance, and fixtures. Reserve physical volumes and working links
   before decorating. Keep the site-specific silhouette on its own stage.
2. For an impassable wall, a gaping room, or a bad stair, read
   [the boundary and flight checks](references/edges.md). A volume, an
   impassable side, and a foreground cutaway have different roles.
3. Use [the validation ladder](references/validation.md) to separate
   structural checks, connectivity, cost, sight, visual clearance, and possible
   bounded or unbounded proof. Choose the cheapest evidence that actually
   establishes the claim.

## Rebuild and review

```sh
"$vpython" tools/sculpt.py "$out/after"
diff -u "$out/before/sections" "$out/after/sections" || [ "$?" -eq 1 ]
```

A difference is expected after a geometry edit. Inspect the changed cells and
stamp records. Install the reviewed sections together with their source recipe
when the task includes editing the game. Rebuild the embedded viewer. Compare
all affected levels overhead and isometrically. Walk each changed approach in
both directions, with the interface visible.

Report the map family, stage, seed, source revision, affected supports and
links, reachable cells, costs, and any remaining visual risks. Distinguish a
tested fixture from a general guarantee.
