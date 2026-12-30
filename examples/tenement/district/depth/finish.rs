//! Reflect selected architecture on the supporting plane during the static bake.

use image::{GrayImage, Luma, Pixel, Rgba, RgbaImage};

use super::{Depth, Piece, Surface, offset};

/// Four pixels divide every tile and floor displacement exactly.
const STEP: u32 = 4;
const REACH: i64 = 152;

/// A single cut plane. The material mask is discarded before the next floor.
pub(super) struct Finish(GrayImage);

impl Finish {
    /// Cover a camera, e.g. 360 by 203 coating samples at native resolution.
    pub(super) fn new(w: u32, h: u32) -> Self {
        Self(GrayImage::new(w.div_ceil(STEP), h.div_ceil(STEP)))
    }

    /// Mark each visible material on the cut, e.g. polished stone under a statue.
    pub(super) fn coat(&mut self, pieces: &[Piece<'_>]) {
        self.0.fill(0);
        for piece in pieces {
            let gloss = match piece.name {
                "g.harbour" => 168,
                "g.ice" | "g.oil" => 124,
                "g.asphalt" | "g.faience" | "g.veined" => 106,
                "g.granite" | "g.checker" | "g.terrazzo" => 76,
                "g.slab" | "g.maple" | "g.limestone" | "g.pier" => 48,
                _ => continue,
            };
            self.diamond(piece.cell.centre(), gloss);
        }
    }

    /// Use sample centres so that the edges of neighbouring diamonds meet.
    fn diamond(&mut self, (x, y): (i64, i64), gloss: u8) {
        let (u, v) = (x.div_euclid(i64::from(STEP)), y.div_euclid(i64::from(STEP)));
        for j in -7_i64..7 {
            let span = 14 - (j * 2 + 1).abs();
            self.coat_row((u, v + j), span, gloss);
        }
    }

    /// Clip a horizontal band of the projected material to the viewport.
    fn coat_row(&mut self, (x, y): (i64, i64), span: i64, gloss: u8) {
        let Ok(row) = u32::try_from(y) else { return };
        let left = u32::try_from(x - span).unwrap_or_default();
        let right = u32::try_from(x + span)
            .unwrap_or_default()
            .min(self.0.width());
        if row < self.0.height() {
            for col in left..right {
                self.0.put_pixel(col, row, Luma([gloss]));
            }
        }
    }

    /// Reflect a seated prop or elevation only, e.g. omit a hanging bell.
    pub(super) fn reflect(
        &self,
        piece: Piece<'_>,
        art: &RgbaImage,
        (base, depth): (&mut RgbaImage, &Depth),
    ) {
        let (dx, dy) = offset(piece.name, art);
        let bottom = dy + i64::from(art.height());
        let (x, y) = piece.cell.centre();
        let contact = match piece.surface {
            Surface::Prop if bottom >= 0 => (bottom * 2).div_euclid(3),
            Surface::Wall => -28,
            _ => return,
        };
        let mut strip = Strip {
            base,
            depth,
            art,
            finish: self,
            plane: piece.cell.distance() - 2 * y - 36,
        };
        for u in 0..art.width() {
            let Ok(col) = u32::try_from(x + dx + i64::from(u)) else {
                continue;
            };
            if col >= strip.base.width() {
                break;
            }
            let along = if piece.name.starts_with('-') {
                art.width() - 1 - u
            } else {
                u
            };
            let slope = if piece.surface == Surface::Wall {
                i64::from(along).div_euclid(2)
            } else {
                0
            };
            strip.column((col, u), y + contact + slope, y + dy);
        }
    }
}

struct Strip<'a> {
    base: &'a mut RgbaImage,
    depth: &'a Depth,
    art: &'a RgbaImage,
    finish: &'a Finish,
    plane: i64,
}

impl Strip<'_> {
    /// Sample folded screen rows only where the depth buffer still holds this floor.
    fn column(&mut self, (x, u): (u32, u32), line: i64, top: i64) {
        let lo = 1.max(-line);
        let hi = REACH
            .min(i64::from(self.base.height()) - line)
            .min(line - top);
        for d in lo..hi {
            let row = line + d;
            let Ok(y) = u32::try_from(row) else { continue };
            let Luma([depth]) = *self.depth.get_pixel(x, y);
            if depth != self.plane + 2 * row {
                continue;
            }
            let Luma([gloss]) = *self
                .finish
                .0
                .get_pixel(x.div_euclid(STEP), y.div_euclid(STEP));
            if gloss == 0 {
                continue;
            }
            if let Some(ink) = self.sample((u, line - top - d), d, i64::from(gloss)) {
                self.base.get_pixel_mut(x, y).blend(&ink);
            }
        }
    }

    /// Break the image into horizontal streaks relative to the source, stable on pan.
    fn sample(&self, (u, v): (u32, i64), d: i64, gloss: i64) -> Option<Rgba<u8>> {
        let ripple = (d * 179 + d * d * 23 + i64::from(u.div_euclid(16)) * 5).rem_euclid(17) - 8;
        let jitter = (ripple * d * gloss).div_euclid(REACH * 96);
        let col = u32::try_from(i64::from(u) + jitter).ok()?;
        let row = u32::try_from(v + jitter.div_euclid(2)).ok()?;
        let &Rgba([red, green, blue, opacity]) = self.art.get_pixel_checked(col, row)?;
        let strength = (gloss * (REACH - d) * (21 + ripple)).div_euclid(REACH * 29);
        let alpha = u8::try_from((strength * i64::from(opacity)).div_euclid(255)).ok()?;
        Some(Rgba([red, green, blue, alpha]))
    }
}
