//! A redraw cannot consume a movement sample.
use super::{Pos, TestResult};
use crate::play::Game;

#[test]
fn repaint_reuses_the_current_sample() -> TestResult<()> {
    let mut game = Game::start(1, 0, false)?;
    game.execute(Pos(-3, 4, 0))?;
    game.prepare_frame(12)?;
    let sample = game.playback.sample().ok_or("missing active movement")?;
    let frozen = game.draw(12)?;
    game.prepare_frame(12)?;
    assert_eq!(
        game.playback.sample(),
        Some(sample),
        "duplicate tick consumed motion"
    );
    assert!(
        game.draw(12)? == frozen,
        "a redraw must preserve the displayed image"
    );
    for tick in 13..=40 {
        game.prepare_frame(tick)?;
        if game.playback.sample() != Some(sample) {
            return Ok(());
        }
    }
    Err("new clock ticks did not advance the motion".into())
}

#[test]
fn stairs_have_a_walkable_interior() -> TestResult<()> {
    let mut game = Game::city(1, 0, false)?;
    let target = Pos(-8, -3, 1);
    game.battle.record();
    game.execute(target)?;
    assert_eq!(
        game.battle.unit(0).map(|u| u.pos),
        Some(target),
        "the command must actually reach the upper landing"
    );
    assert!(
        game.playback.playing(),
        "climbing to another floor must show the steps in between"
    );
    let replay = game.battle.tape.ok_or("missing recording")?.replay()?;
    assert_eq!(
        replay.unit(0).map(|u| u.pos),
        Some(target),
        "the recording must preserve the expanded map"
    );
    Ok(())
}

#[test]
fn command_between_ticks_starts_at_departure() -> TestResult<()> {
    let mut game = Game::start(1, 0, false)?;
    game.prepare_frame(12)?;
    game.hover = Some(Pos(-3, 4, 0));
    game.click()?;
    game.click()?;
    game.prepare_frame(12)?;
    let start = game
        .playback
        .sample()
        .ok_or("movement missing on same tick")?;
    assert_eq!(
        start.sight.unit(0).map(|u| u.pos),
        Some(crate::play::district::CREW[0]),
        "departure is visible before the next tick"
    );
    game.prepare_frame(13)?;
    assert_eq!(
        game.playback.sample(),
        Some(start),
        "no snap back from the destination"
    );
    Ok(())
}
