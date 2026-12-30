//! Deliberate turns share action points, observer events and the replay tape.
use proptest::prelude::*;
use rstest::rstest;

use super::{Battle, District, Notice, Rejection, Spin, Turn, Utility};

fn fresh() -> Battle {
    let mut battle = Battle::new(District::tower(1, 0).expect("tenement")).expect("roster");
    battle.record();
    battle
}

fn rotate(steps: i32) -> Turn {
    let direction = if steps < 0 {
        Spin::Anticlockwise
    } else {
        Spin::Clockwise
    };
    (0..steps.abs()).fold(Turn::default(), |t, _| t.advance(direction))
}

#[rstest]
fn price_and_replay(#[values(-4, -3, -2, -1, 1, 2, 3, 4, 7, -7)] steps: i32) {
    let mut b = fresh();
    let turn = rotate(steps);
    let initial = b.unit(0).expect("Onyx");
    let facing = b.turn_preview(turn).expect("affordable");
    assert_eq!(initial, b.unit(0).expect("Onyx"), "preview must be free");
    assert_eq!(
        facing.index(),
        steps.rem_euclid(8).cast_unsigned(),
        "rotate from east"
    );
    b.watch();
    b.turn_in_place(turn);
    let after = b.unit(0).expect("Onyx");
    assert_eq!(after.bearing, facing, "hold orientation");
    let cost = steps.rem_euclid(8).min((-steps).rem_euclid(8));
    assert_eq!(after.ap, 100 - cost, "pay the shortest turn");
    assert_eq!(b.notice, Notice::Turned(turn), "announce the actual order");
    assert_eq!(b.take_events().len(), 1, "publish one visible action");
    let tape = b.tape.expect("tape");
    assert_eq!(tape.len(), 1, "one commit");
    assert_eq!(
        tape.replay().expect("replay").unit(0),
        Some(after),
        "keep bearing and AP"
    );
}

#[test]
fn reject_without_spending_reserved_points() {
    let mut b = fresh();
    b.edit(0, |u| u.ap = 21);
    b.utility(Utility::Guard).expect("reserve guard reaction");
    let initial = b.unit(0).expect("Onyx");
    assert_eq!(initial.reserve, 20, "one AP left outside the reserve");
    b.watch();
    b.turn_in_place(rotate(2));
    assert_eq!(
        b.notice,
        Notice::Denied(Rejection::Ap),
        "do not spend the reaction"
    );
    assert_eq!(b.unit(0), Some(initial), "no unconfirmed turn");
    assert!(b.take_events().is_empty(), "no movement on rejection");
    b.turn_in_place(rotate(-1));
    assert_eq!(
        b.unit(0).expect("Onyx").ap,
        20,
        "use the last unreserved point"
    );
    b.begin().expect("end player phase");
    b.turn_in_place(rotate(1));
    assert_eq!(
        b.notice,
        Notice::Denied(Rejection::Ended),
        "only turn during player phase"
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(40))]
    #[test]
    fn free_preview_history(steps in prop::collection::vec(-12_i32..13, 1..40)) {
        let mut b = Battle::new(District::generate(2, 0).expect("estate")).expect("deploy");
        b.record();
        let (mut facing, mut ap, mut accepted) = (0_i32, 100, 0);
        for count in steps {
            let step = count.rem_euclid(8);
            let price = step.min(8-step);
            let before = b.unit(0);
            let turn = rotate(count);
            let legal = b.turn_preview(turn).is_ok();
            prop_assert_eq!(b.unit(0), before, "preview mutated resources");
            prop_assert_eq!(legal, price > 0 && price <= ap, "preview disagrees with budget");
            b.turn_in_place(turn);
            if legal {
                facing = (facing + step).rem_euclid(8);
                ap -= price;
                accepted += 1;
            }
            let u = b.unit(0).expect("Onyx");
            prop_assert_eq!((u.ap, u.bearing.index()), (ap, facing.cast_unsigned()), "cost or direction drift");
        }
        let tape = b.tape.as_ref().expect("record");
        prop_assert_eq!(tape.len(), accepted, "reject zero and unaffordable turns");
        prop_assert_eq!(tape.replay().expect("replay").unit(0), b.unit(0), "replay all accepted turns");
    }
}
