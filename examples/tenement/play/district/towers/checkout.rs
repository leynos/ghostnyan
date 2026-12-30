//! Exercise Windows line endings through the shipped district grid loader.
use super::{Board, District, check_shell};
use crate::play::embedded::sections_from;

#[test]
fn crlf_checkout_uses_the_real_district_grid_loader() {
    let source = include_str!("../../sections");
    let unix = source.replace("\r\n", "\n");
    let windows = unix.replace('\n', "\r\n");
    let records = sections_from(&windows);
    assert_eq!(records.len(), 29, "retain every operation boundary");
    assert_eq!(
        records.last().map(|record| record.ends_with('\n')),
        Some(source.ends_with('\n')),
        "preserve the final source newline"
    );
    for (index, record) in records.iter().enumerate() {
        check_checkout(index + 1, record);
    }
}

/// Compare each normalized section with its own campaign deployment.
fn check_checkout(id: usize, section: &str) {
    let mut loaded = District::generate(id, 0).expect("generate campaign district");
    loaded.board = Board::default();
    check_shell(&mut loaded, section).expect("parse CRLF checkout through district loader");
    let shipped = District::tower(id, 0).expect("shipped district");
    assert_eq!(
        loaded.board.floor, shipped.board.floor,
        "same walkable cells"
    );
    assert_eq!(loaded.board.cover, shipped.board.cover, "same cover cells");
    assert_eq!(
        loaded.board.links, shipped.board.links,
        "same vertical routes"
    );
    assert_eq!(loaded.crew, shipped.crew, "same squad deployment");
    assert_eq!(loaded.watch, shipped.watch, "same opposition deployment");
}
