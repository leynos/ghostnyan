//! Exercise local sight and radio lifetimes through the Bevy scenario harness.
use rstest_bdd_harness_bevy::{BevyAttributePolicy, BevyHarness, BevyScenario};
use rstest_bdd_macros::{given, scenario, then, when};

use super::{Battle, District, Intent, Pos, SWITCH, Utility};

const LAST: Pos = Pos(2, 0, 0);
const GUARD: Pos = Pos(0, 0, 0);
const CORNER: Pos = Pos(2, 1, 0);

#[given("a guard can shoot the scout in a corridor")]
fn corridor(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    let mut battle = Battle::new(District::generate(18, 0).expect("district")).expect("deployment");
    battle.map.board.floor = [GUARD, Pos(1, 0, 0), LAST, CORNER].into();
    battle.map.board.cover = [Pos(1, 1, 0)].into();
    battle.map.board.links.clear();
    for i in [1, 2, 3, 5, 6] {
        battle.edit(i, |u| u.hp = 0);
    }
    battle.edit(0, |u| u.pos = LAST);
    battle.edit(4, |u| u.pos = GUARD);
    battle.observe();
    assert_eq!(
        battle.choose(4).expect("decision"),
        Intent::Shoot(0),
        "the scout starts exposed"
    );
    scenario.with_world(|w| w.insert_non_send(battle));
}

#[when("the scout turns behind cover")]
fn corner(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let mut battle = w.non_send_mut::<Battle>();
        battle.act(CORNER).expect("legal move").expect("route");
        assert!(
            battle.sightings(GUARD).is_empty(),
            "cover must hide the scout"
        );
    });
}

#[then("the guard investigates her last visible position")]
fn search(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let mut battle = w.non_send_mut::<Battle>();
        assert_eq!(battle.goal(4), Some(LAST), "do not follow the hidden turn");
        assert_eq!(
            battle.choose(4).expect("decision"),
            Intent::Step(Pos(1, 0, 0)),
            "investigate the corridor"
        );
    });
}

#[scenario(path="examples/tenement/play/battle/knowledge.feature",index=0,harness=BevyHarness,attributes=BevyAttributePolicy)]
fn sight_loss() {}

#[given("the guard has sent a report to the shield")]
fn report(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    let mut battle = Battle::new(District::generate(18, 0).expect("district")).expect("deployment");
    battle.edit(4, |u| u.pos = Pos(-2, 3, 0));
    battle.edit(5, |u| u.pos = Pos(-1, -2, 0));
    battle.begin().expect("start reported phase");
    assert_eq!(battle.recipient(4), Some(5), "the shield must be reachable");
    battle.resolve(4, Intent::Report(5)).expect("radio order");
    let delivered = battle.contacts[5].expect("delivered report");
    battle.resolve(5, Intent::Wait).expect("shield handover");
    battle.resolve(6, Intent::Wait).expect("loader handover");
    scenario.with_world(|w| w.insert_non_send((battle, delivered)));
}

type Delivery = (Battle, super::intel::Contact);

#[when("the radio loses power")]
fn disconnect(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let mut delivery = w.non_send_mut::<Delivery>();
        let battle = &mut delivery.0;
        let neighbour = battle
            .map
            .board
            .edges(SWITCH, &super::Cells::new())
            .map(|(position, _)| position)
            .find(|position| !battle.living().any(|(_, unit)| unit.pos == *position))
            .expect("unoccupied switch approach");
        battle.edit(2, |unit| unit.pos = neighbour);
        battle.select(2);
        battle.utility(Utility::Smoke).expect("deploy smoke");
        battle
            .act(SWITCH)
            .expect("power cut command")
            .expect("switch route");
        assert!(battle.offline, "the switch command cuts radio power");
    });
}

#[then("the report survives but cannot be renewed")]
fn expiry(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let mut delivery = w.non_send_mut::<Delivery>();
        let (battle, old) = &mut *delivery;
        assert_eq!(
            battle.contacts[5],
            Some(*old),
            "preserve the original report"
        );
        battle.turn += 3;
        battle.observe();
        battle.begin().expect("start next phase");
        battle
            .resolve(4, Intent::Report(5))
            .expect("failed radio order");
        assert_eq!(battle.goal(5), None, "no renewal after expiry");
    });
}

#[scenario(path="examples/tenement/play/battle/knowledge.feature",index=1,harness=BevyHarness,attributes=BevyAttributePolicy)]
fn link_failure() {}

impl Battle {
    /// Compare every Bevy extraction frame with the same headless inputs.
    pub(in crate::play) fn check_extraction_replay(&self) {
        let observed = self.tape.as_ref().expect("missing Bevy recording");
        let mut direct = Self::new(District::generate(2, 0).expect("test fixture generate"))
            .expect("test fixture new");
        direct.record();
        direct.select(2);
        direct.act(direct.map.cache).expect("test fixture act");
        direct.end().expect("test fixture end");
        direct.act(super::EXIT).expect("test fixture act");
        let expected = direct.tape.expect("missing headless recording");
        assert_eq!(
            observed.frames, expected.frames,
            "order, AP, heat, rolls, contacts and outcomes must match at each step"
        );
        assert_eq!(
            observed
                .replay()
                .expect("complete fixture operation")
                .status,
            direct.status,
            "replayed result differs"
        );
    }
}
