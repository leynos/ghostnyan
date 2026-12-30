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

## Measure the object inside the sprite

The tenement bin looked tiny next to the hydrant. Measuring the whole cutout
missed the problem because the rubbish bags contributed much of its height.
Check the right-hand quarter containing the can. Use a
[scale proof](production/qualification.md) with a person, a monitor, the grid
and a neighbouring prop. Keep the camera and occupied square fixed.

A fresh 184 by 152 PixelLab cutout used seed 583781363, low top-down view,
south-east direction and selective outline. Asking for a tall ribbed metal
dustbin on the right, two smaller tied bags on the left at half its height, a
fitted lid and a rusty lower rim gave a legible shape. At 56 pixels wide the
right-hand sample stands 59 pixels tall against a 63-pixel hydrant. The
[qualification test](../tools/test_qualify.py) guards that local measure.
Enlarging the entire old cutout would also have enlarged the bags and spilled
over the next square.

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

## Third pass, a movable building and longer actions

The [district maps](users-guide.md#modular-tenement-and-workshop) use no
background plate. For the most useful comparison, render `infiltration`,
`tenement` and `yard` at the same window size. The first preserves the framing
of the source. The second trades some of the grime and local shadows for
independent bays and floors. The last exposes repeated patterns, implausible
scale and any prop that depends on its original neighbours.

### Get a repeatable walk from PixelLab

1. Start with a clean, full-body pose from the supplied sheet. Keep the gun,
   boots, backpack and entire tail. A crop of the finished scene can include a
   railing or conceal a boot. The animation model may then animate the bar or
   invent the missing leg. Give it a transparent margin on every side.
2. For a quick gesture study, submit a base64 PNG in `first_frame` to
   `animate-with-text-v3`. Set `no_background` to true and `frame_count` to
   eight. Specify one action and the parts that must stay still. Ask the sentry
   to raise a forearm towards the helmet, the crouching scout to check the
   magazine and the loader to move its hydraulic arms. Check the actual gesture
   at play size. At this scale the scout reads as adjusting her weapon. The
   result cannot establish that a magazine really changed.
3. For travel, the stronger result here used a padded 176-pixel square and
   **the same PNG for both endpoints**. Set `last_frame` as well as
   `first_frame` and request 16 frames. Specify screen direction, alternating
   foot contacts and a fixed camera. One successful action string was “Military
   rifle patrol walking cycle in place towards lower right, complete two steps
   alternating feet, rifle steady, boots clearly lift and plant, stay centred,
   fixed facing and camera, full body.”
4. Save each job ID before polling. Record the charge on completion. Six
   eight-frame studies cost five generations each and four longer studies cost
   eight each. That added 62 to the earlier 704. These are observed charges for
   this run. Verify pricing before repeating the batch.
5. Inspect the returned sequence length and both endpoints. These requests
   produced nine and seventeen images respectively, including the input pose.
   Pack indices zero through fifteen for travel. Including the closing copy
   produces a hitch every stride. Pack the first eight gesture poses and play
   them forwards, hold, then reverse and rest. Preserve the entire canvas on
   every frame. Trimming each frame independently makes the weapon and the
   contact foot jitter.
6. Pack a horizontal strip of 148-pixel squares for each travel direction
   and 134-pixel squares for gestures. Inspect a contact sheet of every frame
   before comparing the strips in motion. Match perceived body height and the
   boot baseline across both sheets. The canvas includes different amounts of
   padding. A common canvas size alone gives unequal characters.

The street loop switches between two independently animated facings. Mirroring
a forward pose would still show the chest on the return leg. The climbers keep
their weapons uphill and reverse the cycle to back down. Their displacement
follows a four-cell flight in 64 ticks. Some foot sliding remains, especially
on the descent. Frame interpolation provides local limb motion. The viewer owns
movement across the grid, torch position, contact shadows and occlusion. These
loops are presentation studies for specific facings.

### Divide the artwork by how it has to fit

- Use imagegen for isolated elevations, a sheet of household objects, large
  freight and a wet material sample. Use PixelLab for character continuity and
  reuse its earlier utility artwork for the turbine, furnace, valves and
  cabinet. Size a door and a human together before accepting a furniture sheet.
  An identical rectangular crop for each object cut into neighbouring rows
  here. Measure the alpha bounds of each item individually. Inspect translucent
  grey mattes on the truck against both light and dark backdrops.
- Start walls as straight front elevations without perspective. In the
  four-column, two-row sheet each cell was 384 by 512. Crop the inset 378 by
  508 face, resize to 112 by 192, then shear vertically by half the horizontal
  distance. The result occupies 112 by 248. The lower edge drops exactly 56
  pixels, so two one-cell railings meet a two-cell bay. Mirror around the
  starting vertex to turn a corner.
- Start each floor with one 440-pixel square. Divide into sixteen 110-pixel
  squares, rotate each 45 degrees on transparency, resize to 114 by 58, centre
  crop to 112 by 56 and threshold the alpha channel halfway. That extra pixel
  of coverage prevents cracks. Check coverage across two adjacent rectangles
  that meet at a negative coordinate. Mirror wrapping a smaller asphalt sample
  created obvious repeating diamonds. Using the whole wet sample improved
  variation. The material still repeats every four cells. Place reflections and
  litter separately to break up broad runs.
- Construct stairs, decks, rails, wires, pipes and banisters from measured
  vector paths. A flight has sixteen steps. Each step advances 14 screen pixels
  and rises 19, including perspective. Keep the near banister separate so it
  can cover the actor. Check a frame with the character at each end. The
  workshop initially clipped the scout at the upper edge of the window.
- Make light stamps from a coloured fill with a separate falloff mask. For
  reflections, multiply the greyscale road texture into that mask. Putting the
  texture in the colour channels left conspicuous black patches around the
  highlights. Reduce the opacity after checking the actual composite. A wet
  highlight also looked like a stain on dry floorboards.
- Quantize to eight bits before clearing RGB under fully transparent pixels.
  Resizing can otherwise leave a nonzero colour at an alpha that rounds to zero
  during export. Check file hashes, canvas sizes, pivots and transparency with
  the extraction audit. Inspect the assembled frame independently. File
  integrity cannot detect an unsupported landing or a guard walking through a
  crate.

### Check the skeleton against the moving sprite

The [scout rig](../examples/tenement/district/recon-rig.json) is an editable
PixelLab pose study. The viewer plays the finished strip independently. Take
frames 0, 4, 8 and 12 from the left of
[the recon strip](../examples/tenement/district/art/recon.png). Each is 148
pixels square. The estimates used the same poses before resizing, on 176-pixel
squares. Multiply each normalized x and y by the frame width and height, then
connect each label to its parent. Keep the transparent padding.

- A call to `estimate-skeleton` on frame zero returned 18 landmarks for 0.1
  generations. The arm and leg endpoints helped locate wrists and ankles. The
  standard estimate lacked the tail and rifle.
- Submit the four frames together to `estimate-custom-skeleton` as `images`.
  Describe the backpack, curled tail and two-handed grip. Set `direction` to
  `north-east`. This job cost one generation and returned a shared hierarchy of
  31 joints. It included six tail joints, both ear tips, rifle midpoint and
  muzzle, backpack, ankles and toes. These checks bring the recorded total to
  767.1 generations.
- In the overlay, the muzzle follows the barrel well. Check the far foot at
  frame 4 and the crossed legs at frame 8 before using the tracks for foot
  locking. The inferred far toe can fall outside the boot. A confident joint
  name does not guarantee a correct contact point.
- To try a redraw, supply the first pose image as `first_frame`, use the
  three fields in the JSON file with `animate-with-skeleton-v3` and supply the
  description, action and direction. The three target poses sample the stride.
  Add intermediate poses for a full cycle. The skeleton endpoint returns the
  requested target frames only. Keep the reference separately.

[MakeHuman Core](https://github.com/vidya-hub/makehuman-core) is a possible
source of human pose references. I inspected its
[pose loader](https://github.com/vidya-hub/makehuman-core/blob/main/mhcore/assets.py)
and the bundled benchmark and T-pose BVH files. Each contains one frame and
the loader initially selects frame zero. The benchmark hierarchy has a root and
162 joints. A trial with that rig would require authoring a stride, projecting
the wrists and feet into the same camera, and preserving the rifle and tail
constraints in the custom rig. No MakeHuman mesh or motion data is included in
the kit.

### Inspect the assembled animation for depth errors

Reversing two placement lines is a useful check once movement leaves the
starting cell. Compare the guard on both sides of a crate, then exchange the
lines and repeat at the same ticks. Use the opaque interior of each sprite for
the comparison. Its antialiased edge picks up the colour underneath.

Check the far and near edges of the landing independently. A single priority
for a whole railing fails where the stair crosses it. Keep the banister
separate and grade its depth along the run. Inspect a mirrored flight too. A
dark stripe over a torch beam can come from clipping the entire cone at the
guard's feet. The cone needs depth along its length. Drawing beams and shadows
before bodies keeps them off foreground uniforms.

### Check the space around a moving sprite

Trace wheel contacts on the grid before placing a long vehicle. The anchor of
the truck in this kit sits at the near corner of its parking bay. Centring a
fence gap on that anchor put the fence through the cab. Check both sides of the
mirrored truck separately. Look up as well, since a ladder descending from a
platform can end inside the bay.

For stairs, hide the climber and follow the treads into the upper room. A
continuous plank rectangle over the flight left only the character's head
visible during the climb. Split it into two side strips and a landing, then
attach the rail to the side strip. Restore the climber and compare frames 15
ticks apart through the ascent and descent. Check the tail at the pause at the
foot, the rifle at the top and the boots across the landing seam. Moving the
lower rail out one cell preserved the original tail motion.

## Five-location production pass

The [location demo](users-guide.md#location-demo) uses local shots 12, 13, 16,
18 and 26 as composition references. The viewer embeds independent pieces. The
source shots, generation jobs and credentials are unnecessary at runtime.

### Choose what must survive a change of layout

Read the references at thumbnail size first. Write down one identifying shape,
one light source and a route you can follow with your eye. Start with the
hardest shape. A visually convincing prop can still be the wrong answer for the
location.

| Shot | Cue retained                            | Correction after assembly                                                                    |
| ---- | --------------------------------------- | -------------------------------------------------------------------------------------------- |
| 12   | Helipad beside a cool operating theatre | Reset the virtual canvas after rotating the marking. Its ring was clipped before projection. |
| 13   | Lamps over dark lily pools              | Move tall fronds away from the stair foot. Inspect the tail against the foliage.             |
| 16   | Suspended crucible and a line of moulds | Align the stream with a mould. Mirror the moulds to follow the x axis.                       |
| 18   | Parallel ranks of brass sockets         | Leave a through aisle. One guard originally walked into the end cabinet.                     |
| 26   | Striped awnings facing a cold store     | Remove an overhead cable that masked the scout's head.                                       |

### Match the tool to the geometry

For furniture, submit one isolated object to `create-image-pixflux` with
`isometric` and `no_background` enabled. Use `low top-down` and `south-east`
for the first pass. The market request described a street stall under a large
red and ivory striped canvas awning, wooden crates of bright oranges and a warm
lantern on a post. Naming the contents and canopy together preserved their
relative positions. Generate separate fruit boxes as well so the display can
continue beyond the canopy.

Check each dimension before submitting a batch. The service rejected 218 and
222 pixel squares with HTTP 422. Requests at 216 and 220 succeeded. Both axes
divisible by four worked across this batch. Save the request and returned image
under the same stem. Resume by skipping completed images. Record the job
identifier before polling asynchronous texture jobs.

For walls, switch off isometric projection and request a flat front elevation
filling 128 by 208 pixels. Resize to 112 by 192, then shear vertically by half
a pixel per column into a transparent 112 by 248 canvas. A wall generated with
its own perspective would acquire a second slope. For the hospital, describe a
worn tile wall, horizontal red stripe, pipes and a fluorescent light. For the
conservatory, specify dark glass and iron tracery. Inspect two copies side by
side before building a long wall. A striking moon in the factory window repeats
in every copy. Alternate windows with solid bays.

Use `create-texture` at size 64 for the water, ceramic and iron materials.
Project the square at 45 degrees to a 112 by 56 diamond. Keep a little overscan
before the final crop. The continuous floor test checks coverage at joins. A
seam-free floor can still have an obvious repeated motif. Break up long runs
with surface wear, shadows and light pools.

The first casting request produced a small machine standing on a base. The
reference needed a hanging vessel with a visible mouth and a long falling
stream. A transparent ImageGen cutout supplied that silhouette. At 464 pixels
high the splash sits about 36 pixels from the left edge. Anchor the stream over
the receiving vessel and mirror the offset with the image. Keep sparks on a
separate loop. A frame containing the bucket and every spark would cost more
space and risk movement in the chains.

This run used 31 successful PixFlux requests at one generation each and three
texture jobs at 15 each. The balance decreased by 76 generations. These figures
include rejected visual candidates. They describe the observed batch, not a
price guarantee. The original walk, gesture and climbing strips were reusable
across all five scenes.

### Repeat the inspection

1. Run `cargo test --lib clearance`. Look for obstructions at
   every patrol cell and supports at both ends of each flight. A side rail at
   the start of an aisle can be legal. The same rail one cell farther along
   cuts across the walk.
2. Export the [contact sheet](users-guide.md#location-demo). The climbers
   have different phase offsets. Ticks 148 and 68 catch both at rest at the
   bottom and top respectively. Tick 30 reveals partial occlusion. Keep the
   column order fixed between revisions.
3. Follow a full return trip in the live window. Check hands, tails, foliage
   and lamps against the closest foreground edges. Recheck after moving
   anything tall. Moving the exchange guard into a clear cell still left the
   figure hidden by a lamp on a different diagonal.
4. Pause, switch away and return. The two captures should be pixel-identical
   at the same size. Resize, select a different tab by mouse and resume.
   Compare a crop outside the rain strip to confirm that the actor moved. The
   rooftop beacons, pool highlights and foundry sparks also have independent
   loop tests on a dry background.

## Taking the kit to 29 playable locations

The [starting boards](production/operations.jpg) use a batch of 32 PixFlux
generations. Each returned a cost of one generation. Start with a distinctive
silhouette. For the municipal baths the diving platform reads from a distance,
whereas extra blue tiles could just as easily belong to a hospital.

For the fountain, ask for a circular two-tier ornate stone mall fountain with
splashing illuminated turquoise water and a stone rim. Use a 232-pixel square,
a low top-down view, south-east direction, isometric projection, highly
detailed shading and a transparent background. Keep the shared description of
New York at night with muted dark colours and warm amber highlights. Grade and
resize each isolated result before placing it beside an existing actor.

Review the output twice. A contact sheet of props catches unexpected camera
angles. A second sheet with actors, labels and the grid catches problems that
are invisible on transparency. A tree hid a stair marker and the foundry vessel
obscured a squad member. Moving these towards the perimeter helped more than
shrinking the entire kit. Check the hard footprint separately. A perfectly
aligned illustration of a cabinet can still be walkable if its
[dressing entry](../examples/tenement/play/dressing) lacks the blocking prefix.

## Vertical districts

For the 29 landmarks and eleven shared pieces, use a single low top-down
isometric PixFlux object per request, facing south-east. Ask for a transparent
background, detailed shading and desaturated industrial materials. Start with a
concrete silhouette such as a rooftop wooden cistern on short steel legs.
Include the stand in the description. A floating tank looks plausible in
isolation and immediately wrong beside a stair.

Choose square canvases divisible by four. A 145-pixel request failed, and 154
pixels still failed the next validation step. A 152-pixel request worked. Keep
a successful output by name and retry only the rejected jobs. Check decoding
before marking the file complete. Trim transparent margins and fit within 110
by 155 pixels without enlarging. Compare all assets on a dark contact sheet
before using them. The generated forklift reads as a truck and the rocket ride
resembles a car. Treat those as yard and amusement props. Use grid-aligned art
for the walking surface and reserve the generated scaffold tower as solid
equipment.

The first gallery render left the bridge floating in black space. Dimmed lower
floors, illuminated edge rails and the occasional support give the same plan a
readable height. Check the lowest view too. A support that looks right under a
bridge can land on a route downstairs.

## Pick a model by the joint to conceal

The [landmark workshop](production/landmarks.md) used 483 source images from
PixelLab. These were candidates. Some were discarded, several became parts of
the same object and cut other objects into modules. The numbers below are the
`usage.generations` returned for this batch. Read the usage on each job before
estimating a run.

| Task                          | V2 endpoint          | Images | Generations each |
| ----------------------------- | -------------------- | -----: | ---------------: |
| Material sample               | `create-texture`     | 28     | 15               |
| Flat wall elevation           | `create-image-pixen` | 40     | 1                |
| Transparent furniture         | `create-image-pixen` | 351    | 1                |
| Large object with fine detail | `generate-image-v2`  | 64     | 25               |

Use the [API schema](https://api.pixellab.ai/v2/openapi.json) to check the body
for the chosen endpoint. The texture request took `size` and a description. The
image requests took an `image_size` object with `width` and `height`. On this
run the transparent Pixen request had a 65,536-pixel area limit. A 240 by 268
plant fitted it. The 224 by 202 lobster counter failed a different constraint.
Changing its height to 200 made both axes multiples of four.

The seam determines what to ask PixelLab for.

- **Pavement.** Ask for a small, square sample of the material under even
  light. Give the surface a name, scale and condition, for example dark
  weathered concrete with coarse aggregate and faint shuttering lines. Inspect
  it repeated four times both ways. The most conspicuous crack will become a
  grid. Put distinct damage on separate decals.
- **A row of windows.** Ask Pixen for a full-bleed, straight-on elevation.
  Use `view: side`, `direction: south` and `no_background: false`. Leave out
  the floor and people. Project it onto a vertical face once. Mirroring a lit
  face can put its highlights on the wrong side. Check the join at a corner,
  with the lamps switched on.
- **Loose furniture.** For Pixen, use `view: low top-down`,
  `direction: south-east`, a selective outline, high detail and a transparent
  background. Specify the support and what is on it. A tray of crabs on an ice
  counter sets the scale better than a list of seafood. Check for loose pieces
  near the edge. A stray envelope enlarged the bounds of a pigeonhole unit and
  moved the cabinet off its mark.
- **A focal object.** Spend the larger canvas on one recognizable form.
  For the beomjong, the useful part of the 512 by 512 prompt was “one heavy
  cast bell with intricate relief carvings of clouds and cranes, bronze patina
  with dull gold glints, ornate wide floral band at lip”. Asking for the crown
  and chain without a stand left room for the separate striker and roof. For
  the parking ramp a 672 by 384 landscape request kept the turn broad enough to
  read. Judge the lane against a car at the final size, before fitting the
  railings.

A generator has no knowledge of the board's projection. Recover the ground
contact from the final alpha bounds and inspect the object between two units.
For long infrastructure, register the bends, straight sections and end fittings
on the grid. Use the same control points to place the solids and the art. A
sorting belt that turns the right corner but passes through the operator is
still a failed placement.

### Save enough evidence to make the next iteration cheaper

Keep a record by asset name in scratch. Save the request without headers, the
response's job identifier and usage, and the decoded output. A pending job can
be polled again with `GET /v2/background-jobs/{id}`. An empty file is not a
completed image. Verify the entire image decodes before reusing it. A 422
response usually needs a change to the body. Replaying it unchanged will rarely
help.

Compare the artwork in three passes. First compare silhouettes on a neutral
contact sheet. Next inspect the ground camera at play size with the interface
up. Finally look at each cutaway against the overhead plan. The second pass
caught an entire squad behind masonry at the pump station. The third caught the
museum skeleton cutting through a gallery. A route check cannot see either
problem. The game now samples the visible body at each deployment in addition
to checking the map.

After the interruption, a ledger matched the local directory name, receipt,
server job identifier, expected frame count and decoded frame count. The ten
missing results were fetched the ten missing results by their saved
identifiers. Three other submissions had only an empty directory. With no
positive evidence that the service had rejected them, those submissions stayed
out of the next batch. Treat an interrupted POST as an unknown outcome. A retry
of the GET for a known job carries a different risk from submitting the work
again.

On the second pass through the upper floors, three small props per venue went
much further than another large centrepiece. On the liner, upholstered seats,
the chart table and drinks bar made the difference between a second engine room
and a passenger deck. Register the largest objects first. Check the remaining
free space on each floor, including the partial floor visible from below,
before commissioning the small pieces.

### Test the whole action before accepting a contact sheet

For the [tactical animation workshop](production/motion.md), compare a fixed
first and last pose with an unconstrained ending. The first works well for a
reload. On a disabled loader the very same constraint makes the machine bounce
straight back up. A ten-frame action can return eleven images. Retain the
endpoint only for a held finish. Check the entire take for clipping, including
brief muzzle flashes and the highest point of a mechanical stride.

The packer records which opposite angles share a mirrored take. A guard's
missing left shot uses the opposite profile. Copper and Indigo use their rear
magazine handling for the missing rear interaction. These three submissions
lacked acknowledgements. Reusing a matching gesture avoids gambling on a
duplicate charge. Mirroring can also reverse the side of a sling. Inspect
adjacent directions together, especially on the shield unit.

Check scale after the glow and alpha threshold. A handful of hot specks on
otherwise excellent utility poses looked like a shot. Limit the spark mask to
the affected actions. Apply the same size to each frame in a take, reducing it
just enough to keep a clear border even in the most extended pose.

### Put the person in the review image

For [scale and alignment](production/qualification.md), ask for a single
recognizable object on transparency. State which way the long edge runs on
screen. Reserve the horizontal area first. A canvas of 512 by 512 describes the
source resolution. It sets neither the axle spacing nor the height of a person
in the game. For one Pixen route a request over 65,536 pixels failed
validation. The same route rejected a height indivisible by four. Check the
model and operation before reusing dimensions from another endpoint.

Judge a luggage cart by its wheels, handle and bags. A beautifully lit
replacement came back looking like a small locomotive. Reject that image early.
For a cage, insist on being able to see through the mesh. Check a cutout on a
contrasting surface before accepting it. A chequerboard can be opaque paint.
Give the whole crate breathing space on every side and ask for another take if
straps or wheels run off the canvas.

Inspect the reverse view of a seat before committing dozens of copies. Rows in
a stadium are a legitimate repeat, but showing the backs from the field turns a
stand into a barricade. A procedural rake makes the spacing and viewing
direction explicit. Bake oxide, leather or a small piece of fabric into that
geometry at the end. The ferry uses the same division of labour. A sampled
finish handles corrosion. Projected faces put the ramp, vehicle lane and
passenger bridge at three predictable contact points.

One facade repeated nine times erased the difference between the courtroom and
the corridor outside. For wall samples, a sheet of flat, straight-on panels
from ImageGen worked better than projecting an already oblique building twice.
Give the quiet bays the same palette and sill line as the opening. Save the
ornament for one or two panels. A pass over the complete floor can then decide
where a door belongs.
