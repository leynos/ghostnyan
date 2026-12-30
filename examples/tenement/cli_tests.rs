//! Check the headless replay command at the example's dispatch boundary.

use super::dispatch;

#[test]
fn replay_check_exits_successfully() {
    dispatch(
        &mut [String::from("replay-check")].into_iter(),
        std::io::empty(),
        &mut Vec::new(),
    )
    .expect("the replay-check command should complete without a display");
}

#[test]
fn explanation_uses_the_callers_streams() {
    let mut output = Vec::new();
    dispatch(
        &mut ["city-explain", "1", "0"].map(String::from).into_iter(),
        b"35 4 z\n130 end\n".as_slice(),
        &mut output,
    )
    .expect("explain the shield response");
    let decisions: Vec<serde_json::Value> =
        serde_json::from_slice(&output).expect("decision array on the supplied output");
    assert!(
        !decisions.is_empty(),
        "end turn must record defender decisions"
    );
}
