//! Corrupt one interior cell without changing either valid landing.

use proptest::prelude::*;

use super::{Board, District};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]
    #[test]
    fn a_link_cannot_tunnel_through_a_new_floor(
        stage in 1..=29_usize,
        upper in 0..2_usize,
        step in 0..5_usize,
        roof in any::<bool>(),
    ) {
        let original = include_str!("../../sections").split("\n\n").nth(stage - 1)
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
