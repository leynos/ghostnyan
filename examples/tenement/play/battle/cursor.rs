//! Verify legal replay prefixes and reject out-of-order defender commands.
use super::{Battle, District, Intent, Order, Pos, Rejection};

#[test]
fn replay_prefix() {
    let b = crate::play::matches::run(2, 0).expect("test fixture run");
    let log = b.tape.as_ref().expect("no tape");
    let after = log.through(1).expect("test fixture through");
    let mut response = log.through(7).expect("test fixture through");
    assert_eq!(response.defender, Some(5), "first defender has acted");
    assert!(
        response.resolve(4, Intent::Wait).is_err(),
        "cannot act twice"
    );
    response.select(2);
    response.edit(2, |unit| unit.ap = 100);
    let mut unlocked = log.through(7).expect("test fixture through");
    unlocked.select(2);
    unlocked.edit(2, |unit| unit.ap = 100);
    unlocked.defender = None;
    let destination = unlocked
        .map
        .board
        .edges(unlocked.unit(2).expect("scout").pos, &unlocked.known(2))
        .map(|(pos, _)| pos)
        .find(|pos| matches!(unlocked.preview(*pos), Order::Walk(_)))
        .expect("no affordable control move");
    assert!(
        matches!(unlocked.preview(destination), Order::Walk(_)),
        "the same move must be valid without the phase lock"
    );
    assert_eq!(
        response.preview(destination),
        Order::Denied(Rejection::Ended),
        "the defender phase must reject a viable player move"
    );
    let before = response.unit(2);
    response.act(destination).expect("test fixture act");
    assert_eq!(
        response.unit(2),
        before,
        "the rejected move must spend no AP"
    );
    assert!(
        after.unit(2).is_some_and(|u| u.cargo),
        "decision one picks up the cache"
    );
    assert!(
        log.through(log.frames.len() + 1).is_err(),
        "missing frame cannot be replayed"
    );
    assert!(b.work.pruned > 0, "a legal shot should bound movement");
    assert_eq!(b.work.regret, 0, "exact mode must match exhaustive search");
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(32))]
    #[test]
    fn defender_phase_cursor_rejects_repeats_and_reordering(
        attempts in proptest::collection::vec((4_usize..7, 0_u8..4), 0..12)
    ) {
        let mut battle = Battle::new(District::generate(2, 0).expect("valid mission"))
            .expect("battle");
        battle.begin().expect("start defender phase");
        for (slot, kind) in attempts {
            let expected = battle.defender;
            let intent = match kind {
                0 => Intent::Wait,
                1 => Intent::Report(5),
                2 => Intent::Shoot(usize::MAX),
                _ => Intent::Step(Pos(99, 99, 0)),
            };
            let result = battle.resolve(slot, intent);
            proptest::prop_assert_eq!(result.is_ok(), expected == Some(slot));
            let next = if expected == Some(slot) { (slot < 6).then_some(slot + 1) } else { expected };
            proptest::prop_assert_eq!(battle.defender, next);
        }
        while let Some(slot) = battle.defender {
            battle.resolve(slot, Intent::Wait).expect("legal suffix");
        }
        proptest::prop_assert_eq!(battle.turn, 2);
        proptest::prop_assert!(battle.resolve(6, Intent::Wait).is_err());
    }
}
