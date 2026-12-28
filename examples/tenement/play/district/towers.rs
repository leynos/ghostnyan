//! Interpret Voxel Forge sections in the same coordinate system as orders.
use std::fmt::Write as _;

use super::{Board, Cells, District, EXIT, Pos, SWITCH};
use crate::{Result, scene::rectangle};

const ROWS: usize = 3 * 21;

/// Match each stair to the tread material and leave wide ceremonial flights open.
const fn flight(id: usize, floor: i32) -> (&'static str, Option<&'static str>) {
    match id {
        6 | 9 => ("a.stone", None),
        19 if floor == 0 => ("a.marble", Some("n.marble")),
        4 if floor == 0 => ("a.glass", Some("n.glass")),
        4 | 19 | 23 => ("a.stone", Some("n.brass")),
        3 | 10 | 12 => ("a.tile", Some("n.silver")),
        26 if floor == 0 => ("a.concrete", None),
        2 | 11 | 26 => ("a.concrete", Some("n.silver")),
        29 if floor == 0 => ("a.iron", Some("n.brass")),
        20 | 29 => ("a.carpet", Some("n.brass")),
        5 | 13..=17 | 24 | 27 => ("a.signal", Some("n.brass")),
        _ => ("a.iron", Some("n.silver")),
    }
}

/// Keep the next landing above a cut. A temporary lip closes a cut through a slab.
fn cutaway(stamp: &str, relative: i32) -> Option<&str> {
    match (material(stamp), relative) {
        ("p.pagodaroof" | "p.pergola", ..=-1) | ("p.skeleton" | "p.suspension", ..=-2) => {
            return None;
        }
        _ => (),
    }
    match relative {
        ..=0 => (!stamp.starts_with(':')).then(|| stamp.trim_start_matches('+')),
        1 => stamp.strip_prefix(['+', ':']),
        _ => None,
    }
}

/// Compare materials independently of mirroring, landing cuts and footprint.
fn material(key: &str) -> &str {
    key.split_once('@')
        .map_or(key, |(name, _)| name)
        .trim_start_matches(['+', '-'])
}

/// Hold the markers that can only be resolved once the grid is complete.
#[derive(Default)]
struct Markers {
    posts: std::collections::BTreeMap<u8, Pos>,
    shafts: Cells,
    rises: Vec<(Pos, u8)>,
}

impl Markers {
    /// Reject repeated numbers before one unit can displace another.
    fn record(&mut self, p: Pos, key: u8) -> Result<()> {
        match key {
            b'1'..=b'6' => {
                if self.posts.insert(key, p).is_some() {
                    return Err("duplicate post".into());
                }
            }
            b'^' => {
                self.shafts.insert(p);
            }
            b'S' | b'H' => self.rises.push((p, key)),
            _ => (),
        }
        Ok(())
    }
}

impl District {
    /// Load the expanded operation, e.g. the first registry is on the roof.
    pub(in crate::play) fn tower(id: usize, seed: u32) -> Result<Self> {
        let mut map = Self::generate(id, seed)?;
        map.expanded = true;
        map.extra = 0;
        map.board = Board::default();
        map.stamps.clear();
        map.cache = Pos(4, -7, 2);
        let index = id.checked_sub(1).ok_or("missing stage")?;
        let section = include_str!("../sections")
            .split("\n\n")
            .nth(index)
            .ok_or("missing sections")?;
        map.sculpt(section)?;
        map.stamp("d.ice", SWITCH);
        map.stamp("d.warm", EXIT);
        map.stamp("d.warm", map.cache);
        map.validate()?;
        Ok(map)
    }

    /// Read occupancy before adding links, which require both ends to be present.
    fn sculpt(&mut self, section: &'static str) -> Result<()> {
        let mut lines = section.lines();
        self.load_grid(&mut lines)?;
        for line in lines {
            let (key, [x, y, z, width, height]) = rectangle(line)?;
            let piece = if key == "service" {
                self.service(Pos(x, y, z))?
            } else {
                key
            };
            self.stamps.push((piece, Pos(x, y, z), width, height));
        }
        Ok(())
    }

