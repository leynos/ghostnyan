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

    use super::super::{Battle, District, Intent, Status, Utility};

    #[test]
    fn a_missing_open_side_changes_the_digest_and_breaks_replay() {
        use crate::play::board::{DoorAction, Pos, Side};

        let mut battle = Battle::new(District::tower(1, 0).expect("tenement")).expect("squad");
        let (outside, inside) = (Pos(7, 5, 0), Pos(8, 5, 0));
        battle.select(3);
        battle.record();
        battle.act(outside).expect("approach");
        let approach = battle.tape.as_ref().expect("recorded approach");
        assert_eq!(
            approach.digest().expect("closed door digest"),
            "ef281260a690efdb74797cd1e266829ac9e4dbcc844c18e890fb1b012cf3753f",
            "preserve the district-v1 approach"
        );
        battle
            .operate(DoorAction::Open(Side::between(outside, inside)))
            .expect("refresh door action");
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
    fn reject_invalid_initial_deployment() {
        let mut battle =
            Battle::new(District::tower(1, 0).expect("generate tower")).expect("deploy test squad");
        battle.record();
        battle.utility(Utility::Guard).expect("apply guard");
        let tape = battle.tape.take().expect("recorded guard");
        let mut initial = tape.through(0).expect("restore deployment");
        tape.survey_from(&initial).expect("legal deployment");
        let occupied = initial.unit(1).expect("second operative").pos;
        initial.edit(0, |unit| unit.pos = occupied);
        let error = tape
            .survey_from(&initial)
            .expect_err("reject overlapping deployment");
        assert_eq!(
            error.to_string(),
            format!("invalid occupancy for 1 at {occupied:?}"),
            "the initial check must catch the overlapping pair before replay"
        );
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
        b.utility(Utility::Guard).expect("apply test order");
        b.begin().expect("apply test order");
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
        b.utility(Utility::Guard).expect("apply test order");
        b.begin().expect("apply test order");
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
