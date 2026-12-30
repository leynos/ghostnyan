//! Check seeded policies, command caps and replay.
use rstest::rstest;

use super::*;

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
    assert_eq!(
        summary.input_changes,
        tape.evaluations
            .iter()
            .map(|e| e.work.input_changes)
            .sum::<usize>(),
        "input changes sum across evaluations"
    );
    assert_eq!(
        summary.generated,
        tape.evaluations
            .iter()
            .map(|e| e.work.generated)
            .sum::<usize>(),
        "generated rows sum across evaluations"
    );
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
