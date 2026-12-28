//! Explicit door orders share the live geometry, observer and recorded commands.

use rstest::{fixture, rstest};
use rstest_bdd_harness_bevy::{BevyAttributePolicy, BevyHarness, BevyScenario};
use rstest_bdd_macros::{scenario, then, when};

use super::{Battle, District, Notice, Order, Pos, Rejection};
use crate::play::board::{DoorAction, Side};

const STREET: Pos = Pos(7, 5, 0);
const FLAT: Pos = Pos(8, 5, 0);

#[fixture]
fn tenement() -> Battle { Battle::new(District::tower(1, 0).expect("tenement")).expect("squad") }

fn frontage() -> Side { Side::between(STREET, FLAT) }

#[when("Indigo opens the door, walks inside and closes it")]
fn operate(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|world| {
        let mut b = world.non_send_mut::<Battle>();
        b.act(STREET).expect("approach from the street");
        assert!(!b.sees(STREET, FLAT), "initially the room is screened");
        b.operate(DoorAction::Open(frontage()))
            .expect("refresh door action");
        assert!(b.sees(STREET, FLAT), "see inside without crossing");
        let route = b.act(FLAT).expect("walk").expect("use the threshold");
        assert_eq!(route.ap, 4, "there is no second opening charge");
        b.operate(DoorAction::Close(frontage()))
            .expect("refresh door action");
    });
}

#[then("she has 76 AP and the door blocks sight again")]
fn inside(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|world| {
        let b = world.non_send::<Battle>();
        let u = b.unit(3).expect("Indigo");
        assert_eq!(
            (u.pos, u.ap),
            (FLAT, 76),
            "pay four steps and two door orders"
        );
        assert!(!b.sees(FLAT, STREET), "the closed leaf screens the street");
    });
}

#[then("replay shows the threshold stayed open during the crossing")]
fn replay(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|world| {
        let tape = world.non_send::<Battle>().tape.as_ref().expect("order log");
        assert_eq!(tape.len(), 4, "one command for each deliberate action");
        for (n, open) in [(1, false), (2, true), (3, true), (4, false)] {
            let b = tape.through(n).expect("replay order");
            assert_eq!(b.sees(FLAT, STREET), open, "door state after command {n}");
        }
    });
}

#[scenario(path="examples/tenement/play/extraction.feature",index=6,harness=BevyHarness,attributes=BevyAttributePolicy)]
fn hold_door() {}

#[rstest]
#[case::too_far(Pos(6, 5, 0), 100, Rejection::Unavailable)]
#[case::above(Pos(7, 5, 1), 100, Rejection::Unavailable)]
#[case::reserved(STREET, 23, Rejection::Ap)]
fn reject_without_charge(
    #[from(tenement)] mut b: Battle,
    #[case] position: Pos,
    #[case] ap: i32,
    #[case] reason: Rejection,
) {
    b.edit(0, |u| {
        u.pos = position;
        u.ap = ap;
        u.reserve = 20;
    });
    let before = b.unit(0);
    b.record();
    b.operate(DoorAction::Open(frontage()))
        .expect("refresh door action");
    assert_eq!(b.notice, Notice::Denied(reason), "explain the rejection");
    assert_eq!(b.unit(0), before, "position, AP and reserve are untouched");
    assert!(!b.sees(STREET, FLAT), "invalid action cannot grant sight");
    assert_eq!(
        b.tape.expect("log").len(),
        0,
        "no invalid order is recorded"
    );
}

