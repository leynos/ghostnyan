//! Player event boundaries must remain narrower than the privileged replay tape.

use rstest::rstest;

use super::*;
use crate::play::motion::{Clip, Playback};

#[test]
fn interrupted_step_is_visible_before_the_shot() {
    let mut b = Battle::new(District::generate(1, 0).expect("generate compact map"))
        .expect("deploy test squad");
    let start = Pos(-2, 2, 0);
    let step = Pos(-2, 3, 0);
    b.edit(4, |u| u.pos = start);
    b.utility(Utility::Guard).expect("prepare guard");
    b.output = Weapon::Baton;
    b.watch();
    b.begin().expect("apply test order");
    b.resolve(4, Intent::Step(step))
        .expect("resolve enemy action");
    let events = b.take_events();
    let [walk, shot] = events.as_slice() else {
        panic!("unexpected action order {events:?}");
    };
    assert!(
        matches!(&walk.action,Action::Walk(4,p) if p.as_slice()==[start,step]),
        "use both ends of the visible step"
    );
    assert_eq!(
        walk.sight.unit(4).map(|u| u.pos),
        Some(start),
        "the move must begin at the old square"
    );
    assert_eq!(
        shot.sight.unit(4).map(|u| u.pos),
        Some(step),
        "react after entry"
    );
    assert!(
        matches!(
            shot.action,
            Action::Attack(Exchange {
                origin: Some((0, Weapon::Standard)),
                ..
            })
        ),
        "selected baton cannot change the carbine reaction"
    );
}

#[rstest]
#[case(Pos(6, 2, 0), &[false, false, false, false, false, true, true])]
#[case(Pos(0, 2, 0), &[true, true, false, false, false, false, false])]
#[case(Pos(3, 2, 0), &[false, false, true, true, true, false, false])]
fn accepted_route_replays_each_visibility_boundary(#[case] guard: Pos, #[case] expected: &[bool]) {
    let mut battle = Battle::new(District::generate(18, 0).expect("test fixture generate"))
        .expect("test fixture new");
    battle.map.board.floor = (0..=6).map(|x| Pos(x, 0, 0)).collect();
    battle.map.board.cover.clear();
    battle.edit(0, |unit| unit.pos = Pos(0, 0, 0));
    for slot in [1, 2, 3, 5, 6] {
        battle.edit(slot, |unit| unit.pos = Pos(100, 100, 0));
    }
    battle.edit(4, |unit| unit.pos = guard);
    battle.watch();
    let route = battle
        .act(Pos(6, 0, 0))
        .expect("test fixture act")
        .expect("route was not accepted");
    assert_eq!(
        route.steps.len(),
        expected.len(),
        "test route must cross six edges"
    );
    let events = battle.take_events();
    let route_event = events
        .iter()
        .find_map(|event| match &event.action {
            Action::Route(_, _, sights) => Some(sights),
            _ => None,
        })
        .expect("accepted route omitted its observations");
    assert_eq!(
        route_event
            .iter()
            .map(|sight| sight.unit(4).is_some())
            .collect::<Vec<_>>(),
        expected,
        "guard visibility must be captured at every accepted arrival"
    );
    let mut playback = Playback::default();
    playback.schedule(events, &battle.map.board.partitions, false);
    let mut seen = Vec::new();
    while playback.playing() {
        playback.next();
        if let Some(frame) = playback.current {
            seen.push(frame.sight.unit(4).is_some());
        }
    }
    assert_eq!(
        seen.first(),
        expected.first(),
        "departure visibility must agree"
    );
    assert_eq!(
        seen.last(),
        expected.last(),
        "arrival visibility must agree"
    );
    assert_eq!(
        seen.iter().filter(|&&visible| visible).count() > 0,
        expected.contains(&true),
        "intermediate-only guard must be visible during playback"
    );
}

#[rstest]
#[case(true)]
#[case(false)]
fn only_one_endpoint(#[case] entering: bool) {
    let mut b = Battle::new(District::generate(18, 0).expect("generate compact map"))
        .expect("deploy test squad");
    let shown = Pos(-2, 3, 0);
    let unseen = Pos(-6, -6, 0);
    let (from, to) = if entering {
        (unseen, shown)
    } else {
        (shown, unseen)
    };
    b.edit(4, |u| u.pos = from);
    b.watch();
    let before = b.observing();
    b.edit(4, |u| u.pos = to);
    b.crossing(4, before.as_ref());
    let events = b.take_events();
    let [transition] = events.as_slice() else {
        panic!("missing visibility transition {events:?}");
    };
    assert!(
        matches!(transition.action,Action::Contact(4,state) if entering==state),
        "must not interpolate towards a hidden tile"
    );
    let mut playback = Playback::default();
    playback.schedule(events, &b.map.board.partitions, false);
    let mut opacity = Vec::new();
    while playback.playing() {
        playback.next();
        if let Some(frame) = playback.current {
            assert_eq!(
                frame.sight.unit(4).map(|u| u.pos),
                Some(shown),
                "never show the unobserved endpoint"
            );
            opacity.push(frame.pose(4).expect("contact").alpha);
        }
    }
    let ends = if entering { (0, 255) } else { (255, 0) };
    assert_eq!(
        (opacity.first(), opacity.last()),
        (Some(&ends.0), Some(&ends.1)),
        "fade at the known tile"
    );
}

