//! Check sequential unlocks, early departure and the launch warning.

use proptest::prelude::*;
use rstest::rstest;

use super::{Options, Progress, STAGES};

#[test]
fn campaign_launch_warns_before_flashes() {
    let options = Options::default();
    assert!(
        options.flashes,
        "a new installation should show the flash warning"
    );
    assert!(
        options.dialogue.voice && options.dialogue.subtitles,
        "dialogue should be audible and captioned"
    );
    assert!(
        !options.reduced,
        "normal playback should be available by default"
    );
}

#[test]
fn campaign_boundaries() {
    let mut progress = Progress::default();
    for wins in 0..=STAGES {
        if wins > 0 {
            assert!(
                progress.award(wins),
                "stage {wins} should advance the campaign"
            );
        }
        check_availability(progress, wins);
    }
}

/// Verify both locked and unlocked missions, including invalid indices.
fn check_availability(progress: Progress, wins: usize) {
    assert_eq!(
        progress.next(),
        (wins < STAGES).then_some(wins + 1),
        "only the next stage opens"
    );
    for i in 0..=STAGES + 1 {
        assert_eq!(
            progress.available(i),
            i > 0 && i <= STAGES.min(wins + 1),
            "wrong access at {i} with {wins} completed"
        );
    }
}

proptest! {
    #[test]
    fn campaign_wins_only_advance_the_unbroken_prefix(
        actions in prop::collection::vec((0usize..5, 0usize..33), 1..160)
    ) {
        let mut progress = Progress::default();
        let mut first = 1;
        for (kind, id) in actions {
            let stage = if kind < 2 {first} else {id};
            let unlocks = stage == first && first<=STAGES;
            prop_assert_eq!(progress.award(stage), unlocks);
            first += usize::from(unlocks);
            prop_assert_eq!(progress.cleared(), first-1);
        }
    }
}

use std::io;

use cap_std::fs_utf8::Dir;
use cap_tempfile::{ambient_authority, utf8::TempDir};

use super::{Profile, SaveIssues, SaveOutcome};

fn reopen(root: &Dir) -> Profile { Profile::open(root.try_clone(), root.try_clone()) }

#[test]
fn campaign_files_survive_relaunch_and_an_older_window() {
    let root = TempDir::new(ambient_authority()).expect("isolated profile directory");
    let mut main = reopen(&root);
    let mut stale = reopen(&root);
    let options = Options {
        flashes: false,
        reduced: true,
        ..main.options
    };
    assert_eq!(
        main.configure(options),
        SaveOutcome::Saved,
        "save preferences"
    );
    assert_eq!(main.complete(1), SaveOutcome::Saved, "save first clearance");
    assert_eq!(
        main.complete(2),
        SaveOutcome::Saved,
        "save second clearance"
    );
    assert_eq!(stale.complete(1), SaveOutcome::Saved, "merge stale window");
    assert_eq!(
        main.complete(1),
        SaveOutcome::Unchanged,
        "replay does not write"
    );
    let loaded = reopen(&root);
    assert_eq!(
        loaded.progress.cleared(),
        2,
        "a stale window must not roll back either win"
    );
    assert_eq!(
        loaded.options, options,
        "preferences should be read from disk"
    );
    assert_eq!(
        loaded.issues(),
        SaveIssues::default(),
        "valid records need no warning"
    );
}

#[rstest]
#[case(b"{".as_slice())]
#[case(br#"{"version":4,"value":24}"#)]
#[case(br#"{"version":1,"value":30}"#)]
#[case(br#"{"version":1,"value":1,"unknown":12}"#)]
#[case(&[b' '; 4097])]
fn campaign_preserves_bad_data(#[case] source: &[u8]) {
    let root = TempDir::new(ambient_authority()).expect("isolated profile directory");
    root.write("progress.json", source).expect("write fixture");
    let mut profile = reopen(&root);
    assert!(
        profile.issues().progress.is_some(),
        "damaged or future data needs a warning"
    );
    assert_eq!(
        profile.progress.cleared(),
        0,
        "invalid progress cannot open an operation"
    );
    assert_eq!(
        profile.complete(1),
        SaveOutcome::Protected(io::ErrorKind::InvalidData),
        "an invalid record must be protected while the session advances"
    );
    assert!(
        profile.progress.available(2),
        "allow the session to continue"
    );
    assert_eq!(
        root.read("progress.json").expect("read persisted progress"),
        source,
        "unknown data must be preserved"
    );
    assert!(
        profile.issues().progress.is_some(),
        "session-only progress must be visible"
    );
}

#[test]
fn campaign_recovers_from_a_busy_save() {
    let root = TempDir::new(ambient_authority()).expect("isolated profile directory");
    let mut profile = reopen(&root);
    assert_eq!(
        profile.complete(1),
        SaveOutcome::Saved,
        "create the prior save"
    );
    let prior = root.read("progress.json").expect("read fixture");
    let lock = root.open("progress.lock").expect("open fixture").into_std();
    lock.try_lock_shared().expect("hold a competing read lock");
    assert_eq!(
        profile.complete(2),
        SaveOutcome::SessionOnly(io::ErrorKind::WouldBlock),
        "lock contention must keep the new win in this session"
    );
    assert!(
        profile.issues().progress.is_some(),
        "contended save should be visible"
    );
    assert_eq!(
        root.read("progress.json").expect("read persisted progress"),
        prior,
        "failed save must leave the previous one readable"
    );
    drop(lock);
    profile.retry();
    assert_eq!(
        profile.issues(),
        SaveIssues::default(),
        "successful retry should clear warning"
    );
    assert_eq!(
        reopen(&root).progress.next(),
        Some(3),
        "retry must recover the in-memory win"
    );
}

