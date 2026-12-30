//! Verify the space reserved for moving actors and parked trucks in the examples.

use rstest::rstest;

use super::rectangle;
use crate::Result;

const STREET: &str = include_str!("../tenement.map");
const YARD: &str = include_str!("../yard.map");

#[derive(Debug)]
struct Stamp<'a> {
    name: &'a str,
    x: i32,
    y: i32,
    z: i32,
}

struct StairCase<'a> {
    map: &'a str,
    actor: &'a str,
    stairs: &'a str,
}

/// Retain the occupied cells of each named piece, including repeated fence bays.
fn layout(map: &str) -> Result<Vec<Stamp<'_>>> {
    let mut stamps = Vec::new();
    for line in map.lines().skip(1) {
        let text = line.split_once('#').map_or(line, |(text, _)| text).trim();
        if text.is_empty() {
            continue;
        }
        let (name, [x, y, z, width, height]) = rectangle(text)?;
        stamps.extend((x..x + width).flat_map(|col| {
            (y..y + height).map(move |row| Stamp {
                name,
                x: col,
                y: row,
                z,
            })
        }));
    }
    Ok(stamps)
}

#[rstest]
#[case::street(STREET)]
#[case::yard(YARD)]
fn parking_bays(#[case] map: &str) {
    let stamps = layout(map).expect("test fixture layout");
    let vans: Vec<_> = stamps
        .iter()
        .filter(|s| matches!(s.name, "van" | "-van"))
        .collect();
    assert_eq!(vans.len(), 2, "check both parked trucks in each district");
    for van in vans {
        assert_van_clear(van, &stamps);
    }
}

/// Check the footprint of one parked truck against structural props.
fn assert_van_clear(van: &Stamp<'_>, stamps: &[Stamp<'_>]) {
    for other in stamps {
        assert!(!intersects_van(van, other), "{other:?} intersects {van:?}");
    }
}

/// Match each fence orientation to the edge of the truck footprint.
fn intersects_van(van: &Stamp<'_>, other: &Stamp<'_>) -> bool {
    if other.z != van.z {
        return false;
    }
    let (base_width, base_length) = if van.name == "van" { (3, 4) } else { (4, 3) };
    let (width, length) = match other.name {
        "fence" => (base_width, base_length - 1),
        "-fence" => (base_width - 1, base_length),
        "ladder" | "post" | "case" | "cargo" | "barrels" => (base_width, base_length),
        _ => return false,
    };
    (0..width).contains(&(van.x - other.x)) && (0..length).contains(&(van.y - other.y))
}

#[rstest]
#[case::basement(StairCase { map: STREET, actor: "ascend", stairs: "flight" })]
#[case::escape(StairCase { map: STREET, actor: "recon", stairs: "stairs" })]
#[case::workshop(StairCase { map: YARD, actor: "recon", stairs: "stairs" })]
#[case::ward(StairCase { map: include_str!("../hospital.map"), actor: "recon", stairs: "stairs" })]
#[case::glasshouse(StairCase { map: include_str!("../conservatory.map"), actor: "ascend", stairs: "flight" })]
#[case::steelworks(StairCase { map: include_str!("../foundry.map"), actor: "recon", stairs: "stairs" })]
#[case::switchboard(StairCase { map: include_str!("../exchange.map"), actor: "recon", stairs: "stairs" })]
fn stair_route(#[case] case: StairCase<'_>) {
    let stamps = layout(case.map).expect("test fixture layout");
    let foot = stamps
        .iter()
        .find(|s| s.name == case.actor)
        .expect("missing climber");
    let at = |dy, dz, names: &[&str]| {
        stamps.iter().any(|s| {
            s.x == foot.x && s.y == foot.y + dy && s.z == foot.z + dz && names.contains(&s.name)
        })
    };
    let floor = &["deck", "plank", "tiles", "iron"];
    for name in [case.stairs, "banister"] {
        assert!(at(0, 0, &[name]), "{foot:?} needs aligned {name}");
    }
    for dy in -3..=0 {
        assert!(
            !at(dy, 0, &["post", "brick", "-brick", "steel", "-steel"]),
            "solid obstacle on {foot:?} at {dy}"
        );
        assert!(
            !at(dy, 1, floor),
            "floor above {foot:?} blocks tread at offset {dy}"
        );
    }
    assert!(at(-4, 1, floor), "{foot:?} needs an upper landing");
    assert!(at(1, 0, floor), "{foot:?} needs a lower landing");
    assert!(
        !at(1, 0, &["rail", "fence", "lip"]),
        "barrier across the tail at {foot:?}"
    );
}

/// Check each occupied cell, including both ends of the two-step patrol.
fn blocks_route(route: &Stamp<'_>, stamp: &Stamp<'_>) -> bool {
    if stamp.z != route.z {
        return false;
    }
    if stamp.y != route.y {
        return false;
    }
    if !(route.x..=route.x + 2).contains(&stamp.x) {
        return false;
    }
    match stamp.name {
        "asphalt" | "tiles" | "plank" | "deck" | "iron" | "litter" | "pool" | "slick"
        | "ripples" | "cool" | "shade" | "shine" | "smoke" | "ice" | "gold" => false,
        "-rail" | "-fence" => stamp.x > route.x,
        _ => !std::ptr::eq(stamp, route),
    }
}

#[test]
fn gallery_patrol_lanes() {
    for (location, map) in crate::tour::LOCATIONS {
        let stamps = layout(map).expect("test fixture layout");
        let mut routes = stamps.iter().filter(|s| s.name == "patrol").peekable();
        assert!(routes.peek().is_some(), "no patrol in {location}");
        for route in routes {
            let obstacle = stamps.iter().find(|s| blocks_route(route, s));
            assert!(
                obstacle.is_none(),
                "{location} has {obstacle:?} on {route:?}"
            );
        }
    }
}

