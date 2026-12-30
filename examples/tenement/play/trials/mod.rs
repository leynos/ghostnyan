//! Offline comparisons on actual expanded boards. No policy bypasses an order.
mod footage;
mod policy;
#[cfg(test)]
mod tests;
mod tree;

use std::io::Write;

use footage::Branch;
use policy::Plan;
use serde_json::json;

use super::{
    Game,
    battle::{Battle, Patrol, Status},
    district::District,
};
use crate::Result;

impl std::str::FromStr for Patrol {
    type Err = &'static str;

    fn from_str(name: &str) -> std::result::Result<Self, Self::Err> {
        match name {
            "live-v1" => Ok(Self::Live),
            "line-v1" => Ok(Self::Line),
            "heavy-v1" => Ok(Self::Heavy),
            _ => Err("expected live-v1, line-v1 or heavy-v1"),
        }
    }
}

/// Wire names belong to the trial protocol, not combat rules.
const fn patrol_code(patrol: Patrol) -> &'static str {
    match patrol {
        Patrol::Live => "live-v1",
        Patrol::Line => "line-v1",
        Patrol::Heavy => "heavy-v1",
    }
}

/// The first trial repeats a policy. The second isolates the opening decision.
#[derive(Clone, Copy, Debug, serde::Serialize)]
enum Protocol {
    #[serde(rename = "district-v1")]
    Repeat,
    #[serde(rename = "opening-v1")]
    FollowWithCover,
}

