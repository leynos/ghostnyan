//! Check resource accounting and compartment damage across phase boundaries.
//! Bevy scenarios also verify that live phase orders use the coordination rules.
use rstest::rstest;

use super::{Aim, Battle, District, Notice, Order, Pos, Result as TestResult, Utility, Weapon};

#[rstest]
#[case(Aim::Rifle)]
#[case(Aim::Sensor)]
#[case(Aim::Drive)]
fn compartment_hit(#[case] aim: Aim) {
    let mut b = Battle::new(District::generate(1, 0).expect("test fixture generate"))
        .expect("test fixture new");
    b.aim = aim;
    let hp = b.unit(4).expect("guard").hp;
    let damage = b.forecast(4);
    b.fire((0, 4), (32, aim.armour(4), 100), aim)
        .expect("test fixture fire");
    let mut guard = b.unit(4).expect("guard");
    assert_eq!(damage, 30, "preview should account for component armour");
    assert_eq!(*aim.pool(&mut guard), 0, "standard hit disables {aim:?}");
    assert_eq!(guard.hp, hp, "excess damage must not spill");
}

#[test]
fn lock_and_contact() {
    let mut b = Battle::new(District::generate(1, 0).expect("test fixture generate"))
        .expect("test fixture new");
    let target = Pos(-2, 3, 0);
    b.edit(4, |u| u.pos = target);
    b.edit(0, |u| u.heat = 82);
    b.act(target).expect("test fixture act");
    b.utility(Utility::Vent).expect("use utility");
    assert!(
        matches!(b.preview(target), Order::Denied(_)),
        "vent cannot bypass a lock"
    );
    b.output = Weapon::Pistol;
    b.act(target).expect("test fixture act");
    b.edit(0, |u| u.rounds = 0);
    b.output = Weapon::Baton;
    b.act(target).expect("test fixture act");
    let actor = b.unit(0).expect("scout");
    assert_eq!(
        (actor.heat, actor.ap, actor.rounds),
        (65, 15, 0),
        "two unpowered attacks during lock"
    );
    assert!(actor.locked, "unpowered attacks do not clear a lock");
    b.end().expect("test fixture end");
    assert!(!b.unit(0).expect("scout").locked, "cooled under 60");
}

#[test]
fn reserved_points_cannot_cool() {
    let mut b = Battle::new(District::generate(1, 0).expect("test fixture generate"))
        .expect("test fixture new");
    for i in 4..7 {
        b.edit(i, |u| u.hp = 0);
    }
    b.edit(0, |u| u.heat = 80);
    b.utility(Utility::Guard).expect("use utility");
    b.end().expect("test fixture end");
    assert_eq!(
        b.unit(0).expect("scout").heat,
        45,
        "only 80 AP for rest, then passive cooling"
    );
}

#[test]
fn replay_choices() {
    let mut b = Battle::new(District::generate(2, 0).expect("test fixture generate"))
        .expect("test fixture new");
    b.record();
    b.select(2);
    let Order::Walk(expected) = b.preview(b.map.cache) else {
        panic!("package route should be walkable");
    };
    let origin = b.unit(2).expect("scout").pos;
    let route = b
        .act(b.map.cache)
        .expect("test fixture act")
        .expect("accepted route missing");
    assert_eq!(
        route, expected,
        "execution should return every previewed path edge"
    );
    assert_eq!(
        route.steps.first(),
        Some(&origin),
        "the animation route must start at the actor's feet"
    );
    b.end().expect("test fixture end");
    b.act(super::EXIT).expect("test fixture act");
    let mut tape = b.tape.take().expect("missing recording");
    assert_eq!(
        tape.frames.len(),
        6,
        "move, phase boundary, three defenders and return"
    );
    let replay = tape.replay().expect("test fixture replay");
    assert_eq!(
        replay.status,
        super::Status::Won,
        "replay should reach extraction"
    );
    tape.frames.pop();
    assert!(tape.replay().is_err(), "truncation must be detected");
}

#[test]
fn carrier_drop_preserves_shot_cue() {
    let mut battle = Battle::new(District::generate(1, 0).expect("test fixture generate"))
        .expect("test fixture new");
    battle.record();
    battle.edit(4, |unit| {
        unit.hp = 1;
        unit.cargo = true;
    });
    battle
        .fire((0, 4), (32, 6, 100), Aim::Snap)
        .expect("test fixture fire");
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
        battle.unit(4).expect("guard").pos,
        "package should fall at the guard"
    );
}

