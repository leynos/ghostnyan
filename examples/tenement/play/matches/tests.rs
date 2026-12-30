//! Check seeded policies, command caps and replay.
use rstest::rstest;

use super::*;

/// Check that match totals include offers generated outside planner calls.
fn assert_consequence_generation(summary: &Summary, battle: &Battle) -> Result<()> {
    let tape = battle.tape.as_ref().ok_or("missing tape")?;
    assert_eq!(
        summary.generated, battle.work.generated,
        "report every generated offer exactly once"
    );
    let decision_generated = tape
        .evaluations
        .iter()
        .map(|evaluation| evaluation.work.generated)
        .sum::<usize>();
    assert!(
        summary.generated > decision_generated,
        "generated offers include consequence refreshes outside evaluations"
    );
    Ok(())
}

#[test]
fn isolated_runner_leaves_no_survivors_before_timeout() -> Result<()> {
    let mut battle = Battle::new(District::generate(2, 27)?)?;
    battle.record();
    let cache = battle.map.cache;
    for _ in 0..9 {
        advance(&mut battle, 3, cache, usize::MAX)?;
        battle.end()?;
    }
    assert_eq!(
        battle.status,
        Status::Lost,
        "squad must fall in the ninth response"
    );
    assert_eq!(battle.turn, 10, "loss must precede the round limit");
    let reason = terminal(&battle);
    finish(&mut battle, reason)?;
    let tape = battle.tape.as_ref().ok_or("missing defeat recording")?;
    assert_eq!(
        tape.terminal(),
        Some(Terminal::Defeat),
        "record early defeat"
    );
    let replay = tape.replay()?;
    assert_eq!(
        replay.status,
        Status::Lost,
        "playback must reproduce defeat"
    );
    assert!(
        !replay.living().any(|(slot, _)| slot < 4),
        "no surviving squad member"
    );
    Ok(())
}

#[rstest]
#[case(1, 0)]
#[case(2, 0)]
#[case(20, 402_844_878)]
#[case(22, 2)]
fn deterministic_match(#[case] id: usize, #[case] seed: u32) -> Result<()> {
    let first = run(id, seed)?;
    let second = run(id, seed)?;
    assert_eq!(
        first.tape, second.tape,
        "identical seeds must repeat all choices and outcomes"
    );
    assert_ne!(first.status, Status::Live, "mission must terminate");
    if id == 2 {
        assert_eq!(
            first.status,
            Status::Won,
            "the short extraction must succeed"
        );
    }
    Ok(())
}

#[test]
fn delayed_extraction_replays() -> Result<()> {
    let mut b = Battle::new(District::generate(1, 2)?)?;
    b.budget = 0;
    encounter(&mut b, 6, SquadPolicy::Cover, usize::MAX)?;
    let tape = b.tape.as_ref().ok_or("no recording")?;
    assert!(
        tape.len() >= 24,
        "six rounds must include all defender slots"
    );
    assert_eq!(
        tape.replay()?.status,
        b.status,
        "delayed replay must reach the same result"
    );
    assert_eq!(b.work.expanded, 0, "zero budget forbids expansion");
    Ok(())
}

#[rstest]
#[case(0, 0)]
#[case(1, 0)]
#[case(3, 0)]
#[case(4, 4)]
#[case(5, 4)]
#[case(8, 8)]
fn command_cap_prevents_partial_phase(#[case] cap: usize, #[case] accepted: usize) -> Result<()> {
    let mut case = AuditCase::with_policy(
        (2, 0),
        AuditOptions {
            hold: 6,
            defender_limit: 0,
            policy: SquadPolicy::Cover,
            decision_cap: cap,
        },
    )?;
    case.play()?;
    let summary = case.verify()?;
    assert_eq!(
        summary.terminal,
        Terminal::DecisionCap,
        "cap must stop the run"
    );
    assert_eq!(
        summary.decisions, accepted,
        "End and defender commands stay atomic"
    );
    assert!(
        summary.decisions <= cap,
        "no accepted command may exceed cap"
    );
    let tape = case.battle.tape.as_ref().ok_or("missing capped tape")?;
    assert_eq!(
        tape.terminal(),
        Some(Terminal::DecisionCap),
        "the cap reason belongs to the recording"
    );
    assert_eq!(
        tape.replay()?.selected,
        case.battle.selected,
        "cap termination cannot leave an unrecorded selected actor"
    );
    Ok(())
}

#[rstest]
#[case((2, 0), 0, 10, Terminal::Extraction)]
#[case((2, 0), 0, DEFAULT_DECISION_CAP, Terminal::Extraction)]
#[case((1, 0), 6, DEFAULT_DECISION_CAP, Terminal::RoundCap)]
#[case((2, 0), 0, 0, Terminal::DecisionCap)]
fn completed_tape_records_the_reason(
    #[case] mission: (usize, u32),
    #[case] hold: i32,
    #[case] cap: usize,
    #[case] reason: Terminal,
) -> Result<()> {
    let mut case = AuditCase::with_policy(
        mission,
        AuditOptions {
            hold,
            defender_limit: 0,
            policy: SquadPolicy::Cover,
            decision_cap: cap,
        },
    )?;
    case.play()?;
    assert_eq!(
        case.verify()?.terminal,
        reason,
        "expected match stop reason"
    );
    let tape = case.battle.tape.as_ref().ok_or("completed tape")?;
    assert_eq!(
        tape.terminal(),
        Some(reason),
        "tape carries the stop reason"
    );
    assert_eq!(
        tape.replay()?.status,
        case.battle.status,
        "completed replay keeps the terminal battlefield state"
    );
    Ok(())
}

