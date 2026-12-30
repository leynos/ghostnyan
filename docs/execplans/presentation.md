# Polish tactical feedback and publish a stage atlas

## Outcome and scope

Start on behaviour-search (PR #17). Follow the
[operation rules](../design-doc.md), [user guide](../users-guide.md) and
[decision record](../adrs/adr-0002-defender-decisions.md). Use the existing
pixels renderer, board, tape, film assets and player controls. No changes to
game rules, balance, licensed dependencies or the base PRs are planned.

## Milestones

1. [x] Stack a presentation PR. Distinguish movement, aim, commitment and
   impact with transparent light, restrained edge motion and a reduced-motion
   option. Preserve 80 ms game ticks and travel duration. Exercise the real
   commands in the stage one film and show policy decisions and verified
   self-play in a separate film. Regenerate the six-location trailer.
2. [x] Stack a map workflow PR. Render full overhead and isometric maps for
   the 29 playable missions from the same seeded geometry. Check every pair,
   both elevations, links and objectives. Use the output in a private Sites
   atlas with stage selection, projection switching and full-size inspection.

## Verification and recovery

Use the Juice It or Lose It and Craft Tactile UI references for movement,
clarity and interruption. Compare normal and reduced feedback on identical
commands. Check replay and image samples without a display. Inspect decoded
film frames and audio streams. Use the Sites skill for deployment and test
navigation at desktop and phone widths. Keep evidence in the presentation
scratch task. From the root with the pinned nightly and audio headers, run
`make check-fmt lint test test-ui test-workflow-contracts`, then
`make typecheck markdownlint nixie` and
`cargo test --locked --example tenement` per milestone. Inspect the diff and
verify each pushed head and base.

Stop for a change to game rules or public access. Retain prior films and roll
back either code milestone by checking out its parent. Record failures and
revised assumptions here. Use existing art, audio and build tools.

## Execution notes

The owner approved both milestones. The start point passed 140 example tests.
Inspection caught a last-contact label over the ladder and a loader hidden from
the player. The explanatory film uses a separate, labelled observer view and
reconstructs that step from the trace. Gameplay keeps its ordinary visibility
mask.

The atlas uses a larger render target and a whole-tile translation that
preserves the four-cell material pattern. The overhead view separates the
gallery so its supports cannot hide the lower approaches. The seed-zero export
produced 29 pairs. Each map was decoded in a browser. The first mobile check
showed overlapping pins at fit scale. Use smaller markers there and restore the
larger labels on zoom.
