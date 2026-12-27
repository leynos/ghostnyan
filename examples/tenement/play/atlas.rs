//! Export one complete campaign board without the player viewport or fog.
use std::{fmt::Write as _, io::Write};

use image::ImageEncoder;

use super::{
    battle::Battle,
    board::Pos,
    district::{District, EXIT, SWITCH},
};
use crate::Result;

/// Match the atlas translation in the district map, preserving texture phase.
fn cell(text: &mut String, kind: &str, p: Pos) -> Result<()> {
    let (sx, sy) = Pos(p.0 + 8, p.1 + 4, p.2).screen(0);
    writeln!(text, "{kind} {} {} {} {sx} {sy}", p.0, p.1, p.2)?;
    Ok(())
}

fn describe(b: &Battle) -> Result<String> {
    let map = &b.map;
    let mut text = format!("{}|{}|{}\n", map.name, map.area, map.item);
    for &p in &map.board.floor {
        cell(&mut text, "floor", p)?;
    }
    for &p in &map.board.cover {
        cell(&mut text, "blocked", p)?;
    }
    for (&p, &q) in &map.board.links {
        cell(
            &mut text,
            if p.planar(q) > 1 { "stairs" } else { "ladder" },
            p,
        )?;
    }
    for &p in &b.rescues {
        cell(&mut text, "resident", p)?;
    }
    for (kind, p) in [("exit", EXIT), ("power", SWITCH), ("cache", map.cache)] {
        cell(&mut text, kind, p)?;
    }
    for (i, u) in b.living() {
        cell(&mut text, if i < 4 { "crew" } else { "defender" }, u.pos)?;
    }
    Ok(text)
}

/// Write the geometry manifest, an empty line and a PNG, e.g. atlas 1 0.
pub(crate) fn write(id: usize, seed: u32, out: &mut impl Write) -> Result<()> {
    let b = Battle::new(District::generate(id, seed)?)?;
    let map = &b.map;
    let extra = u32::try_from(map.extra)?;
    let size = (2016 + 56 * extra, 1260 + 28 * extra);
    let (mut im, motion) = crate::district::assemble_at(&map.layout(-8, -4)?, size)?;
    motion.draw(&mut im, 0);
    let text = describe(&b)?;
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
    use rstest::rstest;

    use super::{Battle, District, describe};

    #[rstest]
    #[case(1, 0)]
    #[case(20, 1)]
    #[case(29, 2)]
    fn geometry(#[case] id: usize, #[case] seed: u32) -> crate::Result<()> {
        let b = Battle::new(District::generate(id, seed)?)?;
        let data = describe(&b)?;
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
        assert_eq!(
            count("resident "),
            if id == 1 { 2 } else { 0 },
            "rescue objectives"
        );
        for line in data.lines().skip(1) {
            let mut parts = line.split_whitespace().rev();
            let y = parts.next().ok_or("y")?.parse::<i32>()?;
            let x = parts.next().ok_or("x")?.parse::<i32>()?;
            assert!(
                (56..1960 + b.map.extra * 56).contains(&x)
                    && (28..1232 + b.map.extra * 28).contains(&y),
                "clipped {line}"
            );
        }
        Ok(())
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
}
