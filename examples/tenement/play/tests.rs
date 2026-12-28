//! Independent movement oracle, Bevy scenario and combat regressions.

use std::collections::BTreeMap;

use proptest::prelude::*;
use rstest::rstest;
use rstest_bdd_harness_bevy::{BevyAttributePolicy, BevyHarness, BevyScenario};
use rstest_bdd_macros::{given, scenario, then, when};

use super::{
    battle::{Battle, Status},
    board::{Board, Cells, Pos},
    combat::{Ballistics, FireControl},
    district::{CREW, District, EXIT, SWITCH},
};
use crate::Result as TestResult;

/// Compare A* against repeated relaxation on a small unrestricted grid.
fn oracle(floor: &Cells, from: Pos, to: Pos) -> Option<i32> {
    let mut prices = BTreeMap::from([(from, 0)]);
    for _ in 0..floor.len() {
        let before = prices.clone();
        for p in floor {
            let Some(&cost) = before.get(p) else {
                continue;
            };
            for q in floor.iter().filter(|q| adjacent(floor, **q, *p)) {
                let candidate = cost + 2 + 2 * p.planar(*q);
                let current = prices.entry(*q).or_insert(candidate);
                *current = (*current).min(candidate);
            }
        }
        if prices == before {
            break;
        }
    }
    prices.get(&to).copied()
}

fn adjacent(floor: &Cells, a: Pos, b: Pos) -> bool {
    (a.0 - b.0).abs() <= 1
        && (a.1 - b.1).abs() <= 1
        && floor.contains(&Pos(a.0, b.1, 0))
        && floor.contains(&Pos(b.0, a.1, 0))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]
    #[test]
    fn least_cost(mask in any::<u16>()){
        let start=Pos(0,0,0);
        let end=Pos(3,3,0);
        let mut board=Board::default();
        for i in 0_i32..16{
            if mask & (1<<i)!=0{board.floor.insert(Pos(i.rem_euclid(4),i.div_euclid(4),0));}
        }
        board.floor.extend([start,end]);
        prop_assert_eq!(board.route(start,end,&Cells::new()).map(|r|r.ap),oracle(&board.floor,start,end));
    }

    #[test]
    fn seeded_geometry(id in 1..=29_usize,seed in any::<u32>()){
        let map=District::generate(id,seed).expect("reachable campaign");
        let board=&map.board;
        prop_assert!(board.floor.is_disjoint(&board.cover));
        prop_assert_eq!(board.links.len(),4);
        for (&p,&q) in &board.links{
            prop_assert_eq!(board.links.get(&q),Some(&p));
            prop_assert!(board.floor.contains(&p));
            prop_assert_eq!(board.route(p,q,&Cells::new()).map(|r|r.ap),Some(20));
        }
        let other=District::generate(id,seed).expect("same seed");
        prop_assert_eq!(map.map(0).ok(),other.map(0).ok());
    }
}

#[test]
fn known_operations() {
    for id in 1..=29 {
        let district = District::generate(id, 0).expect("generate compact map");
        let path = district
            .board
            .route(EXIT, district.cache, &Cells::new())
            .expect("no route");
        assert!(path.ap >= 20, "the cache requires a vertical link in {id}");
    }
    assert!(
        District::generate(30, 0).is_err(),
        "reject a missing mission"
    );
}

#[test]
fn reject_invalid_links() {
    let mut b = Board::default();
    let base = Pos(0, 0, 0);
    let top = Pos(0, -1, 1);
    b.floor.insert(base);
    assert!(b.link(base, top).is_err(), "no floating ladder");
    b.floor.insert(top);
    b.link(base, top).expect("check link");
    assert!(
        b.link(base, top).is_err(),
        "do not overwrite an occupied landing"
    );
    assert!(
        b.route(base, top, &Cells::from([top])).is_none(),
        "cannot climb through a unit"
    );
}

