//! A tracer can be shorter than its weapon when two silhouettes overlap.

use rstest::rstest;

use super::{GOLD, Launch, RgbaImage, ray};

#[rstest]
#[case(56, false)]
#[case(75, false)]
#[case(112, true)]
fn a_long_barrel_cannot_shoot_back_through_its_owner(#[case] distance: i32, #[case] visible: bool) {
    let weapon = Launch {
        centre: (88, 142),
        muzzle: Some((75, -91)),
    };
    let mut ink = RgbaImage::new(240, 190);
    ray(&mut ink, weapon, (88 + distance, 142), (GOLD, 0));
    assert_eq!(
        ink.pixels().any(|p| p.0[3] > 0),
        visible,
        "at distance {distance}, the target must clear the muzzle before a tracer appears"
    );
}
