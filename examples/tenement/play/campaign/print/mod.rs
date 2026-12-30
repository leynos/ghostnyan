//! Campaign pages in the two inks, cut paper and display type of Still Here.

mod archive;
mod briefs;
mod field;
mod guide;
mod poster;

use std::io;

use image::{
    Rgba,
    RgbaImage,
    imageops::{self, FilterType},
};
use num_traits::ToPrimitive;

use super::{
    Action,
    Departure,
    Field,
    Game,
    Profile,
    Result,
    STAGES,
    Screen,
    Status,
    menu::{self, Bounds},
};
use crate::{
    play::{
        CANVAS,
        hud::{DARK, Fonts, GOLD, GREEN, Ink, PAPER, RED, bar, dot},
    },
    profile::SaveIssues,
};

/// Translate save faults into the same short lines used by the campaign footer.
pub(super) const fn save_warning(issues: SaveIssues) -> Option<&'static str> {
    match (issues.progress, issues.options) {
        (None, None) => None,
        (Some(_), Some(_)) => Some("Session only  /  Progress and options cannot be saved"),
        (Some(io::ErrorKind::InvalidData), _) => {
            Some("Session only  /  Unrecognized progress file preserved")
        }
        (_, Some(io::ErrorKind::InvalidData)) => {
            Some("Session only  /  Unrecognized options file preserved")
        }
        (Some(_), _) => Some("Progress not saved  /  Check the data folder"),
        (_, Some(_)) => Some("Options not saved  /  Check the settings folder"),
    }
}

const SLATE: Ink = [35, 49, 66, 255];
const ASH: Ink = [176, 195, 212, 255];
const STRIP: Ink = [22, 33, 48, 241];

/// Borrow the state for one repaint. A still page has no running rain clock.
pub(super) struct Page<'a> {
    pub screen: &'a Screen,
    pub profile: &'a Profile,
    pub focus: usize,
    pub age: Option<usize>,
}

pub(super) struct Press {
    fonts: Fonts,
    cover: RgbaImage,
    crew: RgbaImage,
    portraits: crate::play::cast::Portraits,
    landmark: Option<(usize, RgbaImage)>,
}

impl Press {
    /// Prepare the film artwork once, e.g. changing focus never decodes the cover.
    pub(super) fn new() -> Result<Self> {
        let cover = image::load_from_memory(include_bytes!(
            "../../../../../tools/preview/media/scout.png"
        ))?
        .resize_to_fill(CANVAS.0, CANVAS.1, FilterType::Lanczos3)
        .into_rgba8();
        let crew = image::load_from_memory(include_bytes!(
            "../../../../../tools/preview/media/unit.png"
        ))?
        .into_rgba8();
        let mut press = Self {
            cover,
            crew,
            portraits: crate::play::cast::Portraits::default(),
            fonts: Fonts::new()?,
            landmark: None,
        };
        press.letter_cover();
        Ok(press)
    }

    /// Compose a page, e.g. an archive row can never use a different hit box from its ink.
    pub(super) fn draw(&mut self, page: &Page<'_>) -> Result<RgbaImage> {
        let Page {
            screen,
            profile,
            focus,
            age,
        } = *page;
        let mut im = match screen {
            Screen::Title => self.title(age),
            Screen::Guide(_) | Screen::Sortie(_, Field::Guide(..)) => {
                self.guide(screen, focus, profile.options.reduced)?
            }
            Screen::Warning => self.warning(),
            Screen::Options | Screen::Sortie(_, Field::Options) => self.options(focus),
            Screen::Archive => self.archive(focus, profile.progress)?,
            Screen::Sortie(game, panel) => self.field(game, panel)?,
        };
        for (row, &action) in screen.actions().iter().enumerate() {
            self.action(&mut im, page, (row, action));
        }
        self.footer(&mut im, screen, profile);
        Ok(im)
    }

