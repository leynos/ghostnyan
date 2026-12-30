//! Local input modes. Only a confirmed turn or a normal order can reach the battle.
use winit::keyboard::{Key, NamedKey};

use super::{
    Aim,
    Game,
    Order,
    Pos,
    battle::{Notice, Rejection, Spin, Status, Turn},
    motion::Point,
    view::Grab,
};
use crate::Result;

#[derive(Default)]
pub(super) enum Gesture {
    #[default]
    Idle,
    Turning(Turn),
    Panning(Grab),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Button {
    Rotate(Spin),
    Commit,
    Cancel,
}

impl Button {
    pub const ALL: [Self; 4] = [
        Self::Rotate(Spin::Anticlockwise),
        Self::Rotate(Spin::Clockwise),
        Self::Cancel,
        Self::Commit,
    ];

    /// Share each native hit rectangle with the printed button, e.g. Cancel at lower left.
    pub const fn bounds(self) -> Bounds {
        let x = match self {
            Self::Rotate(Spin::Anticlockwise) | Self::Cancel => 450,
            _ => 936,
        };
        let y = if matches!(self, Self::Rotate(_)) {
            804
        } else {
            864
        };
        Bounds(x, y, 472, 50)
    }

    /// Only a button accepts an order, e.g. the gap between them is inert.
    pub fn at(point: Point) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|button| button.bounds().contains(point))
    }
}

impl Game {
    /// Inspect the desired rotation without changing the current pose.
    pub(super) const fn turning(&self) -> Option<Turn> {
        match self.gesture {
            Gesture::Turning(turn) => Some(turn),
            _ => None,
        }
    }

    /// Keep a pending gesture in charge of its own keys, e.g. Escape cancels a turn.
    pub(crate) const fn capturing(&self) -> bool { !matches!(self.gesture, Gesture::Idle) }

    /// Keep the camera fixed during movement and facing previews.
    const fn pan_blocked(&self) -> bool { self.playback.playing() || self.turning().is_some() }

    /// A middle press takes hold of the map at the current zoom. None releases it.
    pub(crate) fn middle(&mut self, point: Option<Point>) {
        if !self.battle.map.expanded || self.pan_blocked() {
            return;
        }
        self.gesture = if let Some(start) = point.filter(|p| (76..748).contains(&p.1)) {
            self.hover = None;
            Gesture::Panning(self.camera.grab(start))
        } else {
            Gesture::Idle
        };
    }

    /// Switch the pinned shot in place. Right click never confirms an order.
    pub(crate) fn right_click(&mut self) {
        if !matches!(self.gesture, Gesture::Idle) || self.playback.playing() {
            return;
        }
        self.battle.aim = match self.battle.aim {
            Aim::Snap => Aim::Aimed,
            _ => Aim::Snap,
        };
        self.feedback.invalidate();
    }

    /// A weapon change may retain an observed target, never an unrelated walk.
    pub(super) fn reprice_shot(&mut self) {
        self.confirm = self.confirm.filter(|&p| {
            self.battle
                .observed()
                .any(|(i, unit)| i >= 4 && unit.pos == p)
        });
        self.feedback.invalidate();
    }

    /// Selecting the stationary actor opens a free preview in their current direction.
    fn compass(&mut self) -> Result<()> {
        if self.battle.status != Status::Live || self.battle.defender.is_some() {
            return Ok(());
        }
        if let Some(actor) = self.battle.unit(self.battle.selected).filter(|u| u.hp > 0) {
            self.approach(actor.pos)?;
            self.hover = None;
            self.confirm = None;
            self.feedback.invalidate();
            self.gesture = Gesture::Turning(Turn::default());
        }
        Ok(())
    }

    /// Repricing the preview is free. An unaffordable order leaves the controls open.
    fn choose(&mut self, turn: Turn, button: Button) -> Result<()> {
        match button {
            Button::Cancel => self.gesture = Gesture::Idle,
            Button::Rotate(spin) => self.gesture = Gesture::Turning(turn.advance(spin)),
            Button::Commit if self.battle.turn_preview(turn).is_ok() => {
                self.gesture = Gesture::Idle;
                self.battle.watch();
                self.battle.turn_in_place(turn);
                self.present();
                self.sound()?;
            }
            Button::Commit => (),
        }
        Ok(())
    }

    /// While a compass is open, no other keys may spend AP.
    fn turn_key(&mut self, turn: Turn, key: &Key, toggle: bool) -> Result<()> {
        let button = match key {
            Key::Named(NamedKey::ArrowLeft) => Button::Rotate(Spin::Anticlockwise),
            Key::Named(NamedKey::ArrowRight) => Button::Rotate(Spin::Clockwise),
            Key::Named(NamedKey::Enter) => Button::Commit,
            Key::Named(NamedKey::Escape) => Button::Cancel,
            _ if toggle => Button::Cancel,
            _ => return Ok(()),
        };
        self.choose(turn, button)
    }

