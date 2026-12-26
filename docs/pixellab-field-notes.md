# PixelLab field notes for Ghost Nyan

These notes record the December 2026 tenement experiment. The output lives in
[the example](../examples/tenement/). See the
[map instructions](users-guide.md#tenement-viewer) to inspect the assets in
context. The [API overview](https://www.pixellab.ai/llms.txt) explains the
service. The [live v2 schema](https://api.pixellab.ai/v2/openapi.json) defines
each request. Recheck it before budgeting a new batch.

The [reference-led workflow](#reference-led-workflow) describes the current
actors. The first pass below records useful experiments in generating assets
without a matching pose sheet.

## Design the kit before generating it

Separate the reference into surfaces, modular edges, actors, props and
lighting. A surface repeats, an edge joins neighbouring tiles, an actor needs
clear feet and a stable pivot, and a prop needs a useful silhouette. A lamp and
its pool of light can move separately. A convincing still of a room can fail
every one of these tests.

Use one pilot of each kind. Inspect it over dark grey, pale grey and the actual
floor at the intended scale. A transparent corner says little about a street or
a shadow baked into the rest of a sprite. Make a contact sheet before starting
animations. Keep the starting PNG, request settings, seed when available, job
identifier, usage and decoded output in expiring scratch. Keep the token and
authorization headers out of every record.

### What the calls cost in this run

| Operation                   | Calls | Generations per call | Total |
| --------------------------- | ----: | -------------------: | ----: |
| `create-image-pixflux`      | 18    | 1                    | 18    |
| `create-texture`            | 6     | 15                   | 90    |
| `create-isometric-tile`     | 1     | 1                    | 1     |
| `create-1-direction-object` | 1     | 10                   | 10    |
| `animate-with-text-v2`      | 6     | 10                   | 60    |
| Total                       | 32    |                      | 179   |

These are returned usage values, including discarded experiments. They exclude
the separate ImageGen sheet. The balance response gave separate credit and
subscription fields. An active subscription had generations even though the
dollar balance was zero. Check both before diagnosing a quota problem. A
submitted job can have null usage until completion.

## Start with the cheapest silhouette test

Use `POST /v2/create-image-pixflux` for individual actors and props. The
following request abbreviates the silver operative’s description.

```json
{
  "description": "full body adult woman, silver bob, black cat ears, tactical armour, aiming rifle",
  "image_size": {"width": 80, "height": 80},
  "isometric": true,
  "view": "low top-down",
  "direction": "south-east",
  "detail": "highly detailed",
  "shading": "highly detailed shading",
  "no_background": true
}
```

The full description also specified a long tail, combat boots and black armour.
The common suffix was
`gritty dystopian New York at night, muted
dark colours, warm amber highlights, realistic detailed pixel art`.
This helped unify the palette. It also encouraged scenery. The first
black-haired operative carried an entire city street behind her. Adding
`isolated single sprite` and `plain white background` while keeping
`no_background` true yielded a usable cutout. Inspect the alpha channel before
accepting it. A white backdrop alone cannot establish transparency.

The first loader resembled a rectangular yellow box on four legs. The second
prompt specified
`yellow bipedal heavyweight construction mech
humanoid robot bulky arms and legs black piston joints`.
The second result read clearly at 84 pixels. Put the number and arrangement of
limbs ahead of atmosphere. Direction is a weak guide. A mirrored sprite also
swaps the weapon hand, so these mirrored poses suit scenery previews only.

Use larger source canvases for larger objects. This batch used 48 pixels for a
crate, 80 for people, 96 for furnishings, 112 for the loader and 144 for a
truck. Assess scale by the occupied silhouette. The lamp included some
pavement. The fence sample included its own lighting and ground, so the example
uses a constructed rail that joins exactly at the tile edge.

## Choose the surface generator by its job

The generic image endpoint turned
`seamless flat texture rain soaked charcoal asphalt blue reflections puddles`
into a perspective street. Brickwork gained a lamp, floorboards gained a
vanishing point, and plaster gained a door. Repeating these results would
repeat entire scenes.

For material swatches use `POST /v2/create-texture`. A successful payload was
the following.

```json
{
  "size": 64,
  "description": "old dark red brown brickwork, crumbling mortar"
}
```

The six swatches became masonry, stucco, boards, mesh, paving and wet cobbles.
The first asphalt was very dark. A second request described rain puddles on
midnight-blue cobblestones with rippling silver reflections. The larger
highlights survived projection better. Check repetition across a street-sized
rectangle. Distinctive marks can form distracting diagonals even when adjacent
edges match.

For this grid, rotate a square swatch 45 degrees over transparency, resize to
66 by 34 and centre-crop to 64 by 32. The small overscan reduces fine cracks
between diamonds. For wall panels, stack two 32 by 48 samples, add the trim and
fittings, then shear vertically by half a pixel per horizontal pixel into a 32
by 112 canvas. Mirror for the other axis. Measure joins on the final grid.
Generated perspective varies.

The supplementary ImageGen sheet supplied the sash window, flat door, steel
door and radiator. Request a transparent two-by-two sheet in front elevation
with margins. Split the quadrants, trim, fit each detail to its wall and
project the composite once. This keeps the jamb and wall parallel.

Use `POST /v2/create-isometric-tile` for a distinctive raised feature. The
drain used a 64 by 64 canvas, `isometric_tile_size` 32, `thin tile` and
`dark blue cracked pavement tile with round cast iron manhole cover`. Even the
thin variant had a visible side. The example trims it and seats it over a
continuous floor. Its edges would be conspicuous as a repeated flat pavement.
The exact grid comes from the compositor.

## Generate related objects together

The single-direction object endpoint accepted this family in one request. The
example shortens the description, which also specified soot-black metal.

```json
{
  "size": 96,
  "description": "isometric industrial tenement machinery, rusty pipes, brass fittings, dark desaturated pixel art",
  "item_descriptions": [
    "vertical copper pipe assembly red valve",
    "boxy power cabinet with green screen",
    "old industrial electric generator",
    "old steam heating boiler"
  ]
}
```

The four numbered candidates corresponded to valves, cabinet, turbine and
furnace in that order. Inspect them before assigning names. These are
independent objects. Playing them as frames would cycle through four different
machines. The schema ties candidate count to output size. At 96 pixels it
returned four. A multi-candidate object may still need frame selection for
subsequent work inside PixelLab. The downloaded PNG files sufficed for local
composition.

## Animate only accepted silhouettes

Submit the original transparent PNG to `POST /v2/animate-with-text-v2`. Use the
same dimensions for `reference_image_size` and `image_size`. Both are width and
height objects. The `reference_image` field contains a JSON object with `type`
set to `base64`, `format` set to `png` and `base64` set to the encoded file
bytes. Omit any data URL prefix.

Keep the same view and direction, enable `no_background` and describe movement.
The action was
`subtle idle breathing standing still combat ready, feet stationary`. This
produced four frames per actor. Assemble frames in response order. Retain the
full canvas across the loop. Individually trimming frames can make stationary
boots slide. Add the same contact shadow to each frame. The example displays
each for 160 ms.

An actual packing failure is worth reproducing. ImageMagick's `+append`
produced a 232 by 58 strip whose virtual page was still 58 by
58. Recutting it for shadows yielded a single frame. Apply `+repage`
before cropping or process individual frames first. In a scratch directory with
the four prepared images, the latter approach ends with these steps.

```sh
magick frame0.png frame1.png frame2.png frame3.png +append +repage strip.png
magick identify strip.png
```

The first pass used 232 by 58 for people and 336 by 84 for the loader. Current
strips measure 768 by 192 for every actor. Compare the rendered actor across
ticks zero, one and four outside the rain. A whole-screen change could come
entirely from the weather. The example tests cover this regression.

## Handle the different response envelopes

Send a bearer token only to the PixelLab API. Read it at the client boundary.
Store the job identifier immediately, then poll
`GET /v2/background-jobs/{job_id}` with a deadline and a delay. In this run a
later submission finished before an earlier one. Resume polling the original
identifier after an interruption. Reposting can incur a second charge. Treat
failed jobs and absent payloads as failures.

| Endpoint                | Location of the data in this run                                 |
| ----------------------- | ---------------------------------------------------------------- |
| Pixflux                 | Immediate `image.base64`                                         |
| Texture                 | Completed `last_response.images[0].base64`                       |
| Isometric tile          | Completed `last_response.image.base64`                           |
| Single-direction object | Completed `last_response.storage_urls.frame_0` through `frame_3` |
| Text animation v2       | Completed `last_response.images` in frame order                  |

Fetch the object URLs separately without the API authorization header. Check
status, PNG dimensions, alpha, frame count and the decoded contact sheet. Store
accepted pixels locally. The viewer needs neither a service account nor an
active job. Seeds alone cannot reproduce the manual selection, projection,
colour grading and packing performed here.

## Reference-led workflow

The most reliable route for this scene was to start with a supplied pose, then
ask PixelLab for motion. Text generation alone produced recognizable roles but
changed the characters' proportions, rifle angles and clothing. The supplied
sheets preserved the webbing, bare upper arms, insignia, boots and curled
tails. Check for a useful alpha channel before spending generations on
background removal.

### Measure each silhouette

The source sheets measure 1086 by 1448. A four-by-four split cut off feet and
included legs from adjacent rows. Threshold the alpha channel at 50% for
measurement and list connected components. Use the original colour image with
its soft edges for the actual crop.

```sh
magick "$sheet" -alpha extract -threshold 50% -define connected-components:verbose=true -connected-components 8 null:
```

The table records ImageMagick crop geometry in source pixels. The last column
gives height before padding. The sheet number follows the suffix of the
supplied file name.

| Strip  | Sheet                   | Crop               | Height |
| ------ | ----------------------- | ------------------ | -----: |
| silver | Silver-haired, 1        | `249x248+297+1156` | 146    |
| onyx   | Charcoal, 2             | `230x332+840+813`  | 180    |
| copper | Copper-eared, 3         | `201x235+848+1167` | 134    |
| indigo | Indigo, 4               | `226x238+843+1179` | 153    |
| pearl  | Cat-eared, 5            | `228x319+835+818`  | 169    |
| guard  | Armoured rifle guard, 6 | `190x362+80+423`   | 156    |
| sentry | Armoured rifle guard, 6 | `154x373+882+34`   | 156    |
| walker | Industrial robot, 8     | `210x366+60+22`    | 182    |
| parked | Industrial robot, 8     | `181x366+872+26`   | 162    |

For example, set `sheet` to the silver-haired sheet and `scratch` to the task
directory. The common canvas stabilizes the registration across the four poses
in each loop.

```sh
magick "$sheet" -crop 249x248+297+1156 +repage -resize x146 -background none -gravity south -extent 192x192 \
  "$scratch/silver.png"
```

Submit a 192 by 192 transparent reference and request the same output
dimensions from `animate-with-text-v2`. Keep the low top-down view. Use
`south-west` for silver, `south-east` for guard and walker, and `north-east`
for the other six. The successful action prompt was:

> subtle idle breathing in place, perfectly still feet, preserve pose,
> silhouette and all details, no camera motion

The upright rear view of the loader looked wrong next to the registry crate.
The folded chassis has a different silhouette. For this tenth strip, trace the
visible machine in the original screenshot crop `192x192+1160+44`, preserve the
holes between linkages and use this prompt:

> folded industrial robot idling in place, tiny indicator lights flickering,
> absolutely stationary, preserve all mechanical details

The crate hides part of the machine. Preserve the overlap by drawing the
matching crate after the folded sprite. The exposed profile is suitable for
this camera angle. Hidden surfaces remain uncertain.

The first ten reference calls each returned four frames and cost 25 generations
apiece at this size. Combined with the first experiment, the recorded PixelLab
subtotal was 429 generations. A 192-pixel animation cost 2.5 times as much as
the earlier 80 or 112-pixel versions. The model and account may change.

### Match the lighting and retain the pose

Inspect the input and all four outputs side by side over mid-grey. Check the
rifle muzzle, ears, tail tip and contact foot. Keep the full frame and use
`+append +repage`. The sheet-derived strips used 75% brightness, 94%
saturation, a 5% black point and 98% white point, followed by a 9% colour wash.
The exterior tint was `#36496c`, the interior `#694427`. A small blur with
sigma 0.42 reduced bright edge noise. The traced loader already had scene
lighting. All strips use straight alpha. The tile viewer resamples each frame
to 72 by 72 once during loading.

Use an explicit 8-bit RGBA export. A palette PNG can look transparent yet fail
an RGBA-only importer. Reopen the quantized file before clearing hidden colour,
since reducing bit depth can round tiny alpha values to zero. Verify both
transparent and visible pixels.

```sh
magick input.png -depth 8 PNG32:quantized.png
magick quantized.png -background black -alpha background PNG32:export.png
```

### Separate the composition test from the layout test

For the composition test, supply the original to ImageGen and request an empty
scene with exactly the original camera and illumination. Explicitly count five
operatives, five guards and two loaders. Remove gun lights, shadows and
silhouettes, while preserving architecture, vehicles and furniture. The
returned image was a pixel narrower. Extend its right edge to 1672 pixels
without moving any landmarks. Inspect the empty setting before placing anything
back. The stairs and railings are particularly vulnerable to broken lines. Use
the empty setting as the source of a masked foreground railing and crate. Place
these after the people.

For layout tests, render the raid and the machinery hall without the empty
setting. The second pass used the supplied asphalt, brick, plaster, floorboard
and sofa references. The working tile is 64 by 32, with a 96-pixel storey. A
staircase sorts two diagonals behind its lower anchor to keep the climbing
figure visible. This convention supports the shown landings. It does not
compute collisions or headroom. Test a repeated surface against the unlit
canvas before reviewing mood lighting.

The two views have different uses. A fixed setting preserves the source camera
and wet reflections. Grid scenes allow walls, floors, props and people to move
independently. Rebuilding the full setting at the same detail from arbitrary
tile combinations remains open. The current kit has no complete reverse faces,
hinged door states, validated pipe sockets or navigation model. The export
audit checks file integrity separately from visual approval and gameplay
geometry.

### Final pass for the original camera

The most revealing review was a contact sheet of matched crops, with the
original on the left of each pair and the rendered figure on the right. The
rear-facing sentry kept the correct pack, yet the stair operative stood too
upright and the crouching operatives' tails curled in the wrong direction. The
guards in the street all shared the same stance. The folded loader matched much
more closely because its outline came directly from the scene.

For a fixed camera, repeat the loader method for every visible figure. Retain
the sheet-derived strips for map editing, where fully visible equipment and
feet matter more. The eleven `close-` strips together with `folded` supply
twelve individually animated placements. For each entry in
[the map](../examples/tenement/infiltration.map), subtract (96, 192) from its
bottom centre to obtain the original crop's top left. For example, silver
occupies the 192-pixel square at (592, 72).

1. Trace a polygon around the visible body and equipment on a black
   192-pixel square mask. Follow the tail with a curved stroke. Subtract
   negative space between arms, boots and machinery. Check the silhouette on
   mid-grey, especially antennae, tips of ears and rifle barrels.
2. Preserve the source illumination. Leave out projected torch beams and
   contact shadows. Transfer the mask as alpha to the unscaled crop. Keep the
   crop origin through animation, including its original margins.
3. Submit the same breathing prompt and canvas settings used for the
   sheets. Silver faces south-west. Street guards and the walking loader face
   south-east. The other figures face north-east. Keep a separate job
   identifier per pose. The observed subscription rejected an eleventh
   concurrent job with HTTP 429. Wait for a slot and submit only the rejected
   request. A short queue is easier to resume.
4. Compare all returned frames with the masked input. Append in order,
   reset the virtual page, soften the pixel edges with sigma 0.45 and clear
   hidden colour after quantization. Register the whole strip by its frame
   canvas. Do not centre the visible content again.
5. Compare the final composition with the original at native resolution
   and at the actual window size. Inspect the upper crate, fire escape bars,
   light cones and stair treads. Move a figure and check that the empty
   background remains. Occlusion in the original can leave traces on a close-up
   sprite. Select the sheet pose for another camera or substantially different
   placement.

These eleven calls used 275 additional generations, bringing the recorded total
for both passes to 704. The two visual tests answer different questions. The
close-ups preserve scene-specific lighting and poses. The sheet variants retain
more of the underlying character design.

### Provenance and audit boundary

The empty building is a reconstruction. The close-up poses and folded loader
are animations of extracted crops. The grid poses are animations of the
supplied sheets. Floor and wall treatments reproject the supplied materials.
The utility family and remaining original props include PixelLab-generated
completions. The rails, stairs and light masks include constructed geometry.
The art directory uses lossless PNG files and horizontal four-frame strips. No
separate texture atlas is needed for the CPU compositor.

The supplied extraction skill's schema and audit helper were applied to the
transparent candidate files in scratch. The manifest covers canvas, pivot,
source, hash and transparency checks. Its illustrative metre scale uses one
cell per metre and three metres per storey. The original camera uses pixel
coordinates and makes no claim to a metric survey. The opaque background is
intentionally outside the transparent sprite audit.

A final enlarged comparison exposed bright single pixels around the copper tail
and trouser seams. Before blurring the eleven close-up strips, reduce alpha to
23% of its value only where intensity exceeds 0.29 and the sum of the four
neighbouring alpha samples is below 3.5 on a zero-to-one scale. Inspect rifle
barrels again afterwards. This correction fits these dark sprites. Applying it
indiscriminately could remove a bright outline or fine antenna on other artwork.
