# Build surfaces and furniture that fit together

[Workshop setup](README.md#set-up-once) · [Next workshop](staging.md)

A ceramic floor and a tiled wall look similar in the hospital. They need
different source drawings. A floor must repeat in both directions. A wall must
meet its neighbour at the right height. A stall can have a unique silhouette
because the next stall can sit several cells away.

![Hospital and glasshouse walls, market furniture, floors and rail](kit.png)

## Start with a square material

The generic image generator gave us a street when we asked for wet asphalt. Its
perspective would repeat a vanishing point on every tile. For the hospital
floor we used PixelLab `POST /v2/create-texture` with this shortened
description.

```json
{
  "size": 64,
  "description": "dark blue green glazed ceramic floor tiles, fine dark grout and soft reflected light"
}
```

The other materials used the same endpoint. The pool needed ripples and silver
reflections that survived reduction. The foundry needed dark steel panels with
seams, scratches and rivets. Keep lamps, posts, litter and strong pools of
light separate so they can break up repeated areas.

Try the geometry with a chequerboard before projecting a texture. This
ImageMagick exercise uses a synthetic square so it runs offline. Replace
`square.png` with a square swatch to try your own material.

```sh
magick -size 64x64 pattern:checkerboard "$scratch/square.png"
magick "$scratch/square.png" -alpha set -background none -rotate 45 \
  -resize '114x58!' -gravity center -crop 112x56+0+0 +repage \
  -channel A -threshold 50% +channel "$scratch/diamond.png"
magick identify "$scratch/diamond.png" "$art/tiles.png"
cargo test --lib continuous_floor
```

Both diamonds should measure 112 by 56 pixels. The two extra pixels before
cropping give the edges enough coverage. The test checks joins in the embedded
kit. It cannot inspect your scratch file. To check a candidate in the viewer,
substitute it for a floor asset in a disposable checkout and rebuild. Look for
pinholes and for patterns that repeat in diagonal bands. These are different
defects.

For a larger asphalt or plank sample, divide a 440-pixel square into a
four-by-four grid before projecting the pieces. The
[material lookup](../../examples/tenement/district/mod.rs) picks the variant
from the world coordinates. At x = −1 the column is 3. At x = 0 it is 0.
Restarting the count at each rectangle breaks the pattern when a room is split
into strips.

## Project a front elevation once

Use `create-image-pixflux` with `isometric` and `no_background` both false for
a solid panel. We requested a 128 by 208 front elevation, edge to edge, with no
floor. The hospital prompt specified dirty pale tiles, a horizontal red stripe,
oxygen pipes and a teal fluorescent light. For the conservatory we substituted
glass panes and iron tracery.

Resize the face to 112 by 192. Move each column down by half its x coordinate,
allowing another 56 pixels below. This example maps three corners of a
synthetic face to show the slope.

```sh
magick "$scratch/square.png" -resize '112x192!' -virtual-pixel transparent \
  -define distort:viewport=112x248+0+0 \
  -distort Affine '0,0 0,0 112,0 112,56 0,192 0,192' "$scratch/bay.png"
magick identify "$scratch/bay.png" "$art/ward.png" "$art/glass.png"
```

All three panels should be 112 by 248. One bay spans two cell edges. Mirror it
about the starting vertex for the other wall. If windows lean twice as far as
the railings, check whether the source already contained perspective. If every
window contains the same moon, mix in solid panels.

## Furnish the room

Place a person and a door first. Compare the bed, terminal or counter with the
person's waist and hands. Keep feet and wheels on the walking surface. Build
rails and stairs to measured paths. Generated fences often came with their own
ground and ended a few pixels short of the next post.

For wet surfaces, put greyscale texture in the falloff mask of a coloured
reflection. Putting it in the colour channels left dark patches. Inspect the
same light over dry boards before sharing it between rooms. Compare the finished
[hospital](../../examples/tenement/hospital.map) with the
[foundry](../../examples/tenement/foundry.map) to see which lights belong to
the architecture and which belong to the equipment.

## Project interiors from Sculta

A washing machine needs a top, a front and a recessed drum. The whole room can
still be a single wall stamp. The small models in
`tools/borough/patterns/rooms` use named parts as material assignments. Author
the window along the horizontal axis with depth behind the glass. Keep the
origin when exporting the complete scene. Exporting the last part alone can
leave a room containing only its lamp.

With Sculta 0.6.0 installed, run the following from the repository root. Supply
the path to the Voxel Forge source tree on `PYTHONPATH` for the district
painter.

```sh
uv run --script tools/rooms.py --sculta sculta
uv run --script tools/paint.py
uv run --script tools/test_rooms.py
```

The optional first command uses trimesh to resolve the transforms in each
binary glTF scene. It bakes 224-pixel square plates with depth testing. Commit
these alongside their models. The ordinary painter needs only the plates. In
`borough.recess.inset`, the original wall supplies the frame. The room sits
behind the sill and glazing bars. The common façade projection adds the final
shear, so the plate cancels that shear in advance for surfaces running into the
room. For an opposite wall the renderer mirrors the entire assembly, keeping
the glass in front of the stock.

For Wash Day, Return to Sender and Coming Attractions, measure a washer seam, a
parcel lid and the brass armrests **before** adding the window bars or balcony.
Project the plate with `surfaces.facade` first. The 224-pixel square becomes a
168 by 192 pixel wall, so the vertical displacement due to depth needs a factor
of 168/192 before the shear. Hold the trim plane half a metre behind the
opening fixed. Apply the same factor to the cushion fabric and the armrest
highlights. On a correctly projected lid, adding half the column number to the
row leaves a constant within raster rounding. Checking only the fronts misses
this error because the wall shear already aligns them.

Party Line uses the Sculta plate for lighting. The foundry painting supplies
the weathered steel, four ceramic ribs per stack, clamps, and the full cable
runs. Fit the entire painted panel behind the return. Cropping off its bottom
edge severs the red loops. Check the riser, bend, and lower return on both wall
orientations after the atlas reduction. Compare the highlights against the
source before accepting a change to the shaft positions.

The shop cornice uses a separate construction. The back edge, short return and
three fascia bands extend the existing cutout upwards. Preserve its bottom
pivot and check three adjacent bays together for holes along the seam.

## Make neighbouring bays distinct

Winter Garden has six views on each floor. A painted dome, a silhouette of
towers, the glasshouse structure and different planting heights break up the
long elevations. Start both wall runs at the same back vertex. Check that
adjacent panels differ horizontally and vertically, including the two views
meeting at the corner. Only the garden family accepts indices 4 and 5. Both
reuse the leaded frame from panel 0.

The painter passes matching plates to `borough.alcoves.recessed` through
`borough.recess.inset`. Use this path when the original foreground must
survive. For example, keep the museum arch and marble portrait in front of the
modelled recess, and the cinema curtains in front of the box seats. The cold
store retains reflections and condensation over the lit shelves. Inspect both
orientations under the stage lighting before accepting a bake.

## Project the theatre box

Keep the gilded front separate from the fabric and the seat backs. Wrap the
painted fan ornament around the visible half of an ellipse after projecting the
wall. At each screen column, use the nearer intersection with the rail. The
underside should extend beyond the wall at the crown and leave both joining
edges clear. Check the mirrored bay as well as the original.

The Sculta bake uses the colour, normal, and roughness maps in
`tools/borough/patterns/rooms/oxblood`. A grazing light picks out the nap
before the painter adds the seams and brass armrests. Each chair samples a
different piece of cloth. The game loads the finished wall image.

To reproduce the fabric with
[machin-texgen 0.5.0](https://github.com/javimosch/machin-texgen/releases/tag/v0.5.0),
set `out` to a scratch directory. Run the following from the repository root,
then repeat the Sculta and district bakes above.

```sh
rooms=tools/borough/patterns/rooms
TEXGEN_TELEMETRY=0 texgen render "$rooms/oxblood.mat" \
  --seed 20 --size 128 --out "$out/velvet"
for map in albedo normal roughness; do
  cp "$out/velvet/$map.png" "$rooms/oxblood/"
done
```
