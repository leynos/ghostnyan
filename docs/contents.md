# Documentation contents

## Project guides

- [Documentation contents](contents.md) is the index for this guide set.
- [Play the campaign](users-guide.md#play-the-campaign) covers the first
  mission, flash warning, settings, controls, replay and save files.
- [Migration to v0.2.0](v0-2-0-migration-guide.md) explains the new campaign
  entrypoint, local progress files and Field Guide playback.
- [0.2.0 migration notes](migration/0.2.0.md) introduce animated cast previews
  and operation-specific equipment in the guide.
- [Developer guide](developers-guide.md) explains the local workflow and
  implementation tooling for contributors.
- [Repository layout](repository-layout.md) explains the project's
  top-level files, directories, and ownership boundaries.
- [Documentation style guide](documentation-style-guide.md) defines the
  spelling, structure, Markdown, Architecture Decision Record (ADR), Request
  for Comments (RFC), and roadmap conventions used by this documentation set.
- [Polonius borrow-checker policy](polonius.md) records the nightly compiler
  contract, borrow-centric design rules, and audit tags used by this project.

## Rust reference material

- [Reliable testing in Rust via dependency injection](reliable-testing-in-rust-via-dependency-injection.md)
  explains how to keep tests deterministic by injecting environment, clock,
  filesystem, and other external dependencies.
- [Rust doctest Don't Repeat Yourself guide](rust-doctest-dry-guide.md)
  explains how to write maintainable, executable Rust documentation examples.
- [Rust testing with `rstest` fixtures](rust-testing-with-rstest-fixtures.md)
  explains fixture-based, parameterized, and asynchronous testing with `rstest`.

## Engineering practice

- [Complexity antipatterns and refactoring strategies](complexity-antipatterns-and-refactoring-strategies.md)
  explains cognitive complexity, the bumpy-road antipattern, and refactoring
  approaches for maintainable code.
- [Scripting standards](scripting-standards.md) explains the preferred Python
  scripting stack, command execution patterns, and test expectations for helper
  scripts.

## Repository-local agent skills

Each link opens a skill with worked examples and checks. In a session at this
checkout, use its name with a leading dollar sign. The
[maintenance notes](developers-guide.md#maintain-the-local-skills) explain how
to test changes.

- [`$dbsp-game-logic`](../.agents/skills/dbsp-game-logic/SKILL.md) covers
  incremental rules, retractions and pruning a combinatorial thicket of
  candidate actions before a join.
- [`$bevy-dbsp-bdd`](../.agents/skills/bevy-dbsp-bdd/SKILL.md) traces a
  behavioural example through the Bevy harness, DBSP and `rstest-bdd`.
- [`$pixellab-isometric-environments`](../.agents/skills/pixellab-isometric-environments/SKILL.md)
  covers materials, tiles, projections, furniture and asset qualification.
- [`$isometric-sprite-animation`](../.agents/skills/isometric-sprite-animation/SKILL.md)
  covers sprite identity, facing, skeletons, animation and stair contact.
- [`$stateright-game-self-play`](../.agents/skills/stateright-game-self-play/SKILL.md)
  compares paired trials, search pruning and exhaustive histories.
- [`$voxel-forge-tactical-maps`](../.agents/skills/voxel-forge-tactical-maps/SKILL.md)
  covers sculpting, room and route invariants, A* and proof boundaries.
- [`$fish-audio-game-voice`](../.agents/skills/fish-audio-game-voice/SKILL.md)
  covers casting, pronunciation, recovery, captions and the final mix.

## Tactical prototype

- [Pointer response ExecPlan](execplans/pointer-response.md) covers the
  targeting delay, display measurements and Longshore Lou's scale check.
- [Operative menu ExecPlan](execplans/operative-menu.md) covers mouse
  controls, first visits to landings and the preview refresh.
- [Explicit door orders](adrs/adr-0009-explicit-door-orders.md) explains
  how a held door affects movement, sight, animation and replay.
- [WSLg deployment investigation](debugging/debugging-plan-2026-12-28-deployment.md)
  covers the desktop crash and the separate delay at device startup.
- [Deployment audio ExecPlan](execplans/deployment-audio.md) covers
  non-blocking sound startup and the private playback checks.
- [Fieldwork ExecPlan](execplans/fieldwork.md) covers the first crossing,
  orders, guidance and soundtrack.
- [Shared sides](adrs/adr-0007-shared-sides.md) defines rooms and working
  thresholds.

- [Combat evaluator selection](adrs/adr-0010-evaluator-selection.md) explains
  the common default and the direct reference build. It supersedes
  [portable action evaluation](adrs/adr-0006-portable-action-evaluation.md).
- [Local campaign progress](adrs/adr-0005-local-campaign-progress.md) defines
  how wins unlock operations and what the two local files store.
- [Field cast](adrs/adr-0011-field-cast.md) separates identity from battle
  state. The [cast plan](execplans/field-cast.md) tracks its implementation.
- [Register a cast plate](production/field-cast.md) covers cutouts, ground
  contact and footprint inspection.
- [Animate the field cast](production/field-motion.md) follows a shield
  bearer from the uniform sheet to the ladder and firing line.
  [Field motion](adrs/adr-0012-field-motion.md) describes how the guide and
  battle share those drawings.
  [Guide selection](adrs/adr-0013-guide-selection.md) records playback and row
  changes at input boundaries.
- [Campaign ExecPlan](execplans/campaign.md) covers the title, settings,
  mission selection and persistence.
- [DBSP behaviour proposal](rfcs/rfc-0001-dbsp-behaviour.md) covers
  perception, decisions, pruning and self-play.
- [Behaviour ExecPlan](execplans/behaviour.md) sequences the gameplay stack.
- [Presentation and stage atlas](execplans/presentation.md).
- [Full district controls and migration](users-guide.md#explore-the-full-districts).

- [Check a prop against the isometric grid](production/qualification.md).
- [Animate and film an order](production/motion.md).
- [Reproduce the behaviour test, self-play and explanatory film](self-play.md).
- [Paired trials and bounded histories](adrs/adr-0004-paired-trials-and-bounded-histories.md).
- [Play an operation](users-guide.md#play-a-tactical-operation).
- [Author and check maps](developers-guide.md#playable-operations).
- [Geometry and combat decision](adrs/adr-0001-operation-geometry.md).
- [In-memory DBSP](adrs/adr-0008-in-memory-dbsp.md) explains the two
  stream operations and the [audit plan](execplans/audit-pr8.md).
- [Defender decisions](adrs/adr-0002-defender-decisions.md) records the
  observer, planner and audit boundaries.
- [Vertical stages](execplans/vertical-stages.md) records the three-storey
  prototype.
- [District geometry, motion and balance](execplans/landmarks.md) covers the
  expanded campaign.
- [District sections](adrs/adr-0003-district-sections.md) explains the shared
  source for collision and scenery.
- [Playable prototype ExecPlan](execplans/tactics.md).

## Scene artwork

- [Production workshops](production/README.md) cover sprites, animation,
  materials, staging and video.
- [Landmark workshop](production/landmarks.md) explains large set pieces,
  registration and visual checks across the expanded districts.
- [Game system design](design-doc.md) describes the proposed tactical rules.
- [Campaign guide](Ghost-Nyan-Campaign-Guide.md) contains 29 mission briefs.
- [Location guide](location-guide.md) matches studies to missions and maps.
- [Production guides ExecPlan](execplans/production-guides.md) records the
  publication checks.
- [Tenement viewer](users-guide.md#tenement-viewer) covers layout editing.
- [PixelLab field notes](pixellab-field-notes.md) record asset production.
- [Tenement ExecPlan](execplans/tenement.md) tracks the visual example.
- [Character fidelity ExecPlan](execplans/character-fidelity.md) covers
  reference registration and the second animation pass.
- [Modular tenement ExecPlan](execplans/modular-tenement.md) covers the
  reusable building kit and motion studies.
- [District depth ExecPlan](execplans/district-depth.md) covers moving
  occlusion and the two cutaways.
- [District clearance ExecPlan](execplans/district-clearance.md) covers truck
  footprints, stairwells and landings.
- [Location demo ExecPlan](execplans/location-demo.md) covers five live
  districts and the contact sheet.
- [Preview ExecPlan](execplans/preview.md) covers the six-operation film.
- [Film production](developers-guide.md#film-production) explains how to
  adjust the camera, timing, radio and effects.
