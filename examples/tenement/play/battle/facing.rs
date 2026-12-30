//! Keep visible orientation in the same state and replay as the action budget.
use super::{Battle, Command, Notice, Pos, Rejection, Status, Unit};

/// Clockwise from screen east. Positive X and Y project south-east and south-west.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(in crate::play) struct Bearing(u32);

/// Direction remains meaningful even when both half-turns have the same price.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::play) enum Spin {
    Clockwise,
    Anticlockwise,
}

impl Spin {
    /// Signed displacement in eighths of a revolution.
    const fn step(self) -> i32 {
        match self {
            Self::Clockwise => 1,
            Self::Anticlockwise => -1,
        }
    }
}

/// A signed shortest turn. Zero represents a cancelled or untouched preview.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(in crate::play) struct Turn(i32);

impl Turn {
    /// Retain the requested sign at 180 degrees and take the shorter arc beyond it.
    pub const fn advance(self, direction: Spin) -> Self {
        match self.0 + direction.step() {
            5 => Self(-3),
            -5 => Self(3),
            n => Self(n),
        }
    }

    /// One AP for each octant, e.g. four to face away.
    pub const fn cost(self) -> i32 { self.0.abs() }

    /// Preserve the chosen path during playback, e.g. left across east.
    pub const fn spin(self) -> Spin {
        if self.0 < 0 {
            Spin::Anticlockwise
        } else {
            Spin::Clockwise
        }
    }

    /// Rotate a bearing without mutating its owner, e.g. for the compass.
    pub const fn apply(self, start: Bearing) -> Bearing {
        Bearing(
            (start.0.cast_signed() + self.0)
                .rem_euclid(8)
                .cast_unsigned(),
        )
    }
}

impl Bearing {
    /// Starting pose for a roster slot, e.g. Indigo looks north-west.
    pub(super) fn deployment(slot: usize) -> Self {
        Self(*[0, 7, 1, 5, 3, 3, 2].get(slot).unwrap_or(&0))
    }

    /// Select the sprite row, e.g. north-west is five.
    pub const fn index(self) -> u32 { self.0 }

    /// A ladder requires the same grip when descending as when ascending.
    pub fn walking(from: Pos, to: Pos) -> Self {
        if from.2 != to.2 && from.planar(to) == 1 {
            Self(7)
        } else {
            Self::towards(from, to)
        }
    }

    /// Round to the nearest compass point before foreshortening, e.g. +X is SE.
    pub fn towards(start: Pos, end: Pos) -> Self {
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

    /// Choose the shortest alignment for a walk or shot, e.g. NW to N is +1.
    pub const fn towards_bearing(self, target: Self) -> Turn {
        let delta = (target.0.cast_signed() - self.0.cast_signed()).rem_euclid(8);
        Turn(if delta > 4 { delta - 8 } else { delta })
    }
}

impl Unit {
    /// A one-cell path has no last step to change the unit's bearing.
    pub(super) fn follow(&mut self, route: &super::Route) {
        if let [.., from, to] = route.steps.as_slice() {
            self.arrive_from(*from, *to);
        }
        self.ap -= route.ap;
    }

    /// A new foot position and the approach to it are one transition.
    pub(super) fn arrive_from(&mut self, from: Pos, to: Pos) {
        self.pos = to;
        self.bearing = Bearing::walking(from, to);
    }
}

impl Battle {
    /// Selection never spends AP or advances the random stream.
    pub fn select(&mut self, i: usize) {
        if i < 4 && self.unit(i).is_some_and(|u| u.hp > 0) {
            self.selected = i;
        }
    }

    /// Price a stationary change of bearing, e.g. protect a reserved snapshot.
    pub fn turn_preview(&self, turn: Turn) -> Result<Bearing, Rejection> {
        if self.status != Status::Live || self.defender.is_some() {
            return Err(Rejection::Ended);
        }
        let u = self
            .unit(self.selected)
            .filter(|u| self.selected < 4 && u.hp > 0)
            .ok_or(Rejection::Actor)?;
        if turn.cost() == 0 {
            return Err(Rejection::Unavailable);
        }
        if u.ap - u.reserve < turn.cost() {
            return Err(Rejection::Ap);
        }
        Ok(turn.apply(u.bearing))
    }

    /// Revalidate the order and spend once, e.g. after confirming a half-turn.
    pub fn turn_in_place(&mut self, turn: Turn) {
        let bearing = match self.turn_preview(turn) {
            Ok(facing) => facing,
            Err(reason) => {
                self.notice = Notice::Denied(reason);
                return;
            }
        };
        let slot = self.selected;
        let before = self.observing();
        self.edit(slot, |actor| {
            actor.bearing = bearing;
            actor.ap -= turn.cost();
        });
        let effect = Notice::Turned(turn);
        self.handling(before.as_ref(), effect);
        self.emit(effect);
        self.checkpoint(Command::Turn(slot, turn));
    }
}