#[rstest]
fn open_and_close_changes_observation_and_fire_in_both_directions(#[from(tenement)] mut b: Battle) {
    for slot in 1..4 {
        b.edit(slot, |u| u.hp = 0);
    }
    b.edit(0, |u| u.pos = STREET);
    b.edit(4, |u| u.pos = FLAT);
    assert!(b.sight().unit(4).is_none(), "guard starts out of view");
    b.operate(DoorAction::Open(frontage()))
        .expect("refresh door action");
    assert!(b.sight().unit(4).is_some(), "guard becomes visible");
    assert!(
        matches!(b.preview(FLAT), Order::Shoot { target: 4, .. }),
        "clear shot"
    );
    assert!(b.sees(FLAT, STREET), "the guard sees back through the door");
    let after = b.unit(0);
    b.operate(DoorAction::Open(frontage()))
        .expect("refresh door action");
    assert_eq!(
        b.notice,
        Notice::Denied(Rejection::Unavailable),
        "stale order"
    );
    assert_eq!(b.unit(0), after, "do not pay again for an open door");
    b.operate(DoorAction::Close(frontage()))
        .expect("refresh door action");
    assert!(
        b.sight().unit(4).is_none(),
        "closing removes the current observation"
    );
    assert!(
        !matches!(b.preview(FLAT), Order::Shoot { .. }),
        "no concealed shot"
    );
    assert!(
        !b.sees(FLAT, STREET),
        "the guard also loses the line of fire"
    );
}

#[rstest]
fn opening_with_exact_change_keeps_every_reserved_point(#[from(tenement)] mut b: Battle) {
    b.edit(0, |u| {
        u.pos = STREET;
        u.reserve = 20;
        u.ap = 24;
    });
    b.operate(DoorAction::Open(frontage()))
        .expect("refresh door action");
    let actor = b.unit(0).expect("Onyx");
    assert_eq!((actor.ap, actor.reserve), (20, 20), "only spend free AP");
    b.operate(DoorAction::Close(frontage()))
        .expect("refresh door action");
    assert_eq!(
        b.notice,
        Notice::Denied(Rejection::Ap),
        "no free points remain"
    );
    assert!(b.sees(STREET, FLAT), "failed close cannot obscure the flat");
}

#[rstest]
fn a_guard_at_the_far_end_is_an_obstacle_even_with_an_empty_rifle(#[from(tenement)] mut b: Battle) {
    let (start, end) = (Pos(-8, 2, 0), Pos(-8, -3, 1));
    b.edit(0, |u| {
        u.pos = start;
        u.rounds = 0;
    });
    b.edit(4, |u| u.pos = end);
    assert_eq!(
        b.preview(end),
        Order::Denied(Rejection::Empty),
        "a direct click targets the guard"
    );
    assert_eq!(
        b.crossing_price(start, end),
        Err(Rejection::Blocked),
        "a climb cannot be an attack"
    );
    b.edit(4, |u| u.hp = 0);
    b.edit(0, |u| {
        u.ap = 39;
        u.reserve = 20;
    });
    assert_eq!(
        b.crossing_price(start, end),
        Err(Rejection::Ap),
        "protect the reserve"
    );
    b.edit(0, |u| u.ap = 40);
    assert_eq!(b.crossing_price(start, end), Ok(20), "exactly one crossing");
    assert_eq!(
        b.crossing_price(end, start),
        Err(Rejection::Landing),
        "reject an outdated origin"
    );
}

#[rstest]
fn a_deliberate_opening_survives_the_patrol_and_replay(#[from(tenement)] mut b: Battle) {
    b.select(3);
    b.record();
    b.act(STREET).expect("approach");
    b.operate(DoorAction::Open(frontage()))
        .expect("refresh door action");
    b.end().expect("patrol takes its turn");
    let replay = b
        .tape
        .as_ref()
        .expect("orders")
        .replay()
        .expect("patrol replay");
    for battle in [&b, &replay] {
        assert_eq!(battle.turn, 2, "the patrol must finish");
        assert!(battle.sees(STREET, FLAT), "an open door stays open");
        assert_eq!(
            battle.map.board.partitions.action(frontage()),
            Some(DoorAction::Close(frontage())),
            "the next order should close the door"
        );
    }
}

