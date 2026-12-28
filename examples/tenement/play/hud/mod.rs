//! Print-style operation masthead, on-map markers and contextual command ribbon.

mod ground;
mod overhead;
mod scale;
pub(super) mod signals;
use ab_glyph::{Font, FontRef, ScaleFont, point};
use image::{Pixel, Rgba, RgbaImage, imageops};
use num_traits::ToPrimitive;

use super::{
    Game,
    battle::{Aim, NAMES, Order, Status},
    district::EXIT,
    motion::Frame,
};

type Ink = [u8; 4];
const PAPER: Ink = [255, 249, 231, 255];
const GOLD: Ink = [255, 202, 9, 255];
const RED: Ink = [255, 85, 57, 255];
const DARK: Ink = [11, 16, 25, 255];
const GREEN: Ink = [101, 255, 219, 255];

pub(super) struct Hud {
    title: FontRef<'static>,
    mono: FontRef<'static>,
    faces: RgbaImage,
}

fn dot(im: &mut RgbaImage, x: i32, y: i32, c: Ink) {
    if let (Ok(a), Ok(b)) = (u32::try_from(x), u32::try_from(y))
        && let Some(p) = im.get_pixel_mut_checked(a, b)
    {
        p.blend(&Rgba(c));
    }
}

fn bar(im: &mut RgbaImage, (x, y): (i32, i32), (width, height): (i32, i32), colour: Ink) {
    for j in y..y + height {
        for i in x..x + width {
            dot(im, i, j, colour);
        }
    }
}

fn diamond(im: &mut RgbaImage, (x, y): (i32, i32), r: i32, c: Ink) {
    for dx in -r..=r {
        let dy = (r - dx.abs()).div_euclid(2);
        dot(im, x + dx, y + dy, c);
        dot(im, x + dx, y - dy, c);
    }
}

impl Hud {
    /// Decode the same type and portraits used in the film.
    pub fn new() -> crate::Result<Self> {
        let title = FontRef::try_from_slice(include_bytes!(
            "../../../../tools/preview/media/Oswald_700Bold.ttf"
        ))?;
        let mono = FontRef::try_from_slice(include_bytes!(
            "../../../../tools/preview/media/DMMono_400Regular.ttf"
        ))?;
        let unit =
            image::load_from_memory(include_bytes!("../../../../tools/preview/media/unit.png"))?;
        let indigo =
            image::load_from_memory(include_bytes!("../../../../tools/preview/media/indigo.png"))?;
        let mut faces = RgbaImage::new(720, 360);
        let fit = |portrait: image::DynamicImage, width, height| {
            portrait
                .resize_exact(width, height, imageops::FilterType::Lanczos3)
                .to_rgba8()
        };
        imageops::replace(&mut faces, &fit(unit, 540, 360), 0, 0);
        imageops::replace(&mut faces, &fit(indigo, 180, 270), 540, 26);
        Ok(Self { title, mono, faces })
    }

    /// Set small type in mono and slant the large display face.
    fn text(&self, im: &mut RgbaImage, ((x, y), size, colour): ((i32, i32), i16, Ink), text: &str) {
        let bold = size >= 32;
        let face = if bold { &self.title } else { &self.mono }.as_scaled(f32::from(size));
        let mut pen = 0;
        for ch in text.chars() {
            let mut glyph = face.scaled_glyph(ch);
            glyph.position = point(0., face.ascent());
            let advance = face
                .h_advance(glyph.id)
                .round()
                .to_i32()
                .unwrap_or_default();
            let Some(shape) = face.outline_glyph(glyph) else {
                pen += advance;
                continue;
            };
            let bounds = shape.px_bounds();
            let left = x + pen + bounds.min.x.to_i32().unwrap_or_default();
            let top = y + bounds.min.y.to_i32().unwrap_or_default();
            shape.draw(|u, v, alpha| {
                let row = top + v.to_i32().unwrap_or_default();
                let shift = i32::from(bold) * (y + i32::from(size) - row).div_euclid(6);
                let [red, green, blue, strength] = colour;
                dot(
                    im,
                    left + u.to_i32().unwrap_or_default() + shift,
                    row,
                    [
                        red,
                        green,
                        blue,
                        alpha
                            .mul_add(f32::from(strength), 0.)
                            .to_u8()
                            .unwrap_or_default(),
                    ],
                );
            });
            pen += advance;
        }
    }

    fn header(&self, im: &mut RgbaImage, g: &Game, frame: &Frame) {
        let b = &g.battle;
        let pan = g.pan;
        let m = &b.map;
        bar(im, (0, 0), (1440, 76), DARK);
        for y in 0..76 {
            bar(im, (0, y), (115 - y.div_euclid(4), 1), GOLD);
        }
        self.text(im, ((18, 4), 62, DARK), &format!("{:02}", m.id));
        self.text(im, ((126, 2), 54, PAPER), m.name);
        self.text(im, ((560, 8), 23, GOLD), &m.area.to_uppercase());
        self.text(
            im,
            ((560, 39), 19, PAPER),
            &if b.patrol != super::battle::Patrol::Live {
                format!(
                    "F{} / 3   TRIAL   ENEMY POWER {}",
                    g.level + 1,
                    b.patrol.power()
                )
            } else if m.expanded {
                format!("F{} / 3   QWED  PG UP/DN  Z ZOOM", g.level + 1)
            } else {
                format!("SEED {}   /   PAN {pan}+{}", m.seed, m.extra - pan)
            },
        );
        let phase = if b.defender.is_some() || frame.sight.turn != b.turn {
            "ENEMY PHASE"
        } else if b.status == Status::Live || g.playback.playing() {
            "PLAYER PHASE"
        } else {
            "DEBRIEF"
        };
        self.text(im, ((939, 7), 22, GREEN), phase);
        self.text(
            im,
            ((939, 36), 24, PAPER),
            &format!("ROUND {:02} / 10", frame.sight.turn.min(10)),
        );
        self.text(im, ((1172, 4), 55, GOLD), "GHOST NYAN");
    }

