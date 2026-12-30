//! Verify that the normal field renderer uses the physical campaign form.

use image::GenericImageView;
use rstest::rstest;

use super::Player;
use crate::play::{
    Game,
    Pos,
    cast::{Duty, Id, Placement},
};

fn finch(game: &Game, at: Pos) -> Placement {
    let actor = game
        .battle
        .map
        .cast
        .parts()
        .iter()
        .find(|part| part.actor.id == Id(59))
        .expect("Finch appears in this operation")
        .actor;
    Placement { actor, at }
}

#[rstest]
#[case::press(15)]
#[case::cradle(16)]
#[case::new_body(17)]
fn renderer_selects_finch_form(#[case] mission: usize) {
    let mut game = Game::city(mission, 0, false).expect("district");
    let part = game
        .battle
        .map
        .cast
        .parts()
        .iter()
        .find(|part| part.actor.id == Id(59))
        .expect("Finch assignment");
    let at = match part.duty {
        Duty::Station(at) => at,
        Duty::Cargo => game.battle.map.cache,
        _ => panic!("Finch is a station or recoverable core"),
    };
    let post = finch(&game, at);
    game.look(at).expect("show Finch's floor");
    let player = Player::guest(&game, post).expect("visible floor");
    let (actual, pivot) = player
        .source(&game, player.pose, None)
        .expect("field drawing");
    let (expected, [x, y]) = post.actor.field_form(mission).expect("campaign form");
    assert_eq!(
        actual.to_image(),
        expected.to_image(),
        "rendered form in {mission}"
    );
    assert_eq!(pivot, (x, y), "rendered pivot in {mission}");
}

#[test]
fn dropped_core_uses_the_same_small_form_at_its_new_position() {
    let mut game = Game::city(16, 0, false).expect("foundry");
    let original = game.battle.map.cache;
    let drop = game
        .battle
        .map
        .board
        .floor
        .iter()
        .copied()
        .find(|&pos| pos != original && pos.2 == original.2)
        .expect("second floor tile");
    game.battle.map.cache = drop;
    game.look(drop).expect("show dropped core");
    let post = game
        .battle
        .map
        .cast
        .visible(&game.battle.sight())
        .find(|p| p.actor.id == Id(59))
        .expect("dropped Finch");
    assert_eq!(post.at, drop, "recovery marker follows the dropped core");
    let player = Player::guest(&game, post).expect("visible floor");
    let (sprite, _) = player
        .source(&game, player.pose, None)
        .expect("dropped drawing");
    assert!(
        sprite.width() < post.actor.figure().expect("future body").width(),
        "the dropped core cannot render the new foundry body"
    );
}
