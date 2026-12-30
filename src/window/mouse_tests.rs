//! Exercise native mouse events against the keyboard path on the same map.

use image::GenericImageView;
use rstest::rstest;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase};

use super::{Key, NamedKey, Presentation, play::Game};

fn scene() -> Presentation {
    Presentation::Game(Box::new(Game::city(1, 0, false).expect("load tenement")))
}

fn strip(scene: &mut Presentation, at: (u32, u32)) -> image::RgbaImage {
    scene
        .draw(0, false)
        .expect("render the panel")
        .view(at.0, at.1, 350, 30)
        .to_image()
}

#[test]
fn thumb_buttons_match_the_page_keys_on_press_only() {
    let mut mouse = scene();
    let mut keyboard = scene();
    let at = (560, 38);
    for (button, key) in [
        (MouseButton::Forward, NamedKey::PageUp),
        (MouseButton::Back, NamedKey::PageDown),
    ] {
        let before = strip(&mut keyboard, at);
        keyboard
            .keyboard(&Key::Named(key), &mut false)
            .expect("inspect storey");
        let expected = strip(&mut keyboard, at);
        assert!(before != expected, "the floor indicator has to change");
        mouse
            .gestures(button, ElementState::Pressed, Some((900, 188)))
            .expect("handle thumb button");
        assert!(
            strip(&mut mouse, at) == expected,
            "{button:?} should match {key:?}"
        );
        mouse
            .gestures(button, ElementState::Released, Some((900, 188)))
            .expect("handle thumb button");
        assert!(
            strip(&mut mouse, at) == expected,
            "a release cannot repeat the action"
        );
    }
}

#[test]
fn wheel_reverses_the_weapon_cycle() {
    let mut mouse = scene();
    let mut keyboard = scene();
    let at = (452, 842);
    let original = strip(&mut keyboard, at);
    keyboard
        .keyboard(&Key::Character("p".into()), &mut false)
        .expect("change output");
    let next = strip(&mut keyboard, at);
    assert!(
        original != next,
        "the weapon panel must show the next output"
    );
    mouse
        .wheel(&MouseScrollDelta::LineDelta(0.0, -1.0))
        .expect("wheel down");
    assert!(
        strip(&mut mouse, at) == next,
        "wheel down should advance like P"
    );
    mouse
        .wheel(&MouseScrollDelta::LineDelta(1.0, 0.0))
        .expect("horizontal wheel");
    assert!(
        strip(&mut mouse, at) == next,
        "horizontal travel is ignored"
    );
    mouse
        .wheel(&MouseScrollDelta::LineDelta(0.0, 1.0))
        .expect("wheel up");
    assert!(
        strip(&mut mouse, at) == original,
        "wheel up must undo one detent"
    );
}

#[rstest]
#[case::cancel(TouchPhase::Cancelled)]
#[case::end(TouchPhase::Ended)]
#[case::new_gesture(TouchPhase::Started)]
fn two_partial_gestures_do_not_combine(#[case] phase: TouchPhase) {
    let mut mouse = scene();
    let at = (452, 842);
    let original = strip(&mut mouse, at);
    let half = MouseScrollDelta::LineDelta(0.0, -0.5);
    mouse
        .scroll(&half, TouchPhase::Started)
        .expect("start gesture");
    let y = if phase == TouchPhase::Cancelled {
        -1.0
    } else {
        0.0
    };
    mouse
        .scroll(&MouseScrollDelta::LineDelta(0.0, y), phase)
        .expect("finish gesture");
    mouse.scroll(&half, TouchPhase::Moved).expect("move wheel");
    assert!(
        strip(&mut mouse, at) == original,
        "{phase:?} ends partial travel"
    );
    mouse
        .scroll(&half, TouchPhase::Moved)
        .expect("move wheel again");
    assert!(
        strip(&mut mouse, at) != original,
        "the new gesture still scrolls"
    );
}
