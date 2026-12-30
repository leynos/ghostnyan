//! Export one complete campaign board without the player viewport or fog.
use std::{fmt::Write as _, io::Write};

use image::ImageEncoder;

use super::{
    battle::{Battle, Side},
    board::{Cells, LinkKind, Partition, Pos},
    district::{District, EXIT, SWITCH},
};
use crate::Result;

/// Match the atlas translation in the district map, preserving texture phase.
fn cell(text: &mut String, kind: &str, p: Pos, floor: Option<i32>) -> Result<()> {
    if floor.is_some_and(|z| p.2 != z) {
        return Ok(());
    }
    let (sx, sy) = if floor.is_some() {
        Pos(p.0 + 23, p.1 + 7, 0)
    } else {
        Pos(p.0 + 8, p.1 + 4, p.2)
    }
    .screen(0);
    writeln!(text, "{kind} {} {} {} {sx} {sy}", p.0, p.1, p.2)?;
    Ok(())
}

/// Append one projected record for every position of a single kind.
fn cells(text: &mut String, kind: &str, positions: &Cells, floor: Option<i32>) -> Result<()> {
    for &p in positions {
        cell(text, kind, p, floor)?;
    }
    Ok(())
}

/// Preserve each authored climb kind at both landings.
fn links(text: &mut String, b: &Battle, floor: Option<i32>) -> Result<()> {
    for (&p, link) in &b.map.board.links {
        let kind = match link.kind {
            LinkKind::Stairs => "stairs",
            LinkKind::Ladder => "ladder",
        };
        cell(text, kind, p, floor)?;
    }
    Ok(())
}

/// Export each living unit with its deployment side.
fn units(text: &mut String, b: &Battle, floor: Option<i32>) -> Result<()> {
    for (i, u) in b.living() {
        let kind = match Battle::side(i) {
            Side::Crew => "crew",
            Side::Defender => "defender",
        };
        cell(text, kind, u.pos, floor)?;
    }
    Ok(())
}

/// Publish only sides touching a walking surface on the requested level.
fn boundaries(text: &mut String, map: &District, floor: Option<i32>) -> Result<()> {
    for (side, kind) in map.board.partitions.iter() {
        if !map.board.floor.contains(&side.front) && !map.board.floor.contains(&side.back) {
            continue;
        }
        let line = match (kind, side.back.0 != side.front.0) {
            (Partition::Door, true) => "door-x",
            (Partition::Door, false) => "door-y",
            (Partition::Wall, true) => "wall-x",
            (Partition::Wall, false) => "wall-y",
        };
        cell(text, line, side.front, floor)?;
    }
    Ok(())
}

fn describe(b: &Battle, floor: Option<i32>) -> Result<String> {
    let map = &b.map;
    let mut text = format!("{}|{}|{}\n", map.name, map.area, map.item);
    cells(&mut text, "floor", &map.board.floor, floor)?;
    cells(&mut text, "blocked", &map.board.cover, floor)?;
    boundaries(&mut text, map, floor)?;
    links(&mut text, b, floor)?;
    cells(&mut text, "resident", &b.rescues, floor)?;
    for (kind, p) in [("exit", EXIT), ("power", SWITCH), ("cache", map.cache)] {
        cell(&mut text, kind, p, floor)?;
    }
    units(&mut text, b, floor)?;
    Ok(text)
}

/// Write the geometry manifest, an empty line and a PNG, e.g. atlas 1 0.
pub(crate) fn write(id: usize, seed: u32, out: &mut impl Write) -> Result<()> {
    let b = Battle::new(District::generate(id, seed)?)?;
    let map = &b.map;
    let extra = u32::try_from(map.extra)?;
    let size = (2016 + 56 * extra, 1260 + 28 * extra);
    render(
        &b,
        None,
        (&super::projection::translated(map, -8, -4)?, size),
        out,
    )
}

/// Write an isolated floor and its world-space pins, e.g. deck 1 2.
pub(crate) fn deck(id: usize, z: i32, out: &mut impl Write) -> Result<()> {
    if !(0..=2).contains(&z) {
        return Err("floor outside 0..2".into());
    }
    let b = Battle::new(District::tower(id, 0)?)?;
    render(
        &b,
        Some(z),
        (&b.map.slice(Pos(-23, -7, z))?, (3264, 2400)),
        out,
    )
}

