//! `zk_budget_holds`: each FRI query opens a whole folding coset, `2^max_log_arity`
//! points, of the batch mask, which has `2·N` degrees of freedom at the smallest
//! height `N = rows_for_zk(queries)`. The openings, with the mask's out-of-domain
//! evaluations (two points, `EXT_DEGREE` coordinates each), stay within them, and there is a
//! random codeword for every coordinate of the extension. A wider folding arity
//! needs fewer queries or a taller trace.

use super::fri_settings::FriSettings;
use super::rows_for_zk::rows_for_zk;
use crate::config::stark::{EXT_DEGREE, NUM_RANDOM_CODEWORDS};

pub const fn zk_budget_holds(s: &FriSettings) -> bool {
    (1 << s.max_log_arity) * s.num_queries + 2 * EXT_DEGREE <= 2 * rows_for_zk(s.num_queries)
        && NUM_RANDOM_CODEWORDS >= EXT_DEGREE
}