#[test]
fn every_authored_entrance_can_be_used_from_either_face() {
    use crate::play::board::Partition;

    let mut doors = 0;
    for id in 1..=29 {
        let mut b = Battle::new(District::tower(id, 0).expect("campaign stage")).expect("squad");
        for slot in 1..7 {
            b.edit(slot, |u| u.hp = 0);
        }
        let links = b.map.board.links.clone();
        assert!(!links.is_empty(), "stage {id} needs a link");
        for (from, to) in links {
            b.edit(0, |u| u.pos = from);
            assert_eq!(
                b.crossing_price(from, to.destination),
                Ok(20),
                "stage {id} at {from:?}"
            );
        }
        let sides: Vec<_> = b.map.board.partitions.iter().collect();
        for (side, kind) in sides {
            let Some(order) = b.map.board.partitions.action(side) else {
                assert_eq!(
                    kind,
                    Partition::Wall,
                    "stage {id} missed a leaf at {side:?}"
                );
                continue;
            };
            doors += 1;
            assert_eq!(kind, Partition::Door, "stage {id} offered a wall");
            for face in [side.front, side.back] {
                b.edit(0, |u| u.pos = face);
                assert!(
                    b.map.board.partitions.adjacent(face).any(|o| o == order),
                    "stage {id} cannot find the door at {face:?}"
                );
                assert_eq!(b.door_price(order), Ok(4), "stage {id} at {face:?}");
            }
        }
    }
    assert!(doors > 0, "the sweep must include a working door");
}

#[rstest]
fn a_closed_door_retains_both_sides_intelligence_in_replay() {
    let mut b = Battle::new(District::tower(10, 0).expect("authored map")).expect("squad");
    let inner = Pos(2, -3, 0);
    let outer = Pos(1, -3, 0);
    let side = Side::between(inner, outer);
    b.select(3);
    b.record();
    b.act(inner).expect("reach the inner threshold");
    let guard = b.unit(4).expect("rifle guard").pos;
    assert!(!b.sees(inner, guard), "the shut leaf hides the guard");
    assert_eq!(
        b.goal(4),
        Some(outer),
        "the guard last saw Indigo outside the threshold"
    );
    assert!(
        !b.sightings(guard).iter().any(|(slot, _)| *slot == 3),
        "the guard cannot see Indigo through the shut leaf"
    );

    let before_ap = b.unit(3).expect("Indigo at the threshold").ap;
    b.operate(DoorAction::Open(side))
        .expect("open the threshold");
    assert!(b.sees(inner, guard), "the open leaf reveals the guard");
    assert!(
        b.sightings(guard).iter().any(|(slot, _)| *slot == 3),
        "the open leaf reveals Indigo to the guard"
    );
    assert_eq!(
        b.goal(4),
        Some(inner),
        "the guard records Indigo's position"
    );
    b.operate(DoorAction::Close(side))
        .expect("close the threshold");
    assert_eq!(
        b.unit(3).expect("Indigo after closing").ap,
        before_ap - 8,
        "two explicit door orders each cost four AP"
    );
    assert!(!b.sees(inner, guard), "closing removes current sight");
    assert!(
        !b.sightings(guard).iter().any(|(slot, _)| *slot == 3),
        "closing removes the guard's current sight"
    );
    assert!(
        b.seen.contains(&guard),
        "the player retains the guard's last position"
    );
    assert_eq!(
        b.goal(4),
        Some(inner),
        "the guard retains Indigo's last position"
    );

    check_threshold_replay(&b, inner, guard, side);
}

/// Compare both sides' knowledge with replay at each door transition.
fn check_threshold_replay(b: &Battle, inner: Pos, guard: Pos, side: Side) {
    let tape = b.tape.as_ref().expect("recorded orders");
    assert_eq!(tape.len(), 3, "one move and two door orders were recorded");
    let opened = tape.through(2).expect("open-door prefix");
    assert!(opened.sees(inner, guard), "replayed open door grants sight");
    assert_eq!(
        opened.goal(4),
        Some(inner),
        "replayed guard contact is current"
    );
    let replay = tape.replay().expect("closed-door replay");
    assert!(!replay.sees(inner, guard), "replayed close removes sight");
    assert_eq!(replay.seen, b.seen, "replay retains the player's memory");
    assert_eq!(
        replay.contacts, b.contacts,
        "replay retains defender memory"
    );
    assert_eq!(
        replay.unit(3),
        b.unit(3),
        "replay preserves AP and position"
    );
    assert_eq!(
        replay.map.board.partitions.action(side),
        Some(DoorAction::Open(side)),
        "the replayed closed door offers an open order"
    );
}
