//! A session-only save remains visible until the same record can be retried.

use std::io;

use super::{Campaign, Profile, TempDir, home};
use crate::{play::campaign::print::save_warning, profile::SaveOutcome};

#[rstest::rstest]
fn failed_progress_save_warns_on_the_page_and_clears_after_retry(home: TempDir) {
    let mut profile = Profile::open(home.try_clone(), home.try_clone());
    assert_eq!(
        profile.complete(1),
        SaveOutcome::Saved,
        "seed an existing save"
    );
    let mut app = Campaign::new(profile, false).expect("open campaign");
    let lock = home
        .open("progress.lock")
        .expect("open profile lock")
        .into_std();
    lock.try_lock_shared()
        .expect("simulate another window reading");
    assert_eq!(
        app.profile.complete(2),
        SaveOutcome::SessionOnly(io::ErrorKind::WouldBlock),
        "retain the second win until the save can be retried"
    );
    assert_eq!(
        save_warning(app.profile.issues()),
        Some("Progress not saved  /  Check the data folder"),
        "the storage fault must have an explicit player-facing line"
    );
    let warned = app.draw(0).expect("render visible save fault");
    drop(lock);
    app.profile.retry();
    assert_eq!(
        save_warning(app.profile.issues()),
        None,
        "retry clears the warning"
    );
    let recovered = app.draw(0).expect("render recovered profile");
    assert_ne!(
        warned, recovered,
        "the warning must change the printed page"
    );
    assert_eq!(
        Profile::open(home.try_clone(), home.try_clone())
            .progress
            .cleared(),
        2,
        "retry must publish the session win"
    );
}
