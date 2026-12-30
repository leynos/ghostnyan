//! Interactive operation controller for the shared pixels window.

pub(super) mod atlas;
mod audio;
mod battle;
mod board;
pub(super) mod capture;
mod combat;
mod district;
mod feedback;
mod hud;
pub(super) mod matches;
mod motion;
mod projection;

pub(super) mod trials;
mod view;

use battle::{Aim, Battle, Order, Utility};
use board::Pos;
use district::District;
use motion::Playback;
use winit::{
    dpi::{PhysicalPosition, PhysicalSize},
    keyboard::{Key, NamedKey},
};

use crate::{Result, Scene};

pub(super) const CANVAS: (u32, u32) = (1440, 980);

pub(super) struct Game {
    battle: Battle,
    scene: Scene,
    feedback: hud::signals::Feedback,
    playback: Playback,
    camera: view::Camera,
    last_tick: Option<usize>,
    hud: hud::Hud,
    audio: Option<audio::Audio>,
    pan: i32,
    row: i32,
    level: i32,
    lens: view::Lens,
    hover: Option<Pos>,
    confirm: Option<Pos>,
}

impl Game {
    /// Load one mission, e.g. game 1 0 starts the compact tenement.
    pub fn start(id: usize, seed: u32, sound: bool) -> Result<Self> {
        let map = District::generate(id, seed)?;
        let scene = Self::compact(&map)?;
        let battle = Battle::new(map)?;
        let mut audio = sound.then(audio::Audio::open);
        if let Some(device) = &mut audio {
            device.play("ready")?;
        }
        Ok(Self {
            battle,
            scene,
            feedback: hud::signals::Feedback::default(),
            playback: Playback::default(),
            camera: view::Camera::default(),
            last_tick: None,
            hud: hud::Hud::new()?,
            audio,
            pan: 0,
            row: 0,
            level: 0,
            lens: view::Lens::Close,
            hover: None,
            confirm: None,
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
        if let Some(device) = &mut self.audio
            && !self.playback.playing()
        {
            device.play(self.battle.cue)?;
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

    /// Handle a character shortcut and report whether it consumed the key.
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
            "m" => {
                if let Some(a) = &mut self.audio {
                    a.toggle();
                }
            }
            "q" => self.camera(self.pan - 3),
            "e" => self.camera(self.pan + 3),
            "a" => {
                self.battle.aim = match self.battle.aim {
                    Aim::Snap => Aim::Aimed,
                    Aim::Aimed => Aim::Rifle,
                    Aim::Rifle => Aim::Drive,
                    Aim::Drive => Aim::Sensor,
                    Aim::Sensor => Aim::Snap,
                }
            }
            "p" => self.battle.output = self.battle.output.next(),
            k @ ("1" | "2" | "3" | "4") => {
                self.battle.select(k.parse::<usize>()? - 1);
                if let Some(actor) = self.battle.unit(self.battle.selected) {
                    self.approach(actor.pos)?;
                }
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

    /// Bind preview and execution to the same state, e.g. Enter confirms a path.
    pub fn key(&mut self, key: &Key) -> Result<()> {
        if self.playback.playing() && !Self::during_playback(key) {
            return Ok(());
        }
        self.feedback.invalidate();
        let id = self.battle.map.id;
        let seed = self.battle.map.seed;
        if self.inspect(key)? {
            return Ok(());
        }
        self.battle.notice = battle::Notice::Quiet;
        self.battle.cue = "select";
        match key {
            Key::Named(NamedKey::ArrowLeft) => {
                self.restart(if id == 1 { 29 } else { id - 1 }, seed)?;
            }
            Key::Named(NamedKey::ArrowRight) => self.restart(id.rem_euclid(29) + 1, seed)?,
            Key::Named(NamedKey::Space) => {
                self.battle.watch();
                self.battle.end()?;
                self.present();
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

    /// Hit test the same projected foot positions used by the compositor.
    pub fn pointer(&mut self, point: PhysicalPosition<u32>, size: PhysicalSize<u32>) {
        if self.playback.playing() {
            self.hover = None;
            return;
        }
        let scale = |v: u32, max: u32, extent: u32| {
            v.checked_mul(max)?.checked_div(extent)?.try_into().ok()
        };
        let (Some(x), Some(y)): (Option<i32>, Option<i32>) = (
            scale(point.x, CANVAS.0, size.width),
            scale(point.y, CANVAS.1, size.height),
        ) else {
            return;
        };
        if !(76..748).contains(&y) {
            self.hover = None;
            return;
        }
        let (col, row) = self.camera.window.canvas((x, y));
        let body = self.battle.observed().find(|(_, unit)| {
            let (a, b) = self.screen(unit.pos);
            (a - col).abs() < 26 && (b - 90..=b).contains(&row)
        });
        let tile = {
            self.battle
                .map
                .board
                .floor
                .iter()
                .find(|p| {
                    let (a, b) = self.screen(**p);
                    (a - col).abs() + 2 * (b - row).abs() <= 56
                })
                .copied()
        };
        self.hover = tile
            .filter(|p| {
                let (a, b) = self.screen(*p);
                (a - col).abs() + 2 * (b - row).abs() <= 26
            })
            .or_else(|| body.map(|(_, u)| u.pos))
            .or(tile);
    }

    fn skip(&mut self) -> Result<()> {
        let moving = self.playback.playing();
        self.playback.finish();
        self.camera.settle();
        if moving && let Some(u) = self.battle.unit(self.battle.selected) {
            self.approach(u.pos)?;
            self.camera.settle();
        }
        Ok(())
    }

    fn present(&mut self) {
        let events = self.battle.take_events();
        self.feedback
            .commit(&events, self.last_tick.unwrap_or_default());
        self.playback.schedule(events, self.feedback.reduced);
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
        if let Some(route) = self.battle.act(p)?
            && let Some(&first) = route.steps.first()
        {
            self.approach(if self.feedback.reduced { p } else { first })?;
            for step in &route.steps {
                self.prepare(step.2)?;
            }
        }
        self.present();
        self.hover = None;
        Ok(())
    }

    /// Confirm on the second click. Selecting a friendly unit is immediate.
    pub fn click(&mut self) -> Result<()> {
        if self.playback.playing() {
            return Ok(());
        }
        let Some(pos) = self.hover else {
            self.confirm = None;
            return Ok(());
        };
        match self.battle.preview(pos) {
            Order::Select(_) => {
                self.skip()?;
                self.battle.act(pos)?;
                self.feedback.invalidate();
                self.hover = None;
                self.confirm = None;
            }
            Order::Denied(_) => self.confirm_order(pos)?,
            _ if self.confirm == Some(pos) => self.confirm_order(pos)?,
            _ => {
                self.confirm = Some(pos);
                self.battle.notice = battle::Notice::Quiet;
                self.battle.cue = "select";
            }
        }
        self.sound()
    }

    /// Consume the preview after executing or rejecting the confirmed target.
    fn confirm_order(&mut self, pos: Pos) -> Result<()> {
        self.execute(pos)?;
        self.confirm = None;
        Ok(())
    }

    fn advance(&mut self) -> Result<()> {
        self.camera.tick();
        if !self.camera.panning() {
            let sound = self.playback.next();
            if let (Some(device), Some(cue)) = (&mut self.audio, sound) {
                device.play(cue)?;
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
        self.tick(tick)?;
        let frame = self
            .playback
            .sample()
            .unwrap_or_else(|| self.playback.rest(&self.battle.sight()));
        let target = (!self.playback.playing())
            .then(|| self.confirm.or(self.hover))
            .flatten();
        self.feedback.update(&self.battle, &frame, (target, tick));
        Ok(())
    }

    /// Composite a prepared frame. Redrawing frame 12 consumes no clock tick.
    pub fn draw(&self, tick: usize) -> Result<image::RgbaImage> {
        let frame = self
            .playback
            .sample()
            .unwrap_or_else(|| self.playback.rest(&self.battle.sight()));
        let weather = tick.saturating_mul(5).div_euclid(12);
        self.hud.draw(self, self.backdrop(weather)?, &frame)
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
mod tests;
