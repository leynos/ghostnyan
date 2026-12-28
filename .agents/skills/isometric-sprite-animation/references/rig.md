# Check the skeleton against contact pixels

## Inspect a real pose study

The cinematic recon rig is an editable PixelLab study. The renderer uses
finished sheets. From the repository root, inspect four registered key poses.

```sh
: "${out:?set out to the task directory}"
base=examples/tenement/district
jq '[.rig,.first_frame_keypoints,.keypoints] | map(length)' "$base/recon-rig.json"
mkdir -p "$out/recon"
magick "$base/art/recon.png" -crop 148x148 +repage "$out/recon/frame-%02d.png"
magick montage "$out"/recon/frame-{00,04,08,12}.png -tile 4x1 -geometry +2+2 \
  -background '#89929e' "$out/contact.png"
```

Expect 31 rig entries, 31 initial joints, and three target poses. The original
estimates used 176-pixel frames, and this strip uses 148. For normalized
coordinates multiply x and y by the full corresponding canvas dimensions,
including transparent padding. Reverse any crop and registration offsets before
comparing a packed tactical pose. Connect each child to its parent. Inspect the
far toe at pose 4 and the crossing legs at 8. Correct a landmark outside the
boot even if its label looks plausible.

## Choose a constraint

- Use `/estimate-skeleton` for a quick human check. The 18-joint estimate in
  this study omitted rifle and tail. Send multiple registered views of the same
  movement to `/estimate-custom-skeleton` for a shared hierarchy. Name both
  grips, barrel, muzzle, pack, ear tips, tail, ankles, and toes.
- Preserve bone identity across frames. Constrain the supporting boot in
  world space while the root advances. For a two-handed weapon, keep the
  separation and both grips fixed relative to the rigid weapon. Check the wrist
  on the far side during occlusion. Add intermediate targets where an elbow or
  knee changes direction.
- For ladder use, first sling the weapon with `/edit-images-v2` if needed.
  Establish a hand on the next rung before extending the opposing leg. Check
  torso clearance and contact on both sides of the landing.
- Submit the approved `first_frame`, `first_frame_keypoints`, target
  `keypoints`, action, description, and direction to
  `/animate-with-skeleton-v3`, including the matching `rig` for a custom
  skeleton. In this mode the result contains one image per target. Preserve the
  initial reference separately. Check every target for clipping before adding
  in-betweens.

## Use a 3D guide only when it resolves ambiguity

[MakeHuman Core](https://github.com/vidya-hub/makehuman-core) can supply a
joint reference. The team inspected its benchmark and T-pose samples. Each
contained just one frame. Ghost Nyan includes no MakeHuman motion or mesh.
Before treating any BVH motion file as a cycle, inspect its `Frames:` and
`Frame Time:` entries and verify which frame the loader selects.

For an optional pose study, use the installed `mhcore` API to create a human,
set `rigs/default.mhskel` through `set_skeleton`, and apply an authorized pose
with `set_pose`. Compare neutral, plant, passing, and recovery poses. Select
each intended frame explicitly in a compatible motion tool. Calibrate the
camera against a unit square and standing height. Project hips, knees, wrists,
and feet into the same view, then match joints by anatomy. Joint indices differ
between rigs. Preserve the custom ears, tail, pack, and weapon constraints.

[Sculta](https://github.com/wrong-nebula/sculta) can model rigid objects such
as a rifle, stair, or ladder. Measure two grip positions on the stock or the
spacing between rungs. Match the game's camera before using a shaded preview as
guidance. These are optional reference workflows. A static assembly cannot
establish an articulated gait. Validate the final contact on the actual pixel
sprite and route.
