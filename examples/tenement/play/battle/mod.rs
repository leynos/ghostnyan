//! Validated orders and phase resolution over Bevy components.

mod attack;
#[cfg(test)]
mod cursor;

mod patrol;
mod phase;
pub(super) use attack::Weapon;
use bevy_ecs::prelude::{Component, Entity, World};
pub(super) use patrol::Patrol;

use super::{
    board::{Cells, Pos, Route},
    combat::{Ballistics, FireControl},
    district::{CREW, District, EXIT, SWITCH},
};
use crate::Result;

mod intel;
mod model;
mod planner;
mod record;
mod tactics;
mod team;
mod witness;
pub(super) use model::{Aim, Intent, Notice, Order, Rejection, Side, Status, Unit, Utility};
use record::Command;
pub(in crate::play) use record::{CapBlock, PolicyIdentity, Terminal};
pub(super) use record::{Decision, Tape, survey::Events};
pub(super) use witness::{Action, Event, Exchange, Sight};

#[derive(Component)]
struct Actor(Unit);

pub(super) const NAMES: [&str; 7] = [
    "ONYX", "SILVER", "COPPER", "INDIGO", "MILITIA", "SHIELD", "LOADER",
];

pub(super) struct Battle {
    pub map: District,
    pub patrol: Patrol,
    world: World,
    ids: Vec<Entity>,
    circuit: Ballistics,
    tactics: tactics::Tactics,
    pub turn: i32,
    pub selected: usize,
    pub aim: Aim,
    pub output: Weapon,
    pub rescues: Cells,
    pub defender: Option<usize>,
    pub status: Status,
    pub smoke: Option<Pos>,
    pub offline: bool,
    pub notice: Notice,
    pub cue: &'static str,
    pub tape: Option<Tape>,
    observations: Option<Vec<Event>>,
    contacts: [Option<intel::Contact>; 7],
    seen: Cells,
    pub budget: usize,
    pub work: planner::Work,
    random: u32,
}

impl Battle {
    /// Classify a roster slot by the deployment boundary used to build it.
    pub const fn side(i: usize) -> Side {
        if i < CREW.len() {
            Side::Crew
        } else {
            Side::Defender
        }
    }
    /// Spawn four operatives and three defenders for a campaign location.
    pub fn new(map: District) -> Result<Self> { Self::with_patrol(map, Patrol::Live) }

    /// Deploy with explicit hostile power, e.g. the line patrol in a review.
    pub fn with_patrol(map: District, patrol: Patrol) -> Result<Self> {
        Self::with_tactics(map, patrol, tactics::Tactics::new()?)
    }

    /// Select a relation evaluator before deployment builds its first facts.
    fn with_tactics(map: District, patrol: Patrol, tactics: tactics::Tactics) -> Result<Self> {
        let mut world = World::new();
        let ids = map
            .crew
            .into_iter()
            .chain(map.hostiles())
            .enumerate()
            .map(|(i, pos)| {
                world
                    .spawn(Actor(Unit {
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
                    }))
                    .id()
            })
            .collect();
        let rescues = if map.id == 1 {
            Cells::from([Pos(-5, 2, 0), Pos(-2, -2, 0)])
        } else {
            Cells::new()
        };
        let mut battle = Self {
            contacts: [None; 7],
            seen: Cells::new(),
            budget: 9,
            work: planner::Work::default(),
            random: map.seed,
            world,
            ids,
            circuit: Ballistics::new()?,
            tactics,
            map,
            patrol,
            turn: 1,
            selected: 0,
            aim: Aim::Snap,
            output: Weapon::Standard,
            rescues,
            defender: None,
            status: Status::Live,
            smoke: None,
            offline: false,
            notice: Notice::Ready,
            cue: "ready",
            tape: None,
            observations: None,
        };
        battle.refresh_candidates()?;
        Ok(battle)
    }

    /// Read a squad slot. Dead units remain in the roster.
    pub fn unit(&self, i: usize) -> Option<Unit> {
        self.world.get::<Actor>(*self.ids.get(i)?).map(|a| a.0)
    }

