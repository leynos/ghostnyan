//! Assert player-facing comparisons and adversarial histories on the real boards.
use proptest::prelude::*;
use rstest::rstest;

use super::{Outcome, Patrol, Plan, Result, Scenario, Status, prefix, resume, run};

/// A release needs a verified route through every link in the campaign.
#[test]
fn every_campaign_mission_has_a_winning_route() {
    for stage in 1..=crate::profile::STAGES {
        let mission = Scenario {
            stage,
            seed: 0,
            patrol: Patrol::Live,
        };
        let success = Plan::ALL.iter().any(|&plan| {
            let battle = mission
                .play(super::Protocol::Repeat.script(plan))
                .expect("playable deployment");
            let outcome = Outcome::checked(&battle).expect("legal orders and matching replay");
            outcome.status == Status::Won
        });
        assert!(
            success,
            "no known winning route for campaign mission {stage}"
        );
    }
}

fn tenement(patrol: Patrol) -> Scenario {
    Scenario {
        stage: 1,
        seed: 0,
        patrol,
    }
}

#[rstest]
#[case(4, 0, Plan::Rush)]
#[case(8, 0, Plan::Blackout)]
#[case(18, 2, Plan::Rush)]
#[case(11, 1, Plan::Cover)]
fn blind_turns_and_empty_weapons(#[case] stage: usize, #[case] seed: u32, #[case] plan: Plan) {
    let mission = Scenario {
        stage,
        seed,
        patrol: Patrol::Live,
    };
    let row = mission
        .row(plan, super::Protocol::Repeat)
        .expect("serialize row");
    assert_eq!(
        row.pointer("/result/status"),
        Some(&serde_json::json!("Won")),
        "stage {stage} should no longer stall on the roof"
    );
    assert_eq!(
        row.pointer("/result/events/blocked"),
        Some(&serde_json::json!(0)),
        "the runner should resolve corners in sight on stage {stage}"
    );
}

#[rstest]
#[case("trial-set", "0 0")]
#[case("trial-log", "1 0 live-v2 rush")]
#[case("trial-prefix", "1 0 live-v1 rush,dash")]
#[case("trial-tree", "1 0 live-v1 6")]
#[case("trial-tree", "1 0 live-v1 0")]
#[case("trial-set", "1 0 ignored")]
#[case("trial-contact", "1 0 heavy-v1 rush 0")]
#[case("trial-contact", "1 0 heavy-v1 rush 5")]
#[case("trial-contact", "1 0 heavy-v1 rush 3")]
#[case("trial-contact", "1 0 live-v1 rush,rush,rush,rush,rush 4")]
fn bad_request_has_no_partial_stats(#[case] cmd: &str, #[case] input: &str) {
    let mut report = Vec::new();
    let args = input.split_whitespace().map(str::to_owned);
    let result = run(cmd, args.collect::<Vec<_>>().into_iter(), &mut report);
    assert!(
        result.is_err() && report.is_empty(),
        "invalid request {cmd} {input} must emit no scores"
    );
}

#[test]
fn terminal_stops_sampling() {
    let mission = tenement(Patrol::Live);
    let script = "rush,rush,rush,rush";
    let end = prefix(mission, script).expect("read replay prefix");
    assert_eq!(
        end.status,
        Status::Won,
        "the positive control needs to win in four"
    );
    assert!(
        prefix(mission, &format!("{script},cover")).is_err(),
        "phantom turns must fail"
    );
}

#[test]
fn take_over_a_counterexample() {
    let play = |prefix: &str| {
        resume(
            &mut ["1", "0", "heavy-v1", prefix, "4", "file"]
                .into_iter()
                .map(str::to_owned),
        )
    };
    let mut game = play("rush,blackout").expect("play trial");
    assert_eq!(
        game.battle.unit(3).map(|u| u.hp),
        Some(2),
        "two hostile hits leave a narrow escape"
    );
    assert_eq!(
        game.battle.turn, 3,
        "player must be able to choose the third phase"
    );
    assert_eq!(
        game.battle.selected, 3,
        "inspect Indigo while she is conscious"
    );
    assert!(
        game.battle.tape.is_none(),
        "resume should release the privileged recorder"
    );
    let after = play("rush,blackout,rush").expect("play trial");
    assert_eq!(
        after.battle.unit(3).map(|u| u.hp),
        Some(0),
        "the third hit downs Indigo"
    );
    let alternate = play("rush,blackout,cover").expect("play trial");
    assert_eq!(
        alternate.battle.unit(3).map(|u| u.hp),
        Some(37),
        "Cover should use Indigo's medical kit"
    );
    assert_eq!(
        alternate.battle.unit(5).map(|u| u.gun),
        Some(0),
        "Cover must disable the shield's rifle"
    );
    game.restart(2, 0).expect("restart operation");
    assert_eq!(
        game.battle.patrol,
        Patrol::Heavy,
        "changing map must retain the trial settings"
    );
}

