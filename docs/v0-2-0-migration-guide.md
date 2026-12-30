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
