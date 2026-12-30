//! Interactive operation controller for the shared pixels window.

pub(super) mod atlas;
mod audio;
mod battle;
mod board;
pub(crate) mod campaign;
pub(super) mod capture;
mod cast;
mod combat;
mod controls;
mod district;
mod embedded;
mod feedback;
#[cfg(test)]
mod halo_tests;
mod hud;
pub(super) mod matches;
mod motion;
mod projection;

mod picking;
mod radio;
pub(super) mod trials;
mod view;

use std::time::{Duration, Instant};

use battle::{Aim, Battle, Order, Utility};
use board::Pos;
use district::District;
use motion::Playback;
use winit::keyboard::{Key, NamedKey};

use crate::{Result, Scene};

pub(super) const CANVAS: (u32, u32) = (1440, 980);

pub(crate) use hud::signals::logical_time;

pub(super) struct Game {
    battle: Battle,
    scene: Scene,
    feedback: hud::signals::Feedback,
    playback: Playback,
    reels: motion::Reels,
    camera: view::Camera,
    last_tick: Option<usize>,
    hud: hud::Hud,
    audio: Option<audio::Audio>,
    radio: Option<radio::Radio>,
    pan: i32,
    row: i32,
    level: i32,
    lens: view::Lens,
    landings: controls::Landings,
    wheel: controls::Wheel,
    gesture: controls::Gesture,
    pointer: Option<motion::Point>,
    hover: Option<Pos>,
    confirm: Option<Pos>,
    last_end_click: Option<Instant>,
}

impl Game {
    /// Load one mission, e.g. game 1 0 starts the compact tenement.
    pub fn start(id: usize, seed: u32, sound: bool) -> Result<Self> {
        let map = District::generate(id, seed)?;
        let scene = Self::compact(&map)?;
        Self::on_board(map, scene, sound)
    }

    /// Bind the opening view to its own board, e.g. the ground floor of a district.
    fn on_board(map: District, scene: Scene, sound: bool) -> Result<Self> {
        let battle = Battle::new(map)?;
        let mut audio = sound.then(|| audio::Audio::new(audio::Output::open()));
        if let (Some(device), Some(ready)) = (&mut audio, audio::Sound::named("ready")) {
            device.play(ready)?;
        }
        Ok(Self {
            battle,
            scene,
            feedback: hud::signals::Feedback::default(),
            playback: Playback::default(),
            reels: motion::Reels::default(),
            camera: view::Camera::default(),
            last_tick: None,
            hud: hud::Hud::new()?,
            audio,
            radio: None,
            pan: 0,
            row: 0,
            level: 0,
            lens: view::Lens::Close,
            landings: controls::Landings::default(),
            wheel: controls::Wheel::default(),
            gesture: controls::Gesture::Idle,
            pointer: None,
            hover: None,
            confirm: None,
            last_end_click: None,
        })
    }

    fn camera(&mut self, pan: i32) {
        let next = pan.clamp(0, self.battle.map.extra);
        if next != self.pan {
            self.pan = next;
            self.camera
                .compact(next, self.last_tick.is_some() && !self.feedback.reduced);
        }
        self.hover = None;
        self.confirm = None;
    }

    fn restart(&mut self, id: usize, seed: u32) -> Result<()> {
        if let Some(audio) = &mut self.audio {
            audio.leave_mission();
        }
        self.last_end_click = None;
        self.landings = controls::Landings::default();
        self.reset_wheel();
        self.gesture = controls::Gesture::Idle;
        self.playback = Playback::default();
        self.feedback.reset();
        self.camera = view::Camera::default();
        if self.battle.map.expanded {
            return self.load_city(id, seed);
        }
        let map = District::generate(id, seed)?;
        self.scene = Self::compact(&map)?;
        self.pan = 0;
        self.hover = None;
        self.confirm = None;
        self.battle = Battle::new(map)?;
        Ok(())
    }

    fn sound(&mut self) -> Result<()> {
        if !self.playback.playing() {
            self.cue(self.battle.notice.sound())?;
        }

        Ok(())
    }

