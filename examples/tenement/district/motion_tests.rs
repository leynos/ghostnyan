//! Assert the motion paths independently of changes in sprite silhouettes.
use proptest::prelude::*;
use rstest::rstest;

use super::pose;

type Family = (&'static str, u32, u32, (i64, i64), (i64, i64));

const FAMILIES: [Family; 20] = [
    ("tenant", 1, 1, (0, 0), (0, 0)),
    ("shield", 1, 1, (0, 0), (0, 0)),
    ("sparks", 16, 16, (0, 0), (0, 0)),
    ("glints", 16, 16, (0, 0), (0, 0)),
    ("pulse", 16, 16, (0, 0), (0, 0)),
    ("patrol", 96, 16, (0, 112), (0, 56)),
    ("ascend", 160, 16, (-28, 196), (-290, 14)),
    ("recon", 160, 16, (-28, 196), (-290, 14)),
    ("signal", 48, 8, (0, 0), (0, 0)),
    ("scope", 48, 8, (0, 0), (0, 0)),
    ("lift", 48, 8, (0, 0), (0, 0)),
    ("pearl", 8, 4, (0, 0), (0, 0)),
    ("onyx", 8, 4, (0, 0), (0, 0)),
    ("silver", 8, 4, (0, 0), (0, 0)),
    ("copper", 8, 4, (0, 0), (0, 0)),
    ("indigo", 8, 4, (0, 0), (0, 0)),
    ("guard", 8, 4, (0, 0), (0, 0)),
    ("sentry", 8, 4, (0, 0), (0, 0)),
    ("walker", 8, 4, (0, 0), (0, 0)),
    ("parked", 8, 4, (0, 0), (0, 0)),
];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]
    #[test]
    fn every_animation_family_stays_in_its_loop(tick in any::<u32>()) {
        for (key, period, frames, x_range, y_range) in FAMILIES {
            let (frame, dx, dy, back) = pose(key, tick);
            prop_assert_eq!(
                (frame, dx, dy, back), pose(key, tick.rem_euclid(period)),
                "{} must repeat at its declared period for tick {}", key, tick
            );
            prop_assert!(frame < frames, "{key} frame {frame} exceeds {frames}");
            prop_assert!((x_range.0..=x_range.1).contains(&dx), "{key} x offset {dx}");
            prop_assert!((y_range.0..=y_range.1).contains(&dy), "{key} y offset {dy}");
            prop_assert_eq!(
                back, key == "patrol" && tick.rem_euclid(96) >= 48,
                "{} has an unexpected rear-facing pose at tick {}", key, tick
            );
        }
    }
}

#[rstest]
#[case("patrol",0,(0,0,false))]
#[case("patrol",32,(112,56,false))]
#[case("patrol",48,(112,56,true))]
#[case("patrol",80,(0,0,true))]
#[case("ascend",8,(-28,14,false))]
#[case("recon",72,(196,-290,false))]
#[case("ascend",152,(-28,14,false))]
fn path_anchors(#[case] name: &str, #[case] tick: u32, #[case] expected: (i64, i64, bool)) {
    let (_, x, y, back) = pose(name, tick);
    assert_eq!(
        (x, y, back),
        expected,
        "{name} must reach its anchor with the expected facing at tick {tick}"
    );
}
