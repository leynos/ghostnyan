//! Check the exported pieces, grid joins and moving occlusion without rain.

use rstest::rstest;

use super::*;

#[rstest]
fn continuous_floor(#[values("plank", "asphalt")] name: &str) -> Result<()> {
    let (base, motion) = assemble(&format!("@district\n{name} -4 -4 0 4 8\n{name} 0 -4 0 4 8"))?;
    let sample = imageops::crop_imm(&motion.depth, 550, 330, 260, 100);
    assert!(
        sample.to_image().pixels().all(|&Luma([index])| index > 0),
        "{name} must cover the seams across the world origin"
    );
    assert_eq!(
        base.dimensions(),
        (1440, 810),
        "keep the projection centred"
    );
    Ok(())
}

#[test]
fn shared_endpoints() -> Result<()> {
    let start = Cell { x: 0, y: 0, z: 0 };
    let (x, y) = start.centre();
    let wall = sprite(&mut Atlas::new(), ("brick", 0))?.dimensions();
    assert_eq!(
        Cell { x: 2, ..start }.centre(),
        (x + i64::from(wall.0), y + i64::from(wall.1) - 192),
        "the next bay must meet the lower wall edge"
    );
    let flight = sprite(&mut Atlas::new(), ("stairs", 0))?.dimensions();
    assert_eq!(
        Cell {
            y: -4,
            z: 1,
            ..start
        }
        .centre(),
        (x + i64::from(flight.0) - 56, y - i64::from(flight.1) + 28),
        "the last stair must meet the upper landing"
    );
    Ok(())
}

#[rstest]
fn rejected(
    #[values(
        "",
        "block 0 0 0",
        "patrol 0 0 0 13 5",
        "case 0 0 0 0 4",
        "deck 0 0 70",
        "forward 0 0 0"
    )]
    placement: &str,
) {
    assert!(
        assemble(&format!("@district\n{placement}")).is_err(),
        "invalid district placement {placement:?} must fail"
    );
}

#[rstest]
fn action_changes_pixels(
    #[values("patrol", "recon", "ascend", "scope", "signal", "lift")] key: &str,
) -> Result<()> {
    let (base, motion) = assemble(&format!("@district\n{key} 0 0 0"))?;
    let render = |tick| {
        let mut out = base.clone();
        motion.draw(&mut out, tick);
        out
    };
    let first = render(0);
    assert!(
        first != render(7),
        "{key} must animate independently of rain"
    );
    assert!(
        first == render(480),
        "{key} must return to its initial pose"
    );
    Ok(())
}

#[test]
fn rail_occludes_only_the_bars() -> Result<()> {
    let render = |pieces: &str| -> Result<_> {
        let (mut out, motion) = assemble(&format!("@district\n{pieces}"))?;
        motion.draw(&mut out, 0);
        Ok(out)
    };
    let front = render("guard 0 0 0\nrail 0 1 0")?;
    let back = render("rail 0 1 0\nguard 0 0 0")?;
    let rail = render("rail 0 1 0")?;
    assert!(
        front != back,
        "moving the rail behind the guard must reveal the uniform"
    );
    assert!(
        front != rail,
        "the guard must remain visible between the bars"
    );
    Ok(())
}

#[rstest]
fn district_examples(#[values("tenement", "yard")] name: &str) -> Result<()> {
    let example = crate::layout(name)?;
    assert_eq!(
        example.dimensions(),
        (1440, 810),
        "{name} needs the district canvas"
    );
    let sample = |tick| imageops::crop_imm(&example.draw(tick), 512, 0, 928, 810).to_image();
    assert!(sample(0) != sample(21), "{name} must show motion indoors");
    Ok(())
}
