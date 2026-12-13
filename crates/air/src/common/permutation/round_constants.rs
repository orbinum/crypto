//! `round_constants`: the primitives' round constants in Plonky3's optimized form
//! (full rounds, then the sparse partial rounds), as both `P2Air` and `p2_trace`
//! use them.

use orbinum_primitives::{constants, F, WIDTH};
use p3_poseidon1_air::{FullRoundConstants, PartialRoundConstants};

pub fn round_constants() -> (
    FullRoundConstants<F, WIDTH>,
    PartialRoundConstants<F, WIDTH>,
) {
    constants().to_optimized()
}
