//! Observation, expiry and disclosure regressions.
use proptest::prelude::*;

use super::{Battle, Pos, Source};
use crate::play::{Utility, district::District};

#[test]
fn reports_and_expiry() {
    let mut b = Battle::new(District::generate(18, 0).expect("test fixture generate"))
        .expect("test fixture new");
    b.edit(4, |u| u.pos = Pos(-2, 3, 0));
    b.edit(5, |u| u.pos = Pos(-1, -2, 0));
    b.observe();
    assert_eq!(b.recipient(4), Some(5), "shield should lack a contact");
    b.begin().expect("apply test order");
    b.resolve(4, super::super::Intent::Report(5))
        .expect("test fixture resolve");
    let delivered = b.contacts[5].expect("no report");
    assert_eq!(delivered.source, Source::Radio(4), "retain provenance");
    b.offline = true;
    b.observe();
    assert_eq!(
        b.contacts[5],
        Some(delivered),
        "power loss preserves memory"
    );
    b.turn += 3;
    b.observe();
    b.report_to(4, 5);
    assert_eq!(
        b.contacts[5], None,
        "expired reports cannot refresh offline"
    );
}

#[test]
fn armed_shot_precedes_report_but_disabled_gun_reports() {
    let mut battle = Battle::new(District::generate(18, 0).expect("test fixture generate"))
        .expect("test fixture new");
    battle.edit(4, |unit| unit.pos = Pos(-2, 3, 0));
    battle.edit(5, |unit| unit.pos = Pos(-1, -2, 0));
    battle.begin().expect("start response");
    assert_eq!(
        battle.recipient(4),
        Some(5),
        "shield must lack first-hand sight"
    );
    assert!(
        matches!(
            battle.choose(4).expect("complete fixture operation"),
            super::super::Intent::Shoot(_)
        ),
        "an armed guard should prefer a shot over a score-90 report"
    );
    battle.edit(4, |unit| unit.gun = 0);
    assert_eq!(
        battle.choose(4).expect("complete fixture operation"),
        super::super::Intent::Report(5),
        "a defender with no usable gun should report its sighting"
    );
    let decision = battle.choose(4).expect("test fixture choose");
    battle.resolve(4, decision).expect("test fixture resolve");
    assert_eq!(
        battle.contacts[5].expect("missing report").source,
        Source::Radio(4),
        "chosen report must reach the recipient"
    );
}

#[test]
fn investigating_a_contact_does_not_change_work_counters() {
    let mut battle = Battle::new(District::generate(18, 0).expect("test fixture generate"))
        .expect("test fixture new");
    battle.edit(4, |unit| unit.pos = Pos(-1, -2, 0));
    battle.noise(Pos(0, 4, 0));
    let before = battle.work;
    let known = battle.obstacles(4, &[]);
    let (step, attempted) = battle.investigate(4, Pos(-1, -2, 0), &known);
    assert!(
        attempted && step.is_some(),
        "the remembered region should need a route"
    );
    assert_eq!(
        battle.work, before,
        "a route query must not record command work"
    );
}

#[test]
fn clearing_smoke_refreshes_the_defender_before_redeployment() {
    let mut battle = Battle::new(District::generate(1, 0).expect("test fixture generate"))
        .expect("test fixture new");
    battle.map.board.cover.clear();
    for slot in [1, 2, 3, 5, 6] {
        battle.edit(slot, |unit| unit.hp = 0);
    }
    battle.edit(0, |unit| unit.pos = Pos(0, 0, 0));
    battle.edit(4, |unit| unit.pos = Pos(2, 0, 0));
    battle.smoke = Some(Pos(1, 0, 0));
    battle.begin().expect("start response");
    assert_eq!(battle.contacts[4], None, "smoke initially blocks sight");
    for slot in 4..7 {
        battle
            .resolve(slot, super::super::Intent::Wait)
            .expect("test fixture resolve");
    }
    assert_eq!(battle.smoke, None, "smoke clears at phase end");
    assert_eq!(
        battle.contacts[4].map(|contact| contact.source),
        Some(Source::Eyes),
        "the defender sees the exposed operative before another order"
    );
    battle.utility(Utility::Smoke).expect("deploy smoke");
    assert_eq!(
        battle.goal(4),
        Some(Pos(0, 0, 0)),
        "fresh smoke cannot erase the intervening sighting"
    );
}

#[test]
fn reaction_fire_creates_an_unseen_listener_contact() {
    let mut battle = Battle::new(District::generate(1, 0).expect("test fixture generate"))
        .expect("test fixture new");
    battle.map.board.cover.clear();
    battle.map.board.cover.insert(Pos(0, 1, 0));
    for slot in [1, 2, 3, 6] {
        battle.edit(slot, |unit| unit.hp = 0);
    }
    battle.edit(0, |unit| {
        unit.pos = Pos(0, 0, 0);
        unit.reserve = 20;
    });
    battle.edit(4, |unit| unit.pos = Pos(2, 0, 0));
    battle.edit(5, |unit| unit.pos = Pos(0, 3, 0));
    battle.begin().expect("start response");
    assert_eq!(battle.contacts[5], None, "cover hides the shooter");
    battle
        .resolve(4, super::super::Intent::Shoot(0))
        .expect("test fixture resolve");
    assert_eq!(
        battle.unit(0).expect("shooter").reserve,
        0,
        "reaction fired"
    );
    assert_eq!(
        battle.contacts[5].map(|contact| contact.source),
        Some(Source::Noise),
        "the listener hears the reaction without gaining sight"
    );
}

#[test]
fn a_route_remembers_guards_seen_between_endpoints() {
    let mut battle = Battle::new(District::generate(18, 0).expect("test fixture generate"))
        .expect("test fixture new");
    battle.map.board.floor = (-4..=4)
        .map(|x| Pos(x, 0, 0))
        .chain([Pos(0, 2, 0)])
        .collect();
    battle.map.board.cover.clear();
    battle.map.board.links.clear();
    for slot in [1, 2, 3, 5, 6] {
        battle.edit(slot, |unit| unit.hp = 0);
    }
    battle.edit(0, |unit| unit.pos = Pos(-4, 0, 0));
    battle.edit(4, |unit| unit.pos = Pos(0, 2, 0));
    battle
        .act(Pos(4, 0, 0))
        .expect("test fixture act")
        .expect("crossing route");
    assert!(
        !battle.observed().any(|(slot, _)| slot == 4),
        "the guard is unseen at the route end"
    );
    assert!(
        battle.known(0).contains(&Pos(0, 2, 0)),
        "the next preview retains the crossing sighting"
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(12))]
    #[test]
    fn hidden_positions(x in -2..4_i32){
        let mut b=Battle::new(District::generate(18,0).expect("map")).expect("match");
        b.edit(4,|u|u.pos=Pos(-1,-2,0));
        b.noise(Pos(0,4,0));
        let before=b.contacts[4].expect("region");
        prop_assert_eq!(before.pos,Pos(1,4,0));
        let first=b.choose(4).expect("investigation");
        prop_assert!(matches!(first,super::super::Intent::Step(_)));
        b.edit(0,|u|u.pos=Pos(x,4,0));
        b.observe();
        prop_assert_eq!(before,b.contacts[4].expect("still hidden"));
        prop_assert_eq!(first,b.choose(4).expect("same evidence"));
    }
}
