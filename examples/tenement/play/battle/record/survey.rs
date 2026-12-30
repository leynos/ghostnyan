//! Score recorded events and check physical and resource invariants after every order.
use super::{Battle, Cells, Command, Frame, Notice, Result, Status, Tape, Unit};
use crate::play::{battle::Rejection, board::Pos, district::EXIT};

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

#[derive(Clone, Copy)]
struct State<'a> {
    units: &'a [Option<Unit>; 7],
    floor: &'a Cells,
    defender: Option<usize>,
    status: Status,
    residents: &'a Cells,
}

/// Validate occupancy, resources and extraction for both deployment and orders.
fn check_state(state: State<'_>) -> Result<()> {
    let mut occupied = Cells::new();
    let mut courier = None;
    for (slot, unit) in state.units.iter().enumerate() {
        let u = unit.ok_or("missing deployment slot")?;
        check_position(state.floor, &mut occupied, slot, u)?;
        check_resources(state.defender, slot, u)?;
        check_ownership(&mut courier, slot, u)?;
    }
    check_extraction(state, courier)
}

/// Each living unit occupies a unique square on the active floor.
fn check_position(floor: &Cells, occupied: &mut Cells, slot: usize, unit: Unit) -> Result<()> {
    if !floor.contains(&unit.pos) {
        return Err(format!("invalid occupancy for {slot} at {:?}", unit.pos).into());
    }
    if unit.hp > 0 && !occupied.insert(unit.pos) {
        return Err(format!("invalid occupancy for {slot} at {:?}", unit.pos).into());
    }
    Ok(())
}

/// Bound action, reaction, heat, ammunition and health resources.
fn check_resources(defender: Option<usize>, slot: usize, unit: Unit) -> Result<()> {
    if has_player_points_during_defense(defender, slot, unit) {
        return Err("available player points during opposing phase".into());
    }
    let reserved = if defender.is_some() {
        0..=20
    } else {
        0..=unit.ap
    };
    let invalid = [
        !(0..=100).contains(&unit.ap),
        !reserved.contains(&unit.reserve),
        !matches!(unit.reserve, 0 | 20),
        !(0..=100).contains(&unit.heat),
        !(0..=6).contains(&unit.rounds),
        unit.hp < 0,
    ];
    if invalid.into_iter().any(|is_invalid| is_invalid) {
        return Err(format!("invalid resources for {slot}: {unit:?}").into());
    }
    Ok(())
}

/// Player AP must be spent or reserved before the opposing phase begins.
const fn has_player_points_during_defense(
    defender: Option<usize>,
    slot: usize,
    unit: Unit,
) -> bool {
    slot < 4 && defender.is_some() && unit.ap != 0
}

/// Only one living friendly operative can carry the package.
fn check_ownership(courier: &mut Option<Pos>, slot: usize, unit: Unit) -> Result<()> {
    if unit.cargo {
        if invalid_courier(*courier, slot, unit) {
            return Err("invalid package ownership".into());
        }
        *courier = Some(unit.pos);
    }
    Ok(())
}

/// Package possession belongs to one living squad member.
const fn invalid_courier(courier: Option<Pos>, slot: usize, unit: Unit) -> bool {
    unit.hp == 0 || slot >= 4 || courier.is_some()
}

/// A win is valid only after both the package and residents are extracted.
fn check_extraction(state: State<'_>, courier: Option<Pos>) -> Result<()> {
    if extraction_is_premature(state, courier) {
        return Err("premature extraction".into());
    }
    Ok(())
}

/// A victory waits until the registry and all residents reach the exit.
fn extraction_is_premature(state: State<'_>, courier: Option<Pos>) -> bool {
    state.status == Status::Won && (courier != Some(EXIT) || !state.residents.is_empty())
}

impl Frame {
    /// Each committed position must be on a floor and unique among living units.
    fn check(&self, floor: &Cells) -> Result<()> {
        check_state(State {
            units: &self.units,
            floor,
            defender: self.defender,
            status: self.status,
            residents: &self.residents,
        })
    }
}

impl Battle {
    /// Apply the frame contract to a freshly deployed or current live state.
    pub(in crate::play) fn check_state(&self) -> Result<()> {
        let units = std::array::from_fn(|slot| self.unit(slot));
        check_state(State {
            units: &units,
            floor: &self.map.board.floor,
            defender: self.defender,
            status: self.status,
            residents: &self.rescues,
        })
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
    let has_reserve = previous.is_some_and(|u| u.reserve == 20);
    let spent_reserve = current.is_some_and(|u| u.reserve == 0);
    if !funded_response(has_reserve, spent_reserve, slot, target) {
        return Err("unfunded or misdirected reaction".into());
    }
    Ok(())
}

/// A response consumes the precommitted reserve against its actual target.
const fn funded_response(
    has_reserve: bool,
    spent_reserve: bool,
    slot: usize,
    target: usize,
) -> bool {
    has_reserve && spent_reserve && slot == target
}

impl Tape {
    /// Replay once, then validate every recorded order. A partial phase is not a trial.
    pub fn survey(&self) -> Result<Events> {
        if !self.pending.is_empty() {
            return Err("uncommitted notices in trial".into());
        }
        let initial = self.through(0)?;
        self.survey_from(&initial)
    }

    /// Validate the reconstructed deployment before examining any command.
    fn survey_from(&self, initial: &Battle) -> Result<Events> {
        initial.check_state()?;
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
    use crate::play::battle::Patrol;

    #[test]
    fn invalid_deployment_fails_the_survey_before_any_order() -> Result<()> {
        let mut district = District::tower(1, 0)?;
        district.crew[1] = district.crew[0];
        let mut battle = Battle::with_patrol(district, Patrol::Heavy)?;
        battle.record();
        let tape = battle.tape.as_ref().ok_or("missing deployment tape")?;
        assert!(
            tape.frames.is_empty(),
            "the faulty deployment must precede every order"
        );
        let error = tape
            .survey_from(&battle)
            .expect_err("the survey must reject overlapping initial crew");
        assert!(
            error.to_string().contains("invalid occupancy"),
            "wrong deployment error: {error}"
        );
        Ok(())
    }

    #[rstest]
    #[case("overlap")]
    #[case("budget")]
    #[case("cargo")]
    #[case("win")]
    #[case("reserve")]
    fn reject_illegal_frames(#[case] fault: &str) -> Result<()> {
        let mut b = Battle::new(District::tower(1, 0)?)?;
        b.record();
        b.utility(Utility::Guard)?;
        b.begin()?;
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
        b.utility(Utility::Guard)?;
        b.begin()?;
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