    fn footer(
        &self,
        im: &mut RgbaImage,
        g: &Game,
        (frame, hint): (&Frame, &str),
    ) -> crate::Result<()> {
        let slot = frame.sight.selected;
        let actor = frame
            .sight
            .unit(slot)
            .or_else(|| g.battle.unit(slot))
            .ok_or("no operative")?;
        let name = NAMES.get(slot).ok_or("unknown unit")?;
        bar(im, (0, 749), (1440, 231), DARK);
        let column = match slot {
            1 => 360,
            2 => 180,
            3 => 540,
            _ => 0,
        };
        imageops::overlay(
            im,
            &*imageops::crop_imm(&self.faces, column, 26, 180, 228),
            0,
            752,
        );
        bar(im, (0, 748), (1440, 5), GOLD);
        self.text(im, ((200, 755), 52, GOLD), name);
        self.text(
            im,
            ((201, 819), 23, PAPER),
            &format!("HP {:02}   AP {:03}", actor.hp, actor.ap),
        );
        self.text(
            im,
            ((201, 851), 21, PAPER),
            &format!("HEAT {:02}  MAG {}", actor.heat, actor.rounds),
        );
        self.text(
            im,
            ((201, 882), 21, GREEN),
            &format!("RESERVE {:02}", actor.reserve),
        );
        self.orders(im, g, (frame, hint));
        self.controls(im, g)
    }
    fn orders(&self, im: &mut RgbaImage, g: &Game, (frame, hint): (&Frame, &str)) {
        let b = &g.battle;
        let order = if b.status != Status::Live && !g.playback.playing() {
            "OPERATION OVER".into()
        } else if let Some((i, carrier)) = frame.sight.cast().find(|(_, u)| u.cargo) {
            if carrier.pos == EXIT {
                "SAVE RESIDENTS".into()
            } else {
                format!("{} TO EXIT", NAMES.get(i).unwrap_or(&"CARRIER"))
            }
        } else {
            format!("TAKE {}", b.map.item.to_uppercase())
        };
        self.text(im, ((448, 760), 34, GOLD), &order);
        self.text(
            im,
            ((452, 807), 22, PAPER),
            &format!(
                "RESCUES LEFT {}   /   POWER {}",
                frame.sight.residents.iter().flatten().count(),
                if frame.sight.offline { "OFF" } else { "ON" }
            ),
        );
        let mode = match b.aim {
            Aim::Snap => "SNAP",
            Aim::Aimed => "AIMED",
            Aim::Rifle => "WEAPON",
            Aim::Drive => "DRIVE",
            Aim::Sensor => "SENSOR",
        };
        let power = b.output.label();
        self.text(
            im,
            ((451, 845), 22, GREEN),
            &format!("[A] {mode}    [P] {power}   +{} HEAT", b.output.power().1),
        );
        self.text(im, ((452, 889), 21, PAPER), hint);
    }
    fn controls(&self, im: &mut RgbaImage, g: &Game) -> crate::Result<()> {
        for (j, line) in [
            "1-4  SELECT      G  COVER 20",
            "V  VENT 25       H  HEAL 25",
            "L  RELOAD 12     S  SMOKE 20",
            "SPACE   END PHASE",
        ]
        .into_iter()
        .enumerate()
        {
            self.text(
                im,
                (
                    (1040, 769 + 36 * i32::try_from(j)?),
                    22,
                    if j == 3 { GOLD } else { PAPER },
                ),
                line,
            );
        }
        bar(im, (181, 926), (1259, 54), [31, 39, 51, 255]);
        let sound = if g.audio.as_ref().is_some_and(|a| !a.muted) {
            "ON"
        } else {
            "OFF"
        };
        self.text(
            im,
            ((203, 939), 21, PAPER),
            &format!(
                "LEFT/RIGHT MISSION   N SEED   Q/E PAN   R RETRY   M SOUND {sound}   F MOTION {}",
                if g.feedback.reduced { "LOW" } else { "FULL" }
            ),
        );
        Ok(())
    }

    /// Keep type at native resolution while reducing the survey scene and markers together.
    pub fn draw(&self, g: &Game, mut scene: RgbaImage, frame: &Frame) -> crate::Result<RgbaImage> {
        self.board(&mut scene, g, frame);
        g.paint_cast(&mut scene, frame)?;
        let hint = Self::overhead(&mut scene, g, frame);
        let mut im = RgbaImage::new(super::CANVAS.0, super::CANVAS.1);
        scale::board(&scene, &mut im)?;
        self.header(&mut im, g, frame);
        self.footer(&mut im, g, (frame, &hint))?;
        if g.battle.status != Status::Live && !g.playback.playing() {
            bar(&mut im, (0, 302), (1440, 170), GOLD);
            self.text(
                &mut im,
                ((320, 304), 98, DARK),
                &g.battle.notice.text().to_uppercase(),
            );
            self.text(
                &mut im,
                ((455, 430), 25, DARK),
                "R   REPLAY     /     RIGHT   NEXT OPERATION",
            );
        }
        Ok(im)
    }
}

#[cfg(test)]
mod tests;
