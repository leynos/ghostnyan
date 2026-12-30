//! Convert player observations into a short, independent sequence of foot poses.

mod actions;
mod reels;
pub(super) use reels::{Reels, Study};
mod stride;
mod studio;
mod turns;
mod veil;
use std::collections::VecDeque;

use super::{
    battle::{Action, Bearing, Event, Notice, Sight, Turn},
    board::{Partitions, Pos, Side},
};

pub(super) type Point = (i32, i32);
/// A deck needs this many ticks to dissolve, e.g. at the top of a flight.
pub(super) const FLOOR_FADE: i32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Clip {
    Rest,
    Pace,
    Rise,
    Descend,
    Rungs,
    Fire,
    Hurt,
    Down,
    Reach,
    Reload,
    Brace,
    Strike,
}

/// Coordinates stay in the same world space while the cut plane changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Anchor {
    pub point: Point,
    pub depth: i32,
}

impl From<Pos> for Anchor {
    fn from(p: Pos) -> Self {
        Self {
            point: p.screen(0),
            depth: 56 * (p.0 + p.1 + p.2),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Pose {
    pub foot: Anchor,
    pub clip: Clip,
    pub facing: Bearing,
    pub image: u32,
    pub alpha: u8,
}

/// Transient effects carry positions only when a player could observe them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Accent {
    Fire(Option<Point>, Option<Point>, bool),
    Task(usize, Notice),
    Radio(usize),
    Shutdown,
}

/// One image, independently repeatable for an extra window redraw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Frame {
    pub sight: Sight,
    pub poses: [Option<Pose>; 7],
    pub opening: Option<(Side, u8)>,
    pub travelling: Option<(usize, i32)>,
    pub accent: Option<(Accent, i32)>,
    pub sound: &'static str,
}

impl Frame {
    /// Use the same anchor for bodies, floor marks, and health bars.
    pub fn pose(&self, slot: usize) -> Option<Pose> { self.poses.get(slot).copied().flatten() }

    /// Include the active climber on both cut planes.
    pub fn active(&self, slot: usize) -> bool { self.travelling.is_some_and(|(i, _)| slot == i) }

    fn set(&mut self, slot: usize, clip: Clip, image: u32) {
        if let Some(Some(pose)) = self.poses.get_mut(slot) {
            pose.clip = clip;
            pose.image = image;
        }
    }

    fn fade(&mut self, slot: usize, alpha: i32) {
        if let Some(Some(pose)) = self.poses.get_mut(slot) {
            pose.alpha = u8::try_from(alpha.clamp(0, 255)).unwrap_or_default();
        }
    }
}

/// The input side can finish immediately without rewinding a movement or rerolling a hit.
#[derive(Default)]
pub(super) struct Playback {
    pending: VecDeque<Frame>,
    pub current: Option<Frame>,
}

impl Frame {
    /// Take the committed facing from the observation, e.g. after skipping a climb.
    pub fn rest(sight: &Sight) -> Self {
        let poses = std::array::from_fn(|i| {
            let u = sight.unit(i)?;
            let (clip, image) = match i {
                6 if sight.offline => (Clip::Down, 10),
                0..=3 if u.reserve > 0 => (Clip::Brace, 5),
                _ => (Clip::Rest, 0),
            };
            Some(Pose {
                foot: u.pos.into(),
                clip,
                facing: u.bearing,
                image,
                alpha: 255,
            })
        });
        Self {
            sight: *sight,
            poses,
            opening: None,
            travelling: None,
            accent: None,
            sound: "",
        }
    }
}

impl Playback {
    /// Schedule one validated command, e.g. the walk, pickup and sound in order.
    pub fn schedule(&mut self, events: Vec<Event>, partitions: &Partitions, reduced: bool) {
        for Event { sight, action } in events {
            match action {
                Action::Walk(i, path) => {
                    self.walk(stride::Walker { sight, slot: i }, &path, partitions);
                }
                Action::Route(i, path, sights) => {
                    self.walk_observed(i, (&path, &sights), partitions);
                }
                Action::Attack(exchange) => self.attack(&sight, exchange),
                Action::Handle(i, Notice::Door(order)) => {
                    self.handle_door(stride::Walker { sight, slot: i }, order);
                }
                Action::Handle(i, Notice::Turned(turn)) => {
                    self.pivot(sight, i, turn);
                }
                Action::Handle(i, notice) => self.task(&sight, i, notice),
                Action::Contact(i, entering) => self.contact(&sight, i, entering),
                Action::Report(i) => self.radio(&sight, i),
            }
        }
        if reduced {
            self.finish();
        }
    }

    /// Inspect only unplayed cues, e.g. the final reply when skipping a climb.
    pub fn pending_cues(&self) -> impl DoubleEndedIterator<Item = &'static str> {
        self.pending
            .iter()
            .map(|frame| frame.sound)
            .filter(|s| !s.is_empty())
    }

    /// Drain the current order, keeping the final directions.
    pub fn finish(&mut self) {
        self.pending.clear();
        self.current = None;
    }

    /// Hold the first pose while the camera approaches the start of a route.
    pub fn sample(&self) -> Option<Frame> { self.current.or_else(|| self.pending.front().copied()) }

    /// An action can be awaiting the camera or already playing.
    pub const fn playing(&self) -> bool { self.current.is_some() || !self.pending.is_empty() }

    /// The listener plays each cue once even on duplicate redraws.
    pub fn next(&mut self) -> Option<&'static str> {
        self.current = self.pending.pop_front();
        self.current.map(|f| f.sound).filter(|s| !s.is_empty())
    }

    /// Align movement and weapon poses on the short arc, one frame per octant.
    fn align(&mut self, sight: &mut Sight, slot: usize, target: Bearing) {
        if let Some(unit) = sight.unit(slot) {
            let change = unit.bearing.towards_bearing(target);
            for _ in 0..change.cost() {
                self.pending.push_back(Frame::rest(sight));
                turn_step(sight, slot, change);
            }
        }
    }

    /// A deliberate pivot holds each pose long enough to see the chosen arc.
    fn pivot(&mut self, mut sight: Sight, slot: usize, change: Turn) {
        for tick in 0..change.cost() {
            let mut before = Frame::rest(&sight);
            if tick.rem_euclid(2) == 0 {
                before.sound = "heel";
            }
            self.pending.push_back(before);
            turn_step(&mut sight, slot, change);
            let after = Frame::rest(&sight);
            self.pending.extend([after; 3]);
        }
    }
}

/// Rotate the local observation without touching the resolved battle.
fn turn_step(sight: &mut Sight, slot: usize, change: Turn) {
    if let Some(Some(unit)) = sight.units.get_mut(slot) {
        unit.bearing = Turn::default().advance(change.spin()).apply(unit.bearing);
    }
}

#[cfg(test)]
mod crossing_tests;
#[cfg(test)]
mod field_tests;
#[cfg(test)]
mod tests;
