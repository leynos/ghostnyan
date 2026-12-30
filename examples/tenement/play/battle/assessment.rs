//! Exercise defender decisions through the live player and coordination boundaries.

use rstest::rstest;

use super::{Battle, District, Intent, Pos, Result};

#[rstest]
#[case::single_route(false)]
#[case::two_commands(true)]
fn remember_crossing(#[case] stop: bool) {
    let mut b = Battle::new(District::generate(18, 0).expect("test fixture generate"))
        .expect("test fixture new");
    b.map.board.floor = (-4..=4).map(|x| Pos(x, 0, 0)).collect();
    b.map.board.cover.clear();
    b.map.board.links.clear();
    for i in [1, 2, 3, 5, 6] {
        b.edit(i, |u| u.hp = 0);
    }
    b.edit(0, |u| u.pos = Pos(-4, 0, 0));
    b.edit(4, |u| u.pos = Pos(0, 2, 0));
    b.observe();
    assert_eq!(b.contacts[4], None, "start outside the guard's range");
    if stop {
        b.act(Pos(1, 0, 0))
            .expect("test fixture act")
            .expect("expected a walk into view");
    }
    b.act(Pos(4, 0, 0))
        .expect("test fixture act")
        .expect("expected a walk beyond view");
    assert!(b.sightings(Pos(0, 2, 0)).is_empty(), "the guard lost sight");
    assert_eq!(
        b.goal(4),
        Some(Pos(1, 0, 0)),
        "remember the last visible step"
    );
}

#[rstest]
#[case::detour(false, Pos(0, 1, 0))]
#[case::upstairs(true, Pos(0, 1, 1))]
fn shield_takes_detour(#[case] upstairs: bool, #[case] expected: Pos) {
    let mut b = Battle::new(District::generate(18, 0).expect("test fixture generate"))
        .expect("test fixture new");
    b.map.board.floor = [
        Pos(0, 0, 0),
        Pos(0, 1, 0),
        Pos(1, 1, 0),
        Pos(2, 1, 0),
        Pos(2, 0, 0),
    ]
    .into();
    b.map.board.cover.clear();
    b.map.board.links.clear();
    let guard = if upstairs {
        let guard = Pos(0, 0, 1);
        b.map.board.floor = [Pos(0, 0, 0), expected, guard].into();
        b.map
            .board
            .link(Pos(0, 0, 0), expected, crate::play::board::LinkKind::Ladder)
            .expect("test fixture link");
        guard
    } else {
        Pos(2, 0, 0)
    };
    for i in [0, 1, 2, 3, 6] {
        b.edit(i, |u| u.hp = 0);
    }
    b.edit(4, |u| {
        u.pos = guard;
        u.hp = 15;
    });
    b.edit(5, |u| u.pos = Pos(0, 0, 0));
    assert_eq!(
        b.choose(5).expect("complete fixture operation"),
        Intent::Step(expected),
        "support must follow the open corridor"
    );
}

#[rstest]
fn contested_fallback_is_scored_again() {
    let mut b = Battle::new(District::generate(1, 0).expect("test fixture generate"))
        .expect("test fixture new");
    b.map.board.floor = (0..4).map(|x| Pos(x, 0, 0)).collect();
    b.map.board.cover.clear();
    for i in [1, 2, 3, 6] {
        b.edit(i, |u| u.hp = 0);
    }
    b.edit(0, |u| u.pos = Pos(0, 0, 0));
    b.edit(4, |u| {
        u.pos = Pos(1, 0, 0);
        u.hp = 15;
    });
    b.edit(5, |u| u.pos = Pos(3, 0, 0));
    b.record();
    b.begin().expect("apply test order");
    let actual = b.coordinated(4).expect("test fixture coordinated");
    let tape = b.tape.as_ref().expect("missing tape");
    let guard = tape
        .evaluations
        .iter()
        .filter(|evaluation| evaluation.actor == 4)
        .collect::<Vec<_>>();
    let [bid, fallback] = guard.as_slice() else {
        panic!("expected bid and fallback");
    };
    assert_eq!(
        bid.winner,
        Intent::Step(Pos(2, 0, 0)),
        "guard initially bids for the corridor"
    );
    assert_eq!(
        actual,
        Intent::Shoot(0),
        "only shot and wait remain after the grant"
    );
    assert_eq!(fallback.winner, actual, "audit the committed fallback");
    assert_eq!(fallback.total, 99, "the only legal shot beats waiting");
    assert_eq!(fallback.regret, 0, "fallback matches exhaustive evaluation");
    assert!(
        !fallback
            .choices
            .iter()
            .any(|(_, intent)| *intent == bid.winner),
        "exclude the reserved approach"
    );
    b.resolve(4, actual).expect("test fixture resolve");
    let recording = b.tape.as_ref().expect("missing recording");
    let committed = recording
        .evaluation(recording.len())
        .expect("missing committed evaluation");
    assert_eq!(
        committed.winner, actual,
        "review must show the committed fallback"
    );
}

