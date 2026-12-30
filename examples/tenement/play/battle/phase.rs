//! Utility orders, reactions and opposing phase.
use super::{Aim, Battle, Pos, Result, Status, Unit};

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

    /// Describe the effect that was actually applied.
    const fn label(self) -> &'static str {
        match self {
            Self::Vent => "Vented",
            Self::Heal => "Medkit used",
        }
    }
}

impl Battle {
    /// Use a utility only when it can change the selected unit's state.
    pub fn utility(&mut self, key: &str) {
        if self.status != Status::Live {
            return;
        }
        let i = self.selected;
        let Some(u) = self.unit(i) else {
            return;
        };
        self.cue = "metal";
        self.message = match key {
            "v" => self.care(i, u, Care::Vent),
            "h" => self.care(i, u, Care::Heal),
            "l" => self.reload(i, u),
            "s" => self.deploy_smoke(i, u),
            "g" => self.guard(i, u),
            _ => "Unavailable",
        }
        .into();
    }

    /// Use one self-care kit only when it can change the operative.
    fn care(&mut self, i: usize, unit: Unit, action: Care) -> &'static str {
        if !action.ready(unit) {
            return "Unavailable";
        }
        self.edit(i, |current| action.apply(current));
        action.label()
    }

    /// Refill a partly spent magazine when enough unreserved AP remains.
    fn reload(&mut self, i: usize, u: Unit) -> &'static str {
        if u.ap - u.reserve < 12 || u.rounds >= 6 {
            return "Unavailable";
        }
        self.edit(i, |v| {
            v.ap -= 12;
            v.rounds = 6;
        });
        "Reloaded"
    }

    /// Place one smoke marker on the selected operative's tile.
    fn deploy_smoke(&mut self, i: usize, u: Unit) -> &'static str {
        if u.ap - u.reserve < 20 || self.smoke.is_some() {
            return "Unavailable";
        }
        self.smoke = Some(u.pos);
        self.edit(i, |v| v.ap -= 20);
        "Smoke deployed"
    }

    /// Toggle the short reaction reserve with sufficient total AP.
    fn guard(&mut self, i: usize, u: Unit) -> &'static str {
        if u.ap < 20 {
            return "Unavailable";
        }
        self.cue = "guard";
        self.edit(i, |v| v.reserve = if v.reserve == 0 { 20 } else { 0 });
        "Cover order changed"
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
            self.fire(enemy, (32, Aim::Snap.armour(enemy), 70), Aim::Snap)?;
            self.edit(i, |u| {
                u.reserve = 0;
                u.heat += 18;
                u.locked = u.heat == 100;
                u.rounds -= 1;
            });
        }
        Ok(())
    }
    fn hostile(&mut self, i: usize) -> Result<()> {
        let Some(u) = self.unit(i).filter(|u| u.hp > 0) else {
            return Ok(());
        };
        if i == 6 && self.offline {
            return Ok(());
        }
        let Some((target, actor)) = self.hostile_target(u.pos) else {
            return Ok(());
        };
        if u.gun > 0 && self.sees(u.pos, actor.pos) {
            self.hostile_fire(i, target, u)?;
        } else if u.drive > 0 {
            self.hostile_advance(i, u.pos, actor.pos)?;
        }
        Ok(())
    }

    /// Prefer a visible squad member before the nearest uncertain contact.
    fn hostile_target(&self, pos: Pos) -> Option<(usize, Unit)> {
        self.living()
            .filter(|(id, _)| *id < 4)
            .min_by_key(|(_, actor)| (!self.sees(pos, actor.pos), pos.planar(actor.pos)))
    }

    /// Resolve one defender shot after a possible prepared reaction.
    fn hostile_fire(&mut self, i: usize, target: usize, unit: Unit) -> Result<()> {
        let chance = if unit.sensor == 0 { 30 } else { 65 };
        self.interrupt(i, unit.pos)?;
        if self.unit(i).is_some_and(|enemy| enemy.hp > 0) {
            self.fire(target, (24, 10, chance), Aim::Snap)?;
        }
        Ok(())
    }

    /// Move only to the next unoccupied route cell, then offer an interrupt.
    fn hostile_advance(&mut self, i: usize, from: Pos, target: Pos) -> Result<()> {
        let mut occupied = self.occupied(i);
        occupied.remove(&target);
        let next_cell = self
            .map
            .board
            .route(from, target, &occupied)
            .and_then(|path| path.steps.get(1).copied())
            .filter(|step| *step != target);
        if let Some(step) = next_cell {
            self.edit(i, |enemy| enemy.pos = step);
            self.interrupt(i, step)?;
        }
        Ok(())
    }
    /// End a turn once, including reactions, cooling and the ten-round deadline.
    pub fn end(&mut self) -> Result<()> {
        if self.status != Status::Live {
            return Ok(());
        }
        self.prepare();
        self.message = "No contact".into();
        for i in 4..7 {
            self.hostile(i)?;
        }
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
            self.cue = "lost";
            self.message = "Extraction failed".into();
        } else if self.unit(self.selected).is_some_and(|u| u.hp == 0) {
            for i in 0..4 {
                self.select(i);
            }
        }
        Ok(())
    }
}
