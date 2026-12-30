//! Independently check the presentation path against accepted edges and observations.

use image::GenericImageView;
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
fn lou_contact_lookup_centres_the_four_supports() {
    let game = Game::city(27, 0, false).expect("Longshore operation");
    let actor = crate::play::cast::roster()
        .expect("registered cast")
        .person(crate::play::cast::Id(19))
        .expect("Longshore Lou");
    let (shadow, (pivot_x, pivot_y)) = game.contact_art(actor).expect("contact crop");
    let [source_x, source_y] = actor.pivot;
    for (x, y) in [(38, 336), (145, 303), (207, 410), (303, 363)] {
        let col = u32::try_from(pivot_x + x - source_x).expect("support in crop");
        let row = u32::try_from(pivot_y + y - source_y).expect("support in crop");
        assert!(
            col < shadow.width() && row < shadow.height(),
            "support {x},{y} is inside the contact crop"
        );
        assert!(
            shadow.get_pixel(col, row).0[3] > 150,
            "support {x},{y} retains its ground shadow"
        );
    }
}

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
    playback.walk(
        super::stride::Walker { sight, slot: 0 },
        &[p, q, r],
        &Partitions::default(),
    );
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
            .all(|pose| pose.clip == Clip::Pace && pose.facing.index() == expected),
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
        playback
            .pending
            .back()
            .and_then(|frame| frame.pose(0))
            .map(|pose| pose.facing.index()),
        Some(expected),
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
    playback.walk(
        super::stride::Walker { sight, slot: 0 },
        &[lower, upper, lower],
        &Partitions::default(),
    );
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
    if weapon == Weapon::Baton {
        enemy.pos.1 -= 1;
    } else {
        enemy.pos.0 += 1;
    }
    enemy.hp = 60;
    let expected = Bearing::towards(sight.unit(0).expect("shooter").pos, enemy.pos);
    assert_ne!(
        sight.unit(0).expect("shooter").bearing,
        expected,
        "fixture must require an attack turn"
    );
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
        playback.pending.iter().any(|f| f
            .pose(0)
            .is_some_and(|u| { u.clip == action && u.image >= 3 && u.facing == expected })),
        "the source must face the target during its actual attack"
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
        playback.walk(super::stride::Walker { sight, slot: 0 },&route,&Partitions::default());
        let mut previous=Anchor::from(*route.first().expect("route origin"));
        for foot in playback.pending.iter().filter_map(|frame|frame.pose(0).map(|pose|pose.foot)).chain(std::iter::once(point.into())) {
            proptest::prop_assert!(previous.point.0.abs_diff(foot.point.0)<=11 && previous.point.1.abs_diff(foot.point.1)<=11,"foot jumped from {:?} to {:?}",previous,foot);
            previous=foot;
        }
    }
}

#[rstest]
#[case(0, "boot")]
#[case(1, "rung")]
#[case(5, "tread")]
fn sound_belongs_to_the_surface(#[case] run: i32, #[case] cue: &str) {
    let sight = opening().expect("initial sight");
    let p = sight.unit(0).expect("squad").pos;
    let q = if run == 0 {
        Pos(p.0 + 1, p.1, 0)
    } else {
        Pos(p.0, p.1 - run, 1)
    };
    let mut player = Playback::default();
    player.walk(
        super::stride::Walker { sight, slot: 0 },
        &[p, q, p],
        &Partitions::default(),
    );
    let steps = player.pending_cues().collect::<Vec<_>>();
    assert!(
        steps.contains(&cue),
        "expected {cue} for run {run}, heard {steps:?}"
    );
    if run > 0 {
        assert!(
            !steps.contains(&"boot") && !steps.contains(&"heel"),
            "street boots audible on vertical edge {run}"
        );
    }
}

#[test]
fn a_visible_crossing_has_a_latch_at_each_end() {
    let mut game = Game::city(1, 0, false).expect("load district");
    let entrance = Pos(8, 5, 0);
    game.battle.select(3);
    game.hover = Some(entrance);
    game.click().expect("pin doorway");
    game.click().expect("walk");
    let cues = game.playback.pending_cues().collect::<Vec<_>>();
    assert!(
        cues.ends_with(&["open", "boot", "close"]) || cues.ends_with(&["open", "heel", "close"]),
        "one door should enclose one step, heard {cues:?}"
    );
    game.skip().expect("skip");
    assert!(
        game.playback.pending_cues().next().is_none(),
        "skip must discard delayed cues"
    );
}

#[rstest]
#[case(crate::play::battle::Spin::Anticlockwise, [0,7,6,5,4])]
#[case(crate::play::battle::Spin::Clockwise, [0,1,2,3,4])]
fn show_the_selected_half_turn(
    #[case] direction: crate::play::battle::Spin,
    #[case] expected: [u32; 5],
) {
    let mut game = Game::city(1, 0, false).expect("city");
    let turn = (0..4).fold(Turn::default(), |t, _| t.advance(direction));
    game.battle.watch();
    game.battle.turn_in_place(turn);
    game.present();
    let mut arc = game
        .playback
        .pending
        .iter()
        .map(|f| f.pose(0).expect("Onyx").facing.index())
        .collect::<Vec<_>>();
    arc.dedup();
    assert_eq!(arc, expected, "keep the requested half-turn");
    game.skip().expect("finish");
    assert_eq!(
        game.battle.unit(0).expect("actor").bearing.index(),
        4,
        "remain facing west"
    );
}
