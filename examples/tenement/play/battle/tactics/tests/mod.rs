//! Check incremental candidates and retreat decisions at health boundaries.

use proptest::prelude::*;
use rstest::rstest;

use super::{BTreeSet, Battle, Facts, Intent, Pos, Result, Tactics};
use crate::play::{
    battle::{Aim, Order, Weapon},
    district::{District, SWITCH},
};

fn expected_facts(battle: &Battle) -> Result<Facts> {
    let mut facts = Facts::default();
    for actor in (4..7).filter(|&slot| battle.online(slot)) {
        let unit = battle.unit(actor).ok_or("missing defender")?;
        facts.enabled.extend(battle.capabilities(actor, unit));
        facts.offers.extend(battle.opportunities(actor, unit)?.0);
    }
    Ok(facts)
}

fn assert_fresh_relation(battle: &Battle) {
    let facts = expected_facts(battle).expect("complete fixture operation");
    let expected = facts
        .offers
        .iter()
        .filter(|row| facts.enabled.contains(&(row.0, row.1)))
        .copied()
        .collect::<BTreeSet<_>>();
    assert_eq!(
        battle.tactics.facts.enabled, facts.enabled,
        "publish current capabilities"
    );
    assert_eq!(
        battle.tactics.facts.offers, facts.offers,
        "publish current offers"
    );
    assert_eq!(
        battle.tactics.active, expected,
        "consequence must refresh complete join"
    );
}

fn assert_replayed_relation(battle: &Battle) {
    assert_fresh_relation(battle);
    let tape = battle.tape.as_ref().expect("missing command history");
    let replay = tape.replay().expect("complete fixture operation");
    assert_fresh_relation(&replay);
    assert_eq!(
        battle.tactics.active, replay.tactics.active,
        "the recorded command must reconstruct the same complete relation"
    );
}

mod commands;

#[test]
fn committed_sensor_loss_and_power_cut_refresh_all_facts() {
    let mut battle = Battle::new(District::generate(2, 0).expect("complete fixture operation"))
        .expect("complete fixture operation");
    battle.record();
    battle.choose(5).expect("complete fixture operation");
    battle.choose(6).expect("complete fixture operation");
    battle.select(3);
    battle.aim = Aim::Sensor;
    battle.output = Weapon::Surge;
    let shield = battle.unit(5).expect("shield").pos;
    assert!(
        matches!(battle.preview(shield), Order::Shoot { .. }),
        "sensor is targetable"
    );
    battle.act(shield).expect("complete fixture operation");
    assert_eq!(
        battle.unit(5).expect("shield").sensor,
        0,
        "surge disables sensor"
    );
    assert_fresh_relation(&battle);
    assert_eq!(
        battle
            .tape
            .as_ref()
            .expect("tape")
            .replay()
            .expect("complete fixture operation")
            .unit(5),
        battle.unit(5),
        "sensor order replays"
    );

    battle.select(2);
    assert!(
        matches!(battle.preview(SWITCH), Order::Walk(_)),
        "switch is reachable"
    );
    battle.act(SWITCH).expect("complete fixture operation");
    assert!(battle.offline, "switch cuts power");
    assert_fresh_relation(&battle);
    assert!(
        !battle.tactics.facts.enabled.iter().any(|row| row.0 == 6),
        "loader inputs retract immediately"
    );
    assert!(
        battle
            .tape
            .as_ref()
            .expect("tape")
            .replay()
            .expect("complete fixture operation")
            .offline,
        "power order replays"
    );
}

#[test]
fn damage_retracts_a_fallen_defender_before_another_choice() {
    let mut battle = Battle::new(District::generate(2, 0).expect("complete fixture operation"))
        .expect("complete fixture operation");
    battle.edit(5, |unit| unit.hp = 1);
    battle.choose(5).expect("complete fixture operation");
    let previous = battle.work.input_changes;
    battle.select(3);
    battle.output = Weapon::Surge;
    battle
        .act(battle.unit(5).expect("shield").pos)
        .expect("complete fixture operation");
    assert_eq!(
        battle.unit(5).expect("shield").hp,
        0,
        "shot must down the shield"
    );
    assert!(
        battle.work.input_changes > previous,
        "count immediate retractions"
    );
    assert_fresh_relation(&battle);
    assert!(
        !battle.tactics.active.iter().any(|row| row.0 == 5),
        "fallen shield has no row"
    );
}

