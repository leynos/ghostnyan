//! Encode district geometry for the scene painter and the voxel editor.
use std::fmt::Write;

use super::{District, Pos};
use crate::Result;

/// Emit a camera-relative district for the painter, e.g. `map(&district, 0)` for the initial view.
pub(super) fn map(layout: &District, pan: i32) -> Result<String> {
    let mut text = String::from("@district\n");
    for (name, Pos(x, y, z), w, h) in &layout.stamps {
        writeln!(text, "{name} {} {y} {z} {w} {h}", x - pan)?;
    }
    Ok(text)
}

/// Export a `VoxelForge` `place_many` array with the vertical axis mapped to Y, e.g. storey one
/// becomes Y = 4.
pub(super) fn voxels(layout: &District) -> String {
    let blocks = layout
        .board
        .floor
        .iter()
        .map(|p| (p, "#377f82"))
        .chain(layout.board.cover.iter().map(|p| (p, "#e34529")))
        .map(|(p, c)| format!("[{},{},{},\"{c}\"]", p.0, p.2 * 4, p.1))
        .collect::<Vec<_>>();
    format!("[{}]", blocks.join(","))
}
