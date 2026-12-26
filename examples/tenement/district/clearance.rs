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

/// Retain the occupied cells of each named piece, including repeated fence bays.
fn layout(map: &str) -> Result<Vec<Stamp<'_>>> {
    let mut stamps = Vec::new();
    for line in map.lines().skip(1) {
        let text = line.split_once('#').map_or(line, |(text, _)| text).trim();
        if text.is_empty() {
            continue;
        }
        let (name, [x, y, z, width, height]) = rectangle(text)?;
        for col in x..x + width {
            for row in y..y + height {
                stamps.push(Stamp {
                    name,
                    x: col,
                    y: row,
                    z,
                });
            }
        }
    }
    Ok(stamps)
}

#[rstest]
#[case::street(STREET)]
#[case::yard(YARD)]
fn parking_bays(#[case] map: &str) -> Result<()> {
    let stamps = layout(map)?;
    let vans: Vec<_> = stamps
        .iter()
        .filter(|s| matches!(s.name, "van" | "-van"))
        .collect();
    assert_eq!(vans.len(), 2, "check both parked trucks in each district");
    for van in vans {
        let (width, length) = if van.name == "van" { (3, 4) } else { (4, 3) };
        for other in stamps.iter().filter(|s| s.z == van.z) {
            let dx = van.x - other.x;
            let dy = van.y - other.y;
            let blocked = match other.name {
                "fence" => dx < width && dy < length - 1,
                "-fence" => dx < width - 1 && dy < length,
                "ladder" | "post" | "case" | "cargo" | "barrels" => dx < width && dy < length,
                _ => false,
            };
            assert!(dx < 0 || dy < 0 || !blocked, "{other:?} intersects {van:?}");
        }
    }
    Ok(())
}

#[rstest]
#[case::basement(STREET, "ascend", "flight")]
#[case::escape(STREET, "recon", "stairs")]
#[case::workshop(YARD, "recon", "stairs")]
fn stair_route(#[case] map: &str, #[case] actor: &str, #[case] stairs: &str) -> Result<()> {
    let stamps = layout(map)?;
    let foot = stamps
        .iter()
        .find(|s| s.name == actor)
        .ok_or("missing climber")?;
    let at = |dy, dz, names: &[&str]| {
        stamps.iter().any(|s| {
            s.x == foot.x && s.y == foot.y + dy && s.z == foot.z + dz && names.contains(&s.name)
        })
    };
    let floor = &["deck", "plank"];
    for name in [stairs, "banister"] {
        assert!(at(0, 0, &[name]), "{foot:?} needs aligned {name}");
    }
    for dy in -3..=0 {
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
    Ok(())
}
