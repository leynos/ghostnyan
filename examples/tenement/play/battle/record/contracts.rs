//! Replay public orders and reject a recorder that loses the active operative.
use rstest::{fixture, rstest};

use super::{Aim, Battle, District, Notice, Pos, Result, Utility, Weapon};
use crate::play::board::{Board, Cells};

#[fixture]
fn recorded() -> Result<Battle> {
    let mut battle = Battle::new(District::generate(2, 0)?)?;
    battle.record();
    Ok(battle)
}

#[rstest]
fn selection_survives_phase_end(recorded: Result<Battle>) -> Result<()> {
    let mut battle = recorded?;
    battle.select(2);
    battle.end()?;
    let replay = battle.tape.ok_or("no tape")?.replay()?;
    assert_eq!(
        replay.selected, 2,
        "a phase boundary must retain the selected scout"
    );
    Ok(())
}

#[rstest]
fn replay_preserves_weapon_and_reserve(recorded: Result<Battle>) -> Result<()> {
    let mut battle = recorded?;
    battle.select(3);
    battle.utility(Utility::Guard)?;
    battle.aim = Aim::Aimed;
    battle.output = Weapon::Surge;
    let target = battle.unit(5).ok_or("shield")?;
    battle.act(target.pos)?;
    let replay = battle.tape.ok_or("no tape")?.replay()?;
    let actor = replay.unit(3).ok_or("operative")?;
    assert_eq!(
        (actor.ap, actor.reserve, actor.heat, actor.rounds),
        (70, 20, 35, 5),
        "replay must reserve and fire an aimed surge shot"
    );
    assert_eq!(replay.aim, Aim::Aimed, "replay must retain aim");
    assert_eq!(replay.output, Weapon::Surge, "replay must retain output");
    assert_eq!(
        replay.unit(5).ok_or("shield")?.hp,
        target.hp - 31,
        "a hit must account for frontal armour"
    );
    Ok(())
}

#[test]
fn occupied_and_blocked_steps_are_illegal() -> Result<()> {
    let mut board = Board::default();
    let [start, east, south, diagonal, up] = [
        Pos(0, 0, 0),
        Pos(1, 0, 0),
        Pos(0, 1, 0),
        Pos(1, 1, 0),
        Pos(1, 0, 1),
    ];
    board.floor.extend([start, east, south, diagonal, up]);
    board.link(start, up, crate::play::board::LinkKind::Ladder)?;
    let empty = Cells::new();
    for next in [east, diagonal, up] {
        assert!(
            board.can_step(start, next, &empty),
            "clear edge to {next:?} must be legal"
        );
        assert!(
            !board.can_step(start, next, &Cells::from([next])),
            "occupancy blocks {next:?}"
        );
    }
    board.floor.remove(&east);
    assert!(
        !board.can_step(start, diagonal, &empty),
        "a diagonal may not cut a missing corner"
    );
    Ok(())
}

#[test]
fn notices_describe_pickup_and_victory() {
    assert_eq!(
        Notice::Pickup.text(),
        "Package secure  /  Return to EXIT",
        "pickup must explain the return trip"
    );
    assert_eq!(
        Notice::Win.text(),
        "Extraction complete",
        "victory must confirm extraction"
    );
}
