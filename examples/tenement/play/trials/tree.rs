//! Bounded self-play. A branch is a complete history of squad choices, not a pose.
use std::collections::BTreeSet;

use serde_json::json;
use stateright::{Checker, Model, Property, StateRecorder};

use super::{Outcome, Plan, Result, Scenario, Status};

/// Five phases admit at most 364 prefixes, including deployment.
const MAX_PHASES: usize = 5;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct Node {
    history: Vec<Plan>,
    sample: std::result::Result<Outcome, String>,
}

impl Node {
    /// Rebuild the circuit and its observer history instead of hashing a Bevy world.
    fn after(scenario: Scenario, history: Vec<Plan>) -> Self {
        let sample = scenario
            .play(history.iter().copied())
            .and_then(|b| Outcome::checked(&b))
            .map_err(|e| e.to_string());
        Self { history, sample }
    }

    fn won(&self) -> bool { self.sample.as_ref().is_ok_and(|r| r.status == Status::Won) }

    fn casualty(&self) -> bool { self.sample.as_ref().is_ok_and(|r| r.survivors < 4) }

    fn open(&self, bound: usize) -> bool {
        self.history.len() < bound && self.sample.as_ref().is_ok_and(|s| s.status == Status::Live)
    }
}

#[derive(Clone, Copy, Debug)]
struct Tree {
    mission: Scenario,
    bound: usize,
}

const VALID: &str = "all orders replay and satisfy the board and resource contracts";
const WIN: &str = "the package can reach the exit";
const DOWN: &str = "an operative can fall";

impl Model for Tree {
    type State = Node;
    type Action = Plan;

    fn init_states(&self) -> Vec<Node> { vec![Node::after(self.mission, Vec::new())] }

    fn actions(&self, state: &Node, actions: &mut Vec<Plan>) {
        if state.open(self.bound) {
            actions.extend(Plan::ALL);
        }
    }

    fn next_state(&self, state: &Node, action: Plan) -> Option<Node> {
        if !state.open(self.bound) {
            return None;
        }
        let mut history = state.history.clone();
        history.push(action);
        Some(Node::after(self.mission, history))
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::<Self>::always(VALID, |_, node| node.sample.is_ok()),
            Property::<Self>::sometimes(WIN, |_, node| node.won()),
            Property::<Self>::sometimes(DOWN, |_, node| node.casualty()),
        ]
    }
}

/// Reject incomplete searches even if a witness was found before the last layer.
fn completeness(nodes: &[Node], bound: usize) -> Result<()> {
    let mut expected = BTreeSet::from([Vec::new()]);
    for node in nodes {
        if !expected.remove(&node.history) {
            return Err(format!("unexpected branch {:?}", node.history).into());
        }
        if let Err(e) = &node.sample {
            return Err(format!("invalid history {:?}: {e}", node.history).into());
        }
        add_expected_children(&mut expected, node, bound);
    }
    if let Some(missing) = expected.first() {
        return Err(format!("missing branch {missing:?}").into());
    }
    Ok(())
}

/// Extend the expected visit log only for a live branch below the phase bound.
fn add_expected_children(expected: &mut BTreeSet<Vec<Plan>>, node: &Node, bound: usize) {
    if node.open(bound) {
        for choice in Plan::ALL {
            let mut path = node.history.clone();
            path.push(choice);
            expected.insert(path);
        }
    }
}

#[derive(Debug)]
struct Census {
    nodes: Vec<Node>,
    win: Option<Vec<Plan>>,
    casualty: Option<Vec<Plan>>,
}

/// Stateright can replace a discovery with a later one. Take the shortest
/// witness from the verified visit log and cross-check the reported discovery.
fn earliest(
    nodes: &[Node],
    found: Option<&stateright::Path<Node, Plan>>,
    matches: fn(&Node) -> bool,
) -> Result<Option<Vec<Plan>>> {
    let first = nodes.iter().find(|n| matches(n));
    match (first, found) {
        (None, None) => Ok(None),
        (Some(node), Some(path))
            if matches(path.last_state()) && nodes.contains(path.last_state()) =>
        {
            Ok(Some(node.history.clone()))
        }
        _ => Err("Stateright witness disagrees with the checked histories".into()),
    }
}

impl Tree {
    /// Use one breadth-first worker. Reject a recording with any missing prefix.
    fn explore(self) -> Result<Census> {
        if !(1..=MAX_PHASES).contains(&self.bound) {
            return Err("expected between one and five phases".into());
        }
        let (visitor, read) = StateRecorder::<Self>::new_with_accessor();
        let checker = self
            .checker()
            .visitor(visitor)
            .threads(1)
            .spawn_bfs()
            .join();
        let mut findings = checker.discoveries();
        if let Some(fault) = findings.remove(VALID) {
            let bad = fault.last_state();
            return Err(format!("invalid {:?}: {:?}", bad.history, bad.sample).into());
        }
        let mut nodes = read();
        nodes.sort_by(|a, b| {
            a.history
                .len()
                .cmp(&b.history.len())
                .then(a.history.cmp(&b.history))
        });
        if !checker.is_done() || nodes.len() != checker.unique_state_count() {
            return Err("incomplete Stateright visit log".into());
        }
        completeness(&nodes, self.bound)?;
        Ok(Census {
            win: earliest(&nodes, findings.get(WIN), Node::won)?,
            casualty: earliest(&nodes, findings.get(DOWN), Node::casualty)?,
            nodes,
        })
    }
}

