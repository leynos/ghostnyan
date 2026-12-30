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
for file in field.png guide.json plate-1.png plate-2.png plate-3.png \
    plate-4.png plate-5.png plate-6.png; do
    cmp "${work}/candidate/$file" "examples/tenement/play/cast/art/$file" ||
        exit 1
done
```

The game keeps the approved 29 December corrections for entries 7 and 10. The
importer recognizes Floodlight Kaur and Evelyn Quill by number and name, then
applies the Floodlight Singh and Albion Quill names and corresponding pronouns.
Their portraits and mission assignments stay with the same numbers.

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

Use `SPANS` for the printed size and `MARKS` for the drawing. Each mark gives
the height in pixels, the horizontal centre of load as a percentage of the
crop, and the number of pixels from the floor centre to the bottom of the ink.
A negative final value suspends a flying body above the surface. For example,
Bandstand measures 267 × 294 pixels on a three-by-three base. Pip stands 38
pixels tall.

Longshore Lou is a good test of the difference between the book and the field.
The original says three by two. At 1.5 times the original field height, the 350
× 423 drawing needs a four-by-three base. Keep the source check and register
the exception in `FIELD_SPANS`. Check the four contacts against the floor grid,
including the far wheels just visible beneath the box. The small blue freight
box is about half the projected width of a yard container.
[Issue 36](https://github.com/leynos/ghostnyan/issues/36) tracks the work
needed to handle a full-length container.

For this pass, MakeHuman Core supplied the default rig in rest, T and benchmark
poses. Compare the feet, head and knees after posing. Its benchmark is one
extreme stance. An upright figure of about 172 cm reached about 139 cm in that
pose. Scaling every crop back to its standing height would make a crouched
figure grow. The original art sets the identity.

A Sculta study of the command platform used four feet and a raised dish. The
footprint checks concern the feet. Measure a barrel's overhang and the dish
separately. The study is a proportion check. The supplied machine still
provides the final drawing. Keep both tools out of the game build.

For direction changes and actions, see the [motion workshop](motion.md). The
[field motion workshop](field-motion.md) uses those timings with the equipment
and body proportions of the new cast.

## Register eight directions

One cutout reveals little about a soldier's back. Use the same crop at its
original size for every new view. Keep the rifle, shoulder patches and visible
handles in the description. Regular needs a second set with a physical shield.
The brief generator pairs each supplied figure with the actual ImageGen prompt
from this pass. It runs offline.

```sh
uv run tools/field_turns.py --briefs "${work}/books" "${work}/briefs"
```

Submit one reference and its matching text at a time with transparency enabled.
Save the returned sheet under the same stem, such as `22-shield.png`. Keep each
take separately. The two rows start at the front, turn towards screen right and
finish at the front left. Check a helmet slit or exhaust port before assigning
a direction. In the first Hornet sheet the background was opaque and a
direction repeated. The replacement, `35b`, switched the two oblique rear
views. Follow the vents, then correct those two indices in the recipe.

Use the following commands with the original accepted takes. The manifest in
`tools/field-turns.json` records the source checksums. For a fresh generation
omit `--verify` and inspect all eight views before adopting it. Generating
again can change the pixels. The checked-in game pages are the starting point
for animation and everyday development.

```sh
uv run tools/test_field_turns.py
uv run tools/field_turns.py --verify "${work}/takes" "${work}/turns.png"
cmp "${work}/turns.png" examples/tenement/play/cast/art/turns.png
```

The packer follows connected figures across the nominal gutter. It rejects a
missing view, double occupant or cut edge. All 96 poses share a contact at (96,
136) in a 192 × 160 cell. Columns run clockwise from screen east. Use the
supporting feet to centre each view. Otherwise the rifle tip drags the soldier
sideways as she turns. For the flying Hornet allow a 50-pixel gap.

## Stage an operation

Run `cargo run --release --example tenement -- city 26 0`. Point at Bandstand
beside the track. Look at the gun overhang, the four feet, the nine highlighted
cells and the separate patrol with a red health bar.

![Bandstand in the stadium with nine highlighted cells](bandstand.jpg)

Check the first frame through the game camera as well as the floor plan. A good
berth on the grid can leave the whole crane behind a gantry. Run
`cargo test --locked --lib opening_cast_stays_legible`. It counts solid pixels
obscured by architecture, fixed panels or health bars. Keep that share below
one per cent. It also checks the portion behind translucent signs against a
five per cent limit. On failure it suggests nearby places to try. Those
suggestions still need clear feet, room above and a path around the body.

Look at the power sign below Longshore Lou in operation 27. The foreground
fades over the lettering. Move a squad member behind a leg and check the
silhouette in motion. Only observed figures should leave an opening.

Compare the survey and close views. One clear berth put a foreground container
across a wheel. Another hid the stairs and blocked sight of the other machine.
The accepted berth leaves the route to the stairs open. Onyx and the shield
guard each start one step away from their previous positions so the cab and
legs leave their silhouettes readable.
