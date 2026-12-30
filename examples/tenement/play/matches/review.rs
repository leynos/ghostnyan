//! Reconstruct one committed decision for the visual audit viewer.
use super::{AuditCase, AuditOptions, Summary};
use crate::Result;

/// Owned planner evidence for the selected committed command.
pub(crate) struct ReviewRow {
    pub decision: usize,
    pub actor: usize,
    pub winner: String,
    pub score: i32,
    pub regret: i32,
    pub choices: usize,
    pub generated: usize,
    pub retained: usize,
    pub routes: usize,
    pub expanded: usize,
    pub pruned: usize,
    pub omitted: usize,
}

/// Render an arbitrary verified prefix and return its committed evaluation.
pub(crate) fn review(
    (id, seed): (usize, u32),
    decision: usize,
    options: AuditOptions,
) -> Result<(crate::play::Game, Summary, Option<ReviewRow>)> {
    if !matches!(options.hold, 0 | 6) {
        return Err("hold must be 0 or 6".into());
    }
    let mut case = AuditCase::with_policy((id, seed), options)?;
    case.play()?;
    let recording = case.battle.tape.as_ref().ok_or("recording disabled")?;
    let selected = recording.evaluation(decision).map(|evaluation| ReviewRow {
        decision,
        actor: evaluation.actor,
        winner: format!("{:?}", evaluation.winner),
        score: evaluation.total,
        regret: evaluation.regret,
        choices: evaluation.choices.len(),
        generated: evaluation.work.generated,
        retained: evaluation.work.candidates,
        routes: evaluation.work.routes,
        expanded: evaluation.work.expanded,
        pruned: evaluation.work.pruned,
        omitted: evaluation.work.omitted,
    });
    let mut game = crate::play::Game::start(id, seed, false)?;
    game.battle = recording.through(decision)?;
    if let Some(u) = game.battle.unit(game.battle.selected) {
        game.camera(u.pos.0)?;
    }
    Ok((game, case.verify()?, selected))
}
