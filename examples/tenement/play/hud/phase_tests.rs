//! Compare the actual header pixels across a recorded phase boundary.

use image::{Rgba, RgbaImage, imageops};

use super::{DARK, GREEN, Game, Status};
use crate::Result;

/// Render the expected label independently of the header's phase choice.
fn expected_label(game: &Game, label: &str) -> RgbaImage {
    let mut expected = RgbaImage::from_pixel(1440, 980, Rgba(DARK));
    game.hud.text(&mut expected, ((939, 7), 22, GREEN), label);
    imageops::crop_imm(&expected, 939, 7, 220, 26).to_image()
}

#[test]
fn replay_header_marks_enemy_then_player_phase() -> Result<()> {
    let match_state = crate::play::matches::run(2, 0)?;
    let tape = match_state.tape.as_ref().ok_or("missing recording")?;
    let mut game = Game::start(2, 0, false)?;
    for (count, label, is_enemy) in [(7, "ENEMY PHASE", true), (9, "PLAYER PHASE", false)] {
        game.battle = tape.through(count)?;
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
        let image = game.draw(count)?;
        let actual = imageops::crop_imm(&image, 939, 7, 220, 26).to_image();
        assert!(actual == expected, "prefix {count} should display {label}");
    }
    Ok(())
}
