# ADR 0005: Local campaign progress

## Status

Accepted on 2026-12-28. Use one local player profile with a count of cleared
operations and an independent set of presentation preferences.

## Date

2026-12-28.

## Context and problem statement

The film and simulation tools can jump to any district, generate a variant and
replay a scripted extraction. Those abilities are useful when maintaining the
[three-storey maps](adr-0003-district-sections.md). Allowing the same shortcuts
to grant campaign progress would let a player skip locked missions. A second
implementation of the battle would make the
[paired trials](adr-0004-paired-trials-and-bounded-histories.md) less useful.

## Decision outcome

Keep the default binary and the tenement example as two clients of one library.
Only the binary opens a profile. A campaign deployment uses the expanded board,
seed zero and the ordinary patrol. Preserve the order of
[venues](../../examples/tenement/play/venues) as part of the save format.
Append future missions or migrate existing records before reordering them.

Store the number of cleared missions, initially zero. A player with four wins
can replay missions one to four and start mission five. Only a terminal victory
on that next mission advances the count. Commit the win before the final
animation ends, so closing the window during the extraction cannot lose an
accepted result. Replays and defeats leave unlocks intact. At 29 wins the
player can start over with all missions available.

Keep two versioned JSON files under `ghostnyan`. Resolve the base directories
once at launch with [dirs](https://docs.rs/dirs/7.0.0/dirs/). The
[player guide](../users-guide.md#find-the-save-files) lists the native paths.

- `progress.json` in local data contains a version 1 record with an integer
  `value` from 0 to 29.
- `options.json` in configuration contains a version 1 record with an object
  `value`. The independent flags are `dialogue.voice`, `dialogue.subtitles`,
  `reduced` and `flashes`. Read this before choosing the first screen. Defaults
  include flashes and therefore require a still warning.

Use `cap-std` directory handles for all subsequent access. Read regular files
up to 4 KiB each. A missing file means a new record. Reject unknown versions,
fields, invalid values and unreadable records without replacing them. Keep the
other record usable. Take a non-blocking lock on a sibling lock file, read the
current value again, then write, synchronize and replace a temporary sibling
with `cap-tempfile`. Merge progress by taking the higher count. The last
successful options write supplies the whole set of preferences.

## Known risks and limitations

The player can continue in memory if a directory or file is unavailable. Menus
display a warning. Returning to the title retries pending writes. An unreadable
file at launch stays protected until the next launch. Sibling replacement
depends on filesystem support. A synchronized file alone cannot guarantee
recovery after sudden power loss.

This profile records completion and presentation settings. It holds no
mid-battle positions, inventory, casualty history or cloud identity. The
mission list uses the existing retrieval rules while the wider campaign design
evolves.
