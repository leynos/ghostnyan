//! Exercise the control surface at native game pixels, without a display.
use image::GenericImageView;
use rstest::rstest;
use winit::keyboard::{Key, NamedKey};

use super::{Aim, Game, Order, Pos, view::Lens};

fn pressed(g: &mut Game, key: NamedKey) { g.key(&Key::Named(key)).expect("handle key"); }

fn click(g: &mut Game, x: i32, y: i32) {
    g.point(Some((x, y)));
    g.click().expect("click");
}

fn focused() -> Game {
    let mut g = Game::city(1, 0, false).expect("tenement");
    g.feedback.reduced = true;
    g.lens = Lens::Close;
    pressed(&mut g, NamedKey::Home);
    g
}

#[rstest]
#[case(600, 7)]
#[case(1170, 1)]
fn turn_with_buttons(#[case] x: i32, #[case] expected: u32) {
    let mut g = focused();
    let before = g.battle.unit(0).expect("Onyx");
    assert_eq!(g.screen(before.pos), (736, 402), "close lens");
    click(&mut g, 736, 362);
    assert!(
        g.turning().is_some(),
        "clicking your own body opens the compass"
    );
    click(&mut g, x, 825);
    assert_eq!(g.battle.unit(0), Some(before), "free orientation preview");
    click(&mut g, 1198, 888);
    let after = g.battle.unit(0).expect("Onyx");
    assert_eq!(
        (after.bearing.index(), after.ap),
        (expected, 99),
        "commit the indicated arc"
    );
    pressed(&mut g, NamedKey::Enter);
    assert_eq!(g.battle.unit(0), Some(after), "cannot spend twice");
}

#[test]
fn cancel_is_free() {
    let mut g = focused();
    let before = g.battle.unit(0);
    g.key(&Key::Character("t".into())).expect("open palette");
    pressed(&mut g, NamedKey::ArrowLeft);
    pressed(&mut g, NamedKey::Escape);
    assert!(g.turning().is_none(), "close the palette on Escape");
    assert_eq!(g.battle.unit(0), before, "leave bearing and AP alone");
    click(&mut g, 736, 402);
    pressed(&mut g, NamedKey::ArrowRight);
    click(&mut g, 552, 898);
    assert!(g.turning().is_none(), "cancel button works");
    assert_eq!(g.battle.unit(0), before, "mouse cancel spends nothing");
}

#[test]
fn toggle_reprices_a_pinned_target() {
    let mut g = focused();
    g.battle.select(3);
    let (_, shield) = g.battle.observed().find(|(i, _)| *i == 5).expect("shield");
    g.hover = Some(shield.pos);
    g.click().expect("pin shield");
    let before = g.battle.unit(3);
    for (mode, cost, chance) in [(Aim::Aimed, 30, 85), (Aim::Snap, 20, 70)] {
        g.right_click();
        assert_eq!(g.confirm, Some(shield.pos), "keep the chosen target");
        assert_eq!(g.battle.aim, mode, "toggle shot type");
        assert_eq!(
            g.battle.preview(shield.pos),
            Order::Shoot {
                target: 5,
                cost,
                chance
            },
            "use new quote"
        );
        assert_eq!(g.battle.unit(3), before, "right click cannot shoot");
    }
    for key in ["a", "a", "p"] {
        g.key(&Key::Character(key.into())).expect("reprice shield");
        assert_eq!(g.confirm, Some(shield.pos), "keep the pinned shield");
    }
    assert_eq!(g.battle.aim, Aim::Rifle, "let Indigo compare the weapon");
    assert_eq!(g.battle.forecast(5), 43, "surge against equipment");
    assert_eq!(g.battle.unit(3), before, "preview is free");
    g.confirm = Some(Pos(-5, 2, 0));
    g.key(&Key::Character("a".into())).expect("change aim");
    assert_eq!(g.confirm, None, "do not retain a stale walk");
}

