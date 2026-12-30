//! Compare the painted poses at a fixed pivot so a moving camera cannot hide a slide.
use image::{RgbaImage, imageops};
use rstest::rstest;
use rstest_bdd_harness_bevy::{BevyAttributePolicy, BevyHarness, BevyScenario};
use rstest_bdd_macros::{given, scenario, then, when};
use winit::keyboard::{Key, NamedKey};

use super::{Anchor, Clip, Frame};
use crate::play::{Game, cast::Id};

/// Leave the real character at its starting position and hide neighbouring bodies.
fn render(g: &Game, slot: usize, clip: Clip, image: u32) -> RgbaImage {
    let mut seen = g.battle.sight();
    seen.units = std::array::from_fn(|i| (i == slot).then(|| g.battle.unit(i)).flatten());
    let mut frame = Frame::rest(&seen);
    frame.set(slot, clip, image);
    draw(g, frame, slot)
}

/// Stabilize the observed attacker and leave out the HUD and other combatants.
fn draw(g: &Game, mut frame: Frame, slot: usize) -> RgbaImage {
    for (i, body) in frame.poses.iter_mut().enumerate() {
        if i != slot {
            *body = None;
        }
    }
    frame.sight.stations = 0;
    frame.sight.residents = [None; 2];
    frame.sight.cache = None;
    let foot = frame.pose(slot).expect("test actor").foot;
    let (x, y) = g.camera.window.project(foot.point);
    let left = u32::try_from(x - 90).expect("actor on canvas");
    let top = u32::try_from(y - 142).expect("head on canvas");
    let mut screen = RgbaImage::new(left + 180, top + 178);
    g.paint_cast(&mut screen, &frame)
        .expect("paint registered pose");
    imageops::crop_imm(&screen, left, top, 180, 178).to_image()
}

#[rstest]
#[case(1, 4, Clip::Pace, [2, 8])]
#[case(1, 5, Clip::Fire, [0, 4])]
#[case(16, 4, Clip::Hurt, [0, 4])]
#[case(22, 6, Clip::Down, [0, 10])]
#[case(25, 6, Clip::Pace, [1, 5])]
fn perform_at_a_fixed_anchor(
    #[case] stage: usize,
    #[case] slot: usize,
    #[case] clip: Clip,
    #[case] ticks: [u32; 2],
) {
    let [start, end] = ticks;
    let mut g = Game::city(stage, 0, false).expect("expanded stage");
    g.look(g.battle.unit(slot).expect("deployed unit").pos)
        .expect("show its actual storey");
    let person = g.battle.map.cast.defender(slot).expect("named actor");
    let a = render(&g, slot, clip, start);
    let b = render(&g, slot, clip, end);
    for body in [&a, &b] {
        assert!(
            body.pixels().filter(|p| p.0[3] > 70).count() > 500,
            "{} absent from its storey in {clip:?}",
            person.name
        );
    }
    let count = a.pixels().zip(b.pixels()).filter(|(p, q)| p != q).count();
    assert!(
        count > 150,
        "{} changed only {count} pixels in {clip:?} between {start} and {end}",
        person.name
    );
}

/// Remove everyone except one real, observed post. This includes the game's
/// contact shadow, cut plane and per-pixel depth test.
fn post(g: &mut Game, id: usize, tick: usize) -> RgbaImage {
    let (order, place) = g
        .battle
        .map
        .cast
        .stations()
        .enumerate()
        .find(|(_, p)| p.actor.id.0 == id)
        .expect("cast workstation");
    let mut seen = g.battle.sight();
    assert_ne!(
        seen.stations & (1 << order),
        0,
        "post {id} must be visible initially"
    );
    seen.stations = 1 << order;
    seen.units = [None; 7];
    seen.residents = [None; 2];
    seen.cache = None;
    let (x, y) = g.camera.window.project(place.anchor().point);
    let left = u32::try_from(x - 150).expect("post on canvas");
    let top = u32::try_from(y - 280).expect("post in field");
    g.last_tick = Some(tick);
    let mut screen = RgbaImage::new(left + 300, top + 360);
    g.paint_cast(&mut screen, &Frame::rest(&seen))
        .expect("draw workshop");
    imageops::crop_imm(&screen, left, top, 300, 360).to_image()
}

