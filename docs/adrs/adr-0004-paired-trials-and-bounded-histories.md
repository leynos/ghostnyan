# ADR 0004: Paired trials and bounded histories

## Status

Accepted on 2026-12-28 for the expanded example. Compare matched games
separately from the search for a particular sequence of orders.

## Date

2026-12-28.

## Context and problem statement

Two squads can reach the same tile with different ammunition, enemy reports,
casualties and random streams. Position alone cannot identify the next battle
state. A spectacular defeat can explain a rule but says little about how often
a policy fails. In particular, changing one early choice makes all the later
branches of a search dependent on that change.

The [behaviour proposal](../rfcs/rfc-0001-dbsp-behaviour.md) requires the real
observation, execution and playback paths. The
[operation board](adr-0001-operation-geometry.md) and
[defender policy](adr-0002-defender-decisions.md) already provide these. The
compact encounter omits the extended stairs and galleries that a district
courier must negotiate.

## Decision outcome

Use two offline consumers of the same squad orders and encounter model.

- **Compare settings.** Declare the complete matrix of locations, seeds,
  policies and patrols before evaluation. Run each game twice from deployment.
  Require identical orders, effects, state snapshots and search counters.
  Replay the orders without calling the policy and check the invariants at
  every committed boundary. Publish a complete series in one document. The
  scorebook rejects missing partners, duplicates, unfinished games, mixed
  protocols and incomplete searches. A loss stays in the denominator.
- **Explain a decision.** Let
  [Stateright](https://docs.rs/stateright/0.31.0/stateright/trait.Model.html)
  explore one to five rounds of squad choices on one named deployment. A node
  contains the whole sequence and its checked outcome. An edge adds a squad
  plan for one phase and resolves the response if play continues. Each
  successor rebuilds Bevy and the incremental circuit from deployment. Stop at
  a terminal outcome or the bound. Keep live leaves distinct from defeats.

Check the visit log independently. Begin with the empty history and require
each legal child of every open node exactly once. A failed replay violates an
invariant and invalidates the run. Cross-check existence witnesses with the
checker and choose the shortest recorded witness in stable policy order.
Stateright can replace a discovery as it explores other paths.

The approach borrows two ideas from Vibe Coder. Its
[adversarial trials](https://github.com/leynos/vibe-coder/blob/746e8d6/docs/adr-006-use-adversarial-self-play-for-parameter-tuning.md)
look for repeatable failures. Its
[promotion design](https://github.com/leynos/vibe-coder/blob/746e8d6/docs/adr-011-use-tla-plus-for-self-play-promotion-safety.md)
separates evidence from permission to change defaults. Here an offline process
can print comparisons and launch individual settings. Only a code change can
alter the ordinary game.

## Known risks and limitations

Three choices over five phases admit at most 364 histories including the root.
The reconstruction cost grows with depth. Merging snapshots would require an
argument that all future-relevant state, including observer history, is present
in the key. Keep this work off the interactive path. The check covers three
plans, the given seed and the requested bound. It leaves individual player
orders outside those plans unexplored.

The BLAKE3 identifier covers the complete in-memory tape's debug
representation. Use it to match two captures from the same executable. Compiler
or formatting changes can alter it. The scorebook checks structure and pairing.
Trust in a result comes from running the checked executable. Keep its
fingerprint and the raw reports beside the [experiment](../self-play.md).
