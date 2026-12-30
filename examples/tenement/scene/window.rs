//! Move a viewport across the full district without copying hidden pixels.

use image::{GenericImage, GenericImageView, Rgba, RgbaImage};

use super::{Result, Scene, weather};
use crate::district::Ambient;

/// Intersect the viewport with one source axis, including negative pan positions.
fn clipped(start: i32, span: u32, available: u32) -> (u32, u32, u32) {
    let source = u32::try_from(start).unwrap_or_default().min(available);
    let target = u32::try_from(start.saturating_neg())
        .unwrap_or_default()
        .min(span);
    (source, target, (span - target).min(available - source))
}

/// Copy an interior view by rows. Every byte comes from the scene, including alpha.
fn interior(base: &RgbaImage, (x, y): (u32, u32), (w, h): (u32, u32)) -> Result<RgbaImage> {
    let stride = usize::try_from(base.width())? * 4;
    let left = usize::try_from(x)? * 4;
    let columns = left..left + usize::try_from(w)? * 4;
    let rows = usize::try_from(h)?;
    let mut bytes = Vec::with_capacity(rows * columns.len());
    let source = base.as_raw().chunks_exact(stride).skip(usize::try_from(y)?);
    for row in source.take(rows) {
        bytes.extend_from_slice(row.get(columns.clone()).ok_or("invalid viewport columns")?);
    }
    RgbaImage::from_raw(w, h, bytes).ok_or_else(|| "invalid viewport rows".into())
}

impl Scene {
    /// Synchronize colour and depth, e.g. for several held doors and one moving leaf.
    pub(crate) fn doorway(&mut self, active: impl IntoIterator<Item = crate::district::Opening>) {
        if let Some(motion) = &mut self.district {
            motion.set_opening(&mut self.base, active);
        }
    }

    /// Copy a moving viewport, e.g. a close view of one ladder during a climb.
    pub(crate) fn window(
        &self,
        ambient: Ambient,
        offset: (i32, i32),
        size: (u32, u32),
    ) -> Result<RgbaImage> {
        let (x, left, w) = clipped(offset.0, size.0, self.base.width());
        let (y, top, h) = clipped(offset.1, size.1, self.base.height());
        let mut out = if (w, h) == size && w > 0 {
            interior(&self.base, (x, y), size)?
        } else {
            let mut padded = RgbaImage::from_pixel(size.0, size.1, Rgba([12, 13, 20, 255]));
            if w > 0 && h > 0 {
                padded.copy_from(&*self.base.view(x, y, w, h), left, top)?;
            }
            padded
        };
        if let Some(motion) = &self.district {
            motion.draw_at(&mut out, ambient, offset);
        }
        if let Some(width) = self.rain {
            weather::rain(&mut out, ambient.tick, size.0.min(width));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    //! A crop must agree with a full draw at the same ambient tick.
    use image::imageops;

    use super::*;

    #[rstest::rstest]
    #[case((120,29))]
    #[case((0,0))]
    #[case((456,290))]
    #[case((-19,-114))]
    #[case((1400,731))]
    #[case((1480,1000))]
    fn cropped_art_and_particles(#[case] at: (i32, i32)) {
        let scene = Scene::district_view("@district dry\ndeck 0 0 0\nsparks 0 0 0", (1440, 810))
            .expect("render district");
        let expected = scene.draw(7);
        let mut reference = RgbaImage::from_pixel(984, 520, Rgba([12, 13, 20, 255]));
        imageops::replace(
            &mut reference,
            &expected,
            -i64::from(at.0),
            -i64::from(at.1),
        );
        let cut = scene
            .window(
                Ambient {
                    tick: 7,
                    flashes: true,
                },
                at,
                (984, 520),
            )
            .expect("crop viewport");
        assert!(
            cut == reference,
            "aligned source and destination after pan {at:?}"
        );
    }
}
