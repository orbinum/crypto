//! The periodic columns (crate-private, seen through `TransferAir`): the fixed
//! selectors and the level weights, and then three selectors per note (root, nullifier, output commitment); every one
//! spans the AIR's height but the even column, of period 2 (`even_column`).

use orbinum_air::common::even_column;
use orbinum_air::transfer::{Shape, TransferAir};
use p3_air::BaseAir;

#[test]
fn each_note_adds_three_selectors() {
    let count = |s: Shape| TransferAir::new(s).num_periodic_columns();
    assert_eq!(count(Shape::N4) - count(Shape::N2), 3 * 2);
    assert_eq!(count(Shape::N8) - count(Shape::N4), 3 * 4);
    assert_eq!(count(Shape::N2), 29);
}

#[test]
fn every_selector_spans_the_height_but_the_even_one() {
    for s in Shape::ALL {
        let air = TransferAir::new(s);
        let periodic = air.periodic_columns();
        let even: Vec<_> = periodic.iter().filter(|c| **c == even_column()).collect();
        assert_eq!(even.len(), 1);
        assert!(periodic
            .iter()
            .all(|c| c.len() == s.rows() || *c == even_column()));
    }
}
