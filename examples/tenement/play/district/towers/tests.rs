//! A landmark has a unique venue, mass, and usable neighbouring floor space.
use super::*;

#[rstest::rstest]
#[case(".", "missing deployment")]
#[case("2", "duplicate post")]
fn deployment_numbers_are_mandatory(#[case] edit: &str, #[case] message: &str) {
    let section = include_str!("../../sections")
        .split("\n\n")
        .next()
        .expect("missing site");
    let mut map = District::generate(1, 0).expect("test fixture generate");
    map.board = Board::default();
    map.load_grid(&mut section.lines())
        .expect("test fixture load grid");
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
        let mut map = District::tower(id, 0).expect("test fixture tower");
        // The sloped handrail should hide boots at its posts. Test for
        // accidental obstructions from the surrounding architecture.
        map.stamps.retain(|(key, ..)| !key.starts_with("n."));
        for (&p, &q) in &map.board.links {
            if p.2 >= q.destination.2 {
                continue;
            }
            let view = map
                .slice(Pos(p.0 + 5, p.1 - 5, p.2))
                .expect("test fixture slice");
            let (_, layers) =
                crate::district::assemble_at(&view, (544, 452)).expect("test fixture assemble at");
            let count = layers.climb_obstructions(q.kind == crate::play::board::LinkKind::Stairs);
            if count > 0 {
                let blocked = crate::district::climb_blockers(
                    &view,
                    q.kind == crate::play::board::LinkKind::Stairs,
                )
                .expect("test fixture climb blockers");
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
        stages.push(District::tower(id, 0).expect("test fixture tower"));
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
