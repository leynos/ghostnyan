//! Ground-paced walking and reversible traversal of the model's stair and ladder links.

use super::{Anchor, Bearing, Clip, Frame, Partitions, Playback, Pos, Side, Sight};
use crate::play::board::{DoorAction, Partition};

const STEP: i32 = 8;
const APPROACH: i32 = 5;

#[derive(Clone, Copy)]
struct Edge {
    from: Pos,
    to: Pos,
}

#[derive(Clone, Copy)]
struct WalkStep {
    slot: usize,
    edge: Edge,
    phase: i32,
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
        if self.from.2 == self.to.2 {
            return match (at + phase).rem_euclid(2 * STEP) {
                3 => "boot",
                11 => "heel",
                _ => "",
            };
        }
        self.climb_sound(at - APPROACH)
    }

    /// Gate the rung and tread cadence to the climbing portion of the edge.
    const fn climb_sound(self, climb: i32) -> &'static str {
        if climb < 0 || climb >= self.duration() - 2 * APPROACH {
            return "";
        }
        if self.from.planar(self.to) == 1 {
            return if climb.rem_euclid(11) == 4 {
                "rung"
            } else {
                ""
            };
        }
        match climb.rem_euclid(18) {
            3 => "tread",
            12 => "riser",
            _ => "",
        }
    }

    /// Keep the flight in view until the boots reach the last stretch of
    /// treads. The gallery should finish fading in as the climber steps off.
    const fn floor(self, at: i32) -> i32 {
        if self.from.2 == self.to.2 {
            return self.to.2;
        }
        let (low, high, t) = self.ascent(at);
        if t < self.duration() - super::FLOOR_FADE {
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
            return between(
                self.from.into(),
                self.to.into(),
                Progress(at, self.duration()),
            );
        }
        let (low, high, t) = self.ascent(at);
        let start = Anchor::from(low);
        let end = Anchor::from(high);
        let foot = inset(start, 1);
        let top = inset(end, -1);
        let last = self.duration() - APPROACH;
        if t < APPROACH {
            between(start, foot, Progress(t, APPROACH))
        } else if t > last {
            between(top, end, Progress(t - last, APPROACH))
        } else {
            between(foot, top, Progress(t - APPROACH, last - APPROACH))
        }
    }

    fn art(self, at: i32, phase: i32) -> (Clip, u32) {
        let walk = |t: i32| (Clip::Pace, Clip::Pace.phase(t));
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
            (Clip::Rungs, Clip::Rungs.phase(climb))
        } else {
            let clip = if self.to.2 > self.from.2 {
                Clip::Rise
            } else {
                Clip::Descend
            };
            (clip, clip.phase(climb))
        }
    }
}

impl Clip {
    /// Preserve each contact tick, e.g. 22 for one pair of ladder grips.
    pub(super) const fn period(self) -> u32 {
        match self {
            Self::Pace => (STEP * 2).cast_unsigned(),
            Self::Rise | Self::Descend => 18,
            Self::Rungs => 22,
            _ => 12,
        }
    }

    /// Reverse a descent at exactly the same grip as its ascending counterpart.
    const fn phase(self, time: i32) -> u32 {
        time.rem_euclid(self.period().cast_signed()).cast_unsigned()
    }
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

/// Elapsed ticks and duration of a single segment of the stride.
struct Progress(i32, i32);

fn between(a: Anchor, b: Anchor, Progress(t, span): Progress) -> Anchor {
    let mix = |x: i32, y: i32| x + ((y - x) * t + span.midpoint(0)).div_euclid(span);
    Anchor {
        point: (mix(a.point.0, b.point.0), mix(a.point.1, b.point.1)),
        depth: mix(a.depth, b.depth),
    }
}

pub(super) struct Walker {
    pub sight: Sight,
    pub slot: usize,
}

impl Playback {
    /// Advance the gait continuously across corners instead of restarting each tile.
    pub(super) fn walk(
        &mut self,
        Walker { mut sight, slot }: Walker,
        path: &[Pos],
        partitions: &Partitions,
    ) {
        let mut sights = vec![sight];
        for &to in path.iter().skip(1) {
            if let Some(Some(unit)) = sight.units.get_mut(slot) {
                unit.pos = to;
            }
            sights.push(sight);
        }
        self.walk_observed(slot, (path, &sights), partitions);
    }

    /// Pair each accepted edge with the observation made on arrival.
    pub(super) fn walk_observed(
        &mut self,
        slot: usize,
        (path, sights): (&[Pos], &[Sight]),
        partitions: &Partitions,
    ) {
        let Some(first) = sights.first() else { return };
        self.stance(first, slot, true);
        let mut phase = 0;
        for ((&from, &to), pair) in path.iter().zip(path.iter().skip(1)).zip(sights.windows(2)) {
            let [before, after] = pair else { continue };
            let edge = Edge { from, to };
            self.walk_edge(WalkStep { slot, edge, phase }, (before, after), partitions);
            phase += edge.duration();
        }
    }

