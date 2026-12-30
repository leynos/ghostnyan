//! Check seeded policies, command caps and replay.
use rstest::rstest;

use super::*;

/// Check that match totals include offers generated outside planner calls.
fn assert_consequence_generation(summary: &Summary, battle: &Battle) {
    let tape = battle.tape.as_ref().expect("missing tape");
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
}

#[test]
fn isolated_runner_leaves_no_survivors_before_timeout() {
    let mut battle = Battle::new(District::generate(2, 27).expect("test fixture generate"))
        .expect("test fixture new");
    battle.record();
    let cache = battle.map.cache;
    for _ in 0..9 {
        advance(&mut battle, 3, cache, usize::MAX).expect("test fixture advance");
        battle.end().expect("test fixture end");
    }
    assert_eq!(
        battle.status,
        Status::Lost,
        "squad must fall in the ninth response"
    );
    assert_eq!(battle.turn, 10, "loss must precede the round limit");
    let reason = terminal(&battle);
    finish(&mut battle, reason).expect("test fixture finish");
    let tape = battle.tape.as_ref().expect("missing defeat recording");
    assert_eq!(
        tape.terminal(),
        Some(Terminal::Defeat),
        "record early defeat"
    );
    let replay = tape.replay().expect("test fixture replay");
    assert_eq!(
        replay.status,
        Status::Lost,
        "playback must reproduce defeat"
    );
    assert!(
        !replay.living().any(|(slot, _)| slot < 4),
        "no surviving squad member"
    );
}

#[rstest]
#[case(1, 0)]
#[case(2, 0)]
#[case(20, 402_844_878)]
#[case(22, 2)]
fn deterministic_match(#[case] id: usize, #[case] seed: u32) {
    let first = run(id, seed).expect("test fixture run");
    let second = run(id, seed).expect("test fixture run");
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
}

#[test]
fn delayed_extraction_replays() {
    let mut b = Battle::new(District::generate(1, 2).expect("test fixture generate"))
        .expect("test fixture new");
    b.budget = 0;
    encounter(&mut b, 6, SquadPolicy::Cover, usize::MAX).expect("test fixture encounter");
    let tape = b.tape.as_ref().expect("no recording");
    assert!(
        tape.len() >= 24,
        "six rounds must include all defender slots"
    );
    assert_eq!(
        tape.replay().expect("complete fixture operation").status,
        b.status,
        "delayed replay must reach the same result"
    );
    assert_eq!(b.work.expanded, 0, "zero budget forbids expansion");
}

#[rstest]
#[case(0, 0)]
#[case(1, 0)]
#[case(3, 0)]
#[case(4, 4)]
#[case(5, 4)]
#[case(8, 8)]
fn command_cap_prevents_partial_phase(#[case] cap: usize, #[case] accepted: usize) {
    let mut case = AuditCase::with_policy(
        (2, 0),
        AuditOptions {
            hold: 6,
            defender_limit: 0,
            policy: SquadPolicy::Cover,
            decision_cap: cap,
        },
    )
    .expect("test fixture with policy");
    case.play().expect("test fixture play");
    let summary = case.verify().expect("test fixture verify");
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
    let tape = case.battle.tape.as_ref().expect("missing capped tape");
    assert_eq!(
        tape.terminal(),
        Some(Terminal::DecisionCap),
        "the cap reason belongs to the recording"
    );
    assert_eq!(
        tape.replay().expect("replay capped tape").selected,
        case.battle.selected,
        "cap termination cannot leave an unrecorded selected actor"
    );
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
) {
    let mut case = AuditCase::with_policy(
        mission,
        AuditOptions {
            hold,
            defender_limit: 0,
            policy: SquadPolicy::Cover,
            decision_cap: cap,
        },
    )
    .expect("test fixture with policy");
    case.play().expect("test fixture play");
    assert_eq!(
        case.verify().expect("complete fixture operation").terminal,
        reason,
        "expected match stop reason"
    );
    let tape = case.battle.tape.as_ref().expect("completed tape");
    assert_eq!(
        tape.terminal(),
        Some(reason),
        "tape carries the stop reason"
    );
    assert_eq!(
        tape.replay().expect("complete fixture operation").status,
        case.battle.status,
        "completed replay keeps the terminal battlefield state"
    );
}

#[test]
fn courier_review_replays_its_own_committed_evaluation() {
    let options = AuditOptions {
        hold: 0,
        defender_limit: 1,
        policy: SquadPolicy::Courier,
        decision_cap: DEFAULT_DECISION_CAP,
    };
    let mut case = AuditCase::with_policy((2, 0), options).expect("test fixture with policy");
    case.play().expect("test fixture play");
    let expected = case
        .battle
        .tape
        .as_ref()
        .expect("courier tape")
        .evaluations
        .first()
        .expect("courier defender choice");
    let (game, summary, choice) =
        review((2, 0), expected.prefix, options).expect("test fixture review");
    let selected = choice.expect("reviewed courier choice");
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
            .expect("courier tape")
            .through(expected.prefix)
            .expect("complete fixture operation")
            .selected,
        "viewer uses the courier command prefix"
    );
}

#[rstest]
#[case(SquadPolicy::Cover)]
#[case(SquadPolicy::Courier)]
fn named_policy_replays_with_measured_work(#[case] policy: SquadPolicy) {
    let mut case = AuditCase::with_policy(
        (2, 0),
        AuditOptions {
            hold: 0,
            defender_limit: 1,
            policy,
            decision_cap: DEFAULT_DECISION_CAP,
        },
    )
    .expect("test fixture with policy");
    case.play().expect("test fixture play");
    let summary = case.verify().expect("test fixture verify");
    let tape = case.battle.tape.as_ref().expect("missing tape");
    assert_eq!(
        summary.policy, policy,
        "summary must identify executed policy"
    );
    assert_eq!(
        tape.policy().expect("missing identity").squad,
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
    assert_consequence_generation(&summary, &case.battle);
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
}

#[rstest]
#[case(SquadPolicy::Cover, 20)]
#[case(SquadPolicy::Courier, 0)]
fn policy_changes_onyx_reserve(#[case] policy: SquadPolicy, #[case] reserve: i32) {
    let mut battle = Battle::new(District::generate(2, 0).expect("test fixture generate"))
        .expect("test fixture new");
    assert!(
        squad_with(&mut battle, policy, DEFAULT_DECISION_CAP).expect("complete fixture operation"),
        "opening must fit"
    );
    let onyx = battle.unit(0).expect("missing Onyx");
    assert_eq!(
        onyx.reserve, reserve,
        "wrong reaction reserve for {policy:?}"
    );
    assert_eq!(onyx.ap, 100, "reserving points must not deduct them twice");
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
