---
name: isometric-sprite-animation
description: >-
  Direct, animate, pack, or debug isometric game sprites using ImageGen,
  PixelLab, and optional MakeHuman or Sculta pose guides. Use for facings,
  weapon grips, foot contact, stair traversal, or action timing.
---

# Isometric sprite animation

Name what must survive movement. Record the actor's silhouette, adult
proportions, hair, ears, tail, equipment side, boot line, weapon length, and
relative scale against another actor. Choose an asymmetric detail that will
expose a mirrored view. Compare with the approved reference at gameplay size.

## Choose the pass

1. **Acquire a clean pose.** Use ImageGen to isolate an approved subject or
   explore a missing view. Require an unobstructed full figure, fixed camera,
   transparent margins, and both feet. Use PixelLab to turn the accepted sprite
   and animate the difficult angles first. See
   [the generation recipes](references/takes.md).
2. **Solve a contact.** For a sliding ankle, drifting rifle, or extra joint,
   overlay the estimate on actual pixels. Use
   [the rig workflow](references/rig.md) for PixelLab custom keypoints and
   optional MakeHuman Core and Sculta guides.
3. **Pack the action.** Retain one scale for a take. Keep a loop's repeated
   endpoint out of playback. Hold the terminal pose of a collapse. Follow
   [page layout and runtime checks](references/playback.md) to register the
   eight facings and the three traversal rows.
4. **Observe it in play.** Confirm an accepted action moves the actor, ground
   marker, depth, camera, and health bar together. Inspect both directions at a
   floor cut and the first stationary pose after arrival. A beautiful loop can
   still walk through a floor.

## Start offline

Inspect `examples/tenement/play/motion/` and `tools/choreograph.py` before
ordering more frames. The [motion workshop](../../../docs/production/motion.md)
uses the tactical sheets. The
[patrol study](../../../docs/production/animation.md) uses older cinematic
strips with different cell dimensions and timing.

For a named campaign character, start from the
[field motion workshop](../../../docs/production/field-motion.md). Use the suit
and slot together. Check the carried equipment in the first appearance and
again in the selected briefing. Compare the planted foot at release, the
supporting glove on a ladder and the return to the ready pose. Run
`uv run tools/test_field_motion.py` before replacing the packed pages.

```sh
art=examples/tenement/play/motion/art
magick identify "$art/copper-pace.png" "$art/shield-links.png" "$art/walker-down.png"
uv run tools/test_choreograph.py
cargo test --locked --lib -- play::motion::tests
```

The tests inspect embedded or installed sheets. A private candidate needs a
separate review. Return a facing map, row and column sizes, pivot, excluded
endpoints, mirrored substitutions, and before/after frames at key contacts.
Disclose any take missing from the source archive.
