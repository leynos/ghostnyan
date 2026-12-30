# Audit the embedded gameplay dependencies

Status: IN PROGRESS. The lowest affected branch is `tenement-scenes` (PR #8).
Track [issue 16](https://github.com/leynos/ghostnyan/issues/16). There is no
separate roadmap item.

## Purpose

Let someone check out the first playable operation, run `make rust-audit` with
no exceptions, then play the same seed and get the same shots and enemy orders
as before. A shot at 70 per cent must miss on a roll of 70, even immediately
after a hit. Disabling a rifle must withdraw that actor's shots. A second
defender with a working rifle must retain theirs.

## Conformance basis

Start at gameplay commit `3de9cc0`, on top of `initial-dictionary` at
`e146ab2`. The [design](../design-doc.md) defines combat. The first
[decision](../adrs/adr-0001-operation-geometry.md) assigns ordered rolls and
units to the battle and a one-event circuit to damage. Preserve those
contracts. Later branches introduce the behaviour proposal in PR #10,
incremental eligibility in #13 and portable evaluation in #24. Preserve their
order and the Windows direct evaluator. Record the runtime change in a new
architecture decision and amend dependent guidance where it first appears. The
repository's Rust, testing and stack guidance governs delivery.

## Constraints

Keep the audit enabled over the full Cargo lockfile. Add no ignores,
alternative audit inputs, relabelled dependencies or hidden copies of code.
Keep incremental stream processing (DBSP), deterministic ordering and portable
direct checks. Do not change game rules, random draws, published preview
references, release assets, draft states or PR bases. Keep the main checkout
available and store build output in the working checkout. Preserve the source
and evidence for every original branch before replay.

## Tolerances (exception triggers)

Work within the two game operators below, affected manifests, lockfiles, their
tests and documentation, and prerequisites for the existing hosted checks. No
new general-purpose engine, new service, gameplay or public API. Stop on an
unexpected remote update, lost replay boundary, required policy exception or
unexplained decision difference. Ask before changing those constraints. Keep
unrelated CI failures distinct and report their evidence.

## Risks

All published Feldera DBSP versions require the 0.7 archive library. Even the
recent releases add server and storage dependencies to the game. A version
change alone cannot satisfy the current audit. The proposed change replaces
Feldera's runtime with the two specialized DBSP operations used in this game.
This sacrifices a general circuit builder. Do not describe new timings as
Feldera measurements. Simultaneous input changes can cause double counting.
Compare the result at every step with an independent full join.

## Milestones

1. Reproduce the failing audit on PR #8 and capture the existing game
   results. Check the actual dependency paths. Add shot regression cases in
   `examples/tenement/play`, including consecutive events, then specialize the
   one-item filter and damage projection there. Remove the dependency and
   regenerate the lockfile with pinned Cargo. Inspect the graph diff. Document
   the decision and supply the native build prerequisites the workflow needs.
   Run the gates below and push the validated fix to #8. Confirm that its
   hosted job passes the audit.
2. Replay each descendant's own commits on its corrected parent in order.
   At #13 maintain the ordered set of eligible proposals by joining changed
   proposals with previous equipment and changed equipment with current
   proposals. A change is a signed addition or removal of a row. Combine
   cancelling changes within a step. Test loss, restoration, changed scores,
   simultaneous edits and unchanged ticks. At #24 preserve both evaluator
   selections, generated history comparisons and replay checks. Update
   downstream descriptions and examples with their owning code. Audit each
   replay against the preserved range, run the gates and publish only the
   qualified head with a lease against its saved remote value. Read back the
   linked stack through #30. Keep every branch linear and unmerged.

## Verification plan

Start with the failing hosted job 160837458242 and the actual old lockfile. Use
`cargo tree --locked` and `make rust-audit` to check the graph. Confirm that
the game and the audit use the same manifest. Run `make check-fmt`, `make lint`,
`make test`, `make test-ui`, `make test-workflow-contracts`, `make typecheck`,
`make markdownlint` and `make nixie` at each candidate. Use the existing
example's gameplay, behaviour and self-play checks as they become available,
including direct and incremental modes on the final tree. Compare fixed-seed
outputs before and after. Verify tests distinguish a stale shot and a missing
retraction from the correct result. Keep ledgers, logs and recovery material in
the expiring scratch sidecar. Check GitHub's actual job steps and PR heads,
especially #8 and #15. Preserve the draft state regardless of the result.

## Progress

- [x] 2026-12-28 20:31 UTC. Identified the failing check and stack members.
- [x] 2026-12-28 20:40 UTC. The user approved the in-memory approach.
- [x] 2026-12-28 20:46 UTC. The unchanged audit passed locally. The
  seed-zero scenes and voxel exports for missions 1, 13 and 29 matched their
  original files byte for byte.
- [ ] Qualify the gameplay base on GitHub.
- [ ] Qualify and publish the dependent ranges.

## Surprises and discoveries

The first affected manifest is introduced by the final gameplay commit in
[PR 8](https://github.com/leynos/ghostnyan/pull/8). Its parent does not yet
contain the game dependency. Disabling the default features of Feldera 0.401.0
produces the same standalone lockfile. The four remaining findings are
described in [ADR 0008](../adrs/adr-0008-in-memory-dbsp.md).

## Decision log

2026-12-28. Fix #8 in place and preserve the stack. An earlier standalone PR
could not remove a dependency introduced later.

## Outcomes and retrospective

The original gameplay branch passed 123 tests but failed the audit on 13
findings. Removing the unused runtime dependencies reduced the lockfile from
800 packages to 547 without adding any packages. The old and new evaluators
pass the same hit, miss and absorbed-hit cases. An intentionally inclusive
threshold failed the new consecutive-shot test.

Revision 1, 2026-12-28. Drafted from the hosted audit and dependency
constraints before changing the engine or any remote reference.

Revision 2, 2026-12-28. Recorded approval, the dependency comparison and the
first gameplay checks. Keep hosted evidence with the pull requests.
