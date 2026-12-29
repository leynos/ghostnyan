//! Bind the printed cast to real orders or stationary work at one particular venue.
//! Named occupants always have the same physical registration as in the guide.

use super::{Id, Person, Side, roster};
use crate::{
    Result,
    play::{Pos, battle::Sight, district::RESIDENTS},
};

/// A task is local to one appearance. Carmen is no longer detained in the finale.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::play) enum Duty {
    Line,
    Shield,
    Powered,
    Rescue(Pos),
    Cargo,
    Station(Pos),
}

impl Duty {
    /// Resolve an existing defender, e.g. Vestibule always uses the shield policy.
    pub(in crate::play) const fn slot(self) -> Option<usize> {
        match self {
            Self::Line => Some(4),
            Self::Shield => Some(5),
            Self::Powered => Some(6),
            _ => None,
        }
    }

    /// Report the role available here, e.g. Finch can be recovered in Second Casting.
    pub(in crate::play) const fn label(self, side: Side) -> &'static str {
        match self {
            Self::Line => "LINE PATROL",
            Self::Shield => "SHIELD DUTY",
            Self::Powered => "LINKED PATROL",
            Self::Rescue(_) => "RESCUE",
            Self::Cargo => "RECOVER",
            Self::Station(_) if matches!(side, Side::Enemy) => "STANDBY",
            Self::Station(_) => "ON SITE",
        }
    }

    /// Parse only supported jobs or a complete grid location.
    fn parse(text: &str) -> Result<Self> {
        let [case, tin] = RESIDENTS;
        match text {
            "line" => Ok(Self::Line),
            "shield" => Ok(Self::Shield),
            "power" => Ok(Self::Powered),
            "case" => Ok(Self::Rescue(case)),
            "tin" => Ok(Self::Rescue(tin)),
            "cargo" => Ok(Self::Cargo),
            _ => {
                let mut parts = text.split(',');
                let [Some(x), Some(y), Some(z), None] = std::array::from_fn(|_| parts.next())
                else {
                    return Err(format!("invalid cast coordinates {text}").into());
                };
                Ok(Self::Station(Pos(x.parse()?, y.parse()?, z.parse()?)))
            }
        }
    }

    /// Prevent a slot swap from changing what a visible shield or rescue marker means.
    fn accepts(self, mission: usize, id: Id) -> bool {
        let [case, tin] = RESIDENTS;
        match (mission, id.0) {
            (1, 41) => self == Self::Rescue(case),
            (1, 42) => self == Self::Rescue(tin),
            (16, 59) => self == Self::Cargo,
            (1 | 8, 22) | (_, 26) => self == Self::Shield,
            (_, 21..=24 | 27 | 29 | 30) => self == Self::Line,
            (_, 31 | 35 | 39) => self == Self::Powered,
            _ => matches!(self, Self::Station(_)),
        }
    }
}

/// A roster entry without any current position or observation.
#[derive(Clone, Copy, Debug)]
pub(in crate::play) struct Part {
    pub actor: &'static Person,
    pub duty: Duty,
}

/// The far corner of a body, e.g. the first of nine squares under Bandstand.
#[derive(Clone, Copy, Debug)]
pub(in crate::play) struct Placement {
    pub actor: &'static Person,
    pub at: Pos,
}

impl Placement {
    /// List every support, e.g. a 2 × 1 truck occupies its corner and its +X neighbour.
    pub(in crate::play) fn cells(self) -> impl Iterator<Item = Pos> {
        let [width, rows] = self.actor.span.map(i32::from);
        let Pos(x, y, z) = self.at;
        (x..x + width).flat_map(move |u| (y..y + rows).map(move |v| Pos(u, v, z)))
    }

    /// Test a footprint without interpreting the drawing's overhang as solid terrain.
    pub(in crate::play) fn contains(self, p: Pos) -> bool {
        let [width, rows] = self.actor.span.map(i32::from);
        self.at.2 == p.2
            && (self.at.0..self.at.0 + width).contains(&p.0)
            && (self.at.1..self.at.1 + rows).contains(&p.1)
    }
}

/// Compact comparison battles use the empty deployment and their original cast.
#[derive(Default, Debug)]
pub(in crate::play) struct Deployment(Vec<Part>);

