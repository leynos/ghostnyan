//! Ground-paced walking and reversible traversal of the model's stair and ladder links.

use super::{Anchor, Bearing, Clip, Playback, Pos, Sight};

const STEP: i32 = 8;
const APPROACH: i32 = 5;

#[derive(Clone, Copy)]
struct Edge {
    from: Pos,
    to: Pos,
}

impl Edge {
    /// Equal distance costs equal time on the ground, before isometric foreshortening.
    const fn duration(self) -> i32 {
        match (self.from.2 == self.to.2, self.from.planar(self.to)) {
            (true, 1) => STEP,
            (true, _) => 11,
            (false, 1) => 2 * APPROACH + 66,
            (false, _) => 2 * APPROACH + 54,
        }
    }

    /// Keep footfalls on the gait clock even when a diagonal outlasts a step.
    const fn sound(self, at: i32, phase: i32) -> &'static str {
        let (tick, period) = if self.from.2 == self.to.2 {
            (at + phase, STEP)
        } else if self.from.planar(self.to) == 1 {
            return if (at - APPROACH).rem_euclid(11) == 4 {
                "rung"
            } else {
                ""
            };
        } else {
            (at, 9)
        };
        match tick.rem_euclid(2 * period) {
            3 => "boot",
            n if n == period + 3 => "heel",
            _ => "",
        }
    }

    fn direction(self) -> Bearing {
        if self.from.2 != self.to.2 && self.from.planar(self.to) == 1 {
            Bearing(7)
        } else {
            Bearing::towards(self.from, self.to)
        }
    }

    /// Keep the same cutaway in either direction at a given height.
    const fn floor(self, at: i32) -> i32 {
        if self.from.2 == self.to.2 {
            return self.to.2;
        }
        let (low, high, t) = self.ascent(at);
        if 5 * t < 3 * self.duration() {
            low.2
        } else {
            high.2
        }
    }

    const fn ascent(self, at: i32) -> (Pos, Pos, i32) {
        if self.to.2 > self.from.2 {
            (self.from, self.to, at)
        } else {
            (self.to, self.from, self.duration() - at)
        }
    }

    /// Walk half a tile at each end. The ladder itself is vertical.
    fn anchor(self, at: i32) -> Anchor {
        if self.from.2 == self.to.2 {
            return between(self.from.into(), self.to.into(), at, self.duration());
        }
        let (low, high, t) = self.ascent(at);
        let start = Anchor::from(low);
        let end = Anchor::from(high);
        let foot = inset(start, 1);
        let top = inset(end, -1);
        let last = self.duration() - APPROACH;
        if t < APPROACH {
            between(start, foot, t, APPROACH)
        } else if t > last {
            between(top, end, t - last, APPROACH)
        } else {
            between(foot, top, t - APPROACH, last - APPROACH)
        }
    }

    fn art(self, at: i32, phase: i32) -> (Clip, u32) {
        let walk = |t: i32| (Clip::Pace, image(t, 2 * STEP));
        if self.from.2 == self.to.2 {
            return walk(phase + at);
        }
        let (_, _, rise) = self.ascent(at);
        let rungs = self.from.planar(self.to) == 1;
        let progress = if rungs { rise } else { at };
        let climb = progress - APPROACH;
        let run = self.duration() - 2 * APPROACH;
        if !(0..run).contains(&climb) {
            return walk(if climb < 0 { climb } else { climb - run });
        }
        if rungs {
            (Clip::Rungs, image(climb, 22))
        } else {
            let clip = if self.to.2 > self.from.2 {
                Clip::Rise
            } else {
                Clip::Descend
            };
            (clip, image(climb, 18))
        }
    }
}

fn image(t: i32, period: i32) -> u32 {
    u32::try_from((t.rem_euclid(period) * 12).div_euclid(period)).unwrap_or_default()
}

const fn inset(
    Anchor {
        point: (x, y),
        depth,
    }: Anchor,
    sign: i32,
) -> Anchor {
    Anchor {
        point: (x + sign * 28, y - sign * 14),
        depth: depth - sign * 28,
    }
}

fn between(a: Anchor, b: Anchor, t: i32, span: i32) -> Anchor {
    let mix = |x: i32, y: i32| x + ((y - x) * t + span.midpoint(0)).div_euclid(span);
    Anchor {
        point: (mix(a.point.0, b.point.0), mix(a.point.1, b.point.1)),
        depth: mix(a.depth, b.depth),
    }
}

impl Playback {
    /// Advance the gait continuously across corners instead of restarting each tile.
    pub(super) fn walk(&mut self, mut sight: Sight, slot: usize, path: &[Pos]) {
        self.stance(&sight, slot, true);
        let mut phase = 0;
        for (&from, &to) in path.iter().zip(path.iter().skip(1)) {
            let edge = Edge { from, to };
            let angle = edge.direction();
            if phase == 0 {
                self.turn(&sight, slot, angle);
            } else if let Some(facing) = self.bearings.get_mut(slot) {
                *facing = angle;
            }
            self.cross(&sight, slot, (edge, phase));
            if let Some(Some(u)) = sight.units.get_mut(slot) {
                u.pos = to;
            }
            phase += edge.duration();
        }
    }

    fn cross(&mut self, sight: &Sight, slot: usize, (edge, phase): (Edge, i32)) {
        for at in 0..edge.duration() {
            let mut frame = self.rest(sight);
            let (clip, index) = edge.art(at, phase);
            frame.set(slot, clip, index);
            frame.sound = edge.sound(at, phase);
            frame.travelling = Some((slot, edge.floor(at)));
            if let Some(Some(pose)) = frame.poses.get_mut(slot) {
                pose.foot = edge.anchor(at);
            }
            self.pending.push_back(frame);
        }
    }
}
