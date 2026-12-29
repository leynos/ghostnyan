//! Exercise public orders and mouse inspection, then repeat through the Bevy replay.
use rstest_bdd_harness_bevy::{BevyAttributePolicy, BevyHarness, BevyScenario};
use rstest_bdd_macros::{given, scenario, then, when};

use super::{Game, guidance::Guide};
use crate::play::{Battle, District, Order, Pos, cast::Id, district::RESIDENTS, view::Lens};

fn present(battle: &Battle) -> Vec<(Id, Pos)> {
    battle
        .map
        .cast
        .visible(&battle.sight())
        .map(|p| (p.actor.id, p.at))
        .collect()
}

#[given("both tenants are detained in No Hot Water")]
fn detained(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    let mut game = Battle::new(District::tower(1, 0).expect("tenement")).expect("deploy");
    game.record();
    let [a, b] = RESIDENTS;
    assert_eq!(
        present(&game),
        [(Id(41), a), (Id(42), b)],
        "the case and tin must belong to different people"
    );
    scenario.with_world(|w| w.insert_non_send(game));
}

#[when("Onyx reaches the tenant with the case")]
fn meet(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let [a, _] = RESIDENTS;
        let route = w
            .non_send_mut::<Battle>()
            .act(a)
            .expect("order")
            .expect("rescue path");
        assert_eq!(
            route.steps.last(),
            Some(&a),
            "must stop on the rescue point"
        );
    });
}

#[then("only Carmen is still waiting at her original rescue sign")]
fn remaining(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let [_, b] = RESIDENTS;
        assert_eq!(
            present(w.non_send::<Battle>()),
            [(Id(42), b)],
            "the second name must not slide into the first slot"
        );
    });
}

#[then("the field record plays back with the same resident")]
fn repeat(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let battle = w.non_send::<Battle>();
        let playback = battle
            .tape
            .as_ref()
            .expect("recorded")
            .replay()
            .expect("replay the order");
        assert_eq!(
            present(&playback),
            present(battle),
            "playback must resolve the same appearance"
        );
    });
}

const KEN: Pos = Pos(4, 2, 0);

#[given("Ken is visible on the subway platform")]
fn platform(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    let mut game = Game::city(12, 0, false).expect("platform");
    game.lens = Lens::Close;
    game.look(KEN).expect("centre on rail crew");
    game.battle.record();
    assert!(
        present(&game.battle).contains(&(Id(54), KEN)),
        "crew member in view"
    );
    scenario.with_world(|w| w.insert_non_send(game));
}

#[when("the player inspects his work area")]
fn inspect(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let mut game = w.non_send_mut::<Game>();
        game.point(Some((736, 402)));
        assert_eq!(game.hover, Some(KEN), "the base must be inspectable");
        game.click().expect("inspect crew");
        game.draw(1).expect("render inspection");
    });
}

#[then("the crew profile costs no action and offers no shot")]
fn read(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let game = w.non_send::<Game>();
        let battle = &game.battle;
        let text = Guide::new(game, &battle.sight())
            .advice()
            .expect("profile")
            .join(" ");
        assert!(
            text.contains("Ken Ito") && text.contains("ON SITE"),
            "worker identification missing in {text}"
        );
        assert_eq!(
            battle.unit(0).expect("Onyx").ap,
            100,
            "inspection leaves all actions"
        );
        assert!(
            matches!(battle.preview(KEN), Order::Denied(_)),
            "a worker cannot be shot"
        );
        assert_eq!(
            battle.tape.as_ref().expect("recorded").len(),
            0,
            "a profile must not enter the replay"
        );
    });
}

#[then("smoke removes Ken from the current observation")]
fn hidden(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
    scenario.with_world(|w| {
        let mut game = w.non_send_mut::<Game>();
        game.battle.smoke = Some(KEN);
        game.point(Some((736, 402)));
        assert!(
            game.hover.is_none(),
            "smoke cannot leave an invisible hit area"
        );
        assert!(
            !present(&game.battle).contains(&(Id(54), KEN)),
            "hide the worker from painters too"
        );
    });
}

