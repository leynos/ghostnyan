# ADR 0011. Give each field guide character a persistent identity

## Status

Accepted on 2026-12-29.

## Date

2026-12-29.

## Context and problem statement

Carmen appears in the tenement and at the hearing. Her role changes, but
players should recognize her yellow coat and tin in both places. The
illustrations give a small courier and a nine-cell command vehicle roughly
equal space. Using one portrait size for both on the board would hide that
difference. Using a combat slot to identify either would also give the wrong
name to the next person in that slot.

## Decision outcome

Use the one-based field guide number as the key. Keep the operation's ordered
list of numbers separate from the illustrated record. A record holds the field
footprint, the actual-size crop, its ground contact and the identifying text.
Each ten-person plate supplies the corresponding close-ups.

Keep the classes of information separate. A character's appearance in an
operation is public briefing material. Its position and state belong to the
battle. Browsing an entry cannot reveal a contact or authorize deployment. An
illustration can show a particular weapon. Only the active battle rules quote
costs and outcomes. Opening the guide keeps the same briefing image and battle
in memory.

## Verification

Reject missing, repeated and unknown identities. Compare all 107 appearances
with the supplied guide. Measure the actual sprite against the ground
rectangle, an adult and a desk. Check page changes at both ends of each
collection. Inspect the pixels after returning from the guide, deploying and
opening another operation.

## Consequences

The game can display all three collections offline. A single cast page holds
the playing pieces, and a viewer decodes one close-up sheet at a time. New
plates need explicit registration and review before entering the campaign. A
new guide entry needs no change to a player's progress file.

## Related decisions

[District sections](adr-0003-district-sections.md) define placements.
[Local campaign progress](adr-0005-local-campaign-progress.md) controls access
to operations. [Shared sides](adr-0007-shared-sides.md) define walls.
