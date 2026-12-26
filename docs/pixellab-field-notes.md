# PixelLab field notes for Ghost Nyan

These notes record the December 2026 tenement experiment. The output lives in
[the example](../examples/tenement/). See the
[map instructions](users-guide.md#tenement-viewer) to inspect the assets in
context. The [API overview](https://www.pixellab.ai/llms.txt) explains the
service. The [live v2 schema](https://api.pixellab.ai/v2/openapi.json) defines
each request. Recheck it before budgeting a new batch.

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
subsequent work inside PixelLab. The downloaded candidate PNGs sufficed for
local composition.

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

Expect both the image and page dimensions to be 232 by 58 for people or 336 by
84 for the loader. Compare the rendered actor across ticks zero, one and four
outside the rain. A whole-screen change could come entirely from the weather.
The example tests cover this regression.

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
