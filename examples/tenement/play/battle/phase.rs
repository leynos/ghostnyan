//! Utility orders, reactions and opposing phase.
use super::{Aim, Battle, Pos, Result, Status};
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
            "v" if u.ap - u.reserve >= 25 && u.heat > 0 && u.kit & 2 == 0 => {
                self.edit(i, |v| {
                    v.ap -= 25;
                    v.heat = (v.heat - 35).max(0);
                    v.kit |= 2;
                });
                "Vented"
            }
            "h" if u.ap - u.reserve >= 25 && u.hp < 80 && u.kit & 1 != 0 => {
                self.edit(i, |v| {
                    v.ap -= 25;
                    v.hp = (v.hp + 35).min(80);
                    v.kit &= !1;
                });
                "Medkit used"
            }
            "l" if u.ap - u.reserve >= 12 && u.rounds < 6 => {
                self.edit(i, |v| {
                    v.ap -= 12;
                    v.rounds = 6;
                });
                "Reloaded"
            }
            "s" if u.ap - u.reserve >= 20 && self.smoke.is_none() => {
                self.smoke = Some(u.pos);
                self.edit(i, |v| v.ap -= 20);
                "Smoke deployed"
            }
            "g" if u.ap >= 20 => {
                self.cue = "guard";
                self.edit(i, |v| v.reserve = if v.reserve == 0 { 20 } else { 0 });
                "Cover order changed"
            }
            _ => "Unavailable",
        }
        .into();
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
        let Some((target, actor)) = self
            .living()
            .filter(|(id, _)| *id < 4)
            .min_by_key(|(_, a)| (!self.sees(u.pos, a.pos), u.pos.planar(a.pos)))
        else {
            return Ok(());
        };
        let chance = if u.sensor == 0 { 30 } else { 65 };
        if u.gun > 0 && self.sees(u.pos, actor.pos) {
            self.interrupt(i, u.pos)?;
            if self.unit(i).is_some_and(|e| e.hp > 0) {
                self.fire(target, (24, 10, chance), Aim::Snap)?;
            }
        } else if u.drive > 0 {
            let mut occupied = self.occupied(i);
            occupied.remove(&actor.pos);
            if let Some(path) = self.map.board.route(u.pos, actor.pos, &occupied)
                && let Some(&step) = path.steps.get(1)
                && step != actor.pos
            {
                self.edit(i, |e| e.pos = step);
                self.interrupt(i, step)?;
            }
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
