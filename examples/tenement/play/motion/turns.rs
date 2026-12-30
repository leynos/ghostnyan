//! Register one consistent bearing per moving defender and one pivot per solid post.
use image::{RgbaImage, SubImage, imageops};

use super::{Anchor, Bearing, Point};
use crate::{
    Result,
    play::{
        Game,
        cast::{Id, Person, Placement},
    },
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
    pub(in crate::play) fn ink(self, game: &Game, (dx, dy): Point) -> bool {
        use image::GenericImageView as _;

        let Ok((sprite, (u, v))) = game.post_art(self.actor) else {
            return false;
        };
        let (Ok(x), Ok(y)) = (u32::try_from(dx + u), u32::try_from(dy + v)) else {
            return false;
        };
        x < sprite.width() && y < sprite.height() && sprite.get_pixel(x, y).0[3] >= 64
    }
}

/// Screen offsets (right, up) at release, clockwise from east. When the
/// weapon is behind a backpack the line emerges beyond the silhouette.
struct Rig(Id, usize, [Point; 8]);

const RIGS: [Rig; 12] = [
    Rig(
        Id(21),
        4,
        [
            (36, 74),
            (26, 70),
            (-1, 66),
            (-25, 70),
            (-39, 75),
            (-27, 84),
            (0, 96),
            (32, 84),
        ],
    ),
    Rig(
        Id(22),
        4,
        [
            (55, 73),
            (37, 63),
            (0, 65),
            (-34, 61),
            (-55, 75),
            (-40, 84),
            (0, 98),
            (47, 85),
        ],
    ),
    Rig(
        Id(23),
        4,
        [
            (48, 75),
            (31, 67),
            (-2, 70),
            (-29, 63),
            (-49, 76),
            (-33, 89),
            (0, 99),
            (35, 85),
        ],
    ),
    Rig(
        Id(24),
        4,
        [
            (60, 72),
            (52, 51),
            (15, 43),
            (-32, 47),
            (-56, 72),
            (-40, 65),
            (0, 100),
            (45, 82),
        ],
    ),
    Rig(
        Id(26),
        5,
        [
            (50, 83),
            (-3, 70),
            (-12, 75),
            (-35, 78),
            (-51, 82),
            (-41, 89),
            (0, 106),
            (48, 84),
        ],
    ),
    Rig(
        Id(27),
        4,
        [
            (73, 81),
            (63, 75),
            (-2, 71),
            (-53, 66),
            (-59, 81),
            (-48, 97),
            (0, 107),
            (55, 95),
        ],
    ),
    Rig(
        Id(29),
        4,
        [
            (50, 74),
            (39, 70),
            (1, 65),
            (-30, 59),
            (-45, 76),
            (-32, 86),
            (0, 106),
            (34, 88),
        ],
    ),
    Rig(
        Id(30),
        4,
        [
            (46, 60),
            (61, 60),
            (-33, 50),
            (-53, 60),
            (-44, 61),
            (-52, 69),
            (0, 116),
            (57, 65),
        ],
    ),
    Rig(
        Id(31),
        6,
        [
            (30, 33),
            (29, 28),
            (0, 24),
            (-26, 29),
            (-28, 32),
            (-24, 36),
            (0, 54),
            (25, 41),
        ],
    ),
    Rig(
        Id(35),
        6,
        [
            (40, 76),
            (29, 65),
            (-10, 58),
            (-28, 64),
            (-42, 76),
            (-33, 105),
            (0, 119),
            (35, 104),
        ],
    ),
    Rig(
        Id(39),
        6,
        [
            (75, 91),
            (54, 76),
            (2, 66),
            (-51, 72),
            (-72, 91),
            (-39, 97),
            (0, 115),
            (50, 97),
        ],
    ),
    Rig(
        Id(22),
        5,
        [
            (49, 76),
            (37, 69),
            (4, 70),
            (-33, 68),
            (-48, 77),
            (-38, 83),
            (0, 98),
            (39, 84),
        ],
    ),
];

/// Keep the supported uniforms in the same order as the registration tool.
fn find(id: Id, slot: usize) -> Option<(usize, &'static Rig)> {
    RIGS.iter()
        .enumerate()
        .find(|(_, r)| r.0 == id && r.1 == slot)
}

/// Match by both identity and assignment, e.g. Regular uses row 11 behind a shield.
pub(super) fn row(id: Id, slot: usize) -> Result<u32> {
    let (index, _) =
        find(id, slot).ok_or_else(|| format!("unknown active uniform {id:?} for {slot}"))?;
    Ok(u32::try_from(index)?)
}

impl Game {
    /// The unassigned campaign rifle uses a corrected shoulder on the southwest
    /// shot. For example, it appears beside Vestibule in operation six.
    pub(super) fn patrol_lift(&self, slot: usize, bearing: Bearing) -> bool {
        self.battle.map.expanded
            && slot == 4
            && bearing.index() == 3
            && self.battle.map.cast.defender(slot).is_none()
    }

    /// Give a visible defender's muzzle relative to the feet, e.g. Stilt fires from
    /// (75, -91) in the eastern view. Stock actors keep their usual shoulder line.
    pub(in crate::play) fn muzzle(&self, slot: usize, bearing: Bearing) -> Option<Point> {
        if self.patrol_lift(slot, bearing) {
            return Some((-42, -68));
        }
        let actor = self.battle.map.cast.defender(slot)?;
        let (_, Rig(_, _, muzzles)) = find(actor.id, slot)?;
        let &(x, h) = muzzles.get(usize::try_from(bearing.index()).ok()?)?;
        Some((x, -h))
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
