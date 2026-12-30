//! Register one consistent bearing per moving defender and one pivot per solid post.
use image::{RgbaImage, SubImage, imageops};

use super::{Anchor, Bearing, Point};
use crate::{
    Result,
    play::cast::{Id, Person, Placement},
};

impl Placement {
    /// Centre even-width bodies between diamonds. For example, Ada lies half
    /// a column nearer than her northwest corner, at an extra (28,14) pixels.
    pub(in crate::play) fn anchor(self) -> Anchor {
        let [u, v] = self.actor.span.map(|n| i32::from(n) - 1);
        let Anchor {
            point: (x, y),
            depth,
        } = self.at.into();
        Anchor {
            point: (x + 28 * (u - v), y + 14 * (u + v)),
            depth: depth + 28 * (u + v),
        }
    }

    /// Test source opacity at a projected offset, e.g. through the gap between struts.
    pub(in crate::play) fn ink(self, game: &crate::play::Game, (dx, dy): Point) -> bool {
        use image::GenericImageView as _;

        let Ok((sprite, [u, v])) = self.actor.field_form(game.battle.map.id) else {
            return false;
        };
        let (Ok(x), Ok(y)) = (u32::try_from(dx + u), u32::try_from(dy + v)) else {
            return false;
        };
        x < sprite.width() && y < sprite.height() && sprite.get_pixel(x, y).0[3] >= 64
    }
}

/// Keep the supported uniforms in the same order as the registration tool.
fn row(id: Id, slot: usize) -> Result<u32> {
    match (id.0, slot) {
        (21..=24, 4) => Ok(u32::try_from(id.0)? - 21),
        (26, 5) => Ok(4),
        (27, 4) => Ok(5),
        (29 | 30, 4) => Ok(u32::try_from(id.0)? - 23),
        (31, 6) => Ok(8),
        (35, 6) => Ok(9),
        (39, 6) => Ok(10),
        (22, 5) => Ok(11),
        _ => Err(format!("unknown active uniform {id:?} for {slot}").into()),
    }
}

/// A named actor keeps the original pivot even when carrying an alternate shield.
pub(super) fn uniform(
    person: &Person,
    slot: usize,
    facing: Bearing,
) -> Result<(SubImage<&'static RgbaImage>, Point)> {
    let sheet = super::studio::turns()?;
    if sheet.dimensions() != (8 * 192, 12 * 160) {
        return Err("invalid bearing page".into());
    }
    let tile = imageops::crop_imm(
        sheet,
        facing.index() * 192,
        row(person.id, slot)? * 160,
        192,
        160,
    );
    Ok((tile, (96, 136)))
}
