# ADR 0013. Reconcile field guide samples at input boundaries

## Status

Accepted on 2026-12-30. Amends [ADR 0012](adr-0012-field-motion.md)'s guide
selection addendum.

## Date

2026-12-30.

## Context and problem statement

The guide can show a printed card, a manually stepped pose, or a running
sample. A row change must update the selected figure before the next draw. The
earlier addendum stated the printed-figure rule without its playback
qualification and described drawing as advancing the clock.

## Decision outcome

Selection reconciles the sample when the keyboard, wheel, page control, or
pointer command selects a row. A running sample opens for the new character at
its first tick. When playback is stopped, or reduced motion is enabled, the new
row displays its printed figure. A manual pose never carries to another row;
**Space** or **Next pose** starts that row's first manual pose.

Only a new presentation tick advances a running sample. Drawing the same tick
again leaves its pose unchanged. Drawing has no row-selection side effect.
Failure to open a new sample leaves the prior selection and sample intact.

## Consequences

Guide navigation retains the play or stop choice within a visit. A fresh visit
starts with automatic playback at full motion. Reduced motion starts on the
printed figure and remains still until the reader requests a pose.

## Verification

Compare the printed figure after redraw and the first manual pose against fresh
samples of the same row. Generate sequences of selection, toggling, ticks, page
turns, wheel movement, and pointer selection. Inject an invalid mission actor
to check that opening errors preserve the prior row.
