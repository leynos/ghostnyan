# User Guide

Upgrading from the prototype? Read the
[migration guide](v0-2-0-migration-guide.md) for save paths and control changes.

## Play the campaign

See [the 0.2.0 migration notes](migration/0.2.0.md) for the new cast previews
and briefing equipment display.

Open a graphical desktop and run the following command from the checkout with
the pinned Rust toolchain. On Linux, install `pkg-config` and the ALSA
development package first, such as `libasound2-dev` on Debian. The first build
downloads dependencies, including the pinned Skyjoust test harness.

```sh
cargo run
```

**Flashing lights are on by default.** The game starts on a still, silent
warning whenever they are enabled. Choose **Disable flashes** there to turn
them off immediately and skip the warning on future launches. To change the
setting later, choose **Options → Strobe effects**.

Click a row or use **Up** and **Down**, then **Enter**. **Escape** goes back or
quits from the title or warning. Choose **Start Campaign** to open *No Hot
Water*. Read the briefing, check **Controls** if needed and choose **Deploy**.
The title's **Quit game / Esc** row is also clickable.

![Mission 1 briefing with the registry and both rescues](production/briefing.jpg)

### Meet the cast

Choose **Field Guide** on the title screen to browse all 60 people and
machines. Use **Up**, **Down**, the wheel or the pointer to choose an entry.
**Left** and **Right** turn a page. **Home** and **End** jump to the first and
last entries. The yellow card shows a close-up. The diamonds beside it show the
[field size](production/field-cast.md)
next to a person.

The figure on the diamonds starts moving when the guide opens. The gold label
names the action. Click **Stop** to compare still figures or **Watch** to
resume. **Space** toggles between the two. The choice holds across entries and
pages until the guide closes. **Mission Cast** works the same way.

With **Reduced motion** on, each entry opens on a still figure. Use **Next
pose** or **Space** to step through twelve poses. One more press restores the
card.

Try entry 19 to see Longshore Lou hoist a small freight box. All four wheel
sets stay on the twelve marked squares. In *Household Effects*, plan a route
around that whole base. The gap under the load is too low to walk through.
Entry 22 shows Regular sling a shield on a ladder. In entry 40, Bandstand turns
its dish.

Choose **Mission Cast** on a briefing to see just that operation's entries. In
*No Hot Water*, look for Desmond's cactus and Carmen's biscuit tin. **Back** or
**Escape** returns to the briefing. Browsing costs no action points and cannot
unlock a mission. The title guide shows the equipment from the character's
first appearance. The briefing shows the equipment for that operation. Use the
live attack preview for weapon rules.

After deploying, point at a hollow diamond, a figure or the dashed outline
under it. The command ribbon shows a name, a role and a line from the guide.
**On site** and **Standby** mark people or machinery working in place.
Inspecting them costs no action points. Take cover beside them. Moving patrols
have health bars instead. A shield bearer can be on ordinary patrol in another
mission, so check the equipment on the field.

In *No Hot Water*, stop on each **SAVE** square to free the tenant. Desmond's
case and Carmen's tin go with them. The registry is upstairs. In *Second
Casting*, Finch is the **TAKE** objective. If the courier falls, look for Finch
where the courier dropped the package. He is a small memory case in operations
15 and 16; his new foundry body appears from operation 17.

### Running on Windows Subsystem for Linux

