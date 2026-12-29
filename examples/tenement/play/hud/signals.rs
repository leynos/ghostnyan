//! Ease selection, cursor, route light and confirmation without moving hit boxes.

use super::Ink;
use crate::play::{
    Battle,
    Order,
    Pos,
    battle::Notice,
    motion::{Anchor, Frame, Point},
};

#[derive(Default)]
pub(in crate::play) struct Feedback {
    pub reduced: bool,
    pub(super) focus: Option<Point>,
    pub(super) selected: Option<Anchor>,
    pub(super) impact: Option<(Pos, usize)>,
    pub(super) preview: Option<(Pos, Order)>,
    pub(super) trails: Vec<(Pos, Pos, u8)>,
    last: Option<usize>,
}

/// Undo the two-to-one foreshortening of the floor diamonds.
fn distance((a, b): Point, (x, y): Point) -> i32 { (x - a).abs().max(2 * (y - b).abs()) }

/// Approach an anchor in projected ground units, avoiding overshoot on reversal.
fn slide((a, b): Point, (x, y): Point, speed: i32) -> Point {
    let span = distance((a, b), (x, y)).max(speed);
    let step = |change: i32| (change * speed).div_euclid(span);
    (a + step(x - a), b + step(y - b))
}

impl Feedback {
    /// Keep the accessibility choice across mission changes.
    pub fn reset(&mut self) {
        *self = Self {
            reduced: self.reduced,
            ..Self::default()
        };
    }

    /// A resource or aim change can invalidate a preview without moving the cursor.
    pub fn invalidate(&mut self) { self.preview = None; }

    /// Keep at most half a tile of travel after a sweep across the entire screen.
    pub(super) fn track(&mut self, target: Option<Point>) {
        const HALF_TILE: i32 = 28;
        self.focus = match (self.focus, target) {
            (Some(from), Some(to)) if !self.reduced => {
                let remaining = distance(from, to) - HALF_TILE;
                Some(slide(from, to, remaining.max(HALF_TILE)))
            }
            _ => target,
        };
    }

    fn selection(&mut self, frame: &Frame) {
        let index = frame.sight.selected;
        let Some(pose) = frame.pose(index) else {
            self.selected = None;
            return;
        };
        let mut foot = pose.foot;
        if let Some(prev) = self.selected
            && !self.reduced
            && !frame.active(index)
        {
            let point = slide(prev.point, foot.point, 38);
            foot.depth += 2 * (point.1 - foot.point.1);
            foot.point = point;
        }
        self.selected = Some(foot);
    }

    /// Fade only changed edges. Shared route prefixes remain fully illuminated.
    fn light_path(&mut self, advance: bool) {
        let Some((_, Order::Walk(path))) = &self.preview else {
            self.trails.clear();
            return;
        };
        let edges = path
            .steps
            .iter()
            .copied()
            .zip(path.steps.iter().copied().skip(1));
        if self.reduced {
            self.trails.clear();
        } else if advance {
            for segment in &mut self.trails {
                segment.2 = segment.2.saturating_sub(40);
            }
        } else {
            // Several new routes can arrive in one tick. Keep only their common light.
            self.trails
                .retain(|&(a, b, _)| edges.clone().any(|pair| pair == (a, b)));
        }
        let initial = if self.reduced { 255 } else { 69 };
        for (a, b) in edges {
            let Some(edge) = self.trails.iter_mut().find(|p| (p.0, p.1) == (a, b)) else {
                self.trails.push((a, b, initial));
                continue;
            };
            if advance {
                edge.2 = edge.2.saturating_add(109);
            }
        }
        self.trails.retain(|p| p.2 > 0);
    }

    /// Resolve the preview only on new input, independent of the render rate.
    pub fn update(&mut self, battle: &Battle, frame: &Frame, (target, tick): (Option<Pos>, usize)) {
        let changed = self.preview.as_ref().map(|(p, _)| *p) != target;
        let advance = self.last != Some(tick);
        if changed {
            self.preview = target.map(|p| (p, battle.preview(p)));
        }
        if advance || changed || target.is_none() {
            self.track(target.map(|p| p.screen(0)));
            self.light_path(advance);
        }
        if advance {
            self.selection(frame);
            self.last = Some(tick);
        }
    }

    /// Under reduced motion, retain the confirmation mark on actual hits.
    pub fn commit(&mut self, p: Pos, event: Notice, tick: usize) {
        self.impact = matches!(event, Notice::Fire { damage: 1.., .. }).then_some((p, tick));
    }
}

/// Multiply alpha rather than replacing the input's translucency.
pub(super) fn tint([r, g, b, a]: Ink, alpha: u8) -> Ink {
    let amount = (u16::from(a) * u16::from(alpha)).div_euclid(255);
    [r, g, b, u8::try_from(amount).unwrap_or_default()]
}
