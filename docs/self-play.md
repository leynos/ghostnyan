# What changed when the shield stopped shooting?

Indigo stands three squares from a Helios shield in the tenement. The first
shot misses. Indigo takes out the rifle. The shield can still see the whole
squad and has a working radio. Four opportunities disappear together and a
report goes to the loader.

Use this exchange to follow the game from a change in equipment to a change in
orders. Then play through a decision that can bring Indigo down. The last
section measures how often each plan succeeds across the district.

## Run the exchange

From the main checkout, create a [scratch directory](developers-guide.md) and
build the game once. The following commands use Bash and work without a
display. The [default build](adrs/adr-0010-evaluator-selection.md) uses
in-memory DBSP on Windows and Unix. Build with `--no-default-features` to
compare the same decisions with direct evaluation.

```sh
git scratch create active self-play --purpose "Compare three squad plans"
out=../ghostnyan.scratch/active/self-play
cargo build --release --locked --example tenement
game=target/release/examples/tenement
sha256sum "$game" > "$out/game.sha256"
for scene in shield early
do
  "$game" city-explain 1 0 < "tools/preview/night/$scene.inputs" \
    > "$out/$scene.json" 2> "$out/$scene.log"
done
cargo test --locked --lib -- shield_radio
```

Inspect the two rows for slot 5 in `shield.json`. Slots in the log start at
zero. Slot 3 is Indigo, 5 is the shield and 6 is the loader. The interactive
squad keys run from 1 to 4.

| Shield decision              | Proposed shots | Allowed shots | Removed shots | Order            |
| ---------------------------- | -------------: | ------------: | ------------: | ---------------- |
| First turn                   | 4              | 4             | 0             | Shoot Indigo     |
| Second turn                  | 4              | 0             | 4             | Report to loader |
| Rifle broken before turn one | 4              | 0             | 0             | Report to loader |

*Table 1. The third row comes from the separate `early.inputs` control.*

The engine proposes a shot per visible target. DBSP joins each proposal to the
required ability for **that defender**. Removing the gun ability retracts all
four matches. Eight steps, one report and a wait remain. Rust ranks the
remaining orders and the battle checks the winning order again before applying
it. The log reports changes across the acting slot's decision, including
arbitration. The player sees the transmission if the sender is visible. The
diagnostic trace includes privileged information such as the recipient.

Read
[Disarm a shield without breaking the radio](../examples/tenement/play/extraction.feature)
beside the [step definitions](../examples/tenement/play/battle/tests/mod.rs).
The Bevy harness starts with a real shot. It checks that only the weapon
breaks, that the shield still sees the squad and that the loader acquires a
previously missing contact. Finally, it replays the orders with the planner
disconnected. Merely checking for zero shots at the end would also pass the
early-disarm control.

## Find the decision that lost an operative

```sh
"$game" trial-tree 1 0 heavy-v1 4 > "$out/tree.json"
"$game" trial-prefix 1 0 heavy-v1 rush,blackout,rush > "$out/down.log"
"$game" trial-prefix 1 0 heavy-v1 rush,blackout,cover > "$out/cover.log"
"$game" trial-resume 1 0 heavy-v1 rush,blackout 4 "$out/choice.png" 5
```

Here the patrol carries heavier guns. The first two hits take Indigo from 80 to
41 to 2 health. Open `choice.png`. Omit the file and the final tick to take
control at this position. The squad has completed two phases. Rush leaves the
rifle working and a third hit downs Indigo. Cover disables the rifle and lets
her use her kit to recover to 37 health.

Each Stateright edge runs one of three squad plans.

- **Rush** sends a courier after the package and back to the exit. A rescuer
  visits the two residents on the first map. Available allies reserve a shot.
- **Cover** also gives spare operatives a high-output shot at a visible weapon.
  Wounded operatives try to heal before reserving a shot.
- **Blackout** sends Silver to cut power when available. The courier uses smoke
  when the squad can afford it. Cutting power disables the loader and reports.

