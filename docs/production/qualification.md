# Check scale and alignment before placing furniture

A ticket office looked convincing in isolation. Beside Onyx, its door reached
only to the middle of her jacket. Stretching the whole office would have made
the counter unusable. The replacement keeps the same three by two cells, with a
52-pixel counter, a 121-pixel door and a shallow copper canopy.

![Ferry booth, exchange panel, luggage cart and bench with scale references](registration.jpg)

*Figure 1. Each cyan silhouette is 102 pixels tall. Each monitor sits on the
same 44-pixel desk. The amber diamond marks the occupied floor. Check the
threshold, speaking grille, cart axle and bench seat against the person.*

## Test one cutout

From the main checkout, exercise the importer on the finished booth.

```sh
git scratch create active scale --purpose "Review furniture and elevations"
out=../ghostnyan.scratch/active/scale
art=examples/tenement/district/scenery
uv run tools/qualify.py "$out" trial ticketing "$art/p.ticketing.png" x 3x2
```

Open `ticketing-proof.png` at native resolution. Compare a detail that people
touch, such as a door handle or a step, as well as the overall silhouette. The
pale horizontal line through the red cross is the pivot height. The cyan grid
runs **over** the sprite. A long straight sill should stay parallel to one line
for its full length. Check the return wall against the other slope. The red
cross can lie inside a machine.

Choose `x` for a long edge descending to the right, `y` for one descending to
the left, `b` for a box with no preferred axis and `q` for curved or overhead
art. A long bench automatically mirrors when the reservation changes from three
by one to one by three. Inspect both orientations. Lettering and controls can
end up backwards. Commission the other side if necessary.

For a raw PixelLab candidate, add `--width 264` to trim transparent margins,
grade the colour, correct the slope and set the final width. Omit the flag on
an already fitted sprite. Each receding edge advances 28 pixels for every 56
across. A flat three by two base spans 280 pixels, including both faces. Allow
for a narrower base when the roof projects past the walls.

The detector weights parallel line segments by their length. An exclamation
mark calls for inspection when a supported angle differs from 26.565 degrees by
more than 1.6 degrees. It can find a poster inside a railway sign or the
diagonal bracing of a bridge. Measure the actual sill at both ends. For two
known slopes, supply the measured angles in degrees, for example
`--width 264 --angles -24.8 28.3`. The correction keeps uprights vertical.
Inspect the height again after correction. Reject incompatible faces, an
impossible door or a parked car with a different perspective at each axle. A
missing warning alone says little about a curved or foreshortened object.

## Record an acceptance

1. Compare the trial with its controls and inspect `p.ticketing.png` against a
   contrasting background. Remove baked rails and shadows that belong to the
   map. Request a new candidate when the scale cues disagree. See the
   [PixelLab notes](../pixellab-field-notes.md).
2. For a new or replaced cutout, review the proposed register line printed by
   `trial`. Use [mounts.py](../../tools/borough/mounts.py) for exceptions to
   the default pivot. Repeat the trial after changing the attachment point.
   Keep the accepted cutout and its matching line in the same change. The
   register lives in `tools/borough/fittings-a-l.txt` and `fittings-m-z.txt`.
3. Rebuild the [Voxel Forge sections](landmarks.md#verify-the-replacement).
   Run the sweep below. Compare the proposed register files in scratch with the
   checked-in copies. Examine every new configuration before accepting changed
   rows. A minus sign means a reflected view. A spare has no current placement.
4. Run `uv run tools/paint.py --index`. The importer checks decoded pixels,
   dimensions, pivots, the set of footprints, orientations and referenced
   modules. Re-encoding identical pixels keeps an approval valid. Replacing an
   image or turning a seat to fit another plinth requires fresh review. A
   register records an artist's judgement. It cannot decide what constitutes a
   plausible human door.

```sh
uv run tools/qualify.py "$out" sweep
uv run tools/qualify.py "$out" walls
diff -u tools/borough/fittings-a-l.txt "$out/fittings-a-l.txt"
diff -u tools/borough/fittings-m-z.txt "$out/fittings-m-z.txt"
uv run tools/test_qualify.py
```

## Check the building in context

```sh
cargo build --locked --release --example tenement
game=target/release/examples/tenement
uv run tools/qualify.py "$out" atlas --game "$game"
cargo test --example tenement clear_of_gallery
```

The atlas pass checks the projected coordinates of the selected floor before
adding a lattice and five pairs of scale references. Compare `15-0-iso.jpg` and
`15-1-iso.jpg`. Follow the steel all the way from each bolted base to the claw.
A strip of hazard paint between them once severed both arms. Move the machine
or pull back the walkway. Check the route and the rail at the new edge. Repeat
on the next floor up. The grid belongs to the selected storey. An adjacent deck
is 192 native pixels above it.

Finally check the [play camera](motion.md) with the squad on the move. Watch
for a cutaway exposing a door above a void, a stair rail that cuts through an
actor's torso or a new stain that looks like a target. A second viewer should
be able to identify the scene and the route without a caption.
