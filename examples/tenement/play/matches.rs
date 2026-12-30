//! Fixed-size, display-free encounters using the same commands as interactive play.
use super::{
    battle::{Battle, Status, Utility},
    board::Pos,
    district::{District, EXIT},
};
use crate::Result;

/// Route towards an objective and take the longest currently affordable prefix.
fn advance(b: &mut Battle, slot: usize, goal: Pos) -> Result<()> {
    let Some(actor) = b.unit(slot).filter(|u| u.hp > 0) else {
        return Ok(());
    };
    let occupied = b.known(slot);
    b.select(slot);
    if let Some(path) = b.map.board.route(actor.pos, goal, &occupied) {
        let destination = path
            .steps
            .iter()
            .rev()
            .find(|p| matches!(b.preview(**p), super::Order::Walk(_)))
            .copied();
        if let Some(p) = destination {
            b.act(p)?;
        }
    }
    Ok(())
}

/// Play one bounded mission. The policy never reads upcoming combat rolls.
pub(super) fn run(id: usize, seed: u32) -> Result<Battle> {
    let mut b = Battle::new(District::generate(id, seed)?)?;
    encounter(&mut b, 0)?;
    let recording = b.tape.as_ref().ok_or("recording disabled")?;
    recording.replay()?;
    Ok(b)
}

fn encounter(b: &mut Battle, hold: i32) -> Result<()> {
    b.record();
    for _ in 0..10 {
        if b.status != Status::Live {
            break;
        }
        if b.turn > hold {
            squad(b)?;
        }
        b.end()?;
    }
    Ok(())
}

pub(super) fn squad(b: &mut Battle) -> Result<()> {
    for p in b.rescues.clone() {
        advance(b, 0, p)?;
    }
    if let Some((i, goal)) = runner_goal(b) {
        advance(b, i, goal)?;
    }
    guard_remaining(b);
    Ok(())
}

/// The carrier extracts; otherwise the first live runner recovers the cache.
fn runner_goal(b: &Battle) -> Option<(usize, Pos)> {
    if let Some((slot, _)) = b.observed().find(|(_, unit)| unit.cargo) {
        return Some((slot, EXIT));
    }
    [2, 1, 3, 0]
        .into_iter()
        .find(|&slot| b.unit(slot).is_some_and(|unit| unit.hp > 0))
        .map(|slot| (slot, b.map.cache))
}

/// Spend spare points on the same defensive policy as interactive play.
fn guard_remaining(b: &mut Battle) {
    for i in 0..4 {
        b.select(i);
        if can_guard(b, i) {
            b.utility(Utility::Guard);
        }
    }
}

/// Only the selected living operative can allocate a guard reserve.
fn can_guard(b: &Battle, slot: usize) -> bool {
    if b.selected != slot {
        return false;
    }
    b.unit(slot)
        .is_some_and(|unit| unit.hp > 0 && unit.ap >= 20)
}

/// Terminal status for the display-free match adapter, e.g. `Won` after extraction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Outcome {
    Live,
    Won,
    Lost,
}

/// Completed match values used by CLI formatting and audit comparisons.
/// For example, `expanded` totals branches across every search in one match.
pub(crate) struct Summary {
    pub outcome: Outcome,
    pub round: i32,
    pub candidates: usize,
    pub routes: usize,
    pub expanded: usize,
    pub pruned: usize,
    pub omitted: usize,
    pub regret: i32,
    pub decisions: usize,
}

impl Summary {
    /// Read domain values after the recording has been replay-verified.
    fn from_battle(battle: &Battle) -> Result<Self> {
        let tape = battle.tape.as_ref().ok_or("no tape")?;
        let outcome = match battle.status {
            Status::Live => Outcome::Live,
            Status::Won => Outcome::Won,
            Status::Lost => Outcome::Lost,
        };
        let work = battle.work;
        Ok(Self {
            outcome,
            round: battle.turn.min(10),
            candidates: work.candidates,
            routes: work.routes,
            expanded: work.expanded,
            pruned: work.pruned,
            omitted: work.omitted,
            regret: work.regret,
            decisions: tape.len(),
        })
    }
}

/// Run and verify one match without committing to output or a clock source.
/// The CLI can time `new`, `play` and `verify` separately for one seed.
pub(crate) struct AuditCase {
    battle: Battle,
    hold: i32,
}

impl AuditCase {
    /// Prepare one deterministic mission. For example, `(2, 0, 6, 1)` holds
    /// mission two for six rounds and allows one continuation per search.
    pub fn new(id: usize, seed: u32, hold: i32, limit: usize) -> Result<Self> {
        let mut battle = Battle::new(District::generate(id, seed)?)?;
        battle.budget = limit;
        Ok(Self { battle, hold })
    }

    /// Resolve both factions through the command boundary after `new`.
    pub fn play(&mut self) -> Result<()> { encounter(&mut self.battle, self.hold) }

    /// Verify the trace and return counters for the CLI audit row.
    pub fn verify(&self) -> Result<Summary> {
        self.battle.tape.as_ref().ok_or("no tape")?.replay()?;
        Summary::from_battle(&self.battle)
    }
}

/// Run a seeded match and return replay-verified values, e.g. mission two.
pub(crate) fn summary(id: usize, seed: u32) -> Result<Summary> {
    Summary::from_battle(&run(id, seed)?)
}

/// Reconstruct a selected decision in the regular game viewer.
pub(crate) fn review(
    (id, seed): (usize, u32),
    decision: usize,
    hold: i32,
    budget: usize,
) -> Result<(super::Game, Summary)> {
    if !matches!(hold, 0 | 6) {
        return Err("hold must be 0 or 6".into());
    }
    let mut case = AuditCase::new(id, seed, hold, budget)?;
    case.play()?;
    let recording = case.battle.tape.as_ref().ok_or("recording disabled")?;
    let mut game = super::Game::start(id, seed, false)?;
    game.battle = recording.through(decision)?;
    if let Some(u) = game.battle.unit(game.battle.selected) {
        game.camera(u.pos.0)?;
    }
    Ok((game, Summary::from_battle(&case.battle)?))
}

#[cfg(test)]
mod tests {
    //! Check that seeded missions reproduce the same extraction and replay.

    use rstest::rstest;

    use super::{Result, Status, run};
    #[rstest]
    #[case(1, 0)]
    #[case(2, 0)]
    #[case(20, 402_844_878)]
    #[case(22, 2)]
    fn deterministic_match(#[case] id: usize, #[case] seed: u32) -> Result<()> {
        let first = run(id, seed)?;
        let second = run(id, seed)?;
        assert_eq!(
            first.tape, second.tape,
            "identical seeds must repeat all choices and outcomes"
        );
        assert_ne!(first.status, Status::Live, "mission must terminate");
        if id == 2 {
            assert_eq!(
                first.status,
                Status::Won,
                "the short extraction must succeed"
            );
        }
        Ok(())
    }
}

#[test]
fn delayed_extraction_replays() -> Result<()> {
    let mut b = Battle::new(District::generate(1, 2)?)?;
    b.budget = 0;
    encounter(&mut b, 6)?;
    let tape = b.tape.as_ref().ok_or("no recording")?;
    assert!(
        tape.len() >= 24,
        "six rounds must include all defender slots"
    );
    assert_eq!(
        tape.replay()?.status,
        b.status,
        "delayed replay must reach the same result"
    );
    assert_eq!(b.work.expanded, 0, "zero budget forbids expansion");
    Ok(())
}
