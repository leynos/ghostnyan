//! Check the real page registrations as well as malformed input and multi-role records.

use std::collections::BTreeSet;

use image::{GenericImageView, RgbaImage};
use proptest::prelude::*;
use rstest::rstest;

use super::{
    super::{Cell, radio_beat, report},
    Clip,
    Reels,
    Study,
    Take,
    action,
};
use crate::play::cast::{self, Id};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]
    #[test]
    fn crop_registration_never_overflows(
        (x, y, w, h) in (any::<u32>(), any::<u32>(), any::<u32>(), any::<u32>()),
        (foot_x, foot_y) in (any::<i32>(), any::<i32>()),
        (width, height) in (1..=128_u32, 1..=128_u32),
    ) {
        let page = RgbaImage::new(width, height);
        let expected = w > 0 && h > 0
            && x.checked_add(w).is_some_and(|right| right <= width)
            && y.checked_add(h).is_some_and(|bottom| bottom <= height)
            && foot_x.unsigned_abs() <= 512
            && foot_y.unsigned_abs() <= 512;
        prop_assert_eq!(Cell(x, y, w, h, foot_x, foot_y).inside(&page), expected);
    }

    #[test]
    fn radio_envelope_stays_bounded_and_symmetric(at in -100_i32..100) {
        let beat = radio_beat(at);
        prop_assert_eq!(beat.is_some(), (0..20).contains(&at));
        if let Some(value) = beat {
            prop_assert!(value <= 5);
            prop_assert_eq!(beat, radio_beat(19 - at));
        }
    }
}

#[test]
fn radio_gesture_addresses_only_its_sender() {
    use crate::play::{
        Game,
        motion::{Accent, Frame},
    };
    let game = Game::city(18, 0, false).expect("radio mission");
    let mut frame = Frame::rest(&game.battle.sight());
    assert_eq!(
        (0..20).map(radio_beat).collect::<Vec<_>>(),
        [0, 1, 2, 3, 4, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 4, 3, 2, 1, 0]
            .map(Some)
            .to_vec(),
        "rise, peak hold and return must remain in order"
    );
    assert_eq!(radio_beat(-1), None, "no early pulse");
    assert_eq!(radio_beat(20), None, "no late pulse");
    frame.accent = Some((Accent::Radio(6), 3));
    assert_eq!(report(&frame, 6), Some(3), "sender gets radio frame");
    assert_eq!(report(&frame, 5), None, "other actor remains unchanged");
}

#[test]
fn radio_take_and_study_segment_use_six_distinct_drawings() {
    let takes = (0..6)
        .map(|tick| {
            Take::select((Clip::Rest, 0), 3, Some(tick), None)
                .expect("radio tick")
                .expect("radio drawing")
        })
        .collect::<Vec<_>>();
    assert!(
        takes.iter().all(|take| take.name == "radio"),
        "all six use radio page"
    );
    assert_eq!(
        takes.iter().map(|take| take.index).collect::<Vec<_>>(),
        (18..24).collect::<Vec<_>>(),
        "six unique frames at bearing three"
    );
    assert!(
        Take::select((Clip::Rest, 0), 3, Some(6), None).is_err(),
        "radio cannot wrap into another bearing"
    );
    for tick in 192..212 {
        let (label, take) = action(tick).expect("study action");
        assert_eq!(
            (label, take.name),
            ("RADIO", "radio"),
            "study radio segment at {tick}"
        );
    }
    let (before, reach) = action(191).expect("preceding action");
    assert_eq!(
        (before, reach.name),
        ("REACH", "reach"),
        "radio follows reaching"
    );
    let (after, recoil) = action(212).expect("following action");
    assert_eq!(
        (after, recoil.name),
        ("RECOIL", "fire"),
        "radio ends before recoil"
    );
}

