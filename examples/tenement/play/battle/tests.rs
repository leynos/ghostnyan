//! Check resource accounting and compartment damage across phase boundaries.
use rstest::rstest;

use super::{Aim, Battle, District, Order, Pos, Weapon};

#[rstest]
#[case(Aim::Rifle)]
#[case(Aim::Sensor)]
#[case(Aim::Drive)]
fn compartment_hit(#[case] aim: Aim) {
    let mut b = Battle::new(District::generate(1, 0).expect("generate compact map"))
        .expect("deploy test squad");
    b.aim = aim;
    let hp = b.unit(4).expect("guard").hp;
    let damage = b.forecast(4);
    b.fire((0, 4), (32, aim.armour(4), 100), aim)
        .expect("fire weapon");
    let mut guard = b.unit(4).expect("guard");
    assert_eq!(damage, 30, "preview should account for component armour");
    assert_eq!(*aim.pool(&mut guard), 0, "standard hit disables {aim:?}");
    assert_eq!(guard.hp, hp, "excess damage must not spill");
}

#[test]
fn lock_and_contact() {
    let mut b = Battle::new(District::generate(1, 0).expect("generate compact map"))
        .expect("deploy test squad");
    let target = Pos(-2, 3, 0);
    b.edit(4, |u| u.pos = target);
    b.edit(0, |u| u.heat = 82);
    b.act(target).expect("resolve order");
    b.utility(crate::play::Utility::Vent);
    assert!(
        matches!(b.preview(target), Order::Denied(_)),
        "vent cannot bypass a lock"
    );
    b.output = Weapon::Pistol;
    b.act(target).expect("resolve order");
    b.edit(0, |u| u.rounds = 0);
    b.output = Weapon::Baton;
    b.act(target).expect("resolve order");
    let actor = b.unit(0).expect("scout");
    assert_eq!(
        (actor.heat, actor.ap, actor.rounds),
        (65, 15, 0),
        "two unpowered attacks during lock"
    );
    assert!(actor.locked, "unpowered attacks do not clear a lock");
    b.end().expect("resolve opposing phase");
    assert!(!b.unit(0).expect("scout").locked, "cooled under 60");
}

#[test]
fn reserved_points_cannot_cool() {
    let mut b = Battle::new(District::generate(1, 0).expect("generate compact map"))
        .expect("deploy test squad");
    for i in 4..7 {
        b.edit(i, |u| u.hp = 0);
    }
    b.edit(0, |u| u.heat = 80);
    b.utility(crate::play::Utility::Guard);
    b.end().expect("resolve opposing phase");
    assert_eq!(
        b.unit(0).expect("scout").heat,
        45,
        "only 80 AP for rest, then passive cooling"
    );
}

#[test]
fn replay_choices() {
    let mut b = Battle::new(District::generate(2, 0).expect("generate compact map"))
        .expect("deploy test squad");
    b.record();
    b.select(2);
    let route = b
        .act(b.map.cache)
        .expect("resolve order")
        .expect("accepted route missing");
    assert_eq!(
        route.steps.last(),
        Some(&b.map.cache),
        "animation should use the accepted path"
    );
    b.end().expect("resolve opposing phase");
    b.act(super::EXIT).expect("resolve order");
    let mut tape = b.tape.take().expect("missing recording");
    assert_eq!(
        tape.frames.len(),
        6,
        "move, phase boundary, three defenders and return"
    );
    let replay = tape.replay().expect("replay the recorded orders");
    assert_eq!(
        replay.status,
        super::Status::Won,
        "replay should reach extraction"
    );
    tape.frames.pop();
    assert!(tape.replay().is_err(), "truncation must be detected");
}

#[test]
fn retracted_winner() {
    let mut b = Battle::new(District::generate(1, 0).expect("generate compact map"))
        .expect("deploy test squad");
    b.edit(4, |u| u.pos = Pos(-2, 3, 0));
    assert_eq!(
        b.choose(4).expect("choose militia action"),
        super::Intent::Shoot(0),
        "visible target should win"
    );
    b.edit(4, |u| {
        u.gun = 0;
        u.drive = 0;
        u.sensor = 0;
    });
    assert_eq!(
        b.choose(4).expect("choose militia action"),
        super::Intent::Wait,
        "stale shot must retract"
    );
}

use rstest_bdd_harness_bevy::{BevyAttributePolicy, BevyHarness, BevyScenario};
use rstest_bdd_macros::{given, scenario, then, when};

