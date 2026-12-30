//! Utility orders, reactions and opposing phase.
use super::{Aim, Battle, Command, Intent, Notice, Pos, Rejection, Result, Status, Unit, Utility};

/// The two one-use kit actions that change an operative's own state.
#[derive(Clone, Copy)]
enum Care {
    Vent,
    Heal,
}

impl Care {
    /// Check both unreserved AP and the one-use equipment state.
    const fn ready(self, unit: Unit) -> bool {
        match self {
            Self::Vent => unit.ap - unit.reserve >= 25 && unit.heat > 0 && unit.kit & 2 == 0,
            Self::Heal => unit.ap - unit.reserve >= 25 && unit.hp < 80 && unit.kit & 1 != 0,
        }
    }

    /// Apply the selected kit effect and its common AP price.
    fn apply(self, unit: &mut Unit) {
        unit.ap -= 25;
        match self {
            Self::Vent => {
                unit.heat = (unit.heat - 35).max(0);
                unit.kit |= 2;
            }
            Self::Heal => {
                unit.hp = (unit.hp + 35).min(80);
                unit.kit &= !1;
            }
        }
    }

    /// Return the typed utility represented by this kit action.
    const fn key(self) -> Utility {
        match self {
            Self::Vent => Utility::Vent,
            Self::Heal => Utility::Heal,
        }
    }
}

impl Battle {
    /// Use a utility only when it can change the selected unit's state.
    pub fn utility(&mut self, key: Utility) {
        if self.status != Status::Live {
            return;
        }
        let i = self.selected;
        let Some(u) = self.unit(i) else {
            return;
        };

        let event = match key {
            Utility::Vent => self.care(i, u, Care::Vent),
            Utility::Heal => self.care(i, u, Care::Heal),
            Utility::Reload => self.reload(i, u),
            Utility::Smoke => self.deploy_smoke(i, u),
            Utility::Guard => self.guard(i, u),
        };
        self.emit(event);
        self.checkpoint(Command::Use(i, key));
    }

    /// Use a self-care kit only when it can change the operative.
    fn care(&mut self, i: usize, unit: Unit, action: Care) -> Notice {
        if !action.ready(unit) {
            return Notice::Denied(Rejection::Unavailable);
        }
        self.edit(i, |current| action.apply(current));
        Notice::Use(action.key())
    }

    /// Refill a partly spent magazine with unreserved AP.
    fn reload(&mut self, i: usize, unit: Unit) -> Notice {
        if unit.ap - unit.reserve < 12 || unit.rounds >= 6 {
            return Notice::Denied(Rejection::Unavailable);
        }
        self.edit(i, |current| {
            current.ap -= 12;
            current.rounds = 6;
        });
        Notice::Use(Utility::Reload)
    }

    /// Place one smoke marker at the selected operative's position.
    fn deploy_smoke(&mut self, i: usize, unit: Unit) -> Notice {
        if unit.ap - unit.reserve < 20 || self.smoke.is_some() {
            return Notice::Denied(Rejection::Unavailable);
        }
        self.smoke = Some(unit.pos);
        self.edit(i, |current| current.ap -= 20);
        Notice::Use(Utility::Smoke)
    }

    /// Toggle the short reaction reserve with sufficient total AP.
    fn guard(&mut self, i: usize, unit: Unit) -> Notice {
        if unit.ap < 20 {
            return Notice::Denied(Rejection::Unavailable);
        }
        self.edit(i, |current| {
            current.reserve = if current.reserve == 0 { 20 } else { 0 }
        });
        Notice::Use(Utility::Guard)
    }
    fn prepare(&mut self) {
        for i in 0..4 {
            self.edit(i, |u| {
                let rest = (u.ap - u.reserve).div_euclid(4);
                u.heat = (u.heat - rest).max(0);
                u.ap = 0;
            });
        }
    }
    fn interrupt(&mut self, enemy: usize, pos: Pos) -> Result<()> {
        let shooter = self
            .living()
            .find(|(i, u)| {
                *i < 4
                    && u.reserve >= 20
                    && !u.locked
                    && u.heat <= 82
                    && u.rounds > 0
                    && self.sees(u.pos, pos)
            })
            .map(|(i, _)| i);
        if let Some(i) = shooter {
            self.fire((i, enemy), (32, Aim::Snap.armour(enemy), 70), Aim::Snap)?;
            self.edit(i, |u| {
                u.reserve = 0;
                u.heat += 18;
                u.locked = u.heat == 100;
                u.rounds -= 1;
            });
        }
        Ok(())
    }
    fn choose(&self, i: usize) -> Intent {
        let Some(u) = self.unit(i).filter(|u| u.hp > 0) else {
            return Intent::Wait;
        };
        if i == 6 && self.offline {
            return Intent::Wait;
        }
        let Some((target, actor)) = self.hostile_target(u.pos) else {
            return Intent::Wait;
        };
        if u.gun > 0 && self.sees(u.pos, actor.pos) {
            return Intent::Shoot(target);
        }
        let mut occupied = self.occupied(i);
        occupied.remove(&actor.pos);
        self.map
            .board
            .route(u.pos, actor.pos, &occupied)
            .and_then(|r| r.steps.get(1).copied())
            .filter(|p| *p != actor.pos && u.drive > 0)
            .map_or(Intent::Wait, Intent::Step)
    }

