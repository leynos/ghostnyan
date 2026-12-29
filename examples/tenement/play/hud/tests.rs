//! Keep orders independent of pointer and playback timing.
use super::{Game, signals::Feedback};
use crate::play::{
    Key,
    NamedKey,
    Pos,
    battle::{Aim, Notice},
};
#[test]
fn reverse_mid_slide() {
    let mut fx = Feedback::default();
    fx.track(Some((0, 0)));
    fx.track(Some((56, 28)));
    assert_eq!(fx.focus, Some((28, 14)), "half a tile per tick");
    fx.track(Some((0, 0)));
    assert_eq!(fx.focus, Some((0, 0)), "new input replaces old target");
    fx.track(None);
    assert_eq!(fx.focus, None, "no stale pointer");
}

#[test]
fn hit_only() {
    let mut fx = Feedback::default();
    let p = Pos(1, 2, 0);
    for damage in [4, 0] {
        fx.commit(
            p,
            Notice::Fire {
                actor: 0,
                target: 5,
                aim: Aim::Snap,
                damage,
                roll: 35,
            },
            3,
        );
        assert_eq!(
            fx.impact,
            (damage > 0).then_some((p, 3)),
            "miss clears impact"
        );
    }
}

#[rstest::rstest]
#[case(true)]
#[case(false)]
fn movement(#[case] reduced: bool) {
    let mut game = Game::start(1, 0, false).expect("load test operation");
    if reduced {
        game.key(&Key::Character("f".into())).expect("accept input");
    }
    let target = Pos(-3, 4, 0);
    game.hover = Some(target);
    game.click().expect("process click");
    assert_eq!(game.confirm, Some(target), "click should only preview");
    game.key(&Key::Named(NamedKey::Enter))
        .expect("accept input");
    let unit = game.battle.unit(0).expect("no scout");
    assert_eq!(
        (unit.pos, unit.ap),
        (target, 96),
        "commit before presenting"
    );
    let mut frames = Vec::new();
    while let Some(frame) = game.playback.sample() {
        frames.push(frame);
        game.playback.next();
    }
    if reduced {
        assert!(
            frames.is_empty(),
            "reduced motion should have no queued frames"
        );
    } else {
        let points = frames
            .iter()
            .filter(|f| f.active(0))
            .filter_map(|f| f.pose(0))
            .map(|p| p.foot.point)
            .collect::<Vec<_>>();
        assert_eq!(points.len(), 8, "one 30 Hz step contains eight samples");
        assert_eq!(points.get(4), Some(&(372, 444)), "half-step stays attached");
    }
}

#[test]
fn orders_wait_for_the_presented_state() {
    let mut game = Game::start(1, 0, false).expect("load test operation");
    game.battle.record();
    game.key(&Key::Character("g".into())).expect("accept input");
    let expected = game.battle.sight();
    assert_eq!(
        expected.unit(0).map(|u| u.reserve),
        Some(20),
        "first reserve must commit"
    );
    for key in [
        Key::Character("g".into()),
        Key::Character("2".into()),
        Key::Named(NamedKey::Space),
    ] {
        game.key(&key).expect("accept input");
    }
    game.hover = Some(Pos(-3, 4, 0));
    game.click().expect("process click");
    game.click().expect("process click");
    assert_eq!(
        game.battle.sight(),
        expected,
        "button repeats must not enqueue spending or move through a hidden future position"
    );
    assert_eq!(game.confirm, None, "no stale order while watching");
    game.key(&Key::Named(NamedKey::Enter))
        .expect("accept input");
    assert!(
        !game.playback.playing(),
        "Enter dismisses just the current order"
    );
    game.key(&Key::Character("g".into())).expect("accept input");
    assert_eq!(
        game.battle.unit(0).map(|u| u.reserve),
        Some(0),
        "next order accepted after skip"
    );
}

#[test]
fn footer_does_not_announce_the_future() {
    let mut game = Game::start(1, 0, false).expect("load test operation");
    let before = game.draw(0).expect("render test frame");
    game.key(&Key::Character("g".into())).expect("accept input");
    let windup = game.draw(1).expect("render test frame");
    let panel =
        |im: &image::RgbaImage| image::imageops::crop_imm(im, 195, 790, 245, 135).to_image();
    assert!(
        panel(&before) == panel(&windup),
        "reserve changes only when her stance is set"
    );
    game.key(&Key::Named(NamedKey::Enter))
        .expect("accept input");
    let after = game.draw(2).expect("render test frame");
    assert!(
        panel(&windup) != panel(&after),
        "finished action must update the portrait panel"
    );
}

#[test]
fn same_hover_reprices_after_weapon_change() {
    let mut game = Game::start(1, 0, false).expect("load test operation");
    game.battle.select(3);
    game.hover = Some(Pos(4, 2, 0));
    game.draw(1).expect("render test frame");
    let before = game.feedback.preview.clone();
    assert!(
        matches!(before, Some((_, super::Order::Shoot { .. }))),
        "fixture needs an affordable shot"
    );
    game.key(&Key::Character("a".into())).expect("accept input");
    game.draw(2).expect("render test frame");
    assert_ne!(
        before, game.feedback.preview,
        "same hit box must now quote the aimed cost"
    );
}

