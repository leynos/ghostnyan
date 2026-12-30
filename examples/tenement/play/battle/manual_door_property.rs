//! Generate replayable manual door orders around changing AP and reserves.

use proptest::prelude::*;

use super::{Battle, District, Pos, Rejection, Spin, Turn, Utility};
use crate::play::board::{DoorAction, Side};

const STREET: Pos = Pos(7, 5, 0);
const FLAT: Pos = Pos(8, 5, 0);

fn half_turn() -> Turn { (0..4).fold(Turn::default(), |turn, _| turn.advance(Spin::Clockwise)) }

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn door_orders_preserve_replay_and_quote(
        spent_turns in 0_u8..23,
        reserve in any::<bool>(),
        requests in prop::collection::vec(any::<bool>(), 1..12),
    ) {
        let mut battle = Battle::new(District::tower(1, 0).expect("tenement"))
            .expect("deploy squad");
        battle.select(3);
        battle.record();
        battle.act(STREET).expect("approach the frontage");
        if reserve {
            battle.utility(Utility::Guard).expect("reserve reaction AP");
        }
        for _ in 0..spent_turns {
            battle.turn_in_place(half_turn());
        }
        let side = Side::between(STREET, FLAT);
        for wants_open in requests {
            let order = if wants_open {
                DoorAction::Open(side)
            } else {
                DoorAction::Close(side)
            };
            let before = battle.unit(3).expect("Indigo at the frontage");
            let before_state = battle.map.board.partitions.action(side);
            let before_count = battle.tape.as_ref().expect("recording").len();
            let expected = if before_state != Some(order) {
                Err(Rejection::Unavailable)
            } else if before.ap - before.reserve < 4 {
                Err(Rejection::Ap)
            } else {
                Ok(4)
            };
            prop_assert_eq!(battle.door_price(order), expected, "quote matches state and free AP");
            battle.operate(order).expect("apply or reject door order");
            match expected {
                Ok(cost) => {
                    let opposite = if wants_open {
                        DoorAction::Close(side)
                    } else {
                        DoorAction::Open(side)
                    };
                    prop_assert_eq!(
                        battle.unit(3).expect("Indigo after order").ap,
                        before.ap - cost,
                        "accepted door order charges exactly once"
                    );
                    prop_assert_eq!(
                        battle.map.board.partitions.action(side),
                        Some(opposite),
                        "accepted order changes the shared leaf"
                    );
                    prop_assert_eq!(
                        battle.tape.as_ref().expect("recording").len(),
                        before_count + 1,
                        "accepted order records one command"
                    );
                }
                Err(reason) => {
                    prop_assert_eq!(
                        battle.unit(3),
                        Some(before),
                        "rejected order preserves AP and reserve"
                    );
                    prop_assert_eq!(
                        battle.map.board.partitions.action(side),
                        before_state,
                        "rejected order preserves the leaf"
                    );
                    prop_assert_eq!(
                        battle.tape.as_ref().expect("recording").len(),
                        before_count,
                        "rejected order does not enter the log"
                    );
                    prop_assert_eq!(
                        battle.notice,
                        super::Notice::Denied(reason),
                        "rejected order explains its cause"
                    );
                }
            }
            let replay = battle.tape.as_ref().expect("recording").replay()
                .expect("every accepted command has a reconstructible prefix");
            prop_assert_eq!(replay.unit(3), battle.unit(3), "replay preserves AP and reserve");
            prop_assert_eq!(
                replay.map.board.partitions.action(side),
                battle.map.board.partitions.action(side),
                "replay preserves the door state"
            );
            prop_assert_eq!(&replay.seen, &battle.seen, "replay preserves player memory");
            prop_assert_eq!(replay.contacts, battle.contacts, "replay preserves defender memory");
        }
    }
}
