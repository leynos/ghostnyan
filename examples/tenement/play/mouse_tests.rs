//! Exercise map controls with the same native coordinates as the pixels window.

use proptest::prelude::*;
use rstest::{fixture, rstest};
use winit::keyboard::{Key, NamedKey};

use super::{Game, Pos, view::Lens};

#[fixture]
fn field() -> Game {
    let mut game = Game::city(1, 0, false).expect("load the tenement");
    game.feedback.reduced = true;
    game.lens = Lens::Close;
    game.key(&Key::Named(NamedKey::Home)).expect("centre Onyx");
    game
}

fn click(g: &mut Game, point: (i32, i32)) {
    g.point(Some(point));
    g.click().expect("dispatch a button press");
}

#[rstest]
fn floor_buttons_only_move_the_view(mut field: Game) {
    let actor = field.battle.unit(0);
    let initial = (field.pan, field.row);
    let pinned = Pos(-5, 2, 0);
    field.confirm = Some(pinned);
    let up = (877, 38);
    let down = (785, 38);
    click(&mut field, down);
    let disabled = field.draw(0).expect("disabled floor button");
    assert_eq!(
        disabled.get_pixel(744, 12).0,
        [23, 30, 40, 255],
        "the unavailable Down button must render dimly"
    );
    assert_eq!(
        field.confirm,
        Some(pinned),
        "disabled down cannot drop a route"
    );
    for (point, floor) in [(up, 1), (up, 2), (up, 2), (down, 1), (down, 0)] {
        click(&mut field, point);
        if floor == 1 && point == up {
            let enabled = field.draw(1).expect("enabled floor button");
            assert_eq!(
                enabled.get_pixel(744, 12).0,
                [36, 47, 62, 255],
                "the Down button must brighten when a lower floor exists"
            );
        }
        assert_eq!(field.level, floor, "one storey at a time at {point:?}");
        assert_eq!(field.confirm, None, "a new view clears the prior route");
        assert_eq!(field.battle.unit(0), actor, "inspection is free");
        assert_eq!(
            (field.pan, field.row),
            initial,
            "preserve the horizontal view"
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(12))]
    #[test]
    fn floor_buttons_keep_the_battle_unchanged(
        directions in prop::collection::vec(any::<bool>(), 1..40)
    ) {
        let mut game = field();
        let opening = game.battle.sight();
        let mut floor = 0_i32;
        for up in directions {
            let button = if up {
                super::controls::FloorButton::Up
            } else {
                super::controls::FloorButton::Down
            };
            game.browse(button).expect("browse a visible floor");
            floor = (floor + if up { 1 } else { -1 }).clamp(0, 2);
            prop_assert_eq!(game.level, floor, "floor buttons must clamp to three storeys");
            prop_assert_eq!(game.battle.sight(), opening, "inspection cannot spend AP or reveal units");
        }
    }
}

const LOCAL: (i32, i32) = (1160, 827);
const CONFIRM: (i32, i32) = (1160, 888);
const BODY: (i32, i32) = (736, 361);

fn commit_local(g: &mut Game) {
    let before = g.battle.unit(g.battle.selected);
    click(g, BODY);
    assert!(
        g.turning().is_some(),
        "click the operative to open the menu"
    );
    click(g, LOCAL);
    assert_eq!(
        g.battle.unit(g.battle.selected),
        before,
        "inspecting a tile action is free"
    );
    click(g, CONFIRM);
}

#[rstest]
#[case::landing(Pos(-8,2,0))]
#[case::door(Pos(7, 5, 0))]
fn selected_actor_click_cancels_tile_action(mut field: Game, #[case] at: Pos) {
    let mut map = super::District::tower(1, 0).expect("tenement");
    map.crew[0] = at;
    field.battle = super::Battle::new(map).expect("deploy on order tile");
    field
        .key(&Key::Named(NamedKey::Home))
        .expect("centre actor");
    let before = field.battle.sight();
    click(&mut field, BODY);
    assert!(
        field.menu().expect("local menu").has_actions(),
        "tile has local orders"
    );
    click(&mut field, LOCAL);
    assert!(field.menu().is_some(), "preview action without committing");
    click(&mut field, BODY);
    assert!(
        field.menu().is_none(),
        "click body to cancel the local action"
    );
    assert_eq!(
        field.battle.sight(),
        before,
        "cancelled action changes no rule state"
    );
}

