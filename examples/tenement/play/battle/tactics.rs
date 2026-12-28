//! Incremental join of available equipment and observer-specific opportunities.
use std::collections::BTreeSet;

use dbsp::{CircuitHandle, OrdZSet, OutputHandle, RootCircuit, ZSetHandle};

use super::{Battle, Intent, Pos, Result, Unit};

// A row identifies the decision slot, required capability, action payload and utility.
type Row = (usize, u8, (i32, i32, i32), i32);
type Capability = (usize, u8);

pub(super) struct Tactics {
    circuit: CircuitHandle,
    skills: ZSetHandle<Capability>,
    offers: ZSetHandle<Row>,
    output: OutputHandle<OrdZSet<Row>>,
    previous: BTreeSet<Row>,
    enabled: BTreeSet<Capability>,
    active: BTreeSet<Row>,
    ledger: Option<Vec<Decision>>,
}

impl Tactics {
    pub(super) fn new() -> Result<Self> {
        let (circuit, (skills, offers, output)) = RootCircuit::build(|c| {
            let (abilities, skills) = c.add_input_zset::<Capability>();
            let (proposals, offers) = c.add_input_zset::<Row>();
            let eligible = abilities.map_index(|&key| (key, ()));
            let output = proposals
                .map_index(|&row| ((row.0, row.1), row))
                .join(&eligible, |_, row, ()| *row)
                .output();
            Ok((skills, offers, output))
        })?;
        Ok(Self {
            circuit,
            skills,
            offers,
            output,
            previous: BTreeSet::new(),
            enabled: BTreeSet::new(),
            active: BTreeSet::new(),
            ledger: None,
        })
    }

    /// Retract old facts and integrate only changes to the legal action set.
    fn update(&mut self, enabled: BTreeSet<Capability>, offers: BTreeSet<Row>) -> Result<()> {
        for &old in self.enabled.difference(&enabled) {
            self.skills.push(old, -1);
        }
        for &new in enabled.difference(&self.enabled) {
            self.skills.push(new, 1);
        }
        for &old in self.previous.difference(&offers) {
            self.offers.push(old, -1);
        }
        for &new in offers.difference(&self.previous) {
            self.offers.push(new, 1);
        }
        self.circuit.step()?;
        for (row, (), weight) in self.output.consolidate().iter() {
            match weight {
                1 => {
                    self.active.insert(row);
                }
                -1 => {
                    self.active.remove(&row);
                }
                _ => return Err("invalid candidate multiplicity".into()),
            }
        }
        self.enabled = enabled;
        self.previous = offers;
        Ok(())
    }
    pub(super) fn candidates(&self, i: usize) -> impl Iterator<Item = (i32, Intent)> + '_ {
        self.active
            .iter()
            .filter(move |r| r.0 == i)
            .map(|&(_, kind, (x, y, z), score)| {
                let intent = match kind {
                    1 => Intent::Shoot(usize::try_from(x).unwrap_or_default()),
                    2 => Intent::Step(Pos(x, y, z)),
                    3 => Intent::Report(usize::try_from(x).unwrap_or_default()),
                    _ => Intent::Wait,
                };
                (score, intent)
            })
    }
}

/// A wounded defender favours retreat over a shot.
const fn movement_score(hp: i32, delta: i32) -> i32 {
    if hp <= 20 && delta > 0 {
        120 + delta
    } else {
        -delta
    }
}

impl Battle {
    /// Rank legal responses by score, breaking ties in deployment and tile order.
    pub(super) fn choose(&mut self, i: usize) -> Result<Intent> {
        let u = self.unit(i).ok_or("unknown defender")?;
        if !self.online(i) {
            return Ok(Intent::Wait);
        }
        let mut enabled = BTreeSet::from([(i, 0)]);
        if u.gun > 0 {
            enabled.insert((i, 1));
        }
        if u.drive > 0 {
            enabled.insert((i, 2));
        }
        if !self.offline && u.sensor > 0 {
            enabled.insert((i, 3));
        }
        let (mut offers, known) = self.opportunities(i, u)?;
        enabled.extend(self.tactics.enabled.iter().filter(|k| k.0 != i).copied());
        offers.extend(self.tactics.previous.iter().filter(|r| r.0 != i).copied());
        self.tactics.update(enabled, offers)?;
        let goal = self.protect(i).or_else(|| self.goal(i)).unwrap_or(u.pos);
        let mut choices = self.tactics.candidates(i).collect::<Vec<_>>();
        choices.sort_by_key(|&(score, intent)| (intent, std::cmp::Reverse(score)));
        choices.dedup_by_key(|(_, intent)| *intent);
        self.work.candidates += choices.len();
        let search = super::planner::Search {
            board: &self.map.board,
            goal,
            occupied: &known,
        };
        Ok(search.plan(&choices, (self.budget, self.tape.is_some()), &mut self.work))
    }

