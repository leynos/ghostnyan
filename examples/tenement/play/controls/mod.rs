//! Local input modes for inspecting the map and issuing an operative order.
mod menu;
pub(super) use menu::{Button, Choice, Landings, Local, Menu, Offer};
mod navigation;
mod phase;
pub(super) use navigation::{Direction, FloorButton, Wheel};
use winit::keyboard::Key;

use super::{
    Aim,
    Game,
    Order,
    Pos,
    battle::{Notice, Rejection, Spin, Turn},
    motion::Point,
    view::Grab,
};
use crate::Result;

#[derive(Default)]
pub(super) enum Gesture {
    #[default]
    Idle,
    Menu(Menu),
    Panning(Grab),
}

impl Game {
    /// Follow the selected operative and dismiss the previous landing hint.
    pub(super) fn select_slot(&mut self, slot: usize) -> Result<()> {
        self.landings.first = None;
        self.battle.select(slot);
        if let Some(actor) = self.battle.unit(self.battle.selected) {
            self.approach(actor.pos)?;
        }
        Ok(())
    }

    /// Inspect the desired rotation without changing the current pose.
    pub(super) fn turning(&self) -> Option<Turn> { self.menu().map(|menu| menu.choice.turn()) }

    /// Keep a pending gesture in charge of its own keys, e.g. Escape cancels a turn.
    pub(crate) const fn capturing(&self) -> bool { !matches!(self.gesture, Gesture::Idle) }

    /// Keep the camera fixed during movement and facing previews.
    const fn pan_blocked(&self) -> bool { self.playback.playing() || self.menu().is_some() }

    /// A middle press takes hold of the map at the current zoom. None releases it.
    pub(crate) fn middle(&mut self, point: Option<Point>) {
        if !self.battle.map.expanded || self.pan_blocked() {
            return;
        }
        self.reset_wheel();
        self.gesture = if let Some(start) = point.filter(|p| super::hud::MAP_ROWS.contains(&p.1)) {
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
        if let Some(menu) = self.menu() {
            return self.choose_key(menu.key(key));
        }
        if matches!(self.gesture, Gesture::Panning(_)) {
            self.gesture = Gesture::Idle;
            return Ok(true);
        }
        self.idle_gesture(key)
    }

    /// Begin a crossing or a turn from an idle pointer.
    fn idle_gesture(&mut self, key: &Key) -> Result<bool> {
        if matches!(key,Key::Character(c) if c.eq_ignore_ascii_case("u")) {
            self.use_landing()?;
            return Ok(true);
        }
        if matches!(key, Key::Character(c) if c.eq_ignore_ascii_case("t")) {
            self.compass()?;
            return Ok(true);
        }
        Ok(false)
    }

    /// A panel consumes unrelated keys without forwarding them to the map.
    fn choose_key(&mut self, pressed: Option<Button>) -> Result<bool> {
        if let Some(button) = pressed {
            self.choose(button)?;
        }
        Ok(true)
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
        self.landings.first = None;
        match self.battle.crossing_price(pos, to) {
            Ok(_) => {
                self.approach(pos)?;
                self.confirm = Some(to);
                self.battle.notice = Notice::Quiet;
            }
            Err(reason) => self.battle.notice = Notice::Denied(reason),
        }
        Ok(())
    }

    /// Use the sign to climb directly or the stationary body to inspect all orders.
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

    /// Confirm on the second click. Select an ally immediately or inspect the current one.
    pub fn click(&mut self) -> Result<()> {
        if self.playback.playing() || matches!(self.gesture, Gesture::Panning(_)) {
            return Ok(());
        }
        if self.click_control()? {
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
        if self
            .battle
            .map
            .cast
            .at_station(&self.battle.sight(), pos)
            .is_some()
        {
            self.confirm = None;
            return Ok(());
        }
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
        self.accept_or_arm(pos, &order)?;
        self.sound()
    }

    /// Commit a second click or remember the first legal destination.
    fn accept_or_arm(&mut self, pos: Pos, order: &Order) -> Result<()> {
        if self.confirm == Some(pos) || matches!(order, Order::Denied(_)) {
            self.execute(pos)?;
            self.confirm = None;
        } else {
            self.confirm = Some(pos);
            self.battle.notice = super::battle::Notice::Quiet;
        }
        Ok(())
    }

    /// Give modal orders, floor controls and phase handover first claim on a click.
    fn click_control(&mut self) -> Result<bool> {
        if self.click_menu()? {
            return Ok(true);
        }
        if self.click_floor()? {
            return Ok(true);
        }
        self.click_end_turn()
    }

    /// The open menu consumes every click, including clicks between actions.
    fn click_menu(&mut self) -> Result<bool> {
        let Some(menu) = self.menu() else {
            return Ok(false);
        };
        let chosen = self
            .pointer
            .and_then(|at| menu.at(at).or_else(|| menu.halo_at(self, at)))
            .or_else(|| {
                self.pointer
                    .filter(|&at| self.selected_body_at(at))
                    .map(|_| Button::Cancel)
            });
        if let Some(button) = chosen {
            self.choose(button)?;
        }
        Ok(true)
    }

    fn selected_body_at(&self, at: Point) -> bool {
        self.battle.operative().is_ok_and(|actor| {
            let (x, y) = self.camera.window.canvas(at);
            let (foot_x, foot_y) = self.screen(actor.pos);
            (x - foot_x).abs() < 26 && (foot_y - 90..=foot_y).contains(&y)
        })
    }

    fn click_floor(&mut self) -> Result<bool> {
        if self.has_floor_buttons()
            && let Some(button) = self.pointer.and_then(FloorButton::at)
        {
            self.browse(button)?;
            return Ok(true);
        }
        Ok(false)
    }

    fn click_end_turn(&mut self) -> Result<bool> {
        if self.can_end_turn() && self.pointer.is_some_and(super::hud::end_turn_at) {
            self.end_phase_click()?;
            return Ok(true);
        }
        Ok(false)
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
