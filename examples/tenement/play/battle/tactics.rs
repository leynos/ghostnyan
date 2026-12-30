//! Join available equipment with observer-specific opportunities.

#[path = "tactics/counts.rs"]
mod counts;
use std::collections::BTreeSet;

use counts::Counts;
pub(in crate::play) use counts::Decision;

use super::{
    super::combat::{ActionJoin, Capability, Eligibility, Facts, Row},
    Battle,
    Cells,
    Intent,
    Pos,
    Result,
    Unit,
};

pub(super) struct Tactics {
    eligibility: Eligibility,
    #[cfg(test)]
    pub(super) scan: bool,
    #[cfg(test)]
    pub(super) full_generation: bool,
    facts: Facts,
    active: BTreeSet<Row>,
    ledger: Option<Box<Ledger>>,
}

#[derive(Default)]
struct Ledger {
    history: Vec<Decision>,
    previous: BTreeSet<Row>,
}

struct Inputs {
    enabled: BTreeSet<Capability>,
    offers: BTreeSet<Row>,
    known: Cells,
    routes: usize,
    generated: usize,
}

impl Tactics {
    /// Deployment starts without offers or eligible actions.
    pub(super) fn new() -> Result<Self> {
        Ok(Self {
            eligibility: Eligibility::new()?,
            #[cfg(test)]
            scan: false,
            #[cfg(test)]
            full_generation: false,
            facts: Facts::default(),
            active: BTreeSet::new(),
            ledger: None,
        })
    }

    /// Keep the last successful inputs for the next observer.
    fn update(&mut self, enabled: BTreeSet<Capability>, offers: BTreeSet<Row>) -> Result<()> {
        let next = Facts { enabled, offers };
        #[cfg(test)]
        if self.scan {
            self.active = next
                .offers
                .iter()
                .filter(|row| next.enabled.contains(&(row.0, row.1)))
                .copied()
                .collect();
            self.facts = next;
            return Ok(());
        }
        self.eligibility
            .update(&self.facts, &next, &mut self.active)?;
        self.facts = next;
        Ok(())
    }

    /// Count changed join inputs against the preceding decision.
    fn input_changes(&self, enabled: &BTreeSet<Capability>, offers: &BTreeSet<Row>) -> usize {
        self.facts.enabled.symmetric_difference(enabled).count()
            + self.facts.offers.symmetric_difference(offers).count()
    }

