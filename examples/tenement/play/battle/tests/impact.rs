//! Render impact feedback through the player command boundary.
use super::{Pos, Weapon, rstest};
#[rstest]
#[case(0, true)]
#[case(6, false)]
fn baton_notice_follows_damage(#[case] random: u32, #[case] hit: bool) {
    let mut game = crate::play::Game::start(1, 0, false).expect("complete fixture operation");
    game.feedback.reduced = true;
    let target = Pos(-2, 3, 0);
    game.battle.edit(4, |u| u.pos = target);
    game.battle.output = Weapon::Baton;
    game.battle.random = random;
    let hp = game.battle.unit(4).expect("guard").hp;
    game.hover = Some(target);
    game.click().expect("complete fixture operation");
    game.click().expect("complete fixture operation");
    assert_eq!(
        game.battle.unit(4).expect("guard").hp < hp,
        hit,
        "fixture must exercise the intended roll"
    );
    assert_eq!(
        game.battle.cue,
        if hit { "metal" } else { "select" },
        "play metal only on contact"
    );
    game.prepare_frame(0).expect("complete fixture operation");
    let last = game.battle.notice;
    game.hover = Some(game.battle.unit(1).expect("teammate").pos);
    game.click().expect("complete fixture operation");
    assert_eq!(
        game.battle.selected, 1,
        "a single click selects the teammate"
    );
    assert_eq!(game.battle.notice, last, "retain the HUD message");
    let selected = game.draw(0).expect("complete fixture operation");
    game.feedback.commit(&[], 0);
    assert_eq!(
        selected != game.draw(0).expect("complete fixture operation"),
        hit,
        "selection must preserve a hit and never turn a miss into damage"
    );
}