#[rstest]
#[case(26, 40)]
#[case(15, 60)]
#[case(28, 52)]
fn workshop_activity_is_independent_of_breathing(#[case] stage: usize, #[case] id: usize) {
    let mut g = Game::city(stage, 0, false).expect("workstation in district");
    // The original breathing clock repeats exactly every 108 ticks.
    let a = post(&mut g, id, 0);
    let b = post(&mut g, id, 108);
    assert!(a != b, "post {id} has no individual work cycle");
    g.feedback.reduced = true;
    assert!(
        post(&mut g, id, 0) == post(&mut g, id, 108),
        "work at post {id} continued under reduced motion"
    );
}

#[test]
fn bandstand_casts_contact_at_the_outer_feet() {
    let mut g = Game::city(26, 0, false).expect("stadium");
    let layer = post(&mut g, 40, 0);
    // Both points are beneath the outboard shoes and beyond a human shadow.
    for (x, y) in [(45, 293), (245, 305)] {
        let [r, _, _, alpha] = layer.get_pixel(x, y).0;
        assert!(
            r < 10 && alpha > 55,
            "no dark contact patch at {x},{y} under Bandstand: red {r}, alpha {alpha}"
        );
    }
}

/// Test reduced playback against an independently deployed copy of the mission.
fn start(reduced: bool) -> Game {
    let mut game = Game::city(1, 0, false).expect("No Hot Water");
    game.feedback.reduced = reduced;
    game.battle.record();
    game
}

#[given("Jackknife and Regular have sight of the squad")]
fn observed(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    let game = start(false);
    let sight = game.battle.sight();
    for (slot, id) in [(4, 21), (5, 22)] {
        assert!(
            sight.unit(slot).is_some(),
            "defender {id} must be observable"
        );
        let actor = game.battle.map.cast.defender(slot).expect("named defender");
        assert_eq!(
            actor.id,
            Id(id),
            "deployment gave slot {slot} the wrong identity"
        );
    }
    scenario.with_world(|w| w.insert_non_send(game));
}

#[when("the squad hands over the turn without moving")]
fn commit(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let mut game = w.non_send_mut::<Game>();
        game.key(&Key::Named(NamedKey::Space)).expect("end turn");
        assert!(game.playback.playing(), "both exchanges should be queued");
    });
}

/// Require all eight beats and a return to rest without assuming a particular pan duration.
fn exchange(game: &mut Game, slot: usize, tick: &mut usize) {
    let foot = Anchor::from(game.battle.unit(slot).expect("defender").pos);
    let mut seen = 0u16;
    let mut frames = Vec::new();
    while *tick < 140 {
        *tick += 1;
        game.tick(*tick).expect("advance fire");
        let Some(frame) = game.playback.current else {
            continue;
        };
        let Some(pose) = frame.pose(slot) else {
            continue;
        };
        if pose.clip == Clip::Fire {
            assert_eq!(
                pose.foot, foot,
                "recoil carried slot {slot} away from its tile"
            );
            seen |= 1 << pose.image;
            if [0, 4, 7].get(frames.len()) == Some(&pose.image) {
                frames.push(draw(game, frame, slot));
            }
        } else if seen != 0 && pose.clip == Clip::Rest {
            assert_eq!(pose.foot, foot, "slot {slot} moved during recovery");
            break;
        }
    }
    assert!(*tick < 140, "slot {slot} never finished firing");
    assert_eq!(
        seen, 255,
        "slot {slot} did not play all eight recoil drawings"
    );
    compare_frames(&frames, slot);
}

/// A timer alone cannot establish whether any drawn pixels actually changed.
fn compare_frames(frames: &[RgbaImage], slot: usize) {
    let [a, b, c] = frames else {
        panic!("need onset, recoil and recovery for {slot}")
    };
    assert!(
        a != b && b != c,
        "slot {slot} held a single drawing throughout the shot"
    );
    assert_eq!(a, c, "slot {slot} must return to the onset stance");
}

#[then("both named defenders recoil and recover over the same feet")]
fn recoil(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let mut game = w.non_send_mut::<Game>();
        let mut tick = 0;
        exchange(&mut game, 4, &mut tick);
        exchange(&mut game, 5, &mut tick);
    });
}

