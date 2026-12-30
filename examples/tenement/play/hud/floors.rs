//! Storey controls live on the fixed masthead, clear of tactical hit targets.

use super::{DARK, GOLD, Hud, PAPER, RgbaImage, bar};
use crate::play::{
    Game,
    controls::{Bounds, FloorButton},
};

impl Hud {
    /// Identify the viewed floor separately from the destination of a climb.
    pub(super) fn floors(&self, im: &mut RgbaImage, g: &Game) {
        self.fonts.text(
            im,
            ((560, 38), 22, PAPER),
            &format!("FLOOR  {} / 3", g.level + 1),
        );
        for button in FloorButton::BOTH {
            let Bounds(x, y, width, height) = button.bounds();
            let enabled = button.enabled(g);
            let hot = enabled && g.pointer.is_some_and(|p| button.bounds().contains(p));
            let (base, ink) = match (enabled, hot) {
                (true, true) => (GOLD, DARK),
                (true, false) => ([36, 47, 62, 255], GOLD),
                _ => ([23, 30, 40, 255], [126, 137, 152, 255]),
            };
            let (word, slope) = match button {
                FloorButton::Up => ("UP", 1),
                FloorButton::Down => ("DOWN", -1),
            };
            bar(im, (x, y), (width, height), base);
            for offset in -8_i32..=8 {
                let rise = (offset.abs() - 4) * slope;
                bar(
                    im,
                    (x + width.midpoint(0) + offset, y + 12 + rise),
                    (1, 4),
                    ink,
                );
            }
            let inset = (width - self.fonts.width(22, word)).midpoint(0);
            self.fonts.text(im, ((x + inset, y + 24), 22, ink), word);
        }
    }
}
