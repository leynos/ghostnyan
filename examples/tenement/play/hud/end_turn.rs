//! Reserve a phase handover control in the command ribbon.

use super::{DARK, GOLD, GREEN, Game, Hud, PAPER, RgbaImage, bar};
use crate::play::{
    audio::{Audio, Status as SoundStatus},
    controls::Bounds,
    motion::Point,
};

const END_TURN: Bounds = Bounds(1204, 926, 204, 54);

/// Share the visible End Turn rectangle with mouse hit testing.
pub(in crate::play) fn end_turn_at(point: Point) -> bool { END_TURN.contains(point) }

impl Hud {
    /// Keep the phase handover inside the command ribbon on every window size.
    pub(super) fn end_turn(&self, im: &mut RgbaImage, g: &Game) {
        let Bounds(x, y, width, height) = END_TURN;
        let hot = g.pointer.is_some_and(end_turn_at);
        bar(
            im,
            (x, y),
            (width, height),
            if hot { GOLD } else { [31, 64, 66, 255] },
        );
        bar(im, (x, y), (5, height), GREEN);
        let ink = if hot { DARK } else { PAPER };
        self.fonts.text(im, ((x + 17, y + 10), 28, ink), "END TURN");
        self.fonts.text(im, ((x + 164, y + 17), 15, ink), "[SP]");
    }
    pub(super) fn ribbon(&self, im: &mut RgbaImage, g: &Game) {
        bar(im, (181, 926), (1259, 54), [31, 39, 51, 255]);
        let sound = match g.audio.as_ref().map(Audio::status) {
            Some(SoundStatus::Starting) => "...",
            Some(SoundStatus::On) => "ON",
            Some(SoundStatus::Off) | None => "OFF",
        };
        if let Some(line) = g.subtitle() {
            self.fonts.subtitle(im, line);
            return;
        }
        if let Some(menu) = g.menu() {
            let help = if menu.has_actions() {
                "CLICK AN ACTION OR TURN    LEFT / RIGHT TO ROTATE    ENTER CONFIRM    ESC CANCEL"
            } else {
                "TURN    LEFT / RIGHT TO PREVIEW    ENTER TO COMMIT    ESC TO CANCEL"
            };
            self.fonts.text(im, ((205, 939), 22, PAPER), help);
            return;
        }
        if g.radio.is_some() {
            self.fonts.text(
                im,
                ((205, 929), 18, PAPER),
                "CLICK PREVIEW   ENTER GO/SKIP   T ORDERS   WHEEL WEAPON   RMB AIM",
            );
            self.fonts.text(
                im,
                ((205, 951), 17, PAPER),
                &format!("DRAG MIDDLE   M SOUND {sound}   ESC PAUSE"),
            );
            return;
        }
        self.fonts.text(
            im,
            ((203, 939), 21, PAPER),
            &format!(
                "LEFT/RIGHT MISSION   N SEED   Q/E PAN   R RETRY   M SOUND {sound}   F MOTION {}",
                if g.feedback.reduced { "LOW" } else { "FULL" }
            ),
        );
    }
}
