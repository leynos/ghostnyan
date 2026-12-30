//! Cross-check both platform evaluators on the same ordered histories.

use std::collections::BTreeSet;

use proptest::prelude::*;

use super::{ActionJoin, Facts, FireControl, direct, incremental};

/// Two actors can independently gain or lose a weapon while keeping an offer.
fn facts(equipment: u8, proposals: u8) -> Facts {
    let mut input = Facts::default();
    for (index, actor, action) in [(0, 4, 1), (1, 4, 2), (2, 5, 1), (3, 5, 2)] {
        let key = (actor, action);
        if equipment & (1 << index) != 0 {
            input.enabled.insert(key);
        }
        if proposals & (1 << index) != 0 {
            input.offers.insert((actor, action, (2, 3, 0), 7));
            input.offers.insert((actor, action, (4, 5, 1), 8));
        }
    }
    input
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn equipment_changes_preserve_every_actors_candidates(
        changes in prop::collection::vec((0_u8..16, 0_u8..16), 2..18)
    ) {
        let mut circuit = incremental::Eligibility::new().expect("open DBSP join");
        let mut direct = direct::Eligibility::new().expect("open direct join");
        let mut before = Facts::default();
        let (mut delta, mut batch) = (BTreeSet::new(), BTreeSet::new());
        for (equipment, proposals) in changes {
            let after = facts(equipment, proposals);
            circuit.update(&before, &after, &mut delta).expect("step DBSP join");
            direct.update(&before, &after, &mut batch).expect("apply direct join");
            prop_assert_eq!(&delta, &batch, "equipment {}, proposals {}", equipment, proposals);
            before = after;
        }
    }

    #[test]
    fn successive_hits_and_misses_match(
        shots in prop::collection::vec((0..50, 0..20, 0..10, 0..=100, 0..100), 2..18)
    ) {
        let circuit = incremental::Ballistics::new().expect("open DBSP fire control");
        let direct = direct::Ballistics::new().expect("open direct fire control");
        for shot in shots {
            let actual = circuit.resolve(shot).expect("step firing circuit");
            let expected = direct.resolve(shot).expect("apply direct fire control");
            prop_assert_eq!(actual, expected, "different damage for {:?}", shot);
        }
    }
}
