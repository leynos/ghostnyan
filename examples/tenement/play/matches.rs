//! Fixed-size, display-free encounters using the same commands as interactive play.
use super::{
    battle::{Battle, CapBlock, PolicyIdentity, Status, Terminal, Utility},
    board::Pos,
    district::{District, EXIT},
};
use crate::Result;

/// Default command ceiling for the headless match and CLI review.
pub(crate) const DEFAULT_DECISION_CAP: usize = 4096;

/// Route towards an objective and take the longest currently affordable prefix.
fn advance(b: &mut Battle, slot: usize, goal: Pos, cap: usize) -> Result<bool> {
    let prior = b.selected;
    if b.unit(slot).is_some_and(|u| u.hp > 0) {
        b.select(slot);
        if let Some(p) = waypoint(b, goal) {
            if !has_room(b, cap, 1) {
                b.select(prior);
                return Ok(false);
            }
            b.act(p)?;
            return Ok(true);
        }
    }
    b.select(prior);
    Ok(true)
}

/// Reassess the next three cells on a large board. For example, a runner at a
/// corner must first take the visible approach before trying the far side.
pub(super) fn waypoint(b: &Battle, goal: Pos) -> Option<Pos> {
    let slot = b.selected;
    let here = b.unit(slot)?.pos;
    let path = b.map.board.sample_route(here, goal, &b.known(slot))?;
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

/// The fixed plan changes reserve use without changing the shared order rules.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SquadPolicy {
    Cover,
    Courier,
}

impl SquadPolicy {
    /// Stable identity for audit rows and reproduction commands.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cover => "cover-v1",
            Self::Courier => "courier-v1",
        }
    }
}

impl std::str::FromStr for SquadPolicy {
    type Err = &'static str;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        match value {
            "cover-v1" => Ok(Self::Cover),
            "courier-v1" => Ok(Self::Courier),
            _ => Err("expected cover-v1 or courier-v1"),
        }
    }
}

/// The tape counts accepted commands. End commits four atomic commands.
fn has_room(b: &Battle, cap: usize, required: usize) -> bool {
    b.tape
        .as_ref()
        .is_none_or(|tape| tape.len().saturating_add(required) <= cap)
}

/// Play one bounded mission. The policy never reads upcoming combat rolls.
pub(super) fn run(id: usize, seed: u32) -> Result<Battle> {
    let mut b = Battle::new(District::generate(id, seed)?)?;
    encounter(&mut b, 0, SquadPolicy::Cover, DEFAULT_DECISION_CAP)?;
    let recording = b.tape.as_ref().ok_or("recording disabled")?;
    recording.replay()?;
    Ok(b)
}

fn encounter(b: &mut Battle, hold: i32, policy: SquadPolicy, cap: usize) -> Result<Terminal> {
    b.map.board.start_sample();
    b.record();
    b.tape
        .as_mut()
        .ok_or("recording disabled")?
        .identify(PolicyIdentity {
            squad: policy.name(),
            hold,
            defender_limit: b.budget,
            decision_cap: cap,
        });
    for _ in 0..10 {
        if b.status != Status::Live {
            break;
        }
        if b.turn > hold && !squad_with(b, policy, cap)? {
            return finish_cap(b, CapBlock::Order);
        }
        if b.status != Status::Live {
            break;
        }
        if !has_room(b, cap, 4) {
            return finish_cap(b, CapBlock::Handover);
        }
        b.end()?;
    }
    finish(b, terminal(b))
}

/// Keep the stop reason beside the exact command prefix that led to it.
fn finish(b: &mut Battle, reason: Terminal) -> Result<Terminal> {
    b.tape
        .as_mut()
        .ok_or("recording disabled")?
        .finish(reason)?;
    Ok(reason)
}

/// Record the command size that the ceiling refused before any partial effect.
fn finish_cap(b: &mut Battle, blocked: CapBlock) -> Result<Terminal> {
    b.tape
        .as_mut()
        .ok_or("recording disabled")?
        .finish_capped(blocked)?;
    Ok(Terminal::DecisionCap)
}

#[cfg(test)]
pub(super) fn squad(b: &mut Battle) -> Result<()> {
    squad_with(b, SquadPolicy::Cover, usize::MAX)?;
    Ok(())
}