/// Compare the final structured outcome separately from the readable events.
fn summary(log: &str) -> Result<(&str, serde_json::Value)> {
    let (hash, detail) = log
        .lines()
        .last()
        .ok_or("missing outcome")?
        .split_once(' ')
        .ok_or("missing digest")?;
    Ok((hash, serde_json::from_str(detail)?))
}

#[test]
fn paired_row_matches_its_individual_log() {
    let mut rows = Vec::new();
    run(
        "trial-set",
        ["1", "0"].into_iter().map(str::to_owned),
        &mut rows,
    )
    .expect("run script");
    let all = std::str::from_utf8(&rows)
        .expect("valid UTF-8")
        .lines()
        .map(serde_json::from_str::<serde_json::Value>)
        .collect::<serde_json::Result<Vec<_>>>()
        .expect("decode all rows");
    assert_eq!(
        all.len(),
        9,
        "each board needs all three teams against all three patrols"
    );
    let mut log = Vec::new();
    run(
        "trial-log",
        ["1", "0", "line-v1", "blackout"]
            .into_iter()
            .map(str::to_owned),
        &mut log,
    )
    .expect("run script");
    let (hash, detail) =
        summary(std::str::from_utf8(&log).expect("valid UTF-8")).expect("summarize trial");
    let matching = all
        .iter()
        .find(|v| v.get("trace").and_then(|t| t.as_str()) == Some(hash))
        .expect("absent trace");
    assert_eq!(
        matching.get("result"),
        Some(&detail),
        "the viewed run must match the batch score"
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]
    #[test]
    fn policy_histories_replay(stage in 1..=29_usize,seed in any::<u32>(),
        steps in prop::collection::vec(prop::sample::select(Plan::ALL.to_vec()),1..4)) {
        let mission=Scenario{stage,seed,patrol:Patrol::Live};
        let b=mission.play(steps.iter().copied()).expect("bounded orders");
        let result=Outcome::checked(&b).expect("legal, verified replay");
        let repeat=mission.play(steps).expect("same choices");
        prop_assert_eq!(b.tape,repeat.tape,"same history must reproduce unit and contact state");
        prop_assert_eq!(result.status,repeat.status,"status must match the tape");
    }
}

#[test]
fn one_opening_changes_the_pier() {
    let log = |command, orders| -> Result<String> {
        let mut report = Vec::new();
        let args = ["21", "1", "heavy-v1", orders]
            .into_iter()
            .map(str::to_owned);
        run(command, args, &mut report)?;
        Ok(String::from_utf8(report)?)
    };
    let control = log("trial-log", "cover").expect("read trial log");
    let (_, loss) = summary(&control).expect("summarize trial");
    assert_eq!(
        (loss.get("status"), loss.get("round")),
        (
            Some(&serde_json::json!("Lost")),
            Some(&serde_json::json!(10))
        ),
        "the pilot needs the original ten-round defeat"
    );
    assert_eq!(
        log("trial-opener", "cover").expect("run cover opener"),
        control,
        "the matched control must repeat Cover without changing the tape"
    );
    let opening = log("trial-opener", "blackout").expect("read trial log");
    assert_eq!(
        opening,
        log("trial-prefix", "blackout,cover,cover,cover").expect("run coordinated plan"),
        "only the first phase may differ from the control"
    );
    let (_, won) = summary(&opening).expect("summarize trial");
    assert_eq!(
        (won.get("status"), won.get("survivors")),
        (Some(&serde_json::json!("Won")), Some(&serde_json::json!(4))),
        "the pilot counterfactual must extract with everyone alive"
    );
}
