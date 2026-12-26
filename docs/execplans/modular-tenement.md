# Reconstruct the tenement from interchangeable pieces

## Scope and acceptance

The [fidelity study](character-fidelity.md) uses a registered setting. Build a
new default scene without that setting. Keep all prior examples available. Use
the extraction, imagegen, scratch and Rust skills. Reuse the existing pixels
viewer and map input. Keep combat, collision and campaign simulation outside
the visual study.

One milestone covers a new grid, independent furniture, stairs, fixtures,
movement cycles and another arrangement. Inspect extracted art against neutral
backgrounds and test assembly from the exported files. Require coincident floor
vertices, wall and stair endpoints, stable scale, bounded input and visible
changes from actors without relying on rain. Inspect both layouts in the
renderer. Document candid limits of the asset families and the effective
production recipe. Keep source renders and receipts in the expiring tenement
scratch task.

Run `make check-fmt`, `make lint`, `make test`, `make test-ui` and
`make test-workflow-contracts` in order. Check types and documentation.

## Progress

- [x] Measure a 112 by 56 cell, a 192-pixel storey and a four-cell flight.
- [x] Assemble two layouts, inspect rendered frames and run acceptance.

## Implementation and evidence

The example shares the rectangle parser and selects the new compositor with
`@district`. Map order controls the cutaway. A per-pixel placement number
preserves solid foreground coverage when a moving actor crosses a railing. No
building plate is used. The previous layouts remain independently selectable.

Use `cargo test --example tenement` for projection, coverage, routes and
occlusion. Export ticks 0, 30 and 64 of `tenement` and `yard` as described in
the [viewer guide](../users-guide.md#tenement-viewer). Inspect at window size,
particularly the upper landing. Check pause, resize, resume and exit in the
live viewer. The extraction audit reported zero integrity failures for 95
district PNG files after transparent colour cleanup and a transparent border on
the support post. The [production notes](../pixellab-field-notes.md) record the
generation settings and limitations.
