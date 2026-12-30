//! Verify that a redraw without a clock tick cannot consume another move.
use super::{CREW, Pos, TestResult};
use crate::play::{Game, board::Route};

#[test]
fn repaint_reuses_the_current_sample() -> TestResult<()> {
    let mut game = Game::start(2, 101, false)?;
    let end = CREW[0];
    let route = Route {
        steps: vec![Pos(end.0 - 1, end.1, end.2), end],
        ap: 4,
    };
    game.travel.start(&route, end);
    game.prepare_frame(12)?;
    let first = game.draw(12)?;
    assert_eq!(
        game.moving,
        Some((-56, -28, -56)),
        "the route starts a tile away"
    );
    game.prepare_frame(12)?;
    assert!(
        first == game.draw(12)?,
        "redrawing tick 12 must preserve all pixels"
    );
    game.prepare_frame(13)?;
    assert_eq!(
        game.moving,
        Some((-28, -14, -28)),
        "only a new tick advances travel"
    );
    Ok(())
}
