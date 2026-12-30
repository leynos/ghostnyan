//! Validated orders and phase resolution over Bevy components.

mod attack;
mod phase;
use attack::Weapon;
use bevy_ecs::prelude::{Component, Entity, World};

use super::{
    board::{Cells, Pos, Route},
    combat::{Ballistics, FireControl},
    district::{CREW, District, EXIT, SWITCH},
};
use crate::Result;

#[derive(Component, Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Unit {
    pub pos: Pos,
    pub hp: i32,
    pub heat: i32,
    pub ap: i32,
    pub gun: i32,
    pub drive: i32,
    pub sensor: i32,
    pub reserve: i32,
    pub kit: i32,
    pub cargo: bool,
    pub locked: bool,
    pub rounds: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Status {
    Live,
    Won,
    Lost,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Aim {
    Snap,
    Aimed,
    Rifle,
    Drive,
    Sensor,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Order {
    Walk(Route),
    Shoot {
        target: usize,
        cost: i32,
        chance: i32,
    },
    Select(usize),
    Denied(&'static str),
}
pub(super) const NAMES: [&str; 7] = [
    "ONYX", "SILVER", "COPPER", "INDIGO", "MILITIA", "SHIELD", "LOADER",
];

pub(super) struct Battle {
    pub map: District,
    world: World,
    ids: Vec<Entity>,
    circuit: Ballistics,
    pub turn: i32,
    pub selected: usize,
    pub aim: Aim,
    pub output: Weapon,
    pub rescues: Cells,
    pub status: Status,
    pub smoke: Option<Pos>,
    pub offline: bool,
    pub message: String,
    pub cue: &'static str,
    random: u32,
}

impl Battle {
    /// Spawn four operatives and three defenders for a campaign location.
    pub fn new(map: District) -> Result<Self> {
        let mut world = World::new();
        let ids = CREW
            .into_iter()
            .chain(map.hostiles())
            .enumerate()
            .map(|(i, pos)| {
                world
                    .spawn(Unit {
                        pos,
                        hp: match i {
                            4 => 60,
                            5 => 75,
                            6 => 90,
                            _ => 80,
                        },
                        heat: 0,
                        ap: 100,
                        gun: 24,
                        drive: 24,
                        sensor: 24,
                        reserve: 0,
                        kit: 1,
                        cargo: false,
                        locked: false,
                        rounds: 6,
                    })
                    .id()
            })
            .collect();
        let rescues = if map.id == 1 {
            Cells::from([Pos(-5, 2, 0), Pos(-2, -2, 0)])
        } else {
            Cells::new()
        };
        Ok(Self {
            random: map.seed,
            world,
            ids,
            circuit: Ballistics::new()?,
            map,
            turn: 1,
            selected: 0,
            aim: Aim::Snap,
            output: Weapon::Standard,
            rescues,
            status: Status::Live,
            smoke: None,
            offline: false,
            message: "Secure the gold targets. Bring the package to EXIT.".into(),
            cue: "ready",
        })
    }

    /// Read a squad slot. Dead units remain in the roster.
    pub fn unit(&self, i: usize) -> Option<Unit> {
        self.world.get::<Unit>(*self.ids.get(i)?).copied()
    }

    fn edit(&mut self, i: usize, change: impl FnOnce(&mut Unit)) {
        if let Some(entity) = self.ids.get(i)
            && let Some(mut unit) = self.world.get_mut::<Unit>(*entity)
        {
            change(&mut unit);
        }
    }
    /// Iterate live actors in stable deployment order.
    pub fn living(&self) -> impl Iterator<Item = (usize, Unit)> + '_ {
        (0..self.ids.len()).filter_map(|i| self.unit(i).filter(|u| u.hp > 0).map(|u| (i, u)))
    }
    fn occupied(&self, except: usize) -> Cells {
        self.living()
            .filter(|(i, _)| *i != except)
            .map(|(_, u)| u.pos)
            .collect()
    }

    fn sees(&self, a: Pos, b: Pos) -> bool {
        let range = if self.map.id == 18 { 3 } else { 9 };
        a.planar(b) <= range
            && self.map.board.sight(a, b)
            && self
                .smoke
                .is_none_or(|p| p.2 != b.2 || (p.planar(b) > 1 && p.planar(a) > 1))
    }

    /// Preview without spending AP. Committing always revalidates the same order.
    pub fn preview(&self, p: Pos) -> Order {
        if self.status != Status::Live {
            return Order::Denied("R to replay");
        }
        let Some(actor) = self.unit(self.selected) else {
            return Order::Denied("Choose operative");
        };
        if let Some((i, unit)) = self.living().find(|(_, u)| u.pos == p) {
            return if i < 4 {
                Order::Select(i)
            } else {
                self.attack_preview(actor, i, unit)
            };
        }
        self.walk_preview(actor, p)
    }

    /// Price a route after the target has been ruled out as an occupied unit.
    fn walk_preview(&self, actor: Unit, p: Pos) -> Order {
        match self
            .map
            .board
            .route(actor.pos, p, &self.occupied(self.selected))
            .map(|mut route| {
                if p == SWITCH && !self.offline {
                    route.ap += 40;
                }
                route
            }) {
            None => Order::Denied("Blocked"),
            Some(path) if path.ap > actor.ap - actor.reserve => Order::Denied("Insufficient AP"),
            Some(path) => Order::Walk(path),
        }
    }

    /// Apply a destination click or enemy target.
    pub fn act(&mut self, p: Pos) -> Result<()> {
        let i = self.selected;
        self.cue = "select";
        match self.preview(p) {
            Order::Denied(reason) => self.message = reason.into(),
            Order::Select(id) => self.select(id),
            Order::Walk(route) => {
                self.edit(i, |u| {
                    u.pos = p;
                    u.ap -= route.ap;
                });
                self.message = format!("Moved  /  -{} AP", route.ap);
                self.arrive(p);
            }
            Order::Shoot {
                target,
                cost,
                chance,
            } => {
                let weapon = self.output;
                let (power, heat) = weapon.power();
                self.fire(target, (power, self.aim.armour(target), chance), self.aim)?;
                if weapon == Weapon::Baton {
                    self.cue = "metal";
                }
                self.edit(i, |u| {
                    u.ap -= cost;
                    u.heat += heat;
                    u.locked |= u.heat == 100;
                    u.rounds -= i32::from(weapon != Weapon::Baton);
                });
            }
        }
        Ok(())
    }
    /// Selection never spends AP or advances the random stream.
    pub fn select(&mut self, i: usize) {
        if i < 4 && self.unit(i).is_some_and(|u| u.hp > 0) {
            self.selected = i;
        }
    }
    fn arrive(&mut self, p: Pos) {
        let i = self.selected;
        if self.rescues.remove(&p) {
            self.message = "Resident escorted to safety".into();
            self.cue = "metal";
        }
        if p == self.map.cache && !self.living().any(|(_, u)| u.cargo) {
            self.edit(i, |u| u.cargo = true);
            self.message = "Package secure  /  Return to EXIT".into();
            self.cue = "pickup";
        }
        if p == SWITCH && !self.offline {
            self.offline = true;
            self.message = "Circuit cut  /  Loader offline".into();
            self.cue = "metal";
        }
        if self.is_extracted() {
            self.status = Status::Won;
            self.cue = "clear";
            self.message = "Extraction complete".into();
        }
    }

    /// A carried package and all rescued residents must reach the exit.
    fn is_extracted(&self) -> bool {
        self.rescues.is_empty() && self.living().any(|(_, u)| u.cargo && u.pos == EXIT)
    }

    fn fire(
        &mut self,
        target: usize,
        (power, armour, chance): (i32, i32, i32),
        aim: Aim,
    ) -> Result<()> {
        let next = self
            .random
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        let damage = self.circuit.resolve((
            power,
            armour,
            4,
            chance,
            i32::try_from((next >> 12).rem_euclid(100))?,
        ))?;
        self.random = next;
        self.cue = "shot";
        self.edit(target, |u| {
            let part = aim.pool(u);
            *part = (*part - damage).max(0);
        });
        let name = NAMES.get(target).ok_or("missing target")?;
        self.message = if damage == 0 {
            format!("{name}  /  MISS")
        } else if !matches!(aim, Aim::Snap | Aim::Aimed) {
            format!("{name}  /  {aim:?} hit for {damage}")
        } else {
            format!("{name}  /  -{damage} HP")
        };
        if let Some(pos) = self.fallen_carrier(target) {
            self.map.cache = pos;
            self.edit(target, |v| v.cargo = false);
        }
        Ok(())
    }

    /// Return the dropped package location without changing the dead unit yet.
    fn fallen_carrier(&self, target: usize) -> Option<Pos> {
        self.unit(target)
            .filter(|unit| unit.hp == 0 && unit.cargo)
            .map(|unit| unit.pos)
    }
}

#[cfg(test)]
mod tests;
