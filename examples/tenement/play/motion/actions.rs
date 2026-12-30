//! Coordinate both sides of a shot, interaction, or change in visibility.

use super::{Accent, Bearing, Clip, Frame, Playback, Sight};
use crate::play::battle::{Aim, Exchange, Notice, Utility, Weapon};

fn image(t: i32) -> u32 { u32::try_from(t.div_euclid(2)).unwrap_or_default() }

/// Select the standing or crouched half of the action strip.
fn task_pose(notice: Notice, crouched: bool, t: i32) -> (Clip, u32) {
    match notice {
        Notice::Use(Utility::Guard) if crouched => (Clip::Brace, 5 - image(t)),
        Notice::Use(Utility::Guard) => (Clip::Brace, image(t)),
        Notice::Use(Utility::Reload) => (Clip::Reload, image(t)),
        _ => (Clip::Reach, image(t)),
    }
}

impl Playback {
    /// A shot can turn the source only towards an observed target.
    pub(super) fn attack(&mut self, sight: &Sight, exchange: Exchange) {
        let mut scene = *sight;
        let origin = exchange.origin.and_then(|(i, _)| sight.unit(i));
        let target = exchange.hit.and_then(|(i, ..)| sight.unit(i));
        if let (Some((slot, _)), Some(a), Some(b)) = (exchange.origin, origin, target) {
            self.align(&mut scene, slot, Bearing::towards(a.pos, b.pos));
        }
        if let Some((slot, _)) = exchange.origin {
            self.stance(&scene, slot, true);
        }
        let strike = matches!(exchange.origin, Some((_, Weapon::Baton)));
        let impact = if strike { 10 } else { 7 };
        let hit = exchange.hit.is_some_and(|(_, _, damage)| damage > 0);
        let fatal = exchange.hit.is_some_and(|(_, aim, damage)| {
            matches!(aim, Aim::Snap | Aim::Aimed) && target.is_some_and(|u| u.hp <= damage)
        });
        let accent = Accent::Fire(
            origin.filter(|_| !strike).map(|u| u.pos.screen(0)),
            target.map(|u| u.pos.screen(0)),
            hit,
        );
        let recovery = if fatal { 29 } else { 16 };
        for t in 0..impact + recovery {
            let mut frame = Frame::rest(&scene);
            frame.accent = Some((accent, t - impact));
            frame.exchange(exchange, (t, t - impact), (fatal, strike));
            self.pending.push_back(frame);
        }
    }

    /// Show a confirmed interaction on arrival, leaving a reserved operative crouched.
    pub(super) fn task(&mut self, sight: &Sight, slot: usize, notice: Notice) {
        let guard = notice == Notice::Use(Utility::Guard);
        let crouched = sight.unit(slot).is_some_and(|u| u.reserve > 0);
        if !guard {
            self.stance(sight, slot, true);
        }
        let duration = if guard { 11 } else { 20 };
        for t in 0..duration {
            let mut frame = Frame::rest(sight);
            let (clip, index) = task_pose(notice, crouched, t);
            frame.set(slot, clip, index);
            frame.accent = Some((Accent::Task(slot, notice), t));
            if t == 6 {
                frame.sound = notice.sound();
            }
            self.pending.push_back(frame);
        }
        if notice == Notice::Offline && sight.unit(6).is_some() {
            self.shutdown(*sight);
        }
    }

    /// Preserve a reserved operative's stance on either side of other actions.
    pub(super) fn stance(&mut self, sight: &Sight, slot: usize, rising: bool) {
        if sight.unit(slot).is_none_or(|u| u.reserve <= 0) {
            return;
        }
        for t in 0..=5 {
            let mut frame = Frame::rest(sight);
            frame.set(slot, Clip::Brace, if rising { 5 - t } else { t });
            self.pending.push_back(frame);
        }
    }

    /// End the order on the observed stance and play terminal lines just once.
    pub(in crate::play) fn settle_order(&mut self, after: &Sight, notice: Notice) {
        if !matches!(notice, Notice::Use(Utility::Guard)) {
            self.stance(after, after.selected, false);
        }
        if matches!(notice, Notice::Win | Notice::Loss) {
            self.terminal_line(after, notice);
        }
    }

    /// Play the result over a settled pose.
    fn terminal_line(&mut self, after: &Sight, notice: Notice) {
        let mut last = Frame::rest(after);
        last.sound = notice.sound();
        self.pending.push_back(last);
    }

    fn shutdown(&mut self, mut sight: Sight) {
        sight.offline = true;
        for t in 0..22 {
            let mut frame = Frame::rest(&sight);
            frame.set(6, Clip::Down, image(t));
            frame.accent = Some((Accent::Shutdown, t));
            self.pending.push_back(frame);
        }
    }

    /// The pulse stays with the sender, even when its recipient is also visible.
    pub(super) fn radio(&mut self, sight: &Sight, slot: usize) {
        for t in 0..20 {
            let mut frame = Frame::rest(sight);
            frame.accent = Some((Accent::Radio(slot), t));
            self.pending.push_back(frame);
        }
    }

    /// Only one side of a contact change can be shown.
    pub(super) fn contact(&mut self, sight: &Sight, slot: usize, entering: bool) {
        for step in 0..=8 {
            let mut frame = Frame::rest(sight);
            frame.fade(slot, 32 * if entering { step } else { 8 - step });
            self.pending.push_back(frame);
        }
    }
}

impl Frame {
    fn exchange(
        &mut self,
        exchange: Exchange,
        (t, elapsed): (i32, i32),
        (fatal, strike): (bool, bool),
    ) {
        if let Some((slot, _)) = exchange.origin {
            self.fire(slot, t, strike);
        }
        if elapsed >= 0
            && let Some((slot, aim, damage)) = exchange.hit
        {
            self.receive((slot, aim, damage), elapsed, fatal);
        }
        if elapsed == 0 && exchange.origin.is_some() {
            self.sound = if strike { "metal" } else { "shot" };
        }
    }

    fn fire(&mut self, slot: usize, t: i32, strike: bool) {
        if strike && t < 20 {
            self.set(slot, Clip::Strike, image(t));
        } else if !strike && t < 16 {
            self.set(slot, Clip::Fire, image(t));
        } else {
            self.set(slot, Clip::Rest, 0);
        }
    }

    fn receive(&mut self, (slot, aim, damage): (usize, Aim, i32), t: i32, fatal: bool) {
        if damage == 0 {
            return;
        }
        if fatal {
            self.set(slot, Clip::Down, image(t).min(10));
            self.fade(slot, 32 * (29 - t));
        } else if t < 16 {
            self.set(slot, Clip::Hurt, image(t));
        }
        if let Some(Some(u)) = self.sight.units.get_mut(slot) {
            let part = aim.pool(u);
            *part = (*part - damage).max(0);
        }
    }
}