#[rstest]
#[case(69, 30)]
#[case(70, 0)]
fn fire_control(#[case] roll: i32, #[case] expected: i32) {
    let circuit = Ballistics::new().expect("construct firing circuit");
    assert_eq!(
        circuit
            .resolve((32, 6, 4, 70, roll))
            .expect("resolve standard shot"),
        expected,
        "hit chance and penetration"
    );
    assert_eq!(
        circuit
            .resolve((45, 2, 4, 100, 0))
            .expect("resolve surge shot"),
        45,
        "do not retain earlier hits"
    );
}

#[rstest]
#[case::miss(0, 0, 2)]
#[case::threshold(70, 70, 6)]
#[case::absorbed(100, 99, 80)]
fn fire_control_forgets_hits_between_steps(
    #[case] chance: i32,
    #[case] roll: i32,
    #[case] armour: i32,
) {
    let circuit = Ballistics::new().expect("construct firing circuit");
    let hit = (32, 6, 4, 70, 69);
    assert_eq!(
        circuit.resolve(hit).expect("resolve the reference shot"),
        30,
        "prime the circuit with a hit"
    );
    assert_eq!(
        circuit
            .resolve((32, armour, 4, chance, roll))
            .expect("resolve the intervening shot"),
        0,
        "a miss or absorbed hit cannot repeat the previous damage"
    );
    assert_eq!(
        circuit.resolve(hit).expect("resolve the reference shot"),
        30,
        "repeat hits are distinct events"
    );
}

#[test]
fn reserve_and_preview() {
    let mut b = Battle::new(District::generate(1, 0).expect("generate compact map"))
        .expect("deploy test squad");
    b.utility(crate::play::Utility::Guard);
    let before = b.unit(0);
    let _ = b.preview(SWITCH);
    b.act(Pos(55, 66, 7)).expect("resolve order");
    assert_eq!(b.unit(0), before, "inspection and invalid moves are free");
    b.act(SWITCH).expect("resolve order");
    assert!(b.offline, "valid movement must reach the switch");
    let scout = b.unit(0).expect("no scout");
    assert!(
        scout.ap >= 20 && scout.ap < 100,
        "move must respect reserved points"
    );
    b.end().expect("resolve opposing phase");
    assert_eq!(b.unit(0).map(|u| u.reserve), Some(0), "reserves expire");
}

#[given("a squad in the housing estate")]
fn deploy(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    let map = District::generate(2, 0).expect("valid map");
    scenario.with_world(|world| world.insert_non_send(Battle::new(map).expect("battle")));
}

#[when("the scout takes the package and returns")]
fn recover(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|world| {
        let mut b = world.non_send_mut::<Battle>();
        let cache = b.map.cache;
        b.select(2);
        b.act(cache).expect("move to cache");
        assert!(
            b.unit(2).is_some_and(|u| u.cargo),
            "must actually collect the package"
        );
        b.end().expect("enemy phase");
        b.act(EXIT).expect("return to exit");
    });
}

#[then("the operation ends in extraction")]
fn escaped(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|world| {
        let b = world.non_send::<Battle>();
        assert_eq!(
            b.status,
            Status::Won,
            "extract from start {CREW:?} with {}",
            b.notice.text()
        );
    });
}

#[scenario(path="examples/tenement/play/extraction.feature",index=0,harness=BevyHarness,attributes=BevyAttributePolicy)]
fn extraction() {}

#[test]
fn wider_operations() {
    for id in 1..=29 {
        for seed in [1, 2, u32::MAX] {
            let map = District::generate(id, seed).expect("generate compact map");
            assert!(
                map.board.floor.is_disjoint(&map.board.cover),
                "intrusion in operation {id} seed {seed}"
            );
            assert!(
                map.board.floor.contains(&map.cache),
                "missing objective floor"
            );
        }
    }
}

