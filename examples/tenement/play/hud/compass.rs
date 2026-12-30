//! Preview and confirm one operative order in the fixed command panel.
use super::{DARK, GOLD, GREEN, Game, Hud, Ink, PAPER, RED, RgbaImage, bar};
use crate::play::{
    battle::{Bearing, Spin, Turn, Unit},
    board::DoorAction,
    controls::{Bounds, Button, Choice, Local, Menu, Offer},
    motion::Point,
};

/// Unit vectors in tenths before the ground projection halves the vertical axis.
/// A clockwise step from east points south-east at (7, 7).
pub(super) const fn axis(bearing: Bearing) -> Point {
    match bearing.index() {
        0 => (10, 0),
        1 => (7, 7),
        2 => (0, 10),
        3 => (-7, 7),
        4 => (-10, 0),
        5 => (-7, -7),
        6 => (0, -10),
        _ => (7, -7),
    }
}

/// Repeat the ground pointer here because the actor hides north-facing arrows.
fn dial(im: &mut RgbaImage, facing: Bearing) {
    let (x, y) = (1378, 777);
    let mut turn = Turn::default();
    for _ in 0..8 {
        let (dx, dy) = axis(turn.apply(facing));
        bar(
            im,
            (x + 2 * dx - 1, y + 2 * dy - 1),
            (3, 3),
            [126, 148, 166, 255],
        );
        turn = turn.advance(Spin::Clockwise);
    }
    let (dx, dy) = axis(facing);
    for i in -8..=15 {
        let u = x + (dx * i).div_euclid(10);
        let v = y + (dy * i).div_euclid(10);
        let colour = if i < 0 { PAPER } else { GREEN };
        bar(im, (u - 1, v - 1), (3, 3), colour);
    }
    bar(im, (x + 2 * dx - 3, y + 2 * dy - 3), (7, 7), GREEN);
    bar(im, (x - 2, y - 2), (5, 5), GOLD);
}

/// Match the projected sprite sheets, where slot zero faces screen right.
const fn direction(bearing: Bearing) -> &'static str {
    match bearing.index() {
        0 => "E",
        1 => "SE",
        2 => "S",
        3 => "SW",
        4 => "W",
        5 => "NW",
        6 => "N",
        _ => "NE",
    }
}

fn quote(turn: Turn, unit: Unit) -> String {
    let start = direction(unit.bearing);
    if turn.cost() == 0 {
        return format!("FACE {start}    /    CHOOSE A DIRECTION    /    1 AP PER 45 DEG");
    }
    let end = direction(turn.apply(unit.bearing));
    let arc = match turn.spin() {
        Spin::Clockwise => "CLOCKWISE",
        Spin::Anticlockwise => "ANTICLOCKWISE",
    };
    let cost = turn.cost();
    let degrees = cost * 45;
    let left = unit.ap - cost;
    if left < unit.reserve {
        return format!("{start} > {end}   {degrees} DEG {arc}   /   NEED {cost} FREE AP");
    }
    format!("{start} > {end}   {degrees} DEG {arc}   /   -{cost} AP   /   {left} LEFT")
}

/// Shorten the labels when several doors share one square.
fn action_name(local: Local, unit: Unit, compact: bool) -> String {
    match local {
        Local::Climb { from, to } => {
            let (verb, link) = super::markers::Marker::climb_words(from, to);
            if compact {
                format!("{verb} F{}", to.2 + 1)
            } else {
                format!("{verb} {link}  >  F{}", to.2 + 1)
            }
        }
        Local::Door(order) => {
            let verb = match order {
                DoorAction::Open(_) => "OPEN",
                DoorAction::Close(_) => "CLOSE",
            };
            let to = order.side().opposite(unit.pos).unwrap_or(unit.pos);
            let way = direction(Bearing::towards(unit.pos, to));
            if compact {
                format!("{verb} {way}")
            } else {
                format!("{verb} DOOR  /  {way}")
            }
        }
    }
}