    /// Finish or discard an order before accepting another. No repeated input is queued.
    fn during_playback(key: &Key) -> bool {
        match key {
            Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowRight | NamedKey::Enter) => true,
            Key::Character(c) => matches!(c.to_lowercase().as_str(), "m" | "f" | "n" | "r"),
            _ => false,
        }
    }

    /// Report whether the shortcut should clear the pending preview.
    fn shortcut(&mut self, key: &str, id: usize, seed: u32) -> Result<bool> {
        match key {
            "f" => {
                self.feedback.reduced = !self.feedback.reduced;
                if self.feedback.reduced {
                    self.skip()?;
                }
            }
            "r" => self.restart(id, seed)?,
            "n" => self.restart(id, seed.wrapping_add(1))?,
            "q" => self.camera(self.pan - 3),
            "e" => self.camera(self.pan + 3),
            "a" => {
                self.battle.aim = self.battle.aim.next();
                self.reprice_shot();
                return Ok(false);
            }
            "p" => {
                self.cycle_weapon(controls::Direction::Next);
                return Ok(false);
            }
            k @ ("1" | "2" | "3" | "4") => {
                self.select_slot(k.parse::<usize>()? - 1)?;
            }
            "g" => self.utility(Utility::Guard)?,
            "s" => self.utility(Utility::Smoke)?,
            "h" => self.utility(Utility::Heal)?,
            "l" => self.utility(Utility::Reload)?,
            "v" => self.utility(Utility::Vent)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Apply one mapped key, for example Enter to confirm the pending route.
    pub fn key(&mut self, key: &Key) -> Result<()> {
        self.reset_wheel();
        if self.playback.playing() && !Self::during_playback(key) {
            return Ok(());
        }
        if self.gesture_key(key)? {
            return Ok(());
        }
        self.feedback.invalidate();
        let id = self.battle.map.id;
        let seed = self.battle.map.seed;
        if self.inspect(key)? {
            return Ok(());
        }
        if !matches!(key, Key::Named(NamedKey::Enter)) {
            self.battle.notice = battle::Notice::Quiet;
            self.battle.cue = "select";
        }
        self.issue_key(key, id, seed)
    }

    /// Dispatch tactical orders after handling camera and gesture input.
    fn issue_key(&mut self, key: &Key, id: usize, seed: u32) -> Result<()> {
        match key {
            Key::Named(NamedKey::ArrowLeft) => {
                self.restart(if id == 1 { 29 } else { id - 1 }, seed)?;
            }
            Key::Named(NamedKey::ArrowRight) => self.restart(id.rem_euclid(29) + 1, seed)?,
            Key::Named(NamedKey::Space) => {
                self.end_phase()?;
            }
            Key::Named(NamedKey::Enter) => {
                if let Some(p) = self.confirm {
                    self.execute(p)?;
                } else {
                    self.skip()?;
                }
            }
            Key::Character(c) if self.shortcut(&c.to_lowercase(), id, seed)? => {}
            _ => return Ok(()),
        }
        self.confirm = None;
        self.sound()
    }

    fn skip(&mut self) -> Result<()> {
        let moving = self.playback.playing();
        let reply = self
            .playback
            .pending_cues()
            .rfind(|cue| matches!(audio::Sound::named(cue), Some(audio::Sound::Voice(..))));
        if self.radio.is_some()
            && let Some(cue) = reply
        {
            self.cue(cue)?;
        }
        if let Some(device) = &mut self.audio {
            device.stop_effects();
        }
        self.paint_doors(None);
        self.playback.finish();
        self.camera.settle();
        if moving && let Some(u) = self.battle.unit(self.battle.selected) {
            self.approach(u.pos)?;
            self.camera.settle();
        }
        Ok(())
    }

    fn present(&mut self) {
        self.reset_wheel();
        let events = self.battle.take_events();
        self.feedback
            .commit(&events, self.last_tick.unwrap_or_default());
        self.playback.schedule(
            events,
            &self.battle.map.board.partitions,
            self.feedback.reduced,
        );
        if self.playback.playing() {
            self.hover = None;
            self.confirm = None;
            self.playback
                .settle_order(&self.battle.sight(), self.battle.notice);
        }
    }

    fn utility(&mut self, key: Utility) -> Result<()> {
        self.battle.watch();
        self.battle.utility(key)?;
        self.present();
        Ok(())
    }

    fn execute(&mut self, p: Pos) -> Result<()> {
        self.feedback.invalidate();
        self.battle.watch();
        self.landings.first = None;
        if let Some(route) = self.battle.act(p)?
            && let Some(&first) = route.steps.first()
        {
            if self.battle.map.board.links.contains_key(&p) {
                self.landings.arrive(p);
            }
            self.approach(if self.feedback.reduced { p } else { first })?;
            for step in &route.steps {
                self.prepare(step.2)?;
            }
        }
        self.present();
        self.hover = None;
        Ok(())
    }

    fn advance(&mut self) -> Result<()> {
        self.camera.tick();
        if !self.camera.panning() {
            let sound = self.playback.next();
            if let Some(cue) = sound {
                self.cue(cue)?;
            }
            self.tracking()?;
        }
        Ok(())
    }

    /// Consume a clock tick only once, including any cue due on this frame.
    fn tick(&mut self, tick: usize) -> Result<Option<&'static str>> {
        if self.last_tick == Some(tick) {
            return Ok(None);
        }
        if let Some(device) = &mut self.audio {
            device.update(std::time::Instant::now())?;
        }
        if let Some(radio) = &mut self.radio {
            radio.advance();
        }
        self.advance()?;
        self.last_tick = Some(tick);
        Ok(self
            .playback
            .current
            .map(|f| f.sound)
            .filter(|s| !s.is_empty()))
    }

    /// Advance feedback on the presentation clock, e.g. before drawing frame 12.
    pub fn prepare_frame(&mut self, tick: usize) -> Result<()> {
        self.prepare_at(tick, logical_time(tick))
    }

    /// Use elapsed desktop time for the marker even if a frame arrives late.
    pub(crate) fn prepare_at(&mut self, tick: usize, elapsed: Duration) -> Result<()> {
        self.tick(tick)?;
        let frame = self
            .playback
            .sample()
            .unwrap_or_else(|| motion::Frame::rest(&self.battle.sight()));
        let focus = self.hover.or(self.confirm);
        let target = focus.filter(|_| !self.playback.playing());
        self.paint_doors(frame.opening);
        self.feedback
            .update_at(&self.battle, &frame, (target, tick, elapsed));
        Ok(())
    }

    /// Composite a prepared frame. Redrawing frame 12 consumes no clock tick.
    pub fn draw(&self, tick: usize) -> Result<image::RgbaImage> {
        let frame = self
            .playback
            .sample()
            .unwrap_or_else(|| motion::Frame::rest(&self.battle.sight()));
        let weather = if self.feedback.reduced {
            0
        } else {
            tick.saturating_mul(5).div_euclid(12)
        };
        let ambient = crate::district::Ambient {
            tick: weather,
            flashes: self.flashes(),
        };
        self.hud.draw(self, self.backdrop(ambient)?, &frame)
    }
}

pub(super) use projection::export;

/// Check a complete recorded extraction without graphics or audio.
pub(super) fn verify_demo() -> Result<()> {
    let mut b = Battle::new(District::generate(2, 0)?)?;
    b.record();
    b.select(2);
    b.act(b.map.cache)?;
    b.end()?;
    b.act(district::EXIT)?;
    let replay = b.tape.ok_or("missing recording")?.replay()?;
    if replay.status != battle::Status::Won {
        return Err("extraction failed".into());
    }
    Ok(())
}

#[cfg(test)]
mod control_tests;
#[cfg(test)]
mod mouse_tests;
#[cfg(test)]
mod tests;