    /// Accept a link only when its entire run has reserved space and headroom.
    fn load_grid(&mut self, lines: &mut std::str::Lines<'_>) -> Result<()> {
        let mut markers = Markers::default();
        for row in 0..ROWS {
            let n = i32::try_from(row)?;
            let line = lines.next().ok_or("missing voxel row")?;
            if line.len() != 29 {
                return Err("wrong voxel row length".into());
            }
            for (column, key) in line.bytes().enumerate() {
                let p = Pos(
                    i32::try_from(column)? - 14,
                    n.rem_euclid(21) - 10,
                    n.div_euclid(21),
                );
                self.tile(p, key)?;
                markers.record(p, key)?;
            }
        }
        let Markers {
            posts,
            mut shafts,
            rises,
        } = markers;
        let [onyx, silver, copper, indigo, guard, shield]: [Pos; 6] = posts
            .into_values()
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|_| "missing deployment")?;
        self.crew = [onyx, silver, copper, indigo];
        self.watch = [guard, shield];
        for (p, key) in rises {
            self.rise(p, key, &mut shafts)?;
        }
        if !shafts.is_empty() || self.board.links.len() != 8 {
            return Err("unmatched shafts or landings".into());
        }
        Ok(())
    }

    fn service(&self, Pos(x, y, z): Pos) -> Result<&'static str> {
        let utility = ["genbox", "ducts", "caged", "vents"];
        let slot = usize::try_from((x + 3 * y + z).rem_euclid(4))?;
        let variant = usize::try_from(self.seed)?.wrapping_add(self.id + slot);
        utility
            .get(variant.rem_euclid(utility.len()))
            .copied()
            .ok_or_else(|| "service cabinet".into())
    }

    fn tile(&mut self, p: Pos, key: u8) -> Result<()> {
        match key {
            b'1'..=b'6'
                if p.2 != 0 || [EXIT, SWITCH, Pos(-5, 2, 0), Pos(-2, -2, 0)].contains(&p) =>
            {
                return Err("expected an unoccupied ground post".into());
            }
            b'.' | b'H' | b'S' | b'1'..=b'6' => {
                self.board.floor.insert(p);
            }
            b'#' | b'^' => {
                self.board.cover.insert(p);
            }
            b'-' => (),
            _ => return Err("unknown voxel material".into()),
        }
        Ok(())
    }

    fn rise(&mut self, p: Pos, key: u8, shafts: &mut Cells) -> Result<()> {
        let Pos(x, y, z) = p;
        let stairs = key == b'S';
        let top = Pos(x, y - if stairs { 5 } else { 1 }, z + 1);
        for row in top.1 + 1..=y {
            let ceiling = Pos(x, row, z + 1);
            let blocked =
                self.board.floor.contains(&ceiling) || self.board.cover.contains(&ceiling);
            if blocked || (row != y && !shafts.remove(&Pos(x, row, z))) {
                return Err(format!("obstructed shaft above {p:?}").into());
            }
        }
        self.board.link(p, top)?;
        if stairs {
            let (tread, handrail) = flight(self.id, p.2);
            self.stamp(tread, Pos(x, y - 1, z));
            if let Some(rail) = handrail {
                self.stamp(rail, Pos(x, y - 1, z));
            }
        } else {
            self.stamp("t.ladder", p);
        }
        self.stamp("t.cap", Pos(top.0, top.1, z));
        self.stamp("d.warm", p);
        self.stamp("d.ice", top);
        Ok(())
    }

    /// Isolate one storey, e.g. a roof inspection hides street actors and props.
    pub(in crate::play) fn slice(&self, origin: Pos) -> Result<String> {
        let weather = match self.id {
            1 | 8 | 9 | 14 | 15 | 17 | 21..=26 | 28 => " exposed",
            _ => " dry",
        };
        let mut text = format!(
            "@district{weather}\n@night 0 0 0\n@origin {} {} 0\n",
            origin.0, origin.1
        );
        for &(key, Pos(x, y, z), width, height) in &self.stamps {
            if let Some(name) = cutaway(key, z - origin.2) {
                writeln!(
                    text,
                    "{name} {} {} {} {width} {height}",
                    x - origin.0,
                    y - origin.1,
                    z - origin.2
                )?;
            }
        }
        Ok(text)
    }
}

#[cfg(test)]
mod tests {
    //! A landmark has a unique venue, mass, and usable neighbouring floor space.
    use super::*;

    #[rstest::rstest]
    #[case(".", "missing deployment")]
    #[case("2", "duplicate post")]
    fn deployment_numbers_are_mandatory(#[case] edit: &str, #[case] message: &str) {
        let section = include_str!("../sections")
            .split("\n\n")
            .next()
            .expect("missing site");
        let mut map = District::generate(1, 0).expect("generate compact map");
        map.board = Board::default();
        map.load_grid(&mut section.lines()).expect("load geometry");
        let altered = section.replacen('1', edit, 1);
        map.board = Board::default();
        let error = map
            .load_grid(&mut altered.lines())
            .expect_err("a post is missing");
        assert_eq!(error.to_string(), message, "diagnose the invalid post");
    }

