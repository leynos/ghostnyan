//! Pick the visible floor or body at a position in the native game image.
use super::Game;

impl Game {
    /// Use the actual pixels transform. The letterbox has no target.
    pub(crate) fn point(&mut self, point: Option<(i32, i32)>) {
        let Some((x, y)) = point.filter(|_| !self.playback.playing()) else {
            self.hover = None;
            return;
        };
        if !(76..748).contains(&y) {
            self.hover = None;
            return;
        }
        let (col, row) = self.camera.window.canvas((x, y));
        let body = self.battle.observed().find(|(_, unit)| {
            let (a, b) = self.screen(unit.pos);
            (a - col).abs() < 26 && (b - 90..=b).contains(&row)
        });
        let tile = {
            self.battle
                .map
                .board
                .floor
                .iter()
                .find(|p| {
                    let (a, b) = self.screen(**p);
                    (a - col).abs() + 2 * (b - row).abs() <= 56
                })
                .copied()
        };
        self.hover = tile
            .filter(|p| {
                let (a, b) = self.screen(*p);
                (a - col).abs() + 2 * (b - row).abs() <= 26
            })
            .or_else(|| body.map(|(_, u)| u.pos))
            .or(tile);
    }
}
