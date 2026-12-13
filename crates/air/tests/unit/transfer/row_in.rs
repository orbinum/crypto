//! `row_in`: permutation `p` reads its input on row `2p`, so a segment starts on
//! the input row of its first permutation.

use orbinum_air::transfer::{row_in, Shape};

#[test]
fn permutation_p_reads_on_row_2p() {
    for p in [0, 1, 25, 200] {
        assert_eq!(row_in(p), 2 * p);
    }
    let s = Shape::N4;
    assert_eq!(s.segments().nth(1).unwrap().start, row_in(s.perm_in(1)));
}
