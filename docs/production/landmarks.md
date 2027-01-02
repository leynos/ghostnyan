# Build a landmark that still works when the player moves

Start with [the campaign index](../location-guide.md). Pick a location and
sketch the route from the entrance to the objective. Include the places where a
player can go above, below or behind something. For the parcel office, draw the
belt and the two ways around it. For the pavilion, draw the approach and the
stone terrace before drawing the bell.

The expanded boards use [Voxel Forge](https://github.com/leynos/voxel-forge)
for solids and clearances. The painter uses those same placements. A single
image of a convincing hall offers no way to walk behind its first pillar. Give
the pillar its own footprint and anchor.

![Six playable cutaways showing the pool, skate park, garage, museum, bridge and liner](landmarks.jpg)

*Figure 1. Ground level at the baths, concert stage, car park, museum,
drawbridge and liner. Each picture is a crop of the opening view in play.*

## Find the right recipe

Follow the ordered list in [sculpt.py](../../tools/sculpt.py). Work on the
smallest useful part of the composition.

| Module in `tools/borough` | Examples to study                                    |
| ------------------------- | ---------------------------------------------------- |
| `blocks.py`               | Tenement services, laundry rows and department store |
| `offices.py`              | Parcel belt, court and exchange                      |
| `civic.py`                | Pool, skate bowl, stage, beomjong and pavilion       |
| `transit.py`              | Roadworks, ramps, rail infrastructure and floodwater |
| `mills.py`                | Scrap yard, foundry and oil field                    |
| `culture.py`              | Conservatory, suspended exhibits and auditorium      |
| `quay.py`                 | Junction, drawbridge and stadium                     |
| `promenade.py`            | Amusement pier, market and office plaza              |
| `harbour.py`              | Container stacks, ferry and liner                    |

Start from a clean build and capture the opening. This example uses the
player's camera without opening a window.

```sh
git scratch create active workshop --purpose "Compare landmark edits"
out=../ghostnyan.scratch/active/workshop
cargo build --release --locked --example tenement
game=target/release/examples/tenement
"$game" city 5 0 "$out/before.png" 10
```

## Carve a path in three dimensions

One screen diamond measures 112 by 56 pixels. One storey rises 192 pixels.
Positive X goes down and right. Positive Y goes down and left. Raising Z moves
the surface towards the top of the screen. In the Voxel Forge scene, the
corresponding axes are X, Z and Y. The vertical coordinate of the walking
surface is four times the storey number.

1. Lay decks with `deck`. Bounds include both ends. A later material can cover
   part of an earlier one. Use `cut` for holes. A patch of harbour water has
   visible texture but no traversable surface. Use `channel` to cut a spillway
   through the ground and place water one storey below. Compare
   `transit.highwater` with the pool rim in `civic.baths`.
2. Build solid podiums with `terrace`. The face panels hang on the two near
   edges. A gallery leaves clearance beneath it. Use `shelf` for the strip of
   an upper floor that should remain visible from immediately below.
3. Call `flights` with the foot of one stair and one ladder per transition.
   A stair rises towards negative Y over five cells. A ladder arrives one cell
   behind its foot. Keep both landings clear. The builder cuts the opening
   through the upper floor and reserves the shaft below it.
4. Add machines and furniture with `prop`. A size of `(3, 3)` occupies the
   centre and its eight neighbours. An even span extends the extra cell towards
   negative coordinates. Allow room for a boot, a tail and a long weapon in the
   adjacent lane. Check the actor from both sides.
5. Use `mark` for a finish or a component of an existing reservation. A
   painted line never creates a wall. A `fence` blocks the occupied cells, so
   leave out the gate cells when laying the fence.

6. Choose four entry tiles and two security posts in `deployment.py`.
   Check them at the opening zoom with the labels turned on. The extraction tag
   sits below the diamond. It can cover the head of a character standing one
   tile further along each axis, even on an empty floor.

In `offices.post`, move one of the bends in `path` by changing both points on a
straight segment. The following call connects control points with straight
sections and elbows. Each belt cell becomes solid. Parcels sit on those same
reservations.

```python
parcel_belt(s, 0, path)
```

Try a diagonal segment in a disposable copy. The builder should reject it. A
different mistake, blocking the last route out of a pocket, is detected only
after the entire floor has been built. Never accept a new screenshot without
rebuilding the board.

## Split at physical joints

The beomjong shows why a large sprite needs more than one attachment point. In
`civic.pavilion`, the bronze bell stands over a three-by-three reservation. The
suspended roof uses the same plan coordinate at a different height. The striker
and its suspension share a second coordinate. Each carved post has its own
footprint. Moving a post changes where a unit can stand. Moving the roof
changes the silhouette.

The bowl takes the opposite approach. It is a continuous surface sampled into
nine registered patches. Its curves and stains cross the seams. The flooded
centre is blocked. Units walk around the rim and use the authored links to
change storey. The lane ropes in the bath and the points in the rail yard also
need to line up across cells. Project these details together before cutting the
pieces. Avoid asking a generator to guess the same angle twice.

Where the route itself has a distinctive shape, derive the image from the
route. The stadium in `track.py` uses the same radii for its surface tags and
paint. Represent just one bend. Drawing a whole athletics field inside the
board made the goal smaller than a player. Repaint only the slivers where a
curve crosses a tile boundary. A translucent line over the stair-stepped
surface leaves the corners visible.

For the helix in `transit.garage`, cut the aperture first. The outer lane needs
enough room for a car. Mark the curved edge so a square hazard strip does not
appear over the road. In `helix.py`, draw the lower turn, the upper turn and
then the apron, reusing the road sample. The lower lane is scenery beyond the
edge of the playable board.

For the museum and mall, measure the endpoints of the tread centreline and a
vector across its width. Register these against the run, rise and width of the
actual stairs. Split off the near handrail so it can hide a boot moving behind
it. The escalator originally sat one tile beside the working link. Inspecting a
single still of the equipment missed that error.

Use [the PixelLab notes](../pixellab-field-notes.md) for source art. The files
under `tools/borough/patterns` include flat material samples, wall elevations
and source illustrations. Most fitted objects under
`examples/tenement/district/scenery` are inputs. The ferry, booking office,
gangway, seats and cinema screen are generated at their final scale. Keep
transparent margins small and compare feet with a 112-pixel diamond at native
size.

| Prefix           | Placement and use                                             |
| ---------------- | ------------------------------------------------------------- |
| `g.`             | A sixteen-cell repeat sheet anchored to the world grid        |
| `d.`             | Contact shade, a lamp reflection or a painted surface marking |
| `i.`             | Inset that can span a cut in the surface, such as the helix   |
| `w.`             | Three-cell elevation on a rear or side boundary               |
| `p.`             | Prop, usually positioned by its contact with the floor        |
| `b.`             | One section of a pipeline or conveyor                         |
| `a.`, `n.`, `t.` | Flight, handrail, ladder and landing components               |
| `e.`, `r.`       | Edge facing and parapet                                       |

[Check the scale and alignment](qualification.md) before placing a prop. Keep
exceptional attachment offsets in [mounts.py](../../tools/borough/mounts.py). A
positive bottom offset allows the foreground part of a footprint to extend
below its centre. A negative offset raises a suspended component. Test the
contact in the full scene. A sprite's last opaque pixel can be a shadow, a
suspended cable or the end of a spout.

## Give surfaces a local character

Choose a base tint, reflectance and repeat scale in `surfaces.SURFACES`.
Register a matching colour in `site.MATERIAL` for the voxel model. Use a unique
colour so the exporter can recover the material. A small repeat suits tiles and
grate holes. Coarser marble veining can cross a diamond. Reduce contrast on any
stain repeated across a large area. A single prominent oil rainbow becomes a
row of bright targets after repetition.

Baking starts with a 64-pixel square sample and varies its tone over four cells
in each direction. The inverse projection samples pixel centres. The game
chooses a patch from the absolute cell coordinates. Pan a few cells and verify
that the same crack still ends at the same post.

For a reflective floor, set the strength of the reflected image in
[finish.rs](../../examples/tenement/district/depth/finish.rs). The material
sample controls small highlights in the surface. The runtime reflection shows
what stands on it. Set a strong reflection for water and a weaker one for
limestone. Omit the material for a matte finish. Test with a bright window
beside a hole. The window should break into horizontal streaks on wet stone and
stop at the hole.

Use the warm, ice, cinder and neon marks near fixtures. The compositor collects
them per floor. Check that a hot ladle lights the receiving channel and that
the pool's highlights stop at its rim. These lights are visual. They cannot
make an unseen enemy visible to the squad.

## Break up a corridor

Plan the quiet stretches first. The rooms in
[bays.py](../../tools/borough/bays.py) have four panels each. Rank two as
background, one as an accent and one as a focal point. Give the eye a long run
of dark plaster before a bright doorway. Use `pattern="01302"` on a run of five
bays to put the opening opposite a landing if panel 3 is the door. Check the
elevation above it. `walls` in the [scale workshop](qualification.md) shows all
the panels at the same scale as the people.

Choose wear for the use of the room. A wet pool surround takes drain grilles
and splashes. A carpet collects paper and dust. A lead needs equipment at one
end. Keep a pipe that functions as cover on the physical grid with `chain`. A
hand-painted shadow or a cable on the floor cannot replace a reservation.

## Verify the replacement

Use the interpreter with Voxel Forge installed for the two Python commands
below. The
[developers' guide](../developers-guide.md#sculpt-the-vertical-campaign)
describes the section format. Keep the previous board until the change is
understood.

```sh
python tools/sculpt.py "$out"
diff -u examples/tenement/play/sections "$out/sections"
```

After reviewing the changed cells, install the sections. Run the full paint
step when changing patterns or generators. With only a moved or added object,
`uv run tools/paint.py --index` checks that the pixels, pivot, orientation and
footprint have all been reviewed.

```sh
cp "$out/sections" examples/tenement/play/sections
python tools/test_sculpt.py
uv run --script tools/test_paint.py
uv run tools/paint.py
cargo test --lib
cargo build --release --locked --example tenement
"$game" city 5 0 "$out/after.png" 10
uv run tools/atlas.py "$out/atlas" --game "$game" --city
```

Check the opening with the interface in place, the three isometric cuts and the
matching overhead plans. Compare them with the original reference at about the
same scale. Ask a second viewer to name the location, identify the most obvious
route up and point out anything that looks unsupported. Show the pictures
before explaining the intended solution.

In the game, switch between the wide and close views with Z. Inspect one level
up and down. Follow the staircase and return along the ladder. Look for
temporary caps across a walked surface, railings through a landing, a
translucent edge hiding a boot, duplicated shadows and trim that moves when the
camera pans. These are separate tests from the flood fill.

## Check the space around a landmark

A footprint can pass a route check while a balcony cuts through the top of the
prop. In Mineral Rights, inspect the full pump stroke against the edge of the
next deck. In Missing Wing, trace the line from the skull to the tail and move
the suspension with the specimen. Run `python tools/test_venues.py` with the
Voxel Forge interpreter. The tests check these sections after the automatic
floor cuts.

In Coming Attractions the lens and screen share a column, fourteen rows apart.
Each row towards the screen adds 56 pixels across and subtracts 28 vertically.
Account for the projector's one-storey advantage and measure the lens and cloth
relative to their own pivots. Check the beam centre at both endpoints with
`tools/test_borough_art.py`. A line that looks perpendicular on a flat monitor
can be diagonal in the building.

The pier uses `borough.midway.build` in the offline painter to generate the
collector plates and two end views of a dodgem. Use the original cutout and its
mirror for the diagonal approaches. The plate is a visible finish on ordinary
walkable ground and carries no electrical damage rule.