#[test]
fn courier_review_replays_its_own_committed_evaluation() -> Result<()> {
    let options = AuditOptions {
        hold: 0,
        defender_limit: 1,
        policy: SquadPolicy::Courier,
        decision_cap: DEFAULT_DECISION_CAP,
    };
    let mut case = AuditCase::with_policy((2, 0), options)?;
    case.play()?;
    let expected = case
        .battle
        .tape
        .as_ref()
        .ok_or("courier tape")?
        .evaluations
        .first()
        .ok_or("courier defender choice")?;
    let (game, summary, selected) = review((2, 0), expected.prefix, options)?;
    let selected = selected.ok_or("reviewed courier choice")?;
    assert_eq!(
        summary.policy,
        SquadPolicy::Courier,
        "review uses courier policy"
    );
    assert_eq!(
        selected.actor, expected.actor,
        "reviewed actor matches tape"
    );
    assert_eq!(
        selected.winner,
        format!("{:?}", expected.winner),
        "reviewed choice matches tape"
    );
    assert_eq!(
        game.battle.selected,
        case.battle
            .tape
            .as_ref()
            .ok_or("courier tape")?
            .through(expected.prefix)?
            .selected,
        "viewer uses the courier command prefix"
    );
    Ok(())
}

#[rstest]
#[case(SquadPolicy::Cover)]
#[case(SquadPolicy::Courier)]
fn named_policy_replays_with_measured_work(#[case] policy: SquadPolicy) -> Result<()> {
    let mut case = AuditCase::with_policy(
        (2, 0),
        AuditOptions {
            hold: 0,
            defender_limit: 1,
            policy,
            decision_cap: DEFAULT_DECISION_CAP,
        },
    )?;
    case.play()?;
    let summary = case.verify()?;
    let tape = case.battle.tape.as_ref().ok_or("missing tape")?;
    assert_eq!(
        summary.policy, policy,
        "summary must identify executed policy"
    );
    assert_eq!(
        tape.policy().ok_or("missing identity")?.squad,
        policy.name(),
        "recorded policy must identify run"
    );
    let decision_changes = tape
        .evaluations
        .iter()
        .map(|e| e.work.input_changes)
        .sum::<usize>();
    assert!(
        summary.input_changes > decision_changes,
        "equipment and power consequences add input changes outside decisions"
    );
    assert_eq!(
        summary.match_routes,
        case.battle.map.board.attempts(),
        "the audit reads the active board"
    );
    assert!(
        summary.match_routes > summary.routes,
        "count squad routing as well as defender planning"
    );
    assert_consequence_generation(&summary, &case.battle)?;
    assert_eq!(
        summary.peak_candidates,
        tape.evaluations
            .iter()
            .map(|e| e.work.candidates)
            .max()
            .unwrap_or(0),
        "peak candidates belong to one decision"
    );
    assert_eq!(
        summary.worst_regret,
        tape.evaluations.iter().map(|e| e.regret).max().unwrap_or(0),
        "worst regret belongs to one decision"
    );
    assert_eq!(
        summary.missed_decisive,
        tape.evaluations.iter().filter(|e| e.regret > 0).count(),
        "positive-regret decisions count"
    );
    Ok(())
}

#[rstest]
#[case(SquadPolicy::Cover, 20)]
#[case(SquadPolicy::Courier, 0)]
fn policy_changes_onyx_reserve(#[case] policy: SquadPolicy, #[case] reserve: i32) -> Result<()> {
    let mut battle = Battle::new(District::generate(2, 0)?)?;
    assert!(
        squad_with(&mut battle, policy, DEFAULT_DECISION_CAP)?,
        "opening must fit"
    );
    let onyx = battle.unit(0).ok_or("missing Onyx")?;
    assert_eq!(
        onyx.reserve, reserve,
        "wrong reaction reserve for {policy:?}"
    );
    assert_eq!(onyx.ap, 100, "reserving points must not deduct them twice");
    Ok(())
}

#[rstest]
fn measurement_is_opt_in_and_counts_rejections() {
    use crate::play::board::{Board, Cells};
    let mut board = Board::default();
    let a = Pos(0, 0, 0);
    let b = Pos(0, 1, 0);
    board.floor.extend([a, b]);
    let open = Cells::new();
    assert!(
        board.sample_route(a, b, &open).is_some(),
        "ordinary route should succeed"
    );
    assert_eq!(
        board.attempts(),
        0,
        "ordinary play must leave the counter off"
    );
    board.start_sample();
    assert!(
        board.route(a, b, &open).is_some(),
        "the pure query must still route"
    );
    assert_eq!(board.attempts(), 0, "pure queries must not contribute");
    assert!(
        board.sample_route(a, b, &open).is_some(),
        "sampling must preserve the route"
    );
    assert!(
        board.sample_route(a, b, &Cells::from([b])).is_none(),
        "occupied destination must fail"
    );
    assert_eq!(board.attempts(), 2, "include rejected requests");
    board.start_sample();
    assert_eq!(board.attempts(), 0, "a new match must start at zero");
}