#[rstest]
#[case::stairs(Pos(-8,2,0),Pos(-8,-3,1))]
#[case::ladder(Pos(11,-2,0),Pos(11,-3,1))]
fn take_both_ends_of_a_link(mut field: Game, #[case] bottom: Pos, #[case] top: Pos) {
    let mut map = super::District::tower(1, 0).expect("tenement");
    map.crew[0] = bottom;
    field.battle = super::Battle::new(map).expect("deploy on the landing");
    for (to, ap) in [(top, 80), (bottom, 60)] {
        field
            .key(&Key::Named(NamedKey::Home))
            .expect("centre operative");
        commit_local(&mut field);
        let actor = field.battle.unit(0).expect("Onyx");
        assert_eq!(
            (actor.pos, actor.ap),
            (to, ap),
            "confirm only one connected flight"
        );
        assert_eq!(field.level, to.2, "follow the climber to the new floor");
    }
}

fn on_street(g: &mut Game) {
    g.battle.select(3);
    g.execute(Pos(7, 5, 0)).expect("approach the door");
    g.key(&Key::Named(NamedKey::Home)).expect("centre Indigo");
    assert_eq!(g.battle.unit(3).expect("Indigo").ap, 88, "three paid steps");
}

#[rstest]
fn operate_the_door_without_moving(mut field: Game) {
    on_street(&mut field);
    let street = Pos(7, 5, 0);
    let flat = Pos(8, 5, 0);
    for (open, ap) in [(true, 84), (false, 80)] {
        commit_local(&mut field);
        let actor = field.battle.unit(3).expect("Indigo");
        assert_eq!(
            (actor.pos, actor.ap),
            (street, ap),
            "only the door order costs points"
        );
        assert_eq!(
            field.battle.sees(street, flat),
            open,
            "view through the leaf"
        );
    }
}

#[rstest]
fn manual_opening_animates_and_stays_open_after_a_skip(mut field: Game) {
    on_street(&mut field);
    let ambient = crate::district::Ambient {
        tick: 0,
        flashes: false,
    };
    let closed = field.backdrop(ambient).expect("closed base");
    field.feedback.reduced = false;
    field.battle.watch();
    let side = super::board::Side::between(Pos(7, 5, 0), Pos(8, 5, 0));
    field
        .battle
        .operate(super::board::DoorAction::Open(side))
        .expect("refresh door action");
    field.present();
    let cues = field
        .playback
        .pending_cues()
        .filter(|c| *c == "open")
        .count();
    assert_eq!(cues, 1, "a manual swing plays the latch once");
    let mut phases = Vec::new();
    for tick in 1..=8 {
        field.prepare_frame(tick).expect("advance the door order");
        field.draw(tick).expect("play the door order");
        if let Some((_, phase)) = field.playback.current.and_then(|f| f.opening) {
            phases.push(phase);
        }
    }
    assert!(
        phases.iter().any(|v| (1..=4).contains(v)),
        "show the moving leaf: {phases:?}"
    );
    field.skip().expect("skip the tail");
    let opened = field.backdrop(ambient).expect("open base");
    assert!(opened != closed, "skipping leaves an open doorway visible");
    field.feedback.reduced = true;
    field
        .key(&Key::Named(NamedKey::PageUp))
        .expect("another storey");
    field.key(&Key::Named(NamedKey::PageDown)).expect("return");
    field.prepare_frame(9).expect("prepare the street view");
    field.draw(9).expect("show open street door");
    assert!(
        field.backdrop(ambient).expect("street") == opened,
        "floor cache must preserve the hinge"
    );
    commit_local(&mut field);
    field.prepare_frame(10).expect("prepare the closed leaf");
    field.draw(10).expect("settle a reduced motion close");
    assert!(
        field.backdrop(ambient).expect("street") == closed,
        "restore original colour and depth"
    );
}

fn scroll(field: &mut Game, y: f32) {
    field.wheel(&winit::event::MouseScrollDelta::LineDelta(0.0, y));
}

#[rstest]
fn fractional_wheel_travel_is_local_to_one_gesture(mut field: Game) {
    use winit::{dpi::PhysicalPosition, event::MouseScrollDelta};

    use super::battle::Weapon;

    let pixel = |n| MouseScrollDelta::PixelDelta(PhysicalPosition::new(0.0, n));
    field.wheel(&pixel(-39.0));
    assert_eq!(
        field.battle.output,
        Weapon::Standard,
        "wait for a whole detent"
    );
    field.wheel(&pixel(-1.0));
    assert_eq!(field.battle.output, Weapon::Surge, "accumulate pixels");
    scroll(&mut field, -0.75);
    scroll(&mut field, 0.5);
    scroll(&mut field, 0.5);
    assert_eq!(
        field.battle.output,
        Weapon::Standard,
        "change direction immediately"
    );
    scroll(&mut field, 0.75);
    field.point(None);
    scroll(&mut field, 0.5);
    assert_eq!(
        field.battle.output,
        Weapon::Standard,
        "focus loss ends travel"
    );
    field.key(&Key::Character("p".into())).expect("keyboard");
    scroll(&mut field, 0.5);
    assert_eq!(
        field.battle.output,
        Weapon::Surge,
        "the keyboard ends travel"
    );
    scroll(&mut field, -10.0);
    assert_eq!(
        field.battle.output,
        Weapon::Pistol,
        "acceleration cannot skip choices"
    );
}

