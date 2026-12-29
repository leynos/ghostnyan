//! A landmark has a unique venue, mass, and usable neighbouring floor space.
use super::*;
use crate::play::embedded::sections;

#[path = "checkout.rs"]
mod checkout;

#[rstest::rstest]
#[case(".", "missing deployment")]
#[case("2", "duplicate post")]
fn deployment_numbers_are_mandatory(#[case] edit: &str, #[case] message: &str) {
    let section = sections().next().expect("missing site");
    let mut map = District::generate(1, 0).expect("generate compact map");
    map.board = Board::default();
    map.load_grid(&mut section.lines()).expect("load geometry");
    let altered = section.replacen('1', edit, 1);
    map.board = Board::default();
    let error = map
        .load_grid(&mut altered.lines())
        .expect_err("a post is missing");
    assert_eq!(error.to_string(), message, "diagnose the invalid post");
}

#[test]
fn landing_caps_are_local_to_the_cut() {
    assert_eq!(cutaway("+g.tread", 1), Some("g.tread"), "show next landing");
    assert_eq!(
        cutaway("+g.tread", 2),
        None,
        "do not expose the roof above a street"
    );
    assert_eq!(
        cutaway(":-e.plinth", 1),
        Some("-e.plinth"),
        "cap the temporary edge"
    );
    assert_eq!(
        cutaway(":-e.plinth", 0),
        None,
        "no lip across a walkable floor"
    );
}

#[rstest::rstest]
#[case("p.pagodaroof", 0)]
#[case("-p.pergola", 0)]
#[case("+-p.pergola@5x4", 0)]
#[case("p.skeleton", -1)]
#[case("p.suspension", -1)]
fn remove_overhead_art_at_its_top_floor(#[case] stamp: &str, #[case] last: i32) {
    assert_eq!(
        cutaway(stamp, last),
        Some(stamp.trim_start_matches('+')),
        "keep the exhibit visible in its hall"
    );
    assert_eq!(cutaway(stamp, last - 1), None, "uncover the upper gallery");
    assert_eq!(
        cutaway("p.iron", last - 1),
        Some("p.iron"),
        "retain the supporting columns"
    );
}

#[rstest::rstest]
#[case(1..=5)]
#[case(6..=10)]
#[case(11..=15)]
#[case(16..=20)]
#[case(21..=25)]
#[case(26..=29)]
fn sightlines_to_climbs(#[case] stages: std::ops::RangeInclusive<usize>) {
    let mut obstructions = Vec::new();
    for id in stages {
        let mut map = District::tower(id, 0).expect("generate expanded map");
        // The sloped handrail should hide boots at its posts. Test for
        // accidental obstructions from the surrounding architecture.
        map.stamps.retain(|(key, ..)| !key.starts_with("n."));
        for (&p, link) in &map.board.links {
            if p.2 >= link.destination.2 {
                continue;
            }
            let view = map
                .slice(Pos(p.0 + 5, p.1 - 5, p.2))
                .expect("cut the floor");
            let (_, scene) =
                crate::district::assemble_at(&view, (544, 452)).expect("assemble map section");
            let stairs = link.kind == crate::play::board::LinkKind::Stairs;
            if scene.climb_obstructions(stairs) > 0 {
                let blocked =
                    crate::district::climb_blockers(&view, stairs).expect("check landing");
                obstructions.push((id, p, blocked));
            }
        }
    }
    assert!(
        obstructions.is_empty(),
        "blocked by foreground scenery (stage, foot, samples): {obstructions:?}"
    );
}

#[test]
fn every_mission_has_its_own_landmark() {
    let mut stages = Vec::new();
    for id in 1..=29 {
        stages.push(District::tower(id, 0).expect("generate expanded map"));
    }
    for stage in &stages {
        let is_unique = |name: &str| {
            stages
                .iter()
                .filter(|s| s.stamps.iter().any(|v| material(v.0) == material(name)))
                .count()
                == 1
        };
        let mut scenic = stage
            .stamps
            .iter()
            .filter(|(key, ..)| material(key).starts_with("p."));
        assert!(
            scenic.any(|(name, p, ..)| { stage.board.cover.contains(p) && is_unique(name) }),
            "stage {} needs reserved space for distinctive scenery",
            stage.id
        );
    }
}

