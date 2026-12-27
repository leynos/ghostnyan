//! Render impact feedback through the player command boundary.
use super::{Pos, TestResult, Weapon, rstest};
#[rstest]
#[case(0, true)]
#[case(6, false)]
fn baton_notice_follows_damage(#[case] random: u32, #[case] hit: bool) -> TestResult<()> {
    let mut game = crate::play::Game::start(1, 0, false)?;
    let target = Pos(-2, 3, 0);
    game.battle.edit(4, |u| u.pos = target);
    game.battle.output = Weapon::Baton;
    game.battle.random = random;
    let hp = game.battle.unit(4).ok_or("guard")?.hp;
    game.hover = Some(target);
    game.click()?;
    game.click()?;
    assert_eq!(
        game.battle.unit(4).ok_or("guard")?.hp < hp,
        hit,
        "fixture must exercise the intended roll"
    );
    assert_eq!(
        game.battle.cue,
        if hit { "metal" } else { "select" },
        "play metal only on contact"
    );
    game.prepare_frame(0)?;
    let rendered = game.draw(0)?;
    game.feedback.cancel();
    assert_eq!(
        rendered != game.draw(0)?,
        hit,
        "only damage earns visible impact brackets"
    );
    let last = game.battle.notice;
    game.hover = Some(game.battle.unit(1).ok_or("teammate")?.pos);
    game.click()?;
    assert_eq!(
        game.battle.selected, 1,
        "a single click selects the teammate"
    );
    assert_eq!(game.battle.notice, last, "retain the HUD message");
    let selected = game.draw(0)?;
    game.feedback.cancel();
    assert!(
        selected == game.draw(0)?,
        "selection cannot replay old damage on the teammate"
    );
    Ok(())
}
