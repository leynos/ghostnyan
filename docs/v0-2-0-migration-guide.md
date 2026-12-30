# Migration guide: v0.1.0 to v0.2.0

## Who should read this

This guide is for players who launched the v0.1.0 developer prototype directly
and want to use the campaign entrypoint. It describes the source tree prepared
for v0.2.0; it does not announce a published v0.2.0 release.

## Impact at a glance

| Priority          | Area          | What to do                                      |
| ----------------- | ------------- | ----------------------------------------------- |
| Required          | Launch        | Start the player campaign with `cargo run`.     |
| Review if enabled | Flash effects | Read the startup warning and choose a setting.  |
| Optional          | Local saves   | Back up the new profile files before resetting. |

_Table 1: Player actions when moving from the prototype to the campaign._

## 1. Start the player campaign

The developer viewer remains available for map experiments. It does not open
the player's campaign profile. To play and keep cleared missions, change the
launch command.

### Before

```sh
cargo run --example tenement -- play 1 0
```

### After

```sh
cargo run
```

On a new profile, select **Start Campaign** and read the _No Hot Water_
briefing before deploying. See the
[player guide](users-guide.md#play-the-campaign) for controls and mission
progression.

## 2. Review the flash setting

Flash effects start enabled. The first screen is a still warning with an
immediate **Disable flashes** choice. The setting persists, and the warning
reappears on later launches only while flashes remain enabled. Voice, subtitles
and reduced motion have independent switches under **Options**.

## What does not need to change

The developer `tenement` example, map editing commands, seed-based trials and
replay checks still work. A developer-viewer run did not create campaign
progress, so there is no old progress file to import. The new campaign stores
only completed missions and preferences; it does not save an active battle.

## Migration checklist

- [ ] Start with `cargo run` on a graphical desktop.
- [ ] Choose the flash setting on the opening warning.
- [ ] Review voice, subtitles and reduced motion under **Options**.
- [ ] Back up `progress.json` and `options.json` before deleting a new profile.

## Common errors and fixes

- **Error:** `unknown location mystery, use demo for the five-location tour`
  after passing `mystery` to the developer example.
  - **Fix:** Use `cargo run` for the campaign. The example accepts known
    locations and developer commands, such as `play 1 0`.

## Using the updated controls

Players with an existing campaign save or familiar controls should read this
before starting the next build. Map authors should also review the shared-side
rules for doors and intact rooms.

### Changes on the map

Listen for separate cues for walking on level ground, climbing stairs and using
ladder rungs. A door sounds as it opens. These are effects, so turning off
squad voice leaves them audible.

| Priority                 | Area     | What to do                                                                      |
| ------------------------ | -------- | ------------------------------------------------------------------------------- |
| Recommended              | Landings | Use the labelled stair or ladder sign, then confirm its 20 AP crossing.         |
| Recommended              | Combat   | Check the facing arrow and choose snapshot or aimed fire before confirming.     |
| Recommended              | Audio    | Review the new Music option after loading an older settings file.               |
| Required for map authors | Rooms    | Place doors on shared sides and close every undeclared gap around intact rooms. |

_Table 2. Changes when moving from v0.1.0 to v0.2.0._

### 1. Cross landings and doors

The **STAIR** and **LADDER** signs show the destination floor. Move to the
sign, then press **U** or click the sign to preview the crossing. Press
**Enter** or click again to spend 20 AP. A closed door now opens automatically
on a straight crossing for 4 AP in addition to the 4 AP step, then closes
behind the operative. Its cost appears in the route preview.

Map recipes now represent walls and doors as shared sides between cells. An
intact room requires every perimeter side and a door; a deliberate breach is a
passable gap with floor on both sides. See the
[shared-sides decision](adrs/adr-0007-shared-sides.md) and the
[map authoring guide](developers-guide.md#playable-operations).

### 2. Choose facing and shot mode

Click the selected operative or press **T** to open the turn dial. Left and
Right choose anticlockwise and clockwise travel; **Enter** confirms and
**Escape** cancels. A 45-degree step costs 1 AP. Right-click on the map to
switch between snapshot and aimed fire. Aimed fire costs more AP and changes
the hit chance; the preview shows the complete price before the shot.

Middle-button drag pans the map without placing an order. **Home**, the camera
keys and **Page Up** or **Page Down** continue to work.

### 3. Preview the new operative menu

Click the selected operative to inspect local actions. The menu offers
clockwise and anticlockwise turns, plus **Ascend** or **Descend** on a landing
and **Open door** or **Close door** beside a door. Choosing an action only
previews its price. **Confirm** or **Enter** commits it. **Cancel** or
**Escape** closes the menu without spending action points. A first-arrival hint
points to the menu at each end of a stair or ladder. Each manual **Open door**
or **Close door** order costs 4 AP and leaves the operative in place.

The mouse wheel cycles weapon output. Down advances, up reverses. Mouse
**Back** and **Forward** browse floors, as do the visible **Down** and **Up**
buttons beside the floor number. Unavailable directions are greyed out.
Inspecting a floor is free and cannot issue a move.

### 4. Review audio settings

Music defaults to on when a version-one settings file has no music field. The
new **Music** option controls the quiet mission loop. Pausing the mission
pauses the score; **M** still mutes all battle audio for the current run.
Voice, subtitles, reduced motion and strobe preferences survive the upgrade.

### Unchanged commands

Existing campaign progress remains available. Mission objectives, the 100-AP
budget and the saved options named above retain their meanings.

### Control checklist

- [ ] Inspect the new Music option after loading an earlier settings file.
- [ ] Preview a door or stair crossing before confirming its AP cost.
- [ ] Check the facing arrow and shot mode before the first attack.
- [ ] For custom maps, validate room perimeters and passable breaches.

### Troubleshooting controls

- **Error:** A stair or ladder sign appears, but pressing **U** does nothing.
  **Fix:** Move onto the sign's landing first, then preview the crossing.
- **Error:** A room recipe reports `open perimeter`.
  **Fix:** Add the missing wall side, or declare an intentional breach in an
  open structure rather than an intact room.

## Field Guide playback

The register also renames card 07 from **Floodlight Kaur** to **Floodlight
Singh**, and card 10 from **Evelyn Quill, acting registrar** to **Albion Quill,
acting registrar**. Their card numbers remain the same.

Open **Field Guide** from the title or **Mission Cast** from a briefing. At
full motion, each new character begins playing automatically. Press **Space**
or **Stop** once to pause. Browsing then remains paused until **Space** or
**Watch** starts the selected character.

With **Reduced Motion** enabled, the printed pose remains still. Press
**Space** or **Next pose** to step through the selected character's poses.
Selecting another character clears the prior manual pose.

### Unchanged battle settings

Field Guide browsing does not deploy a mission, spend action points, alter
campaign progress or change battle animation settings.

### Playback checklist

- [ ] Set **Reduced Motion** in Options if automatic playback is unwanted.
- [ ] Use **Space** or the playback button to keep the preferred play state
  while browsing.

### Troubleshooting playback

No error message is expected. If a new character starts moving, press **Space**
or **Stop**. If a stepped still disappears on a row change, press **Next pose**
on the newly selected row.
