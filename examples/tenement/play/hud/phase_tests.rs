//! Compare the actual header pixels across a recorded phase boundary.

use image::{Rgba, RgbaImage, imageops};

use super::{DARK, GREEN, Game, Status};

/// Render the expected label independently of the header's phase choice.
fn expected_label(game: &Game, label: &str) -> RgbaImage {
    let mut expected = RgbaImage::from_pixel(1440, 980, Rgba(DARK));
    game.hud
        .fonts
        .text(&mut expected, ((939, 7), 22, GREEN), label);
    imageops::crop_imm(&expected, 939, 7, 220, 26).to_image()
}

#[test]
fn replay_header_marks_enemy_then_player_phase() {
    let match_state = crate::play::matches::run(2, 0).expect("test fixture run");
    let tape = match_state.tape.as_ref().expect("missing recording");
    let mut game = Game::start(2, 0, false).expect("test fixture start");
    for (count, label, is_enemy) in [(7, "ENEMY PHASE", true), (9, "PLAYER PHASE", false)] {
        game.battle = tape.through(count).expect("test fixture through");
        assert_eq!(
            game.battle.defender.is_some(),
            is_enemy,
            "prefix {count} must cross the phase boundary"
        );
        assert_eq!(
            game.battle.status,
            Status::Live,
            "the prefix must remain playable"
        );
        let expected = expected_label(&game, label);
        let image = game.draw(count).expect("test fixture draw");
        let actual = imageops::crop_imm(&image, 939, 7, 220, 26).to_image();
        assert!(actual == expected, "prefix {count} should display {label}");
    }
}

#[rstest::rstest]
#[case(true, false, 73)]
#[case(false, false, 0)]
#[case(true, true, 0)]
fn moving_highlights_respect_strobe_and_motion(
    #[case] flashes: bool,
    #[case] reduced: bool,
    #[case] expected: i32,
) {
    let mut game = Game::start(2, 0, false).expect("start fixture");
    game.apply(crate::profile::Options {
        reduced,
        flashes,
        ..Default::default()
    })
    .expect("apply player preferences");
    game.last_tick = Some(73);
    assert_eq!(
        super::ground::phase(&game),
        expected,
        "highlight phase for flashes={flashes} reduced={reduced}"
    );
}