/// Isolate one visible target and one guard with configurable retreat means.
fn exposed_guard(hp: i32, drive: i32) -> Result<Battle> {
    let mut battle = Battle::new(District::generate(1, 0)?)?;
    battle.edit(4, |guard| {
        guard.hp = hp;
        guard.drive = drive;
        guard.pos = Pos(-2, 3, 0);
    });
    for slot in 1..4 {
        battle.edit(slot, |operative| operative.hp = 0);
    }
    Ok(battle)
}

#[test]
fn wounded_guard_retreats_with_a_working_drive() {
    let mut battle = exposed_guard(20, 24).expect("test fixture exposed guard");
    let guard = battle.unit(4).expect("guard");
    let target = battle.unit(0).expect("visible target");
    let intent = battle.choose(4).expect("test fixture choose");
    let Intent::Step(next) = intent else {
        panic!("wounded guard must step, chose {intent:?}");
    };
    assert!(
        target.pos.planar(next) > target.pos.planar(guard.pos),
        "retreat must increase distance from the visible target"
    );
}

#[rstest]
#[case::above_wound_threshold(21, 24)]
#[case::drive_disabled(20, 0)]
fn guard_shoots_without_retreat_priority(#[case] hp: i32, #[case] drive: i32) {
    let mut battle = exposed_guard(hp, drive).expect("test fixture exposed guard");
    assert_eq!(
        battle.choose(4).expect("complete fixture operation"),
        Intent::Shoot(0),
        "{hp} HP with drive {drive} should favour the visible shot"
    );
}
#[test]
fn disarmed_guard_detours_around_a_gap() {
    let mut battle = exposed_guard(21, 24).expect("test fixture exposed guard");
    let start = Pos(0, 0, 0);
    let detour = Pos(-1, 0, 0);
    let target = Pos(2, 0, 0);
    battle.edit(4, |guard| {
        guard.pos = start;
        guard.gun = 0;
        guard.sensor = 0;
    });
    battle.edit(0, |unit| unit.pos = target);
    let board = &mut battle.map.board;
    board.cover.clear();
    board.links.clear();
    board.floor = [
        start,
        detour,
        Pos(-1, 1, 0),
        Pos(-1, 2, 0),
        Pos(0, 2, 0),
        Pos(1, 2, 0),
        Pos(2, 2, 0),
        Pos(2, 1, 0),
        target,
    ]
    .into();
    assert_eq!(
        battle.choose(4).expect("complete fixture operation"),
        Intent::Step(detour),
        "a visible target across the gap requires a step away first"
    );
    assert_eq!(battle.work.routes, 1, "count the disarmed pursuit route");
}

#[rstest]
#[case::dead_guard(4, false)]
#[case::disabled_loader(6, true)]
fn inactive_defender_retracts_old_join_rows(#[case] actor: usize, #[case] power_cut: bool) {
    let mut battle = Battle::new(District::generate(18, 0).expect("test fixture generate"))
        .expect("test fixture new");
    battle.choose(actor).expect("test fixture choose");
    assert!(
        battle.tactics.active.iter().any(|row| row.0 == actor),
        "positive control needs an active row"
    );
    let before = battle.work.input_changes;
    let removed = battle
        .tactics
        .facts
        .enabled
        .iter()
        .filter(|row| row.0 == actor)
        .count()
        + battle
            .tactics
            .facts
            .offers
            .iter()
            .filter(|row| row.0 == actor)
            .count();
    if power_cut {
        battle.offline = true;
    } else {
        battle.edit(actor, |unit| unit.hp = 0);
    }
    assert_eq!(
        battle.choose(actor).expect("complete fixture operation"),
        Intent::Wait,
        "inactive actor cannot take an order"
    );
    assert!(
        !battle.tactics.active.iter().any(|row| row.0 == actor),
        "retire stale candidate rows"
    );
    assert!(
        !battle.tactics.facts.offers.iter().any(|row| row.0 == actor),
        "retire stale offers"
    );
    assert!(
        !battle
            .tactics
            .facts
            .enabled
            .iter()
            .any(|row| row.0 == actor),
        "retire stale capabilities"
    );
    assert_eq!(
        battle.work.input_changes,
        before + removed,
        "count every retracted input"
    );
}

