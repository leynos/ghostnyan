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
            .or_else(|| self.pick_local(point, &sight))
            .or(tile)
    }

    /// Check only the visible floor and actual ink, preserving empty spaces between
    /// crane legs. Every support in the ground plan offers the same profile.
    fn pick_local(&self, point: Point, sight: &super::battle::Sight) -> Option<Pos> {
        self.battle
            .map
            .cast
            .visible(sight)
            .filter(|p| self.visible(p.at))
            .filter(|p| {
                let (x, y) = self.camera.window.project(p.anchor().point);
                let delta = (point.0 - x, point.1 - y);
                let pivot = p
                    .actor
                    .field_form(self.battle.map.id)
                    .map_or(p.actor.pivot, |(_, anchor)| anchor);
                let on_lozenge = delta.0.abs() + (delta.1 + pivot[1] + 12).abs() <= 10;
                on_lozenge
                    || p.ink(self, delta)
                    || p.cells().any(|q| {
                        let (u, v) = self.screen(q);
                        (point.0 - u).abs() + 2 * (point.1 - v).abs() <= 56
                    })
            })
            .max_by_key(|p| p.anchor().depth)
            .map(|p| p.at)
    }
}
