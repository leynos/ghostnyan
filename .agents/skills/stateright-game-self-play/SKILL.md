---
name: stateright-game-self-play
description: >-
  Explore bounded Stateright game histories or run paired Bevy and DBSP
  self-play trials. Use for balance changes, counterexamples, replay
  determinism, and pruning combinatorial thickets in search and self-play.
---

# Stateright and game self-play

Choose the question before running a batch. A witness proves that a sequence
exists. Matched trials estimate how often a difference occurs under a declared
policy and seed set. Neither predicts the population of human players.

## Reproduce one decision

From the repository root on Unix, set `out` to a fresh task directory. The
following uses the release workshop executable with DBSP enabled.

```sh
set -eu
: "${out:?set out to the task directory}"
cargo build --locked --release --example tenement
game=target/release/examples/tenement
sha256sum "$game" > "$out/game.sha256"
"$game" trial-tree 1 0 heavy-v1 4 > "$out/tree.json"
jq '{states,win,casualty}' "$out/tree.json"
for third in rush cover
do
  "$game" trial-prefix 1 0 heavy-v1 "rush,blackout,$third" > "$out/$third.log"
  tail -n 1 "$out/$third.log"
done
```

In the reference tenement, the four-round search visits 121 histories.
Finishing that three-round prefix with Rush leaves three operatives alive.
Cover leaves four. Both games are still live. Read the first divergent orders,
weapon state, and ensuing response before attributing the difference to the
final hit. Recheck these expectations after changing a rule or map.

## Select the investigation

- For “Can this happen?”, use [bounded histories](references/tree.md).
  Keep the exact stage, seed, patrol, policy sequence, and bound.
- For “Does this help?”, run [paired experiments](references/trials.md).
  Preserve defeats and inspect stage-level regressions.
- For “Can this search be smaller?”, use
  [pruning and counterexamples](references/pruning.md). Separate the search
  inside one defender decision from Stateright's history enumeration.

## Maintain one game

Use the policy, deployment, and checker under `examples/tenement/play/trials/`.
`District::tower` builds the expanded map. The Bevy battle owns simulation
state. On the default Unix build, DBSP evaluates equipment eligibility and
shots. Stateright drives sequences of squad plans. Keep all three on the same
validators, turn boundaries, and random stream as live play.

Check [the trial guide](../../../docs/self-play.md) and
[ADR 0004](../../../docs/adrs/adr-0004-paired-trials-and-bounded-histories.md).
Return the exact experiment and executable identity, supporting traces, scope
of coverage, and a separate recommendation. Keep privileged histories out of
the player interface. Evidence for a candidate leaves promotion to a separate
game-design decision.
