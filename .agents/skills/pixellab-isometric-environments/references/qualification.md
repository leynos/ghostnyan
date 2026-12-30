# Qualify a cutout and its placements

Use [the qualification workshop](../../../../docs/production/qualification.md)
for the acceptance register and
[the landmark guide](../../../../docs/production/landmarks.md) for placement.
Work from the repository root. Keep trial outputs outside the embedded asset
directory.

## Inspect one candidate

1. Check the original cutout over light, dark, and mid-tone backgrounds. Remove
   unrelated fragments before measuring trim. One stray envelope once moved an
   entire cabinet. Reject a baked floor, cut-off leg, opaque matte, or
   contradictory perspective.
2. Set `raw` to the candidate image. Supply `--width` for raw art only. The
   following trial trims, grades, rectifies, and scales it. A finished asset
   should usually be inspected without resizing.

   ```sh
   uv run tools/qualify.py "$out" trial booking "$raw" x 3x2 --width 264
   ```

3. Choose `x` for a long edge descending right, `y` for one descending left,
   `b` for an undirected box, or `q` for curved or overhead art. The latter
   needs visual inspection. For reliable straight edges the tool flags errors
   beyond 1.6 degrees from ±26.565°. This is a review threshold. Look at both
   ends of a structural sill, the return wall, and every upright. A poster or
   diagonal brace can dominate the detector. With measured slopes on raw
   straight faces, try `--width 264 --angles -24.8 28.3` and recheck height and
   scale. Reject incompatible vanishing points.
4. Compare the 102-pixel person and computer on a 44-pixel desk with two
   independent features. The finished ticket office has a 52-pixel counter and
   121-pixel door. If the door reaches only the jacket but the counter is
   already waist-high, a uniform resize cannot fix both. Request a redraw.
5. Verify the red pivot, amber footprint, wheels or feet, and clearance
   above. A shadow or hanging chain can extend below the contact. Register
   exceptions in `tools/borough/mounts.py` and repeat the trial. Inspect the
   reflected orientation for reversed lettering or controls.

For a second scale anchor inspect the hospital cabinet. The key is `medlock`.
The similarly named `locker` is a diving suit.

```sh
art=examples/tenement/district/scenery
uv run tools/qualify.py "$out" trial medlock "$art/p.medlock.png" x 2x1
```

## Register first, then inspect the installed placements

1. Approve the trial image, pivot, and proposed receipt together. For a new or
   changed prop, pair the fitted `p.<key>.png` under
   `examples/tenement/district/scenery/` with its reviewed line in
   `tools/borough/fittings-a-l.txt` or `fittings-m-z.txt`. Do this before
   sculpting a new key. `fittings.placement` looks up the register. A sweep
   checks registered pixels before generating any review sheets.
2. Rebuild the proposed sections with `tools/sculpt.py`. Review the geometry
   diff and install the accepted `examples/tenement/play/sections`. The
   reservation reader uses that installed file, even when the sweep is given a
   different source image directory. A stale section hides the new use.
3. Run the following commands on the working tree. Exit status one from
   `diff` means changed rows to review. Higher statuses indicate errors.

```sh
uv run tools/qualify.py "$out" sweep
uv run tools/qualify.py "$out" walls
diff -u tools/borough/fittings-a-l.txt "$out/fittings-a-l.txt" || [ "$?" -eq 1 ]
diff -u tools/borough/fittings-m-z.txt "$out/fittings-m-z.txt" || [ "$?" -eq 1 ]
```

The sweep shows each footprint and reflection combination once, labelled with
its first stage. Inspect each affected location separately in the game. An
angle warning marked `!` still deserves inspection when both receipt files are
unchanged. The `walls` pass covers the 128 three-cell family bays. Inspect
custom wall and door art separately.

Review changed placements, including mirrored views. Record only approved
receipts in the relevant register. A receipt binds decoded pixels, size, axis,
pivot, and uses. A blanket register replacement bypasses human review. For
accepted changes, `uv run tools/paint.py --index` validates uses and **writes**
Rust catalogues and pivots. A full `uv run tools/paint.py` also rebuilds
generated art. Inspect the resulting diff before accepting it.

```sh
uv run tools/test_qualify.py
cargo build --locked --release --example tenement
game=target/release/examples/tenement
uv run tools/qualify.py "$out" atlas --game "$game"
```

This last pass renders all stages and three floors. For a single opening, use
`"$game" city 5 0 "$out/opening.png" 10`. Compare the selected floor grid to
the overhead route and a moving unit at near and far edges. A deck one storey
above is displaced by 192 pixels. If an upper edge cuts a crane in half, fix
the clearance or layer split before adjusting global draw order.