#[scenario(path="examples/tenement/play/cast.feature",index=0,harness=BevyHarness,attributes=BevyAttributePolicy)]
fn residents() {}

#[scenario(path="examples/tenement/play/cast.feature",index=1,harness=BevyHarness,attributes=BevyAttributePolicy)]
fn work_area() {}

#[rstest::rstest]
fn the_crane_does_not_erase_the_power_sign() {
    use crate::play::{district::SWITCH, motion::Frame};
    let game = Game::city(27, 0, false).expect("port");
    let frame = Frame::rest(&game.battle.sight());
    let (x, y) = game.screen(SWITCH);
    let mut canvas = image::RgbaImage::new(2592, 1764);
    game.hud.board(&mut canvas, &game, &frame);
    let clear = canvas.clone();
    game.paint_cast(&mut canvas, &frame).expect("paint Lou");
    let mut lettering = 0;
    for row in y + 16..y + 40 {
        for col in x - 32..x + 32 {
            let px = (
                u32::try_from(col).expect("positive x"),
                u32::try_from(row).expect("positive y"),
            );
            if clear.get_pixel(px.0, px.1).0[1] > 220 {
                lettering += 1;
                assert!(
                    canvas.get_pixel(px.0, px.1).0[1] > 186,
                    "lost sign ink at {px:?} under crane"
                );
            }
        }
    }
    assert!(
        lettering >= 35,
        "expected to measure the bright POWER lettering, got {lettering} pixels"
    );
    assert_eq!(
        game.sign((x, y + 26), &frame.sight),
        Some(SWITCH),
        "power sign must remain clickable"
    );
}

/// A visible shot aimed due east at the same height. Only the pose and
/// projection change. The actual deployment supplies the weapon and its size.
#[rstest::rstest]
#[case(1,4,(36,74))]
#[case(1,5,(48,76))]
#[case(6,5,(49,83))]
#[case(25,6,(74,91))]
fn trace_from_the_barrel_only_while_observed(
    #[case] operation: usize,
    #[case] slot: usize,
    #[case] (dx, height): (i32, i32),
) {
    use crate::play::{
        battle::Bearing,
        motion::{Accent, Clip, Frame},
    };
    let mut game = Game::city(operation, 0, false).expect("named deployment");
    let mut seen = game.battle.sight();
    let attacker = game.battle.unit(slot).expect("deployed attacker");
    let mut target = seen.unit(0).expect("Onyx");
    let Pos(col, row, level) = attacker.pos;
    target.pos = Pos(col + 3, row - 3, level);
    game.look(attacker.pos).expect("show attacker's level");
    seen.units = [None; 7];
    *seen.units.get_mut(slot).expect("named slot") = Some(attacker);
    seen.units[0] = Some(target);
    let mut frame = Frame::rest(&seen);
    let shot = frame
        .poses
        .get_mut(slot)
        .and_then(Option::as_mut)
        .expect("visible defender");
    shot.facing = Bearing::towards(attacker.pos, target.pos);
    shot.clip = Clip::Fire;
    shot.image = 3;
    let a = shot.foot.point;
    let b = frame.pose(0).expect("visible mark").foot.point;
    frame.accent = Some((Accent::Fire(Some(a), Some(b), true), 0));
    let (x, y) = game.camera.window.project(a);
    let ink = |f: &Frame| {
        let mut layer = image::RgbaImage::new(2600, 1764);
        super::Hud::overhead(&mut layer, &game, f);
        let left = u32::try_from(x + dx).expect("in frame");
        let top = u32::try_from(y - height - 3).expect("in frame");
        let area = image::imageops::crop_imm(&layer, left, top, 9, 7);
        area.to_image().pixels().any(|p| p.0[3] > 150)
    };
    assert!(
        ink(&frame),
        "the ray misses the barrel at {dx},{height} for slot {slot}"
    );
    let mut hidden = frame;
    hidden.poses[0] = None;
    assert!(!ink(&hidden), "the tracer gave away a hidden target");
    *frame.poses.get_mut(slot).expect("slot") = None;
    assert!(!ink(&frame), "a hidden barrel leaked into the observation");
}
