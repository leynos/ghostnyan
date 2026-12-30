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
fn false_cap_cannot_seal_an_under_cap_prefix(#[case] blocked: CapBlock) {
    let mut tape = capped_recording(4096).expect("complete fixture operation");
    assert!(
        tape.finish(Terminal::DecisionCap).is_err(),
        "cap termination requires the blocked operation"
    );
    tape.finish_capped(blocked)
        .expect("complete fixture operation");
    assert!(
        tape.replay().is_err(),
        "a large cap cannot block an empty command prefix"
    );
}

#[rstest]
#[case::single_order(0, CapBlock::Order)]
#[case::short_handover(3, CapBlock::Handover)]
fn capped_replay_retains_its_blocked_operation(#[case] cap: usize, #[case] blocked: CapBlock) {
    let mut tape = capped_recording(cap).expect("complete fixture operation");
    tape.finish_capped(blocked)
        .expect("complete fixture operation");
    let first = tape.replay().expect("complete fixture operation");
    let replayed = first.tape.as_ref().expect("missing replayed tape");
    assert_eq!(
        replayed.cap_blocked,
        Some(blocked),
        "the replayed tape must retain its blocked atomic operation"
    );
    assert_eq!(
        replayed
            .replay()
            .expect("complete fixture operation")
            .status,
        super::Status::Live,
        "a second replay must preserve the valid capped stop"
    );
}

#[test]
fn replay_retains_city_deployment() {
    let mut battle = Battle::new(District::tower(1, 0).expect("complete fixture operation"))
        .expect("complete fixture operation");
    battle.record();
    battle
        .utility(crate::play::Utility::Guard)
        .expect("complete fixture operation");
    let tape = battle.tape.as_ref().expect("missing recording");
    assert_eq!(tape.len(), 1, "guard should record one order");
    for prefix in 0..=1 {
        let restored = tape.through(prefix).expect("complete fixture operation");
        assert!(restored.map.expanded, "prefix {prefix} lost the city");
        assert_eq!(restored.map.cache, battle.map.cache, "wrong city objective");
    }
}

#[test]
fn replay_rejects_same_length_divergence() {
    let mut battle = Battle::new(District::generate(2, 0).expect("complete fixture operation"))
        .expect("complete fixture operation");
    battle.record();
    battle.select(2);
    battle
        .act(battle.map.cache)
        .expect("complete fixture operation");
    let mut tape = battle.tape.take().expect("missing recording");
    assert_eq!(tape.frames.len(), 1, "movement must record one decision");
    assert!(
        matches!(
            tape.frames.first().expect("recorded frame").command,
            Command::Target(..)
        ),
        "the recorded decision should be movement"
    );
    tape.frames.first_mut().expect("recorded frame").turn += 1;
    assert!(
        tape.through(1).is_err(),
        "a modified prefix must be rejected"
    );
    let error = tape.replay().err().expect("tampered replay should fail");
    assert!(
        error.to_string().contains("replay diverged"),
        "a same-length state mismatch must fail frame comparison: {error}"
    );
}

#[test]
fn terminal_metadata_rejects_a_false_defeat_without_breaking_prefixes() {
    let mut battle = Battle::new(District::generate(2, 0).expect("complete fixture operation"))
        .expect("complete fixture operation");
    battle.record();
    let tape = battle.tape.as_mut().expect("recording");
    tape.finish(Terminal::Defeat)
        .expect("complete fixture operation");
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
}
