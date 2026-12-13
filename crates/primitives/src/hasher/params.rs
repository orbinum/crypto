//! The permutation's shape. `WIDTH`: the permutation's width: two digests.
//! `HALF_FULL_ROUNDS`: the full rounds on each side of the partial ones (4 + 4).
//! `PARTIAL_ROUNDS`: 40, where the specification asks for 23.

use crate::digest::DIGEST_ELEMS;

pub const WIDTH: usize = 2 * DIGEST_ELEMS;
pub const HALF_FULL_ROUNDS: usize = 4;
pub const PARTIAL_ROUNDS: usize = 40;
