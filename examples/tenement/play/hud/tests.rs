//! Keep orders independent of pointer and playback timing.
use super::{Game, signals::Feedback};
use crate::play::{
    Key,
    NamedKey,
    Pos,
    battle::{Action, Aim, Event, Exchange, Weapon},
};

#[rstest::rstest]
#[case::no_session(None, "OFF")]
#[case::opening(Some(crate::play::audio::Status::Starting), "...")]
#[case::connected(Some(crate::play::audio::Status::On), "ON")]
#[case::failed_or_muted(Some(crate::play::audio::Status::Off), "OFF")]
fn ribbon_sound_label(#[case] status: Option<crate::play::audio::Status>, #[case] expected: &str) {
    let mut game = Game::start(2, 0, false).expect("start the ribbon fixture");
    game.apply(crate::profile::Options::default())
        .expect("enable campaign controls");
    let mut actual = image::RgbaImage::new(1440, 980);
    game.hud.ribbon(&mut actual, &game, status.as_ref());
    let mut reference = image::RgbaImage::from_pixel(1440, 980, image::Rgba([31, 39, 51, 255]));
    game.hud.fonts.text(
        &mut reference,
        ((205, 951), 17, super::PAPER),
        &format!("DRAG MIDDLE   M SOUND {expected}   ESC PAUSE"),
    );
    let line =
        |frame: &image::RgbaImage| image::imageops::crop_imm(frame, 205, 951, 700, 24).to_image();
    assert!(
        line(&actual) == line(&reference),
        "campaign ribbon should show M SOUND {expected}"
    );
}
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

#[rstest::rstest]
#[case::baton(Weapon::Baton)]
#[case::rifle(Weapon::Standard)]
fn hit_only(#[case] weapon: Weapon) {
    let mut fx = Feedback::default();
    fx.reduced = true;
    let sight = crate::play::Battle::new(
        crate::play::District::generate(1, 0).expect("test fixture generate"),
    )
    .expect("test fixture new")
    .sight();
    let p = sight.unit(0).expect("visible operative").pos;
    for damage in [4, 0] {
        let event = Event {
            sight,
            action: Action::Attack(Exchange {
                origin: Some((4, weapon)),
                hit: Some((0, Aim::Snap, damage)),
            }),
        };
        fx.commit(&[event], 3);
        assert_eq!(
            fx.impact,
            (damage > 0).then_some((p, 3)),
            "only positive observed damage from {weapon:?} should show an impact"
        );
    }
}

#[rstest::rstest]
#[case(true)]
#[case(false)]
fn movement(#[case] reduced: bool) {
    let mut game = Game::start(1, 0, false).expect("test fixture start");
    if reduced {
        game.key(&Key::Character("f".into()))
            .expect("test fixture key");
    }
    let target = Pos(-3, 4, 0);
    game.hover = Some(target);
    game.click().expect("test fixture click");
    assert_eq!(game.confirm, Some(target), "click should only preview");
    game.key(&Key::Named(NamedKey::Enter))
        .expect("test fixture key");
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
    let mut game = Game::start(1, 0, false).expect("test fixture start");
    game.battle.record();
    game.key(&Key::Character("g".into()))
        .expect("test fixture key");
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
        game.key(&key).expect("test fixture key");
    }
    game.hover = Some(Pos(-3, 4, 0));
    game.click().expect("test fixture click");
    game.click().expect("test fixture click");
    assert_eq!(
        game.battle.sight(),
        expected,
        "button repeats must not enqueue spending or move through a hidden future position"
    );
    assert_eq!(game.confirm, None, "no stale order while watching");
    game.key(&Key::Named(NamedKey::Enter))
        .expect("test fixture key");
    assert!(
        !game.playback.playing(),
        "Enter dismisses just the current order"
    );
    game.key(&Key::Character("g".into()))
        .expect("test fixture key");
    assert_eq!(
        game.battle.unit(0).map(|u| u.reserve),
        Some(0),
        "next order accepted after skip"
    );
}

#[test]
fn footer_does_not_announce_the_future() {
    let mut game = Game::start(1, 0, false).expect("test fixture start");
    game.prepare_frame(0).expect("test fixture prepare frame");
    let before = game.draw(0).expect("test fixture draw");
    game.key(&Key::Character("g".into()))
        .expect("test fixture key");
    game.prepare_frame(1).expect("test fixture prepare frame");
    let windup = game.draw(1).expect("test fixture draw");
    let panel =
        |im: &image::RgbaImage| image::imageops::crop_imm(im, 195, 790, 245, 135).to_image();
    assert!(
        panel(&before) == panel(&windup),
        "reserve changes only when her stance is set"
    );
    game.key(&Key::Named(NamedKey::Enter))
        .expect("test fixture key");
    game.prepare_frame(2).expect("test fixture prepare frame");
    let after = game.draw(2).expect("test fixture draw");
    assert!(
        panel(&windup) != panel(&after),
        "finished action must update the portrait panel"
    );
}