#[rstest]
#[case("switch", 2, 0, true)]
#[case("case", 1, 0, true)]
#[case("case", 1, 1, false)]
#[case("-rail", 0, 0, false)]
#[case("-rail", 1, 0, true)]
#[case("pool", 2, 0, false)]
fn route_obstacles(#[case] name: &str, #[case] x: i32, #[case] z: i32, #[case] blocked: bool) {
    let route = Stamp {
        name: "patrol",
        x: 0,
        y: 0,
        z: 0,
    };
    let stamp = Stamp { name, x, y: 0, z };
    assert_eq!(
        blocks_route(&route, &stamp),
        blocked,
        "unexpected clearance at {stamp:?}"
    );
}

#[rstest]
#[case::street(STREET,(3,10),(3,9))]
#[case::foundry(include_str!("../foundry.map"),(-5,7),(-4,7))]
#[case::exchange(include_str!("../exchange.map"),(-3,7),(-4,7))]
fn ladder_landings(#[case] map: &str, #[case] bottom: (i32, i32), #[case] top: (i32, i32)) {
    let pieces = layout(map).expect("test fixture layout");
    let ladders = pieces
        .iter()
        .filter(|s| s.name == "ladder")
        .map(|s| (s.x, s.y, s.z))
        .collect::<Vec<_>>();
    assert_eq!(
        ladders,
        [(bottom.0, bottom.1, 0)],
        "no dangling or buried ladders"
    );
    let at = |pos, z, names: &[&str]| {
        pieces
            .iter()
            .any(|s| (s.x, s.y) == pos && s.z == z && names.contains(&s.name))
    };
    assert!(
        at(bottom, 0, &["asphalt", "iron", "plank"]),
        "missing approach"
    );
    assert!(at(top, 1, &["deck"]), "missing upper landing");
    assert!(
        !at(bottom, 1, &["deck", "plank", "tiles", "iron"]),
        "shaft under a floor"
    );
    let opening = (top.0.max(bottom.0), top.1.max(bottom.1));
    let barrier = if top.0 == bottom.0 { "rail" } else { "-rail" };
    assert!(
        !at(opening, 1, &[barrier, "brick", "steel", "-brick", "-steel"]),
        "blocked exit"
    );
}

/// Find the first surface to obscure each tread in a registered camera crop.
/// For example, a shelf too close to the exit reports its paving key.
pub(crate) fn climb_blockers(map: &str, stairs: bool) -> Result<Vec<String>> {
    let mut scene = super::prepare(map, (544, 452))?;
    scene.pieces.sort_by_key(super::Piece::priority);
    let mut blockers = Vec::new();
    let mut hidden = 0;
    for piece in scene.pieces {
        let key = piece.key(scene.origin);
        let art = super::sprite(&mut scene.atlas, key)?;
        piece.paint(
            art,
            (
                &mut scene.base,
                &mut scene.motion.depth,
                scene.motion.glass.as_mut(),
            ),
            None,
        );
        let count = scene.motion.climb_obstructions(stairs);
        if count > hidden {
            blockers.push(format!("{} covers {} samples", key.0, count - hidden));
            hidden = count;
        }
    }
    Ok(blockers)
}

impl super::Motion {
    /// Sample a flight seen from five cells to the right, e.g. the lower cut of a ladder.
    pub(crate) fn climb_obstructions(&self, stairs: bool) -> usize {
        (1..16_u32)
            .filter(|&step| {
                let (col, row, limit) = if stairs {
                    (204 + 14 * step, 388 - 19 * step, -55 - 11 * i64::from(step))
                } else {
                    (204, 388 - 12 * step, -28)
                };
                self.depth
                    .get_pixel(col, row)
                    .0
                    .first()
                    .is_some_and(|&actual| actual > limit)
            })
            .count()
    }
}

/// Check the projected tops before the floor mask is present. A short export
/// leaves a horizontal cut along the far handrail despite a correct landing.
#[rstest]
#[case("a.glass")]
#[case("n.glass")]
#[case("a.marble")]
#[case("n.marble")]
fn flight_caps_clear_the_canvas(#[case] asset: &str) {
    let image = image::load_from_memory(super::scenery::piece(asset).expect("test fixture piece"))
        .expect("test fixture load from memory")
        .into_rgba8();
    let bounds = super::scenery::anchor(asset, image.width().into(), image.height().into());
    assert_eq!(
        bounds,
        Some((-156, -432)),
        "stair registration changed for {asset}"
    );
    let mut painted = image
        .enumerate_pixels()
        .filter(|(_, _, rgba)| rgba.0.last().is_some_and(|&alpha| alpha > 0));
    assert!(
        painted.clone().any(|(_, y, _)| y < 100),
        "missing upper end of {asset}"
    );
    assert!(
        painted.all(|(x, y, _)| x > 0 && y > 0 && x + 1 < image.width() && y + 1 < image.height()),
        "trimmed export of {asset}"
    );
}

impl super::Motion {
    /// Count a single fitting's opaque samples, then those hidden in a second view.
    /// For example, a projecting gallery can sever a grab above its pedestal.
    pub(crate) fn obscured_in(&self, site: &Self) -> (usize, usize) {
        assert_eq!(
            self.depth.dimensions(),
            site.depth.dimensions(),
            "compare the same camera crop"
        );
        let silhouette = self
            .depth
            .pixels()
            .zip(site.depth.pixels())
            .filter(|(a, _)| **a != image::Luma([i64::MIN]));
        let count = silhouette.clone().count();
        (count, silhouette.filter(|(a, b)| a != b).count())
    }
}