/// Export the actual visit log, e.g. four rounds can give 121 distinct histories.
pub(super) fn report(mission: Scenario, bound: usize, out: &mut impl std::io::Write) -> Result<()> {
    let census = Tree { mission, bound }.explore()?;
    let nodes = census
        .nodes
        .iter()
        .map(|n| json!({"history":n.history,"result":n.sample.as_ref().ok()}))
        .collect::<Vec<_>>();
    let result = json!({
        "stage":mission.stage,"seed":mission.seed,"pack":super::patrol_code(mission.patrol),"phases":bound,
        "states":nodes.len(),"win":census.win,"casualty":census.casualty,"nodes":nodes,
    });
    writeln!(out, "{result}")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    //! Compare the bounded worker to an explicit product of high-level commands.
    use rstest::{fixture, rstest};

    use super::*;
    use crate::play::{Battle, District, battle::Patrol};

    #[fixture]
    fn tenement() -> Tree {
        Tree {
            mission: Scenario {
                stage: 1,
                seed: 0,
                patrol: Patrol::Heavy,
            },
            bound: 4,
        }
    }

    #[rstest]
    fn all_pairs(tenement: Tree) {
        let tree = Tree {
            bound: 2,
            ..tenement
        };
        let mut census = tree.explore().expect("explore self-play states");
        let mut paths = vec![Vec::new()];
        for a in [Plan::Rush, Plan::Cover, Plan::Blackout] {
            paths.push(vec![a]);
            for b in [Plan::Rush, Plan::Cover, Plan::Blackout] {
                paths.push(vec![a, b]);
            }
        }
        assert_eq!(
            census.nodes.len(),
            13,
            "two phases need deployment and twelve choices"
        );
        for path in paths {
            let b = tree.mission.play(path.iter().copied()).expect("play trial");
            let node = census
                .nodes
                .iter()
                .find(|n| n.history == path)
                .expect("missing policy history");
            assert_eq!(
                node.sample,
                Ok(Outcome::checked(&b).expect("verify terminal state")),
                "direct execution must agree for {path:?}"
            );
        }
        assert!(
            census.win.is_none() && census.casualty.is_none(),
            "two phases cannot resolve this fixture"
        );
        census.nodes.pop();
        assert!(
            completeness(&census.nodes, 2).is_err(),
            "a skipped leaf invalidates the entire count"
        );
    }

    #[rstest]
    fn prefer_shortest_discovery(tenement: Tree) {
        let root = Node::after(tenement.mission, vec![]);
        let path = stateright::Path::from_actions(&tenement, root, &[Plan::Blackout; 4])
            .expect("no blackout path");
        let nodes = path.clone().into_states();
        assert!(
            path.last_state().casualty(),
            "the later winning discovery must also contain a casualty"
        );
        assert_eq!(
            earliest(&nodes, Some(&path), Node::casualty).expect("find first loss"),
            Some(vec![Plan::Blackout; 3]),
            "the first casualty precedes extraction"
        );
        assert!(
            earliest(&nodes, None, Node::casualty).is_err(),
            "a missing checker discovery must invalidate the run"
        );
    }

    #[rstest]
    fn broken_branch_is_a_violation(tenement: Tree) {
        let tree = Tree {
            mission: Scenario {
                stage: 0,
                ..tenement.mission
            },
            ..tenement
        };
        let failure = tree
            .explore()
            .expect_err("a malformed level must fail the property");
        assert!(
            failure.to_string().contains("invalid []"),
            "the failing root must be identified: {failure}"
        );
    }

    #[rstest]
    fn constructed_deployment_is_checked_before_any_order(tenement: Tree) {
        let valid = tenement.mission.deploy().expect("test fixture deploy");
        assert_eq!(
            valid.tape.as_ref().expect("missing tape").len(),
            0,
            "no command is recorded"
        );
        Outcome::checked(&valid).expect("test fixture checked");

        let mut district = District::tower(1, 0).expect("test fixture tower");
        district.crew[1] = district.crew[0];
        let mut invalid =
            Battle::with_patrol(district, Patrol::Heavy).expect("test fixture with patrol");
        invalid.record();
        assert_eq!(
            invalid.tape.as_ref().expect("missing tape").len(),
            0,
            "invalid deployment precedes commands"
        );
        let error = Outcome::checked(&invalid).expect_err("overlapping deployment must fail");
        assert!(
            error.to_string().contains("invalid occupancy"),
            "wrong deployment failure: {error}"
        );
    }

    #[rstest]
    fn bounded_histories_replay_witnesses_and_prune_terminal_nodes() {
        let tree = Tree {
            mission: Scenario {
                stage: 1,
                seed: 0,
                patrol: Patrol::Heavy,
            },
            bound: 4,
        };
        let census = tree.explore().expect("test fixture explore");
        assert!(
            census.nodes.iter().all(|node| node.sample.is_ok()),
            "every visited transition must replay to a valid outcome"
        );
        assert!(
            census.nodes.iter().all(|node| node.history.len() <= 4),
            "the state bound must hold for every visited node"
        );
        for node in &census.nodes {
            if node.open(tree.bound) {
                continue;
            }
            assert!(
                !census.nodes.iter().any(|other| {
                    other.history.len() == node.history.len() + 1
                        && other.history.starts_with(&node.history)
                }),
                "terminal or bound-reached history {:?} must have no children",
                node.history
            );
        }
        for (label, witness, predicate) in [
            ("win", census.win.as_ref(), Node::won as fn(&Node) -> bool),
            ("casualty", census.casualty.as_ref(), Node::casualty),
        ] {
            let history = witness.expect("expected Stateright witness");
            let direct = Node::after(tree.mission, history.clone());
            assert!(
                predicate(&direct),
                "{label} witness must replay to its reported outcome: {history:?}"
            );
        }
    }
}
