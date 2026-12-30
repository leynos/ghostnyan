//! Allocate exclusive steps for the remaining slots in one decision.
//! The grant expires at commitment. Physical occupancy carries forward.
use std::collections::BTreeMap;

use super::{Battle, Intent, Pos, Result};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Bid {
    support: bool,
    priority: std::cmp::Reverse<usize>,
}

#[derive(Default)]
struct Claims(BTreeMap<Pos, Bid>);

impl Claims {
    fn submit(&mut self, p: Pos, bid: Bid) {
        let old = self.0.entry(p).or_insert(bid);
        *old = (*old).max(bid);
    }

    fn owns(&self, i: usize, p: Pos) -> bool { self.0.get(&p).is_some_and(|b| b.priority.0 == i) }
}

impl Battle {
    /// A mobile shield closes the gap to an injured rifle guard.
    pub(super) fn protect(&self, i: usize) -> Option<Pos> {
        if i != 5 || self.offline {
            return None;
        }
        let shield = self.unit(i)?;
        let guard = self.unit(4)?;
        (guard.hp > 0
            && guard.hp <= 20
            && shield.drive > 0
            && shield.hp > 0
            && (shield.pos.2 != guard.pos.2 || shield.pos.planar(guard.pos) > 1))
            .then_some(guard.pos)
    }

    fn bid(&self, i: usize) -> Bid {
        Bid {
            support: self.protect(i).is_some(),
            priority: std::cmp::Reverse(i),
        }
    }

    /// Reserve only an ally's chosen support step, without sharing its contact.
    fn reserve_support(&mut self, i: usize, claims: &mut Claims) -> Result<()> {
        for other in i + 1..7 {
            let (Some(ally), Some(shield)) = (self.protect(other), self.unit(other)) else {
                continue;
            };
            let proposal = self.choose(other)?;
            let Intent::Step(proposed) = proposal else {
                continue;
            };
            let occupied = self.obstacles(other, &[]);
            let (step, attempted) = self.approach(shield.pos, ally, &occupied);
            self.work.routes += usize::from(attempted);
            if step == Some(proposed) {
                claims.submit(proposed, self.bid(other));
            }
        }
        Ok(())
    }

    /// Recompute from current evidence after each commitment or cancellation.
    pub(super) fn coordinated(&mut self, i: usize) -> Result<Intent> {
        let first = self.choose(i)?;
        let Intent::Step(p) = first else {
            return Ok(first);
        };
        if self.offline {
            return Ok(first);
        }
        let mut claims = Claims::default();
        claims.submit(p, self.bid(i));
        self.reserve_support(i, &mut claims)?;
        if claims.owns(i, p) {
            return Ok(first);
        }
        self.choose_where(i, |intent| match intent {
            Intent::Step(q) => !claims.0.contains_key(&q),
            _ => true,
        })
    }
}

#[cfg(test)]
mod tests {
    //! Verify that proposal order cannot change a claim.
    use proptest::prelude::*;
    use rstest::rstest;

    use super::{Battle, Bid, Claims, Intent, Pos};
    use crate::play::district::District;

    #[rstest]
    #[case::dead(0, false)]
    #[case::barely_alive(1, true)]
    #[case::critical_limit(20, true)]
    #[case::above_limit(21, false)]
    fn protection_requires_a_living_critical_guard(#[case] hp: i32, #[case] expected: bool) {
        let mut battle = Battle::new(District::generate(1, 0).expect("test fixture generate"))
            .expect("test fixture new");
        let guard = Pos(1, 0, 0);
        battle.edit(4, |unit| {
            unit.hp = hp;
            unit.pos = guard;
        });
        battle.edit(5, |unit| unit.pos = Pos(3, 0, 0));
        assert_eq!(
            battle.protect(5),
            expected.then_some(guard),
            "shield support requires a living guard at or below 20 HP"
        );
        assert_eq!(battle.protect(4), None, "only the shield can protect");
    }

