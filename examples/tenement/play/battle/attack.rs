//! Fire modes and target selection shared by the order ribbon and resolution.
use super::{Aim, Battle, Order, Rejection, Unit, damage};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::play) enum Weapon {
    Quiet,
    Standard,
    Surge,
    Pistol,
    Baton,
}

impl Weapon {
    pub const fn next(self) -> Self {
        match self {
            Self::Quiet => Self::Standard,
            Self::Standard => Self::Surge,
            Self::Surge => Self::Pistol,
            Self::Pistol => Self::Baton,
            Self::Baton => Self::Quiet,
        }
    }
    /// Reverse the output cycle, e.g. one step back from standard selects quiet.
    pub const fn previous(self) -> Self {
        match self {
            Self::Standard => Self::Quiet,
            Self::Surge => Self::Standard,
            Self::Pistol => Self::Surge,
            Self::Baton => Self::Pistol,
            Self::Quiet => Self::Baton,
        }
    }
    pub const fn label(self) -> &'static str {
        match self {
            Self::Quiet => "QUIET",
            Self::Standard => "STANDARD",
            Self::Surge => "SURGE",
            Self::Pistol => "PISTOL",
            Self::Baton => "BATON",
        }
    }
    /// Attack power and heat per use, e.g. a pistol adds no heat.
    pub const fn power(self) -> (i32, i32) {
        match self {
            Self::Quiet => (24, 8),
            Self::Standard => (32, 18),
            Self::Surge => (45, 35),
            Self::Pistol => (19, 0),
            Self::Baton => (38, 0),
        }
    }
}

impl Aim {
    /// Cycle from body shots to equipment and back, e.g. aimed fire precedes rifle targeting.
    pub const fn next(self) -> Self {
        match self {
            Self::Snap => Self::Aimed,
            Self::Aimed => Self::Rifle,
            Self::Rifle => Self::Drive,
            Self::Drive => Self::Sensor,
            Self::Sensor => Self::Snap,
        }
    }

    /// Select a damage pool. Equipment never spills damage into health.
    pub const fn pool(self, unit: &mut Unit) -> &mut i32 {
        match self {
            Self::Rifle => &mut unit.gun,
            Self::Drive => &mut unit.drive,
            Self::Sensor => &mut unit.sensor,
            Self::Snap | Self::Aimed => &mut unit.hp,
        }
    }
    pub const fn armour(self, target: usize) -> i32 {
        match (self, target) {
            (Self::Rifle | Self::Drive | Self::Sensor, _) => 6,
            (_, 5) => 18,
            (_, 6) => 14,
            _ => 10,
        }
    }
}

impl Battle {
    pub(super) fn attack_preview(&self, actor: Unit, target: usize, mut enemy: Unit) -> Order {
        let (cost, bonus) = match self.aim {
            Aim::Snap => (20, 0),
            Aim::Aimed => (30, 15),
            _ => (40, 0),
        };
        let (_, heat) = self.output.power();
        if heat > 0 && (actor.locked || actor.heat + heat > 100) {
            return Order::Denied(Rejection::Hot);
        }
        let contact = self.output == Weapon::Baton;
        if !contact && actor.rounds == 0 {
            return Order::Denied(Rejection::Empty);
        }
        if *self.aim.pool(&mut enemy) == 0 {
            return Order::Denied(Rejection::Broken);
        }
        if actor.ap - actor.reserve < cost {
            return Order::Denied(Rejection::Ap);
        }
        if contact && !self.in_reach(actor.pos, enemy.pos) {
            return Order::Denied(Rejection::Reach);
        }
        if !contact && !self.sees(actor.pos, enemy.pos) {
            return Order::Denied(Rejection::Sight);
        }
        let chance = 70 + bonus - if heat > 0 && actor.heat >= 80 { 10 } else { 0 };
        Order::Shoot {
            target,
            cost,
            chance,
        }
    }

    /// Contact weapons need an open shared side even when an ally sees the target.
    fn in_reach(&self, a: super::Pos, b: super::Pos) -> bool {
        a.planar(b) == 1 && a.2 == b.2 && self.map.board.sight(a, b)
    }

    /// Forecast the damage of a hit using the circuit's armour function.
    pub fn forecast(&self, target: usize) -> i32 {
        damage(self.output.power().0, self.aim.armour(target), 4)
    }
}
