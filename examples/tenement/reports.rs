//! Serialize mission summaries and measure bounded search at the CLI boundary.
use std::{io::Write, time::Instant};

use crate::{Result, play};

/// Print one replay-verified match without exposing output to the rules layer.
pub(super) fn report(id: usize, seed: u32, out: &mut impl Write) -> Result<()> {
    let run = play::matches::summary(id, seed)?;
    writeln!(
        out,
        concat!(
            "mission={} seed={} status={:?} round={} replay=verified work=Work {{ expanded: {}, ",
            "pruned: {}, omitted: {}, regret: {}, candidates: {}, routes: {} }}"
        ),
        id,
        seed,
        run.outcome,
        run.round,
        run.expanded,
        run.pruned,
        run.omitted,
        run.regret,
        run.candidates,
        run.routes
    )?;
    Ok(())
}

/// Write the same bounded audit rows while timing only at the CLI boundary.
pub(super) fn audit(limit: usize, out: &mut impl Write) -> Result<()> {
    writeln!(
        out,
        concat!(
            "mission,seed,budget,outcome,setup_us,play_us,replay_us,candidates,routes,",
            "expanded,pruned,omitted,regret,hold,decisions"
        )
    )?;
    for (id, hold) in (1..=29).flat_map(|i| [(i, 0), (i, 6)]) {
        for seed in 0..3 {
            audit_case(
                AuditSpec {
                    id,
                    seed,
                    hold,
                    limit,
                },
                out,
            )?;
        }
    }
    Ok(())
}

/// Inputs identifying one timed audit run.
#[derive(Clone, Copy)]
struct AuditSpec {
    id: usize,
    seed: u32,
    hold: i32,
    limit: usize,
}

/// Measure preparation, play and verification for one reproducible case.
fn audit_case(spec: AuditSpec, out: &mut impl Write) -> Result<()> {
    let AuditSpec {
        id,
        seed,
        hold,
        limit,
    } = spec;
    let setup_started = Instant::now();
    let mut case = play::matches::AuditCase::new(id, seed, hold, limit)?;
    let setup = setup_started.elapsed();
    let play_started = Instant::now();
    case.play()?;
    let play = play_started.elapsed();
    let replay_started = Instant::now();
    let result = case.verify()?;
    let replay = replay_started.elapsed();
    writeln!(
        out,
        "{id},{seed},{limit},{:?},{},{},{},{},{},{},{},{},{},{hold},{}",
        result.outcome,
        setup.as_micros(),
        play.as_micros(),
        replay.as_micros(),
        result.candidates,
        result.routes,
        result.expanded,
        result.pruned,
        result.omitted,
        result.regret,
        result.decisions
    )?;
    Ok(())
}