#[test]
fn footsteps_hide_the_floor_but_never_cover_the_health_bar() {
    let mut game = Game::start(1, 0, false).expect("load test operation");
    let frame = crate::play::motion::Frame::rest(&game.battle.sight());
    game.feedback.update(&game.battle, &frame, (None, 1));
    let back = game
        .backdrop(crate::district::Ambient {
            tick: 0,
            flashes: true,
        })
        .expect("render backdrop");
    let mut marked = back.clone();
    game.hud.board(&mut marked, &game, &frame);
    let mut cast = back.clone();
    game.paint_cast(&mut cast, &frame).expect("draw actors");
    let (x, y) = frame.pose(0).expect("missing scout").foot.point;
    let actual = game
        .hud
        .draw(&game, back.clone(), &frame)
        .expect("render test frame");
    let mut intersections = 0;
    for u in x - 35..=x + 35 {
        for v in y - 18..=y + 8 {
            let point = (
                u32::try_from(u).expect("coordinate fits"),
                u32::try_from(v).expect("coordinate fits"),
            );
            if marked.get_pixel(point.0, point.1) != back.get_pixel(point.0, point.1)
                && cast.get_pixel(point.0, point.1) != back.get_pixel(point.0, point.1)
                && actual.get_pixel(point.0, point.1) == cast.get_pixel(point.0, point.1)
            {
                intersections += 1;
            }
        }
    }
    assert!(
        intersections > 10,
        "opaque soles should completely cover {intersections} illuminated texels"
    );
    let hp = (
        u32::try_from(x).expect("coordinate fits"),
        u32::try_from(y - 109).expect("coordinate fits"),
    );
    assert_ne!(
        cast.get_pixel(hp.0, hp.1).0,
        super::GOLD,
        "colour precondition for health marker"
    );
    assert_eq!(
        actual.get_pixel(hp.0, hp.1).0,
        super::GOLD,
        "selection bar must cover the upper silhouette"
    );
}

#[test]
fn marker_moves_with_the_boot_through_a_storey_change() {
    let mut game = Game::city(1, 0, false).expect("load district");
    game.tick(0).expect("advance clock");
    game.execute(Pos(-8, -3, 1)).expect("execute order");
    let mut steps = 0;
    let mut prev = None;
    let mut blend = false;
    for tick in 1..=280 {
        game.tick(tick).expect("advance clock");
        let Some(frame) = game.playback.sample() else {
            break;
        };
        game.feedback.update(&game.battle, &frame, (None, tick));
        if !frame.active(0) {
            continue;
        }
        let pose = frame.pose(0).expect("climber missing");
        assert_eq!(
            game.feedback.selected,
            Some(pose.foot),
            "sole drift on tick {tick}"
        );
        let (x, y) = game.camera.window.project(pose.foot.point);
        if let Some((a, b)) = prev {
            assert!(
                i32::abs(x - a) <= 28 && i32::abs(y - b) <= 24,
                "camera skipped at {tick} from {a},{b} to {x},{y}"
            );
        }
        prev = Some((x, y));
        if game.level == 1 && game.strength(1) > 0 && game.strength(1) < 255 {
            blend = true;
            assert_eq!(
                game.strength(0) + game.strength(1),
                255,
                "floor dissolve lost a layer"
            );
            assert_eq!(
                frame
                    .people(&game)
                    .find(|(i, _)| *i == 0)
                    .map(|(_, p)| p.alpha),
                Some(255),
                "climber must stay solid during cut"
            );
        }
        steps += 1;
    }
    assert!(
        steps > 64 && blend,
        "expected walking and a full flight with an intermediate cut"
    );
    assert!(!game.playback.playing(), "arrive on the new deck");
    assert_eq!(game.level, 1, "camera follows player to the upper floor");
}

#[rstest::rstest]
#[case::opaque([38, 164, 254, 255])]
#[case::glass([244, 255, 198, 133])]
#[case::invisible([129, 121, 233, 0])]
fn opaque_panel_and_translucent_edges_share_clipping(#[case] ink: super::Ink) {
    let mut picture = image::RgbaImage::from_pixel(21, 12, image::Rgba([98, 170, 63, 201]));
    let mut reference = picture.clone();
    for (x, y, width, height) in [
        (-3, 1, 26, 4),
        (12, 7, 12, 8),
        (8, -4, 2, 11),
        (30, 1, 3, 2),
        (4, 5, 0, 8),
        (8, 9, -1, 4),
        (0, 0, 21, 1),
    ] {
        super::bar(&mut picture, (x, y), (width, height), ink);
        for v in y..y + height {
            for u in x..x + width {
                super::dot(&mut reference, u, v, ink);
            }
        }
        assert_eq!(
            picture, reference,
            "clipping at ({x}, {y}) with extent {width} by {height}"
        );
    }
}
