//! Two-activation lookahead over observed movement. Each leaf values progress
//! towards a remembered contact. No continuation spends live AP or draws rolls.
use super::{Cells, Intent, Pos};
use crate::play::board::Board;

#[derive(Clone, Copy, Default, Debug, Eq, PartialEq, serde::Serialize)]
pub(in crate::play) struct Work {
    pub input_changes: usize,
    pub generated: usize,
    pub expanded: usize,
    pub pruned: usize,
    pub omitted: usize,
    pub regret: i32,
    pub candidates: usize,
    pub routes: usize,
}

impl Work {
    /// Add one completed planner call to the match-level counters.
    pub(super) const fn accumulate(&mut self, call: Self) {
        self.input_changes += call.input_changes;
        self.generated += call.generated;
        self.expanded += call.expanded;
        self.pruned += call.pruned;
        self.omitted += call.omitted;
        self.regret += call.regret;
        self.candidates += call.candidates;
        self.routes += call.routes;
    }
}

#[derive(Clone, Copy)]
pub(super) struct Search<'a> {
    pub board: &'a Board,
    pub goal: Pos,
    pub occupied: &'a Cells,
}

type Winner = (i32, std::cmp::Reverse<Intent>);

impl Search<'_> {
    const fn score(self, p: Pos) -> i32 { 64 - p.planar(self.goal) - 8 * (p.2 - self.goal.2).abs() }
    /// Ordinary steps gain at most two. A stair may reach the goal.
    fn ceiling(self, p: Pos) -> i32 {
        if self.board.links.contains_key(&p) {
            64
        } else {
            self.score(p) + 2
        }
    }
    fn continuation(self, p: Pos) -> i32 {
        self.board
            .edges(p, self.occupied)
            .map(|(q, _)| self.score(q))
            .fold(self.score(p), i32::max)
    }
    /// Keep wait as an executable fallback when the work limit is zero.
    fn solve(self, choices: &[(i32, Intent)], limit: usize) -> (Winner, Work) {
        let mut best = (0, std::cmp::Reverse(Intent::Wait));
        let mut work = Work::default();
        let mut used = 0;
        for &(score, intent) in choices {
            let Intent::Step(p) = intent else {
                best = best.max((score, std::cmp::Reverse(intent)));
                continue;
            };
            if score + self.ceiling(p) < best.0 {
                work.pruned += 1;
                continue;
            }
            if used >= limit {
                work.omitted += 1;
                continue;
            }
            used += 1;
            work.expanded += 1;
            best = best.max((score + self.continuation(p), std::cmp::Reverse(intent)));
        }
        (best, work)
    }
    /// Enumerate complete paths independently for audit runs.
    fn exhaustive(self, choices: &[(i32, Intent)]) -> Winner {
        let mut best = (0, std::cmp::Reverse(Intent::Wait));
        for &(base, intent) in choices {
            let Intent::Step(p) = intent else {
                best = best.max((base, std::cmp::Reverse(intent)));
                continue;
            };
            for q in std::iter::once(p).chain(self.board.edges(p, self.occupied).map(|(q, _)| q)) {
                best = best.max((base + self.score(q), std::cmp::Reverse(intent)));
            }
        }
        best
    }
    pub(super) fn plan(
        self,
        choices: &[(i32, Intent)],
        (limit, audit): (usize, bool),
    ) -> (Intent, i32, Work) {
        let ((score, winner), mut work) = self.solve(choices, limit);
        if audit {
            work.regret += self.exhaustive(choices).0 - score;
        }
        (winner.0, score, work)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use rstest::rstest;

    use super::{Board, Cells, Intent, Pos, Search};

    fn grid() -> Board {
        let mut b = Board::default();
        b.floor
            .extend((-3..=3).flat_map(|x| (-3..=3).map(move |y| Pos(x, y, 0))));
        b
    }

    #[rstest]
    #[case(0, 0)]
    #[case(1, 1)]
    fn cut_counts(#[case] limit: usize, #[case] expected: usize) {
        let board = grid();
        let problem = Search {
            board: &board,
            goal: Pos(3, 3, 0),
            occupied: &Cells::new(),
        };
        let choices = [
            (0, Intent::Step(Pos(1, 1, 0))),
            (0, Intent::Step(Pos(-1, -1, 0))),
        ];
        let (intent, _, work) = problem.plan(&choices, (limit, true));
        assert_eq!(work.expanded, expected, "must respect limit");
        if limit == 0 {
            assert_eq!(intent, Intent::Wait, "fallback must be legal");
            assert_eq!(work.omitted, 2, "both branches omitted");
            assert!(work.regret > 0, "budget cut loses progress");
        } else {
            assert_eq!(work.pruned, 1, "bound must remove the worse branch");
            assert_eq!(work.regret, 0, "safe prune preserves value");
        }
    }

    proptest! {
        #[test]
        fn exact_ordering(mask in any::<u16>(),x in -3..4_i32,y in -3..4_i32,limit in 0..10_usize){
            let mut board=grid();
            board.floor.insert(Pos(3,0,1));
            board.link(Pos(1,0,0),Pos(3,0,1), crate::play::board::LinkKind::Stairs).expect("stair");
            let occupied=(0..16_i32).filter(|i|mask & (1<<i)!=0).map(|i|Pos(i.rem_euclid(4)-2,i.div_euclid(4)-2,0)).collect();
            let search=Search{board:&board,occupied:&occupied,goal:Pos(x,y,0)};
            let choices=board.edges(Pos(0,0,0),&occupied).map(|(p,cost)|(-cost,Intent::Step(p))).collect::<Vec<_>>();
            let exact=search.exhaustive(&choices);
            let (complete, _)=search.solve(&choices,usize::MAX);
            prop_assert_eq!(complete,exact);
            let (result, bounded)=search.solve(&choices,limit);
            prop_assert!(bounded.expanded<=limit);
            prop_assert!(result<=exact);
        }
    }
}

