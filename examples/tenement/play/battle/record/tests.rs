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
    battle.utility(crate::play::Utility::Guard)?;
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
