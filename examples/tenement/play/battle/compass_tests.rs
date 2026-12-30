//! Exercise the turn through the same Bevy world as the player's commands.
use rstest_bdd_harness_bevy::{BevyAttributePolicy, BevyHarness, BevyScenario};
use rstest_bdd_macros::{given, scenario, then, when};

use super::{Battle, District, Spin, Turn, Utility};

#[given("Onyx has reserved a snapshot")]
fn ready(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    let mut battle = Battle::new(District::tower(1, 0).expect("tenement")).expect("deploy");
    battle.record();
    battle
        .utility(Utility::Guard)
        .expect("reserve guard reaction");
    scenario.with_world(|world| world.insert_non_send(battle));
}

#[when("she turns anticlockwise across east")]
fn rotate(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|world| {
        let mut battle = world.non_send_mut::<Battle>();
        assert_eq!(
            battle.unit(0).expect("Onyx").bearing.index(),
            0,
            "start facing east"
        );
        battle.turn_in_place(Turn::default().advance(Spin::Anticlockwise));
    });
}

#[then("she faces north-east with 99 AP and 20 in reserve")]
fn guard(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|world| {
        let unit = world.non_send::<Battle>().unit(0).expect("Onyx");
        assert_eq!(
            (unit.bearing.index(), unit.ap, unit.reserve),
            (7, 99, 20),
            "a turn cannot dip into the reserve"
        );
    });
}

#[then("replay holds the new direction")]
fn replay(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|world| {
        let battle = world.non_send::<Battle>();
        let after = battle
            .tape
            .as_ref()
            .expect("two orders")
            .replay()
            .expect("replay");
        assert_eq!(
            after.unit(0),
            battle.unit(0),
            "turn and reserve must survive playback"
        );
    });
}

#[scenario(path="examples/tenement/play/extraction.feature",name="Turn to cover the stair",harness=BevyHarness,attributes=BevyAttributePolicy)]
fn stair_watch() {}
