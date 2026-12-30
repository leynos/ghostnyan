//! Check the gallery's fixed canvas and visible patrol travel.

use super::*;

struct Location(&'static str);

#[rstest]
fn district_examples(
    #[values(
        Location("tenement"),
        Location("yard"),
        Location("hospital"),
        Location("conservatory"),
        Location("foundry"),
        Location("exchange"),
        Location("market")
    )]
    location: Location,
) {
    let name = location.0;
    let example = crate::commands::layout(name).expect("test fixture layout");
    assert_eq!(
        example.dimensions(),
        (1440, 810),
        "{name} needs the district canvas"
    );
    let sample = |tick| imageops::crop_imm(&example.draw(tick), 512, 0, 928, 810).to_image();
    assert!(sample(0) != sample(21), "{name} must show motion indoors");
}

/// Subtract one patrol from the same map and measure its visible centre.
fn patrol_centre(
    base: &RgbaImage,
    full: &Motion,
    other: &Motion,
    tick: usize,
) -> (u128, u128, u128) {
    let mut with_patrol = base.clone();
    let mut without_patrol = base.clone();
    full.draw(&mut with_patrol, tick);
    other.draw(&mut without_patrol, tick);
    let mut sample = (0, 0, 0);
    for (x, y, pixel) in with_patrol.enumerate_pixels() {
        if pixel != without_patrol.get_pixel(x, y) {
            sample.0 += 1;
            sample.1 += u128::from(x);
            sample.2 += u128::from(y);
        }
    }
    sample
}

#[rstest]
#[case::hospital(0)]
#[case::conservatory(1)]
#[case::foundry(2)]
#[case::exchange(3)]
#[case::market(4)]
fn every_gallery_map_shows_patrol_travel_without_rain(#[case] index: usize) {
    let &(name, map) = crate::tour::LOCATIONS.get(index).expect("gallery location");
    let patrol = map
        .lines()
        .find(|line| line.starts_with("patrol "))
        .expect("gallery patrol");
    let (base, full) = assemble(map).expect("test fixture assemble");
    let (_, other) = assemble(&map.replacen(patrol, "", 1)).expect("test fixture assemble");
    let first = patrol_centre(&base, &full, &other, 0);
    let last = patrol_centre(&base, &full, &other, 32);
    assert!(
        first.0 > 100 && last.0 > 100,
        "{name} patrol must be visible at both ticks: {first:?} then {last:?}"
    );
    let x_shift = (first.1 * last.0).abs_diff(last.1 * first.0);
    let y_shift = (first.2 * last.0).abs_diff(last.2 * first.0);
    assert!(
        x_shift.max(y_shift) > 20 * first.0 * last.0,
        "{name} patrol centre must travel on screen: {first:?} then {last:?}"
    );
}
