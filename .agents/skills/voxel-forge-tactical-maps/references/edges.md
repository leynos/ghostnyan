# Put the obstruction on the right feature

Read [ADR 0007](../../../../docs/adrs/adr-0007-shared-sides.md),
`tools/borough/partitions.py`, and the Rust `play/board/` and
`play/district/towers/shell.rs` modules beneath `examples/tenement/`.

## A wall divides adjacent floor cells

Canonicalize a shared side from the pair of orthogonally adjacent cells on the
same storey. The same side must answer both crossing directions. Keep both
cells independently available. A truck or fence strip still occupies a volume.
Painting the wall across a blocked row creates a false one-tile gap.

The ground flat in `tools/borough/blocks.py` is a useful inspection case.
`s.room(0, (8, 1, 13, 9))` declares a six-by-nine footprint. The perimeter is
separately authored. `s.mark("-door.flat1", 8, 4, 0)` spans three sides along
Y. Its middle connects `(7, 5, 0)` to `(8, 5, 0)`. The flanks stay solid. An
unreflected bay runs along X instead. Pool faces `w.bath` and `w.turn` each
span one side.

- `w.` and `cut.` block travel and sight. A cutaway lowers what is drawn.
- `door.` allows a paid orthogonal crossing. The animated leaf closes within
  that movement edge. Subsequent sight checks see a closed door.
- `breach.` deliberately opens the middle of a ruined bay. An intact room
  requires continuous boundaries and at least one working door.

Check for duplicate faces, overlapping or unsupported rooms, orphan doors, a
missing corner, a hole beside a door, and thresholds onto props, voids, or
landings. An intact perimeter can still enclose a sealed pocket. Flood every
floor cell. A walk of five orthogonal steps through a door and back costs
`5 × 4 + 2 × 4 = 28` action points. Test both the preview and actual charge.

## A climb reserves a flight

In `Site.flights` supply one pair of stair and ladder feet per transition. For
a foot `(x, y, z)`, the upper end is `(x, y − run, z + 1)`. A stair uses run
five and a ladder run one. Both endpoints must be unique and supported. Require
exactly four pairs in this campaign format.

1. Keep the foot free. Reserve the intervening lower cells as shaft space.
   A five-cell stair needs four intervening carets. A ladder needs none.
2. Cut the upper deck over the foot and intermediate run. Keep the upper
   landing itself intact. A cap or rail across that opening can still clip a
   sprite even when all grid cells are correct.
3. Check every crossed side on **both** storeys. The one special case is a
   lower retaining face directly beneath the final tread against a solid
   podium. A wall on the upper landing still blocks the flight.
4. Check both directions under changing occupancy. Block the destination
   deliberately. Confirm neither A* nor a defender can move through the
   occupant. Clear it, then verify that the climb is legal again.

Use the hospital, `transit.diversion`, as a regression case. Its ground stair
joins `(6, 5, 0)` to `(6, 0, 1)`. Make each mutation separately in a disposable
section. Covering the opening above the foot must report a closed shaft.
Removing the caret at `(6, 4, 0)` must report an incorrect reservation. Adding
a wall across the top approach must reject a flight at `(6, 1, 1)`. Restore the
baseline and
[film the crossing](../../isometric-sprite-animation/references/playback.md).

A fold in the projected floor may be a camera problem. Compare the sampled foot
anchor with the actual link, look for an uncut upper surface, and inspect the
near handrail separately before adjusting draw order.
