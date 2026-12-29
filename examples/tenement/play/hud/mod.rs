//! Print-style operation masthead, on-map markers and contextual command ribbon.

#[cfg(test)]
mod cast_tests;
mod compass;
mod floors;
mod ground;
mod guidance;
#[cfg(test)]
mod guidance_tests;
mod locals;
mod markers;
mod overhead;
#[cfg(test)]
mod pointer_tests;
mod scale;
pub(super) mod signals;
use ab_glyph::{Font, FontRef, ScaleFont, point};
use image::{Pixel, Rgba, RgbaImage, imageops};
use num_traits::ToPrimitive;

use super::{
    Game,
    audio::{Audio, Status as SoundStatus},
    battle::{Aim, NAMES, Order, Status},
    district::EXIT,
    motion::Frame,
};

pub(super) type Ink = [u8; 4];
/// Canvas rows shared by the lens, picking and camera drag. Row 748 is the gold rule.
pub(super) const MAP_ROWS: std::ops::Range<i32> = 76..748;
pub(super) const PAPER: Ink = [255, 249, 231, 255];
pub(super) const GOLD: Ink = [255, 202, 9, 255];
pub(super) const RED: Ink = [255, 85, 57, 255];
pub(super) const DARK: Ink = [11, 16, 25, 255];
pub(super) const GREEN: Ink = [101, 255, 219, 255];

pub(super) struct Fonts {
    title: FontRef<'static>,
    mono: FontRef<'static>,
}

pub(super) struct Hud {
    fonts: Fonts,
    faces: RgbaImage,
}

/// Blend one pixel, e.g. the fine edge of a letter.
pub(super) fn dot(im: &mut RgbaImage, x: i32, y: i32, c: Ink) {
    if let (Ok(a), Ok(b)) = (u32::try_from(x), u32::try_from(y))
        && let Some(p) = im.get_pixel_mut_checked(a, b)
    {
        p.blend(&Rgba(c));
    }
}

