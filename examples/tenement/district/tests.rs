//! Check the exported pieces, grid joins and moving occlusion without rain.

use rstest::rstest;

use super::*;

#[rstest]
fn continuous_floor(#[values("plank", "asphalt", "basin", "iron", "tiles", "g.slab")] name: &str) {
    let (base, motion) = assemble(&format!("@district\n{name} -4 -4 0 4 8\n{name} 0 -4 0 4 8"))
        .expect("build district");
    let sample = imageops::crop_imm(&motion.depth, 550, 330, 260, 100);
    assert!(
        sample
            .to_image()
            .pixels()
            .all(|&Luma([index])| index != i64::MIN),
        "{name} must cover the seams across the world origin"
    );
    assert_eq!(
        base.dimensions(),
        (1440, 810),
        "keep the projection centred"
    );
}

#[test]
fn shared_endpoints() {
    let start = Cell { x: 0, y: 0, z: 0 };
    let (x, y) = start.centre();
    let wall = sprite(&mut Atlas::new(), ("brick", 0))
        .expect("load sprite")
        .dimensions();
    assert_eq!(
        Cell { x: 2, ..start }.centre(),
        (x + i64::from(wall.0), y + i64::from(wall.1) - 192),
        "the next bay must meet the lower wall edge"
    );
    let flight = sprite(&mut Atlas::new(), ("stairs", 0))
        .expect("load sprite")
        .dimensions();
    assert_eq!(
        Cell {
            y: -4,
            z: 1,
            ..start
        }
        .centre(),
        (x + i64::from(flight.0) - 56, y - i64::from(flight.1) + 28),
        "the last stair must meet the upper landing"
    );
}

#[rstest]
fn rejected(
    #[values(
        "",
        "block 0 0 0",
        "patrol 0 0 0 13 5",
        "case 0 0 0 0 4",
        "deck 0 0 70",
        "forward 0 0 0"
    )]
    placement: &str,
) {
    assert!(
        assemble(&format!("@district\n{placement}")).is_err(),
        "invalid district placement {placement:?} must fail"
    );
}

#[rstest]
fn action_changes_pixels(
    #[values("patrol", "recon", "ascend", "scope", "signal", "lift")] key: &str,
) {
    let (base, motion) = assemble(&format!("@district\n{key} 0 0 0")).expect("build district");
    let render = |tick| {
        let mut out = base.clone();
        motion.draw(&mut out, tick);
        out
    };
    let first = render(0);
    assert!(
        first != render(7),
        "{key} must animate independently of rain"
    );
    assert!(
        first == render(480),
        "{key} must return to its initial pose"
    );
}

#[test]
fn rail_occludes_only_the_bars() {
    let front = dry("guard 0 0 0\nrail 0 1 0", 0).expect("render fixture without rain");
    let back = dry("rail 0 1 0\nguard 0 0 0", 0).expect("render fixture without rain");
    let rail = dry("rail 0 1 0", 0).expect("render fixture without rain");
    let guard = dry("guard 0 0 0", 0).expect("render fixture without rain");
    let mut bars = 0;
    let mut gaps = 0;
    for x in 714..735 {
        for y in 365..394 {
            let body = guard.get_pixel(x, y);
            let composite = front.get_pixel(x, y);
            let metal = rail.get_pixel(x, y);
            if *body == Rgba([12, 13, 20, 255]) || body == metal {
                continue;
            }
            bars += usize::from(composite == metal);
            gaps += usize::from(composite == body);
        }
    }
    assert!(
        bars > 0 && gaps > 0,
        "guard overlap must contain both bars ({bars}) and gaps ({gaps})"
    );
    assert!(
        front == back,
        "near rail must cover the same pixels in either declaration order"
    );
    assert!(
        front != rail,
        "the guard must remain visible between the bars"
    );
}

#[rstest]
fn district_examples(
    #[values(
        "tenement",
        "yard",
        "hospital",
        "conservatory",
        "foundry",
        "exchange",
        "market"
    )]
    name: &str,
) {
    let example = crate::commands::layout(name).expect("parse fixture layout");
    assert_eq!(
        example.dimensions(),
        (1440, 810),
        "{name} needs the district canvas"
    );
    let sample = |tick| imageops::crop_imm(&example.draw(tick), 512, 0, 928, 810).to_image();
    assert!(sample(0) != sample(21), "{name} must show motion indoors");
}

