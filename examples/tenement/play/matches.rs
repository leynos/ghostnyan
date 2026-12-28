//! Fixed-size, display-free encounters using the same commands as interactive play.
use super::{
    battle::{Battle, Status, Utility},
    board::Pos,
    district::{District, EXIT},
};
use crate::Result;

/// Route towards an objective and take the longest currently affordable prefix.
fn advance(b: &mut Battle, slot: usize, goal: Pos) -> Result<()> {
    if b.unit(slot).is_some_and(|u| u.hp > 0) {
        b.select(slot);
        if let Some(p) = waypoint(b, goal) {
            b.act(p)?;
        }
    }
    Ok(())
}

/// Reassess the next three cells on a large board. For example, a runner at a
/// corner must first take the visible approach before trying the far side.
pub(super) fn waypoint(b: &Battle, goal: Pos) -> Option<Pos> {
    let slot = b.selected;
    let here = b.unit(slot)?.pos;
    let path = b.map.board.route(here, goal, &b.known(slot))?;
    let onwards = path.steps.iter().skip(1);
    let limit = if b.map.expanded {
        onwards
            .clone()
            .take(3)
            .take_while(|p| p.2 == here.2 && b.sees(here, **p))
            .count()
            .max(1)
    } else {
        onwards.len()
    };
    onwards
        .take(limit)
        .rev()
        .copied()
        .find(|p| matches!(b.preview(*p), super::Order::Walk(_)))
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

fn squad(b: &mut Battle) -> Result<()> {
    for p in b.rescues.clone() {
        advance(b, 0, p)?;
    }
    let carrier = b.observed().find(|(_, u)| u.cargo).map(|(i, _)| i);
    let runner = carrier.or_else(|| {
        [2, 1, 3, 0]
            .into_iter()
            .find(|&i| b.unit(i).is_some_and(|u| u.hp > 0))
    });
    if let Some(i) = runner {
        let goal = if carrier.is_some() { EXIT } else { b.map.cache };
        advance(b, i, goal)?;
    }
    for i in 0..4 {
        b.select(i);
        if b.selected == i && b.unit(i).is_some_and(|u| u.hp > 0 && u.ap >= 20) {
            b.utility(Utility::Guard);
        }
    }
    Ok(())
}

/// Report a reproducible result, e.g. self-play 2 0.
pub(crate) fn report(id: usize, seed: u32) -> Result<()> {
    use std::io::Write;
    let b = run(id, seed)?;
    writeln!(
        std::io::stdout().lock(),
        "mission={id} seed={seed} status={:?} round={} replay=verified work={:?}",
        b.status,
        b.turn.min(10),
        b.work
    )?;
    Ok(())
}

/// Compare bounded search against exhaustive continuations on the same evidence.
pub(crate) fn audit(limit: usize) -> Result<()> {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    writeln!(
        out,
        concat!(
            "mission,seed,budget,outcome,setup_us,play_us,replay_us,candidates,routes,",
            "expanded,pruned,omitted,regret,hold,decisions"
        )
    )?;
    for (id, hold) in (1..=29).flat_map(|i| [(i, 0), (i, 6)]) {
        for seed in 0..3 {
            let start = std::time::Instant::now();
            let mut b = Battle::new(District::generate(id, seed)?)?;
            b.budget = limit;
            let setup = start.elapsed();
            let play = std::time::Instant::now();
            encounter(&mut b, hold)?;
            let elapsed = play.elapsed();
            let replay = std::time::Instant::now();
            let tape = b.tape.as_ref().ok_or("no tape")?;
            tape.replay()?;
            let w = b.work;
            writeln!(
                out,
                "{id},{seed},{limit},{:?},{},{},{},{},{},{},{},{},{},{hold},{}",
                b.status,
                setup.as_micros(),
                elapsed.as_micros(),
                replay.elapsed().as_micros(),
                w.candidates,
                w.routes,
                w.expanded,
                w.pruned,
                w.omitted,
                w.regret,
                tape.len()
            )?;
        }
    }
    Ok(())
}

/// Reconstruct a selected decision in the regular game viewer.
pub(crate) fn review(id: usize, seed: u32, decision: usize) -> Result<super::Game> {
    let b = run(id, seed)?;
    let recording = b.tape.as_ref().ok_or("recording disabled")?;
    let mut game = super::Game::start(id, seed, false)?;
    game.battle = recording.through(decision)?;
    if let Some(u) = game.battle.unit(game.battle.selected) {
        game.camera(u.pos.0);
    }
    Ok(game)
}

#[cfg(test)]
mod tests {
    //! Replay full encounters to compare final states.
    use rstest::rstest;

    use super::{Status, run};
    #[rstest]
    #[case(1, 0)]
    #[case(2, 0)]
    #[case(20, 402_844_878)]
    #[case(22, 2)]
    fn deterministic_match(#[case] id: usize, #[case] seed: u32) {
        let first = run(id, seed).expect("run script");
        let second = run(id, seed).expect("run script");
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
    }
}

#[test]
fn delayed_extraction_replays() {
    let mut b = Battle::new(District::generate(1, 2).expect("generate compact map"))
        .expect("deploy test squad");
    b.budget = 0;
    encounter(&mut b, 6).expect("play scenario");
    let tape = b.tape.as_ref().expect("no recording");
    assert!(
        tape.len() >= 24,
        "six rounds must include all defender slots"
    );
    assert_eq!(
        tape.replay().expect("replay the recorded orders").status,
        b.status,
        "delayed replay must reach the same result"
    );
    assert_eq!(b.work.expanded, 0, "zero budget forbids expansion");
}