The courier uses the same A* route and order preview as a player. On expanded
maps it renews sight within three squares and at changes of storey. An occupied
objective can require a reload and an aimed shot. Each phase can end early on
extraction. A comma-separated history must end by the terminal phase. The
viewer rejects later orders.

The four-phase tenement search visits 1 + 3 + 9 + 27 + 81 = 121 histories. Of
the 81 four-choice histories, 54 win and 27 remain live. Eighteen of those 54
wins have a casualty. The partial outcomes share earlier decisions, so dividing
54 by 81 would give a misleading estimate of the win rate.
[ADR 0004](adrs/adr-0004-paired-trials-and-bounded-histories.md) explains the
bound, shortest witness and independent completeness check.

## Compare patrols

Run a single board first. `trial-set` emits nine lines of JSON. `trial-log`
shows every decision for one line. Match its final digest to the `trace` field
in the corresponding row from the same build.

```sh
"$game" trial-set 21 1 > "$out/pier.jsonl"
"$game" trial-log 21 1 heavy-v1 cover > "$out/fixed.log"
"$game" trial-opener 21 1 heavy-v1 blackout > "$out/opener.log"
```

On the amusement pier, Copper comes up the ladder to find the loader on the
tickets. Repeated Cover loses Copper. Silver later doubles back through the
same landing and runs out of time. Opening with Blackout and following with
Cover finishes on round four with everyone alive. Inspect the movement log even
when the blocked-order count is zero. All those wasted steps were legal.

For the complete comparison, the fixed policy runs for at most ten rounds.
`live-v1` sets hostile shot power to 24, `line-v1` to 32 and `heavy-v1` to
45. Aim, heat rules, damage calculation, objectives and deadline are unchanged.
The following runs take several minutes. Keep the raw data for inspection.

```sh
set -e
for split in pilot holdout openings
do
  "$game" trial-series "$split" > "$out/$split.json"
  sha256sum --check "$out/game.sha256"
  uv run tools/preview/scorebook.py < "$out/$split.json" > "$out/$split.csv"
done
```

The pilot uses three seeds to find faults. Freeze the plans before trying eight
held-out seeds. Each policy and patrol combination then has 232 games, one per
stage and seed. The other experiment, `openings`, changes only round one and
uses eight further seeds. Each opening continues with Cover. Reserve fresh
seeds for new hypotheses. Rebuilding a recording on the same seeds checks
repeatability.

The `worse` and `better` columns count changes in wins with all four operatives
alive. For fixed plans the partner uses the same plan and the ordinary patrol.
For openings the partner starts with Cover against the same patrol. In both
comparisons the map and seed match. `intact` counts wins with four survivors.
Only the courier has to be at the exit. `losses` counts individual casualties.
`won_by_four` counts victories by the end of round four with any number of
survivors. `intact_by_four` requires all four alive. The round column is the
median among wins. Health is the mean remaining squad total across all games.

The `offline` counter measures the final state of the circuit. At the oil
field, trying Blackout just once leaves the switch powered in all eight opening
cases per patrol. On seed 997 Silver spends 96 action points on the approach.
She needs a second phase to finish. Compare the following traces.

```sh
"$game" trial-prefix 17 997 heavy-v1 blackout > "$out/approach.log"
"$game" trial-prefix 17 997 heavy-v1 blackout,blackout > "$out/power.log"
```

## Read the results

After the mid-move observation fix at `5aabe90d`, all 2,088 held-out fixed-plan
games achieved the mission goal. Every group has a median of four rounds.
Counting the intact squad at the finish and measuring how often the team
finishes early separate the plans.

| Plan     | Enemy power | All four alive | Won by round four | Both |
| -------- | ----------: | -------------: | ----------------: | ---: |
| Rush     | 24          | 221            | 216               | 205  |
| Cover    | 24          | 232            | 155               | 155  |
| Blackout | 24          | 218            | 216               | 207  |
| Rush     | 32          | 189            | 216               | 174  |
| Cover    | 32          | 231            | 155               | 154  |
| Blackout | 32          | 170            | 216               | 162  |
| Rush     | 45          | 134            | 212               | 125  |
| Cover    | 45          | 224            | 155               | 149  |
| Blackout | 45          | 109            | 216               | 106  |