    /// Present one crossing after applying the arrival observation and facing.
    fn walk_edge(
        &mut self,
        step: WalkStep,
        (before, after): (&Sight, &Sight),
        partitions: &Partitions,
    ) {
        let WalkStep { slot, edge, phase } = step;
        let angle = Bearing::walking(edge.from, edge.to);
        let mut walker = Walker {
            slot,
            sight: *before,
        };
        let mut arrival = *after;
        if let Some(Some(unit)) = arrival.units.get_mut(slot) {
            unit.bearing = angle;
        }
        self.face_departure(&mut walker.sight, step, angle);
        let door = (partitions.get(edge.from, edge.to) == Some(Partition::Door))
            .then(|| Side::between(edge.from, edge.to));
        if let Some(side) = door {
            self.swing(&walker, DoorAction::Open(side), true);
        }
        self.cross((&walker, &arrival), (edge, phase), door);
        if let Some(side) = door {
            self.swing(
                &Walker {
                    slot,
                    sight: arrival,
                },
                DoorAction::Close(side),
                false,
            );
        }
    }

    /// Turn before the first edge, then keep the travel bearing through later edges.
    fn face_departure(&mut self, sight: &mut Sight, step: WalkStep, angle: Bearing) {
        if step.phase == 0 {
            self.align(sight, step.slot, angle);
        } else if let Some(Some(unit)) = sight.units.get_mut(step.slot) {
            unit.bearing = angle;
        }
    }

    /// Reach towards the hinge and return to the ordered bearing without taking a step.
    pub(super) fn handle_door(&mut self, mut walker: Walker, order: DoorAction) {
        let slot = walker.slot;
        let Some(actor) = walker.sight.unit(slot) else {
            return;
        };
        let Some(to) = order.side().opposite(actor.pos) else {
            return;
        };
        let start = self.pending.len();
        self.stance(&walker.sight, slot, true);
        self.align(&mut walker.sight, slot, Bearing::towards(actor.pos, to));
        let initial = match order {
            DoorAction::Open(_) => 0,
            DoorAction::Close(_) => 8,
        };
        for frame in self.pending.iter_mut().skip(start) {
            frame.opening = Some((order.side(), initial));
        }
        self.swing(&walker, order, true);
        self.align(&mut walker.sight, slot, actor.bearing);
    }

    /// Only an automatic close after walking through needs no reaching pose.
    fn swing(&mut self, walker: &Walker, order: DoorAction, reach: bool) {
        let opening = matches!(order, DoorAction::Open(_));
        let side = order.side();
        for tick in 0_u8..12 {
            let mut frame = Frame::rest(&walker.sight);
            let travel = tick.saturating_sub(2).min(8);
            frame.opening = Some((side, if opening { travel } else { 8 - travel }));
            if reach {
                frame.set(walker.slot, Clip::Reach, u32::from(tick.min(11 - tick)));
            }
            frame.sound = match (opening, tick) {
                (true, 1) => "open",
                (false, 8) => "close",
                _ => "",
            };
            self.pending.push_back(frame);
        }
    }

    /// Keep the opening fully clear throughout the eight frames of a step.
    fn cross(
        &mut self,
        (walker, arrival): (&Walker, &Sight),
        (edge, phase): (Edge, i32),
        door: Option<Side>,
    ) {
        for at in 0..edge.duration() {
            let sight = if at + 1 == edge.duration() {
                arrival
            } else {
                &walker.sight
            };
            let mut frame = Frame::rest(sight);
            let (clip, index) = edge.art(at, phase);
            frame.set(walker.slot, clip, index);
            frame.opening = door.map(|side| (side, 8));
            frame.sound = edge.sound(at, phase);
            frame.travelling = Some((walker.slot, edge.floor(at)));
            if let Some(Some(pose)) = frame.poses.get_mut(walker.slot) {
                pose.foot = edge.anchor(at);
            }
            self.pending.push_back(frame);
        }
    }
}

#[cfg(test)]
mod properties {
    //! Check the integer gait clock and bounded interpolation across signed times.
    use proptest::prelude::*;

    use super::{Anchor, Clip, Progress, between};

    const CLIPS: [Clip; 12] = [
        Clip::Rest,
        Clip::Pace,
        Clip::Rise,
        Clip::Descend,
        Clip::Rungs,
        Clip::Fire,
        Clip::Hurt,
        Clip::Down,
        Clip::Reach,
        Clip::Reload,
        Clip::Brace,
        Clip::Strike,
    ];

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(96))]
        #[test]
        fn every_phase_is_periodic(index in 0..CLIPS.len(), time in any::<i32>()) {
            let clip = *CLIPS.get(index).expect("generated index lies within the clip table");
            let period = clip.period();
            prop_assert!(clip.phase(time) < period);
            if let Some(next) = time.checked_add(i32::try_from(period).expect("short period")) {
                prop_assert_eq!(clip.phase(next), clip.phase(time));
            }
        }

        #[test]
        fn interpolation_has_exact_endpoints_and_stays_between(
            values in prop::array::uniform6(-1000_i32..=1000),
            span in 1_i32..100,
            step in 0_i32..100,
        ) {
            let [ax, ay, ad, bx, by, bd] = values;
            let a = Anchor { point: (ax, ay), depth: ad };
            let b = Anchor { point: (bx, by), depth: bd };
            let t = step.min(span);
            prop_assert_eq!(between(a, b, Progress(0, span)), a);
            prop_assert_eq!(between(a, b, Progress(span, span)), b);
            let p = between(a, b, Progress(t, span));
            for (start, end, actual) in [(ax, bx, p.point.0), (ay, by, p.point.1), (ad, bd, p.depth)] {
                prop_assert!((start.min(end)..=start.max(end)).contains(&actual));
            }
        }
    }
}
