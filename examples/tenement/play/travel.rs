//! Sample the accepted route in screen space without advancing simulation time.

use std::collections::VecDeque;

use super::board::{Pos, Route};

#[derive(Default)]
pub(super) struct Travel {
    samples: VecDeque<(i32, i32, i32)>,
}

impl Travel {
    /// Project an accepted path relative to its destination. A new command skips playback.
    pub fn start(&mut self, route: &Route, end: Pos) {
        self.samples.clear();
        let (x, y) = end.screen(0);
        let offset = |p: Pos| {
            let (px, py) = p.screen(0);
            (
                px - x,
                py - y,
                56 * (p.0 + p.1 + p.2 - end.0 - end.1 - end.2),
            )
        };
        for (&a, &b) in route.steps.iter().zip(route.steps.iter().skip(1)) {
            let frames = if a.2 == b.2 { 2 } else { 12 };
            let (left, top, near) = offset(a);
            let (right, bottom, far) = offset(b);
            for t in 0..frames {
                let lerp = |from: i32, to: i32| from + ((to - from) * t).div_euclid(frames);
                self.samples
                    .push_back((lerp(left, right), lerp(top, bottom), lerp(near, far)));
            }
        }
    }

    /// Show the departure point on a redraw before the first clock sample.
    pub fn first(&self) -> Option<(i32, i32, i32)> { self.samples.front().copied() }

    /// Consume at most one sample per animation tick.
    pub fn next(&mut self) -> Option<(i32, i32, i32)> { self.samples.pop_front() }
}

#[cfg(test)]
mod tests {
    //! Check the display samples for accepted routes independently of battle AP.

    use super::{Pos, Route, Travel};

    #[test]
    fn planar_route_advances_then_exhausts() {
        let route = Route {
            steps: vec![Pos(0, 0, 0), Pos(1, 0, 0)],
            ap: 4,
        };
        let mut travel = Travel::default();
        travel.start(&route, Pos(1, 0, 0));
        assert_eq!(
            travel.next(),
            Some((-56, -28, -56)),
            "start at the old cell"
        );
        assert_eq!(
            travel.next(),
            Some((-28, -14, -28)),
            "interpolate screen and depth"
        );
        assert_eq!(
            travel.next(),
            None,
            "finish at the destination without a held offset"
        );
    }

    #[test]
    fn vertical_route_replaces_pending_planar_samples() {
        let planar = Route {
            steps: vec![Pos(0, 0, 0), Pos(1, 0, 0)],
            ap: 4,
        };
        let vertical = Route {
            steps: vec![Pos(0, 0, 0), Pos(0, 0, 1)],
            ap: 20,
        };
        let mut travel = Travel::default();
        travel.start(&planar, Pos(1, 0, 0));
        travel.start(&vertical, Pos(0, 0, 1));
        assert_eq!(
            travel.next(),
            Some((0, 192, -56)),
            "new climb replaces old walk"
        );
        for _ in 0..5 {
            travel.next();
        }
        assert_eq!(
            travel.next(),
            Some((0, 96, -28)),
            "climb samples the halfway height"
        );
        for _ in 0..4 {
            travel.next();
        }
        assert_eq!(
            travel.next(),
            Some((0, 16, -5)),
            "climb approaches the upper floor"
        );
        assert_eq!(travel.next(), None, "the vertical queue is exhausted");
    }
}
