//! Put a close-up beside each playing piece and print the same mission index as deployment.

use image::GenericImageView;

use super::{
    ASH,
    Bounds,
    DARK,
    GOLD,
    GREEN,
    Ink,
    PAPER,
    Press,
    RED,
    Result,
    RgbaImage,
    SLATE,
    STRIP,
    Screen,
    bar,
    dot,
    imageops,
    menu,
    paper,
    strip,
};
use crate::play::{
    cast::{self, Id, Person, Side},
    hud::diamond,
};

/// Ground point shared by the field sprite, its footprint and the label clearance check.
const FIELD_CENTRE: (i32, i32) = (1201, 481);

/// Use colour and words together in the register.
const fn affiliation(side: Side) -> (&'static str, Ink) {
    match side {
        Side::Ally => ("ALLY", GREEN),
        Side::Enemy => ("HOSTILE", RED),
        Side::Neutral => ("NEUTRAL", PAPER),
    }
}

/// Centre a whole ground rectangle on the same point as its drawing.
fn tiles(im: &mut RgbaImage, (x, y): (i32, i32), [across, deep]: [u8; 2], ink: Ink) {
    for col in 0..across {
        for row in 0..deep {
            let u = 2 * i32::from(col) + 1 - i32::from(across);
            let v = 2 * i32::from(row) + 1 - i32::from(deep);
            let centre = (x + 28 * (u - v), y + 14 * (u + v));
            diamond(im, centre, 56, ink);
            diamond(im, centre, 55, ink);
        }
    }
}

/// Ken provides a fixed adult outline including the top of his cap.
fn human(im: &mut RgbaImage) -> Result<()> {
    let height = cast::roster()?.person(Id(54))?;
    let [x, y] = height.pivot;
    tiles(im, (970, 500), [1, 1], ASH);
    for (dx, dy, pixel) in height.figure()?.pixels() {
        if pixel.0.last().is_some_and(|a| *a > 116) {
            dot(
                im,
                970 - x + i32::try_from(dx)?,
                500 - y + i32::try_from(dy)?,
                ASH,
            );
        }
    }
    Ok(())
}

/// The gold card uses the angle of the campaign cover.
fn panel(im: &mut RgbaImage) {
    for y in 171..568 {
        let lead = 520 + (566_i32 - y).div_euclid(8);
        bar(im, (lead, y), (337, 1), GOLD);
        bar(im, (lead + 345, y), (4, 1), RED);
        if y.rem_euclid(8) == 0 {
            for x in (lead..lead + 337).step_by(8) {
                bar(im, (x, y), (3, 3), [211, 114, 14, 114]);
            }
        }
    }
}

/// Keep colour out of the full-size silhouette so the player can compare outlines.
fn actual(im: &mut RgbaImage, actor: &Person, group: &menu::Guide) -> Result<&'static str> {
    for step in 0_i32..=12 {
        let y = 500 - 24 * step;
        let width = if step.rem_euclid(4) == 0 { 425 } else { 13 };
        bar(im, (939, y), (width, 1), [88, 128, 151, 126]);
        bar(im, (1360, y), (6, 1), ASH);
    }
    human(im)?;
    tiles(im, FIELD_CENTRE, actor.span, GREEN);
    let (label, (tile, (x, y))) = if let Some(study) = &group.sample {
        study.draw()?
    } else {
        let (sprite, [u, v]) = actor.field_form(group.operation.unwrap_or_default())?;
        ("", (sprite, (u, v)))
    };
    let (cx, cy) = FIELD_CENTRE;
    imageops::overlay(im, &*tile, i64::from(cx - x), i64::from(cy - y));
    Ok(label)
}

impl Press {
    /// Render the selected record, e.g. Val's chair and name on the same printed page.
    pub(super) fn guide(
        &mut self,
        screen: &Screen,
        focus: usize,
        reduced: bool,
    ) -> Result<RgbaImage> {
        let group = screen.guide().ok_or("expected a field guide")?;
        let actor = group.entries.get(focus).ok_or("invalid cast row")?;
        let mut im = paper();
        let tag = group.operation.map_or_else(
            || "ALL OPERATIONS".to_owned(),
            |id| format!("OP. {id:02}   /   CAST"),
        );
        self.tag(&mut im, (59, 35), &tag);
        self.heading(&mut im, (Bounds(49, 73, 422, 97), PAPER), "FIELD GUIDE");
        self.roll(&mut im, (screen, group), focus)?;
        panel(&mut im);
        let mission = group.operation.unwrap_or_default();
        if actor.is_precast(mission) {
            let (core, _) = actor.field_form(mission)?;
            let close = imageops::resize(&*core, 280, 304, imageops::FilterType::Nearest);
            imageops::overlay(&mut im, &close, 574, 217);
        } else {
            let portrait = self.portraits.portrait(actor.id)?;
            imageops::overlay(&mut im, &*portrait, 521, 177);
        }
        let label = actual(&mut im, actor, group)?;
        self.byline(&mut im, actor, label);
        self.transport(&mut im, !label.is_empty(), reduced);
        self.caption(&mut im, actor, mission)?;
        Ok(im)
    }

    /// Keep the playback action next to the operation list.
    fn transport(&self, im: &mut RgbaImage, playing: bool, reduced: bool) {
        let Bounds(x, y, ..) = menu::SAMPLE;
        let (text, ink, bg) = match (reduced, playing) {
            (true, _) => ("SPACE   /   NEXT POSE", GOLD, STRIP),
            (false, false) => ("SPACE   /   WATCH", GOLD, STRIP),
            (false, true) => ("SPACE   /   STOP", DARK, GOLD),
        };
        strip(im, menu::SAMPLE, bg);
        self.fonts.text(im, ((x + 20, y + 14), 23, ink), text);
    }

