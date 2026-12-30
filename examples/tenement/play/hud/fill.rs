//! Clip colour spans once per row for the HUD and menu painters.

use image::{Pixel, Rgba, RgbaImage};

use super::Ink;

/// Fill a clipped rectangle, e.g. a title stripe.
pub(in crate::play) fn bar(
    im: &mut RgbaImage,
    (x, y): (i32, i32),
    (width, height): (i32, i32),
    colour: Ink,
) {
    let offset = |n| usize::try_from(n).unwrap_or_default();
    let stride = usize::try_from(im.width()).unwrap_or_default();
    let left = offset(x);
    let right = offset(x.saturating_add(width)).min(stride);
    if left >= right {
        return;
    }
    let spans = im
        .as_mut()
        .as_chunks_mut::<4>()
        .0
        .chunks_exact_mut(stride)
        .take(offset(y.saturating_add(height)))
        .skip(offset(y))
        .filter_map(|row| row.get_mut(left..right));
    let [_, _, _, alpha] = colour;
    for span in spans {
        if alpha == 255 {
            span.fill(colour);
        } else {
            for pixel in span {
                Rgba::from_slice_mut(pixel).blend(&Rgba(colour));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    //! Compare both fill paths against individual pixel blends.
    use super::super::dot;

    #[rstest::rstest]
    #[case::opaque([38, 164, 254, 255])]
    #[case::glass([244, 255, 198, 133])]
    #[case::invisible([129, 121, 233, 0])]
    fn opaque_panel_and_translucent_edges_share_clipping(#[case] ink: super::Ink) {
        let mut picture = image::RgbaImage::from_pixel(21, 12, image::Rgba([98, 170, 63, 201]));
        let mut reference = picture.clone();
        for (x, y, width, height) in [
            (-3, 1, 26, 4),
            (12, 7, 12, 8),
            (8, -4, 2, 11),
            (30, 1, 3, 2),
            (4, 5, 0, 8),
            (8, 9, -1, 4),
            (0, 0, 21, 1),
        ] {
            super::bar(&mut picture, (x, y), (width, height), ink);
            for v in y..y + height {
                for u in x..x + width {
                    dot(&mut reference, u, v, ink);
                }
            }
            assert_eq!(
                picture, reference,
                "clipping at ({x}, {y}) with extent {width} by {height}"
            );
        }
    }
}
