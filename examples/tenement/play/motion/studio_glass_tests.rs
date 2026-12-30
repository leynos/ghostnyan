//! Compare an actor on both sides of a real baked parapet pane.

use image::{Pixel, Rgba, RgbaImage};
use rstest::rstest;

use super::{Occlusion, paint_texel};
use crate::district::assemble;

#[rstest]
#[case("glass")]
#[case("r.glass")]
#[case("r.glass-post")]
#[case("-r.glass-post")]
#[case("n.glass")]
#[case("-r.glass")]
fn pane_tints_actor_behind_but_not_in_front(#[case] asset: &str) {
    let (background, motion) =
        assemble(&format!("@district dry\n{asset} 0 0 0")).expect("complete fixture operation");
    let &(cx, cy) = motion.glass.keys().next().expect("no translucent glass");
    let (left, top) = (cx.saturating_sub(4), cy.saturating_sub(4));
    let mut front = RgbaImage::new(9, 9);
    let mut behind = RgbaImage::new(9, 9);
    let actor = Rgba([255, 40, 40, 255]);
    let mut pane_pixels = 0;
    for y in 0..9 {
        for x in 0..9 {
            let point = (left + x, top + y);
            let base = *background.get_pixel(point.0, point.1);
            *front.get_pixel_mut(x, y) = base;
            *behind.get_pixel_mut(x, y) = base;
            let rear_pane = motion.foreground_glass(
                (
                    i32::try_from(point.0).expect("test fixture try from"),
                    i32::try_from(point.1).expect("test fixture try from"),
                ),
                i64::MIN,
            );
            pane_pixels += usize::from(rear_pane.is_some());
            paint_texel(front.get_pixel_mut(x, y), actor, 255, Occlusion::Clear);
            paint_texel(
                behind.get_pixel_mut(x, y),
                actor,
                255,
                rear_pane.map_or(Occlusion::Clear, Occlusion::Glass),
            );
        }
    }
    assert!(
        pane_pixels > 0,
        "the actor must overlap translucent pane pixels"
    );
    assert!(
        front.pixels().all(|pixel| *pixel == actor),
        "front actor must cover glass"
    );
    assert!(
        front.pixels().zip(behind.pixels()).any(|(a, b)| a != b),
        "foreground pane must tint the actor behind it"
    );
}

#[rstest]
#[case(128, 255, 128)]
#[case(128, 128, 64)]
#[case(255, 0, 0)]
#[case(255, 96, 96)]
fn translucent_actor_adds_only_its_covered_fraction(
    #[case] source: u8,
    #[case] opacity: u8,
    #[case] coverage: u8,
) {
    let pane = Rgba([5, 150, 240, 100]);
    let mut baked = Rgba([84, 51, 77, 255]);
    baked.blend(&pane);
    let actor = Rgba([220, 25, 10, source]);
    let mut clear = baked;
    paint_texel(&mut clear, actor, opacity, Occlusion::Clear);
    let mut expected = baked;
    expected.blend(&Rgba([220, 25, 10, coverage]));
    assert_eq!(clear, expected, "multiply both alphas before dividing");
    let mut actual = baked;
    paint_texel(&mut actual, actor, opacity, Occlusion::Glass(pane));
    let mut tinted = Rgba([220, 25, 10, 255]);
    tinted.blend(&pane);
    tinted.0[3] = coverage;
    baked.blend(&tinted);
    assert_eq!(
        actual, baked,
        "the baked pane already covers the exposed background"
    );
}

/// Compare the rendered climber with the same baked scene without actor tint.
#[test]
fn inspect_escalator_glass_in_both_directions() {
    use crate::play::{Game, Pos};

    let mut game = Game::city(4, 0, false).expect("load Anchor Tenant");
    game.tick(0).expect("initial frame");
    let base = Pos(-4, 1, 0);
    for (leg, target) in [base, Pos(-4, -4, 1), base].into_iter().enumerate() {
        game.execute(target).expect("traverse mall");
        for step in 1..=220 {
            let tick = leg * 250 + step;
            game.tick(tick).expect("advance travel");
            if leg > 0 && step == 23 {
                let tinted = game.draw(tick).expect("render glass");
                let motion = game.scene.district.as_mut().expect("mall architecture");
                let glass = std::mem::take(&mut motion.glass);
                let clear = game.draw(tick).expect("render control");
                game.scene.district.as_mut().expect("same floor").glass = glass;
                assert!(
                    tinted != clear,
                    "near glass must tint the rider on leg {leg}"
                );
            }
        }
    }
}
