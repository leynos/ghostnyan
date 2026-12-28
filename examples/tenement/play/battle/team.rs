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
            && shield.pos.planar(guard.pos) > 1)
            .then_some(guard.pos)
    }

    fn bid(&self, i: usize) -> Bid {
        Bid {
            support: self.protect(i).is_some(),
            priority: std::cmp::Reverse(i),
        }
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
        for other in i + 1..7 {
            if let Intent::Step(q) = self.choose(other)? {
                claims.submit(q, self.bid(other));
            }
        }
        if claims.owns(i, p) {
            return Ok(first);
        }
        Ok(self
            .tactics
            .candidates(i)
            .filter(|(_, intent)| match intent {
                Intent::Step(q) => !claims.0.contains_key(q),
                _ => true,
            })
            .max_by_key(|(score, intent)| (*score, std::cmp::Reverse(*intent)))
            .map_or(Intent::Wait, |(_, intent)| intent))
    }
}

#[cfg(test)]
mod tests {
    //! Verify that proposal order cannot change a claim.
    use proptest::prelude::*;

    use super::{Bid, Claims, Pos};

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