    /// Print navigation on the same baseline as the radio in battle.
    fn footer(&self, im: &mut RgbaImage, screen: &Screen, profile: &Profile) {
        bar(im, (0, 904), (1440, 76), DARK);
        bar(im, (0, 903), (1440, 2), SLATE);
        if let Screen::Sortie(game, Field::Report) = screen
            && let Some(line) = game.subtitle()
        {
            crest(im, (65, 921), 42, GOLD);
            self.fonts.subtitle(im, line);
            if let Some(warning) = save_warning(profile.issues()) {
                self.fonts.text(im, ((210, 899), 22, RED), warning);
            }
            return;
        }
        if screen.indexed() {
            self.tab(im, (menu::BACK, true), "BACK");
        } else {
            crest(im, (65, 921), 42, GOLD);
            self.fonts.text(im, ((126, 931), 22, PAPER), "GHOST NYAN");
        }
        if let Some(warning) = save_warning(profile.issues()) {
            self.fonts.text(im, ((327, 927), 27, RED), warning);
            return;
        }
        let help = match screen {
            Screen::Warning => "UP / DOWN   Choose      ENTER   Accept      ESC   Quit",
            Screen::Title => {
                self.fonts.text(
                    im,
                    ((337, 927), 25, GOLD),
                    &format!("{:02} / {STAGES}   CLEARED", profile.progress.cleared()),
                );
                "UP / DOWN   Choose      ENTER   Select      ESC   Quit"
            }
            Screen::Guide(_) => "UP / DOWN   Character    LEFT / RIGHT   Page    ESC   Back",
            Screen::Sortie(_, Field::Guide(..)) => "UP / DOWN   Character     ESC   Briefing",
            Screen::Archive => "LEFT / RIGHT   Page      ENTER   Select      ESC   Title",
            Screen::Options | Screen::Sortie(_, Field::Options) => {
                "LEFT / RIGHT   Set      ENTER   Toggle      ESC   Back"
            }
            Screen::Sortie(_, Field::Briefing(_)) => "ENTER   Select      ESC   Mission select",
            Screen::Sortie(_, Field::Report) => "ENTER   Select      ESC   Title",
            Screen::Sortie(_, Field::Paused) => "ENTER   Select      ESC   Resume",
            Screen::Sortie(..) => "ENTER   Select      ESC   Back",
        };
        self.fonts.text(
            im,
            ((1370 - self.fonts.width(25, help), 927), 25, ASH),
            help,
        );
    }

    /// Draw an action and its live setting on a single slanted strip.
    fn action(&self, im: &mut RgbaImage, page: &Page<'_>, (row, action): (usize, Action)) {
        let area = page.screen.bounds(row);
        let Bounds(x, y, width, height) = area;
        let focused = page.focus == row;
        let ink = if focused { DARK } else { PAPER };
        let background = if focused { GOLD } else { STRIP };
        if focused {
            strip(im, Bounds(x + 5, y + 5, width, height), DARK);
            strip(im, area, background);
            chevron(im, (x + 25, y + height.div_euclid(2)), ink);
        } else {
            strip(im, area, background);
        }
        let size = if height < 70 { 48 } else { 54 };
        let top = y + (height - i32::from(size)).div_euclid(2) - 2;
        let progress = page.profile.progress;
        self.fonts
            .text(im, ((x + 56, top), size, ink), action.label(progress));
        if let Some(on) = action.setting(page.profile.options) {
            self.toggle(im, (area, background), on);
        } else if action == Action::Start {
            let stage = format!("OP. {:02}", progress.next().unwrap_or(1));
            self.fonts.text(
                im,
                ((x + width - 131, y + (height - 24).div_euclid(2)), 24, ink),
                &stage,
            );
        }
    }

