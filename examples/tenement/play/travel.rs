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

    /// Consume at most one sample per animation tick.
    pub fn next(&mut self) -> Option<(i32, i32, i32)> { self.samples.pop_front() }
}
