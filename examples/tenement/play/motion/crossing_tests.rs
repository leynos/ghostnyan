//! Check floor cuts and door cues on real crossings.
use image::{GenericImageView, RgbaImage, imageops};

use super::{Clip, Frame};
use crate::play::{Game, Pos};

/// Isolate the moving body from other people and overhead bars. A wall tint
/// alone paints alpha 85, so the actor needs a substantial readable outline.
fn coverage(g: &Game, frame: &Frame) -> Option<usize> {
    let pose = frame.pose(3)?;
    if !matches!(pose.clip, Clip::Rise | Clip::Descend) {
        return None;
    }
    let mut visible = *frame;
    visible.sight.units = [None; 7];
    visible.sight.units[3] = frame.sight.unit(3);
    let (x, y) = g.camera.window.project(pose.foot.point);
    let mut screen = RgbaImage::new(1440, 810);
    g.paint_cast(&mut screen, &visible)
        .expect("draw Indigo at her real depth");
    let left = u32::try_from(x - 64).expect("climber within crop");
    let top = u32::try_from(y - 111).expect("climber within crop");
    let body = imageops::crop_imm(&screen, left, top, 128, 104);
    Some(
        body.pixels()
            .filter(|(_, _, c)| c.0.last().is_some_and(|a| *a > 164))
            .count(),
    )
}

#[test]
fn keep_indigo_visible_at_the_change_of_storey() {
    let mut g = Game::city(10, 0, false).expect("load hospital");
    g.battle.select(3);
    g.lens = crate::play::view::Lens::Close;
    g.look(g.battle.unit(3).expect("Indigo").pos)
        .expect("centre");
    let mut samples = Vec::new();
    for p in [Pos(6, 0, 1), Pos(6, 5, 0)] {
        g.execute(p).expect("traverse flight");
        while g.playback.playing() {
            g.advance().expect("next frame");
            if let Some(frame) = g.playback.current
                && let Some(count) = coverage(&g, &frame)
            {
                samples.push((g.level, count));
            }
        }
        assert_eq!(g.level, p.2, "end on the correct floor");
    }
    assert!(
        samples.len() > 48,
        "observe both directions, got {samples:?}"
    );
    assert!(
        samples.iter().all(|(_, count)| *count >= 540),
        "body disappears at the cut: {samples:?}"
    );
}

#[rstest::rstest]
#[case(1)]
#[case(5)]
fn stay_on_the_exposed_flight_until_the_last_quarter(#[case] span: i32) {
    use super::{Playback, stride::Walker};
    use crate::play::{battle::Battle, board::Partitions, district::District};
    let g = Battle::new(District::tower(1, 0).expect("tower")).expect("deploy");
    let mut play = Playback::default();
    let lower = Pos(0, 0, 0);
    let upper = Pos(0, -span, 1);
    let sight = g.sight();
    play.walk(
        Walker { sight, slot: 0 },
        &[lower, upper, lower],
        &Partitions::default(),
    );
    let floors = play
        .pending
        .iter()
        .filter_map(|frame| frame.travelling.map(|(_, floor)| floor))
        .collect::<Vec<_>>();
    let one = floors.len().midpoint(0);
    let near_top = one.div_euclid(4);
    assert_eq!(floors.get(one), Some(&1), "arrive on the upper floor");
    for tick in [one - near_top, one + near_top] {
        assert_eq!(
            floors.get(tick),
            Some(&0),
            "the lower cut must still carry the visible flight at tick {tick}"
        );
    }
}

#[test]
fn a_visible_crossing_has_a_latch_at_each_end() {
    let mut game = Game::city(1, 0, false).expect("load district");
    let entrance = Pos(8, 5, 0);
    game.battle.select(3);
    game.hover = Some(entrance);
    game.click().expect("pin doorway");
    game.click().expect("walk");
    let cues = game.playback.pending_cues().collect::<Vec<_>>();
    assert!(
        cues.ends_with(&["open", "boot", "close"]) || cues.ends_with(&["open", "heel", "close"]),
        "one door should enclose one step, heard {cues:?}"
    );
    game.skip().expect("skip");
    assert!(
        game.playback.pending_cues().next().is_none(),
        "skip must discard delayed cues"
    );
}
