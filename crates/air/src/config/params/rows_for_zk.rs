//! `rows_for_zk`: the smallest power-of-two height that leaves the ZK masks room
//! for the queries: `HidingFriPcs` needs `N >= 2·(queries + D·openings)`, with two
//! opening points.

use crate::config::stark::EXT_DEGREE;

pub const fn rows_for_zk(num_queries: usize) -> usize {
    (2 * (num_queries + EXT_DEGREE * 2)).next_power_of_two()
}
