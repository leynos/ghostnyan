# Take a character from a plate to a playing piece

Open **Field Guide** on the title screen. Compare entry 40, Bandstand, with
entry 60, Pip. The yellow card gives each design room for a close look. The
second view uses the actual field pixels. Its grey figure is Ken Ito. The
diamonds show how much ground the design needs.

![Bandstand with a person and the nine occupied cells](field-guide.jpg)

## Check the scale without the original books

From the repository root, choose a fresh output directory in the active
[scratch task](../developers-guide.md). Run the checks below, using that task's
absolute path for the shell variable `work`.

```sh
uv run tools/test_field_cast.py
uv run tools/field_cast.py --proof "${work}/supports"
```

The Python tests generate six small synthetic plates and check the writer's
manifest, page files and distinct figure colours. A separate test checks the
committed art. The Rust cast test pins each of the 29 ordered mission lists;
replacing one member with another valid identity requires an authored review.

Open `supports/40.png`. The cross marks the centre of the support on the
ground. The lattice passes over the drawing. Compare the feet with the coloured
area and the 102-pixel operative beside the computer desk. Check the wheels of
Longshore Lou in `19.png` and Val in `50.png`. The barrel of a gun can project
over the edge. Wheels should meet the floor. Gilt and Hornet hover, so their
pivots fall below the lowest ink.

## Register the supplied designs

Keep the original archives in the sidecar. Prepare a local directory `books`
containing the authorized
[field guide](https://ghost-nyan-field-guide.leynos.chatgpt.site/) export
`data.js` and the following directories. Each contains `plate-1.png` and
`plate-2.png`, both 1,774 × 887 pixels.

- `Night-People` contains guide numbers 1 through 20.
- `Heavy-Weather` contains numbers 21 through 40.
- `Still-Here-NPCs` contains numbers 41 through 60.

```sh
uv run tools/field_cast.py --books "${work}/books" "${work}/candidate"
diff -qr examples/tenement/play/cast/art "${work}/candidate"
```

The importer reads the guide array as JSON. It never evaluates JavaScript.
Compare any differences before copying an accepted set into the game. A second
run needs a fresh output path. Launch with `cargo run` and inspect the sheets
over both dark and yellow backgrounds.

## What failed on these plates

A five-column crop cuts through Rainbird's rifle. First find the connected
figures on the *whole* sheet. Only then assign each figure to a cell by its
centre. Keep the cactus flower, the radio aerial and the wheelchair spokes. Two
small marks reach the top of their original sheet. The importer checks the
known contact intervals on Mint's sign and Desmond's hair. A new edge contact
needs inspection.

A global blue key cut holes in the rail crew's trousers. Sample the clear
blue-grey ground on each plate and measure a ramp down to its painted shadow.
Flood within that ramp starting in clear patches. Dark uniform panels behind an
outline then survive even when they match the shadow. Check holes in the
machinery as carefully as the exterior.

## Calibrate the pose

Use `SPANS` for the support and `MARKS` for the drawing. Each mark gives the
height in pixels, the horizontal centre of load as a percentage of the crop,
and the number of pixels from the floor centre to the bottom of the ink. A
negative final value suspends a flying body above the surface. For example,
Bandstand measures 267 × 294 pixels on a three-by-three base. Pip stands 38
pixels tall.

For this pass, MakeHuman Core supplied the default rig in rest, T and benchmark
poses. Compare the feet, head and knees after posing. Its benchmark is one
extreme stance. An upright figure of about 172 cm reached about 139 cm in that
pose. Scaling every crop back to its standing height would make a crouched
figure grow. The original art sets the identity.

A Sculta study of the command platform used four feet and a raised dish. The
footprint checks concern the feet. Measure a barrel's overhang and the dish
separately. The study is a proportion check. The supplied machine still
provides the final drawing. Keep both tools out of the game build.

For direction changes and actions, see the [motion workshop](motion.md).