    fn edit(&mut self, i: usize, change: impl FnOnce(&mut Unit)) {
        if let Some(entity) = self.ids.get(i)
            && let Some(mut unit) = self.world.get_mut::<Actor>(*entity)
        {
            change(&mut unit.0);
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

    /// Sight between known tiles, e.g. stop a route before a blind corner.
    pub(super) fn sees(&self, a: Pos, b: Pos) -> bool {
        let range = if self.map.id == 18 { 3 } else { 9 };
        a.planar(b) <= range
            && self.map.board.sight(a, b)
            && self
                .smoke
                .is_none_or(|p| p.2 != b.2 || (p.planar(b) > 1 && p.planar(a) > 1))
    }

    /// Preview without spending AP. Committing always revalidates the same order.
    pub fn preview(&self, p: Pos) -> Order {
        if self.status != Status::Live || self.defender.is_some() {
            return Order::Denied(Rejection::Ended);
        }
        let Some(actor) = self.unit(self.selected) else {
            return Order::Denied(Rejection::Actor);
        };
        if let Some((i, unit)) = self.observed().find(|(_, u)| u.pos == p) {
            return if i < 4 {
                Order::Select(i)
            } else {
                self.attack_preview(actor, i, unit)
            };
        }
        self.walk_preview(actor, p)
    }

    /// Price movement after occupied unit targets have been handled.
    fn walk_preview(&self, actor: Unit, p: Pos) -> Order {
        match self
            .map
            .board
            .sample_route(actor.pos, p, &self.known(self.selected))
            .map(|mut route| {
                if p == SWITCH && !self.offline {
                    route.ap += 40;
                }
                route
            }) {
            None => Order::Denied(Rejection::Blocked),
            Some(path) if path.ap > actor.ap - actor.reserve => Order::Denied(Rejection::Ap),
            Some(path) => Order::Walk(path),
        }
    }

    /// Apply a destination click or enemy target.
    pub fn act(&mut self, p: Pos) -> Result<Option<Route>> {
        let i = self.selected;
        let command = Command::Target(i, p, self.aim, self.output);
        match self.preview(p) {
            Order::Denied(reason) => self.emit(Notice::Denied(reason)),
            Order::Select(id) => {
                self.select(id);
                self.cue = "select";
            }
            Order::Walk(route) if !self.clear(&route) => {
                self.emit(Notice::Denied(Rejection::Blocked));
            }
            Order::Walk(route) => {
                let sights = self.cross_route(i, &route.steps)?;
                self.travelled(i, &route.steps, sights);
                self.edit(i, |u| u.ap -= route.ap);
                self.emit(Notice::Moved(route.ap));
                let arrival = self.observing();
                self.arrive(p);
                self.refresh_candidates()?;
                self.handling(arrival.as_ref(), self.notice);
                self.checkpoint(command);
                return Ok(Some(route));
            }
            Order::Shoot {
                target,
                cost,
                chance,
            } => {
                let weapon = self.output;
                let (power, heat) = weapon.power();
                self.fire(
                    (i, target),
                    (power, self.aim.armour(target), chance),
                    self.aim,
                )?;
                if !matches!(weapon, Weapon::Baton | Weapon::Quiet)
                    && let Some(actor) = self.unit(i)
                {
                    self.noise(actor.pos);
                }
                if weapon == Weapon::Baton {
                    self.baton_feedback();
                }
                self.edit(i, |u| {
                    u.ap -= cost;
                    u.heat += heat;
                    u.locked |= u.heat == 100;
                    u.rounds -= i32::from(weapon != Weapon::Baton);
                });
                self.refresh_candidates()?;
            }
        }
        self.checkpoint(command);
        Ok(None)
    }

    /// Advance a validated route while retaining observations only for watchers.
    fn cross_route(&mut self, slot: usize, path: &[Pos]) -> Result<Option<Vec<Sight>>> {
        let mut sights = self.observing().map(|sight| vec![sight]);
        self.observe();
        self.remember();
        for &step in path.iter().skip(1) {
            self.edit(slot, |unit| unit.pos = step);
            self.remember();
            self.observe();
            self.refresh_candidates()?;
            if let Some(history) = &mut sights {
                history.push(self.sight());
            }
        }
        Ok(sights)
    }
    /// Selection never spends AP or advances the random stream.
    pub fn select(&mut self, i: usize) {
        if i < 4 && self.unit(i).is_some_and(|u| u.hp > 0) {
            self.selected = i;
        }
    }
    /// Preserve a package drop while distinguishing a missed swing from a hit.
    fn baton_feedback(&mut self) {
        if let Notice::Fire { damage, .. } = self.notice {
            self.emit(if damage > 0 {
                Notice::Strike
            } else {
                Notice::Swing
            });
        }
    }

    fn arrive(&mut self, p: Pos) {
        let i = self.selected;
        if self.rescues.remove(&p) {
            self.emit(Notice::Rescue);
        }
        if p == self.map.cache && !self.living().any(|(_, u)| u.cargo) {
            self.edit(i, |u| u.cargo = true);
            self.emit(Notice::Pickup);
        }
        if p == SWITCH && !self.offline {
            self.offline = true;
            self.emit(Notice::Offline);
            self.observe();
        }
        if self.is_extracted() {
            self.status = Status::Won;
            self.emit(Notice::Win);
        }
    }

    /// A carried package and all rescued residents must reach the exit.
    fn is_extracted(&self) -> bool {
        self.rescues.is_empty()
            && self
                .living()
                .any(|(_, unit)| unit.cargo && unit.pos == EXIT)
    }

    fn fire(
        &mut self,
        (actor, target): (usize, usize),
        (power, armour, chance): (i32, i32, i32),
        aim: Aim,
    ) -> Result<()> {
        let next = self
            .random
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        let roll = i32::try_from((next >> 12).rem_euclid(100))?;
        let damage = self.circuit.resolve((power, armour, 4, chance, roll))?;
        self.random = next;
        self.firing((actor, target), aim, damage);

        self.edit(target, |u| {
            let part = aim.pool(u);
            *part = (*part - damage).max(0);
        });
        self.emit(Notice::Fire {
            actor,
            target,
            aim,
            damage,
            roll,
        });
        if let Some(dead) = self.unit(target).filter(|u| u.hp == 0) {
            self.seen.remove(&dead.pos);
        }
        if let Some(pos) = self.fallen_carrier(target) {
            self.map.cache = pos;
            self.emit(Notice::Drop);
            self.edit(target, |v| v.cargo = false);
        }
        self.observe();
        self.refresh_candidates()?;
        Ok(())
    }

    /// Return a dropped package location before clearing the fallen carrier.
    fn fallen_carrier(&self, target: usize) -> Option<Pos> {
        self.unit(target)
            .filter(|unit| unit.hp == 0 && unit.cargo)
            .map(|unit| unit.pos)
    }
}

#[cfg(test)]
mod perception_tests;
#[cfg(test)]
mod tests;

#[cfg(test)]
mod assessment;

#[cfg(test)]
mod knowledge;

#[cfg(test)]
mod baton_tests;

#[cfg(test)]
mod radio_tests;