    /// Retire all facts for an actor that can no longer take a decision.
    fn retract_actor(&mut self, actor: usize) -> Result<usize> {
        let enabled = self
            .facts
            .enabled
            .iter()
            .filter(|row| row.0 != actor)
            .copied()
            .collect();
        let offers = self
            .facts
            .offers
            .iter()
            .filter(|row| row.0 != actor)
            .copied()
            .collect();
        let changed = self.input_changes(&enabled, &offers);
        self.update(enabled, offers)?;
        Ok(changed)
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
const fn movement_score(hp: i32, delta: i32, follows_route: bool) -> i32 {
    if follows_route {
        5
    } else if hp <= 20 && delta > 0 {
        120 + delta
    } else {
        -delta
    }
}

impl Battle {
    /// Publish the complete current relation after a world transition.
    pub(super) fn refresh_candidates(&mut self) -> Result<()> {
        let mut enabled = BTreeSet::new();
        let mut offers = BTreeSet::new();
        let mut generated = 0;
        let mut routes = 0;
        for actor in (4..7).filter(|&i| self.online(i)) {
            let unit = self.unit(actor).ok_or("missing defender")?;
            enabled.extend(self.capabilities(actor, unit));
            let (rows, _, attempts) = self.opportunities(actor, unit)?;
            generated += rows.len();
            routes += attempts;
            offers.extend(rows);
        }
        let changed = self.tactics.input_changes(&enabled, &offers);
        self.tactics.update(enabled, offers)?;
        self.work.input_changes += changed;
        self.work.generated += generated;
        self.work.routes += routes;
        Ok(())
    }

    /// Rank pursuit and retreat steps against the nearest visible opponent.
    fn response_steps<'a>(
        &'a self,
        u: Unit,
        visible: &[(usize, Unit)],
        known: &'a Cells,
    ) -> (impl Iterator<Item = (Pos, i32)> + 'a, bool) {
        let nearest_target = visible
            .iter()
            .min_by_key(|(_, actor)| u.pos.planar(actor.pos))
            .map(|(_, actor)| actor.pos);
        let (pursuit, attempted) =
            nearest_target.map_or((None, false), |target| self.pursuit(u, target, known));
        let steps = nearest_target.into_iter().flat_map(move |target| {
            self.map.board.edges(u.pos, known).map(move |(step, _)| {
                let delta = target.planar(step) - target.planar(u.pos);
                (step, movement_score(u.hp, delta, pursuit == Some(step)))
            })
        });
        (steps, attempted)
    }

    /// Build this actor's equipment facts at decision time.
    fn capabilities(&self, i: usize, u: Unit) -> BTreeSet<Capability> {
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
        enabled
    }

    /// Generate the current actor's rows and retain or regenerate other actors.
    fn decision_inputs(&self, i: usize, u: Unit) -> Result<Inputs> {
        let (offers, known, routes) = self.opportunities(i, u)?;
        let mut inputs = Inputs {
            enabled: self.capabilities(i, u),
            generated: offers.len(),
            offers,
            known,
            routes,
        };
        #[cfg(test)]
        if self.tactics.full_generation {
            self.generate_other_actors(i, &mut inputs)?;
            return Ok(inputs);
        }
        inputs.enabled.extend(
            self.tactics
                .facts
                .enabled
                .iter()
                .filter(|k| k.0 != i)
                .copied(),
        );
        inputs.offers.extend(
            self.tactics
                .facts
                .offers
                .iter()
                .filter(|r| r.0 != i)
                .copied(),
        );
        Ok(inputs)
    }

    /// Reference path: regenerate every live defender's offers for comparison.
    #[cfg(test)]
    fn generate_other_actors(&self, current: usize, inputs: &mut Inputs) -> Result<()> {
        let others = (4..7)
            .filter(|&actor| actor != current)
            .filter_map(|actor| self.unit(actor).map(|unit| (actor, unit)))
            .filter(|&(actor, _)| self.online(actor));
        for (actor, unit) in others {
            inputs.enabled.extend(self.capabilities(actor, unit));
            let (rows, _, attempts) = self.opportunities(actor, unit)?;
            inputs.generated += rows.len();
            inputs.routes += attempts;
            inputs.offers.extend(rows);
        }
        Ok(())
    }

    /// Rank legal responses by score, breaking ties in deployment and tile order.
    pub(super) fn choose(&mut self, i: usize) -> Result<Intent> { self.choose_where(i, |_| true) }

    /// Replan after arbitration, e.g. exclude a shield's reserved step.
    pub(super) fn choose_where(
        &mut self,
        i: usize,
        allowed: impl Fn(Intent) -> bool,
    ) -> Result<Intent> {
        let u = self.unit(i).ok_or("unknown defender")?;
        if !self.online(i) {
            self.work.input_changes += self.tactics.retract_actor(i)?;
            return Ok(Intent::Wait);
        }
        let Inputs {
            enabled,
            offers,
            known,
            routes,
            generated,
        } = self.decision_inputs(i, u)?;
        let input_changes = self.tactics.input_changes(&enabled, &offers);
        self.tactics.update(enabled, offers)?;
        let goal = self.protect(i).or_else(|| self.goal(i)).unwrap_or(u.pos);
        let mut choices = self
            .tactics
            .candidates(i)
            .filter(|&(_, intent)| allowed(intent))
            .collect::<Vec<_>>();
        choices.sort_by_key(|&(score, intent)| (intent, std::cmp::Reverse(score)));
        choices.dedup_by_key(|(_, intent)| *intent);
        let search = super::planner::Search {
            board: &self.map.board,
            goal,
            occupied: &known,
        };
        let (decision, total, mut call) = search.plan(&choices, (self.budget, self.tape.is_some()));
        call.candidates = choices.len();
        call.routes = routes;
        call.input_changes = input_changes;
        call.generated = generated;
        if let Some(log) = &mut self.tape {
            log.evaluations.push(super::record::Evaluation {
                prefix: log.len() + 1,
                actor: i,
                choices,
                winner: decision,
                total,
                regret: call.regret,
                work: call,
            });
        }
        self.work.accumulate(call);
        Ok(decision)
    }

    /// A disarmed pursuer can follow a detour without entering the target cell.
    fn pursuit(&self, unit: Unit, target: Pos, known: &Cells) -> (Option<Pos>, bool) {
        let fit_to_pursue = unit.drive > 0 && unit.hp > 20;
        if unit.gun > 0 || !fit_to_pursue {
            return (None, false);
        }
        let mut obstacles = known.clone();
        obstacles.remove(&target);
        let step = self
            .map
            .board
            .sample_route(unit.pos, target, &obstacles)
            .and_then(|route| route.steps.get(1).copied())
            .filter(|step| *step != target);
        (step, true)
    }

    /// Generate offers from sightings. Low health favours distance over firing.
    fn opportunities(&self, i: usize, u: Unit) -> Result<(BTreeSet<Row>, super::Cells, usize)> {
        let mut rows = BTreeSet::from([(i, 0, (0, 0, 0), 0)]);
        let visible = self.sightings(u.pos);
        let known = self.obstacles(i, &visible);
        let (support, support_route) = self
            .protect(i)
            .map_or((None, false), |ally| self.approach(u.pos, ally, &known));
        if let Some(Pos(x, y, z)) = support {
            rows.insert((i, 2, (x, y, z), 130));
        }
        if let Some(n) = self.recipient(i) {
            rows.insert((i, 3, (i32::try_from(n)?, 0, 0), 90));
        }
        let (investigation, attempted) = if visible.is_empty() {
            self.investigate(i, u.pos, &known)
        } else {
            (None, false)
        };
        if let Some(Pos(x, y, z)) = investigation {
            rows.insert((i, 2, (x, y, z), 5));
        }
        for &(id, a) in &visible {
            rows.insert((i, 1, (i32::try_from(id)?, 0, 0), 100 - u.pos.planar(a.pos)));
        }
        let (response, pursuit_route) = self.response_steps(u, &visible, &known);
        rows.extend(response.map(|(p, score)| (i, 2, (p.0, p.1, p.2), score)));
        Ok((
            rows,
            known,
            usize::from(attempted) + usize::from(support_route) + usize::from(pursuit_route),
        ))
    }
}

impl Battle {
    /// Opt in to a private decision record, e.g. the shield's first two turns.
    pub fn inspect_decisions(&mut self) { self.tactics.ledger = Some(Box::default()); }

