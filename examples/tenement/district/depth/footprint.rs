//! Register art at the middle of its Voxel Forge rectangle, including even spans.

use crate::Result;

#[derive(Clone, Copy, Default)]
pub(super) struct Footprint {
    dx: i64,
    dy: i64,
    extent: i64,
}

impl Footprint {
    /// Strip the registration before the atlas lookup, e.g. `-p.pew@2x1`.
    pub(super) fn read(key: &str) -> Result<(&str, Self)> {
        let Some((art, span)) = key.split_once('@') else {
            return Ok((key, Self::default()));
        };
        let (a, b) = span.split_once('x').ok_or("invalid footprint")?;
        let w = a.parse::<i64>()?;
        let h = b.parse::<i64>()?;
        if !(1..=29).contains(&w) || !(1..=21).contains(&h) {
            return Err("footprint exceeds district".into());
        }
        let left = (w + 1).rem_euclid(2);
        let back = (h + 1).rem_euclid(2);
        Ok((
            art,
            Self {
                dx: 28 * (back - left),
                dy: -14 * (back + left),
                extent: 28 * (w - h),
            },
        ))
    }

    /// Offset the marker to the true pivot, e.g. 28 px towards the back for 2 × 2.
    pub(super) const fn centre(self, (x, y): (i64, i64)) -> (i64, i64) {
        (x + self.dx, y + self.dy)
    }

    /// Move the depth plane by twice the row offset, including for soft shadows.
    pub(super) const fn shift(self) -> i64 { 2 * self.dy }

    /// Follow the middle of the occupied strip until its square end caps.
    /// For example a six-cell tram recedes by one depth unit per pixel across.
    pub(super) fn ridge(self, column: i64) -> i64 {
        let cap = self.extent.abs();
        column.clamp(-cap, cap) * self.extent.signum()
    }
}

#[cfg(test)]
mod tests {
    //! Check the projection against the endpoints of the reserved rectangle.
    use proptest::prelude::*;

    use super::*;

    proptest! {
        #[test]
        fn spans_have_the_same_pivot_as_their_voxels(w in 1_i64..=29, h in 1_i64..=21) {
            let label = format!("-p.carriage@{w}x{h}");
            let (name, shape) = Footprint::read(&label).expect("valid dimensions");
            let x = -(w.div_euclid(2)) + (w-1).div_euclid(2);
            let y = -(h.div_euclid(2)) + (h-1).div_euclid(2);
            prop_assert_eq!(name, "-p.carriage", "retain the mirrored texture");
            prop_assert_eq!(shape.centre((0,0)), (28*(x-y), 14*(x+y)), "geometric centre");
            prop_assert_eq!(shape.shift(), 28*(x+y), "depth must move with the image");
        }
    }

    #[rstest::rstest]
    #[case("p.tram@2x6", -112)]
    #[case("-p.tram@6x2", 112)]
    #[case("p.tram@2x2", 0)]
    #[case("p.tram", 0)]
    fn strip_depth_uses_world_orientation(#[case] key: &str, #[case] delta: i64) -> Result<()> {
        let (_, shape) = Footprint::read(key)?;
        assert_eq!(
            shape.ridge(320),
            delta,
            "right cap must meet the occupied cells"
        );
        assert_eq!(shape.ridge(-320), -delta, "left cap must mirror the right");
        assert_eq!(
            shape.ridge(48),
            delta.signum() * 48,
            "the middle must follow the long axis"
        );
        Ok(())
    }

    #[rstest::rstest]
    fn reject_invalid_span(#[values("x", "0x2", "2x-1", "3x22", "30x5", "2x3@1x2")] span: &str) {
        assert!(
            Footprint::read(&format!("p.pew@{span}")).is_err(),
            "reject {span}"
        );
    }
}