    /// Generate offers from sightings. Low health favours distance over firing.
    fn opportunities(&mut self, i: usize, u: Unit) -> Result<(BTreeSet<Row>, super::Cells)> {
        let mut rows = BTreeSet::from([(i, 0, (0, 0, 0), 0)]);
        let visible = self.sightings(u.pos);
        let known = self.obstacles(i, &visible);
        if let Some(ally) = self.protect(i) {
            for (p, _) in self
                .map
                .board
                .edges(u.pos, &known)
                .filter(|(p, _)| p.planar(ally) < u.pos.planar(ally))
            {
                rows.insert((i, 2, (p.0, p.1, p.2), 130 - p.planar(ally)));
            }
        }
        if let Some(n) = self.recipient(i) {
            rows.insert((i, 3, (i32::try_from(n)?, 0, 0), 90));
        }
        if visible.is_empty()
            && let Some(Pos(x, y, z)) = self.investigate(i, u.pos, &known)
        {
            rows.insert((i, 2, (x, y, z), 5));
        }
        for &(id, a) in &visible {
            rows.insert((i, 1, (i32::try_from(id)?, 0, 0), 100 - u.pos.planar(a.pos)));
        }
        if let Some((_, target)) = visible.iter().min_by_key(|(_, a)| u.pos.planar(a.pos)) {
            for (step, _) in self.map.board.edges(u.pos, &known) {
                let delta = target.pos.planar(step) - target.pos.planar(u.pos);
                let score = movement_score(u.hp, delta);
                rows.insert((i, 2, (step.0, step.1, step.2), score));
            }
        }
        Ok((rows, known))
    }
}

/// Counts retain the same first-step duplicates as the DBSP join.
#[derive(Default, Debug, PartialEq, Eq, serde::Serialize)]
pub(in crate::play) struct Counts {
    pub shoot: usize,
    step: usize,
    report: usize,
    wait: usize,
}

impl Counts {
    fn rows<'a>(rows: impl Iterator<Item = &'a Row>, slot: usize) -> Self {
        let mut result = Self::default();
        for row in rows.filter(|row| row.0 == slot) {
            match row.1 {
                1 => result.shoot += 1,
                2 => result.step += 1,
                3 => result.report += 1,
                _ => result.wait += 1,
            }
        }
        result
    }
}

/// Privileged diagnostics for the selected actor only. Exclude speculative bids.
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
pub(in crate::play) struct Decision {
    pub turn: i32,
    pub slot: usize,
    pub gun: bool,
    pub proposed: Counts,
    pub admitted: Counts,
    pub added: Counts,
    pub removed: Counts,
    pub chosen: Intent,
}

impl Battle {
    /// Opt in to a private decision record, e.g. the shield's first two turns.
    pub fn inspect_decisions(&mut self) { self.tactics.ledger = Some(Vec::new()); }

    /// Read only completed selections. A regular player gets no diagnostics.
    pub fn decisions(&self) -> &[Decision] { self.tactics.ledger.as_deref().unwrap_or_default() }

    /// Capture the net change for one active slot across its own arbitration.
    pub(super) fn decide(&mut self, slot: usize) -> Result<Intent> {
        if self.tactics.ledger.is_none() || !self.online(slot) {
            return self.coordinated(slot);
        }
        let prior = self.tactics.active.clone();
        let chosen = self.coordinated(slot)?;
        let t = &mut self.tactics;
        if let Some(ledger) = &mut t.ledger {
            ledger.push(Decision {
                turn: self.turn,
                slot,
                gun: t.enabled.contains(&(slot, 1)),
                proposed: Counts::rows(t.previous.iter(), slot),
                admitted: Counts::rows(t.active.iter(), slot),
                added: Counts::rows(t.active.difference(&prior), slot),
                removed: Counts::rows(prior.difference(&t.active), slot),
                chosen,
            });
        }
        Ok(chosen)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::{BTreeSet, Tactics};
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(16))]
        #[test]
        fn full_scan(history in prop::collection::vec(0_u8..16,2..18)){
            let mut circuit=Tactics::new().expect("circuit");
            for bits in history{
                let skills=(0..2).filter(|n|bits&(1<<n)!=0).map(|n|(4,n)).collect::<BTreeSet<_>>();
                let rows=(0..2).filter(|n|bits&(4<<n)!=0).map(|n|(4,n,(0,0,0),7)).collect::<BTreeSet<_>>();
                let reference=rows.iter().filter(|r|skills.contains(&(r.0,r.1))).copied().collect::<BTreeSet<_>>();
                circuit.update(skills,rows).expect("step");
                prop_assert_eq!(&circuit.active,&reference);
            }
        }
    }
}
