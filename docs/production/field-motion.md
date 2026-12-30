# Animate the field cast

Open **Field Guide** in `cargo run --locked --release`. Playback starts
automatically. Choose **22 Regular** and follow the red triangle on the shield.
On a ladder the shield rides on the harness, leaving both hands free. After the
descent the shield is back on the forearm. Compare that with **40 Bandstand**.
The dish turns but all four feet stay planted.

[Watch Regular, Bandstand and Mrs Ortiz side by side](field-motion.gif) in a
silent loop captured from the running guide. Press **Space** to stop or restart
playback. Changing entries discards the previous figure's decoded page and
keeps the playback choice for this visit. For individual poses, switch on
**Reduced motion** in **Options** and use **Next pose**.

## Rebuild without a generation service

Start in the repository root with [the workshop setup](README.md#set-up-once).
Use a fresh subdirectory for each attempt. The checked-in turnarounds, climbing
and firing keys, and earlier PixelLab action pages supply the inputs. The
packer uses uv to select Python and the pinned image libraries.

```sh
work="$scratch/movement-01"
art=examples/tenement/play/cast/art/motion
uv run tools/test_field_motion.py
uv run tools/field_motion.py --pack "$work/pages" --jobs 2
uv run tools/test_field_motion.py --pages "$work/pages" \
  Contacts.test_role_markers_keep_their_painted_colours_during_motion
diff -rq "$art" "$work/pages"
uv run tools/field_motion.py --proof "$work/proofs" --art "$work/pages"
```

An unchanged rebuild should give a silent comparison. The packer accepts one to
four workers. Leave a failed candidate in place until you understand it. The
next run needs a new output directory.

The tenants' motion page retains full RGBA colour. An earlier 255-colour
quantization changed the tiny lime scarves to yellow and the magenta rosettes
to brick red even though the source field portraits were correct. Keep the
accent pixels across every frame when changing the packer. The Night People and
Heavy Weather pages still use their reviewed indexed palettes. Compare the two
pages at native scale. Run the role-marker test against the newly packed pages
before replacing the checked-in sheet, as shown above. The test also exercises
the tenant generator independently during the baseline run.

Open `22-shield.png`, `39.png` and `post-40.png` in the proof directory. Start
at actual size. Each vertical mark is the ground pivot. An ankle can move
relative to that mark as the body travels. A stationary pad under a turret
should stay on the same pixel. The action sheets sample two bearings and the
single approach for each vertical link. The work sheets show all twelve
drawings. Use the game to see the timing between them.

## Give the patrol a measured stride

Start from the
[eight registered views](field-cast.md#register-eight-directions). Retain the
same kit below the belt when changing firing stance. Give long coats, pistols
and shields their own seams in `cast_motion/wardrobe.py` under `tools/`. On
Vestibule the lowered pistol hangs beside the thigh. Cutting straight across
the belt left the end of the gun behind during a hit.

The archived PixelLab guard, shield bearer and walker supply timing. In
`reference.py`, follow the crown through the walk and climb, the horizontal
movement of the head through recoil and impact, and the drop into a collapse.
Filter the looping samples across the seam. For an action that returns to
ready, subtract the drift between the two endpoints. A fall holds its final
height. Preserve these different endings when changing a take.

For a human leg, use MakeHuman Core's default skeleton. The twist joints split
the thigh and shin. Measure from the first upper leg joint to the first lower
leg joint, then to the foot. Measuring just one named bone shortens the leg.
With a local MakeHuman Core checkout at
`06e129ac920593f9f315e03d6d5b3f843504de7f`, set `mh` to its absolute path. Run
the following from the game repository.

```sh
PYTHONPATH="$mh" MHCORE_DATA="$mh/data" \
  uv run --no-project --python 3.12 --with numpy==2.3.5 \
  python - "$work/rest.json" <<'PY'
import json
import sys
from pathlib import Path
import mhcore

model = mhcore.new_human().set_age(0.49).set_height(0.55)
model.set_skeleton(mhcore.data_path("rigs/default.mhskel"))
bones = model.human.getSkeleton().getBones()
pairs = {b.name: [b.getHead().tolist(), b.getTail().tolist()] for b in bones}
Path(sys.argv[1]).write_text(json.dumps(pairs), encoding="utf-8")
PY
uv run tools/field_motion.py --measure "$work/rest.json"
```

If the optional binary mesh is missing, the reference loader reads its text
source. Check the resulting joint list before using the measurements. For this
rest pose the thigh fraction is 0.49352 and the toe offset is 0.19360 of leg
length. Keep those proportions through the crouch. `stride.py` places each
ankle in world space, lowers the pelvis until both ankles are in reach and
solves for the knee. The weapon and coat turn about the belt. Sample the
trousers and boots from a clear profile and paint the nearer limb last at each
pixel. A rear knee bends the other way on Stilt. Leveret takes two shorter
strides in the same travel time.

A gait that reaches every contact can still jerk at the join. Inspect the
highest feasible hip position before and after each tick, including across the
loop boundary. Start lowering the hips early enough to stay within 2.5 pixels
of vertical change per tick. Keep the root on the game's path.

## Climb without losing the equipment

For a new ladder pose, make a rear oblique reference from the accepted turns.
The camera sees the direction of the wall on both ascent and descent.

```sh
uv run tools/field_motion.py --ladder-briefs "$work/briefs"
```

Each numbered text file goes with its `reference-N.png`. Send the pair to
ImageGen with transparency enabled. Ask for the same three adults, both hands
on an invisible ladder and the equipment stowed. Keep each entire sheet in
private scratch. Reject a cropped aerial or a weapon occupying the climbing
hand. The third group has extra width for the shields and heavy coat.

Use `rungs.py` to mark the hip, shoulders, elbow, gloves and crown. The near
and far hands alternate. Hold one glove against a fixed world point for eleven
ticks, then lift it past the other glove to the next grip. The body rises 64
screen pixels per cycle. Draw the far arm, harness and near arm in that order.
`slings.py` restores the actual shields and slung rifles from unobstructed
views. Check the first and last frame in both directions.

## Check the muzzle before adding a tracer

Look at the first and last frames of the firing sequence next to the release. A
rifle should describe a path from the ready position to the shoulder. Aiming at
the viewer shortens the visible barrel. When the wearer faces away, the pack
can hide most of the weapon. Check both views before accepting the turnaround.
The first Regular take put a forward-facing weapon on the back of the pack. The
replacement used explicit instructions for the top left and bottom left views.

The accepted ImageGen prompts and checksums live in `aim.json`. Supply the
four-by-two illustration from the turnaround pass for that character. Keep the
same costume, angle, dimensions, feet and lighting. Ask for only the upper body
to bring the weapon to bear. For `26-mid`, supply both ready and raised poses.
Vestibule needs a separate drawing to get the pistol past the shield. Rainbird
already has the rifle up. An extra take for Marshal Vale introduced another
barrel, so the animation retains the original assembly.

Use the following checks with the private accepted returns. Set `climb` to the
directory of the three numbered climbing sheets and `aim` to the directory of
the eight firing sheets named by the `source` fields. The checked-in keys
already suffice for a rebuild.

```sh
uv run tools/field_motion.py --ladders "$climb" "$work/rungs.png"
uv run tools/field_motion.py --aim "$aim" "$work/aim.png"
cmp tools/cast_motion/rungs.png "$work/rungs.png"
cmp tools/cast_motion/aim.png "$work/aim.png"
```

A second generation will give different pixels. Keep the candidate separate.
Inspect the whole image, register the limbs and check the contacts before
updating the approved digest. Repack and run the playback checks again.

Check drawing three, counting from zero, for each bearing. Measure from the
feet to the exposed tip, or to the silhouette where the gun is hidden. Record
right and up in `motion/turns.rs`. The test catches an origin more than three
pixels from solid ink. It cannot tell a barrel from a shoulder. Check the
release through the game camera.

For example, the unnamed patrol in operation six had a bright mark on the thigh
when firing south-west. The opposite PixelLab take had a clean rifle lift.
`southwest_guard` takes just the upper part of that lift, reflects it and
registers it on the original belt. The separate `patrol.png` strip keeps the
comparison scenes on their original page.

## Keep weight on the floor

Start a work cycle by pointing at the part the viewer should notice. Mrs Ortiz
taps the tin. Longshore Lou lifts a load. Bandstand turns a dish. The
[four-foot study](field-cast.md#calibrate-the-pose) helped distinguish the
moving assembly from the base. Trace the supports in `supports.py`, mark the
hinge and put a small patch of backing behind a moving panel. Check the
negative space between moving parts as well as the edge of the silhouette. Lou
has four wheel contacts, including the partly hidden far wheel beneath the
load. Register each against the original crop before lifting the container;
check every packed frame and the contact shadow against those four positions.

Open `post-19.png` from the proof directory. Follow the blue panel from pose 0
to pose 6. It rises 14 pixels. Compare the same five-by-five patch on each of
the four wheel sets throughout the cycle. The far tyres used to travel with the
box. Give the tyres a stationary backing in shadow, lift the spreader and
restore the near leg in front. Size the inspection grid from the top, bottom
and sides of every pose and its shadow relative to the pivot. A fixed frame can
clip the cab and hide the fault.

Repacking a shared sheet can also change the colours of every other figure. The
Night People sheet uses the 255 reviewed RGB colours in
`tools/cast_motion/night.hex`, in index order, with index 255 reserved for
transparency. Compare the decoded crops by identity and pose when the page
layout changes. Two different rectangles can contain identical artwork.

The guide and the game share the same twelve drawings for each of these roles.
They begin at different phases so a crowd can move independently. Keep the
points used to pick the figure on the same drawing that the player sees. Watch
the shadow during a floor cut. No shadow should bridge open air.

## Qualify in play

```sh
cargo test --locked --lib -- play::motion trace_from_the_barrel
cargo build --locked --release --example tenement
viewer=target/release/examples/tenement
printf '1 off\n100 end\n' | "$viewer" city-check 1 0
printf '1 off\n100 end\n' | "$viewer" city-film 1 0 2>"$work/cues" |
  ffmpeg -v error -f rawvideo -pix_fmt rgba -s 1440x980 -r 30 -i - \
    -vf 'select=eq(n\,8)+eq(n\,31)' -fps_mode vfr "$work/shot-%02d.png"
```

The first command checks movement, crew loadouts and whether tracers disappear
when either participant is hidden. The film covers one enemy response in *No
Hot Water*. The two selected frames are the shot cues for seed zero. On other
boards read the cue numbers in `cues` first. Check that a weapon clears the
body, the tracer starts at release and a change of floor hides the shot when
required. Compare the last line of the check and the film log. Both should
verify the same decisions.

The [playback decision](../adrs/adr-0012-field-motion.md) explains the page
lifetime and why stepping through a guide entry never takes a turn.

### Finch before the foundry

Mission Cast and the field use the same steel core in operations 15 and 16. The
cast module owns the printed pose and two dimmer indicator frames. Only the
field renderer and mission previews select a beat with `Person::field_pose`.
The case pivot stays fixed through the pulse. Reduced motion freezes the field
and allows manual pose changes in the preview. The complete Field Guide retains
the later chassis.
