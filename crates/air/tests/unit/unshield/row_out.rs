//! `row_out`: permutation `p` gives its output on the row after its input, `2p + 1`.

use orbinum_air::unshield::{row_in, row_out, MIN_ROWS, R_CALL};

#[test]
fn permutation_p_gives_on_row_2p_plus_1() {
    for p in [0, 1, 7, 31] {
        assert_eq!(row_out(p), row_in(p) + 1);
    }
    assert!(row_out(R_CALL) < MIN_ROWS);
}
