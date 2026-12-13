//! `toy_proof`: a proof of the steady AIR over `TOY_ROWS` rows of 7s, under
//! `TEST_FRI` and the prover's `entropy`.

use orbinum_air::config::{config, Proof, PROVER_ENTROPY_BYTES};
use orbinum_primitives::F;
use p3_field::PrimeCharacteristicRing;
use p3_matrix::dense::RowMajorMatrix;

use super::steady::{steady, TOY_ROWS};
use crate::support::TEST_FRI;

pub fn toy_proof(entropy: &[u8; PROVER_ENTROPY_BYTES]) -> Proof {
    let trace = RowMajorMatrix::new(vec![F::from_u32(7); 2 * TOY_ROWS], 2);
    p3_uni_stark::prove(&config(&TEST_FRI, entropy), &steady(), trace, &[]).unwrap()
}
