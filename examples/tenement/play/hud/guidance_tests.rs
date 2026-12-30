//! The printed instructions must follow the same public state as the markers.
use winit::keyboard::{Key, NamedKey};

use super::{Game, guidance::Guide};
use crate::play::{
    Pos,
    battle::{Aim, Notice, Sight, Weapon},
    board::{DoorAction, Side},
    controls::{Button, Local},
    district::EXIT,
    motion::Frame,
};

fn start() -> Game {
    let mut game = Game::city(1, 0, false).expect("load map");
    game.feedback.reduced = true;
    game
}

fn read(g: &Game, seen: &Sight) -> String {
    let note = Guide::new(g, seen);
    let messages = note.advice().expect("an instruction");
    for (i, line) in messages.iter().enumerate() {
        let span = g.hud.fonts.width(if i == 0 { 22 } else { 20 }, line);
        assert!(
            span <= 386,
            "line overflows the column by {} px: {line}",
            span - 386
        );
    }
    messages.join(" ")
}

fn examine(g: &mut Game, seen: &Sight, p: Pos) {
    g.feedback.invalidate();
    g.feedback
        .update(&g.battle, &Frame::rest(seen), (Some(p), 1));
}

#[test]
fn a_residents_case_is_not_the_registry() {
    let mut g = start();
    for (place, next, story) in [
        (Pos(-5, 2, 0), "other SAVE", "my case"),
        (Pos(-2, -2, 0), "F3", "my flat"),
    ] {
        g.execute(place).expect("free a resident");
        let seen = g.battle.sight();
        let guide = read(&g, &seen);
        assert!(
            guide.contains(next),
            "give the next step after a rescue: {guide}"
        );
        assert!(
            guide.contains(story) && guide.contains("registry"),
            "context for the resident: {guide}"
        );
        assert_eq!(
            seen.cache,
            Some(Pos(4, -7, 2)),
            "the original registry remains"
        );
    }
    assert_eq!(
        Guide::new(&g, &g.battle.sight()).goal(),
        "TAKE REGISTRY   /   F3",
        "both tenants are safe"
    );
}

#[test]
fn the_objective_belongs_to_this_mission() {
    let mut g = start();
    for id in 2..=29 {
        let map = crate::play::District::tower(id, 0).expect("next mission");
        let item = map.item;
        g.battle = crate::play::Battle::new(map).expect("deploy in district");
        g.feedback.invalidate();
        let seen = g.battle.sight();
        let initial = read(&g, &seen);
        let objective = Guide::new(&g, &seen).goal();
        assert!(
            initial.contains(item) && objective.contains(&item.to_uppercase()),
            "mission {id} begins with {item}: {objective}, {initial}"
        );
        examine(&mut g, &seen, EXIT);
        let extraction = read(&g, &seen);
        assert!(
            extraction.contains(item) && !extraction.contains("SAVE"),
            "mission {id} has a single courier objective: {extraction}"
        );
    }
}

#[test]
fn exit_conditions_follow_the_shown_carrier_and_dropped_case() {
    let mut g = start();
    let mut seen = g.battle.sight();
    seen.cache = None;
    let [Some(first), _, Some(courier), ..] = &mut seen.units else {
        panic!("two living operatives")
    };
    first.pos = EXIT;
    courier.cargo = true;
    examine(&mut g, &seen, EXIT);
    let blocked = read(&g, &seen);
    assert!(
        blocked.contains("COPPER") && blocked.contains("clear") && blocked.contains("SAVE"),
        "identify occupant and rescues: {blocked}"
    );
    seen.residents = [None; 2];
    assert_eq!(
        Guide::new(&g, &seen).goal(),
        "COPPER TO EXIT   /   F1",
        "who must move"
    );
    seen.units[2] = None;
    seen.cache = Some(Pos(3, 0, 1));
    g.battle.notice = Notice::Drop;
    g.feedback.invalidate();
    assert_eq!(
        Guide::new(&g, &seen).goal(),
        "TAKE REGISTRY   /   F2",
        "read the dropped floor from observation"
    );
    assert!(
        read(&g, &seen).contains("F2"),
        "recover the dropped item on its current floor"
    );
}

#[test]
fn shield_explanation_respects_contacts_and_weapon() {
    let mut g = start();
    g.battle.select(3);
    let mut seen = g.battle.sight();
    let target = seen.unit(5).expect("shield in sight").pos;
    for (aim, weapon, expected) in [
        (Aim::Snap, Weapon::Standard, "18 DMG"),
        (Aim::Aimed, Weapon::Quiet, "10 DMG"),
        (Aim::Rifle, Weapon::Standard, "30 DMG"),
    ] {
        g.battle.aim = aim;
        g.battle.output = weapon;
        examine(&mut g, &seen, target);
        let tip = read(&g, &seen);
        assert!(
            tip.contains(expected) && tip.contains("armour"),
            "accurate breakdown for {aim:?}: {tip}"
        );
    }
    seen.units[5] = None;
    let tip = Guide::new(&g, &seen).advice().unwrap_or_default().join(" ");
    assert!(
        !tip.contains("SHIELD"),
        "stale previews must not identify unseen units"
    );
}

