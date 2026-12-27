//! Check resource accounting and compartment damage across phase boundaries.
use rstest::rstest;

use super::{Aim, Battle, District, Notice, Order, Pos, Result, Weapon};
use crate::play::travel::Travel;

#[rstest]
#[case(Aim::Rifle)]
#[case(Aim::Sensor)]
#[case(Aim::Drive)]
fn compartment_hit(#[case] aim: Aim) -> Result<()> {
    let mut b = Battle::new(District::generate(1, 0)?)?;
    b.aim = aim;
    let hp = b.unit(4).ok_or("guard")?.hp;
    let damage = b.forecast(4);
    b.fire((0, 4), (32, aim.armour(4), 100), aim)?;
    let mut guard = b.unit(4).ok_or("guard")?;
    assert_eq!(damage, 30, "preview should account for component armour");
    assert_eq!(*aim.pool(&mut guard), 0, "standard hit disables {aim:?}");
    assert_eq!(guard.hp, hp, "excess damage must not spill");
    Ok(())
}

#[test]
fn lock_and_contact() -> Result<()> {
    let mut b = Battle::new(District::generate(1, 0)?)?;
    let target = Pos(-2, 3, 0);
    b.edit(4, |u| u.pos = target);
    b.edit(0, |u| u.heat = 82);
    b.act(target)?;
    b.utility(crate::play::Utility::Vent);
    assert!(
        matches!(b.preview(target), Order::Denied(_)),
        "vent cannot bypass a lock"
    );
    b.output = Weapon::Pistol;
    b.act(target)?;
    b.edit(0, |u| u.rounds = 0);
    b.output = Weapon::Baton;
    b.act(target)?;
    let actor = b.unit(0).ok_or("scout")?;
    assert_eq!(
        (actor.heat, actor.ap, actor.rounds),
        (65, 15, 0),
        "two unpowered attacks during lock"
    );
    assert!(actor.locked, "unpowered attacks do not clear a lock");
    b.end()?;
    assert!(!b.unit(0).ok_or("scout")?.locked, "cooled under 60");
    Ok(())
}

#[test]
fn reserved_points_cannot_cool() -> Result<()> {
    let mut b = Battle::new(District::generate(1, 0)?)?;
    for i in 4..7 {
        b.edit(i, |u| u.hp = 0);
    }
    b.edit(0, |u| u.heat = 80);
    b.utility(crate::play::Utility::Guard);
    b.end()?;
    assert_eq!(
        b.unit(0).ok_or("scout")?.heat,
        45,
        "only 80 AP for rest, then passive cooling"
    );
    Ok(())
}

#[test]
fn replay_choices() -> Result<()> {
    let mut b = Battle::new(District::generate(2, 0)?)?;
    b.record();
    b.select(2);
    let Order::Walk(expected) = b.preview(b.map.cache) else {
        return Err("package route should be walkable".into());
    };
    let origin = b.unit(2).ok_or("scout")?.pos;
    let route = b.act(b.map.cache)?.ok_or("accepted route missing")?;
    assert_eq!(
        route, expected,
        "execution should return every previewed path edge"
    );
    let mut travel = Travel::default();
    travel.start(&route, b.map.cache);
    let (from_x, from_y) = origin.screen(0);
    let (to_x, to_y) = b.map.cache.screen(0);
    assert_eq!(
        travel.next(),
        Some((
            from_x - to_x,
            from_y - to_y,
            56 * (origin.0 + origin.1 + origin.2 - b.map.cache.0 - b.map.cache.1 - b.map.cache.2)
        )),
        "animation should begin at the route's first cell"
    );
    b.end()?;
    b.act(super::EXIT)?;
    let mut tape = b.tape.take().ok_or("missing recording")?;
    assert_eq!(
        tape.frames.len(),
        6,
        "move, phase boundary, three defenders and return"
    );
    let replay = tape.replay()?;
    assert_eq!(
        replay.status,
        super::Status::Won,
        "replay should reach extraction"
    );
    tape.frames.pop();
    assert!(tape.replay().is_err(), "truncation must be detected");
    Ok(())
}

#[test]
fn carrier_drop_preserves_shot_cue() -> Result<()> {
    let mut battle = Battle::new(District::generate(1, 0)?)?;
    battle.record();
    battle.edit(4, |unit| {
        unit.hp = 1;
        unit.cargo = true;
    });
    battle.fire((0, 4), (32, 6, 100), Aim::Snap)?;
    assert_eq!(
        battle.notice,
        Notice::Drop,
        "HUD should report the package drop"
    );
    assert_eq!(
        battle.cue, "shot",
        "the package drop must retain the shot cue"
    );
    assert_eq!(
        battle.map.cache,
        battle.unit(4).ok_or("guard")?.pos,
        "package should fall at the guard"
    );
    Ok(())
}
