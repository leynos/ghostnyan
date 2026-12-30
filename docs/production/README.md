# Making Ghost Nyan

Start with the [location guide](../location-guide.md) for a tour, the
[game design](../design-doc.md) for the rules, or the
[campaign guide](../Ghost-Nyan-Campaign-Guide.md) for the story. These
workshops use the assets included in this checkout. You can follow the
inspection steps without a PixelLab account.

![Six reconstructed locations at the same animation tick](districts.jpg)

The [field cast workshop](field-cast.md) takes a complete illustrated plate
through isolation and scale checks to the in-game guide. Continue with
[field motion](field-motion.md) to turn a sheet of eight views into a patrol,
or to animate one moving part on a large vehicle.

## From one sprite to a scene

1. [Direct a sprite and a prop](sprites.md). Compare the prompt with the
   finished stall. Decide which parts should move independently.
2. [Animate a patrol](animation.md). Inspect a stride, check the pose rig
   and make the loop travel without a pause at the join.
3. [Build surfaces and furniture](surfaces.md). Match a wall to a floor,
   vary the material and test a change of layout.
4. [Stage and check a district](staging.md). Diagnose a blocked stair,
   check a vehicle footprint and capture the result for a film.
5. [Build a large landmark](landmarks.md). Reserve a footprint, attach
   components across storeys and compare a play crop with the plan.
6. [Check scale and alignment](qualification.md). Register an incoming
   object and check its projection across a complete floor.
7. [Animate and film a live order](motion.md). Anchor direction changes,
   stairs, reactions and their sound cues to a verified replay.
8. [Edit Still Here](motion.md#edit-still-here). Follow a four-round
   extraction from the camera clock to the subtitled master.

For the complete experiment log, including rejected outputs, observed charges
and alternate endpoints, read the
[PixelLab field notes](../pixellab-field-notes.md).

## Set up once

Run commands from the repository root in Bash. Use the project Rust toolchain,
ImageMagick 7 (`magick`) and jq. The example uses the pixels crate for
presentation. Its image exports work without opening a window. Set `scratch` to
a private working directory. In this repository, create one with the following
commands on the first run.

```sh
git scratch create active art-workshop --purpose "Inspect Ghost Nyan art"
scratch="$(realpath ../ghostnyan.scratch/active/art-workshop)"
art=examples/tenement/district/art
cargo build --locked --example tenement
viewer=target/debug/examples/tenement
```

Reuse these variables in the same shell. Keep local inputs, trial images and
raw service responses outside Git. The district renderer embeds its art and
maps at compile time. Rebuild after changing them. You can try a different
arrangement immediately by piping a map into the viewer.

## What is repeatable?

The examples use accepted artwork, including transparent sprite strips. They
reproduce the presentation without repeating a paid request. A new model run
can change the facing, composition or number of frames. Save the request body,
job identifier, original result and chosen frame numbers privately. Record the
final canvas, anchor and intended use with the asset.

For a new generation, compare these recorded requests with the
[PixelLab v2 schema](https://api.pixellab.ai/v2/openapi.json) and check your
budget. Send credentials only to the service. Keep them out of prompts,
screenshots, logs and shared request files.