#[test]
fn retracted_winner() {
    let mut b = Battle::new(District::generate(1, 0).expect("test fixture generate"))
        .expect("test fixture new");
    b.edit(4, |u| u.pos = Pos(-2, 3, 0));
    assert_eq!(
        b.choose(4).expect("complete fixture operation"),
        super::Intent::Shoot(0),
        "visible target should win"
    );
    b.edit(4, |u| {
        u.gun = 0;
        u.drive = 0;
        u.sensor = 0;
    });
    assert_eq!(
        b.choose(4).expect("complete fixture operation"),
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
    b.utility(Utility::Guard).expect("reserve reaction AP");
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
    let mut b = Battle::new(District::generate(18, 0).expect("test fixture generate"))
        .expect("test fixture new");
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
        b.act(hidden).expect("complete fixture operation").is_none(),
        "the real guard blocks execution"
    );
    assert_eq!(
        before,
        b.unit(0),
        "blocked route must leave position and AP intact"
    );
}

#[test]
fn unseen_guard_is_absent_from_picker_and_render() {
    let hidden = Pos(-2, 3, 0);
    let mut game = super::super::Game::start(18, 0, false).expect("test fixture start");
    game.battle.edit(4, |unit| unit.pos = hidden);
    game.battle.smoke = Some(hidden);
    assert!(
        game.battle.map.board.floor.contains(&hidden),
        "the hidden tile must be walkable"
    );
    assert!(
        !game.battle.observed().any(|(id, _)| id == 4),
        "smoke must hide the guard from the squad"
    );

    let mut without_guard = super::super::Game::start(18, 0, false).expect("test fixture start");
    without_guard.battle.edit(4, |unit| {
        unit.pos = hidden;
        unit.hp = 0;
    });
    without_guard.battle.smoke = Some(hidden);
    game.prepare_frame(0).expect("test fixture prepare frame");
    without_guard
        .prepare_frame(0)
        .expect("test fixture prepare frame");
    assert!(
        game.draw(0).expect("complete fixture operation")
            == without_guard.draw(0).expect("complete fixture operation"),
        "rendering must not disclose a hidden actor"
    );

    let (x, y) = hidden.screen(0);
    game.point(Some((x, y)));
    assert_eq!(
        game.hover,
        Some(hidden),
        "the hidden floor remains selectable"
    );
    assert!(
        matches!(game.battle.preview(hidden), Order::Walk(_)),
        "the cursor must offer movement rather than a hidden target"
    );
    game.point(Some((x, y - 70)));
    assert_ne!(
        game.hover,
        Some(hidden),
        "the invisible body must not be pickable"
    );
    game.hover = without_guard.hover;
    game.battle.smoke = None;
    without_guard.battle.smoke = None;
    assert!(
        game.battle.observed().any(|(id, _)| id == 4),
        "the same guard must be visible when smoke clears"
    );
    game.prepare_frame(1).expect("test fixture prepare frame");
    without_guard
        .prepare_frame(1)
        .expect("test fixture prepare frame");
    assert!(
        game.draw(1).expect("complete fixture operation")
            != without_guard.draw(1).expect("complete fixture operation"),
        "a visible guard must change the rendered frame"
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
    scenario.with_world(|w| w.insert_non_send(b));
}

#[when("the shield loses its drive before commitment")]
fn immobilise(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let mut b = w.non_send_mut::<Battle>();
        b.begin().expect("start opposing phase");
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

#[when("the defenders complete the contested phase")]
fn finish_contested_phase(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| w.non_send_mut::<Battle>().end().expect("resolve phase"));
}

#[then("the shield keeps the contested tile")]
fn shield_wins(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let b = w.non_send::<Battle>();
        assert_eq!(
            b.unit(4).map(|u| u.pos),
            Some(Pos(1, 0, 0)),
            "the guard must yield its retreat to the supporting shield"
        );
        assert_eq!(
            b.unit(5).map(|u| u.pos),
            Some(Pos(2, 0, 0)),
            "the shield must occupy the claimed tile in the live phase"
        );
    });
}

#[scenario(path="examples/tenement/play/extraction.feature",index=3,harness=BevyHarness,attributes=BevyAttributePolicy)]
fn coordinated_phase() {}

mod impact;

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

impl Battle {
    /// Set up a lethal guard shot on the selected courier for presentation tests.
    pub(in crate::play) fn shoot_courier(&mut self) -> TestResult<Pos> {
        let pos = self.unit(0).ok_or("missing courier")?.pos;
        self.edit(0, |unit| {
            unit.cargo = true;
            unit.hp = 1;
        });
        self.fire((4, 0), (32, 0, 100), Aim::Snap)?;
        Ok(pos)
    }
}
