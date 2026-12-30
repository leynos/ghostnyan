//! Static safety card, illustrated cover and the two entrances to Options.

use super::{Bounds, DARK, GOLD, PAPER, Press, RED, RgbaImage, bar, dot, paper, strip};

/// Fine diagonal rain on the cover only. A stationary card never calls this.
fn rain(im: &mut RgbaImage, age: usize) {
    let tick = i32::try_from(age.rem_euclid(1080)).unwrap_or_default();
    for i in 0..207_i32 {
        let step = tick * (7 + i.rem_euclid(4));
        let base = (i * 23 + i * i * 79).rem_euclid(1080);
        let y = (base + step).rem_euclid(1080) - 40;
        let x = (i * i * 47 + 173 * i).rem_euclid(1570) - (y + 40).div_euclid(3);
        for n in 0..(8 + i.rem_euclid(26)) {
            dot(im, x - n.div_euclid(3), y + n, [179, 207, 242, 64]);
        }
    }
}

impl Press {
    /// Bake the masthead into the photograph once, before any rain moves.
    pub(super) fn letter_cover(&mut self) {
        strip(&mut self.cover, Bounds(96, 54, 368, 48), RED);
        self.fonts.text(
            &mut self.cover,
            ((117, 60), 29, DARK),
            "NEW YORK   /   03 14",
        );
        for (x, y, col, s) in [(53, 42, PAPER, "GHOST"), (53, 224, GOLD, "NYAN")] {
            self.fonts
                .text(&mut self.cover, ((x + 6, y + 9), 310, DARK), s);
            self.fonts.text(&mut self.cover, ((x, y), 310, col), s);
        }
        bar(&mut self.cover, (82, 492), (545, 3), GOLD);
    }

    /// Drift the rain across the title only when motion is enabled.
    pub(super) fn title(&self, age: Option<usize>) -> RgbaImage {
        let mut im = self.cover.clone();
        if let Some(tick) = age {
            rain(&mut im, tick);
        }
        im
    }

    /// Never animate or play sound while the player considers the flash setting.
    pub(super) fn warning(&self) -> RgbaImage {
        let mut im = paper();
        for j in 0..21 {
            strip(&mut im, Bounds(95 + 39 * j, 105, 30, 31), GOLD);
        }
        self.heading(&mut im, (Bounds(75, 146, 796, 182), PAPER), "FLASHING");
        self.heading(&mut im, (Bounds(75, 272, 796, 182), GOLD), "LIGHTS");
        self.fonts.text(
            &mut im,
            ((103, 471), 29, PAPER),
            "Combat and scenery use bright flashes.",
        );
        self.fonts.text(
            &mut im,
            ((103, 518), 29, PAPER),
            "Disable them here or at any time in",
        );
        self.fonts.text(
            &mut im,
            ((103, 565), 29, GOLD),
            "Options  /  Strobe effects.",
        );
        // Inset two triangles to leave a thick stroke at the corners.
        for j in 0..369_i32 {
            let half = (j * 7).div_euclid(12);
            bar(&mut im, (1105 - half, 236 + j), (2 * half + 1, 1), GOLD);
            if (47..344).contains(&j) {
                let inner = ((j - 47) * 7).div_euclid(12);
                bar(&mut im, (1105 - inner, 236 + j), (2 * inner + 1, 1), DARK);
            }
        }
        bar(&mut im, (1089, 388), (32, 105), GOLD);
        bar(&mut im, (1089, 515), (32, 32), GOLD);
        self.fonts
            .text(&mut im, ((998, 657), 23, GOLD), "VISUAL WARNING");
        im
    }

    /// Explain the highlighted choice, including its independent effect on other channels.
    pub(super) fn options(&self, focus: usize) -> RgbaImage {
        let mut im = self.portrait(2);
        self.section(&mut im, "OPTIONS", "PLAYER SETTINGS");
        let notes = match focus {
            0 => [
                "Play squad radio voices. Other sounds stay on.",
                "Use M in battle to mute all sound temporarily.",
            ],
            1 => [
                "Show dialogue at the foot of the screen.",
                "Subtitles also work without sound.",
            ],
            2 => [
                "Skip movement playback, camera travel and rain.",
                "Use Strobe effects to control flashes.",
            ],
            3 => [
                "Show weapon flashes, impacts and sparks.",
                "Turn off to skip the warning on future launches.",
            ],
            4 => [
                "Play Rent Strike during operations.",
                "Voices and sound effects have their own mix.",
            ],
            _ => [
                "Changes take effect immediately.",
                "Return to the previous screen.",
            ],
        };
        for (line, y) in notes.into_iter().zip([797, 837]) {
            self.fonts.text(&mut im, ((89, y), 26, PAPER), line);
        }
        im
    }
}
