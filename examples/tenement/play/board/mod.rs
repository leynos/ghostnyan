//! Traversable cells and the common movement graph for orders and previews.

mod partitions;
use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, BinaryHeap},
    sync::atomic::{AtomicUsize, Ordering},
};

pub(super) use partitions::{DoorAction, Partition, Partitions, Side};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, serde::Serialize)]
pub(super) struct Pos(pub i32, pub i32, pub i32);
pub(super) type Cells = BTreeSet<Pos>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum LinkKind {
    Stairs,
    Ladder,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Link {
    pub destination: Pos,
    pub kind: LinkKind,
}

impl Pos {
    /// Manhattan distance on one storey, e.g. (1,1) is two steps from zero.
    pub const fn planar(self, b: Self) -> i32 { (self.0 - b.0).abs() + (self.1 - b.1).abs() }

    /// Project around the active wing, e.g. local zero lands at (736,402).
    pub const fn screen(self, pan: i32) -> (i32, i32) {
        (
            736 + 56 * (self.0 - pan - self.1),
            402 + 28 * (self.0 - pan + self.1) - 192 * self.2,
        )
    }

    /// Each vertical link also covers horizontal ground, so use the larger bound.
    fn estimate(self, b: Self) -> i32 {
        (3 * self.planar(b)).max(Board::CLIMB * (self.2 - b.2).abs())
    }
}

#[derive(Debug, Default)]
pub(super) struct Board {
    searches: Option<AtomicUsize>,
    pub partitions: Partitions,
    pub floor: Cells,
    pub cover: Cells,
    pub links: BTreeMap<Pos, Link>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Route {
    pub steps: Vec<Pos>,
    pub ap: i32,
}

impl Board {
    /// Begin a match-local workload sample after deployment, before any orders.
    pub const fn start_sample(&mut self) { self.searches = Some(AtomicUsize::new(0)); }

    /// Count calls including failed routes, for example an occupied destination.
    pub fn attempts(&self) -> usize {
        self.searches
            .as_ref()
            .map_or(0, |count| count.load(Ordering::Relaxed))
    }
    /// Both directions of every stair or ladder cost one crossing.
    pub const CLIMB: i32 = 20;

    /// Reserve both landings together, e.g. a ladder costs 20 AP either way.
    pub fn link(&mut self, a: Pos, b: Pos, kind: LinkKind) -> crate::Result<()> {
        let open = [a, b]
            .iter()
            .all(|p| self.floor.contains(p) && !self.links.contains_key(p));
        let valid_geometry = (a.2 - b.2).abs() == 1 && a.planar(b) <= 5;
        if !open || !valid_geometry {
            return Err(format!("invalid landings {a:?} and {b:?}").into());
        }
        self.links.insert(
            a,
            Link {
                destination: b,
                kind,
            },
        );
        self.links.insert(
            b,
            Link {
                destination: a,
                kind,
            },
        );
        Ok(())
    }

    /// Test diagonal clearance on both sides of a corner.
    pub(super) fn edges<'a>(
        &'a self,
        p: Pos,
        occupied: &'a Cells,
    ) -> impl Iterator<Item = (Pos, i32)> + 'a {
        let clear = move |q: &Pos| self.floor.contains(q) && !occupied.contains(q);
        let Pos(x, y, z) = p;
        (-1..=1)
            .flat_map(move |dx| (-1..=1).map(move |dy| (dx, dy)))
            .filter_map(move |(dx, dy)| {
                let next = Pos(x + dx, y + dy, z);
                if next == p || !clear(&next) {
                    return None;
                }
                if dx * dy == 0 {
                    return self.straight(p, next).map(|price| (next, price));
                }
                (clear(&Pos(x + dx, y, z))
                    && clear(&Pos(x, y + dy, z))
                    && self.partitions.corner(p, next))
                .then_some((next, 6))
            })
            .chain(
                self.links
                    .get(&p)
                    .map(|link| link.destination)
                    .filter(clear)
                    .map(|q| (q, Self::CLIMB)),
            )
    }

    /// Validate a single edge against current physical occupancy.
    pub fn can_step(&self, from: Pos, to: Pos, occupied: &Cells) -> bool {
        self.edges(from, occupied).any(|(p, _)| p == to)
    }

    /// Record match work before routing, including a blocked target. Generation
    /// and other callers outside the simulation use the pure `route` query.
    pub fn sample_route(&self, start: Pos, end: Pos, occupied: &Cells) -> Option<Route> {
        if let Some(count) = &self.searches {
            count.fetch_add(1, Ordering::Relaxed);
        }
        self.route(start, end, occupied)
    }

    /// Return the cheapest legal route. A diagonal over open ground costs six.
    pub fn route(&self, start: Pos, end: Pos, occupied: &Cells) -> Option<Route> {
        if !self.floor.contains(&start) || !self.floor.contains(&end) {
            return None;
        }
        if occupied.contains(&end) {
            return None;
        }
        let mut queue = BinaryHeap::from([Reverse((0, 0, start))]);
        let mut costs = BTreeMap::from([(start, 0)]);
        let mut previous = BTreeMap::new();
        while let Some(Reverse((_, cost, p))) = queue.pop() {
            if costs.get(&p) != Some(&cost) {
                continue;
            }
            if p == end {
                return trace(&previous, start, end, cost);
            }
            let candidates = self
                .edges(p, occupied)
                .filter(|(next, price)| costs.get(next).is_none_or(|known| *known > cost + price))
                .collect::<Vec<_>>();
            for (next, price) in candidates {
                let total = cost + price;
                costs.insert(next, total);
                previous.insert(next, p);
                queue.push(Reverse((total + next.estimate(end), total, next)));
            }
        }
        None
    }

    /// A solid obstruction blocks the shot even if both end cells are visible.
    pub fn sight(&self, a: Pos, b: Pos) -> bool {
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let n = dx.abs().max(dy.abs());
        if a.2 != b.2 {
            return self.links.get(&a).is_some_and(|link| link.destination == b);
        }
        if !self.partitions.sight(a, b) {
            return false;
        }
        let offset = |delta: i32, i: i32| (delta * i + n.div_euclid(2)).div_euclid(n);
        (1..n).all(|i| {
            !self
                .cover
                .contains(&Pos(a.0 + offset(dx, i), a.1 + offset(dy, i), a.2))
        })
    }
}

/// Reconstruct an accepted route without exposing search bookkeeping.
fn trace(previous: &BTreeMap<Pos, Pos>, start: Pos, end: Pos, ap: i32) -> Option<Route> {
    let mut steps = vec![end];
    let mut cursor = end;
    while cursor != start {
        cursor = *previous.get(&cursor)?;
        steps.push(cursor);
    }
    steps.reverse();
    Some(Route { steps, ap })
}

#[cfg(test)]
mod tests;