fn headline(menu: &Menu, unit: Unit) -> (String, Ink) {
    match menu.choice {
        Choice::Tile(offer) => {
            let action = action_name(offer.action, unit, false);
            match offer.price {
                Ok(ap) => (
                    format!("{action}   /   -{ap} AP   /   {} LEFT", unit.ap - ap),
                    GOLD,
                ),
                Err(reason) => (
                    format!("{action}   /   {}", reason.text().to_uppercase()),
                    RED,
                ),
            }
        }
        Choice::Facing(turn) if menu.has_actions() && turn.cost() == 0 => (
            "ORDERS   /   TURN 45 DEG FOR 1 AP   OR   CHOOSE AN ACTION".into(),
            GOLD,
        ),
        Choice::Facing(turn) => (
            quote(turn, unit),
            if turn.cost() > unit.ap - unit.reserve {
                RED
            } else {
                GOLD
            },
        ),
    }
}

pub(super) fn tile_label(offer: Offer, unit: Unit, width: i32) -> (String, Ink) {
    let name = action_name(offer.action, unit, width < 210);
    let (price, ink) = match offer.price {
        Ok(cost) => (format!("{cost} AP"), GREEN),
        Err(reason) => (reason.text().to_uppercase(), RED),
    };
    let label = if width >= 400 {
        format!("[1]  {name}   {price}")
    } else {
        name
    };
    (label, ink)
}

const fn confirmation(choice: Choice) -> &'static str {
    match choice {
        Choice::Facing(_) => "TURN",
        Choice::Tile(Offer {
            action: Local::Climb { .. },
            ..
        }) => "CLIMB",
        Choice::Tile(Offer {
            action: Local::Door(DoorAction::Open(_)),
            ..
        }) => "OPEN",
        Choice::Tile(Offer {
            action: Local::Door(DoorAction::Close(_)),
            ..
        }) => "CLOSE",
    }
}

/// Keep button copy and colour independent of drawing and hover state.
fn button_label(
    (button, bounds): (Button, Bounds),
    menu: &Menu,
    unit: Unit,
    valid: bool,
) -> (String, Ink) {
    match button {
        Button::Rotate(Spin::Anticlockwise) if menu.has_actions() => {
            ("< ANTICLOCKWISE".into(), PAPER)
        }
        Button::Rotate(Spin::Clockwise) if menu.has_actions() => ("CLOCKWISE >".into(), PAPER),
        Button::Rotate(Spin::Anticlockwise) => ("[LEFT]   <  ANTICLOCKWISE".into(), PAPER),
        Button::Rotate(Spin::Clockwise) => ("CLOCKWISE  >   [RIGHT]".into(), PAPER),
        Button::Tile(offer) => tile_label(offer, unit, bounds.2),
        Button::Cancel => ("[ESC]    CANCEL".into(), GOLD),
        Button::Commit if valid => (
            format!("[ENTER]    CONFIRM {}", confirmation(menu.choice)),
            GREEN,
        ),
        Button::Commit => ("CONFIRM".into(), [144, 155, 169, 255]),
    }
}

impl Hud {
    /// Draw all offered actions in the same rectangles used for hit testing.
    pub(super) fn compass(&self, im: &mut RgbaImage, g: &Game, (menu, unit): (&Menu, Unit)) {
        let valid = menu.choice.valid(&g.battle);
        let (line, ink) = headline(menu, unit);
        self.fonts.text(im, ((451, 760), 26, ink), &line);
        dial(im, menu.choice.turn().apply(unit.bearing));
        for (button, bounds) in menu.buttons() {
            let (label, colour) = button_label((button, bounds), menu, unit, valid);
            let hot = g.pointer.is_some_and(|p| bounds.contains(p))
                && (valid || button != Button::Commit);
            let selected = matches!(button,Button::Tile(offer) if menu.choice==Choice::Tile(offer));
            self.button(im, (bounds, &label, colour), (hot, selected));
        }
    }

