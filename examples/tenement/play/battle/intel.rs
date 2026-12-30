//! Local contact history. The sensor boundary alone filters opposing units.
use super::{Battle, Cells, Pos, Unit};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Source {
    Eyes,
    Radio(usize),
    Noise,
}

/// Dated observer evidence retained for replay and typed presentation queries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::play) struct Contact {
    pos: Pos,
    turn: i32,
    source: Source,
}

impl Battle {
    /// A visible guard appears in both the HUD and the picking pass.
    pub fn observed(&self) -> impl Iterator<Item = (usize, Unit)> + '_ {
        self.living()
            .filter(|(id, u)| *id < 4 || self.in_view(u.pos))
    }

    /// Share the squad's current sensor boundary, e.g. smoke also hides a worker.
    pub(super) fn in_view(&self, p: Pos) -> bool {
        self.living()
            .any(|(slot, a)| slot < 4 && self.sees(a.pos, p))
    }

    /// Sight confirms the current tile. Remembered reports never permit a shot.
    pub(super) fn sightings(&self, from: Pos) -> Vec<(usize, Unit)> {
        self.living()
            .filter(|(id, u)| *id < 4 && self.sees(from, u.pos))
            .collect()
    }

    /// Treat friendly positions as known to the defending team.
    pub(super) fn obstacles(&self, i: usize, visible: &[(usize, Unit)]) -> Cells {
        self.living()
            .filter(|(id, _)| *id >= 4 && *id != i)
            .chain(visible.iter().copied())
            .map(|(_, u)| u.pos)
            .collect()
    }

    /// A living defender can act and report unless its controller is offline.
    pub(super) fn online(&self, i: usize) -> bool {
        !(i == 6 && self.offline) && self.unit(i).is_some_and(|u| u.hp > 0)
    }

    /// Refresh before a phase and after each action, including during playback.
    pub(super) fn observe(&mut self) {
        for i in 4..7 {
            let next = self.direct(i);
            if let Some(slot) = self.contacts.get_mut(i) {
                *slot = next.or_else(|| slot.filter(|c| self.turn - c.turn <= 2));
            }
        }
    }

    fn direct(&self, i: usize) -> Option<Contact> {
        if !self.online(i) {
            return None;
        }
        let from = self.unit(i)?.pos;
        let (_, target) = self
            .sightings(from)
            .into_iter()
            .min_by_key(|(_, a)| from.planar(a.pos))?;
        Some(Contact {
            pos: target.pos,
            turn: self.turn,
            source: Source::Eyes,
        })
    }

    /// Quantize loud fire to the centre of a three-by-three region.
    pub(super) fn noise(&mut self, pos: Pos) {
        let centre = |v: i32| v.div_euclid(3) * 3 + 1;
        let region = Pos(centre(pos.0), centre(pos.1), pos.2);
        for i in 4..7 {
            if self.hears_unseen_noise(i, pos)
                && let Some(slot) = self.contacts.get_mut(i)
            {
                *slot = Some(Contact {
                    pos: region,
                    turn: self.turn,
                    source: Source::Noise,
                });
            }
        }
    }

    /// Receive nearby sound only while active and without direct sight.
    fn hears_unseen_noise(&self, i: usize, pos: Pos) -> bool {
        if !self.online(i) {
            return false;
        }
        let is_nearby = self
            .unit(i)
            .is_some_and(|unit| unit.pos.2 == pos.2 && unit.pos.planar(pos) <= 12);
        is_nearby && self.direct(i).is_none()
    }

    /// Send only first-hand sightings to a connected observer lacking evidence.
    pub(super) fn recipient(&self, i: usize) -> Option<usize> {
        if self.offline || self.unit(i)?.sensor <= 0 {
            return None;
        }
        self.direct(i)?;
        (4..7).find(|&n| {
            n != i
                && self.online(n)
                && self.contacts.get(n).is_some_and(Option::is_none)
                && self.unit(n).is_some_and(|u| u.sensor > 0)
        })
    }

    pub(super) fn report_to(&mut self, i: usize, n: usize) {
        if self.recipient(i) == Some(n) {
            self.reporting(i);
            let report = self.direct(i).map(|c| Contact {
                source: Source::Radio(i),
                ..c
            });
            if let Some(slot) = self.contacts.get_mut(n) {
                *slot = report;
            }
        }
    }

    /// Only a remembered goal may guide future movement.
    pub(super) fn goal(&self, i: usize) -> Option<Pos> { self.contacts.get(i)?.map(|c| c.pos) }

    /// Return a remembered route's first step and whether search was attempted.
    pub(super) fn investigate(&self, i: usize, from: Pos, known: &Cells) -> (Option<Pos>, bool) {
        let Some(contact) = self.contacts.get(i).and_then(Option::as_ref) else {
            return (None, false);
        };
        self.approach(from, contact.pos, known)
    }

    /// Search only the observer's connected component, e.g. approach a blocked report.
    pub(super) fn approach(&self, from: Pos, target: Pos, known: &Cells) -> (Option<Pos>, bool) {
        let mut pending = vec![from];
        let mut reached = Cells::from([from]);
        while let Some(p) = pending.pop() {
            pending.extend(
                self.map
                    .board
                    .edges(p, known)
                    .map(|(next, _)| next)
                    .filter(|next| reached.insert(*next)),
            );
        }
        let destination = reached
            .iter()
            .filter(|p| p.2 == target.2)
            .min_by_key(|p| p.planar(target));
        let Some(goal) = destination else {
            return (None, false);
        };
        let step = self
            .map
            .board
            .sample_route(from, *goal, known)
            .and_then(|route| route.steps.get(1).copied());
        (step, true)
    }
}

impl Battle {
    /// Check every edge, including diagonal flanks, against physical occupants.
    pub(super) fn clear(&self, route: &super::Route) -> bool {
        let occupied = self.occupied(self.selected);
        route
            .steps
            .windows(2)
            .all(|pair| matches!(pair,[a,b] if self.map.board.can_step(*a,*b,&occupied)))
    }

    /// A player can route around a previously seen guard until defenders move.
    pub fn known(&self, slot: usize) -> Cells {
        self.observed()
            .filter(|(id, _)| *id != slot)
            .map(|(_, u)| u.pos)
            .chain(self.seen.iter().copied())
            .collect()
    }
    pub(super) fn remember(&mut self) {
        self.seen = self
            .observed()
            .filter(|(id, _)| *id >= 4)
            .map(|(_, u)| u.pos)
            .chain(self.seen.iter().copied())
            .collect();
    }
}

#[cfg(test)]
#[path = "intel_tests.rs"]
mod tests;