#[rstest]
#[case(Lens::Close)]
#[case(Lens::Survey)]
#[case(Lens::Panorama)]
fn middle_drag_follows_the_grab(#[case] lens: Lens) {
    let mut g = focused();
    g.lens = lens;
    g.look(Pos(0, 0, 0)).expect("origin");
    let origin = Pos(0, 0, 0);
    let prior = g.screen(origin);
    let selected = g.battle.unit(0);
    let delta = g.camera.window.canvas((90, 60));
    g.confirm = Some(origin);
    g.middle(Some((600, 310)));
    for i in 1..=30 {
        g.point(Some((600 + i * 3, 310 + i * 2)));
    }
    g.click().expect("ignore click during pan");
    let new = g.screen(origin);
    assert_eq!(
        new,
        (prior.0 + delta.0, prior.1 + delta.1),
        "screen displacement scales with zoom"
    );
    assert_eq!(g.confirm, Some(origin), "preserve the pinned square");
    g.point(None);
    g.point(Some((794, 318)));
    assert_eq!(g.screen(origin), new, "lost focus must release the grab");
    g.middle(Some((500, 300)));
    g.middle(None);
    g.point(Some((512, 300)));
    assert_eq!(g.screen(origin), new, "middle release ends the drag");
    assert_eq!(g.battle.unit(0), selected, "dragging cannot move a unit");
}

#[rstest]
#[case(Pos(-5,2,0))]
#[case(crate::play::district::EXIT)]
#[case(crate::play::district::SWITCH)]
#[case(Pos(4,-7,2))]
fn objective_placard_does_not_send_you_to_the_next_tile(#[case] p: Pos) {
    let mut g = focused();
    g.look(p).expect("centre marker");
    g.point(Some((736, 435)));
    assert_eq!(g.hover, Some(p), "the label belongs to {p:?}");
}

#[test]
fn click_resident_jacket() {
    let mut g = focused();
    let target = Pos(-5, 2, 0);
    g.look(target).expect("centre resident");
    click(&mut g, 728, 351);
    assert_eq!(
        g.confirm,
        Some(target),
        "send the operative to the resident"
    );
    pressed(&mut g, NamedKey::Enter);
    assert_eq!(
        g.battle.rescues.len(),
        1,
        "rescue exactly the one on this tile"
    );
}

#[rstest]
#[case(Pos(-8,2,0),Pos(-8,-3,1))]
#[case(Pos(11,-2,0),Pos(11,-3,1))]
fn climb_from_a_sign_or_the_keyboard(
    #[case] bottom: Pos,
    #[case] top: Pos,
    #[values(false, true)] button: bool,
) {
    let mut g = focused();
    let mut map = super::District::tower(1, 0).expect("stair fixture");
    map.crew[0] = bottom;
    g.battle = super::Battle::new(map).expect("deploy beside link");
    for (a, b) in [(bottom, top), (top, bottom)] {
        let actor = g.battle.unit(0).expect("climber");
        assert_eq!(actor.pos, a, "ready to use stair");
        if button {
            pressed(&mut g, NamedKey::Home);
            click(&mut g, 736, 432);
        } else {
            g.key(&Key::Character("u".into())).expect("use");
        }
        assert_eq!(g.confirm, Some(b), "choose the actual connected landing");
        assert_eq!(g.battle.unit(0), Some(actor), "the preview costs nothing");
        if button {
            click(&mut g, 736, 432);
        } else {
            pressed(&mut g, NamedKey::Enter);
        }
        let after = g.battle.unit(0).expect("arrived");
        assert_eq!(
            (after.pos, after.ap),
            (b, actor.ap - 20),
            "pay for exactly one crossing"
        );
    }
}

#[rstest]
#[case(Pos(-8, 2, 0), Pos(-8, -3, 1))]
#[case(Pos(11, -2, 0), Pos(11, -3, 1))]
fn stationary_sign_click_confirms_crossing(#[case] bottom: Pos, #[case] top: Pos) {
    let mut g = focused();
    let mut map = super::District::tower(1, 0).expect("stair fixture");
    map.crew[0] = bottom;
    g.battle = super::Battle::new(map).expect("deploy on landing");
    pressed(&mut g, NamedKey::Home);
    g.point(Some((736, 432)));
    assert_eq!(g.hover, Some(bottom), "the sign must pick the landing");
    g.click().expect("preview crossing");
    assert_eq!(g.confirm, Some(top), "first click previews the far landing");
    g.click().expect("confirm without pointer movement");
    let actor = g.battle.unit(0).expect("climber");
    assert_eq!(
        (actor.pos, actor.ap),
        (top, 80),
        "second click must cross once"
    );
}

