# Make projected parts agree

## Match the installed renderer

For a cell `(x, y, z)`, use displacement
`(56 × (x − y), 28 × (x + y) − 192 × z)` from the world origin. The artwork,
pivot, collision footprint, and camera must share that convention. Work with an
opaque chequerboard before requesting an expensive surface.

- **Floor.** Inspect `tools/borough/surfaces.py`. The current baker varies a
  square swatch over a four-cell repeat and samples pixel centres by inverse
  projection. A sheet is 448 × 224 pixels, with sixteen 112 × 56 patches. Use
  absolute cell coordinates modulo four, including negatives. Check the join
  between x = −1 and x = 0 after splitting a room into two rectangles.
- **Wall.** For a bay of `n` cell edges, scale a straight elevation to
  `56n × 192`. Displace each column down by its horizontal offset divided by
  two, rounding down. A three-edge tactical bay becomes 168 × 276. Older
  two-edge cinematic bays are 112 × 248. Mirror at the shared vertex only after
  checking text, lighting, and opening position.
- **Long runs.** Use one set of control points for reservations and art.
  Register end caps, straights, bends, and supports for a pipeline, rail, or
  belt. Project a continuous bowl or pool first, then cut registered patches so
  stains, curved seams, and lane ropes meet. Leave an aperture around the true
  flight. Keep the near rail separate for depth sorting.
- **Vertical assembly.** Separate plant base, moving linkage, hanging load,
  and overhead support. Place each at its actual height. A decorative roof can
  disappear on a cutaway while the supporting columns still block travel. Check
  with and without upper storeys.

Choose two quiet panels, a repair or light, and one focal bay in a wall family.
See `tools/borough/bays.py` for the seeded order. Derive a functioning door
from a navigable threshold. A decorative open doorway against an intact wall
misleads the player. Scatter local wear in world space. Keep puddles and loose
paper off dry carpet unless a specific spill explains them. Apply wet surface
detail to reflection opacity so black texture pixels do not stain the light.
Place a reflected fixture beside a hole and verify the reflection stops there.

## Optional external studies

The following tools provide candidate inputs. Ghost Nyan's documented
production route used PixelLab, ImageGen, and its own measured generators.
There is no automatic importer for these external project formats. Recheck the
upstream version, local help, and redistribution rights before use. Keep output
in a task directory, with `out` set to an absolute path.

### MaterialCraft

Use [MaterialCraft](https://github.com/storytold/materialcraft) for interactive
node edits to grout, aggregate, roughness, and damage. In a saved graph, vary
one exposed parameter at a time. With an installed CLI and `graph` set to a
reviewed SBS project, export the surface with the following upstream command.

```sh
materialcraft-cli export "$graph" "$out/surface" --format png --depth 16
```

Compare the base colour and height separately. Extract the base colour for the
swatch. Use height or roughness selectively for controlled wear. The pixel
renderer does not automatically apply physically based shading. Older gallery
scenes may refer to retired sample graphs.

### machin-texgen

Use [machin-texgen](https://github.com/javimosch/machin-texgen) for scripted
material families. The program is `texgen`. In a prepared upstream checkout,
review `./texgen guide`, then try its existing example without remote image
generation.

```sh
./texgen render materials/mossbrick.mat --out "$out/brick" --seed 3 --set moss=0.8
```

Save the `.mat` file, seed, overrides, and tool revision. Review `albedo.png`
repeated and reduced to game resolution. A height blend can place moss in
joints without blurring the bricks. Compare two seeds with the same scale. Do
not feed a shaded sphere preview into the tile baker.

### Sculta

Use [Sculta](https://github.com/wrong-nebula/sculta) for a rigid proxy when two
generated faces disagree. Define dimensions, upright axis, attachment points,
and named parts. For a local model in `model`, check the installed CLI before
trying this upstream-style workflow.

```sh
sculta lint --json "$model"
sculta eval --strict --out "$out/proxy.glb" --render "$out/proxy.png" "$model"
```

Use the model to measure contact points and validate clearance. Its default
isometric preview can differ from the game's 2:1 projection. Project the
vertices into the board camera or draw a measured guide for the final pass.
Compare the same foot, sill, and overhang against the grid again.
