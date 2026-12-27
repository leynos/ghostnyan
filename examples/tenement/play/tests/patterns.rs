//! Exhaustively check the authored cover-row combinations against reachability.

use super::{CREW, Cells, District, EXIT, Pos, SWITCH, TestResult};

/// Flip each generated cover column to the row selected by the bit mask.
fn alternate_rows(floor: &mut Cells, columns: &[i32], mask: u32) {
    for (bit, &x) in columns.iter().enumerate() {
        let row = if mask & (1 << bit) == 0 { 0 } else { 2 };
        floor.remove(&Pos(x, row, 0));
        floor.insert(Pos(x, 2 - row, 0));
    }
}

/// Return cells unreachable by orthogonal steps or the authored vertical links.
fn unreachable(map: &District, floor: &Cells) -> Cells {
    let mut remaining = floor.clone();
    let mut stack = vec![EXIT];
    while let Some(p @ Pos(x, y, z)) = stack.pop() {
        if !remaining.remove(&p) {
            continue;
        }
        stack.extend([
            Pos(x + 1, y, z),
            Pos(x - 1, y, z),
            Pos(x, y + 1, z),
            Pos(x, y - 1, z),
        ]);
        stack.extend(map.board.links.get(&p).map(|link| link.destination));
    }
    remaining
}

/// Enumerate the two possible rows in every generated cover column.
fn check_patterns(map: &District) {
    let columns = (-2..=map.extra).step_by(2).collect::<Vec<_>>();
    let mut floor = map.board.floor.clone();
    let mut required = Cells::from(CREW);
    required.extend(map.hostiles());
    required.extend([SWITCH, map.cache]);
    required.extend(map.board.links.keys().copied());
    if map.id == 1 {
        required.extend([Pos(-5, 2, 0), Pos(-2, -2, 0)]);
    }
    for mask in 0..1_u32 << columns.len() {
        alternate_rows(&mut floor, &columns, mask);
        let remaining = unreachable(map, &floor);
        assert!(
            required.is_subset(&floor) && remaining.is_disjoint(&required),
            "disconnected mission {} width extension {} mask {mask:b}",
            map.id,
            map.extra
        );
    }
}

#[test]
fn cover_patterns_preserve_access() -> TestResult<()> {
    for id in 1..=29 {
        for seed in 0..3 {
            check_patterns(&District::generate(id, seed)?);
        }
    }
    Ok(())
}