    /// Muting never confirms, dismisses or reprices the current order.
    fn toggle_sound(&mut self) {
        if let Some(device) = &mut self.audio {
            device.toggle();
        }
    }

    /// Even away from a landing, U cannot leave an unrelated move ready to execute.
    fn use_landing(&mut self) -> Result<()> {
        self.confirm = None;
        let Some(actor) = self.battle.unit(self.battle.selected) else {
            return Ok(());
        };
        self.crossing(actor.pos)
    }

    /// Route keys to the active preview before the general campaign shortcuts.
    pub(super) fn gesture_key(&mut self, key: &Key) -> Result<bool> {
        if matches!(key,Key::Character(k) if k.eq_ignore_ascii_case("m")) {
            self.toggle_sound();
            return Ok(true);
        }
        let toggle = matches!(key, Key::Character(c) if c.eq_ignore_ascii_case("t"));
        if let Some(turn) = self.turning() {
            self.turn_key(turn, key, toggle)?;
            return Ok(true);
        }
        if matches!(self.gesture, Gesture::Panning(_)) {
            self.gesture = Gesture::Idle;
            return Ok(true);
        }
        self.idle_gesture(key, toggle)
    }

    /// Begin a crossing or a turn from an idle pointer.
    fn idle_gesture(&mut self, key: &Key, toggle: bool) -> Result<bool> {
        if matches!(key,Key::Character(c) if c.eq_ignore_ascii_case("u")) {
            self.use_landing()?;
            return Ok(true);
        }
        if toggle {
            self.compass()?;
        }
        Ok(toggle)
    }

    /// Only a walk may result from using a landing. An occupied exit cannot become a shot.
    fn crossing(&mut self, pos: Pos) -> Result<()> {
        self.feedback.invalidate();
        self.hover = None;
        self.confirm = None;
        let Some(&to) = self
            .battle
            .map
            .board
            .links
            .get(&pos)
            .map(|link| &link.destination)
        else {
            self.battle.notice = Notice::Denied(Rejection::Landing);
            return Ok(());
        };
        match self.battle.preview(to) {
            Order::Walk(_) => {
                self.approach(pos)?;
                self.confirm = Some(to);
                self.battle.notice = Notice::Quiet;
            }
            Order::Denied(reason) => self.battle.notice = Notice::Denied(reason),
            _ => self.battle.notice = Notice::Denied(Rejection::Blocked),
        }
        Ok(())
    }

    /// Use the sign to climb and the stationary body to turn.
    fn self_click(&mut self, pos: Pos) -> Result<()> {
        let Some(pointer) = self.pointer else {
            return self.compass();
        };
        let label = self.sign(self.camera.window.canvas(pointer), &self.battle.sight());
        if label != Some(pos) {
            return self.compass();
        }
        let Some(&to) = self
            .battle
            .map
            .board
            .links
            .get(&pos)
            .map(|link| &link.destination)
        else {
            return Ok(());
        };
        if self.confirm != Some(to) {
            self.crossing(pos)?;
            self.hover = Some(pos);
            return Ok(());
        }
        self.execute(to)?;
        self.confirm = None;
        self.hover = None;
        self.sound()
    }

    /// Confirm on the second click. Select an ally immediately or turn the current one.
    pub fn click(&mut self) -> Result<()> {
        if self.playback.playing() || matches!(self.gesture, Gesture::Panning(_)) {
            return Ok(());
        }
        if let Some(turn) = self.turning() {
            if let Some(button) = self.pointer.and_then(Button::at) {
                self.choose(turn, button)?;
            }
            return Ok(());
        }
        self.click_tile()
    }

    /// Separate ordinary board clicks from the active gesture.
    fn click_tile(&mut self) -> Result<()> {
        let Some(pos) = self.hover else {
            self.confirm = None;
            return Ok(());
        };
        let order = self.battle.preview(pos);
        if order == Order::Select(self.battle.selected) {
            return self.self_click(pos);
        }
        if matches!(order, Order::Select(_)) {
            self.skip()?;
            self.battle.act(pos)?;
            self.feedback.invalidate();
            self.hover = None;
            self.confirm = None;
            return self.sound();
        }
        if self.confirm == Some(pos) || matches!(order, Order::Denied(_)) {
            self.execute(pos)?;
            self.confirm = None;
        } else {
            self.confirm = Some(pos);
            self.battle.notice = super::battle::Notice::Quiet;
        }
        self.sound()
    }
}

#[derive(Clone, Copy)]
pub(super) struct Bounds(pub i32, pub i32, pub i32, pub i32);

impl Bounds {
    /// Test a native canvas point against a menu strip, excluding the far edges.
    pub fn contains(self, (x, y): (i32, i32)) -> bool {
        let Self(left, top, width, height) = self;
        (left..left + width).contains(&x) && (top..top + height).contains(&y)
    }
}
