//! `row_out`: permutation `p` gives its output on the row after its input,
//! `2p + 1`.

use orbinum_air::transfer::{row_in, row_out};

#[test]
fn permutation_p_gives_on_row_2p_plus_1() {
    for p in [0, 1, 25, 200] {
        assert_eq!(row_out(p), row_in(p) + 1);
    }
}
