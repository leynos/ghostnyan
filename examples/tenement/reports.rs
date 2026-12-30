//! Serialize mission summaries and measure bounded search at the CLI boundary.
use std::{io::Write, time::Instant};

use crate::{Result, play};

/// Show match totals and a defender evaluation; routes count defender attempts.
pub(super) fn review(
    summary: &play::matches::Summary,
    selected: Option<&play::matches::ReviewRow>,
    out: &mut impl Write,
) -> Result<()> {
    writeln!(
        out,
        "match expanded={} omitted={} regret={}",
        summary.expanded, summary.omitted, summary.regret
    )?;
    if summary.policy != play::matches::SquadPolicy::Cover
        || summary.decision_cap != play::matches::DEFAULT_DECISION_CAP
    {
        writeln!(
            out,
            "policy={} decision_cap={} terminal={:?}",
            summary.policy.name(),
            summary.decision_cap,
            summary.terminal
        )?;
    }
    if let Some(row) = selected {
        writeln!(
            out,
            concat!(
                "decision={} actor={} winner={} score={} regret={} choices={} ",
                "generated={} retained={} routes={} expanded={} pruned={} omitted={}"
            ),
            row.decision,
            row.actor,
            row.winner,
            row.score,
            row.regret,
            row.choices,
            row.generated,
            row.retained,
            row.routes,
            row.expanded,
            row.pruned,
            row.omitted
        )?;
    }
    Ok(())
}

/// Print one replay-verified match; `routes` counts defender A* attempts only.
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

/// Write bounded audit rows; `routes` excludes squad policy and hover previews.
pub(super) fn audit(limit: usize, out: &mut impl Write) -> Result<()> {
    audit_with(
        limit,
        play::matches::SquadPolicy::Cover,
        play::matches::DEFAULT_DECISION_CAP,
        out,
    )
}

/// Compare a named squad policy under an explicit decision cap.
pub(super) fn audit_with(
    limit: usize,
    policy: play::matches::SquadPolicy,
    decision_cap: usize,
    out: &mut impl Write,
) -> Result<()> {
    writeln!(
        out,
        concat!(
            "mission,seed,budget,outcome,setup_us,play_us,replay_us,candidates,routes,",
            "expanded,pruned,omitted,regret,hold,decisions,policy,defender_policy,",
            "decision_cap,terminal,input_changes,generated,peak_candidates,",
            "mean_regret_milli,worst_regret,missed_decisive,match_routes"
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
                    policy,
                    decision_cap,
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
    policy: play::matches::SquadPolicy,
    decision_cap: usize,
}

/// Measure preparation, play and verification for one reproducible case.
fn audit_case(spec: AuditSpec, out: &mut impl Write) -> Result<()> {
    let AuditSpec {
        id,
        seed,
        hold,
        limit,
        policy,
        decision_cap,
    } = spec;
    let setup_started = Instant::now();
    let mut case = play::matches::AuditCase::with_policy(
        (id, seed),
        play::matches::AuditOptions {
            hold,
            defender_limit: limit,
            policy,
            decision_cap,
        },
    )?;
    let setup = setup_started.elapsed();
    let play_started = Instant::now();
    case.play()?;
    let play = play_started.elapsed();
    let replay_started = Instant::now();
    let result = case.verify()?;
    let replay = replay_started.elapsed();
    let initial = format!(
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
    );
    writeln!(
        out,
        "{initial},{},bounded-v1,{},{:?},{},{},{},{},{},{},{}",
        result.policy.name(),
        result.decision_cap,
        result.terminal,
        result.input_changes,
        result.generated,
        result.peak_candidates,
        result.mean_regret_milli,
        result.worst_regret,
        result.missed_decisive,
        result.match_routes
    )?;
    Ok(())
}

/// Export a verified prefix, e.g. decision zero renders deployment.
pub(super) fn inspect(args: &mut impl Iterator<Item = String>, out: &mut impl Write) -> Result<()> {
    let id = args.next().ok_or("missing mission")?.parse()?;
    let seed = args.next().ok_or("missing seed")?.parse()?;
    let decision = args.next().ok_or("missing decision")?.parse()?;
    let path = args.next().ok_or("missing output path")?;
    let hold = args.next().map_or(Ok(0), |value| value.parse())?;
    let budget = args.next().map_or(Ok(9), |value| value.parse())?;
    let policy = args
        .next()
        .map_or(Ok(play::matches::SquadPolicy::Cover), |value| value.parse())?;
    let decision_cap = args
        .next()
        .map_or(Ok(play::matches::DEFAULT_DECISION_CAP), |value| {
            value.parse()
        })?;
    if args.next().is_some() {
        return Err("extra review argument".into());
    }
    let (mut game, summary, selected) = play::matches::review(
        (id, seed),
        decision,
        play::matches::AuditOptions {
            hold,
            defender_limit: budget,
            policy,
            decision_cap,
        },
    )?;
    game.prepare_frame(0)?;
    game.draw(0)?.save(path)?;
    review(&summary, selected.as_ref(), out)
}
