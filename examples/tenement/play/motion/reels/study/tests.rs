//! Check the real page registrations as well as malformed input and multi-role records.

use std::collections::BTreeSet;

use image::{GenericImageView, RgbaImage};
use rstest::rstest;

use super::{super::Cell, Clip, Reels, Study, Take};
use crate::play::cast::{self, Id};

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
