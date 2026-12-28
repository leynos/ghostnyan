//! Keep the authored sides and manually opened leaves in one movement and sight graph.
use std::collections::{BTreeMap, BTreeSet};

use super::{Board, Pos};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::play) enum Partition {
    Wall,
    Door,
}

/// The camera looks down both positive axes. The second end is the near cell.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::play) struct Side {
    pub back: Pos,
    pub front: Pos,
}

impl Side {
    /// Find the other tile, e.g. from either side of a door but never a diagonal.
    pub fn opposite(self, from: Pos) -> Option<Pos> {
        if self.back == from {
            Some(self.front)
        } else if self.front == from {
            Some(self.back)
        } else {
            None
        }
    }

    /// Canonicalize the same side from either room, e.g. for the return trip.
    pub fn between(a: Pos, b: Pos) -> Self {
        Self {
            back: a.min(b),
            front: a.max(b),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::play) enum DoorAction {
    Open(Side),
    Close(Side),
}

impl DoorAction {
    /// Keep the intended side fixed across a preview, confirmation and replay.
    pub const fn side(self) -> Side {
        match self {
            Self::Open(side) | Self::Close(side) => side,
        }
    }
}

#[derive(Debug, Default)]
pub(in crate::play) struct Partitions {
    sides: BTreeMap<Side, Partition>,
    open: BTreeSet<Side>,
}

impl Partitions {
    /// Register one face once, e.g. the centre of a bay carrying an active door.
    pub fn insert(&mut self, side: Side, kind: Partition) -> crate::Result<()> {
        if side.back.2 != side.front.2 || side.back.planar(side.front) != 1 {
            return Err(format!("not a shared side: {side:?}").into());
        }
        let std::collections::btree_map::Entry::Vacant(entry) = self.sides.entry(side) else {
            return Err(format!("duplicate partition at {side:?}").into());
        };
        entry.insert(kind);
        Ok(())
    }

    /// Read the published boundaries, e.g. for a floor plan.
    pub fn iter(&self) -> impl Iterator<Item = (Side, Partition)> + '_ {
        self.sides.iter().map(|(&p, &kind)| (p, kind))
    }

    /// Look up a closed side, e.g. for a straight approach to a door.
    pub fn get(&self, from: Pos, to: Pos) -> Option<Partition> {
        let side = Side::between(from, to);
        self.sides
            .get(&side)
            .copied()
            .filter(|_| !self.open.contains(&side))
    }

    /// List deliberately opened doorways in stable order for painting and replay.
    pub fn openings(&self) -> impl Iterator<Item = Side> + '_ { self.open.iter().copied() }

    /// Offer every orthogonally adjacent leaf in a stable order from either face.
    pub fn adjacent(&self, pos: Pos) -> impl Iterator<Item = DoorAction> + '_ {
        self.sides
            .keys()
            .copied()
            .filter(move |s| s.opposite(pos).is_some())
            .filter_map(|side| self.action(side))
    }

    /// A wall or gap never offers a door order.
    pub fn action(&self, side: Side) -> Option<DoorAction> {
        if self.sides.get(&side) != Some(&Partition::Door) {
            return None;
        }
        Some(if self.open.contains(&side) {
            DoorAction::Close(side)
        } else {
            DoorAction::Open(side)
        })
    }

    /// Apply a validated order, keeping open leaves a subset of authored doors.
    pub fn apply(&mut self, order: DoorAction) {
        match order {
            DoorAction::Open(side) if self.sides.get(&side) == Some(&Partition::Door) => {
                self.open.insert(side);
            }
            DoorAction::Close(side) => {
                self.open.remove(&side);
            }
            DoorAction::Open(_) => (),
        }
    }

    /// Quote the door share of a route, e.g. eight AP on an out-and-back trip.
    pub fn opening_cost(&self, steps: &[Pos]) -> i32 {
        steps
            .windows(2)
            .filter(|pair| matches!(pair, [a,b] if self.get(*a,*b) == Some(Partition::Door)))
            .map(|_| Board::OPEN)
            .sum()
    }

    /// Reject either shortcut around the corner, including the far sides.
    pub(super) fn corner(&self, a: Pos, b: Pos) -> bool {
        self.sides.is_empty()
            || [Pos(a.0, b.1, a.2), Pos(b.0, a.1, a.2)]
                .into_iter()
                .all(|p| self.get(a, p).is_none() && self.get(p, b).is_none())
    }

    /// Cross each grid line in order. From a cell centre the next intersections
    /// have parameters (2i+1)/(2|dx|) and (2j+1)/(2|dy|). Compare by multiplying
    /// out the denominators. A tie touches all four sides incident to a corner.
    pub(super) fn sight(&self, from: Pos, to: Pos) -> bool {
        if self.sides.is_empty() {
            return true;
        }
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let (mut x, mut y) = (dy.abs(), dx.abs());
        let mut cell = from;
        while cell != to {
            let mut next = cell;
            if x <= y {
                next.0 += dx.signum();
            }
            if y <= x {
                next.1 += dy.signum();
            }
            let clear = if x == y {
                self.corner(cell, next)
            } else {
                self.get(cell, next).is_none()
            };
            if !clear {
                return false;
            }
            if next.0 != cell.0 {
                x += 2 * dy.abs();
            }
            if next.1 != cell.1 {
                y += 2 * dx.abs();
            }
            cell = next;
        }
        true
    }
}

impl Board {
    /// A straight step includes the opening charge. A wall has no price.
    pub(super) fn straight(&self, a: Pos, b: Pos) -> Option<i32> {
        match self.partitions.get(a, b) {
            Some(Partition::Wall) => None,
            Some(Partition::Door) => Some(4 + Self::OPEN),
            None => Some(4),
        }
    }

    /// Opening a door adds four AP to the orthogonal step across it.
    pub(in crate::play) const OPEN: i32 = 4;
}
