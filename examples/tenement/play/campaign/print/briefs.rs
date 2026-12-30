//! Short campaign leads, paired with a piece of scenery from each operation.
//! Objectives and deadlines are printed separately from these story lines.

use super::{Result, STAGES};

pub(super) struct Brief {
    pub exhibit: &'static str,
    pub lines: [&'static str; 2],
}

/// Keep authored line breaks in the narrow column next to the live floor.
const fn dispatch(exhibit: &'static str, first: &'static str, second: &'static str) -> Brief {
    Brief {
        exhibit,
        lines: [first, second],
    }
}

/// Fetch the same record for both screens, e.g. mission 1 shows the Helios van.
pub(super) fn mission(id: usize) -> Result<&'static Brief> {
    id.checked_sub(1)
        .and_then(|i| BRIEFS.get(i))
        .ok_or_else(|| "missing campaign briefing".into())
}

const BRIEFS: [Brief; STAGES] = [
    dispatch(
        "riot",
        "Mrs Ortiz keeps rent receipts in a tin.",
        "Helios sent a van for the register.",
    ),
    dispatch(
        "slideunit",
        "Helios says the tower is empty.",
        "Count the sheets on the washing lines.",
    ),
    dispatch(
        "springboard",
        "The tenants hid copies in the lockers.",
        "Someone just ordered the pool refilled.",
    ),
    dispatch(
        "longfountain",
        "312 families. One forwarding address.",
        "The department store closed years ago.",
    ),
    dispatch(
        "baskets",
        "Three nights on the sorting belt.",
        "One red bag bound for the shredder.",
    ),
    dispatch(
        "court",
        "Every appeal bears the same signature.",
        "The judge retired six years ago.",
    ),
    dispatch(
        "instruments",
        "The court index has a hole in it.",
        "The exchange kept the last call.",
    ),
    dispatch(
        "bandstand",
        "The gig is off. The stage is live.",
        "Give the pirate station its next story.",
    ),
    dispatch(
        "bellmetal",
        "One last coach waits by the bell.",
        "Its driver went looking for families.",
    ),
    dispatch(
        "rotor",
        "A doctor signed the evacuation order.",
        "She's been in theatre all night.",
    ),
    dispatch(
        "sedan",
        "Helios sealed the street entrance.",
        "The power unit is still in the van.",
    ),
    dispatch(
        "carriage",
        "A trolley logged the tunnel depth",
        "before the first flood.",
    ),
    dispatch(
        "gaswheel",
        "Someone reversed the pumps.",
        "Ada has held the gate for nine hours.",
    ),
    dispatch(
        "gasholder",
        "Helios recalled the night shift.",
        "Two loaders still answer to their names.",
    ),
    dispatch(
        "grapple",
        "Finch went through the scrap press.",
        "His memory core is still calling Ada.",
    ),
    dispatch(
        "ladlebowl",
        "The foundry kept the municipal mould.",
        "Finch gets a new chassis tonight.",
    ),
    dispatch(
        "rig",
        "The well leases list the same blocks",
        "as the eviction orders. Prove it.",
    ),
    dispatch(
        "conservatory",
        "The garden kept the original surveys.",
        "An empty lot shouldn't have roots.",
    ),
    dispatch(
        "skeleton",
        "Helios says the wing never stood.",
        "The model of it hangs in the gallery.",
    ),
    dispatch(
        "palace",
        "The newsreel shows who owns the docks.",
        "There's one good run left in the film.",
    ),
    dispatch(
        "wheelride",
        "The pier electrician knows the hiding",
        "place. She's stuck on the big wheel.",
    ),
    dispatch(
        "markettent",
        "The charter is in cold storage.",
        "So is the clinic's last insulin.",
    ),
    dispatch(
        "tram",
        "The charter gives us a public path.",
        "The tram office still has to honour it.",
    ),
    dispatch(
        "traction",
        "One rail dispatcher still works free.",
        "She tracked the missing furniture.",
    ),
    dispatch(
        "drawarm",
        "The bridge is up. The freight is due.",
        "The last car holds the workers' tools.",
    ),
    dispatch(
        "scoreboard",
        "Hundreds sleep under the grandstand.",
        "Helios calls it voluntary departure.",
    ),
    dispatch(
        "crane",
        "Whole flats boxed up in the yard.",
        "Even the curtains have stock numbers.",
    ),
    dispatch(
        "ferryboat",
        "The witnesses need a ride to dry dock.",
        "The captain says she'll wait.",
    ),
    dispatch(
        "linerstair",
        "At midnight the city goes on record",
        "as empty. Mrs Ortiz brought the tin.",
    ),
];

#[cfg(test)]
mod tests {
    //! Test the type against the slanted frame before accepting a new line.
    use super::*;
    use crate::play::{district::venue, hud::Fonts};

    #[test]
    fn mission_select_illustrates_the_right_district() {
        let mut districts = include_str!("../../sections").split("\n\n");
        for brief in &BRIEFS {
            let p = format!("p.{}", brief.exhibit);
            let district = districts.next().expect("one section per operation");
            let mut exhibits = district.lines().filter_map(|line| {
                let (stamp, _) = line.split_once(' ')?;
                stamp.trim_start_matches(['+', '-']).split('@').next()
            });
            assert!(
                exhibits.any(|stamp| stamp == p),
                "selection art {p} must belong to its location"
            );
        }
    }

    #[test]
    fn copy_fits_the_cut() {
        let fonts = Fonts::new().expect("menu lettering");
        for (row, brief) in BRIEFS.iter().enumerate() {
            let map = venue(row + 1).expect("matching campaign index");
            for line in brief.lines {
                assert!(
                    fonts.width(25, line) < 630,
                    "story runs into the image on {}: {line}",
                    map.name
                );
            }
            let order = super::super::field::collection(map.item);
            assert!(
                fonts.width(26, &order) < 441,
                "objective overflows on {}: {order}",
                map.name
            );
        }
    }
}
