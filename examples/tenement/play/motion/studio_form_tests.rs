//! Verify that the normal field renderer uses the physical campaign form.

use image::GenericImageView;
use rstest::rstest;

use super::{Frame, Player};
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
fn renderer_selects_finch_form(#[case] mission: usize, #[values(false, true)] reduced: bool) {
    let mut game = Game::city(mission, 0, false).expect("district");
    game.feedback.reduced = reduced;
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
    let frame = Frame::rest(&game.battle.sight());
    let (actual, pivot) = player
        .source(&game, &frame, player.pose)
        .expect("field drawing");
    let (expected, [x, y]) = post.actor.field_form(mission).expect("campaign form");
    if mission <= 16 {
        assert_eq!(
            actual.to_image(),
            expected.to_image(),
            "rendered core in {mission} with reduced motion {reduced}"
        );
        assert_eq!(pivot, (x, y), "core pivot in {mission}");
    } else {
        assert!(
            actual.width() > post.actor.field_form(16).expect("earlier core").0.width(),
            "foundry body must replace the core after casting"
        );
        if reduced {
            assert_eq!(
                actual.to_image(),
                expected.to_image(),
                "reduced motion retains the foundry body"
            );
        }
    }
}

#[rstest]
fn dropped_core_uses_the_same_small_form_at_its_new_position(#[values(false, true)] reduced: bool) {
    let mut game = Game::city(16, 0, false).expect("foundry");
    game.feedback.reduced = reduced;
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
    let frame = Frame::rest(&game.battle.sight());
    let (sprite, _) = player
        .source(&game, &frame, player.pose)
        .expect("dropped drawing");
    assert!(
        sprite.width() < post.actor.figure().expect("future body").width(),
        "the dropped core cannot render the new foundry body"
    );
}

#[rstest]
#[case(Some(15), true)]
#[case(Some(16), true)]
#[case(Some(17), false)]
#[case(None, false)]
fn finch_preview_uses_the_selected_chassis(
    #[case] mission: Option<usize>,
    #[case] small: bool,
    #[values(false, true)] manual: bool,
) {
    let actor = crate::play::cast::roster()
        .expect("roster")
        .person(Id(59))
        .expect("Finch");
    let mut study = crate::play::motion::Study::open(actor, mission, manual).expect("study");
    let core = actor.field_form(15).expect("early case").0.to_image();
    let mut changed = false;
    for _ in 0..if manual { 12 } else { 60 } {
        let (_, (frame, pivot)) = study.draw().expect("preview");
        assert_eq!(
            frame.width() == core.width(),
            small,
            "wrong preview for {mission:?}"
        );
        if small {
            assert_eq!(pivot, (18, 35), "the case must stay grounded");
            changed |= frame.to_image() != core;
        }
        if manual {
            let Some(next) = study.next() else { break };
            study = next;
        } else {
            study.advance();
        }
    }
    assert_eq!(changed, small, "both early samples must include a pulse");
}

#[rstest]
fn finch_indicator_respects_reduced_motion(#[values(false, true)] reduced: bool) {
    let mut game = Game::city(15, 0, false).expect("press");
    game.feedback.reduced = reduced;
    let actor = finch(&game, game.battle.map.cache).actor;
    let initial = game.post_art(actor).expect("station").0.to_image();
    let changed = (1..60).any(|tick| {
        game.last_tick = Some(tick);
        game.post_art(actor).expect("station").0.to_image() != initial
    });
    assert_ne!(changed, reduced, "only live Finch pulses automatically");
}
