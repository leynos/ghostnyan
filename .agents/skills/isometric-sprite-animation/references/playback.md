# Pack and validate tactical motion

## Register at one scale

Read `tools/choreograph.py` for `CAST`, `PAGES`, and `resolve`. A private
archive uses names such as `copper-pace1/0.png`. Each numbered input must be a
non-empty 160 × 160 cutout with transparent pixels. Pack one action across the
cast only when the complete input set is present.

```sh
: "${takes:?set takes to the private frame archive}"
: "${out:?set out to the task directory}"
uv run tools/choreograph.py "$takes" --output "$out/pages" --only pace links
```

Every cell is 128 × 128. For ordinary poses aim at 102 pixels of height for
people and 113 for the walker, then reduce the whole take if any pose lacks a
clear one-pixel border. The climb has its own fixed ratios. Preserve the height
change in a crouch. The packer's `SOLES = 118` allows toes to project below the
renderer's tactical anchor at `(64, 111)`. The fit allows six pixels of travel
variation and three for stationary gestures. A per-frame tight crop makes a
swinging tail move the whole torso.

Rows are clockwise from east, with columns for time. Pace has 12 columns. Shoot
and flinch have eight, down has eleven, and the four operative-only actions use
ten. Links have twelve columns but just three rows, in order `rise7`, `drop3`,
and `climb`. Expect 1536 × 1024 for pace, 1536 × 384 for links, and 1408 × 1024
for down. Inspect every row, especially mirrored profiles. The current packer
explicitly substitutes the opposite profile for one guard shot and a rear
magazine gesture for two rear interactions. Avoid extending a substitution to a
new asymmetric shield or sling by default.

## Keep the motion attached to the simulation

Read `examples/tenement/play/motion/{mod,stride,actions,studio}.rs`.

1. For grid motion `(dx, dy)`, choose the facing from `(dx − dy, dx + dy)`
   **before** halving vertical screen displacement. Positive X faces
   south-east, positive Y faces south-west, and `(1, −1)` faces east. Retain
   the final bearing at rest. Use the authoritative `Unit.bearing` from
   `battle/facing.rs` and the starting frame's observation. A stationary turn
   costs one action point per eighth, with four animation ticks per step.
   Record the signed turn so two half-turns with opposite signs arrive at the
   same pose by different paths. Compare a skip with full playback.
2. Sample an accepted path. The current 30 Hz clock uses eight ticks per
   orthogonal edge and eleven per diagonal. Carry gait phase across steps. A
   repeated landing frame telegraphs an unintended pause. Reuse one foot anchor
   for floor marks, depth, body, and overhead bars.
3. For a link, walk the half-cell approach and departure. Stair ascent and
   descent need separate facing takes. A ladder keeps the same facing and
   reverses grips. Compare ascent and descent at equal heights, including the
   floor change. Check the cutaway, near rail, tail, and first step away.
4. Use the observed exchange for both actors. In `actions.rs`, tick zero
   starts the attack after any preparatory turn. Damage and the victim's
   reaction start on impact, tick seven for a shot or ten for the baton. The
   impact sound requires an observed origin. Check missed and cancelled shots
   independently. If only the victim is visible, turning to an unseen shooter
   can disclose the hidden origin.
5. Check where ground indicators meet feet and where overhead labels meet a
   higher gallery. Test motion reduction and flashes disabled. A baked flash
   inside a sprite survives turning off a separate effects layer.

## Review the real command

```sh
cargo build --locked --release --example tenement
game=target/release/examples/tenement
"$game" city-check 1 0 < tools/preview/night/tenement.inputs
```

The dry run checks the script and replay. To judge foot plants and timing, use
the [capture recipe](../../../../docs/production/motion.md) and examine frames
on either side of every contact and camera change. Keep the raw frame stream
separate from diagnostic output. Recheck the final replay state after skipping
playback. A viewer action must leave the command log unchanged.

## Inspect the hospital stair in both directions

Use Bash from the repository root with a fresh output directory and an
up-to-date release viewer. In `transit.diversion`, operative four approaches
the ground stair, climbs to the gallery, then comes back down.

```sh
set -euo pipefail
: "${out:?set out to a fresh task directory}"
game=target/release/examples/tenement
cat > "$out/hospital.inputs" <<'ORDERS'
10 4 home
135 6,0,1 click ok
95 6,5,0 click ok
ORDERS
"$game" city-check 10 0 < "$out/hospital.inputs"
"$game" city-film 10 0 < "$out/hospital.inputs" 2> "$out/hospital.log" |
  ffmpeg -v error -nostdin -n -f rawvideo -pix_fmt rgba -s 1440x980 -r 30 -i - \
    -vf "select='between(n,86,87)+between(n,100,101)+between(n,159,160)+between(n,173,174)'" \
    -fps_mode passthrough \
    -start_number 0 "$out/landing-%02d.png"
```

Check for 240 ticks and two decisions. The first costs 38 action points
including the approach, the second 20, leaving 42. Check all eight images in
time order. Compare frames 86 and 174, then 87 and 173 for matching heights.
These caught a disappearing actor despite a passing replay. Compare 100 and 101
on ascent, then 159 and 160 on descent for the current floor transition.

Keep the bed clear of the projected approach, even when its footprint passes
the route checks. Start the ten-tick floor dissolve near the top step. Read the
[body coverage test](../../../../examples/tenement/play/motion/crossing_tests.rs)
to isolate the actor from health bars, other actors and translucent outlines.
Inspect the boots, tail, near rail and marker as well. If timings change,
locate the actual crossing again before judging it.
