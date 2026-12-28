//! Compare each unobstructed exhibit with its silhouette under the gallery.

use rstest::rstest;

use super::{District, Pos};
use crate::district::assemble_at;

#[rstest]
#[case(13, "gaswheel")]
#[case(15, "grapple")]
#[case(19, "skeleton")]
fn clear_of_gallery(#[case] id: usize, #[case] name: &str) {
    let mut map = District::tower(id, 0).expect("generate expanded map");
    let key = format!("p.{name}");
    // A belt or pipe in front should hide the base. Isolate intrusions from above.
    map.stamps
        .retain(|(art, p, ..)| p.2 > 0 || art.starts_with(&key));
    let mut checked = 0;
    for &(art, pos, ..) in &map.stamps {
        if art.split('@').next() != Some(key.as_str()) {
            continue;
        }
        let origin = Pos(pos.0 + 2, pos.1 - 2, 1);
        let size = (1024, 766);
        let (_, floor) = assemble_at(&map.slice(origin).expect("cut the floor"), size)
            .expect("assemble map section");
        let (_, isolated) = assemble_at(&format!("@district dry\n{art} -2 2 -1"), size)
            .expect("assemble map section");
        let (count, hidden) = isolated.obscured_in(&floor);
        assert!(
            count > 30000,
            "need the complete silhouette of {name} at {pos:?}, got {count} pixels"
        );
        assert_eq!(
            hidden, 0,
            "{name} at {pos:?} lost {hidden} of {count} pixels"
        );
        let intrusion = format!("@district dry\n{art} -2 2 -1\ng.slab -3 1 1 4 4");
        let (_, blocked) = assemble_at(&intrusion, size).expect("assemble map section");
        assert!(
            isolated.obscured_in(&blocked).1 > 200,
            "a slab through {name} should visibly obstruct the exhibit"
        );
        checked += 1;
    }
    assert_eq!(
        checked,
        if id == 15 { 2 } else { 1 },
        "missing {name} from stage {id}"
    );
}