#[given("a wounded guard facing a reserved carbine")]
fn ambush(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    let mut b = Battle::new(District::generate(1, 0).expect("map")).expect("deployment");
    b.edit(4, |u| {
        u.hp = 1;
        u.drive = 0;
        u.pos = Pos(-2, 3, 0);
    });
    for i in 5..7 {
        b.edit(i, |u| u.hp = 0);
    }
    b.utility(super::Utility::Guard);
    assert_eq!(
        b.choose(4).expect("decision"),
        super::Intent::Shoot(0),
        "must attempt to shoot"
    );
    scenario.with_world(|w| w.insert_non_send(b));
}

#[when("the guard commits a shot")]
fn engage(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let mut b = w.non_send_mut::<Battle>();
        b.watch();
        b.end().expect("resolve");
    });
}

#[then("only the reaction consumes a roll")]
fn stopped(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let b = w.non_send::<Battle>();
        assert_eq!(b.unit(4).map(|u| u.hp), Some(0), "snapshot should kill");
        assert_eq!(
            b.random, 1_013_904_223,
            "the cancelled shot must never roll"
        );
        assert_eq!(b.unit(0).map(|u| u.rounds), Some(5), "reserve fires once");
    });
}

#[scenario(path="examples/tenement/play/extraction.feature",index=1,harness=BevyHarness,attributes=BevyAttributePolicy)]
fn interruption() {}

#[test]
fn unseen_guard_is_not_a_target() {
    let mut b = Battle::new(District::generate(18, 0).expect("generate compact map"))
        .expect("deploy test squad");
    let hidden = Pos(-2, 3, 0);
    b.edit(4, |u| u.pos = hidden);
    b.smoke = Some(hidden);
    assert!(!b.sees(b.map.crew[0], hidden), "smoke must hide the guard");
    assert!(
        matches!(b.preview(hidden), Order::Walk(_)),
        "preview must match an empty tile"
    );
    let before = b.unit(0);
    assert!(
        b.act(hidden).expect("resolve blocked approach").is_none(),
        "the real guard blocks execution"
    );
    assert_eq!(
        before,
        b.unit(0),
        "blocked route must leave position and AP intact"
    );
}

#[given("a guard and a shield sharing one approach")]
fn contested(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    let mut b = Battle::new(District::generate(1, 0).expect("map")).expect("match");
    b.map.board.floor = (0..4).map(|x| Pos(x, 0, 0)).collect();
    b.map.board.cover.clear();
    for i in [1, 2, 3, 6] {
        b.edit(i, |u| u.hp = 0);
    }
    b.edit(0, |u| u.pos = Pos(0, 0, 0));
    b.edit(4, |u| {
        u.pos = Pos(1, 0, 0);
        u.hp = 15;
    });
    b.edit(5, |u| u.pos = Pos(3, 0, 0));
    b.begin();
    scenario.with_world(|w| w.insert_non_send(b));
}

#[when("the shield loses its drive before commitment")]
fn immobilise(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let mut b = w.non_send_mut::<Battle>();
        let tile = super::Intent::Step(Pos(2, 0, 0));
        assert_eq!(b.choose(4).expect("guard"), tile, "guard wants to withdraw");
        assert_eq!(b.choose(5).expect("shield"), tile, "shield wants to cover");
        assert_ne!(b.coordinated(4).expect("grant"), tile, "yield to shield");
        b.edit(5, |u| u.drive = 0);
        let action = b.coordinated(4).expect("replan");
        b.resolve(4, action).expect("commit");
    });
}

#[then("the guard can withdraw into the released tile")]
fn released(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let b = w.non_send::<Battle>();
        assert_eq!(
            b.unit(4).map(|u| u.pos),
            Some(Pos(2, 0, 0)),
            "new grant should allow retreat"
        );
    });
}

#[scenario(path="examples/tenement/play/extraction.feature",index=2,harness=BevyHarness,attributes=BevyAttributePolicy)]
fn coordination() {}

#[test]
fn replay_prefix() {
    let b = crate::play::matches::run(2, 0).expect("run script");
    let log = b.tape.as_ref().expect("no tape");
    let after = log.through(1).expect("replay to frame");
    let mut response = log.through(7).expect("replay to frame");
    assert_eq!(response.defender, Some(5), "first defender has acted");
    assert!(
        response.resolve(4, super::Intent::Wait).is_err(),
        "cannot act twice"
    );
    assert!(
        matches!(response.preview(super::EXIT), Order::Denied(_)),
        "player cannot interrupt replay"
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

#[then("the cancelled shot is absent from the visible sequence")]
fn visible_interrupt(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let actions = w.non_send_mut::<Battle>().take_events();
        let shooters = actions
            .iter()
            .filter_map(|event| match event.action {
                super::Action::Attack(shot) => shot.origin.map(|p| p.0),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(shooters, [0], "only the operative fires");
    });
}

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

#[scenario(path="examples/tenement/play/extraction.feature",index=3,harness=BevyHarness,attributes=BevyAttributePolicy)]
fn shield_radio() {}
