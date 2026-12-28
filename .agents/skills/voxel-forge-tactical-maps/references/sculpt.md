# Edit native layers and export one section

Read [ADR 0003](../../../../docs/adrs/adr-0003-district-sections.md),
`tools/sculpt.py`, and `tools/borough/site.py`. Select a recipe from `VENUES`
by one-based stage number. Inspect its deployment alongside
`tools/borough/deployment.py`. Keep recipe order stable because it identifies
the campaign stage.

## Check the axes first

World cells are `(x, y, z)`, with z the storey. Voxel Forge uses Y as height.
Ghost Nyan writes a voxel at `(x, 4z + h, y)` in layer z. The first sample
`h = 0` carries the surface colour. The three above it encode solid volume,
link type, or clearance. Reusing one material colour for two different surfaces
makes reverse lookup ambiguous.

Each of three storeys spans x = −14…14 and y = −10…10. Rectangles use inclusive
end coordinates. `deck(1, "tread", (-2, -2, 2, -1))` adds ten cells. The
tenement's first stair starts at `(-8, 2, 0)` and reaches `(-8, -3, 1)`. It
climbs toward negative map Y.

A connected editor can use `voxelforge_place_many` or `voxelforge_fill_box` to
prototype a volume in a separate scene. Both tools use the active layer. Call
`voxelforge_set_active_layer(index, scene_name)` first. The connector's box
tool accepts no layer argument. The native `VoxelScene.fill_box` used in
`Site.deck` accepts an explicit layer. Check the layer and preview the result.
Translate accepted changes into the recipe. VOX does not carry the game's
entire contract for openings, objectives, markers, and painter order. An editor
preview cannot certify a tactical route.

## Place the architecture

1. Start from a venue recipe. Lay floor masks with `Site.deck`, cut voids
   before props, and lower water with `channel`. A `terrace` has a solid
   underside. For a bridge with a playable route below, use a deck, narrow
   supports, and explicit clearance. A solid terrace would seal the route.
2. Add `Site.flights` for both transitions. Put landings on supported cells
   and leave enough room to enter and leave. Mark exposed ledges with `shelf`.
   Reserve crewmates, hostiles, switch, residents, exit, and roof objectives
   before dressing the map.
3. Use `prop` for physical objects. For a new key, first pair the reviewed
   registration with the installed PNG as described in
   [asset qualification](../../pixellab-isometric-environments/references/qualification.md).
   For a 3 × 2 support centred at `(8, 5)`, `shoulder` spans x = 7…9 and y =
   4…5. Even spans extend toward negative coordinates. Declare high parts in
   `borough/headroom.py` so an upper deck cannot cut through a crane. Reserve a
   belt or pipeline with `borough.services.chain` along its real path. Keep a
   fence strip clear of the entire truck footprint.
4. Use `mark` for paint or components already covered by a reservation.
   Typed architectural marks additionally create shared sides during export. A
   contact shadow alone does not reserve space. Vary wear by site, material,
   and world position so a pan or rebuild cannot shuffle it.
5. Call the existing `sculpt.build(recipe)` path. It finishes the site,
   encodes the section, and checks it. Export all sections with the normal
   script. Compare geometry and paint from the same revision.

## Diagnose the export

An expanded section starts with 63 rows of 29 cells. In zero-based row `r` and
column `c` the world point is `(c − 14, r % 21 − 10, r // 21)`. A dot is floor,
a dash void or water, a hash a solid, a caret a reserved stair shaft, and `S` or
`H` the lower landing. Digits 1–4 place the squad. Digits 5 and 6 place the
rifle guard and shield. The loader has a separate roof post.

Stamp records give a key, x, y, storey, width, and height. A suffix such as
`@3x2` denotes support independently of repetition. A leading `+` retains a
feature while inspecting the floor below, `:` marks a temporary edge there, and
`-` reflects the art. Check the slice above and below a changed support. A
retained roof cannot float above a missing plinth.

The expanded layouts are authored. Seeded service equipment can vary within a
reservation. If proposing procedural geography, keep a versioned seed and
ordered edit list, protect mission cells, bound retries, and preserve failing
seeds. Revalidate the complete edited map. Do not claim that changing today's
seed generates a new building.
