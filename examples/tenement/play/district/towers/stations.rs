//! Claim solid work areas before the room and route checks accept a district.
use super::{Cells, District, EXIT, Pos, SWITCH, shell::Shell};
use crate::{
    Result,
    play::{
        board::Board,
        cast::{Deployment, Placement},
        district::RESIDENTS,
    },
};

impl District {
    /// Test the full rectangle before removing any floor. For example, neither
    /// of Ada's supports may stand across a sill or within a stair opening.
    pub(super) fn assign(&mut self, shell: &Shell) -> Result<()> {
        self.cast = Deployment::at(self.id)?;
        let reserved = self
            .crew
            .into_iter()
            .chain(self.hostiles())
            .chain(RESIDENTS)
            .chain([self.cache, EXIT, SWITCH])
            .chain(self.board.links.keys().copied())
            .chain(shell.thresholds(&self.board))
            .collect::<Cells>();
        for post in self.cast.stations() {
            occupy(&mut self.board, &reserved, post)?;
        }
        Ok(())
    }
}

/// An empty cell above the far end matters for overhanging antennae and cranes.
fn headroom(board: &Board, post: Placement, Pos(x, y, z): Pos) -> bool {
    let [_, height] = post.actor.pivot;
    let upper = Pos(x, y, z + 1);
    height < 166 || !(board.floor.contains(&upper) || board.cover.contains(&upper))
}

/// Registration is north-west first. Inspect every internal edge in each direction.
fn occupy(board: &mut Board, reserved: &Cells, post: Placement) -> Result<()> {
    check_clearance(board, reserved, post)?;
    for p in post.cells() {
        board.floor.remove(&p);
        board.cover.insert(p);
    }
    Ok(())
}

/// Validate the entire footprint before changing any support square.
fn check_clearance(board: &Board, reserved: &Cells, post: Placement) -> Result<()> {
    let name = &post.actor.name;
    if !board.floor.contains(&post.at) {
        return Err(format!("unsupported post for {name} at {:?}", post.at).into());
    }
    for p in post.cells() {
        if blocked_cell(board, reserved, post, p) {
            return Err(format!("no clearance for {name} at {p:?}").into());
        }
    }
    if straddles_partition(board, post) {
        return Err(format!("{name} straddles a partition").into());
    }
    Ok(())
}

/// A fitting needs an open support cell and its declared vertical clearance.
fn blocked_cell(board: &Board, reserved: &Cells, post: Placement, p: Pos) -> bool {
    !board.floor.contains(&p) || reserved.contains(&p) || !headroom(board, post, p)
}

/// An internal wall or door divides a machine even when every cell is floor.
fn straddles_partition(board: &Board, post: Placement) -> bool {
    board
        .partitions
        .iter()
        .any(|(side, _)| post.contains(side.back) && post.contains(side.front))
}

#[cfg(test)]
mod tests {
    //! A failed placement must leave every potential support intact.
    use super::*;
    use crate::play::{
        board::{Partition, Side},
        cast::{Id, roster},
    };

    #[rstest::fixture]
    fn open_stage() -> (Board, Placement) {
        let actor = roster().expect("roster").person(Id(40)).expect("Bandstand");
        let placement = Placement {
            actor,
            at: Pos(0, 0, 0),
        };
        let mut board = Board::default();
        board.floor = placement.cells().collect();
        (board, placement)
    }

    #[rstest::rstest]
    #[case::wall(Partition::Wall, Pos(0, 2, 0), Pos(1, 2, 0))]
    #[case::door(Partition::Door, Pos(2, 1, 0), Pos(2, 2, 0))]
    fn reject_a_divided_base(
        open_stage: (Board, Placement),
        #[case] kind: Partition,
        #[case] a: Pos,
        #[case] b: Pos,
    ) {
        let (mut board, post) = open_stage;
        let side = Side::between(a, b);
        board.partitions.insert(side, kind).expect("valid side");
        let result = occupy(&mut board, &Cells::new(), post);
        assert!(
            result
                .expect_err("straddled partition")
                .to_string()
                .contains("partition"),
            "the side through an otherwise valid footprint must reject the machine"
        );
        assert_eq!(board.floor.len(), 9, "refusal must retain the whole floor");
        assert!(
            board.cover.is_empty(),
            "refusal cannot leave an invisible blocker"
        );
    }

    #[rstest::rstest]
    #[case::foot(Pos(2, 2, 0), false)]
    #[case::ceiling(Pos(2, 2, 1), false)]
    #[case::adjacent(Pos(3, 2, 1), true)]
    fn protect_overhangs_and_posts(
        open_stage: (Board, Placement),
        #[case] p: Pos,
        #[case] fits: bool,
    ) {
        let (mut board, post) = open_stage;
        let mut keep = Cells::new();
        if p.2 == 0 {
            keep.insert(p);
        } else {
            board.floor.insert(p);
        }
        assert_eq!(
            occupy(&mut board, &keep, post).is_ok(),
            fits,
            "intrusion at {p:?}"
        );
    }
}
