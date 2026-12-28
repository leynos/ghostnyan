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
fn movement(#[case] reduced: bool) -> crate::Result<()> {
    let mut game = Game::start(1, 0, false)?;
    if reduced {
        game.key(&Key::Character("f".into()))?;
    }
    let target = Pos(-3, 4, 0);
    game.hover = Some(target);
    game.click()?;
    assert_eq!(game.confirm, Some(target), "click should only preview");
    game.key(&Key::Named(NamedKey::Enter))?;
    let unit = game.battle.unit(0).ok_or("no scout")?;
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
    Ok(())
}

#[test]
fn orders_wait_for_the_presented_state() -> crate::Result<()> {
    let mut game = Game::start(1, 0, false)?;
    game.battle.record();
    game.key(&Key::Character("g".into()))?;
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
        game.key(&key)?;
    }
    game.hover = Some(Pos(-3, 4, 0));
    game.click()?;
    game.click()?;
    assert_eq!(
        game.battle.sight(),
        expected,
        "button repeats must not enqueue spending or move through a hidden future position"
    );
    assert_eq!(game.confirm, None, "no stale order while watching");
    game.key(&Key::Named(NamedKey::Enter))?;
    assert!(
        !game.playback.playing(),
        "Enter dismisses just the current order"
    );
    game.key(&Key::Character("g".into()))?;
    assert_eq!(
        game.battle.unit(0).map(|u| u.reserve),
        Some(0),
        "next order accepted after skip"
    );
    Ok(())
}

#[test]
fn footer_does_not_announce_the_future() -> crate::Result<()> {
    let mut game = Game::start(1, 0, false)?;
    let before = game.draw(0)?;
    game.key(&Key::Character("g".into()))?;
    let windup = game.draw(1)?;
    let panel =
        |im: &image::RgbaImage| image::imageops::crop_imm(im, 195, 790, 245, 135).to_image();
    assert!(
        panel(&before) == panel(&windup),
        "reserve changes only when her stance is set"
    );
    game.key(&Key::Named(NamedKey::Enter))?;
    let after = game.draw(2)?;
    assert!(
        panel(&windup) != panel(&after),
        "finished action must update the portrait panel"
    );
    Ok(())
}

#[test]
fn same_hover_reprices_after_weapon_change() -> crate::Result<()> {
    let mut game = Game::start(1, 0, false)?;
    game.battle.select(3);
    game.hover = Some(Pos(4, 2, 0));
    game.draw(1)?;
    let before = game.feedback.preview.clone();
    assert!(
        matches!(before, Some((_, super::Order::Shoot { .. }))),
        "fixture needs an affordable shot"
    );
    game.key(&Key::Character("a".into()))?;
    game.draw(2)?;
    assert_ne!(
        before, game.feedback.preview,
        "same hit box must now quote the aimed cost"
    );
    Ok(())
}

#[test]
fn footsteps_hide_the_floor_but_never_cover_the_health_bar() -> crate::Result<()> {
    let mut game = Game::start(1, 0, false)?;
    let frame = game.playback.rest(&game.battle.sight());
    game.feedback.update(&game.battle, &frame, (None, 1));
    let back = game.backdrop(0)?;
    let mut marked = back.clone();
    game.hud.board(&mut marked, &game, &frame);
    let mut cast = back.clone();
    game.paint_cast(&mut cast, &frame)?;
    let (x, y) = frame.pose(0).ok_or("missing scout")?.foot.point;
    let actual = game.hud.draw(&game, back.clone(), &frame)?;
    let mut intersections = 0;
    for u in x - 35..=x + 35 {
        for v in y - 18..=y + 8 {
            let point = (u32::try_from(u)?, u32::try_from(v)?);
            if marked[point] != back[point]
                && cast[point] != back[point]
                && actual[point] == cast[point]
            {
                intersections += 1;
            }
        }
    }
    assert!(
        intersections > 10,
        "opaque soles should completely cover {intersections} illuminated texels"
    );
    let hp = (u32::try_from(x)?, u32::try_from(y - 109)?);
    assert_ne!(
        cast[hp].0,
        super::GOLD,
        "colour precondition for health marker"
    );
    assert_eq!(
        actual[hp].0,
        super::GOLD,
        "selection bar must cover the upper silhouette"
    );
    Ok(())
}

#[test]
fn marker_moves_with_the_boot_through_a_storey_change() -> crate::Result<()> {
    let mut game = Game::city(1, 0, false)?;
    game.tick(0)?;
    game.execute(Pos(-8, -3, 1))?;
    let mut steps = 0;
    let mut prev = None;
    let mut blend = false;
    for tick in 1..=280 {
        game.tick(tick)?;
        let Some(frame) = game.playback.sample() else {
            break;
        };
        game.feedback.update(&game.battle, &frame, (None, tick));
        if !frame.active(0) {
            continue;
        }
        let pose = frame.pose(0).ok_or("climber missing")?;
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
    Ok(())
}
