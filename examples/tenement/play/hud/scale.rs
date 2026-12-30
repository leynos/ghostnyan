//! Reduce an opaque game frame directly into the HUD using pixel-centred bilinear taps.

use image::RgbaImage;

use crate::Result;

#[derive(Clone, Copy)]
struct Tap {
    first: u32,
    weight: u32,
}

impl Tap {
    /// The game camera only shrinks its source by factors between 1 and 1.8.
    const fn at(pixel: u32, source: u32, output: u32) -> Self {
        let centre = ((2 * pixel + 1) * source - output) * 128;
        let fixed = centre.div_euclid(output);
        Self {
            first: fixed >> 8,
            weight: fixed & 255,
        }
    }
}

/// Leave a byte between channels. With weights totalling 256 the largest
/// rounded numerator in any lane is 255 * 256 + 128, below the carry bit.
#[derive(Clone, Copy)]
struct Channels(u64);

impl Channels {
    /// Expand four independent colour channels, including alpha.
    fn unpack([r, g, b, a]: [u8; 4]) -> Self {
        Self(u64::from(r) | u64::from(g) << 16 | u64::from(b) << 32 | u64::from(a) << 48)
    }

    /// Round each axis separately to preserve the original filter exactly.
    fn mix(self, end: Self, weight: u32) -> Self {
        let w = u64::from(weight);
        let sum = self.0 * (256 - w) + end.0 * w + 0x0080_0080_0080_0080;
        Self((sum >> 8) & 0x00ff_00ff_00ff_00ff)
    }

    /// Return to the framebuffer's RGBA byte order.
    fn colour(self) -> [u8; 4] {
        [0, 16, 32, 48].map(|shift| u8::try_from((self.0 >> shift) & 255).unwrap_or_default())
    }
}

const STRIDE: usize = 1440 * 4;
const SURVEY_WIDTH: usize = 2160;
type Scanline<'a> = &'a [[u8; 4]];

/// Read two complete neighbouring scanlines just once for each output row.
fn pair(input: &RgbaImage, at: u32) -> Option<(Scanline<'_>, Scanline<'_>)> {
    let width = usize::try_from(input.width()).ok()?;
    let first = usize::try_from(at).ok()? * width;
    let rows = input
        .as_raw()
        .as_chunks::<4>()
        .0
        .get(first..first + 2 * width)?;
    Some(rows.split_at(width))
}

/// Locate the two neighbours for a panoramic lens or an intermediate zoom.
fn across(row: Scanline<'_>, tap: Tap) -> Option<Channels> {
    let offset = usize::try_from(tap.first).ok()?;
    let [a, b] = row.get(offset..)?.first_chunk::<2>()?;
    Some(Channels::unpack(*a).mix(Channels::unpack(*b), tap.weight))
}

/// For the 3:2 survey lens each trio supplies two centres at one and three
/// quarters of a pixel past the respective left neighbours. Share the middle tap.
fn survey(first: Scanline<'_>, second: Scanline<'_>, dest: &mut [[u8; 4]], weight: u32) {
    let groups = first
        .as_chunks::<3>()
        .0
        .iter()
        .zip(second.as_chunks::<3>().0);
    for ([left, right], (upper, lower)) in dest.as_chunks_mut::<2>().0.iter_mut().zip(groups) {
        let [ul, um, ur] = upper.map(Channels::unpack);
        let [ll, lm, lr] = lower.map(Channels::unpack);
        *left = ul.mix(um, 64).mix(ll.mix(lm, 64), weight).colour();
        *right = um.mix(ur, 192).mix(lm.mix(lr, 192), weight).colour();
    }
}

/// Split only into complete scanlines. Each caller owns its output until joined.
fn band(
    input: &RgbaImage,
    cols: &[Tap],
    bytes: &mut [u8],
    top: usize,
) -> std::result::Result<(), &'static str> {
    for (i, row) in bytes.as_chunks_mut::<STRIDE>().0.iter_mut().enumerate() {
        let y = u32::try_from(i + top).map_err(|_| "invalid output row")?;
        let v = Tap::at(y, input.height(), 810);
        let (first, second) = pair(input, v.first).ok_or("lens exceeds source rows")?;
        let dest = row.as_chunks_mut::<4>().0;
        if first.len() == SURVEY_WIDTH {
            survey(first, second, dest, v.weight);
            continue;
        }
        for (pixel, &u) in dest.iter_mut().zip(cols) {
            let upper = across(first, u).ok_or("lens exceeds upper row")?;
            let lower = across(second, u).ok_or("lens exceeds lower row")?;
            *pixel = upper.mix(lower, v.weight).colour();
        }
    }
    Ok(())
}

