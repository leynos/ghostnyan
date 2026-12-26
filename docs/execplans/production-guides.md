# Share the Ghost Nyan production workflow

## Outcome and scope

One documentation milestone gives readers the game design, campaign, a location
crosswalk and illustrated recipes for making and checking assets. The existing
PixelLab field notes and Rust example record what shipped. Keep the local
source artwork and private service responses outside Git. Use the scratch skill
for exports and the ExecPlan skill for this record.

## Steps and acceptance

Copy the two supplied texts and compare them with the originals. Match the 28
studies to the 29 mission headings, including the separate tenement. Check
examples against the shipped sprite strips, rig, maps and viewer. Run the
guides' offline commands without buying new generations. Verify relative links
and asset dimensions. Run
`make check-fmt lint test test-ui test-workflow-contracts` then
`make typecheck markdownlint nixie`. Inspect the staged paths before pushing.
Remove the new pages and index links together to roll back without touching the
sources.

## Results

Both supplied documents match their sources after line ending normalization.
The offline exercises produced the expected strip dimensions, rig counts and
tile sizes. The bundled and piped foundry maps matched pixel for pixel. A first
crop clipped the climber at the top. Moving the rehearsal flight two cells
along both axes exposed the whole pose without changing the rise. The
illustrations come from the committed art and rendered maps.
