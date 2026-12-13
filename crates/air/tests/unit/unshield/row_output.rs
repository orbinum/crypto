//! `row_output`: the common `row_output` at the unshield's width, so the nullifier
//! row outputs the statement's nullifier.

use orbinum_air::unshield::{row_output, MIN_ROWS, NUM_COLS, R_NF_OUT};
use orbinum_primitives::DIGEST_ELEMS as DIGEST;

use crate::support::unshield::{raw, witness};

#[test]
fn it_reads_at_the_unshields_width() {
    let w = witness(100, 50, 1);
    let t = raw(&w).trace(MIN_ROWS);
    for p in [0, R_NF_OUT, MIN_ROWS / 2 - 1] {
        assert_eq!(
            row_output(&t, p),
            orbinum_air::common::row_output(&t, NUM_COLS, p)
        );
    }
    assert_eq!(
        row_output(&t, R_NF_OUT)[..DIGEST],
        w.statement().unwrap().nullifier
    );
}
