//! Reproduce the tenement threshold with actual orders on the authored storeys.
use rstest::rstest;

use super::{Battle, District, Intent, Notice, Order, Pos, Rejection, Weapon};

fn at(p: Pos) -> Battle {
    let mut b = Battle::new(District::tower(1, 0).expect("read tenement")).expect("deploy");
    b.edit(0, |u| u.pos = p);
    b
}

#[rstest]
fn walk_both_ways(#[values(0, 1)] level: i32, #[values(false, true)] reverse: bool) {
    let outside = Pos(7, 5, level);
    let inside = Pos(8, 5, level);
    let (from, to) = if reverse {
        (inside, outside)
    } else {
        (outside, inside)
    };
    let mut b = at(from);
    assert!(!b.sees(from, to), "a shut door screens the adjacent room");
    let Order::Walk(route) = b.preview(to) else {
        panic!("door must have two free sides")
    };
    assert_eq!(route.steps, [from, to], "the operative should use the door");
    assert_eq!(route.ap, 8, "opening costs four on top of a step");
    b.edit(0, |u| u.ap = 7);
    b.act(to).expect("reject short budget");
    let stopped = b.unit(0).expect("operative");
    assert_eq!(
        (stopped.pos, stopped.ap),
        (from, 7),
        "failed move must leave AP untouched"
    );
    assert_eq!(
        b.notice,
        Notice::Denied(Rejection::Ap),
        "show the shortfall"
    );
    b.edit(0, |u| u.ap = 8);
    b.act(to).expect("cross the sill");
    let actor = b.unit(0).expect("operative");
    assert_eq!(
        (actor.pos, actor.ap),
        (to, 0),
        "charge for a single opening"
    );
    assert!(!b.sees(to, from), "the door closes behind the actor");
}

#[rstest]
fn plaster_is_a_side(#[values(0, 1)] z: i32) {
    let outside = Pos(7, 6, z);
    let inside = Pos(8, 6, z);
    let mut b = at(outside);
    let board = &b.map.board;
    assert!(
        board.floor.contains(&inside) && board.floor.contains(&outside),
        "stand directly against either face of the wall on floor {z}"
    );
    assert!(!board.sight(outside, inside), "no gap in the adjacent wall");
    assert!(
        !board.can_step(outside, inside, &super::Cells::new()),
        "wall blocks one side"
    );
    let Order::Walk(route) = b.preview(inside) else {
        panic!("reachable room")
    };
    assert_eq!(
        route.steps,
        [outside, Pos(7, 5, z), Pos(8, 5, z), inside],
        "enter via threshold"
    );
    b.edit(4, |u| u.pos = inside);
    b.edit(1, |u| u.pos = Pos(8, 5, z));
    assert!(
        b.observed().any(|(i, _)| i == 4),
        "a second observer has the contact"
    );
    assert!(
        matches!(b.preview(inside), Order::Denied(Rejection::Sight)),
        "no gunfire through plaster"
    );
    b.output = Weapon::Baton;
    assert!(
        matches!(b.preview(inside), Order::Denied(Rejection::Reach)),
        "no baton through plaster"
    );
    b.defender = Some(4);
    b.edit(0, |u| u.pos = Pos(7, 7, z));
    b.resolve(4, Intent::Step(outside))
        .expect("try defender order");
    assert_eq!(
        b.unit(4).expect("guard").pos,
        inside,
        "a guard cannot step through plaster"
    );
}

mod crossing {
    //! Play an actual threshold from deployment and replay it in the Bevy harness.
    use rstest_bdd_harness_bevy::{BevyAttributePolicy, BevyHarness, BevyScenario};
    use rstest_bdd_macros::{given, scenario, then, when};

    use super::*;

    const OUTSIDE: Pos = Pos(7, 5, 0);
    const INSIDE: Pos = Pos(8, 5, 0);

    #[given("Indigo is on the tenement street")]
    fn street(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
        let mut b = Battle::new(District::tower(1, 0).expect("tenement")).expect("deploy");
        b.record();
        b.select(3);
        assert_eq!(
            b.unit(3).expect("Indigo").pos,
            Pos(4, 5, 0),
            "start three steps before the threshold"
        );
        scenario.with_world(|w| w.insert_non_send(b));
    }

    #[when("Indigo walks through the flat door and back")]
    fn through(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
        scenario.with_world(|w| {
            let mut b = w.non_send_mut::<Battle>();
            for (p, cost) in [(INSIDE, 20), (OUTSIDE, 8)] {
                let Order::Walk(route) = b.preview(p) else {
                    panic!("expected a walk to {p:?}")
                };
                assert_eq!(route.ap, cost, "quote the opening fee");
                assert_eq!(
                    b.act(p).expect("cross"),
                    Some(route),
                    "commit the quoted price"
                );
            }
        });
    }

    #[then("the two openings and five steps cost 28 AP")]
    fn price(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
        scenario.with_world(|w| {
            let u = w.non_send::<Battle>().unit(3).expect("Indigo");
            assert_eq!((u.pos, u.ap), (OUTSIDE, 72), "both trips must be paid for");
        });
    }

    #[then("the door closes after each trip")]
    fn closed(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
        scenario.with_world(|w| {
            let tape = w.non_send::<Battle>().tape.as_ref().expect("recording");
            for n in 1..=2 {
                let b = tape.through(n).expect("replay each threshold");
                assert!(!b.sees(OUTSIDE, INSIDE), "open sight after trip {n}");
            }
        });
    }

    #[scenario(path="examples/tenement/play/extraction.feature",name="Enter a flat",harness=BevyHarness,attributes=BevyAttributePolicy)]
    fn flat() {}
}
