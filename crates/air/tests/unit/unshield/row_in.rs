//! `row_in`: permutation `p` reads its input on row `2p`, so the call row, the last
//! of the schedule, fits in `MIN_ROWS`.

use orbinum_air::unshield::{row_in, MIN_ROWS, R_CALL, R_OWNER};

#[test]
fn permutation_p_reads_on_row_2p() {
    assert_eq!(row_in(R_OWNER), 0);
    for p in [1, 7, 31] {
        assert_eq!(row_in(p), 2 * p);
    }
    assert!(row_in(R_CALL) < MIN_ROWS);
}
