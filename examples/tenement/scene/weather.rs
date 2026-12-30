//! Restrict animated rain to the exposed width of the selected district.
use image::RgbaImage;

/// Stagger thin, cool highlights across the exposed street.
pub(super) fn rain(image: &mut RgbaImage, tick: usize, width: u32) {
    let phase = u32::try_from(tick.rem_euclid(512)).unwrap_or_default();
    let height = image.height();
    let drops = if width == 512 { 470 } else { width.min(2400) };
    for i in 0..drops {
        let x = (i * 173 + i * i * 13 + phase * 3).rem_euclid(width);
        let y = (i * 97 + i * i * 7 + phase * 29).rem_euclid(height);
        for j in 0..5 {
            if let Some(pixel) = image.get_pixel_mut_checked(x + u32::from(j >= 3), y + j) {
                pixel
                    .0
                    .iter_mut()
                    .take(3)
                    .for_each(|channel| *channel = channel.saturating_add(28));
            }
        }
    }
}

#[test]
fn weather_spans_the_expanded_camera_but_respects_shelter() {
    let scene = |weather: &str| {
        super::Scene::parse(&format!("@district{weather}\n@night 0 0 0\ng.slab 0 0 0"))
    };
    let exterior = scene(" exposed").expect("load scene");
    let interior = scene(" dry").expect("load scene");
    let roof = interior.draw(0);
    assert!(roof == interior.draw(1), "no rain in a covered venue");
    let street = exterior.draw(0);
    assert!(
        street
            .enumerate_pixels()
            .any(|(x, y, p)| x > 1100 && p != roof.get_pixel(x, y)),
        "rain reaches the right edge"
    );
}