    /// Prefer a visible squad member before the nearest uncertain contact.
    fn hostile_target(&self, pos: Pos) -> Option<(usize, Unit)> {
        self.living()
            .filter(|(id, _)| *id < 4)
            .min_by_key(|(_, actor)| (!self.sees(pos, actor.pos), pos.planar(actor.pos)))
    }

    fn eligible(&self, i: usize, target: usize) -> bool {
        self.unit(i).is_some_and(|u| {
            u.hp > 0
                && u.gun > 0
                && target < 4
                && self
                    .unit(target)
                    .is_some_and(|a| a.hp > 0 && self.sees(u.pos, a.pos))
        })
    }
    pub(super) fn resolve(&mut self, i: usize, intent: Intent) -> Result<()> {
        let u = self.unit(i).ok_or("missing actor")?;
        match intent {
            Intent::Shoot(target) => self.resolve_shot(i, target, u)?,
            Intent::Step(step) => self.resolve_step(i, step, u)?,
            Intent::Wait => {}
        }
        if i == 6 {
            self.finish();
        }
        self.checkpoint(Command::Defender(i, intent));
        Ok(())
    }

    /// A disabled loader and a downed defender cannot execute an intent.
    const fn defender_active(&self, i: usize, unit: Unit) -> bool {
        unit.hp > 0 && (i != 6 || !self.offline)
    }

    /// Interrupt a shot before rechecking whether its target is still legal.
    fn resolve_shot(&mut self, i: usize, target: usize, unit: Unit) -> Result<()> {
        if !self.defender_active(i, unit) || !self.eligible(i, target) {
            return Ok(());
        }
        self.interrupt(i, unit.pos)?;
        if self.eligible(i, target) {
            let chance = if unit.sensor == 0 { 30 } else { 65 };
            self.fire((i, target), (24, 10, chance), Aim::Snap)?;
        }
        Ok(())
    }

    /// Move one legal edge, then allow the prepared squad reaction.
    fn resolve_step(&mut self, i: usize, step: Pos, unit: Unit) -> Result<()> {
        let legal = unit.drive > 0 && self.map.board.can_step(unit.pos, step, &self.occupied(i));
        if !self.defender_active(i, unit) || !legal {
            return Ok(());
        }
        self.edit(i, |enemy| enemy.pos = step);
        self.interrupt(i, step)
    }
    pub(super) fn begin(&mut self) {
        self.prepare();
        self.emit(Notice::Quiet);
        self.checkpoint(Command::End(self.selected));
    }
    /// Resolve one choice at a time so a recording can supply each order.
    pub fn end(&mut self) -> Result<()> {
        if self.status == Status::Live {
            self.begin();
            for i in 4..7 {
                self.resolve(i, self.choose(i))?;
            }
        }
        Ok(())
    }
    fn finish(&mut self) {
        self.smoke = None;
        self.turn += 1;
        for i in 0..4 {
            self.edit(i, |u| {
                u.reserve = 0;
                u.ap = 100;
                u.kit &= !2;
                u.heat = (u.heat - 15).max(0);
                u.locked &= u.heat > 60;
            });
        }
        if self.turn > 10 || !self.living().any(|(id, _)| id < 4) {
            self.status = Status::Lost;
            self.emit(Notice::Loss);
        } else if self.unit(self.selected).is_some_and(|u| u.hp == 0) {
            for i in 0..4 {
                self.select(i);
            }
        }
    }
}