#[test]
fn the_dial_reaches_all_eight_headings_before_spending_points() {
    let mut g = focused();
    let start = g.battle.unit(0);
    g.key(&Key::Character("t".into())).expect("turn");
    let points = [
        (1398, 777),
        (1392, 791),
        (1378, 797),
        (1364, 791),
        (1358, 777),
        (1364, 763),
        (1378, 757),
        (1392, 763),
    ];
    for (i, target) in points.into_iter().enumerate() {
        let image = g.draw(i).expect("show heading");
        for (x, y) in points {
            let selected = image.get_pixel(x, y).0 == super::hud::GREEN;
            assert_eq!(selected, (x, y) == target, "heading {i} at {x},{y}");
        }
        pressed(&mut g, NamedKey::ArrowRight);
    }
    pressed(&mut g, NamedKey::Enter);
    assert_eq!(
        start,
        g.battle.unit(0),
        "a full circuit has no billable turn"
    );
}

#[test]
fn every_compass_button_has_a_footprint() {
    let mut g = focused();
    click(&mut g, 736, 402);
    let palette = g.draw(1).expect("show directions");
    for x in [450, 936] {
        for y in [804, 864] {
            let strip = image::imageops::crop_imm(&palette, x, y, 472, 50);
            let ink = strip
                .pixels()
                .filter(|(_, _, p)| p.0.first().is_some_and(|r| *r > 94))
                .count();
            assert_eq!(
                palette.get_pixel(x + 8, y + 1).0,
                [31, 39, 51, 255],
                "unlit button at {x},{y}"
            );
            assert!(
                ink > 550,
                "empty button at ({x},{y}) with only {ink} bright pixels"
            );
        }
    }
}

#[test]
fn use_away_from_a_landing_explains_the_precondition_and_drops_the_order() {
    let mut g = focused();
    click(&mut g, 680, 290);
    assert!(g.confirm.is_some(), "a route must be pinned initially");
    let before = g.battle.sight();
    g.key(&Key::Character("u".into())).expect("request link");
    assert_eq!(g.confirm.or(g.hover), None, "release the old route");
    let message = g.battle.notice.describe(&g.battle);
    assert!(
        message.contains("STAIR") && message.contains("LADDER"),
        "give a next step: {message}"
    );
    pressed(&mut g, NamedKey::Enter);
    assert_eq!(
        before,
        g.battle.sight(),
        "Enter cannot spend AP on a stale order"
    );
}

#[test]
fn occupied_link_does_not_select_a_squadmate_or_submit_an_old_order() {
    let mut g = focused();
    let mut map = super::District::tower(1, 0).expect("tenement");
    map.crew[0] = Pos(-8, 2, 0);
    map.crew[1] = Pos(-8, -3, 1);
    g.battle = super::Battle::new(map).expect("deploy beside link");
    let before = g.battle.sight();
    g.confirm = Some(Pos(-7, 2, 0));
    g.key(&Key::Character("u".into())).expect("use link");
    assert_eq!(g.confirm, None, "cannot pin an occupied landing");
    assert_eq!(
        g.battle.notice,
        super::battle::Notice::Denied(super::battle::Rejection::Blocked),
        "identify obstruction"
    );
    pressed(&mut g, NamedKey::Enter);
    assert_eq!(
        g.battle.sight(),
        before,
        "an obstructed exit has no side effects"
    );
}

#[test]
fn bell_pavilion_square_next_to_stairs_takes_a_move() {
    let mut g = Game::city(9, 0, false).expect("pavilion");
    g.lens = Lens::Close;
    g.feedback.reduced = true;
    g.look(Pos(-12, 2, 1)).expect("stair approach");
    g.point(Some((960, 346)));
    assert_eq!(
        g.hover,
        Some(Pos(-11, -1, 1)),
        "do not click the stair at (-11,-2) one square too soon"
    );
}
