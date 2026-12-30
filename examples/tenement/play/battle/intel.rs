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
        self.living().filter(|(id, u)| {
            *id < 4
                || self
                    .living()
                    .any(|(slot, a)| slot < 4 && self.sees(a.pos, u.pos))
        })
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
mod tests {
    use proptest::prelude::*;

    use super::{Battle, Pos, Source};
    use crate::play::{Utility, district::District};

    #[test]
    fn reports_and_expiry() {
        let mut b = Battle::new(District::generate(18, 0).expect("test fixture generate"))
            .expect("test fixture new");
        b.edit(4, |u| u.pos = Pos(-2, 3, 0));
        b.edit(5, |u| u.pos = Pos(-1, -2, 0));
        b.observe();
        assert_eq!(b.recipient(4), Some(5), "shield should lack a contact");
        b.begin().expect("apply test order");
        b.resolve(4, super::super::Intent::Report(5))
            .expect("test fixture resolve");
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

    #[test]
    fn armed_shot_precedes_report_but_disabled_gun_reports() {
        let mut battle = Battle::new(District::generate(18, 0).expect("test fixture generate"))
            .expect("test fixture new");
        battle.edit(4, |unit| unit.pos = Pos(-2, 3, 0));
        battle.edit(5, |unit| unit.pos = Pos(-1, -2, 0));
        battle.begin().expect("start response");
        assert_eq!(
            battle.recipient(4),
            Some(5),
            "shield must lack first-hand sight"
        );
        assert!(
            matches!(
                battle.choose(4).expect("complete fixture operation"),
                super::super::Intent::Shoot(_)
            ),
            "an armed guard should prefer a shot over a score-90 report"
        );
        battle.edit(4, |unit| unit.gun = 0);
        assert_eq!(
            battle.choose(4).expect("complete fixture operation"),
            super::super::Intent::Report(5),
            "a defender with no usable gun should report its sighting"
        );
        let decision = battle.choose(4).expect("test fixture choose");
        battle.resolve(4, decision).expect("test fixture resolve");
        assert_eq!(
            battle.contacts[5].expect("missing report").source,
            Source::Radio(4),
            "chosen report must reach the recipient"
        );
    }

    #[test]
    fn investigating_a_contact_does_not_change_work_counters() {
        let mut battle = Battle::new(District::generate(18, 0).expect("test fixture generate"))
            .expect("test fixture new");
        battle.edit(4, |unit| unit.pos = Pos(-1, -2, 0));
        battle.noise(Pos(0, 4, 0));
        let before = battle.work;
        let known = battle.obstacles(4, &[]);
        let (step, attempted) = battle.investigate(4, Pos(-1, -2, 0), &known);
        assert!(
            attempted && step.is_some(),
            "the remembered region should need a route"
        );
        assert_eq!(
            battle.work, before,
            "a route query must not record command work"
        );
    }

    #[test]
    fn clearing_smoke_refreshes_the_defender_before_redeployment() {
        let mut battle = Battle::new(District::generate(1, 0).expect("test fixture generate"))
            .expect("test fixture new");
        battle.map.board.cover.clear();
        for slot in [1, 2, 3, 5, 6] {
            battle.edit(slot, |unit| unit.hp = 0);
        }
        battle.edit(0, |unit| unit.pos = Pos(0, 0, 0));
        battle.edit(4, |unit| unit.pos = Pos(2, 0, 0));
        battle.smoke = Some(Pos(1, 0, 0));
        battle.begin().expect("start response");
        assert_eq!(battle.contacts[4], None, "smoke initially blocks sight");
        for slot in 4..7 {
            battle
                .resolve(slot, super::super::Intent::Wait)
                .expect("test fixture resolve");
        }
        assert_eq!(battle.smoke, None, "smoke clears at phase end");
        assert_eq!(
            battle.contacts[4].map(|contact| contact.source),
            Some(Source::Eyes),
            "the defender sees the exposed operative before another order"
        );
        battle.utility(Utility::Smoke).expect("deploy smoke");
        assert_eq!(
            battle.goal(4),
            Some(Pos(0, 0, 0)),
            "fresh smoke cannot erase the intervening sighting"
        );
    }

    #[test]
    fn reaction_fire_creates_an_unseen_listener_contact() {
        let mut battle = Battle::new(District::generate(1, 0).expect("test fixture generate"))
            .expect("test fixture new");
        battle.map.board.cover.clear();
        battle.map.board.cover.insert(Pos(0, 1, 0));
        for slot in [1, 2, 3, 6] {
            battle.edit(slot, |unit| unit.hp = 0);
        }
        battle.edit(0, |unit| {
            unit.pos = Pos(0, 0, 0);
            unit.reserve = 20;
        });
        battle.edit(4, |unit| unit.pos = Pos(2, 0, 0));
        battle.edit(5, |unit| unit.pos = Pos(0, 3, 0));
        battle.begin().expect("start response");
        assert_eq!(battle.contacts[5], None, "cover hides the shooter");
        battle
            .resolve(4, super::super::Intent::Shoot(0))
            .expect("test fixture resolve");
        assert_eq!(
            battle.unit(0).expect("shooter").reserve,
            0,
            "reaction fired"
        );
        assert_eq!(
            battle.contacts[5].map(|contact| contact.source),
            Some(Source::Noise),
            "the listener hears the reaction without gaining sight"
        );
    }

    #[test]
    fn a_route_remembers_guards_seen_between_endpoints() {
        let mut battle = Battle::new(District::generate(18, 0).expect("test fixture generate"))
            .expect("test fixture new");
        battle.map.board.floor = (-4..=4)
            .map(|x| Pos(x, 0, 0))
            .chain([Pos(0, 2, 0)])
            .collect();
        battle.map.board.cover.clear();
        battle.map.board.links.clear();
        for slot in [1, 2, 3, 5, 6] {
            battle.edit(slot, |unit| unit.hp = 0);
        }
        battle.edit(0, |unit| unit.pos = Pos(-4, 0, 0));
        battle.edit(4, |unit| unit.pos = Pos(0, 2, 0));
        battle
            .act(Pos(4, 0, 0))
            .expect("test fixture act")
            .expect("crossing route");
        assert!(
            !battle.observed().any(|(slot, _)| slot == 4),
            "the guard is unseen at the route end"
        );
        assert!(
            battle.known(0).contains(&Pos(0, 2, 0)),
            "the next preview retains the crossing sighting"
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
