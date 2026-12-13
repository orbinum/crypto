//! `constants`: the permutation's parameters, as both the native hash and the AIR
//! build it: 2 · `HALF_FULL_ROUNDS` full rounds, `PARTIAL_ROUNDS` partial, Plonky3's
//! width-24 circulant MDS matrix and the protocol's `ROUND_CONSTANTS`.

use alloc::vec::Vec;

use p3_koala_bear::MDSKoalaBearData;
use p3_monty_31::MDSUtils;
use p3_poseidon1::Poseidon1Constants;

use super::params::{HALF_FULL_ROUNDS, PARTIAL_ROUNDS, WIDTH};
use crate::field::F;
use crate::round_constants::ROUND_CONSTANTS;

pub fn constants() -> Poseidon1Constants<F, WIDTH> {
    Poseidon1Constants {
        rounds_f: 2 * HALF_FULL_ROUNDS,
        rounds_p: PARTIAL_ROUNDS,
        mds_circ_col: MDSKoalaBearData::MATRIX_CIRC_MDS_24_COL,
        round_constants: Vec::from(ROUND_CONSTANTS),
    }
}
