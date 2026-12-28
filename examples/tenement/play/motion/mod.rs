//! Convert player observations into a short, independent sequence of foot poses.

mod actions;
mod stride;
mod studio;
use std::collections::VecDeque;

use super::{
    battle::{Action, Event, Notice, Sight},
    board::{Partitions, Pos, Side},
};

pub(super) type Point = (i32, i32);

/// Clockwise from screen east. The ground axes project south-east and south-west.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Bearing(u32);

impl Bearing {
    /// Round to the closest of eight compass points on the *ground* plane.
    fn towards(start: Pos, end: Pos) -> Self {
        let (dx, dy) = (end.0 - start.0, end.1 - start.1);
        let (x, y) = (dx - dy, dx + dy);
        let sector = |a: i32, b: i32| {
            if a.abs() * 1000 < b.abs() * 414 {
                0
            } else {
                a.signum()
            }
        };
        Self(match (sector(x, y), sector(y, x)) {
            (1, 1) => 1,
            (0, 1) => 2,
            (-1, 1) => 3,
            (-1, 0) => 4,
            (-1, -1) => 5,
            (0, -1) => 6,
            (1, -1) => 7,
            _ => 0,
        })
    }

    /// Turn by one octant, taking the short way across east.
    const fn step(self, target: Self) -> Self {
        let delta = (target.0 + 8 - self.0).rem_euclid(8);
        Self((self.0 + if delta <= 4 { 1 } else { 7 }).rem_euclid(8))
    }
}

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
pub(super) struct Playback {
    bearings: [Bearing; 7],
    pending: VecDeque<Frame>,
    pub current: Option<Frame>,
}

impl Default for Playback {
    fn default() -> Self {
        Self {
            bearings: [0, 7, 1, 5, 3, 3, 2].map(Bearing),
            pending: VecDeque::new(),
            current: None,
        }
    }
}

impl Playback {
    /// Hold the last facing between commands, e.g. after backing down a ladder.
    pub fn rest(&self, sight: &Sight) -> Frame {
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
                facing: *self.bearings.get(i)?,
                image,
                alpha: 255,
            })
        });
        Frame {
            sight: *sight,
            poses,
            opening: None,
            travelling: None,
            accent: None,
            sound: "",
        }
    }

    /// Schedule one validated command, e.g. the walk, pickup and sound in order.
    pub fn schedule(&mut self, events: Vec<Event>, partitions: &Partitions, reduced: bool) {
        for Event { sight, action } in events {
            match action {
                Action::Walk(i, path) => {
                    self.walk(stride::Walker { sight, slot: i }, &path, partitions);
                }
                Action::Attack(exchange) => self.attack(&sight, exchange),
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

    fn turn(&mut self, sight: &Sight, i: usize, target: Bearing) {
        while let Some(&now) = self.bearings.get(i) {
            if now == target {
                break;
            }
            self.pending.push_back(self.rest(sight));
            if let Some(angle) = self.bearings.get_mut(i) {
                *angle = now.step(target);
            }
        }
    }
}

#[cfg(test)]
mod tests;
