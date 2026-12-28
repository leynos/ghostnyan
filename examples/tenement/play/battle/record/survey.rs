//! Score recorded events and check physical and resource invariants after every order.
use super::{Cells, Command, Frame, Notice, Result, Status, Tape};
use crate::play::{battle::Rejection, district::EXIT};

#[derive(Clone, Debug, Default, Eq, Hash, PartialEq, serde::Serialize)]
pub(in crate::play) struct Events {
    squad_shots: usize,
    responses: usize,
    hostile_shots: usize,
    blocked: usize,
    recovered: usize,
    drops: usize,
    rescues: usize,
}

impl Events {
    /// Reacting during a defender's order spends a different pool from an active shot.
    const fn observe(&mut self, command: Command, event: Notice) {
        match event {
            Notice::Fire { actor: 4.., .. } => self.hostile_shots += 1,
            Notice::Fire { .. } if matches!(command, Command::Defender(..)) => self.responses += 1,
            Notice::Fire { .. } => self.squad_shots += 1,
            Notice::Denied(Rejection::Blocked) => self.blocked += 1,
            Notice::Pickup => self.recovered += 1,
            Notice::Drop => self.drops += 1,
            Notice::Rescue => self.rescues += 1,
            _ => (),
        }
    }
}

impl Frame {
    /// Each committed position must be on a floor and unique among living units.
    fn check(&self, floor: &Cells) -> Result<()> {
        let mut occupied = Cells::new();
        let mut courier = None;
        for (slot, unit) in self.units.iter().enumerate() {
            let u = unit.ok_or("missing deployment slot")?;
            if !floor.contains(&u.pos) || u.hp > 0 && !occupied.insert(u.pos) {
                return Err(format!("invalid occupancy for {slot} at {:?}", u.pos).into());
            }
            if slot < 4 && self.defender.is_some() && u.ap != 0 {
                return Err("available player points during opposing phase".into());
            }
            let reserved = if self.defender.is_some() {
                0..=20
            } else {
                0..=u.ap
            };
            if !(0..=100).contains(&u.ap)
                || !reserved.contains(&u.reserve)
                || !matches!(u.reserve, 0 | 20)
                || !(0..=100).contains(&u.heat)
                || !(0..=6).contains(&u.rounds)
                || u.hp < 0
            {
                return Err(format!("invalid resources for {slot}: {u:?}").into());
            }
            if !u.cargo {
                continue;
            }
            if u.hp == 0 || slot >= 4 || courier.is_some() {
                return Err("invalid package ownership".into());
            }
            courier = Some(u.pos);
        }
        if self.status == Status::Won && (courier != Some(EXIT) || !self.residents.is_empty()) {
            return Err("premature extraction".into());
        }
        Ok(())
    }
}

/// A reaction consumes the reserve in the preceding decision and cannot recurse.
fn check_response(before: Option<&Frame>, after: &Frame, event: Notice) -> Result<()> {
    let Notice::Fire { actor, target, .. } = event else {
        return Ok(());
    };
    let Command::Defender(slot, _) = after.command else {
        return Ok(());
    };
    if actor >= 4 {
        return Ok(());
    }
    let previous = before.and_then(|f| f.units.get(actor)).copied().flatten();
    let current = after.units.get(actor).copied().flatten();
    if previous.is_none_or(|u| u.reserve != 20)
        || current.is_none_or(|u| u.reserve != 0)
        || slot != target
    {
        return Err("unfunded or misdirected reaction".into());
    }
    Ok(())
}

impl Tape {
    /// Replay once, then validate every recorded order. A partial phase is not a trial.
    pub fn survey(&self) -> Result<Events> {
        if !self.pending.is_empty() {
            return Err("uncommitted notices in trial".into());
        }
        let checked = self.replay()?;
        if checked.defender.is_some() {
            return Err("trial ended during a response".into());
        }
        let mut events = Events::default();
        for (index, frame) in self.frames.iter().enumerate() {
            frame
                .check(&checked.map.board.floor)
                .map_err(|e| format!("decision {}: {e}", index + 1))?;
            let previous = index.checked_sub(1).and_then(|n| self.frames.get(n));
            let old_responses = events.responses;
            for &event in &frame.events {
                check_response(previous, frame, event)?;
                events.observe(frame.command, event);
            }
            if events.responses > old_responses + 1 {
                return Err("recursive interrupt".into());
            }
        }
        Ok(events)
    }

    /// Fingerprint all evidence from this build, including rejected commands.
    pub fn digest(&self) -> Result<String> {
        use std::io::Write as _;
        let mut hasher = blake3::Hasher::new();
        write!(hasher, "{self:?}")?;
        Ok(hasher.finalize().to_hex().to_string())
    }
}

#[cfg(test)]
mod tests {
    //! Mutation controls for each independent audit, with a genuine legal prefix.
    use rstest::rstest;

    use super::super::{Battle, District, Intent, Result, Status, Utility};

    #[rstest]
    #[case("overlap")]
    #[case("budget")]
    #[case("cargo")]
    #[case("win")]
    #[case("reserve")]
    fn reject_illegal_frames(#[case] fault: &str) -> Result<()> {
        let mut b = Battle::new(District::tower(1, 0)?)?;
        b.record();
        b.utility(Utility::Guard);
        b.begin();
        let tape = b.tape.as_mut().ok_or("missing tape")?;
        let frame = tape.frames.last_mut().ok_or("empty tape")?;
        frame.check(&b.map.board.floor)?;
        let [Some(first), Some(second), ..] = &mut frame.units else {
            return Err("missing crew".into());
        };
        match fault {
            "overlap" => first.pos = second.pos,
            "budget" => first.ap = 100,
            "cargo" => {
                first.cargo = true;
                second.cargo = true;
            }
            "win" => frame.status = Status::Won,
            "reserve" => first.reserve = 40,
            _ => return Err("unknown mutation".into()),
        }
        assert!(
            frame.check(&b.map.board.floor).is_err(),
            "failed to reject {fault}"
        );
        Ok(())
    }

    #[test]
    fn interrupted_order_cannot_use_a_second_reserve() -> Result<()> {
        let mut b = Battle::new(District::tower(1, 0)?)?;
        b.record();
        b.utility(Utility::Guard);
        b.begin();
        b.resolve(4, Intent::Shoot(0))?;
        let tape = b.tape.as_ref().ok_or("missing trace")?;
        let [.., before, after] = tape.frames.as_slice() else {
            return Err("short trace".into());
        };
        let event = after
            .events
            .iter()
            .copied()
            .find(|event| matches!(event, super::Notice::Fire { actor: 0, .. }))
            .ok_or("missing interrupt")?;
        super::check_response(Some(before), after, event)?;
        assert!(
            super::check_response(Some(after), after, event).is_err(),
            "spent reserve cannot support a repeat"
        );
        assert!(
            tape.survey().is_err(),
            "a partial defender phase must never qualify"
        );
        Ok(())
    }
}