    /// Shape and wording distinguish both switch states, independent of colour.
    fn toggle(&self, im: &mut RgbaImage, (area, background): (Bounds, Ink), on: bool) {
        let Bounds(x, y, width, height) = area;
        let colour = match (background, on) {
            (GOLD, _) => DARK,
            (_, true) => GREEN,
            _ => ASH,
        };
        let centre = y + height.div_euclid(2);
        let edge = x + width;
        self.fonts.text(
            im,
            ((edge - 143, centre - 24), 44, colour),
            if on { "ON" } else { "OFF" },
        );
        bar(im, (edge - 61, centre - 10), (23, 21), colour);
        if !on {
            bar(im, (edge - 57, centre - 6), (15, 13), background);
        }
    }

    /// Frame one portrait with a diagonal cut and a halftone margin.
    fn portrait(&self, index: u32) -> RgbaImage {
        let mut im = paper();
        let crop = imageops::crop_imm(&self.crew, index * 512, 0, 512, 1024);
        imageops::replace(&mut im, &*crop, 928, 0);
        for y in 0_i32..905 {
            let x = 930 + (900 - y).div_euclid(8);
            bar(&mut im, (928, y), (x - 928, 1), DARK);
            bar(&mut im, (x - 10, y), (4, 1), GOLD);
        }
        im
    }

    /// Fit a place name to its strip using real font advances.
    fn heading(&self, im: &mut RgbaImage, (Bounds(x, y, w, h), ink): (Bounds, Ink), text: &str) {
        let mut size = h.to_i16().unwrap_or(48);
        while size > 32 && self.fonts.width(size, text) + i32::from(size).div_euclid(7) > w {
            size -= 1;
        }
        let top = y + (h - i32::from(size)).div_euclid(2);
        self.fonts.text(im, ((x, top), size, ink), text);
    }

    /// A short red dateline matches the opening frames of the trailer.
    fn tag(&self, im: &mut RgbaImage, (x, y): (i32, i32), s: &str) {
        strip(im, Bounds(x, y, self.fonts.width(26, s) + 57, 45), RED);
        self.fonts.text(im, ((x + 23, y + 7), 26, DARK), s);
    }

    /// Compact left-aligned title for the interior pages.
    fn section(&self, im: &mut RgbaImage, heading: &str, tag: &str) {
        self.tag(im, (76, 50), tag);
        self.heading(im, (Bounds(60, 83, 858, 141), PAPER), heading);
        bar(im, (70, 230), (675, 3), GOLD);
    }
}

/// Set up a dark page with fading dots on the cut edge.
fn paper() -> RgbaImage {
    let mut im = RgbaImage::from_pixel(CANVAS.0, CANVAS.1, Rgba(DARK));
    for y in (0..905).step_by(11) {
        for x in (520..1440).step_by(11) {
            let size = ((x - 490_i32).div_euclid(110)).min(6);
            bar(&mut im, (x, y), (size, size), [50, 68, 89, 145]);
        }
    }
    im
}

/// Offset slices of the menu by the same slope as the lettering.
fn strip(im: &mut RgbaImage, Bounds(x, y, w, h): Bounds, colour: Ink) {
    for row in 0..h {
        bar(
            im,
            (x + (h - row).div_euclid(6), y + row),
            (w - h.div_euclid(6), 1),
            colour,
        );
    }
}

/// Mark the selected row independently of its colour.
fn chevron(im: &mut RgbaImage, (x, y): (i32, i32), ink: Ink) {
    for j in -12_i32..=12 {
        bar(im, (x + 12 - j.abs(), y + j), (7, 1), ink);
    }
}

/// Reproduce the angular cat insignia from the film's print plates.
fn crest(im: &mut RgbaImage, (x, y): (i32, i32), size: i32, ink: Ink) {
    for j in 0..size {
        for i in 0..size {
            let u = ((100 * i).div_euclid(size) - 50).abs();
            let v = (j * 100).div_euclid(size);
            let inside = u <= 46
                && v >= 16.min(16 - (u - 17).div_euclid(2))
                && v <= 97 - (u * 7).div_euclid(10);
            let eye = (6..=37).contains(&u) && (50..=59).contains(&(v + u.div_euclid(3)));
            if inside && !eye {
                dot(im, x + i, y + j, ink);
            }
        }
    }
}