#[test]
fn same_hover_reprices_after_weapon_change() {
    let mut game = Game::start(1, 0, false).expect("test fixture start");
    game.battle.select(3);
    game.hover = Some(Pos(4, 2, 0));
    game.prepare_frame(1).expect("test fixture prepare frame");
    game.draw(1).expect("test fixture draw");
    let before = game.feedback.preview.clone();
    assert!(
        matches!(before, Some((_, super::Order::Shoot { .. }))),
        "fixture needs an affordable shot"
    );
    game.key(&Key::Character("a".into()))
        .expect("test fixture key");
    game.prepare_frame(2).expect("test fixture prepare frame");
    game.draw(2).expect("test fixture draw");
    assert_ne!(
        before, game.feedback.preview,
        "same hit box must now quote the aimed cost"
    );
}

#[test]
fn footsteps_hide_the_floor_but_never_cover_the_health_bar() {
    let mut game = Game::start(1, 0, false).expect("test fixture start");
    let frame = crate::play::motion::Frame::rest(&game.battle.sight());
    game.feedback.update(&game.battle, &frame, (None, 1));
    let back = game
        .backdrop(crate::district::Ambient {
            tick: 0,
            flashes: true,
        })
        .expect("test fixture backdrop");
    let mut marked = back.clone();
    game.hud.board(&mut marked, &game, &frame);
    let mut cast = back.clone();
    game.paint_cast(&mut cast, &frame)
        .expect("test fixture paint cast");
    let (x, y) = frame.pose(0).expect("missing scout").foot.point;
    let actual = game
        .hud
        .draw(&game, back.clone(), &frame)
        .expect("test fixture draw");
    let mut intersections = 0;
    for u in x - 35..=x + 35 {
        for v in y - 18..=y + 8 {
            let (column, row) = (
                u32::try_from(u).expect("test fixture try from"),
                u32::try_from(v).expect("test fixture try from"),
            );
            let floor = back.get_pixel(column, row);
            let boot = cast.get_pixel(column, row);
            let overlap = marked.get_pixel(column, row) != floor && boot != floor;
            if overlap && actual.get_pixel(column, row) == boot {
                intersections += 1;
            }
        }
    }
    assert!(
        intersections > 10,
        "opaque soles should completely cover {intersections} illuminated texels"
    );
    let hp = (
        u32::try_from(x).expect("test fixture try from"),
        u32::try_from(y - 109).expect("test fixture try from"),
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
    let mut game = Game::city(1, 0, false).expect("test fixture city");
    game.tick(0).expect("test fixture tick");
    game.execute(Pos(-8, -3, 1)).expect("test fixture execute");
    let mut steps = 0;
    let mut prev = None;
    let mut blend = false;
    for tick in 1..=280 {
        game.tick(tick).expect("test fixture tick");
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
        check_camera_step(prev, (x, y), tick);
        prev = Some((x, y));
        if game.level == 1 && (1..255).contains(&game.strength(1)) {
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

#[test]
fn reduced_baton_hit_survives_the_strike_notice() {
    let mut game = Game::start(1, 0, false).expect("test fixture start");
    game.feedback.reduced = true;
    game.battle.select(3);
    game.execute(Pos(4, 3, 0)).expect("test fixture execute");
    game.battle.output = crate::play::battle::Weapon::Baton;
    let target = Pos(4, 2, 0);
    let hp = game.battle.unit(5).expect("shield missing").hp;
    game.execute(target).expect("test fixture execute");
    assert!(
        matches!(game.battle.notice, crate::play::battle::Notice::Strike),
        "the baton must resolve: {:?}",
        game.battle.notice
    );
    assert!(
        game.battle.unit(5).is_some_and(|u| u.hp < hp),
        "the strike must deal damage"
    );
    assert_eq!(
        game.feedback.impact.map(|(p, _)| p),
        Some(target),
        "a damaging baton strike must mark the target"
    );
    let impact = game.feedback.impact;
    game.hover = Some(game.battle.unit(1).expect("teammate").pos);
    game.click().expect("select teammate");
    assert_eq!(
        game.battle.selected, 1,
        "a friendly click must select the teammate"
    );
    assert_eq!(
        game.feedback.impact, impact,
        "selection must preserve the original target and clock"
    );
}

#[test]
fn package_drop_keeps_the_lethal_impact() {
    let mut game = Game::start(1, 0, false).expect("test fixture start");
    game.feedback.reduced = true;
    game.battle.watch();
    let target = game
        .battle
        .shoot_courier()
        .expect("test fixture shoot courier");
    game.present();
    assert!(
        matches!(game.battle.notice, crate::play::battle::Notice::Drop),
        "the package drop must supersede the fire notice"
    );
    assert_eq!(
        game.battle.map.cache, target,
        "the package must fall at the courier's feet"
    );
    assert_eq!(
        game.feedback.impact.map(|(p, _)| p),
        Some(target),
        "a package drop must not erase the lethal impact"
    );
}

/// Bound inter-frame camera displacement during a climb.
fn check_camera_step(prev: Option<(i32, i32)>, (x, y): (i32, i32), tick: usize) {
    if let Some((a, b)) = prev {
        assert!(
            i32::abs(x - a) <= 28 && i32::abs(y - b) <= 24,
            "camera skipped at {tick} from {a},{b} to {x},{y}"
        );
    }
}
