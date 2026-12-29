//! Thin foreground scenery only over instructions and observed actors behind it.
use image::Rgba;

use super::{Frame, Point};
use crate::play::{Game, controls::Bounds};

const EDGE: i32 = 14;

struct Reveal {
    area: Bounds,
    strength: u8,
}

impl Reveal {
    /// Reject disjoint rectangles once per drawing, including the feathered border.
    const fn meets(&self, other: Bounds) -> bool {
        let Bounds(x, y, w, h) = self.area;
        let Bounds(left, top, width, height) = other;
        x < left + width + EDGE
            && y < top + height + EDGE
            && left < x + w + EDGE
            && top < y + h + EDGE
    }

    /// Blend across a narrow band so a passing helmet never cuts a hard square.
    fn removal(&self, (x, y): Point) -> i32 {
        let Bounds(a, b, width, height) = self.area;
        let dx = (a - x).max(x - a - width).max(0);
        let dy = (b - y).max(y - b - height).max(0);
        let weight = (EDGE - dx.max(dy)).max(0);
        (weight * i32::from(self.strength)).div_euclid(EDGE)
    }
}

/// Remember the few intersections relevant to this drawing, e.g. Lou over POWER.
#[derive(Default)]
pub(super) struct Veil(Vec<Reveal>);

impl Veil {
    /// Gather only what the current observation prints, including a fading stair.
    pub(super) fn over(g: &Game, frame: &Frame, depth: i32, bounds: Bounds) -> Self {
        let labels = g.placards(&frame.sight).map(|(area, alpha)| Reveal {
            area,
            strength: alpha.saturating_sub(30),
        });
        let squad = frame.people(g).filter_map(|(_, pose)| {
            if pose.foot.depth > depth {
                return None;
            }
            let (x, y) = g.camera.window.project(pose.foot.point);
            Some(Reveal {
                area: Bounds(x - 22, y - 91, 44, 91),
                strength: (pose.alpha - pose.alpha.div_euclid(3)),
            })
        });
        Self(labels.chain(squad).filter(|r| r.meets(bounds)).collect())
    }

    /// Fade a source pixel in canvas space, e.g. on a crossing of two cut planes.
    pub(super) fn tint(&self, point: Point, mut pixel: Rgba<u8>) -> (Point, Rgba<u8>) {
        pixel.0[3] = self.opacity(point, pixel.0[3]);
        (point, pixel)
    }

    /// Preserve texture alpha around the opening. Two overlapping signs share one veil.
    fn opacity(&self, point: Point, alpha: u8) -> u8 {
        let Some(loss) = self.0.iter().map(|r| r.removal(point)).max() else {
            return alpha;
        };
        u8::try_from((i32::from(alpha) * (255 - loss)).div_euclid(255)).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    //! A covered contact must not punch a hole in a vehicle when sight is lost.
    use super::*;

    #[rstest::rstest]
    fn expose_only_the_observed_body_behind_a_post() {
        let game = Game::city(26, 0, false).expect("stadium");
        let mut frame = Frame::rest(&game.battle.sight());
        let actor = frame.pose(0).expect("Onyx deployed");
        let (x, y) = game.camera.window.project(actor.foot.point);
        let bounds = Bounds(x - 64, y - 100, 128, 110);
        let test =
            |view: &Frame, depth| Veil::over(&game, view, depth, bounds).opacity((x, y - 54), 255);
        assert_eq!(
            test(&frame, actor.foot.depth - 1),
            255,
            "a person in front draws normally"
        );
        assert_eq!(
            test(&frame, actor.foot.depth + 1),
            85,
            "keep the observed person visible"
        );
        frame.sight.units[0] = None;
        assert_eq!(
            test(&frame, actor.foot.depth + 1),
            255,
            "a stale pose cannot reveal a position"
        );
    }
}
