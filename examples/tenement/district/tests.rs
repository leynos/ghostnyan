//! Check the exported pieces, grid joins and moving occlusion without rain.

use std::collections::HashSet;

use rstest::rstest;

use super::*;

mod gallery;

struct Asset(&'static str);
struct LayerPair(&'static str, &'static str, usize);

#[rstest]
fn continuous_floor(
    #[values(
        Asset("plank"),
        Asset("asphalt"),
        Asset("basin"),
        Asset("iron"),
        Asset("tiles"),
        Asset("g.slab")
    )]
    material: Asset,
) -> Result<()> {
    let name = material.0;
    let (base, motion) = assemble(&format!("@district\n{name} -4 -4 0 4 8\n{name} 0 -4 0 4 8"))?;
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
    Ok(())
}

#[test]
fn plank_phase_keeps_detail_across_rectangle_joins() -> Result<()> {
    let whole = assemble("@district\nplank 0 0 0 4 4")?.0;
    let split = assemble("@district\nplank 0 0 0 2 4\nplank 2 0 0 2 4")?.0;
    assert_eq!(
        whole, split,
        "rectangle joins must preserve world texture phase"
    );

    let mut atlas = Atlas::new();
    let mut phases = HashSet::new();
    for (x, y) in (0..4).flat_map(|y| (0..4).map(move |x| (x, y))) {
        let phase = Cell { x, y, z: 0 }.key("plank");
        assert_eq!(phase.1, x + 4 * y, "plank phase at ({x}, {y})");
        let art = sprite(&mut atlas, phase)?;
        assert!(
            phases.insert(art.as_raw().to_vec()),
            "plank phase {} must have distinct pixels",
            phase.1
        );
        let colours: HashSet<_> = art
            .pixels()
            .filter(|pixel| pixel.0[3] >= 128)
            .map(|pixel| (pixel.0[0], pixel.0[1], pixel.0[2]))
            .collect();
        assert!(
            colours.len() > 100,
            "plank phase {} must retain visible detail across the join",
            phase.1
        );
    }
    Ok(())
}

#[test]
fn shared_endpoints() -> Result<()> {
    let start = Cell { x: 0, y: 0, z: 0 };
    let (x, y) = start.centre();
    let wall = sprite(&mut Atlas::new(), ("brick", 0))?.dimensions();
    assert_eq!(
        Cell { x: 2, ..start }.centre(),
        (x + i64::from(wall.0), y + i64::from(wall.1) - 192),
        "the next bay must meet the lower wall edge"
    );
    let flight = sprite(&mut Atlas::new(), ("stairs", 0))?.dimensions();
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
    Ok(())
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
    #[values(
        Asset("patrol"),
        Asset("recon"),
        Asset("ascend"),
        Asset("scope"),
        Asset("signal"),
        Asset("lift")
    )]
    actor: Asset,
) -> Result<()> {
    let key = actor.0;
    let (base, motion) = assemble(&format!("@district\n{key} 0 0 0"))?;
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
    Ok(())
}

#[test]
fn rail_occludes_only_the_bars() -> Result<()> {
    let front = dry("guard 0 0 0\nrail 0 1 0", 0)?;
    let back = dry("rail 0 1 0\nguard 0 0 0", 0)?;
    let rail = dry("rail 0 1 0", 0)?;
    let guard = dry("guard 0 0 0", 0)?;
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
    Ok(())
}

/// Render the moving layer without screen-space rain.
fn dry(pieces: &str, tick: usize) -> Result<RgbaImage> {
    let (mut out, motion) = assemble(&format!("@district\n{pieces}"))?;
    motion.draw(&mut out, tick);
    Ok(out)
}