/// Render the moving layer without screen-space rain.
fn dry(pieces: &str, tick: usize) -> Result<RgbaImage> {
    let (mut out, motion) = assemble(&format!("@district\n{pieces}"))?;
    motion.draw(&mut out, tick);
    Ok(out)
}

#[rstest]
#[case("case 0 0 0", "lockers 1 1 0", 0)]
#[case("patrol 0 0 0", "case 1 0 0", 0)]
#[case("patrol 0 0 0", "case 1 0 0", 32)]
#[case("patrol 0 0 0", "scope 1 0 0", 10)]
#[case("patrol 0 0 0", "scope 1 0 0", 22)]
#[case("recon 0 0 0", "banister 0 0 0", 20)]
#[case("-recon 0 0 0", "-stairs 0 0 0", 20)]
#[case("plank 0 0 0", "case 0 0 0", 0)]
fn depth_survives_reordering(#[case] first: &str, #[case] second: &str, #[case] tick: usize) {
    let a = dry(&format!("{first}\n{second}"), tick).expect("render fixture without rain");
    let b = dry(&format!("{second}\n{first}"), tick).expect("render fixture without rain");
    assert!(
        a == b,
        "changing line order changed {first} against {second} at {tick}"
    );
}

#[rstest]
#[case("case 1 0 0")]
#[case("scope 1 0 0")]
fn patrol_passes_from_behind_to_in_front(#[case] obstacle: &str) {
    for tick in [12, 20] {
        let walker = dry("patrol 0 0 0", tick).expect("render fixture without rain");
        let other = dry(obstacle, tick).expect("render fixture without rain");
        let actual =
            dry(&format!("patrol 0 0 0\n{obstacle}"), tick).expect("render fixture without rain");
        let mut patrol_pixels = 0;
        let mut other_pixels = 0;
        for x in 768..815 {
            for y in 360..400 {
                let body = walker.get_pixel(x, y);
                let fixed = other.get_pixel(x, y);
                let pixel = actual.get_pixel(x, y);
                if [*fixed, *body].contains(&Rgba([12, 13, 20, 255])) || body == fixed {
                    continue;
                }
                patrol_pixels += usize::from(pixel == body);
                other_pixels += usize::from(pixel == fixed);
            }
        }
        assert!(
            patrol_pixels + other_pixels > 100,
            "insufficient overlap against {obstacle}"
        );
        assert_eq!(
            patrol_pixels > other_pixels,
            tick == 20,
            "unexpected overlap against {obstacle} at {tick}: patrol {patrol_pixels}, other \
             {other_pixels}"
        );
    }
}

#[test]
fn upper_floor_covers_wall_cap() {
    let upper = dry("plank -2 -2 1 4 4", 0).expect("render fixture without rain");
    let composite = dry("brick -1 0 0\nplank -2 -2 1 4 4", 0).expect("render fixture without rain");
    let area = |frame: &RgbaImage| imageops::crop_imm(frame, 680, 160, 112, 96).to_image();
    let lower = dry("brick -1 0 0", 0).expect("render fixture without rain");
    assert!(
        area(&lower) != area(&upper),
        "the sample must span distinct materials"
    );
    assert!(
        area(&upper) == area(&composite),
        "lower wall must not cut through upper boards"
    );
}

#[rstest]
#[case("guard", 865)]
#[case("-guard", 570)]
fn torch_reaches_the_road_beyond_the_guards_boots(#[case] actor: &str, #[case] left: u32) {
    let road = "asphalt -4 -4 0 9 9";
    let dark = dry(road, 0).expect("render fixture without rain");
    let lit = dry(&format!("{road}\n{actor} 0 0 0"), 0).expect("render fixture without rain");
    let patch = |frame: &RgbaImage| imageops::crop_imm(frame, left, 425, 32, 14).to_image();
    assert!(
        patch(&lit) != patch(&dark),
        "the {actor} beam must not stop at the guard's ground depth"
    );
}

