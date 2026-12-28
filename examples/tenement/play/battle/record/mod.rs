//! Optional in-memory decision log. Playback never asks the original policy.
pub(super) mod survey;
use super::{
    Aim,
    Battle,
    Cells,
    District,
    Intent,
    Notice,
    Pos,
    Result,
    Status,
    Unit,
    Utility,
    Weapon,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Command {
    Target(usize, Pos, Aim, Weapon),
    Use(usize, Utility),
    Turn(usize, super::Turn),
    Door(usize, crate::play::board::DoorAction),
    End,
    Defender(usize, Intent),
}

#[derive(PartialEq, Eq)]
pub(super) struct Frame {
    command: Command,
    units: [Option<Unit>; 7],
    seen: Cells,
    openings: Vec<crate::play::board::Side>,
    contacts: [Option<super::intel::Contact>; 7],
    random: u32,
    turn: i32,
    defender: Option<usize>,
    status: Status,
    offline: bool,
    smoke: Option<Pos>,
    cache: Pos,
    residents: Cells,
    events: Vec<Notice>,
}

// The district-v1 fingerprint includes this representation. Omit an empty
// set of openings so established trials keep their original fingerprints.
// Destructure exhaustively so adding evidence forces a format decision.
impl std::fmt::Debug for Frame {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            command,
            units,
            seen,
            openings,
            contacts,
            random,
            turn,
            defender,
            status,
            offline,
            smoke,
            cache,
            residents,
            events,
        } = self;
        let mut record = formatter.debug_struct("Frame");
        record
            .field("command", command)
            .field("units", units)
            .field("seen", seen);
        if !openings.is_empty() {
            record.field("openings", openings);
        }
        record
            .field("contacts", contacts)
            .field("random", random)
            .field("turn", turn)
            .field("defender", defender)
            .field("status", status)
            .field("offline", offline)
            .field("smoke", smoke)
            .field("cache", cache)
            .field("residents", residents)
            .field("events", events)
            .finish()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(in crate::play) struct Tape {
    mission: usize,
    patrol: super::Patrol,
    expanded: bool,
    seed: u32,
    length: usize,
    pending: Vec<Notice>,
    pub(super) frames: Vec<Frame>,
}

impl Battle {
    /// Enable capture on a freshly deployed match.
    pub fn record(&mut self) {
        self.tape = Some(Tape {
            mission: self.map.id,
            patrol: self.patrol,
            expanded: self.map.expanded,
            seed: self.map.seed,
            length: 0,
            pending: Vec::new(),
            frames: Vec::new(),
        });
    }

    /// Publish every effect in order even when the UI shows only the last one.
    pub(super) fn emit(&mut self, event: Notice) {
        self.notice = event;
        if let Some(log) = &mut self.tape {
            log.pending.push(event);
        }
    }

    /// Only the recording path copies the seven slots and objective markers.
    pub(super) fn checkpoint(&mut self, command: Command) {
        if self.tape.is_none() {
            return;
        }
        let units = std::array::from_fn(|i| self.unit(i));
        if let Some(log) = &mut self.tape {
            log.frames.push(Frame {
                command,
                units,
                seen: self.seen.clone(),
                openings: self.map.board.partitions.openings().collect(),
                contacts: self.contacts,
                random: self.random,
                turn: self.turn,
                defender: self.defender,
                status: self.status,
                offline: self.offline,
                smoke: self.smoke,
                cache: self.map.cache,
                residents: self.rescues.clone(),
                events: std::mem::take(&mut log.pending),
            });
            log.length += 1;
        }
    }

    /// Drive the same validators during playback, including each defender slot.
    fn playback(&mut self, command: Command) -> Result<()> {
        match command {
            Command::Target(i, p, aim, output) => {
                self.select(i);
                self.aim = aim;
                self.output = output;
                self.act(p)?;
            }
            Command::Use(i, key) => {
                self.select(i);
                self.utility(key);
            }
            Command::Turn(i, turn) => {
                self.select(i);
                self.turn_in_place(turn);
            }
            Command::Door(i, order) => {
                self.select(i);
                self.operate(order);
            }
            Command::End => self.begin(),
            Command::Defender(i, intent) => self.resolve(i, intent)?,
        }
        Ok(())
    }
}

impl Tape {
    /// Count completed commands, including defender decisions.
    pub const fn len(&self) -> usize { self.length }

    /// Reject truncated or divergent traces at the earliest differing command.
    pub fn replay(&self) -> Result<Battle> { self.through(self.length) }

    /// Verify a prefix for the game viewer. Zero means deployment.
    pub fn through(&self, count: usize) -> Result<Battle> {
        if count > self.length {
            return Err("decision outside recording".into());
        }
        if self.length != self.frames.len() {
            return Err("truncated recording".into());
        }
        let load = if self.expanded {
            District::tower
        } else {
            District::generate
        };
        let mut battle = Battle::with_patrol(load(self.mission, self.seed)?, self.patrol)?;
        battle.record();
        for (n, frame) in self.frames.iter().take(count).enumerate() {
            battle.playback(frame.command)?;
            if battle.tape.as_ref().and_then(|t| t.frames.get(n)) != Some(frame) {
                return Err(format!("replay diverged at decision {n}").into());
            }
        }
        Ok(battle)
    }
}

impl Tape {
    /// A film can follow a defender while retaining the player visibility mask.
    pub fn focus(&self, n: usize) -> Option<Pos> {
        let frame = self.frames.get(n.checked_sub(1)?)?;
        let Command::Defender(i, _) = frame.command else {
            return None;
        };
        frame.units.get(i)?.map(|u| u.pos)
    }
    /// Print a one-based decision with the acting defender's pre-order evidence.
    pub fn describe(&self, n: usize, out: &mut impl std::io::Write) -> Result<()> {
        let index = n.checked_sub(1).ok_or("deployment has no order")?;
        let f = self.frames.get(index).ok_or("missing frame")?;
        let evidence = if let Command::Defender(slot, _) = f.command {
            index
                .checked_sub(1)
                .and_then(|k| self.frames.get(k))
                .and_then(|prev| prev.contacts.get(slot))
                .copied()
                .flatten()
        } else {
            None
        };
        writeln!(out, "{n} {:?} {:?} {:?}", f.command, evidence, f.events)?;
        Ok(())
    }
}
