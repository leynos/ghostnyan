//! Keep the district gallery on one clock and draw its controls below the scene.

use image::{RgbaImage, imageops};
use winit::keyboard::{Key, NamedKey};

use crate::{Result, Scene};

pub(super) const LOCATIONS: [(&str, &str); 5] = [
    ("hospital", include_str!("hospital.map")),
    ("conservatory", include_str!("conservatory.map")),
    ("foundry", include_str!("foundry.map")),
    ("exchange", include_str!("exchange.map")),
    ("market", include_str!("market.map")),
];
const TAB: u32 = 240;
const HEIGHT: u32 = 80;
const TOP: u32 = 810;
pub(super) const CANVAS: (u32, u32) = (1440, TOP + HEIGHT);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Select(usize),
    Pause,
}

/// Resolve a footer position, e.g. the leftmost tab selects the hospital.
fn click((x, y): (u32, u32)) -> Option<Action> {
    if !(TOP..TOP + HEIGHT).contains(&y) {
        return None;
    }
    let slot = usize::try_from(x.div_euclid(TAB)).ok()?;
    match slot.cmp(&LOCATIONS.len()) {
        std::cmp::Ordering::Less => Some(Action::Select(slot)),
        std::cmp::Ordering::Equal => Some(Action::Pause),
        std::cmp::Ordering::Greater => None,
    }
}

/// Translate arrows and one-based number keys into gallery positions.
fn destination(index: usize, key: &Key) -> Option<usize> {
    let count = LOCATIONS.len();
    match key {
        Key::Named(NamedKey::ArrowLeft) => Some((index + count - 1).rem_euclid(count)),
        Key::Named(NamedKey::ArrowRight) => Some((index + 1).rem_euclid(count)),
        Key::Character(value) => value
            .parse::<usize>()
            .ok()?
            .checked_sub(1)
            .filter(|i| *i < count),
        _ => None,
    }
}

pub(super) struct Tour {
    scenes: Vec<Scene>,
    selected: usize,
    controls: RgbaImage,
}

impl Tour {
    /// Bake all five stops before playback so the first switch is immediate.
    pub(super) fn load() -> Result<Self> {
        let scenes = LOCATIONS
            .iter()
            .map(|(_, map)| Scene::parse(map))
            .collect::<Result<Vec<_>>>()?;
        let controls = image::load_from_memory(include_bytes!("art/tour.png"))?.into_rgba8();
        Ok(Self {
            scenes,
            selected: 0,
            controls,
        })
    }

    /// Compare landings and mid-flight positions, e.g. each row follows one map.
    pub(super) fn sheet(&self) -> Result<RgbaImage> {
        let mut sheet = RgbaImage::new(2160, 405 * u32::try_from(self.scenes.len())?);
        for (row, scene) in self.scenes.iter().enumerate() {
            for (column, tick) in [148, 30, 68].into_iter().enumerate() {
                let frame = scene.draw(tick);
                let tile = imageops::resize(&frame, 720, 405, imageops::FilterType::Nearest);
                imageops::replace(
                    &mut sheet,
                    &tile,
                    720 * i64::try_from(column)?,
                    405 * i64::try_from(row)?,
                );
            }
        }
        Ok(sheet)
    }

    /// Resolve a key relative to the visible tab, e.g. left wraps to the market.
    pub(super) fn key(&self, key: &Key) -> Option<Action> {
        destination(self.selected, key).map(Action::Select)
    }

    /// Apply a validated control, e.g. selecting tab zero preserves the caller's tick.
    pub(super) const fn apply(&mut self, action: Action, paused: &mut bool) {
        match action {
            Action::Select(index) => self.selected = index,
            Action::Pause => *paused = !*paused,
        }
    }

    /// Render the selected location at the shared tick and show its active tab.
    pub(super) fn draw(&self, tick: usize, paused: bool) -> Result<RgbaImage> {
        let scene = self
            .scenes
            .get(self.selected)
            .ok_or("invalid gallery selection")?;
        let mut frame = scene.draw(tick).into_raw();
        frame.resize(usize::try_from(CANVAS.0 * CANVAS.1 * 4)?, 0);
        let mut output = RgbaImage::from_raw(CANVAS.0, CANVAS.1, frame).ok_or("invalid canvas")?;
        for slot in 0..=LOCATIONS.len() {
            let active = slot == self.selected || (slot == LOCATIONS.len() && paused);
            let left = u32::try_from(slot)? * TAB;
            let row = u32::from(active) * HEIGHT;
            let label = imageops::crop_imm(&self.controls, left, row, TAB, HEIGHT);
            imageops::replace(&mut output, &*label, left.into(), TOP.into());
        }
        Ok(output)
    }
}

/// Convert a window click to the stretched canvas, e.g. a half-size view doubles x and y.
pub(super) fn hit(
    position: winit::dpi::PhysicalPosition<u32>,
    size: winit::dpi::PhysicalSize<u32>,
) -> Option<Action> {
    let x = position.x.checked_mul(CANVAS.0)?.checked_div(size.width)?;
    let y = position.y.checked_mul(CANVAS.1)?.checked_div(size.height)?;
    click((x, y))
}

#[cfg(test)]
mod tests {
    //! Verify selection, wrapped navigation and the resized control strip.
    use rstest::rstest;
    use winit::dpi::{PhysicalPosition, PhysicalSize};

    use super::*;

    #[rstest]
    #[case(0, Key::Named(NamedKey::ArrowLeft), Some(4))]
    #[case(4, Key::Named(NamedKey::ArrowRight), Some(0))]
    #[case(1, Key::Character("3".into()), Some(2))]
    #[case(1, Key::Character("0".into()), None)]
    #[case(1, Key::Character("6".into()), None)]
    fn navigate(#[case] from: usize, #[case] key: Key, #[case] expected: Option<usize>) {
        assert_eq!(
            destination(from, &key),
            expected,
            "unexpected destination from {from} for {key:?}"
        );
    }

    #[rstest]
    #[case(0, 404, None)]
    #[case(119, 405, Some(Action::Select(0)))]
    #[case(120, 405, Some(Action::Select(1)))]
    #[case(600, 420, Some(Action::Pause))]
    #[case(720, 420, None)]
    fn resized_tabs(#[case] x: u32, #[case] y: u32, #[case] expected: Option<Action>) {
        assert_eq!(
            hit(PhysicalPosition::new(x, y), PhysicalSize::new(720, 445)),
            expected,
            "wrong action at {x}, {y}"
        );
    }

    #[test]
    fn changing_tabs_preserves_the_frame_and_pause() {
        let mut tour = Tour::load().expect("load tour");
        let mut paused = false;
        tour.apply(Action::Pause, &mut paused);
        let first = tour.draw(28, paused).expect("render test frame");
        assert_eq!(first.dimensions(), CANVAS, "include the full control strip");
        tour.apply(Action::Select(4), &mut paused);
        let market = tour.draw(28, paused).expect("render test frame");
        assert!(paused, "changing tab resumed playback");
        let sample = |frame: &RgbaImage| imageops::crop_imm(frame, 500, 200, 360, 360).to_image();
        assert!(
            sample(&market) != sample(&first),
            "selection changed only the footer"
        );
        tour.apply(Action::Select(0), &mut paused);
        assert!(
            tour.draw(28, paused).expect("render paused tour") == first,
            "paused round trip changed pixels"
        );
        tour.apply(Action::Pause, &mut paused);
        assert!(!paused, "play did not resume the tour");
        assert!(
            sample(&tour.draw(0, paused).expect("render first tick")) != sample(&first),
            "the clock must control the scene independently of the tabs"
        );
    }
}