#[test]
fn campaign_options_failure_is_isolated() {
    let root = TempDir::new(ambient_authority()).expect("isolated profile directory");
    let mut profile = Profile::open(
        root.try_clone(),
        Err(io::ErrorKind::PermissionDenied.into()),
    );
    assert_eq!(
        profile.configure(Options {
            flashes: false,
            ..profile.options
        }),
        SaveOutcome::SessionOnly(io::ErrorKind::PermissionDenied),
        "the session choice survives a missing settings directory"
    );
    assert!(
        !profile.options.flashes,
        "an opt-out takes effect despite a write failure"
    );
    assert!(
        profile.issues().options.is_some(),
        "an unsaved setting needs a warning"
    );
    profile.complete(1);
    assert_eq!(
        reopen(&root).progress.next(),
        Some(2),
        "one bad directory must not break the other"
    );
}

#[test]
fn campaign_version_one_contract() {
    let root = TempDir::new(ambient_authority()).expect("isolated profile directory");
    let mut profile = reopen(&root);
    profile.complete(1);
    profile.configure(Options::default());
    let disk = reopen(&root);
    assert_eq!(disk.progress.next(), Some(2), "one win unlocks Wash Day");
    assert!(
        disk.options.flashes,
        "the launch warning must remain active"
    );
    insta::assert_snapshot!(root.read_to_string("progress.json").expect("win record"), @r#"
    {
      "version": 1,
      "value": 1
    }
    "#);
    insta::assert_snapshot!(root.read_to_string("options.json").expect("choices"), @r#"
    {
      "version": 1,
      "value": {
        "dialogue": {
          "voice": true,
          "subtitles": true
        },
        "reduced": false,
        "flashes": true,
        "music": true
      }
    }
    "#);
}

#[test]
fn campaign_rechecks_the_record_before_replacement() {
    let root = TempDir::new(ambient_authority()).expect("isolated profile directory");
    let mut older = reopen(&root);
    older.complete(1);
    let future = br#"{"version":2,"value":4}"#;
    root.write("progress.json", future)
        .expect("simulate upgrade");
    assert_eq!(
        older.complete(2),
        SaveOutcome::Protected(io::ErrorKind::InvalidData),
        "an upgraded record stays untouched while the new win stays in memory"
    );
    older.retry();
    assert_eq!(older.progress.cleared(), 2, "preserve the win in memory");
    assert!(
        older.issues().progress.is_some(),
        "warn when the disk format changes"
    );
    assert_eq!(
        root.read("progress.json").expect("read protected file"),
        future,
        "neither the win nor retry may overwrite another version"
    );
}

#[test]
fn campaign_keeps_unreadable_preferences_separate_from_wins() {
    let root = TempDir::new(ambient_authority()).expect("isolated profile directory");
    reopen(&root).complete(1);
    let broken = br#"{"version":1,"value":{"flashes":false}}"#;
    root.write("options.json", broken)
        .expect("incomplete options");
    let mut profile = reopen(&root);
    assert!(
        profile.options.flashes,
        "warn on launch if preferences are invalid"
    );
    assert_eq!(
        profile.progress.next(),
        Some(2),
        "load the existing progress"
    );
    profile.configure(Options {
        flashes: false,
        ..profile.options
    });
    assert!(!profile.options.flashes, "allow an immediate opt-out");
    assert!(
        profile.issues().options.is_some(),
        "an unsaved choice needs a warning"
    );
    assert_eq!(
        root.read("options.json").expect("read protected options"),
        broken,
        "the invalid preference file must survive"
    );
}

#[test]
fn existing_profiles_keep_choices_when_music_is_added() {
    let root = TempDir::new(ambient_authority()).expect("isolated profile directory");
    root.write(
        "options.json",
        concat!(
            r#"{"version":1,"value":{"dialogue":{"voice":false,"subtitles":true},"#,
            r#""reduced":true,"flashes":false}}"#
        ),
    )
    .expect("previous four-choice profile");
    let mut profile = reopen(&root);
    let prefs = profile.options;
    assert!(
        prefs.music,
        "old saves get the same score as a fresh install"
    );
    assert!(
        !prefs.flashes && prefs.reduced && !prefs.dialogue.voice,
        "retain every opt-out"
    );
    assert_eq!(
        profile.issues(),
        SaveIssues::default(),
        "a supported old profile loads normally"
    );
    assert_eq!(
        profile.configure(Options {
            music: false,
            ..prefs
        }),
        SaveOutcome::Saved,
        "write music choice"
    );
    assert!(
        !reopen(&root).options.music,
        "the player can silence only music"
    );
}