fn render(
    b: &Battle,
    floor: Option<i32>,
    (layout, size): (&str, (u32, u32)),
    out: &mut impl Write,
) -> Result<()> {
    let (mut im, motion) = crate::district::assemble_at(layout, size)?;
    motion.draw(&mut im, 0);
    let text = describe(b, floor)?;
    writeln!(out, "{text}")?;
    image::codecs::png::PngEncoder::new(out).write_image(
        im.as_raw(),
        im.width(),
        im.height(),
        image::ExtendedColorType::Rgba8,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    //! Verify that the board and the full canvas agree, including enlarged wings.
    use image::GenericImageView;
    use proptest::prelude::*;
    use rstest::rstest;

    use super::{Battle, District, LinkKind, Pos, describe};

    #[rstest]
    #[case(1, 0)]
    #[case(20, 1)]
    #[case(29, 2)]
    fn geometry(#[case] id: usize, #[case] seed: u32) {
        let b = Battle::new(District::generate(id, seed).expect("generate compact map"))
            .expect("deploy test squad");
        let data = describe(&b, None).expect("describe frame");
        let count = |key: &str| data.lines().filter(|l| l.starts_with(key)).count();
        assert_eq!(
            count("floor "),
            b.map.board.floor.len(),
            "include every playable tile"
        );
        assert_eq!(count("stairs "), 2, "include both stair landings");
        assert_eq!(count("ladder "), 2, "include both ladder landings");
        assert_eq!(
            count("defender "),
            3,
            "include hidden defenders in reference material"
        );
        assert_eq!(count("crew "), 4, "include every deployed operative");
        assert_eq!(
            count("resident "),
            if id == 1 { 2 } else { 0 },
            "rescue objectives"
        );
        for line in data.lines().skip(1) {
            let mut parts = line.split_whitespace().rev();
            let y = parts
                .next()
                .expect("y")
                .parse::<i32>()
                .expect("integer grid coordinate");
            let x = parts
                .next()
                .expect("x")
                .parse::<i32>()
                .expect("integer grid coordinate");
            assert!(
                (56..1960 + b.map.extra * 56).contains(&x)
                    && (28..1232 + b.map.extra * 28).contains(&y),
                "clipped {line}"
            );
        }
    }

    #[test]
    fn invalid_stage_writes_nothing() {
        let mut data = Vec::new();
        assert!(
            super::write(30, 0, &mut data).is_err(),
            "unknown mission must fail"
        );
        assert!(data.is_empty(), "do not emit a partial manifest");
    }

    #[test]
    fn valid_stage_writes_complete_manifest_and_png() {
        let mut bytes = Vec::new();
        super::write(1, 0, &mut bytes).expect("test fixture write");
        let separator = bytes
            .windows(2)
            .position(|pair| pair == b"\n\n")
            .expect("separator");
        let manifest =
            std::str::from_utf8(bytes.split_at(separator).0).expect("test fixture from utf8");
        let image = image::load_from_memory(bytes.split_at(separator + 2).1)
            .expect("test fixture load from memory");
        let expected = describe(
            &Battle::new(District::generate(1, 0).expect("test fixture generate"))
                .expect("test fixture new"),
            None,
        )
        .expect("test fixture describe");
        assert_eq!(
            manifest,
            expected.trim_end(),
            "write the complete board manifest"
        );
        assert_eq!(image.width(), 2016, "write the full isometric canvas width");
        assert_eq!(
            image.height(),
            1260,
            "write the full isometric canvas height"
        );
        assert!(
            manifest.contains("exit -3 5 0 "),
            "include projected extraction marker"
        );
    }

    #[test]
    fn link_markers_follow_authored_kind() {
        let mut battle = Battle::new(District::generate(1, 0).expect("test fixture generate"))
            .expect("test fixture new");
        for link in battle.map.board.links.values_mut() {
            link.kind = LinkKind::Ladder;
        }
        let manifest = describe(&battle, None).expect("test fixture describe");
        assert_eq!(
            manifest
                .lines()
                .filter(|line| line.starts_with("stairs "))
                .count(),
            0,
            "stair geometry alone must not select the marker"
        );
        assert_eq!(
            manifest
                .lines()
                .filter(|line| line.starts_with("ladder "))
                .count(),
            4,
            "label both ends of the authored ladder links"
        );
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(48))]
        #[test]
        fn every_seeded_marker_is_on_floor_and_inside_canvas(id in 1..=29_usize, seed in any::<u32>()) {
            let battle = Battle::new(District::generate(id, seed).expect("campaign map"))
                .expect("campaign battle");
            let data = describe(&battle, None).expect("manifest");
            let size = (2016 + 56 * battle.map.extra, 1260 + 28 * battle.map.extra);
            let rows = data.lines().skip(1).map(|line| {
                let fields = line.split_whitespace().collect::<Vec<_>>();
                let numbers = fields.iter().skip(1).map(|field| field.parse::<i32>().expect("coordinate"))
                    .collect::<Vec<_>>();
                (*fields.first().expect("manifest row kind"), numbers)
            }).collect::<Vec<_>>();
            let floor = rows.iter().filter(|(kind, _)| *kind == "floor")
                .map(|(_, numbers)| numbers.get(..3).expect("world coordinates")).collect::<Vec<_>>();
            for (kind, numbers) in &rows {
                prop_assert!((56..size.0 - 56).contains(numbers.get(3).expect("screen x")), "clipped {kind} at {numbers:?}");
                prop_assert!((28..size.1 - 28).contains(numbers.get(4).expect("screen y")), "clipped {kind} at {numbers:?}");
                if !matches!(*kind, "floor" | "blocked") {
                    prop_assert!(floor.contains(&numbers.get(..3).expect("world coordinates")), "{kind} outside floor at {numbers:?}");
                }
            }
            prop_assert_eq!(rows.iter().filter(|(kind, _)| *kind == "stairs").count(), 2);
            prop_assert_eq!(rows.iter().filter(|(kind, _)| *kind == "ladder").count(), 2);
        }
    }

    #[rstest]
    #[case(-1)]
    #[case(3)]
    fn invalid_floor_writes_nothing(#[case] floor: i32) {
        let mut data = Vec::new();
        assert!(
            super::deck(1, floor, &mut data).is_err(),
            "reject floor {floor}"
        );
        assert!(
            data.is_empty(),
            "invalid floor must not emit a partial stream"
        );
    }

    #[rstest]
    #[case(0)]
    #[case(1)]
    #[case(2)]
    fn deck_stream_contains_only_requested_floor(#[case] z: i32) {
        let mut bytes = Vec::new();
        super::deck(1, z, &mut bytes).expect("test fixture deck");
        let separator = bytes
            .windows(2)
            .position(|part| part == b"\n\n")
            .expect("missing atlas separator");
        let manifest =
            std::str::from_utf8(bytes.split_at(separator).0).expect("test fixture from utf8");
        let image = image::load_from_memory(bytes.split_at(separator + 2).1)
            .expect("test fixture load from memory");
        assert_eq!(
            (image.width(), image.height()),
            (3264, 2400),
            "full floor canvas for {z}"
        );
        let floor = z.to_string();
        assert!(
            manifest
                .lines()
                .skip(1)
                .all(|line| { line.split_whitespace().nth(3) == Some(floor.as_str()) }),
            "all pins and terrain must belong to floor {z}"
        );
        let map = District::tower(1, 0).expect("test fixture tower");
        let p = *map
            .board
            .floor
            .iter()
            .find(|p| p.2 == z)
            .expect("missing floor");
        let (sx, sy) = Pos(p.0 + 23, p.1 + 7, 0).screen(0);
        assert!(
            manifest.contains(&format!("floor {} {} {z} {sx} {sy}", p.0, p.1)),
            "translated floor pin must match the rendered camera on floor {z}"
        );
    }

    #[test]
    fn roof_export_keeps_pins_on_the_rendered_deck() {
        let mut data = Vec::new();
        super::deck(1, 2, &mut data).expect("test fixture deck");
        let separator = data
            .windows(2)
            .position(|pair| pair == b"\n\n")
            .expect("missing atlas manifest separator");
        let manifest =
            std::str::from_utf8(data.split_at(separator).0).expect("test fixture from utf8");
        let image = image::load_from_memory(data.split_at(separator + 2).1)
            .expect("test fixture load from memory");
        assert_eq!(image.dimensions(), (3264, 2400), "export the whole roof");
        let mut tiles = 0;
        for line in manifest.lines().filter(|line| line.starts_with("floor ")) {
            let values = line
                .split_whitespace()
                .skip(1)
                .map(str::parse::<i32>)
                .collect::<Result<Vec<_>, _>>()
                .expect("test fixture split whitespace");
            let &[_, _, z, x, y] = values.as_slice() else {
                panic!("invalid floor pin");
            };
            assert_eq!(z, 2, "roof export must contain only roof floor pins");
            assert!(
                (56..3208).contains(&x) && (28..2372).contains(&y),
                "roof pin must fit the image at ({x},{y})"
            );
            let ink = image.get_pixel(
                u32::try_from(x).expect("test fixture try from"),
                u32::try_from(y).expect("test fixture try from"),
            );
            assert_ne!(
                ink.0[..3],
                [12, 13, 20],
                "roof pin must meet a painted tile"
            );
            tiles += 1;
        }
        assert!(tiles > 100, "roof export must retain its walkable floor");
    }
}
