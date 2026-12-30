# Direct a sprite take

The [PixelLab v2 schema](https://api.pixellab.ai/v2/openapi.json) defines
request fields and limits. Before paid work, check existing frames and jobs.
Use the shared
[job recovery procedure](../../pixellab-isometric-environments/references/jobs.md)
to prevent duplicate charges. A missing acknowledgement is an uncertain
submission. Keep service responses and reference bytes in private task storage.

## Establish continuity

For ImageGen, work from the supplied reference or an original character study.
Specify the same adult proportions, low overhead camera, equipment hand, and
separate visible boots. Ask for a single transparent pose, excluding floor,
shadows, glow, and scenery. For a continuity sheet, require equal scale and
clear gaps. Reject a different costume, additional fingers on a weapon, or a
face rotated without the torso. A background-coloured cutout can still be
completely opaque.

For PixelLab, put body plan, number of limbs, and stance ahead of atmosphere.
An early loader grew four legs until the description specified a biped with
black piston joints. Use `/create-image-pixflux` or `/create-image-pixen` for a
silhouette pilot, or start with approved transparent artwork. For a tactical
take, centre it on a 160-pixel square with about 18 pixels of lower margin.
Reserve extra width on the muzzle side.

## Produce recognizable directions

Use `/generate-8-rotations-v3` with `first_frame` and the actual
`first_frame_direction`. If supplying additional approved `direction_images`,
check the required `view`. Inspect all eight before animating. Identify the
muzzle, backpack, face, and sling. A reversed front pose cannot substitute for
a rear pose.

The API's documented order starts at the supplied direction and wraps through
south, south-east, east, north-east, north, north-west, west, and south-west.
The game stores east, south-east, south, south-west, west, north-west, north,
and north-east. For a south-first result that follows the documented order, the
game row source indices are `2, 1, 0, 7, 6, 5, 4, 3`. For another start label
each image before reordering. Verify the rendered silhouette as well as the
metadata.

## Decide how to constrain the end

Try `/animate-with-text-v3` for a travelling stride, flinch, or hand action.
Keep the actor in place. Move the foot anchor along the route at playback. A
walking brief for a south-east pose follows.

> Two alternating steps in place towards lower right. Plant each boot, keep
> both hands on the rifle, steady head height, tail clear of both heels. Full
> figure throughout. Fixed view and transparent surround.

Use the same encoded image for `first_frame` and `last_frame` on a closed
cycle. For a fall omit the standing endpoint. For a reload check the start and
finish grips. A smoke effect, casing, or muzzle flash can read as an attack
even on a utility action. Keep independently timed effects separate.

The following builds a local request from a reviewed 160-pixel pose using GNU
base64 and jq. It makes no network call.

```sh
set -euo pipefail
: "${out:?set out to the task directory}"
base64 --wrap=0 "$out/pose.png" |
  jq -Rs '{first_frame:{base64:.},last_frame:{base64:.},
    action:"Two steps in place towards lower right, rifle steady, full body, fixed camera.",
    frame_count:12,no_background:true}' > "$out/stride.json"
```

The reviewed text endpoint accepts even counts from four through sixteen within
a total pixel budget of 524,288. At 160 × 160, twelve frames use 307,200. At
256 × 256, twelve would exceed the budget. Recheck live limits. Count the
actual images. A ten-frame request can yield eleven including a boundary pose.
Compare endpoints visually and preserve source order. For hands that must stay
on fixed rungs, use skeleton targets instead.
