//! Join available equipment with observer-specific opportunities.

use std::collections::BTreeSet;

use super::{
    super::combat::{ActionJoin, Capability, Eligibility, Facts, Row},
    Battle,
    Intent,
    Pos,
    Result,
    Unit,
};

pub(super) struct Tactics {
    eligibility: Eligibility,
    facts: Facts,
    active: BTreeSet<Row>,
}

impl Tactics {
    /// Deployment starts without offers or eligible actions.
    pub(super) fn new() -> Result<Self> {
        Ok(Self {
            eligibility: Eligibility::new()?,
            facts: Facts::default(),
            active: BTreeSet::new(),
        })
    }

    /// Keep the last successful inputs for the next observer.
    fn update(&mut self, enabled: BTreeSet<Capability>, offers: BTreeSet<Row>) -> Result<()> {
        let next = Facts { enabled, offers };
        self.eligibility
            .update(&self.facts, &next, &mut self.active)?;
        self.facts = next;
        Ok(())
    }

    fn candidates(&self, i: usize) -> impl Iterator<Item = (i32, Intent)> + '_ {
        self.active
            .iter()
            .filter(move |r| r.0 == i)
            .map(|&(_, kind, (x, y, z), score)| {
                let intent = match kind {
                    1 => Intent::Shoot(usize::try_from(x).unwrap_or_default()),
                    2 => Intent::Step(Pos(x, y, z)),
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
        if u.hp <= 0 {
            return Ok(Intent::Wait);
        }
        if i == 6 && self.offline {
            return Ok(Intent::Wait);
        }
        let mut enabled = BTreeSet::from([(i, 0)]);
        if u.gun > 0 {
            enabled.insert((i, 1));
        }
        if u.drive > 0 {
            enabled.insert((i, 2));
        }
        let mut offers = self.opportunities(i, u)?;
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
        self.tactics.update(enabled, offers)?;
        Ok(self
            .tactics
            .candidates(i)
            .max_by_key(|(score, intent)| (*score, std::cmp::Reverse(*intent)))
            .map_or(Intent::Wait, |(_, intent)| intent))
    }

    /// Generate offers from sightings. Low health favours distance over firing.
    fn opportunities(&self, i: usize, u: Unit) -> Result<BTreeSet<Row>> {
        let mut rows = BTreeSet::from([(i, 0, (0, 0, 0), 0)]);
        let visible = self
            .living()
            .filter(|(id, a)| *id < 4 && self.sees(u.pos, a.pos))
            .collect::<Vec<_>>();
        for &(id, a) in &visible {
            rows.insert((i, 1, (i32::try_from(id)?, 0, 0), 100 - u.pos.planar(a.pos)));
        }
        if let Some((_, target)) = visible.iter().min_by_key(|(_, a)| u.pos.planar(a.pos)) {
            let known = self
                .living()
                .filter(|(id, a)| *id != i && (*id >= 4 || self.sees(u.pos, a.pos)))
                .map(|(_, a)| a.pos)
                .collect();
            for (step, _) in self.map.board.edges(u.pos, &known) {
                let delta = target.pos.planar(step) - target.pos.planar(u.pos);
                let score = movement_score(u.hp, delta);
                rows.insert((i, 2, (step.0, step.1, step.2), score));
            }
        }
        Ok(rows)
    }
}

#[cfg(test)]
mod tests {
    //! Check incremental candidates and retreat decisions at health boundaries.

    use proptest::prelude::*;
    use rstest::rstest;

    use super::{BTreeSet, Battle, Intent, Pos, Result, Tactics};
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
