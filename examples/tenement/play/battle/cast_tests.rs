//! A recoverable member of the cast follows the physical cargo through combat.
use super::{Aim, Battle, District, Pos};
use crate::play::cast::Id;

fn finch(battle: &Battle) -> Vec<Pos> {
    battle
        .map
        .cast
        .visible(&battle.sight())
        .filter(|p| p.actor.id == Id(59))
        .map(|p| p.at)
        .collect()
}

#[rstest::rstest]
fn recovery_tracks_the_current_package(#[values(0, 2)] carrier: usize) {
    let mut battle = Battle::new(District::tower(16, 0).expect("Second Casting")).expect("deploy");
    let source = battle.map.cache;
    let drop = battle.unit(carrier).expect("operative").pos;
    assert_ne!(
        source, drop,
        "the drop zone must differ from the recovery point"
    );
    assert_eq!(
        finch(&battle),
        [source],
        "Finch waits at the first recovery point"
    );
    battle.select(carrier);
    battle.edit(carrier, |unit| unit.pos = source);
    battle.arrive(source);
    assert!(
        battle.unit(carrier).expect("courier").cargo,
        "carrier must have taken the objective"
    );
    assert!(
        finch(&battle).is_empty(),
        "a carried Finch cannot remain on the ground"
    );
    battle.edit(carrier, |unit| unit.pos = drop);
    battle
        .fire((4, carrier), (999, 0, 100), Aim::Snap)
        .expect("drop package");
    assert_eq!(
        finch(&battle),
        [drop],
        "Finch must reappear only beside the fallen courier"
    );
}