#[then("reducing motion preserves the recorded turn")]
fn replay(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let live = w.non_send::<Game>();
        let tape = live.battle.tape.as_ref().expect("recorded");
        assert_eq!(tape.len(), 4, "one handover and three enemy decisions");
        let mut still = start(true);
        still
            .key(&Key::Named(NamedKey::Space))
            .expect("resolve without playback");
        assert!(
            !still.playback.playing(),
            "no queued poses in reduced motion"
        );
        assert_eq!(
            still.battle.tape.as_ref(),
            Some(tape),
            "animation changed a decision"
        );
        assert_eq!(
            tape.replay().expect("replay").sight(),
            live.battle.sight(),
            "replaying must reproduce the observations"
        );
    });
}

#[scenario(path="examples/tenement/play/cast.feature",index=2,harness=BevyHarness,attributes=BevyAttributePolicy)]
fn crossfire() {}

/// Inspect every deployed attacker, including repeated loadouts in different stages.
#[test]
fn no_gap_at_the_muzzle() {
    let mut registrations = 0;
    for mission in 1..=29 {
        let game = Game::city(mission, 0, false).expect("deployed cast");
        for slot in 4..=6 {
            let Some(actor) = game.battle.map.cast.defender(slot) else {
                continue;
            };
            registrations += 1;
            inspect_muzzle(&game, slot, actor.id.0);
        }
    }
    assert_eq!(registrations, 30, "every combat post must be checked");
}

fn inspect_muzzle(game: &Game, slot: usize, id: usize) {
    use image::GenericImageView as _;

    use crate::play::battle::Bearing;
    let actor = game.battle.map.cast.defender(slot).expect("named attacker");
    assert_eq!(actor.id, Id(id), "test the assigned uniform");
    let mut sight = game.battle.sight();
    *sight.units.get_mut(slot).expect("attacker") = game.battle.unit(slot);
    let mut frame = Frame::rest(&sight);
    frame.set(slot, Clip::Fire, 3);
    for (x, y) in [
        (1, -1),
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
    ] {
        let bearing = Bearing::towards(super::Pos(0, 0, 0), super::Pos(x, y, 0));
        frame
            .poses
            .get_mut(slot)
            .and_then(Option::as_mut)
            .expect("observed")
            .facing = bearing;
        let (tile, (u, v)) = game
            .defender_art(actor, slot, &frame)
            .expect("drawing at release");
        let (dx, dy) = game.muzzle(slot, bearing).expect("barrel registration");
        let gap = tile
            .pixels()
            .filter(|p| p.2.0[3] > 130)
            .map(|(col, row, _)| {
                let a = col.cast_signed() - u - dx;
                let b = row.cast_signed() - v - dy;
                a * a + b * b
            })
            .min()
            .expect("visible ink");
        assert!(
            gap <= 9,
            "{id}, {bearing:?} has a tracer more than three pixels from the weapon"
        );
    }
}

/// The unassigned guard in the arcade used to flash at the thigh on a SW shot.
#[rstest]
fn the_southwest_patrol_fires_over_the_same_boots() {
    use crate::play::{battle::Bearing, board::Pos};
    let game = Game::city(6, 0, false).expect("patrol beside the shield");
    assert!(
        game.battle.map.cast.defender(4).is_none(),
        "need an unassigned rifle slot"
    );
    let mut sight = game.battle.sight();
    sight.units[4] = game.battle.unit(4);
    let mut frame = Frame::rest(&sight);
    let southwest = Bearing::towards(Pos(0, 0, 0), Pos(0, 1, 0));
    frame.poses[4].as_mut().expect("visible guard").facing = southwest;
    frame.set(4, Clip::Fire, 0);
    let ready = draw(&game, frame, 4);
    frame.set(4, Clip::Fire, 3);
    let release = draw(&game, frame, 4);
    let barrel = |picture: &RgbaImage| {
        imageops::crop_imm(picture, 42, 70, 12, 10)
            .to_image()
            .pixels()
            .filter(|p| p.0[3] > 130)
            .count()
    };
    assert_eq!(barrel(&ready), 0, "the rifle should begin at the chest");
    assert!(
        barrel(&release) > 8,
        "the rifle never cleared the left shoulder"
    );
    for i in 1..8 {
        frame.set(4, Clip::Fire, i);
        let picture = draw(&game, frame, 4);
        let feet = |im: &RgbaImage| imageops::crop_imm(im, 60, 98, 60, 61).to_image();
        assert!(
            feet(&picture) == feet(&ready),
            "the patrol moved its legs or lit its thigh at {i}"
        );
    }
    assert_eq!(
        game.muzzle(4, southwest),
        Some((-42, -68)),
        "the tracer starts at the barrel tip"
    );
}
