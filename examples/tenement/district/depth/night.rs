//! Bake pools of light on each cut plane without changing tactical illumination.

use image::{ImageBuffer, Rgb, Rgba};

use super::{Piece, Surface, finish::Finish};

/// Stride divides both axes of the projection, so a pan cannot change a sample.
const SUBDIVISION: u32 = 4;

pub(in crate::district) struct Light {
    pub(super) finish: Finish,
    field: ImageBuffer<Rgb<u16>, Vec<u16>>,
}

impl Light {
    /// Start one exposure, e.g. use the actual atlas size for an entire floor.
    pub(in crate::district) fn new((w, h): (u32, u32)) -> Self {
        Self {
            finish: Finish::new(w, h),
            field: ImageBuffer::new(w.div_ceil(SUBDIVISION), h.div_ceil(SUBDIVISION)),
        }
    }

    /// Collect nearby reflections before painting, so a lamp can illuminate its wall.
    pub(in crate::district) fn expose(&mut self, pieces: &[Piece<'_>]) {
        self.field.fill(0);
        self.finish.coat(pieces);
        for piece in pieces {
            let (rgb, span) = match piece.name {
                "d.neon" => ([166, 65, 199], 68),
                "d.cinder" => ([224, 96, 25], 56),
                "d.warm" => ([177, 118, 49], 52),
                "d.ice" => ([85, 151, 193], 58),
                "d.footlights" => ([112, 48, 22], 70),
                "d.pad" | "d.wash" | "d.mosaic" => ([58, 88, 111], 125),
                _ => continue,
            };
            self.source(piece.centre(), rgb, span);
        }
    }

    /// Project the main lobe and softer spill around the foot of the fitting.
    fn source(&mut self, (x, y): (i64, i64), rgb: [u16; 3], span: i64) {
        let u = x.div_euclid(i64::from(SUBDIVISION));
        let v = y.div_euclid(i64::from(SUBDIVISION)) - 13;
        let bounds = |start: i64, limit| {
            let lo = u32::try_from(start - span).unwrap_or_default();
            let hi = u32::try_from(start + span).unwrap_or_default().min(limit);
            lo..hi
        };
        for row in bounds(v, self.field.height()) {
            let ry = (i64::from(row) - v).pow(2);
            for col in bounds(u, self.field.width()) {
                let distance = (i64::from(col) - u).pow(2) + ry;
                let energy = (span * span - distance).max(0).pow(2);
                let target = self.field.get_pixel_mut(col, row);
                Self::accumulate(target, rgb, energy, span);
            }
        }
    }

    /// Sum the light contributions before capping the combined exposure.
    fn accumulate(target: &mut Rgb<u16>, rgb: [u16; 3], energy: i64, span: i64) {
        for (channel, tint) in target.0.iter_mut().zip(rgb) {
            let gain = (i64::from(tint) * energy).div_euclid(span.pow(4));
            *channel = channel.saturating_add(u16::try_from(gain).unwrap_or_default());
        }
    }

    /// Preserve bright metal, warm windows and luminous fixtures in deep shade.
    pub(in crate::district) fn shade(
        &self,
        pixel: Rgba<u8>,
        at: (u32, u32),
        face: Surface,
    ) -> Rgba<u8> {
        let (col, row) = at;
        let light = self
            .field
            .get_pixel(col.div_euclid(SUBDIVISION), row.div_euclid(SUBDIVISION));
        let [red, green, blue] = light.0;
        let [r, g, b, a] = pixel.0;
        let ambient = match face {
            Surface::Decal | Surface::Glow => return pixel,
            Surface::Floor => 93,
            Surface::Wall => 133,
            _ => 156,
        };
        let peak = u32::from(r.max(g).max(b));
        let shine = peak.saturating_sub(132).min(98);
        let tone = |value: u8, lamp: u16, sky: u32| {
            let exposure = ambient + sky + u32::from(lamp).min(205) + shine;
            u8::try_from((u32::from(value) * exposure).div_euclid(256)).unwrap_or(255)
        };
        Rgba([tone(r, red, 0), tone(g, green, 16), tone(b, blue, 40), a])
    }
}
