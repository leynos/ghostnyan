//! Validate the same performance that feeds the two editorial workflows.
use rstest::rstest;

use super::*;

#[test]
fn scene_reaches_extraction() -> Result<()> {
    let mut game = Game::city(1, 0, false)?;
    game.battle.record();
    let mut tick = 0_usize;
    for line in include_str!("../../../../tools/preview/night/tenement.inputs").lines() {
        let count = cue(&mut game, line, tick)?;
        for _ in 0..count {
            game.tick(tick)?;
            tick += 1;
        }
    }
    let tape = game.battle.tape.as_ref().ok_or("recording missing")?;
    assert_eq!(tape.len(), 25, "editorial timeline changed");
    assert_eq!(
        tape.replay()?.status,
        Status::Won,
        "expanded operation must replay to victory"
    );
    assert_eq!(tick, 2634, "changes require a new edit");
    Ok(())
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
fn invalid_sequence(#[case] line: &str, #[case] tick: usize) -> Result<()> {
    let mut game = Game::start(1, 0, false)?;
    assert!(
        cue(&mut game, line, tick).is_err(),
        "invalid instruction accepted at {tick}: {line}"
    );
    Ok(())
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
