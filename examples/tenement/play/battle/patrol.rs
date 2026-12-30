//! Named trial rules. A candidate only varies the defenders' attack power.
use super::Weapon;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(in crate::play) enum Patrol {
    #[default]
    Live,
    Line,
    Heavy,
}

impl Patrol {
    /// Compare the shipped settings and both alternatives in a stable order.
    pub const PACKS: [Self; 3] = [Self::Live, Self::Line, Self::Heavy];

    /// Only borrow the power component, e.g. Line hits for 26 behind ten armour.
    pub const fn power(self) -> i32 {
        match self {
            Self::Live => Weapon::Quiet,
            Self::Line => Weapon::Standard,
            Self::Heavy => Weapon::Surge,
        }
        .power()
        .0
    }
}

#[cfg(test)]
mod tests {
    //! A real guard uses the specified weapon on both live and replay paths.
    use rstest::rstest;

    use super::{
        super::{Battle, District, Intent},
        Patrol,
    };

    #[rstest]
    #[case(Patrol::Live, 24)]
    #[case(Patrol::Line, 32)]
    #[case(Patrol::Heavy, 45)]
    fn combat_power(#[case] pack: Patrol, #[case] power: i32) {
        let mut battle =
            Battle::with_patrol(District::tower(1, 0).expect("test fixture tower"), pack)
                .expect("test fixture with patrol");
        battle.record();
        battle.begin().expect("apply test order");
        let guard = battle.unit(4).expect("guard");
        let (target, before) = battle
            .sightings(guard.pos)
            .into_iter()
            .next()
            .expect("no target");
        battle
            .resolve(4, Intent::Shoot(target))
            .expect("test fixture resolve");
        let expected = before.hp - (power - 6);
        let tape = battle.tape.as_ref().expect("no tape");
        let replay = tape.replay().expect("test fixture replay");
        assert_eq!(replay.patrol, pack, "a replay must retain {pack:?}");
        assert_eq!(
            replay.unit(target).map(|u| u.hp),
            Some(expected),
            "the guard must hit on seed zero with power {power}"
        );
    }
}
