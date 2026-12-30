//! Optional in-memory decision log. Playback never asks the original policy.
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

/// Recorded domain command, retained for typed replay inspection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::play) enum Command {
    Target(usize, Pos, Aim, Weapon),
    Use(usize, Utility),
    End(usize),
    Defender(usize, Intent),
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Frame {
    command: Command,
    selected: usize,
    units: [Option<Unit>; 7],
    seen: Cells,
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

#[derive(Debug, PartialEq, Eq)]
pub(in crate::play) struct Tape {
    mission: usize,
    expanded: bool,
    seed: u32,
    policy: Option<PolicyIdentity>,
    terminal: Option<Terminal>,
    cap_blocked: Option<CapBlock>,
    length: usize,
    pending: Vec<Notice>,
    pub(in crate::play) evaluations: Vec<Evaluation>,
    pub(super) frames: Vec<Frame>,
}

/// Why a completed self-play trace stopped, independent of battlefield status.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Terminal {
    Extraction,
    Defeat,
    RoundCap,
    DecisionCap,
}

/// Atomic operation refused before the decision ceiling could be exceeded.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::play) enum CapBlock {
    Order,
    Handover,
}

impl CapBlock {
    const fn commands(self) -> usize {
        match self {
            Self::Order => 1,
            Self::Handover => 4,
        }
    }
}

/// Experiment identity is metadata; playback still applies recorded commands.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::play) struct PolicyIdentity {
    pub squad: &'static str,
    pub hold: i32,
    pub defender_limit: usize,
    pub decision_cap: usize,
}

/// Optional planner evidence, independent of the command stream used for playback.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::play) struct Evaluation {
    pub prefix: usize,
    pub actor: usize,
    pub choices: Vec<(i32, Intent)>,
    pub winner: Intent,
    pub total: i32,
    pub regret: i32,
    pub work: super::planner::Work,
}

/// Borrowed facts for one verified command, without presentation formatting.
pub(in crate::play) struct Decision<'a> {
    /// Exact command replayed at this point in the recording.
    pub command: Command,
    /// Defending actor's position after its command, when applicable.
    pub defender_position: Option<Pos>,
    /// Pre-order contact available to the defending actor.
    pub evidence: Option<super::intel::Contact>,
    /// Ordered effects emitted by this command.
    pub events: &'a [Notice],
}

impl Battle {
    /// Enable capture on a freshly deployed match.
    pub fn record(&mut self) {
        self.tape = Some(Tape {
            mission: self.map.id,
            expanded: self.map.expanded,
            seed: self.map.seed,
            policy: None,
            terminal: None,
            cap_blocked: None,
            length: 0,
            pending: Vec::new(),
            evaluations: Vec::new(),
            frames: Vec::new(),
        });
    }

    /// Publish every effect in order even when the UI shows only the last one.
    pub(super) fn emit(&mut self, event: Notice) {
        self.notice = event;
        self.cue = event.sound();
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
                selected: self.selected,
                units,
                seen: self.seen.clone(),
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
                self.utility(key)?;
            }
            Command::End(actor) => {
                self.select(actor);
                self.begin()?;
            }
            Command::Defender(i, intent) => self.resolve(i, intent)?,
        }
        Ok(())
    }
}

impl Tape {
    /// Attach the fixed experiment parameters to a completed command stream.
    pub(in crate::play) const fn identify(&mut self, policy: PolicyIdentity) {
        self.policy = Some(policy);
    }

    /// Read the reproduction settings without consulting the policy in replay.
    pub(in crate::play) const fn policy(&self) -> Option<PolicyIdentity> { self.policy }

    /// Seal a completed audit recording without changing its command frames.
    pub(in crate::play) fn finish(&mut self, reason: Terminal) -> Result<()> {
        if self.terminal.is_some() {
            return Err("match recording already completed".into());
        }
        if reason == Terminal::DecisionCap {
            return Err("decision-cap stop requires a blocked operation".into());
        }
        self.terminal = Some(reason);
        Ok(())
    }