    /// Read only completed selections. A regular player gets no diagnostics.
    pub fn decisions(&self) -> &[Decision] {
        self.tactics.ledger.as_ref().map_or(&[], |l| &l.history)
    }

    /// Capture the net change for one active slot since its last completed decision.
    pub(super) fn decide(&mut self, slot: usize) -> Result<Intent> {
        if self.tactics.ledger.is_none() || !self.online(slot) {
            return self.coordinated(slot);
        }
        let chosen = self.coordinated(slot)?;
        let t = &mut self.tactics;
        if let Some(ledger) = &mut t.ledger {
            let prior = &mut ledger.previous;
            ledger.history.push(Decision {
                turn: self.turn,
                slot,
                gun: t.facts.enabled.contains(&(slot, 1)),
                proposed: Counts::rows(t.facts.offers.iter(), slot),
                admitted: Counts::rows(t.active.iter(), slot),
                added: Counts::rows(t.active.difference(prior), slot),
                removed: Counts::rows(prior.difference(&t.active), slot),
                chosen,
            });
            prior.retain(|row| row.0 != slot);
            prior.extend(t.active.iter().filter(|row| row.0 == slot).copied());
        }
        Ok(chosen)
    }
}

#[cfg(test)]
#[path = "tactics/tests.rs"]
mod tests;
