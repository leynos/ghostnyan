//! Squad strategies share the player's A* planner, visibility and order validators.
use super::{Battle, Result};
use crate::play::{
    battle::{Aim, Order, Status, Unit, Utility, Weapon},
    board::Pos,
    district::{EXIT, SWITCH},
    matches::waypoint,
};

/// One phase of a script. For instance, Blackout sends Silver to the circuit.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Plan {
    Rush,
    Cover,
    Blackout,
}

impl Plan {
    pub const ALL: [Self; 3] = [Self::Rush, Self::Cover, Self::Blackout];

    /// Apply one phase, e.g. after a drop find a new runner before advancing.
    pub fn play(self, b: &mut Battle) -> Result<()> {
        let runner = carrier(b)
            .or_else(|| available(b, [2, 1, 3, 0]))
            .ok_or("no operative")?;
        let rescue = (!b.rescues.is_empty())
            .then(|| available(b, [0, 3, 1, 2]))
            .flatten();
        match self {
            Self::Cover => cover(b, runner, rescue)?,
            Self::Blackout if !b.offline && runner != 1 => advance(b, 1, SWITCH)?,
            Self::Rush | Self::Blackout => (),
        }
        if let Some(i) = rescue {
            for p in b.rescues.clone() {
                advance(b, i, p)?;
            }
        }
        let goal = if carrier(b).is_some() {
            EXIT
        } else {
            b.map.cache
        };
        advance(b, runner, goal)?;
        if b.status == Status::Live {
            self.prepare(b, runner);
            b.end()?;
        }
        Ok(())
    }

    /// Protect a returning runner, then keep one legal response per operative.
    fn prepare(self, b: &mut Battle, runner: usize) {
        for i in 0..4 {
            b.select(i);
            let Some(u) = b.unit(i).filter(|a| a.hp > 0 && a.ap >= 20) else {
                continue;
            };
            if self == Self::Blackout && i == runner && b.smoke.is_none() {
                b.utility(Utility::Smoke);
                continue;
            }
            if self == Self::Cover && u.ap >= 45 && u.hp <= 50 && u.kit & 1 != 0 {
                b.utility(Utility::Heal);
            }
            if ready(u) {
                b.utility(Utility::Guard);
            }
        }
    }
}

impl std::str::FromStr for Plan {
    type Err = &'static str;
    fn from_str(name: &str) -> std::result::Result<Self, Self::Err> {
        match name {
            "rush" => Ok(Self::Rush),
            "cover" => Ok(Self::Cover),
            "blackout" => Ok(Self::Blackout),
            _ => Err("expected rush, cover or blackout"),
        }
    }
}

/// A guard with an empty magazine or a hot rig should rest instead.
const fn ready(u: Unit) -> bool { u.rounds > 0 && !u.locked && u.heat <= 82 && u.reserve == 0 }

/// Use living friendly slots only. Hidden enemies never influence assignments.
fn available(b: &Battle, order: [usize; 4]) -> Option<usize> {
    order
        .into_iter()
        .find(|&i| b.unit(i).is_some_and(|u| u.hp > 0))
}

/// A lost carrier drops the package and ceases to be observed.
fn carrier(b: &Battle) -> Option<usize> {
    b.observed()
        .find(|(i, u)| *i < 4 && u.cargo)
        .map(|(i, _)| i)
}

/// Spare operatives each attempt one visible component shot before the dash.
fn cover(b: &mut Battle, runner: usize, rescue: Option<usize>) -> Result<()> {
    for i in [3, 1, 0, 2] {
        if i == runner || Some(i) == rescue || b.unit(i).is_none_or(|u| u.hp <= 0) {
            continue;
        }
        b.select(i);
        b.output = Weapon::Surge;
        b.aim = Aim::Rifle;
        let target = b
            .observed()
            .filter(|(slot, _)| *slot >= 4)
            .map(|(_, unit)| unit.pos)
            .find(|&p| matches!(b.preview(p), Order::Shoot { .. }));
        if let Some(p) = target {
            b.act(p)?;
        }
    }
    Ok(())
}

/// Reobserve every few cells and before committing to a different storey.
fn advance(b: &mut Battle, slot: usize, goal: Pos) -> Result<()> {
    b.select(slot);
    if b.selected != slot || b.status != Status::Live {
        return Ok(());
    }
    // Every successful move costs at least four of the available hundred AP.
    for _ in 0..25 {
        if b.unit(slot)
            .is_none_or(|u| u.hp <= 0 || u.ap < 4 || u.pos == goal)
        {
            break;
        }
        let Some(next) = waypoint(b, goal) else {
            if b.observed().any(|(i, u)| i >= 4 && u.pos == goal) {
                free_objective(b, goal)?;
            }
            break;
        };
        if b.act(next)?.is_none() || b.status != Status::Live {
            break;
        }
    }
    Ok(())
}

/// Shoot only when the occupied objective is still visible to the selected unit.
fn free_objective(b: &mut Battle, goal: Pos) -> Result<()> {
    if b.unit(b.selected)
        .is_some_and(|u| u.rounds == 0 && u.ap >= 42)
    {
        b.utility(Utility::Reload);
    }
    b.aim = Aim::Aimed;
    b.output = Weapon::Surge;
    if matches!(b.preview(goal), Order::Shoot { .. }) {
        b.act(goal)?;
    }
    Ok(())
}
