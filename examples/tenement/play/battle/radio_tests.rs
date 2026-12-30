//! Prove withdrawal of rifle choices and subsequent radio delivery.
use rstest_bdd_harness_bevy::{BevyAttributePolicy, BevyHarness, BevyScenario};
use rstest_bdd_macros::{given, scenario, then, when};

use super::{Aim, Battle, District, Weapon};

#[given("the shield can shoot Indigo")]
fn shield_sights(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    let mut b = Battle::new(District::tower(1, 0).expect("tenement")).expect("deployment");
    b.inspect_decisions();
    b.record();
    b.select(3);
    b.end().expect("first defender response");
    let first = b
        .decisions()
        .iter()
        .find(|d| d.slot == 5)
        .expect("shield selection");
    assert_eq!(
        first.chosen,
        super::Intent::Shoot(3),
        "shield must start by firing at Indigo"
    );
    assert_eq!(
        first.admitted.shoot, 4,
        "all four shots must be live before the change"
    );
    scenario.with_world(|w| w.insert_non_send(b));
}

#[when("Indigo disables the rifle")]
fn disable_shield(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let mut b = w.non_send_mut::<Battle>();
        let shield = b.unit(5).expect("shield present");
        b.aim = Aim::Rifle;
        b.output = Weapon::Surge;
        b.act(shield.pos).expect("component shot");
        let current = b.unit(5).expect("shield survives");
        assert_eq!(
            (current.gun, current.hp),
            (0, shield.hp),
            "only the rifle should break"
        );
        assert_eq!(
            b.goal(6),
            None,
            "loader must need a report before the order"
        );
        b.end().expect("second response");
    });
}

#[then("four shots disappear")]
fn disarmed_shield(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let b = w.non_send::<Battle>();
        let d = b
            .decisions()
            .iter()
            .find(|d| d.slot == 5 && d.turn == 2)
            .expect("shield acts again");
        assert_eq!(
            d.proposed.shoot, 4,
            "the four operatives must still be in sight"
        );
        assert_eq!(
            (d.removed.shoot, d.admitted.shoot),
            (4, 0),
            "every prior shot must be retracted"
        );
        assert!(!d.gun, "the gun capability must no longer be active");
    });
}

#[then("the shield reports to the loader")]
fn relay_report(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let b = w.non_send::<Battle>();
        assert!(
            b.decisions()
                .iter()
                .any(|d| d.slot == 5 && d.turn == 2 && d.chosen == super::Intent::Report(6)),
            "the shield should still be able to radio the loader"
        );
        let contact = b.unit(3).expect("Indigo should be standing").pos;
        assert_eq!(
            b.goal(6),
            Some(contact),
            "the order must leave the loader with the shield's contact"
        );
        let verified = b
            .tape
            .as_ref()
            .expect("orders")
            .replay()
            .expect("verified playback");
        assert_eq!(
            verified.unit(5),
            b.unit(5),
            "replay must preserve the broken rifle"
        );
        assert!(
            verified.decisions().is_empty(),
            "playback should use recorded decisions"
        );
    });
}

#[scenario(path="examples/tenement/play/extraction.feature",index=4,harness=BevyHarness,attributes=BevyAttributePolicy)]
fn shield_radio() {}
