//! Check torch reach and looping district effects.
use super::{RgbaImage, dry, imageops, rstest};

#[rstest]
#[case("guard", 865)]
#[case("-guard", 570)]
fn torch_reaches_the_road_beyond_the_guards_boots(#[case] actor: &str, #[case] left: u32) {
    let road = "asphalt -4 -4 0 9 9";
    let dark = dry(road, 0).expect("complete fixture operation");
    let lit = dry(&format!("{road}\n{actor} 0 0 0"), 0).expect("complete fixture operation");
    let patch = |frame: &RgbaImage| imageops::crop_imm(frame, left, 425, 32, 14).to_image();
    assert!(
        patch(&lit) != patch(&dark),
        "the {actor} beam must not stop at the guard's ground depth"
    );
}

#[rstest]
fn animated_details(#[values("sparks", "pulse", "glints", "p.torrent")] effect: &str) {
    let scene = crate::Scene::parse(&format!("@district dry\n{effect} 0 0 0"))
        .expect("complete fixture operation");
    let first = scene.draw(0);
    assert!(
        first != scene.draw(8),
        "{effect} needs an animated highlight"
    );
    assert!(
        first == scene.draw(16),
        "{effect} must loop without street rain"
    );
}
