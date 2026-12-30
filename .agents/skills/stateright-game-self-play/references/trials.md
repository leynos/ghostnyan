# Run a paired experiment

Keep the controls constant. Freeze one hypothesis, primary metric, paired
control, seed split, and acceptance rule before looking at held-out results.
Record the checkout, executable checksum, features, map family, and protocol.
Do not pool compact `self-play` or `audit` output with expanded `trial-*` data.

## Use the matching protocol

The fixed-plan protocol `district-v1` repeats one plan through victory, defeat,
or the ten-round deadline. Its control keeps the same stage, seed, and plan
with patrol `live-v1`. Patrols `live-v1`, `line-v1`, and `heavy-v1` use hostile
powers 24, 32, and 45. The opening protocol `opening-v1` varies only round one,
then uses Cover. Compare with Cover from the start under that same patrol.

A `trial-set` is nine individual JSON lines for diagnosis. The scorebook
requires one complete `trial-series` JSON document. With `game` and `out` from
the skill entrypoint, use Bash from the repository root.

```sh
set -eu
"$game" trial-set 1 0 > "$out/check.jsonl"
jq -s 'length' "$out/check.jsonl"
"$game" trial-log 1 0 live-v1 cover > "$out/fixed.log"
"$game" trial-opener 1 0 heavy-v1 rush > "$out/opening.log"
split=pilot
sha256sum --check "$out/game.sha256"
"$game" trial-series "$split" > "$out/$split.json"
sha256sum --check "$out/game.sha256"
uv run tools/preview/scorebook.py < "$out/$split.json" > "$out/$split.csv"
uv run tools/preview/scorebook.py --by-stage < "$out/$split.json" > "$out/by-stage-$split.csv"
```

The pilot contains 29 stages × 3 seeds × 3 plans × 3 patrols = 783 games. After
fixing the hypothesis, choose `holdout` or `openings` as appropriate. Each uses
eight seeds, yielding 2,088 games and 232 observations per plan/patrol. These
repository splits are reproducible historical experiments. Once results inform
tuning, use fresh seeds for a genuinely unseen evaluation. For a new protocol
change `trials/mod.rs` and `tools/preview/scorebook.py` together, including
tests for incorrect pairing and incomplete data.

## Accept evidence

Each finished match runs twice from deployment. Compare full tapes and work
counters. Replay without policy search and check the resource and occupancy
contracts after each command. Reject missing pairs, reused traces, unresolved
games, inconsistent rules, any omitted defender branches, or non-zero regret. A
trace digest depends on the debug representation and can change across builds.
Keep raw transcripts for diagnosing a rules change.

Report wins, intact wins, casualties, health, and early finishes separately.
Only the courier must reach the exit in a successful rescue with the required
residents recovered. Four survivors can stand on four different tiles. Count
improvements **and** regressions against each partner. Five worse cases and six
better cases have the same net result as one improvement, with very different
release risk. Compare stage-level counts before claiming that a global gain
helps every location.

If a plan repeatedly stalls, inspect its movement trace. A unit may oscillate
between two legal landings with zero blocked orders. A Blackout opening can
spend all available movement approaching the switch and never cut power. Check
the observed effect before naming a cause. Cover may improve survival while
costing a round. Treat that as a trade-off to present explicitly.
