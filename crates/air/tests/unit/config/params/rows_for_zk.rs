//! `rows_for_zk`: the smallest power of two at least `2·(queries + 2·EXT_DEGREE)`:
//! 128 rows for the production queries, and the next power past the boundary.

use orbinum_air::config::{rows_for_zk, EXT_DEGREE, PARAMS};

#[test]
fn production_queries_need_128_rows() {
    assert_eq!(rows_for_zk(PARAMS.num_queries), 128);
}

#[test]
fn it_is_the_smallest_power_of_two_with_room() {
    for queries in [1, 8, 26, 52, 54, 55, 100] {
        let rows = rows_for_zk(queries);
        let need = 2 * (queries + 2 * EXT_DEGREE);
        assert!(rows.is_power_of_two() && rows >= need, "{queries}");
        assert!(rows / 2 < need, "{queries}");
    }
    assert_eq!(rows_for_zk(54), 128);
    assert_eq!(rows_for_zk(55), 256);
}
