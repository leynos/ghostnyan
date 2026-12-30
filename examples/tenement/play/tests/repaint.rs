//! A redraw cannot consume a movement sample.
use super::Pos;
use crate::play::Game;

#[test]
fn repaint_reuses_the_current_sample() {
    let mut game = Game::start(1, 0, false).expect("prepare movement sample");
    game.execute(Pos(-3, 4, 0))
        .expect("prepare movement sample");
    game.prepare_frame(12).expect("prepare movement sample");
    let sample = game
        .playback
        .sample()
        .ok_or("missing active movement")
        .expect("prepare movement sample");
    let frozen = game.draw(12).expect("prepare movement sample");
    game.prepare_frame(12).expect("prepare movement sample");
    assert_eq!(
        game.playback.sample(),
        Some(sample),
        "duplicate tick consumed motion"
    );
    assert!(
        game.draw(12).expect("prepare movement sample") == frozen,
        "a redraw must preserve the displayed image"
    );
    for tick in 13..=40 {
        game.prepare_frame(tick).expect("prepare movement sample");
        if game.playback.sample() != Some(sample) {
            return;
        }
    }
    panic!("new clock ticks did not advance the motion")
}

#[test]
fn stairs_have_a_walkable_interior() {
    let mut game = Game::city(1, 0, false).expect("test fixture city");
    let target = Pos(-8, -3, 1);
    game.battle.record();
    game.execute(target).expect("test fixture execute");
    assert_eq!(
        game.battle.unit(0).map(|u| u.pos),
        Some(target),
        "the command must actually reach the upper landing"
    );
    assert!(
        game.playback.playing(),
        "climbing to another floor must show the steps in between"
    );
    let replay = game
        .battle
        .tape
        .expect("missing recording")
        .replay()
        .expect("test fixture ok or");
    assert_eq!(
        replay.unit(0).map(|u| u.pos),
        Some(target),
        "the recording must preserve the expanded map"
    );
}

#[test]
fn command_between_ticks_starts_at_departure() {
    let mut game = Game::start(1, 0, false).expect("test fixture start");
    game.prepare_frame(12).expect("test fixture prepare frame");
    game.hover = Some(Pos(-3, 4, 0));
    game.click().expect("test fixture click");
    game.click().expect("test fixture click");
    game.prepare_frame(12).expect("test fixture prepare frame");
    let start = game
        .playback
        .sample()
        .expect("movement missing on same tick");
    assert_eq!(
        start.sight.unit(0).map(|u| u.pos),
        Some(crate::play::district::CREW[0]),
        "departure is visible before the next tick"
    );
    game.prepare_frame(13).expect("test fixture prepare frame");
    assert_eq!(
        game.playback.sample(),
        Some(start),
        "no snap back from the destination"
    );
}