/// Fill a clipped rectangle, e.g. a title stripe.
pub(super) fn bar(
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

/// Outline a projected tile, e.g. radius 56 covers a 112 by 56 playing diamond.
pub(super) fn diamond(im: &mut RgbaImage, (x, y): (i32, i32), r: i32, c: Ink) {
    for dx in -r..=r {
        let dy = (r - dx.abs()).div_euclid(2);
        dot(im, x + dx, y + dy, c);
        dot(im, x + dx, y - dy, c);
    }
}

impl Fonts {
    /// Keep speech clear of action costs, e.g. on the results screen.
    pub(super) fn subtitle(&self, im: &mut RgbaImage, line: &str) {
        bar(im, (181, 926), (1259, 54), [22, 33, 46, 255]);
        self.text(im, ((208, 939), 24, GREEN), "RADIO");
        self.text(im, ((306, 935), 30, PAPER), line);
    }

    /// Load the film fonts, e.g. for the title before the first deployment.
    pub fn new() -> crate::Result<Self> {
        let title = FontRef::try_from_slice(include_bytes!(
            "../../../../tools/preview/media/Oswald_700Bold.ttf"
        ))?;
        let mono = FontRef::try_from_slice(include_bytes!(
            "../../../../tools/preview/media/DMMono_400Regular.ttf"
        ))?;
        Ok(Self { title, mono })
    }

    /// Measure the actual pen advances before fitting a long mission title.
    pub(super) fn width(&self, size: i16, text: &str) -> i32 {
        let face = if size >= 32 { &self.title } else { &self.mono }.as_scaled(f32::from(size));
        text.chars()
            .map(|c| {
                face.h_advance(face.glyph_id(c))
                    .round()
                    .to_i32()
                    .unwrap_or_default()
            })
            .sum()
    }

    /// Set small type in mono and slant the large display face.
    pub(super) fn text(
        &self,
        im: &mut RgbaImage,
        ((x, y), size, colour): ((i32, i32), i16, Ink),
        text: &str,
    ) {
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
}

impl Hud {
    /// Decode the film portraits, e.g. when entering a district.
    pub fn new() -> crate::Result<Self> {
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
        Ok(Self {
            fonts: Fonts::new()?,
            faces,
        })
    }

    fn header(&self, im: &mut RgbaImage, g: &Game, frame: &Frame) {
        let b = &g.battle;
        let pan = g.pan;
        let m = &b.map;
        bar(im, (0, 0), (1440, MAP_ROWS.start), DARK);
        for y in 0..MAP_ROWS.start {
            bar(im, (0, y), (115 - y.div_euclid(4), 1), GOLD);
        }
        self.fonts
            .text(im, ((18, 4), 62, DARK), &format!("{:02}", m.id));
        self.fonts.text(im, ((126, 2), 54, PAPER), m.name);
        self.fonts
            .text(im, ((560, 8), 23, GOLD), &m.area.to_uppercase());
        if g.has_floor_buttons() {
            self.floors(im, g);
        } else {
            let line = if b.patrol == super::battle::Patrol::Live {
                format!("SEED {}   /   PAN {pan}+{}", m.seed, m.extra - pan)
            } else {
                format!(
                    "F{} / 3   TRIAL   ENEMY POWER {}",
                    g.level + 1,
                    b.patrol.power()
                )
            };
            self.fonts.text(im, ((560, 39), 19, PAPER), &line);
        }
        let phase = if b.defender.is_some() || frame.sight.turn != b.turn {
            "ENEMY PHASE"
        } else if b.status == Status::Live || g.playback.playing() {
            "PLAYER PHASE"
        } else {
            "DEBRIEF"
        };
        self.fonts.text(im, ((939, 7), 22, GREEN), phase);
        self.fonts.text(
            im,
            ((939, 36), 24, PAPER),
            &format!("ROUND {:02} / 10", frame.sight.turn.min(10)),
        );
        self.fonts.text(im, ((1172, 4), 55, GOLD), "GHOST NYAN");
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
        bar(im, (0, MAP_ROWS.end), (1440, 5), GOLD);
        self.fonts.text(im, ((200, 755), 52, GOLD), name);
        self.fonts.text(
            im,
            ((201, 819), 23, PAPER),
            &format!("HP {:02}   AP {:03}", actor.hp, actor.ap),
        );
        self.fonts.text(
            im,
            ((201, 851), 21, PAPER),
            &format!("HEAT {:02}  MAG {}", actor.heat, actor.rounds),
        );
        self.fonts.text(
            im,
            ((201, 882), 21, GREEN),
            &format!("RESERVE {:02}", actor.reserve),
        );
        if let Some(menu) = g.menu() {
            self.compass(im, g, (menu, actor));
        } else {
            self.orders(im, g, (frame, hint));
            self.tips(im, &guidance::Guide::new(g, &frame.sight));
        }
        self.ribbon(im, g);
        Ok(())
    }
    fn orders(&self, im: &mut RgbaImage, g: &Game, (frame, hint): (&Frame, &str)) {
        let b = &g.battle;
        let order = guidance::Guide::new(g, &frame.sight).goal();
        self.fonts.text(im, ((448, 760), 34, GOLD), &order);
        self.fonts.text(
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
        self.fonts.text(
            im,
            ((451, 845), 22, GREEN),
            &format!("[A] {mode}    [P] {power}   +{} HEAT", b.output.power().1),
        );
        self.fonts.text(im, ((452, 889), 21, PAPER), hint);
    }
    fn ribbon(&self, im: &mut RgbaImage, g: &Game) {
        bar(im, (181, 926), (1259, 54), [31, 39, 51, 255]);
        let sound = match g.audio.as_ref().map(Audio::status) {
            Some(SoundStatus::Starting) => "...",
            Some(SoundStatus::On) => "ON",
            Some(SoundStatus::Off) | None => "OFF",
        };
        if let Some(line) = g.subtitle() {
            self.fonts.subtitle(im, line);
            return;
        }
        if let Some(menu) = g.menu() {
            let help = if menu.has_actions() {
                "CLICK AN ACTION OR TURN    LEFT / RIGHT TO ROTATE    ENTER CONFIRM    ESC CANCEL"
            } else {
                "TURN    LEFT / RIGHT TO PREVIEW    ENTER TO COMMIT    ESC TO CANCEL"
            };
            self.fonts.text(im, ((205, 939), 22, PAPER), help);
            return;
        }
        if g.radio.is_some() {
            self.fonts.text(
                im,
                ((205, 939), 22, PAPER),
                &format!(
                    concat!(
                        "CLICK PREVIEW   ENTER GO/SKIP   T ORDERS   WHEEL WEAPON   RMB AIM   ",
                        "DRAG MIDDLE   SPACE END   M {}   ESC PAUSE"
                    ),
                    sound
                ),
            );
            return;
        }
        self.fonts.text(
            im,
            ((203, 939), 21, PAPER),
            &format!(
                "LEFT/RIGHT MISSION   N SEED   Q/E PAN   R RETRY   M SOUND {sound}   F MOTION {}",
                if g.feedback.reduced { "LOW" } else { "FULL" }
            ),
        );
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
        if g.radio.is_none() && g.battle.status != Status::Live && !g.playback.playing() {
            bar(&mut im, (0, 302), (1440, 170), GOLD);
            self.fonts.text(
                &mut im,
                ((320, 304), 98, DARK),
                &g.battle.notice.describe(&g.battle).to_uppercase(),
            );
            self.fonts.text(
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