#[test]
fn a_stair_label_quotes_each_direction() {
    let mut game = start();
    for (from, floor) in [(Pos(-8, 2, 0), "UP TO F2"), (Pos(-8, -3, 1), "DOWN TO F1")] {
        game.execute(from).expect("reach landing");
        let text = read(&game, &game.battle.sight());
        assert!(
            text.contains(floor) && text.contains("20 AP") && text.contains("[U]"),
            "missing next step: {text}"
        );
    }
}

#[test]
fn first_arrival_explains_the_menu_in_each_direction() {
    let mut game = start();
    let bottom = Pos(-8, 2, 0);
    let top = Pos(-8, -3, 1);
    for (to, action) in [
        (bottom, Some("ASCEND")),
        (top, Some("DESCEND")),
        (bottom, None),
    ] {
        game.execute(to).expect("walk to the chosen landing");
        assert_eq!(
            game.battle.unit(0).expect("Onyx").pos,
            to,
            "the climb completed"
        );
        let text = read(&game, &game.battle.sight());
        if let Some(verb) = action {
            assert!(
                text.contains("Click ONYX") && text.contains(verb),
                "explain the next action: {text}"
            );
        } else {
            assert!(
                !text.contains("Click ONYX"),
                "do not repeat the first-arrival prompt"
            );
        }
    }
}

#[test]
fn door_guidance_and_menu_follow_the_same_leaf() {
    let mut game = start();
    let street = Pos(7, 5, 0);
    let side = Side::between(street, Pos(8, 5, 0));
    game.battle.select(3);
    game.execute(street).expect("reach the street side");
    for (expected_action, heading, effect) in [
        (
            DoorAction::Open(side),
            "DOOR   /   CLOSED",
            "Open to see through.",
        ),
        (
            DoorAction::Close(side),
            "DOOR   /   OPEN",
            "Close to block sight.",
        ),
    ] {
        game.battle.notice = Notice::Quiet;
        game.feedback.invalidate();
        let guide = read(&game, &game.battle.sight());
        assert!(
            guide.contains(heading)
                && guide.contains(effect)
                && guide.contains("4 AP   /   Stay in place."),
            "door guidance must describe {expected_action:?}: {guide}"
        );
        game.key(&Key::Character("t".into()))
            .expect("inspect local actions");
        let offers = game
            .menu()
            .expect("operative menu")
            .buttons()
            .filter_map(|(button, _)| match button {
                Button::Tile(offer) => Some(offer),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert!(
            offers.iter().any(|offer| {
                offer.action == Local::Door(expected_action) && offer.price == Ok(4)
            }),
            "the menu must quote the same {expected_action:?} action: {offers:?}"
        );
        game.key(&Key::Named(NamedKey::Escape)).expect("close menu");
        game.battle
            .operate(expected_action)
            .expect("refresh door action");
    }
}

#[rstest::rstest]
#[case(Pos(-5,2,0), "Desmond Reid")]
#[case(Pos(-2,-2,0), "Carmen Ortiz")]
fn names_follow_the_rescue_square(#[case] p: Pos, #[case] name: &str) {
    let mut game = start();
    let seen = game.battle.sight();
    examine(&mut game, &seen, p);
    let advice = read(&game, &seen);
    assert!(
        advice.contains(name),
        "the resident at {p:?} must be {name}, got {advice}"
    );
}

#[rstest::rstest]
fn the_platform_only_names_crew_in_the_captured_observation() {
    let mut game = Game::city(12, 0, false).expect("subway");
    let ken = Pos(4, 2, 0);
    let clear = game.battle.sight();
    game.battle.smoke = Some(ken);
    let obscured = game.battle.sight();
    examine(&mut game, &clear, ken);
    assert!(
        read(&game, &clear).contains("Ken Ito"),
        "the earlier unobstructed observation must keep the crew member"
    );
    let advice = Guide::new(&game, &obscured)
        .advice()
        .unwrap_or_default()
        .join(" ");
    assert!(
        !advice.contains("Ken Ito"),
        "smoke must hide the worker even under a stale cursor"
    );
}

#[rstest::rstest]
fn observed_profiles_fit_the_command_ribbon() {
    let mut g = start();
    let mut count = 0;
    for id in 2..=29 {
        let map = crate::play::District::tower(id, 0).expect("next mission");
        g.battle = crate::play::Battle::new(map).expect("deploy in district");
        let seen = g.battle.sight();
        let posts = g.battle.map.cast.observed(&seen).collect::<Vec<_>>();
        for post in posts {
            examine(&mut g, &seen, post.at);
            let text = read(&g, &seen);
            assert!(
                text.contains(&post.actor.name),
                "mission {id}: {} missing from {text}",
                post.actor.name
            );
            count += 1;
        }
    }
    assert_eq!(count, 74, "every visible post must have been measured");
}