    #[test]
    fn landing_caps_are_local_to_the_cut() {
        assert_eq!(cutaway("+g.tread", 1), Some("g.tread"), "show next landing");
        assert_eq!(
            cutaway("+g.tread", 2),
            None,
            "do not expose the roof above a street"
        );
        assert_eq!(
            cutaway(":-e.plinth", 1),
            Some("-e.plinth"),
            "cap the temporary edge"
        );
        assert_eq!(
            cutaway(":-e.plinth", 0),
            None,
            "no lip across a walkable floor"
        );
    }

    #[rstest::rstest]
    #[case("p.pagodaroof", 0)]
    #[case("-p.pergola", 0)]
    #[case("+-p.pergola@5x4", 0)]
    #[case("p.skeleton", -1)]
    #[case("p.suspension", -1)]
    fn remove_overhead_art_at_its_top_floor(#[case] stamp: &str, #[case] last: i32) {
        assert_eq!(
            cutaway(stamp, last),
            Some(stamp.trim_start_matches('+')),
            "keep the exhibit visible in its hall"
        );
        assert_eq!(cutaway(stamp, last - 1), None, "uncover the upper gallery");
        assert_eq!(
            cutaway("p.iron", last - 1),
            Some("p.iron"),
            "retain the supporting columns"
        );
    }

    #[rstest::rstest]
    #[case(1..=5)]
    #[case(6..=10)]
    #[case(11..=15)]
    #[case(16..=20)]
    #[case(21..=25)]
    #[case(26..=29)]
    fn sightlines_to_climbs(#[case] stages: std::ops::RangeInclusive<usize>) {
        let mut obstructions = Vec::new();
        for id in stages {
            let mut map = District::tower(id, 0).expect("generate expanded map");
            // The sloped handrail should hide boots at its posts. Test for
            // accidental obstructions from the surrounding architecture.
            map.stamps.retain(|(key, ..)| !key.starts_with("n."));
            for (&p, &q) in &map.board.links {
                if p.2 >= q.2 {
                    continue;
                }
                let view = map
                    .slice(Pos(p.0 + 5, p.1 - 5, p.2))
                    .expect("cut the floor");
                let (_, scene) =
                    crate::district::assemble_at(&view, (544, 452)).expect("assemble map section");
                let stairs = p.planar(q) > 1;
                if scene.climb_obstructions(stairs) > 0 {
                    let blocked =
                        crate::district::climb_blockers(&view, stairs).expect("check landing");
                    obstructions.push((id, p, blocked));
                }
            }
        }
        assert!(
            obstructions.is_empty(),
            "blocked by foreground scenery (stage, foot, samples): {obstructions:?}"
        );
    }

    #[test]
    fn every_mission_has_its_own_landmark() {
        let mut stages = Vec::new();
        for id in 1..=29 {
            stages.push(District::tower(id, 0).expect("generate expanded map"));
        }
        for stage in &stages {
            let is_unique = |name: &str| {
                stages
                    .iter()
                    .filter(|s| s.stamps.iter().any(|v| material(v.0) == material(name)))
                    .count()
                    == 1
            };
            let mut scenic = stage
                .stamps
                .iter()
                .filter(|(key, ..)| material(key).starts_with("p."));
            assert!(
                scenic.any(|(name, p, ..)| { stage.board.cover.contains(p) && is_unique(name) }),
                "stage {} needs reserved space for distinctive scenery",
                stage.id
            );
        }
    }
}

#[cfg(test)]
mod properties {
    //! Corrupt one interior cell without changing either valid landing.

    use proptest::prelude::*;

    use super::{Board, District};

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(64))]
        #[test]
        fn a_link_cannot_tunnel_through_a_new_floor(
            stage in 1..=29_usize,
            upper in 0..2_usize,
            step in 0..5_usize,
            roof in any::<bool>(),
        ) {
            let original = include_str!("../sections").split("\n\n").nth(stage - 1)
                .expect("shipped site");
            let mut site = District::generate(stage, 0).expect("known district");
            site.board = Board::default();
            site.load_grid(&mut original.lines()).expect("unmodified section must be valid");
            let base = upper * 21 * 30;
            let area = original.get(base..base + 21 * 30).expect("storey");
            let foot = base + area.find('S').expect("stair");
            let mut edited = original.to_owned();
            let position = if roof { foot + 30 * (21 - step) } else { foot - 30 * step.max(1) };
            let expected = if roof { &b'-' } else { &b'^' };
            prop_assert_eq!(original.as_bytes().get(position), Some(expected));
            edited.replace_range(position..=position, ".");
            site.board = Board::default();
            let problem = site.load_grid(&mut edited.lines())
                .expect_err("a gap or closed ceiling is not a stair");
            prop_assert!(problem.to_string().contains("shaft"), "wrong failure: {}", problem);
        }
    }
}