fn squad_with(b: &mut Battle, policy: SquadPolicy, cap: usize) -> Result<bool> {
    for p in b.rescues.clone() {
        if !advance(b, 0, p, cap)? {
            return Ok(false);
        }
    }
    if let Some((i, goal)) = runner_goal(b)
        && !advance(b, i, goal, cap)?
    {
        return Ok(false);
    }
    if b.status == Status::Live && policy == SquadPolicy::Cover {
        return guard_remaining(b, cap);
    }
    Ok(true)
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
fn guard_remaining(b: &mut Battle, cap: usize) -> Result<bool> {
    for i in 0..4 {
        let prior = b.selected;
        b.select(i);
        if can_guard(b, i) {
            if !has_room(b, cap, 1) {
                b.select(prior);
                return Ok(false);
            }
            b.utility(Utility::Guard)?;
        } else {
            b.select(prior);
        }
    }
    Ok(true)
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

const fn terminal(b: &Battle) -> Terminal {
    match b.status {
        Status::Won => Terminal::Extraction,
        Status::Lost if b.turn > 10 => Terminal::RoundCap,
        Status::Lost => Terminal::Defeat,
        Status::Live => Terminal::RoundCap,
    }
}

/// Completed match values used by CLI formatting and audit comparisons.
/// For example, `expanded` totals branches across every search in one match.
pub(crate) struct Summary {
    pub outcome: Outcome,
    pub terminal: Terminal,
    pub policy: SquadPolicy,
    pub decision_cap: usize,
    pub round: i32,
    pub input_changes: usize,
    pub generated: usize,
    pub candidates: usize,
    pub peak_candidates: usize,
    pub routes: usize,
    pub match_routes: usize,
    pub expanded: usize,
    pub pruned: usize,
    pub omitted: usize,
    pub regret: i32,
    pub mean_regret_milli: i32,
    pub worst_regret: i32,
    pub missed_decisive: usize,
    pub decisions: usize,
}

impl Summary {
    /// Read domain values after the recording has been replay-verified.
    fn from_battle(battle: &Battle, options: AuditOptions) -> Result<Self> {
        let tape = battle.tape.as_ref().ok_or("no tape")?;
        let reason = tape.terminal().ok_or("match has no terminal reason")?;
        let identity = tape.policy().ok_or("missing policy identity")?;
        if identity
            != (PolicyIdentity {
                squad: options.policy.name(),
                hold: options.hold,
                defender_limit: options.defender_limit,
                decision_cap: options.decision_cap,
            })
        {
            return Err("policy identity differs from the match".into());
        }
        let outcome = match battle.status {
            Status::Live => Outcome::Live,
            Status::Won => Outcome::Won,
            Status::Lost => Outcome::Lost,
        };
        let work = battle.work;
        let searches = i32::try_from(tape.evaluations.len())?;
        Ok(Self {
            outcome,
            terminal: reason,
            policy: options.policy,
            decision_cap: options.decision_cap,
            round: battle.turn.min(10),
            input_changes: work.input_changes,
            generated: work.generated,
            candidates: work.candidates,
            peak_candidates: tape
                .evaluations
                .iter()
                .map(|evaluation| evaluation.work.candidates)
                .max()
                .unwrap_or(0),
            routes: work.routes,
            match_routes: battle.map.board.attempts(),
            expanded: work.expanded,
            pruned: work.pruned,
            omitted: work.omitted,
            regret: work.regret,
            mean_regret_milli: if searches == 0 {
                0
            } else {
                work.regret.saturating_mul(1000).div_euclid(searches)
            },
            worst_regret: tape
                .evaluations
                .iter()
                .map(|evaluation| evaluation.regret)
                .max()
                .unwrap_or(0),
            missed_decisive: tape
                .evaluations
                .iter()
                .filter(|evaluation| evaluation.regret > 0)
                .count(),
            decisions: tape.len(),
        })
    }
}

/// Run and verify one match without committing to output or a clock source.
/// The CLI can time `new`, `play` and `verify` separately for one seed.
pub(crate) struct AuditCase {
    battle: Battle,
    options: AuditOptions,
}

/// Fixed inputs for one bounded match; the policy name is recorded in its tape.
#[derive(Clone, Copy)]
pub(crate) struct AuditOptions {
    pub hold: i32,
    pub defender_limit: usize,
    pub policy: SquadPolicy,
    pub decision_cap: usize,
}

impl AuditCase {
    /// Select a named squad strategy and stop before an over-budget command.
    pub fn with_policy((id, seed): (usize, u32), options: AuditOptions) -> Result<Self> {
        let mut battle = Battle::new(District::generate(id, seed)?)?;
        battle.budget = options.defender_limit;
        Ok(Self { battle, options })
    }

    /// Resolve both factions through the command boundary after `new`.
    pub fn play(&mut self) -> Result<()> {
        encounter(
            &mut self.battle,
            self.options.hold,
            self.options.policy,
            self.options.decision_cap,
        )?;
        Ok(())
    }

    /// Verify the trace and return counters for the CLI audit row.
    pub fn verify(&self) -> Result<Summary> {
        self.battle.tape.as_ref().ok_or("no tape")?.replay()?;
        Summary::from_battle(&self.battle, self.options)
    }
}

/// Run a seeded match and return replay-verified values, e.g. mission two.
pub(crate) fn summary(id: usize, seed: u32) -> Result<Summary> {
    let battle = run(id, seed)?;
    Summary::from_battle(
        &battle,
        AuditOptions {
            hold: 0,
            defender_limit: battle.budget,
            policy: SquadPolicy::Cover,
            decision_cap: DEFAULT_DECISION_CAP,
        },
    )
}

#[path = "matches/review.rs"]
mod review;
pub(crate) use review::{ReviewRow, review};

#[cfg(test)]
#[path = "matches/tests.rs"]
mod tests;
