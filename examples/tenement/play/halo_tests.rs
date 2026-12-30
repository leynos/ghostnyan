//! Verify halo selection, cancellation and phase handover.

use rstest::rstest;
use winit::keyboard::{Key, NamedKey};

use super::{
    Game,
    Pos,
    board::DoorAction,
    controls::{Bounds, Button, Local},
    view::Lens,
};

fn pressed(g: &mut Game, key: NamedKey) { g.key(&Key::Named(key)).expect("handle key"); }
fn click(g: &mut Game, x: i32, y: i32) {
    g.point(Some((x, y)));
    g.click().expect("click");
}
fn middle(Bounds(x, y, width, height): Bounds) -> (i32, i32) {
    (x + width.div_euclid(2), y + height.div_euclid(2))
}
fn focused() -> Game {
    let mut g = Game::city(1, 0, false).expect("tenement");
    g.feedback.reduced = true;
    g.lens = Lens::Close;
    pressed(&mut g, NamedKey::Home);
    g
}

#[rstest]
#[case::standing(false)]
#[case::turn_preview(true)]
fn clicking_the_selected_operative_cancels_the_menu(#[case] preview: bool) {
    let mut g = focused();
    let before = g.battle.sight();
    click(&mut g, 736, 362);
    if preview {
        pressed(&mut g, NamedKey::ArrowRight);
    }
    assert!(g.menu().is_some(), "the menu opens over the operative");
    click(&mut g, 736, 362);
    assert!(g.menu().is_none(), "the second click cancels the menu");
    assert_eq!(g.battle.sight(), before, "cancelling spends nothing");
    click(&mut g, 736, 362);
    assert!(g.menu().is_some(), "a later click starts a fresh menu");
}

#[test]
fn halo_uses_the_same_order_as_the_text_panel() {
    let mut g = focused();
    click(&mut g, 736, 362);
    let before = g.battle.unit(0).expect("Onyx");
    click(&mut g, 736, 430);
    assert_eq!(
        g.battle.unit(0),
        Some(before),
        "the gap cannot issue an order"
    );
    let buttons = g.menu().expect("halo").halo(&g).1.collect::<Vec<_>>();
    let point = |button| {
        let (_, bounds) = buttons
            .iter()
            .find(|(item, _)| *item == button)
            .expect("halo button");
        middle(*bounds)
    };
    click(
        &mut g,
        point(Button::Rotate(super::battle::Spin::Clockwise)).0,
        point(Button::Rotate(super::battle::Spin::Clockwise)).1,
    );
    assert_eq!(g.battle.unit(0), Some(before), "halo preview is free");
    let confirm = point(Button::Commit);
    click(&mut g, confirm.0, confirm.1);
    let after = g.battle.unit(0).expect("Onyx");
    assert_eq!(
        (after.bearing.index(), after.ap),
        (1, 99),
        "halo commits once"
    );
}

#[test]
fn halo_opens_a_real_door_without_moving_the_operative() {
    let mut game = focused();
    game.battle.select(3);
    game.execute(Pos(7, 5, 0)).expect("approach the door");
    pressed(&mut game, NamedKey::Home);
    game.key(&Key::Character("t".into())).expect("open orders");
    let before = game.battle.unit(3).expect("operative at door");
    let door_buttons = game
        .menu()
        .expect("orders")
        .halo(&game)
        .1
        .collect::<Vec<_>>();
    let (_, bounds) = door_buttons
        .into_iter()
        .find(|(button, _)| {
            matches!(button, Button::Tile(offer) if matches!(offer.action,
            Local::Door(DoorAction::Open(_))))
        })
        .expect("open door in halo");
    let (x, y) = middle(bounds);
    click(&mut game, x, y);
    assert_eq!(game.battle.unit(3), Some(before), "preview spends no AP");
    let (centre, buttons) = game.menu().expect("orders").halo(&game);
    let (_, confirm) = buttons
        .into_iter()
        .find(|(button, _)| *button == Button::Commit)
        .expect("confirm button");
    assert!(centre.1 < confirm.1, "commit remains below the operative");
    let confirm_at = middle(confirm);
    click(&mut game, confirm_at.0, confirm_at.1);
    let after = game.battle.unit(3).expect("operative still at door");
    assert_eq!(
        (after.pos, after.ap),
        (before.pos, before.ap - 4),
        "opening costs four AP without moving"
    );
    assert!(
        game.battle.sees(Pos(7, 5, 0), Pos(8, 5, 0)),
        "the door is open"
    );
}

