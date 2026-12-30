//! Independently check the presentation path against accepted edges and observations.

use rstest::rstest;

use super::*;
use crate::{
    Result,
    play::{
        District,
        Game,
        battle::{Aim, Battle, Exchange, Utility, Weapon},
    },
};

fn opening() -> Result<Sight> { Ok(Battle::new(District::generate(1, 0)?)?.sight()) }

#[rstest]
#[case((1,-1),0)]
#[case((1,0),1)]
#[case((1,1),2)]
#[case((0,1),3)]
#[case((-1,1),4)]
#[case((-1,0),5)]
#[case((-1,-1),6)]
#[case((0,-1),7)]
fn direction_and_rate(#[case] step: Point, #[case] expected: u32) {
    let mut playback = Playback::default();
    let sight = opening().expect("initial sight");
    let p = sight.unit(0).expect("empty deployment").pos;
    let q = Pos(p.0 + step.0, p.1 + step.1, 0);
    let r = Pos(q.0 + step.0, q.1 + step.1, 0);
    playback.walk(sight, 0, &[p, q, r]);
    let poses = playback
        .pending
        .iter()
        .filter(|f| f.active(0))
        .filter_map(|f| f.pose(0))
        .collect::<Vec<_>>();
    let length = if p.planar(q) == 1 { 8 } else { 11 };
    assert_eq!(poses.len(), length * 2, "same speed on consecutive edges");
    assert_eq!(
        poses.get(length).map(|u| u.foot),
        Some(q.into()),
        "stride must cross the join"
    );
    assert!(
        poses
            .iter()
            .all(|pose| pose.clip == Clip::Pace && pose.facing == Bearing(expected)),
        "wrong profile for ground direction {step:?}"
    );
    assert!(
        poses
            .windows(2)
            .all(|pair| pair.first().map(|a| a.foot) != pair.last().map(|a| a.foot)),
        "no duplicate landing frame"
    );
    assert!(
        poses.iter().any(|pose| pose.image > 8),
        "legs must move through a full gait"
    );
    assert_eq!(
        playback.rest(&sight).pose(0).map(|pose| pose.facing),
        Some(Bearing(expected)),
        "hold facing after arrival"
    );
}

#[rstest]
#[case(1, Clip::Rungs, Clip::Rungs)]
#[case(5, Clip::Rise, Clip::Descend)]
fn both_directions(#[case] run: i32, #[case] up: Clip, #[case] down: Clip) {
    let mut playback = Playback::default();
    let sight = opening().expect("initial sight");
    let lower = sight.unit(0).expect("missing squad").pos;
    let upper = Pos(lower.0, lower.1 - run, 1);
    playback.walk(sight, 0, &[lower, upper, lower]);
    let mut poses = playback
        .pending
        .iter()
        .filter_map(|frame| frame.active(0).then(|| frame.pose(0)).flatten())
        .collect::<Vec<_>>();
    let n = poses.len().midpoint(0);
    let middle = poses.get(n).expect("missing landing");
    assert_eq!(
        middle.foot,
        upper.into(),
        "the return must start at the actual landing"
    );
    assert_eq!(poses.get(20).map(|pose| pose.clip), Some(up), "up pose");
    assert_eq!(
        poses.get(n + 20).map(|pose| pose.clip),
        Some(down),
        "down pose"
    );
    let start = *poses.first().expect("missing start");
    poses.push(start);
    for (from, to) in poses.iter().zip(poses.iter().rev()) {
        assert_eq!(
            from.foot, to.foot,
            "ascent and descent must have identical support"
        );
        if from.clip == Clip::Rungs {
            assert_eq!(from.image, to.image, "reverse the grips when descending");
        }
    }
    for (a, b) in poses.iter().zip(poses.iter().skip(1)) {
        assert!(
            a.foot.point.0.abs_diff(b.foot.point.0) <= 6
                && a.foot.point.1.abs_diff(b.foot.point.1) <= 6,
            "foot teleported from {a:?} to {b:?}"
        );
    }
}

