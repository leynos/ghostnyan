//! Join available equipment with observer-specific opportunities.

use std::collections::BTreeSet;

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
    facts: Facts,
    active: BTreeSet<Row>,
}

impl Tactics {
    /// Deployment starts without offers or eligible actions.
    pub(super) fn new() -> Result<Self> {
        Ok(Self {
            eligibility: Eligibility::new()?,
            #[cfg(test)]
            scan: false,
            facts: Facts::default(),
            active: BTreeSet::new(),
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

    /// Rank legal responses by score, breaking ties in deployment and tile order.
    pub(super) fn choose(&mut self, i: usize) -> Result<Intent> { self.choose_where(i, |_| true) }

    /// Replan after arbitration, e.g. exclude a shield's reserved step.
    pub(super) fn choose_where(
        &mut self,
        i: usize,
        allowed: impl Fn(Intent) -> bool,
    ) -> Result<Intent> {
        let u = self.unit(i).ok_or("unknown defender")?;
        if u.hp <= 0 {
            return Ok(Intent::Wait);
        }
        if i == 6 && self.offline {
            return Ok(Intent::Wait);
        }
        let mut enabled = self.capabilities(i, u);
        let (mut offers, known, route_attempts) = self.opportunities(i, u)?;
        let generated = offers.len();
        enabled.extend(
            self.tactics
                .facts
                .enabled
                .iter()
                .filter(|k| k.0 != i)
                .copied(),
        );
        offers.extend(
            self.tactics
                .facts
                .offers
                .iter()
                .filter(|r| r.0 != i)
                .copied(),
        );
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
        call.routes = route_attempts;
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
            .route(unit.pos, target, &obstacles)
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

#[cfg(test)]
mod tests {
    //! Check incremental candidates and retreat decisions at health boundaries.

    use proptest::prelude::*;
    use rstest::rstest;

    use super::{BTreeSet, Battle, Facts, Intent, Pos, Result, Tactics};
    use crate::play::district::District;

    /// Isolate one visible target and one guard with configurable retreat means.
    fn exposed_guard(hp: i32, drive: i32) -> Result<Battle> {
        let mut battle = Battle::new(District::generate(1, 0)?)?;
        battle.edit(4, |guard| {
            guard.hp = hp;
            guard.drive = drive;
            guard.pos = Pos(-2, 3, 0);
        });
        for slot in 1..4 {
            battle.edit(slot, |operative| operative.hp = 0);
        }
        Ok(battle)
    }

    #[test]
    fn wounded_guard_retreats_with_a_working_drive() -> Result<()> {
        let mut battle = exposed_guard(20, 24)?;
        let guard = battle.unit(4).ok_or("guard")?;
        let target = battle.unit(0).ok_or("visible target")?;
        let intent = battle.choose(4)?;
        let Intent::Step(next) = intent else {
            return Err(format!("wounded guard must step, chose {intent:?}").into());
        };
        assert!(
            target.pos.planar(next) > target.pos.planar(guard.pos),
            "retreat must increase distance from the visible target"
        );
        Ok(())
    }

    #[rstest]
    #[case::above_wound_threshold(21, 24)]
    #[case::drive_disabled(20, 0)]
    fn guard_shoots_without_retreat_priority(#[case] hp: i32, #[case] drive: i32) -> Result<()> {
        let mut battle = exposed_guard(hp, drive)?;
        assert_eq!(
            battle.choose(4)?,
            Intent::Shoot(0),
            "{hp} HP with drive {drive} should favour the visible shot"
        );
        Ok(())
    }
    #[test]
    fn disarmed_guard_detours_around_a_gap() -> Result<()> {
        let mut battle = exposed_guard(21, 24)?;
        let start = Pos(0, 0, 0);
        let detour = Pos(-1, 0, 0);
        let target = Pos(2, 0, 0);
        battle.edit(4, |guard| {
            guard.pos = start;
            guard.gun = 0;
            guard.sensor = 0;
        });
        battle.edit(0, |unit| unit.pos = target);
        let board = &mut battle.map.board;
        board.cover.clear();
        board.links.clear();
        board.floor = [
            start,
            detour,
            Pos(-1, 1, 0),
            Pos(-1, 2, 0),
            Pos(0, 2, 0),
            Pos(1, 2, 0),
            Pos(2, 2, 0),
            Pos(2, 1, 0),
            target,
        ]
        .into();
        assert_eq!(
            battle.choose(4)?,
            Intent::Step(detour),
            "a visible target across the gap requires a step away first"
        );
        assert_eq!(battle.work.routes, 1, "count the disarmed pursuit route");
        Ok(())
    }

    type Change = (u8, u8, u8, i8, i8, i8);

    fn apply_change(facts: &mut Facts, (actor, kind, operation, x, y, score): Change) {
        let actor = usize::from(actor) + 4;
        let capability = (actor, kind);
        let payload = (i32::from(x), i32::from(y), 0);
        match operation {
            0 => {
                facts.enabled.insert(capability);
            }
            1 => {
                facts.enabled.remove(&capability);
            }
            _ => {
                facts
                    .offers
                    .retain(|row| (row.0, row.1, row.2) != (actor, kind, payload));
                if operation == 2 {
                    facts
                        .offers
                        .insert((actor, kind, payload, i32::from(score)));
                }
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(32))]
        #[test]
        fn incremental_join_matches_fresh_join_after_every_change(
            history in prop::collection::vec(
                (0_u8..3, 0_u8..4, 0_u8..4, -2_i8..3, -2_i8..3, -16_i8..17),
                2..40,
            ),
        ) {
            let mut circuit = Tactics::new().expect("incremental join");
            let mut facts = Facts::default();
            for change in history {
                apply_change(&mut facts, change);
                circuit.update(facts.enabled.clone(), facts.offers.clone()).expect("update");
                let mut fresh = Tactics::new().expect("fresh join");
                fresh.update(facts.enabled.clone(), facts.offers.clone()).expect("fresh update");
                let expected = facts.offers.iter()
                    .filter(|row| facts.enabled.contains(&(row.0, row.1)))
                    .copied().collect::<BTreeSet<_>>();
                prop_assert_eq!(&circuit.active, &fresh.active);
                prop_assert_eq!(&circuit.active, &expected);
            }
        }
    }
}
