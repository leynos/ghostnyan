//! Regression checks for world-space registration and height-aware lighting.

use rstest::rstest;

use super::*;

#[rstest]
fn paving_follows_world_coordinates(#[values("g.slab", "asphalt", "plank")] material: &str) {
    let sample = |left: u32, top: u32, source: &str| -> Result<RgbaImage> {
        let (base, _) = assemble(source).expect("test fixture assemble");
        Ok(imageops::crop_imm(&base, left, top, 112, 56).to_image())
    };
    let before =
        sample(680, 374, &format!("@district\n{material} 0 0 0")).expect("test fixture sample");
    let shifted = sample(
        624,
        346,
        &format!("@district\n@origin 1 0 0\n{material} -1 0 0"),
    )
    .expect("test fixture sample");
    let adjacent =
        sample(624, 346, &format!("@district\n{material} -1 0 0")).expect("test fixture sample");
    assert!(
        before != adjacent,
        "adjacent {material} should show different weathering"
    );
    assert!(
        before == shifted,
        "panning {material} must keep its world phase"
    );
}

#[rstest]
#[case("p.motorway")]
#[case("p.chopper")]
#[case("p.riot")]
fn long_props_keep_both_ends_on_the_road(#[case] piece: &str) {
    let art = image::load_from_memory(assets::piece(piece).expect("test fixture piece"))
        .expect("test fixture load from memory")
        .into_rgba8();
    let (dx, dy) = offset(piece, &art);
    let (street, _) = assemble(&format!(
        "@district\ng.asphalt -8 -8 0 17 17\n{piece} 0 0 0"
    ))
    .expect("test fixture assemble");
    let mut wheels = 0;
    for (u, v, ink) in art.enumerate_pixels() {
        if ink.0.last() == Some(&255) && dy + i64::from(v) > 18 {
            let x = u32::try_from(736 + dx + i64::from(u)).expect("test fixture try from");
            let y = u32::try_from(402 + dy + i64::from(v)).expect("test fixture try from");
            assert_eq!(
                street.get_pixel(x, y),
                ink,
                "street cut into {piece} at {u},{v}"
            );
            wheels += 1;
        }
    }
    assert!(wheels > 200, "{piece} must extend forward beyond its pivot");
}

#[test]
fn motorway_wheels_meet_the_expected_road_positions() {
    let art = image::load_from_memory(assets::piece("p.motorway").expect("test fixture piece"))
        .expect("test fixture load from memory")
        .into_rgba8();
    let (street, _) = assemble("@district\ng.asphalt -8 -8 0 17 17\np.motorway@3x7 0 0 0")
        .expect("test fixture assemble");
    // These independent world-space contacts bracket the bus's two axles.
    for (source, screen) in [((211, 332), (680, 450)), ((415, 224), (884, 342))] {
        let art_patch = imageops::crop_imm(&art, source.0, source.1, 32, 45).to_image();
        let street_patch = imageops::crop_imm(&street, screen.0, screen.1, 32, 45).to_image();
        let matching = art_patch
            .pixels()
            .zip(street_patch.pixels())
            .filter(|(ink, shown)| ink.0[3] > 220 && ink == shown)
            .count();
        assert!(
            matching > 80,
            "both bus axles must meet their independently registered road positions"
        );
    }
}

#[test]
fn reflection_requires_paving_at_the_same_height() {
    let floor = "@district\n@night 0 0 0\ng.asphalt -5 -5 0 11 11";
    let (bare, _) = assemble(floor).expect("test fixture assemble");
    let (same_height, _) =
        assemble(&format!("{floor}\nw.apartment 0 0 0")).expect("test fixture assemble");
    let (above, _) =
        assemble(&format!("{floor}\nw.apartment 0 0 1")).expect("test fixture assemble");
    let reflection = |frame: &RgbaImage| imageops::crop_imm(frame, 736, 438, 112, 62).to_image();
    let changed = reflection(&same_height)
        .pixels()
        .zip(reflection(&bare).pixels())
        .filter(|(lit, dark)| lit != dark)
        .count();
    assert!(
        changed > 300,
        "the wall must reflect on polished paving at its own height"
    );
    assert_eq!(
        reflection(&above),
        reflection(&bare),
        "the wall above must not reflect on the floor below"
    );
}

#[test]
fn night_light_tracks_a_fixture_only() {
    let street = "@district\n@night 0 0 0\ng.limestone -6 -6 0 13 13";
    let (off, _) = assemble(street).expect("test fixture assemble");
    let (on, _) = assemble(&format!("{street}\nd.cinder 0 0 0")).expect("test fixture assemble");
    assert_eq!(
        off.get_pixel(245, 402),
        on.get_pixel(245, 402),
        "a lamp cannot wash the whole court"
    );
    let colour = |frame: &RgbaImage| frame.get_pixel(736, 402).0;
    let [r, _, b, _] = colour(&on);
    let [dim, ..] = colour(&off);
    assert!(r > b && r > dim, "a foundry spill should warm cold stone");
    let pavement = (860, 390);
    assert_ne!(
        off.get_pixel(pavement.0, pavement.1),
        on.get_pixel(pavement.0, pavement.1),
        "the fixture must illuminate paving outside its own art"
    );
}

#[test]
fn cutaway_dims_lower_context_and_preserves_its_depth() {
    let lower_layout = "@district\nplank 0 0 -1";
    let upper_layout = "@district\nplank 4 4 0";
    let (lower, lower_motion) = assemble(lower_layout).expect("test fixture assemble");
    let (plain, _) = assemble("@district\nplank 0 0 0").expect("test fixture assemble");
    let (upper, upper_motion) = assemble(upper_layout).expect("test fixture assemble");
    let (combined, motion) =
        assemble(&format!("{lower_layout}\nplank 4 4 0")).expect("test fixture assemble");
    let background = Rgba([12, 13, 20, 255]);
    let (lx, ly, depth) = lower_motion
        .depth
        .enumerate_pixels()
        .find(|(x, y, d)| **d != Luma([i64::MIN]) && *upper.get_pixel(*x, *y) == background)
        .expect("no exposed lower floor pixel");
    let [r, g, b, _] = plain.get_pixel(lx, ly - 192).0;
    assert_eq!(
        *combined.get_pixel(lx, ly),
        Rgba([
            r - r.div_ceil(4) + 3,
            g - g.div_ceil(4) + 4,
            b - b.div_ceil(4) + 8,
            255
        ]),
        "the exposed lower floor recedes exactly once"
    );
    assert_eq!(
        lower.get_pixel(lx, ly),
        combined.get_pixel(lx, ly),
        "a distant deck must not change the lower tint"
    );
    assert_eq!(
        motion.depth.get_pixel(lx, ly),
        depth,
        "tall lower objects must retain occlusion across cut planes"
    );
    let (ux, uy, upper_pixel) = upper
        .enumerate_pixels()
        .find(|(x, y, pixel)| {
            **pixel != background && *upper_motion.depth.get_pixel(*x, *y) != Luma([i64::MIN])
        })
        .expect("no opaque active-floor pixel");
    assert_eq!(
        combined.get_pixel(ux, uy),
        upper_pixel,
        "the active floor must retain its full colour"
    );
    assert_eq!(
        motion.depth.get_pixel(ux, uy),
        upper_motion.depth.get_pixel(ux, uy),
        "the active floor must retain depth for its actors"
    );
}
