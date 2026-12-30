//! Fixed-size, display-free encounters using the same commands as interactive play.
use super::{
    battle::{Battle, Status, Utility},
    board::{Cells, Pos},
    district::{District, EXIT},
};
use crate::Result;

/// Route towards an objective and take the longest currently affordable prefix.
fn advance(b: &mut Battle, slot: usize, goal: Pos) -> Result<()> {
    let Some(actor) = b.unit(slot).filter(|u| u.hp > 0) else {
        return Ok(());
    };
    let occupied: Cells = b
        .living()
        .filter(|(id, _)| *id != slot)
        .map(|(_, u)| u.pos)
        .collect();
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
    b.record();
    for _ in 0..10 {
        if b.status != Status::Live {
            break;
        }
        squad(&mut b)?;
        b.end()?;
    }
    let recording = b.tape.as_ref().ok_or("recording disabled")?;
    recording.replay()?;
    Ok(b)
}

fn squad(b: &mut Battle) -> Result<()> {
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
    if let Some((slot, _)) = b.living().find(|(_, unit)| unit.cargo) {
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

/// Report a reproducible result, e.g. self-play 2 0.
pub(crate) fn report(id: usize, seed: u32) -> Result<()> {
    use std::io::Write;
    let b = run(id, seed)?;
    writeln!(
        std::io::stdout().lock(),
        "mission={id} seed={seed} status={:?} round={} replay=verified",
        b.status,
        b.turn.min(10)
    )?;
    Ok(())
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
