# Architectural decision record (ADR) 0001: Operation geometry and combat

## Status

Accepted for the playable example.

[Amended by ADR-0008 (2026-12-28)](adr-0008-in-memory-dbsp.md).

## Date

2026-12-26.

## Context and problem statement

Isometric art can hide a blocked landing. A route preview that simply follows
the picture can spend the wrong number of action points or put a unit inside a
floor. [Ghost Nyan](../design-doc.md) also needs a shared answer to what a hit
will do, regardless of who takes the shot.

## Decision

Build a finite board alongside the draw list. Give each walkable cell an
integer position and store climbs as explicit pairs. Validate the finished
layout after applying authored edits. Use the same A* search for previews,
orders, enemy movement and static reachability checks. The renderer samples
accepted paths independently of the simulation.

Use Bevy ECS (Entity Component System) for mutable units. Battle owns the
world, phase, deployment order and deterministic roll stream. Follow
[Lille](https://github.com/leynos/lille) in stepping a local DBSP stream
processing circuit. Each shot contributes one weighted tuple and a step yields
zero or one damage value. Keep armour arithmetic pure so a preview can evaluate
a hit without consuming the next roll. Resolve the output before modifying the
target. Stable deployment order breaks ties.

## Consequences

The prototype can run a scenario without a window, device or real-time clock.
Its single-shot circuit would lose target identity if fed a batch. Add event
and target keys before batching. The circuit and Bevy do add substantial cold
build time. The example keeps them in development dependencies.

A voxel export can reveal obstructed shafts. It omits navigation edges, units
and prop extents, so editing that export cannot replace editing the board.
Pixel silhouettes still require visual inspection. The
[implementation notes](../developers-guide.md#playable-operations) describe the
checks.

## Amendments

[ADR 0008](adr-0008-in-memory-dbsp.md) specializes the single-shot DBSP
operation in memory. Battle still supplies the roll and applies the result
before another event can fire.