#[test]
fn tenement_rescue() {
    let mut b = Battle::new(District::generate(1, 0).expect("generate compact map"))
        .expect("deploy test squad");
    b.select(2);
    b.act(b.map.cache).expect("resolve order");
    b.end().expect("resolve opposing phase");
    b.act(EXIT).expect("resolve order");
    assert!(
        b.unit(2).is_some_and(|u| u.cargo && u.pos == EXIT),
        "carrier must reach exit"
    );
    assert_eq!(b.status, Status::Live, "both residents still need help");
    b.select(0);
    for p in b.rescues.clone() {
        b.act(p).expect("resolve order");
    }
    assert_eq!(b.status, Status::Won, "last rescue should allow extraction");
}

#[test]
fn cinema_aisle() {
    let map = District::generate(20, 402_844_878).expect("generate compact map");
    let guard = map.hostiles().into_iter().next().expect("guard");
    assert!(
        map.board.route(EXIT, guard, &Cells::new()).is_some(),
        "two crate rows must leave a route past the seats"
    );
}

#[test]
fn panel_cannot_order_hidden_move() {
    let mut game = super::Game::start(1, 2, false).expect("load test operation");
    game.point(Some((288, 458)));
    assert_eq!(game.hover, Some(EXIT), "first verify the visible exit");
    let p = Pos(9, 5, 0);
    assert!(
        game.battle.map.board.floor.contains(&p),
        "precondition: a tile behind the panel"
    );
    let (x, y) = p.screen(0);
    game.point(Some((x, y)));
    assert_eq!(
        game.hover, None,
        "the command panel must clear the active tile"
    );
}

/// Enumerate the two possible rows in every generated cover column.
fn check_patterns(map: &District) {
    let columns = (-2..=map.extra).step_by(2).collect::<Vec<_>>();
    let mut floor = map.board.floor.clone();
    let mut required = Cells::from(CREW);
    required.extend(map.hostiles());
    required.extend([SWITCH, map.cache]);
    required.extend(map.board.links.keys().copied());
    if map.id == 1 {
        required.extend([Pos(-5, 2, 0), Pos(-2, -2, 0)]);
    }
    for mask in 0..1_u32 << columns.len() {
        for (bit, &x) in columns.iter().enumerate() {
            let row = if mask & (1 << bit) == 0 { 0 } else { 2 };
            floor.remove(&Pos(x, row, 0));
            floor.insert(Pos(x, 2 - row, 0));
        }
        let mut remaining = floor.clone();
        let mut stack = vec![EXIT];
        while let Some(p @ Pos(x, y, z)) = stack.pop() {
            if !remaining.remove(&p) {
                continue;
            }
            stack.extend([
                Pos(x + 1, y, z),
                Pos(x - 1, y, z),
                Pos(x, y + 1, z),
                Pos(x, y - 1, z),
            ]);
            stack.extend(map.board.links.get(&p).copied());
        }
        assert!(
            required.is_subset(&floor) && remaining.is_disjoint(&required),
            "disconnected mission {} width extension {} mask {mask:b}",
            map.id,
            map.extra
        );
    }
}

#[test]
fn cover_patterns_preserve_access() -> TestResult<()> {
    for id in 1..=29 {
        for seed in 0..3 {
            check_patterns(&District::generate(id, seed)?);
        }
    }
    Ok(())
}

#[test]
fn stairs_have_a_walkable_interior() {
    let mut game = super::Game::city(1, 0, false).expect("load district");
    let target = Pos(-8, -3, 1);
    game.battle.record();
    game.execute(target).expect("execute order");
    assert_eq!(
        game.battle.unit(0).map(|u| u.pos),
        Some(target),
        "the command must actually reach the upper landing"
    );
    assert!(
        game.playback.playing(),
        "climbing to another floor must show the steps in between"
    );
    let replay = game
        .battle
        .tape
        .expect("missing recording")
        .replay()
        .expect("replay the recorded orders");
    assert_eq!(
        replay.unit(0).map(|u| u.pos),
        Some(target),
        "the recording must preserve the expanded map"
    );
}
