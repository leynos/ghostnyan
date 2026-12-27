//! Utility orders, reactions and opposing phase.
use super::{Aim, Battle, Command, Intent, Notice, Pos, Rejection, Result, Status, Utility};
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
            Utility::Vent if u.ap - u.reserve >= 25 && u.heat > 0 && u.kit & 2 == 0 => {
                self.edit(i, |v| {
                    v.ap -= 25;
                    v.heat = (v.heat - 35).max(0);
                    v.kit |= 2;
                });
                Notice::Use(key)
            }
            Utility::Heal if u.ap - u.reserve >= 25 && u.hp < 80 && u.kit & 1 != 0 => {
                self.edit(i, |v| {
                    v.ap -= 25;
                    v.hp = (v.hp + 35).min(80);
                    v.kit &= !1;
                });
                Notice::Use(key)
            }
            Utility::Reload if u.ap - u.reserve >= 12 && u.rounds < 6 => {
                self.edit(i, |v| {
                    v.ap -= 12;
                    v.rounds = 6;
                });
                Notice::Use(key)
            }
            Utility::Smoke if u.ap - u.reserve >= 20 && self.smoke.is_none() => {
                self.smoke = Some(u.pos);
                self.edit(i, |v| v.ap -= 20);
                Notice::Use(key)
            }
            Utility::Guard if u.ap >= 20 => {
                self.edit(i, |v| v.reserve = if v.reserve == 0 { 20 } else { 0 });
                Notice::Use(key)
            }
            _ => Notice::Denied(Rejection::Unavailable),
        };
        self.emit(event);
        self.checkpoint(Command::Use(i, key));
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
        let Some((target, actor)) = self
            .living()
            .filter(|(id, _)| *id < 4)
            .min_by_key(|(_, a)| (!self.sees(u.pos, a.pos), u.pos.planar(a.pos)))
        else {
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
        let chance = if u.sensor == 0 { 30 } else { 65 };
        match intent {
            _ if u.hp <= 0 || i == 6 && self.offline => {}
            Intent::Shoot(target) if self.eligible(i, target) => {
                self.interrupt(i, u.pos)?;
                if self.eligible(i, target) {
                    self.fire((i, target), (24, 10, chance), Aim::Snap)?;
                }
            }
            Intent::Step(step)
                if u.drive > 0 && self.map.board.can_step(u.pos, step, &self.occupied(i)) =>
            {
                self.edit(i, |e| e.pos = step);
                self.interrupt(i, step)?;
            }
            _ => {}
        }
        if i == 6 {
            self.finish();
        }
        self.checkpoint(Command::Defender(i, intent));
        Ok(())
    }
    pub(super) fn begin(&mut self) {
        self.prepare();
        self.emit(Notice::Quiet);
        self.checkpoint(Command::End);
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