/// Keep type and portrait panels at native size while reducing the wider survey.
/// For example, a 2160 by 1215 street fills the visible part of a 1440 by 810 view.
pub(super) fn board(input: &RgbaImage, output: &mut RgbaImage) -> Result<()> {
    let (width, height) = input.dimensions();
    let top = usize::try_from(super::MAP_ROWS.start)?;
    let visible = top * STRIDE..usize::try_from(super::MAP_ROWS.end)? * STRIDE;
    let canvas = output
        .as_mut()
        .get_mut(visible.clone())
        .ok_or("small game panel")?;
    if (width, height) == (1440, 810) {
        canvas.copy_from_slice(input.as_raw().get(visible).ok_or("small game frame")?);
        return Ok(());
    }
    if !(1441..=2592).contains(&width) || !(811..=1458).contains(&height) {
        return Err("invalid survey dimensions".into());
    }
    let cols = if usize::try_from(width)? == SURVEY_WIDTH {
        Vec::new()
    } else {
        (0..1440).map(|u| Tap::at(u, width, 1440)).collect()
    };
    let lines = super::MAP_ROWS.len().div_euclid(3);
    std::thread::scope(|scope| -> Result<()> {
        let (first, remaining) = canvas.split_at_mut(lines * STRIDE);
        let (middle, last) = remaining.split_at_mut(lines * STRIDE);
        let upper =
            std::thread::Builder::new().spawn_scoped(scope, || band(input, &cols, first, top))?;
        let bottom = std::thread::Builder::new()
            .spawn_scoped(scope, || band(input, &cols, last, top + 2 * lines))?;
        band(input, &cols, middle, top + lines)?;
        upper.join().map_err(|_| "top scanlines failed")??;
        bottom.join().map_err(|_| "bottom scanlines failed")??;
        Ok(())
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    //! Colour channels, crop ends and every intermediate camera scale.
    use image::{Pixel as _, Rgba};
    use rstest::rstest;

    use super::*;

    /// The original two rounds of per-channel interpolation, independent of row packing.
    fn expected(src: &RgbaImage, (x, y): (u32, u32)) -> Rgba<u8> {
        let u = Tap::at(x, src.width(), 1440);
        let v = Tap::at(y, src.height(), 810);
        if src.width() == 1440 {
            return *src.get_pixel(x, y);
        }
        let blend = |a: &Rgba<u8>, b: &Rgba<u8>, w: u32| {
            a.map2(b, |p, q| {
                let total = u32::from(p) * (256 - w) + u32::from(q) * w;
                u8::try_from((total + 128) >> 8).expect("weighted mean fits one byte")
            })
        };
        let row = |j| {
            blend(
                src.get_pixel(u.first, j),
                src.get_pixel(u.first + 1, j),
                u.weight,
            )
        };
        blend(&row(v.first), &row(v.first + 1), v.weight)
    }

    #[rstest]
    #[case::native(90)]
    #[case::mid_zoom(113)]
    #[case::survey(135)]
    #[case::panorama(162)]
    fn only_paint_visible_rows(#[case] zoom: u32) {
        let src = RgbaImage::from_fn(zoom * 16, zoom * 9, |x, y| {
            let noise = x.wrapping_mul(352_711_679) ^ y.wrapping_mul(843_598_903);
            Rgba(
                [0, 8, 16, 24]
                    .map(|shift| u8::try_from((noise >> shift) & 255).expect("masked colour")),
            )
        });
        let untouched = Rgba([47, 55, 42, 112]);
        let mut dst = RgbaImage::from_pixel(1440, 980, untouched);
        board(&src, &mut dst).expect("a game lens must fit");
        for y in [0, 75, 748, 809, 979] {
            assert!(
                dst.rows()
                    .nth(y)
                    .expect("HUD row")
                    .all(|ink| *ink == untouched),
                "row {y} belongs entirely to the opaque HUD at zoom {zoom}"
            );
        }
        for y in 76..748 {
            for x in (0..1440).step_by(23).chain(1434..1440) {
                assert_eq!(
                    *dst.get_pixel(x, y),
                    expected(&src, (x, y)),
                    "rounding or row seam at ({x},{y}) and zoom {zoom}"
                );
            }
        }
    }

    #[rstest]
    #[case(0,[255,0,53,254])]
    #[case(128,[128,128,77,255])]
    #[case(256,[0,255,101,255])]
    fn independent_bytes(#[case] weight: u32, #[case] expected: [u8; 4]) {
        let start = Rgba([255, 0, 53, 254]);
        let end = Rgba([0, 255, 101, 255]);
        assert_eq!(
            Channels::unpack(start.0)
                .mix(Channels::unpack(end.0), weight)
                .colour(),
            expected,
            "no channel carry"
        );
    }

    #[test]
    fn all_zoom_stops() {
        for scale in 91..=162 {
            for n in [9, 16] {
                let source = scale * n;
                let last = 90 * n - 1;
                let tap = Tap::at(last, source, 90 * n);
                assert_eq!(
                    tap.first + 1,
                    source - 1,
                    "final pixel must reach edge at scale {scale}"
                );
            }
        }
    }
}