    #[rstest]
    #[case::available(false, 75, 24, true)]
    #[case::offline(true, 75, 24, false)]
    #[case::dead_shield(false, 0, 24, false)]
    #[case::broken_drive(false, 75, 0, false)]
    #[case::minimum_positive(false, 1, 1, true)]
    fn protection_requires_a_mobile_living_shield(
        #[case] offline: bool,
        #[case] hp: i32,
        #[case] drive: i32,
        #[case] expected: bool,
    ) {
        let mut battle = Battle::new(District::generate(1, 0).expect("test fixture generate"))
            .expect("test fixture new");
        let guard = Pos(1, 0, 0);
        battle.edit(4, |unit| {
            unit.hp = 20;
            unit.pos = guard;
        });
        battle.edit(5, |unit| {
            unit.hp = hp;
            unit.drive = drive;
            unit.pos = Pos(3, 0, 0);
        });
        battle.offline = offline;
        assert_eq!(
            battle.protect(5),
            expected.then_some(guard),
            "shield support requires power, health, drive and separation"
        );
    }

    #[test]
    fn adjacent_shield_has_no_gap_to_close() {
        let mut battle = Battle::new(District::generate(1, 0).expect("test fixture generate"))
            .expect("test fixture new");
        battle.edit(4, |unit| {
            unit.hp = 20;
            unit.pos = Pos(1, 0, 0);
        });
        battle.edit(5, |unit| unit.pos = Pos(2, 0, 0));
        assert_eq!(
            battle.protect(5),
            None,
            "adjacent shield has no approach to close"
        );
    }

    #[test]
    fn guard_keeps_step_when_shield_does_not_bid_for_it() {
        let mut battle = Battle::new(District::generate(1, 0).expect("test fixture generate"))
            .expect("test fixture new");
        battle.map.board.floor = [
            Pos(0, 0, 0),
            Pos(1, 0, 0),
            Pos(2, 0, 0),
            Pos(3, 0, 0),
            Pos(2, -1, 0),
            Pos(3, -1, 0),
        ]
        .into();
        battle.map.board.cover.clear();
        battle.map.board.links.clear();
        for slot in [1, 2, 3, 6] {
            battle.edit(slot, |unit| unit.hp = 0);
        }
        battle.edit(0, |unit| unit.pos = Pos(0, 0, 0));
        battle.edit(4, |unit| {
            unit.pos = Pos(1, 0, 0);
            unit.hp = 15;
        });
        battle.edit(5, |unit| {
            unit.pos = Pos(3, 0, 0);
            unit.gun = 0;
        });
        battle.budget = 1;
        battle.begin().expect("apply test order");
        let shield_bid = battle.choose(5).expect("test fixture choose");
        assert_ne!(
            shield_bid,
            Intent::Step(Pos(2, 0, 0)),
            "budget one omits support"
        );
        let guard = battle.coordinated(4).expect("test fixture coordinated");
        assert_eq!(guard, Intent::Step(Pos(2, 0, 0)), "guard retains retreat");
        battle.resolve(4, guard).expect("test fixture resolve");
        let shield = battle.coordinated(5).expect("test fixture coordinated");
        assert_ne!(
            shield,
            Intent::Step(Pos(2, 0, 0)),
            "shield cannot claim retreat"
        );
    }

    proptest! {
        #[test]
        fn grants_do_not_depend_on_arrival(order in any::<[u8;3]>(), support in any::<bool>()){
            let p=Pos(1,1,0);
            let mut slots=[4_usize,5,6];
            slots.sort_by_key(|i|order.get(*i-4).expect("priority per defender"));
            let mut grants=Claims::default();
            for i in slots{
                grants.submit(p,Bid{support:support && i==5,priority:std::cmp::Reverse(i)});
            }
            prop_assert_eq!(slots.into_iter().filter(|&i|grants.owns(i,p)).count(),1);
            let winner=if support{5}else{4};prop_assert!(grants.owns(winner,p),"priority must decide the winner");
        }
    }
}
