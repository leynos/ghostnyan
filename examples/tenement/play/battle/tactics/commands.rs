//! Check generated legal histories before another defender choice can repair the relation.

use proptest::prelude::*;
use rstest::rstest;

use super::{Aim, Battle, District, Order, SWITCH, Weapon, assert_replayed_relation};
use crate::play::battle::{Notice, Rejection, Utility};

#[test]
fn every_defender_phase_transition_publishes_and_replays_current_facts() -> super::Result<()> {
    let mut battle = Battle::new(District::generate(2, 0)?)?;
    battle.record();
    battle.begin()?;
    assert_replayed_relation(&battle)?;
    for actor in 4..7 {
        let intent = battle.coordinated(actor)?;
        battle.resolve(actor, intent)?;
        assert_replayed_relation(&battle)?;
    }
    Ok(())
}

#[rstest]
#[case::no_heat(Utility::Vent)]
#[case::full_health(Utility::Heal)]
#[case::full_magazine(Utility::Reload)]
fn rejected_utility_records_notice_without_regenerating_offers(
    #[case] utility: Utility,
) -> crate::Result<()> {
    let mut battle = Battle::new(District::generate(2, 0)?)?;
    battle.record();
    let before = battle.work;
    let enabled = battle.tactics.facts.enabled.clone();
    let offers = battle.tactics.facts.offers.clone();
    let active = battle.tactics.active.clone();
    battle.utility(utility)?;
    assert_eq!(
        battle.notice,
        Notice::Denied(Rejection::Unavailable),
        "the initial {utility:?} order must be rejected"
    );
    assert_eq!(battle.work, before, "rejection must spend no planning work");
    assert_eq!(battle.tactics.facts.enabled, enabled, "keep capabilities");
    assert_eq!(battle.tactics.facts.offers, offers, "keep offers");
    assert_eq!(battle.tactics.active, active, "keep eligible actions");
    assert_eq!(
        battle.tape.as_ref().ok_or("missing tape")?.len(),
        1,
        "record the denial"
    );
    assert_replayed_relation(&battle)
}

#[test]
fn utility_refresh_counts_defender_routes_outside_decision_calls() -> super::Result<()> {
    let mut battle = super::exposed_guard(21, 24)?;
    battle.edit(4, |guard| guard.gun = 0);
    let mut expected = 0;
    for actor in (4..7).filter(|&slot| battle.online(slot)) {
        let unit = battle.unit(actor).ok_or("missing defender")?;
        expected += battle.opportunities(actor, unit)?.2;
    }
    assert!(
        expected > 0,
        "fixture must request at least one defender route"
    );
    let before = battle.work.routes;
    battle.utility(Utility::Guard)?;
    assert_eq!(
        battle.work.routes - before,
        expected,
        "count routes requested by consequence refresh"
    );
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(16))]
    #[test]
    fn sensor_and_power_transitions_replay_after_generated_orders(
        guard_slots in prop::collection::vec(0_usize..2, 1..7),
    ) {
        let mut battle = Battle::new(District::generate(2, 0).expect("map"))
            .expect("deployment");
        battle.record();
        for slot in guard_slots {
            battle.select(slot);
            let prior_generated = battle.work.generated;
            battle.utility(Utility::Guard).expect("legal reserve order");
            let expected=super::expected_facts(&battle).expect("independent offers").offers.len();
            prop_assert!(expected>1, "guard must exercise multiple offers");
            prop_assert_eq!(battle.work.generated - prior_generated, expected);
            assert_replayed_relation(&battle).expect("reserve command relation");
        }

        battle.select(3);
        battle.aim = Aim::Sensor;
        battle.output = Weapon::Surge;
        let shield = battle.unit(5).expect("shield").pos;
        let sensor_shot = matches!(battle.preview(shield), Order::Shoot { .. });
        prop_assert!(sensor_shot, "shield sensor shot must be legal");
        battle.act(shield).expect("legal sensor shot");
        prop_assert_eq!(battle.unit(5).expect("shield").sensor, 0);
        assert_replayed_relation(&battle).expect("sensor command relation");

        battle.select(2);
        prop_assert!(matches!(battle.preview(SWITCH), Order::Walk(_)));
        battle.act(SWITCH).expect("legal power command");
        prop_assert!(battle.offline);
        assert_replayed_relation(&battle).expect("power command relation");
        prop_assert!(!battle.tactics.facts.enabled.iter().any(|row| row.0 == 6));

        battle.select(0);
        battle.utility(Utility::Smoke).expect("legal smoke order");
        assert_replayed_relation(&battle).expect("smoke command relation");
    }
}

/// Neither selection nor rejection changes a defender input.
#[test]
fn uncommitted_targets_generate_no_offers() -> super::Result<()> {
    let mut battle = Battle::new(District::generate(2, 0)?)?;
    let before = battle.work.generated;
    assert!(before > 1, "this board must expose several offers");
    let ally = battle.unit(1).ok_or("missing ally")?.pos;
    assert!(
        matches!(battle.preview(ally), Order::Select(1)),
        "select a friendly unit"
    );
    battle.act(ally)?;
    let outside = super::Pos(99, 99, 0);
    assert!(
        matches!(battle.preview(outside), Order::Denied(_)),
        "outside the board"
    );
    battle.act(outside)?;
    assert_eq!(
        battle.work.generated, before,
        "unchanged inputs must not rebuild the relation"
    );
    Ok(())
}