#[rstest]
#[case(Weapon::Standard, Aim::Aimed, 68, Some(Clip::Down))]
#[case(Weapon::Baton, Aim::Rifle, 68, Some(Clip::Hurt))]
#[case(Weapon::Quiet, Aim::Snap, 0, None)]
#[case(Weapon::Pistol, Aim::Snap, 12, Some(Clip::Hurt))]
#[case(Weapon::Surge, Aim::Drive, 10, Some(Clip::Hurt))]
fn reaction_matches_damage(
    #[case] weapon: Weapon,
    #[case] aim: Aim,
    #[case] amount: i32,
    #[case] hurt: Option<Clip>,
) {
    let mut sight = opening().expect("initial sight");
    let mut enemy = sight.unit(0).expect("missing squad");
    enemy.pos.0 += 1;
    enemy.hp = 60;
    *sight.units.get_mut(4).expect("missing guard slot") = Some(enemy);
    let mut playback = Playback::default();
    playback.attack(
        &sight,
        Exchange {
            origin: Some((0, weapon)),
            hit: Some((4, aim, amount)),
        },
    );
    let action = if weapon == Weapon::Baton {
        Clip::Strike
    } else {
        Clip::Fire
    };
    assert!(
        playback
            .pending
            .iter()
            .any(|f| f.pose(0).is_some_and(|u| u.clip == action && u.image >= 3)),
        "the source must perform its actual attack"
    );
    let response = playback
        .pending
        .iter()
        .filter_map(|f| f.pose(4))
        .find(|pose| pose.clip != Clip::Rest);
    assert_eq!(
        response.map(|pose| pose.clip),
        hurt,
        "only a lethal core hit drops the guard"
    );
    assert_eq!(
        playback
            .pending
            .iter()
            .filter(|f| !f.sound.is_empty())
            .count(),
        1,
        "one synchronized sound"
    );
}

#[rstest]
#[case(Notice::Use(Utility::Smoke), Clip::Reach)]
#[case(Notice::Use(Utility::Vent), Clip::Reach)]
#[case(Notice::Use(Utility::Reload), Clip::Reload)]
#[case(Notice::Use(Utility::Heal), Clip::Reach)]
#[case(Notice::Use(Utility::Guard), Clip::Brace)]
#[case(Notice::Rescue, Clip::Reach)]
#[case(Notice::Pickup, Clip::Reach)]
#[case(Notice::Offline, Clip::Reach)]
fn interactions(#[case] notice: Notice, #[case] expected: Clip) {
    let mut playback = Playback::default();
    playback.task(&opening().expect("initial sight"), 0, notice);
    assert!(
        playback
            .pending
            .iter()
            .filter_map(|f| f.pose(0))
            .any(|pose| pose.clip == expected && pose.image >= 4),
        "{notice:?} must play through its middle pose"
    );
}

#[test]
fn playback_never_changes_the_command_log() {
    let mut game = Game::start(1, 0, false).expect("load test operation");
    game.battle.record();
    game.execute(Pos(-3, 4, 0)).expect("execute order");
    let raw = game.battle.tape.as_ref().expect("command not recorded");
    let expected = raw.replay().expect("replay the recorded orders").tape;
    let first = game.draw(1).expect("render test frame");
    assert!(
        first == game.draw(1).expect("repeat frame"),
        "a window redraw cannot advance the film"
    );
    for _ in 0..30 {
        game.advance().expect("advance playback");
    }
    assert!(!game.playback.playing(), "playback should have settled");
    assert_eq!(
        game.battle.tape, expected,
        "presentation cannot mutate replay history"
    );
}

#[test]
fn reaction_rises_before_the_trigger() {
    let mut sight = opening().expect("initial sight");
    sight
        .units
        .first_mut()
        .and_then(Option::as_mut)
        .expect("missing shooter")
        .reserve = 20;
    let mut playback = Playback::default();
    playback.attack(
        &sight,
        Exchange {
            origin: Some((0, Weapon::Standard)),
            hit: Some((4, Aim::Snap, 20)),
        },
    );
    let poses = playback
        .pending
        .iter()
        .filter_map(|f| f.pose(0))
        .take_while(|pose| pose.clip != Clip::Fire)
        .filter(|pose| pose.clip == Clip::Brace)
        .map(|pose| pose.image)
        .collect::<Vec<_>>();
    assert!(
        poses.windows(2).any(|pair| pair == [3, 2]),
        "rise before firing, got {poses:?}"
    );
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(32))]
    #[test]
    fn mixed_routes_keep_foot_contact(path in proptest::collection::vec(0..8u8,1..12)) {
        let sight=opening().expect("valid opening");
        let mut point=sight.unit(0).expect("deployed actor").pos;
        let mut route=vec![point];
        for code in path {
            let sign=if point.2==0 {1} else {-1};
            let (x,y,z)=match code {
                0 => (0,-sign,sign),
                1 => (0,-5*sign,sign),
                2 => (1,1,0),
                3 => (1,-1,0),
                4 => (0,1,0),
                5 => (0,-1,0),
                6 => (1,0,0),
                _ => (-1,0,0),
            };
            point=Pos(point.0+x,point.1+y,point.2+z);
            route.push(point);
        }
        let mut playback=Playback::default();
        playback.walk(sight,0,&route);
        let mut previous=Anchor::from(*route.first().expect("route origin"));
        for foot in playback.pending.iter().filter_map(|frame|frame.pose(0).map(|pose|pose.foot)).chain(std::iter::once(point.into())) {
            proptest::prop_assert!(previous.point.0.abs_diff(foot.point.0)<=11 && previous.point.1.abs_diff(foot.point.1)<=11,"foot jumped from {:?} to {:?}",previous,foot);
            previous=foot;
        }
    }
}
