//! Local contact history. The sensor boundary alone filters opposing units.
use super::{Battle, Cells, Pos, Unit};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Source {
    Eyes,
    Radio(usize),
    Noise,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Contact {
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

    /// Eligibility for a defender activation, e.g. the loader needs power.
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
            if self.online(i)
                && self
                    .unit(i)
                    .is_some_and(|u| u.pos.2 == pos.2 && u.pos.planar(pos) <= 12)
                && self.direct(i).is_none()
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

    /// Route to the closest accessible point in a remembered region.
    pub(super) fn investigate(&mut self, i: usize, from: Pos, known: &Cells) -> Option<Pos> {
        let contact = self.contacts.get(i)?.as_ref()?;
        let goal = self
            .map
            .board
            .floor
            .iter()
            .filter(|p| p.2 == contact.pos.2 && !known.contains(p))
            .min_by_key(|p| p.planar(contact.pos))?;
        self.work.routes += 1;
        self.map
            .board
            .route(from, *goal, known)?
            .steps
            .get(1)
            .copied()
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
}

impl Battle {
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
mod tests {
    //! Check the order and expiry of defender observations.
    use proptest::prelude::*;

    use super::{Battle, Pos, Source};
    use crate::play::district::District;

    #[test]
    fn reports_and_expiry() {
        let mut b = Battle::new(District::generate(18, 0).expect("generate compact map"))
            .expect("deploy test squad");
        b.edit(4, |u| u.pos = Pos(-2, 3, 0));
        b.edit(5, |u| u.pos = Pos(-1, -2, 0));
        b.observe();
        assert_eq!(b.recipient(4), Some(5), "shield should lack a contact");
        b.begin();
        b.resolve(4, super::super::Intent::Report(5))
            .expect("resolve enemy action");
        let delivered = b.contacts[5].expect("no report");
        assert_eq!(delivered.source, Source::Radio(4), "retain provenance");
        b.offline = true;
        b.observe();
        assert_eq!(
            b.contacts[5],
            Some(delivered),
            "power loss preserves memory"
        );
        b.turn += 3;
        b.observe();
        b.report_to(4, 5);
        assert_eq!(
            b.contacts[5], None,
            "expired reports cannot refresh offline"
        );
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(12))]
        #[test]
        fn hidden_positions(x in -2..4_i32){
            let mut b=Battle::new(District::generate(18,0).expect("map")).expect("match");
            b.edit(4,|u|u.pos=Pos(-1,-2,0));
            b.noise(Pos(0,4,0));
            let before=b.contacts[4].expect("region");
            prop_assert_eq!(before.pos,Pos(1,4,0));
            let first=b.choose(4).expect("investigation");
            prop_assert!(matches!(first,super::super::Intent::Step(_)));
            b.edit(0,|u|u.pos=Pos(x,4,0));
            b.observe();
            prop_assert_eq!(before,b.contacts[4].expect("still hidden"));
            prop_assert_eq!(first,b.choose(4).expect("same evidence"));
        }
    }
}
