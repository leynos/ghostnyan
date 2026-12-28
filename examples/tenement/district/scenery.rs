//! Project modular materials in world space and align scenery at ground contacts.

use image::{RgbaImage, imageops};

use super::Atlas;
use crate::Result;

/// Each file is still an ordinary reusable PNG. The list is generated alongside the art.
macro_rules! scenery {
    ($key:ident, $($name:literal),* $(,)?) => {
        match $key {
            $($name => Ok(include_bytes!(concat!("scenery/", $name, ".png")))),*,
            _ => Err(format!("unknown district piece {}", $key).into()),
        }
    };
}

/// Resolve a projected module, e.g. `piece("p.washers")` returns a row of machines.
pub(super) fn piece(key: &str) -> Result<&'static [u8]> {
    if key.starts_with("p.") && key >= "p.m" {
        include!("fittings.in")
    } else if key.starts_with("p.") {
        include!("furniture.in")
    } else {
        include!("scenery.in")
    }
}

/// Decode a full repeat on first use, e.g. phase 5 is column 1 of row 1.
pub(super) fn paving<'a, 'map>(
    atlas: &'a mut Atlas<'map>,
    lookup: (&'map str, i32),
) -> Result<&'a RgbaImage> {
    if let Some(tile) = atlas.get(&lookup) {
        return Ok(tile);
    }
    let sheet = image::load_from_memory(piece(lookup.0)?)?.into_rgba8();
    if sheet.dimensions() != (448, 224) {
        return Err("paving must have four rows of four 112 by 56 diamonds".into());
    }
    for row in 0..4 {
        for col in 0..4 {
            let tile = imageops::crop_imm(&sheet, col * 112, row * 56, 112, 56).to_image();
            atlas.insert((lookup.0, i32::try_from(row * 4 + col)?), tile);
        }
    }
    atlas
        .get(&lookup)
        .ok_or_else(|| "invalid material phase".into())
}

/// Derive an anchor from the footprint, e.g. half a diamond under a two-cell object.
pub(super) fn anchor(key: &str, w: i64, h: i64) -> Option<(i64, i64)> {
    let left = if key.starts_with('-') { -w } else { 0 };
    let half = w.midpoint(0);
    let name = key.trim_start_matches('-');
    let bottom = match name {
        "p.bellmetal" => -28,
        "p.carving" => 18,
        "p.packets" | "p.slag" | "p.scrapcan" | "p.scrapframe" => -47,
        "p.drum" => -100,
        "p.hook" => -11,
        "p.suspension" => -614,
        "p.home" | "p.away" => 107,
        "p.ferryboat" => 211,
        "p.railmast" | "p.crossbeam" => 84,
        "p.pergola" => -84,
        "p.chandel" => -122,
        "p.pagodaroof" => -246,
        "p.skeleton" => -128,
        "p.theatre" => -110,
        "p.alabaster" | "p.iron" | "p.concrete" | "p.tile" => 12,
        _ => w.div_euclid(6).min(h.div_euclid(4)),
    };
    if name == "p.cauldron" {
        return Some((-59, -h - 41));
    }
    if name == "p.beam" {
        return Some((0, -215));
    }
    if name == "p.cables" {
        return Some((-half, -371));
    }
    if name == "t.ladder" {
        return Some((28 - half, -237));
    }
    let (category, kind) = name.split_once('.')?;
    Some(match category {
        "a" | "n" if matches!(kind, "marble" | "glass") => (-156, -376),
        "g" => (-56, -28),
        "t" => (-56, -220),
        "a" => (-56, -304),
        "n" => (0, -344),
        "b" => (-80, -160),
        "w" => (left, -220),
        "r" => (left, -h),
        "e" => (left, -28),
        "d" | "i" => (-half, -h.midpoint(0)),
        "p" => (-half, bottom - h),
        _ => return None,
    })
}
