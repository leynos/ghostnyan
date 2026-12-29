//! Exercise the published book, page boundaries and rejected identities.

use std::collections::BTreeSet;

use image::GenericImageView;
use rstest::rstest;

use super::{Id, Portraits, Roster, roster};

#[rstest]
#[case(1,"Luz «La Lista» Mercado",[1,1])]
#[case(19,"Longshore Lou",[4,3])]
#[case(20,"The Last Word",[2,2])]
#[case(21,"Jackknife",[1,1])]
#[case(40,"Bandstand",[3,3])]
#[case(41,"Desmond Reid",[1,1])]
#[case(50,"Val Mercer",[1,1])]
#[case(60,"Pip",[1,1])]
fn index_has_the_deployed_footprints(
    #[case] number: usize,
    #[case] name: &str,
    #[case] span: [u8; 2],
) {
    let guide = roster().expect("registered guide");
    let actor = guide.person(Id(number)).expect("printed number");
    assert_eq!(actor.name, name, "identity at {number}");
    assert_eq!(actor.span, span, "ground required for {name}");
}

#[rstest]
#[case::baths(7, "Floodlight Singh", "forces him")]
#[case::registry(10, "Albion Quill, acting registrar", "his own")]
fn field_card_matches_the_character(
    #[case] number: usize,
    #[case] name: &str,
    #[case] phrase: &str,
) {
    let guide = roster().expect("registered guide");
    let actor = guide.person(Id(number)).expect("printed number");
    assert_eq!(actor.name, name, "name on card {number}");
    assert!(
        actor.look.contains("He ") && actor.look.contains(phrase),
        "{name} should use he/him pronouns throughout the biography: {}",
        actor.look
    );
}

#[rstest]
fn plates_and_pivot_positions_cover_the_whole_book() {
    let guide = roster().expect("registered guide");
    let mut pages = Portraits::default();
    let mut frames = BTreeSet::new();
    for actor in &guide.people {
        let picture = pages.portrait(actor.id).expect("embedded portrait");
        assert!(
            picture.pixels().any(|(_, _, p)| p.0.last() == Some(&255)),
            "{} has visible ink",
            actor.name
        );
        assert!(
            frames.insert(actor.frame),
            "{} has its own crop",
            actor.name
        );
        let sprite = actor.figure().expect("playing piece");
        let [x, y] = actor.pivot;
        let width = i32::try_from(sprite.width()).expect("small width");
        let height = i32::try_from(sprite.height()).expect("small height");
        assert!(
            (1..width).contains(&x),
            "{} has a centred anchor",
            actor.name
        );
        let reach = 14 * actor.span.into_iter().map(i32::from).sum::<i32>();
        assert!(
            (height - reach..=height + 54).contains(&y),
            "{} must be supported or airborne",
            actor.name
        );
    }
    let bandstand = guide.person(Id(40)).expect("radar");
    let pip = guide.person(Id(60)).expect("courier");
    assert!(
        bandstand.figure().expect("radar").height() > 7 * pip.figure().expect("courier").height(),
        "a command platform cannot be scaled to a luggage bot's cell"
    );
}

#[rstest]
#[case(0)]
#[case(61)]
#[case(usize::MAX)]
fn invalid_identity_cannot_alias_a_neighbour(#[case] key: usize) {
    let id = Id(key);
    let guide = roster().expect("registered guide");
    assert!(guide.person(id).is_err(), "reject actor {key}");
    assert!(
        Portraits::default().portrait(id).is_err(),
        "reject picture {key}"
    );
    assert!(guide.stage(key).is_err(), "reject mission {key}");
}

#[rstest]
#[case("identity")]
#[case("assignment")]
#[case("membership")]
#[case("support")]
#[case("narrow crane")]
#[case("oversized platform")]
fn reject_a_damaged_book(#[case] fault: &str) {
    let mut book: serde_json::Value =
        serde_json::from_str(include_str!("art/guide.json")).expect("master data");
    let (pointer, value) = match fault {
        "identity" => ("/people/41/i", 41),
        "assignment" => ("/stages/0/1", 41),
        "membership" => ("/stages/0/2", 61),
        "narrow crane" => ("/people/18/span/0", 3),
        "oversized platform" => ("/people/39/span/0", 4),
        _ => ("/people/39/span/0", 0),
    };
    *book.pointer_mut(pointer).expect("fixture position") = value.into();
    assert!(
        Roster::checked(&book.to_string()).is_err(),
        "invalid {fault} must not be exposed"
    );
}

#[rstest]
fn ordered_mission_membership_is_reciprocal() {
    let guide = roster().expect("registered guide");
    assert_eq!(
        guide.stage(1).expect("tenement"),
        [Id(41), Id(42), Id(21), Id(22)],
        "printed opener"
    );
    assert_eq!(
        guide.appearances(Id(42)).collect::<Vec<_>>(),
        [1, 29],
        "Carmen returns at the hearing"
    );
    assert_eq!(
        guide.appearances(Id(40)).collect::<Vec<_>>(),
        [26],
        "Bandstand belongs in the stadium"
    );
    assert_eq!(
        guide.stages.iter().map(Vec::len).sum::<usize>(),
        107,
        "all guide appearances"
    );
}