    /// Print clickable rows and page controls in the same coordinate space as input.
    fn roll(
        &self,
        im: &mut RgbaImage,
        (screen, group): (&Screen, &menu::Guide),
        focus: usize,
    ) -> Result<()> {
        let start = menu::first(focus);
        let jobs = group.operation.map(cast::Deployment::at).transpose()?;
        for (row, actor) in group
            .entries
            .iter()
            .skip(start)
            .take(menu::ROWS)
            .enumerate()
        {
            let rect = screen.bounds(row);
            self.guide_row(
                im,
                (actor, group.operation),
                (
                    rect,
                    row + start == focus,
                    jobs.as_ref()
                        .and_then(|list| list.parts().get(row + start))
                        .map(|job| job.duty.label(actor.side)),
                ),
            )?;
        }
        let count = group.entries.len();
        if count > menu::ROWS {
            let [early, late] = screen.tabs();
            self.tab(
                im,
                (early, menu::adjacent(focus, false, count).is_some()),
                "<",
            );
            self.tab(
                im,
                (late, menu::adjacent(focus, true, count).is_some()),
                ">",
            );
            self.fonts.text(
                im,
                ((68, 841), 23, ASH),
                &format!(
                    "PAGE   {:02} / {:02}",
                    1 + start.div_euclid(menu::ROWS),
                    count.div_ceil(menu::ROWS)
                ),
            );
        }
        Ok(())
    }

    /// Paint one labelled figure in its shared navigation rectangle.
    fn guide_row(
        &self,
        im: &mut RgbaImage,
        (actor, mission): (&Person, Option<usize>),
        (rect, selected, role): (Bounds, bool, Option<&str>),
    ) -> Result<()> {
        let Bounds(x, y, w, _) = rect;
        let (side, accent) = affiliation(actor.side);
        let duty = role.unwrap_or(side);
        let (paper, ink, number) = if selected {
            (GOLD, DARK, DARK)
        } else {
            (STRIP, PAPER, accent)
        };
        strip(im, rect, paper);
        self.fonts.text(
            im,
            ((x + 24, y + 15), 20, number),
            &format!("{:02}    /    {duty}", actor.id.0),
        );
        self.heading(
            im,
            (Bounds(x + 19, y + 34, w - 93, 48), ink),
            &actor.name.to_uppercase(),
        );
        let (art, _) = actor.field_form(mission.unwrap_or_default())?;
        let extent = art.width().max(art.height()).max(1);
        let thumb = imageops::thumbnail(
            &*art,
            (61 * art.width()).div_euclid(extent),
            (61 * art.height()).div_euclid(extent),
        );
        imageops::overlay(
            im,
            &thumb,
            i64::from(x + w - 45) - i64::from(thumb.width()).div_euclid(2),
            i64::from(y + 46) - i64::from(thumb.height()).div_euclid(2),
        );
        Ok(())
    }

    /// Move the labels beside the name when the cab reaches into the byline.
    fn byline(&self, im: &mut RgbaImage, actor: &Person, label: &str) {
        let number = actor.id.0;
        let book = match number {
            1..=20 => "NIGHT PEOPLE",
            21..=40 => "HEAVY WEATHER",
            _ => "STILL HERE",
        };
        let [u, v] = actor.span;
        let size = format!("FIELD SIZE    {u} x {v}");
        let (title_width, at, pose_y) = if FIELD_CENTRE.1 - actor.pivot[1] < 200 {
            (501, (1360 - self.fonts.width(23, &size), 42), 79)
        } else {
            (866, (1000, 168), 169)
        };
        self.fonts.text(
            im,
            ((543, 38), 25, GOLD),
            &format!("{number:02}   /   {book}"),
        );
        self.heading(
            im,
            (Bounds(522, 63, title_width, 96), PAPER),
            &actor.name.to_uppercase(),
        );
        self.fonts.text(im, (at, 23, GREEN), &size);
        self.fonts.text(
            im,
            ((1360 - self.fonts.width(20, label), pose_y), 20, GOLD),
            label,
        );
        self.fonts.text(im, ((925, 540), 19, ASH), "PERSON");
    }

    /// Pair the description with an identifying line and every mission number.
    fn caption(&self, im: &mut RgbaImage, actor: &Person, mission: usize) -> Result<()> {
        let missions = cast::roster()?
            .appearances(actor.id)
            .map(|n| format!("{n:02}"))
            .collect::<Vec<_>>()
            .join("  ");
        bar(im, (527, 591), (854, 2), SLATE);
        self.fonts.text(im, ((537, 609), 24, GOLD), &actor.meta);
        let description = if actor.is_precast(mission) {
            "Finch is still in a portable steel case. Watch for the two amber lights."
        } else {
            &actor.look
        };
        self.paragraph(im, ((537, 650), 21, PAPER), description);
        self.paragraph(im, ((537, 793), 22, GREEN), &actor.line);
        self.fonts.text(
            im,
            ((537, 860), 21, ASH),
            &format!("OPERATIONS    {missions}"),
        );
        Ok(())
    }

    /// Wrap by glyph advance, keeping apostrophes and accented names in the original text.
    fn paragraph(&self, im: &mut RgbaImage, ((x, y), size, ink): ((i32, i32), i16, Ink), s: &str) {
        let mut line = String::new();
        let mut top = y;
        for word in s.split_whitespace() {
            if !line.is_empty() && self.fonts.width(size, &format!("{line} {word}")) > 842 {
                self.fonts.text(im, ((x, top), size, ink), &line);
                top += i32::from(size) + 6;
                line.clear();
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        self.fonts.text(im, ((x, top), size, ink), &line);
    }
}