    /// Seal the exact prefix before one rejected atomic command or phase.
    pub(in crate::play) fn finish_capped(&mut self, blocked: CapBlock) -> Result<()> {
        if self.terminal.is_some() {
            return Err("match recording already completed".into());
        }
        self.cap_blocked = Some(blocked);
        self.terminal = Some(Terminal::DecisionCap);
        Ok(())
    }

    /// Read the recorded stop reason; an ordinary command prefix has none.
    pub(in crate::play) const fn terminal(&self) -> Option<Terminal> { self.terminal }

    /// Count completed commands, including defender decisions.
    pub const fn len(&self) -> usize { self.length }

    /// Read the evaluation that produced a committed defender command.
    pub(in crate::play) fn evaluation(&self, count: usize) -> Option<&Evaluation> {
        let Command::Defender(actor, intent) = self.frames.get(count.checked_sub(1)?)?.command
        else {
            return None;
        };
        self.evaluations.iter().rev().find(|evaluation| {
            evaluation.prefix == count && evaluation.actor == actor && evaluation.winner == intent
        })
    }

    /// Reject truncated or divergent traces at the earliest differing command.
    pub fn replay(&self) -> Result<Battle> {
        let mut battle = self.through(self.length)?;
        if let Some(reason) = self.terminal {
            self.check_terminal(reason, &battle)?;
            if let Some(recording) = &mut battle.tape {
                recording.terminal = Some(reason);
                recording.cap_blocked = self.cap_blocked;
            }
        }
        Ok(battle)
    }

    /// Reject a stop reason inconsistent with the reproduced battlefield.
    fn check_terminal(&self, reason: Terminal, battle: &Battle) -> Result<()> {
        let valid = match reason {
            Terminal::Extraction => battle.status == Status::Won,
            Terminal::Defeat => battle.status == Status::Lost && battle.turn <= 10,
            Terminal::RoundCap => battle.turn > 10 && battle.status != Status::Won,
            Terminal::DecisionCap => self.cap_exhausted(battle),
        };
        if !valid {
            return Err("recorded terminal reason disagrees with replay".into());
        }
        if reason != Terminal::DecisionCap && self.cap_blocked.is_some() {
            return Err("recorded terminal reason disagrees with replay".into());
        }
        Ok(())
    }

    /// A single order needs one slot; the opposing phase needs four together.
    fn cap_exhausted(&self, battle: &Battle) -> bool {
        let Some(policy) = self.policy else {
            return false;
        };
        let Some(blocked) = self.cap_blocked else {
            return false;
        };
        battle.status == Status::Live
            && battle.defender.is_none()
            && self.length <= policy.decision_cap
            && policy.decision_cap - self.length < blocked.commands()
    }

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
        let mut battle = Battle::new(load(self.mission, self.seed)?)?;
        battle.record();
        if let Some(recording) = &mut battle.tape {
            recording.policy = self.policy;
        }
        for (n, frame) in self.frames.iter().take(count).enumerate() {
            battle.playback(frame.command)?;
            if battle.tape.as_ref().and_then(|t| t.frames.get(n)) != Some(frame) {
                return Err(format!("replay diverged at decision {n}").into());
            }
        }
        Ok(battle)
    }

    /// Borrow one-based command facts for a presenter or debugging adapter.
    /// For example, `decision(1)` describes the first command, while zero
    /// returns an error because it names deployment rather than a command.
    pub fn decision(&self, n: usize) -> Result<Decision<'_>> {
        let index = n.checked_sub(1).ok_or("deployment has no order")?;
        let frame = self.frames.get(index).ok_or("missing frame")?;
        let defender = if let Command::Defender(slot, _) = frame.command {
            Some(slot)
        } else {
            None
        };
        let evidence = defender.and_then(|slot| {
            index
                .checked_sub(1)
                .and_then(|k| self.frames.get(k))
                .and_then(|prev| prev.contacts.get(slot))
                .copied()
                .flatten()
        });
        Ok(Decision {
            command: frame.command,
            defender_position: defender.and_then(|slot| frame.units.get(slot)?.map(|u| u.pos)),
            evidence,
            events: &frame.events,
        })
    }
}

#[cfg(test)]
mod tests {
    //! Reject recordings whose length is valid but whose state was altered.

    use rstest::rstest;

