# Regenerate the six-location preview

## Outcome

One milestone produces a 56-second concept trailer from a clean checkout. Use
the Rust district renderer and pinned Python graphics dependencies with FFmpeg.
Keep original campaign documents and site captures local. Package the original
illustrations, licensed fonts and selected sound and voice takes. Regeneration
must work without a generative service or an API key.

## Approach

Use the scratch skill for render files and the Sound and imagegen skills for
production inputs. Review the two named sites. Match each of the six maps to
the local campaign brief. Separate proposed tactical overlays from the running
map animations. Test bounded frame streaming, route arithmetic, scene order and
duration. Build the preview, inspect every location and listen to the mix.
Check both streams with ffprobe and compare repeated renders. If timing drifts,
correct the timeline before changing the mix.

Use the Python router for the frame compositor. Run the repository gates in
order with `make check-fmt lint test test-ui test-workflow-contracts` and
`make typecheck markdownlint nixie`. Revert the trailer and stream command
together if their frame contracts change.

## Execution record

The two public guides informed the character framing and typography. The local
campaign guide supplied operations 01, 07, 10, 16, 18 and 22. The first
tenement pass fired from an empty route marker. Adding a walking scout anchored
the shot to the weapon. The distribution encoder lacked subtitle support, so
the edit now uses a pinned FFmpeg package. See the
[production notes](../developers-guide.md#film-production) for the inputs,
validation steps and limits of the overlays.
