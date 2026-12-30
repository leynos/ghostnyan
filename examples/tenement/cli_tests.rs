//! Check the headless replay command at the example's dispatch boundary.

use super::dispatch;

#[test]
fn replay_check_exits_successfully() {
    dispatch(
        &mut [String::from("replay-check")].into_iter(),
        &mut Vec::new(),
    )
    .expect("the replay-check command should complete without a display");
}
