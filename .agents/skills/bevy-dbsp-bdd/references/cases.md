# Behavioural examples that distinguish similar outcomes

## Retraction versus absence

Adapt the existing example in `examples/tenement/play/extraction.feature`.

```gherkin
Scenario: Disarm a shield without breaking the radio
  Given the shield can shoot Indigo
  When Indigo disables the rifle
  Then four shots disappear
  And the shield reports to the loader
```

For the expanded tenement at seed zero, select Indigo in slot 3. Observe the
first response before attacking. The shield in slot 5 targets slot 3 and has
four eligible shots. Issue a surge shot aimed at the rifle. Verify that gun
integrity becomes zero, core health is unchanged, and the loader in slot 6
still lacks a contact. Resolve the second response.

Inspect the shield's **second** decision. All four proposals should remain,
four matches should be withdrawn, and no shooting action should survive. Verify
both the report order and the loader's resulting knowledge. Check the recording
on a fresh battle. The broken rifle persists through playback without having to
rerun defender selection.

When checking disclosure, enable `watch()` before the response. The private
decision `Intent::Report(6)` names the loader as recipient. If visible, the
shield emits `Action::Report(5)`, identifying the **sender** only. Repeat with
the sender hidden and verify there is no corresponding visible event. Do not
pass privileged intent data into the user interface.

Compare `tools/preview/night/early.inputs` with `shield.inputs` using the
[reproduction guide](../../../../docs/self-play.md). Early disarm also gives
zero eligible shots but removes zero. Losing sight removes the proposals
themselves. Removing the sensor as well can prevent the report. These are three
distinct failure modes hidden by an assertion on the final shot count.

## Interrupt versus second shot

Use `interruption` in `battle/tests/mod.rs`. Confirm the guard initially
chooses to fire. Arrange a lethal reserved reaction, issue the phase command,
and check the responding operative's ammunition, the guard's health, and the
random state after **one** draw. Inspect the ordered visible attack origins. A
dead guard with two draws exposes a cancelled shot that still consumed
randomness. A correct private state with a second muzzle event exposes a
presentation leak.

## Permission versus physical reach

Use `unseen_guard_is_not_a_target` in the same file. Confirm smoke hides an
occupied tile. A preview should offer movement as for an empty tile. Execution
can encounter the obstruction and reject the move. Verify position and action
points are unchanged in this fixture. An up-front refusal based on hidden
occupancy leaks knowledge.

## Coordination versus stale claims

Use `coordination`. Establish that both defenders independently want the same
step and that the supporting shield wins arbitration. Disable its drive before
commitment and recompute. Assert the other defender ends on the released tile.
Merely checking a new priority value leaves stale occupancy or a stale grant
undetected.

For a new failure, preserve the smallest input that reproduces it, exercise the
real boundary, and add a neighbouring case where the outcome must differ. Use
deterministic inputs. Timed sleeps and incidental frame counts give poor
evidence about command ordering.