On a standard WSLg desktop the game uses X11 through XWayland. This avoids a
[display service crash](https://github.com/microsoft/wslg/issues/1386) that can
close the game and other windows with a broken pipe error. No changes to the
desktop settings or saved campaign are needed.

If another compositor also calls its socket `wayland-0`, set `XDG_RUNTIME_DIR`
to its directory. The game keeps native Wayland when that socket differs from
WSLg's. Run `GHOSTNYAN_NATIVE_WAYLAND=1 cargo run` to disable the workaround
for that launch. Avoid it on the affected WSLg desktop.

For the original 28 December preview, select X11 for just one launch. Run this
command in a checkout, or replace `cargo run` with the Linux executable.

```sh
env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET cargo run
```

That command only changes the display. The original preview can still wait for
a sound device on **Deploy**. The updated player opens sound in the background
and can use the PulseAudio server provided by WSLg.

### Get the registry out

1. Press **1** to select Onyx. Click the centre of a **SAVE** diamond on
   floor 1. Check the route and action point (AP) cost. Click again or press
   **Enter** to move. Finish a move on each of the two **SAVE** diamonds with
   any operative. Two operatives can split the work. The resident carries rent
   slips. Helios has the registry that proves who lives here.
2. Select a courier with **1–4**. Click **Up** twice to inspect floor 3.
   Click a destination on that floor. The route includes the stairs or ladder.
   If the whole route costs too much, choose a nearer tile. Press **Space** to
   end the squad's turn and let the patrol respond.
3. Finish a move on **TAKE** to collect the registry. Return the named carrier
   to **EXIT** on floor 1 by the end of round ten. Clear the square first if
   another operative is there. Both residents need to be safe. Only the carrier
   needs to be on **EXIT**. A fallen carrier drops the package. Hover over
   **EXIT** to see who needs to move and what is left to do.

### Inspect a floor or climb to it

See the
[updated controls](v0-2-0-migration-guide.md#3-preview-the-new-operative-menu)
for changes to the operative menu.

Click **Up** or **Down** beside the floor number to look around for free. The
mouse **Forward** and **Back** buttons do the same as **Page Up** and **Page
Down** respectively. Grey buttons are unavailable while issuing an order or at
the limit of the view. The squad stays put. Press **Home** to get back to the
selected operative.

To take the stairs, click **STAIR F2** and confirm the walk to the sign. On the
first visit to each landing, the panel names the operative to click. Click that
operative, choose **Ascend stairs** and check the destination and the 20 AP
cost. Click **Confirm climb**. On the upper landing, choose **Descend stairs**
to return. Ladders work the same way. The sign or **U** also previews the
crossing. Click the sign again or press **Enter** to cross. If the far end is
occupied, clear it first.

![Onyx previews the 20 AP climb from the street](production/operative-menu.jpg)

### Open a door without stepping through

Stand next to the door on either side. Click the selected operative, choose
**Open door** and click **Confirm open**. The operative spends 4 AP and stays
put. Check the new line of sight before crossing. The guard can see through the
open doorway too. The door stays open until someone spends another 4 AP on
**Close door**. A straight step through an open doorway costs 4 AP.

For a quick crossing, click beyond a closed door and confirm the walk. The step
through costs 8 AP including the 4 AP opening charge. Check **INCL DOOR**
before committing. The door shuts behind the traveller. A closed door blocks a
shot even when another operative sees the target. The **POWER** square shuts
down the loader for an extra 40 AP.

After one click, move the pointer to compare another order. The white centre
and price follow the pointer. **Enter** still commits the square marked in
gold. Click the new destination once to move the pin for free.

### Move the view and pause

**Hold the middle mouse button and drag** to move the map. **Home** centres the
selected operative. Use **Q** and **E** to pan left and right, **W** and **D**
to pan up and down, and **Z** to change zoom. A dim lower floor is visible for
context. Only the active floor accepts orders. **Enter** skips playback of a
committed order. Further orders are ignored until playback ends. After a
switch, the gold selection marker reaches the new operative within 220
milliseconds, even across the map. A rapid second switch redirects it from its
current position. Reduced motion places it immediately.

Press **Escape** to pause. Choose **Resume**, **Controls** or **Options**
without spending AP. **Restart Mission** (also **R** in battle) and **Return to
Title** ask for confirmation. Cancelling keeps the current battle. Click **End
Turn** in the lower-right command ribbon or press **Space** to finish the
player phase. Both discard any unconfirmed route. The button is unavailable
while an order plays.

### Turn and aim

Click the selected operative's body or press **T**. The action halo appears
around the operative, while the full text menu stays in the command ribbon. The
halo's thin rings surround the operative and its centre cancels the menu. Click
the operative again to cancel as well. Click **Anticlockwise** or
**Clockwise**, or use **Left** or **Right**. If there is a local action, its
number selects it instead of a turn. The dial and the arrow at your feet show
the proposed facing. Each 45° step costs 1 AP. The price follows the shortest
arc, up to 4 AP. At 180° either direction works. **Confirm turn** or **Enter**
commits. **Cancel** or **Escape** cancels for free. Walking and firing also
update facing. Facing has no separate armour or sight modifier in this build.

Click a visible guard once. **Right-click** in the map to switch between a
snapshot and an aimed shot. Compare the price, hit chance and damage before
confirming. **A** cycles through aim and equipment targets. **Wheel down** or
**P** cycles through standard, surge, pistol, baton and quiet. **Wheel up**
reverses the cycle. The target stays selected while the price updates. Changing
weapon or aim never fires a shot.

Try Indigo against the shield guard at the tenement. A standard body hit deals
18 damage through 18 armour. Aiming improves the chance to hit from 70% to 85%
with a cool rig. The damage stays the same. Cycle to **WEAPON** for a 40 AP
shot against 6 armour. A 30 damage hit disables the fresh 24-point gun and
leaves the guard's health untouched.

![Turn, rescue and compare shots against a shield](production/fieldwork.jpg)

### Change options

Choose **Options** at the title or while paused. **Enter** or a click toggles a
setting. **Left** sets it off and **Right** sets it on. Changes take effect
immediately and are saved for the next launch.

| Option         | Default | Effect                                                                        |
| -------------- | ------- | ----------------------------------------------------------------------------- |
| Voice          | On      | Play squad radio lines. Footsteps and other effects have their own channel.   |
| Subtitles      | On      | Print each radio line even with voice off or no audio device.                 |
| Reduced motion | Off     | Skip route playback and camera travel. Hold rain and moving highlights still. |
| Strobe effects | On      | Show weapon flashes, bright impacts and scenery sparks.                       |
| Music          | On      | Loop the instrumental score during a mission. Pausing also pauses the music.  |

**F** changes the saved reduced motion setting during a mission. **M** mutes or
restores all sound for this battle only. Turning off strobe effects keeps
movement animations available. Older settings files keep all four previous
choices and begin with music enabled.

The map is playable as soon as it appears. The bottom ribbon shows
`M SOUND ...` while connecting, **M SOUND ON** when connected and **M SOUND
OFF** when muted or unavailable. Subtitles and the orders menu temporarily
replace the controls. The ribbon returns when you resume play after a pause.

If sound starts late, the score can join in without replaying old footsteps or
dialogue. If the device fails to open or stops polling for about one second,
the sound status changes to **OFF**. Check the desktop output and restart the
game to try again. Sound preferences remain saved.

### Continue and replay

A victory saves immediately, even while the last move plays. Choose **Next
Mission** after extraction or **Continue** from the title to open the first
unbeaten operation. After a defeat, restart or return to **Mission Select**.
The game saves cleared missions and settings. It does not save a battle in
progress.

![One replay, Wash Day available and later missions locked](production/mission-select.jpg)

**Mission Select** lists all [29 locations](location-guide.md). Use **Up**,
**Down** or the wheel to browse. **Left**, **Right** and the page buttons
change sheets. Choose **Replay** to play any win again. **New** marks the next
mission. Playing an earlier mission never removes a later win. After *Vacant
Possession*, **Replay Campaign** starts again at mission 1 with every replay
still available.

### Find the save files

To upgrade the preview, replace the executable for the same platform. Keep the
existing settings and progress files. An unfinished battle lasts only until the
game closes.

Find `progress.json` and `options.json` in the following per-user folders. On
Linux, unset or relative XDG paths fall back to `~/.local/share` for data and
`~/.config` for settings.

| Platform | Progress folder                           | Options folder               |
| -------- | ----------------------------------------- | ---------------------------- |
| Linux    | `$XDG_DATA_HOME/ghostnyan`                | `$XDG_CONFIG_HOME/ghostnyan` |
| Windows  | `%LOCALAPPDATA%\ghostnyan`                | `%APPDATA%\ghostnyan`        |
| macOS    | `~/Library/Application Support/ghostnyan` | Same as progress             |

If saving fails, the menu shows a warning. The win or changed setting takes
effect for the current session. Close any competing copy, check folder
permissions and return to the title to retry a pending write. The warning
clears when the retry succeeds. The game preserves unreadable or newer records.
For a damaged record, close the game, keep a backup and restore a known good
copy before reopening. With no record, the game uses the defaults for that file.

## Play a tactical operation

To test a compact encounter separately, run the example. The example has free
navigation, ignores the campaign settings and never changes saved progress. It
has no startup warning and includes flashes.

```sh
cargo run --locked --example tenement -- play 1 0
```

![No Hot Water, with rescue markers and the upper gallery](production/operation.jpg)

The two numbers select a [mission](location-guide.md) from 1 to 29 and a seed.
For a short first run, try `play 2 0`. Press **3** for Copper. Click the gold
**TAKE** diamond on the upper deck, review the route, then press **Enter**.
Press **Space** for the enemy phase. Click **EXIT** and confirm. In mission 1,
also finish moves on both **SAVE** diamonds with any operative. The carrier
must be at the exit by the end of round ten. A fallen carrier drops the package.

The following table describes the example. Combat controls also apply in the
campaign. Only the example allows free movement between stages and seeds.

| Input                                   | Effect                                                            |
| --------------------------------------- | ----------------------------------------------------------------- |
| 1–4 or click ally                       | Select an operative.                                              |
| Hover, click, then Enter or click again | Preview, pin and commit a move or attack. Aim at the tile centre. |
| Right-click                             | Toggle snapshot and aimed shot on the map.                        |
| T or click selected operative           | Choose a turn or local action. Enter commits, Escape cancels.     |
| U at a landing                          | Preview the crossing. Enter confirms.                             |
| A                                       | Cycle snapshot, aimed shot, weapon, drive and sensor.             |
| P or wheel down, wheel up               | Cycle weapons and outputs forwards or backwards.                  |
| G                                       | Toggle a 20 action point (AP) reserve for one reaction shot.      |
| V, H, L, S                              | Vent once per turn, use a medkit, reload or deploy smoke.         |
| Space or End Turn button                | Spend unreserved AP on cooling and let defenders act.             |
| Q, E                                    | Pan the wider maps produced by seeds 1 and 2.                     |
| Left, Right                             | Start the previous or next operation at the same seed.            |
| R, N                                    | Restart or start again at the next seed. Progress is discarded.   |
| M, Escape                               | Toggle audio or close the window.                                 |

The [floor buttons and mouse side buttons](#inspect-a-floor-or-climb-to-it)
apply to the three-storey campaign and city viewer. The compact example shows
both decks at once.

A step costs 4 AP, a diagonal 6 and a climb 20. Finishing a move on **POWER**
adds 40 AP to the preview and shuts down the loader. Each operative begins the
phase with 100 AP. A snapshot costs 20, aiming costs 30 and targeting equipment
costs 40. Compare hit probability and damage before committing. Disabling a
drive stops movement. A broken sensor reduces hostile accuracy. A destroyed gun
prevents fire.

A shot that reaches 100 heat locks the carbine. Venting helps, but the lock
clears at the next phase start with heat at 60 or below. Use the pistol or an
orthogonally adjacent baton strike while locked. The pistol shares the carbine
magazine in this prototype. The baton consumes no ammunition.

These are stand-alone retrieval encounters. Each enemy moves one step, fires
once, or reports a sighting per phase. Visibility uses range, cover and smoke,
with shots between floors restricted to linked endpoints. The conservatory has
shorter sight lines. Guards outside every operative's current sight are omitted
from the display and cannot be selected as targets. The floor remains
selectable, but an unseen guard can block a confirmed move without spending AP.
See [defender decisions](#watch-the-defenders-decide) for noise and remembered
contacts. Rescues resolve on arrival. Facing, unexplored-terrain fog of war,
persistent casualties and the full
[campaign objectives](Ghost-Nyan-Campaign-Guide.md) remain design goals.
Movement plays back along the accepted route using the existing sprite loops. A
new command skips the remaining animation.

## Set up the development tools

Contributors can install the pinned toolchain components and build tools from
the checkout, then run the local checks.

```sh
make install-build-tools
make all
```

The spelling gate enumerates files with `git ls-files`. Stage new documentation
before running `make spelling`.

## Rust toolchain

Ghost Nyan uses Rust 2024 and a pinned nightly toolchain. The campaign binary
and the example share the library in `src/lib.rs`.

This project relies on the Polonius alpha borrow checker, the default on its
dated nightly toolchain (2026-08-06 or later), so no compiler flag is involved
and an overridden `RUSTFLAGS` keeps the default unless it explicitly selects
another checker. See the [Polonius policy](polonius.md) before changing the
toolchain or borrow-centric APIs.

Development builds use the platform LLVM backend. On Linux targets,
`.cargo/config.toml` configures clang to link with `mold` so local debug builds
link quickly. Coverage generation uses `lld` instead because LLVM coverage
tools expect LLVM-compatible linker behaviour.

Rendered CI installs `rust-analyzer` with `rustup component add rust-analyzer`
after the pinned toolchain is available, so editors and analysis tools use the
same compiler as the build. It installs Whitaker through the shared
`leynos/shared-actions` `install-whitaker` action rather than a project-local
cache or installer script, so remove any local Whitaker installation left from
an earlier render.

Rendered `ci.yml` cancels superseded pull-request runs. Its workflow-level
concurrency group is keyed on the workflow and the pull-request number, falling
back to the ref, and `cancel-in-progress` applies only to `pull_request`
events. A new push to a pull request therefore cancels the run for the previous
head, while a dispatch is never cancelled while it runs. Dispatches on the same
ref still share a group, so a newer dispatch can replace an older pending one.

## Validation and Environment Policy

This project denies `unknown_lints`, `renamed_and_removed_lints`,
`unsafe_code`, and `missing_docs`. Rustdoc denies `missing_crate_level_docs`,
`broken_intra_doc_links`, `private_intra_doc_links`, `bare_urls`,
`invalid_html_tags`, `invalid_codeblock_attributes`, and `unescaped_backticks`.
Clippy denies `missing_assert_message` and uses `disallowed_methods` to reject
direct calls to process-environment readers, iterators, and mutation functions.
Warnings are validation failures; these policies are not advisory.

Code that depends on environment variables must receive `mockable::Env` (or a
narrow equivalent closure) as a dependency. The production composition root
constructs `mockable::DefaultEnv`, while tests use `mockable::MockEnv`.
In-process tests must not mutate the process environment or serialize mutation
behind `Mutex`, `OnceLock`, or `serial_test`. The only mutation exception is an
end-to-end test using `assert_cmd`: `Command::env` and `Command::env_clear`
configure the isolated child process, not the test harness.

`make lint` builds documentation with Rustdoc warnings denied before running
Clippy. It temporarily skips Whitaker due to a
[compiler incompatibility](https://github.com/leynos/whitaker/issues/789).
`make test` exports warning-denial flags to the selected test runner and
separately runs all-feature workspace doctests with Rustdoc warnings denied. A
warning from normal tests, the documentation build, or a doctest therefore
fails the command.

### Migrate an Existing Project

1. Copy the current `[lints.clippy]`, `[lints.rust]`, and `[lints.rustdoc]`
   policy into each package manifest, or opt every workspace member into
   equivalent workspace lints.
2. Add the current `disallowed-methods` entries to the workspace-root
   `clippy.toml`.
3. Update the Makefile so `make lint` passes mandatory `RUSTDOCFLAGS` to
   `cargo doc` and `make test` passes them to workspace doctests. Preserve
   mandatory flags when appending inherited flags.
4. Declare the current `mockable` dependency, refactor direct `std::env` reads
   behind an injected `mockable::Env`, and replace in-process environment
   mutation with `mockable::MockEnv`. Wire the environment adapter at the
   composition root and construct `mockable::DefaultEnv` only in production.
5. Update contributor guidance in `AGENTS.md` to document the injection
   boundary and the `assert_cmd` child-process exception.
6. Add diagnostic messages to assertions and crate/module/public-item
   documentation where the denied lints require it.
7. Run `make check-fmt`, `make lint`, `make typecheck`, and `make test`. Fix
   every warning rather than suppressing or downgrading it.

## Makefile Targets

The generated `Makefile` exposes these public targets:

- `make all` runs formatting checks, linting, tests, compile-time contract
  tests, and workflow contracts, then runs spelling last, after those
  prerequisites.
- `make check-fmt` verifies Rust formatting and Markdown table formatting.
- `make fmt` formats Rust and Markdown sources.
- `make lint` runs the strict YAML, GitHub Actions, and shell gates, then
  builds documentation and runs Clippy with warnings denied.
- `make lint-yaml` checks every tracked YAML file with strict yamllint.
- `make lint-actions` runs actionlint, including shellcheck, over rendered
  workflows.
- `make lint-shell` runs shellcheck over tracked scripts.
- `make typecheck` type-checks the workspace without building.
- `make test` runs `cargo nextest run` when cargo-nextest is installed and
  falls back to `cargo test` otherwise. It denies warnings in normal tests and
  in the separate all-feature workspace doctest run. `.config/nextest.toml`
  bounds each test and the whole run, and serializes compiler-spawning tests.
  With nextest and compile-time contract targets, the default run leaves them
  to the UI lane; the `cargo test` fallback has no filter syntax and runs them
  as ordinary tests.
- [The optional Linux window test](developers-guide.md#test-the-campaign-window-on-linux)
  runs with `make test-campaign-window` and a scratch path in
  `CAMPAIGN_EVIDENCE`.
- `make test-ui` runs compile-time contract targets named
  `tests/compile_*.rs`, or reports an intentional no-op when there are none. It
  runs `make test-ui-warmup` first, so a cold nested build is never timed. With
  nextest, `make test` and `make coverage` exclude those targets when they
  exist, and `make all` runs this lane, so the comprehensive gate still covers
  them. The hosted coverage job deselects them in the project's nextest profile
  after the UI lane, so their nested Cargo builds are never instrumented and
  their `[[test]]` declarations keep pointing at existing files.
- `make test-workflow-contracts` runs the pinned shared CV-005 checker over the
  repository, using the selection in `.github/cv005.toml`.
- `make install-build-tools` installs the pinned `mold` release, verified
  against `tools/mold/SHA256SUMS`, and the pinned nightly toolchain.
- `make check-build-tools`, `make check-rust-toolchain`, and
  `make check-coverage-tools` report missing tools and never install anything.
- `make build` builds the debug target.
- `make release` builds the release target.
- `make coverage` writes `lcov.info` using `cargo llvm-cov` and `lld`.
- `make audit` derives the Rust workspace root with `cargo metadata` and runs
  `cargo audit` once from that root. In PR CI, Dependabot runs skip
  `make audit` and the audit-only setup when `github.actor` is
  `dependabot[bot]`, so whole-lockfile advisories do not block unrelated
  dependency updates. Human PRs still retain the audit gate, and
  `.github/workflows/audit.yml` runs weekly and can also be triggered manually
  as the compensating control.
- `make markdownlint` checks Markdown files and enforces en-GB-oxendict
  spelling.
- `make spelling` runs the shared `typos-config-builder` gate. It regenerates
  `typos.toml` from the live shared dictionary and the `typos.local.toml`
  overlay, then checks Markdown prose, so `typos.toml` is never drift checked
  in CI. The gate enumerates its inputs with `git ls-files`, so the project
  must be a Git repository with its files staged; `make spelling` fails with
  that instruction when it is not. The first run writes `typos.toml`, which is
  generated but tracked output: commit it alongside the rest of the project.
- `make nixie` validates Mermaid diagrams.

Install `clang`, `lld`, `mold`, `python3`, and `cargo-audit` before running the
full generated workflow locally on Linux.

### CodeScene coverage

`.github/workflows/coverage-main.yml` is the project's only CodeScene caller.
Its upload job runs in the `codescene` environment, and the upload step is
guarded on `main` so a branch dispatch skips it. After rendering, restrict the
`codescene` environment to the `main` branch under **Settings → Environments**.
GitHub then refuses a dispatch of this workflow from any other branch before
the job starts, which keeps the environment and its stored token out of reach
of a modified branch workflow. The template cannot create that protection rule,
so the repository setting is part of onboarding to CodeScene.

A merge made with `GITHUB_TOKEN`, including a Dependabot auto-merge, fires no
push-event workflow. The automerge caller therefore dispatches
`coverage-main.yml` once its pull request is merged into `main`, and
`.github/workflows/coverage-backstop.yml` dispatches it daily for any merge
path that still skips that job. The shared publisher contract permits only push
and workflow_dispatch on the CodeScene publisher, so the schedule lives in the
backstop workflow rather than in `coverage-main.yml`.

## Dependency Updates

`.github/dependabot.yml` checks GitHub Actions and Cargo dependencies daily,
and the pinned `rust-toolchain` file weekly on Thursday at 09:00 UTC, once the
Thursday-dated nightly is published. It groups shared-action callers into one
pull request, routine GitHub Action minor and patch updates into another, and
Cargo and toolchain minor and patch updates into further pull requests; a Cargo
major update stays on its own pull request. Fresh action and Cargo releases
cool down for seven days and Cargo major updates for fourteen, so a withdrawn
or broken release is not adopted immediately. The toolchain entry has no
cooldown, because its weekly schedule already makes one redundant. No `labels`
list is configured, so Dependabot applies its default `dependencies` and
ecosystem labels.

## Delayed Pull Request Comment

`.github/workflows/delayed-pr-comment.yml` posts one comment on a pull request
after a requested delay. It runs only on manual dispatch and takes three inputs:
`pr_number`, the pull request to comment on; `delay_minutes`, a whole number
of minutes capped at 345; and `message`, the comment body.

The job calls the shared reusable workflow in `leynos/shared-actions`, pinned
to a full commit SHA, and asks for only `pull-requests: write`. That workflow
validates both numbers as digits only, caps the delay at 345 minutes, bounds
the job just under GitHub's 360-minute limit so a valid delay is never
cancelled, and posts the comment verbatim with `gh`. Every input is untrusted,
so each one reaches the shell only through the environment, never through an
expression in a script.

## Releasing

Push a `v*.*.*` tag to publish a release. To prove every matrix leg before
tagging, run the **Release Binary** workflow manually on a branch: the boolean
`dry-run` input defaults to `true`, so every leg builds and uploads its
artefacts while the release job stays skipped. A manual run publishes only on a
tag ref with `dry-run` set to `false`; a branch dispatch can never publish.

## Scheduled Mutation Testing

Generated projects include `.github/workflows/mutation-testing.yml`, a
scheduled GitHub Actions workflow that runs mutation testing with
`cargo-mutants`. It is a thin caller of the shared `leynos/shared-actions`
`mutation-cargo` reusable workflow.

Mutation testing measures test-suite quality. It introduces small changes
(mutants) into the source and confirms the tests fail in response. A surviving
mutant marks a code path the tests do not meaningfully exercise, so promote it
into a new test rather than ignoring it.

The workflow runs on a daily schedule (09:15 UTC by default) and can also be
started manually from the **Actions** tab with **Run workflow**. Scheduled runs
mutate only files changed within the detection window, so routine runs stay
fast; a manual dispatch mutates the whole crate, fanned out across shards.
Because the runs are scheduled rather than gating pull requests, they surface
coverage gaps without slowing day-to-day CI, and they do not block merges.

When adopting the workflow in a new repository, stagger the cron slot: pick an
unclaimed daily time to avoid concurrent runs across related repositories. The
`mutation` job runs with a least-privilege token (`contents: read` plus
`id-token: write` for workflow-source resolution).

Results land in the run's job summary: a final job posts per-target outcome
counts and a table of surviving mutants, and each shard uploads its
`mutants.out/` directory as a `mutation-report-*` artefact. When nothing
relevant changed, the run writes a skip message and finishes in seconds.
Surviving mutants and timeouts are informational and leave the run green, so a
red run means something actually broke — a usage error, an already-failing test
baseline, or an internal error. Watch for those through GitHub's notifications
for failed scheduled runs.

## Tenement viewer

Run the preferred example from the repository root with a graphical session and
a graphics driver supported by `pixels`.

```sh
cargo run --example tenement
cargo run --example tenement -- yard
cargo run --example tenement -- infiltration
cargo run --example tenement -- raid
cargo run --example tenement -- service
```

Space pauses or resumes animation. Escape closes the window. These scenes
demonstrate artwork and movement. They have no combat or collision simulation.

### Location demo

Run `cargo run --example tenement -- demo`. The viewer prepares the five
districts before opening the window. Click a tab or press **Left** or **Right**
to cycle through the scenes. Number keys select a scene directly. Pause with
**Space** or the playback button. Switching preserves the current tick and
pause state, so you can compare locations at the same instant.

| Key | Location and map                                        | Look for                          |
| --- | ------------------------------------------------------- | --------------------------------- |
| 1   | [Hospital](../examples/tenement/hospital.map)           | Roof beacons and surgery          |
| 2   | [Conservatory](../examples/tenement/conservatory.map)   | Lily pools and elevated walk      |
| 3   | [Steel foundry](../examples/tenement/foundry.map)       | Casting line and flying sparks    |
| 4   | [Telephone exchange](../examples/tenement/exchange.map) | Patch bays and inspection gallery |
| 5   | [Wholesale market](../examples/tenement/market.map)     | Produce stalls and cold store     |

To open just one location, use its map stem, for example
`cargo run --example tenement -- foundry`. Use `sheet` with an output path to
compare all five without a display. Set `scratch` to an existing working
directory first.

```sh
cargo run --example tenement -- sheet "$scratch/locations.png"
cargo run --example tenement -- foundry "$scratch/pour.png" 30
```

The sheet follows tab order from top to bottom. Columns show ticks 148, 30 and
68, chosen to catch both landings and the climb between them. The market has a
level patrol instead of stairs. Use the individual export for native resolution.

The maps use the same placement rules as the tenement. For a sheltered room,
start the file with `@district dry` to omit rain. Lay `tiles`, `basin` or
`iron` as floor rectangles and use `ward`, `glass` and `bay` as wall sections.
Place `pulse` with a `beacon`, `glints` over the water or `sparks` at the
`crucible` pouring point. Each effect occupies one of the 64 animation slots.
The furniture and effects are separate pieces. For example, moving the surgical
table leaves its `mint` light behind unless you move both lines.

### Modular tenement and workshop

The default [tenement](../examples/tenement/tenement.map) builds the street,
fire escape, registry, flat and boiler room from
[separate pieces](../examples/tenement/district/art). The
[yard](../examples/tenement/yard.map) uses the same kit for an open pump
workshop. Try moving the couch or shortening the mezzanine by editing a copy of
either map. Pipe the file into the viewer with a dash as the layout name.

This example builds a landing, stairs and a moving scout. Swap `recon` for
`ascend` to see the other climber. Remove the banister to expose the steps.

```sh
cargo run --example tenement -- - <<'MAP'
@district
asphalt -8 -8 0 16 16
deck 0 -4 1 3 2
brick 0 -4 1
deck 0 1 0 3 2
stairs 0 1 0
recon 0 1 0
banister 0 1 0
barrels 2 2 0
MAP
```

Start with `@district` on its own line. Each placement takes a name, integer
`x y z` and optional positive rectangle dimensions `width height`. Rectangles
extend along positive x and y. A hash starts a comment. Each number must be
between −64 and 64. The limits are 64 KiB of input, 4,096 expanded placements
and 64 actors. The viewer draws the district by depth. A patrol can move from
behind a crate to the front of it. A railing masks the parts of a character
behind its bars.

If you edited an earlier district map, position pieces using the grid.
Reordering lines only breaks ties between comparable pieces at equal depth. For
example, a rail at `0 1 0` covers part of a guard at `0 0 0` in either line
order. Move the rail to `0 0 0` to put it behind the guard. To open a view into
the basement, shorten the upper floor rectangle. The registered reference view
still uses file order.

The 1440 by 810 view centres cell zero at (736, 402). A step along x moves 56
pixels right and 28 down. A step along y moves 56 left and 28 down. A storey
rises 192 pixels. A minus prefix mirrors a piece and its travel. Leave `plank`
and `asphalt` unprefixed so their 16 variants align automatically.

- Use `deck` for a grated landing. Place `brick`, `lit`, `broken`, `steel`,
  `plaster`, `picture`, `open` or `door` at the rear vertex. Each bay runs two
  cells along x. Repeat at x + 2. A mirrored bay runs two cells along y.
  `mains` follows the same span. `wires` spans six cells.
- A `rail`, `fence` or `lip` spans one rear edge. Advance y by one to place it
  on the near edge. Use `post`, `pipe` and `ladder` at a vertex.
- Place `stairs` or `flight` at the bottom cell. The upper landing starts four
  cells towards negative y and one storey up. Use the same coordinates and
  orientation for the climber and `banister`. Mirror all three for negative x.
  Leave all four cells above the flight open. Extend the lower deck one cell
  beyond the foot before adding a rail so the tail clears it.
- Reserve three cells across and four deep for a truck. For example,
  `van 2 12 0` occupies x = 0 through 2 and y = 9 through 12. Keep fences on
  the perimeter and ladders outside the bay. Swap the dimensions for `-van`.
- Position furniture by its base. Try `dresser`, `heater`, `couch`, `pail`,
  `case`, `lockers`, `pump`, `tank`, `valve`, `van`, `container` and `cargo`.
  Combine `bulb`, `flare` and `gold` at the same cell. Add `shade`, `pool`,
  `slick`, `shine`, `ripples`, `smoke` and `litter` independently.
- A `patrol` walks two cells along x and returns. Keep its path clear. The
  `ascend` and `recon` loops climb and back down. The `scope`, `signal` and
  `lift` gestures stay in place. Stationary choices include `silver`, `onyx`,
  `indigo`, `copper`, `pearl`, `guard`, `sentry`, `parked` and `walker`.

### Registered reference view

The `infiltration` view places 12 animated figures over the reconstructed empty
building at the original 1672 by 941 resolution. Select this name explicitly to
reproduce the former default.

The [infiltration map](../examples/tenement/infiltration.map) starts with
`@block` on its first line. Each subsequent placement gives a name and the
screen coordinates of the bottom centre of its canvas, in pixels from the top
left. Draw order follows file order. Move contact shadows and beams with their
figures. The last railing and crate overlays restore foreground occlusion. A
custom map can contain up to 256 such layers. The architecture and its lighting
stay fixed in this mode.

For example, the following command places just the scout on the landing.

```sh
printf '@block\nclose-silver 688 264\nbalustrade 680 660\n' | cargo run --example tenement -- -
```

### Editable grid layouts

The raid shows the street, fire escapes and cutaway building. The service
layout reuses the kit for a machinery hall. These are visual studies with idle
loops and rain. The viewer has no tactical simulation.

### Change the smaller grid scenes

Edit a copy of [raid.map](../examples/tenement/raid.map) or
[service.map](../examples/tenement/service.map). Pass a dash to read the map
from standard input. The following example needs no new file.

```sh
cargo run --example tenement -- - <<'MAP'
boards 5 3 0 8 6
masonry 5 3 0 8 1
window 7 3 0
-steel 5 4 0
silver 7 6 0
-guard 10 5 0
crate 9 6 0 2 1
MAP
```

Each line contains a PNG stem from [art](../examples/tenement/art), then
`x y z` and optionally `width height` in cells. A leading minus on a name
mirrors the stamp. A hash starts a comment. Rectangles extend along positive x
and y. Values range from −64 to 64, with positive dimensions. The viewer
accepts up to 4,096 expanded stamps and 64 KiB of input.

The 864 by 512 grid frame places the centre of cell zero at (408, 78). One x
step moves 32 pixels right and 16 down. One y step moves 32 left and 16 down.
Each z level rises 96 pixels. Content outside the frame is clipped. The left
512 pixels carry a screen-space rain effect.

- Layer `boards`, `mesh`, `paving`, `wet` and `drain` under objects.
- Run `masonry`, `stucco`, `rail` and fitted panels along x. Mirror them
  along y. Use `stairs` at the lower landing or `ladder` for a vertical link.
  Both are decorative.
- Place `silver`, `onyx`, `indigo`, `copper`, `pearl`, `guard`, `sentry`,
  `walker`, `parked` and `folded` by their feet. Props and light stamps can be
  placed independently.
- Higher levels cover lower levels. Within a level the floor draws first,
  then objects from back to front. Place overlays after their base when tied.
  Shorten upper floors to expose rooms below.

For a headless PNG export, append a new output path and optional zero-based
frame number. The command overwrites the named file.

```sh
cargo run --example tenement -- raid "$scratch/raid.png" 2
```

Set `scratch` to an existing task directory before exporting. The viewer uses
the same compositor for export and display. Art is embedded at build time. No
PixelLab account is needed to run the example.

The `close-` variants in the infiltration map preserve the original screen
positions within each 192-pixel frame. Choose the shorter names in the grid
layouts for a complete silhouette and consistent foot pivot.

## Ghost Nyan video preview

Run the following from the checkout on Linux x86-64 with Bash, the project Rust
toolchain and uv. Supply a render directory. Contributors can use a task
directory created with `git scratch create`.

```sh
bash tools/preview/render.sh ../ghostnyan.scratch/active/trailer
```

Open `ghost-nyan.mp4` in that directory. The 56-second film has stereo audio
and optional English subtitles. The first build downloads dependencies
including Python 3.14, Pillow and an FFmpeg binary. The film uses bundled takes
and needs no account or generation credits. A successful run replaces the
previous movie in that directory.

The maps run in the example renderer. The scout's attack and the tactical
displays illustrate proposed gameplay. The film starts each operation with a
portrait and a mission title. Skip to 4 seconds for the tenement, 12 for the
exchange, 20 for the hospital, 28 for the foundry, 36 for the conservatory or
44 for the market.

### Watch the defenders decide

Run `cargo run --locked --example tenement -- self-play 2 0` to send Copper
after the objective while the squad reserves reaction fire. The two numbers
select the location and seed. The command runs without a display, replays both
sides and prints the outcome. Use `replay-check` for a short scripted
extraction. In live play a wounded defender can withdraw from a visible
operative. Destroying its drive blocks that option.

Smoke and distance can hide a defender. A route through an unseen obstacle can
fail on confirmation without spending AP. Loud shots can draw guards to the
surrounding three-by-three area. A defender can spend its action reporting a
sighting. Cutting the circuit stops further reports. Previous contacts remain
useful for two more rounds.

An armed defender with a direct sighting chooses a shot over a radio report:
the farthest visible shot scores 91, while a report scores 90. A defender with
a disabled gun can choose to report instead. When offers have equal scores, the
current order is shot, movement, report, then wait; lower target numbers or
tile coordinates break ties within each action type.

An online shield approaches a living rifle guard at 20 HP or less when the
shield is mobile and more than one tile away. If both want the same tile, the
shield takes priority. Disabling its drive can free the approach for the guard
to retreat. This is movement priority. It does not absorb shots aimed at the
guard. A guard remembers the last step it saw, including when a runner crosses
its field of view without stopping.

### Inspect a self-play decision

Run these commands from the checkout. Replace `decision.png` with a path in
your scratch directory.

```sh
cargo run --locked --example tenement -- self-play 2 0
cargo run --locked --example tenement -- review 2 0 8 decision.png
cargo run --locked --example tenement -- audit 9
```

The first command plays the housing estate. The second recreates the game
screen after eight recorded commands, including the second defender’s response.
Decision zero shows deployment. The viewer rejects a decision beyond the end of
the recording. Both commands work without a display. To inspect a particular
audit row, append its hold and budget after the image path. For example,
`review 2 0 8 delayed.png 6 0` shows the eighth decision with a six-round hold
and zero movement search budget. Append the audited squad policy and decision
cap when they differ from the defaults. For example,
`review 2 0 0 courier.png 0 1 courier-v1 0` renders a capped courier trace at
deployment. The defaults are zero, nine, `cover-v1` and 4096. The viewer prints
expansion, omission and regret totals for the whole match, even when the
changed decision is outside the camera view.

For a paired comparison, run `audit-policy cover-v1 4096 9` and
`audit-policy courier-v1 4096 9` with the same example executable. The first
squad sets aside spare points for reactions. The second pursues the same
objectives without reserving fire. The numbers set the command cap and search
budget. Ending a turn needs space for the end command and all three defender
orders. A capped run stays in the results with its own terminal reason. The
review command prints the policy, decision cap and recorded terminal reason for
non-default policy or cap inputs. For a defender order it also prints the
selected search result and work counters. A decision's `routes` counts defender
route attempts during that search. The match total in `Work.routes` also
includes defender routes requested while refreshing the available orders after
a state change. Both exclude squad travel and mouse hover previews. The audit
CSV appends a `match_routes` column that includes squad travel, previews made
by the squad policy, defender routing and failed requests. For example, a squad
that reaches the exit before any defender moves can have positive
`match_routes` and zero `routes`. Read columns by name if importing an earlier
CSV.

The audit prints comma-separated rows for 29 locations and seeds zero to two.
Each case runs once immediately and once after holding for six rounds. Try a
budget of one per planner search, or zero to omit movement continuations from
each search. Compare the same location and seed across runs. A proven prune
cannot change the winning value. A budget cut can. Regret adds up the missed
utility across the searches in that match. A zero value still allows a
different tied choice when the budget runs out.

### Take over a self-play game

Try the third round of the expanded tenement. Run the first command once, then
choose a fresh start or the point where Indigo has just two health left.

```sh
cargo build --release --locked --example tenement
game=target/release/examples/tenement
"$game" trial-play 1 0 heavy-v1
"$game" trial-resume 1 0 heavy-v1 rush,blackout 4
```

The first two numbers choose the stage and seed. The patrol sets enemy shot
power. Use `live-v1` for 24, `line-v1` for 32 or `heavy-v1` for 45. The display
marks experimental power and keeps it when restarting or changing locations.
Launch `city` to return to the ordinary patrol.

The second example runs Rush, then Blackout, and centres the camera on squad
key 4. The player can now give orders to disable the shield's rifle and use
Indigo's medical kit. To inspect the position without a display, append a
scratch image path and a tick such as `"$out/choice.png" 5`. See the
[self-play guide](self-play.md) for the recorded alternatives and the film.

### Inspect trial evidence without a window

The release example accepts the following read-only commands. A stage is 1
through 29; a seed selects a repeatable deployment. The patrol is `live-v1`,
`line-v1` or `heavy-v1`. A plan is `rush`, `cover` or `blackout`; a history
joins plans with commas. Write output to a scratch task before comparing runs.

| Command                                      | Result                                                                              |
| -------------------------------------------- | ----------------------------------------------------------------------------------- |
| `trial-set STAGE SEED`                       | Nine paired policy and patrol outcomes as JSON lines.                               |
| `trial-log STAGE SEED PACK PLAN`             | Orders and the final digest for one run.                                            |
| `trial-opener STAGE SEED PACK PLAN`          | One opening followed by Cover.                                                      |
| `trial-prefix STAGE SEED PACK HISTORY`       | The result after the listed phases.                                                 |
| `trial-tree STAGE SEED PACK PHASES`          | A bounded Stateright visit log, up to five phases.                                  |
| `trial-contact STAGE SEED PACK HISTORY SLOT` | A selected operative's visible exchange; slots 1–4 are friendly.                    |
| `trial-series SPLIT`                         | Complete `pilot`, `holdout` or `openings` batch.                                    |
| `city-explain STAGE SEED`                    | A privileged defender decision trace; scripted orders enter through standard input. |

*Table 1. Headless evidence commands in the tenement example.*

The [self-play guide](self-play.md) gives executable examples, the paired seed
sets and the limits of what those comparisons establish. The complete series
takes several minutes; `trial-set` provides a quick single-board check. Existing
`city` and `city-check` commands continue to run missions as before; use the
new `trial-*` commands when you need a comparable replay or score.

### Read the movement and attack overlays

Gold light follows an affordable route. The white centre square marks the
destination priced in the command ribbon. The thin rim glides into place even
when the pointer sweeps across the whole street. Click as soon as the centre
moves. The first click pins the order. Red brackets frame a visible target and
tighten on confirmation preview. A white impact mark means damage. Press **F**
to alternate full and reduced motion. Reduced motion skips travel, operative
pose changes, edge jitter and moving highlights while preserving the preview
and impact fade. Selecting a teammate leaves the hit marker on the original
target until it fades. Press **M** independently to mute audio.

Both sides now turn, walk, climb and respond to contact. An order takes effect
once when confirmed. Wait for the action to finish or press **Enter** during
the animation to skip to its outcome. Additional clicks and orders during
playback do nothing. Selection and route marks sit under the boots. Cover dims
the outlines and leaves a faint blue silhouette on an observed actor. Health
bars and hit cues stay in front. Hidden enemies have no marker.

Try [recording a mission](production/motion.md#film-an-actual-order) to watch
the route through all three floors without opening a window. For a shorter view,
[render Still Here](production/motion.md#edit-still-here) to follow one rescue
in 56 seconds, with close-ups, radio dialogue and English subtitles.

Run `cargo run --locked --example tenement -- trace` for a privileged self-play
log of No Hot Water, seed two. The last loader turn shows a remembered contact
from round two.

### Generate the operations atlas

With the example prerequisites and uv installed, create a scratch task called
`atlas` and run the following from the main checkout.

```sh
git scratch create active atlas --purpose "Inspect campaign maps"
cargo build --locked --example tenement
uv run --script tools/atlas.py ../ghostnyan.scratch/active/atlas --seed 0
```

Each of the 29 stages has a full isometric WebP image and a PNG plan showing
the street and gallery separately. Hatched cells block movement. The two S
symbols connect the stairs and the two L symbols connect the ladder. The plus
signs mark squad deployment. Exclamation marks reveal defenders, including
hidden ones. Use a separate output folder for another seed to preserve earlier
images. The index in `stages.json` includes objectives, counts and marker
positions in isometric image pixels.

### Explore the full districts

Run `cargo run --release --example tenement -- city 1 0` for No Hot Water.
Replace 1 with a stage number through 29. For a headless view, append an output
PNG path. The original `play` command still opens the compact encounters used
in the first films. The new layouts retain the ten-round prototype rules and
the same squad and defenders. The team and opposing patrol start in different
formations to suit the local cover and approaches. They have not been tuned for
campaign difficulty.

Existing launch commands require no migration. Select `city` when you want the
larger three-storey maps; keep `play` for compact encounters and the earlier
film fixtures.

Drag with the middle button, or use Q and E to pan left and right and W and D
to pan up and down. Page Up and Page Down expose the next storey or cut away
the one above. Home centres the selected operative. Press Z to move between the
wide opening view and a close view at native resolution. Neither changes the
cost of an order.

Lower floors stay visible in dim light. A strip of the floor above a stair or
ladder shows where it leads. The Korean bell pavilion, the courtroom and the
stage stand on solid terraces. Their tops remain visible from below. Cutting
away a gallery reveals the route underneath. Only the current floor accepts
clicks. Switch floors and click a destination twice to confirm a route through
a stair or ladder. The route price includes each ascent or descent. Only the
current floor's route segment is highlighted. The camera follows the climb and
changes the cutaway near the top step. Retrieve the objective on the roof, then
return to the ground exit. Left and right arrows change venues.

Try operation 5 for the parcel conveyors, 9 for the bell pavilion and 24 for
the sidings and substation. The [location guide](location-guide.md) lists all
29. The [landmark workshop](production/landmarks.md) explains how to change
the layout and inspect it with a single command.

Add `--city` to the atlas command above with seed zero and a separate output
directory. Each stage has three isometric images and three overhead plans,
numbered from zero at street level. The operations atlas opens at street level.
Select Ground, Gallery or Roof to inspect the matching floor in either
projection. Compact restores the original two-level reference.

On the [operations atlas](https://ghost-nyan-atlas.leynos.chatgpt.site/),
choose an expanded isometric view. **Grid** overlays the selected floor.
**Scale** adds a standing operative and a computer desk. Click or tap the image
to move them or use the arrow keys while the map has focus. The pair snaps to
the projected grid, even over a gap. The label beside the coordinates shows
whether the selected cell is floor, a stair or ladder landing, blocked or
empty. It describes the board before anyone moves.

Open the
[bell pavilion](https://ghost-nyan-atlas.leynos.chatgpt.site/#map-09-iso-1?at=6,-2&grid=1&zoom=3&marks=0).
The bell occupies the first tile. Press Down once on the focused map to put
the reference figure on the walkable floor beside it. Switch floors with
**Scale** active to compare the same spot at the same zoom. **Copy tile link**
saves the floor, coordinates, zoom, grid and marker settings in a link. **Save
comparison** downloads a PNG with an overview, the selected tile and a close-up
with both scale references. The file always includes the grid. Use **Map** for
the plain artwork.