impl Protocol {
    /// Freeze the continuation before deployment, including when the opening fails.
    fn script(self, plan: Plan) -> [Plan; 10] {
        match self {
            Self::Repeat => [plan; 10],
            Self::FollowWithCover => {
                std::array::from_fn(|i| if i == 0 { plan } else { Plan::Cover })
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Scenario {
    stage: usize,
    seed: u32,
    patrol: Patrol,
}

impl Scenario {
    /// Start the chosen map and use the same patrol when replaying.
    fn deploy(self) -> Result<Battle> {
        let mut b = Battle::with_patrol(District::tower(self.stage, self.seed)?, self.patrol)?;
        b.record();
        Ok(b)
    }

    /// End on extraction or defeat, including the actual ten-round deadline.
    fn play(self, script: impl IntoIterator<Item = Plan>) -> Result<Battle> {
        let mut b = self.deploy()?;
        for plan in script {
            if b.status != Status::Live {
                break;
            }
            plan.play(&mut b)?;
        }
        Ok(b)
    }

    /// Compare the full policy output before accepting one performance sample.
    fn finish(self, plan: Plan, protocol: Protocol) -> Result<Battle> {
        let first = self.play(protocol.script(plan))?;
        if first.status == Status::Live {
            return Err("unfinished match".into());
        }
        let second = self.play(protocol.script(plan))?;
        if first.tape != second.tape || first.work != second.work {
            return Err(format!("nondeterministic match: {self:?} {protocol:?} {plan:?}").into());
        }
        Ok(first)
    }

    /// Emit one self-contained row for the paired trial harness.
    fn row(self, plan: Plan, protocol: Protocol) -> Result<serde_json::Value> {
        let b = self.finish(plan, protocol)?;
        let tape = b.tape.as_ref().ok_or("recording disabled")?;
        let result = Outcome::checked(&b)?;
        Ok(json!({
            "schema":1, "protocol":protocol,
            "stage":self.stage, "seed":self.seed,
            "pack":patrol_code(self.patrol), "power":self.patrol.power(), "plan":plan,
            "trace":tape.digest()?, "result":result, "work":b.work
        }))
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Hash, serde::Serialize)]
struct Outcome {
    status: Status,
    round: i32,
    survivors: usize,
    health: i32,
    disarmed: usize,
    offline: bool,
    decisions: usize,
    events: super::battle::Events,
}

impl Outcome {
    /// Accept a result only after replay, occupancy and budget checks.
    fn checked(b: &Battle) -> Result<Self> {
        b.check_state()?;
        let tape = b.tape.as_ref().ok_or("no decision log")?;
        let events = tape.survey()?;
        if b.work.omitted != 0 || b.work.regret != 0 {
            return Err("incomplete defender search".into());
        }
        let squad = || b.living().filter(|(i, _)| *i < 4);
        Ok(Self {
            status: b.status,
            round: b.turn.min(10),
            survivors: squad().count(),
            health: squad().map(|(_, u)| u.hp).sum(),
            disarmed: b.living().filter(|(i, u)| *i >= 4 && u.gun == 0).count(),
            offline: b.offline,
            decisions: tape.len(),
            events,
        })
    }
}

/// All nine games finish before the first row for a board is written.
fn matrix(stage: usize, seed: u32, protocol: Protocol) -> Result<Vec<serde_json::Value>> {
    let mut rows = Vec::new();
    for patrol in Patrol::PACKS {
        let scenario = Scenario {
            stage,
            seed,
            patrol,
        };
        for plan in Plan::ALL {
            rows.push(scenario.row(plan, protocol)?);
        }
    }
    Ok(rows)
}

/// Publish a complete, fixed-count dataset only after the last trial succeeds.
pub(crate) fn series(split: &str, out: &mut impl Write) -> Result<()> {
    let (protocol, seeds): (Protocol, &[u32]) = match split {
        "pilot" => (Protocol::Repeat, &[0, 1, 2]),
        "holdout" => (Protocol::Repeat, &[101, 211, 307, 401, 503, 601, 701, 809]),
        "openings" => (
            Protocol::FollowWithCover,
            &[997, 1009, 1103, 1213, 1301, 1409, 1511, 1601],
        ),
        _ => return Err("expected pilot, holdout or openings".into()),
    };
    let mut rows = Vec::new();
    for stage in 1..=29 {
        for &seed in seeds {
            rows.extend(matrix(stage, seed, protocol)?);
        }
    }
    let report = json!({"protocol":protocol, "split":split, "rows":rows});
    serde_json::to_writer(out, &report)?;
    Ok(())
}

/// Revisit an exact reported history, stopping at the selected boundary.
fn prefix(mission: Scenario, text: &str) -> Result<Battle> {
    if text.len() > 90 {
        return Err("oversized strategy list".into());
    }
    let phases = text
        .split(',')
        .map(str::parse)
        .collect::<std::result::Result<Vec<Plan>, _>>()?;
    if phases.len() > 10 {
        return Err("at most ten phases".into());
    }
    let battle = mission.play(phases.iter().copied())?;
    let played = battle.turn - i32::from(battle.status != Status::Won);
    if played != i32::try_from(phases.len())? {
        return Err("phase after terminal outcome".into());
    }
    Ok(battle)
}

/// Show the full privileged trace of a completed match or one partial history.
fn trace(b: &Battle, out: &mut impl Write) -> Result<()> {
    let result = Outcome::checked(b)?;
    let tape = b.tape.as_ref().ok_or("recording disabled")?;
    for n in 1..=tape.len() {
        super::capture::describe(n, &tape.decision(n)?, out)?;
    }
    writeln!(
        out,
        "{} {}",
        tape.digest()?,
        serde_json::to_string(&result)?
    )?;
    Ok(())
}

fn location(args: &mut impl Iterator<Item = String>) -> Result<(usize, u32)> {
    Ok((
        args.next().ok_or("missing stage")?.parse()?,
        args.next().ok_or("missing seed")?.parse()?,
    ))
}

fn scenario(stage: usize, seed: u32, args: &mut impl Iterator<Item = String>) -> Result<Scenario> {
    let patrol = args.next().ok_or("missing patrol")?.parse()?;
    Ok(Scenario {
        stage,
        seed,
        patrol,
    })
}

/// Dispatch a batch or log, e.g. `trial-log 1 0 live-v1 cover`.
pub(crate) fn run(
    cmd: &str,
    mut args: impl ExactSizeIterator<Item = String>,
    out: &mut impl Write,
    clock: &mut impl Write,
) -> Result<()> {
    let (stage, seed) = location(&mut args)?;
    match (cmd, args.len()) {
        ("trial-contact", 3) => {
            let mission = scenario(stage, seed, &mut args)?;
            Branch::at(mission, &mut args)?.film(out, clock)
        }
        ("trial-set", 0) => {
            for row in matrix(stage, seed, Protocol::Repeat)? {
                writeln!(out, "{row}")?;
            }
            Ok(())
        }
        ("trial-prefix", 2) => {
            let mission = scenario(stage, seed, &mut args)?;
            let battle = prefix(mission, &args.next().ok_or("expected list of strategies")?)?;
            trace(&battle, out)
        }
        ("trial-tree", 2) => {
            let mission = scenario(stage, seed, &mut args)?;
            let phases = args.next().ok_or("missing phase bound")?.parse()?;
            tree::report(mission, phases, out)
        }
        ("trial-log" | "trial-opener", 2) => {
            let protocol = if cmd == "trial-log" {
                Protocol::Repeat
            } else {
                Protocol::FollowWithCover
            };
            let mission = scenario(stage, seed, &mut args)?;
            let plan = args.next().ok_or("missing plan")?.parse()?;
            trace(&mission.finish(plan, protocol)?, out)
        }
        _ => Err(concat!(
            "expected trial-set STAGE SEED or trial-log / trial-opener / trial-prefix / ",
            "trial-tree / trial-contact with STAGE SEED PACK and a plan, history, ",
            "phase limit or history and squad slot"
        )
        .into()),
    }
}

/// Play any proposed settings without changing the standard city command.
pub(crate) fn viewer(args: &mut impl ExactSizeIterator<Item = String>) -> Result<Game> {
    let (stage, seed) = location(args)?;
    let mission = scenario(stage, seed, args)?;
    let mut game = Game::city(stage, seed, args.len() == 0)?;
    game.battle.patrol = mission.patrol;
    Ok(game)
}

/// Take over a verified history. For example, select slot four after two phases.
pub(crate) fn resume(args: &mut impl ExactSizeIterator<Item = String>) -> Result<Game> {
    let (id, key) = location(args)?;
    let start = scenario(id, key, args)?;
    let shot = Branch::at(start, args)?;
    let Branch {
        mission,
        script,
        slot,
    } = shot;
    let Scenario { stage, seed, .. } = mission;
    let mut battle = prefix(mission, &script)?;
    Outcome::checked(&battle)?;
    battle.tape = None;
    let centre = battle.unit(slot).ok_or("missing operative")?.pos;
    battle.select(slot);
    let mut game = Game::city(stage, seed, args.len() == 0)?;
    game.battle = battle;
    game.lens = super::view::Lens::Close;
    game.look(centre)?;
    Ok(game)
}
