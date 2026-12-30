//! Six orders per sheet. Illustrations come from the corresponding playable maps.

use super::{
    ASH,
    Bounds,
    DARK,
    FilterType,
    GOLD,
    GREEN,
    Ink,
    PAPER,
    Press,
    Result,
    RgbaImage,
    SLATE,
    STAGES,
    STRIP,
    Screen,
    bar,
    imageops,
    menu,
    paper,
    strip,
};
use crate::{district::scenery::piece, play::district::venue, profile::Progress};

/// Derive the printed state from the same frontier that controls deployment.
const fn entry(progress: Progress, id: usize) -> (&'static str, Ink) {
    if !progress.available(id) {
        ("LOCKED", ASH)
    } else if id <= progress.cleared() {
        ("REPLAY", GREEN)
    } else {
        ("NEW", GOLD)
    }
}

impl Press {
    /// Page and return controls remain clickable even without keyboard focus.
    pub(super) fn tab(&self, im: &mut RgbaImage, (rect, active): (Bounds, bool), text: &str) {
        let Bounds(x, y, w, h) = rect;
        strip(im, rect, if active { SLATE } else { STRIP });
        let left = x + (w - self.fonts.width(40, text)).div_euclid(2) - 4;
        self.fonts.text(
            im,
            (
                (left, y + (h - 44).div_euclid(2)),
                40,
                if active { PAPER } else { ASH },
            ),
            text,
        );
    }

    /// Cache one cut-out per selection. Never construct a battle for a locked mission.
    fn exhibit(&mut self, im: &mut RgbaImage, focus: usize) -> Result<()> {
        if self
            .landmark
            .as_ref()
            .is_none_or(|(index, _)| *index != focus)
        {
            let key = super::briefs::mission(focus + 1)?.exhibit;
            let art = image::load_from_memory(piece(&format!("p.{key}"))?)?;
            let cut = art.resize(531, 438, FilterType::Nearest).into_rgba8();
            self.landmark = Some((focus, cut));
        }
        if let Some((_, art)) = &self.landmark {
            let x = 1096 - i64::from(art.width()).div_euclid(2);
            let y = 422 - i64::from(art.height()).div_euclid(2);
            imageops::overlay(im, art, x, y);
        }
        Ok(())
    }

    /// A selected mission gets a location stamp and its real objective.
    fn card(&mut self, im: &mut RgbaImage, focus: usize, progress: Progress) -> Result<()> {
        let id = focus + 1;
        let location = venue(id)?;
        self.tag(
            im,
            (827, 103),
            &format!("OP. {id:02}   /   {}", location.area.to_uppercase()),
        );
        for i in 0..17 {
            let y = 200 + 25 * i;
            bar(im, (811, y), (576, 1), SLATE);
            bar(im, (811, y), (7, 2), ASH);
        }
        self.exhibit(im, focus)?;
        self.heading(im, (Bounds(791, 655, 601, 91), PAPER), location.name);
        let earned = progress.available(id);
        let hint = if earned {
            format!("RECOVER    /    {}", location.item.to_uppercase())
        } else {
            format!("CLEAR OP. {:02} TO UNLOCK", id - 1)
        };
        self.fonts.text(
            im,
            ((811, 763), 26, if earned { GREEN } else { GOLD }),
            &hint,
        );
        Ok(())
    }

    /// Print six available or locked deployments on each sheet.
    pub(super) fn archive(&mut self, focus: usize, progress: Progress) -> Result<RgbaImage> {
        let mut im = paper();
        self.heading(&mut im, (Bounds(53, 32, 671, 124), PAPER), "MISSION SELECT");
        self.fonts.text(
            &mut im,
            ((76, 157), 25, GOLD),
            &format!("{:02} / {STAGES}   CLEARED", progress.cleared()),
        );
        let start = menu::first(focus);
        for (row, i) in (start..STAGES).take(menu::ROWS).enumerate() {
            let rect = Screen::Archive.bounds(row);
            let Bounds(x, y, w, h) = rect;
            let (status, colour) = entry(progress, i + 1);
            let (fill, ink, accent) = if i == focus {
                (GOLD, DARK, DARK)
            } else {
                (SLATE, PAPER, colour)
            };
            strip(&mut im, rect, fill);
            self.fonts.text(
                &mut im,
                ((x + 26, y + 27), 28, accent),
                &format!("{:02}", i + 1),
            );
            let label = venue(i + 1)?.name;
            self.heading(&mut im, (Bounds(x + 85, y, 429, h - 4), ink), label);
            self.fonts
                .text(&mut im, ((x + w - 122, y + 29), 23, accent), status);
        }
        let page = 1 + start.div_euclid(menu::ROWS);
        self.fonts.text(
            &mut im,
            ((76, 838), 26, ASH),
            &format!("PAGE   {page} / {}", STAGES.div_ceil(menu::ROWS)),
        );
        self.tab(
            &mut im,
            (menu::PREV, menu::adjacent(focus, false, STAGES).is_some()),
            "<",
        );
        self.tab(
            &mut im,
            (menu::NEXT, menu::adjacent(focus, true, STAGES).is_some()),
            ">",
        );
        self.card(&mut im, focus, progress)?;
        Ok(im)
    }
}

#[cfg(test)]
mod tests {
    //! Check the printed archive against the selected art and the unlock frontier.

    use super::*;

    fn assert_exhibit(page: &RgbaImage, key: &str) {
        let art = image::load_from_memory(piece(&format!("p.{key}")).expect("reviewed exhibit"))
            .expect("decode exhibit")
            .resize(531, 438, FilterType::Nearest)
            .into_rgba8();
        let (x, y, pixel) = art
            .enumerate_pixels()
            .find_map(|(x, y, pixel)| (pixel.0[3] == 255).then_some((x, y, pixel)))
            .expect("exhibit must have an opaque painted point");
        let left = 1096 - art.width().div_euclid(2);
        let top = 422 - art.height().div_euclid(2);
        assert_eq!(
            page.get_pixel(left + x, top + y),
            pixel,
            "the {key} exhibit must appear at its printed position"
        );
    }

    #[test]
    fn unlock_changes_the_printed_badge_but_keeps_the_exhibit() {
        let mut press = Press::new().expect("archive type and art");
        let locked = press
            .archive(1, Progress::default())
            .expect("locked second operation");
        assert_exhibit(&locked, "slideunit");
        let open = press
            .archive(1, Progress::try_from(1).expect("one clearance"))
            .expect("unlocked second operation");
        assert_exhibit(&open, "slideunit");
        let badge = (590, 341, 730, 385);
        assert_ne!(
            imageops::crop_imm(
                &locked,
                badge.0,
                badge.1,
                badge.2 - badge.0,
                badge.3 - badge.1
            )
            .to_image(),
            imageops::crop_imm(
                &open,
                badge.0,
                badge.1,
                badge.2 - badge.0,
                badge.3 - badge.1
            )
            .to_image(),
            "LOCKED and NEW must be visibly different on mission two"
        );
    }
}