    use super::{Battle, CapBlock, Command, District, PolicyIdentity, Result, Terminal};

    fn capped_recording(cap: usize) -> Result<super::Tape> {
        let mut battle = Battle::new(District::generate(2, 0)?)?;
        battle.record();
        let mut tape = battle.tape.take().ok_or("missing recording")?;
        tape.identify(PolicyIdentity {
            squad: "cover-v1",
            hold: 6,
            defender_limit: 0,
            decision_cap: cap,
        });
        Ok(tape)
    }

    #[rstest]
    #[case::single(CapBlock::Order)]
    #[case::handover(CapBlock::Handover)]
    fn false_cap_cannot_seal_an_under_cap_prefix(#[case] blocked: CapBlock) -> Result<()> {
        let mut tape = capped_recording(4096)?;
        assert!(
            tape.finish(Terminal::DecisionCap).is_err(),
            "cap termination requires the blocked operation"
        );
        tape.finish_capped(blocked)?;
        assert!(
            tape.replay().is_err(),
            "a large cap cannot block an empty command prefix"
        );
        Ok(())
    }

    #[rstest]
    #[case::single_order(0, CapBlock::Order)]
    #[case::short_handover(3, CapBlock::Handover)]
    fn capped_replay_retains_its_blocked_operation(
        #[case] cap: usize,
        #[case] blocked: CapBlock,
    ) -> Result<()> {
        let mut tape = capped_recording(cap)?;
        tape.finish_capped(blocked)?;
        let first = tape.replay()?;
        let replayed = first.tape.as_ref().ok_or("missing replayed tape")?;
        assert_eq!(
            replayed.cap_blocked,
            Some(blocked),
            "the replayed tape must retain its blocked atomic operation"
        );
        assert_eq!(
            replayed.replay()?.status,
            super::Status::Live,
            "a second replay must preserve the valid capped stop"
        );
        Ok(())
    }

    #[test]
    fn replay_retains_city_deployment() -> Result<()> {
        let mut battle = Battle::new(District::tower(1, 0)?)?;
        battle.record();
        battle.utility(crate::play::Utility::Guard);
        let tape = battle.tape.as_ref().ok_or("missing recording")?;
        assert_eq!(tape.len(), 1, "guard should record one order");
        for prefix in 0..=1 {
            let restored = tape.through(prefix)?;
            assert!(restored.map.expanded, "prefix {prefix} lost the city");
            assert_eq!(restored.map.cache, battle.map.cache, "wrong city objective");
        }
        Ok(())
    }

    #[test]
    fn replay_rejects_same_length_divergence() -> Result<()> {
        let mut battle = Battle::new(District::generate(2, 0)?)?;
        battle.record();
        battle.select(2);
        battle.act(battle.map.cache)?;
        let mut tape = battle.tape.take().ok_or("missing recording")?;
        assert_eq!(tape.frames.len(), 1, "movement must record one decision");
        assert!(
            matches!(tape.frames[0].command, Command::Target(..)),
            "the recorded decision should be movement"
        );
        tape.frames[0].turn += 1;
        assert!(
            tape.through(1).is_err(),
            "a modified prefix must be rejected"
        );
        let error = tape.replay().err().ok_or("tampered replay should fail")?;
        assert!(
            error.to_string().contains("replay diverged"),
            "a same-length state mismatch must fail frame comparison: {error}"
        );
        Ok(())
    }

    #[test]
    fn terminal_metadata_rejects_a_false_defeat_without_breaking_prefixes() -> Result<()> {
        let mut battle = Battle::new(District::generate(2, 0)?)?;
        battle.record();
        let tape = battle.tape.as_mut().ok_or("recording")?;
        tape.finish(Terminal::Defeat)?;
        assert_eq!(tape.terminal(), Some(Terminal::Defeat), "reason is stored");
        assert!(
            tape.finish(Terminal::Extraction).is_err(),
            "a completed reason cannot be replaced"
        );
        assert!(tape.through(0).is_ok(), "viewer may inspect a prefix");
        assert!(
            tape.replay().is_err(),
            "a live battlefield cannot replay as a defeat"
        );
        Ok(())
    }
}

#[cfg(test)]
mod contracts;
