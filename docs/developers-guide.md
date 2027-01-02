# Developer Guide

This guide explains the contributor workflow for the generated project.

## Local Workflow

Use `make all` as the public entrypoint for formatting, linting, tests, and
workflow contracts. `make lint` runs the strict YAML gate, actionlint with
shellcheck over rendered workflows, shellcheck over tracked scripts, rustdoc
and Clippy. The Makefile skips Whitaker while its compiler rejects Polonius
lookups. [Ghost Nyan issue 9](https://github.com/leynos/ghostnyan/issues/9)
tracks restoration after
[Whitaker issue 789](https://github.com/leynos/whitaker/issues/789).
`make lint-yaml` checks every tracked YAML file with strict yamllint,
`make lint-actions` lints rendered GitHub Actions workflows, and
`make lint-shell` checks the scripts under `scripts/`. `make test` prefers
`cargo nextest run` and falls back to `cargo test` when cargo-nextest is not
available. `.config/nextest.toml` bounds every run with a slow-test and global
timeout and serializes compiler-spawning tests in a `nested-cargo` group.

Cargo optimizes the game package at level 1 in the test profile. The four-phase
Stateright test replays each prefix from deployment, including visibility
updates at every step. This exceeded the 180-second test budget without
optimization. Debug assertions, overflow checks, dependency profiles, and the
normal development build remain unchanged.

`make test-ui` runs compile-time contract targets named `tests/compile_*.rs`
and reports an intentional no-op when the project has none; `make all` includes
the lane. It depends on `make test-ui-warmup`, which runs the same targets once
without a time limit. Their nested builds fill a target directory of their own
only when a test runs, so this keeps a cold build out of the timed run. The
default run excludes those targets when they exist, because each one builds a
nested Cargo project that only the UI lane should run; nextest rejects a filter
that names no binary, so the exclusion is added only when a target is
discovered. Without nextest, `cargo test` cannot express the filter, so
`make test` and `make coverage` run the compile-time targets as ordinary tests.
With nextest, `make coverage` passes the same filter to
`cargo llvm-cov nextest`. The shared CI coverage action accepts no test filter,
so its caller runs the UI lane first and then has
`scripts/exclude-ui-targets.sh` add the same filter to the project's nextest
profile before the instrumented run; those nested Cargo builds contribute no
coverage and would bypass the serialized group. The targets stay in the crate,
so an explicit `[[test]]` declaration keeps pointing at an existing file.
`make check-fmt` verifies Rust formatting with `cargo fmt --all -- --check` and
Markdown formatting with the following command.

```sh
mdtablefix --check --git --include-untracked --wrap --renumber --breaks --ellipsis --fences
```

`make fmt` applies the same selection in place and formats Rust sources with
nightly `rustfmt`. The Markdown selection is Git-aware, so ignored files stay
untouched and untracked non-ignored files are formatted. `make typecheck`
type-checks without building via `cargo check`. `make audit` derives the Rust
workspace root with `cargo metadata`, logs workspace member manifests, and runs
`cargo audit` once from the workspace root. PR CI skips `make audit` and the
audit-only setup when `github.actor` is `dependabot[bot]`; that keeps
whole-lockfile advisories from blocking unrelated Dependabot PRs while human
PRs retain the audit gate. The compensating control is
`.github/workflows/audit.yml`, which runs weekly and can also be triggered
manually. `make coverage` uses `cargo llvm-cov` with `lld`.

A scheduled `.github/workflows/mutation-testing.yml` workflow also runs
`cargo-mutants` via the shared reusable workflow, daily and on manual dispatch.
It is informational and does not gate pull requests. Dependabot keeps its
pinned reusable-workflow SHA current. See the user guide's "Scheduled Mutation
Testing" section for behaviour, and promote surviving mutants into new tests.

## Comments, issue tracking, and lint exceptions

Use actionable markers such as `TODO(#<local-issue>)` and
`FIXME(#<local-issue>)` only for outstanding work. Reuse an open issue in the
generated project's own tracker. If the blocker is external, the local issue
must link upstream, explain its impact and affected versions, and record the
conditions for retiring the workaround.

Review outstanding markers when changing the affected code or upgrading
dependencies. An upstream fix being merged, released, and usable within the
supported dependency and toolchain ranges are distinct events. Retain the local
issue while the workaround is still necessary, even if upstream has closed its
issue. Remove obsolete markers once the corresponding work has landed; if the
local issue is closed or superseded but the work remains, reconcile the tracker.

For Rust lints, first address the cause. Prefer an item-scoped
`#[expect(lint, reason = "...")]` with a specific justification. An
intentional, enduring exception needs a reason, not a `TODO` or `FIXME`. A
temporary exception must also reference an open local issue in its reason. Use
`#[allow(lint, reason = "...")]` only when a verified macro or toolchain
limitation prevents an expectation; keep it narrowly scoped. Do not relax
correctness or safety checks merely to pass a gate.

Retain required module and public API documentation, safety justifications, and
irreducible design rationale. Deleting a compensatory comment does not resolve
the implementation deficiency it describes.

## Tooling

### Polonius borrow checker

This project relies on the Polonius alpha analysis, which is the default on the
dated nightly pinned in `rust-toolchain.toml` (2026-08-06 or later), so no
compiler flag is involved. An overridden `RUSTFLAGS` keeps the default unless
it explicitly selects another checker, such as `-Zpolonius=off`. See
[the Polonius policy](polonius.md) for the borrow-centric API and audit-tag
conventions.

Generated CI and coverage workflows pass `-D warnings` through the shared
`setup-rust` action's `rustflags` input in every configuration, and coverage
overrides repeat it alongside their `lld` linker flag. The application release
workflow selects the same dated nightly as development, so tagged source that
needs the borrow-checker analysis releases unchanged; the nightly development
flags are still cleared. Library renders do not include `release.yml`. The
pinned revision must expose the `rustflags` input; contract tests assert these
inputs and combined flags.

Development builds use the platform LLVM backend. On Linux targets,
`.cargo/config.toml` configures clang to link with `mold` so debug builds link
quickly. Coverage generation uses `lld` because LLVM coverage tooling expects
LLVM-compatible linker behaviour.

### Build tools and effective flags

`make check-rust-toolchain` verifies the pinned toolchain and its required
components without installing anything. `make install-build-tools` installs the
pinned `mold` release, verified against `tools/mold/SHA256SUMS`, and the pinned
nightly toolchain. `make check-build-tools` and `make check-coverage-tools` are
read-only: they report missing tools and never install. Both install targets
require `rustup`; `make install-build-tools` also needs `curl`, `tar`, and
`sha256sum` on Linux, where it downloads and verifies the pinned `mold` archive.

The development flags live in two places. `.cargo/config.toml` supplies
`-Zthreads=8` to bare Cargo commands, and the Makefile composes the same values
into `DEV_RUST_FLAGS` for its recipes. Cargo selects one `rustflags` source
rather than merging them, so the Linux `cfg` table repeats every flag as well
as the `mold` link argument, and an assigned `RUSTFLAGS` environment variable
replaces all of them. Coverage and release therefore use their own composed
routes and omit the threading default. The release route clears `RUSTFLAGS`: a
project that enables the borrow-checker analysis releases on its dated nightly,
and every other project uses stable Cargo, which cannot parse nightly-only
flags.

Rendered CI installs `rust-analyzer` with `rustup component add rust-analyzer`
after the toolchain is available, so editors and agents use the same pinned
compiler as the build.

### Workflow contracts

`make test-workflow-contracts` runs the pinned shared CV-005 checker over the
repository. The selection and output policy live in `.github/cv005.toml`, which
Copier renders from the repository answer. The checker runs through
`uv tool run` from the shared-actions revision pinned in the Makefile, so do
not copy the rules into this repository. `make all` includes the target; run it
directly after changing a workflow.

Rendered `ci.yml` declares a workflow-level concurrency group keyed on the
workflow and the pull-request number, falling back to the run ID, with
`cancel-in-progress` bound to the pull-request event. Keep the group and the
cancellation condition intact when editing the workflow: superseded
pull-request runs are cancelled, while a dispatch is never cancelled while it
runs. Each dispatch has a group of its own, so a newer dispatch never replaces
an older pending one. `actionlint` and the workflow contracts cover the shape;
no test pins the block's text.

Install `clang`, `lld`, `mold`, `python3`, and `cargo-audit` before running the
full generated workflow locally on Linux.

## Release workflow

Application projects render `.github/workflows/release.yml`. A tag push matching
`v*.*.*` publishes that tag. A manual dispatch builds every matrix leg and
uploads its artefacts but creates no release by default: set the boolean
`dry-run` input to `false` on a tag ref to publish, so a branch dispatch can
never publish even when it asks to. The release job carries that guard
explicitly rather than relying on the trigger alone.

The matrix keeps `fail-fast` disabled so one broken leg does not hide whether
the others build. Linux, Windows, and FreeBSD targets build inside `cross`;
both macOS targets build natively with `cargo` on `macos-15-intel` and
`macos-latest`, because `cross` has no Apple image. Every leg clears the
nightly development flags, and every cross-built Linux leg overrides the
development `clang` configuration: the container has gcc and no clang. The
x86_64 leg links with `cc`, while `aarch64-*` legs use the image's
target-prefixed `aarch64-linux-gnu-gcc` driver, so the override is written per
matrix target because its variable name carries the target. The toolchain
follows the project's borrow-checker mode: a project that enables the analysis
releases on the dated nightly that `rust-toolchain.toml` pins, while every
other project releases on stable with an empty `RUSTFLAGS`. Each artefact gets a
`shasum -a 256` checksum file beside the binary.

## Spelling policy

Markdown uses en-GB-oxendict spelling enforced by the shared
`typos-config-builder` gate. Run `make spelling`.

`typos.toml` is generated output. The gate regenerates it on every run from the
live shared estate dictionary and the `typos.local.toml` overlay, so a word
added to the shared dictionary needs no change here. Because the dictionary is
live, `typos.toml` must never be drift checked in continuous integration. Add
narrow repository-specific identifier, API, proper-name, or fixture exceptions
to `typos.local.toml`; hand-editing `typos.toml` is not supported and any edits
are overwritten on the next run.

### Security audit ignores

Security audit jobs may set `CARGO_AUDIT_IGNORES` for narrowly scoped RustSec
advisories that affect unused or tooling-only dependency paths. Keep each
ignore tied to a documented runtime impact analysis, and remove it when the
affected dependency leaves the graph or the project starts using the advised
runtime path.

## Workflow pins and Dependabot

Dependabot owns the upgrade of GitHub Actions and reusable workflows, including
calls into `leynos/shared-actions`. The generated policy groups shared-action
callers into one pull request and routine GitHub Action minor and patch updates
into another; Cargo minor and patch updates share a pull request, and the pinned
`rust-toolchain` file is tracked as its own ecosystem, checked weekly on
Thursday at 09:00 UTC with no cooldown. Fresh action and Cargo releases cool
down for seven days, and Cargo major updates for fourteen, so a withdrawn or
broken release is not adopted immediately.

Generated projects also render two pull-request automation callers.
`.github/workflows/dependabot-automerge.yml` delegates to the shared
`dependabot-automerge` reusable workflow, passes only the permissions that
workflow needs, and runs for `dependabot[bot]` or an explicit dispatch.
`.github/workflows/delayed-pr-comment.yml` calls the shared reusable delayed
comment workflow, which validates the numeric dispatch inputs and passes every
input to the shell only through the environment. Both call pinned full commit
SHAs.

Contract tests that assert a caller's exact commit SHA create a lockstep
dependency: every time Dependabot opens a bump PR, the test fails until a human
edits the pinned constant to match. That defeats the purpose of automated
dependency updates and turns a routine bump into a manual chore.

Generated projects keep their `setup-rust` pins in CI, coverage-main, and audit
together at one shared full commit SHA. Application projects also include the
release workflow in that set; library projects do not render the release
workflow. Tests check that the references are consistently full-SHA-pinned
without asserting a literal SHA, leaving routine pin bumps to Dependabot.

The narrow `RUSTFLAGS_PASSTHROUGH_REVISION` exception applies only while no
independent capability probe can establish that the shared `setup-rust` action
accepts the required `rustflags` input. In that case, assert the first revision
that provides the capability and document this boundary beside the test. Remove
the literal revision assertion once an independent capability probe is
available.

Contract tests may still verify the *shape* of a reusable-workflow caller. They
must not verify the specific SHA value.

- Do assert the workflow references the correct reusable workflow path.
- Do assert the ref is pinned to a full 40-character commit SHA, not a
  mutable branch such as `main` or `rolling`.
- Do assert the expected `on:` triggers, least-privilege `permissions:`, and
  the inputs the caller relies on.
- Do not hard-code the current SHA value as an expected string. Match it with
  a pattern instead.
- Do not fail a test purely because Dependabot bumped the pinned SHA.

```python
import re

SHA_RE = re.compile(r"^[0-9a-f]{40}$")

def test_uses_pinned_full_sha(caller_step):
    ref = caller_step["uses"].split("@")[-1]
    assert SHA_RE.match(ref), f"expected a 40-hex commit SHA, got {ref!r}"
```

If a workflow's behaviour genuinely depends on a feature only present from a
particular commit onwards, express that as a comment or a changelog note, not
as a test assertion on the SHA string. The sole exception is the
`RUSTFLAGS_PASSTHROUGH_REVISION` boundary above: until an independent probe can
confirm that `setup-rust` supports `rustflags`, document and assert the first
capable revision. Remove that literal revision assertion once the probe exists.

## Maintain the local skills

The [skill index](contents.md#repository-local-agent-skills) lists the seven
workflows in `.agents/skills/`. Open a new session in this checkout to discover
them. For example, ask `$bevy-dbsp-bdd` to follow the shield scenario through
both evaluators. Use `$dbsp-game-logic` for the offer and equipment join and
`$stateright-game-self-play` for the consequences of dropping a branch.

Keep a skill's scope in its front matter. Its directory name and `name` must
match. Give the launcher a concrete example using that name in
`agents/openai.yaml`. Link each longer recipe from the entry point and keep the
underlying decisions in the relevant design or production guide.

When a command changes, follow it from the repository root in a fresh scratch
task. Check the discovered test names, rendered frame or decoded audio. A valid
document can still lead to a test filter that selects nothing. Compare an exact
search with its oracle and include a control that loses a decision. For art and
sound, rehearse with local takes and recorded receipts. Keep account
identifiers, job history, raw responses and credentials out of the skills.
Describe optional upstream tools separately from tested local paths.

## Campaign and workshop

The [campaign decision](adrs/adr-0005-local-campaign-progress.md) defines the
boundary between two callers of the same library. `src/main.rs` calls
`ghostnyan::launch`. Only this path resolves native config and local data
directories. `examples/tenement/main.rs` calls `ghostnyan::viewer` and passes
control to `examples/tenement/commands.rs`. Keep scripted captures,
unrestricted map selection and self-play there. They must leave the player's
profile alone.

The library includes the existing tenement modules at their original paths.
This keeps authored layouts, relative asset references and production scripts
together. The game, presentation and simulation dependencies are ordinary
dependencies. Only the test harnesses need development dependencies. In a
development build Cargo optimizes `ghostnyan` and `png` at level 2 and `image`
and its PNG decoder `fdeflate` at level 3. These settings keep the CPU-painted
window responsive under `cargo run`. The existing debug information,
incremental compilation, linker and gate flags still apply.

- `src/window/mod.rs` owns the `winit` event loop and `pixels` surface.
  Translate window positions to canvas pixels here. Both callers pass the same
  point to the tactical picker. Ignore clicks in the letterbox. Release a drag
  even if the pointer leaves the map or the window loses focus. Route Back and
  Forward on press through `src/window/mouse.rs`. Scroll the archive on its own
  screen. On X11 a legacy wheel button can deliver two equal line deltas. Match
  the raw release to the following scroll on the same device, allowing the
  intervening modifier update. A time filter would lose rapid detents.
- `play/campaign` owns page transitions, input and menu layout. Use the same
  action and bounds for each printed row and its hit test. Keep one deployed
  `Game` through the pause menu. A briefing uses a still from that game's
  opening view. Its story lead and the mission selector's illustration share
  one entry in `print/briefs.rs`. The venue supplies the actual objective. The
  window calls `Campaign::tick` on the 30 Hz clock; repaint requests only call
  `Campaign::draw`. A second redraw at the same tick cannot retire a radio
  caption, advance a move or switch the finishing panel to a report.
- `play/controls/mod.rs` owns idle, orders and drag gestures. Share `Bounds`
  between the artwork and the hit test. Pass `Grab` the original pointer and
  camera so the drag cannot accumulate rounding errors. In `navigation.rs`,
  share floor limits and button positions with `play/hud/floors.rs`. One
  vertical line or 40 device pixels selects a setting. Reverse travel starts
  afresh. Discard partial travel at gesture boundaries, on losing focus and
  when switching input mode.
- `play/controls/menu.rs` offers mutually exclusive turns, crossings and door
  orders. Quote once when the menu opens. Revalidate against the current battle
  on confirmation. Record a first visit only at the actual end of a walk, once
  per landing in a deployment. The sign and **U** use the same
  `Battle::crossing_price` as the menu. It requests a walk directly so a guard
  on the landing cannot turn the climb into an attack.
- `play/battle/access.rs` owns
  [explicit door orders](adrs/adr-0009-explicit-door-orders.md). The set of
  open sides belongs to `Board::partitions`. Use `iter` to inspect the original
  structure, `get` to test an obstruction and `openings` to reproduce the
  current state. Only the battle applies a validated order. When painting,
  override the moving side for the duration of the swing. Include held leaves
  from lower floors in the cutaway. Replay checks the ordered set of open sides
  alongside the units and observations. Omit the empty set from the diagnostic
  representation hashed by `Tape::digest` so older trials that use automatic
  doors retain their fingerprints.
- `play/battle/facing.rs` owns `Bearing` and the signed shortest `Turn`.
  Positive steps are clockwise from screen east. Preserve the sign at four
  steps. `turn_preview` checks the free AP above the reserve. The commit checks
  again and records one command. Playback rotates through the signed arc and
  reads the final orientation from the observation. The dial uses the same
  direction as the floor arrow before vertical foreshortening.
- `play/hud/guidance.rs` uses the current frame's `Sight` for residents, the
  item and the carrier. Show target advice only for observed contacts and price
  a hit with `Battle::forecast`. Do not read ahead into a queued animation. A
  film and a live game must see the same hand-off.
- `play/audio/mod.rs` binds each spoken sample to its caption and reading time.
  `play/radio.rs` advances captions on game ticks, even on a machine without
  speakers. The campaign constructs an optional output and supplies it to
  `Game::deploy`; tests supply a recording output through the same seam. A
  repaint only queries the prepared frame. `Campaign::tick` owns advancement
  and therefore submits each effect and terminal voice once. Pass motion and
  flash preferences to the renderer. When skipping a pose, consult only
  unplayed cues to preserve the last radio reply. The district's `Ambient`
  value carries the clock and the flash setting into each floor. Neither
  setting changes a battle decision.
- `src/profile/policy.rs` owns the contiguous clearance prefix and presentation
  choices without filesystem or wire-format dependencies. `Profile` applies
  commands to the live session and returns `SaveOutcome`: `Saved`, `Unchanged`,
  `SessionOnly` or `Protected`. A failed publication does not retract a win or
  a setting. `src/profile/storage.rs` owns version 1 serialization, the two
  directory slots, bounded reads, locking and sibling replacement. Inject
  opened directories or their errors into `Profile::open`. The campaign printer
  maps `Profile::issues()` to player-facing save warnings; returning to the
  title retries pending writes. Test the adapter with private temporary
  directories, leaving the process environment unchanged. Options stored before
  music was added default to music on. Start the music sink paused on
  deployment. Resume it with the game and preserve it when skipping movement.
  The [audio workshop](production/motion.md#loop-the-score) covers the seam.

Run `cargo test --locked --lib campaign` for menu input, player journeys,
accessibility and persistence. The
[behaviour scenarios](../examples/tenement/play/campaign.feature) use the real
campaign controller. A new operation needs a venue, a playable section, a
briefing and an updated stage count. Check mission select, play through the old
ending into the new mission and relaunch to verify replay.

### Check the combat evaluators

[ADR 0010](adrs/adr-0010-evaluator-selection.md) describes the two compile-time
selections. Keep the `FireControl` and `ActionJoin` traits inside
`play/combat`. Only the battle and its tests supply shots or defender facts.
Both implementations share the hit threshold, damage function, equipment key
and ordered output. The default `dbsp` Cargo feature selects the in-memory
operators on every target, including both Windows architectures. Disable
default features to run the direct evaluator. Neither build needs Feldera.

Run `cargo test --locked --lib play::combat` on either platform. The default
suite compares the game's selected evaluator with the direct reference on
generated histories. The selection test supplies an incomplete previous result.
The incremental join must reject it atomically. Repeat with
`cargo test --locked --no-default-features --lib play::combat` to check that
the direct scan rebuilds the set.

Run these commands on Linux to compare the entire pilot, including the decision
counts and trace hashes. Set `out` to an existing scratch task directory.

```sh
cargo test --locked --no-default-features --lib
cargo run --release --locked --no-default-features --example tenement -- \
  trial-series pilot > "$out/direct.json"
cargo run --release --locked --example tenement -- \
  trial-series pilot > "$out/incremental.json"
cmp "$out/direct.json" "$out/incremental.json"
```

A successful comparison prints nothing. Use the default build to measure the
in-memory operators described in [ADR 0008](adrs/adr-0008-in-memory-dbsp.md).
Timings for the earlier Feldera runtime apply only to that implementation.

### Register and inspect a cast member

The [field cast decision](adrs/adr-0011-field-cast.md) puts identity and
support data in `examples/tenement/play/cast/`. Use `cast::roster` for the
validated index. `person` resolves the one-based guide number and `stage`
returns the operation's ordered list. The campaign and the field renderer share
those records. Keep knowledge of artwork out of the combat evaluator.

The existing scenery proof tool supplies the grid and scale figures for
`tools/field_cast.py`. The [cast workshop](production/field-cast.md) describes
its inputs and review steps. Only a production import needs the original plates
and guide export. A normal checkout supports the checks below.

```sh
uv run tools/test_field_cast.py
cargo test --locked --lib -- play::cast play::campaign::tests::guide
```

### Place an appearance in a district

Keep the operation's listing and its assignments in the same order.
`cast/posts` has one line per operation. `Deployment::at` checks the numbers
and compatible duties against the guide. Use `21=line`, for example, to dress
the existing patrol in Jackknife's kit. `40=-1,-3,0` gives Bandstand the far
corner of its ground rectangle. Coordinates run along positive map X and Y. The
board owns standing room and cover. The renderer uses the rectangle's midpoint
and the same depth calculation as furniture. See the
[workshop](production/field-cast.md#stage-an-operation) for a worked example.

The book's dimensions and the field registration can differ. Check the source
against `SPANS` before applying the reviewed `FIELD_SPANS` overrides. Longshore
Lou is the sole exception. In operation 27, `19=1,3,0` occupies columns 1 to 4
and rows 3 to 5. Change a starting position in `tools/borough/deployment.py`
and regenerate the sections with Voxel Forge if a new silhouette hides a unit.
Check both camera views and the pilot records before accepting the change.

`Person::field_form` selects a post's field drawing and its pivot. Use it when
drawing, qualifying or picking an observed post; the combat model and printed
portrait still use the persistent identity. Finch occupies a small steel memory
case in operations 15 and 16, then the registered foundry body from 17 onward.
The case shares Pip's small chassis but has a distinct shell. Its physical
support remains one tile. The work reel applies only after casting; reduced
motion and picking use the same pre-casting form. Do not infer a form from the
carrier's combat slot.

Only expanded districts install assignments. Validate the crew, wall sides,
landings, door approaches, ceiling clearance and every support before accepting
a placement. Run the normal connectivity and objective checks on the resulting
board. The currently supported mobile uniforms require a single cell. Any
larger moving role would need path and turning rules for its entire footprint.

Use `Deployment::parts` for briefing copy. Draw and pick from
`Deployment::visible` with the relevant `Sight` sample. It combines the station
mask with the observed rescue and recovery state. A post enters that mask when
the squad sees a support. Carry the mask with the frame so playback never reads
ahead. Only numbered combatants receive health bars or orders. The existing
`city-film` and `city-check` inputs accept an observed post as a hover
coordinate. An inspection leaves the command tape unchanged.

### Play an assigned performance

The [motion decision](adrs/adr-0012-field-motion.md) keeps the simulation
independent of the animation clock. Use the existing `Frame` and its `Sight`
when drawing a battle. For example, `Frame::people` applies the floor cut to
each observed combatant. Use that same sample to locate the start and end of a
shot. Never query the next battle position to place a tracer.

`motion/reels/` owns the embedded pages. Use `defender_art` for a numbered
uniform and `post_art` for a person or machine stationed on site. The latter
also supplies the opacity test for pointing at the figure. Keep a single
`Reels` cache per deployment. The guide owns a separate `Study` for its
selected entry. It can request the same crop at a chosen tick without
constructing an order or advancing a battle. Both cast lists start playing
unless reduced motion is on. When the selection changes, replace a running
`Study` with one for the new character, discard a manual pose and leave a
stopped guide still. Resolve the selection even on a second redraw of the same
tick. A stop request can arrive before that redraw.

When adding a uniform, register its role and eight muzzle offsets in
`motion/turns.rs` and put its action page at the same row in `reels`. The
column order starts east and runs clockwise. A different loadout on the same
character needs a distinct row. Use the
[motion workshop](production/field-motion.md) to build the candidate and check
contact, direction and timing.

```sh
uv run tools/test_field_motion.py
cargo test --locked --lib -- play::motion trace_from_the_barrel
```

### Test the campaign window on Linux

Use a task directory created with `git scratch create` for the evidence. Set
`out` to its existing path, then run the following command.

```sh
CAMPAIGN_EVIDENCE="$out" make test-campaign-window
```

The target runs `make build` with the usual development flags, then drives the
binary twice on a private X virtual framebuffer (Xvfb). Install `xvfb-run`,
`xauth`, `xdotool`, `jq`, ImageMagick 7, GNU coreutils and a graphics driver
such as Mesa Lavapipe. The two-minute window budget starts after the build. The
driver isolates home, configuration, data and audio. It keeps logs and the two
JSON records under a fresh `window.*` directory. This opt-in check needs no
desktop session. The driver waits for gold ink on the warning, title, Field
Guide, deployment button, tactical header and turn controls. If those move,
check the captured page before adjusting the probe. In the guide it checks that
the selected figure moves, stops playback, changes rows with the wheel and
resumes with Space. Ordinary Rust tests need none of the display tools.

The window target first runs an isolated Linux event loop with an injected WSLg
socket identity, a deliberately unreachable Wayland display and Xvfb. Only an
actual X11 event loop passes. Both campaign launches then run on private X11. A
separate unit test checks socket identity with a real symlink.

Both launches isolate PulseAudio and PipeWire. The first gives ALSA a named
pipe as its configuration file. The driver releases the sound device only after
the map has responded to input. A blocked window misses the tactical header. A
game that skipped opening sound has no reader for the pipe, so the bounded
write fails. The second launch uses the same silent output directly.

The [display investigation](debugging/debugging-plan-2026-12-28-deployment.md)
explains the failure. The Linux window adapter supplies the display test with a
reader from `mockable::DefaultEnv`. The window selects X11 when it sees
`WSL_DISTRO_NAME` or `WSL_INTEROP`, a non-empty `DISPLAY` and the standard
socket resolved from `WAYLAND_DISPLAY` under `XDG_RUNTIME_DIR`. It compares the
canonical socket path with WSLg's standard socket, so a symlink to WSLg selects
X11 while a different compositor using the same name remains on Wayland. Socket
identity needs ambient canonicalization because the symlink may leave its
runtime directory. An inherited `WAYLAND_SOCKET` keeps winit's normal
selection. Setting `GHOSTNYAN_NATIVE_WAYLAND=1` also leaves selection to winit.
The private window test clears this override before launching.
[Issue 28](https://github.com/leynos/ghostnyan/issues/28) tracks the conditions
for retiring this preference.

The [window orders](../tests/campaign.orders) express two winning routes from
the Rush policy as native 1440 × 980 clicks. The first run turns off flashes
and enables reduced motion. It compares the weapon strip after scrolling and
pressing **P**, then compares the floor readout after thumb and header clicks.
It cancels a turn, switches aim twice, drags the map, climbs both ways and
checks that Indigo can open and close the same door. It then restarts and
clears *No Hot Water*. Inspect `ascend.jpg`, `descend.jpg`, `open.jpg` and
`close.jpg` under the printed evidence directory. Each capture shows the
enabled confirmation before the click. The second run assumes those choices
persisted and uses **Continue** to clear *Wash Day*. Verify that progress
reaches one and then two. To update a route after a board change, use
`trial-log 1 0 live-v1 rush` or the equivalent for operation 2. Check the route
against the [player controls](users-guide.md#play-the-campaign) before
replacing the fixture. Never initialize the save to the desired result.

## Tenement example

The `image` crate decodes and composites stamps. The window presents the same
RGBA output exported by the command line. The map parser and embedded art
catalogue serve both the workshop and the campaign. The standalone scene viewer
can load a layout without constructing a battle.

Run `cargo test --lib` to check the layouts and animation strips. See the
[production notes](pixellab-field-notes.md) for packing and the
[viewer guide](users-guide.md#tenement-viewer) for projection rules.

### Registered and grid layouts

The example parser selects one coordinate system for the whole input. The
`@block` header selects bottom-centre placement and explicit layer order over
the cleaned background. Headerless maps use the original grid and four-frame
strips. The `@district` format shares rectangle validation with that grid and
uses a larger set of pieces. The catalogue accepts embedded assets only. Names
cannot select filesystem paths.

Single scenes request a window up to 1080 by 608. The viewer scales the
complete frame to fill the surface. PNG export keeps the native dimensions. The
image compositor owns source-over blending, including railing masks, before the
resulting frame reaches `pixels`. Scaling applies to the entire rendered frame.
The sprite strips use no GPU atlas sampling, mipmaps or filtering across frame
boundaries.

### District composition

Keep `district` local to the viewer. Its asset catalogue selects embedded
files, including the two sets of 16 material phases. Use the world coordinates
modulo four, including for negative cells. Bake static artwork into a colour
buffer and a signed depth buffer. Keep the projection rules in
`district/depth/mod.rs`. At a cell centre, depth is 56 times the sum of x, y
and z. Larger values face the viewer. The storey term lets a floor cover the
top of the wall below. Wall panels and railings vary by column. A mirrored face
reverses that column. A four-cell flight rises one storey, so the tread, near
handrail and rider recede by 168 units over the same 224-pixel run.

For Anchor Tenant, `borough.risers.build` delegates the glazed flight to
`borough.escalator.export`. Keep the treads and rear rail in `a.glass`. Only
the front casing, grip and pane belong in `n.glass`. Register its translucent
pixels for actor tinting so a boot behind the glass stays visible. Check both
directions on the actual flight after changing its width or the upper balcony.

The borough builder places exposed rail panels from deck-edge geometry. Props
occupy floor cells, so they do not suppress an adjacent panel. Only the
approach side of a climb or an authored opening removes one. At Deep End the
starting blocks and pool ladders each require an opening. The stands run along
the pool on 2 × 4 plinths, with the front seats facing the lanes. A 2 × 3
plinth supports the tower on the second floor with the boards over open water.
The shared alabaster support uses stepped isometric courses. Each panel carries
its first upright; the builder derives an end-post stamp at an unsupported
vertex on the same storey. It leaves stair and ladder arrivals clear of
foreground uprights. Connected panels and turns share their upright. If the
next panel disappears in cutaway, a temporary colon-prefixed post replaces its
upright only when viewing from below. `borough.rail_caps` owns this internal
post pass; only `Site.finish` calls it, after all panels have been placed.
Recipes should author openings and landings through `Site`. Rebuild the scene
art with `uv run --script tools/paint.py` and the sections with
`tools/sculpt.py` after changing the rail rule. The matching `r.*-post` image
is extracted from its panel, preserving the thickness and lighting. Run
`tools/test_rails.py` with Voxel Forge on `PYTHONPATH` for edge and climb
regressions, then run `tools/test_sculpt.py` for all 29 embedded sections.

Use `Site.portico((-6, -4, 0))` over the centre of an x-axis door bay. It
reserves two cells on each flank and space for the pediment above. The recipe
owns the room and the door. The surround supplies only the stonework. Its
five-cell depth plane keeps the near jamb ahead of the door while the
transparent opening exposes the moving leaf. A solid prop at this position
would block the entrance.

The offline painter calls `borough.joinery.build` with the original cutouts in
`tools/borough/patterns/joinery`. Keep these inputs separate from generated
scenery. A second pass over the output would distort the roof. The pavilion
uses four supports at offsets of two cells on both axes. Their projected
centres lie 224 pixels either side or 112 pixels above and below the bell. Use
the Voxel Forge interpreter to run `python tools/test_architecture.py`. Check
the compiled deck exports too. A walkable layout can still displace a named
character from their post.

The static bake groups pieces by storey and surface, then by depth. A pixel
with alpha of at least 128 writes depth unless it is a decal or glow. This
approximates the coverage of translucent edges. A prop uses a single foot
pivot, so avoid intersecting large props. Keep the placement order for equal
keys. Each frame sorts actors by their current foot depth. Composite all
contact shadows, then torch beams, then bodies. The beam advances one depth
unit per column along its direction. The bodies only cover surfaces at or
behind the actor. Use the guide's grid conventions for the district and retain
painter order in the registered reference view.

The window requests a new district frame every 80 milliseconds. The other
layouts retain the 160-millisecond interval. A full actor sequence spans 480
district ticks. Rain has its own period and stays in the left 512 pixels.
Verify motion against a dry crop or draw the actor layer directly. The
`district` tests exercise both paths. Keep map coordinates and animation paths
separate from any future tactical rules.

### Location gallery

The [location demo](users-guide.md#location-demo) keeps the presentation clock
in the viewer. Only the selected scene draws a frame. Selecting another scene
samples that clock, including while paused. The initial bake costs startup time
and retains five colour and depth buffers. Off-screen stamps still resolve
their asset names, then skip rasterization if the complete image falls outside
the canvas.

Keep the ordered location catalogue and controls in
`examples/tenement/tour.rs`. Single-map lookup, the demo and the contact sheet
share that order. The demo requests 1152 by 712 and draws its controls below
the 1440 by 810 scene. The two rows of `art/tour.png` contain normal and
selected states. Each tab is 240 by 80. The final slot toggles playback. Update
both rows, the canvas width and the hit tests together when changing the tab
count. Map physical pointer coordinates to the entire stretched surface.
Discard hits outside the strip and avoid division when the window is minimized.

The indoor header omits the screen-space rain pass. The 16-frame effects share
the sprite depth test, use individual vertical anchors and cast no contact
shadow. Check `district/clearance.rs` when adding a location. Its patrol test
checks the three cells of each forward route in the bundled gallery. It cannot
detect a canopy overhanging from another cell. Use the contact sheet and
inspect both directions of motion in the viewer.

## Film production

Use the [preview command](users-guide.md#ghost-nyan-video-preview) for the
entire edit. The existing still exporter cannot stream successive ticks. The
example's `frames` command writes a single district to standard output. For
instance, `target/debug/examples/tenement frames hospital` produces 100
headerless 1440 by 810 RGBA frames at 80 milliseconds per tick. Pipe this
binary data directly to a consumer. Build with the default Cargo development
profile and the checkout's toolchain, backend and linker. The script sets no
Rust flags. It uses the FFmpeg executable from imageio-ffmpeg 0.6.0 because
some distribution builds lack the timed text encoder.

### Changing the edit

Keep these steps together when changing the eight-second shots.

1. Match the district order in `tools/preview/render.sh` to the campaign
   numbers and action functions in `film.py`. Each native tick feeds two 25 fps
   frames. Four seconds of titles at either end bring the total to 1,400
   frames. A short or overlong stream fails before publication.
2. Set the camera destination in native pixels. Use the same projection
   for brackets and trajectories. Check the ends of each move and the patrol
   reversal. The film adds a scout on the clear tenement deck using the recon
   strip. This overlay has no depth buffer. Check the lane again if moving any
   rail or prop. Tactical outcomes are authored for the cut.
3. Edit the radio text in `radio.srt` alongside the voice takes. Match the
   delay in `mix.ffgraph` in milliseconds. Its input numbers follow the ordered
   takes in the shell driver. The voice controls the music level. The final
   limiter bounds the summed signal before encoding.
4. Run `uv run --script tools/preview/test_film.py`, render and inspect
   the MP4. Check that the shot hits at 8.6 seconds, the bell follows the rack
   test and the last reply carries over the rain. Use
   `ffprobe -v error -show_streams ghost-nyan.mp4` in the render directory to
   check for H.264 video, stereo AAC audio and English timed text.

The film compositor owns caption and target styles. Pass a `TypeStyle` to
`label` for size, ink, face and width, and a `Reticle` to `bracket` for target
clearance. Keep these pixel measurements in the film tools. After warming the
example with `cargo build --locked --example tenement`, run
`bash tools/preview/check_render.sh "$scratch"` with an existing scratch
directory. This opt-in test renders six shots, decodes the streams with
`ffprobe` and checks timing, frame count and audio and subtitle formats using
`jq`. It needs GNU `timeout` and leaves the film and stream report for review.

### Source direction and repeatability

The [field guide](https://ghostnyan-srpg-field-guide.leynos.chatgpt.site/)
inspired the rain, scarf and open target brackets. The
[print archive](https://snk-print-and-pixels-1999-2003.leynos.chatgpt.site/)
informed the slanted headlines and portrait strips. The two original image
generation plates leave space for the typeset title and use three equal
portrait panels. Oswald and DM Mono ship with their Open Font Licences in
`tools/preview/media`.

Audiogen supplied the original instrumental score and effects. A request for a
reel of disparate effects produced repeated clicks. Generate each distinct
sound separately and measure the onset before placing it. The metal take
supports two cues by trimming different sections. Fish Audio supplied eight
short radio takes using one voice and a calm delivery. Keeping the selected
source takes makes it possible to rebuild the film without repeating stochastic
generation or retaining service URLs.

Before checking in a voice MP3, follow the
[voice export procedure](../.agents/skills/fish-audio-game-voice/references/export.md).
The game embeds six takes, including the film's last reply. A provider
download can carry multiple ID3 headers with job identifiers. Keep the
downloaded copy in scratch. Check that the exported stream has the same timing
and decoded samples. Run `uv run --script tools/preview/test_dispatch.py` to
check that the campaign and film speech files start with an MPEG audio frame
and that the radio cues still play in the mix.

## Playable operations

Start with [ADR 0001](adrs/adr-0001-operation-geometry.md) and the
[controls](users-guide.md#play-a-tactical-operation). The example uses the
pinned Rust nightly and existing Linux Clang and mold flags. Install the
Advanced Linux Sound Architecture (ALSA) development headers and pkg-config on
Linux for Rodio. The pull request and main coverage workflows install
`libasound2-dev` and `pkg-config` on Ubuntu. Removing Feldera also removes its
bundled allocator and the need to force GNU C11 for native builds. The Rust
code generation backend and linker flags are unchanged.

The [in-memory DBSP decision](adrs/adr-0008-in-memory-dbsp.md) explains how to
specialize the one-event filter. The battle and its tests use the private
`FireControl` interface to supply one shot at a time. For example,
`cargo test --locked --lib fire_control` checks that a miss after a hit deals
zero damage. Run `make rust-audit` on the checked-in lockfile after dependency
changes.

### Edit an operation

1. Pick a [venue](../examples/tenement/play/venues) by campaign line number.
   The four fields give title, place, pickup and seven art keys. Those keys
   specify ground, rear wall, alternate bay, landmark, side prop, small prop
   and lighting. Register new textures in
   [the asset catalogue](../examples/tenement/district/assets.rs).
2. Edit the matching [dressing row](../examples/tenement/play/dressing).
   For example, `!cabinet:0:-3` removes one walkable cell and blocks shots.
   Bare stamps such as `slick:2:5` are decorative. Optional width and height
   repeat a decorative stamp. Coordinates with x of four or more move with the
   far wing. Reserve additional cells for oversized solid props in
   [District](../examples/tenement/play/district/mod.rs).
3. Compare seeds 0, 1 and 2. The remainder modulo three adds zero, six or
   twelve columns. A seeded linear congruential generator places secondary
   cover before scripted changes. Reproduce a layout with the same revision,
   mission and unsigned 32-bit seed. Changing the order of draws changes the
   result. The combat stream starts separately from the same seed.
4. From the repository root, set `out` to an existing scratch directory and
   run the commands below. Inspect the landings, residents, vehicle edges and
   sight lines. Pan to the far end in the interactive build for wide maps.

```sh
cargo build --locked --example tenement
target/debug/examples/tenement play 1 0 "$out/tenement.png" 30
target/debug/examples/tenement voxels 1 0 > "$out/board.json"
cargo test --locked --lib
```

Pass the JSON text as `blocks_json` to
[VoxelForge](https://github.com/leynos/voxel-forge)'s `voxelforge_place_many`
in an empty scene. Each entry holds x, elevation times four, map y and a hex
colour. Teal is walkable and red is solid. Use this one-way export to inspect a
blockout. It cannot reconstruct the artwork or import sculpted changes.

### Check the simulation

[Board](../examples/tenement/play/board/mod.rs) forbids corner cutting. Each
edge costs at least three times its planar Manhattan displacement and at least
20 times its change in level. A climb spans at most five horizontal steps.
Taking the larger bound preserves admissibility. Adding both would count a
climb twice. Static checks ignore actors. Orders recheck with live occupants.

The [board properties](../examples/tenement/play/board/tests.rs) compare small
random boards with an independent relaxation algorithm. They check ray
crossings against line segments. The
[operation tests](../examples/tenement/play/tests.rs) check seed replay,
reciprocal links and clear endpoints. This samples inputs. A Verus proof via
[rust-prover-tools](https://github.com/leynos/rust-prover-tools) would need a
separate model relating the queue, neighbour function and costs. Revisit that
investment when the movement contract stabilizes.

The
[Skyjoust harness](https://github.com/leynos/skyjoust/tree/aaeadfbbbb5e838ae28457042ae578aeff2c7e73)
runs [the extraction scenario](../examples/tenement/play/extraction.feature)
with a battle as a non-send resource in the scenario world. The battle owns its
own Bevy world and per-battle evaluators. Exercise orders through Battle to
keep the controller, rendering and tests on the same validation path.

### Sound during deployment

The [output adapter](../examples/tenement/play/audio/output.rs) starts one
worker at the first deployment. A campaign retains the connection for retries
and later operations. A standalone workshop game owns its own connection.
Headless runs create neither. Only this worker opens and drops the native
stream. Each owner keeps a sender for a channel with zero capacity and an
uninhabited message type. Dropping the last sender wakes the worker. If the
operating system blocks inside device setup, the window can still exit. The
worker releases any late stream when setup returns. CPAL can leave a helper
waiting for a PulseAudio reply while the worker tries ALSA. Both may wait until
process exit. Retrying a mission reuses the same attempt. The campaign and
viewer install a filtered tracing subscriber once at startup, without a daemon
or external service. Its `ghostnyan::audio` opening, ready and failure events
go to standard error; dependency events stay out. An embedding host keeps its
existing subscriber. A software-mixer test collects an actual failure event
through this same path. The ribbon reports a pending or silent device even
without a visible console.

The direct `tracing` and `tracing-subscriber` dependencies provide the
application's structured diagnostics without a background service. The
subscriber is installed only by the campaign and viewer entrypoints. Four mixer
sources share a heartbeat, refreshed at most ten times per second by each
source. If the published consumer stops polling for one second, the ribbon
reports **M OFF**; resuming a deliberate pause grants a fresh second for the
device to poll again. This status does not restart the output worker.

Rodio 0.23 uses CPAL 0.18. On Linux the direct CPAL dependency enables its
native PulseAudio host, including the local socket named by `PULSE_SERVER` on
WSLg. CPAL can fall back to ALSA if it cannot connect. Other targets use their
platform defaults. A failed open leaves the session silent until the next
launch. Never retry per frame or per mission.

Each [mission](../examples/tenement/play/audio/mod.rs) holds its own pending
radio line and score preference. The output adapter registers four shared mixer
sources once per opened device. Each source reads one replaceable recording
slot, so a stalled consumer cannot accumulate Rodio players. The audio module
alone constructs these sources; mission code submits sounds through `Audio`. A
terminal stream callback disables the slots and changes the ribbon to **OFF**.
While opening, retain only the score preference and the last radio line for at
most 300 ms. Once opened, unstarted or stalled transient cues expire after 300
ms. Playing cues and music keep their place through a pause; unpaused output
stalls still expire transient cues. Use a monotonic clock so a suspended window
cannot restart expired speech. Pausing or muting drops pending speech. The game
clock still controls subtitles and orders. Test changes with
`cargo test --locked --lib play::audio` and the private window test above.

Fish Audio supplied five short radio calls and the sign-off from the film. The
selection, impact and shot effects are decoded excerpts from the trailer's
Audiogen recordings. The HUD uses the film's portrait sheet, Oswald and DM
Mono, with licences in [the film media directory](../tools/preview/media/). No
generation service runs during play.

### Command recording and playback

The [battle model](../examples/tenement/play/battle/model.rs) owns plain unit
values, utility choices, rejection reasons and effects. A Bevy component wraps
each unit. The controller translates keys to choices and the
[feedback adapter](../examples/tenement/play/feedback.rs) chooses labels and
sounds. Animation consumes the route returned by the committed move. A new
click revalidates its destination.

The battle stores the latest notice for the HUD and a separate cue for the
current action. Selecting a friendly unit leaves the HUD notice in place while
playing the selection cue. A carrier dropping the package retains the shot cue
while the HUD reports the drop.

A phase boundary records the selected operative. Playback restores that
selection before handing over, even if the last input only changed focus. Each
frame checks the resulting selection alongside the tactical state.

Call `Battle::record` at deployment to collect the ordered decisions and
effects in an [in-memory tape](../examples/tenement/play/battle/record/mod.rs).
Its frame index gives the sequence. Playback checks exact post-command state
and rolls and consumes recorded enemy choices without asking the AI. Keep
recordings local to this build and bounded by the driving scenario. The
disabled path skips snapshot construction. A recorder intended for persistent
interchange will need an explicit format revision and input limits before
loading external data.

Run `cargo run --locked --example tenement -- replay-check` for a headless
extraction and replay check. Success is silent. A divergent replay exits with
an error. A recording is privileged debugging data.

The private `ActionJoin` boundary connects `battle/tactics.rs` to
[the eligibility operator](../examples/tenement/play/combat/incremental/mod.rs).
The battle retains the last successful inputs and the ordered output. The
operator uses the actor and capability prefix of an ordered row to find the
affected proposals. The [join identity](adrs/adr-0008-in-memory-dbsp.md)
combines additions and retractions before any output changes. For example,
removing a rifle on the same step as proposing a shot produces no new shot. Run
`cargo test --locked --lib play::combat` to check the signed changes and the
response to an inconsistent prior set.

Each battle owns its tactics state. At each hostile decision,
`battle/tactics.rs` updates the acting slot, applies the equipment join and
reads only that slot. Board edges supply legal neighbours to both routing and
tactics. Use `play/matches.rs` for headless policy tests. The runner fixes the
activation order and caps play at ten rounds. It uses the mission seed for
deployment and rolls and has no policy randomness.

Use `Battle::observed` for squad policies, sprites, hit testing and previews.
Only sensors and execution may consult enemy positions directly. The prototype
assumes known terrain and friendly positions on each side. `battle/intel.rs`
stores the latest contact per defender and refreshes sight at phase entry and
after each hostile order. A report consumes the sender's slot. Investigation
can use remembered locations, while a shot requires current sight. Recordings
include contacts and remain privileged.

`battle/team.rs` compares bids for the remaining defenders only when a step
needs a claim. A living, mobile shield more than one tile from a living rifle
guard at 20 HP or less wins a contested tile; then lower slots win ties. A
losing actor takes the best unclaimed alternative. Each grant expires when the
call returns. The phase commits immediately, validates physical occupancy and
recomputes before the next slot. No claims cross recording boundaries. Cutting
power disables coordination.

### Audit defender planning

Use `battle/planner.rs` only on an immutable board with observer-specific
blockers. Its score and pruning argument are in
[ADR 0002](adrs/adr-0002-defender-decisions.md). The planner receives
deduplicated proposals after the DBSP join. A shield reserves a step only when
its bounded choice matches a support route computed from allied locations. The
guard receives the claim without the shield's contact row. A guard losing its
bid repeats the bounded search without that tile. The optional tape keeps both
evaluations, including the eligible scores, winner, total and regret. Subtract
the winning immediate score from the total to recover the continuation
contribution. Playback consumes commands alone. The audit viewer takes the hold
and budget from the selected row after its output path.

`audit 9` counts proposals, pursuit and investigation routes, expanded first
steps, safe prunes and budget omissions. Each call gets its own budget,
including bids made while resolving conflicts. Recording enables exhaustive
comparison. The `matches` adapter returns a verified summary and exposes one
`AuditCase` at a time. The CLI uses its private `reports` module for CSV output
and timing around preparation, play and replay. Observer queries return
candidate rows and route attempts without changing counters; the decision path
accumulates the work after a planner call. This keeps the same counters in
self-play and audit. The tape records the squad policy, extraction delay,
defender budget, decision cap and completed match's terminal reason. Prefix
inspection leaves the reason unapplied. The CLI reports elapsed time outside
the simulation. `matches::DEFAULT_DECISION_CAP` supplies the same headless cap
to the audit and review commands; interactive battle rules do not read it. A
planner call includes changes to its input sets, generated offers and eligible
candidates. Each committed movement edge, utility, phase transition and
defender order refreshes the complete join when the order changes state. A
rejected utility still records its denial without generating defender offers.
The match-level `generated` count includes offers rebuilt during these
refreshes as well as planner evaluations; an individual evaluation reports its
own generation only. Count speculative bids and fallbacks independently. The
`routes` field counts defender route attempts during both decisions and
consequence refreshes. Match code calls `Board::sample_route` to count a
request before delegating to the pure `Board::route` query used by map
validation. The appended `match_routes` column counts every call to the board's
A* router from the start of play through termination, including squad previews,
failed requests and consequence processing. The match opts its own board into a
fresh counter after deployment. Replay uses a separate board and interactive
play leaves sampling disabled. The peak is the largest eligible set in one
search. Mean regret uses thousandths of a utility point. A missed decisive
choice means strictly positive local regret. It need not change the mission
outcome. The Bevy scenarios in
`examples/tenement/play/battle/knowledge.feature` check both a broken sight
line and a report surviving a power cut.

Playback verifies state without running the planner. Timings in microseconds
separate deployment, recorded play with the oracle and replay. They exclude
compilation and rendering. For performance comparisons build once with
`cargo build --release --locked --example tenement` and repeat
`target/release/examples/tenement audit 9` and the smaller budget on the same
host. For a paired comparison, run the following from the checkout.

```sh
cargo test --release --locked --lib paired_latency -- --ignored --nocapture
```

The test compares incremental updates and a test-only full scan of enabled
offers. It selects the evaluator before initializing the first relation and
checks identical decisions over the two extraction schedules with and without
recording. Each trial prints mission, seed, hold, recording flag, evaluator,
setup nanoseconds, complete play nanoseconds, route and candidate counts, then
decision times in nanoseconds. Exclude the first decision of each match for
warm statistics. Decision timing includes bids and arbitration; complete play
also includes player commands, defender resolution and relation refreshes. Both
exclude rendering, and playback verification runs after complete play. Keep the
raw rows in scratch. Compare median, p95 and p99 by phase, alongside the number
of decisions and terminal outcomes. After building the example, run
`bash tools/preview/check_search_cli.sh target/debug/examples/tenement <scratch>`
with an existing scratch directory. The bounded check exercises full audit
output, decision rendering, self-play and invalid replay prefixes without
running Cargo inside the test.

Use `Tape::through(count)` to inspect a verified prefix: zero returns the
deployment, and a count beyond the recording fails. Each intermediate frame
retains the next defender slot, so a player command cannot interrupt a hostile
phase. A changed frame also fails replay even when the recording has the
expected number of commands. Keep recordings local to this build and never
accept a tape as an unvalidated external save format.

### Inspect an expanded encounter

Use the [trial guide](self-play.md) to reproduce a branch or compare complete
protocols. The
[history decision](adrs/adr-0004-paired-trials-and-bounded-histories.md)
explains the bounds. The following boundaries apply to the playable example.

- `matches::waypoint` owns the affordable A* prefix shared by both patrol
  experiments and the compact squad. `trials/policy.rs` selects a role and
  submits one observed order at a time. `battle/patrol.rs` owns the three named
  attack powers. Only the trial entry points select a candidate.
- `trials/mod.rs` fixes the seed sets and continuation policy. Use
  `trial-log` for a repeated plan and `trial-opener` for a first choice
  followed by Cover. A changed pairing needs a new protocol name and a
  corresponding validation rule in `tools/preview/scorebook.py`. The preview
  tests pass nine real trial rows through the scorebook, including generated
  offers and input changes. Keep held-out seeds out of tuning. This module owns
  patrol wire names and parsing; combat only owns their attack powers. The
  entry point supplies separate image and diagnostic writers so the film path
  can be tested without process-wide stderr.
- `battle/record/survey.rs` checks the reconstructed deployment before the
  first order, then checks each committed replay frame and accumulates its
  effects. `trials/tree.rs` uses the same check for each Stateright prefix;
  `Outcome::checked` also validates the supplied live state. The digest
  includes hidden state. Never use it as a player-facing observation.
- Only the offline `city-explain` path and tests enable the extra decision
  ledger in `battle/tactics.rs`. The ledger compares each actor with its
  previous completed decision, starting from an empty set. This includes
  changes caused by other actors between decisions. Normal play allocates no
  ledger. A trace can contain proposals that need a missing capability.
  Playback never recreates those bids.
- `trials/footage.rs` selects already observed exchanges after validation.
  The film may show privileged explanation in separate graphics. Its
  `trial-contact` images use only the game camera. `night/edit.py` shares the
  source clock across both field films. `night/evidence.py` requires the named
  tests to pass before encoding the explainer. Only the historical film reader
  accepts the pinned 28 December holdout. It verifies the full archive digest
  and reuses the scorebook grouping and summaries. Keep fresh trial data on the
  strict current schema.

Build the release example once using the repository toolchain. Use the usual
development flags for the five Cargo tests run by the editor. Render directly
with `uv run tools/preview/dispatch.py "$out" --film logic`. The editor uses
the local release example and pinned FFmpeg from imageio. It leaves publishing
and access control to the operator.

### Rebuild the presentation reels

From the repository root, set `out` to an existing scratch task and run
`bash tools/preview/render.sh "$out"` for the concept trailer. Then run
`bash tools/preview/reels.sh "$out"` for the stage and inference films. Both
scripts use the bundled soundtrack, effects and voice takes. They require uv,
Python, FFmpeg and the example's build prerequisites. The second uses Cargo's
development dependencies with optimization level two on the example itself,
retaining the checkout's compiler and linker settings.

`tools/preview/stage.inputs` is the authored stage script. Each line starts
with a duration in 80 ms game ticks, followed by inputs applied before those
frames. Inputs are a tile as `x,y,z`, `click`, `ok` for confirmation, `end` for
phase end, `off` for clearing hover, or the same single-character key used in
the game. The exporter checks extraction through replay and produces 625 RGBA
game frames. `tools/preview/stage.srt` supplies the stage subtitles.

The inference exporter plays verified command prefixes and formats its
read-only, typed decision facts in the capture adapter. Its diagnostics must
match `tools/preview/inference.trace`, which is the reviewed caption source;
`tools/preview/inference.srt` supplies the resulting subtitles. The compositor
illustrates the loader's hidden step as a labelled observer view. Compare
changed diagnostics with the captions before updating the trace file. The
exporter rejects drift.

`Tape::decision` is an internal read model for the capture adapter and
developer inspection. It exposes replayed commands, preceding contact facts,
effects and defender positions. The battle owns those facts; callers format the
trace, choose a camera and write output outside the domain. Do not persist this
borrowed view as a recording format.

The preview gate runs `tools/preview/test_dispatch.py` after building the
release example. It checks film selection, camera output and the exported voice
tracks using the script's pinned dependencies. Run the whole target from a
clean checkout so the camera tests have their executable.

Run `make test-preview` to check the atlas, trial scorebook, trial atlas,
explanatory film and both gameplay reel compositors. The target builds the
locked development example for the atlas tests, then the locked release example
before the trial atlas and explanatory film tests that invoke it. Python tests
consume those binaries and do not launch a cold Cargo build. The stage
compositor repeats each of 625 game frames twice, while the inference
compositor repeats 360 frames three times. Both reject short or surplus game
input. For a release candidate, run
`python3 tools/preview/verify_reels.py "$out"` with an existing scratch task.
It renders into an isolated child directory, then uses `ffprobe` to check both
MP4 files for complete video, audio and subtitle streams at 56 and 43.2 seconds
respectively. The output remains in scratch for visual review.

The HUD owns transient feedback. A changed destination updates the centre
square, route, price and firing marks on the next draw, even within a tick.
Hover takes priority over a pinned order. Leaving the board restores the pinned
preview. Only the decorative rim can lag, by up to 28 horizontal and 14
vertical world pixels. It settles on the next tick. Reduced motion places it
immediately. Repainting an unchanged sample advances neither movement nor route
fading. An accepted order discards unfinished effects and leaves committed
state untouched. Changing a presentation option does not erase an active impact.

The selected operative's floor marker uses a separate elapsed-time journey. Its
duration grows with projected distance and is capped at 220 milliseconds. Rapid
switches begin from the marker's last displayed anchor, while movement and
stair playback use the operative's actual foot anchor. The window injects
elapsed presentation time. Headless draws derive time from the 33 ms tick, so
repeated renders of one tick have identical pixels. Reduced motion and reset
clear the journey. `controls::Menu` owns both the large command panel and the
camera-clamped halo's button coordinates. Both point to the same priced choices
and confirmation path. The centre and the operative body cancel the menu
without sending a map order. The End Turn button shares the Space key's phase
command.

`hud::MAP_ROWS` is the common vertical extent for map sampling, header and
footer boundaries, picking and the start of a camera drag. Keep the header and
footer opaque outside that range. The scaler partitions the visible rows
between three scoped workers, including the caller. It rounds each axis
separately. At the 3:2 survey scale, adjacent output pixels share their middle
source pixel. Compare with the scalar reference in `hud/scale.rs` before
changing either sampling path. Run `cargo test --lib pointer` to exercise rapid
changes of destination through the game framebuffer.

### Export full stages

Use `tools/atlas.py` for publication. Pass `--game` to select a compiled
example other than the default development binary. The internal command
`tenement atlas 1 0` writes UTF-8 lines followed by a blank line and one PNG.
The first line contains the name, location and objective separated by pipes.
Each remaining line carries a role, three board coordinates and the projected
pixel centre. The renderer and depth buffer share the same canvas dimensions.
The atlas translates both axes by multiples of four to preserve texture phase.
Only authored board sizes control allocation.

Install `uv` and use Python 3.14. The script pins Pillow 12.3.0 and Cuprum
0.2.0b2 in its header. Keep `tools/preview/media/DMMono_400Regular.ttf`
available to draw labels and markers. Build the example before exporting; the
default game path is `target/debug/examples/tenement` in the current checkout.
To use another checkout's binary, pass its path with `--game`. Check the
consumer with `uv run --script tools/test_atlas.py` and pass that binary as the
final argument to include the producer-to-consumer test. Both local `make test`
and hosted `make test-preview` include `make test-atlas`. This prerequisite
builds the example with the locked dependencies and development compiler and
linker flags before running the Python suite. The tests receive the executable
path and never invoke Cargo.

The board records each vertical link's stair or ladder kind when authored; the
HUD and atlas read that shared kind. Battle classifies roster slots at the crew
deployment boundary; the HUD and atlas use that classification for their
markers. Neither exporter infers a label from landing distance or a magic slot
number.

The exporter checks every projected tile and requires markers to occupy
walkable cells. It replaces files by stage and writes the index last. Use an
empty scratch directory, discard incomplete output on failure and publish only
a complete export. Keep this omniscient view separate from the player HUD.

The last argument to `tenement deck 21 2` is a floor index. The expanded atlas
uses seed zero on all three floors. Call `atlas.read` with the keyword
`floor=2` to inspect the roof. A compact export still accepts a seed.
`atlas.terrain` indexes the game's static cells for the scale tool in the
published atlas. Read `decks[z].terrain[y + 10][x + 14]` in the city index. A
dot means floor, a hash means blocked, a dash means no surface, and S and H
denote stair and ladder landings. The scale tool and the comparison PNG use the
same cell. Consult the game for current occupancy and legal orders. After
building the release example, run `uv run tools/test_atlas.py` to check both
camera protocols and reproject the landings against their map pins.

### Sculpt the vertical campaign

Use the Python environment containing the installed Voxel Forge package. From
the main checkout, run the following with that interpreter.

```sh
git scratch create active districts --purpose "Review three-storey models"
out=../ghostnyan.scratch/active/districts
python tools/sculpt.py "$out"
cmp "$out/sections" examples/tenement/play/sections
```

The script builds native Voxel Forge scenes with Y vertical and four voxel
units per storey. It writes 29 MagicaVoxel files for inspection. Edit the
recipes in `tools/borough` and keep their order in `tools/sculpt.py`. Review
the section diff before copying the replacement into
`examples/tenement/play/sections`. Run `python tools/test_sculpt.py` in the
same environment to check the embedded result against all 29 recipes. External
edits to a VOX file do not flow back into the recipes. Run
`uv run --script tools/test_paint.py` after changing stair registration or
material variants. It checks generated PNG dimensions, layer masks and landing
alignment in temporary directories.

Keep one blank line between operations. Use
[`play::embedded::sections`](../examples/tenement/play/embedded.rs) in the
district loader and any test that inspects generated maps. It borrows the
checked-in text or converts Windows line endings once when first needed. The
converted maps retain one stable string per operation, so grid offsets and
borrowed stamp names remain valid across all missions. The loader test passes a
CRLF-converted copy of all 29 sections through the real grid parser. The film
recorder uses the same conversion on its reference inference trace. Only a
carriage return followed by a line feed becomes a single line feed. Spaces,
lone carriage returns and the final newline still affect the trace. Run
`cargo test --locked --lib play::embedded` for the reader and property cases,
then
`cargo test --locked --lib crlf_checkout_uses_the_real_district_grid_loader`
for the real map parser. Run
`cargo run --locked --release --example tenement -- trace` to compare an actual
battle with the recorded bytes.

Each section has three groups of 21 rows and 29 columns followed by a list of
stamps. Dashes mean void or water. Dots are floors. Capital S and H mark the
lower stair and ladder ends. A caret reserves a stair shaft. A hash blocks
passage. Digits 1 to 4 assign ground tiles to Onyx, Silver, Copper and Indigo.
The rifle patrol takes 5 and the shield takes 6. The loader guards the roof.
Edit the six ground posts in `tools/borough/deployment.py` in that order. The
builder and runtime both reject missing or repeated numbers, upper-floor
deployments and collisions with reserved mission cells.

Each stamp specifies a key, X, Y, storey, width and height. A leading plus
retains the stamp when viewing the storey immediately below. This keeps raised
features and the landing beyond a stair visible in a cutaway. A leading colon
paints a temporary edge only in that view. A minus after either prefix or at
the start of an unprefixed name reflects the art. The service key selects
seeded utility equipment. A change of equipment cannot change the reservation.

A suffix such as `@3x2` records the supporting rectangle in world cells,
separately from the repetition count. `Site.prop` and
`district/depth/footprint.rs` share this convention. Even spans extend one
extra cell towards negative coordinates. The painter shifts the object, its
depth and contact shadow to the centre of the rectangle. An upper cutaway must
keep the whole support when exposing a prop. Register high parts in
`borough.headroom` so a gallery cannot pass through them. A conflict with a
landing, objective or another solid rejects the build.

In `play/board/partitions.rs`, `Side::between` gives both neighbours the same
key. `Partitions::insert` registers a `Partition::Wall` or `Partition::Door`.
Use `get` for a crossing, `iter` for drawing and `opening_cost` for a route.
The board uses `straight`, `corner` and `sight` to distinguish walking from
visibility. The HUD shares projected hit areas with input through
`play/hud/markers.rs` for floor instructions and `play/hud/compass.rs` for turn
previews and confirmation. Neither module commits an order.

Use [shared sides](adrs/adr-0007-shared-sides.md) for thin partitions. For
example, in the tenement recipe `s.room(0, (8, 1, 13, 9))` declares a six by
nine room, including its occupied interior squares. Each of its four sides must
be complete. Place `s.mark("-door.flat1", 8, 4, 0)` between two ordinary
panels. The middle of the bay connects (7, 5) to (8, 5). The other two sides
stay solid. An unmirrored bay runs along X, separating the named row from the
one immediately above. The pool faces `w.bath` and `w.turn` span a single side
each.

The `door.` prefix selects a working leaf. The painter has hinge cuts for
`flat1`, `ward3` and `cells1`. Use `w.` for a fixed elevation, `cut.` for a low
view of an intact wall and `breach.` for a missing middle square in a ruin.
Keep the opening clear of furniture and landings. Check a recipe with
`python tools/test_partitions.py` in the Voxel Forge environment. The
[loader](../examples/tenement/play/district/towers/shell.rs) checks the
embedded geometry again. In the atlas manifest, `door-x` at (8, 5) means a
crossing along X from (7, 5). A `wall-y` blocks the approach along Y. Both are
symmetric. The atlas draws walls in white and doors in gold.

`play/board/partitions.rs` owns each architectural side and its wall or door
kind. `Partitions::insert` rejects non-adjacent and duplicate sides;
`Partitions::get` reads the same side from either direction. The district shell
converts wall, cutaway, door and breach stamps into this graph, then checks
intact perimeters, thresholds and reachability. Board routes, sight, combat
checks and previews consume the graph. A breach leaves its middle side absent
while its neighbouring bay sides remain solid. Scenery keys remain separate
from this traversability contract.

Use `Site.wall` for three-cell panels. `borough.bays` selects the elevation
family and varies the run. `borough.wear` selects small marks once per site,
address and material after the builder reserves the physical volumes.
`borough.patina` produces the repeatable sheets. These marks cannot change
movement cost. Use `borough.relief` for generated structures that need the same
projection as a floor diamond, such as the ferry and booking office.

Use `Site` in a recipe to author decks, links and solid props. Use
`borough.services.chain` for a connected belt or pipeline. Both writers reserve
space before emitting paint. Use `Site.mark` for surface details or components
already covered by a reservation. The
[section decision](adrs/adr-0003-district-sections.md) defines ownership. On
`Site`, `mark`, `prop`, `wall` and `fence` take a point `(x, y, storey)`.
`deck` takes the storey, material and rectangular bounds. `mark` also accepts
an optional `(width, height)` extent. `prop`, `wall` and `fence` group their
optional settings into `PropStyle`, `WallRun` and `FenceRun` respectively:

```python
from borough.site import FenceRun, PropStyle, Site, WallRun

site = Site(1, "asphalt")
site.mark("d.warm", (2, 1, 0), (2, 1))
site.prop("boiler", (3, 2, 0), PropStyle(size=(2, 2), height=3, light="warm"))
site.wall("arch", (-9, -10, 0), WallRun(count=6))
site.fence((8, 3, 0), FenceRun(count=4, side=True, style="mesh"))
```

These value types belong to the Python stage-authoring boundary. Compose them
with `Site` in `tools/borough` recipes and geometry tests; the game renderer
consumes the exported sections rather than these authoring objects. Their tuple
fields make origin, footprint and directional run settings explicit without
changing the paint order or voxel reservations.

The runtime district adapter supplies a board for orders and a slice for both
the camera and `deck 1 2` exports. The compositor retains depth between dimmed
storeys. The `@origin` stamp fixes texture phase in world coordinates through a
pan. The `@night` stamp opts into local lighting. It accumulates light from
each floor's fixtures at quarter resolution on both axes before painting the
floor. Lighting never feeds back into the observation model. The private finish
pass in `district/depth` samples the projected walls and furniture above wet or
polished surfaces. Only the current storey's floor depth can receive those
samples. Actors, maps of contacts and atmospheric effects are excluded. The
level header `@district exposed` distributes rain across the camera,
`@district dry` keeps it under shelter and the original `@district` retains the
street strip on the left.

`play/view/` owns the survey and close lenses. Project onto a native canvas
first, including the ground markers. The survey lens reduces that canvas to two
thirds of its width and height before adding the interface. The widest views
use five ninths to fit both ascent labels under the masthead. Apply the inverse
scale to pointer coordinates before picking. A map export bypasses the lens and
uses the same cutaway at full resolution.

Use `uv run tools/paint.py` to bake materials, stair parts, utility runs and
trim from the checked-in inputs. Follow the
[scale workshop](production/qualification.md) for incoming art and changes to a
footprint. `borough.fittings` owns the reviewed register. The trial command
only proposes a row. `borough.mounts` supplies the pivot for both the review
image and the renderer. Use `uv run tools/paint.py --index` to check the
register and rebuild the embedded art list without repainting. The
[landmark workshop](production/landmarks.md) explains the anchors. Rebuild the
example after either change. Players need neither Python nor a service account.

Run `cargo test --lib play::view` to exercise all-stage flood fill, size
bounds, A* validation and both player ascents. Inspect the atlas at each
elevation. Reachability alone cannot detect a badly anchored sprite. The
test-only `Motion::obscured_in` compares an isolated silhouette with the same
camera under a gallery. Use it for exhibits that must stay whole. For other
scenery, test the intended occlusion, such as a belt across the base of a crane.
`climb_blockers` reports suspect stamps when a flight fails.

The city atlas downsizes each WebP while retaining pins and dimensions in the
original source canvas coordinates. Place a pin at `(u / width, v / height)` of
the displayed image; scale neither pins nor dimensions in isolation. Run
`python tools/test_sculpt.py` with the installed Voxel Forge environment to
compare every generated section with the embedded campaign and inspect all 29
exported VOX files. Run `uv run --script tools/test_city_atlas.py` to check the
city atlas metadata and image projections. The same suite runs against the
compiled example under `make test-atlas`. The atlas scales both axes by the
same factor, rounding to the nearest pixel. The recording remembers the
deployment type so that even the empty replay prefix selects the right board.

### Present one observed order

The Bevy world commits an order once. Only a viewer requests a transient feed
with `Battle::watch` and drains it with `take_events`. The feed records visible
endpoints before removal, so a lethal interrupt has a target and a cancelled
attack has no muzzle flash. The privileged replay tape remains separate. Do not
use it as the source of the player's view.

`play/motion` converts those observations into poses, anchors and synchronized
cues for one order or one opposing phase. The keyboard and mouse ignore new
orders during playback. An explicit skip clears the queue. The inspected storey
and the selected actor can then change without spending points. The camera
caches up to three backing planes. The old and new planes share the same
world-space crop while they dissolve. All UI layers consume the same foot
anchor. Resolve terrain depth under the floor wash, put shadows and bodies over
the wash, then paint health and combat markers.

The window, `city-film` and `city-check` all use the game clock. The older
`stage-film` samples the 30 Hz simulation at its original 12.5 frames per
second. Only its authored edits can cut short an unfinished gesture. See the
[motion workshop](production/motion.md) for regeneration and timing checks. The
workshop's sheet packer runs with Python 3.14, Pillow 12.3 and NumPy 2.3.5:
`uv run tools/choreograph.py <local-takes> --output <candidate-dir> --only pace`.
Run `uv run tools/test_choreograph.py` before replacing the embedded sheets.
The output directory is a scratch candidate; the source takes remain local. For
the native game stream, run
`tools/preview/check_city_cli.sh target/debug/examples/tenement <scratch-dir>`
after building the example. It checks the dry replay, frame output and invalid
orders without generating a full edited film. In reduced motion, a baton or
fire impact still uses observed positive damage; the quieter presentation does
not change the result of the order.

The new portrait of Indigo uses ImageGen. The two boot contacts and steel rung
are short cuts from separate original Sound recordings. They share the bounded
effect channel and leave the radio channel free.

The [field film editor](../tools/preview/dispatch.py) uses the native camera
stream. Keep capture, cache validation and encoding in `night/stock.py`. A
`Take` owns the input and expected replay result. The reusable `Cut` in
`night/edit.py` maps one half-open source interval to a range in the film.
Retiming a cut must also retime its sound. Share `night/printwork.py` for the
graphic treatment and `night/sound.py` for timed audio and subtitles. Pass
`mix` a `Soundtrack` with linear music gain before ducking. Omit the subtitle
override to caption the voice script. Reuse the returned WAV and SRT paths with
the encoder. A film can select its own cuts and add editorial captions, but it
must never reconstruct the player's HUD from a privileged trace. See
[the edit instructions](production/motion.md#edit-still-here) for the release
build, cache and tests.
