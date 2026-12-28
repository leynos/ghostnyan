//! Reduce an opaque game frame directly into the HUD using pixel-centred bilinear taps.

use image::{Pixel, Rgba, RgbaImage};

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

/// Subpixel weights add to 256. Every weighted sum fits into 16 bits.
fn mix(start: Rgba<u8>, end: Rgba<u8>, weight: u32) -> Rgba<u8> {
    let fine = u16::try_from(weight).unwrap_or_default();
    start.map2(&end, |a, b| {
        let sample = u16::from(a) * (256 - fine) + u16::from(b) * fine;
        u8::try_from((sample + 128) >> 8).unwrap_or_default()
    })
}

fn sample(input: &RgbaImage, x: Tap, y: Tap) -> Rgba<u8> {
    let row = |v| {
        mix(
            *input.get_pixel(x.first, v),
            *input.get_pixel(x.first + 1, v),
            x.weight,
        )
    };
    mix(row(y.first), row(y.first + 1), y.weight)
}

/// Split only into complete scanlines. Each caller owns its output until joined.
fn band(input: &RgbaImage, cols: &[Tap], bytes: &mut [u8], top: usize) {
    for (i, row) in bytes.as_chunks_mut::<5760>().0.iter_mut().enumerate() {
        let v = Tap::at(
            u32::try_from(i + top).unwrap_or_default(),
            input.height(),
            810,
        );
        for (pixel, &u) in row.as_chunks_mut::<4>().0.iter_mut().zip(cols) {
            pixel.copy_from_slice(&sample(input, u, v).0);
        }
    }
}

/// Keep type and portrait panels at native size while reducing the wider survey.
pub(super) fn board(input: &RgbaImage, output: &mut RgbaImage) -> Result<()> {
    let (width, height) = input.dimensions();
    if width == 1440 && height == 810 {
        let native = output
            .as_mut()
            .get_mut(..input.len())
            .ok_or("small game panel")?;
        native.copy_from_slice(input.as_raw());
        return Ok(());
    }
    if !(1441..=2592).contains(&width) || !(811..=1458).contains(&height) {
        return Err("invalid survey dimensions".into());
    }
    let cols = (0..1440)
        .map(|u| Tap::at(u, width, 1440))
        .collect::<Vec<_>>();
    let canvas = output
        .as_mut()
        .get_mut(..1440 * 810 * 4)
        .ok_or("small game panel")?;
    std::thread::scope(|scope| -> Result<()> {
        let (first, remaining) = canvas.split_at_mut(1440 * 270 * 4);
        let (middle, last) = remaining.split_at_mut(1440 * 270 * 4);
        let top =
            std::thread::Builder::new().spawn_scoped(scope, || band(input, &cols, first, 0))?;
        let bottom =
            std::thread::Builder::new().spawn_scoped(scope, || band(input, &cols, last, 540))?;
        band(input, &cols, middle, 270);
        top.join().map_err(|_| "top scanlines failed")?;
        bottom.join().map_err(|_| "bottom scanlines failed")?;
        Ok(())
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    //! Colour channels, crop ends and every intermediate camera scale.
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case(0,[255,0,53,254])]
    #[case(128,[128,128,77,255])]
    #[case(256,[0,255,101,255])]
    fn independent_bytes(#[case] weight: u32, #[case] expected: [u8; 4]) {
        let start = Rgba([255, 0, 53, 254]);
        let end = Rgba([0, 255, 101, 255]);
        assert_eq!(mix(start, end, weight).0, expected, "no channel carry");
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
