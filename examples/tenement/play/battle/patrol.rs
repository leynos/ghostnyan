//! Named trial rules. A candidate only varies the defenders' attack power.
use super::Weapon;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, serde::Serialize)]
pub(in crate::play) enum Patrol {
    #[default]
    #[serde(rename = "live-v1")]
    Live,
    #[serde(rename = "line-v1")]
    Line,
    #[serde(rename = "heavy-v1")]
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

impl std::str::FromStr for Patrol {
    type Err = &'static str;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "live-v1" => Ok(Self::Live),
            "line-v1" => Ok(Self::Line),
            "heavy-v1" => Ok(Self::Heavy),
            _ => Err("expected live-v1, line-v1 or heavy-v1"),
        }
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
    #[case("live-v1", Patrol::Live, 24)]
    #[case("line-v1", Patrol::Line, 32)]
    #[case("heavy-v1", Patrol::Heavy, 45)]
    fn round_trip(#[case] code: &str, #[case] pack: Patrol, #[case] power: i32) {
        assert_eq!(
            code.parse::<Patrol>().expect("parse named patrol"),
            pack,
            "trial parser must select {code}"
        );
        assert_eq!(
            serde_json::to_value(pack).expect("serialize patrol"),
            code,
            "export must preserve the pack name"
        );
        let mut battle =
            Battle::with_patrol(District::tower(1, 0).expect("generate expanded map"), pack)
                .expect("deploy assigned patrol");
        battle.record();
        battle.begin();
        let guard = battle.unit(4).expect("guard");
        let (target, before) = battle
            .sightings(guard.pos)
            .into_iter()
            .next()
            .expect("no target");
        battle
            .resolve(4, Intent::Shoot(target))
            .expect("resolve enemy action");
        let expected = before.hp - (power - 6);
        let tape = battle.tape.as_ref().expect("no tape");
        let replay = tape.replay().expect("replay the recorded orders");
        assert_eq!(replay.patrol, pack, "a replay must retain {pack:?}");
        assert_eq!(
            replay.unit(target).map(|u| u.hp),
            Some(expected),
            "the guard must hit on seed zero with power {power}"
        );
    }
}
