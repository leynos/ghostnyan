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

    use super::super::{Battle, District, Intent, Status, Utility};

    #[test]
    fn a_missing_open_side_changes_the_digest_and_breaks_replay() {
        use crate::play::board::{DoorAction, Pos, Side};

        let mut battle = Battle::new(District::tower(1, 0).expect("tenement")).expect("squad");
        let (outside, inside) = (Pos(7, 5, 0), Pos(8, 5, 0));
        battle.select(3);
        battle.record();
        battle.act(outside).expect("approach");
        battle.operate(DoorAction::Open(Side::between(outside, inside)));
        battle.act(inside).expect("cross");
        let mut tape = battle.tape.expect("recorded orders");
        tape.replay().expect("legal crossing");
        let digest = tape.digest().expect("fingerprint");
        let frame = tape.frames.last_mut().expect("crossing");
        assert_eq!(
            frame.openings.len(),
            1,
            "the door remains open after the walk"
        );
        frame.openings.clear();
        assert_ne!(
            digest,
            tape.digest().expect("fingerprint"),
            "include held sides"
        );
        assert!(tape.replay().is_err(), "replay rejects divergent doors");
    }

    #[rstest]
    #[case("overlap")]
    #[case("budget")]
    #[case("cargo")]
    #[case("win")]
    #[case("reserve")]
    fn reject_illegal_frames(#[case] fault: &str) {
        let mut b = Battle::new(District::tower(1, 0).expect("generate expanded map"))
            .expect("deploy test squad");
        b.record();
        b.utility(Utility::Guard);
        b.begin();
        let tape = b.tape.as_mut().expect("missing tape");
        let frame = tape.frames.last_mut().expect("empty tape");
        frame
            .check(&b.map.board.floor)
            .expect("check recorded state");
        let [Some(first), Some(second), ..] = &mut frame.units else {
            panic!("missing crew");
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
            _ => panic!("unknown mutation"),
        }
        assert!(
            frame.check(&b.map.board.floor).is_err(),
            "failed to reject {fault}"
        );
    }

    #[test]
    fn interrupted_order_cannot_use_a_second_reserve() {
        let mut b = Battle::new(District::tower(1, 0).expect("generate expanded map"))
            .expect("deploy test squad");
        b.record();
        b.utility(Utility::Guard);
        b.begin();
        b.resolve(4, Intent::Shoot(0))
            .expect("resolve enemy action");
        let tape = b.tape.as_ref().expect("missing trace");
        let [.., before, after] = tape.frames.as_slice() else {
            panic!("short trace");
        };
        let event = after
            .events
            .iter()
            .copied()
            .find(|event| matches!(event, super::Notice::Fire { actor: 0, .. }))
            .expect("missing interrupt");
        super::check_response(Some(before), after, event).expect("check interruption");
        assert!(
            super::check_response(Some(after), after, event).is_err(),
            "spent reserve cannot support a repeat"
        );
        assert!(
            tape.survey().is_err(),
            "a partial defender phase must never qualify"
        );
    }
}
