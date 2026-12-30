//! Print-style operation masthead, on-map markers and contextual command ribbon.

pub(super) mod signals;
use ab_glyph::{Font, FontRef, ScaleFont, point};
use image::{Pixel, Rgba, RgbaImage, imageops};
use num_traits::ToPrimitive;

use super::{
    Game,
    battle::{Aim, Battle, NAMES, Order, Side, Status, Unit},
    district::{EXIT, SWITCH},
};

type Ink = [u8; 4];
const PAPER: Ink = [255, 249, 231, 255];
const GOLD: Ink = [255, 202, 9, 255];
const RED: Ink = [255, 85, 57, 255];
const DARK: Ink = [11, 16, 25, 255];
const GREEN: Ink = [101, 255, 219, 255];

/// Distinguish the active operative, allies and disabled defenders.
const fn health_colour(i: usize, selected: usize, unit: Unit, offline: bool) -> Ink {
    let disabled_loader = i == 6 && offline;
    if i == selected {
        GOLD
    } else if matches!(Battle::side(i), Side::Crew) {
        GREEN
    } else if unit.gun == 0 || disabled_loader {
        PAPER
    } else {
        RED
    }
}

/// Describe the active cut plane or the compact seed in the masthead.
fn camera_label(g: &Game) -> String {
    if g.battle.map.expanded {
        format!("F{} / 3   QWED PAN  PG UP/DN  HOME", g.level + 1)
    } else {
        format!(
            "SEED {}   /   PAN {}+{}",
            g.battle.map.seed,
            g.pan,
            g.battle.map.extra - g.pan
        )
    }
}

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
        let faces = unit
            .resize_exact(540, 360, imageops::FilterType::Lanczos3)
            .to_rgba8();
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
                let [red, green, blue, _] = colour;
                dot(
                    im,
                    left + u.to_i32().unwrap_or_default() + shift,
                    row,
                    [
                        red,
                        green,
                        blue,
                        alpha.mul_add(255., 0.).to_u8().unwrap_or_default(),
                    ],
                );
            });
            pen += advance;
        }
    }

    fn header(&self, im: &mut RgbaImage, g: &Game) {
        let b = &g.battle;
        let m = &b.map;
        bar(im, (0, 0), (1440, 76), DARK);
        for y in 0..76 {
            bar(im, (0, y), (115 - y.div_euclid(4), 1), GOLD);
        }
        self.text(im, ((18, 4), 62, DARK), &format!("{:02}", m.id));
        self.text(im, ((126, 2), 54, PAPER), m.name);
        self.text(im, ((560, 8), 23, GOLD), &m.area.to_uppercase());
        self.text(im, ((560, 39), 19, PAPER), &camera_label(g));
        let phase = if b.defender.is_some() {
            "ENEMY PHASE"
        } else if b.status == Status::Live {
            "PLAYER PHASE"
        } else {
            "DEBRIEF"
        };
        self.text(im, ((939, 7), 22, GREEN), phase);
        self.text(
            im,
            ((939, 36), 24, PAPER),
            &format!("ROUND {:02} / 10", b.turn.min(10)),
        );
        self.text(im, ((1172, 4), 55, GOLD), "GHOST NYAN");
    }

    fn marker(&self, im: &mut RgbaImage, p: (i32, i32), (name, c): (&str, Ink)) {
        let (x, y) = p;
        if !(36..1400).contains(&x) || !(92..735).contains(&y) {
            return;
        }
        for radius in 44..48 {
            diamond(im, p, radius, c);
        }
        let width = 16 + 10 * name.len().to_i32().unwrap_or_default();
        let left = x - width.div_euclid(2);
        bar(im, (left, y + 16), (width, 24), DARK);
        self.text(im, ((left + 8, y + 16), 19, c), name);
    }

    fn board(&self, im: &mut RgbaImage, g: &Game) {
        let b = &g.battle;
        for &p in b.map.board.floor.iter().filter(|p| g.visible(**p)) {
            diamond(im, g.screen(p), 55, [172, 206, 232, 46]);
        }
        for (&p, link) in &b.map.board.links {
            let tag = match link.kind {
                super::board::LinkKind::Stairs => "STAIR",
                super::board::LinkKind::Ladder => "LADDER",
            };
            self.marker(im, g.screen(p), (tag, PAPER));
        }
        if !b.offline {
            self.marker(im, g.screen(SWITCH), ("POWER", GREEN));
        }
        if !b.observed().any(|(_, u)| u.cargo) {
            self.marker(im, g.screen(b.map.cache), ("TAKE", GOLD));
        }
        for p in &b.rescues {
            self.marker(im, g.screen(*p), ("SAVE", GOLD));
        }
        self.marker(im, g.screen(EXIT), ("EXIT", GREEN));
        self.health(im, g);
    }
    fn health(&self, im: &mut RgbaImage, g: &Game) {
        let b = &g.battle;
        for (i, u) in b.observed() {
            let (mut x, mut y) = g.screen(u.pos);
            if let Some((dx, dy, _)) = g.moving.filter(|_| i == b.selected) {
                x += dx;
                y += dy;
            }
            let colour = health_colour(i, b.selected, u, b.offline);
            bar(im, (x - 24, y - 110), (48, 8), DARK);
            bar(
                im,
                (x - 22, y - 108),
                ((44 * u.hp).div_euclid(90), 4),
                colour,
            );
            if i == b.selected {
                signals::selected(im, (x, y));
            }
        }
        if let Some(p) = b.smoke {
            self.marker(im, g.screen(p), ("SMOKE", PAPER));
        }
    }

    fn preview(im: &mut RgbaImage, g: &Game) -> String {
        let b = &g.battle;
        let Some(p) = g.confirm.or(g.hover) else {
            return b.notice.text();
        };
        let xy = g.screen(p);
        signals::focus(im, g, xy);
        let prefix = if g.confirm.is_some() {
            "ENTER"
        } else {
            "CLICK"
        };
        match b.preview(p) {
            Order::Select(i) => format!("Select {}", NAMES.get(i).unwrap_or(&"")),
            Order::Denied(reason) => reason.text().into(),
            Order::Walk(route) => {
                signals::route(im, g, &route);
                let ap = b.unit(b.selected).map_or(0, |u| u.ap - route.ap);
                format!("{prefix}   MOVE   -{} AP    /   {ap} LEFT", route.ap)
            }
            Order::Shoot {
                target,
                cost,
                chance,
            } => {
                let name = NAMES.get(target).unwrap_or(&"");
                signals::aim(im, g, xy);
                let hp = b.unit(target).map_or(0, |mut u| *b.aim.pool(&mut u));
                let hit = b.forecast(target);
                format!("{prefix}  {name} {hp} HP  /  {chance}%  {hit} DMG  -{cost} AP")
            }
        }
    }

    fn footer(&self, im: &mut RgbaImage, g: &Game, hint: &str) -> crate::Result<()> {
        let b = &g.battle;
        let actor = b.unit(b.selected).ok_or("no operative")?;
        let name = NAMES.get(b.selected).ok_or("unknown unit")?;
        bar(im, (0, 749), (1440, 231), DARK);
        let column = match b.selected {
            1 => 360,
            2 => 180,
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
        self.orders(im, b, hint);
        self.controls(im, g)
    }
    fn orders(&self, im: &mut RgbaImage, b: &Battle, hint: &str) {
        let order = if b.status != Status::Live {
            "OPERATION OVER".into()
        } else if let Some((i, carrier)) = b.observed().find(|(_, u)| u.cargo) {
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
                b.rescues.len(),
                if b.offline { "OFF" } else { "ON" }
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

    /// Layer HUD over the live district at native resolution.
    pub fn draw(&self, g: &Game, frame: &RgbaImage) -> crate::Result<RgbaImage> {
        let mut im = RgbaImage::new(super::CANVAS.0, super::CANVAS.1);
        imageops::replace(&mut im, frame, 0, 0);
        self.board(&mut im, g);
        signals::impact(&mut im, g);
        let hint = Self::preview(&mut im, g);
        self.header(&mut im, g);
        self.footer(&mut im, g, &hint)?;
        if g.battle.status != Status::Live {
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
