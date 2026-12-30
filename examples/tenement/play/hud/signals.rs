//! Ease selection, cursor, route light and confirmation without moving hit boxes.

use std::time::Duration;

/// The 33 ms fixed presentation clock used by reproducible headless films.
/// For example, tick 10 represents 330 milliseconds after the opening frame.
pub(crate) fn logical_time(tick: usize) -> Duration {
    Duration::from_millis(u64::try_from(tick).unwrap_or_default().saturating_mul(33))
}

use super::Ink;
use crate::play::{
    Battle,
    Order,
    Pos,
    battle::{Action, Event},
    motion::{Anchor, Frame, Point},
};

#[derive(Default)]
pub(in crate::play) struct Feedback {
    pub reduced: bool,
    pub(super) focus: Option<Point>,
    pub(super) selected: Option<Anchor>,
    selected_index: Option<usize>,
    journey: Option<(Anchor, Duration, Duration)>,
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

/// A missing target clears its trail even on a repeated presentation tick.
const fn should_refresh_path(changed: bool, advance: bool, target: Option<Pos>) -> bool {
    changed || advance || target.is_none()
}

/// Interpolate projected coordinates with truncation towards zero.
fn blend(a: i32, b: i32, elapsed: Duration, budget: Duration) -> i32 {
    let numerator = i64::from(elapsed.subsec_nanos());
    let denominator = i64::from(budget.subsec_nanos());
    let offset = i64::from(b - a)
        .saturating_mul(numerator)
        .checked_div(denominator)
        .unwrap_or_default();
    a.saturating_add(i32::try_from(offset).unwrap_or_default())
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

    fn selection(&mut self, frame: &Frame, now: Duration) {
        let index = frame.sight.selected;
        let Some(pose) = frame.pose(index) else {
            self.selected = None;
            self.journey = None;
            return;
        };
        let mut foot = pose.foot;
        if self.selected_index != Some(index) {
            self.journey = self.selected.filter(|_| !self.reduced).map(|from| {
                let span = distance(from.point, foot.point);
                let millis = (80 + span.div_euclid(12)).clamp(80, 220);
                (
                    from,
                    now,
                    Duration::from_millis(u64::try_from(millis).unwrap_or_default()),
                )
            });
            self.selected_index = Some(index);
        }
        if frame.active(index) || self.reduced {
            self.journey = None;
        }
        if let Some((from, start, budget)) = self.journey {
            let elapsed = now.saturating_sub(start);
            if elapsed < budget {
                foot.point = (
                    blend(from.point.0, foot.point.0, elapsed, budget),
                    blend(from.point.1, foot.point.1, elapsed, budget),
                );
                foot.depth = blend(from.depth, foot.depth, elapsed, budget);
            } else {
                self.journey = None;
            }
        }
        self.selected = Some(foot);
    }

    /// Fade old edges or retain only those shared with the new preview.
    fn reconcile_trails(&mut self, advance: bool, edges: &[(Pos, Pos)]) {
        if self.reduced {
            self.trails.clear();
        } else if advance {
            for segment in &mut self.trails {
                segment.2 = segment.2.saturating_sub(40);
            }
        } else {
            // Several new routes can arrive in one tick. Keep only their common light.
            self.trails.retain(|&(a, b, _)| edges.contains(&(a, b)));
        }
    }

    /// Fade only changed edges. Shared route prefixes remain fully illuminated.
    fn light_path(&mut self, advance: bool) {
        let Some((_, Order::Walk(path))) = &self.preview else {
            self.trails.clear();
            return;
        };
        let edges: Vec<_> = path
            .steps
            .iter()
            .copied()
            .zip(path.steps.iter().copied().skip(1))
            .collect();
        self.reconcile_trails(advance, &edges);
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
    #[cfg(test)]
    pub fn update(&mut self, battle: &Battle, frame: &Frame, (target, tick): (Option<Pos>, usize)) {
        self.update_at(battle, frame, (target, tick, logical_time(tick)));
    }

    /// An injected clock keeps window motion smooth and headless film repeatable.
    pub fn update_at(
        &mut self,
        battle: &Battle,
        frame: &Frame,
        (target, tick, now): (Option<Pos>, usize, Duration),
    ) {
        let changed = self.preview.as_ref().map(|(p, _)| *p) != target;
        let advance = self.last != Some(tick);
        if changed {
            self.preview = target.map(|p| (p, battle.preview(p)));
        }
        if should_refresh_path(changed, advance, target) {
            self.track(target.map(|p| p.screen(0)));
            self.light_path(advance);
        }
        self.selection(frame, now);
        if advance {
            self.last = Some(tick);
        }
    }

    /// Mark the last observed hit even if a strike or dropped cargo replaces the notice.
    /// For example, a missed baton swing leaves no mark.
    pub fn commit(&mut self, events: &[Event], tick: usize) {
        self.impact = events.iter().rev().find_map(|event| {
            let Action::Attack(exchange) = &event.action else {
                return None;
            };
            let (slot, _, 1..) = exchange.hit? else {
                return None;
            };
            Some((event.sight.unit(slot)?.pos, tick))
        });
    }
}

/// Multiply alpha rather than replacing the input's translucency.
pub(super) fn tint([r, g, b, a]: Ink, alpha: u8) -> Ink {
    let amount = (u16::from(a) * u16::from(alpha)).div_euclid(255);
    [r, g, b, u8::try_from(amount).unwrap_or_default()]
}

#[cfg(test)]
mod tests {
    //! Check the selected actor's time budget with a controlled clock.
    use super::{Duration, Feedback, Frame};
    use crate::play::Game;

    #[test]
    fn switching_operatives_arrives_within_the_budget() {
        let mut game = Game::city(1, 0, false).expect("district");
        let mut feedback = Feedback::default();
        let start = Duration::ZERO;
        let first = Frame::rest(&game.battle.sight());
        feedback.selection(&first, start);
        let origin = feedback.selected.expect("first operative");
        game.battle.select(3);
        let other = Frame::rest(&game.battle.sight());
        feedback.selection(&other, start);
        assert_eq!(
            feedback.selected,
            Some(origin),
            "a switch starts at the visible marker"
        );
        feedback.selection(&other, start + Duration::from_millis(40));
        let midpoint = feedback.selected.expect("marker in transit");
        assert_ne!(midpoint, origin, "marker starts travelling");
        assert_ne!(
            midpoint,
            other.pose(3).expect("operative").foot,
            "no early jump"
        );
        game.battle.select(0);
        feedback.selection(&first, start + Duration::from_millis(40));
        assert_eq!(
            feedback.selected,
            Some(midpoint),
            "retarget from displayed position"
        );
        feedback.selection(&first, start + Duration::from_millis(260));
        assert_eq!(
            feedback.selected,
            Some(origin),
            "settle within 220 ms after retargeting"
        );
    }

    #[test]
    fn filmed_selection_repeats_the_same_pixels_at_one_tick() {
        let mut game = Game::city(1, 0, false).expect("district");
        game.draw(0).expect("first frame");
        game.battle.select(3);
        let first = game.draw(1).expect("selection frame");
        let repeat = game.draw(1).expect("same selection frame");
        assert_eq!(first, repeat, "headless frames must be reproducible");
    }

    #[test]
    fn slow_redraw_finishes_selection_without_another_game_tick() {
        let mut game = Game::city(1, 0, false).expect("district");
        let mut feedback = Feedback::default();
        let first = Frame::rest(&game.battle.sight());
        feedback.update_at(&game.battle, &first, (None, 0, Duration::ZERO));
        game.battle.select(3);
        let other = Frame::rest(&game.battle.sight());
        feedback.update_at(&game.battle, &other, (None, 1, Duration::from_millis(33)));
        feedback.update_at(&game.battle, &other, (None, 1, Duration::from_millis(253)));
        assert_eq!(
            feedback.selected,
            other.pose(3).map(|pose| pose.foot),
            "elapsed time settles the marker even when the game tick stays put"
        );
    }
}
