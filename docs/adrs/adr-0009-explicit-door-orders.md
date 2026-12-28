# Architectural decision record (ADR) 0009: Explicit door orders

## Status

Accepted on 2026-12-28. Extend [shared sides](adr-0007-shared-sides.md) with an
order to open or close a door while standing still.

## Date

2026-12-28.

## Context and problem statement

An operative at the tenement's front door needs to see into the room before
stepping inside. Automatic passage exposes the room only during an animation.
Another operative, a guard and a replay all need to agree on whether the
doorway is clear when the next command starts.

## Decision outcome

Keep the authored side and its two neighbouring cells. Store the set of
deliberately opened sides in the battle's partitions. A live operative on
either face can request **Open** or **Close**. Quote the requested state and
side together. Recheck the operative, adjacency, current leaf and free action
points (AP) on confirmation. Each change costs 4 AP. A second **Open** for the
same side fails without charging the operative.

An opened side admits sight, fire and ordinary movement in either direction.
Other walls and corner checks still apply. Recompute observations on the change
and retain previous sightings when closing cuts off contact. Record the order
and the resulting open sides in replay checks. Use a transient hinge pose only
for the door in motion. The painter restores the committed leaf state on a
skip, a floor change or a return from reduced motion.

Walking through a closed door still includes the opening fee and closes the
leaf in the same movement edge. Crossing a deliberately opened door leaves it
open and costs only the step. The next mission or retry starts from the
authored geometry. Campaign progress and settings keep their existing format.

## Consequences

Both factions use the same graph. An operative can expose an ally to a guard by
opening a door. The patrol can use the opening during its phase. The prototype
reserves stationary door orders for the player. Extending patrol choices would
change the self-play search space and needs its own evaluation.

The [behavioural scenario](../../examples/tenement/play/extraction.feature)
checks a crossing and a close from the other side. The
[window test](../../tests/campaign-window.sh) checks the visible doorway before
opening, while open and after closing.
