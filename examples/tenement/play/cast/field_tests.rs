//! Live assignment, geometry and readback contracts across all three books.
use rstest::rstest;

use crate::play::{Battle, District, Pos, board::Cells};

#[rstest]
fn bandstand_occupies_all_nine_squares() {
    let map = District::tower(26, 0).expect("stage The Home Crowd");
    let empty = Cells::new();
    for x in -1..=1 {
        for y in -3..=-1 {
            let foot = Pos(x, y, 0);
            assert!(
                map.board.route(map.crew[0], foot, &empty).is_none(),
                "a route cannot end inside Bandstand at {foot:?}"
            );
            assert!(
                map.board.cover.contains(&foot),
                "a shot must not cross the base at {foot:?}"
            );
        }
    }
}

#[rstest]
fn the_subway_crew_never_become_targets() {
    let battle = Battle::new(District::tower(12, 0).expect("the Local")).expect("deploy");
    for p in [Pos(4, 2, 0), Pos(5, 5, 0)] {
        assert!(
            matches!(battle.preview(p), crate::play::Order::Denied(_)),
            "the crew at {p:?} occupy their working space without offering a shot"
        );
    }
}

#[rstest]
fn all_assigned_appearances_keep_their_ground_and_task() {
    use super::Duty;

    let mut appearances = [0; 4];
    for stage in 1..=29 {
        let map = District::tower(stage, 0).expect("expanded district");
        for part in map.cast.parts() {
            match part.duty {
                Duty::Cargo => appearances[0] += 1,
                Duty::Rescue(_) => appearances[1] += 1,
                Duty::Station(_) => appearances[2] += 1,
                Duty::Line | Duty::Shield | Duty::Powered => {
                    appearances[3] += 1;
                    assert_eq!(
                        part.actor.span,
                        [1, 1],
                        "a moving actor must clear a doorway"
                    );
                }
            }
        }
        assert_stations_claim_space(&map, stage);
        let compact = District::generate(stage, 0).expect("comparison layout");
        assert!(
            compact.cast.parts().is_empty(),
            "comparison layout {stage} received campaign occupants"
        );
    }
    assert_eq!(
        appearances,
        [1, 2, 74, 30],
        "check cargo, tenants, posts and active uniforms"
    );
}

/// Every station takes ownership of each support tile in its footprint.
fn assert_stations_claim_space(map: &District, stage: usize) {
    for post in map.cast.stations() {
        for tile in post.cells() {
            assert!(
                map.board.cover.contains(&tile) && !map.board.floor.contains(&tile),
                "operation {stage}, {} leaves an unclaimed support at {tile:?}",
                post.actor.name
            );
        }
    }
}
