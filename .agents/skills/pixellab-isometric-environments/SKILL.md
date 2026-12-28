---
name: pixellab-isometric-environments
description: >-
  Generate and qualify reusable isometric terrain, walls, furniture, and
  landmarks with PixelLab and ImageGen. Use for grid, scale, material, and
  seam problems, including MaterialCraft, machin-texgen, or Sculta studies.
---

# PixelLab isometric environments

Start with the reference and a candidate gameplay camera side by side. Identify
the dominant silhouette, a human interaction, a surface repeat, and one route
that changes elevation. Record which features can move, block, reflect,
animate, or occlude independently. Preserve the site's distinctive objects for
that venue.

## Plan the kit in world units

Ghost Nyan's tactical grid uses 112 × 56 pixel diamonds, 56 × 28 half-steps,
and 192 pixels per storey. An adult reads at about 102 pixels high. Reserve the
footprint before choosing a source canvas. A three-by-two base spans 280 pixels
across, even if the art arrives on a 512-pixel square. Locate the contact
point, projection axis, and near and far faces before ordering variants.

- For a repeat, elevation, or cutout, choose a model and prompt in
  [request recipes](references/requests.md). Give PixelLab the production work
  it fits. Use ImageGen for reference studies, coherent panel sheets, and
  exceptional silhouettes.
- For long infrastructure, materials, and multi-storey landmarks, use
  [projection and auxiliary tools](references/projection.md). Split at physical
  joints. The same geometry must drive art and collision.
- Before any paid generation, read [job recovery](references/jobs.md).
  Reconcile existing assets and jobs first. A request to inspect or plan assets
  alone grants no permission to spend credits.

## Reject early

Make one difficult candidate, place it between familiar objects, and inspect a
grid drawn **over** the art. Try the actual scale tool on a finished booth from
the repository root, setting `out` to a fresh task directory.

```sh
: "${out:?set out to the task directory}"
art=examples/tenement/district/scenery
uv run tools/qualify.py "$out" trial ticketing "$art/p.ticketing.png" x 3x2
```

Open `ticketing-proof.png` at native scale. Follow the sill across the cyan
grid. Compare the door and counter to the person and computer, then inspect the
pivot and amber reservation. Regenerate a physically inconsistent prop before
making a family. For the review register and in-game inspection, follow
[qualification](references/qualification.md).

Return the accepted assets, source and generation provenance, anchor,
footprint, rotations, measured deviations, and remaining visual concerns.
Include an unannotated gameplay view as well as the proof. A passing route test
cannot show a doorway painted at half height.
