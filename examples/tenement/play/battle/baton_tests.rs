//! Check baton impacts independently of gunfire.
use rstest::rstest;

use super::{Battle, District, Notice, Pos, Result as TestResult, Weapon};

#[rstest]
#[case(0, true)]
#[case(6, false)]
fn baton_notice_follows_damage(#[case] random: u32, #[case] hit: bool) -> TestResult<()> {
    let mut b = Battle::new(District::generate(1, 0)?)?;
    let target = Pos(-2, 3, 0);
    b.edit(4, |u| u.pos = target);
    b.output = Weapon::Baton;
    b.random = random;
    let hp = b.unit(4).ok_or("guard")?.hp;
    b.act(target)?;
    assert_eq!(
        b.unit(4).ok_or("guard")?.hp < hp,
        hit,
        "fixture must exercise the intended roll"
    );
    assert_eq!(
        matches!(b.notice, Notice::Strike),
        hit,
        "only a hit may trigger the baton impact"
    );
    assert_ne!(
        b.notice.sound(),
        "shot",
        "a baton must never sound like a gun"
    );
    Ok(())
}
