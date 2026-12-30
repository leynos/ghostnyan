//! Extract one observed exchange from a verified counterfactual for the film editor.
use std::io::Write;

use super::{Game, Outcome, Result, Scenario, Status, prefix};
use crate::play::{
    battle::{Action, Event, Notice, Utility},
    view::Lens,
};

pub(super) struct Branch {
    pub mission: Scenario,
    pub script: String,
    pub slot: usize,
}

impl Branch {
    /// Use a friendly one-based key, e.g. four follows Indigo.
    pub(super) fn at(mission: Scenario, args: &mut impl Iterator<Item = String>) -> Result<Self> {
        let script = args.next().ok_or("missing plan history")?;
        let slot = match args.next().ok_or("missing squad slot")?.parse::<usize>()? {
            key @ 1..=4 => key - 1,
            _ => return Err("choose a friendly slot from one to four".into()),
        };
        Ok(Self {
            mission,
            script,
            slot,
        })
    }

    /// Inspect only the first visible shot by or at the chosen operative.
    fn involves(&self, event: &Event) -> bool {
        let Action::Attack(shot) = event.action else {
            return false;
        };
        shot.origin.is_some_and(|(i, _)| i == self.slot)
            || shot.hit.is_some_and(|(i, ..)| i == self.slot)
    }

    /// Cut to the subject's follow-up at the same position, e.g. a medical kit.
    fn exchange(&self, events: Vec<Event>) -> Result<Vec<Event>> {
        let mut visible = events.into_iter();
        let first = visible
            .find(|e| self.involves(e))
            .ok_or("no visible exchange for that operative")?;
        let centre = first.sight.unit(self.slot).ok_or("missing subject")?.pos;
        let mut selected = vec![first];
        for event in visible {
            if event.sight.unit(self.slot).is_none_or(|u| u.pos != centre) || self.involves(&event)
            {
                break;
            }
            if matches!(
                event.action,
                Action::Handle(i, Notice::Use(Utility::Heal | Utility::Guard)) if i == self.slot
            ) {
                selected.push(event);
            }
        }
        Ok(selected)
    }

    /// Preserve the chosen operative's bearing across the cuts within a phase.
    fn footage(&self) -> Result<(Game, Outcome)> {
        let (mut b, plan) = match self.script.rsplit_once(',') {
            Some((prior, last)) => (prefix(self.mission, prior)?, last.parse::<super::Plan>()?),
            None => (self.mission.deploy()?, self.script.parse::<super::Plan>()?),
        };
        if b.status != Status::Live {
            return Err("phase after terminal outcome".into());
        }
        b.watch();
        plan.play(&mut b)?;
        let result = Outcome::checked(&b)?;
        let events = self.exchange(b.take_events())?;
        let centre = events
            .first()
            .and_then(|e| e.sight.unit(self.slot))
            .ok_or("missing subject")?
            .pos;
        let mut game = Game::city(self.mission.stage, self.mission.seed, false)?;
        game.battle = b;
        game.lens = Lens::Close;
        game.look(centre)?;
        game.playback
            .schedule(events, &game.battle.map.board.partitions, false);
        Ok((game, result))
    }

    /// Emit the same raw frames as city-film for this subject's exchange.
    pub(super) fn film(&self, out: &mut impl Write, clock: &mut impl Write) -> Result<()> {
        let (mut game, result) = self.footage()?;
        for tick in 0..120 {
            let sound = game.tick(tick)?;
            if !game.playback.playing() {
                writeln!(
                    clock,
                    "{tick} verified {} decisions {:?}",
                    result.decisions, result.status
                )?;
                out.flush()?;
                return Ok(());
            }
            if let Some(cue) = sound {
                writeln!(clock, "{tick} cue {cue}")?;
            }
            game.prepare_frame(tick)?;
            out.write_all(game.draw(tick)?.as_raw())?;
        }
        Err("an exchange lasted over four seconds".into())
    }
}

#[cfg(test)]
mod tests {
    //! A subject's treatment and reserve follow the shot on the correct branch.
    use super::{Branch, Notice, Utility};
    use crate::play::{
        motion::Accent,
        trials::{Patrol, Scenario},
    };

    #[test]
    fn camera_stays_with_the_patient() {
        let shot = Branch {
            mission: Scenario {
                stage: 1,
                seed: 0,
                patrol: Patrol::Heavy,
            },
            script: "rush,blackout,cover".into(),
            slot: 3,
        };
        let (mut game, _) = shot.footage().expect("render footage");
        let mut tasks = Vec::new();
        let mut hits = 0;
        while game.playback.playing() {
            game.playback.next();
            let Some(frame) = game.playback.sample() else {
                break;
            };
            match frame.accent {
                Some((Accent::Fire(_, _, true), 0)) => hits += 1,
                Some((Accent::Task(i, Notice::Use(key)), 0)) => {
                    tasks.push((i, key, frame.sight.unit(i).expect("missing patient").hp));
                }
                _ => {}
            }
        }
        assert_eq!(hits, 1, "the insert must contain just Indigo's own shot");
        assert_eq!(
            tasks,
            [(3, Utility::Heal, 2), (3, Utility::Guard, 37)],
            "omit the other operatives' kits and record Indigo's recovery"
        );
    }

    #[test]
    fn film_writes_verification_to_its_clock() {
        let shot = Branch {
            mission: Scenario {
                stage: 1,
                seed: 0,
                patrol: Patrol::Heavy,
            },
            script: "rush,blackout,cover".into(),
            slot: 3,
        };
        let mut clock = Vec::new();
        shot.film(&mut std::io::sink(), &mut clock)
            .expect("test fixture film");
        assert!(
            String::from_utf8(clock)
                .expect("complete fixture operation")
                .contains(" verified "),
            "film must write its verification line to the supplied clock"
        );
    }
}