#[test]
fn hidden_turn_has_no_event_or_duration() {
    let mut b = Battle::new(District::generate(18, 0).expect("generate compact map"))
        .expect("deploy test squad");
    b.edit(4, |u| u.pos = Pos(-6, -6, 0));
    assert!(
        b.sight().unit(4).is_none(),
        "guard must be invisible to the squad"
    );
    b.watch();
    let before = b.observing();
    b.edit(4, |u| u.pos = Pos(-5, -6, 0));
    b.crossing(4, before.as_ref());
    b.reporting(4);
    assert!(
        b.take_events().is_empty(),
        "hidden movement and radio activity must not change playback length"
    );
}

#[test]
fn a_report_does_not_reveal_its_recipient() {
    let mut b = Battle::new(District::generate(18, 0).expect("generate compact map"))
        .expect("deploy test squad");
    b.edit(4, |u| u.pos = Pos(-2, 3, 0));
    b.edit(5, |u| u.pos = Pos(-6, -6, 0));
    b.watch();
    b.reporting(4);
    let events = b.take_events();
    let event = events.first().expect("no report");
    assert!(
        matches!(event.action, Action::Report(4)),
        "only the sender belongs in the cue"
    );
    assert!(
        event.sight.unit(5).is_none(),
        "hidden recipient must be absent"
    );
}

#[test]
fn no_motion_when_a_task_fails() {
    let mut b = Battle::new(District::generate(1, 0).expect("generate compact map"))
        .expect("deploy test squad");
    b.watch();
    b.utility(Utility::Reload).expect("apply test order");
    b.act(Pos(30, 0, 0)).expect("resolve order");
    assert!(
        matches!(b.notice, Notice::Denied(_)),
        "both commands must fail validation"
    );
    assert!(b.take_events().is_empty(), "do not act out failed commands");
}

#[test]
fn reduced_mode_keeps_the_final_facing() {
    let mut b = Battle::new(District::generate(1, 0).expect("generate compact map"))
        .expect("deploy test squad");
    b.edit(4, |u| u.pos = Pos(-2, 3, 0));
    let before = crate::play::motion::Frame::rest(&b.sight())
        .pose(0)
        .expect("deployed actor");
    b.watch();
    b.act(Pos(-2, 3, 0)).expect("resolve order");
    let mut playback = Playback::default();
    playback.schedule(b.take_events(), &b.map.board.partitions, true);
    let after = crate::play::motion::Frame::rest(&b.sight())
        .pose(0)
        .expect("no actor");
    assert_ne!(
        before.facing, after.facing,
        "must still turn towards the guard"
    );
    assert_eq!(
        after.facing.index(),
        7,
        "north-east from (-2, 4) to (-2, 3)"
    );
    assert_eq!(after.clip, Clip::Rest, "no lingering attack in low motion");
    assert!(!playback.playing(), "low motion must not queue frames");
}

#[rstest]
#[case(false)]
#[case(true)]
fn first_step_out_of_sight_preserves_deployment_contact(#[case] watching: bool) {
    let mut battle =
        Battle::new(District::tower(7, 0).expect("stage seven")).expect("deploy squad");
    let start = Pos(-2, 2, 0);
    let end = Pos(-2, 3, 0);
    battle.select(3);
    assert_eq!(
        battle.unit(3).expect("Indigo").pos,
        start,
        "Indigo starts in sight"
    );
    let guard = battle.unit(4).expect("rifle patrol").pos;
    assert!(
        battle.sees(guard, start),
        "patrol must see the starting tile"
    );
    assert!(!battle.sees(guard, end), "the first step must break sight");
    if watching {
        battle.watch();
    }
    battle
        .act(end)
        .expect("walk out of sight")
        .expect("accepted route");
    assert_eq!(
        battle.goal(4),
        Some(start),
        "the patrol must remember the last visible tile"
    );
    assert_eq!(
        battle.choose(4).expect("patrol decision"),
        Intent::Step(Pos(2, 1, 0)),
        "investigate the last sighting"
    );
}