#[rstest]
fn cycle_each_weapon_and_reprice_only_pinned_shots(mut field: Game) {
    use super::battle::Weapon::{Baton, Pistol, Quiet, Standard, Surge};

    field.battle.select(3);
    let shield = field.battle.sight().unit(5).expect("shield in sight");
    field.hover = Some(shield.pos);
    field.click().expect("pin the shield");
    let before = field.battle.sight();
    for (sign, order) in [
        (-1.0, [Surge, Pistol, Baton, Quiet, Standard]),
        (1.0, [Quiet, Baton, Pistol, Surge, Standard]),
    ] {
        for weapon in order {
            scroll(&mut field, sign);
            assert_eq!(field.battle.output, weapon, "next weapon for {sign}");
            assert_eq!(field.confirm, Some(shield.pos), "keep the observed target");
        }
    }
    assert_eq!(field.battle.sight(), before, "never fire by scrolling");
    field.confirm = Some(Pos(-5, 2, 0));
    scroll(&mut field, -1.0);
    assert_eq!(field.confirm, None, "discard an unrelated walk");
}

#[rstest]
fn opening_a_menu_or_dragging_or_playing_a_move_owns_the_pointer(mut field: Game) {
    use super::battle::Weapon;

    let locked = |g: &mut Game| {
        g.page(NamedKey::PageUp).expect("thumb");
        scroll(g, -1.0);
        click(g, (877, 38));
        assert_eq!(g.battle.output, Weapon::Standard, "cannot change weapon");
        assert_eq!(g.level, 0, "cannot change floor");
    };
    click(&mut field, BODY);
    assert!(field.menu().is_some(), "opened the orders menu");
    locked(&mut field);
    click(&mut field, (520, 882));
    field.middle(Some((650, 401)));
    assert!(field.capturing(), "grabbed the map");
    locked(&mut field);
    field.middle(None);
    field.feedback.reduced = false;
    field.execute(Pos(-8, 2, 0)).expect("walk to the stairs");
    assert!(field.playback.playing(), "a walk is in progress");
    locked(&mut field);
    field.skip().expect("settle the landing");
    assert_eq!(
        field.landings.first,
        Some(Pos(-8, 2, 0)),
        "keep the first-arrival hint after a skip"
    );
}

#[rstest]
fn a_blocked_offer_can_be_inspected_but_never_confirmed(mut field: Game) {
    let mut map = super::District::tower(1, 0).expect("tenement");
    map.crew[0] = Pos(-8, 2, 0);
    map.crew[1] = Pos(-8, -3, 1);
    field.battle = super::Battle::new(map).expect("deploy at both ends");
    field.key(&Key::Named(NamedKey::Home)).expect("centre");
    let before = field.battle.sight();
    commit_local(&mut field);
    let choice = field.menu().expect("explain the blocked exit").choice;
    assert!(
        matches!(choice, super::controls::Choice::Tile(offer)
        if offer.price == Err(super::battle::Rejection::Blocked)),
        "expected a blocked offer, got {choice:?}"
    );
    field
        .key(&Key::Named(NamedKey::Enter))
        .expect("keyboard confirm");
    assert_eq!(
        field.battle.sight(),
        before,
        "cannot select the ally or spend points"
    );
    field.key(&Key::Named(NamedKey::Escape)).expect("cancel");
    assert!(!field.capturing(), "cancel returns control to the map");
}

#[rstest]
fn manual_close_reverses_the_leaf_and_latches_once(mut field: Game) {
    on_street(&mut field);
    commit_local(&mut field);
    field.feedback.reduced = false;
    commit_local(&mut field);
    let latches = field
        .playback
        .pending_cues()
        .filter(|c| *c == "close")
        .count();
    assert_eq!(latches, 1, "manual close should latch once");
    let mut phases = Vec::new();
    for tick in 1..=16 {
        field.prepare_frame(tick).expect("advance close");
        if let Some((_, phase)) = field.playback.current.and_then(|f| f.opening) {
            phases.push(phase);
        }
    }
    phases.dedup();
    assert_eq!(
        phases,
        [8, 7, 6, 5, 4, 3, 2, 1, 0],
        "close moves from open to shut"
    );
}