#[cfg(test)]
mod scenario {
    //! Compare the planner's actual cut with the full two-branch oracle.
    use rstest_bdd_harness_bevy::{BevyAttributePolicy, BevyHarness, BevyScenario};
    use rstest_bdd_macros::{given, scenario, then, when};

    use super::{Board, Cells, Intent, Pos, Search, Winner, Work};

    const OPTIONS: [(i32, Intent); 2] = [
        (0, Intent::Step(Pos(1, 1, 0))),
        (0, Intent::Step(Pos(-1, -1, 0))),
    ];

    fn approach<'a>(board: &'a Board, occupied: &'a Cells) -> Search<'a> {
        Search {
            board,
            occupied,
            goal: Pos(3, 3, 0),
        }
    }

    #[given("a small exhaustive search with two approaches")]
    fn baseline(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
        let mut board = Board::default();
        board
            .floor
            .extend((-3..=3).flat_map(|x| (-3..=3).map(move |y| Pos(x, y, 0))));
        let expected = approach(&board, &Cells::new()).exhaustive(&OPTIONS);
        assert_eq!(expected.1.0, OPTIONS[0].1, "the first approach must win");
        scenario.with_world(|w| {
            w.insert_non_send(board);
            w.insert_non_send(expected);
        });
    }

    #[when("the planner prunes the weaker continuation")]
    fn prune(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
        scenario.with_world(|w| {
            let result = approach(w.non_send::<Board>(), &Cells::new()).plan(&OPTIONS, (2, false));
            w.insert_non_send(result);
        });
    }

    #[then("the value and stable winner match the exhaustive search")]
    fn compare(#[from(rstest_bdd_harness_context)] scenario: &BevyScenario) {
        scenario.with_world(|w| {
            let (score, winner) = *w.non_send::<Winner>();
            let (actual, value, work) = *w.non_send::<(Intent, i32, Work)>();
            assert_eq!(
                (work.expanded, work.pruned, work.omitted),
                (1, 1, 0),
                "one safe cut must save work"
            );
            assert_eq!(
                (actual, value),
                (winner.0, score),
                "cut changed the optimum"
            );
        });
    }
    #[scenario(path="examples/tenement/play/battle/knowledge.feature",index=2,harness=BevyHarness,attributes=BevyAttributePolicy)]
    fn exact_cut() {}
}
