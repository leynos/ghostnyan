//! Compare the actual signed changes with the expected action transitions.

use std::collections::{BTreeMap, BTreeSet};

use rstest::rstest;

use super::{ActionJoin, Eligibility, Facts, Row, changes};

const FIRST: Row = (4, 1, (3, 0, 0), 97);
const SECOND: Row = (5, 1, (3, 0, 0), 97);

/// Keep a second rifle enabled to expose a join on capability alone.
fn facts(enabled: bool, offers: impl IntoIterator<Item = Row>) -> Facts {
    let mut input = Facts {
        enabled: BTreeSet::from([(5, 1)]),
        offers: offers.into_iter().chain([SECOND]).collect(),
    };
    if enabled {
        input.enabled.insert((4, 1));
    }
    input
}

#[rstest]
#[case::arrival(facts(false, []), facts(true, [FIRST]), 1)]
#[case::withdrawal(facts(true, [FIRST]), facts(false, []), -1)]
#[case::retraction(facts(true, [FIRST]), facts(false, [FIRST]), -1)]
#[case::restoration(facts(false, [FIRST]), facts(true, [FIRST]), 1)]
#[case::cancelled_arrival(facts(true, []), facts(false, [FIRST]), 0)]
#[case::cancelled_withdrawal(facts(false, [FIRST]), facts(true, []), 0)]
#[case::unchanged(facts(true, [FIRST]), facts(true, [FIRST]), 0)]
fn equipment_and_offer_change_in_one_step(
    #[case] before: Facts,
    #[case] after: Facts,
    #[case] weight: i8,
) {
    let expected = (weight != 0)
        .then_some((FIRST, weight))
        .into_iter()
        .collect();
    assert_eq!(
        changes(&before, &after),
        expected,
        "only slot four can change"
    );
}

#[test]
fn a_new_score_replaces_the_whole_row() {
    let revised = (4, 1, (3, 0, 0), 96);
    let delta = changes(&facts(true, [FIRST]), &facts(true, [revised]));
    assert_eq!(
        delta,
        BTreeMap::from([(FIRST, -1), (revised, 1)]),
        "the stale score must leave the candidate set"
    );
}

#[test]
fn the_key_range_includes_both_payload_extremes() {
    let edge = |n| (4, 1, (n, n, n), n);
    let offers = [edge(i32::MIN), edge(i32::MAX)];
    let delta = changes(&facts(false, offers), &facts(true, offers));
    assert_eq!(
        delta,
        BTreeMap::from([(edge(i32::MIN), 1), (edge(i32::MAX), 1)]),
        "all offers for one capability must be in range"
    );
}

#[test]
fn a_missing_old_match_cannot_partially_apply_a_step() {
    let before = facts(true, [FIRST]);
    let after = Facts::default();
    let mut active = BTreeSet::from([FIRST]);
    let mut join = Eligibility::new().expect("construct the in-memory join");
    let result = join.update(&before, &after, &mut active);
    assert!(
        result.is_err(),
        "the missing slot five match must be detected"
    );
    assert_eq!(
        active,
        BTreeSet::from([FIRST]),
        "retain the complete old output"
    );
}
