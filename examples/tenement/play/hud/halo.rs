//! Keep the operative's common actions within a short pointer reach.

use super::{DARK, GOLD, GREEN, Game, Hud, Ink, PAPER, RgbaImage, bar, compass::tile_label, dot};
use crate::play::{
    battle::{Spin, Unit},
    controls::{Button, Choice, Menu},
};

struct ButtonInk {
    colour: Ink,
    hot: bool,
    selected: bool,
}

impl Hud {
    /// Draw a local halo using exactly the choices priced in the text panel.
    pub(super) fn halo(&self, image: &mut RgbaImage, game: &Game, menu: &Menu) {
        let Ok(unit) = game.battle.operative() else {
            return;
        };
        let (centre, buttons) = menu.halo(game);
        let (x, y) = centre;
        halo_rings(
            image,
            centre,
            game.feedback.reduced,
            game.last_tick.unwrap_or_default(),
        );
        bar(image, (x - 37, y + 31), (74, 21), [11, 16, 25, 218]);
        bar(image, (x - 35, y + 31), (70, 2), GOLD);
        self.fonts
            .text(image, ((x - 32, y + 33), 15, GOLD), "X CLOSE");
        for (button, bounds) in buttons {
            let (label, colour) = halo_label(button, unit, menu.choice.valid(&game.battle));
            let hot = game.pointer.is_some_and(|point| bounds.contains(point));
            let selected =
                matches!(button, Button::Tile(offer) if menu.choice == Choice::Tile(offer));
            self.halo_button(
                image,
                (bounds, &label),
                ButtonInk {
                    colour,
                    hot: hot && (button != Button::Commit || menu.choice.valid(&game.battle)),
                    selected,
                },
            );
        }
    }

    fn halo_button(
        &self,
        image: &mut RgbaImage,
        (bounds, label): (crate::play::controls::Bounds, &str),
        ButtonInk {
            colour,
            hot,
            selected,
        }: ButtonInk,
    ) {
        let crate::play::controls::Bounds(x, y, width, height) = bounds;
        for row in 0..height {
            let bevel = (8 - row.min(height - row - 1)).max(0);
            bar(
                image,
                (x + bevel, y + row),
                (width - 2 * bevel, 1),
                if hot { colour } else { [11, 16, 25, 216] },
            );
        }
        bar(
            image,
            (x + 4, y + 3),
            (width - 8, 2),
            if selected { GOLD } else { colour },
        );
        bar(image, (x + 4, y + height - 5), (width - 8, 2), colour);
        let size = (14..=32)
            .rev()
            .find(|&s| self.fonts.width(s, label) <= width - 12)
            .unwrap_or(14);
        let left = x + (width - self.fonts.width(size, label)).div_euclid(2);
        self.fonts.text(
            image,
            (
                (left, y + (height - i32::from(size)).div_euclid(2) - 1),
                size,
                if hot { DARK } else { colour },
            ),
            label,
        );
    }
}

fn halo_rings(image: &mut RgbaImage, (x, y): (i32, i32), reduced: bool, tick: usize) {
    let phase = if reduced {
        0
    } else {
        tick.saturating_mul(3).rem_euclid(360)
    };
    for quadrant in 0..4 {
        for (step, (inner, outer)) in RING_POINTS.iter().enumerate() {
            let colour = arc_colour((quadrant * 30 + step) * 3, phase);
            for &point in [inner, outer] {
                let (dx, dy) = quarter_turn(point, quadrant);
                dot(image, x + dx, y + dy, colour);
            }
        }
    }
    for (point, size) in [
        ((x - 56, y - 2), (12, 4)),
        ((x + 44, y - 2), (12, 4)),
        ((x - 2, y + 53), (4, 51)),
    ] {
        bar(image, point, size, [255, 202, 9, 175]);
    }
    for shift in -2..=2 {
        dot(image, x + shift, y, GOLD);
        dot(image, x, y + shift, GOLD);
    }
}

// Inner radii alternate between 47 and 43 pixels; outer radius stays 49 pixels.
const RING_POINTS: [((i32, i32), (i32, i32)); 30] = [
    ((47, 0), (49, 0)),
    ((46, 2), (48, 2)),
    ((46, 4), (48, 5)),
    ((46, 7), (48, 7)),
    ((45, 9), (47, 10)),
    ((45, 12), (47, 12)),
    ((40, 13), (46, 15)),
    ((40, 15), (45, 17)),
    ((39, 17), (44, 19)),
    ((38, 19), (43, 22)),
    ((37, 21), (42, 24)),
    ((36, 23), (41, 26)),
    ((34, 25), (39, 28)),
    ((33, 27), (38, 30)),
    ((31, 28), (36, 32)),
    ((30, 30), (34, 34)),
    ((28, 31), (32, 36)),
    ((27, 33), (30, 38)),
    ((25, 34), (28, 39)),
    ((23, 36), (26, 41)),
    ((21, 37), (24, 42)),
    ((19, 38), (22, 43)),
    ((17, 39), (19, 44)),
    ((15, 40), (17, 45)),
    ((13, 40), (15, 46)),
    ((12, 45), (12, 47)),
    ((9, 45), (10, 47)),
    ((7, 46), (7, 48)),
    ((4, 46), (5, 48)),
    ((2, 46), (2, 48)),
];

const fn quarter_turn((x, y): (i32, i32), quadrant: usize) -> (i32, i32) {
    match quadrant {
        0 => (x, y),
        1 => (-y, x),
        2 => (-x, -y),
        _ => (y, -x),
    }
}

const fn arc_colour(degrees: usize, phase: usize) -> Ink {
    if (degrees + phase).rem_euclid(90) < 18 {
        GOLD
    } else {
        [101, 255, 219, 144]
    }
}

fn halo_label(button: Button, unit: Unit, valid: bool) -> (String, super::Ink) {
    match button {
        Button::Rotate(Spin::Anticlockwise) => ("< TURN".into(), PAPER),
        Button::Rotate(Spin::Clockwise) => ("TURN >".into(), PAPER),
        Button::Tile(offer) => tile_label(offer, unit, 108),
        Button::Commit if valid => ("COMMIT".into(), GREEN),
        Button::Commit => ("SELECT".into(), [126, 146, 155, 255]),
        Button::Cancel => ("CANCEL".into(), DARK),
    }
}