#[rstest]
fn investigate_reachable_neighbour() {
    let mut b = Battle::new(District::generate(18, 0).expect("test fixture generate"))
        .expect("test fixture new");
    b.map.board.floor = [Pos(0, 0, 0), Pos(1, 0, 0), Pos(3, 0, 0)].into();
    b.map.board.links.clear();
    let (step, attempted) = b.approach(Pos(0, 0, 0), Pos(3, 0, 0), &super::Cells::new());
    assert!(attempted, "the report warrants a route");
    assert_eq!(step, Some(Pos(1, 0, 0)), "approach the isolated report");
}

/// Keep the planning horizon fixed while varying one relation operation.
#[derive(Clone, Copy, Debug)]
enum Comparison {
    FullScan,
    Incremental,
    FullGeneration,
}

impl Comparison {
    const fn scan(self) -> bool { matches!(self, Self::FullScan) }
    const fn full_generation(self) -> bool { matches!(self, Self::FullGeneration) }

    fn tactics(self) -> Result<super::tactics::Tactics> {
        let mut tactics = super::tactics::Tactics::new()?;
        tactics.scan = self.scan();
        tactics.full_generation = self.full_generation();
        Ok(tactics)
    }
}

#[rstest]
#[case::tenement(1, 0)]
#[case::radio(18, 1)]
fn policies_choose_the_same_commands(#[case] id: usize, #[case] seed: u32) {
    let reference = trial((id, seed), 0, false, Comparison::FullScan).expect("test fixture trial");
    let incremental =
        trial((id, seed), 0, false, Comparison::Incremental).expect("test fixture trial");
    let full = trial((id, seed), 0, false, Comparison::FullGeneration).expect("test fixture trial");
    assert_eq!(
        reference, incremental,
        "join policy must preserve decisions"
    );
    assert_eq!(
        incremental, full,
        "generation policy must preserve decisions"
    );
}

/// Compare the join, generation and search policies with the same horizon.
#[test]
#[ignore = "run explicitly in release mode for same-host timing evidence"]
fn paired_latency() {
    for (id, seed) in (1..=29).flat_map(|id| (0..3).map(move |seed| (id, seed))) {
        for hold in [0, 6] {
            for recording in [false, true] {
                let reference = trial((id, seed), hold, recording, Comparison::FullScan)
                    .expect("run the comparison");
                let incremental = trial((id, seed), hold, recording, Comparison::Incremental)
                    .expect("run the comparison");
                let full = trial((id, seed), hold, recording, Comparison::FullGeneration)
                    .expect("run the comparison");
                assert_eq!(
                    reference, incremental,
                    "decision mismatch for {id}/{seed}/{hold}/{recording}"
                );
                assert_eq!(
                    incremental, full,
                    "generation mismatch for {id}/{seed}/{hold}/{recording}"
                );
            }
        }
    }
}

/// Time deployment, complete play and defender decisions as separate spans.
fn trial(
    (id, seed): (usize, u32),
    hold: i32,
    recording: bool,
    variant: Comparison,
) -> Result<Vec<Intent>> {
    use std::{io::Write, time::Instant};
    let start = Instant::now();
    let tactics = variant.tactics()?;
    let mut b = Battle::with_tactics(District::generate(id, seed)?, super::Patrol::Live, tactics)?;
    if recording {
        b.record();
    }
    let setup = start.elapsed().as_nanos();
    let play_start = Instant::now();
    let mut log = Vec::new();
    let mut durations = Vec::new();
    for _ in 0..10 {
        if b.status != super::Status::Live {
            break;
        }
        if b.turn > hold {
            crate::play::matches::squad(&mut b)?;
        }
        if b.status != super::Status::Live {
            break;
        }
        b.begin()?;
        for i in 4..7 {
            let before = Instant::now();
            let choice = b.coordinated(i)?;
            durations.push(before.elapsed().as_nanos());
            b.resolve(i, choice)?;
            log.push(choice);
        }
    }
    let play = play_start.elapsed().as_nanos();
    if let Some(tape) = &b.tape {
        tape.replay()?;
    }
    writeln!(
        std::io::stdout().lock(),
        "trial,{id},{seed},{hold},{recording},{variant:?},{setup},{play},{},{},{durations:?}",
        b.work.routes,
        b.work.candidates
    )?;
    Ok(log)
}