*Table 2. Fixed plans, 232 games per row. Each column counts wins.*

With heavy guns Cover cut hostile shots from 1,328 for Rush to 643. It kept 90
more teams intact. Rush won 57 more games by round four. Changing only the
opening is a way to test whether the delay comes from those early orders.

| Opening  | Intact | Won by four | Both | Worse | Better | Power cut |
| -------- | -----: | ----------: | ---: | ----: | -----: | --------: |
| Rush     | 209    | 215         | 194  | 19    | 17     | 0         |
| Cover    | 211    | 138         | 123  | 0     | 0      | 0         |
| Blackout | 203    | 213         | 189  | 21    | 13     | 224       |

*Table 3. New seeds, heavy patrol, then Cover. Each row has 232 wins.*

Rush followed by Cover finishes early with a full squad in 71 more games than
Cover from the start. The small difference in survival alone hides 19
regressions and 17 improvements. On the pier both alternative openings win in
four rounds with everyone alive on all eight seeds. Cover from the start
achieves that twice. Blackout helps here, but the change of pace also works
without the switch.

Keep the ordinary patrol for now. Increasing firepower changes the cost to the
squad much more clearly than the chance of completing the objective. The three
scripts cover a narrow part of the decision space. A player's success rate, the
value of other openings and the experience of carrying a casualty remain
separate questions.

### Check one location

The district total can conceal a local disadvantage. Export one row per stage,
opening and patrol. The tool still requires a complete experiment.

```sh
uv run tools/preview/scorebook.py --by-stage < "$out/openings.json" > "$out/stages.csv"
```

Filter by `heavy-v1` and compare `intact_by_four` within each stage. Rush
followed by Cover beats Cover throughout on 14 maps, ties on ten and loses on
five. At the [bell pavilion](users-guide.md#explore-the-full-districts),
Blackout leads with eight successes, Cover has seven and Rush has five. On the
pier, Rush and Blackout each finish early with everyone alive eight times.

At the skate park and Palace cinema no opening wins by round four. The cinema
always takes five rounds on these seeds. The skate park takes five or six.
Check route length and individual losses before treating a slow mission as a
problem with the patrol. These small groups suggest places to play by hand.

## Rebuild The Missing Shot

With the release game built as above, install the test dependencies with
`cargo fetch --locked` or use an existing local cache. Run the following
commands from the same checkout. The renderer runs the Rust checks offline and
records a fresh holdout in `holdout.json` and `summary.csv`. The spoken
comparison uses `film-holdout.json`, the original 28 December series from
executable SHA-256
`f7d7a5f5244a07836dc4c954b4cafdd953f53ea6c48bdb8fd90c6771bfec1e79`. The reader
verifies that archive before counting its 2,088 outcomes. Use the fresh results
for balance decisions. The historical Rush result of 133 intact squads predates
the change to mid-move contact memory.

```sh
uv run tools/preview/test_logic.py
uv run tools/preview/test_scorebook.py
uv run tools/preview/dispatch.py "$out" --film logic
```

The 112-second edit writes `missing-shot.mp4`, a cover, stereo mix and English
subtitle file. The [evidence reader](../tools/preview/night/evidence.py) checks
the named test passes, both decision traces, each acted branch, the four-round
visit log and the fixed-plan results. Inspect `evidence/` in the output
directory. Changed evidence can invalidate a spoken claim even if the game
still runs.

The split screen uses `trial-contact` to record the first visible shot
involving Indigo that phase and her follow-up actions on the same tile. The
editor skips other actors' orders and aligns the two muzzle cues. The left side
shows Rush and the right Cover. Check the medical pulse before the new health
total. To capture the right take manually, use the raw format from the
[reel workshop](production/motion.md).

```sh
"$game" trial-contact 1 0 heavy-v1 rush,blackout,cover 4 \
  > "$out/kit.rgba" 2> "$out/kit.clock"
```

Expect 56 native frames. The editor uses the original printed portraits, game
sounds, fifteen local Fish Audio narration takes and an original Sound score.
The rebuild uses those bundled files. Publication is a separate step.