    pub(super) fn button(
        &self,
        im: &mut RgbaImage,
        (bounds, label, colour): (Bounds, &str, Ink),
        (hot, selected): (bool, bool),
    ) {
        let Bounds(x, y, width, height) = bounds;
        let (base, text) = if hot {
            (colour, DARK)
        } else if selected {
            ([28, 67, 74, 255], PAPER)
        } else {
            ([31, 39, 51, 255], colour)
        };
        bar(im, (x, y), (width, height), base);
        bar(im, (x, y), (6, height), colour);
        if selected {
            bar(im, (x, y + height - 4), (width, 4), colour);
        }
        let size = (14..=26)
            .rev()
            .find(|&s| self.fonts.width(s, label) <= width - 15)
            .unwrap_or(14);
        let left = x + (width - self.fonts.width(size, label)).midpoint(0);
        self.fonts.text(
            im,
            (
                (left, y + (height - i32::from(size)).midpoint(0) - 2),
                size,
                text,
            ),
            label,
        );
    }
}

#[cfg(test)]
mod tests {
    //! Check the exact door copy used by both compact and full menu controls.

    use rstest::rstest;
    use winit::keyboard::Key;

    use super::*;
    use crate::play::{Pos, board::Side};

    fn door_game(is_open: bool) -> (Game, Side) {
        let mut game = Game::city(1, 0, false).expect("tenement");
        game.feedback.reduced = true;
        let street = Pos(7, 5, 0);
        let side = Side::between(street, Pos(8, 5, 0));
        game.battle.select(3);
        game.execute(street).expect("reach the threshold");
        if is_open {
            game.battle
                .operate(DoorAction::Open(side))
                .expect("open the door for the close case");
        }
        game.key(&Key::Character("t".into()))
            .expect("inspect local actions");
        game.key(&Key::Character("1".into()))
            .expect("choose the door offer");
        (game, side)
    }

    #[rstest]
    #[case::closed(false, "OPEN")]
    #[case::open(true, "CLOSE")]
    fn door_copy_prices_the_selected_action(#[case] is_open: bool, #[case] verb: &str) {
        let (game, side) = door_game(is_open);
        let menu = game.menu().expect("operative menu");
        let unit = game.battle.unit(3).expect("Indigo beside the door");
        let Choice::Tile(offer) = menu.choice else {
            panic!("the first local action must be the door");
        };
        let expected = if is_open {
            DoorAction::Close(side)
        } else {
            DoorAction::Open(side)
        };
        assert_eq!(
            offer.action,
            Local::Door(expected),
            "the label follows the leaf"
        );
        assert_eq!(offer.price, Ok(4), "the menu quotes the door charge");
        let full = format!("{verb} DOOR  /  SE");
        let compact = format!("{verb} SE");
        assert_eq!(action_name(offer.action, unit, false), full, "full label");
        assert_eq!(
            action_name(offer.action, unit, true),
            compact,
            "compact label"
        );
        assert_eq!(
            tile_label(offer, unit, 400),
            (format!("[1]  {full}   4 AP"), GREEN),
            "full button includes its price"
        );
        assert_eq!(
            tile_label(offer, unit, 180),
            (compact, GREEN),
            "compact button keeps the action and direction"
        );
        assert_eq!(
            headline(menu, unit),
            (
                format!("{full}   /   -4 AP   /   {} LEFT", unit.ap - 4),
                GOLD
            ),
            "the selected action displays its cost and remaining AP"
        );
        assert_eq!(
            confirmation(menu.choice),
            verb,
            "confirmation names the verb"
        );
        assert_eq!(
            button_label(
                (Button::Commit, Bounds(936, 864, 472, 50)),
                menu,
                unit,
                true
            ),
            (format!("[ENTER]    CONFIRM {verb}"), GREEN),
            "the confirmation button names the selected order"
        );
    }
}