type Change = (u8, u8, u8, i8, i8, i8);

fn apply_change(facts: &mut Facts, (slot, kind, operation, x, y, score): Change) {
    let actor = usize::from(slot) + 4;
    let capability = (actor, kind);
    let payload = (i32::from(x), i32::from(y), 0);
    match operation {
        0 => {
            facts.enabled.insert(capability);
        }
        1 => {
            facts.enabled.remove(&capability);
        }
        _ => {
            facts
                .offers
                .retain(|row| (row.0, row.1, row.2) != (actor, kind, payload));
            if operation == 2 {
                facts
                    .offers
                    .insert((actor, kind, payload, i32::from(score)));
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]
    #[test]
    fn incremental_join_matches_fresh_join_after_every_change(
        history in prop::collection::vec(
            (0_u8..3, 0_u8..4, 0_u8..4, -2_i8..3, -2_i8..3, -16_i8..17),
            2..40,
        ),
    ) {
        let mut circuit = Tactics::new().expect("incremental join");
        let mut facts = Facts::default();
        for change in history {
            apply_change(&mut facts, change);
            circuit.update(facts.enabled.clone(), facts.offers.clone()).expect("update");
            let mut fresh = Tactics::new().expect("fresh join");
            fresh.update(facts.enabled.clone(), facts.offers.clone()).expect("fresh update");
            let expected = facts.offers.iter()
                .filter(|row| facts.enabled.contains(&(row.0, row.1)))
                .copied().collect::<BTreeSet<_>>();
            prop_assert_eq!(&circuit.active, &fresh.active);
            prop_assert_eq!(&circuit.active, &expected);
        }
    }

    #[test]
    fn legal_command_histories_match_fresh_relations(
            seed in 0_u32..4,
            choices in prop::collection::vec((0_usize..4, any::<u8>()), 2..8),
        ) {
            use crate::play::battle::{Order, Status};
            let mut battle = Battle::new(District::generate(2, seed).expect("map"))
                .expect("deployment");
            battle.record();
            for (slot, pick) in choices {
                if battle.status != Status::Live { break; }
                battle.select(slot);
                let destinations = battle.map.board.floor.iter().copied()
                    .chain(battle.living().filter(|(i, _)| *i >= 4).map(|(_, u)| u.pos))
                    .filter(|p| matches!(battle.preview(*p), Order::Walk(_) | Order::Shoot { .. }))
                    .collect::<Vec<_>>();
                if pick.is_multiple_of(3) || destinations.is_empty() {
                    battle.end().expect("legal handover");
                } else {
                    battle.act(*destinations.get(usize::from(pick).rem_euclid(destinations.len())).expect("nonempty destination sample"))
                        .expect("previewed command");
                }
                let tape = battle.tape.as_ref().expect("recorded history");
                let mut replay = tape.replay().expect("every committed state must replay");
                assert_fresh_relation(&battle);
                assert_fresh_relation(&replay);
                prop_assert_eq!(&battle.tactics.active, &replay.tactics.active);
                prop_assert_eq!(replay.status, battle.status);
                prop_assert_eq!(replay.turn, battle.turn);
                for actor in 0..7 {
                    prop_assert_eq!(replay.unit(actor), battle.unit(actor));
                }
                for actor in 4..7 {
                    battle.choose(actor).expect("refresh candidate relation");
                    replay.tactics.full_generation = true;
                    replay.choose(actor).expect("regenerate complete relation");
                    let facts = &battle.tactics.facts;
                    let expected = facts.offers.iter()
                        .filter(|row| facts.enabled.contains(&(row.0, row.1)))
                        .copied().collect::<BTreeSet<_>>();
                    let mut fresh = Tactics::new().expect("fresh join");
                    fresh.update(facts.enabled.clone(), facts.offers.clone())
                        .expect("fresh relation");
                    prop_assert_eq!(&battle.tactics.active, &expected);
                    prop_assert_eq!(&battle.tactics.active, &fresh.active);
                    let factorized = battle.tactics.active.iter().filter(|row| row.0 == actor);
                    let unfactorized = replay.tactics.active.iter().filter(|row| row.0 == actor);
                    prop_assert_eq!(factorized.collect::<Vec<_>>(), unfactorized.collect::<Vec<_>>());
                }
            }
    }
}