#[rstest]
#[case(LayerPair("case 0 0 0", "lockers 1 1 0", 0))]
#[case(LayerPair("patrol 0 0 0", "case 1 0 0", 0))]
#[case(LayerPair("patrol 0 0 0", "case 1 0 0", 32))]
#[case(LayerPair("patrol 0 0 0", "scope 1 0 0", 10))]
#[case(LayerPair("patrol 0 0 0", "scope 1 0 0", 22))]
#[case(LayerPair("recon 0 0 0", "banister 0 0 0", 20))]
#[case(LayerPair("-recon 0 0 0", "-stairs 0 0 0", 20))]
#[case(LayerPair("plank 0 0 0", "case 0 0 0", 0))]
fn depth_survives_reordering(#[case] pair: LayerPair) -> Result<()> {
    let LayerPair(first, second, tick) = pair;
    let a = dry(&format!("{first}\n{second}"), tick)?;
    let b = dry(&format!("{second}\n{first}"), tick)?;
    assert!(
        a == b,
        "changing line order changed {first} against {second} at {tick}"
    );
    Ok(())
}

#[rstest]
#[case("case 1 0 0")]
#[case("scope 1 0 0")]
fn patrol_passes_from_behind_to_in_front(#[case] obstacle: &str) -> Result<()> {
    for tick in [12, 20] {
        let walker = dry("patrol 0 0 0", tick)?;
        let other = dry(obstacle, tick)?;
        let actual = dry(&format!("patrol 0 0 0\n{obstacle}"), tick)?;
        let (patrol_pixels, other_pixels) = overlap_counts(&walker, &other, &actual);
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
    Ok(())
}

/// Count pixels where either moving actor or fixed obstacle wins the overlap.
fn overlap_counts(walker: &RgbaImage, other: &RgbaImage, actual: &RgbaImage) -> (usize, usize) {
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
    (patrol_pixels, other_pixels)
}

#[test]
fn upper_floor_covers_wall_cap() -> Result<()> {
    let upper = dry("plank -2 -2 1 4 4", 0)?;
    let composite = dry("brick -1 0 0\nplank -2 -2 1 4 4", 0)?;
    let area = |frame: &RgbaImage| imageops::crop_imm(frame, 680, 160, 112, 96).to_image();
    let lower = dry("brick -1 0 0", 0)?;
    assert!(
        area(&lower) != area(&upper),
        "the sample must span distinct materials"
    );
    assert!(
        area(&upper) == area(&composite),
        "lower wall must not cut through upper boards"
    );
    Ok(())
}

#[test]
fn cutaway_dims_lower_context_and_clears_its_depth() -> Result<()> {
    let lower_layout = "@district\nplank 0 0 -1";
    let upper_layout = "@district\nplank 4 4 0";
    let (lower, _) = assemble(lower_layout)?;
    let (upper, upper_motion) = assemble(upper_layout)?;
    let (combined, motion) = assemble(&format!("{lower_layout}\nplank 4 4 0"))?;
    let background = Rgba([12, 13, 20, 255]);
    let (lx, ly, lower_pixel) = lower
        .enumerate_pixels()
        .find(|(x, y, pixel)| **pixel != background && *upper.get_pixel(*x, *y) == background)
        .ok_or("no exposed lower floor pixel")?;
    let [r, g, b, _] = lower_pixel.0;
    assert_eq!(
        *combined.get_pixel(lx, ly),
        Rgba([r / 2 + 4, g / 2 + 6, b / 2 + 13, 255]),
        "the exposed lower storey must recede beneath the cut plane"
    );
    assert_eq!(
        *motion.depth.get_pixel(lx, ly),
        Luma([i64::MIN]),
        "lower geometry must not occlude later actors"
    );
    let (ux, uy, upper_pixel) = upper
        .enumerate_pixels()
        .find(|(x, y, pixel)| {
            **pixel != background && *upper_motion.depth.get_pixel(*x, *y) != Luma([i64::MIN])
        })
        .ok_or("no opaque active-floor pixel")?;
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
    Ok(())
}

mod lights;

impl Motion {
    /// Count unoccluded body samples, e.g. a clear deployment returns fifteen.
    pub(crate) fn clearance(&self, [x, y, z]: [i32; 3]) -> usize {
        let cell = Cell { x, y, z };
        let (u, v) = cell.centre();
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
                count += usize::from(open(u + side, v - rise));
            }
        }
        count
    }
}

#[test]
fn spray_cannot_erase_the_falling_water() -> Result<()> {
    let strip = image::load_from_memory(super::scenery::piece("p.torrent")?)?.into_rgba8();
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
    Ok(())
}
