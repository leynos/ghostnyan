# ADR 0003: Author the board and the cutaway together

## Status

Accepted for the expanded operations.

## Date

2026-12-27.

## Context and problem statement

A sorting line takes up several squares, turns corners and blocks movement. A
terrace also occupies space vertically. A separate drawing of either could
drift away from the obstacles used by the pathfinder. Conversely, the opacity
of a pixel cannot decide whether a unit may walk under a gantry.
[ADR 1](adr-0001-operation-geometry.md) requires explicit links and a single
board. We also want each location to work without a network or editor.

## Decision

Use native Voxel Forge layers for placement. Each storey owns four vertical
samples. The first carries the surface material and the three above it carry
occupied space, shafts and landings. A recipe reserves the footprint before
placing equipment. It can also mark a surface without blocking it, for example
where a running track crosses the grass. Check both ends of each link, every
intermediate shaft cell and the entire opening above the flight. Flood the
exported cells from extraction. Keep the six ground posts in the grid so a
change of floor or footprint cannot leave the crew or patrol standing in a
void. Reject repeated and missing posts. Check reachability with the game's A*
implementation as well as the independent flood fill. Test projected visibility
separately from connectivity.

Export the occupied grid, link ends and painter's instructions as one
[section](../developers-guide.md#sculpt-the-vertical-campaign). The game embeds
those sections. Its district adapter alone constructs the board and supplies
the cutaway to both the game and the atlas. The simulation keeps ownership of
movement, observations and results. The art adapter owns repeat phase,
attachment points and per-pixel depth.

On a floor cut, keep the depth and reduce the brightness of visible lower
surfaces. A solid podium may retain its top and furnishings even when the
camera is below it. It cannot conceal a route through the podium, since every
cell below that top is reserved. Show the top landing of each flight and
selected ledges one storey above the cut. Cap an exposed edge only while its
adjoining surface is hidden. Cut the rest of the gallery away so the player can
inspect the route underneath. Only the inspected floor accepts destinations. A
canopy which would conceal the inspected storey lifts away with the roof. An
exhibit that spans two storeys stays visible from the gallery. It lifts away at
roof level.

Allow an additional water surface below a channel. Its negative storey belongs
to the painter and the voxel model only. Do not export another floor of
destinations. Surface reflections use the depth of the actual paving. They
never enter the set of occluders.

## Consequences

Changing a conveyor path moves both the cover and the belt. A template can vary
its machinery by seed while retaining a reachable board. The exported VOX file
is useful for inspecting mass and headroom. It cannot recover the order of
painted decals, fixture anchors or navigation links. Edit the recipe and
regenerate both outputs. Exports from the earlier vertical prototype require
regeneration. The compact boards keep their existing format.

A voxel reservation is conservative. It does not prove that a carved beam meets
a post in projection or that a tyre survives overdraw. Compare the
[playable views](../production/landmarks.md) with the overhead plans and
inspect a moving operative on both sides of a foreground edge.