#[rstest]
#[case(Cell(1, 1, 11, 9, 3, 28), true)]
#[case(Cell(0,0,12,10,-15,4),true)]
#[case(Cell(1, 1, 12, 9, 2, 4), false)]
#[case(Cell(0, 1, 11, 10, 3, 4), false)]
#[case(Cell(0, 0, 0, 1, 0, 1), false)]
#[case(Cell(u32::MAX, 0, 2, 2, 1, 2), false)]
#[case(Cell(0, 0, 1, 1, i32::MIN, 0), false)]
fn keep_the_pivot_outside_the_crop_when_airborne(#[case] cell: Cell, #[case] valid: bool) {
    let page = RgbaImage::new(12, 10);
    assert_eq!(
        cell.inside(&page),
        valid,
        "only the ink needs to fit inside the page"
    );
}

#[rstest]
#[case(Clip::Fire, 8)]
#[case(Clip::Hurt, 8)]
#[case(Clip::Reach, 6)]
#[case(Clip::Down, 11)]
#[case(Clip::Pace, 16)]
#[case(Clip::Rise, 18)]
#[case(Clip::Descend, 18)]
#[case(Clip::Rungs, 22)]
fn never_wrap_into_the_next_bearing(#[case] clip: Clip, #[case] count: u32) {
    let bearing = if matches!(clip, Clip::Rise | Clip::Rungs) {
        7
    } else {
        3
    };
    let last = Take::select((clip, count - 1), bearing, None, None).expect("last drawing");
    assert!(last.is_some(), "{clip:?} should have {count} frames");
    assert!(
        Take::select((clip, count), bearing, None, None).is_err(),
        "{clip:?} read the next bearing"
    );
}

#[rstest]
#[case(1, 20)]
#[case(21, 40)]
#[case(41, 60)]
fn every_guide_entry_can_perform(#[case] first: usize, #[case] last: usize) {
    let book = cast::roster().expect("registered cast");
    let mut pages = Reels::default();
    for id in first..=last {
        let actor = book.person(Id(id)).expect("numbered entry");
        let mut study = Study::open(actor, None, false).expect("initial duty");
        study.reels = pages;
        let mut poses = BTreeSet::new();
        for _ in 0..super::LENGTH {
            let (name, (tile, pivot)) = study.draw().expect("draw guide sample");
            let (w, h) = tile.dimensions();
            assert!(w > 0 && h > 0, "empty {name} frame for {id}");
            poses.insert((tile.offsets(), pivot));
            study.advance();
        }
        assert!(poses.len() >= 2, "entry {id} has only a still");
        pages = study.reels;
    }
}

#[rstest]
fn regular_carries_the_mission_loadout() {
    let actor = cast::roster()
        .expect("book")
        .person(Id(22))
        .expect("Regular");
    let pose = |mission| {
        let study = Study::open(actor, mission, true).expect("first manual pose");
        let (_, (sheet, _)) = study.draw().expect("loadout");
        sheet.to_image()
    };
    assert!(
        pose(None) == pose(Some(1)),
        "the title shows the first appearance"
    );
    assert!(
        pose(Some(1)) != pose(Some(2)),
        "shield and patrol need different silhouettes"
    );
    assert!(
        Study::open(actor, Some(3), false).is_err(),
        "cannot borrow a duty from a different mission"
    );
}

#[rstest]
#[case(22)]
#[case(40)]
fn manual_stills_finish_and_release_the_page(#[case] id: usize) {
    let actor = cast::roster().expect("book").person(Id(id)).expect("entry");
    let mut sample = Some(Study::open(actor, None, true).expect("manual study"));
    for _ in 0..12 {
        let study = sample.expect("one still per step");
        assert!(
            !study.playing(),
            "a manual preview must never tick on its own"
        );
        let _ = study.draw().expect("sampled pose");
        sample = study.next();
    }
    assert!(
        sample.is_none(),
        "step past the last manual pose to restore the printed figure"
    );
}

#[rstest]
#[case(Clip::Rise, 3)]
#[case(Clip::Descend, 7)]
#[case(Clip::Rungs, 3)]
#[case(Clip::Pace, u32::MAX)]
fn reject_unsupported_approach(#[case] clip: Clip, #[case] bearing: u32) {
    assert!(
        Take::select((clip, 0), bearing, None, None).is_err(),
        "{clip:?} was drawn facing {bearing}"
    );
}
