# Animate a patrol and check a climbing pose

[Workshop setup](README.md#set-up-once) · [Next workshop](surfaces.md)

A good loop must pass two tests. Play it in place to check the drawing. Then
move it through the map to check whether the boots appear to carry the actor's
weight. These are the 16 stored poses of the recon climber, read across each
row.

![Recon walk, frames 0 to 7 above frames 8 to 15](stride.png)

## Prepare the endpoints

Start from an approved, unobstructed pose. Leave transparent space around the
ears, tail and muzzle. A boot hidden by a rail in the source gives the model
little evidence about where that foot should land. For the patrol we centred
the full figure in a 176-pixel square and sent the same encoded PNG at both
ends of a PixelLab `animate-with-text-v3` request.

```json
{
  "first_frame": {"base64": "REPLACE_WITH_PNG_DATA"},
  "last_frame": {"base64": "REPLACE_WITH_PNG_DATA"},
  "action": "Walk in place towards lower right, alternate foot plants, rifle steady, full body, fixed camera.",
  "frame_count": 16,
  "no_background": true
}
```

Use the same bytes in both fields. The full
[patrol prompt](../pixellab-field-notes.md#get-a-repeatable-walk-from-pixellab)
also specified two steps. For the return leg we started with a rear view and
asked for travel towards the upper left. Flipping the first walk would still
show the chest. For the black-haired scout we used “away toward upper right”.
For a radio gesture we supplied only the start frame and asked for eight
frames, one hand rising to the helmet and a fixed camera.

## Pack one cycle

The long jobs returned 17 images including the supplied pose. Inspect the first
and last together. When they repeat, keep indices 0 to 15. A repeated closing
frame makes the actor hesitate every time the strip wraps. Keep the canvas
fixed through the sequence. A fresh tight crop per frame makes the entire
figure move whenever the tail swings out.

Match the body height and boot line before resizing. The travel strips use 16
squares of 148 pixels. The gestures use eight of 134 pixels. The
[renderer](../../examples/tenement/district/motion.rs) places the bottom of a
character square seven pixels below the foot anchor.

Rebuild the contact sheet from a shipped strip. Use a separate directory so an
old frame cannot sneak into the montage.

```sh
mkdir -p "$scratch/recon"
magick "$art/recon.png" -crop 148x148 +repage -background '#89929e' \
  -alpha remove "$scratch/recon/step-%02d.png"
magick montage "$scratch"/recon/step-??.png -tile 8x2 -geometry +1+1 \
  -background '#272e3a' "$scratch/stride.png"
magick identify -format '%f %wx%h\n' "$art/forward.png" "$art/return.png" "$art/scope.png"
```

Expect two 2368 by 148 walks and a 1072 by 134 gesture. The grey backing is for
inspection only. Pack production strips from transparent frames with `magick`
and `+append` in zero-padded filename order.

## Use a skeleton to ask specific questions

Does each wrist stay on the rifle? Does the far toe slide past the boot?
PixelLab's standard skeleton found 18 landmarks but omitted the rifle and tail.
We sent poses 0, 4, 8 and 12 together to `estimate-custom-skeleton` with
direction `north-east` and named the two-handed grip, backpack and curled tail.
The [result](../../examples/tenement/district/recon-rig.json) holds a
hierarchy, one initial pose and three targets.

```sh
jq '[.rig, .first_frame_keypoints, .keypoints] | map(length)' "$art/../recon-rig.json"
```

Expect `[31, 31, 3]`. Multiply normalized coordinates by the full frame
dimensions, including padding. Overlay each joint and its parent on that frame.
Check the far toe at frame 4 and the crossing legs at frame 8. The estimated
toe sometimes falls outside the boot. Use the drawn sole to correct the contact
before attempting a skeleton-driven redraw.

The viewer plays the finished strips. The editable rig is a study. We also
inspected MakeHuman Core's sample poses. The two files examined each contained
a single pose, so neither supplied a walking cycle.

## Check the travel

Each district tick lasts 80 milliseconds. A patrol advances two cells in 32
ticks, holds for 16, then uses the other facing to return. Inspect ticks 0, 16,
32, 48, 64, 80 and 96. At 96 the patrol should match its starting pose. Other
actors can be at different points in their loops. On stairs the viewer spreads
four cells of travel over 64 ticks. Watch the descent closely. Some sliding
remains as the climber backs down.