#[rstest]
#[case::near_corner(Pos(-13,-9,0))]
#[case::far_corner(Pos(12, 11, 0))]
fn halo_hit_regions_stay_within_the_map(#[case] eye: Pos) {
    let mut g = focused();
    g.look(eye).expect("move camera");
    g.key(&Key::Character("t".into())).expect("open menu");
    let (centre, buttons) = g.menu().expect("halo").halo(&g);
    assert!(
        (161..=1279).contains(&centre.0),
        "keep the centre inside the map"
    );
    assert!(
        (250..=560).contains(&centre.1),
        "keep the centre off both HUD bands"
    );
    for (button, bounds) in buttons {
        assert!(
            (0..=1440).contains(&bounds.0) && bounds.0 + bounds.2 <= 1440,
            "{button:?} remains reachable horizontally"
        );
        assert!(
            bounds.1 >= 76 && bounds.1 + bounds.3 <= 748,
            "{button:?} remains reachable vertically"
        );
    }
}

#[test]
fn end_turn_button_matches_space_and_ignores_double_clicks() {
    let mut button = focused();
    let mut keyboard = focused();
    click(&mut button, 1300, 953);
    pressed(&mut keyboard, NamedKey::Space);
    assert_eq!(
        button.battle.sight(),
        keyboard.battle.sight(),
        "button and Space share the phase transition"
    );
    let ended = button.battle.sight();
    click(&mut button, 1300, 953);
    assert_eq!(
        button.battle.sight(),
        ended,
        "second click cannot end another phase"
    );
    let after_cooldown = button.last_end_click.expect("phase click timestamp")
        + std::time::Duration::from_millis(301);
    button
        .end_phase_click_at(after_cooldown)
        .expect("end the following phase");
    assert_eq!(
        button.battle.turn,
        ended.turn + 1,
        "a later deliberate click can finish the next phase"
    );
}

#[test]
fn end_turn_button_cannot_steal_an_open_order() {
    let mut game = focused();
    let before = game.battle.sight();
    click(&mut game, 736, 362);
    click(&mut game, 1300, 953);
    assert_eq!(
        game.battle.sight(),
        before,
        "a menu owns all pointer presses"
    );
    assert!(
        game.menu().is_some(),
        "the outside click leaves the order open"
    );
}

#[test]
fn end_turn_button_discards_a_pending_walk_without_playback() {
    let mut game = focused();
    let Pos(x, y, z) = game.battle.operative().expect("Onyx deployed").pos;
    let destination = [
        Pos(x + 1, y, z),
        Pos(x - 1, y, z),
        Pos(x, y + 1, z),
        Pos(x, y - 1, z),
    ]
    .into_iter()
    .find(|&p| matches!(game.battle.preview(p), super::Order::Walk(_)))
    .expect("a neighbouring tile accepts a walk");
    game.hover = Some(destination);
    game.click().expect("pin the walk");
    assert_eq!(
        game.confirm,
        Some(destination),
        "a walk awaits confirmation"
    );
    click(&mut game, 1300, 953);
    assert!(!game.playback.playing(), "reduced motion skips playback");
    assert!(
        matches!(game.battle.preview(destination), super::Order::Walk(_)),
        "the pinned walk is still legal"
    );
    let next = game.battle.sight();
    pressed(&mut game, NamedKey::Enter);
    assert_eq!(
        game.battle.sight(),
        next,
        "Enter cannot carry a walk across phases"
    );
    assert_eq!(game.confirm, None, "phase handover disarms the walk");
}