#[rstest]
fn animated_details(#[values("sparks", "pulse", "glints", "p.torrent")] effect: &str) {
    let scene =
        crate::Scene::parse(&format!("@district dry\n{effect} 0 0 0")).expect("parse test scene");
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

#[test]
fn paving_follows_world_coordinates() {
    let sample = |left: u32, top: u32, source| -> Result<_> {
        let (base, _) = assemble(source)?;
        Ok(imageops::crop_imm(&base, left, top, 112, 56).to_image())
    };
    let before = sample(680, 374, "@district\ng.slab 0 0 0").expect("sample paving");
    let shifted =
        sample(624, 346, "@district\n@origin 1 0 0\ng.slab -1 0 0").expect("sample paving");
    let adjacent = sample(624, 346, "@district\ng.slab -1 0 0").expect("sample paving");
    assert!(
        before != adjacent,
        "adjacent concrete should show different weathering"
    );
    assert!(before == shifted, "panning must keep the same world phase");
}

#[rstest]
#[case("p.motorway")]
#[case("p.chopper")]
#[case("p.riot")]
fn long_props_keep_both_ends_on_the_road(#[case] piece: &str) {
    let art = image::load_from_memory(assets::piece(piece).expect("resolve catalogue entry"))
        .expect("decode fixture artwork")
        .into_rgba8();
    let (dx, dy) = offset(piece, &art);
    let (street, _) = assemble(&format!(
        "@district\ng.asphalt -8 -8 0 17 17\n{piece} 0 0 0"
    ))
    .expect("build district");
    let mut wheels = 0;
    for (u, v, ink) in art.enumerate_pixels() {
        if ink.0.last() == Some(&255) && dy + i64::from(v) > 18 {
            let x = u32::try_from(736 + dx + i64::from(u)).expect("coordinate fits");
            let y = u32::try_from(402 + dy + i64::from(v)).expect("coordinate fits");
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
fn reflection_requires_paving_at_the_same_height() {
    let lower = "@district\ng.slab -4 -4 -1 9 9\ng.tread 0 0 0";
    let (bare, _) = assemble(lower).expect("build district");
    let (wet, _) = assemble(&format!("{lower}\nd.warm 0 0 0")).expect("build district");
    let mut changed = 0;
    for (u, v, lit) in wet.enumerate_pixels() {
        if lit != bare.get_pixel(u, v) {
            changed += 1;
            assert!(
                u.abs_diff(736) + 2 * v.abs_diff(402) <= 58,
                "light escaped the ledge at {u},{v}"
            );
        }
    }
    assert!(
        changed > 100,
        "the reflection must remain visible on the tread"
    );
}

#[test]
fn night_light_tracks_a_fixture_only() {
    let street = "@district\n@night 0 0 0\ng.limestone -6 -6 0 13 13";
    let (off, _) = assemble(street).expect("build district");
    let (on, _) = assemble(&format!("{street}\nd.cinder 0 0 0")).expect("build district");
    assert_eq!(
        off.get_pixel(245, 402),
        on.get_pixel(245, 402),
        "a lamp cannot wash the whole court"
    );
    let colour = |frame: &RgbaImage| frame.get_pixel(736, 402).0;
    let [r, _, b, _] = colour(&on);
    let [dim, ..] = colour(&off);
    assert!(r > b && r > dim, "a foundry spill should warm cold stone");
}

impl Motion {
    /// Count unoccluded body samples, e.g. a clear deployment returns fifteen.
    pub(crate) fn clearance(&self, [x, y, z]: [i32; 3]) -> usize {
        let cell = Cell { x, y, z };
        let (column, baseline) = cell.centre();
        let open = |col: i64, row: i64| {
            let (Ok(px), Ok(py)) = (u32::try_from(col), u32::try_from(row)) else {
                return false;
            };
            self.depth
                .get_pixel_checked(px, py)
                .is_some_and(|Luma([d])| *d <= cell.distance())
        };
        let mut count = 0;
        for rise in [12, 30, 46, 63, 85] {
            for side in [-10, 0, 10] {
                count += usize::from(open(column + side, baseline - rise));
            }
        }
        count
    }
}

#[test]
fn spray_cannot_erase_the_falling_water() {
    let strip = image::load_from_memory(
        super::scenery::piece("p.torrent").expect("resolve catalogue entry"),
    )
    .expect("decode fixture artwork")
    .into_rgba8();
    assert_eq!(strip.dimensions(), (5120, 320), "sixteen full-frame jets");
    for frame in 0..16 {
        for row in 188..224 {
            let covered = (137..193)
                .filter(|x| {
                    strip
                        .get_pixel(frame * 320 + x, row)
                        .0
                        .last()
                        .is_some_and(|a| *a >= 128)
                })
                .count();
            assert!(
                covered >= 20,
                "broken water column at frame {frame} row {row}, only {covered} of 56 samples"
            );
        }
    }
}
