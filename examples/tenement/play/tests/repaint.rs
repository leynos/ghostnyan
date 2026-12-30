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
    let mut presentation = crate::Presentation::Game(Box::new(game));
    let first = presentation.draw(12, false)?;
    let crate::Presentation::Game(game) = &presentation else {
        return Err("lost tactical presentation".into());
    };
    assert_eq!(
        game.moving,
        Some((-56, -28, -56)),
        "the route starts a tile away"
    );
    let frozen = game.draw(13)?;
    assert!(
        first == presentation.draw(12, false)?,
        "redrawing tick 12 must preserve all pixels"
    );
    assert!(
        frozen != presentation.draw(13, false)?,
        "travel must change the image even at the same weather tick"
    );
    let crate::Presentation::Game(game) = &presentation else {
        return Err("lost tactical presentation".into());
    };
    assert_eq!(
        game.moving,
        Some((-28, -14, -28)),
        "only a new tick advances travel"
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
    for (tick, expected) in [
        (12, Some((56, 28, 56))),
        (13, Some((56, 28, 56))),
        (14, Some((28, 14, 28))),
        (15, None),
    ] {
        game.prepare_frame(tick)?;
        assert_eq!(
            game.moving, expected,
            "no jump to the destination at tick {tick}"
        );
    }
    Ok(())
}
