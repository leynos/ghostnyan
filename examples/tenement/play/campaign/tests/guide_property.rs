//! Check generated guide commands against independent row and pose models.

use proptest::prelude::*;
use winit::keyboard::{Key, NamedKey};

use super::{buttons, click, home, open};
use crate::play::{
    campaign::menu::{Guide, ROWS, adjacent, first},
    motion::Study,
};

proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(24))]
    #[test]
    fn guide_selection_and_playback_follow_commands(
        reduced in any::<bool>(),
        operations in prop::collection::vec((0_u8..4, 0_usize..4), 1..40),
    ) {
        let mut guide = Guide::open(Some(1), reduced).expect("four mission actors");
        let mut focus = 0;
        let mut mode = i32::from(!reduced);
        let mut manual_step = 0;
        for (command, row) in operations {
            match command {
                0 => {
                    guide.select(row).expect("valid mission row");
                    if row != focus && mode == 2 { mode = 0; }
                    focus = row;
                }
                1 => {
                    guide.toggle(focus, reduced).expect("sample selected row");
                    match mode {
                        0 => { mode = if reduced { 2 } else { 1 }; manual_step = 0; }
                        1 => mode = 0,
                        _ if manual_step == 11 => mode = 0,
                        _ => manual_step += 1,
                    }
                }
                2 => guide.advance(true),
                _ => {
                    guide = Guide::open(Some(1), reduced).expect("reopen mission cast");
                    focus = 0;
                    mode = i32::from(!reduced);
                    manual_step = 0;
                }
            }
            prop_assert_eq!(guide.sample.is_some(), mode != 0, "sample follows commands");
            if let Some(sample) = &guide.sample {
                let actor = *guide.entries.get(focus).expect("focused entry");
                prop_assert!(sample.shows(actor), "selected actor owns sample");
                prop_assert_eq!(sample.playing(), mode == 1, "clock mode follows commands");
                if mode == 2 {
                    let mut oracle = Study::open(actor, Some(1), true).expect("same-row oracle");
                    for _ in 0..manual_step {
                        oracle = oracle.next().expect("one of twelve manual stills");
                    }
                    let (label, (tile, pivot)) = sample.draw().expect("manual drawing");
                    let (wanted, (expected, anchor)) = oracle.draw().expect("oracle drawing");
                    prop_assert_eq!(label, wanted, "same-row pose label");
                    prop_assert_eq!(pivot, anchor, "same-row ground anchor");
                    prop_assert_eq!(tile.to_image(), expected.to_image(), "same-row pose pixels");
                }
            }
        }
    }
}

proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(8))]
    #[test]
    fn page_wheel_click_and_keys_reconcile_at_the_input_boundary(
        reduced in any::<bool>(),
        operations in prop::collection::vec((0_u8..4, 0_usize..ROWS), 1..20),
    ) {
        let home = home();
        let mut app = open(&home).expect("campaign");
        app.profile.options.reduced = reduced;
        buttons(&mut app, &[NamedKey::Enter, NamedKey::End, NamedKey::ArrowUp, NamedKey::Enter]);
        let mut expected = 0_usize;
        for (command, row) in operations {
            match command {
                0 => {
                    app.key(&Key::Named(NamedKey::ArrowDown)).expect("next row");
                    expected = (expected + 1).rem_euclid(60);
                }
                1 => {
                    app.key(&Key::Named(NamedKey::PageDown)).expect("next page");
                    expected = adjacent(expected, true, 60).unwrap_or(expected);
                }
                2 => {
                    app.scroll(true).expect("wheel to next row");
                    expected = (expected + 1).rem_euclid(60);
                }
                _ => {
                    let visible = row.min(59 - first(expected));
                    click(&mut app, (100, 200 + 104 * i32::try_from(visible).expect("row")));
                    expected = first(expected) + visible;
                }
            }
            prop_assert_eq!(app.focus, expected, "input selects modeled row");
            let guide = app.screen.guide().expect("guide remains open");
            prop_assert_eq!(guide.sample.is_some(), !reduced, "playback choice is stable");
            if let Some(sample) = &guide.sample {
                prop_assert!(sample.shows(guide.entries.get(expected).expect("expected entry")), "sample selected during input");
            }
        }
    }
}
