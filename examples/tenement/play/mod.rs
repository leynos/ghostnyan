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
mod projection;
mod travel;
mod view;

use battle::{Aim, Battle, Order, Utility};
use board::{Pos, Route};
use district::District;
use travel::Travel;
use winit::{
    dpi::{PhysicalPosition, PhysicalSize},
    keyboard::{Key, NamedKey},
};

use crate::{Result, Scene};

pub(super) const CANVAS: (u32, u32) = (1440, 980);

/// Restarting a scene or ending the phase supersedes the prior impact.
fn cancels_impact(key: &Key) -> bool {
    match key {
        Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowRight | NamedKey::Space) => true,
        Key::Character(c) => matches!(c.to_lowercase().as_str(), "r" | "n"),
        _ => false,
    }
}

pub(super) struct Game {
    battle: Battle,
    scene: Scene,
    feedback: hud::signals::Feedback,
    travel: Travel,
    moving: Option<(i32, i32, i32)>,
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
        let scene = Scene::parse(&projection::map(&map, 0)?)?;
        let battle = Battle::new(map)?;
        let mut audio = sound.then(audio::Audio::open);
        if let Some(device) = &mut audio {
            device.play("ready")?;
        }
        Ok(Self {
            battle,
            scene,
            feedback: hud::signals::Feedback::default(),
            travel: Travel::default(),
            moving: None,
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

    fn camera(&mut self, pan: i32) -> Result<()> {
        let next = pan.clamp(0, self.battle.map.extra);
        if next != self.pan {
            self.pan = next;
            self.scene = Scene::parse(&projection::map(&self.battle.map, next)?)?;
        }
        self.hover = None;
        self.confirm = None;
        Ok(())
    }

    fn restart(&mut self, id: usize, seed: u32) -> Result<()> {
        if self.battle.map.expanded {
            return self.load_city(id, seed);
        }
        let map = District::generate(id, seed)?;
        self.scene = Scene::parse(&projection::map(&map, 0)?)?;
        self.pan = 0;
        self.hover = None;
        self.battle = Battle::new(map)?;
        Ok(())
    }

    fn sound(&mut self) -> Result<()> {
        if let Some(device) = &mut self.audio {
            device.play(self.battle.cue)?;
        }

        Ok(())
    }

    /// Bind preview and execution to the same state, e.g. Enter confirms a path.
    pub fn key(&mut self, key: &Key) -> Result<()> {
        let id = self.battle.map.id;
        let seed = self.battle.map.seed;
        let should_cancel_impact = cancels_impact(key);
        self.skip();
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
            Key::Named(NamedKey::Space) => self.battle.end()?,
            Key::Named(NamedKey::Enter) => {
                if let Some(p) = self.confirm {
                    self.execute(p)?;
                }
            }
            Key::Character(c) => {
                if !self.character(c, id, seed)? {
                    return Ok(());
                }
            }
            _ => return Ok(()),
        }
        self.finish_key(should_cancel_impact)
    }

    /// Retire an old impact only when the key committed a new action.
    fn finish_key(&mut self, should_cancel_impact: bool) -> Result<()> {
        if should_cancel_impact || matches!(self.battle.notice, battle::Notice::Use(_)) {
            self.feedback.cancel();
        }
        self.confirm = None;
        self.sound()
    }

    /// Apply a recognized character shortcut and report whether it was handled.
    fn character(&mut self, c: &str, id: usize, seed: u32) -> Result<bool> {
        match c.to_lowercase().as_str() {
            "f" => self.feedback.reduced = !self.feedback.reduced,
            "r" => self.restart(id, seed)?,
            "n" => self.restart(id, seed.wrapping_add(1))?,
            "m" => {
                if let Some(a) = &mut self.audio {
                    a.toggle();
                }
            }
            "q" => self.camera(self.pan - 3)?,
            "e" => self.camera(self.pan + 3)?,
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
            k @ ("1" | "2" | "3" | "4") => self.battle.select(k.parse::<usize>()? - 1),
            "g" => self.battle.utility(Utility::Guard)?,
            "s" => self.battle.utility(Utility::Smoke)?,
            "h" => self.battle.utility(Utility::Heal)?,
            "l" => self.battle.utility(Utility::Reload)?,
            "v" => self.battle.utility(Utility::Vent)?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Hit test the same projected foot positions used by the compositor.
    pub fn pointer(&mut self, point: PhysicalPosition<u32>, size: PhysicalSize<u32>) {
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
        let (col, row) = self.lens.canvas((x, y));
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

    fn skip(&mut self) {
        self.travel = Travel::default();
        self.moving = None;
    }
    /// Animate planar travel while cut-plane changes settle immediately.
    fn should_animate(&self, route: &Route, destination: Pos) -> bool {
        if self.feedback.reduced {
            false
        } else if self.battle.map.expanded {
            route.steps.iter().all(|step| step.2 == destination.2)
        } else {
            true
        }
    }
    fn execute(&mut self, p: Pos) -> Result<()> {
        self.skip();
        if let Some(route) = self.battle.act(p)? {
            self.follow(p)?;
            if self.should_animate(&route, p) {
                self.travel.start(&route, p);
                self.moving = self.travel.first();
            }
        }
        if !matches!(self.battle.notice, battle::Notice::Denied(_)) {
            self.feedback
                .commit(p, self.battle.notice, self.last_tick.unwrap_or_default());
        }
        self.hover = None;
        Ok(())
    }

    /// Confirm on the second click. Selecting a friendly unit is immediate.
    pub fn click(&mut self) -> Result<()> {
        let Some(pos) = self.hover else {
            self.confirm = None;
            return Ok(());
        };
        match self.battle.preview(pos) {
            Order::Select(_) => {
                self.skip();
                self.battle.act(pos)?;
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

    /// Prepare a frame. Repeating tick 12 preserves its travel sample.
    pub fn prepare_frame(&mut self, tick: usize) -> Result<()> {
        if self.last_tick != Some(tick) {
            self.feedback
                .track(self.confirm.or(self.hover).map(|p| self.screen(p)));
            self.moving = self.travel.next();
            self.last_tick = Some(tick);
        }
        let mut actors = Vec::new();
        let skins = [
            "onyx", "silver", "copper", "indigo", "guard", "shield", "walker",
        ];
        for (i, u) in self.battle.observed().filter(|(_, u)| self.visible(u.pos)) {
            actors.push((*skins.get(i).ok_or("missing skin")?, self.local(u.pos)));
        }
        for p in self.battle.rescues.iter().filter(|p| self.visible(**p)) {
            actors.push(("tenant", self.local(*p)));
        }
        let motion = self.scene.district.as_mut().ok_or("no district")?;
        motion.cast(&actors)?;
        if let Some(offset) = self.moving
            && let Some(skin) = skins.get(self.battle.selected)
        {
            motion.shift(skin, offset);
        }
        Ok(())
    }

    /// Composite the prepared frame, e.g. `draw(12)` after `prepare_frame(12)`.
    pub fn draw(&self, tick: usize) -> Result<image::RgbaImage> {
        self.hud.draw(self, self.scene.draw(tick))
    }
}

/// Write occupied voxels, e.g. voxels 1 0 for the opening layout.
pub(super) fn export(id: usize, seed: u32) -> Result<()> {
    use std::io::Write;
    writeln!(
        std::io::stdout().lock(),
        "{}",
        projection::voxels(&District::generate(id, seed)?)
    )?;
    Ok(())
}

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
