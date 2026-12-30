# Select the generator by the seam

Use the [live schema](https://api.pixellab.ai/v2/openapi.json) for each `/v2`
route. The examples below are request bodies to review, without authentication
or submission. Compare
[the original trials](../../../../docs/pixellab-field-notes.md) before
increasing a batch.

## Square material

Choose `POST /create-texture` for a repeated surface. In a production pilot,
asking a general image generator for wet asphalt produced an entire street with
a vanishing point. Describe material, grain, scale, and light.

```json
{
  "size": 64,
  "description": "Blue-green hospital ceramic, fine dark grout, low contrast, diffuse overhead light, flat material"
}
```

Inspect a four-by-four repeat. A single bright chip can form a distracting
diagonal even if all edges join. Keep drains, pools of light, directional
stains, and paper on separate layers. For terrain transitions consider
`/create-tileset` after checking the adjacency scheme and camera. For a raised
drain `/create-isometric-tile` can provide a useful silhouette. Even a thin
tile can include a thick visible edge. Seat it over a continuous floor.

## Wall or loose object

For a full-bleed elevation, try `/create-image-pixen` with `view` set to `side`,
`direction` to `south`, and `no_background` to false. Specify a straight-on
surface with no floor, people, or perspective. Match the sill and head height
across variants.

For loose furniture, start from this transparent Pixen example.

```json
{
  "description": "One enclosed ticket desk, low amber grille, long sill slopes down right, four feet, isolated",
  "image_size": {"width": 240, "height": 268},
  "view": "low top-down",
  "direction": "south-east",
  "outline": "selective outline",
  "detail": "highly detailed",
  "no_background": true
}
```

Here 240 × 268 = 64,320 pixels, within the observed 65,536 transparent area
limit. Both axes divide by four. A 224 × 202 request failed despite its smaller
area. A height of 200 worked. Confirm constraints against the current schema.
The older `/create-image-pixflux` accepts an explicit `isometric` flag and
shading controls. Copying those fields across models is unsafe.

Use `/create-1-direction-object` with related item descriptions for a family of
independent machines. One 96-pixel run returned four candidates. Compare them
before naming or registering files. A series of appliances is unsuitable as a
rotating or animated prop.

## Focal object and ImageGen

Use `/generate-image-v2` for a large detailed object, with approved style or
subject references when useful. A 512 × 512 bell and a 672 × 384 ramp were
successful source canvases. Specify which parts to omit. A suspended bell needs
space for a separately drawn crown support, striker, columns, and pavilion
roof. Scale a curved ramp against a car, then derive the visible opening from
its actual footprint.

For ImageGen, provide the approved reference when transforming it. Request a
transparent isolated sheet with separation between objects, or an opaque front
elevation with common bay dimensions. Keep the floor out of a wall drawing. An
example brief follows.

> Four straight-on tenement bays, same trim and sill lines, muted sea-green
> plaster, two quiet sections, one conduit repair, one working door. Equal
> margins between bays. No street, no occupants, no perspective.

Inspect the alpha bounds of every item separately. A fixed grid crop can cut
through a neighbouring row. A generated empty scene can help compare mood and
composition. Keep it separate from the reusable map and its occluders.
