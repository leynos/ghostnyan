# ADR 0007: Put walls and doors on shared sides

## Status

Accepted on 2026-12-28. Extend the
[district section](adr-0003-district-sections.md) with shared sides and
explicit room perimeters for the expanded campaign.

[Amended by ADR-0009 (2026-12-28)](adr-0009-explicit-door-orders.md).

## Date

2026-12-28.

## Context and problem statement

In *No Hot Water*, the painted door used to stand beside an empty bay. An
operative could walk through the gap. A blocked row behind the elevation also
kept the operative a whole square away from the plaster. Actors need space to
stand against either face and the same rule must govern a shot, a route and a
patrol decision.

## Decision outcome

Derive the boundary from the wall stamp in the section. Both directions share
one pair of adjacent cells. Leave each cell independently available for
walking, furniture or a void. A truck or a solid terrace still reserves a
volume. Fences retain their existing reserved strips.

An ordinary wall and a closed door block sight and direct attacks, including
adjacent strikes. A diagonal must clear both intermediate cells and all four
sides around the corner. A ray touching the corner checks the same four sides.
One straight crossing costs four action points (AP), plus four to open a door.
The player's route includes every opening. Defenders still choose a single
legal action per activation under the
[prototype patrol rules](adr-0002-defender-decisions.md).

Opening, stepping through and closing form one movement edge. The next
observation sees the closed leaf. The painter can hinge the leaf during that
edge without granting sight into the room. This keeps the result independent of
frame rate, reduced motion and skipping. Persistent open doors would need a
change to the observation and replay rules.

Declare an intact room with an inclusive floor rectangle in the recipe. Require
continuous sides, at least one usable door and a unique footprint. Every
functional door must belong to a declared perimeter. Reject an opening onto a
landing, a prop or a void. Check flights against both storeys. A solid podium
may end just below a top landing. An open courtyard needs no declaration. A
breach is an intentional gap with visible damage. A cutaway is a solid side
drawn low for legibility.

## Consequences

Change a stamp once to change the plan, the colour and depth images and the
movement graph. The Python builder checks four-way connectivity independently
of the game's eight-way graph. The loader checks every reachable square,
including the far side of a room with two entrances. Keep the
[authoring recipe](../developers-guide.md#sculpt-the-vertical-campaign) and the
regenerated sections together. The compact experiments retain their older board
format. Re-record routes affected by a changed shortest path.

## Amendments

On 2026-12-28, [ADR 0009](adr-0009-explicit-door-orders.md) added an explicit
order to hold a door open or shut it. The movement edge described above
continues to govern automatic passage through a closed door.
