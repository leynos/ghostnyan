//! Independent movement oracle, Bevy scenario and combat regressions.

use std::collections::BTreeMap;

use proptest::prelude::*;
use rstest::rstest;
use rstest_bdd_harness_bevy::{BevyAttributePolicy, BevyHarness, BevyScenario};
use rstest_bdd_macros::{given, scenario, then, when};

use super::{
    battle::{Battle, Status},
    board::{Board, Cells, LinkKind, Pos},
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
        for (&p,link) in &board.links{
            prop_assert_eq!(board.links.get(&link.destination).map(|back| back.destination),Some(p));
            prop_assert_eq!(board.links.get(&link.destination).map(|back| back.kind),Some(link.kind));
            prop_assert!(board.floor.contains(&p));
            prop_assert_eq!(board.route(p,link.destination,&Cells::new()).map(|r|r.ap),Some(20));
        }
        let other=District::generate(id,seed).expect("same seed");
        prop_assert_eq!(super::projection::map(&map,0).expect("first scene"),super::projection::map(&other,0).expect("repeated scene"));
    }
}

#[test]
fn known_operations() {
    for id in 1..=29 {
        let district = District::generate(id, 0).expect("test fixture generate");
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
    assert!(
        b.link(base, top, LinkKind::Ladder).is_err(),
        "no floating ladder"
    );
    b.floor.insert(top);
    b.link(base, top, LinkKind::Ladder)
        .expect("test fixture link");
    assert!(
        b.link(base, top, LinkKind::Ladder).is_err(),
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
    let circuit = Ballistics::new().expect("test fixture new");
    assert_eq!(
        circuit
            .resolve((32, 6, 4, 70, roll))
            .expect("complete fixture operation"),
        expected,
        "hit chance and penetration"
    );
    assert_eq!(
        circuit
            .resolve((45, 2, 4, 100, 0))
            .expect("complete fixture operation"),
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
    let circuit = Ballistics::new().expect("test fixture new");
    let hit = (32, 6, 4, 70, 69);
    assert_eq!(
        circuit.resolve(hit).expect("complete fixture operation"),
        30,
        "prime the circuit with a hit"
    );
    assert_eq!(
        circuit
            .resolve((32, armour, 4, chance, roll))
            .expect("complete fixture operation"),
        0,
        "a miss or absorbed hit cannot repeat the previous damage"
    );
    assert_eq!(
        circuit.resolve(hit).expect("complete fixture operation"),
        30,
        "repeat hits are distinct events"
    );
}

#[test]
fn reserve_and_preview() {
    let mut b = Battle::new(District::generate(1, 0).expect("test fixture generate"))
        .expect("test fixture new");
    b.utility(crate::play::Utility::Guard)
        .expect("apply test order");
    let before = b.unit(0);
    let _ = b.preview(SWITCH);
    b.act(Pos(55, 66, 7)).expect("test fixture act");
    assert_eq!(b.unit(0), before, "inspection and invalid moves are free");
    b.act(SWITCH).expect("test fixture act");
    assert!(b.offline, "valid movement must reach the switch");
    let scout = b.unit(0).expect("no scout");
    assert!(
        scout.ap >= 20 && scout.ap < 100,
        "move must respect reserved points"
    );
    b.end().expect("test fixture end");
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
        b.record();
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
        b.check_extraction_replay();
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

#[given("the housing estate is open in the game")]
fn open_housing_game(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    let game = super::Game::start(2, 0, false).expect("housing game");
    scenario.with_world(|world| world.insert_non_send(game));
}

/// Drive a visible tile through the same pointer preview as the window.
fn point_and_preview(game: &mut super::Game, pos: Pos) {
    let (x, y) = pos.screen(game.pan);
    game.point(Some((x, y)));
    assert_eq!(
        game.hover,
        Some(pos),
        "pointer must identify the target tile"
    );
    game.click().expect("preview target");
    assert_eq!(
        game.confirm,
        Some(pos),
        "first click must request confirmation"
    );
}

#[when("the scout confirms the package and exit on the map")]
fn recover_with_controls(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    use winit::keyboard::{Key, NamedKey};
    scenario.with_world(|world| {
        let mut game = world.non_send_mut::<super::Game>();
        game.key(&Key::Character("3".into())).expect("select scout");
        assert_eq!(
            game.battle.selected, 2,
            "the selected operative is the scout"
        );
        let cache = game.battle.map.cache;
        point_and_preview(&mut game, cache);
        game.key(&Key::Named(NamedKey::Enter))
            .expect("collect package");
        assert!(
            game.battle.unit(2).is_some_and(|u| u.cargo),
            "package was collected"
        );
        assert_eq!(
            game.battle.status,
            Status::Live,
            "collection alone cannot win"
        );
        game.key(&Key::Named(NamedKey::Enter))
            .expect("finish movement");
        game.key(&Key::Named(NamedKey::Space))
            .expect("advance enemy phase");
        game.key(&Key::Named(NamedKey::Enter))
            .expect("finish defender playback");
        point_and_preview(&mut game, EXIT);
        game.key(&Key::Named(NamedKey::Enter))
            .expect("commit extraction");
    });
}

#[then("the game reports extraction")]
fn escaped_with_controls(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|world| {
        let game = world.non_send::<super::Game>();
        assert_eq!(
            game.battle.unit(2).map(|u| u.pos),
            Some(EXIT),
            "the carrier must reach the exit"
        );
        assert_eq!(
            game.battle.status,
            Status::Won,
            "visible controls must complete extraction"
        );
    });
}

#[scenario(path="examples/tenement/play/controls.feature",index=0,harness=BevyHarness,attributes=BevyAttributePolicy)]
fn extraction_with_controls() {}

#[test]
fn friendly_click_plays_selection_without_replacing_notice() {
    let mut game = super::Game::start(2, 0, false).expect("test fixture start");
    let friendly = game.battle.unit(1).expect("friendly operative").pos;
    game.battle.notice = super::battle::Notice::Pickup;
    game.hover = Some(friendly);
    game.click().expect("test fixture click");
    assert_eq!(
        game.battle.selected, 1,
        "click should select the friendly operative"
    );
    assert_eq!(
        game.battle.notice,
        super::battle::Notice::Pickup,
        "selection should preserve the HUD message"
    );
    assert_eq!(
        game.battle.cue, "select",
        "selection should play its own cue"
    );
}

#[test]
fn wider_operations() {
    for id in 1..=29 {
        for seed in [1, 2, u32::MAX] {
            let map = District::generate(id, seed).expect("test fixture generate");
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
    let mut b = Battle::new(District::generate(1, 0).expect("test fixture generate"))
        .expect("test fixture new");
    b.select(2);
    b.act(b.map.cache).expect("test fixture act");
    b.end().expect("test fixture end");
    b.act(EXIT).expect("test fixture act");
    assert!(
        b.unit(2).is_some_and(|u| u.cargo && u.pos == EXIT),
        "carrier must reach exit"
    );
    assert_eq!(b.status, Status::Live, "both residents still need help");
    b.select(0);
    for p in b.rescues.clone() {
        b.act(p).expect("test fixture act");
    }
    assert_eq!(b.status, Status::Won, "last rescue should allow extraction");
}

#[test]
fn cinema_aisle() {
    let map = District::generate(20, 402_844_878).expect("test fixture generate");
    let guard = map.hostiles().into_iter().next().expect("guard");
    assert!(
        map.board.route(EXIT, guard, &Cells::new()).is_some(),
        "two crate rows must leave a route past the seats"
    );
}

#[test]
fn panel_cannot_order_hidden_move() {
    let mut game = super::Game::start(1, 2, false).expect("test fixture start");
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

mod patterns;

mod repaint;
