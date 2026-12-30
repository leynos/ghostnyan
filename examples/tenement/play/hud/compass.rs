//! Price and confirm a turn without obscuring the selected sprite.
use super::{DARK, GOLD, GREEN, Game, Hud, PAPER, RED, RgbaImage, bar};
use crate::play::{
    battle::{Bearing, Spin, Turn, Unit},
    controls::{Bounds, Button},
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

impl Hud {
    /// Keep the footer and button geometry together, e.g. before a half-turn.
    pub(super) fn compass(&self, im: &mut RgbaImage, g: &Game, order: (Turn, Unit)) {
        let (turn, unit) = order;
        let valid = g.battle.turn_preview(turn).is_ok();
        let ink = if !valid && turn.cost() != 0 {
            RED
        } else {
            GOLD
        };
        self.fonts
            .text(im, ((451, 760), 26, ink), &quote(turn, unit));
        dial(im, turn.apply(unit.bearing));
        for button in Button::ALL {
            let hot = g.pointer.and_then(Button::at) == Some(button);
            self.button(im, button, (hot, valid));
        }
    }

    fn button(&self, im: &mut RgbaImage, button: Button, (hot, valid): (bool, bool)) {
        let Bounds(x, y, width, height) = button.bounds();
        let (label, colour) = match button {
            Button::Rotate(Spin::Anticlockwise) => ("[LEFT]   <  ANTICLOCKWISE", PAPER),
            Button::Rotate(Spin::Clockwise) => ("CLOCKWISE  >   [RIGHT]", PAPER),
            Button::Cancel => ("[ESC]    CANCEL", GOLD),
            Button::Commit if valid => ("[ENTER]    CONFIRM TURN", GREEN),
            Button::Commit => ("CONFIRM TURN", [144, 155, 169, 255]),
        };
        let active = hot && (valid || button != Button::Commit);
        let (base, text) = if active {
            (colour, DARK)
        } else {
            ([31, 39, 51, 255], colour)
        };
        bar(im, (x, y), (width, height), base);
        bar(im, (x, y), (6, height), colour);
        let left = x + (width - self.fonts.width(26, label)).midpoint(0);
        self.fonts.text(im, ((left, y + 9), 26, text), label);
    }
}
