//! Use repeated relaxation and segment intersection as independent oracles
//! for cheapest paths and symmetric sight lines on generated boards.
use std::collections::BTreeMap;

use proptest::prelude::*;
use rstest::rstest;

use super::{Board, Cells, Partition, Pos, Side};

/// Compare A* against repeated relaxation on a small unrestricted grid.
fn oracle(board: &Board, from: Pos, to: Pos) -> Option<i32> {
    let mut prices = BTreeMap::from([(from, 0)]);
    for _ in 0..board.floor.len() {
        let before = prices.clone();
        for (p, cost) in &before {
            let neighbours = board
                .floor
                .iter()
                .filter_map(|&q| cost_of(board, *p, q).map(|step| (q, cost + step)));
            for (q, candidate) in neighbours {
                let current = prices.entry(q).or_insert(candidate);
                *current = (*current).min(candidate);
            }
        }
        if prices == before {
            break;
        }
    }
    prices.get(&to).copied()
}

/// Test a unit square by enumerating its four faces, independently of A*.
fn cost_of(board: &Board, a: Pos, b: Pos) -> Option<i32> {
    if a.planar(b) == 1 {
        return match board.partitions.get(a, b) {
            Some(Partition::Wall) => None,
            Some(Partition::Door) => Some(8),
            None => Some(4),
        };
    }
    let square = Cells::from([a, b, Pos(a.0, b.1, 0), Pos(b.0, a.1, 0)]);
    let diagonal = a.planar(b) == 2 && square.len() == 4;
    if !diagonal || !square.is_subset(&board.floor) {
        return None;
    }
    (!board
        .partitions
        .iter()
        .any(|(side, _)| square.contains(&side.front) && square.contains(&side.back)))
    .then_some(6)
}

/// A bit per cell determines whether its positive neighbours have a partition.
fn layout(mask: u16, sides: u32, doors: u32) -> Board {
    let mut board = Board::default();
    for i in 0_i32..16 {
        let p = Pos(i.rem_euclid(4), i.div_euclid(4), 0);
        if mask & (1 << i) != 0 {
            board.floor.insert(p);
        }
        add_sides(&mut board, p, i, (sides, doors));
    }
    board.floor.extend([Pos(0, 0, 0), Pos(3, 3, 0)]);
    board
}

/// Double the coordinates so the corners are exact integers. If the segment
/// spans the axis, endpoints on opposite sides of its line imply intersection.
fn touches(a: Pos, b: Pos, edge: Side) -> bool {
    let Pos(x, y, _) = edge.front;
    let cross = |u: i32, v: i32| (b.0 - a.0) * (v - 2 * a.1) - (b.1 - a.1) * (u - 2 * a.0);
    let rear = cross(2 * x - 1, 2 * y - 1);
    if edge.front.0 == edge.back.0 {
        (a.1 < y) != (b.1 < y) && rear * cross(2 * x + 1, 2 * y - 1) <= 0
    } else {
        (a.0 < x) != (b.0 < x) && rear * cross(2 * x - 1, 2 * y + 1) <= 0
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]
    #[test]
    fn least_cost(
        mask in any::<u16>(),
        sides in prop_oneof![Just(0), any::<u32>()],
        doors in any::<u32>(),
    ) {
        let (start, end) = (Pos(0, 0, 0), Pos(3, 3, 0));
        let board = layout(mask, sides, doors);
        for (a, b) in [(start, end), (end, start)] {
            let price = board.route(a, b, &Cells::new()).map(|route| route.ap);
            prop_assert_eq!(price, oracle(&board, a, b), "minimum AP from {:?} to {:?}", a, b);
        }
    }

    #[test]
    fn exact_sight(
        ax in -14..=14, ay in -10..=10,
        bx in -14..=14, by in -10..=10,
        x in -14..=14, y in -10..=10,
        axis in 0..=1, door in any::<bool>(),
    ) {
        let (a, b) = (Pos(ax, ay, 0), Pos(bx, by, 0));
        let edge = Side::between(Pos(x, y, 0), Pos(x + axis, y + 1 - axis, 0));
        let mut board = Board::default();
        let kind = if door { Partition::Door } else { Partition::Wall };
        board.partitions.insert(edge, kind).expect("valid single edge");
        prop_assert_eq!(board.sight(a, b), !touches(a, b, edge), "ray past {:?}", edge);
        prop_assert_eq!(board.sight(a, b), board.sight(b, a), "symmetry across {:?}", edge);
    }
}

#[rstest]
fn no_corner_cut(
    #[values(1, 2, 4, 512)] bit: u32,
    #[values(Partition::Wall, Partition::Door)] kind: Partition,
) {
    let a = Pos(0, 0, 0);
    let b = Pos(1, 1, 0);
    let doors = if kind == Partition::Door { bit } else { 0 };
    let board = layout(u16::MAX, bit, doors);
    assert_eq!(board.partitions.iter().count(), 1, "one side of the square");
    assert!(
        !board.can_step(a, b, &Cells::new()),
        "diagonal crossed face {bit} of {kind:?}"
    );
    assert!(!board.sight(a, b), "ray clipped the end of a closed side");
    assert!(
        board.sight(a, Pos(-1, 1, 0)) || board.sight(a, Pos(1, -1, 0)),
        "the other corners should still have a view"
    );
}

/// Decode the two outgoing edges for one cell in the model.
fn add_sides(board: &mut Board, p: Pos, i: i32, (sides, doors): (u32, u32)) {
    for axis in 0..2 {
        let bit = 1_u32 << (2 * i + axis);
        if sides & bit == 0 {
            continue;
        }
        let end = Pos(p.0 + axis, p.1 + 1 - axis, 0);
        let kind = if doors & bit == 0 {
            Partition::Wall
        } else {
            Partition::Door
        };
        board
            .partitions
            .insert(Side::between(p, end), kind)
            .expect("one edge per side");
    }
}
