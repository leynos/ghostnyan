# Stage and check a district

[Workshop setup](README.md#set-up-once) · [Location guide](../location-guide.md)

Write down what someone must be able to see before placing props. In the
hospital, follow a scout from the bottom of the stairs to the theatre. The
upper floor must be solid enough to support the landing and open enough to
reveal the flight.

## Build a small rehearsal map

Each line places an asset at x, y and storey. Two more numbers repeat it over a
rectangle. The renderer projects cell zero to (736, 402). A step along x moves
(56, 28) screen pixels. A step along y moves (−56, 28). Going up a storey
subtracts 192 from the screen height.

```sh
cat > "$scratch/stair.map" <<'MAP'
@district dry
asphalt -8 -8 0 16 16
deck 2 -2 1 3 2
brick 2 -2 1
deck 2 3 0 3 2
stairs 2 3 0
recon 2 3 0
banister 2 3 0
barrels 4 4 0
MAP
for tick in 148 30 68; do
  "$viewer" - "$scratch/stair-$tick.png" "$tick" < "$scratch/stair.map"
done
magick "$scratch"/stair-{148,30,68}.png -crop 430x530+563+88 +repage +append \
  -resize 1080x -quality 94 "$scratch/climb.jpg"
```

![Scout at the foot, behind the rail and on the upper landing](climb.jpg)

Read the strip from left to right. The scout pauses at the foot, passes behind
the near rail and reaches the landing. Remove the banister line and repeat to
expose the tread edges. A flight has 16 steps. Each step advances 14 pixels and
rises 19 on screen. At the top, 224 pixels of horizontal travel account for 112
pixels of perspective rise. The other 192 pixels are the change of storey.

## Diagnose the overlap before changing draw order

| Symptom                          | First check                                        | Repair used here                               |
| -------------------------------- | -------------------------------------------------- | ---------------------------------------------- |
| Fence cuts through a truck       | Mark all wheel contacts and mirror the bay.        | Open the fence across the cab and load bed.    |
| Tail crosses a bar while waiting | Inspect the pause at the foot of the stairs.       | Shift the lower rail one cell away.            |
| Upper floor swallows the scout   | Hide the actor and follow the visible steps.       | Split the deck into side strips and a landing. |
| Guard disappears behind a lamp   | Compare the silhouettes on neighbouring diagonals. | Move the lamp clear of the patrol.             |
| Torch has a dark stripe          | Compare the muzzle and the far end of the cone.    | Vary depth along the beam.                     |

The [depth code](../../examples/tenement/district/depth.rs) grades the surfaces
of floors, walls, stairs and rails. The
[motion code](../../examples/tenement/district/motion.rs) draws contact
shadows, beams and bodies in separate passes. A large prop still has a single
anchor. Clear cells alone cannot prove that its overhang is safe.

## Compare whole scenes

```sh
cargo test --example tenement clearance
"$viewer" sheet "$scratch/locations.png"
"$viewer" foundry "$scratch/bundled.png" 30
"$viewer" - "$scratch/from-file.png" 30 < examples/tenement/foundry.map
magick compare -metric AE "$scratch/bundled.png" "$scratch/from-file.png" null:
```

Expect zero differing pixels for the two foundry exports. If the map was edited
after the build, the embedded version may be stale. The contact sheet samples
five locations at the same three ticks. Watch a complete return trip in the
[viewer](../users-guide.md#location-demo) as well. A three-frame sample can
miss a tail touching a rail between poses.

## Take the scene into a video

The [film compositor](../../tools/preview/film.py) takes two camera samples per
native tick. A single transform moves the scenery and the reticle together. Our
first shot traced a line from an empty route marker. We added the recon walk,
turned the sprite and started the tracer at the muzzle. That film overlay needs
its own clearance check after a map edit.

ImageGen supplied the opening illustration and a three-panel portrait sheet.
Keeping lettering separate made it possible to change the timing and titles
without repainting faces. We asked Audiogen for distinct effects after a
combined request returned a series of similar clicks. Separate Fish Audio takes
let us move one radio line without disturbing the rest. Follow the
[film production notes](../developers-guide.md#film-production) to adjust the
mix and rebuild the preview.
