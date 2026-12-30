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
fn selection_survives_phase_end(recorded: Result<Battle>) {
    let mut battle = recorded.expect("complete test operation");
    battle.select(2);
    battle.end().expect("test fixture end");
    let replay = battle
        .tape
        .expect("no tape")
        .replay()
        .expect("test fixture ok or");
    assert_eq!(
        replay.selected, 2,
        "a phase boundary must retain the selected scout"
    );
}

#[rstest]
fn replay_preserves_weapon_and_reserve(recorded: Result<Battle>) {
    let mut battle = recorded.expect("complete test operation");
    battle.select(3);
    battle.utility(Utility::Guard).expect("prepare guard");
    battle.aim = Aim::Aimed;
    battle.output = Weapon::Surge;
    let target = battle.unit(5).expect("shield");
    battle.act(target.pos).expect("test fixture act");
    let replay = battle
        .tape
        .expect("no tape")
        .replay()
        .expect("test fixture ok or");
    let actor = replay.unit(3).expect("operative");
    assert_eq!(
        (actor.ap, actor.reserve, actor.heat, actor.rounds),
        (70, 20, 35, 5),
        "replay must reserve and fire an aimed surge shot"
    );
    assert_eq!(replay.aim, Aim::Aimed, "replay must retain aim");
    assert_eq!(replay.output, Weapon::Surge, "replay must retain output");
    assert_eq!(
        replay.unit(5).expect("shield").hp,
        target.hp - 31,
        "a hit must account for frontal armour"
    );
}

#[test]
fn occupied_and_blocked_steps_are_illegal() {
    let mut board = Board::default();
    let [start, east, south, diagonal, up] = [
        Pos(0, 0, 0),
        Pos(1, 0, 0),
        Pos(0, 1, 0),
        Pos(1, 1, 0),
        Pos(1, 0, 1),
    ];
    board.floor.extend([start, east, south, diagonal, up]);
    board
        .link(start, up, crate::play::board::LinkKind::Ladder)
        .expect("test fixture link");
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
}

#[test]
fn notices_describe_pickup_and_victory() {
    let battle = recorded().expect("recorded district");
    assert_eq!(
        Notice::Pickup.describe(&battle),
        "Package secure  /  Return to EXIT",
        "pickup must explain the return trip"
    );
    assert_eq!(
        Notice::Win.describe(&battle),
        "Extraction complete",
        "victory must confirm extraction"
    );
}
