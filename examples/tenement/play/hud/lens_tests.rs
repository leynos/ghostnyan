//! Check that scene-space overlays survive each lens's final reduction.

use rstest::rstest;
use winit::keyboard::{Key, NamedKey};

use super::{Game, RgbaImage};
use crate::play::view::Lens;

#[rstest]
#[case(Lens::Survey, 2, 3)]
#[case(Lens::Panorama, 5, 9)]
#[case(Lens::Close, 1, 1)]
fn selected_bar_tracks_actor_after_scaling(
    #[case] lens: Lens,
    #[case] numerator: i32,
    #[case] denominator: i32,
) -> crate::Result<()> {
    let mut game = Game::city(1, 0, false)?;
    game.lens = lens;
    game.inspect(&Key::Named(NamedKey::Home))?;
    let actor = game
        .battle
        .unit(game.battle.selected)
        .ok_or("missing selected actor")?;
    let (x, y) = game.screen(actor.pos);
    game.prepare_frame(0)?;
    let frame: RgbaImage = game.draw(0)?;
    assert_eq!(
        frame.dimensions(),
        (1440, 980),
        "keep the native HUD canvas"
    );
    let left = (x - 22) * numerator / denominator;
    let top = (y - 108) * numerator / denominator;
    let gold = (left..left + 44 * numerator / denominator)
        .flat_map(|col| (top..top + 5).map(move |row| (col, row)))
        .filter_map(|(col, row)| {
            let (Ok(col), Ok(row)) = (u32::try_from(col), u32::try_from(row)) else {
                return None;
            };
            frame.get_pixel_checked(col, row)
        })
        .filter(|pixel| pixel.0[0] > 170 && pixel.0[1] > 110 && pixel.0[2] < 90)
        .count();
    assert!(
        gold > 10,
        "selected bar must follow its actor through each lens"
    );
    Ok(())
}
