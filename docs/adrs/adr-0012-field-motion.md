# ADR 0012. Share registered poses between the field and the guide

## Status

Accepted on 2026-12-29. Compile the named cast's actions offline. Select poses
from observations in battle and from an independent clock in the guide.

[Amended by ADR-0013 (2026-12-30)](adr-0013-guide-selection.md).

## Date

2026-12-29.

## Context and problem statement

A shield, a long rifle and an airborne chassis need different amounts of space
in the picture. Each also changes shape during movement. Fitting the moving
figure back into its standing rectangle causes the feet to slide. The same
problem arises when a guide demonstration uses different drawings from play. A
battle can also change between recording an order and drawing its last frame.
Reading the live position at that point could disclose a hidden target.

## Decision outcome

Keep the [identity and footprint](adr-0011-field-cast.md) independent of the
drawing. Compile each mobile uniform into a page of cropped drawings with
signed offsets to the ground. Share a drawing between ticks when its pixels
match, preserving the offset on every occurrence. Compile shorter work cycles
by book. A separate contact page holds the shadows at the actual supports.

The frame supplies the observed actors, positions, facing and action. A
renderer can choose a drawing for that sample and place a tracer between two
visible endpoints. It cannot change the order, reveal a participant or give a
stationary role a turn. The guide can play the same drawings on a fixed
diamond. It uses public briefing assignments and accepts no battle state.

Decode pages on demand within a deployment. Load an observed defender's page at
first display so the first shot can use it immediately. Retain the decoded page
or the decoding error until the deployment changes. Selecting a new character
ends the guide's sample and releases its independent cache.

## Consequences

The executable includes all action pages. A deployment pays for the decoded
uniforms it displays and the books and contact page it needs. Adding a new
weapon posture requires checking its muzzle and all eight views. A new flight
orientation needs its own traversal row. Unsupported approaches return an
error. The original compact scenes and player characters keep their existing
sheets and timings.

## Verification

Compare the boot contacts, shoulder and return pose at a fixed ground pivot.
Check every visible shot with each endpoint hidden in turn. Compare command
records with movement shown and skipped. The
[workshop](../production/field-motion.md) covers the packer and playback tests.

## Addendum: guide selection and playback (2026-12-30)

Guide browsing now keeps the playback choice. Selecting another character while
playback runs opens that character's sample at its first tick and releases the
previous cached page. Selecting another character while playback is stopped
keeps playback stopped and clears the old manual pose. Reduced motion remains
still: **Space** or **Next pose** begins a manual sample for the selected row,
and a row change clears it. Returning to a row starts at its printed figure
when playback is stopped or reduced motion is enabled. While playback runs, the
new row starts its own sample at the first tick.

Selection reconciles its sample during the input command, before a frame is
drawn. A new presentation tick advances only a running sample; drawing that
tick again leaves the sample still. This keeps rendering free of row-selection
side effects while preserving the independent guide clock and the battle's
observation boundary.

## Amendments

[ADR 0013](adr-0013-guide-selection.md) qualifies the printed-figure rule and
records how presentation ticks advance a running sample. The addendum above is
preserved as the decision recorded when guide selection was introduced.