impl Deployment {
    /// Load one independently checked row, e.g. 12 includes both railway workers.
    pub(in crate::play) fn at(mission: usize) -> Result<Self> {
        let expected = roster()?.stage(mission)?;
        let row = include_str!("posts")
            .lines()
            .nth(mission.saturating_sub(1))
            .ok_or("missing field posts")?;
        Self::read(mission, expected, row)
    }

    /// Never silently match the next person in a short or reordered list.
    fn read(mission: usize, expected: &[Id], row: &str) -> Result<Self> {
        let book = roster()?;
        let mut parts = Vec::<Part>::with_capacity(expected.len());
        for token in row.split_whitespace() {
            let (number, text) = token.split_once('=').ok_or("missing cast duty")?;
            let id = Id(number.parse()?);
            let actor = book.person(id)?;
            let duty = Duty::parse(text)?;
            if expected.get(parts.len()) != Some(&id) || !duty.accepts(mission, id) {
                return Err(format!("incorrect cast for operation {mission} at {token}").into());
            }
            if !compatible(&parts, actor, duty) {
                return Err(format!("incompatible combat post {token}").into());
            }
            parts.push(Part { actor, duty });
        }
        if parts.len() != expected.len() {
            return Err(format!("incomplete cast for operation {mission}").into());
        }
        Ok(Self(parts))
    }

    /// Read roles in book order for a briefing, e.g. Desmond precedes Mrs Ortiz.
    pub(in crate::play) fn parts(&self) -> &[Part] { &self.0 }

    /// Look up a named uniform only after the slot is observed, e.g. a shield at five.
    pub(in crate::play) fn defender(&self, slot: usize) -> Option<&'static Person> {
        self.0
            .iter()
            .find(|p| p.duty.slot() == Some(slot))
            .map(|p| p.actor)
    }

    /// Enumerate permanent workstations, e.g. with a visibility test for each.
    pub(in crate::play) fn stations(&self) -> impl Iterator<Item = Placement> + '_ {
        self.0.iter().filter_map(|p| match p.duty {
            Duty::Station(at) => Some(Placement { actor: p.actor, at }),
            _ => None,
        })
    }

    /// Hide a work site when there is no current observation, e.g. in smoke.
    pub(in crate::play) fn observed(&self, sight: &Sight) -> impl Iterator<Item = Placement> {
        let mask = sight.stations;
        self.stations()
            .enumerate()
            .filter_map(move |(n, p)| (mask & (1 << n) != 0).then_some(p))
    }

    /// Pick any support in the same observation, e.g. a handrail behind a crane.
    pub(in crate::play) fn at_station(&self, sight: &Sight, p: Pos) -> Option<Placement> {
        self.observed(sight).find(|post| post.contains(p))
    }

    /// Read only the cast in an observation, including public rescue and recovery goals.
    /// For example, rescuing one tenant keeps the other person's original identity.
    pub(in crate::play) fn visible(&self, sight: &Sight) -> impl Iterator<Item = Placement> {
        let stations = self.observed(sight);
        let (waiting, item) = (sight.residents, sight.cache);
        stations.chain(self.0.iter().filter_map(move |p| {
            let at = match p.duty {
                Duty::Rescue(at) if waiting.contains(&Some(at)) => at,
                Duty::Cargo => item?,
                _ => return None,
            };
            Some(Placement { actor: p.actor, at })
        }))
    }
}

/// A combat post must have one enemy footprint and one occupant per duty.
fn compatible(parts: &[Part], actor: &Person, duty: Duty) -> bool {
    duty.slot().is_none_or(|_| {
        actor.span == [1, 1]
            && actor.side == Side::Enemy
            && !parts.iter().any(|part| part.duty == duty)
    })
}

#[cfg(test)]
mod tests {
    //! Book order, location arity and roles must agree even if all numbers are valid.
    use super::*;

    #[rstest::rstest]
    #[case("41=case 42=tin 21=line 22=shield")]
    #[case("41=case 42=tin 21=line 25=shield")]
    #[case("41=tin 42=case 21=line 22=shield")]
    #[case("41=case 42=tin 21=line")]
    #[case("41=case 42=tin 21=line 22=shield 22=shield")]
    fn reject_a_substitution(#[case] row: &str) {
        let group = roster().expect("guide").stage(1).expect("tenement");
        assert_eq!(
            Deployment::read(1, group, row).is_ok(),
            row == "41=case 42=tin 21=line 22=shield",
            "check every appearance and assigned role in {row}"
        );
    }
}
