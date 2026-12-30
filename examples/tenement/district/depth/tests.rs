//! Distinguish the colour of wet paving from the depth of the actual floor.

use rstest::rstest;

use crate::district::assemble;

#[rstest]
#[case("g.asphalt", true)]
#[case("g.harbour", true)]
#[case("g.carpet", false)]
fn polished_surfaces_reflect_the_facade(#[case] key: &str, #[case] shiny: bool) {
    let floor = format!("@district dry\n@night 0 0 0\n{key} -5 -5 0 11 11");
    let (bare, original) = assemble(&floor).expect("build district");
    let (built, scene) = assemble(&format!("{floor}\nw.apartment 0 0 0")).expect("build district");
    let mut changes = 0;
    for x in 736..848 {
        for y in 438..500 {
            assert_eq!(
                original.depth.get_pixel(x, y),
                scene.depth.get_pixel(x, y),
                "reflection must never block a boot"
            );
            changes += usize::from(bare.get_pixel(x, y) != built.get_pixel(x, y));
        }
    }
    assert_eq!(
        changes > 300,
        shiny,
        "unexpected reflection on {key}, {changes} pixels changed"
    );
}

#[rstest]
#[case("p.bluecargo")]
#[case("p.redcargo")]
#[case("p.piston")]
#[case("p.tram")]
#[case("p.marine")]
#[case("p.redbank")]
#[case("p.bluebank")]
fn machinery_stays_under_a_solid_deck(#[case] key: &str) {
    let slab = "@district dry\ng.slab -5 -5 1 11 11";
    let (_, deck) = assemble(slab).expect("build district");
    let piece = format!("{key} 0 0 0");
    let (_, bare) = assemble(&format!("@district dry\n{piece}")).expect("build district");
    let (_, both) = assemble(&format!("{slab}\n{piece}")).expect("build district");
    let mut samples = 0;
    for (x, y, depth) in deck.depth.enumerate_pixels() {
        if *depth != image::Luma([i64::MIN]) && bare.depth.get_pixel(x, y).0 != [i64::MIN] {
            assert_eq!(
                depth,
                both.depth.get_pixel(x, y),
                "{key} on the floor below punctures the gallery at ({x},{y})"
            );
            samples += 1;
        }
    }
    assert!(
        samples > 1000,
        "{key} must overlap the slab before clipping"
    );
}