mod properties {
    //! Corrupt one interior cell without changing either valid landing.

    use proptest::prelude::*;

    use super::{Board, District, sections};

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]
        #[test]
        fn a_link_cannot_tunnel_through_a_new_floor(
            stage in 1..=29_usize,
            upper in 0..2_usize,
            step in 0..5_usize,
            roof in any::<bool>(),
        ) {
            let original = sections().nth(stage - 1)
                .expect("shipped site");
            let mut site = District::generate(stage, 0).expect("known district");
            site.board = Board::default();
            site.load_grid(&mut original.lines()).expect("unmodified section must be valid");
            let base = upper * 21 * 30;
            let area = original.get(base..base + 21 * 30).expect("storey");
            let foot = base + area.find('S').expect("stair");
            let mut edited = original.to_owned();
            let position = if roof { foot + 30 * (21 - step) } else { foot - 30 * step.max(1) };
            let expected = if roof { &b'-' } else { &b'^' };
            prop_assert_eq!(original.as_bytes().get(position), Some(expected));
            edited.replace_range(position..=position, ".");
            site.board = Board::default();
            let problem = site.load_grid(&mut edited.lines())
                .expect_err("a gap or closed ceiling is not a stair");
            prop_assert!(problem.to_string().contains("shaft"), "wrong failure: {}", problem);
        }
    }
}

/// Mutate real stamps without changing the loader or the board underneath.
#[rstest::rstest]
#[case("-w.flat3 8 1 0 1 1\n", "", "open perimeter")]
#[case("@room 8 1 0 6 9\n", "", "orphan door")]
#[case("-door.flat1 8 4 0", "-w.flat1 8 4 0", "no door")]
#[case("-door.flat1 8 4 0", "-door.flat3 8 4 0", "door panel")]
#[case("d.warm 8 5 0", "w.flat0 -8 2 0", "obstructed flight")]
#[case("d.warm 8 5 0", "-w.flat0 8 5 0", "duplicate partition")]
#[case("d.warm 8 5 0", "-door.flat1 -4 1 0", "threshold")]
fn malformed_buildings(#[case] needle: &str, #[case] edit: &str, #[case] expected: &str) {
    let raw = sections().next().expect("site");
    assert!(raw.contains(needle), "expected original stamp {needle}");
    let mut map = District::generate(1, 0).expect("compact");
    map.board = Board::default();
    let altered = raw.replacen(needle, edit, 1);
    let problem = check_shell(&mut map, &altered).expect_err("invalid section accepted");
    assert!(
        problem.to_string().contains(expected),
        "wrong rejection for {edit}: {problem}"
    );
}

#[test]
fn declared_breach_is_a_walkable_gap_between_intact_bays() {
    let map = District::tower(2, 0).expect("ruined tenement");
    let from = Pos(4, -3, 0);
    let to = Pos(5, -3, 0);
    assert!(
        map.board.floor.contains(&from) && map.board.floor.contains(&to),
        "breach must have floor on both sides"
    );
    assert_eq!(
        map.board.partitions.get(from, to),
        None,
        "the declared breach must have no wall"
    );
    assert_eq!(
        map.board
            .route(from, to, &Cells::new())
            .map(|route| (route.steps, route.ap)),
        Some((vec![from, to], 4)),
        "A* must use the opening in either direction at ordinary step cost"
    );
    let intact = Pos(4, -4, 0);
    assert!(
        !map.board.can_step(intact, Pos(5, -4, 0), &Cells::new()),
        "the adjacent bay must still block crossing"
    );
}

/// Parse borrowed corruptions without requiring static lifetime for their art.
fn check_shell(map: &mut District, section: &str) -> Result<()> {
    let mut lines = section.lines();
    map.load_grid(&mut lines)?;
    let mut shell = shell::Shell::default();
    for line in lines {
        let (key, rect) = rectangle(line)?;
        shell.record(&mut map.board, key, rect)?;
    }
    map.assign(&shell)?;
    shell.validate(&map.board)
}
