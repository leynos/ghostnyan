//! Validate the same performance that feeds the two editorial workflows.
use rstest::rstest;

use super::*;

#[test]
fn scene_reaches_extraction() {
    let mut game = Game::city(1, 0, false).expect("test fixture city");
    game.battle.record();
    let mut tick = 0_usize;
    for line in include_str!("../../../../tools/preview/night/tenement.inputs").lines() {
        let count = cue(&mut game, line, tick).expect("test fixture cue");
        for _ in 0..count {
            game.tick(tick).expect("test fixture tick");
            tick += 1;
        }
    }
    let tape = game.battle.tape.as_ref().expect("recording missing");
    assert_eq!(tape.len(), 25, "editorial timeline changed");
    assert_eq!(
        tape.replay().expect("complete fixture operation").status,
        Status::Won,
        "expanded operation must replay to victory"
    );
    assert_eq!(tick, 2634, "changes require a new edit");
}

#[rstest]
#[case("0 z", 0)]
#[case("2 off", 5399)]
#[case("5 typo", 0)]
#[case("20 4,5", 0)]
#[case("10 4,5,0,1", 0)]
#[case("10 91,2,0", 0)]
#[case("1 g g", 0)]
#[case("1 click", 0)]
#[case("12 ok", 0)]
fn invalid_sequence(#[case] line: &str, #[case] tick: usize) {
    let mut game = Game::start(1, 0, false).expect("test fixture start");
    assert!(
        cue(&mut game, line, tick).is_err(),
        "invalid instruction accepted at {tick}: {line}"
    );
}

#[test]
fn printed_decisions_match_the_shield_orders() {
    let script = include_bytes!("../../../../tools/preview/night/shield.inputs");
    let mut bytes = Vec::new();
    explain(1, 0, script.as_slice(), &mut bytes).expect("test fixture explain");
    let report: Vec<serde_json::Value> =
        serde_json::from_slice(&bytes).expect("test fixture from slice");
    let shield = report
        .iter()
        .filter(|d| d.get("slot").and_then(serde_json::Value::as_u64) == Some(5))
        .collect::<Vec<_>>();
    let [first, second] = shield.as_slice() else {
        panic!("expected both shield decisions");
    };
    assert_eq!(
        first.pointer("/admitted/shoot"),
        Some(&serde_json::json!(4)),
        "positive control needs four shots"
    );
    assert_eq!(
        second.pointer("/chosen/Report"),
        Some(&serde_json::json!(6)),
        "the loader must receive the report"
    );
    insta::assert_snapshot!(serde_json::to_string_pretty(&second).expect("read shield decisions"), @r#"
    {
      "added": {
        "report": 0,
        "shoot": 0,
        "step": 1,
        "wait": 0
      },
      "admitted": {
        "report": 1,
        "shoot": 0,
        "step": 8,
        "wait": 1
      },
      "chosen": {
        "Report": 6
      },
      "gun": false,
      "proposed": {
        "report": 1,
        "shoot": 4,
        "step": 8,
        "wait": 1
      },
      "removed": {
        "report": 0,
        "shoot": 4,
        "step": 1,
        "wait": 0
      },
      "slot": 5,
      "turn": 2
    }
    "#);
}

#[test]
fn oversized_input_is_rejected_before_rendering() {
    let mut out = Vec::new();
    let bytes = vec![b' '; 16_385];
    let result = city(1, 0, bytes.as_slice(), Some(&mut out));
    assert!(
        result.is_err() && out.is_empty(),
        "oversize input must not write any image data"
    );
}

#[test]
fn station_script_accepts_only_observed_work_area() {
    const KEN: Pos = Pos(4, 2, 0);
    city(12, 0, b"1 4,2,0".as_slice(), None)
        .expect("city capture must accept a visible station without walkable floor");
    let mut game = Game::city(12, 0, false).expect("platform");
    assert!(
        !game.battle.map.board.floor.contains(&KEN),
        "the station must expose the old floor-only parser defect"
    );
    game.battle.smoke = Some(KEN);
    assert!(
        input(&mut game, "4,2,0").is_err(),
        "an unobserved station cannot be a script target"
    );
}
