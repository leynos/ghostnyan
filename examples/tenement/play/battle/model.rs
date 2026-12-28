//! Plain simulation commands, effects and unit values.
use super::{Bearing, Pos, Route, Turn};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::play) struct Unit {
    pub pos: Pos,
    pub bearing: Bearing,
    pub hp: i32,
    pub heat: i32,
    pub ap: i32,
    pub gun: i32,
    pub drive: i32,
    pub sensor: i32,
    pub reserve: i32,
    pub kit: i32,
    pub cargo: bool,
    pub locked: bool,
    pub rounds: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
pub(in crate::play) enum Status {
    Live,
    Won,
    Lost,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::play) enum Aim {
    Snap,
    Aimed,
    Rifle,
    Drive,
    Sensor,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::play) enum Order {
    Walk(Route),
    Shoot {
        target: usize,
        cost: i32,
        chance: i32,
    },
    Select(usize),
    Denied(Rejection),
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(in crate::play) enum Rejection {
    Ended,
    Actor,
    Blocked,
    Landing,
    Ap,
    Hot,
    Empty,
    Broken,
    Reach,
    Sight,
    Unavailable,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(in crate::play) enum Utility {
    Vent,
    Heal,
    Reload,
    Smoke,
    Guard,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, serde::Serialize)]
pub(in crate::play) enum Intent {
    Shoot(usize),
    Step(Pos),
    Report(usize),
    Wait,
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(in crate::play) enum Notice {
    Ready,
    Win,
    Loss,
    Pickup,
    Rescue,
    Offline,
    Quiet,
    Drop,
    Strike,
    Moved(i32),
    Turned(Turn),
    Door(crate::play::board::DoorAction),
    Use(Utility),
    Denied(Rejection),
    Fire {
        actor: usize,
        target: usize,
        aim: Aim,
        damage: i32,
        roll: i32,
    },
}
/// Apply penetration before armour, e.g. 32 against 6 with 4 yields 30.
pub(in crate::play) fn damage(power: i32, armour: i32, penetration: i32) -> i32 {
    (power - (armour - penetration).max(0)).max(0)
}
