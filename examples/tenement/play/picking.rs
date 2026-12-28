//! Pick the visible floor or body at a position in the native game image.
use super::{Game, Pos, controls::Gesture, motion::Point};

impl Game {
    /// Use the actual pixels transform. The letterbox has no target.
    pub(crate) fn point(&mut self, point: Option<(i32, i32)>) {
        self.pointer = point;
        if point.is_none() {
            self.reset_wheel();
        }
        if let Gesture::Panning(grab) = self.gesture {
            if let Some(at) = point {
                self.drag(grab, at);
            } else {
                self.middle(None);
            }
            return;
        }
        let Some((x, y)) = point
            .filter(|_| self.turning().is_none())
            .filter(|_| !self.playback.playing())
        else {
            self.hover = None;
            return;
        };
        if !(76..748).contains(&y) {
            self.hover = None;
            return;
        }
        self.hover = self.pick(self.camera.window.canvas((x, y)));
    }

    /// Keep the exact centre of a floor diamond reachable through a tall sprite.
    fn pick(&self, point: Point) -> Option<Pos> {
        let sight = self.battle.sight();
        if let Some(p) = self.sign(point, &sight) {
            return Some(p);
        }
        let (col, row) = point;
        let distance = |p: Pos| {
            let (x, y) = self.screen(p);
            (x - col).abs() + 2 * (y - row).abs()
        };
        let tile = self
            .battle
            .map
            .board
            .floor
            .iter()
            .copied()
            .find(|p| distance(*p) <= 56);
        let body = |p: &Pos| {
            let (a, b) = self.screen(*p);
            (a - col).abs() < 26 && (b - 90..=b).contains(&row)
        };
        tile.filter(|p| distance(*p) <= 6)
            .or_else(|| sight.cast().map(|(_, u)| u.pos).find(body))
            .or_else(|| sight.residents.into_iter().flatten().find(body))
            .or(tile)
    }
}
