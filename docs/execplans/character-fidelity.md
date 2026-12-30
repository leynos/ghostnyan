# Match the tenement reference and character sheets

## Outcome and constraints

Compare the first [tenement study](tenement.md) with the supplied 1672 by 941
infiltration image. The existing tile scene omitted the stair operative and
used generic, brightly outlined actors. Retain the editable grid and build a
second, registered view for comparing the supplied composition. Keep the
reconstructed scenery distinct from modular artwork. The viewer owns
presentation only. No combat or navigation changes apply.

## Delivery and acceptance

Use the scratch, imagegen and extract-isometric-environment skills. Inspect the
source sheets, calibrate silhouette rectangles, animate via PixelLab, and check
every pose beside the source before packing. Keep rejected frames and API
responses in the expiring tenement task. Run the export audit, inspect both
grid layouts and the registered view, compare exported ticks and exercise the
pixels window. Reject clipped anatomy, background remnants and misplaced feet.
Document limitations in the production notes.

One milestone covers art, registration, tests and documentation. Run
`make check-fmt`, `make lint`, `make test`, `make test-ui` and
`make test-workflow-contracts`, then type checking and documentation gates.

## Progress

- [x] Inspect reference, measure silhouettes and reconstruct empty setting.
- [x] Review animated views and record results.

## Findings and limits

The [production notes](../pixellab-field-notes.md#reference-led-workflow)
record extraction and packing. Twenty-three example tests passed. The original
grid hid the stair operative and rectangular contact shadows left hard edges.
Moving stair depth back and building a radial shadow before resizing corrected
both. The upright loader candidate failed the registry comparison and remains
available as a separate view.

The scratch manifest audit ran 377 checks over the source records and 53
transparent exports. The opaque setting is separate. Palette files and colour
at alpha zero initially failed. Normalizing the exports brought the integrity
failure count to zero. Full physical connector and navigation approval remains
outside this visual example.
